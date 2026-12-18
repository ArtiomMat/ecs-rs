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
        self.gpu.queue.present(self.texture);
    }
}
