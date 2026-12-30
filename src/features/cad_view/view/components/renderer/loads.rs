use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

use iced::wgpu;

use super::instance_buffer;
use crate::models::geometry::{Frame, GLOBAL_AXES, Node, Shell, ShellNodes};
use crate::models::load::{CoordSystem, FrameLoad, LoadCase, NodalLoad, ShellLoad};
use crate::models::visibility::LoadAxis;

pub(super) type LoadMap<T> = Arc<BTreeMap<usize, T>>;
pub(super) type NodalBatch = LoadBatch<NodalLoad, 28, 6>;
// Three quads for the distribution outline and five for arrows.
pub(super) type FrameBatch = LoadBatch<FrameLoad, 40, 48>;
// One instance per loaded face, up to four tight arrow quads.
pub(super) type ShellBatch = LoadBatch<ShellLoad, 60, 24>;

pub(super) fn shell_component(load: &ShellLoad, axis: Option<LoadAxis>) -> Option<(usize, f64)> {
    let axis = axis?;
    load.uniform_kn_m2.into_iter().enumerate()
        .find(|&(i, value)| value != 0.0 && axis.matches(load.coord, i))
}

impl ShellBatch {
    pub(super) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: Self::STRIDE,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x3, 4 => Float32x3
        ],
    };

    pub(super) fn prepare<'a>(
        &mut self,
        ctx: &PrepareContext<'_>,
        loads: impl Iterator<Item = &'a LoadCase> + Clone,
        nodes: &[Node],
        shells: &[Shell],
    ) {
        self.update(ctx, loads, |case| &case.shell_loads, |&id, load| {
            shell_component(load, ctx.visible).map(|(i, value)| {
                let shell = &shells[id];
                // Repeat the last corner to identify triangles without a separate flag.
                let corners = match shell.nodes {
                    ShellNodes::Triangle([a, b, c]) => [a, b, c, c],
                    ShellNodes::Quad(ids) => ids,
                };
                let axis = match load.coord {
                    CoordSystem::Global => GLOBAL_AXES[i],
                    CoordSystem::Local => shell.local_axes[i],
                };
                let [a, b, c, d] = corners.map(|id| nodes[id].position);
                let direction = axis.map(|v| v * value.signum());
                let vectors = [a, b, c, d, direction];
                std::array::from_fn::<_, 15, _>(|j| (vectors[j / 3][j % 3] as f32).to_ne_bytes())
            }).into_iter()
        });
    }
}

pub(super) struct PrepareContext<'a> {
    pub(super) device: &'a wgpu::Device,
    pub(super) queue: &'a wgpu::Queue,
    pub(super) visible: Option<LoadAxis>,
    pub(super) revision: u64,
}

pub(super) struct LoadBatch<T, const BYTES: usize, const VERTICES: u32> {
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    buffer: wgpu::Buffer,
    visible_axis: Option<LoadAxis>,
    geometry_revision: u64,
    uploaded: Vec<Weak<BTreeMap<usize, T>>>,
    instances: Vec<[u8; BYTES]>,
}

impl NodalBatch {
    pub(super) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: Self::STRIDE,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32],
    };

    pub(super) fn prepare<'a>(
        &mut self,
        ctx: &PrepareContext<'_>,
        loads: impl Iterator<Item = &'a LoadCase> + Clone,
        nodes: &[Node],
    ) {
        self.update(ctx, loads, |case| &case.nodal_loads, |&node, load| {
            let element = &nodes[node];
            let [x, y, z] = element.position;
            let axes = match load.coord {
                CoordSystem::Global => GLOBAL_AXES,
                CoordSystem::Local => element.local_axes,
            };
            (0..6).filter_map(move |i| {
                let value = load.get(i);
                if !ctx.visible.is_some_and(|a| a.matches(load.coord, i % 3)) || value == 0.0 {
                    return None;
                }
                let [a, b, c] = axes[i % 3].map(|v| v * value.signum());
                let moment = if i >= 3 { 1.0 } else { 0.0 };
                Some([x, y, z, a, b, c, moment].map(|v| (v as f32).to_ne_bytes()))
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

    pub(super) fn prepare<'a>(
        &mut self,
        ctx: &PrepareContext<'_>,
        loads: impl Iterator<Item = &'a LoadCase> + Clone,
        nodes: &[Node],
        frames: &[Frame],
    ) {
        self.update(ctx, loads, |case| &case.frame_loads, |&frame, load| {
            let element = &frames[frame];
            let [start, end] = element.nodes.map(|i| nodes[i].position);
            let axes = match load.coord {
                CoordSystem::Global => GLOBAL_AXES,
                CoordSystem::Local => element.local_axes,
            };
            let [x, y, z] = start;
            let [u, v, w] = end;
            let mut lane = 0.0;
            (0..3).filter_map(move |i| {
                let value = load.get(i);
                if !ctx.visible.is_some_and(|a| a.matches(load.coord, i)) || value == 0.0 {
                    return None;
                }
                let [a, b, c] = axes[i].map(|v| v * value.signum());
                let offset = lane;
                lane += 1.0;
                Some([x, y, z, u, v, w, a, b, c, offset].map(|v| (v as f32).to_ne_bytes()))
            })
        });
    }
}

impl<T, const B: usize, const V: u32> LoadBatch<T, B, V> {
    const STRIDE: u64 = B as u64;

    pub(super) fn new(
        device: &wgpu::Device, bindings: wgpu::BindGroup, pipeline: wgpu::RenderPipeline,
    ) -> Self {
        Self {
            pipeline,
            bindings,
            buffer: instance_buffer(device, 256 * Self::STRIDE),
            visible_axis: None,
            geometry_revision: 0,
            uploaded: Vec::new(),
            instances: Vec::new(),
        }
    }

    fn update<'a, const N: usize, I: Iterator<Item = [[u8; 4]; N]>>(
        &mut self,
        ctx: &PrepareContext<'_>,
        loads: impl Iterator<Item = &'a LoadCase> + Clone,
        map: fn(&LoadCase) -> &LoadMap<T>,
        encode: impl Fn(&'a usize, &'a T) -> I,
    ) where T: 'a {
        // Reindexing also changes the weak key when geometry is deleted.
        let maps = loads.map(map).filter(|items| !items.is_empty());
        if self.visible_axis == ctx.visible
            && self.geometry_revision == ctx.revision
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
        self.geometry_revision = ctx.revision;
        self.uploaded.clear();
        self.uploaded.extend(maps.map(Arc::downgrade));
    }

    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if !self.instances.is_empty() {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(0..V, 0..self.instances.len() as u32);
        }
    }
}
