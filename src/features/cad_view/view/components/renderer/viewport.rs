use iced::{Rectangle, wgpu, widget::shader};

use super::super::super::Camera;
use super::deformed::DeformedBatch;
use super::extruded::ExtrudedBatch;
use super::frame_diagram::FrameDiagramBatch;
use super::labels::LabelBatch;
use super::loads::{FrameBatch, NodeBatch, PrepareContext, ShellBatch as LoadShellBatch};
use super::local_axes::LocalAxesBatch;
use super::pipeline;
use super::restraints::RestraintBatch;
use super::selection::{SelectionFlags, instance_buffer};
use super::shell_contour::ShellContourBatch;
use super::shells::{ShellBatch, ShellInteraction};
use crate::app::state::{FrameId, LoadKind, ModelState, NodeId, SelectionBox};
use crate::core::theme::sizes;

pub(super) const STRIDE: u64 = size_of::<[f32; 3]>() as u64;

const SLOT_HOVER_NODE: usize = 26;
const SLOT_HOVER_FRAME: usize = 27;
const SLOT_PALETTE: usize = 32;
const SLOT_PREVIEW_X: usize = 34;
const SLOT_PREVIEW_Y: usize = 35;

#[derive(Debug, Clone)]
pub(in super::super) struct Viewport {
    pub(in super::super) state: ModelState,
    pub(in super::super) dark: bool,
    pub(in super::super) camera: Camera,
}

impl Viewport {
    /// Packs camera, cursor, hover, selection box, and theme palette uniforms for the GPU.
    fn uniforms(&self, bounds: &Rectangle, scale: f32, area: Option<SelectionBox>) -> [u32; 36] {
        let viewport = &self.state.viewport;
        let visible = viewport.visibility;
        let cursor = viewport.cursor;
        let anchor = self.state.creation.frame.start
            .or_else(|| self.state.creation.shell.corners.last().copied());
        let preview_cursor = cursor.filter(|_| anchor.is_some());
        let [sx, sy] = preview_cursor.map_or([0.0; 2], |p| p.screen);

        let project = self.camera.projector();
        let [ax, ay] = anchor.map_or([0.0; 2], |id| {
            self.state
                .geometry
                .nodes
                .get(id)
                .map_or([0.0; 2], |n| project(n.position))
        });
        let [x0, y0, x1, y1] = area.map_or([0.0; 4], |a| {
            [a.start[0], a.start[1], a.end[0], a.end[1]]
        });
        let [x, y] = project([0.0; 3]);
        let [right, down] = self.camera.basis();
        let spacing = self.camera.grid_spacing(sizes::MIN_GRID_SPACING);
        // Reduce each grid phase in f64 before uploading to avoid jitter
        // when the origin is far outside the window.
        let phase = |i: usize| {
            let period = f64::from(sizes::MAJOR_GRID_INTERVAL) * spacing * down[0].hypot(down[1]);
            if period == 0.0 {
                return 0.0;
            }
            ((y * right[i] - x * down[i]) % period) as f32
        };
        let center = bounds.center();
        let mut data = [
            center.x * scale, center.y * scale, scale, spacing as f32,
            x as f32, y as f32, f32::from(visible.grid), f32::from(visible.axes),
            right[0] as f32, down[0] as f32, right[1] as f32, down[1] as f32,
            right[2] as f32, down[2] as f32, phase(0), phase(1),
            bounds.width, bounds.height, self.camera.pixels_per_unit as f32, f32::from(area.is_some()),
            x0, y0, x1, y1,
            sx, sy, 0.0, 0.0,
            ax as f32, ay as f32, f32::from(anchor.is_some()), f32::from(preview_cursor.is_some()),
            0.0, 0.0, 0.0, 0.0,
        ].map(f32::to_bits);
        // WGSL hover is a pair of integer instance indices after the cursor.
        let hover = cursor.filter(|_| area.is_none());
        data[SLOT_HOVER_NODE] = hover
            .and_then(|p| p.node)
            .and_then(|id| self.state.geometry.nodes.dense_index(id))
            .map_or(u32::MAX, |i| i as u32);
        data[SLOT_HOVER_FRAME] = hover
            .filter(|_| !viewport.node_hover_only)
            .and_then(|p| p.frame)
            .and_then(|id| self.state.geometry.frames.dense_index(id))
            .map_or(u32::MAX, |i| i as u32);
        data[SLOT_PALETTE] = u32::from(self.dark);
        if let Some(delta) = viewport.preview {
            let [px, py] = project(delta);
            data[SLOT_PREVIEW_X] = ((px - x) as f32).to_bits();
            data[SLOT_PREVIEW_Y] = ((py - y) as f32).to_bits();
        }
        data
    }
}

pub(in super::super) struct Pipeline {
    pub(super) pipeline: wgpu::RenderPipeline,
    pub(super) uniforms: wgpu::Buffer,
    pub(super) bindings: wgpu::BindGroup,
    pub(super) uploaded: Option<[u32; 36]>,
    pub(super) node_revision: u64,
    pub(super) frame_revision: (u64, u64),
    pub(super) frame_pipeline: wgpu::RenderPipeline,
    pub(super) frame_bindings: wgpu::BindGroup,
    pub(super) endpoints: wgpu::Buffer,
    pub(super) frame_flags: SelectionFlags<FrameId>,
    pub(super) frame_count: u32,
    pub(super) shells: ShellBatch,
    pub(super) shell_contour: ShellContourBatch,
    pub(super) extruded: ExtrudedBatch,
    pub(super) deformed: DeformedBatch,
    pub(super) frame_diagram: FrameDiagramBatch,
    pub(super) restraints: RestraintBatch,
    pub(super) local_axes: LocalAxesBatch,
    pub(super) node_loads: NodeBatch,
    pub(super) frame_loads: FrameBatch,
    pub(super) shell_loads: LoadShellBatch,
    pub(super) labels: LabelBatch,
    pub(super) node_pipeline: wgpu::RenderPipeline,
    pub(super) node_bindings: wgpu::BindGroup,
    pub(super) positions: wgpu::Buffer,
    pub(super) node_flags: SelectionFlags<NodeId>,
    pub(super) count: u32,
}

impl shader::Primitive for Viewport {
    type Pipeline = Pipeline;

    /// Uploads changed uniforms, geometry, selection flags, and active overlays to GPU buffers.
    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &shader::Viewport,
    ) {
        let vp = &self.state.viewport;
        let visible = vp.visibility;
        let area = vp.selection_box;
        let data = self.uniforms(bounds, viewport.scale_factor(), area);
        if pipeline.uploaded != Some(data) {
            queue.write_buffer(&pipeline.uniforms, 0, data.map(u32::to_ne_bytes).as_flattened());
            pipeline.uploaded = Some(data);
        }

        let fb_size = [
            (bounds.width * viewport.scale_factor()).round().max(0.0) as u32,
            (bounds.height * viewport.scale_factor()).round().max(0.0) as u32,
        ];
        pipeline.shell_contour.prepare(
            device, queue, &pipeline.uniforms, &data, fb_size, vp.shell_force.as_ref(),
        );

        pipeline.labels.prepare(device, queue, &pipeline.uniforms, self, viewport.scale_factor());
        pipeline.deformed.prepare(device, queue, &pipeline.uniforms, vp.deformed.as_ref());
        if let Some(view) = &vp.frame_force {
            pipeline.frame_diagram.prepare(device, queue, view);
        }

        let nodes = &self.state.geometry.nodes;
        pipeline.shells.prepare(
            device,
            queue,
            nodes,
            &self.state.geometry.shells,
            ShellInteraction {
                corners: &self.state.creation.shell.corners,
                selected: self.state.selection.shells.clone(),
                hover: vp.cursor
                    .filter(|_| area.is_none() && !vp.node_hover_only)
                    .and_then(|p| p.shell),
            },
        );
        if visible.nodes && visible.restraints {
            pipeline.restraints.prepare(
                device,
                queue,
                &self.state.assignments.restraints,
                nodes,
                self.state.revision,
            );
        }
        let frames = &self.state.geometry.frames;
        let draw_extruded_shells = visible.shells && visible.extruded && vp.shell_force.is_none();
        let draw_extruded_frames = visible.frames && visible.extruded;
        if draw_extruded_shells {
            pipeline.extruded.prepare_shells(device, queue, self, nodes);
        }
        if draw_extruded_frames {
            pipeline.extruded.prepare_frames(
                device,
                queue,
                self.state.revision,
                nodes,
                frames,
                &self.state.assignments.frame_assignments,
                &self.state.definitions.frame_sections,
            );
        }
        if visible.shells && visible.shell_local_axes {
            pipeline.local_axes.prepare_shells(
                device, queue, nodes, &self.state.geometry.shells,
            );
        }
        if visible.frames && visible.frame_local_axes {
            pipeline.local_axes.prepare_frames(device, queue, nodes, frames);
        }
        if visible.nodes && visible.node_local_axes {
            pipeline.local_axes.prepare_nodes(device, queue, nodes);
        }
        if visible.loads {
            let case = vp.displayed_case.and_then(|id| self.state.assignments.loads.get(id));
            let ctx = PrepareContext {
                device,
                queue,
                visible: visible.load_axis,
            };
            match visible.load_kind {
                LoadKind::Node => pipeline.node_loads.prepare(&ctx, case.into_iter(), nodes),
                LoadKind::Frame => pipeline.frame_loads.prepare(&ctx, case.into_iter(), nodes, frames),
                LoadKind::Shell => pipeline.shell_loads.prepare(
                    &ctx, case.into_iter(), nodes, &self.state.geometry.shells,
                ),
            }
        }
        let frame_revision = (nodes.revision(), frames.revision());
        if pipeline.frame_revision != frame_revision {
            pipeline.frame_count = 0;
            pipeline.frame_revision = frame_revision;
            pipeline.frame_flags.invalidate();
        }
        let frame_count = frames.len() as u64;
        if frame_count * 2 * STRIDE > pipeline.endpoints.size() {
            let capacity = frame_count.next_power_of_two();
            pipeline.endpoints = instance_buffer(device, capacity * 2 * STRIDE);
            pipeline.frame_flags = SelectionFlags::new(device, capacity);
            pipeline.frame_count = 0;
        }
        pipeline.frame_flags.update(queue, frames, self.state.selection.frames.clone());
        let first = u64::from(pipeline.frame_count);
        if frame_count > first {
            let size = wgpu::BufferSize::new((frame_count - first) * 2 * STRIDE).unwrap();
            let Some(mut bytes) = queue.write_buffer_with(&pipeline.endpoints, first * 2 * STRIDE, size) else {
                return;
            };
            let indices = frames.values().skip(first as usize).flat_map(|f| f.nodes);
            let (endpoints, _) = bytes.as_chunks_mut::<{ STRIDE as usize }>();
            for (dst, i) in endpoints.iter_mut().zip(indices) {
                let pos = nodes.get(i).map_or([0.0; 3], |n| n.position);
                dst.copy_from_slice(pos.map(|v| (v as f32).to_ne_bytes()).as_flattened());
            }
            pipeline.frame_count = frame_count as u32;
        }
        let node_revision = nodes.revision();
        if pipeline.node_revision != node_revision {
            pipeline.count = 0;
            pipeline.node_revision = node_revision;
            pipeline.node_flags.invalidate();
        }
        let count = nodes.len() as u64;
        if count * STRIDE > pipeline.positions.size() {
            let capacity = count.next_power_of_two();
            pipeline.positions = pipeline::position_buffer(device, capacity * STRIDE);
            pipeline.shells.rebind_positions(device, &pipeline.uniforms, &pipeline.positions);
            pipeline.extruded.rebind_positions(device, &pipeline.uniforms, &pipeline.positions);
            pipeline.node_flags = SelectionFlags::new(device, capacity);
            pipeline.count = 0;
        }
        pipeline.node_flags.update(queue, nodes, self.state.selection.nodes.clone());
        let start = u64::from(pipeline.count);
        if count > start {
            let size = wgpu::BufferSize::new((count - start) * STRIDE).unwrap();
            let Some(mut bytes) = queue.write_buffer_with(&pipeline.positions, start * STRIDE, size) else {
                return;
            };
            let (positions, _) = bytes.as_chunks_mut::<{ STRIDE as usize }>();
            for (dst, node) in positions.iter_mut().zip(nodes.values().skip(start as usize)) {
                dst.copy_from_slice(node.position.map(|v| (v as f32).to_ne_bytes()).as_flattened());
            }
            pipeline.count = count as u32;
        }
        pipeline.extruded.render(
            device,
            queue,
            &data,
            fb_size,
            self.state.revision,
            draw_extruded_shells,
            draw_extruded_frames,
        );
    }

    /// Executes the CAD viewport render pass in back-to-front order.
    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        let vp = &self.state.viewport;
        let visible = vp.visibility;
        let has_preview = vp.preview.is_some();
        pass.set_pipeline(&pipeline.pipeline);
        pass.set_bind_group(0, &pipeline.bindings, &[]);
        pass.draw(0..3, 0..1);
        if vp.shell_force.is_some() {
            pipeline.shell_contour.draw(pass);
            pipeline.extruded.draw(pass);
            pipeline.shells.draw(pass, &pipeline.positions, visible.shells, false, has_preview);
        } else {
            pipeline.extruded.draw(pass);
            pipeline.shells.draw(pass, &pipeline.positions, visible.shells, true, has_preview);
        }
        if visible.frames && pipeline.frame_count > 0 {
            pass.set_pipeline(&pipeline.frame_pipeline);
            pass.set_bind_group(0, &pipeline.frame_bindings, &[]);
            pass.set_vertex_buffer(0, pipeline.endpoints.slice(..));
            pass.set_vertex_buffer(1, pipeline.frame_flags.buffer.slice(..));
            pass.draw(0..6, 0..pipeline.frame_count);
            if has_preview {
                pipeline.frame_flags.draw_preview(pass);
            }
        }
        if vp.frame_force.is_some() {
            pipeline.frame_diagram.draw(pass);
        }
        pipeline.deformed.draw(pass);
        if visible.frames && visible.frame_local_axes {
            pipeline.local_axes.draw_frames(pass);
        }
        if visible.shells && visible.shell_local_axes {
            pipeline.local_axes.draw_shells(pass);
        }
        if visible.loads && visible.load_kind == LoadKind::Frame {
            pipeline.frame_loads.draw(pass);
        }
        if visible.loads && visible.load_kind == LoadKind::Shell {
            pipeline.shell_loads.draw(pass);
        }
        if visible.nodes && visible.restraints {
            pipeline.restraints.draw(pass);
        }
        if visible.nodes && visible.node_local_axes {
            pipeline.local_axes.draw_nodes(pass);
        }
        if visible.loads && visible.load_kind == LoadKind::Node {
            pipeline.node_loads.draw(pass);
        }
        if visible.nodes && pipeline.count > 0 {
            pass.set_pipeline(&pipeline.node_pipeline);
            pass.set_bind_group(0, &pipeline.node_bindings, &[]);
            pass.set_vertex_buffer(0, pipeline.positions.slice(..));
            pass.set_vertex_buffer(1, pipeline.node_flags.buffer.slice(..));
            pass.draw(0..6, 0..pipeline.count);
            if has_preview {
                pipeline.node_flags.draw_preview(pass);
            }
        }
        pipeline.labels.draw(pass);
        true
    }
}
