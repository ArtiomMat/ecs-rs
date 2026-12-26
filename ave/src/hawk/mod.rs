//! # Hawk
//!
//! Hawk is AVE's rendering engine built on top of Vulkan 1.3.

pub use frame::Frame;
pub use gpu_device::GpuDevice;
pub use color::F32Color;
pub use mesh::Mesh;
pub use object::Object;
pub use camera::camera::{Camera, ProjectionOptions};

use camera::camera_shared;

pub mod color;
pub mod frame;
pub mod gpu_device;
pub mod camera;
pub mod mesh;
pub mod object;

mod agpu;
