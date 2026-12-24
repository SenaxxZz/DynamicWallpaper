use std::collections::HashMap;
use std::path::PathBuf;

use ab_glyph::{point, Font, FontArc, GlyphId, PxScale, ScaleFont};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontId {
    Regular = 0,
    Bold = 1,
    Icons = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug)]
pub struct TextQuad {
    pub rect: [f32; 4],
    pub uv: [f32; 4],
    pub color: [f32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct GlyphKey {
    font: u8,
    size_px: u32,
    glyph: u16,
}

#[derive(Clone, Copy, Debug)]
struct GlyphInfo {
    uv: [f32; 4],
    offset: [f32; 2],
    size: [f32; 2],
    advance: f32,
    valid: bool,
}

pub struct TextRenderer {
    fonts: [FontArc; 4],
    atlas_size: u32,
    atlas_texture: wgpu::Texture,
    atlas_view: wgpu::TextureView,
    queue: wgpu::Queue,
    cache: HashMap<GlyphKey, GlyphInfo>,
    shelf_x: u32,
    shelf_y: u32,
    shelf_h: u32,
    pub uploaded_glyphs: u32,
}

fn font_paths() -> [Vec<PathBuf>; 4] {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let fonts = PathBuf::from(windir).join("Fonts");
    [
        vec![fonts.join("segoeui.ttf"), fonts.join("arial.ttf")],
        vec![fonts.join("segoeuib.ttf"), fonts.join("arialbd.ttf"), fonts.join("arial.ttf")],
        vec![fonts.join("segoeuil.ttf"), fonts.join("segoeui.ttf"), fonts.join("arial.ttf")],
        vec![fonts.join("segmdl2.ttf"), fonts.join("SegoeIcons.ttf"), fonts.join("segoeui.ttf")],
    ]
}

fn load_font(candidates: &[PathBuf]) -> Result<FontArc, String> {
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = FontArc::try_from_vec(bytes) {
                return Ok(font);
            }
        }
    }
    Err(format!("No usable font found among {:?}", candidates))
}

impl TextRenderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Result<Self, String> {
        let paths = font_paths();
        let regular = load_font(&paths[0])?;
        let bold = load_font(&paths[1]).unwrap_or_else(|_| regular.clone());
        let light = load_font(&paths[2]).unwrap_or_else(|_| regular.clone());
        let icons = load_font(&paths[3]).unwrap_or_else(|_| regular.clone());
        let atlas_size = 2048u32;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("glyph atlas"),
            size: wgpu::Extent3d {
                width: atlas_size,
                height: atlas_size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let atlas_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Ok(Self {
            fonts: [regular, bold, light, icons],
            atlas_size,
            atlas_texture: texture,
            atlas_view,
            queue: queue.clone(),
            cache: HashMap::with_capacity(1024),
            shelf_x: 1,
            shelf_y: 1,
            shelf_h: 0,
            uploaded_glyphs: 0,
        })
    }

    pub fn atlas_view(&self) -> &wgpu::TextureView {
        &self.atlas_view
    }

    fn font(&self, id: FontId) -> &FontArc {
        &self.fonts[id as usize]
    }

    fn alloc(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        let pad = 1u32;
        if self.shelf_x + w + pad > self.atlas_size {
            self.shelf_x = 1;
            self.shelf_y += self.shelf_h + pad;
            self.shelf_h = 0;
        }
        if self.shelf_y + h + pad > self.atlas_size {
            return None;
        }
        let pos = (self.shelf_x, self.shelf_y);
        self.shelf_x += w + pad;
        self.shelf_h = self.shelf_h.max(h);
        Some(pos)
    }

    fn glyph_info(&mut self, font_id: FontId, size_px: u32, ch: char) -> GlyphInfo {
        let glyph_id = self.font(font_id).glyph_id(ch);
        let key = GlyphKey {
            font: font_id as u8,
            size_px,
            glyph: glyph_id.0,
        };
        if let Some(info) = self.cache.get(&key) {
            return *info;
        }
        let font = self.font(font_id).clone();
        let scaled = font.as_scaled(PxScale::from(size_px as f32));
        let advance = scaled.h_advance(glyph_id);
        let mut info = GlyphInfo {
            uv: [0.0; 4],
            offset: [0.0; 2],
            size: [0.0; 2],
            advance,
            valid: false,
        };
        let glyph = glyph_id.with_scale_and_position(size_px as f32, point(0.0, 0.0));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            let gw = bounds.width() as u32;
            let gh = bounds.height() as u32;
            if gw > 0 && gh > 0 {
                let bw = gw + 2;
                let bh = gh + 2;
                let mut bitmap = vec![0u8; (bw * bh) as usize];
                outlined.draw(|x, y, c| {
                    let px = x + 1;
                    let py = y + 1;
                    if px < bw && py < bh {
                        bitmap[(py * bw + px) as usize] = (c.clamp(0.0, 1.0) * 255.0).round() as u8;
                    }
                });
                if let Some((ax, ay)) = self.alloc(bw, bh) {
                    self.queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &self.atlas_texture,
                            mip_level: 0,
                            origin: wgpu::Origin3d { x: ax, y: ay, z: 0 },
                            aspect: wgpu::TextureAspect::All,
                        },
                        &bitmap,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(bw),
                            rows_per_image: Some(bh),
                        },
                        wgpu::Extent3d {
                            width: bw,
                            height: bh,
                            depth_or_array_layers: 1,
                        },
                    );
                    let inv = 1.0 / self.atlas_size as f32;
                    info.uv = [
                        ax as f32 * inv,
                        ay as f32 * inv,
                        (ax + bw) as f32 * inv,
                        (ay + bh) as f32 * inv,
                    ];
                    info.offset = [bounds.min.x - 1.0, bounds.min.y - 1.0];
                    info.size = [bw as f32, bh as f32];
                    info.valid = true;
                    self.uploaded_glyphs += 1;
                }
            }
        }
        self.cache.insert(key, info);
        info
    }

    pub fn measure(&self, text: &str, font_id: FontId, size_px: f32) -> f32 {
        let size = size_px.round().max(1.0) as u32;
        let font = self.font(font_id);
        let scaled = font.as_scaled(PxScale::from(size as f32));
        let mut width = 0.0f32;
        let mut prev: Option<GlyphId> = None;
        for ch in text.chars() {
            let gid = font.glyph_id(ch);
            if let Some(p) = prev {
                width += scaled.kern(p, gid);
            }
            width += scaled.h_advance(gid);
            prev = Some(gid);
        }
        width
    }

    fn measure_with_cache(&mut self, text: &str, font_id: FontId, size_px: u32) -> f32 {
        let font = self.font(font_id).clone();
        let scaled = font.as_scaled(PxScale::from(size_px as f32));
        let mut width = 0.0f32;
        let mut prev: Option<GlyphId> = None;
        for ch in text.chars() {
            let gid = font.glyph_id(ch);
            if let Some(p) = prev {
                width += scaled.kern(p, gid);
            }
            width += scaled.h_advance(gid);
            prev = Some(gid);
        }
        width
    }

    fn wrap_lines(&mut self, text: &str, font_id: FontId, size_px: u32, max_width: Option<f32>, max_lines: usize) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let limit = max_width.unwrap_or(f32::INFINITY);
        for paragraph in text.split('\n') {
            if paragraph.is_empty() {
                lines.push(String::new());
                continue;
            }
            let mut current = String::new();
            let mut current_w = 0.0f32;
            for word in paragraph.split_whitespace() {
                let word_w = self.measure_with_cache(word, font_id, size_px);
                let space_w = if current.is_empty() { 0.0 } else { self.measure_with_cache(" ", font_id, size_px) };
                if !current.is_empty() && current_w + space_w + word_w > limit {
                    lines.push(std::mem::take(&mut current));
                    current_w = 0.0;
                }
                if word_w > limit && current.is_empty() {
                    let mut chunk = String::new();
                    let mut chunk_w = 0.0f32;
                    for ch in word.chars() {
                        let cw = self.measure_with_cache(&ch.to_string(), font_id, size_px);
                        if !chunk.is_empty() && chunk_w + cw > limit {
                            lines.push(std::mem::take(&mut chunk));
                            chunk_w = 0.0;
                        }
                        chunk.push(ch);
                        chunk_w += cw;
                    }
                    current = chunk;
                    current_w = chunk_w;
                } else {
                    if !current.is_empty() {
                        current.push(' ');
                        current_w += space_w;
                    }
                    current.push_str(word);
                    current_w += word_w;
                }
            }
            if !current.is_empty() {
                lines.push(current);
            }
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        if max_lines > 0 && lines.len() > max_lines {
            lines.truncate(max_lines);
            if let Some(last) = lines.last_mut() {
                let ell = "…";
                let ell_w = self.measure_with_cache(ell, font_id, size_px);
                while !last.is_empty() && self.measure_with_cache(last, font_id, size_px) + ell_w > limit {
                    last.pop();
                }
                last.push_str(ell);
            }
        }
        lines
    }

    fn truncate_single(&mut self, text: &str, font_id: FontId, size_px: u32, max_width: f32) -> String {
        if self.measure_with_cache(text, font_id, size_px) <= max_width {
            return text.to_string();
        }
        let ell = "…";
        let ell_w = self.measure_with_cache(ell, font_id, size_px);
        let mut out = String::new();
        let mut w = 0.0f32;
        for ch in text.chars() {
            let cw = self.measure_with_cache(&ch.to_string(), font_id, size_px);
            if w + cw + ell_w > max_width {
                break;
            }
            out.push(ch);
            w += cw;
        }
        out.push_str(ell);
        out
    }

    /// Layout text into quads. `(x, y)` is the top-left of the text block.
    /// For `Align::Center` and `Align::Right`, x is the anchor edge.
    #[allow(clippy::too_many_arguments)]
    pub fn layout(
        &mut self,
        out: &mut Vec<TextQuad>,
        text: &str,
        font_id: FontId,
        size_px: f32,
        color: [f32; 4],
        x: f32,
        y: f32,
        align: Align,
        max_width: Option<f32>,
        max_lines: usize,
    ) -> (f32, f32) {
        let size = size_px.round().max(1.0) as u32;
        let line_h = (size as f32 * 1.32).round();
        let lines = if max_lines == 1 && max_width.is_some() {
            vec![self.truncate_single(text, font_id, size, max_width.unwrap())]
        } else {
            self.wrap_lines(text, font_id, size, max_width, max_lines)
        };
        let font = self.font(font_id).clone();
        let scaled = font.as_scaled(PxScale::from(size as f32));
        let ascent = scaled.ascent();
        let mut max_w = 0.0f32;
        for (line_idx, line) in lines.iter().enumerate() {
            let line_w = self.measure_with_cache(line, font_id, size);
            max_w = max_w.max(line_w);
            let start_x = match align {
                Align::Left => x,
                Align::Center => x - line_w * 0.5,
                Align::Right => x - line_w,
            };
            let baseline = y + line_idx as f32 * line_h + ascent;
            let mut pen_x = start_x;
            let mut prev: Option<GlyphId> = None;
            for ch in line.chars() {
                let gid = font.glyph_id(ch);
                if let Some(p) = prev {
                    pen_x += scaled.kern(p, gid);
                }
                let info = self.glyph_info(font_id, size, ch);
                if info.valid {
                    out.push(TextQuad {
                        rect: [
                            pen_x + info.offset[0],
                            baseline + info.offset[1],
                            info.size[0],
                            info.size[1],
                        ],
                        uv: info.uv,
                        color,
                    });
                }
                pen_x += info.advance;
                prev = Some(gid);
            }
        }
        (max_w, lines.len() as f32 * line_h)
    }

    /// Layout a single line vertically centered inside `center_y`.
    #[allow(clippy::too_many_arguments)]
    pub fn layout_centered_y(
        &mut self,
        out: &mut Vec<TextQuad>,
        text: &str,
        font_id: FontId,
        size_px: f32,
        color: [f32; 4],
        x: f32,
        center_y: f32,
        align: Align,
        max_width: Option<f32>,
    ) -> (f32, f32) {
        let size = size_px.round().max(1.0) as u32;
        let font = self.font(font_id).clone();
        let scaled = font.as_scaled(PxScale::from(size as f32));
        let ascent = scaled.ascent();
        let descent = scaled.descent();
        let baseline = center_y + (ascent + descent) * 0.5;
        let y = baseline - ascent;
        self.layout(out, text, font_id, size_px, color, x, y, align, max_width, 1)
    }

    pub fn layout_centered(
        &mut self,
        out: &mut Vec<TextQuad>,
        text: &str,
        font_id: FontId,
        size_px: f32,
        color: [f32; 4],
        center_x: f32,
        center_y: f32,
        max_width: Option<f32>,
    ) -> (f32, f32) {
        let size = size_px.round().max(1.0) as u32;
        let line_h = (size as f32 * 1.32).round();
        let lines = if max_width.is_some() {
            self.wrap_lines(text, font_id, size, max_width, 0)
        } else {
            vec![text.to_string()]
        };
        let total_h = lines.len() as f32 * line_h;
        let top = center_y - total_h * 0.5;
        let mut max_w = 0.0f32;
        for (i, line) in lines.iter().enumerate() {
            let (w, _) = self.layout(
                out,
                line,
                font_id,
                size_px,
                color,
                center_x,
                top + i as f32 * line_h,
                Align::Center,
                None,
                1,
            );
            max_w = max_w.max(w);
        }
        (max_w, total_h)
    }
}
