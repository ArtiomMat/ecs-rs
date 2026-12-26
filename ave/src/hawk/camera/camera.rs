use std::sync::Arc;

use crate::{
    amn::Asset,
    hawk::{
        Frame, GpuDevice, Mesh, camera::render_command_writer::RenderCommandWriter,
        camera_shared::CameraShared,
    },
    mlab::{self, Mat4, Rigid3},
};

pub struct ObjectRenderCommand {
    pub(super) mesh: Asset<Mesh>,
    pub(super) transform: Rigid3,
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) uniform_dynamic_offset: u32,
}

#[derive(Default)]
pub struct RenderCommands {
    pub(super) transform: Rigid3,
    pub(super) projection_mat: Mat4,
    pub(super) vp: Mat4,
    pub(super) objects: Vec<ObjectRenderCommand>,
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
            render_commands: RenderCommands{
                objects: Vec::new(),
                transform: Rigid3::IDENTITY,
                vp: Mat4::IDENTITY,
                projection_mat: mlab::perspective_matrix(100.0f32.to_radians(), 1.0, 0.001, 1000.0),
            },
            shared: gpu.camera_shared().clone(),
        }
    }

    fn render_to_pass(&self, pass: &mut wgpu::RenderPass) {
        pass.set_pipeline(&self.shared.solid_pipeline);

        for object in self.render_commands.objects.iter() {
            let Ok(mesh) = object.mesh.get() else {
                continue;
            };

            pass.set_bind_group(0, &object.bind_group, &[object.uniform_dynamic_offset]);
            pass.set_bind_group(
                1,
                &mesh.bind_group,
                &[self
                    .shared
                    .mesh_uniforms
                    .byte_offset_in_array(mesh.uniform_genbit.index() as wgpu::BufferAddress)
                    as u32],
            );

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

            self.render_commands.objects.clear();
            if !keep_lights {
                // TODO: self.render_commands.lights.clear()
            }
        }

        gpu.queue.submit([encoder.finish()]);
    }
}
