use std::sync;

use crate::{amn::Asset, hawk::{Mesh, camera_shared::CameraShared}, mem::GenBit, mlab::{self, Rigid3}};

#[repr(C)]
#[derive(bytemuck::Pod, bytemuck::Zeroable, Clone, Copy)]
pub struct ObjectUniform {
    mvp: mlab::Mat4,
}

pub struct Object {
    pub mesh: Asset<Mesh>,
    pub transform: Rigid3,
    uniform_genbit: GenBit,
    /// To release wgpu resources on drop.
    camera_shared: sync::Weak<CameraShared>,
}
