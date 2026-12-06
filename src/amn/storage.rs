use std::{
    any::Any,
    collections::HashMap,
    io::BufRead,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};

use crate::{
    amn::{
        StreamError,
        asset::Error,
        parser::{self, Parser},
    },
    mem::{BitSet, SyncUnsafeCell, sync_vec::SyncVec},
};

pub struct Slot<T> {
    /// When uninitialized is in loading state.
    pub state: OnceLock<Result<T, Error>>,
    refs: AtomicU32,
    path: String,
}

pub type UnsafeSlot<T> = SyncUnsafeCell<Option<Slot<T>>>;

pub struct Storage<T> {
    /// Validity bitset of each slot.
    /// Not generational because it's impossible to have stale asset handles due to ref-counting.
    bitset: Mutex<BitSet>,
    /// Each bit index in [`Self::bitset`] refers to an index here.
    ///
    /// [`SyncVec`] only gives `&T` so [`UnsafeSlot`] gives us interior mutability.
    /// We require mutability for eviction, to reset a 0-refrence slot to `None`.
    ///
    /// Due to use of [`UnsafeSlot`] we need to ensure the following **VITAL** invariants hold:
    /// - The refcount of a slot must always mirror the count of living [`Asset`]s
    ///   indexing it. At any given moment
    /// - As long as the refcount is non-zero the slot **must remain `Some`**. This is because
    ///   at any given moment there may exist references to the slot that assume it's valid.
    /// - [`Storage::bitset`] must always reflect the validity of each slot.
    /// - Already partly upheld by [`SyncVec`], each valid slot must not change its memory address
    ///   from the moment of initial allocation this includes **swapping it or moving it**.
    slots: SyncVec<UnsafeSlot<T>>,
    path_to_bit: Mutex<HashMap<String, usize>>,
    parser: Box<dyn Parser<Parsed = T>>,
}

pub trait AnyStorage: Any + Send + Sync {
    fn find(&self, path: &String) -> Option<usize>;
    fn parse_and_store(
        &self,
        stream_result: &mut Result<Box<dyn BufRead>, StreamError>,
        bit: usize,
    ) -> bool;
    fn as_any_arc(self: Arc<Self>) -> Arc<dyn Any + Send + Sync>;
}

impl<T> Storage<T>
where
    T: Send + Sync + 'static,
{
    pub fn new() -> Self {
        Self {
            bitset: Mutex::new(BitSet::with_capacity(1)),
            slots: SyncVec::new_extended(1, || Default::default()),
            path_to_bit: Mutex::new(HashMap::new()),
            parser: Box::new(parser::FailingParser::<T>::new()),
        }
    }

    /// # Safety
    /// While this is safe it's crucial to understand implications.
    ///
    ///
    pub fn get_unsafe_slot(&self, bit: usize) -> Option<&UnsafeSlot<T>> {
        self.slots.get(bit)
    }

    pub fn get_slot(&self, bit: usize) -> Option<&Slot<T>> {
        if self.bitset.lock().unwrap().contains(bit) {
            // TODO: This doesn't actually feel safe.
            // TODO: STALE SAFETY: Cannot get the slot as long as there is a reference
            unsafe { self.slots[bit].get().as_ref() }
        } else {
            None
        }
    }

    pub fn deref(&self, bit: usize) -> bool {
        let Some(slot) = self.get_slot(bit) else {
            return false;
        };
        if slot.refs.fetch_sub(1, Ordering::AcqRel) == 0 {
            // TODO: STALE SAFETY: We know it is valid
            unsafe { self.evict_unchecked(bit) };
        }
        true
    }

    pub fn evict(&self, bit: usize) -> bool {
        let Some(slot) = self.get_slot(bit) else {
            return false;
        };

        if slot.refs.load(Ordering::Acquire) == 0 {
            // We can't evict a referenced slot
            return false;
        }

        // TODO: STALE SAFETY: We know it is valid and refs is 0
        unsafe { self.evict_unchecked(bit) };
        true
    }

    pub fn find(&self, path: &String) -> Option<usize> {
        self.path_to_bit.lock().unwrap().get(path).cloned()
    }

    pub fn acquire(&self, path: String) -> usize {
        // Acquire from evict
        std::sync::atomic::fence(Ordering::Acquire);

        let mut bitset = self.bitset.lock().unwrap();

        let bit = bitset.zeroes().next();
        let bit = bit.unwrap_or_else(|| {
            let bit = bitset.capacity();
            let new_size = bitset.capacity() * 2;

            if let Err(size) = self.slots.extend_with(new_size, || Default::default()) {
                if size < new_size {
                    log::warn!("Another thread tried to resize the slots vector to {} but we need it to be at least {}", size, new_size);
                }
            }
            bitset.grow(new_size);

            bit
        });

        bitset.insert(bit);
        self.path_to_bit
            .lock()
            .unwrap()
            .insert(path.clone(), bit);

        // TODO: STALE SAFETY:
        *unsafe { self.slots[bit].get_mut() } = Some(Slot {
            state: OnceLock::new(),
            refs: AtomicU32::new(1),
            path: path,
        });

        bit
    }

    pub fn store(&self, bit: usize, result: Result<T, Error>) -> bool {
        if self.get_slot(bit).is_none() {
            return false;
        }
        // TODO: STALE SAFETY: We know it is valid
        unsafe { self.store_unchecked(bit, result) };
        true
    }

    fn parse_and_store(&self, r: &mut dyn BufRead, bit: usize) -> bool {
        let result = self.parser.parse(r).map_err(|e| Error::Parse(e));
        self.store(bit, result)
    }

    // TODO: Useless because accessing the storage would deadlock anyway, because the worker needs it to actually make the wait stop(by loading into it).
    // fn wait(&self, bit: usize) -> bool {
    //     if self.get_slot(gen_bit).is_none() {
    //         return false;
    //     }
    //     self.slots[gen_bit.index() as usize]
    //         .as_ref()
    //         .expect("Must exist")
    //         .state
    //         .wait();
    //     true
    // }

    /// # Panics
    /// If the slot is `None`.
    ///
    /// # Safety
    /// Ensure that `get()` or `get_mut()` succeeded.
    unsafe fn store_unchecked(&self, bit: usize, result: Result<T, Error>) -> bool {
        // TODO: STALE SAFETY: Guaranteed by caller that the index is valid
        let slot = unsafe { self.slots.get_unchecked(bit).get() }
            .as_ref()
            .unwrap();
        slot.state.set(result).is_ok()
    }

    /// # Safety
    /// - Ensure that `get()` or `get_mut()` succeeded.
    /// - Ensure that the reference counter is 0.
    unsafe fn evict_unchecked(&self, bit: usize) {
        // TODO: STALE SAFETY: Guaranteed by caller that the index is valid
        let slot = unsafe { self.slots.get_unchecked(bit).get_mut() };

        let path = std::mem::take(&mut slot.as_mut().unwrap().path);
        self.path_to_bit.lock().unwrap().remove(&path);

        // Release for acquire
        std::sync::atomic::fence(Ordering::Release);

        let mut bitset = self.bitset.lock().unwrap();
        bitset.remove(bit);

        *slot = None;
    }
}

impl<T> AnyStorage for Storage<T>
where
    T: Send + Sync + 'static,
{
    fn find(&self, path: &String) -> Option<usize> {
        self.find(path)
    }

    fn parse_and_store(
        &self,
        stream_result: &mut Result<Box<dyn BufRead>, StreamError>,
        bit: usize,
    ) -> bool {
        match stream_result {
            Ok(r) => self.parse_and_store(r, bit),
            Err(e) => self.store(bit, Err(Error::Stream(e.clone()))),
        }
    }

    fn as_any_arc(self: Arc<Self>) -> Arc<dyn Any + Send + Sync> {
        self
    }
}
