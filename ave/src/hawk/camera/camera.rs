use crate::sync::Arc;

use crate::{
    amn::Asset,
    hawk::{
        Frame, GpuDevice, Mesh, camera::render_command_writer::RenderCommandWriter,
        camera_shared::CameraShared,
    },
    mlab::{self, Mat4, Rigid3},
};

/// Similar to `Object` itself but optimized for the draw call.
pub struct ObjectCommand {
    pub(super) mesh: Asset<Mesh>,
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) uniform_dynamic_offset: u32,
}

#[derive(Default)]
pub struct RenderCommandsState {
    /// Transform of the camera
    pub(super) transform: Rigid3,
    /// Projection matrix
    pub(super) p_mat: Mat4,
    /// P x V result, updated in the command writer
    pub(super) vp_mat: Mat4,
    pub(super) objects_commands: Vec<ObjectCommand>,
}

pub struct Camera {
    /// Lives here so that over time the `Renderer` causes 0 alloctions as
    /// the vectors inside keep growing and remain alive.
    render_commands: RenderCommandsState,
    depth_texture: wgpu::Texture,
    depth_texture_view: wgpu::TextureView,
    shared: Arc<CameraShared>,
    projection_opts: ProjectionOptions,
}

#[derive(Debug, Clone, Copy)]
pub struct ProjectionOptions {
    /// In readians
    pub fov: f32,
    pub near: f32,
    pub far: f32,
}

#[profiling::all_functions]
impl Camera {
    fn create_depth_texture(gpu: &GpuDevice, size: [u32; 2]) -> (wgpu::Texture, wgpu::TextureView) {
        let depth_texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // TODO: Turn into constant
            format: wgpu::TextureFormat::Depth24Plus,
            usage: wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[wgpu::TextureFormat::Depth24Plus],
            texture_binding_view_dimension: None,
        });
        let depth_texture_view = depth_texture.create_view(&Default::default());
        (depth_texture, depth_texture_view)
    }

    pub fn new(gpu: &GpuDevice, opts: ProjectionOptions) -> Self {
        let (depth_texture, depth_texture_view) =
            Self::create_depth_texture(gpu, [gpu.config.width, gpu.config.height]);
        Self {
            render_commands: RenderCommandsState {
                objects_commands: Vec::new(),
                transform: Rigid3::IDENTITY,
                vp_mat: Mat4::IDENTITY,
                p_mat: mlab::perspective_matrix(
                    opts.fov,
                    gpu.config.width as f32 / gpu.config.height as f32,
                    opts.near,
                    opts.far,
                ),
            },
            shared: gpu.camera_shared().clone(),
            depth_texture,
            depth_texture_view,
            projection_opts: opts,
        }
    }

    fn render_to_pass(&self, pass: &mut wgpu::RenderPass) {
        pass.set_pipeline(&self.shared.solid_pipeline);

        for object in self.render_commands.objects_commands.iter() {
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

    pub fn resize(
        &mut self,
        gpu: &GpuDevice,
        size: [u32; 2],
        opts: impl Into<Option<ProjectionOptions>>,
    ) {
        let (depth_texture, depth_texture_view) = Self::create_depth_texture(gpu, size);
        self.depth_texture = depth_texture;
        self.depth_texture_view = depth_texture_view;

        let opts = opts.into().unwrap_or(self.projection_opts);
        self.render_commands.p_mat = mlab::perspective_matrix(
            opts.fov,
            gpu.config.width as f32 / gpu.config.height as f32,
            opts.near,
            opts.far,
        );
    }

    pub fn transform(&mut self, transform: Rigid3) {
        self.render_commands.transform = transform;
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
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_texture_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            let mut r_cmd = RenderCommandWriter::new(gpu, &mut self.render_commands);
            write_commands(&mut r_cmd);
            let keep_lights = r_cmd.persist_lights;

            self.render_to_pass(&mut pass);

            self.render_commands.objects_commands.clear();
            if !keep_lights {
                // TODO: self.render_commands.lights.clear()
            }
        }

        gpu.queue.submit([encoder.finish()]);
    }
}
