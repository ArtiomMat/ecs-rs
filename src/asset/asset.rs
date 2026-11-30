use std::{any::TypeId, marker::PhantomData, sync::{self, Arc, RwLock}};

use crate::{asset::loader::SharedLoader, mem::gen_bit_set::GenBit};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Failed to stream")]
    Stream,
    #[error("Failed to parse")]
    Parse,
}

enum State<T> {
    /// Initial state, still loading.
    Loading,
    /// Loaded, can be accessed.
    Loaded(T),
    /// There was an error loading it.
    Error(Error),
}

type ArcLock<T> = Arc<RwLock<State<T>>>;

pub struct AnyAsset {
    type_id: TypeId,
    gen_bit: GenBit,
}

/// An asset is a wrapper for
pub struct Asset<T> {
    _phantom: PhantomData<fn() -> T>,
    gen_bit: GenBit,
    shared: sync::Weak<SharedLoader>,
}

impl<T> Asset<T> {
    pub fn new(gen_bit: GenBit, shared: &Arc<SharedLoader>) -> Self {
        Self {
            _phantom: PhantomData,
            gen_bit,
            shared: Arc::downgrade(shared),
        }
    }
}

impl<T> Asset<T> where T: 'static {
    pub fn as_any(&self) -> AnyAsset {
        AnyAsset {
            type_id: TypeId::of::<T>(),
            gen_bit: self.gen_bit,
        }
    }
}
