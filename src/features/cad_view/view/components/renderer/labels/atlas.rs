use std::collections::HashMap;

use iced::advanced::graphics::text::cosmic_text as ct;
use iced::wgpu;

use crate::core::theme::{sizes, typography};

pub(super) const FAST_COUNT: usize = 97;
const WIDTH: usize = 2048;

pub(super) fn fast_index(c: char) -> Option<usize> {
    match c {
        ' '..='~' => Some(c as usize - 0x20),
        '·' => Some(95),
        '²' => Some(96),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub(super) struct Tile {
    pub rect: [u16; 4],
    pub left: i32,
    pub top: i32,
}

#[derive(Clone, Copy)]
pub(super) struct PlacedGlyph {
    pub rect: [u16; 4],
    pub x_offset: f32,
    pub y_offset: f32,
}

#[derive(Clone, Copy, Default)]
pub(super) struct AsciiEntry {
    pub advance_px: f32,
    pub glyph: Option<PlacedGlyph>,
}

pub(super) struct AsciiTable {
    pub line_y: f32,
    pub entries: [AsciiEntry; FAST_COUNT],
}

impl AsciiTable {
    pub(super) fn build(
        fonts: &mut ct::FontSystem,
        rasterizer: &mut ct::SwashCache,
        atlas: &mut Atlas,
        scale: f32,
        max_height: usize,
    ) -> Self {
        let metrics = ct::Metrics::new(typography::CAPTION, sizes::LABEL_LINE_HEIGHT);
        let mut buffer = ct::Buffer::new(fonts, metrics);
        buffer.set_wrap(fonts, ct::Wrap::None);

        let mut line_y = 0.0;
        let mut line_y_set = false;
        let mut entries = [AsciiEntry::default(); FAST_COUNT];
        let mut utf8 = [0u8; 4];

        for (idx, entry) in entries.iter_mut().enumerate() {
            let ch = match idx {
                95 => '·',
                96 => '²',
                _ => (0x20 + idx as u8) as char,
            };
            let s = ch.encode_utf8(&mut utf8);
            buffer.set_text(fonts, s, &ct::Attrs::new(), ct::Shaping::Basic, None);
            if let Some(run) = buffer.layout_runs().next() {
                if !line_y_set {
                    line_y = run.line_y;
                    line_y_set = true;
                }
                if let Some(glyph) = run.glyphs.first() {
                    let physical = glyph.physical((0.0, 0.0), scale);
                    atlas.ensure(fonts, rasterizer, physical.cache_key, max_height);
                    let tile = atlas.tile(&physical.cache_key);
                    *entry = AsciiEntry {
                        advance_px: glyph.w * scale,
                        glyph: tile.map(|t| PlacedGlyph {
                            rect: t.rect,
                            x_offset: (physical.x + t.left) as f32,
                            y_offset: (physical.y - t.top) as f32,
                        }),
                    };
                }
            }
        }

        Self { line_y, entries }
    }
}

#[derive(Default)]
pub(super) struct Atlas {
    tiles: HashMap<ct::CacheKey, Option<Tile>>,
    pixels: Vec<u8>,
    x: usize,
    y: usize,
    bottom: usize,
    dirty: bool,
    bindings: Option<wgpu::BindGroup>,
}

impl Atlas {
    pub(super) fn reset(&mut self) {
        self.tiles.clear();
        self.pixels.clear();
        self.x = 0;
        self.y = 0;
        self.bottom = 0;
        self.dirty = false;
        self.bindings = None;
    }

    pub(super) fn contains(&self, key: &ct::CacheKey) -> bool {
        self.tiles.contains_key(key)
    }

    pub(super) fn tile(&self, key: &ct::CacheKey) -> Option<Tile> {
        self.tiles.get(key).copied().flatten()
    }

    /// Returns `false` when the glyph needs a fresh texture page.
    pub(super) fn ensure(
        &mut self,
        fonts: &mut ct::FontSystem,
        rasterizer: &mut ct::SwashCache,
        key: ct::CacheKey,
        height: usize,
    ) -> bool {
        if self.tiles.contains_key(&key) {
            return true;
        }
        let Some(image) = rasterizer.get_image(fonts, key).as_ref() else {
            self.tiles.insert(key, None);
            return true;
        };
        let p = image.placement;
        let (w, h) = (p.width as usize, p.height as usize);
        if w == 0 || h == 0 || w > WIDTH || h > height {
            self.tiles.insert(key, None);
            return true;
        }
        if self.x + w > WIDTH {
            self.x = 0;
            self.y = self.bottom;
        }
        if self.y + h > height {
            return false;
        }
        self.bottom = self.bottom.max(self.y + h);
        self.pixels.resize(WIDTH * self.bottom, 0);
        for (i, dst) in self.pixels.as_chunks_mut::<WIDTH>().0[self.y..self.y + h]
            .iter_mut()
            .enumerate()
        {
            let row = &mut dst[self.x..self.x + w];
            match image.content {
                ct::SwashContent::Mask => row.copy_from_slice(&image.data[i * w..(i + 1) * w]),
                ct::SwashContent::Color => {
                    for (pixel, rgba) in row.iter_mut().zip(&image.data.as_chunks::<4>().0[i * w..]) {
                        *pixel = rgba[3];
                    }
                }
                ct::SwashContent::SubpixelMask => {
                    for (pixel, rgb) in row.iter_mut().zip(&image.data.as_chunks::<3>().0[i * w..]) {
                        *pixel = rgb[0].max(rgb[1]).max(rgb[2]);
                    }
                }
            }
        }
        let rect = [self.x, self.y, w, h].map(|n| n as u16);
        self.x += w;
        self.tiles.insert(key, Some(Tile { rect, left: p.left, top: p.top }));
        self.dirty = true;
        true
    }

    pub(super) fn bind_group(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        uniforms: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        if !self.dirty
            && let Some(bindings) = &self.bindings
        {
            return bindings.clone();
        }
        let height = self.bottom.max(1);
        let size = wgpu::Extent3d {
            width: WIDTH as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("CAD glyph masks"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        if self.bottom > 0 {
            queue.write_texture(
                texture.as_image_copy(),
                &self.pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(size.width),
                    rows_per_image: None,
                },
                size,
            );
        }
        let view = texture.create_view(&Default::default());
        let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("CAD labels"),
            layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
            ],
        });
        self.dirty = false;
        self.bindings.insert(bindings).clone()
    }
}
