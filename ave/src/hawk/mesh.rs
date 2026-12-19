use std::sync;

use crate::{hawk::camera::shared::CameraShared, mlab::Vec4};

#[repr(C)]
#[derive(bytemuck::Pod, bytemuck::Zeroable, Clone, Copy)]
pub struct MeshUniform {
    albedo: Vec4,
    metallic: f32,
    roughness: f32,
    ior: f32,
    flags: u32,
}

pub struct Mesh {
    /// To release bind group slot on drop.
    pub camera_shared: sync::Weak<CameraShared>,
}
