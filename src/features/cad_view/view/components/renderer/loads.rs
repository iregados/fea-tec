use std::sync::{Arc, Weak};

use iced::wgpu;

use super::instance_buffer;
use crate::app::state::{
    EntityId, EntityStore, Frame, FrameId, FrameLoad, GLOBAL_AXES, LoadAxis, LoadCase,
    LoadCoordSystem, Node, NodeId, NodeLoad, Shell, ShellId, ShellLoad, ShellNodes,
};
use crate::core::domain::viewport::{is_load_axis_selected, selected_shell_load_component};

pub(super) type NodeBatch = LoadBatch<NodeId, NodeLoad, 28, 6>;
// Three quads for the distribution outline and five for arrows.
pub(super) type FrameBatch = LoadBatch<FrameId, FrameLoad, 40, 48>;
// One instance per loaded face, up to four tight arrow quads.
pub(super) type ShellBatch = LoadBatch<ShellId, ShellLoad, 60, 24>;

impl ShellBatch {
    pub(super) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: Self::STRIDE,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x3, 4 => Float32x3
        ],
    };

    /// Uploads shell load glyphs when load cases, axis filter, or geometry change.
    pub(super) fn prepare<'a>(
        &mut self,
        ctx: &PrepareContext<'_>,
        loads: impl Iterator<Item = &'a LoadCase> + Clone,
        nodes: &EntityStore<NodeId, Node>,
        shells: &EntityStore<ShellId, Shell>,
    ) {
        self.update(ctx, (nodes.revision(), shells.revision()), loads, |case| &case.shell_loads, |id, load| {
            selected_shell_load_component(load, ctx.visible).and_then(|(i, value)| {
                let shell = shells.get(id)?;
                // Repeat the last corner to identify triangles without a separate flag.
                let corners = match shell.nodes {
                    ShellNodes::Triangle([a, b, c]) => [a, b, c, c],
                    ShellNodes::Quad(ids) => ids,
                };
                let axis = match load.coord {
                    LoadCoordSystem::Global => GLOBAL_AXES[i],
                    LoadCoordSystem::Local => shell.local_axes[i],
                };
                let [a, b, c, d] = [
                    nodes.get(corners[0])?.position,
                    nodes.get(corners[1])?.position,
                    nodes.get(corners[2])?.position,
                    nodes.get(corners[3])?.position,
                ];
                let direction = axis.map(|v| v * value.signum());
                let vectors = [a, b, c, d, direction];
                Some(std::array::from_fn::<_, 15, _>(|j| (vectors[j / 3][j % 3] as f32).to_ne_bytes()))
            }).into_iter()
        });
    }
}

pub(super) struct PrepareContext<'a> {
    pub(super) device: &'a wgpu::Device,
    pub(super) queue: &'a wgpu::Queue,
    pub(super) visible: Option<LoadAxis>,
}

pub(super) struct LoadBatch<Id, T, const BYTES: usize, const VERTICES: u32> {
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    buffer: wgpu::Buffer,
    visible_axis: Option<LoadAxis>,
    geometry_revision: (u64, u64),
    uploaded: Vec<Weak<EntityStore<Id, T>>>,
    instances: Vec<[u8; BYTES]>,
}

impl NodeBatch {
    pub(super) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: Self::STRIDE,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32],
    };

    /// Uploads node load glyphs when load cases, axis filter, or node positions change.
    pub(super) fn prepare<'a>(
        &mut self,
        ctx: &PrepareContext<'_>,
        loads: impl Iterator<Item = &'a LoadCase> + Clone,
        nodes: &EntityStore<NodeId, Node>,
    ) {
        self.update(ctx, (nodes.revision(), 0), loads, |case| &case.node_loads, |node, load| {
            nodes.get(node).into_iter().flat_map(move |element| {
                let [x, y, z] = element.position;
                let axes = match load.coord {
                    LoadCoordSystem::Global => GLOBAL_AXES,
                    LoadCoordSystem::Local => element.local_axes,
                };
                (0..6).filter_map(move |i| {
                    let value = load.get(i);
                    if !is_load_axis_selected(ctx.visible, load.coord, i % 3) || value == 0.0 {
                        return None;
                    }
                    let [a, b, c] = axes[i % 3].map(|v| v * value.signum());
                    let moment = if i >= 3 { 1.0 } else { 0.0 };
                    Some([x, y, z, a, b, c, moment].map(|v| (v as f32).to_ne_bytes()))
                })
            })
        });
    }
}

impl FrameBatch {
    pub(super) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: Self::STRIDE,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32],
    };

    /// Uploads frame load glyphs when load cases, axis filter, or geometry change.
    pub(super) fn prepare<'a>(
        &mut self,
        ctx: &PrepareContext<'_>,
        loads: impl Iterator<Item = &'a LoadCase> + Clone,
        nodes: &EntityStore<NodeId, Node>,
        frames: &EntityStore<FrameId, Frame>,
    ) {
        self.update(ctx, (nodes.revision(), frames.revision()), loads, |case| &case.frame_loads, |frame, load| {
            frames.get(frame).and_then(|element| {
                let start = nodes.get(element.nodes[0])?.position;
                let end = nodes.get(element.nodes[1])?.position;
                Some((element, start, end))
            }).into_iter().flat_map(move |(element, start, end)| {
                let axes = match load.coord {
                    LoadCoordSystem::Global => GLOBAL_AXES,
                    LoadCoordSystem::Local => element.local_axes,
                };
                let [x, y, z] = start;
                let [u, v, w] = end;
                let mut lane = 0.0;
                (0..3).filter_map(move |i| {
                    let value = load.get(i);
                    if !is_load_axis_selected(ctx.visible, load.coord, i) || value == 0.0 {
                        return None;
                }
                let [a, b, c] = axes[i].map(|v| v * value.signum());
                let offset = lane;
                lane += 1.0;
                Some([x, y, z, u, v, w, a, b, c, offset].map(|v| (v as f32).to_ne_bytes()))
                })
            })
        });
    }
}

impl<Id: EntityId + 'static, T, const B: usize, const V: u32> LoadBatch<Id, T, B, V> {
    const STRIDE: u64 = B as u64;

    /// Creates a new load instance batch.
    pub(super) fn new(
        device: &wgpu::Device, bindings: wgpu::BindGroup, pipeline: wgpu::RenderPipeline,
    ) -> Self {
        Self {
            pipeline,
            bindings,
            buffer: instance_buffer(device, 256 * Self::STRIDE),
            visible_axis: None,
            geometry_revision: (0, 0),
            uploaded: Vec::new(),
            instances: Vec::new(),
        }
    }

    /// Rebuilds and uploads changed load instances when inputs or geometry revisions differ.
    fn update<'a, const N: usize, I: Iterator<Item = [[u8; 4]; N]>>(
        &mut self,
        ctx: &PrepareContext<'_>,
        geometry_revision: (u64, u64),
        loads: impl Iterator<Item = &'a LoadCase> + Clone,
        map: fn(&LoadCase) -> &Arc<EntityStore<Id, T>>,
        encode: impl Fn(Id, &'a T) -> I,
    ) where T: 'a {
        // Reindexing also changes the weak key when geometry is deleted.
        let maps = loads.map(map).filter(|items| !items.is_empty());
        if self.visible_axis == ctx.visible
            && self.geometry_revision == geometry_revision
            && self.uploaded.iter().all(|w| w.strong_count() > 0)
            && self.uploaded.iter().map(Weak::as_ptr).eq(maps.clone().map(Arc::as_ptr))
        {
            return;
        }
        let mut count = 0;
        let mut first = usize::MAX;
        let mut end = 0;
        for (id, load) in maps.clone().flat_map(|items| items.iter()) {
            for instance in encode(id, load) {
                let bytes = instance.as_flattened();
                if self.instances.len() == count {
                    self.instances.push([0; B]);
                } else if self.instances[count] == *bytes {
                    count += 1;
                    continue;
                }
                self.instances[count].copy_from_slice(bytes);
                first = first.min(count);
                count += 1;
                end = count;
            }
        }
        self.instances.truncate(count);
        if count as u64 * Self::STRIDE > self.buffer.size() {
            self.buffer = instance_buffer(ctx.device, count.next_power_of_two() as u64 * Self::STRIDE);
            first = 0;
            end = count;
        }
        if first < end {
            ctx.queue.write_buffer(&self.buffer, first as u64 * Self::STRIDE,
                self.instances[first..end].as_flattened());
        }
        self.visible_axis = ctx.visible;
        self.geometry_revision = geometry_revision;
        self.uploaded.clear();
        self.uploaded.extend(maps.map(Arc::downgrade));
    }

    /// Draws all load instances in the current render pass.
    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if !self.instances.is_empty() {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(0..V, 0..self.instances.len() as u32);
        }
    }
}
