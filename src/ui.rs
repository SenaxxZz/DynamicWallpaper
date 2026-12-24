use std::collections::HashMap;
use std::time::{Duration, Instant};

use bytemuck::{Pod, Zeroable};
use winit::window::CursorIcon;

use crate::text::{Align, FontId, TextQuad, TextRenderer};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextureKey {
    White,
    Glyph,
    Thumb(u64),
    Preview,
    Icon(u32),
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct UiInstance {
    pub rect: [f32; 4],
    pub uv: [f32; 4],
    pub color: [f32; 4],
    pub color2: [f32; 4],
    pub params: [f32; 4],
    pub extra: [f32; 4],
    pub clip: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct UiDraw {
    pub key: TextureKey,
    pub inst: UiInstance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiKey {
    Backspace,
    Delete,
    Enter,
    Escape,
    Tab,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}

#[derive(Clone, Debug)]
pub struct UiInput {
    pub mouse: (f32, f32),
    pub mouse_down: bool,
    pub mouse_pressed: bool,
    pub mouse_released: bool,
    pub right_pressed: bool,
    pub scroll: f32,
    pub ctrl: bool,
    #[allow(dead_code)]
    pub shift: bool,
    #[allow(dead_code)]
    pub alt: bool,
    pub text: String,
    pub keys: Vec<UiKey>,
}

impl Default for UiInput {
    fn default() -> Self {
        Self {
            mouse: (-1000.0, -1000.0),
            mouse_down: false,
            mouse_pressed: false,
            mouse_released: false,
            right_pressed: false,
            scroll: 0.0,
            ctrl: false,
            shift: false,
            alt: false,
            text: String::new(),
            keys: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Response {
    pub hovered: bool,
    pub pressed: bool,
    pub clicked: bool,
    pub double_clicked: bool,
    pub right_clicked: bool,
}

pub struct Ui {
    pub draws: Vec<UiDraw>,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub time: f32,
    pub input: UiInput,
    pub active: Option<u64>,
    pub hover: Option<u64>,
    pub cursor: CursorIcon,
    pub clicked_anywhere: bool,
    pub wants_text_input: bool,
    clip: [f32; 4],
    last_click: Option<(u64, Instant)>,
    scroll_offsets: HashMap<u64, f32>,
    text_quads: Vec<TextQuad>,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            draws: Vec::with_capacity(2048),
            width: 1152.0,
            height: 864.0,
            scale: 1.0,
            time: 0.0,
            input: UiInput::default(),
            active: None,
            hover: None,
            cursor: CursorIcon::Default,
            clicked_anywhere: false,
            wants_text_input: false,
            clip: [0.0; 4],
            last_click: None,
            scroll_offsets: HashMap::new(),
            text_quads: Vec::with_capacity(512),
        }
    }

    pub fn begin_frame(&mut self, width: f32, height: f32, scale: f32, time: f32, input: UiInput) {
        self.draws.clear();
        self.width = width;
        self.height = height;
        self.scale = scale.max(0.5);
        self.time = time;
        self.input = input;
        self.clip = [0.0, 0.0, width * self.scale, height * self.scale];
        self.hover = None;
        self.cursor = CursorIcon::Default;
        self.clicked_anywhere = false;
        self.wants_text_input = false;
    }

    pub fn end_frame(&mut self) {
        if self.input.mouse_released {
            self.active = None;
        }
    }

    pub fn set_clip(&mut self, rect: [f32; 4]) {
        let s = self.scale;
        self.clip = [rect[0] * s, rect[1] * s, rect[2] * s, rect[3] * s];
    }

    pub fn clear_clip(&mut self) {
        self.clip = [0.0, 0.0, self.width * self.scale, self.height * self.scale];
    }

    fn point_in_clip(&self, x: f32, y: f32) -> bool {
        let px = x * self.scale;
        let py = y * self.scale;
        px >= self.clip[0] && py >= self.clip[1] && px <= self.clip[0] + self.clip[2] && py <= self.clip[1] + self.clip[3]
    }

    pub fn is_hovered(&self, rect: [f32; 4]) -> bool {
        let (mx, my) = self.input.mouse;
        mx >= rect[0] && my >= rect[1] && mx <= rect[0] + rect[2] && my <= rect[1] + rect[3] && self.point_in_clip(mx, my)
    }

    pub fn interact(&mut self, id: u64, rect: [f32; 4]) -> Response {
        let hovered = self.is_hovered(rect);
        if hovered {
            self.hover = Some(id);
        }
        let mut resp = Response {
            hovered,
            ..Default::default()
        };
        if hovered && self.input.mouse_pressed {
            self.active = Some(id);
        }
        resp.pressed = self.active == Some(id) && self.input.mouse_down;
        if self.input.mouse_released && self.active == Some(id) && hovered {
            resp.clicked = true;
            self.clicked_anywhere = true;
            let now = Instant::now();
            if let Some((last_id, last_time)) = self.last_click {
                if last_id == id && now.duration_since(last_time) < Duration::from_millis(380) {
                    resp.double_clicked = true;
                }
            }
            self.last_click = Some((id, now));
        }
        if hovered && self.input.right_pressed {
            resp.right_clicked = true;
        }
        resp
    }

    pub fn is_active(&self, id: u64) -> bool {
        self.active == Some(id)
    }

    pub fn take_scroll(&mut self, rect: [f32; 4]) -> f32 {
        if self.is_hovered(rect) && self.input.scroll != 0.0 {
            let s = self.input.scroll;
            self.input.scroll = 0.0;
            s
        } else {
            0.0
        }
    }

    pub fn scroll_offset(&mut self, id: u64, delta: f32, content_h: f32, view_h: f32) -> f32 {
        let max = (content_h - view_h).max(0.0);
        let entry = self.scroll_offsets.entry(id).or_insert(0.0);
        *entry = (*entry - delta).clamp(0.0, max);
        *entry
    }

    pub fn reset_scroll(&mut self, id: u64) {
        self.scroll_offsets.remove(&id);
    }

    fn push_phys(
        &mut self,
        key: TextureKey,
        rect: [f32; 4],
        uv: [f32; 4],
        color: [f32; 4],
        color2: [f32; 4],
        params: [f32; 4],
        extra: [f32; 4],
    ) {
        if self.clip[2] <= 0.0 || self.clip[3] <= 0.0 || rect[2] <= 0.0 || rect[3] <= 0.0 {
            return;
        }
        self.draws.push(UiDraw {
            key,
            inst: UiInstance {
                rect,
                uv,
                color,
                color2,
                params,
                extra,
                clip: self.clip,
            },
        });
    }

    fn phys_rect(&self, rect: [f32; 4]) -> [f32; 4] {
        let s = self.scale;
        [rect[0] * s, rect[1] * s, rect[2] * s, rect[3] * s]
    }

    pub fn rect(&mut self, rect: [f32; 4], color: [f32; 4], radius: f32) {
        let r = self.phys_rect(rect);
        self.push_phys(
            TextureKey::White,
            r,
            [0.0, 0.0, 1.0, 1.0],
            color,
            color,
            [radius * self.scale, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        );
    }

    pub fn rect_gradient(&mut self, rect: [f32; 4], top: [f32; 4], bottom: [f32; 4], radius: f32) {
        let r = self.phys_rect(rect);
        self.push_phys(
            TextureKey::White,
            r,
            [0.0, 0.0, 1.0, 1.0],
            top,
            bottom,
            [radius * self.scale, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        );
    }

    pub fn outline(&mut self, rect: [f32; 4], color: [f32; 4], radius: f32, border: f32) {
        let r = self.phys_rect(rect);
        self.push_phys(
            TextureKey::White,
            r,
            [0.0, 0.0, 1.0, 1.0],
            color,
            color,
            [radius * self.scale, border * self.scale, 1.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        );
    }

    pub fn shadow(&mut self, rect: [f32; 4], radius: f32, blur: f32, offset_y: f32, color: [f32; 4]) {
        let r = self.phys_rect(rect);
        self.push_phys(
            TextureKey::White,
            r,
            [0.0, 0.0, 1.0, 1.0],
            color,
            color,
            [radius * self.scale, 0.0, 4.0, 0.0],
            [blur * self.scale, offset_y * self.scale, 0.0, 0.0],
        );
    }

    pub fn image(&mut self, rect: [f32; 4], key: TextureKey, uv: [f32; 4], tint: [f32; 4], radius: f32) {
        let r = self.phys_rect(rect);
        self.push_phys(
            key,
            r,
            uv,
            tint,
            tint,
            [radius * self.scale, 0.0, 2.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        );
    }

    pub fn icon(&mut self, rect: [f32; 4], icon: u32, color: [f32; 4]) {
        self.image(rect, TextureKey::Icon(icon), [0.0, 0.0, 1.0, 1.0], color, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: [f32; 4],
        font: FontId,
        align: Align,
        max_width: Option<f32>,
        max_lines: usize,
        tr: &mut TextRenderer,
    ) -> (f32, f32) {
        let mut quads = std::mem::take(&mut self.text_quads);
        quads.clear();
        let s = self.scale;
        let (w, h) = tr.layout(
            &mut quads,
            text,
            font,
            size * s,
            color,
            x * s,
            y * s,
            align,
            max_width.map(|v| v * s),
            max_lines,
        );
        for q in &quads {
            self.push_phys(
                TextureKey::Glyph,
                q.rect,
                q.uv,
                q.color,
                q.color,
                [0.0, 0.0, 3.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
            );
        }
        self.text_quads = quads;
        (w / s, h / s)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_centered_y(
        &mut self,
        text: &str,
        x: f32,
        center_y: f32,
        size: f32,
        color: [f32; 4],
        font: FontId,
        align: Align,
        max_width: Option<f32>,
        tr: &mut TextRenderer,
    ) -> (f32, f32) {
        let mut quads = std::mem::take(&mut self.text_quads);
        quads.clear();
        let s = self.scale;
        let (w, h) = tr.layout_centered_y(
            &mut quads,
            text,
            font,
            size * s,
            color,
            x * s,
            center_y * s,
            align,
            max_width.map(|v| v * s),
        );
        for q in &quads {
            self.push_phys(
                TextureKey::Glyph,
                q.rect,
                q.uv,
                q.color,
                q.color,
                [0.0, 0.0, 3.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
            );
        }
        self.text_quads = quads;
        (w / s, h / s)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_centered(
        &mut self,
        text: &str,
        center_x: f32,
        center_y: f32,
        size: f32,
        color: [f32; 4],
        font: FontId,
        max_width: Option<f32>,
        tr: &mut TextRenderer,
    ) -> (f32, f32) {
        let mut quads = std::mem::take(&mut self.text_quads);
        quads.clear();
        let s = self.scale;
        let (w, h) = tr.layout_centered(
            &mut quads,
            text,
            font,
            size * s,
            color,
            center_x * s,
            center_y * s,
            max_width.map(|v| v * s),
        );
        for q in &quads {
            self.push_phys(
                TextureKey::Glyph,
                q.rect,
                q.uv,
                q.color,
                q.color,
                [0.0, 0.0, 3.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
            );
        }
        self.text_quads = quads;
        (w / s, h / s)
    }

    pub fn text_width(&self, text: &str, size: f32, font: FontId, tr: &TextRenderer) -> f32 {
        tr.measure(text, font, size * self.scale) / self.scale
    }
}

pub struct UiRenderer {
    pipeline: wgpu::RenderPipeline,
    globals_buffer: wgpu::Buffer,
    globals_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    bind_groups: HashMap<TextureKey, wgpu::BindGroup>,
    instance_buffer: wgpu::Buffer,
    instance_capacity: usize,
}

impl UiRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_format: wgpu::TextureFormat,
        glyph_atlas_view: &wgpu::TextureView,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ui shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ui.wgsl").into()),
        });
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui globals layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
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
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui pipeline layout"),
            bind_group_layouts: &[Some(&globals_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ui pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<UiInstance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &[
                        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 0 },
                        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 1 },
                        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 2 },
                        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 48, shader_location: 3 },
                        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 64, shader_location: 4 },
                        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 80, shader_location: 5 },
                        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 96, shader_location: 6 },
                    ],
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui globals"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = crate::gpu::create_sampler(device, wgpu::FilterMode::Linear);
        let white_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ui white"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &white_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255u8, 255, 255, 255],
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4), rows_per_image: Some(1) },
            wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        );
        let white_view = white_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut bind_groups = HashMap::new();
        let make_bg = |view: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ui texture bind group"),
                layout: &globals_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: globals_buffer.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
                ],
            })
        };
        bind_groups.insert(TextureKey::White, make_bg(&white_view));
        bind_groups.insert(TextureKey::Glyph, make_bg(glyph_atlas_view));
        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui instances"),
            size: 1024,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipeline,
            globals_buffer,
            globals_layout,
            sampler,
            bind_groups,
            instance_buffer,
            instance_capacity: 1024 / std::mem::size_of::<UiInstance>(),
        }
    }

    pub fn register_texture(&mut self, device: &wgpu::Device, key: TextureKey, view: &wgpu::TextureView) {
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ui registered texture"),
            layout: &self.globals_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.globals_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        self.bind_groups.insert(key, bg);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        scale: f32,
        time: f32,
        draws: &[UiDraw],
    ) {
        if draws.is_empty() {
            return;
        }
        let globals: [f32; 4] = [width as f32, height as f32, scale, time];
        queue.write_buffer(&self.globals_buffer, 0, bytemuck::cast_slice(&globals));
        let mut instances: Vec<UiInstance> = Vec::with_capacity(draws.len());
        let mut runs: Vec<(TextureKey, u32, u32)> = Vec::new();
        for d in draws {
            if !self.bind_groups.contains_key(&d.key) {
                continue;
            }
            let idx = instances.len() as u32;
            instances.push(d.inst);
            if let Some(last) = runs.last_mut() {
                if last.0 == d.key && last.1 + last.2 == idx {
                    last.2 += 1;
                    continue;
                }
            }
            runs.push((d.key, idx, 1));
        }
        if instances.is_empty() {
            return;
        }
        if instances.len() > self.instance_capacity {
            let cap = (instances.len() * 2).max(256);
            self.instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ui instances"),
                size: (cap * std::mem::size_of::<UiInstance>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.instance_capacity = cap;
        }
        queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&instances));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ui pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.instance_buffer.slice(..));
        for (key, start, count) in runs {
            if let Some(bg) = self.bind_groups.get(&key) {
                pass.set_bind_group(0, bg, &[]);
                pass.draw(0..6, start..start + count);
            }
        }
    }
}
