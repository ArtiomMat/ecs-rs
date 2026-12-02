use std::{
    alloc::{self, Layout}, marker::PhantomData, ptr::null_mut, sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering},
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
    header: AtomicPtr<Header<T>>,
    block_size: usize,
}

impl<T> Drop for SyncVec<T> {
    fn drop(&mut self) {
        let old_header = self.header.swap(null_mut(), Ordering::SeqCst);
        if old_header.is_null() {
            return; // Nothing to do
        }

        // SAFETY: The pointer is valid as just checked
        let old_blocks_n = unsafe { old_header.as_ref_unchecked().blocks_n };

        // SAFETY: We use the same layout that we used to allocate and old_header is valid.
        unsafe { alloc::dealloc(old_header as *mut u8, Header::<T>::layout(old_blocks_n)) };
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
        if addend == 0 {
            return true; // Unsafe partly depends on addend being >0
        }

        let old_header = self.header.load(Ordering::Acquire);
        assert!(!old_header.is_null(), "Must be a valid pointer");

        // SAFETY: The pointer is valid as just checked
        let old_blocks_n = unsafe { old_header.as_ref_unchecked().blocks_n };
        let new_blocks_n = old_blocks_n + addend;

        // TODO: SAFETY:
        let new_header = unsafe { alloc::alloc(Header::<T>::layout(new_blocks_n)) } as *mut Header<T>;
        assert!(!new_header.is_null(), "Must be allocated");

        let new_blocks = unsafe { new_header.as_mut_unchecked().blocks_mut() };

        for i in 0..old_blocks_n {
            let old_header = self.header.load(Ordering::Acquire);
            assert!(!old_header.is_null(), "Must be a valid pointer");

            // FIXME: ABA, we have a dangling pointer here.
            //        Context switch here, thread B frees the old buffer.

            let old_blocks = unsafe { old_header.as_ref_unchecked().blocks() };

            // SAFETY:
            // - `blocks` is always a valid pointer to our list of blocks, meaning
            //   that no matter at what point we do so, if we `load()` it we get something valid.
            // - `add(i)` is safe because the the vector cannot shrink, hence no matter what
            //   `i` is within range both `old_blocks` and `new_blocks`.
            let old_block_ptr = unsafe { old_blocks.add(i) };

            // SAFETY:
            // - `new_blocks_n`(size of `new_blocks`) is always more or equal to `old_blocks_n`(and `old_block_ptr` is within that range).
            // - `add(i)` is safe because we know `i` is within the range of `new_blocks`.
            unsafe { *new_blocks.add(i) = *old_block_ptr };
        }

        for i in old_blocks_n..new_blocks_n {
            let block_layout = Layout::array::<T>(self.block_size).unwrap();
            // SAFETY: `T` is sized.
            let block = unsafe { alloc::alloc(block_layout) } as *mut T;
            assert!(!new_header.is_null(), "Must be allocated");

            // SAFETY:
            // - `i` is within range because it would stop exactly at the boundry of `new_blocks`.
            // - `block` is a valid pointer, just now checked.
            unsafe { *new_blocks.add(i) = block };
        }

        let Ok(old_header) = self.header.compare_exchange(old_header, new_header, Ordering::AcqRel, Ordering::Acquire) else {return false; };

        // FIXME: Dealloc

        true
    }
}
