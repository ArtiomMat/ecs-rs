//! All concurrency primitives and data-structures AVE should be
//! consumed from here.
//!
//! It provides drop-in types for:
//! - Loom tests.
//! - Shuttle tests.
//! - Regular STD game when no config is enabled.

#[cfg(all(loom, shuttle))]
compile_error!("Can't have cfg(loom) and cfg(shuttle) enabled in the same time");

#[cfg(loom)]
pub use loom::{
    hint,
    sync::{Arc, Condvar, Mutex, MutexGuard, RwLock},
    thread,
};

#[cfg(shuttle)]
pub use shuttle::{
    hint,
    sync::{Arc, Condvar, Mutex, MutexGuard, RwLock},
    thread,
};

#[cfg(not(any(loom, shuttle)))]
pub use std::{
    hint,
    sync::{Arc, Condvar, Mutex, MutexGuard, RwLock, OnceLock},
    thread,
};

pub use sync_unsafe_cell::SyncUnsafeCell;
pub use sync_vec::SyncVec;
pub use unsafe_cell::UnsafeCell;

pub mod sync_unsafe_cell;
pub mod sync_vec;
pub mod unsafe_cell;

pub mod atomic;
