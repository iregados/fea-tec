use crate::core::domain::output::deformed::frame_deformed::display_controls;
use iced::wgpu;

use super::super::{STRIDE, instance_buffer};
use super::{CURVE_STRIDE, DRAW_INTERVALS};
use crate::models::output::deformed::DeformedFrame;

pub(super) struct FrameBatch {
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    buffer: wgpu::Buffer,
    count: u32,
}

impl FrameBatch {
    pub(super) fn new(
        device: &wgpu::Device,
        bindings: wgpu::BindGroup,
        pipeline: wgpu::RenderPipeline,
    ) -> Self {
        Self {
            pipeline,
            bindings,
            buffer: instance_buffer(device, CURVE_STRIDE),
            count: 0,
        }
    }

    pub(super) fn clear(&mut self) {
        self.count = 0;
    }

    pub(super) fn set_count(&mut self, count: usize) {
        self.count = count as u32;
    }

    pub(super) fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frames: &[DeformedFrame],
        scale: f64,
    ) {
        self.count = 0;
        let Some(size) = wgpu::BufferSize::new(frames.len() as u64 * CURVE_STRIDE) else {
            return;
        };
        if size.get() > self.buffer.size() {
            self.buffer = instance_buffer(device, size.get());
        }
        let Some(mut bytes) = queue.write_buffer_with(&self.buffer, 0, size) else {
            return;
        };
        let points = frames.iter().flat_map(|f| display_controls(f, scale));
        let (controls, _) = bytes.as_chunks_mut::<{ STRIDE as usize }>();
        for (dst, point) in controls.iter_mut().zip(points) {
            dst.copy_from_slice(point.map(|v| (v as f32).to_ne_bytes()).as_flattened());
        }
        self.count = frames.len() as u32;
    }

    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.count > 0 {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(0..2 * (DRAW_INTERVALS + 1), 0..self.count);
        }
    }
}
