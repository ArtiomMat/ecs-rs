use crate::hawk::{GpuDevice, Object, camera::camera::RenderCommands};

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
        Self {
            gpu,
            commands,
            persist_lights: false,
        }
    }

    pub fn object(&mut self, object: &Object) {
        self.commands
            .solids
            .push(super::camera::SolidRenderCommand {
                mesh: object.mesh.clone(),
                transform: object.transform,
            });
    }

    // TODO: Idk if necessary
    /// Carry all lights added here to the next render.
    pub fn persist_lights(&mut self) {
        self.persist_lights = true;
    }
}
