use std::{
    alloc::{self, Layout},
    marker::PhantomData,
    ops::Index,
    ptr::{self, null_mut},
};

use crate::sync::atomic::{AtomicPtr, AtomicU32x2, Ordering};

/// A very dumbed down variant of `Vec<T>` that is growable through
/// an immutable reference.
///
/// # Guarantees
/// - All supported operations are lock-free(but not necessarily wait-free).
/// - References obtained from it remain stable between grows.
///
/// # Limitations
/// - `T` must be `Sized` as with `Vec`.
/// - `T` must not be zero-sized, due to invariants.
pub struct ConcurrentVec<T>
where
    T: Sized,
{
    _marker: PhantomData<T>,
    /// Each index `i` holds a pointer to buffers of `1 << i` slots for `T`.
    /// By `i=32` we are reaching into gigabytes, more than enough for us.
    ///
    /// Calculating an index in it falls down to the `leading_zeroes` technique.
    blocks: [AtomicPtr<T>; 32],
    /// A pair of atomic length & reserved length.
    ///
    /// The length(`len`) is how many blocks are valid(Only `blocks[0..len]` are valid).
    /// Capacity and block-count can be derived directly from it.
    ///
    /// The reserved length(`res`) is the value for length we are still cooking.
    /// If its value differs from length, it indicates that another thread is
    /// currently initializing indices.
    /// In theory another thread can bump it and carefully initialize more
    /// indices but this is very bug-prone so we don't actually do it.
    len_with_res: AtomicU32x2,
}

/// SAFETY:
/// A very subtle point is that one thread can `resize_with()`, which **moves**
/// `T` when initializing, then the owning thread may `drop()`, so we end up
/// moving `T` between threads, this means it must be `Send`.
unsafe impl<T> Sync for ConcurrentVec<T> where T: Sync + Send {}

impl<T> Drop for ConcurrentVec<T> {
    fn drop(&mut self) {
        // Usually to share SyncVec an Arc is needed, the last thread will free
        // it because only it can mutably hold it, and so there is no way any
        // other thread is performing any operations on SyncVec.

        let [len, res] = self.len_with_res.swap([0, 0], Ordering::SeqCst);
        let blocks_n = Self::blocks_for(res as usize);

        for i in 0..len {
            // SAFETY: All indices within the length part have been initialized.
            unsafe { self.get_ptr_unchecked(i as usize).drop_in_place() };
        }

        for i in 0..blocks_n {
            let block = self.blocks[i].load(Ordering::Acquire);
            // TODO: SAFETY doc, the block is in range according to the blocks_n invariant.
            unsafe { alloc::dealloc(block as *mut u8, Layout::array::<T>(1 << i).unwrap()) };
        }
    }
}

impl<T> ConcurrentVec<T>
where
    T: Sized,
{
    /// Returns the size of the block at `i`
    fn block_len(i: usize) -> usize {
        1 << i
    }

    /// For an index of an item `i` returns the index of the block it resides in.
    fn block_index_at(i: usize) -> usize {
        (size_of_val(&i) * 8 - 1) - ((i + 1).leading_zeros() as usize)
    }

    fn offset_in_block(i: usize) -> usize {
        // TODO: How the fuck does this even work?
        let m = i + 1;
        m - (1 << ((size_of_val(&i) * 8 - 1) - m.leading_zeros() as usize))
    }

    fn blocks_for(len: usize) -> usize {
        if len < 1 {
            return 0;
        }

        Self::block_index_at(len - 1) + 1
    }

    fn capacity_for(len: usize) -> usize {
        let blocks_n = Self::blocks_for(len);

        // Capacity is just `blocks_n` LSB's
        let mut capacity = 0;
        for shift in 0..blocks_n {
            capacity = 1 << shift;
        }

        capacity
    }

    pub fn new() -> Self {
        const {
            assert!(std::mem::size_of::<T>() > 0, "T must be sized");
        }

        Self {
            _marker: PhantomData,
            blocks: std::array::from_fn(|_| AtomicPtr::new(null_mut())),
            len_with_res: AtomicU32x2::new([0, 0]),
        }
    }

    pub fn new_extended(new_len: usize, create_item: impl FnMut() -> T) -> Self {
        let v = Self::new();
        v.resize_with(new_len, create_item).unwrap();
        v
    }

    /// Returns the length
    pub fn len(&self) -> usize {
        self.len_with_res.load(Ordering::Acquire)[0] as usize
    }

    pub fn capacity(&self) -> usize {
        Self::capacity_for(self.len())
    }

    /// Returns a reference to an item at `i`. Or if the index is out of bounds `None`.
    pub fn get(&self, i: usize) -> Option<&T> {
        let [len, _] = self.len_with_res.load(Ordering::Acquire);
        if i >= len as usize {
            return None;
        }

        // SAFETY: Any index within `len` is initialized
        unsafe { Some(self.get_unchecked(i)) }
    }

    /// Returns a reference to an item at `i`.
    ///
    /// # Safety
    /// - `i` must be in an allocated block index.
    /// - `i` must be in an initialized item index.
    pub unsafe fn get_unchecked(&self, i: usize) -> &T {
        // SAFETY: Safety is guaranteed by caller.
        unsafe { self.get_ptr_unchecked(i).as_ref_unchecked() }
    }

    /// Returns a pointer to an item at `i`.
    ///
    /// # Safety
    /// - `i` must be in an allocated block index.
    ///
    /// Ensure that when actually turning it into a reference it it's an initialized index.
    pub unsafe fn get_ptr_unchecked(&self, i: usize) -> *mut T {
        let block_i = Self::block_index_at(i);
        let block_ptr = self.blocks[block_i].load(Ordering::Relaxed);
        let block_offset = Self::offset_in_block(i);

        // SAFETY: Guaranteed to be non-null by caller.
        unsafe { block_ptr.add(block_offset) }
    }

    /// If the new length is less than the current length we treat it
    /// the same as passing the current length(no-op).
    ///
    /// Returns the new length upon success. Otherwise if at some
    /// point another thread conflicted with our attempt such that
    /// there is no sane way to resolve it we return the length that
    /// thread reserved.
    ///
    /// Recommended usage is one master thread does the resizing,
    /// and others are readers, because failure can be expensive on
    /// the thread that loses in a conflict.
    pub fn resize_with(
        &self,
        new_len: usize,
        mut create_item: impl FnMut() -> T,
    ) -> Result<usize, usize> {
        let [old_len, old_res] = self.len_with_res.load(Ordering::Acquire);
        let old_len = old_len as usize;
        let old_res = old_res as usize;

        if new_len <= old_len {
            // Do nothing if we don't increase size to preserve invariant.
            return Ok(new_len);
        }
        if old_len != old_res {
            // Another thread is already resizing.
            return Err(old_len);
        }

        let old_blocks_n = Self::blocks_for(old_len);
        let new_blocks_n = Self::blocks_for(new_len);
        debug_assert!(new_blocks_n >= old_blocks_n);

        // Allocate new blocks if needed
        for i in old_blocks_n..new_blocks_n {
            let layout = Layout::array::<T>(Self::block_len(i)).unwrap();
            // SAFETY: T is Sized
            let new_block = unsafe { alloc::alloc(layout) };
            assert!(!new_block.is_null(), "Allocated");

            let result = self.blocks[i].compare_exchange(
                ptr::null_mut(),
                new_block as *mut T,
                Ordering::AcqRel,
                Ordering::Acquire,
            );
            if result.is_err() {
                // We failed but we can still keep going.
                // SAFETY: We failed so we still own the data, and it's not null.
                unsafe { alloc::dealloc(new_block, layout) };
            }
        }

        // Set reserved part to new_len, leave length part as is
        // Singaling that we have unique ownership over old_len..new_len
        self.len_with_res
            .compare_exchange(
                [old_len as u32, old_res as u32],
                [old_len as u32, new_len as u32],
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .map_err(|e| e[1] as usize)?;

        for i in old_len..new_len {
            let block_i = Self::block_index_at(i);
            let block_ptr = self.blocks[block_i].load(Ordering::Relaxed);
            assert!(!block_ptr.is_null(), "Is allocated");

            // SAFETY:
            // - Earlier we did a compare and exchange and failed if it failed, meaning any
            //   other thread that tried to too will fail. This gives us a guarantee that only
            //   we reached a point that we can dereference `i`.
            // - The pointer has been asserted to be non-null.
            // - No one will be able to access it as we modify it because we didn't set the
            //   length yet.
            let item_ptr = unsafe { block_ptr.add(Self::offset_in_block(i)) };

            // SAFETY: As established earlier, memory here is reserved, and uninitialized.
            unsafe { item_ptr.write(create_item()) };
        }

        // Now that we finished initializing synchronize length parth with
        // reserved part
        self.len_with_res
            .compare_exchange(
                [old_len as u32, new_len as u32],
                [new_len as u32, new_len as u32],
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .map_err(|e| e[0] as usize)?;

        Ok(new_len)
    }
}

impl<T> Index<usize> for ConcurrentVec<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        self.get(index).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::{
        self, Arc, RwLock,
        atomic::{
            AtomicUsize,
            Ordering::{Relaxed, Release},
        },
    };

    #[test]
    fn item_index_to_block_index() {
        assert_eq!(ConcurrentVec::<u32>::block_index_at(0), 0);
        assert_eq!(ConcurrentVec::<u32>::block_index_at(1), 1);
        assert_eq!(ConcurrentVec::<u32>::block_index_at(2), 1);
        assert_eq!(ConcurrentVec::<u32>::block_index_at(3), 2);
        assert_eq!(ConcurrentVec::<u32>::block_index_at(4), 2);
        assert_eq!(ConcurrentVec::<u32>::block_index_at(5), 2);
        assert_eq!(ConcurrentVec::<u32>::block_index_at(6), 2);
        assert_eq!(ConcurrentVec::<u32>::block_index_at(7), 3);
        assert_eq!(ConcurrentVec::<u32>::block_index_at(62), 5);
    }

    #[test]
    fn item_index_to_index_in_block() {
        assert_eq!(ConcurrentVec::<u32>::offset_in_block(0), 0);

        assert_eq!(ConcurrentVec::<u32>::offset_in_block(1), 0);
        assert_eq!(ConcurrentVec::<u32>::offset_in_block(2), 1);

        assert_eq!(ConcurrentVec::<u32>::offset_in_block(3), 0);
        assert_eq!(ConcurrentVec::<u32>::offset_in_block(4), 1);
        assert_eq!(ConcurrentVec::<u32>::offset_in_block(5), 2);

        assert_eq!(ConcurrentVec::<u32>::offset_in_block(7), 0);
        assert_eq!(ConcurrentVec::<u32>::offset_in_block(8), 1);
        assert_eq!(ConcurrentVec::<u32>::offset_in_block(9), 2);
        assert_eq!(ConcurrentVec::<u32>::offset_in_block(14), 7);

        assert_eq!(ConcurrentVec::<u32>::offset_in_block(15), 0);
        assert_eq!(ConcurrentVec::<u32>::offset_in_block(16), 1);
        assert_eq!(ConcurrentVec::<u32>::offset_in_block(17), 2);
        assert_eq!(ConcurrentVec::<u32>::offset_in_block(18), 3);

        assert_eq!(ConcurrentVec::<u32>::offset_in_block(64), 1);

        assert_eq!(ConcurrentVec::<u32>::offset_in_block(32), 1);
    }

    #[test]
    fn single_thread_extend_sanity() {
        let vec = ConcurrentVec::<RwLock<String>>::new();
        let mut i = 0;
        vec.resize_with(100, || {
            let s = RwLock::new(format!("Hello{}", i));
            i += 1;
            s
        })
        .unwrap();

        assert_eq!(*vec.get(0).unwrap().read().unwrap(), "Hello0");
        assert_eq!(*vec.get(23).unwrap().read().unwrap(), "Hello23");
        assert_eq!(*vec.get(25).unwrap().read().unwrap(), "Hello25");
        assert_eq!(*vec.get(63).unwrap().read().unwrap(), "Hello63");
        assert_eq!(*vec.get(99).unwrap().read().unwrap(), "Hello99");
        assert!(vec.get(100).is_none());
        assert!(vec.get(101).is_none());
        assert!(vec.get(102).is_none());
    }

    #[test]
    fn multi_thread_extend_sanity() {
        sync::model(16, || {
            // TODO: Weak test
            let vec = Arc::new(ConcurrentVec::<sync::SyncUnsafeCell<i32>>::new_extended(
                3,
                || sync::SyncUnsafeCell::new(0),
            ));

            let writers: Vec<_> = [1, 2]
                .iter()
                .map(|&i| {
                    let vec = vec.clone();
                    sync::thread::spawn(move || {
                        _ = vec.resize_with(8, || sync::SyncUnsafeCell::new(i));
                    })
                })
                .collect();

            if let Some(item) = vec.get(5) {
                item.with(|value| _ = unsafe { *value });
            }

            for w in writers {
                _ = w.join().unwrap();
            }
        });
    }

    /// Threads that try to resize must succeed eventually if they run in a
    /// loop.
    /// Because even if one loses another one won and updated length, and eventually
    /// every thread should get the no-op `Ok(len)` result, because resizing to
    /// the same length is a no-op.
    #[test]
    fn multi_thread_resize_loop_succeeds_always() {
        sync::model(1000, || {
            let vec = Arc::new(ConcurrentVec::<sync::SyncUnsafeCell<i32>>::new_extended(
                3,
                || sync::SyncUnsafeCell::new(0),
            ));

            let resizers: Vec<_> = [1, 1]
                .iter()
                .map(|&i| {
                    let vec = vec.clone();
                    sync::thread::spawn(move || {
                        let mut last = None;
                        for _ in 0..32 {
                            match vec.resize_with(8, || sync::SyncUnsafeCell::new(i)) {
                                Ok(8) => return,
                                other => last = Some(other),
                            }
                            sync::thread::yield_now();
                        }
                        panic!("couldn't resize in a loop, last result: {last:?}");
                    })
                })
                .collect();

            let read = |i| vec.get(i).map(|c| c.with(|p| unsafe { *p }));

            // Read potentially mid-resize so optional
            if let Some(v) = read(5) {
                assert!(v == 1 || v == 2, "Saw unexpected value {v}");
            }

            for w in resizers {
                w.join().unwrap();
            }

            assert_eq!(vec.len(), 8);
            for i in 0..3 {
                assert_eq!(read(i), Some(0), "Original element {i} changed");
            }

            let winner = read(3).expect("Index 3 missing");
            assert!(winner == 1 || winner == 2);
            for i in 4..8 {
                assert_eq!(read(i), Some(winner), "Mixed writers at {i}");
            }
            assert!(vec.get(8).is_none());
        });
    }

    #[test]
    fn single_thread_extend_many_times() {
        sync::model(16, || {
            let vec = ConcurrentVec::<RwLock<String>>::new();
            let mut i = 0;
            vec.resize_with(53, || {
                let s = RwLock::new(format!("Hello{}", i));
                i += 1;
                s
            })
            .unwrap();
            vec.resize_with(100, || {
                let s = RwLock::new(format!("Hello{}", i));
                i += 1;
                s
            })
            .unwrap();
            vec.resize_with(103, || {
                let s = RwLock::new(format!("Hello{}", i));
                i += 1;
                s
            })
            .unwrap();
            vec.resize_with(110, || {
                let s = RwLock::new(format!("Hello{}", i));
                i += 1;
                s
            })
            .unwrap();
            vec.resize_with(300, || {
                let s = RwLock::new(format!("Hello{}", i));
                i += 1;
                s
            })
            .unwrap();

            assert_eq!(*vec.get(0).unwrap().read().unwrap(), "Hello0");
            assert_eq!(*vec.get(23).unwrap().read().unwrap(), "Hello23");
            assert_eq!(*vec.get(25).unwrap().read().unwrap(), "Hello25");
            assert_eq!(*vec.get(62).unwrap().read().unwrap(), "Hello62");
            assert_eq!(*vec.get(63).unwrap().read().unwrap(), "Hello63");
            assert_eq!(*vec.get(64).unwrap().read().unwrap(), "Hello64");
            assert_eq!(*vec.get(65).unwrap().read().unwrap(), "Hello65");
            assert_eq!(*vec.get(99).unwrap().read().unwrap(), "Hello99");
            assert_eq!(*vec.get(102).unwrap().read().unwrap(), "Hello102");
            assert_eq!(*vec.get(203).unwrap().read().unwrap(), "Hello203");
            assert_eq!(*vec.get(288).unwrap().read().unwrap(), "Hello288");
            assert!(vec.get(500).is_none());
            assert!(vec.get(301).is_none());
            assert!(vec.get(300).is_none());
        });
    }

    struct CountDrops {
        counter: RwLock<Arc<AtomicUsize>>,
    }
    impl Drop for CountDrops {
        fn drop(&mut self) {
            self.counter.read().unwrap().fetch_add(1, Release);
        }
    }

    #[test]
    fn single_thread_drops() {
        sync::model(16, || {
            let vec = ConcurrentVec::<CountDrops>::new();

            // We set a few of the items to point to counter1.
            let counter0 = Arc::new(AtomicUsize::new(0));
            let counter1 = Arc::new(AtomicUsize::new(0));

            vec.resize_with(500, || CountDrops {
                counter: RwLock::new(counter0.clone()),
            })
            .unwrap();

            for i in [1, 50, 4, 101, 444] {
                *vec.get(i).unwrap().counter.write().unwrap() = counter1.clone();
            }

            drop(vec);

            assert_eq!(counter0.load(Relaxed), 495);
            assert_eq!(counter1.load(Relaxed), 5);
        });
    }
}
