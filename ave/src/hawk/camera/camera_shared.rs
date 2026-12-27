use std::num::NonZero;

use crate::{
    hawk::{
        GpuDevice, agpu,
        mesh::{MeshUniform, Vertex},
        object::ObjectUniform,
    },
    mem::GenBitSet,
    sync::Mutex,
};

/// State shared between all cameras. Sitting in the [`GpuDevice`] structure.
///
/// These include things that have no reason to be duplicated.
pub struct CameraShared {
    // /// Transparent/blended object pipeline
    // glass_pipeline: wgpu::RenderPipeline,
    /// Liquids pipeline
    // liquid_pipeline: wgpu::RenderPipeline,
    /// Particle pipeline
    // effect_pipeline: wgpu::RenderPipeline,
    /// Opaque object pipeline
    pub solid_pipeline: wgpu::RenderPipeline,

    pub object_bind_group_layout: wgpu::BindGroupLayout,
    /// Object bind group uniforms live here
    pub object_uniforms: agpu::StableArray<ObjectUniform, 32>,
    pub object_uniforms_bitset: Mutex<GenBitSet>,

    pub mesh_bind_group_layout: wgpu::BindGroupLayout,
    /// Mesh bind group uniforms live here
    pub mesh_uniforms: agpu::StableArray<MeshUniform, 32>,
    pub mesh_uniforms_bitset: Mutex<GenBitSet>,
}

impl CameraShared {
    pub fn new(gpu: &GpuDevice) -> Self {
        gpu.with_validation_scope(|gpu| {
            let shader_module = gpu
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("solid"),
                    source: wgpu::ShaderSource::Wgsl(include_str!("../agpu/solid.wgsl").into()),
                });

            let object_bind_group_layout =
                gpu.device
                    .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                        label: Some("Object"),
                        entries: &[wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: true,
                                min_binding_size: NonZero::new(
                                    std::mem::size_of::<ObjectUniform>() as u64,
                                ),
                            },
                            count: None,
                        }],
                    });

            let mesh_bind_group_layout =
                gpu.device
                    .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                        label: Some("Mesh"),
                        entries: &[
                            wgpu::BindGroupLayoutEntry {
                                binding: 0,
                                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                                ty: wgpu::BindingType::Buffer {
                                    ty: wgpu::BufferBindingType::Uniform,
                                    has_dynamic_offset: true,
                                    min_binding_size: NonZero::new(
                                        std::mem::size_of::<MeshUniform>() as u64,
                                    ),
                                },
                                count: None,
                            },
                            // Color texture. (RGB)
                            wgpu::BindGroupLayoutEntry {
                                binding: 1,
                                visibility: wgpu::ShaderStages::FRAGMENT,
                                ty: wgpu::BindingType::Texture {
                                    sample_type: wgpu::TextureSampleType::Float {
                                        filterable: true,
                                    },
                                    view_dimension: wgpu::TextureViewDimension::D2,
                                    multisampled: false,
                                },
                                count: None,
                            },
                            // // Normal. (RGB)
                            // wgpu::BindGroupLayoutEntry {
                            //     binding: 2,
                            //     visibility: wgpu::ShaderStages::FRAGMENT,
                            //     ty: wgpu::BindingType::Texture {
                            //         sample_type: wgpu::TextureSampleType::Float {
                            //             filterable: true,
                            //         },
                            //         view_dimension: wgpu::TextureViewDimension::D2,
                            //         multisampled: false,
                            //     },
                            //     count: None,
                            // },
                            // // Metallic, Roughness, IOR. (RGB)
                            // wgpu::BindGroupLayoutEntry {
                            //     binding: 3,
                            //     visibility: wgpu::ShaderStages::FRAGMENT,
                            //     ty: wgpu::BindingType::Texture {
                            //         sample_type: wgpu::TextureSampleType::Float {
                            //             filterable: true,
                            //         },
                            //         view_dimension: wgpu::TextureViewDimension::D2,
                            //         multisampled: false,
                            //     },
                            //     count: None,
                            // },
                            // // Emissive (RGB HDR).
                            // wgpu::BindGroupLayoutEntry {
                            //     binding: 4,
                            //     visibility: wgpu::ShaderStages::FRAGMENT,
                            //     ty: wgpu::BindingType::Texture {
                            //         sample_type: wgpu::TextureSampleType::Float {
                            //             filterable: true,
                            //         },
                            //         view_dimension: wgpu::TextureViewDimension::D2,
                            //         multisampled: false,
                            //     },
                            //     count: None,
                            // },
                        ],
                    });

            let solid_layout = gpu
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("Solid"),
                    bind_group_layouts: &[
                        Some(&object_bind_group_layout),
                        Some(&mesh_bind_group_layout),
                    ],
                    immediate_size: 0,
                });

            let solid_pipeline =
                gpu.device
                    .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                        label: Some("solid_pipeline"),
                        layout: Some(&solid_layout),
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
                        depth_stencil: Some(wgpu::DepthStencilState {
                            format: wgpu::TextureFormat::Depth24Plus,
                            depth_write_enabled: Some(true),
                            depth_compare: Some(wgpu::CompareFunction::Less),
                            stencil: Default::default(),
                            bias: Default::default(),
                        }),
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
                object_uniforms: agpu::StableArray::create(
                    &gpu.device,
                    &agpu::ArrayDescriptor {
                        label: Some("Camera object uniforms"),
                        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
                        len: 16,
                        mapped_at_creation: false,
                    },
                ),
                mesh_uniforms: agpu::StableArray::create(
                    &gpu.device,
                    &agpu::ArrayDescriptor {
                        label: Some("Camera mesh uniforms"),
                        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
                        len: 16,
                        mapped_at_creation: false,
                    },
                ),
                mesh_uniforms_bitset: Mutex::new(GenBitSet::new(16)),
                object_bind_group_layout,
                object_uniforms_bitset: Mutex::new(GenBitSet::new(16)),
                mesh_bind_group_layout,
            }
        })
        .inspect_err(|e| {
            log::error!("{e}");
        }).unwrap()
    }
}
