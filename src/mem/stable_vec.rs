use std::{
    alloc::{self, Layout},
    marker::PhantomData,
    ptr::null_mut,
    sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering},
};

/// The header is located right behind N entries of `*mut T`,
/// each representing a block of `StableVec<T>`
#[repr(C)]
struct Header<T>
where
    T: Sized,
{
    blocks_n: usize,
    // After this there is a `[*mut T; blocks_n]`
    _marker: PhantomData<T>,
}

impl<T> Header<T>
where
    T: Sized,
{
    pub fn layout(blocks_n: usize) -> Layout {
        // This is the blocks part that comes after the header
        let blocks_layout = Layout::array::<*mut T>(blocks_n).unwrap();
        // We already have padding in the form of `_marker`.
        Layout::new::<Self>().extend_packed(blocks_layout).unwrap()
    }

    /// # Safety
    /// The header actually needs to get an adequate size.
    pub unsafe fn blocks(&self) -> *const *mut T {
        // SAFETY:
        // `add(1)` puts us right after the header where the blocks should be.
        // This is safe as long as the caller guarantees an adquate size.
        (unsafe { (self as *const Header<T>).add(1) }) as *const *mut T
    }

    /// # Safety
    /// The header actually needs to get an adequate size.
    pub unsafe fn blocks_mut(&mut self) -> *mut *mut T {
        // SAFETY:
        // `add(1)` puts us right after the header where the blocks should be.
        // This is safe as long as the caller guarantees an adquate size.
        (unsafe { (self as *mut Header<T>).add(1) }) as *mut *mut T
    }
}

/// A very dumbed down variant of `Vec<T>` that is growable through
/// an immutable reference.
///
/// # Guarantees
/// - All supported operations are lock-free(but not necessarily wait-free).
/// - References obtained from it remain stable between grows.
///
/// # Limitations
/// - `T` must be `Sized`, the usefulness of this type depends on it.
pub struct SyncVec<T> {
    _marker: PhantomData<T>,
    /// Each index `i` holds a pointer to buffers of `1 << i` slots for `T`.
    /// By `i=32` we are reaching into gigabytes, more than enough for us.
    ///
    /// Calculating an index in it falls down to the `leading_zeroes` technique.
    blocks: [AtomicPtr<T>; 32],
    // TODO: Change to len, with the same leading_zeroes technique we can determind blocks_n easily.
    //       len allows us more fine grained control over panics and bounds checks.
    /// Only  `blocks[0..blocks_n]` are considered valid.
    blocks_n: AtomicUsize,
}

impl<T> Drop for SyncVec<T> {
    fn drop(&mut self) {
        let blocks_n = self.blocks_n.swap(0, Ordering::SeqCst);

        for i in 0..blocks_n {
            let block = self.blocks[i].load(Ordering::Acquire);
            // TODO: SAFETY doc, the block is in range according to the blocks_n invariant.
            unsafe { alloc::dealloc(block as *mut u8, Layout::array::<T>(1 << i).unwrap()) };
        }
    }
}

impl<T> SyncVec<T>
where
    T: Sized,
{
    pub fn new() {}

    pub fn get(&self, index: usize) -> &T {
        todo!()
        // self.
    }

    pub fn update<R>(&self, index: usize, f: impl FnOnce(&mut T) -> R) -> R {
        todo!()
    }

    pub fn grow(&self, addend: usize, initial_value: T) -> bool {

    }
}
