use std::sync::Arc;

use iced::wgpu;

pub(super) struct SelectionFlags {
    pub(super) buffer: wgpu::Buffer,
    pub(super) selected: Arc<Vec<usize>>,
}

impl SelectionFlags {
    // The second quad uses the same instance buffers with a projected offset.
    pub(super) fn draw_preview(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let (Some(&start), Some(&end)) = (self.selected.first(), self.selected.last()) {
            pass.draw(6..12, start as u32..end as u32 + 1);
        }
    }

    pub(super) fn new(device: &wgpu::Device, capacity: u64) -> Self {
        Self { buffer: instance_buffer(device, capacity * 4), selected: Arc::default() }
    }

    pub(super) fn update(&mut self, queue: &wgpu::Queue, selected: Arc<Vec<usize>>) {
        if Arc::ptr_eq(&self.selected, &selected) {
            return;
        }
        // Sorted indices let us rewrite only the span containing old or new hits.
        let first = self.selected.first().into_iter().chain(selected.first()).min();
        let last = self.selected.last().max(selected.last());
        if let (Some(&first), Some(&last)) = (first, last) {
            let size = wgpu::BufferSize::new((last - first + 1) as u64 * 4).unwrap();
            let offset = first as u64 * 4;
            let Some(mut flags) = queue.write_buffer_with(&self.buffer, offset, size) else {
                return;
            };
            flags.fill(0);
            for &index in selected.iter() {
                let start = (index - first) * 4;
                flags[start..start + 4].copy_from_slice(&1_u32.to_ne_bytes());
            }
        }
        self.selected = selected;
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
