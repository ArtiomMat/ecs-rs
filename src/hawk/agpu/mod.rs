//! WGSL code and helpers for wgpu development.

pub use stable_buffer::StableBuffer;
pub use array::{Array, ArrayDescriptor};
pub use stable_array::StableArray;

mod stable_buffer;
mod stable_array;
mod array;
