use std::marker::PhantomData;

use crate::sync::{self, Arc};

use crate::{
    amn::{parser::ParseError, storage::Storage, streamer::StreamError},
    mem::GenBit,
};

#[derive(thiserror::Error, Debug, Clone)]
pub enum Error {
    #[error("Still loading")]
    Loading,
    #[error("This asset lost its storage")]
    Orphan,
    #[error("Failed to stream: {0}")]
    Stream(StreamError),
    #[error("Failed to parse: {0}")]
    Parse(ParseError),
}

/// An asset is slightly similar [`sync::Weak<T>`] even though its
/// API and implementation details are very different.
///
/// It is weak, in the sense that if its loader dies so does its storage,
/// you can no longer read it and it is considered an "orphan" :(
///
/// That said, as long as you have an instance of it alive, then you have
/// the guarantee that its memory will remain stable in its storage.
pub struct Asset<T>
where
    T: Send + Sync + 'static,
{
    _phantom: PhantomData<fn() -> T>,
    pub(super) bit: GenBit,
    storage: sync::Weak<Storage<T>>,
}

impl<T> Asset<T>
where
    T: Send + Sync + 'static,
{
    pub(super) fn new(bit: GenBit, storage: &Arc<Storage<T>>) -> Self {
        Self {
            _phantom: PhantomData,
            bit,
            storage: Arc::downgrade(storage),
        }
    }

    pub fn get<'a>(&'a self) -> Result<&'a T, Error> {
        let storage = self.storage.upgrade().ok_or(Error::Orphan)?;
        let unsafe_slot = storage.get_unsafe_slot(self.bit).unwrap();

        // We use with_mut() to get 'static instead of 'storage liftime.
        unsafe_slot.with_mut(|ptr| {
            // SAFETY:
            // - As long as `self` is a live the reference count does not go down
            //   meaning that the pointer itself stays valid as long as we are.
            // - The returned reference must not outlive `self`, enforcing that
            //   now as long as it too lives, the pointer remains valid.
            // - At the time of handing the pointer no one else must mutate the asset.
            //   The only time it may be mutated is during eviction(after all assets
            //   pointing to it die).
            let slot = unsafe { ptr.as_ref_unchecked() }
                .as_ref()
                .expect("We are alive so it too must be Some");
            let state = slot.state.get().ok_or(Error::Loading)?;
            state.as_ref().map_err(|e| e.clone())
        })
    }

    /// # Deadlock
    ///
    /// Loader owning thread is safe.
    ///
    /// Parsers are only allowed to wait on sync-loaded assets(because loading
    /// will not be deferred into the worker queue).
    ///
    /// Otherwise if a parser waits on an async-loaded asset it will deadlock
    /// on single-worker setups, and trying your luck on multi-worker setups
    /// still invites deadlocks during saturation.
    pub fn wait<'a>(&'a self) -> Result<&'a T, Error> {
        let storage = self.storage.upgrade().ok_or(Error::Orphan)?;
        let unsafe_slot = storage.get_unsafe_slot(self.bit).unwrap();

        unsafe_slot.with_mut(|ptr| {
            // TODO: SAFETY
            // It's a bit different because we also need to explain why waiting
            // is safe with the asset holding on to the refcount until the wait is over
            // so the slot cannot be freed as we wait.
            let slot = unsafe { ptr.as_ref_unchecked() }
                .as_ref()
                .expect("We are alive so it too must be Some");
            let state = slot.state.wait();
            state.as_ref().map_err(|e| e.clone())
        })
    }
}

impl<T> Drop for Asset<T>
where
    T: Send + Sync + 'static,
{
    fn drop(&mut self) {
        if let Some(storage) = self.storage.upgrade() {
            _ = storage.decrement_refcount(self.bit);
        }
    }
}

impl<T> Clone for Asset<T>
where
    T: Send + Sync + 'static,
{
    /// If the storage is still alive the reference count is incremented.
    /// Otherwise if it isn't then
    fn clone(&self) -> Self {
        // TODO: Figure out if it keeps the invariant.
        //       I wonder about whether ABA-style issues are possible here
        //       or just if in general the invariant can be broken due to scheduling.
        if let Some(storage) = self.storage.upgrade() {
            _ = storage.increment_refcount(self.bit);
        }

        Self {
            _phantom: PhantomData,
            bit: self.bit,
            storage: self.storage.clone(),
        }
    }
}
