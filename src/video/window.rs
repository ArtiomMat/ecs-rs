use std::sync::Arc;
use thiserror::Error;
use wgpu::rwh;

#[derive(Error, Debug)]
pub enum Error {
    #[error("winit OS error {0}")]
    WinitOsError(#[from] winit::error::OsError),
}

pub trait WgpuSurfaceCompatible:
    wgpu::rwh::HasDisplayHandle + wgpu::rwh::HasWindowHandle + Sync + Send + 'static
{
}

impl<T> WgpuSurfaceCompatible for T where
    T: wgpu::rwh::HasDisplayHandle + wgpu::rwh::HasWindowHandle + Sync + Send + 'static + ?Sized
{
}

#[derive(Debug)]
pub struct Window {
    window: winit::window::Window,
}

impl Window {
    pub fn new(window: winit::window::Window) -> Self {
        Self { window: window }
    }

    pub fn window(&self) -> &winit::window::Window {
        &self.window
    }

    pub fn size(&self) -> [u32; 2] {
        let s = self.window.inner_size();
        [s.width, s.height]
    }

    /// Must be called to get a `Draw` event.
    pub fn refresh(&self) {
        self.window.request_redraw();
    }
}

impl wgpu::rwh::HasDisplayHandle for Window {
    fn display_handle(&self) -> Result<rwh::DisplayHandle<'_>, rwh::HandleError> {
        self.window.display_handle()
    }
}

impl wgpu::rwh::HasWindowHandle for Window {
    fn window_handle(&self) -> Result<rwh::WindowHandle<'_>, rwh::HandleError> {
        self.window.window_handle()
    }
}
