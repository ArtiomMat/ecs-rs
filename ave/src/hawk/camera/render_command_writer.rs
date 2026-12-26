use bytemuck::Zeroable;

use crate::{hawk::{GpuDevice, Object, camera::camera::RenderCommands, object::ObjectUniform}, mlab::Mat4};

/// Actually all it does is it writes commands, actual rendering happens
/// when the camera object reads the deferred commands and executes the render
/// passes.
pub struct RenderCommandWriter<'gpu, 'camera> {
    pub(super) gpu: &'gpu GpuDevice,
    pub(super) commands: &'camera mut RenderCommands,
    pub(super) persist_lights: bool,
}

impl<'gpu, 'camera> RenderCommandWriter<'gpu, 'camera> {
    pub fn new(gpu: &'gpu GpuDevice, commands: &'camera mut RenderCommands) -> Self {
        commands.vp = commands.projection_mat.mul_mat4(&Mat4::from(commands.transform));

        Self {
            gpu,
            commands,
            persist_lights: false,
        }
    }

    pub fn object(&mut self, object: &Object) {
        self.gpu.camera_shared().object_uniforms.write(
            &self.gpu.queue,
            object.uniform_genbit.index() as wgpu::BufferAddress,
            &ObjectUniform {
                mvp: self.commands.vp.mul_mat4(&Mat4::from(object.transform)),
                _pad0: Zeroable::zeroed(),
            },
        );

        self.commands
            .objects
            .push(super::camera::ObjectRenderCommand {
                mesh: object.mesh.clone(),
                transform: object.transform,
                bind_group: object.bind_group.clone(),
                uniform_dynamic_offset: self
                    .gpu
                    .camera_shared()
                    .object_uniforms
                    .byte_offset_in_array(object.uniform_genbit.index() as wgpu::BufferAddress),
            });
    }

    // TODO: Idk if necessary
    /// Carry all lights added here to the next render.
    pub fn persist_lights(&mut self) {
        self.persist_lights = true;
    }
}
