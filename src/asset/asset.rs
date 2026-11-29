use std::{any::TypeId, marker::PhantomData, sync::{Arc, RwLock}};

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
    _phantom: Arc<fn() -> T>,
    gen_bit: GenBit,
    shared: Arc<SharedLoader>,
}

impl<T> Asset<T> {

}
