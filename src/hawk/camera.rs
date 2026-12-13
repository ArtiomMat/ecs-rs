use crate::hawk::{Frame, GpuDevice};

pub struct Camera {
}

impl Camera {
    pub fn render(&self, frame: &Frame) {
        let gpu = frame.gpu;
        let camera_shared = gpu.camera_shared();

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

        gpu.queue.submit([encoder.finish()]);
    }
}
