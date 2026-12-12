use wgpu::naga::compact::KeepUnused::No;

use crate::hawk::GpuDevice;

/// State shared between all cameras. Sitting in the [`GpuDevice`] structure
/// for all cameras to access when they need it.
pub struct CameraShared {
    /// Opaque object pipeline
    solid_pipeline: wgpu::RenderPipeline,
    // /// Transparent/blended object pipeline
    // glass_pipeline: wgpu::RenderPipeline,
}

impl CameraShared {
    pub fn new(gpu: &GpuDevice) -> Self {
        let vertex_module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("solid"),
                source: wgpu::ShaderSource::Wgsl("Hello".into()),
            });

        let solid_pipeline = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("solid_pipeline"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &vertex_module,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 4 * 3,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x3,
                            offset: 0,
                            shader_location: 0,
                        }],
                    })],
                },
                fragment: None,
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: Some(wgpu::IndexFormat::Uint32),
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: Some(wgpu::Face::Back),
                    unclipped_depth: false,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            });

        Self {
            solid_pipeline,
            // glass_pipeline: todo!(),
        }
    }
}
