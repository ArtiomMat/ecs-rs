use std::sync::Arc;

use crate::hawk::{Frame, GpuDevice, Object, camera_shared::CameraShared};

pub struct Renderer<'camera, 'gpu> {
    gpu: &'gpu GpuDevice,
    commands: &'camera mut RenderCommands,
    keep_lights: bool,
}

#[derive(Default)]
pub struct RenderCommands {
    solids: Vec<String>,
}

impl Renderer<'_, '_> {
    pub fn object(&mut self, object: &Object) {
        self.commands.solids.push("Hello".into());
    }

    // TODO: Idk if necessary
    /// Carry all lights added here to the next render.
    pub fn carry_lights(&mut self) {
        self.keep_lights = true;
    }
}

pub struct Camera {
    /// Lives here so that over time the `Renderer` causes 0 alloctions as
    /// the vectors inside keep growing and remain alive.
    render_commands: RenderCommands,
    shared: Arc<CameraShared>,
}

impl Camera {
    pub fn new(gpu: &GpuDevice) -> Self {
        Self {
            render_commands: Default::default(),
            shared: gpu.camera_shared(),
        }
    }

    /// Can be called multiple times, e.g. once for the world and once for view-models.
    pub fn render(&mut self, frame: &Frame, clear: bool, f: impl FnOnce(&mut Renderer)) {
        let gpu = frame.gpu;

        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::wgt::CommandEncoderDescriptor { label: None });

        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &frame.texture_view,
                    depth_slice: None, // required field in recent wgpu
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: if clear {
                            wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.1,
                                g: 0.0,
                                b: 0.0,
                                a: 1.0,
                            })
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            let mut renderer = Renderer {
                gpu,
                commands: &mut self.render_commands,
                keep_lights: false,
            };
            f(&mut renderer);
            let keep_lights = renderer.keep_lights;

            self.render_commands.solids.push("Hello2".into());
            self.render_commands.solids.clear();
            if !keep_lights {
                // TODO: self.render_commands.lights.clear()
            }
        }

        gpu.queue.submit([encoder.finish()]);
    }
}
