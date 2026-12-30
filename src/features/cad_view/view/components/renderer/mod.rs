mod deformed;
mod extruded;
mod frame_diagram;
mod labels;
mod loads;
mod local_axes;
mod pipeline;
mod restraints;
mod selection;
mod shell_contour;
mod shells;

use std::collections::BTreeMap;
use std::sync::Arc;

use futures_signals::signal::ReadOnlyMutable;
use iced::{Rectangle, wgpu, widget::shader};

use super::super::Camera;
use crate::core::theme::sizes;
use crate::models::frame_property::FrameProperty;
use crate::models::frame_section::FrameSection;
use crate::models::shell_property::ShellProperty;
use crate::models::shell_section::ShellSectionLibrary;
use crate::models::selection::{SelectionBox, SelectionModel};
use crate::models::visibility::{LoadKind, Visibility};
use crate::models::{geometry::Geometry, load::LoadState, restraint::RestraintMap};
use loads::{FrameBatch, NodalBatch, PrepareContext, ShellBatch};
use local_axes::LocalAxesBatch;
use restraints::RestraintBatch;
use selection::{SelectionFlags, instance_buffer};

const STRIDE: u64 = size_of::<[f32; 3]>() as u64;

#[derive(Debug, Clone)]
pub(super) struct Viewport {
    pub(super) node_hover_only: bool,
    pub(super) model_revision: u64,
    pub(super) materials: ReadOnlyMutable<Vec<crate::models::material::Material>>,
    pub(super) deformed: Option<Arc<crate::models::deformed::DeformedView>>,
    pub(super) frame_force: Option<Arc<crate::models::frame_force::FrameForceView>>,
    pub(super) shell_force: Option<Arc<crate::models::shell_force::ShellForceView>>,
    pub(super) preview: Option<[f64; 3]>,
    pub(super) dark: bool,
    pub(super) geometry: Geometry,
    pub(super) restraints: Arc<RestraintMap>,
    pub(super) frame_properties: ReadOnlyMutable<BTreeMap<usize, FrameProperty>>,
    pub(super) shell_properties: ReadOnlyMutable<BTreeMap<usize, ShellProperty>>,
    pub(super) shell_sections: ReadOnlyMutable<ShellSectionLibrary>,
    pub(super) frame_sections: ReadOnlyMutable<Vec<FrameSection>>,
    pub(super) loads: ReadOnlyMutable<LoadState>,
    pub(super) displayed_case: ReadOnlyMutable<Option<crate::models::load::LoadCaseId>>,
    pub(super) selection: SelectionModel,
    pub(super) camera: Camera,
    pub(super) visible: Visibility,
}

impl Viewport {
    fn uniforms(&self, bounds: &Rectangle, scale: f32, area: Option<SelectionBox>) -> [u32; 36] {
        let draft = self.selection.draft.lock_ref();
        let anchor = draft.frame_start.or_else(|| draft.shell_corners.last().copied());
        let cursor = draft.cursor.filter(|_| anchor.is_some());
        let [sx, sy] = cursor.map_or([0.0; 2], |p| p.screen);
        let [ax, ay] = anchor.map_or([0.0; 2], |i| {
            self.camera.project(self.geometry.nodes.lock_ref()[i].position)
        });
        let [x0, y0, x1, y1] = area.map_or([0.0; 4], |a| {
            [a.start[0], a.start[1], a.end[0], a.end[1]]
        });
        let [x, y] = self.camera.project([0.0; 3]);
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
            x as f32, y as f32, f32::from(self.visible.grid), f32::from(self.visible.axes),
            right[0] as f32, down[0] as f32, right[1] as f32, down[1] as f32,
            right[2] as f32, down[2] as f32, phase(0), phase(1),
            bounds.width, bounds.height, self.camera.pixels_per_unit as f32, f32::from(area.is_some()),
            x0, y0, x1, y1,
            sx, sy, 0.0, 0.0,
            ax as f32, ay as f32, f32::from(anchor.is_some()), f32::from(cursor.is_some()),
            0.0, 0.0, 0.0, 0.0, // Palette index, padding and preview displacement.
        ].map(f32::to_bits);
        // WGSL hover is a pair of integer instance indices after the cursor.
        let hover = draft.cursor.filter(|_| area.is_none());
        data[26] = hover.and_then(|p| p.node).map_or(u32::MAX, |i| i as u32);
        data[27] = hover.filter(|_| !self.node_hover_only)
            .and_then(|p| p.frame).map_or(u32::MAX, |i| i as u32);
        data[32] = u32::from(self.dark);
        if let Some(delta) = self.preview {
            let [px, py] = self.camera.project(delta);
            data[34] = ((px - x) as f32).to_bits();
            data[35] = ((py - y) as f32).to_bits();
        }
        data
    }
}

pub(super) struct Pipeline {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bindings: wgpu::BindGroup,
    uploaded: Option<[u32; 36]>,
    revision: u64,
    frame_pipeline: wgpu::RenderPipeline,
    frame_bindings: wgpu::BindGroup,
    endpoints: wgpu::Buffer,
    frame_flags: SelectionFlags,
    frame_count: u32,
    shells: shells::Batch,
    shell_contour: shell_contour::Batch,
    extruded: extruded::ExtrudedBatch,
    deformed: deformed::Batch,
    frame_diagram: frame_diagram::Batch,
    restraints: RestraintBatch,
    local_axes: LocalAxesBatch,
    nodal_loads: NodalBatch,
    frame_loads: FrameBatch,
    shell_loads: ShellBatch,
    labels: labels::Batch,
    node_pipeline: wgpu::RenderPipeline,
    node_bindings: wgpu::BindGroup,
    positions: wgpu::Buffer,
    node_flags: SelectionFlags,
    count: u32,
}

impl shader::Primitive for Viewport {
    type Pipeline = Pipeline;

    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &shader::Viewport,
    ) {
        let area = self.selection.area();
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
            device, queue, &pipeline.uniforms, &data, fb_size, self.shell_force.as_ref(),
        );

        pipeline.labels.prepare(device, queue, &pipeline.uniforms, self, viewport.scale_factor());
        pipeline.deformed.prepare(device, queue, &pipeline.uniforms, self.deformed.as_ref());
        if let Some(view) = &self.frame_force {
            pipeline.frame_diagram.prepare(device, queue, view);
        }

        // Preserve the unchanged prefix unless multiple deletions happened between draws.
        let change = self.geometry.compaction.get();
        if change.revision != pipeline.revision {
            if change.revision == pipeline.revision + 1 {
                if let Some(first) = change.first_node {
                    pipeline.count = pipeline.count.min(first as u32);
                }
                if let Some(first) = change.first_frame {
                    pipeline.frame_count = pipeline.frame_count.min(first as u32);
                }
                if let Some(first) = change.first_shell {
                    pipeline.shells.invalidate_from(first);
                }
            } else {
                pipeline.shells.invalidate_from(0);
                pipeline.count = 0;
                pipeline.frame_count = 0;
            }
            pipeline.revision = change.revision;
        }
        let nodes = self.geometry.nodes.lock_ref();
        let draft = self.selection.draft.lock_ref();
        pipeline.shells.prepare(
            device, queue, &self.geometry.shells.lock_ref(),
            &draft.shell_corners, self.selection.shells.get_cloned(),
            draft.cursor.filter(|_| area.is_none() && !self.node_hover_only).and_then(|p| p.shell),
        );
        drop(draft);
        if self.visible.nodes && self.visible.restraints {
            pipeline.restraints.prepare(device, queue, &self.restraints, &nodes, change.revision);
        }
        let frames = self.geometry.frames.lock_ref();
        if self.visible.shells && self.visible.extruded {
            pipeline.extruded.prepare_shells(device, queue, self, &nodes);
        }
        if self.visible.frames && self.visible.extruded {
            let properties = self.frame_properties.lock_ref();
            let sections = self.frame_sections.lock_ref();
            pipeline.extruded.prepare_frames(extruded::FrameExtrudedInput {
                device,
                queue,
                revision: change.revision,
                model_revision: self.model_revision,
                nodes: &nodes,
                frames: &frames,
                properties: &properties,
                sections: &sections,
            });
        }
        if self.visible.shells && self.visible.shell_local_axes {
            pipeline.local_axes.prepare_shells(
                device, queue, change, &nodes, &self.geometry.shells.lock_ref(),
            );
        }
        if self.visible.frames && self.visible.frame_local_axes {
            pipeline.local_axes.prepare_frames(device, queue, change, &nodes, &frames);
        }
        if self.visible.nodes && self.visible.node_local_axes {
            pipeline.local_axes.prepare_nodes(device, queue, change, &nodes);
        }
        if self.visible.loads {
            let loads = self.loads.lock_ref();
            let selected = *self.displayed_case.lock_ref();
            let case = super::visible_case(&loads, selected);
            let ctx = PrepareContext {
                device,
                queue,
                visible: self.visible.load_axis,
                revision: change.revision,
            };
            match self.visible.load_kind {
                LoadKind::Node => pipeline.nodal_loads.prepare(&ctx, case.into_iter(), &nodes),
                LoadKind::Frame => pipeline.frame_loads.prepare(&ctx, case.into_iter(), &nodes, &frames),
                LoadKind::Shell => pipeline.shell_loads.prepare(
                    &ctx, case.into_iter(), &nodes, &self.geometry.shells.lock_ref(),
                ),
            }
        }
        let frame_count = frames.len() as u64;
        if frame_count * 2 * STRIDE > pipeline.endpoints.size() {
            let capacity = frame_count.next_power_of_two();
            pipeline.endpoints = instance_buffer(device, capacity * 2 * STRIDE);
            pipeline.frame_flags = SelectionFlags::new(device, capacity);
            pipeline.frame_count = 0;
        }
        pipeline.frame_flags.update(queue, self.selection.frames.get_cloned());
        let first = u64::from(pipeline.frame_count);
        if frame_count > first {
            let size = wgpu::BufferSize::new((frame_count - first) * 2 * STRIDE).unwrap();
            let Some(mut bytes) = queue.write_buffer_with(&pipeline.endpoints, first * 2 * STRIDE, size) else {
                return;
            };
            let indices = frames[first as usize..].iter().flat_map(|f| f.nodes);
            let (endpoints, _) = bytes.as_chunks_mut::<{ STRIDE as usize }>();
            for (dst, i) in endpoints.iter_mut().zip(indices) {
                dst.copy_from_slice(nodes[i].position.map(|v| (v as f32).to_ne_bytes()).as_flattened());
            }
            pipeline.frame_count = frame_count as u32;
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
        pipeline.node_flags.update(queue, self.selection.nodes.get_cloned());
        let start = u64::from(pipeline.count);
        if count > start {
            let size = wgpu::BufferSize::new((count - start) * STRIDE).unwrap();
            let Some(mut bytes) = queue.write_buffer_with(&pipeline.positions, start * STRIDE, size) else {
                return;
            };
            let (positions, _) = bytes.as_chunks_mut::<{ STRIDE as usize }>();
            for (dst, node) in positions.iter_mut().zip(&nodes[start as usize..]) {
                dst.copy_from_slice(node.position.map(|v| (v as f32).to_ne_bytes()).as_flattened());
            }
            pipeline.count = count as u32;
        }
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        pass.set_pipeline(&pipeline.pipeline);
        pass.set_bind_group(0, &pipeline.bindings, &[]);
        pass.draw(0..3, 0..1);
        if self.shell_force.is_some() {
            pipeline.shell_contour.draw(pass);
            pipeline.shells.draw(pass, &pipeline.positions, self.visible.shells, false, self.preview.is_some());
        } else {
            if self.visible.shells && self.visible.extruded {
                pipeline.extruded.draw_shells(pass);
            }
            pipeline.shells.draw(pass, &pipeline.positions, self.visible.shells, true, self.preview.is_some());
        }
        if self.visible.frames && self.visible.extruded {
            pipeline.extruded.draw_frames(pass);
        }
        if self.visible.frames && pipeline.frame_count > 0 {
            pass.set_pipeline(&pipeline.frame_pipeline);
            pass.set_bind_group(0, &pipeline.frame_bindings, &[]);
            pass.set_vertex_buffer(0, pipeline.endpoints.slice(..));
            pass.set_vertex_buffer(1, pipeline.frame_flags.buffer.slice(..));
            pass.draw(0..6, 0..pipeline.frame_count);
            if self.preview.is_some() {
                pipeline.frame_flags.draw_preview(pass);
            }
        }
        if self.frame_force.is_some() {
            pipeline.frame_diagram.draw(pass);
        }
        pipeline.deformed.draw(pass);
        if self.visible.frames && self.visible.frame_local_axes {
            pipeline.local_axes.draw_frames(pass);
        }
        if self.visible.shells && self.visible.shell_local_axes {
            pipeline.local_axes.draw_shells(pass);
        }
        if self.visible.loads && self.visible.load_kind == LoadKind::Frame {
            pipeline.frame_loads.draw(pass);
        }
        if self.visible.loads && self.visible.load_kind == LoadKind::Shell {
            pipeline.shell_loads.draw(pass);
        }
        if self.visible.nodes && self.visible.restraints {
            pipeline.restraints.draw(pass);
        }
        if self.visible.nodes && self.visible.node_local_axes {
            pipeline.local_axes.draw_nodes(pass);
        }
        if self.visible.loads && self.visible.load_kind == LoadKind::Node {
            pipeline.nodal_loads.draw(pass);
        }
        if self.visible.nodes && pipeline.count > 0 {
            pass.set_pipeline(&pipeline.node_pipeline);
            pass.set_bind_group(0, &pipeline.node_bindings, &[]);
            pass.set_vertex_buffer(0, pipeline.positions.slice(..));
            pass.set_vertex_buffer(1, pipeline.node_flags.buffer.slice(..));
            pass.draw(0..6, 0..pipeline.count);
            if self.preview.is_some() {
                pipeline.node_flags.draw_preview(pass);
            }
        }
        pipeline.labels.draw(pass);
        true
    }
}
