use iced::wgpu;

pub(in super::super) const EXTRUDED_MSAA_SAMPLES: u32 = 4;

pub(super) type RenderKey = ([u32; 17], u32, [u32; 2], u64, u8);

pub(super) fn render_key(
    view_data: &[u32; 36],
    size: [u32; 2],
    model_revision: u64,
    draw_shells: bool,
    draw_frames: bool,
) -> RenderKey {
    let mut camera = [0u32; 17];
    camera[..6].copy_from_slice(&view_data[..6]);
    camera[6..17].copy_from_slice(&view_data[8..19]);
    let flags = u8::from(draw_shells) | (u8::from(draw_frames) << 1);
    (camera, view_data[32], size, model_revision, flags)
}

struct Targets {
    size: [u32; 2],
    msaa: wgpu::TextureView,
    resolve: wgpu::TextureView,
    blit: wgpu::BindGroup,
}

pub(super) struct ExtrudedTarget {
    format: wgpu::TextureFormat,
    blit_pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    targets: Option<Targets>,
    last_key: Option<RenderKey>,
}

impl ExtrudedTarget {
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        blit_pipeline: wgpu::RenderPipeline,
    ) -> Self {
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Extruded blit sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        Self { format, blit_pipeline, sampler, targets: None, last_key: None }
    }

    pub(super) fn clear(&mut self) {
        self.last_key = None;
    }

    pub(super) fn render_pass(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        key: RenderKey,
        draw_fn: impl FnOnce(&mut wgpu::RenderPass<'_>),
    ) {
        let max_dim = device.limits().max_texture_dimension_2d;
        let fb_size = [key.2[0].min(max_dim), key.2[1].min(max_dim)];
        if fb_size[0] == 0 || fb_size[1] == 0 {
            self.clear();
            return;
        }
        if self.targets.as_ref().is_none_or(|t| t.size != fb_size) {
            let extent = wgpu::Extent3d { width: fb_size[0], height: fb_size[1], depth_or_array_layers: 1 };
            let tex = |label, sample_count, usage| {
                device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: extent,
                    mip_level_count: 1,
                    sample_count,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.format,
                    usage,
                    view_formats: &[],
                }).create_view(&Default::default())
            };
            let msaa = tex("Extruded MSAA", EXTRUDED_MSAA_SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT);
            let resolve = tex(
                "Extruded resolve",
                1,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            );
            let blit = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Extruded blit bindings"),
                layout: &self.blit_pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 8, resource: wgpu::BindingResource::TextureView(&resolve) },
                    wgpu::BindGroupEntry { binding: 9, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                ],
            });
            self.targets = Some(Targets { size: fb_size, msaa, resolve, blit });
            self.last_key = None;
        }
        if self.last_key == Some(key) {
            return;
        }
        let Some(t) = &self.targets else { return };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Extruded MSAA pass"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Extruded MSAA pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.msaa,
                    depth_slice: None,
                    resolve_target: Some(&t.resolve),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            draw_fn(&mut pass);
        }
        queue.submit(Some(encoder.finish()));
        self.last_key = Some(key);
    }

    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.last_key.is_some()
            && let Some(t) = &self.targets
        {
            pass.set_pipeline(&self.blit_pipeline);
            pass.set_bind_group(0, &t.blit, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
