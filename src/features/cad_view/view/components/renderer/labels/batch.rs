use std::collections::HashMap;

use iced::advanced::graphics::text::{cosmic_text as ct, font_system};
use iced::wgpu;

use super::atlas::{AsciiTable, Atlas, fast_index};
use super::{Viewport, instance_buffer};
use crate::app::state::{LoadCaseId, Visibility};
use crate::core::theme::{sizes, typography};

#[derive(PartialEq)]
struct LabelCacheKey {
    revision: u64,
    visibility: Visibility,
    case: Option<LoadCaseId>,
    scale: f32,
}

type ShapedRun = (f32, Vec<(ct::CacheKey, i32, i32)>);

pub(in super::super) struct LabelBatch {
    pipeline: wgpu::RenderPipeline,
    key: Option<LabelCacheKey>,
    pages: Vec<LabelPage>,
    rasterizer: ct::SwashCache,
    atlas: Atlas,
    ascii: Option<AsciiTable>,
    atlas_scale: f32,
    scratch: Vec<u8>,
    shaped: HashMap<String, ShapedRun>,
}

struct LabelPage {
    bindings: wgpu::BindGroup,
    instances: wgpu::Buffer,
    count: u32,
}

impl LabelBatch {
    pub(in super::super) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: 32,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x2, 2 => Uint16x4, 3 => Uint32
        ],
    };

    /// Creates a new GPU text label batch.
    pub(in super::super) fn new(pipeline: wgpu::RenderPipeline) -> Self {
        Self {
            pipeline,
            key: None,
            pages: Vec::new(),
            rasterizer: ct::SwashCache::new(),
            atlas: Atlas::default(),
            ascii: None,
            atlas_scale: 0.0,
            scratch: Vec::new(),
            shaped: HashMap::new(),
        }
    }

    /// Rebuilds label glyph instances when model revision, visibility, case, or scale change.
    pub(in super::super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        uniforms: &wgpu::Buffer,
        view: &Viewport,
        scale: f32,
    ) {
        let v = view.state.viewport.visibility;
        let key = LabelCacheKey {
            revision: view.state.revision,
            visibility: v,
            case: view.state.viewport.displayed_case,
            scale,
        };
        if self.key.as_ref() == Some(&key) {
            return;
        }

        if !(v.nodes && v.node_labels
            || v.frames && (v.frame_labels || v.frame_materials || v.frame_sections)
            || v.shells && (v.shell_labels || v.shell_materials || v.shell_sections)
            || v.loads && v.values && v.load_axis.is_some())
        {
            self.pages.clear();
            self.key = Some(key);
            return;
        }

        let limits = device.limits();
        let max_height = limits.max_texture_dimension_2d as usize;
        let max_buf = limits.max_buffer_size;

        if self.atlas_scale != scale || self.ascii.is_none() {
            self.atlas.reset();
            self.shaped.clear();
            let mut system = font_system().write().expect("Iced font system lock poisoned");
            let fonts = system.raw();
            self.ascii = Some(AsciiTable::build(
                fonts,
                &mut self.rasterizer,
                &mut self.atlas,
                scale,
                max_height,
            ));
            self.atlas_scale = scale;
        }

        self.scratch.clear();
        let hint = view.label_bytes_hint().min(max_buf as usize);
        if self.scratch.capacity() < hint {
            self.scratch.reserve(hint - self.scratch.len());
        }

        let bind_layout = self.pipeline.get_bind_group_layout(0);
        let mut pages = 0;
        let flush = |atlas: &mut Atlas, bytes: &mut Vec<u8>, page_list: &mut Vec<LabelPage>, pages: &mut usize| {
            if bytes.is_empty() {
                return;
            }
            let size = bytes.len() as u64;
            let instances = page_list
                .get(*pages)
                .filter(|page| page.instances.size() >= size)
                .map(|page| page.instances.clone())
                .unwrap_or_else(|| instance_buffer(device, size.next_power_of_two().min(max_buf)));
            queue.write_buffer(&instances, 0, bytes);
            let bindings = atlas.bind_group(device, queue, &bind_layout, uniforms);
            let count = (size / Self::LAYOUT.array_stride) as u32;
            let page = LabelPage { instances, bindings, count };
            if *pages == page_list.len() {
                page_list.push(page);
            } else {
                page_list[*pages] = page;
            }
            *pages += 1;
            bytes.clear();
        };

        view.for_each_label(|anchor, text, row| {
            let table = self.ascii.as_ref().expect("ASCII glyph table initialized");
            let mut cursor_x = sizes::LABEL_OFFSET * scale;
            let base_y = (table.line_y + (row as f32 - 0.5) * sizes::LABEL_LINE_HEIGHT) * scale;
            let start_len = self.scratch.len();
            let mut all_fast = true;
            for c in text.chars() {
                let Some(idx) = fast_index(c) else {
                    all_fast = false;
                    break;
                };
                let entry = table.entries[idx];
                if let Some(g) = entry.glyph {
                    if self.scratch.len() as u64 + Self::LAYOUT.array_stride > max_buf {
                        flush(&mut self.atlas, &mut self.scratch, &mut self.pages, &mut pages);
                    }
                    push_instance(
                        &mut self.scratch,
                        anchor,
                        [cursor_x.round() + g.x_offset, base_y + g.y_offset],
                        g.rect,
                        row,
                    );
                }
                cursor_x += entry.advance_px;
            }
            if all_fast {
                return;
            }
            // Non-ASCII fallback: roll back partial fast glyphs if they are still in scratch.
            if self.scratch.len() >= start_len {
                self.scratch.truncate(start_len);
            }

            if !self.shaped.contains_key(text) {
                let mut system = font_system().write().expect("Iced font system lock poisoned");
                let fonts = system.raw();
                let metrics = ct::Metrics::new(typography::CAPTION, sizes::LABEL_LINE_HEIGHT);
                let mut buffer = ct::Buffer::new(fonts, metrics);
                buffer.set_wrap(fonts, ct::Wrap::None);
                buffer.set_text(fonts, text, &ct::Attrs::new(), ct::Shaping::Advanced, None);
                let mut line_y = 0.0;
                let mut glyphs = Vec::new();
                if let Some(run) = buffer.layout_runs().next() {
                    line_y = run.line_y;
                    for glyph in run.glyphs {
                        let physical = glyph.physical((0.0, 0.0), scale);
                        glyphs.push((physical.cache_key, physical.x, physical.y));
                    }
                }
                self.shaped.insert(text.to_owned(), (line_y, glyphs));
            }

            let (line_y, glyphs) = &self.shaped[text];
            let base_y = (*line_y + (row as f32 - 0.5) * sizes::LABEL_LINE_HEIGHT) * scale;
            for &(key, px, py) in glyphs {
                let full = self.scratch.len() as u64 + Self::LAYOUT.array_stride > max_buf;
                let needs_ensure = !self.atlas.contains(&key);
                if full {
                    flush(&mut self.atlas, &mut self.scratch, &mut self.pages, &mut pages);
                }
                if needs_ensure {
                    let mut system = font_system().write().expect("Iced font system lock poisoned");
                    let fonts = system.raw();
                    if !self.atlas.ensure(fonts, &mut self.rasterizer, key, max_height) {
                        flush(&mut self.atlas, &mut self.scratch, &mut self.pages, &mut pages);
                        self.atlas.reset();
                        self.ascii = Some(AsciiTable::build(
                            fonts,
                            &mut self.rasterizer,
                            &mut self.atlas,
                            scale,
                            max_height,
                        ));
                        self.atlas.ensure(fonts, &mut self.rasterizer, key, max_height);
                    }
                }
                let Some(tile) = self.atlas.tile(&key) else { continue };
                let x = sizes::LABEL_OFFSET * scale + (px + tile.left) as f32;
                let y = base_y + (py - tile.top) as f32;
                push_instance(&mut self.scratch, anchor, [x, y], tile.rect, row);
            }
        });
        flush(&mut self.atlas, &mut self.scratch, &mut self.pages, &mut pages);
        self.pages.truncate(pages);
        self.key = Some(key);
    }

    /// Draws all label glyph pages in the current render pass.
    pub(in super::super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.pages.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        for page in &self.pages {
            pass.set_bind_group(0, &page.bindings, &[]);
            pass.set_vertex_buffer(0, page.instances.slice(..));
            pass.draw(0..4, 0..page.count);
        }
    }
}

/// Appends one 32-byte label glyph instance into `bytes`.
fn push_instance(bytes: &mut Vec<u8>, anchor: [f64; 3], offset: [f32; 2], rect: [u16; 4], row: u32) {
    let mut raw = [0u8; 32];
    raw[0..4].copy_from_slice(&(anchor[0] as f32).to_ne_bytes());
    raw[4..8].copy_from_slice(&(anchor[1] as f32).to_ne_bytes());
    raw[8..12].copy_from_slice(&(anchor[2] as f32).to_ne_bytes());
    raw[12..16].copy_from_slice(&offset[0].to_ne_bytes());
    raw[16..20].copy_from_slice(&offset[1].to_ne_bytes());
    raw[20..22].copy_from_slice(&rect[0].to_ne_bytes());
    raw[22..24].copy_from_slice(&rect[1].to_ne_bytes());
    raw[24..26].copy_from_slice(&rect[2].to_ne_bytes());
    raw[26..28].copy_from_slice(&rect[3].to_ne_bytes());
    raw[28..32].copy_from_slice(&row.to_ne_bytes());
    bytes.extend_from_slice(&raw);
}
