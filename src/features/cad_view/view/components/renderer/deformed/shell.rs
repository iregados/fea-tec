use crate::core::domain::output::deformed::shell_deformed;
use iced::wgpu;

use super::super::{STRIDE, instance_buffer};
use super::{CURVE_STRIDE, DRAW_INTERVALS, SHELL_PATCH_DIVS};
use crate::models::output::deformed::{DeformedShell, DeformedShellCorners};

const PATCH_STRIDE: u64 = 12 * size_of::<[f32; 4]>() as u64;

pub(super) struct ShellBatch {
    fill_pipeline: wgpu::RenderPipeline,
    fill_bindings: wgpu::BindGroup,
    patch_buffer: wgpu::Buffer,
    shell_count: u32,
    edge_pipeline: wgpu::RenderPipeline,
    edge_bindings: wgpu::BindGroup,
    edge_buffer: wgpu::Buffer,
    edge_count: u32,
}

fn storage_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Deformed shell patches"),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn shell_fill_bind_group(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    uniforms: &wgpu::Buffer,
    patches: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Deformed shell fill bindings"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: patches.as_entire_binding(),
            },
        ],
    })
}

impl ShellBatch {
    pub(super) fn new(
        device: &wgpu::Device,
        uniforms: &wgpu::Buffer,
        fill_pipeline: wgpu::RenderPipeline,
        edge_bindings: wgpu::BindGroup,
        edge_pipeline: wgpu::RenderPipeline,
    ) -> Self {
        let patch_buffer = storage_buffer(device, PATCH_STRIDE);
        let fill_bindings =
            shell_fill_bind_group(device, &fill_pipeline, uniforms, &patch_buffer);
        Self {
            fill_pipeline,
            fill_bindings,
            patch_buffer,
            shell_count: 0,
            edge_pipeline,
            edge_bindings,
            edge_buffer: instance_buffer(device, CURVE_STRIDE),
            edge_count: 0,
        }
    }

    pub(super) fn clear(&mut self) {
        self.shell_count = 0;
        self.edge_count = 0;
    }

    pub(super) fn set_counts(&mut self, shells: &[DeformedShell]) {
        self.shell_count = shells.len() as u32;
        self.edge_count = shells.iter().map(shell_deformed::edge_count).sum::<usize>() as u32;
    }

    pub(super) fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        uniforms: &wgpu::Buffer,
        shells: &[DeformedShell],
        scale: f64,
    ) {
        self.clear();
        let edge_count: usize = shells.iter().map(shell_deformed::edge_count).sum();
        let (Some(patch_size), Some(edge_size)) = (
            wgpu::BufferSize::new(shells.len() as u64 * PATCH_STRIDE),
            wgpu::BufferSize::new(edge_count as u64 * CURVE_STRIDE),
        ) else {
            return;
        };
        if patch_size.get() > self.patch_buffer.size() {
            self.patch_buffer = storage_buffer(device, patch_size.get());
            self.fill_bindings =
                shell_fill_bind_group(device, &self.fill_pipeline, uniforms, &self.patch_buffer);
        }
        if edge_size.get() > self.edge_buffer.size() {
            self.edge_buffer = instance_buffer(device, edge_size.get());
        }
        let (Some(mut patch_bytes), Some(mut edge_bytes)) = (
            queue.write_buffer_with(&self.patch_buffer, 0, patch_size),
            queue.write_buffer_with(&self.edge_buffer, 0, edge_size),
        ) else {
            return;
        };
        let (patch_dsts, _) = patch_bytes.as_chunks_mut::<{ size_of::<[f32; 4]>() }>();
        let (edge_dsts, _) = edge_bytes.as_chunks_mut::<{ STRIDE as usize }>();
        let mut patch_idx = 0;
        let mut edge_idx = 0;
        for shell in shells {
            let patch = shell_deformed::display_patch(shell, scale);
            for point in &patch {
                let vec4 = [point[0] as f32, point[1] as f32, point[2] as f32, 0.0];
                patch_dsts[patch_idx].copy_from_slice(vec4.map(f32::to_ne_bytes).as_flattened());
                patch_idx += 1;
            }
            let is_quad = matches!(shell.corners, DeformedShellCorners::Quad(_));
            let (edges, count) = shell_deformed::patch_edges(&patch, is_quad);
            for edge in &edges[..count] {
                for point in edge {
                    edge_dsts[edge_idx].copy_from_slice(
                        point.map(|v| (v as f32).to_ne_bytes()).as_flattened(),
                    );
                    edge_idx += 1;
                }
            }
        }
        self.shell_count = shells.len() as u32;
        self.edge_count = edge_count as u32;
    }

    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.shell_count > 0 {
            pass.set_pipeline(&self.fill_pipeline);
            pass.set_bind_group(0, &self.fill_bindings, &[]);
            pass.draw(0..6 * SHELL_PATCH_DIVS * SHELL_PATCH_DIVS, 0..self.shell_count);
        }
        if self.edge_count > 0 {
            pass.set_pipeline(&self.edge_pipeline);
            pass.set_bind_group(0, &self.edge_bindings, &[]);
            pass.set_vertex_buffer(0, self.edge_buffer.slice(..));
            pass.draw(0..2 * (DRAW_INTERVALS + 1), 0..self.edge_count);
        }
    }
}
