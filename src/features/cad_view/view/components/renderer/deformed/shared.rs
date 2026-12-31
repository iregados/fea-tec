use std::sync::{Arc, Weak};

use iced::wgpu;

use super::super::STRIDE;
use super::frame::FrameBatch;
use super::shell::ShellBatch;
use crate::models::output::deformed::DeformedView;

pub(in super::super) const DRAW_INTERVALS: u32 = 20;
pub(in super::super) const SHELL_PATCH_DIVS: u32 = 10;
pub(super) const CURVE_STRIDE: u64 = 4 * STRIDE;

pub(in super::super) struct Batch {
    frames: FrameBatch,
    shells: ShellBatch,
    uploaded: Weak<DeformedView>,
}

impl Batch {
    pub(in super::super) fn new(
        device: &wgpu::Device,
        uniforms: &wgpu::Buffer,
        frame_bindings: wgpu::BindGroup,
        frame_pipeline: wgpu::RenderPipeline,
        shell_fill_pipeline: wgpu::RenderPipeline,
        shell_edge_bindings: wgpu::BindGroup,
        shell_edge_pipeline: wgpu::RenderPipeline,
    ) -> Self {
        Self {
            frames: FrameBatch::new(device, frame_bindings, frame_pipeline),
            shells: ShellBatch::new(
                device,
                uniforms,
                shell_fill_pipeline,
                shell_edge_bindings,
                shell_edge_pipeline,
            ),
            uploaded: Weak::new(),
        }
    }

    pub(in super::super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        uniforms: &wgpu::Buffer,
        view: Option<&Arc<DeformedView>>,
    ) {
        let Some(view) = view else {
            self.frames.clear();
            self.shells.clear();
            return;
        };
        let shape = &view.shape;
        if self.uploaded.strong_count() > 0 && self.uploaded.as_ptr() == Arc::as_ptr(view) {
            self.frames.set_count(shape.frames.len());
            self.shells.set_counts(&shape.shells);
            return;
        }
        self.frames.upload(device, queue, &shape.frames, view.scale);
        self.shells.upload(device, queue, uniforms, &shape.shells, view.scale);
        self.uploaded = Arc::downgrade(view);
    }

    pub(in super::super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.shells.draw(pass);
        self.frames.draw(pass);
    }
}
