use std::sync::Arc;

use iced::wgpu;

use crate::models::utils::{EntityId, EntityStore};

pub(super) struct SelectionFlags<Id> {
    pub(super) buffer: wgpu::Buffer,
    source: Arc<Vec<Id>>,
    dense: Vec<usize>,
}

impl<Id: EntityId> SelectionFlags<Id> {
    // The second quad uses the same instance buffers with a projected offset.
    pub(super) fn draw_preview(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let (Some(&start), Some(&end)) = (self.dense.first(), self.dense.last()) {
            pass.draw(6..12, start as u32..end as u32 + 1);
        }
    }

    pub(super) fn new(device: &wgpu::Device, capacity: u64) -> Self {
        Self {
            buffer: instance_buffer(device, capacity * 4),
            source: Arc::default(),
            dense: Vec::new(),
        }
    }

    pub(super) fn update<T>(
        &mut self,
        queue: &wgpu::Queue,
        store: &EntityStore<Id, T>,
        selected: Arc<Vec<Id>>,
    ) {
        if Arc::ptr_eq(&self.source, &selected) {
            return;
        }
        let mut new_dense: Vec<usize> = selected.iter().filter_map(|&id| store.dense_index(id)).collect();
        new_dense.sort_unstable();
        // Sorted indices let us rewrite only the span containing old or new hits.
        let first = self.dense.first().into_iter().chain(new_dense.first()).min();
        let last = self.dense.last().max(new_dense.last());
        if let (Some(&first), Some(&last)) = (first, last) {
            let size = wgpu::BufferSize::new((last - first + 1) as u64 * 4).unwrap();
            let offset = first as u64 * 4;
            let Some(mut flags) = queue.write_buffer_with(&self.buffer, offset, size) else {
                return;
            };
            flags.fill(0);
            for &index in &new_dense {
                let start = (index - first) * 4;
                flags[start..start + 4].copy_from_slice(&1_u32.to_ne_bytes());
            }
        }
        self.source = selected;
        self.dense = new_dense;
    }
}

pub(super) fn instance_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Geometry instances"),
        size,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
