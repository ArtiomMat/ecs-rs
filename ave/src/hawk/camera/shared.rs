use crate::{hawk::{GpuDevice, agpu, mesh::{MeshUniform, Vertex}, object::ObjectUniform}, mem::GenBitSet, sync::Mutex};

/// State shared between all cameras. Sitting in the [`GpuDevice`] structure
/// for all cameras to access when they need it.
pub struct CameraShared {
    /// Opaque object pipeline
    pub solid_pipeline: wgpu::RenderPipeline,
    // /// Transparent/blended object pipeline
    // glass_pipeline: wgpu::RenderPipeline,
    /// Object bind group uniforms live here
    pub object_uniforms: agpu::StableArray<ObjectUniform, 32>,
    pub object_uniforms_bitset: Mutex<GenBitSet>,
    /// Mesh bind group uniforms live here
    pub mesh_uniforms: agpu::StableArray<MeshUniform, 32>,
    pub mesh_uniforms_bitset: Mutex<GenBitSet>,
}

impl CameraShared {
    pub fn new(gpu: &GpuDevice) -> Self {
        let shader_module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("solid"),
                source: wgpu::ShaderSource::Wgsl(include_str!("../agpu/solid.wgsl").into()),
            });

        let solid_pipeline = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("solid_pipeline"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &shader_module,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        attributes: &Vertex::attributes(),
                        step_mode: wgpu::VertexStepMode::Vertex,
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader_module,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: gpu.config.format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::all(),
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: Some(wgpu::Face::Back),
                    unclipped_depth: false,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState {
                    count: 1,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                multiview_mask: None,
                cache: None,
            });

        Self {
            solid_pipeline,
            // glass_pipeline: todo!(),
            object_uniforms: agpu::StableArray::create(&gpu.device, &agpu::ArrayDescriptor {
                label: Some("Camera object uniforms"),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
                len: 16,
                mapped_at_creation: false,
            }
            ),
            mesh_uniforms: agpu::StableArray::create(&gpu.device, &agpu::ArrayDescriptor {
                label: Some("Camera mesh uniforms"),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
                len: 16,
                mapped_at_creation: false,
            }
            ),
            mesh_uniforms_bitset: Mutex::new(GenBitSet::new(16)),
            object_uniforms_bitset: Mutex::new(GenBitSet::new(16)),
        }
    }
}
