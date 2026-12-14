use crate::{amn::Asset, hawk::Mesh, mlab::{self, Rigid3}};

#[repr(C)]
#[derive(bytemuck::Pod, bytemuck::Zeroable, Clone, Copy)]
pub struct ObjectUniform {
    mvp: mlab::Mat4,
}

pub struct Object {
    pub mesh: Asset<Mesh>,
    pub transform: Rigid3,
}
