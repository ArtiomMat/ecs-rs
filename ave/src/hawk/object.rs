use std::{ops::Div, sync};

use bytemuck::Zeroable;

use crate::{
    amn::Asset,
    core::static_assert,
    hawk::{GpuDevice, Mesh, agpu, camera_shared::CameraShared},
    mem::GenBit,
    mlab::{self, Rigid3},
};

#[repr(C)]
#[derive(bytemuck::Pod, bytemuck::Zeroable, Clone, Copy)]
pub struct ObjectUniform {
    pub mvp: mlab::Mat4,
    pub _pad0: [u8; agpu::MIN_UNIFORM_BUFFER_OFFSET_ALIGNMENT as usize - 64],
}
static_assert!(
    std::mem::size_of::<ObjectUniform>()
        .is_multiple_of(agpu::MIN_UNIFORM_BUFFER_OFFSET_ALIGNMENT as usize),
    "Size of a uniform must be aligned to uniform buffer"
);

pub struct Object {
    pub mesh: Asset<Mesh>,
    pub transform: Rigid3,
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) uniform_genbit: GenBit,
    /// To release wgpu resources on drop.
    camera_shared: sync::Weak<CameraShared>,
}

impl Drop for Object {
    fn drop(&mut self) {
        let Some(shared) = self.camera_shared.upgrade() else {
            return;
        };
        let Ok(mut bitset) = shared.object_uniforms_bitset.lock() else {
            return;
        };
        _ = bitset.release(self.uniform_genbit);
    }
}

impl Object {
    pub fn new(gpu: &GpuDevice, mesh: Asset<Mesh>) -> Self {
        let camera_shared = gpu.camera_shared();
        let mut bitset = camera_shared.object_uniforms_bitset.lock().unwrap();
        let uniform_genbit = bitset.acquire().unwrap_or_else(|| {
            let new_len = camera_shared.object_uniforms.len() * 2;
            bitset.grow(new_len);
            camera_shared.object_uniforms.resize(&gpu.device, new_len);
            bitset.acquire().unwrap()
        });

        camera_shared.object_uniforms.write(
            &gpu.queue,
            uniform_genbit.index() as wgpu::BufferAddress,
            &ObjectUniform {
                mvp: mlab::Mat4::IDENTITY,
                _pad0: Zeroable::zeroed(),
            },
        );

        let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &camera_shared.object_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(
                    camera_shared
                        .object_uniforms
                        .buffer_binding(uniform_genbit.index() as wgpu::BufferAddress),
                ),
            }],
        });

        Self {
            mesh,
            transform: Rigid3::IDENTITY,
            camera_shared: sync::Arc::downgrade(&gpu.camera_shared()),
            uniform_genbit,
            bind_group,
        }
    }
}
