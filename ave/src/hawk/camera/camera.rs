use std::sync::Arc;

use crate::{
    amn::Asset,
    hawk::{
        Frame, GpuDevice, Mesh, Object, camera::render_command_writer::RenderCommandWriter,
        camera_shared::CameraShared,
    },
    mlab::{self, Mat4, Rigid3},
};

pub struct SolidRenderCommand {
    pub(super) mesh: Asset<Mesh>,
    pub(super) transform: Rigid3,
}

#[derive(Default)]
pub struct RenderCommands {
    pub(super) solids: Vec<SolidRenderCommand>,
}

pub struct Camera {
    /// Lives here so that over time the `Renderer` causes 0 alloctions as
    /// the vectors inside keep growing and remain alive.
    render_commands: RenderCommands,
    shared: Arc<CameraShared>,
    transform: Rigid3,
    // pub fov: f32,
    view_matrix: Mat4,
}

impl Camera {
    pub fn new(gpu: &GpuDevice) -> Self {
        Self {
            render_commands: Default::default(),
            shared: gpu.camera_shared(),
            transform: Rigid3::IDENTITY,
            view_matrix: mlab::perspective_matrix(100.0, 1.0, 0.001, 1000.0),
        }
    }

    fn render_to_pass(&self, pass: &mut wgpu::RenderPass) {
        pass.set_pipeline(&self.shared.solid_pipeline);
        // pass.set_bind_group(0, );
        for solid in self.render_commands.solids.iter() {
            let Ok(mesh) = solid.mesh.get() else {
                continue;
            };
            pass.set_vertex_buffer(0, mesh.vertex_array.buffer().slice(..));
            pass.set_index_buffer(
                mesh.index_array.buffer().slice(..),
                wgpu::IndexFormat::Uint32,
            );
            pass.draw_indexed(0..(mesh.index_array.len() as u32), 0, 0..1);
        }
    }

    /// Can be called multiple times, e.g. once for the world and once for view-models.
    pub fn render(
        &mut self,
        frame: &Frame,
        clear: bool,
        write_commands: impl FnOnce(&mut RenderCommandWriter),
    ) {
        let gpu = frame.gpu;

        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Camera"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &frame.texture_view,
                    depth_slice: None, // required field in recent wgpu
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: if clear {
                            wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.0,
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

            let mut r_cmd = RenderCommandWriter::new(gpu, &mut self.render_commands);
            write_commands(&mut r_cmd);
            let keep_lights = r_cmd.persist_lights;

            self.render_to_pass(&mut pass);

            self.render_commands.solids.clear();
            if !keep_lights {
                // TODO: self.render_commands.lights.clear()
            }
        }

        gpu.queue.submit([encoder.finish()]);
    }
}
