use std::sync::{Arc, Weak};

use iced::wgpu;

use crate::app::state::{ShellForceCorners, ShellForceView};
use crate::core::domain::output::forces::shell_force::scale_range;

pub(super) const SHELL_CONTOUR_DIVS: u32 = 2;
const SHELL_STRIDE: u64 = 4 * size_of::<[f32; 4]>() as u64;
const SLOT_PALETTE: usize = 32;

#[derive(PartialEq, Eq)]
struct RenderKey {
    camera: [u32; 17],
    palette: u32,
    size: [u32; 2],
    view_ptr: usize,
}

pub(super) struct ShellContourBatch {
    format: wgpu::TextureFormat,
    contour_pipeline: wgpu::RenderPipeline,
    contour_bindings: wgpu::BindGroup,
    blit_pipeline: wgpu::RenderPipeline,
    blit_bindings: Option<wgpu::BindGroup>,
    sampler: wgpu::Sampler,
    storage: wgpu::Buffer,
    params: wgpu::Buffer,
    color_view: Option<wgpu::TextureView>,
    depth_view: Option<wgpu::TextureView>,
    size: [u32; 2],
    uploaded: Weak<ShellForceView>,
    count: u32,
    last_render: Option<RenderKey>,
    rendered: bool,
}

/// Allocates a storage buffer for shell contour corner positions and scalars.
fn create_contour_storage_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Shell contour corners"),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn contour_bind_group(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    uniforms: &wgpu::Buffer,
    storage: &wgpu::Buffer,
    params: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Shell contour bindings"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 4, resource: storage.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 5, resource: params.as_entire_binding() },
        ],
    })
}

impl ShellContourBatch {
    /// Creates a new offscreen shell contour batch.
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        uniforms: &wgpu::Buffer,
        contour_pipeline: wgpu::RenderPipeline,
        blit_pipeline: wgpu::RenderPipeline,
    ) -> Self {
        let storage = create_contour_storage_buffer(device, SHELL_STRIDE);
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Shell contour params"),
            size: size_of::<[f32; 4]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let contour_bindings = contour_bind_group(device, &contour_pipeline, uniforms, &storage, &params);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Shell contour blit sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        Self {
            format,
            contour_pipeline,
            contour_bindings,
            blit_pipeline,
            blit_bindings: None,
            sampler,
            storage,
            params,
            color_view: None,
            depth_view: None,
            size: [0, 0],
            uploaded: Weak::new(),
            count: 0,
            last_render: None,
            rendered: false,
        }
    }

    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        uniforms: &wgpu::Buffer,
        view_data: &[u32; 36],
        fb_size: [u32; 2],
        view: Option<&Arc<ShellForceView>>,
    ) {
        let Some(view) = view else {
            self.rendered = false;
            self.last_render = None;
            return;
        };

        if self.uploaded.strong_count() == 0 || self.uploaded.as_ptr() != Arc::as_ptr(view) {
            self.upload(device, queue, uniforms, view);
        }

        let max_dim = device.limits().max_texture_dimension_2d;
        let fb_size = [fb_size[0].min(max_dim), fb_size[1].min(max_dim)];
        if self.count == 0 || fb_size[0] == 0 || fb_size[1] == 0 {
            self.rendered = false;
            return;
        }

        if self.size != fb_size || self.color_view.is_none() {
            self.resize_targets(device, fb_size);
        }

        let mut camera = [0u32; 17];
        camera[..6].copy_from_slice(&view_data[..6]);
        camera[6..17].copy_from_slice(&view_data[8..19]);
        let key = RenderKey {
            camera,
            palette: view_data[SLOT_PALETTE],
            size: fb_size,
            view_ptr: Arc::as_ptr(view) as usize,
        };
        if self.rendered && self.last_render.as_ref() == Some(&key) {
            return;
        }

        let (Some(color_view), Some(depth_view)) = (&self.color_view, &self.depth_view) else {
            return;
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Shell contour offscreen pass"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Shell contour offscreen pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.contour_pipeline);
            pass.set_bind_group(0, &self.contour_bindings, &[]);
            pass.draw(0..6 * SHELL_CONTOUR_DIVS * SHELL_CONTOUR_DIVS, 0..self.count);
        }
        queue.submit(Some(encoder.finish()));
        self.last_render = Some(key);
        self.rendered = true;
    }

    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.rendered
            && let Some(bindings) = &self.blit_bindings
        {
            pass.set_pipeline(&self.blit_pipeline);
            pass.set_bind_group(0, bindings, &[]);
            pass.draw(0..3, 0..1);
        }
    }

    fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        uniforms: &wgpu::Buffer,
        view: &Arc<ShellForceView>,
    ) {
        self.count = 0;
        self.last_render = None;
        let Some(size) = wgpu::BufferSize::new(view.shells.len() as u64 * SHELL_STRIDE) else {
            self.uploaded = Arc::downgrade(view);
            return;
        };
        if size.get() > self.storage.size() {
            self.storage = create_contour_storage_buffer(device, size.get().next_power_of_two());
            self.contour_bindings = contour_bind_group(
                device, &self.contour_pipeline, uniforms, &self.storage, &self.params,
            );
        }
        let Some(mut bytes) = queue.write_buffer_with(&self.storage, 0, size) else {
            return;
        };
        let (dst, _) = bytes.as_chunks_mut::<{ size_of::<[f32; 4]>() }>();
        let mut min_pt = [f64::INFINITY; 3];
        let mut max_pt = [f64::NEG_INFINITY; 3];
        // Normalize before narrowing so nearby values with a large offset stay distinct.
        let (range_min, range_max) = scale_range(view);
        let span = range_max - range_min;
        for (i, shell) in view.shells.iter().enumerate() {
            let [a, b, c, d] = match shell.corners {
                ShellForceCorners::Triangle([a, b, c]) => [a, b, c, c],
                ShellForceCorners::Quad(quad) => quad,
            };
            for (j, corner) in [a, b, c, d].into_iter().enumerate() {
                for k in 0..3 {
                    min_pt[k] = min_pt[k].min(corner.position[k]);
                    max_pt[k] = max_pt[k].max(corner.position[k]);
                }
                // A triangle's unused fourth scalar marks it for linear interpolation.
                let scalar = if j == 3 && matches!(shell.corners, ShellForceCorners::Triangle(_)) {
                    -1.0
                } else if span == 0.0 {
                    0.5
                } else {
                    ((corner.value - range_min) / span) as f32
                };
                let vec4 = [
                    corner.position[0] as f32,
                    corner.position[1] as f32,
                    corner.position[2] as f32,
                    scalar,
                ];
                dst[i * 4 + j].copy_from_slice(vec4.map(f32::to_ne_bytes).as_flattened());
            }
        }
        let center: [f64; 3] = std::array::from_fn(|k| 0.5 * (min_pt[k] + max_pt[k]));
        let radius = (0..3).map(|k| (0.5 * (max_pt[k] - min_pt[k])).powi(2)).sum::<f64>().sqrt().max(1e-6);
        let params: [f32; 4] = [
            center[0] as f32, center[1] as f32, center[2] as f32, (1.0 / (2.02 * radius)) as f32,
        ];
        queue.write_buffer(&self.params, 0, params.map(f32::to_ne_bytes).as_flattened());
        self.count = view.shells.len() as u32;
        self.uploaded = Arc::downgrade(view);
    }

    fn resize_targets(&mut self, device: &wgpu::Device, fb_size: [u32; 2]) {
        let extent = wgpu::Extent3d { width: fb_size[0], height: fb_size[1], depth_or_array_layers: 1 };
        let color = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Shell contour color"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let depth = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Shell contour depth"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let color_view = color.create_view(&Default::default());
        let depth_view = depth.create_view(&Default::default());
        self.blit_bindings = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Shell contour blit bindings"),
            layout: &self.blit_pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&color_view) },
                wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        }));
        self.color_view = Some(color_view);
        self.depth_view = Some(depth_view);
        self.size = fb_size;
        self.last_render = None;
    }
}
