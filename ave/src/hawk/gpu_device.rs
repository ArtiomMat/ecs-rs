use crate::sync::{Arc, Mutex, OnceLock};
// use wgpu::rwh::{HasDisplayHandle, HasWindowHandle};
use crate::{
    hawk::{Frame, agpu, camera_shared::CameraShared}, video::window::WgpuSurfaceCompatible,
};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Error in WebGPU: {0}")]
    WgpuError(#[from] wgpu::Error),
    #[error("Error requesting device: {0}")]
    WgpuRequestDeviceError(#[from] wgpu::RequestDeviceError),
    #[error("Error requesting adapter: {0}")]
    WgpuRequestAdapterError(#[from] wgpu::RequestAdapterError),
    #[error("The device was lost and needs to be recovered")]
    DeviceLost,
}

pub struct GpuDevice {
    window: Arc<dyn WgpuSurfaceCompatible>,

    pub(super) instance: wgpu::Instance,

    pub(super) surface: wgpu::Surface<'static>,
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,

    pub(super) config: wgpu::SurfaceConfiguration,
    needs_reconfigure: bool,

    /// Weird wrapping order I know.
    ///
    /// This is a singleton, so it's OnceLock to initialize lazily with `self`
    /// when needed so it needs [`OnceLock`]. And `self` can obviously die
    /// early while objects still hold a pointer to it so it needs [`Arc`].
    ///
    /// `Arc<OnceLock<T>>` is still possible but would reduce ergonomics.
    camera_shared: OnceLock<Arc<CameraShared>>,

    last_error: Arc<Mutex<Option<Error>>>,
}

impl GpuDevice {
    pub fn new(window: Arc<dyn WgpuSurfaceCompatible>, size: [u32; 2]) -> Result<Self, Error> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        let surface = instance.create_surface(window.clone()).unwrap();

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            ..Default::default()
        }))?;

        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                required_limits: wgpu::Limits {
                    max_bind_groups: agpu::MAX_BIND_GROUPS,
                    max_bindings_per_bind_group: agpu::MAX_BINDINGS_PER_BIND_GROUP,
                    max_texture_dimension_2d: agpu::MAX_TEXTURE_DIMENSION_2D,
                    min_uniform_buffer_offset_alignment:
                        agpu::MIN_UNIFORM_BUFFER_OFFSET_ALIGNMENT,
                    ..Default::default()
                },
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
                default_queue: wgpu::wgt::QueueDescriptor { label: None },
            }))?;

        let last_error = Arc::new(Mutex::new(None));
        device.on_uncaptured_error({
            let last_error = last_error.clone();
            Arc::new(move |e| {
                log::error!("Uncaptured WebGPU error: {}", e);
                *last_error.lock().unwrap() = Some(e.into());
                debug_assert!(false);
            })
        });

        let surface_capabilities = surface.get_capabilities(&adapter);
        let surface_format = surface_capabilities
            .formats
            .iter()
            .find(|f| {
                matches!(
                    f,
                    wgpu::TextureFormat::Rgba8UnormSrgb
                        | wgpu::TextureFormat::Bgra8UnormSrgb
                        | wgpu::TextureFormat::Bc1RgbaUnormSrgb
                        | wgpu::TextureFormat::Bc2RgbaUnormSrgb
                        | wgpu::TextureFormat::Bc3RgbaUnormSrgb
                        | wgpu::TextureFormat::Bc7RgbaUnormSrgb
                        | wgpu::TextureFormat::Etc2Rgb8UnormSrgb
                        | wgpu::TextureFormat::Etc2Rgb8A1UnormSrgb
                        | wgpu::TextureFormat::Etc2Rgba8UnormSrgb
                ) && f.channels().contains(wgpu::TextureChannel::RGBA)
            })
            .copied()
            .unwrap_or(surface_capabilities.formats[0]);

        // Prefer immediate, then mailbox, and only then fallback to vsync.
        let present_mode = [wgpu::PresentMode::Immediate, wgpu::PresentMode::Mailbox]
            .into_iter()
            .find(|m| surface_capabilities.present_modes.contains(m))
            .unwrap_or(wgpu::PresentMode::Fifo);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size[0],
            height: size[1],
            present_mode,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Srgb,
        };

        Ok(Self {
            instance,
            window,
            surface,
            device,
            queue,
            config,
            needs_reconfigure: true,
            last_error,
            camera_shared: OnceLock::new(),
        })
    }

    pub fn last_error(&self) -> Option<Error> {
        self.last_error
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
    }

    pub fn recover_device(&mut self) -> Result<(), Error> {
        *self = Self::new(self.window.clone(), [self.config.width, self.config.height])?;
        Ok(())
    }

    fn current_surface_texture(&mut self) -> Result<Option<wgpu::SurfaceTexture>, Error> {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => Ok(Some(surface_texture)),
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => {
                self.needs_reconfigure = true;
                Ok(Some(surface_texture))
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => Ok(None),
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                Ok(None)
            }
            wgpu::CurrentSurfaceTexture::Lost => Err(Error::DeviceLost),
        }
    }

    pub fn begin_frame(&mut self) -> Result<Option<Frame<'_>>, Error> {
        if self.needs_reconfigure {
            self.with_validation_scope(|gpu| gpu.surface.configure(&gpu.device, &gpu.config))?;
            self.needs_reconfigure = false;
        }

        let Some(surface_texture) = self.current_surface_texture()? else {
            return Ok(None);
        };

        Ok(Some(Frame::new(self, surface_texture)))
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        self.config.width = size[0];
        self.config.height = size[1];
        self.needs_reconfigure = true;
    }

    pub(super) fn with_validation_scope<R>(
        &self,
        f: impl FnOnce(&GpuDevice) -> R,
    ) -> Result<R, Error> {
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);

        let r = f(self);

        match pollster::block_on(scope.pop()) {
            None => Ok(r),
            Some(e) => Err(e.into()),
        }
    }

    pub(crate) fn camera_shared(&self) -> &Arc<CameraShared> {
        self.camera_shared
            .get_or_init(|| Arc::new(CameraShared::new(self)))
    }
}
