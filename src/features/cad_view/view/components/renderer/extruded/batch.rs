use std::collections::HashMap;
use std::ops::Range;

use iced::wgpu;

use super::shell::ShellExtrusionInstances;
use super::target::{ExtrudedTarget, render_key};
use super::{INSTANCE_STRIDE, Viewport, instance_buffer, position_bind_group};
use crate::app::state::{
    EntityStore, Frame, FrameAssignment, FrameId, FrameSection, FrameSectionId, FrameSectionShape,
    Node, NodeId,
};
use crate::core::domain::geometry::build_section_extrusion_mesh;

const VERTEX_STRIDE: u64 = size_of::<[f32; 6]>() as u64;

struct DrawGroup {
    vertices: Range<u32>,
    instances: Range<u32>,
}

pub(in super::super) struct ExtrudedBatch {
    shells: ShellExtrusionInstances,
    target: ExtrudedTarget,
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    template_buffer: wgpu::Buffer,
    instance_buffer: wgpu::Buffer,
    revision: (u64, u64),
    prepared_model: Option<u64>,
    frame_count: usize,
    sections_key: Vec<(FrameSectionId, FrameSectionShape)>,
    section_ranges: Vec<(FrameSectionId, Range<u32>)>,
    assignments_key: Vec<(FrameId, FrameSectionId)>,
    groups: Vec<DrawGroup>,
    section_buckets: Vec<Vec<[f32; 9]>>,
    section_index: HashMap<FrameSectionId, usize>,
    scratch_instances: Vec<[f32; 9]>,
}

impl ExtrudedBatch {
    pub(in super::super) const LAYOUTS: [wgpu::VertexBufferLayout<'static>; 2] = [
        wgpu::VertexBufferLayout {
            array_stride: VERTEX_STRIDE,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
        },
        wgpu::VertexBufferLayout {
            array_stride: INSTANCE_STRIDE,
            step_mode: wgpu::VertexStepMode::Instance,
            // Preserve integer shell indices and the raw bits of frame endpoints.
            attributes: &wgpu::vertex_attr_array![2 => Uint32x3, 3 => Uint32x3, 4 => Float32x3],
        },
    ];

    /// Creates a new extruded frame and shell batch.
    pub(in super::super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        uniforms: &wgpu::Buffer,
        positions: &wgpu::Buffer,
        pipeline: wgpu::RenderPipeline,
        blit_pipeline: wgpu::RenderPipeline,
    ) -> Self {
        let bindings = position_bind_group(device, &pipeline, uniforms, positions);
        Self {
            shells: ShellExtrusionInstances::new(device),
            target: ExtrudedTarget::new(device, format, blit_pipeline),
            bindings,
            pipeline,
            template_buffer: instance_buffer(device, 256 * VERTEX_STRIDE),
            instance_buffer: instance_buffer(device, 256 * INSTANCE_STRIDE),
            revision: (0, 0),
            prepared_model: None,
            frame_count: 0,
            sections_key: Vec::new(),
            section_ranges: Vec::new(),
            assignments_key: Vec::new(),
            groups: Vec::new(),
            section_buckets: Vec::new(),
            section_index: HashMap::new(),
            scratch_instances: Vec::new(),
        }
    }

    /// Rebinds the node positions storage buffer after capacity growth.
    pub(in super::super) fn rebind_positions(
        &mut self,
        device: &wgpu::Device,
        uniforms: &wgpu::Buffer,
        positions: &wgpu::Buffer,
    ) {
        self.bindings = position_bind_group(device, &self.pipeline, uniforms, positions);
        self.target.clear();
    }

    /// Prepares extruded shell solid instances.
    pub(in super::super) fn prepare_shells(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &Viewport,
        nodes: &EntityStore<NodeId, Node>,
    ) {
        self.shells.prepare(device, queue, view, nodes);
    }

    /// Renders extruded shells and frames into the 4x MSAA offscreen target if needed.
    #[allow(clippy::too_many_arguments)]
    pub(in super::super) fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view_data: &[u32; 36],
        fb_size: [u32; 2],
        model_revision: u64,
        draw_shells: bool,
        draw_frames: bool,
    ) {
        let has_shells = draw_shells && self.shells.count > 0;
        let has_frames = draw_frames && !self.groups.is_empty();
        if !has_shells && !has_frames {
            self.target.clear();
            return;
        }
        let key = render_key(view_data, fb_size, model_revision, has_shells, has_frames);
        let pipeline = &self.pipeline;
        let bindings = &self.bindings;
        let shells = &self.shells;
        let template_buffer = &self.template_buffer;
        let instance_buffer = &self.instance_buffer;
        let groups = &self.groups;
        self.target.render_pass(device, queue, key, |pass| {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, bindings, &[]);
            if has_shells {
                pass.set_vertex_buffer(0, shells.template.slice(..));
                pass.set_vertex_buffer(1, shells.buffer.slice(..));
                pass.draw(0..super::shell::VERTICES, 0..shells.count);
            }
            if has_frames {
                pass.set_vertex_buffer(0, template_buffer.slice(..));
                pass.set_vertex_buffer(1, instance_buffer.slice(..));
                for group in groups {
                    pass.draw(group.vertices.clone(), group.instances.clone());
                }
            }
        });
    }

    /// Composites the resolved extruded texture into the main viewport pass.
    pub(in super::super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.target.draw(pass);
    }

    /// Prepares extruded frame section templates and instances when the model revision changes.
    #[allow(clippy::too_many_arguments)]
    pub(in super::super) fn prepare_frames(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        model_revision: u64,
        nodes: &EntityStore<NodeId, Node>,
        frames: &EntityStore<FrameId, Frame>,
        properties: &EntityStore<FrameId, FrameAssignment>,
        sections: &EntityStore<FrameSectionId, FrameSection>,
    ) {
        // Camera changes never require another scan of frame assignments.
        if self.prepared_model == Some(model_revision) {
            return;
        }
        let sections_match = self.sections_key.len() == sections.len()
            && self
                .sections_key
                .iter()
                .zip(sections.iter())
                .all(|((id, shape), s)| *id == s.1.id && *shape == s.1.geometry.shape());

        if !sections_match {
            if !self.rebuild_templates(device, queue, sections) {
                return;
            }
            self.sections_key.clear();
            self.sections_key.extend(sections.iter().map(|s| (s.1.id, s.1.geometry.shape())));
        }

        let assignments_match = self
            .assignments_key
            .iter()
            .copied()
            .eq(properties.iter().filter_map(|(i, p)| p.section.map(|s| (i, s))));

        let revision = (nodes.revision(), frames.revision());
        if !sections_match
            || self.revision != revision
            || self.frame_count != frames.len()
            || !assignments_match
        {
            if !self.rebuild_instances(device, queue, nodes, frames, properties) {
                return;
            }
            self.revision = revision;
            self.frame_count = frames.len();
            self.assignments_key.clear();
            self.assignments_key.extend(
                properties.iter().filter_map(|(i, p)| p.section.map(|s| (i, s))),
            );
        }
        self.prepared_model = Some(model_revision);
    }

    /// Rebuilds section template meshes and uploads them to the GPU.
    fn rebuild_templates(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        sections: &EntityStore<FrameSectionId, FrameSection>,
    ) -> bool {
        let (vertices, ranges) = build_section_extrusion_mesh(sections);
        self.section_ranges = ranges;
        self.section_index.clear();
        for (idx, (id, _)) in self.section_ranges.iter().enumerate() {
            self.section_index.insert(*id, idx);
        }
        if self.section_buckets.len() < self.section_ranges.len() {
            self.section_buckets.resize_with(self.section_ranges.len(), Vec::new);
        }
        if vertices.is_empty() {
            return true;
        }
        let byte_len = vertices.len() as u64 * VERTEX_STRIDE;
        if byte_len > self.template_buffer.size() {
            let capacity = (vertices.len() as u64).next_power_of_two() * VERTEX_STRIDE;
            self.template_buffer = instance_buffer(device, capacity);
        }
        let Some(size) = wgpu::BufferSize::new(byte_len) else {
            return true;
        };
        let Some(mut bytes) = queue.write_buffer_with(&self.template_buffer, 0, size) else {
            return false;
        };
        let (dst, _) = bytes.as_chunks_mut::<{ VERTEX_STRIDE as usize }>();
        for (slot, v) in dst.iter_mut().zip(&vertices) {
            slot.copy_from_slice(v.map(f32::to_ne_bytes).as_flattened());
        }
        true
    }

    /// Buckets frame instances by section in one O(F) pass and uploads them to the GPU.
    fn rebuild_instances(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        nodes: &EntityStore<NodeId, Node>,
        frames: &EntityStore<FrameId, Frame>,
        properties: &EntityStore<FrameId, FrameAssignment>,
    ) -> bool {
        self.groups.clear();
        if self.section_ranges.is_empty() || frames.is_empty() {
            return true;
        }
        for bucket in &mut self.section_buckets[..self.section_ranges.len()] {
            bucket.clear();
        }
        for (id, frame) in frames.iter() {
            let Some(sec_id) = properties.get(id).and_then(|p| p.section) else {
                continue;
            };
            let Some(&bucket_idx) = self.section_index.get(&sec_id) else {
                continue;
            };
            let (Some(n0), Some(n1)) = (nodes.get(frame.nodes[0]), nodes.get(frame.nodes[1])) else {
                continue;
            };
            let a = n0.position;
            let b = n1.position;
            let axis2 = frame.local_axes[1];
            self.section_buckets[bucket_idx].push([
                a[0] as f32, a[1] as f32, a[2] as f32,
                b[0] as f32, b[1] as f32, b[2] as f32,
                axis2[0] as f32, axis2[1] as f32, axis2[2] as f32,
            ]);
        }

        self.scratch_instances.clear();
        for ((_, vertices), bucket) in self.section_ranges.iter().zip(&self.section_buckets) {
            if bucket.is_empty() {
                continue;
            }
            let start_instance = self.scratch_instances.len() as u32;
            self.scratch_instances.extend_from_slice(bucket);
            let end_instance = self.scratch_instances.len() as u32;
            self.groups.push(DrawGroup {
                vertices: vertices.clone(),
                instances: start_instance..end_instance,
            });
        }

        if self.scratch_instances.is_empty() {
            return true;
        }
        let byte_len = self.scratch_instances.len() as u64 * INSTANCE_STRIDE;
        if byte_len > self.instance_buffer.size() {
            let capacity = (self.scratch_instances.len() as u64).next_power_of_two() * INSTANCE_STRIDE;
            self.instance_buffer = instance_buffer(device, capacity);
        }
        let Some(size) = wgpu::BufferSize::new(byte_len) else {
            return true;
        };
        let Some(mut bytes) = queue.write_buffer_with(&self.instance_buffer, 0, size) else {
            return false;
        };
        let (dst, _) = bytes.as_chunks_mut::<{ INSTANCE_STRIDE as usize }>();
        for (slot, inst) in dst.iter_mut().zip(&self.scratch_instances) {
            slot.copy_from_slice(inst.map(f32::to_ne_bytes).as_flattened());
        }
        true
    }
}
