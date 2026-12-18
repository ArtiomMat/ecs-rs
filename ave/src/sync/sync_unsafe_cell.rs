use crate::sync::UnsafeCell;

/// Wraps `UnsafeCell` and allows you to move and share it between threads.
///
/// - If `T` is `Sync` then `SyncUnsafeCell<T>` is `Sync`.
/// - If `T` is `Send` then `SyncUnsafeCell<T>` is `Send`.
///
/// This comes with greater responsibility and a bigger UB surface, because
/// now you need to uphold aliasing rules potentially between threads.
#[derive(Debug, Default)]
#[repr(transparent)]
pub struct SyncUnsafeCell<T>(UnsafeCell<T>);

unsafe impl<T> Sync for SyncUnsafeCell<T> where T: Sync {}

unsafe impl<T> Send for SyncUnsafeCell<T> where T: Send {}

impl<T> SyncUnsafeCell<T> {
    /// Note: Removed `const` because `loom` doesn't have it
    pub(crate) fn new(v: T) -> Self {
        Self(UnsafeCell::new(v))
    }

    #[inline(always)]
    pub(crate) fn with<R>(&self, f: impl FnOnce(*const T) -> R) -> R {
        self.0.with(f)
    }

    #[inline(always)]
    pub(crate) fn with_mut<R>(&self, f: impl FnOnce(*mut T) -> R) -> R {
        self.0.with_mut(f)
    }
}
