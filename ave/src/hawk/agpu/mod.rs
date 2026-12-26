//! WGSL code and helpers for wgpu development.

pub use array::{Array, ArrayDescriptor};
pub use stable_array::StableArray;
#[deprecated(note = "In favor of StableArray<T>")]
pub use stable_buffer::StableBuffer;

pub use consts::*;

pub mod consts;
mod array;
mod stable_array;
mod stable_buffer;
