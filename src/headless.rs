use std::path::Path;

use crate::assets;
use crate::background::BackgroundRenderer;
use crate::gpu::{self, GpuContext};
use crate::library::{wallpaper_key, AppSettings, PlaylistSettings};
use crate::platform;
use crate::state::{AppState, Modal, Tab};
use crate::text::TextRenderer;
use crate::ui::{TextureKey, Ui, UiInput, UiRenderer};
use crate::views;
use crate::wallpaper::{Wallpaper, WallpaperRenderer, SCENES};

pub struct Headless {
    pub gpu: GpuContext,
    pub bg: BackgroundRenderer,
    pub tr: TextRenderer,
    pub ui_renderer: UiRenderer,
    pub wp_renderer: WallpaperRenderer,
    pub state: AppState,
    pub ui: Ui,
    pub width: u32,
    pub height: u32,
    _pattern_tex: wgpu::Texture,
    _pattern_view: wgpu::TextureView,
    _icons: Vec<(wgpu::Texture, wgpu::TextureView)>,
}

impl Headless {
    pub fn new(width: u32, height: u32, state_name: &str, scene_id: &str) -> Result<Self, String> {
        let gpu = GpuContext::new_headless()?;
        let device = &gpu.device;
        let queue = &gpu.queue;
        let format = wgpu::TextureFormat::Rgba8Unorm;

        let pattern_data = assets::snowflake_pattern(1024, 512);
        let (pattern_tex, pattern_view) = gpu::upload_rgba_texture(device, queue, 1024, 512, &pattern_data, "snowflake pattern");
        let bg = BackgroundRenderer::new(device, format, &pattern_view);
        let tr = TextRenderer::new(device, queue)?;
        let mut ui_renderer = UiRenderer::new(device, queue, format, tr.atlas_view());
        let wp_renderer = WallpaperRenderer::new(device, queue, format);
        ui_renderer.register_texture(device, TextureKey::Preview, wp_renderer.preview_view());

        let mut icons = Vec::new();
        let steam = assets::steam_icon(64);
        let (steam_tex, steam_view) = gpu::upload_rgba_texture(device, queue, 64, 64, &steam, "steam icon");
        ui_renderer.register_texture(device, TextureKey::Icon(0), &steam_view);
        icons.push((steam_tex, steam_view));
        let app = assets::app_icon(64);
        let (app_tex, app_view) = gpu::upload_rgba_texture(device, queue, 64, 64, &app, "app icon");
        ui_renderer.register_texture(device, TextureKey::Icon(1), &app_view);
        icons.push((app_tex, app_view));

        let mut wallpapers: Vec<Wallpaper> = (0..SCENES.len()).map(Wallpaper::from_scene).collect();
        for (i, w) in wallpapers.iter_mut().enumerate() {
            let thumb = wp_renderer.create_thumbnail_texture(device);
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("thumbnail") });
            wp_renderer.render_thumbnail_scene(queue, &mut encoder, i, &thumb.view);
            queue.submit(Some(encoder.finish()));
            ui_renderer.register_texture(device, TextureKey::Thumb(w.id), &thumb.view);
            w.thumb = Some(thumb);
        }

        let scene_idx = SCENES.iter().position(|s| s.id == scene_id).unwrap_or(0);
        let settings = AppSettings::default();
        let monitors = platform::enumerate_monitors();
        let mut state = AppState::new(
            wallpapers,
            settings,
            Vec::new(),
            PlaylistSettings::default(),
            monitors,
            gpu.info.name.clone(),
            gpu.backend.clone(),
            None,
            None,
        );
        state.window_size = (width as f32, height as f32);
        let mem = platform::process_memory();
        state.stats.memory_mb = mem.working_set_mb;
        state.stats.peak_memory_mb = mem.peak_working_set_mb.max(mem.working_set_mb);
        state.stats.private_mb = mem.private_mb;
        state.stats.render_fps = 120.0;
        state.stats.desktop_fps = 120.0;
        state.stats.frame_time_ms = 8.33;
        state.stats.effective_quality = 1.0;
        state.stats.effective_scale = 1.0;
        state.stats.render_width = 3840;
        state.stats.render_height = 2160;
        state.stats.target_fps = 120;
        state.stats.memory_budget_mb = 200;

        match state_name {
            "initial" => {}
            "selected" => {
                state.selected = Some(scene_idx);
            }
            "applied" => {
                state.selected = Some(scene_idx);
                state.applied = Some(scene_idx);
                state.stats.desktop_active = true;
            }
            "settings" => {
                state.selected = Some(scene_idx);
                state.modal = Some(Modal::Settings);
            }
            "editor" => {
                state.selected = Some(scene_idx);
                state.modal = Some(Modal::Editor);
                state.editor_index = Some(scene_idx);
                state.editor_draft = Some(state.wallpapers[scene_idx].settings.clone());
            }
            "displays" => {
                state.modal = Some(Modal::Displays);
            }
            "playlist" => {
                state.selected = Some(scene_idx);
                state.modal = Some(Modal::Playlist);
                state.playlist = state.wallpapers.iter().filter(|w| w.built_in).take(5).map(wallpaper_key).collect();
                state.playlist_settings.auto_rotate = true;
                state.playlist_settings.interval_secs = 30;
            }
            "discover" => {
                state.tab = Tab::Discover;
            }
            "workshop" => {
                state.tab = Tab::Workshop;
            }
            "mobile" => {
                state.modal = Some(Modal::Mobile);
                state.mobile_remote_enabled = true;
            }
            _ => {}
        }

        Ok(Self {
            gpu,
            bg,
            tr,
            ui_renderer,
            wp_renderer,
            state,
            ui: Ui::new(),
            width,
            height,
            _pattern_tex: pattern_tex,
            _pattern_view: pattern_view,
            _icons: icons,
        })
    }

    pub fn render_to_png(&mut self, path: &Path) -> Result<(), String> {
        let device = &self.gpu.device;
        let queue = &self.gpu.queue;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let time = 1.5f32;

        if let Some(idx) = self.state.selected {
            if idx < self.state.wallpapers.len() {
                let settings_override = if self.state.modal == Some(Modal::Editor) {
                    self.state.editor_draft.clone()
                } else {
                    None
                };
                let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("preview") });
                if let Some(settings) = &settings_override {
                    self.wp_renderer.render_preview_with_settings(queue, &mut encoder, &self.state.wallpapers[idx], settings, time, (0.0, 0.0), 1.0);
                } else {
                    self.wp_renderer.render_preview(queue, &mut encoder, &self.state.wallpapers[idx], time, (0.0, 0.0), 1.0);
                }
                queue.submit(Some(encoder.finish()));
            }
        }

        let input = UiInput::default();
        self.ui.begin_frame(self.width as f32, self.height as f32, 1.0, time, input);
        views::draw_app(&mut self.ui, &mut self.state, &mut self.tr);
        self.ui.end_frame();

        let (target_tex, target_view) = gpu::create_texture(
            device,
            self.width,
            self.height,
            format,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            "screenshot target",
        );
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("screenshot") });
        self.bg.render(queue, &mut encoder, &target_view, self.width, self.height, time, 200.0, 32.0);
        self.ui_renderer.render(device, queue, &mut encoder, &target_view, self.width, self.height, 1.0, time, &self.ui.draws);
        queue.submit(Some(encoder.finish()));
        let data = gpu::readback_rgba(device, queue, &target_tex, self.width, self.height)?;
        gpu::save_rgba_png(path, self.width, self.height, &data)
    }
}
