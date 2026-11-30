use std::{
    any::TypeId,
    marker::PhantomData,
    sync::{self, Arc, RwLock},
};

use crate::{
    asset::{loader::SharedLoader, parser::ParseError, storage::Storage, streamer::StreamError},
    mem::gen_bit_set::GenBit,
};

#[derive(thiserror::Error, Debug)]
pub enum LoadError {
    #[error("Still loading")]
    Loading,
    #[error("Failed to stream: {0}")]
    Streamer(StreamError),
    #[error("Failed to parse: {0}")]
    Parser(ParseError),
}

/// An asset is a wrapper for
pub struct Asset<T>
where
    T: Send + Sync + 'static,
{
    _phantom: PhantomData<fn() -> T>,
    gen_bit: GenBit,
    shared: sync::Weak<SharedLoader>,
}

#[derive(Debug)]
pub struct AnyAsset {
    pub type_id: TypeId,
    pub gen_bit: GenBit,
}

impl<T> Drop for Asset<T>
where
    T: Send + Sync + 'static,
{
    fn drop(&mut self) {
        if let Some(shared) = self.shared.upgrade() {
            shared.with_storage_mut(|storage: &mut Storage<T>| {
                storage.deref(self.gen_bit);
            });
        }
    }
}

impl<T> Asset<T>
where
    T: Send + Sync + 'static,
{
    pub(super) fn new(gen_bit: GenBit, shared: &Arc<SharedLoader>) -> Self {
        Self {
            _phantom: PhantomData,
            gen_bit,
            shared: Arc::downgrade(shared),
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
            gen_bit: self.gen_bit,
        }
    }
}
