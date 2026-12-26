use std::sync;

use bytemuck::Zeroable;

use crate::{
    amn,
    core::static_assert,
    hawk::{GpuDevice, agpu, camera::camera_shared::CameraShared},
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
    _pad0: [u8; agpu::MIN_UNIFORM_BUFFER_OFFSET_ALIGNMENT as usize - 32],
}
static_assert!(
    std::mem::size_of::<MeshUniform>()
        .is_multiple_of(agpu::MIN_UNIFORM_BUFFER_OFFSET_ALIGNMENT as usize),
    "Size of a uniform must be aligned to uniform buffer"
);

#[repr(C)]
#[derive(Debug, bytemuck::Pod, bytemuck::Zeroable, Clone, Copy)]
pub struct Vertex {
    position: Vec3,
    normal: Vec3,
    tangent: Vec3,
    uv: Vec2,
}

impl Vertex {
    pub const fn attributes() -> [wgpu::VertexAttribute; 4] {
        wgpu::vertex_attr_array![
            0 => Float32x3,
            1 => Float32x3,
            2 => Float32x3,
            3 => Float32x2,
        ]
    }
}

#[derive(Debug)]
pub struct Mesh {
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) vertex_array: agpu::Array<Vertex>,
    pub(super) index_array: agpu::Array<u32>,
    pub(super) uniform_genbit: GenBit,
    /// To release wgpu resources on drop.
    pub(super) camera_shared: sync::Weak<CameraShared>,
}

impl Drop for Mesh {
    fn drop(&mut self) {
        let Some(shared) = self.camera_shared.upgrade() else {
            return; // Nothing to do
        };
        let Ok(mut bitset) = shared.mesh_uniforms_bitset.lock() else {
            return; // Can't do our thing
        };
        _ = bitset.release(self.uniform_genbit);
    }
}

pub struct MeshParser {
    camera_shared: sync::Arc<CameraShared>,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl MeshParser {
    pub fn new(gpu: &GpuDevice) -> Self {
        Self {
            camera_shared: gpu.camera_shared().clone(),
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
        }
    }
}

impl amn::BasicParser for MeshParser {
    type Parsed = Mesh;

    fn parse(
        &self,
        r: &mut dyn std::io::prelude::BufRead,
    ) -> Result<Self::Parsed, amn::ParseError> {
        let mut gtlf_buffer = Vec::new();
        r.read_to_end(&mut gtlf_buffer)?;
        let gltf::Gltf { document, mut blob } = gltf::Gltf::from_slice(&gtlf_buffer)
            .map_err(|e| amn::ParseError::InvalidFormat(e.to_string()))?;

        // The glTF that RAVE supports must be completely self contained to
        // make a bit life easier in AID(Our archive format) contexts.
        //
        // This part is inspired a lot by gtlf/import.rs
        let mut buffers = Vec::new();
        for buffer in document.buffers() {
            let mut data = match buffer.source() {
                gltf::buffer::Source::Bin => blob
                    .take()
                    .ok_or(amn::ParseError::InvalidFormat("Missing blob".into()))?,
                gltf::buffer::Source::Uri(uri) => {
                    return Err(amn::ParseError::InvalidFormat(format!(
                        "URIs like {uri} are not allowed"
                    )));
                }
            };
            while data.len() % 4 != 0 {
                data.push(0);
            }
            buffers.push(data);
        }

        if document.meshes().len() > 1 {
            // TODO: Make parser aware of path.
            log::warn!("We ignore any glTF meshes other than the first");
        }

        let mesh = document
            .meshes()
            .next()
            .ok_or(amn::ParseError::InvalidFormat("No mesh".into()))?;

        if mesh.primitives().len() > 1 {
            // TODO: Make parser aware of path.
            log::warn!("We currently ignore any glTF meshes other than the first");
        }
        let primitive = mesh
            .primitives()
            .next()
            .ok_or(amn::ParseError::InvalidFormat("No primitive".into()))?;

        let reader = primitive.reader(|buf| Some(&buffers[buf.index()]));
        let vertex_array = agpu::Array::<Vertex>::create(
            &self.device,
            &agpu::ArrayDescriptor {
                label: None,
                len: primitive
                    .get(&gltf::Semantic::Positions)
                    .map(|accessor| accessor.count())
                    .ok_or(amn::ParseError::InvalidFormat("No poisitions".into()))?
                    as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );

        for (i, (((position, normal), tangent), uv)) in reader
            .read_positions()
            .ok_or(amn::ParseError::InvalidFormat("Missing positions".into()))?
            .zip(
                reader
                    .read_normals()
                    .ok_or(amn::ParseError::InvalidFormat("Missing positions".into()))?,
            )
            .zip(
                reader
                    .read_tangents()
                    .ok_or(amn::ParseError::InvalidFormat("Missing positions".into()))?,
            )
            .zip(
                reader
                    .read_tex_coords(0)
                    .ok_or(amn::ParseError::InvalidFormat("Missing positions".into()))?
                    .into_f32(),
            )
            .enumerate()
        {
            vertex_array.write(
                &self.queue,
                i as u64,
                &Vertex {
                    position: position.into(),
                    normal: normal.into(),
                    tangent: Vec3::from_slice(&tangent),
                    uv: uv.into(),
                },
            );
        }

        let indices = reader
            .read_indices()
            .ok_or(amn::ParseError::InvalidFormat("No indices".into()))?
            .into_u32();
        let index_array = agpu::Array::<u32>::create(
            &self.device,
            &agpu::ArrayDescriptor {
                label: None,
                len: indices.len() as u64,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        for (i, index) in indices.enumerate() {
            index_array.write(&self.queue, i as u64, &index);
        }

        let mut bitset = self.camera_shared.mesh_uniforms_bitset.lock().unwrap();
        let uniform_genbit = bitset.acquire().unwrap_or_else(|| {
            let new_len = self.camera_shared.mesh_uniforms.len() * 2;
            bitset.grow(new_len);
            self.camera_shared
                .mesh_uniforms
                .resize(&self.device, new_len);
            bitset.acquire().unwrap()
        });

        self.camera_shared.mesh_uniforms.write(
            &self.queue,
            uniform_genbit.index() as wgpu::BufferAddress,
            &MeshUniform {
                albedo: Vec4::new(1.0, 0.0, 1.0, 1.0),
                metallic: 1.0,
                roughness: 1.0,
                ior: 1.55,
                flags: 0,
                _pad0: Zeroable::zeroed(),
            },
        );

        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.camera_shared.mesh_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(
                    self.camera_shared
                        .mesh_uniforms
                        .buffer_binding(uniform_genbit.index() as wgpu::BufferAddress),
                ),
            }],
        });

        Ok(Mesh {
            bind_group,
            vertex_array: vertex_array,
            index_array: index_array,
            camera_shared: sync::Arc::downgrade(&self.camera_shared),
            uniform_genbit,
        })
    }
}
