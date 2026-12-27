//! Loom doesn't support Weak, no need either we just panic when these features are used.

#[cfg(not(feature = "loom"))]
pub use std::sync::{Arc, Weak};

#[cfg(feature = "loom")]
pub use mock::{Arc, Weak};

#[cfg(feature = "loom")]
mod mock {
    use std::{
        borrow::Borrow,
        fmt,
        hash::{Hash, Hasher},
        marker::PhantomData,
        ops::Deref,
    };

    /// `loom::sync::Arc` with the `Weak` related API added as panics.
    pub struct Arc<T: ?Sized>(loom::sync::Arc<T>);

    impl<T> Arc<T> {
        #[track_caller]
        pub fn new(value: T) -> Self {
            Self(loom::sync::Arc::new(value))
        }

        #[track_caller]
        pub fn try_unwrap(this: Self) -> Result<T, Self> {
            loom::sync::Arc::try_unwrap(this.0).map_err(Self)
        }
    }

    impl<T: ?Sized> Arc<T> {
        /// Use this for unsized `T`, e.g. `Arc<dyn Trait>`.
        #[track_caller]
        pub fn from_std(value: std::sync::Arc<T>) -> Self {
            Self(loom::sync::Arc::from_std(value))
        }

        #[track_caller]
        pub fn downgrade(_this: &Self) -> Weak<T> {
            panic!("Arc::downgrade is not supported under Loom")
        }

        #[track_caller]
        pub fn weak_count(_this: &Self) -> usize {
            panic!("Arc::weak_count is not supported under Loom")
        }

        #[track_caller]
        pub fn strong_count(this: &Self) -> usize {
            loom::sync::Arc::strong_count(&this.0)
        }

        #[track_caller]
        pub fn get_mut(this: &mut Self) -> Option<&mut T> {
            loom::sync::Arc::get_mut(&mut this.0)
        }

        pub fn ptr_eq(this: &Self, other: &Self) -> bool {
            loom::sync::Arc::ptr_eq(&this.0, &other.0)
        }

        pub fn as_ptr(this: &Self) -> *const T {
            loom::sync::Arc::as_ptr(&this.0)
        }

        pub fn into_raw(this: Self) -> *const T {
            loom::sync::Arc::into_raw(this.0)
        }

        /// # Safety
        /// Same contract as [`std::sync::Arc::from_raw`].
        #[track_caller]
        pub unsafe fn from_raw(ptr: *const T) -> Self {
            Self(unsafe { loom::sync::Arc::from_raw(ptr) })
        }
    }

    impl<T: ?Sized> Clone for Arc<T> {
        #[track_caller]
        fn clone(&self) -> Self {
            Self(self.0.clone())
        }
    }

    impl<T: ?Sized> Deref for Arc<T> {
        type Target = T;
        fn deref(&self) -> &T {
            &self.0
        }
    }

    impl<T: ?Sized> AsRef<T> for Arc<T> {
        fn as_ref(&self) -> &T {
            self
        }
    }

    impl<T: ?Sized> Borrow<T> for Arc<T> {
        fn borrow(&self) -> &T {
            self
        }
    }

    impl<T: Default> Default for Arc<T> {
        #[track_caller]
        fn default() -> Self {
            Self::new(T::default())
        }
    }

    impl<T> From<T> for Arc<T> {
        #[track_caller]
        fn from(value: T) -> Self {
            Self::new(value)
        }
    }

    impl<T: ?Sized + fmt::Debug> fmt::Debug for Arc<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            (**self).fmt(f)
        }
    }

    impl<T: ?Sized + fmt::Display> fmt::Display for Arc<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            (**self).fmt(f)
        }
    }

    impl<T: ?Sized + PartialEq> PartialEq for Arc<T> {
        fn eq(&self, other: &Self) -> bool {
            **self == **other
        }
    }

    impl<T: ?Sized + Eq> Eq for Arc<T> {}

    impl<T: ?Sized + PartialOrd> PartialOrd for Arc<T> {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            (**self).partial_cmp(&**other)
        }
    }

    impl<T: ?Sized + Ord> Ord for Arc<T> {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            (**self).cmp(&**other)
        }
    }

    impl<T: ?Sized + Hash> Hash for Arc<T> {
        fn hash<H: Hasher>(&self, state: &mut H) {
            (**self).hash(state)
        }
    }

    /// Only exists so code naming `Weak` compiles. Every operation panics.
    /// `PhantomData` gives it the same `Send`/`Sync` bounds as std's.
    pub struct Weak<T: ?Sized>(PhantomData<std::sync::Weak<T>>);

    impl<T> Weak<T> {
        #[track_caller]
        pub fn new() -> Self {
            panic!("Weak::new is not supported under Loom")
        }
    }

    impl<T: ?Sized> Weak<T> {
        #[track_caller]
        pub fn upgrade(&self) -> Option<Arc<T>> {
            panic!("Weak::upgrade is not supported under Loom")
        }

        #[track_caller]
        pub fn strong_count(&self) -> usize {
            panic!("Weak::strong_count is not supported under Loom")
        }

        #[track_caller]
        pub fn weak_count(&self) -> usize {
            panic!("Weak::weak_count is not supported under Loom")
        }

        #[track_caller]
        pub fn ptr_eq(&self, _other: &Self) -> bool {
            panic!("Weak::ptr_eq is not supported under Loom")
        }
    }

    impl<T: ?Sized> Clone for Weak<T> {
        #[track_caller]
        fn clone(&self) -> Self {
            panic!("Weak::clone is not supported under Loom")
        }
    }

    impl<T> Default for Weak<T> {
        #[track_caller]
        fn default() -> Self {
            Self::new()
        }
    }

    impl<T: ?Sized> fmt::Debug for Weak<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("(Weak)")
        }
    }
}
