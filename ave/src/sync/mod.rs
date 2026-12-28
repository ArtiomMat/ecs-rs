//! # Sync
//!
//! All concurrency primitives and data-structures AVE should be
//! consumed from here.
//!
//! It provides drop-in types for:
//! - Loom tests.
//! - Shuttle tests.
//! - Regular STD game when no config is enabled.

#[cfg(all(feature = "loom", feature = "shuttle"))]
compile_error!("Can't have cfg(ave_loom) and cfg(ave_shuttle) enabled in the same time");

#[cfg(feature = "loom")]
pub use loom::{
    hint,
    sync::{Condvar, Mutex, MutexGuard, RwLock, mpsc},
    thread,
};

#[cfg(feature = "shuttle")]
pub use shuttle::{
    hint,
    sync::{Condvar, Mutex, MutexGuard, RwLock, mpsc},
    thread,
};

#[cfg(not(any(feature = "loom", feature = "shuttle")))]
pub use std::{
    hint,
    sync::{Condvar, Mutex, MutexGuard, RwLock, mpsc},
    thread,
};

pub use arc_weak::{Arc, Weak};
pub use concurrent_vec::ConcurrentVec;
pub use once_lock::OnceLock;
pub use sync_unsafe_cell::SyncUnsafeCell;
pub use unsafe_cell::UnsafeCell;

pub mod concurrent_vec;
pub mod sync_unsafe_cell;
pub mod unsafe_cell;

pub mod atomic;

mod arc_weak;
mod once_lock;

/// Use this when you test any code that uses primitives from this module.
///
/// It calls `f()` with [`loom::model`] or [`shuttle::check_random`].
///
/// `_iterations` is ignored unless we use [`shuttle`].
pub fn model(_iterations: usize, f: impl Fn() + Sync + Send + 'static) {
    #[cfg(feature = "loom")]
    loom::model(f);
    #[cfg(feature = "shuttle")]
    shuttle::check_random(f, _iterations);
    #[cfg(not(any(feature = "loom", feature = "shuttle")))]
    f();
}

pub fn model_seed(seed: u64, _iterations: usize, f: impl Fn() + Sync + Send + 'static) {
    #[cfg(feature = "loom")]
    loom::model(f);
    #[cfg(feature = "shuttle")]
    shuttle::check_random_with_seed(f, seed, _iterations);
    #[cfg(not(any(feature = "loom", feature = "shuttle")))]
    f();
}

pub fn replay(str: &str, f: impl Fn() + Sync + Send + 'static) {
    #[cfg(feature = "loom")]
    loom::model(f);
    #[cfg(feature = "shuttle")]
    shuttle::replay(f, str);
    #[cfg(not(any(feature = "loom", feature = "shuttle")))]
    f();
}
