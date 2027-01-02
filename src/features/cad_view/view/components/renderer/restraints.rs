use iced::wgpu;

use super::instance_buffer;
use crate::app::state::{EntityStore, Node, NodeId, Restraint};

// Three world coordinates followed by the six fixed DOF bits.
type Instance = [u8; 16];
const STRIDE: u64 = size_of::<Instance>() as u64;

pub(super) struct RestraintBatch {
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    buffer: wgpu::Buffer,
    revision: u64,
    prepared_model: Option<u64>,
    instances: Vec<Instance>,
}

impl RestraintBatch {
    pub(super) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: STRIDE,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Uint32],
    };

    /// Creates a new restraint instance batch.
    pub(super) fn new(
        device: &wgpu::Device,
        bindings: wgpu::BindGroup,
        pipeline: wgpu::RenderPipeline,
    ) -> Self {
        Self {
            pipeline,
            bindings,
            buffer: instance_buffer(device, 256 * STRIDE),
            revision: 0,
            prepared_model: None,
            instances: Vec::new(),
        }
    }

    /// Uploads restraint markers when node positions or model revision change.
    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        restraints: &EntityStore<NodeId, Restraint>,
        nodes: &EntityStore<NodeId, Node>,
        model_revision: u64,
    ) {
        let revision = nodes.revision();
        if self.revision == revision && self.prepared_model == Some(model_revision) {
            return;
        }
        let capacity = restraints.len();
        if capacity as u64 * STRIDE > self.buffer.size() {
            self.buffer = instance_buffer(device, capacity.next_power_of_two() as u64 * STRIDE);
            self.instances.clear();
        }
        self.instances.truncate(capacity);
        self.instances.reserve(capacity - self.instances.len());
        let mut first = capacity;
        let mut end = 0;
        let mut write_idx = 0;
        for (node, restraint) in restraints.iter() {
            let Some(node_data) = nodes.get(node) else {
                continue;
            };
            let mask = (0..6).fold(0u32, |bits, i| bits | (u32::from(restraint.get(i)) << i));
            let [x, y, z] = node_data.position.map(|v| (v as f32).to_bits());
            let bytes = [x, y, z, mask].map(u32::to_ne_bytes);
            if self.instances.get(write_idx).is_some_and(|old| old == bytes.as_flattened()) {
                write_idx += 1;
                continue;
            }
            if write_idx == self.instances.len() {
                self.instances.push([0; 16]);
            }
            self.instances[write_idx].copy_from_slice(bytes.as_flattened());
            first = first.min(write_idx);
            end = write_idx + 1;
            write_idx += 1;
        }
        self.instances.truncate(write_idx);
        if first < end {
            queue.write_buffer(
                &self.buffer,
                first as u64 * STRIDE,
                self.instances[first..end].as_flattened(),
            );
        }
        self.revision = revision;
        self.prepared_model = Some(model_revision);
    }

    /// Draws all restraint markers in the current render pass.
    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if !self.instances.is_empty() {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(0..6, 0..self.instances.len() as u32);
        }
    }
}
