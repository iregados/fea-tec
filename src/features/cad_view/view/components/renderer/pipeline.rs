use iced::{wgpu, widget::shader};

use super::{
    Pipeline, STRIDE, deformed,
    deformed::DeformedBatch,
    extruded::{EXTRUDED_MSAA_SAMPLES, ExtrudedBatch},
    frame_diagram::FrameDiagramBatch,
    labels::LabelBatch,
    loads::{FrameBatch, NodeBatch, ShellBatch},
    local_axes::LocalAxesBatch,
    restraints::RestraintBatch,
    selection::{SelectionFlags, instance_buffer},
    shell_contour::{SHELL_CONTOUR_DIVS, ShellContourBatch},
    shells::ShellBatch as MeshShellBatch,
};
use crate::core::theme;

impl shader::Pipeline for Pipeline {
    /// Compiles all CAD viewport WGSL pipelines and allocates persistent GPU buffers.
    fn new(device: &wgpu::Device, _: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let mut source = theme::viewport_constants();
        source.push_str(&format!(
            "\nconst CURVE_INTERVALS = {}.0;\nconst SHELL_PATCH_DIVS: u32 = {}u;\nconst SHELL_CONTOUR_DIVS: u32 = {}u;\n",
            deformed::DRAW_INTERVALS,
            deformed::SHELL_PATCH_DIVS,
            SHELL_CONTOUR_DIVS,
        ));
        source.push_str(include_str!("../grid.wgsl"));
        source.push_str(include_str!("../deformed.wgsl"));
        source.push_str(include_str!("../extruded.wgsl"));
        source.push_str(include_str!("../restraint.wgsl"));
        source.push_str(include_str!("../node_load.wgsl"));
        source.push_str(include_str!("../distributed_load.wgsl"));
        source.push_str(include_str!("../local_axis.wgsl"));
        source.push_str(include_str!("../labels.wgsl"));
        source.push_str(include_str!("../shell_contour.wgsl"));
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("CAD viewport"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let build = |vertex, fragment, blend, buffers: &[wgpu::VertexBufferLayout<'_>], topology| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("CAD viewport"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers,
                },
                primitive: wgpu::PrimitiveState { topology, ..Default::default() },
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview: None,
                cache: None,
            })
        };
        let make_pipeline = |vertex, fragment, blend, buffers: &[wgpu::VertexBufferLayout<'_>]| {
            build(vertex, fragment, blend, buffers, wgpu::PrimitiveTopology::TriangleList)
        };
        let pipeline = make_pipeline("vertex", "fragment", None, &[]);
        let coverage = Some(wgpu::BlendState::ALPHA_BLENDING);
        let points = [wgpu::VertexBufferLayout {
            array_stride: STRIDE,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3],
        }];
        let fill = make_pipeline("shell_vertex", "shell_fill", coverage, &points);
        let shell_edges = [wgpu::VertexBufferLayout {
            array_stride: 2 * size_of::<u32>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0 => Uint32x2],
        }];
        let edges = make_pipeline("shell_edge_vertex", "shell_edge_fragment", coverage, &shell_edges);
        let endpoints = wgpu::VertexBufferLayout {
            array_stride: 2 * STRIDE,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
        };
        let frame_diagram = make_pipeline(
            "frame_diagram_vertex", "frame_fragment", coverage, std::slice::from_ref(&endpoints),
        );
        let deformed_curve_layout = [wgpu::VertexBufferLayout {
            array_stride: 4 * STRIDE,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x3
            ],
        }];
        let deformed = build(
            "deformed_frame_vertex", "frame_fragment", coverage, &deformed_curve_layout,
            wgpu::PrimitiveTopology::TriangleStrip,
        );
        let deformed_shell_fill = make_pipeline(
            "deformed_shell_fill_vertex", "deformed_shell_fill_fragment", coverage, &[],
        );
        let deformed_shell_edge = build(
            "deformed_shell_edge_vertex", "deformed_shell_edge_fragment", coverage,
            &deformed_curve_layout, wgpu::PrimitiveTopology::TriangleStrip,
        );
        let frame_pipeline = make_pipeline("frame_vertex", "frame_fragment", coverage, &[endpoints, wgpu::VertexBufferLayout {
            array_stride: 4,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![2 => Uint32],
        }]);
        let node_pipeline = make_pipeline("node_vertex", "node_fragment", coverage, &[wgpu::VertexBufferLayout {
            array_stride: STRIDE,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3],
        }, wgpu::VertexBufferLayout {
            array_stride: 4,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![1 => Uint32],
        }]);
        let restraint_pipeline = make_pipeline(
            "restraint_vertex", "restraint_fragment", coverage, &[RestraintBatch::LAYOUT],
        );
        let local_axes_pipeline = make_pipeline(
            "local_axis_vertex", "local_axis_fragment", coverage, &[LocalAxesBatch::LAYOUT],
        );
        let extruded_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("CAD viewport extruded"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("extruded_vertex"),
                compilation_options: Default::default(),
                buffers: &ExtrudedBatch::LAYOUTS,
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: EXTRUDED_MSAA_SAMPLES,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("extruded_fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        });
        let extruded_blit_pipeline = make_pipeline(
            "shell_contour_blit_vertex",
            "extruded_blit_fragment",
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            &[],
        );
        let node_load = make_pipeline("node_load_vertex", "node_load_fragment", coverage, &[NodeBatch::LAYOUT]);
        let distributed = make_pipeline("frame_load_vertex", "distributed_load_fragment", coverage, &[FrameBatch::LAYOUT]);
        let shell_load = make_pipeline("shell_load_vertex", "distributed_load_fragment", coverage, &[ShellBatch::LAYOUT]);
        let label_pipeline = build(
            "label_vertex", "label_fragment", coverage, &[LabelBatch::LAYOUT],
            wgpu::PrimitiveTopology::TriangleStrip,
        );
        let shell_contour_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("CAD viewport shell contour"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("shell_contour_vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("shell_contour_fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        });
        let shell_contour_blit_pipeline = make_pipeline(
            "shell_contour_blit_vertex", "shell_contour_blit_fragment", coverage, &[],
        );
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("CAD view parameters"),
            size: size_of::<[u32; 36]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = |pipeline: &wgpu::RenderPipeline| device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("CAD view bindings"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let positions = position_buffer(device, 256 * STRIDE);
        Self {
            bindings: bind(&pipeline),
            frame_bindings: bind(&frame_pipeline),
            frame_pipeline,
            endpoints: instance_buffer(device, 256 * 2 * STRIDE),
            frame_flags: SelectionFlags::new(device, 256),
            frame_count: 0,
            shells: MeshShellBatch::new(device, &uniforms, &positions, bind(&fill), fill, edges),
            shell_contour: ShellContourBatch::new(
                device, format, &uniforms, shell_contour_pipeline, shell_contour_blit_pipeline,
            ),
            extruded: ExtrudedBatch::new(
                device, format, &uniforms, &positions, extruded_pipeline, extruded_blit_pipeline,
            ),
            deformed: DeformedBatch::new(
                device,
                &uniforms,
                bind(&deformed),
                deformed,
                deformed_shell_fill,
                bind(&deformed_shell_edge),
                deformed_shell_edge,
            ),
            frame_diagram: FrameDiagramBatch::new(device, bind(&frame_diagram), frame_diagram),
            restraints: RestraintBatch::new(device, bind(&restraint_pipeline), restraint_pipeline),
            local_axes: LocalAxesBatch::new(device, bind(&local_axes_pipeline), local_axes_pipeline),
            node_loads: NodeBatch::new(device, bind(&node_load), node_load),
            frame_loads: FrameBatch::new(device, bind(&distributed), distributed),
            shell_loads: ShellBatch::new(device, bind(&shell_load), shell_load),
            labels: LabelBatch::new(label_pipeline),
            node_bindings: bind(&node_pipeline),
            node_pipeline,
            positions,
            node_flags: SelectionFlags::new(device, 256),
            count: 0,
            pipeline,
            uniforms,
            uploaded: None,
            node_revision: 0,
            frame_revision: (0, 0),
        }
    }
}

/// Allocates a GPU vertex/storage buffer for node world positions.
pub(super) fn position_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Node positions"),
        size,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
