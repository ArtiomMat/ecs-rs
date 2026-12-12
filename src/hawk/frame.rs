use crate::hawk::GpuDevice;

/// Contains information
pub struct Frame<'r> {
    pub(super) gpu: &'r GpuDevice,
    pub(super) texture: wgpu::SurfaceTexture,
    pub(super) texture_view: wgpu::TextureView,
}

impl<'r> Frame<'r> {
    pub(super) fn new(gpu: &'r GpuDevice, texture: wgpu::SurfaceTexture) -> Self {
        let texture_view = texture
            .texture
            .create_view(&Default::default())
            .into();
        Self {
            gpu,
            texture,
            texture_view,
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
                    view: &self.texture_view,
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

        self.gpu.queue.submit([encoder.finish()]);
        self.gpu.queue.present(self.texture);
    }
}
