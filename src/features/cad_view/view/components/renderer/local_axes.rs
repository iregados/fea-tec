use crate::core::domain::geometry::shell::corner_ids;
use iced::wgpu;

use super::instance_buffer;
use crate::models::geometry::{Frame, Node, Shell};

// Origin (vec3f), local 1 (vec3f), local 2 (vec3f). Axis 3 is cross(1, 2) in the shader.
const STRIDE: u64 = size_of::<[f32; 9]>() as u64;

struct AxesBuffer {
    buffer: wgpu::Buffer,
    revision: (u64, u64),
    count: u32,
}

impl AxesBuffer {
    fn new(device: &wgpu::Device) -> Self {
        Self {
            buffer: instance_buffer(device, 256 * STRIDE),
            revision: (0, 0),
            count: 0,
        }
    }

    fn prepare<Id: crate::models::utils::EntityId, T>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        revision: (u64, u64),
        items: &crate::models::utils::EntityStore<Id, T>,
        encode: impl Fn(&T) -> ([f32; 3], [f32; 3], [f32; 3]),
    ) {
        if revision != self.revision {
            self.count = 0;
            self.revision = revision;
        }

        let item_count = items.len() as u64;
        if item_count * STRIDE > self.buffer.size() {
            let capacity = item_count.next_power_of_two();
            self.buffer = instance_buffer(device, capacity * STRIDE);
            self.count = 0;
        }

        let first = u64::from(self.count);
        if item_count > first {
            let size = wgpu::BufferSize::new((item_count - first) * STRIDE).unwrap();
            let Some(mut bytes) = queue.write_buffer_with(&self.buffer, first * STRIDE, size) else {
                return;
            };
            let (instances, _) = bytes.as_chunks_mut::<{ STRIDE as usize }>();
            for (dst, item) in instances.iter_mut().zip(items.values().skip(first as usize)) {
                let (origin, x, y) = encode(item);
                let data = [origin[0], origin[1], origin[2], x[0], x[1], x[2], y[0], y[1], y[2]];
                dst.copy_from_slice(data.map(f32::to_ne_bytes).as_flattened());
            }
            self.count = item_count as u32;
        }
    }

    fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        pipeline: &wgpu::RenderPipeline,
        bindings: &wgpu::BindGroup,
    ) {
        if self.count > 0 {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, bindings, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(0..18, 0..self.count);
        }
    }
}

pub(super) struct LocalAxesBatch {
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    nodes: AxesBuffer,
    frames: AxesBuffer,
    shells: AxesBuffer,
}

impl LocalAxesBatch {
    pub(super) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: STRIDE,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3],
    };

    pub(super) fn new(
        device: &wgpu::Device,
        bindings: wgpu::BindGroup,
        pipeline: wgpu::RenderPipeline,
    ) -> Self {
        Self {
            pipeline,
            bindings,
            nodes: AxesBuffer::new(device),
            frames: AxesBuffer::new(device),
            shells: AxesBuffer::new(device),
        }
    }

    pub(super) fn prepare_nodes(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        nodes: &crate::models::utils::EntityStore<crate::models::geometry::NodeId, Node>,
    ) {
        self.nodes.prepare(device, queue, (nodes.revision(), 0), nodes, |node| {
            (
                node.position.map(|v| v as f32),
                node.local_axes[0].map(|v| v as f32),
                node.local_axes[1].map(|v| v as f32),
            )
        });
    }

    pub(super) fn prepare_frames(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        nodes: &crate::models::utils::EntityStore<crate::models::geometry::NodeId, Node>,
        frames: &crate::models::utils::EntityStore<crate::models::geometry::FrameId, Frame>,
    ) {
        self.frames.prepare(device, queue, (nodes.revision(), frames.revision()), frames, |frame| {
            let a = nodes.get(frame.nodes[0]).map_or([0.0; 3], |n| n.position);
            let b = nodes.get(frame.nodes[1]).map_or([0.0; 3], |n| n.position);
            let mid: [f32; 3] = std::array::from_fn(|i| ((a[i] + b[i]) * 0.5) as f32);
            (
                mid,
                frame.local_axes[0].map(|v| v as f32),
                frame.local_axes[1].map(|v| v as f32),
            )
        });
    }

    pub(super) fn prepare_shells(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        nodes: &crate::models::utils::EntityStore<crate::models::geometry::NodeId, Node>,
        shells: &crate::models::utils::EntityStore<crate::models::geometry::ShellId, Shell>,
    ) {
        self.shells.prepare(device, queue, (nodes.revision(), shells.revision()), shells, |shell| {
            let ids = corner_ids(&shell.nodes);
            let center = std::array::from_fn(|i| {
                (ids.iter()
                    .filter_map(|&j| nodes.get(j).map(|n| n.position[i]))
                    .sum::<f64>()
                    / ids.len() as f64) as f32
            });
            (center, shell.local_axes[0].map(|v| v as f32), shell.local_axes[1].map(|v| v as f32))
        });
    }

    pub(super) fn draw_shells(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.shells.draw(pass, &self.pipeline, &self.bindings);
    }

    pub(super) fn draw_nodes(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.nodes.draw(pass, &self.pipeline, &self.bindings);
    }

    pub(super) fn draw_frames(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.frames.draw(pass, &self.pipeline, &self.bindings);
    }
}
