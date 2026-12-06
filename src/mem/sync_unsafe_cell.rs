use std::cell::UnsafeCell;

/// Wraps `UnsafeCell` and allows you to move and share it between threads.
///
/// - If `T` is `Sync` then `SyncUnsafeCell<T>` is `Sync`.
/// - If `T` is `Send` then `SyncUnsafeCell<T>` is `Send`.
///
/// This comes with greater responsibility and a bigger UB surface, because
/// now you need to uphold aliasing rules potentially between threads.
#[derive(Default)]
pub struct SyncUnsafeCell<T>(UnsafeCell<T>);

unsafe impl<T> Sync for SyncUnsafeCell<T> where T: Sync {}

unsafe impl<T> Send for SyncUnsafeCell<T> where T: Send {}

impl<T> SyncUnsafeCell<T> {
    pub unsafe fn get(&self) -> &T {
        unsafe { self.0.get().as_ref_unchecked() }
    }

    pub unsafe fn get_mut(&self) -> &mut T {
        unsafe { self.0.get().as_mut_unchecked() }
    }

    /// # Safety
    /// This function is safe by itself but you need to understand the implications.
    ///
    /// First read [`UnsafeCell::raw_get`].
    pub fn raw_get(&self) -> *mut T {
        self.0.get()
    }
}
