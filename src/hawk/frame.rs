use smallvec::SmallVec;

use crate::hawk::GpuDevice;

/// Contains information
pub struct Frame<'r> {
    pub(super) gpu: &'r GpuDevice,
    pub(super) command_buffers: SmallVec<[wgpu::CommandBuffer; 4]>,
    pub(super) surface_texture: wgpu::SurfaceTexture,
    pub(super) surface_texture_view: wgpu::TextureView,
}

impl<'r> Frame<'r> {
    pub(super) fn new(gpu: &'r GpuDevice, surface_texture: wgpu::SurfaceTexture) -> Self {
        let surface_texture_view = surface_texture
            .texture
            .create_view(&Default::default())
            .into();
        Self {
            gpu,
            command_buffers: SmallVec::new(),
            surface_texture,
            surface_texture_view,
        }
    }

    pub fn end(self) {
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::wgt::CommandEncoderDescriptor { label: None });

        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.surface_texture_view,
                    depth_slice: None, // required field in recent wgpu
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.1,
                            g: 0.2,
                            b: 0.3,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        } // pass dropped here, which ends it

        self.gpu.queue.submit(std::iter::once(encoder.finish()));
        self.gpu.queue.present(self.surface_texture);
    }
}
