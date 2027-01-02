use std::sync::{Arc, Weak};

use iced::wgpu;

use super::{STRIDE, instance_buffer};
use crate::app::state::FrameForceView;

const SEGMENT_STRIDE: u64 = 2 * STRIDE;

pub(super) struct FrameDiagramBatch {
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    buffer: wgpu::Buffer,
    uploaded: Weak<FrameForceView>,
    count: u32,
}

impl FrameDiagramBatch {
    /// Creates a new frame internal force diagram batch.
    pub(super) fn new(
        device: &wgpu::Device,
        bindings: wgpu::BindGroup,
        pipeline: wgpu::RenderPipeline,
    ) -> Self {
        Self {
            pipeline,
            bindings,
            buffer: instance_buffer(device, SEGMENT_STRIDE),
            uploaded: Weak::new(),
            count: 0,
        }
    }

    /// Uploads frame diagram ordinate and outline segments when `view` changes.
    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &Arc<FrameForceView>,
    ) {
        if self.uploaded.strong_count() > 0 && self.uploaded.as_ptr() == Arc::as_ptr(view) {
            return;
        }
        self.uploaded = Weak::new();
        self.count = 0;
        // One ordinate per station and one outline segment per interval.
        let capacity: usize = view.frames.iter()
            .map(|frame| (2 * frame.samples.len()).saturating_sub(1))
            .sum();
        let Some(size) = wgpu::BufferSize::new(capacity as u64 * SEGMENT_STRIDE) else {
            self.uploaded = Arc::downgrade(view);
            return;
        };
        if size.get() > self.buffer.size() {
            self.buffer = instance_buffer(device, size.get());
        }
        let Some(mut bytes) = queue.write_buffer_with(&self.buffer, 0, size) else { return };
        let (segments, _) = bytes.as_chunks_mut::<{ SEGMENT_STRIDE as usize }>();
        let mut line = |a: [f64; 3], b: [f64; 3]| {
            let dst = &mut segments[self.count as usize];
            let points = [a, b].map(|p| p.map(|v| (v as f32).to_ne_bytes()));
            dst.copy_from_slice(points.as_flattened().as_flattened());
            self.count += 1;
        };
        for frame in &view.frames {
            let mut previous = None;
            for sample in &frame.samples {
                let offset = sample.value * view.scale;
                let tip = std::array::from_fn(|i| sample.position[i] + offset * frame.direction[i]);
                if offset != 0.0 {
                    line(sample.position, tip);
                }
                if let Some((last, last_offset)) = previous
                    && (offset != 0.0 || last_offset != 0.0)
                {
                    line(last, tip);
                }
                previous = Some((tip, offset));
            }
        }
        self.uploaded = Arc::downgrade(view);
    }

    /// Draws the frame internal force diagram segments.
    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.count > 0 {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(0..6, 0..self.count);
        }
    }
}
