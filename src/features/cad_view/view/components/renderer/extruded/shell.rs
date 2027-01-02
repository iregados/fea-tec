use iced::wgpu::{self, util::DeviceExt};

use super::{INSTANCE_STRIDE, Viewport, instance_buffer};
use crate::app::state::{EntityStore, Node, NodeId, Shell, ShellNodes};
use crate::core::domain::geometry::shell_extrusion_offset;

pub(super) const VERTICES: u32 = 36;
type Instance = [u32; 9];

pub(super) struct ShellExtrusionInstances {
    pub(super) template: wgpu::Buffer,
    pub(super) buffer: wgpu::Buffer,
    pub(super) count: u32,
    revision: Option<u64>,
    cached: Vec<Instance>,
}

impl ShellExtrusionInstances {
    /// Creates a new extruded shell instance buffer and unit template.
    pub(super) fn new(device: &wgpu::Device) -> Self {
        Self {
            template: create_shell_extrusion_template(device),
            buffer: instance_buffer(device, 256 * INSTANCE_STRIDE),
            count: 0,
            revision: None,
            cached: Vec::new(),
        }
    }

    /// Uploads changed extruded shell instances when the model revision changes.
    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &Viewport,
        nodes: &EntityStore<NodeId, Node>,
    ) {
        if self.revision == Some(view.state.revision) {
            return;
        }
        let shells = &view.state.geometry.shells;
        let shell_props = &view.state.assignments.shell_assignments;
        let shell_sections = &view.state.definitions.shell_sections;
        let mut count = 0;
        let mut first = self.cached.len();
        let mut end = 0;
        for data in shells.iter().filter_map(|(id, shell)| {
            let thickness_m = shell_props
                .get(id)
                .and_then(|p| p.section)
                .and_then(|id| shell_sections.get(id))
                .map(|s| s.thickness);
            build_shell_extrusion(shell, thickness_m, nodes)
        }) {
            if self.cached.get(count) != Some(&data) {
                first = first.min(count);
                end = count + 1;
                if count == self.cached.len() {
                    self.cached.push(data);
                } else {
                    self.cached[count] = data;
                }
            }
            count += 1;
        }
        self.cached.truncate(count);
        if count as u64 * INSTANCE_STRIDE > self.buffer.size() {
            self.buffer = instance_buffer(device, count.next_power_of_two() as u64 * INSTANCE_STRIDE);
            first = 0;
            end = count;
        }
        if first < end {
            let offset = first as u64 * INSTANCE_STRIDE;
            let size = wgpu::BufferSize::new((end - first) as u64 * INSTANCE_STRIDE).unwrap();
            let Some(mut bytes) = queue.write_buffer_with(&self.buffer, offset, size) else {
                self.cached.clear();
                self.count = 0;
                return;
            };
            let (slots, _) = bytes.as_chunks_mut::<{ INSTANCE_STRIDE as usize }>();
            for (slot, data) in slots.iter_mut().zip(&self.cached[first..end]) {
                slot.copy_from_slice(data.map(u32::to_ne_bytes).as_flattened());
            }
        }
        self.count = count as u32;
        self.revision = Some(view.state.revision);
    }
}

/// Builds one extruded shell GPU instance from corner node indices and half-thickness offset.
fn build_shell_extrusion(
    shell: &Shell,
    thickness_m: Option<f64>,
    nodes: &EntityStore<NodeId, Node>,
) -> Option<Instance> {
    let offset = shell_extrusion_offset(shell, thickness_m?, nodes)?;
    // Repeating C collapses the second cap triangle and the C-D side.
    let ids = match shell.nodes {
        ShellNodes::Triangle([a, b, c]) => [a, b, c, c],
        ShellNodes::Quad(ids) => ids,
    };
    let [a, b, c, d] = [
        nodes.dense_index(ids[0])? as u32,
        nodes.dense_index(ids[1])? as u32,
        nodes.dense_index(ids[2])? as u32,
        nodes.dense_index(ids[3])? as u32,
    ];
    let [x, y, z] = offset.map(f32::to_bits);
    Some([a, b, c, d, 0, 0, x, y, z])
}

/// Creates the unit vertex template for extruded shell faces and perimeter sides.
fn create_shell_extrusion_template(device: &wgpu::Device) -> wgpu::Buffer {
    // Frame templates use x=0 or 1. Shell vertices carry a corner and offset
    // sign, followed by the cap normal sign or the directed side edge.
    let mut bytes = Vec::with_capacity(VERTICES as usize * size_of::<[f32; 6]>());
    let mut emit = |vertex: [f32; 6]| {
        bytes.extend_from_slice(vertex.map(f32::to_ne_bytes).as_flattened());
    };
    for i in [0.0, 1.0, 2.0, 0.0, 2.0, 3.0] {
        emit([2.0, i, 1.0, 1.0, 0.0, 0.0]);
    }
    for i in [0.0, 2.0, 1.0, 0.0, 3.0, 2.0] {
        emit([2.0, i, -1.0, -1.0, 0.0, 0.0]);
    }
    for i in 0..4 {
        let a = i as f32;
        let b = ((i + 1) % 4) as f32;
        for (corner, sign) in [(a, -1.0), (b, -1.0), (b, 1.0), (a, -1.0), (b, 1.0), (a, 1.0)] {
            emit([2.0, corner, sign, 0.0, a, b]);
        }
    }
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Shell extrusion template"),
        contents: &bytes,
        usage: wgpu::BufferUsages::VERTEX,
    })
}
