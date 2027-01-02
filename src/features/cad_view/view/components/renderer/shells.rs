use std::sync::Arc;
use iced::wgpu;

use crate::app::state::{EntityStore, Node, NodeId, Shell, ShellId, ShellNodes};

// Index the existing node positions. Moving nodes never changes connectivity.
// Reserve two draft segments just before the committed perimeter range.
const FACE: u32 = 6;
const EDGE: u32 = 8;
const DRAFT: u32 = 4;
const BYTES: u64 = size_of::<u32>() as u64;

pub(super) struct ShellInteraction<'a> {
    pub(super) corners: &'a [NodeId],
    pub(super) selected: Arc<Vec<ShellId>>,
    pub(super) hover: Option<ShellId>,
}

pub(super) struct ShellBatch {
    fill: wgpu::RenderPipeline,
    fill_bindings: wgpu::BindGroup,
    edges: wgpu::RenderPipeline,
    edge_bindings: wgpu::BindGroup,
    indices: wgpu::Buffer,
    capacity: u32,
    count: u32,
    revision: (u64, u64),
    draft: Option<([u32; 4], u32)>,
    highlights: wgpu::Buffer,
    selected: Arc<Vec<ShellId>>,
    selected_count: u32,
    hover: Option<u32>,
}

/// Writes face triangle indices and perimeter edge pairs for one shell.
fn write_shell(
    shell: &Shell,
    nodes: &EntityStore<NodeId, Node>,
    face: &mut [u8],
    edge: &mut [u8],
) {
    // Repeating C collapses the second triangle and the extra perimeter segment.
    let [a, b, c, d] = match shell.nodes {
        ShellNodes::Triangle([a, b, c]) => [a, b, c, c],
        ShellNodes::Quad(ids) => ids,
    }.map(|id| (nodes.dense_index(id).unwrap_or(0) as u32).to_ne_bytes());
    face.copy_from_slice([a, b, c, a, c, d].as_flattened());
    edge.copy_from_slice([a, b, b, c, c, d, d, a].as_flattened());
}

/// Allocates a shell index/vertex buffer for `capacity` shells.
fn create_shell_index_buffer(device: &wgpu::Device, capacity: u32) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Shell faces and perimeters"),
        size: u64::from(capacity * (FACE + EDGE) + DRAFT) * BYTES,
        usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(super) fn position_bind_group(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    uniforms: &wgpu::Buffer,
    positions: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Viewport node position bindings"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: positions.as_entire_binding(),
            },
        ],
    })
}

impl ShellBatch {
    /// Creates a new shell face and perimeter batch.
    pub(super) fn new(
        device: &wgpu::Device,
        uniforms: &wgpu::Buffer,
        positions: &wgpu::Buffer,
        fill_bindings: wgpu::BindGroup,
        fill: wgpu::RenderPipeline,
        edges: wgpu::RenderPipeline,
    ) -> Self {
        let capacity = 256;
        let edge_bindings = position_bind_group(device, &edges, uniforms, positions);
        Self {
            fill, fill_bindings, edges, edge_bindings,
            indices: create_shell_index_buffer(device, capacity),
            capacity,
            count: 0,
            revision: (0, 0),
            draft: None,
            highlights: create_shell_index_buffer(device, capacity),
            selected: Arc::default(),
            selected_count: 0,
            hover: None,
        }
    }

    /// Rebinds the node positions storage buffer after capacity growth.
    pub(super) fn rebind_positions(
        &mut self,
        device: &wgpu::Device,
        uniforms: &wgpu::Buffer,
        positions: &wgpu::Buffer,
    ) {
        self.edge_bindings = position_bind_group(device, &self.edges, uniforms, positions);
    }

    /// Uploads changed shell indices, selection highlights, and draft preview edges.
    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        nodes: &EntityStore<NodeId, Node>,
        shells: &EntityStore<ShellId, Shell>,
        interaction: ShellInteraction<'_>,
    ) {
        let revision = (nodes.revision(), shells.revision());
        if self.revision != revision {
            self.count = 0;
            self.selected = Arc::default();
            self.selected_count = 0;
            self.revision = revision;
        }
        let ShellInteraction { corners, selected, hover } = interaction;
        let count = shells.len() as u32;
        if count > self.capacity {
            self.capacity = count.next_power_of_two();
            self.indices = create_shell_index_buffer(device, self.capacity);
            self.count = 0;
            self.draft = None;
        }
        self.hover = hover
            .filter(|id| selected.binary_search(id).is_err())
            .and_then(|id| shells.dense_index(id))
            .map(|i| i as u32);
        // Batch even scattered selections in two draws, reusing the node positions.
        if !Arc::ptr_eq(&self.selected, &selected) {
            let len = selected.len() as u32;
            let bytes = u64::from(len) * u64::from(FACE + EDGE) * BYTES;
            if bytes > self.highlights.size() {
                self.highlights = create_shell_index_buffer(device, len.next_power_of_two());
            }
            let mut written = 0u32;
            if let Some(size) = wgpu::BufferSize::new(bytes) {
                let Some(mut data) = queue.write_buffer_with(&self.highlights, 0, size) else {
                    return;
                };
                let (faces, edges) = data.split_at_mut((len * FACE) as usize * BYTES as usize);
                let (faces, _) = faces.as_chunks_mut::<{ FACE as usize * BYTES as usize }>();
                let (edges, _) = edges.as_chunks_mut::<{ EDGE as usize * BYTES as usize }>();
                for &id in selected.iter() {
                    if let Some(shell) = shells.get(id) {
                        write_shell(shell, nodes, &mut faces[written as usize], &mut edges[written as usize]);
                        written += 1;
                    }
                }
            }
            self.selected_count = written;
            self.selected = selected;
        }
        let draft = match *corners {
            [a, b] => nodes
                .dense_index(a)
                .zip(nodes.dense_index(b))
                .map(|(a, b)| ([0, 0, a as u32, b as u32], 1)),
            [a, b, c] => nodes
                .dense_index(a)
                .zip(nodes.dense_index(b))
                .zip(nodes.dense_index(c))
                .map(|((a, b), c)| ([a as u32, b as u32, b as u32, c as u32], 2)),
            _ => None,
        };
        let draft_start = self.capacity * FACE;
        if draft != self.draft {
            if let Some((ids, _)) = draft {
                queue.write_buffer(
                    &self.indices, u64::from(draft_start) * BYTES,
                    ids.map(u32::to_ne_bytes).as_flattened(),
                );
            }
            self.draft = draft;
        }
        if count <= self.count {
            self.count = count;
            return;
        }
        let write = |start, stride| {
            let offset = u64::from(start + self.count * stride) * BYTES;
            let size = wgpu::BufferSize::new(u64::from((count - self.count) * stride) * BYTES)?;
            queue.write_buffer_with(&self.indices, offset, size)
        };
        let Some(mut faces) = write(0, FACE) else { return };
        let Some(mut edges) = write(draft_start + DRAFT, EDGE) else { return };
        let (faces, _) = faces.as_chunks_mut::<{ FACE as usize * BYTES as usize }>();
        let (edges, _) = edges.as_chunks_mut::<{ EDGE as usize * BYTES as usize }>();
        let destinations = faces.iter_mut().zip(edges);
        for (shell, (face, edge)) in shells.values().skip(self.count as usize).zip(destinations) {
            write_shell(shell, nodes, face, edge);
        }
        self.count = count;
    }

    pub(super) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        positions: &wgpu::Buffer,
        show_shells: bool,
        show_fill: bool,
        show_preview: bool,
    ) {
        if (!show_shells || self.count == 0) && self.draft.is_none() {
            return;
        }
        if show_shells && show_fill && self.count > 0 {
            pass.set_pipeline(&self.fill);
            pass.set_bind_group(0, &self.fill_bindings, &[]);
            pass.set_vertex_buffer(0, positions.slice(..));
            pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..self.count * FACE, 0, 0..1);
            if let Some(i) = self.hover {
                pass.draw_indexed(i * FACE..(i + 1) * FACE, 0, 1..2);
            }
            if self.selected_count > 0 {
                pass.set_index_buffer(self.highlights.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.selected_count * FACE, 0, 2..3);
                if show_preview {
                    pass.draw_indexed(0..self.selected_count * FACE, 0, 3..4);
                }
            }
        }
        let edge_offset = u64::from(self.capacity * FACE) * BYTES;
        let draft_edges = DRAFT / 2;
        let shell_edges = EDGE / 2;
        let preview = self.draft.map_or(0, |(_, len)| len);
        let committed = if show_shells { self.count } else { 0 };
        pass.set_pipeline(&self.edges);
        pass.set_bind_group(0, &self.edge_bindings, &[]);
        pass.set_vertex_buffer(0, self.indices.slice(edge_offset..));
        if preview > 0 || committed > 0 {
            pass.draw(0..6, draft_edges - preview..draft_edges + committed * shell_edges);
        }
        if show_shells {
            if let Some(i) = self.hover {
                let first = draft_edges + i * shell_edges;
                pass.draw(6..12, first..first + shell_edges);
            }
            if self.selected_count > 0 {
                let len = self.selected.len() as u32;
                let sel_offset = u64::from(len * FACE) * BYTES;
                pass.set_vertex_buffer(0, self.highlights.slice(sel_offset..));
                pass.draw(12..18, 0..self.selected_count * shell_edges);
                if show_preview {
                    pass.draw(18..24, 0..self.selected_count * shell_edges);
                }
            }
        }
    }
}
