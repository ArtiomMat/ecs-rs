use std::{
    any::TypeId,
    marker::PhantomData,
    sync::{self, Arc, RwLock},
};

use crate::{
    amn::{loader::SharedLoader, parser::ParseError, storage::Storage, streamer::StreamError},
    mem::gen_bit_set::GenBit,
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

/// An asset is a wrapper for
pub struct Asset<T>
where
    T: Send + Sync + 'static,
{
    _phantom: PhantomData<fn() -> T>,
    bit: usize,
    storage: sync::Weak<Storage<T>>,
}

#[derive(Debug)]
pub struct AnyAsset {
    pub type_id: TypeId,
    pub bit: usize,
}

impl<T> Drop for Asset<T>
where
    T: Send + Sync + 'static,
{
    fn drop(&mut self) {
        if let Some(storage) = self.storage.upgrade() {
            storage.deref(self.bit);
        }
    }
}

impl<T> Asset<T>
where
    T: Send + Sync + 'static,
{
    pub(super) fn new(bit: usize, storage: &Arc<Storage<T>>) -> Self {
        Self {
            _phantom: PhantomData,
            bit,
            storage: Arc::downgrade(storage),
        }
    }
}

impl<T> Asset<T>
where
    T: Send + Sync + 'static,
{
    pub fn as_any(&self) -> AnyAsset {
        AnyAsset {
            type_id: TypeId::of::<T>(),
            bit: self.bit,
        }
    }

    pub fn get<'a>(&'a self) -> Result<&'a T, Error> {
        let storage = self.storage.upgrade().ok_or(Error::Orphan)?;
        let unsafe_slot = storage.get_unsafe_slot(self.bit).unwrap();
        // We use raw_get() to get 'static instead of 'storage liftime.
        //
        // SAFETY:
        // - As long as `self` is a live the reference count does not go down
        //   meaning that the pointer itself stays valid as long as we are.
        // - The returned reference must not outlive `self`, enforcing that
        //   now as long as it too lives, the pointer remains valid.
        // - At the time of handing the pointer no one else must mutate the asset.
        //   The only time it may be mutated is during eviction(after all assets
        //   pointing to it die).
        let slot = unsafe { unsafe_slot.raw_get().as_ref_unchecked() }
            .as_ref()
            .expect("We are alive so it too must be Some");
        let state = slot.state.get().ok_or(Error::Loading)?;
        state.as_ref().map_err(|e| e.clone())
    }

    pub fn wait<'a>(&'a self) -> Result<&'a T, Error> {
        let storage = self.storage.upgrade().ok_or(Error::Orphan)?;
        let unsafe_slot = storage.get_unsafe_slot(self.bit).unwrap();
        // TODO: SAFETY
        // It's a bit different because we also need to explain why waiting
        // is safe with the asset holding on to the refcount until the wait is over
        // so the slot cannot be freed as we wait.
        let slot = unsafe { unsafe_slot.raw_get().as_ref_unchecked() }
            .as_ref()
            .expect("We are alive so it too must be Some");
        let state = slot.state.wait();
        state.as_ref().map_err(|e| e.clone())
    }
}
