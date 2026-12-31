mod frame;
mod shell;

use crate::models::utils::EntityStore;
use std::ops::Range;

use iced::wgpu;

use super::{Viewport, instance_buffer, shells::position_bind_group};
use crate::models::{FrameId, assignments::FrameAssignment};
use crate::models::geometry::{Frame, Node};
use crate::models::definitions::frame_section::{FrameSection, FrameSectionId, FrameSectionShape};

const VERTEX_STRIDE: u64 = size_of::<[f32; 6]>() as u64;
const INSTANCE_STRIDE: u64 = size_of::<[f32; 9]>() as u64;

pub(super) struct FrameExtrudedInput<'a> {
    pub(super) device: &'a wgpu::Device,
    pub(super) queue: &'a wgpu::Queue,
    pub(super) model_revision: u64,
    pub(super) nodes: &'a crate::models::utils::EntityStore<crate::models::geometry::NodeId, Node>,
    pub(super) frames: &'a crate::models::utils::EntityStore<crate::models::geometry::FrameId, Frame>,
    pub(super) properties: &'a EntityStore<FrameId, FrameAssignment>,
    pub(super) sections: &'a crate::models::utils::EntityStore<crate::models::definitions::frame_section::FrameSectionId, FrameSection>,
}

struct DrawGroup {
    vertices: Range<u32>,
    instances: Range<u32>,
}

pub(super) struct ExtrudedBatch {
    shells: shell::Instances,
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
}

impl ExtrudedBatch {
    pub(super) const LAYOUTS: [wgpu::VertexBufferLayout<'static>; 2] = [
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

    pub(super) fn new(
        device: &wgpu::Device,
        uniforms: &wgpu::Buffer,
        positions: &wgpu::Buffer,
        pipeline: wgpu::RenderPipeline,
    ) -> Self {
        Self {
            shells: shell::Instances::new(device),
            bindings: position_bind_group(device, &pipeline, uniforms, positions),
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
        }
    }

    pub(super) fn rebind_positions(
        &mut self,
        device: &wgpu::Device,
        uniforms: &wgpu::Buffer,
        positions: &wgpu::Buffer,
    ) {
        self.bindings = position_bind_group(device, &self.pipeline, uniforms, positions);
    }

    pub(super) fn prepare_shells(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &Viewport,
        nodes: &crate::models::utils::EntityStore<crate::models::geometry::NodeId, Node>,
    ) {
        self.shells.prepare(device, queue, view, nodes);
    }

    pub(super) fn draw_shells(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.shells.count > 0 {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(0, self.shells.template.slice(..));
            pass.set_vertex_buffer(1, self.shells.buffer.slice(..));
            pass.draw(0..shell::VERTICES, 0..self.shells.count);
        }
    }

    pub(super) fn prepare_frames(&mut self, input: FrameExtrudedInput<'_>) {
        // Camera changes never require another scan of frame assignments.
        if self.prepared_model == Some(input.model_revision) {
            return;
        }
        self.prepared_model = Some(input.model_revision);
        let sections_match = self.sections_key.len() == input.sections.len()
            && self
                .sections_key
                .iter()
                .zip(input.sections.iter())
                .all(|((id, shape), s)| *id == s.1.id && *shape == s.1.geometry.shape());

        if !sections_match {
            self.sections_key.clear();
            self.sections_key.extend(input.sections.iter().map(|s| (s.1.id, s.1.geometry.shape())));
            self.rebuild_templates(input.device, input.queue, input.sections);
        }

        let assignments_match = self
            .assignments_key
            .iter()
            .copied()
            .eq(input.properties.iter().filter_map(|(i, p)| p.section.map(|s| (i, s))));

        let revision = (input.nodes.revision(), input.frames.revision());
        if !sections_match
            || self.revision != revision
            || self.frame_count != input.frames.len()
            || !assignments_match
        {
            self.revision = revision;
            self.frame_count = input.frames.len();
            self.assignments_key.clear();
            self.assignments_key.extend(
                input.properties.iter().filter_map(|(i, p)| p.section.map(|s| (i, s))),
            );
            self.rebuild_instances(input.device, input.queue, input.nodes, input.frames, input.properties);
        }
    }

    fn rebuild_templates(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        sections: &crate::models::utils::EntityStore<crate::models::definitions::frame_section::FrameSectionId, FrameSection>,
    ) {
        let (vertices, ranges) = frame::build_template_vertices(sections);
        self.section_ranges = ranges;
        if vertices.is_empty() {
            return;
        }
        let byte_len = vertices.len() as u64 * VERTEX_STRIDE;
        if byte_len > self.template_buffer.size() {
            let capacity = (vertices.len() as u64).next_power_of_two() * VERTEX_STRIDE;
            self.template_buffer = instance_buffer(device, capacity);
        }
        let Some(size) = wgpu::BufferSize::new(byte_len) else {
            return;
        };
        let Some(mut bytes) = queue.write_buffer_with(&self.template_buffer, 0, size) else {
            return;
        };
        let (dst, _) = bytes.as_chunks_mut::<{ VERTEX_STRIDE as usize }>();
        for (slot, v) in dst.iter_mut().zip(&vertices) {
            slot.copy_from_slice(v.map(f32::to_ne_bytes).as_flattened());
        }
    }

    fn rebuild_instances(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        nodes: &crate::models::utils::EntityStore<crate::models::geometry::NodeId, Node>,
        frames: &crate::models::utils::EntityStore<crate::models::geometry::FrameId, Frame>,
        properties: &EntityStore<FrameId, FrameAssignment>,
    ) {
        self.groups.clear();
        if self.section_ranges.is_empty() || frames.is_empty() {
            return;
        }

        let mut instances: Vec<[f32; 9]> = Vec::new();
        for (section_id, vertices) in &self.section_ranges {
            let start_instance = instances.len() as u32;
            for (id, frame) in frames.iter() {
                if properties.get(id).and_then(|p| p.section)
                    != Some(*section_id)
                {
                    continue;
                }
                let (Some(n0), Some(n1)) = (nodes.get(frame.nodes[0]), nodes.get(frame.nodes[1])) else {
                    continue;
                };
                let a = n0.position;
                let b = n1.position;
                let axis2 = frame.local_axes[1];
                instances.push([
                    a[0] as f32, a[1] as f32, a[2] as f32,
                    b[0] as f32, b[1] as f32, b[2] as f32,
                    axis2[0] as f32, axis2[1] as f32, axis2[2] as f32,
                ]);
            }
            let end_instance = instances.len() as u32;
            if end_instance > start_instance {
                self.groups.push(DrawGroup {
                    vertices: vertices.clone(),
                    instances: start_instance..end_instance,
                });
            }
        }

        if instances.is_empty() {
            return;
        }
        let byte_len = instances.len() as u64 * INSTANCE_STRIDE;
        if byte_len > self.instance_buffer.size() {
            let capacity = (instances.len() as u64).next_power_of_two() * INSTANCE_STRIDE;
            self.instance_buffer = instance_buffer(device, capacity);
        }
        let Some(size) = wgpu::BufferSize::new(byte_len) else {
            return;
        };
        let Some(mut bytes) = queue.write_buffer_with(&self.instance_buffer, 0, size) else {
            return;
        };
        let (dst, _) = bytes.as_chunks_mut::<{ INSTANCE_STRIDE as usize }>();
        for (slot, inst) in dst.iter_mut().zip(&instances) {
            slot.copy_from_slice(inst.map(f32::to_ne_bytes).as_flattened());
        }
    }

    pub(super) fn draw_frames(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.groups.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.set_vertex_buffer(0, self.template_buffer.slice(..));
        pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
        for group in &self.groups {
            pass.draw(group.vertices.clone(), group.instances.clone());
        }
    }
}
