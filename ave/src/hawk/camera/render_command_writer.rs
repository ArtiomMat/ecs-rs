use bytemuck::Zeroable;

use crate::{hawk::{GpuDevice, Object, camera::camera::RenderCommandsState, object::ObjectUniform}, mlab::Mat4};

/// A game-facing API for writing draw commands. Rendering still happens by whoever made it.
///
/// It still does the heavy lifting of preparing everything so that the actual renderer doesn't
/// have to do much work.
pub struct RenderCommandWriter<'gpu, 'camera> {
    pub(super) gpu: &'gpu GpuDevice,
    pub(super) commands: &'camera mut RenderCommandsState,
    pub(super) persist_lights: bool,
}

impl<'gpu, 'camera> RenderCommandWriter<'gpu, 'camera> {
    pub fn new(gpu: &'gpu GpuDevice, commands: &'camera mut RenderCommandsState) -> Self {
        commands.vp_mat = commands.p_mat.mul_mat4(&Mat4::from(commands.transform).transpose());

        Self {
            gpu,
            commands,
            persist_lights: false,
        }
    }

    pub fn object(&mut self, object: &Object) {
        // TODO: Cull

        // Write into the object uniform
        self.gpu.camera_shared().object_uniforms.write(
            &self.gpu.queue,
            object.uniform_genbit.index() as wgpu::BufferAddress,
            &ObjectUniform {
                mvp: self.commands.vp_mat.mul_mat4(&Mat4::from(object.transform)),
                _pad0: Zeroable::zeroed(),
            },
        );

        // Append the object into its commands buffer
        self.commands
            .objects_commands
            .push(super::camera::ObjectCommand {
                mesh: object.mesh.clone(),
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
