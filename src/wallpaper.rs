use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use image::codecs::gif::GifDecoder;
use image::imageops::FilterType;
use image::{AnimationDecoder, RgbaImage};
use serde::{Deserialize, Serialize};

pub const THUMB_W: u32 = 384;
pub const THUMB_H: u32 = 280;
pub const PREVIEW_W: u32 = 640;
pub const PREVIEW_H: u32 = 360;

#[derive(Clone, Copy)]
pub struct SceneDef {
    pub id: &'static str,
    pub title: &'static str,
    pub author: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub tags: &'static [&'static str],
    pub accent: [f32; 4],
}

pub const SCENES: &[SceneDef] = &[
    SceneDef {
        id: "aurora",
        title: "Aurora Borealis",
        author: "DynamicWallpaper Studio",
        description: "Slow northern lights drifting above a frozen mountain lake. A calm, deep 4K scene designed to stay light on the GPU.",
        category: "Nature",
        tags: &["4K", "120 FPS", "Aurora", "Night"],
        accent: [0.25, 0.9, 0.65, 1.0],
    },
    SceneDef {
        id: "neon-city",
        title: "Neon City",
        author: "DynamicWallpaper Studio",
        description: "A rain-soaked cyberpunk skyline with animated windows, neon reflections and a magenta sunset.",
        category: "Sci-Fi",
        tags: &["4K", "120 FPS", "Cyberpunk", "Rain"],
        accent: [1.0, 0.3, 0.65, 1.0],
    },
    SceneDef {
        id: "liquid-ink",
        title: "Liquid Ink",
        author: "DynamicWallpaper Studio",
        description: "Domain-warped ink clouds in electric blue, magenta and gold. Fluid motion with a glossy finish.",
        category: "Abstract",
        tags: &["4K", "120 FPS", "Fluid", "Color"],
        accent: [0.75, 0.35, 1.0, 1.0],
    },
    SceneDef {
        id: "synthwave",
        title: "Synthwave Grid",
        author: "DynamicWallpaper Studio",
        description: "A retro-futuristic horizon with a striped sun, neon mountains and an endless scrolling grid.",
        category: "Retro",
        tags: &["4K", "120 FPS", "Retro", "Grid"],
        accent: [1.0, 0.45, 0.35, 1.0],
    },
    SceneDef {
        id: "nebula",
        title: "Deep Nebula",
        author: "DynamicWallpaper Studio",
        description: "A slow-burning nebula with layered gas clouds, dust lanes and a field of twinkling stars.",
        category: "Space",
        tags: &["4K", "120 FPS", "Space", "Stars"],
        accent: [0.55, 0.45, 1.0, 1.0],
    },
    SceneDef {
        id: "ocean-sunset",
        title: "Ocean Sunset",
        author: "DynamicWallpaper Studio",
        description: "Golden light spilling across a living ocean. Waves, clouds and sun glints animate at 120 FPS.",
        category: "Nature",
        tags: &["4K", "120 FPS", "Ocean", "Sunset"],
        accent: [1.0, 0.55, 0.25, 1.0],
    },
    SceneDef {
        id: "sakura",
        title: "Sakura Dream",
        author: "DynamicWallpaper Studio",
        description: "A moonlit torii gate, a quiet lake and drifting cherry blossom petals in soft pastel light.",
        category: "Nature",
        tags: &["4K", "120 FPS", "Sakura", "Japan"],
        accent: [1.0, 0.6, 0.75, 1.0],
    },
    SceneDef {
        id: "matrix-rain",
        title: "Matrix Rain",
        author: "DynamicWallpaper Studio",
        description: "Endless columns of glowing code falling through a dark digital rainstorm.",
        category: "Sci-Fi",
        tags: &["4K", "120 FPS", "Matrix", "Code"],
        accent: [0.25, 1.0, 0.55, 1.0],
    },
    SceneDef {
        id: "magma-lamp",
        title: "Magma Lamp",
        author: "DynamicWallpaper Studio",
        description: "Molten blobs floating in a dark lava lamp. Warm orange light with a soft volumetric glow.",
        category: "Abstract",
        tags: &["4K", "120 FPS", "Lava", "Glow"],
        accent: [1.0, 0.45, 0.15, 1.0],
    },
    SceneDef {
        id: "snowfall",
        title: "Snowfall Cabin",
        author: "DynamicWallpaper Studio",
        description: "A warm cabin under a cold moon, snowy ridges and gently falling snowflakes.",
        category: "Nature",
        tags: &["4K", "120 FPS", "Winter", "Snow"],
        accent: [0.65, 0.82, 1.0, 1.0],
    },
    SceneDef {
        id: "silk-waves",
        title: "Silk Waves",
        author: "DynamicWallpaper Studio",
        description: "Iridescent ribbons of light folding over each other in smooth, hypnotic waves.",
        category: "Abstract",
        tags: &["4K", "120 FPS", "Waves", "Neon"],
        accent: [0.35, 0.8, 1.0, 1.0],
    },
    SceneDef {
        id: "fireflies",
        title: "Fireflies Forest",
        author: "DynamicWallpaper Studio",
        description: "A misty midnight forest lit by pulsing fireflies and a pale moon.",
        category: "Nature",
        tags: &["4K", "120 FPS", "Forest", "Fireflies"],
        accent: [0.85, 1.0, 0.4, 1.0],
    },
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum WallpaperSource {
    Procedural { scene: usize },
    Image { path: String },
    Gif { path: String },
    Video { path: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WallpaperSettings {
    pub speed: f32,
    pub zoom: f32,
    pub brightness: f32,
    pub saturation: f32,
    pub hue: f32,
    pub parallax: f32,
    pub quality: f32,
    pub tint: [f32; 3],
    pub tint_strength: f32,
}

impl Default for WallpaperSettings {
    fn default() -> Self {
        Self {
            speed: 1.0,
            zoom: 1.0,
            brightness: 1.0,
            saturation: 1.0,
            hue: 0.0,
            parallax: 0.5,
            quality: 1.0,
            tint: [1.0, 1.0, 1.0],
            tint_strength: 0.0,
        }
    }
}

impl WallpaperSettings {
    pub fn clamp(&mut self) {
        self.speed = self.speed.clamp(0.05, 3.0);
        self.zoom = self.zoom.clamp(1.0, 2.0);
        self.brightness = self.brightness.clamp(0.4, 1.8);
        self.saturation = self.saturation.clamp(0.0, 2.0);
        self.hue = self.hue.clamp(-180.0, 180.0);
        self.parallax = self.parallax.clamp(0.0, 1.0);
        self.quality = self.quality.clamp(0.3, 1.0);
        for c in &mut self.tint {
            *c = c.clamp(0.0, 1.5);
        }
        self.tint_strength = self.tint_strength.clamp(0.0, 1.0);
    }
}

#[allow(dead_code)]
pub struct ThumbTexture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub width: u32,
    pub height: u32,
}

pub struct GifPlayback {
    pub frames: Vec<Vec<u8>>,
    pub delays_ms: Vec<u32>,
    pub total_ms: u32,
    pub current_frame: usize,
    pub elapsed_ms: f32,
}

impl GifPlayback {
    pub fn advance(&mut self, dt_ms: f32, speed: f32) -> Option<usize> {
        if self.frames.is_empty() || self.total_ms == 0 {
            return None;
        }
        self.elapsed_ms = (self.elapsed_ms + dt_ms * speed.max(0.05)) % self.total_ms as f32;
        let mut acc = 0u32;
        let mut idx = 0usize;
        for (i, d) in self.delays_ms.iter().enumerate() {
            acc += *d;
            if self.elapsed_ms < acc as f32 {
                idx = i;
                break;
            }
        }
        if idx != self.current_frame {
            self.current_frame = idx;
            Some(idx)
        } else {
            None
        }
    }
}

#[allow(dead_code)]
pub struct MediaTexture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub bind_group: wgpu::BindGroup,
    pub width: u32,
    pub height: u32,
    pub gif: Option<GifPlayback>,
}

pub struct Wallpaper {
    pub id: u64,
    pub title: String,
    pub author: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub source: WallpaperSource,
    pub settings: WallpaperSettings,
    pub built_in: bool,
    pub accent: [f32; 4],
    pub thumb: Option<ThumbTexture>,
    pub media: Option<MediaTexture>,
    pub added_at: u64,
}

pub fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

impl Wallpaper {
    pub fn from_scene(index: usize) -> Self {
        let def = &SCENES[index.min(SCENES.len() - 1)];
        Self {
            id: fnv1a(&format!("scene:{}", def.id)),
            title: def.title.to_string(),
            author: def.author.to_string(),
            description: def.description.to_string(),
            category: def.category.to_string(),
            tags: def.tags.iter().map(|s| s.to_string()).collect(),
            source: WallpaperSource::Procedural { scene: index },
            settings: WallpaperSettings::default(),
            built_in: true,
            accent: def.accent,
            thumb: None,
            media: None,
            added_at: 0,
        }
    }

    pub fn from_imported(path: &Path, media: MediaTexture, thumb: ThumbTexture, added_at: u64) -> Self {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let is_gif = ext == "gif";
        let title = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Imported Wallpaper").replace(['_', '-'], " ");
        let source = if is_gif {
            WallpaperSource::Gif { path: path.to_string_lossy().to_string() }
        } else {
            WallpaperSource::Image { path: path.to_string_lossy().to_string() }
        };
        let mut tags = vec!["Imported".to_string(), if is_gif { "GIF".to_string() } else { "Image".to_string() }];
        tags.push("4K".to_string());
        Self {
            id: fnv1a(&format!("import:{}:{}", path.to_string_lossy(), added_at)),
            title,
            author: "You".to_string(),
            description: if is_gif {
                "Animated GIF wallpaper imported into your library. Playback is decoded once and streamed to the GPU."
            } else {
                "Still image wallpaper with a subtle Ken Burns motion and full color grading controls."
            }
            .to_string(),
            category: "Imported".to_string(),
            tags,
            source,
            settings: WallpaperSettings::default(),
            built_in: false,
            accent: [0.55, 0.75, 0.95, 1.0],
            thumb: Some(thumb),
            media: Some(media),
            added_at,
        }
    }

    pub fn from_video(path: &Path, thumb: ThumbTexture, added_at: u64) -> Self {
        let title = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Video Wallpaper").replace(['_', '-'], " ");
        Self {
            id: fnv1a(&format!("video:{}:{}", path.to_string_lossy(), added_at)),
            title,
            author: "You".to_string(),
            description: "Video wallpaper decoded with Windows Media Foundation and rendered at 120 FPS with frame interpolation.".to_string(),
            category: "Imported".to_string(),
            tags: vec!["Imported".to_string(), "Video".to_string(), "1080p".to_string(), "120 FPS".to_string()],
            source: WallpaperSource::Video { path: path.to_string_lossy().to_string() },
            settings: WallpaperSettings::default(),
            built_in: false,
            accent: [0.55, 0.75, 0.95, 1.0],
            thumb: Some(thumb),
            media: None,
            added_at,
        }
    }

    pub fn is_video(&self) -> bool {
        matches!(self.source, WallpaperSource::Video { .. })
    }

    pub fn video_path(&self) -> Option<&str> {
        match &self.source {
            WallpaperSource::Video { path } => Some(path),
            _ => None,
        }
    }

    pub fn kind_label(&self) -> &'static str {
        match self.source {
            WallpaperSource::Procedural { .. } => "Procedural",
            WallpaperSource::Image { .. } => "Image",
            WallpaperSource::Gif { .. } => "GIF",
            WallpaperSource::Video { .. } => "Video",
        }
    }

    pub fn update_gif(&mut self, queue: &wgpu::Queue, dt_ms: f32) {
        let speed = self.settings.speed;
        let Some(media) = self.media.as_mut() else { return };
        let Some(gif) = media.gif.as_mut() else { return };
        if let Some(idx) = gif.advance(dt_ms, speed) {
            if let Some(frame) = gif.frames.get(idx) {
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &media.texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    frame,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(media.width * 4),
                        rows_per_image: Some(media.height),
                    },
                    wgpu::Extent3d {
                        width: media.width,
                        height: media.height,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
    }
}

#[allow(dead_code)]
pub struct DesktopTarget {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub bind_group: wgpu::BindGroup,
    pub width: u32,
    pub height: u32,
}

pub struct WallpaperRenderer {
    procedural_pipeline: wgpu::RenderPipeline,
    textured_pipeline: wgpu::RenderPipeline,
    blit_pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    procedural_bind_group: wgpu::BindGroup,
    textured_layout: wgpu::BindGroupLayout,
    blit_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    blit_sampler: wgpu::Sampler,
    preview_view: wgpu::TextureView,
    pub desktop_target: Option<DesktopTarget>,
}

impl WallpaperRenderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, surface_format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("wallpaper shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/wallpaper.wgsl").into()),
        });
        let blit_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("blit shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/blit.wgsl").into()),
        });
        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("wallpaper uniform layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let textured_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("wallpaper textured layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let blit_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blit layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let procedural_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("procedural pipeline layout"),
            bind_group_layouts: &[Some(&uniform_layout)],
            immediate_size: 0,
        });
        let textured_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("textured pipeline layout"),
            bind_group_layouts: &[Some(&textured_layout)],
            immediate_size: 0,
        });
        let blit_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("blit pipeline layout"),
            bind_group_layouts: &[Some(&blit_layout)],
            immediate_size: 0,
        });
        let make_pipeline = |label: &str, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, fs: &str, format: wgpu::TextureFormat| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module,
                    entry_point: Some("vs_fullscreen"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let procedural_pipeline = make_pipeline("procedural pipeline", &procedural_layout, &shader, "fs_procedural", wgpu::TextureFormat::Rgba8Unorm);
        let textured_pipeline = make_pipeline("textured pipeline", &textured_pipeline_layout, &shader, "fs_textured", wgpu::TextureFormat::Rgba8Unorm);
        let blit_pipeline = make_pipeline("blit pipeline", &blit_pipeline_layout, &blit_shader, "fs_blit", surface_format);
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("wallpaper uniforms"),
            size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let procedural_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("procedural bind group"),
            layout: &uniform_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform_buffer.as_entire_binding() }],
        });
        let sampler = crate::gpu::create_sampler(device, wgpu::FilterMode::Linear);
        let blit_sampler = crate::gpu::create_sampler(device, wgpu::FilterMode::Linear);
        let (_preview_texture, preview_view) = crate::gpu::create_texture(
            device,
            PREVIEW_W,
            PREVIEW_H,
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            "preview target",
        );
        let _ = queue;
        Self {
            procedural_pipeline,
            textured_pipeline,
            blit_pipeline,
            uniform_buffer,
            procedural_bind_group,
            textured_layout,
            blit_layout,
            sampler,
            blit_sampler,
            preview_view,
            desktop_target: None,
        }
    }

    pub fn preview_view(&self) -> &wgpu::TextureView {
        &self.preview_view
    }

    pub fn create_thumbnail_texture(&self, device: &wgpu::Device) -> ThumbTexture {
        let (texture, view) = crate::gpu::create_texture(
            device,
            THUMB_W,
            THUMB_H,
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
            "thumbnail",
        );
        ThumbTexture { texture, view, width: THUMB_W, height: THUMB_H }
    }

    pub fn create_media_texture(&self, device: &wgpu::Device, queue: &wgpu::Queue, width: u32, height: u32, rgba: &[u8]) -> MediaTexture {
        let (texture, view) = crate::gpu::create_texture(
            device,
            width,
            height,
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            "media texture",
        );
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("media bind group"),
            layout: &self.textured_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.uniform_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        MediaTexture { texture, view, bind_group, width, height, gif: None }
    }

    fn write_uniforms(
        &self,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        time: f32,
        settings: &WallpaperSettings,
        parallax: (f32, f32),
        quality: f32,
        scene: usize,
        motion_amount: f32,
    ) {
        let aspect = width as f32 / height.max(1) as f32;
        let uniforms: [f32; 20] = [
            width as f32,
            height as f32,
            aspect,
            time,
            settings.speed,
            settings.zoom,
            parallax.0,
            parallax.1,
            settings.brightness,
            settings.saturation,
            settings.hue,
            quality.clamp(0.3, 1.0),
            settings.tint[0],
            settings.tint[1],
            settings.tint[2],
            settings.tint_strength,
            scene as f32,
            0.0,
            motion_amount,
            0.0,
        ];
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&uniforms));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_procedural(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        scene: usize,
        settings: &WallpaperSettings,
        time: f32,
        parallax: (f32, f32),
        quality: f32,
    ) {
        self.write_uniforms(queue, width, height, time, settings, parallax, quality, scene, 0.0);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("procedural pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.procedural_pipeline);
        pass.set_bind_group(0, &self.procedural_bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_textured(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        media: &MediaTexture,
        settings: &WallpaperSettings,
        time: f32,
        parallax: (f32, f32),
        quality: f32,
        motion_amount: f32,
    ) {
        self.write_uniforms(queue, width, height, time, settings, parallax, quality, 0, motion_amount);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("textured pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.textured_pipeline);
        pass.set_bind_group(0, &media.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_wallpaper(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        wallpaper: &Wallpaper,
        time: f32,
        parallax: (f32, f32),
        quality: f32,
    ) {
        self.render_wallpaper_with_settings(queue, encoder, target_view, width, height, wallpaper, &wallpaper.settings, time, parallax, quality);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_wallpaper_with_settings(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        wallpaper: &Wallpaper,
        settings: &WallpaperSettings,
        time: f32,
        parallax: (f32, f32),
        quality: f32,
    ) {
        match &wallpaper.source {
            WallpaperSource::Procedural { scene } => {
                self.render_procedural(queue, encoder, target_view, width, height, *scene, settings, time, parallax, quality);
            }
            WallpaperSource::Image { .. } => {
                if let Some(media) = &wallpaper.media {
                    self.render_textured(queue, encoder, target_view, width, height, media, settings, time, parallax, quality, 1.0);
                }
            }
            WallpaperSource::Gif { .. } => {
                if let Some(media) = &wallpaper.media {
                    self.render_textured(queue, encoder, target_view, width, height, media, settings, time, parallax, quality, 0.0);
                }
            }
            WallpaperSource::Video { .. } => {}
        }
    }

    pub fn render_preview(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        wallpaper: &Wallpaper,
        time: f32,
        parallax: (f32, f32),
        quality: f32,
    ) {
        self.render_wallpaper(queue, encoder, &self.preview_view, PREVIEW_W, PREVIEW_H, wallpaper, time, parallax, quality);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_preview_with_settings(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        wallpaper: &Wallpaper,
        settings: &WallpaperSettings,
        time: f32,
        parallax: (f32, f32),
        quality: f32,
    ) {
        self.render_wallpaper_with_settings(queue, encoder, &self.preview_view, PREVIEW_W, PREVIEW_H, wallpaper, settings, time, parallax, quality);
    }

    pub fn render_thumbnail_scene(&self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, scene: usize, target_view: &wgpu::TextureView) {
        let settings = WallpaperSettings::default();
        self.render_procedural(queue, encoder, target_view, THUMB_W, THUMB_H, scene, &settings, 0.0, (0.0, 0.0), 1.0);
    }

    pub fn ensure_desktop_target(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        let same = self.desktop_target.as_ref().map(|t| t.width == width && t.height == height).unwrap_or(false);
        if same {
            return;
        }
        let (texture, view) = crate::gpu::create_texture(
            device,
            width,
            height,
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            "desktop 4k target",
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("desktop blit bind group"),
            layout: &self.blit_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.blit_sampler) },
            ],
        });
        self.desktop_target = Some(DesktopTarget { texture, view, bind_group, width, height });
    }

    pub fn drop_desktop_target(&mut self) {
        self.desktop_target = None;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_desktop(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        surface_view: &wgpu::TextureView,
        render_width: u32,
        render_height: u32,
        wallpaper: &Wallpaper,
        time: f32,
        parallax: (f32, f32),
        quality: f32,
    ) {
        self.ensure_desktop_target(device, render_width, render_height);
        let Some(target) = &self.desktop_target else { return };
        self.render_wallpaper(queue, encoder, &target.view, target.width, target.height, wallpaper, time, parallax, quality);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("desktop blit pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: surface_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.blit_pipeline);
        pass.set_bind_group(0, &target.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_video_desktop(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        surface_view: &wgpu::TextureView,
        render_width: u32,
        render_height: u32,
        video: &crate::video::VideoRenderer,
        current_slot: usize,
        blend: f32,
    ) {
        self.ensure_desktop_target(device, render_width, render_height);
        let Some(target) = &self.desktop_target else { return };
        video.render(queue, encoder, &target.view, current_slot, blend);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("video desktop blit pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: surface_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.blit_pipeline);
        pass.set_bind_group(0, &target.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    pub fn render_video_preview(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        video: &crate::video::VideoRenderer,
        current_slot: usize,
        blend: f32,
    ) {
        video.render(queue, encoder, &self.preview_view, current_slot, blend);
    }
}

pub struct LoadedMedia {
    pub media: MediaTexture,
    pub thumb_rgba: Vec<u8>,
    pub thumb_w: u32,
    pub thumb_h: u32,
}

fn make_thumbnail_image(img: &RgbaImage, tw: u32, th: u32) -> Vec<u8> {
    let (w, h) = img.dimensions();
    let target_aspect = tw as f32 / th as f32;
    let src_aspect = w as f32 / h.max(1) as f32;
    let (cw, ch) = if src_aspect > target_aspect {
        (((h as f32 * target_aspect).round() as u32).max(1), h)
    } else {
        (w, ((w as f32 / target_aspect).round() as u32).max(1))
    };
    let x = (w.saturating_sub(cw)) / 2;
    let y = (h.saturating_sub(ch)) / 2;
    let cropped = image::imageops::crop_imm(img, x, y, cw, ch).to_image();
    let resized = image::imageops::resize(&cropped, tw, th, FilterType::Triangle);
    resized.into_raw()
}

pub fn load_media_file(renderer: &WallpaperRenderer, device: &wgpu::Device, queue: &wgpu::Queue, path: &Path) -> Result<LoadedMedia, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "gif" {
        load_gif(renderer, device, queue, path)
    } else {
        load_still(renderer, device, queue, path)
    }
}

fn load_still(renderer: &WallpaperRenderer, device: &wgpu::Device, queue: &wgpu::Queue, path: &Path) -> Result<LoadedMedia, String> {
    let img = image::open(path).map_err(|e| format!("open image failed: {e}"))?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let thumb_rgba = make_thumbnail_image(&rgba, THUMB_W, THUMB_H);
    let max_w = 3840u32;
    let max_h = 2160u32;
    let scale = (max_w as f32 / w.max(1) as f32).min(max_h as f32 / h.max(1) as f32).min(1.0);
    let (nw, nh) = if scale < 1.0 {
        (((w as f32 * scale).round() as u32).max(1), ((h as f32 * scale).round() as u32).max(1))
    } else {
        (w, h)
    };
    let data = if nw != w || nh != h {
        image::imageops::resize(&rgba, nw, nh, FilterType::CatmullRom).into_raw()
    } else {
        rgba.into_raw()
    };
    let media = renderer.create_media_texture(device, queue, nw, nh, &data);
    Ok(LoadedMedia {
        media,
        thumb_rgba,
        thumb_w: THUMB_W,
        thumb_h: THUMB_H,
    })
}

fn load_gif(renderer: &WallpaperRenderer, device: &wgpu::Device, queue: &wgpu::Queue, path: &Path) -> Result<LoadedMedia, String> {
    let file = File::open(path).map_err(|e| format!("open gif failed: {e}"))?;
    let decoder = GifDecoder::new(BufReader::new(file)).map_err(|e| format!("decode gif failed: {e}"))?;
    let decoded = decoder.into_frames().collect_frames().map_err(|e| format!("collect gif frames failed: {e}"))?;
    if decoded.is_empty() {
        return Err("GIF contains no frames".to_string());
    }
    let (w, h) = decoded[0].buffer().dimensions();
    let n = decoded.len();
    let max_bytes = 32.0 * 1024.0 * 1024.0;
    let mut scale = 1.0f32;
    while (n as f32) * (w as f32 * scale) * (h as f32 * scale) * 4.0 > max_bytes || w as f32 * scale > 1280.0 || h as f32 * scale > 720.0 {
        scale *= 0.85;
        if scale < 0.12 {
            break;
        }
    }
    let nw = ((w as f32 * scale).round() as u32).max(2);
    let nh = ((h as f32 * scale).round() as u32).max(2);
    let mut frames: Vec<Vec<u8>> = Vec::with_capacity(n);
    let mut delays: Vec<u32> = Vec::with_capacity(n);
    let mut first_image: Option<RgbaImage> = None;
    for (i, frame) in decoded.into_iter().enumerate() {
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = (num / den.max(1)).max(20);
        let buf = frame.into_buffer();
        let resized = if nw != w || nh != h {
            image::imageops::resize(&buf, nw, nh, FilterType::Triangle)
        } else {
            buf
        };
        if i == 0 {
            first_image = Some(resized.clone());
        }
        frames.push(resized.into_raw());
        delays.push(ms);
    }
    // Cap the frame count to keep memory under control while preserving timing.
    let max_frames = 80usize;
    if frames.len() > max_frames {
        let step = (frames.len() + max_frames - 1) / max_frames;
        let mut new_frames = Vec::new();
        let mut new_delays = Vec::new();
        let mut i = 0usize;
        while i < frames.len() {
            let mut total = 0u32;
            for j in i..(i + step).min(frames.len()) {
                total += delays[j];
            }
            new_frames.push(frames[i].clone());
            new_delays.push(total);
            i += step;
        }
        frames = new_frames;
        delays = new_delays;
    }
    let total_ms: u32 = delays.iter().sum::<u32>().max(1);
    let thumb_rgba = if let Some(img) = &first_image {
        make_thumbnail_image(img, THUMB_W, THUMB_H)
    } else {
        vec![0u8; (THUMB_W * THUMB_H * 4) as usize]
    };
    let mut media = renderer.create_media_texture(device, queue, nw, nh, &frames[0]);
    media.gif = Some(GifPlayback {
        frames,
        delays_ms: delays,
        total_ms,
        current_frame: 0,
        elapsed_ms: 0.0,
    });
    Ok(LoadedMedia {
        media,
        thumb_rgba,
        thumb_w: THUMB_W,
        thumb_h: THUMB_H,
    })
}

pub fn upload_thumbnail(renderer: &WallpaperRenderer, device: &wgpu::Device, queue: &wgpu::Queue, rgba: &[u8], w: u32, h: u32) -> ThumbTexture {
    let (texture, view) = crate::gpu::create_texture(
        device,
        w,
        h,
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        "imported thumbnail",
    );
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(w * 4),
            rows_per_image: Some(h),
        },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    let _ = renderer;
    ThumbTexture { texture, view, width: w, height: h }
}

pub fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
