use std::sync;

use crate::{
    amn,
    hawk::{GpuDevice, agpu, camera::shared::CameraShared},
    mem::GenBit,
    mlab::{Vec2, Vec3, Vec4},
};

#[repr(C)]
#[derive(bytemuck::Pod, bytemuck::Zeroable, Clone, Copy)]
pub struct MeshUniform {
    albedo: Vec4,
    metallic: f32,
    roughness: f32,
    ior: f32,
    flags: u32,
}

#[repr(C)]
#[derive(bytemuck::Pod, bytemuck::Zeroable, Clone, Copy)]
pub struct Vertex {
    pos: Vec3,
    normal: Vec3,
    bitangent: Vec3,
    uv: Vec2,
}

pub struct Mesh {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    uniform_genbit: GenBit,
    /// To release wgpu resources on drop.
    camera_shared: sync::Weak<CameraShared>,
}

pub struct MeshParser {
    camera_shared: sync::Arc<CameraShared>,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl amn::Parser for MeshParser {
    type Parsed = Mesh;

    fn parse(
        &self,
        r: &mut dyn std::io::prelude::BufRead,
    ) -> Result<Self::Parsed, amn::ParseError> {
        let vertex_array = agpu::Array::<Vertex>::create(
            &self.device,
            &agpu::ArrayDescriptor {
                label: None,
                len: 67,
                usage: wgpu::BufferUsages::VERTEX,
                mapped_at_creation: false,
            },
        );

        todo!()
    }
}
