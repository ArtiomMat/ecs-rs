//! # Sync
//!
//! All concurrency primitives and data-structures AVE should be
//! consumed from here.
//!
//! It provides drop-in types for:
//! - Loom tests.
//! - Shuttle tests.
//! - Regular STD game when no config is enabled.

#[cfg(all(loom, shuttle))]
compile_error!("Can't have cfg(ave_loom) and cfg(ave_shuttle) enabled in the same time");

#[cfg(ave_loom)]
pub use loom::{
    hint,
    sync::{Arc, Condvar, Mutex, MutexGuard, RwLock},
    thread,
};

#[cfg(ave_shuttle)]
pub use shuttle::{
    hint,
    sync::{Arc, Condvar, Mutex, MutexGuard, RwLock},
    thread,
};

#[cfg(not(any(ave_loom, ave_shuttle)))]
pub use std::{
    hint,
    sync::{Arc, Condvar, Mutex, MutexGuard, RwLock},
    thread,
};

pub use once_lock::OnceLock;
pub use sync_unsafe_cell::SyncUnsafeCell;
pub use sync_vec::SyncVec;
pub use unsafe_cell::UnsafeCell;

pub mod sync_unsafe_cell;
pub mod sync_vec;
pub mod unsafe_cell;

pub mod atomic;

mod once_lock;

/// Use this when you test any code that uses primitives from this module.
///
/// It calls `f()` with [`loom::model`] or [`shuttle::check_random`].
///
/// `_iterations` is ignored unless we use [`shuttle`].
fn model(_iterations: usize, f: impl Fn() + Sync + Send + 'static) {
    #[cfg(ave_loom)]
    loom::model(f);
    #[cfg(ave_shuttle)]
    shuttle::check_random(f, _iterations);
    #[cfg(not(ave_loom))]
    f();
}
