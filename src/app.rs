use std::sync::Arc;
use std::time::{Duration, Instant};

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, Icon, ResizeDirection, Window, WindowId};

use crate::assets;
use crate::background::BackgroundRenderer;
use crate::gpu::{self, GpuContext};
use crate::library::{
    build_builtin_wallpapers, import_wallpaper_file, load_imported_wallpaper, load_library, load_settings, make_persisted_wallpaper, save_library,
    save_settings, wallpaper_key, PersistedLibrary, PlaylistFile,
};
use crate::platform::{self, DesktopAttachment, MonitorInfo};
use crate::remote::{RemoteCommand, RemoteServer, RemoteSnapshot, RemoteWallpaper};
use crate::state::{Action, AppState, Modal, Tab, ToastKind};
use crate::text::TextRenderer;
use crate::ui::{TextureKey, Ui, UiInput, UiRenderer, UiKey};
use crate::views;
use crate::video::VideoPlayback;
use crate::wallpaper::WallpaperRenderer;

const TITLE_H: f32 = 32.0;
const HEADER_H: f32 = 200.0;

pub struct App {
    runtime: Option<Runtime>,
}

impl App {
    pub fn new() -> Self {
        Self { runtime: None }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.runtime.is_some() {
            return;
        }
        match Runtime::new(event_loop) {
            Ok(rt) => {
                self.runtime = Some(rt);
                event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now()));
            }
            Err(e) => {
                eprintln!("DynamicWallpaper failed to start: {e}");
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        if let Some(rt) = &mut self.runtime {
            rt.window_event(event_loop, window_id, event);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(rt) = &mut self.runtime {
            rt.about_to_wait(event_loop);
        }
    }

}

struct WallpaperWindow {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    hwnd: isize,
    _attachment: DesktopAttachment,
    frames: u32,
    fps_time: Instant,
    fps: f32,
}

struct Runtime {
    gpu: GpuContext,
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    bg: BackgroundRenderer,
    tr: TextRenderer,
    ui_renderer: UiRenderer,
    wp_renderer: WallpaperRenderer,
    ui: Ui,
    state: AppState,
    _pattern_tex: wgpu::Texture,
    _pattern_view: wgpu::TextureView,
    _icons: Vec<(wgpu::Texture, wgpu::TextureView)>,
    wallpaper_window: Option<WallpaperWindow>,
    video_playback: Option<VideoPlayback>,
    remote: Option<RemoteServer>,
    main_hwnd: isize,
    occluded: bool,
    minimized: bool,
    last_frame: Instant,
    next_frame: Instant,
    frame_interval: Duration,
    fps_time: Instant,
    fps_frames: u32,
    last_memory_check: Instant,
    last_cursor: CursorIcon,
    last_title_click: Option<Instant>,
    pending_apply_on_start: Option<usize>,
    last_saved_selected_key: Option<String>,
    last_saved_applied_key: Option<String>,
    last_remote_snapshot: Option<(usize, Option<usize>, Option<usize>, bool)>,
    main_frame_counter: u32,
}

fn window_hwnd(window: &Window) -> isize {
    match window.window_handle() {
        Ok(handle) => match handle.as_raw() {
            RawWindowHandle::Win32(h) => h.hwnd.get() as isize,
            _ => 0,
        },
        Err(_) => 0,
    }
}

fn choose_surface_format(caps: &wgpu::SurfaceCapabilities) -> wgpu::TextureFormat {
    for f in [
        wgpu::TextureFormat::Bgra8Unorm,
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureFormat::Bgra8UnormSrgb,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    ] {
        if caps.formats.contains(&f) {
            return f;
        }
    }
    caps.formats.first().copied().unwrap_or(wgpu::TextureFormat::Bgra8Unorm)
}

fn choose_present_mode(caps: &wgpu::SurfaceCapabilities, vsync: bool) -> wgpu::PresentMode {
    if vsync {
        wgpu::PresentMode::AutoVsync
    } else if caps.present_modes.contains(&wgpu::PresentMode::Immediate) {
        wgpu::PresentMode::Immediate
    } else if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
        wgpu::PresentMode::Mailbox
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}

fn configure_surface(surface: &wgpu::Surface<'static>, device: &wgpu::Device, adapter: &wgpu::Adapter, width: u32, height: u32, vsync: bool) -> wgpu::SurfaceConfiguration {
    let caps = surface.get_capabilities(adapter);
    let format = choose_surface_format(&caps);
    let mut config = surface
        .get_default_config(adapter, width.max(1), height.max(1))
        .unwrap_or(wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: width.max(1),
            height: height.max(1),
            present_mode: wgpu::PresentMode::AutoNoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
        });
    config.format = format;
    config.width = width.max(1);
    config.height = height.max(1);
    config.present_mode = choose_present_mode(&caps, vsync);
    config.desired_maximum_frame_latency = 2;
    config.alpha_mode = if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) {
        wgpu::CompositeAlphaMode::Opaque
    } else {
        wgpu::CompositeAlphaMode::Auto
    };
    surface.configure(device, &config);
    config
}

impl Runtime {
    fn new(event_loop: &ActiveEventLoop) -> Result<Self, String> {
        let settings = load_settings();
        let persisted = load_library();
        let mut attrs = Window::default_attributes()
            .with_title("DynamicWallpaper")
            .with_decorations(false)
            .with_inner_size(LogicalSize::new(1152.0, 864.0))
            .with_min_inner_size(LogicalSize::new(980.0, 700.0))
            .with_resizable(true);
        if let Some(monitor) = event_loop.primary_monitor() {
            let scale = monitor.scale_factor();
            let mpos = monitor.position();
            let msize = monitor.size();
            let w = (1152.0 * scale).round() as i32;
            let h = (864.0 * scale).round() as i32;
            let x = mpos.x + ((msize.width as i32 - w) / 2).max(0);
            let y = mpos.y + ((msize.height as i32 - h) / 2).max(0);
            attrs = attrs.with_position(PhysicalPosition::new(x, y));
        }
        #[cfg(windows)]
        let attrs = {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs.with_skip_taskbar(false)
        };
        let window = Arc::new(event_loop.create_window(attrs).map_err(|e| format!("create_window failed: {e}"))?);
        let icon_data = assets::app_icon(64);
        if let Ok(icon) = Icon::from_rgba(icon_data, 64, 64) {
            window.set_window_icon(Some(icon));
        }
        let main_hwnd = window_hwnd(&window);
        platform::apply_dark_window_chrome(main_hwnd);

        let (gpu, surface) = GpuContext::new_windowed(window.clone())?;
        let size = window.inner_size();
        let surface_config = configure_surface(&surface, &gpu.device, &gpu.adapter, size.width, size.height, settings.vsync);
        let format = surface_config.format;
        let device = &gpu.device;
        let queue = &gpu.queue;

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

        let mut wallpapers = build_builtin_wallpapers(&persisted);
        for (i, w) in wallpapers.iter_mut().enumerate() {
            let thumb = wp_renderer.create_thumbnail_texture(device);
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("thumbnail") });
            wp_renderer.render_thumbnail_scene(queue, &mut encoder, i, &thumb.view);
            queue.submit(Some(encoder.finish()));
            ui_renderer.register_texture(device, TextureKey::Thumb(w.id), &thumb.view);
            w.thumb = Some(thumb);
        }
        let mut load_errors = Vec::new();
        for p in &persisted.imported {
            match load_imported_wallpaper(&wp_renderer, device, queue, p) {
                Ok(w) => {
                    if let Some(t) = &w.thumb {
                        ui_renderer.register_texture(device, TextureKey::Thumb(w.id), &t.view);
                    }
                    wallpapers.push(w);
                }
                Err(e) => load_errors.push(e),
            }
        }

        let mut monitors = platform::enumerate_monitors();
        if monitors.is_empty() {
            monitors.push(MonitorInfo {
                index: 0,
                name: "Monitor 1".to_string(),
                device_name: String::new(),
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                refresh_hz: 60,
                is_primary: true,
            });
        }
        let mut settings = settings;
        settings.target_display = settings.target_display.min(monitors.len() - 1);
        let selected = persisted
            .selected_key
            .as_ref()
            .and_then(|key| wallpapers.iter().position(|w| &wallpaper_key(w) == key));
        let playlist: Vec<String> = persisted
            .playlist
            .iter()
            .filter(|key| wallpapers.iter().any(|w| wallpaper_key(w) == **key))
            .cloned()
            .collect();
        let mut state = AppState::new(
            wallpapers,
            settings,
            playlist,
            persisted.playlist_settings.clone(),
            monitors,
            gpu.info.name.clone(),
            gpu.backend.clone(),
            selected,
            None,
        );
        let scale = window.scale_factor() as f32;
        let inner = window.inner_size();
        state.ui_scale = scale;
        state.window_size = (inner.width as f32 / scale, inner.height as f32 / scale);
        state.maximized = window.is_maximized();
        let mem = platform::process_memory();
        state.stats.memory_mb = mem.working_set_mb;
        state.stats.peak_memory_mb = mem.peak_working_set_mb.max(mem.working_set_mb);
        state.stats.private_mb = mem.private_mb;
        let (rw, rh) = state.effective_render_size();
        state.stats.render_width = rw;
        state.stats.render_height = rh;
        state.stats.target_fps = state.settings.fps_cap;
        state.stats.memory_budget_mb = state.settings.memory_budget_mb;
        state.stats.effective_quality = 1.0;
        state.stats.effective_scale = 1.0;
        if let Some(err) = load_errors.first() {
            state.show_toast(format!("Some imported wallpapers could not be loaded: {err}"), ToastKind::Warning);
        }
        let pending_apply_on_start = if state.settings.apply_on_launch {
            persisted.applied_key.as_ref().and_then(|key| state.wallpapers.iter().position(|w| &wallpaper_key(w) == key))
        } else {
            None
        };
        let last_saved_selected_key = state.selected.and_then(|i| state.wallpapers.get(i)).map(wallpaper_key);
        let last_saved_applied_key = None;
        let now = Instant::now();
        let frame_interval = Duration::from_secs_f64(1.0 / state.settings.fps_cap.max(1) as f64);
        Ok(Self {
            gpu,
            window,
            surface,
            surface_config,
            bg,
            tr,
            ui_renderer,
            wp_renderer,
            ui: Ui::new(),
            state,
            _pattern_tex: pattern_tex,
            _pattern_view: pattern_view,
            _icons: icons,
            wallpaper_window: None,
            video_playback: None,
            remote: None,
            main_hwnd,
            occluded: false,
            minimized: false,
            last_frame: now,
            next_frame: now,
            frame_interval,
            fps_time: now,
            fps_frames: 0,
            last_memory_check: now,
            last_cursor: CursorIcon::Default,
            last_title_click: None,
            pending_apply_on_start,
            last_saved_selected_key,
            last_saved_applied_key,
            last_remote_snapshot: None,
            main_frame_counter: 0,
        })
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.process_actions(event_loop);
        self.process_remote_commands(event_loop);
        if let Some(idx) = self.pending_apply_on_start.take() {
            self.apply_desktop(event_loop, idx);
        }
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.0, 0.1);
        self.last_frame = now;
        self.update_runtime(dt);
        let desktop_active = self.wallpaper_window.is_some() && self.state.applied.is_some();
        let render_main_now = !desktop_active || self.main_frame_counter % 4 == 0;
        self.main_frame_counter = self.main_frame_counter.wrapping_add(1);
        if render_main_now {
            self.render_main();
        }
        self.render_wallpaper_window();
        self.process_actions(event_loop);
        self.sync_persisted_selection();
        self.update_remote_snapshot();

        let now = Instant::now();
        let main_visible = !(self.minimized || self.occluded) || !self.state.settings.pause_when_minimized;
        let has_work = main_visible || self.wallpaper_window.is_some();
        if has_work {
            self.next_frame += self.frame_interval;
            if self.next_frame < now {
                self.next_frame = now;
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
        } else {
            self.next_frame = now + self.frame_interval;
            event_loop.set_control_flow(ControlFlow::WaitUntil(now + Duration::from_millis(100)));
        }
    }

    fn update_runtime(&mut self, dt: f32) {
        let main_visible = !(self.minimized || self.occluded);
        if main_visible {
            self.state.preview_time += dt;
        }
        if self.wallpaper_window.is_some() && self.state.applied.is_some() {
            self.state.desktop_time += dt;
        }
        // Smooth mouse parallax.
        let k = 1.0 - (-dt * 6.0).exp();
        self.state.parallax.0 += (self.state.parallax_target.0 - self.state.parallax.0) * k;
        self.state.parallax.1 += (self.state.parallax_target.1 - self.state.parallax.1) * k;

        // Update GIF playback once per visible wallpaper.
        let mut gif_indices: Vec<usize> = Vec::new();
        if let Some(i) = self.state.selected {
            gif_indices.push(i);
        }
        if let Some(i) = self.state.applied {
            if !gif_indices.contains(&i) {
                gif_indices.push(i);
            }
        }
        for idx in gif_indices {
            if let Some(w) = self.state.wallpapers.get_mut(idx) {
                if w.media.as_ref().map(|m| m.gif.is_some()).unwrap_or(false) {
                    w.update_gif(&self.gpu.queue, dt * 1000.0);
                }
            }
        }

        // Playlist auto-rotation.
        if self.state.playlist_settings.auto_rotate && self.state.playlist.len() > 1 {
            let interval = self.state.playlist_settings.interval_secs.max(5) as f64;
            if self.state.playlist_last_switch.elapsed().as_secs_f64() >= interval {
                let indices = self.state.playlist_indices();
                if !indices.is_empty() {
                    let next_pos = if self.state.playlist_settings.shuffle {
                        let seed = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.subsec_nanos() as usize)
                            .unwrap_or(0);
                        let mut p = seed % indices.len();
                        if indices.len() > 1 && p == self.state.playlist_index % indices.len() {
                            p = (p + 1) % indices.len();
                        }
                        p
                    } else {
                        (self.state.playlist_index + 1) % indices.len()
                    };
                    let idx = indices[next_pos];
                    self.state.playlist_index = next_pos;
                    self.state.playlist_last_switch = Instant::now();
                    self.state.selected = Some(idx);
                    if self.state.applied.is_some() {
                        self.state.applied = Some(idx);
                        self.state.stats.desktop_active = true;
                    }
                    let title = self.state.wallpapers[idx].title.clone();
                    self.state.show_toast(format!("Playlist: {title}"), ToastKind::Info);
                    self.persist_library();
                }
            }
        }

        // Memory guard.
        if self.last_memory_check.elapsed() >= Duration::from_millis(500) {
            self.last_memory_check = Instant::now();
            let mem = platform::process_memory();
            self.state.stats.memory_mb = mem.working_set_mb;
            self.state.stats.peak_memory_mb = self.state.stats.peak_memory_mb.max(mem.peak_working_set_mb).max(mem.working_set_mb);
            self.state.stats.private_mb = mem.private_mb;
            let budget = self.state.settings.memory_budget_mb as f32;
            if mem.working_set_mb > budget {
                platform::trim_working_set();
            }
            let applied_is_video = self.state.applied.and_then(|i| self.state.wallpapers.get(i)).map(|w| w.is_video()).unwrap_or(false);
            if self.state.settings.adaptive_quality && !applied_is_video && mem.working_set_mb > budget {
                let mut changed = false;
                if self.state.stats.effective_quality > 0.56 {
                    self.state.stats.effective_quality = (self.state.stats.effective_quality - 0.1).max(0.55);
                    changed = true;
                } else if self.state.stats.effective_scale > 0.66 {
                    self.state.stats.effective_scale = (self.state.stats.effective_scale - 0.1).max(0.65);
                    changed = true;
                }
                if changed {
                    self.state.memory_guard_triggered = true;
                    self.state.show_toast("Memory guard: quality reduced to stay under budget", ToastKind::Warning);
                }
            }
            let (rw, rh) = self.state.effective_render_size();
            self.state.stats.render_width = rw;
            self.state.stats.render_height = rh;
        }
    }

    fn render_main(&mut self) {
        if self.minimized || self.occluded {
            if self.state.settings.pause_when_minimized {
                return;
            }
        }
        let device = &self.gpu.device;
        let queue = &self.gpu.queue;
        if let Some(idx) = self.state.selected {
            if idx < self.state.wallpapers.len() {
                let is_video = self.state.wallpapers[idx].is_video();
                if is_video {
                    if self.state.applied == Some(idx) {
                        if let Some(video) = self.video_playback.as_ref() {
                            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("video preview") });
                            self.wp_renderer.render_video_preview(queue, &mut encoder, video.renderer(), video.current_slot(), video.blend());
                            queue.submit(Some(encoder.finish()));
                        }
                    }
                } else {
                    let settings_override = if self.state.modal == Some(Modal::Editor) {
                        self.state.editor_draft.clone()
                    } else {
                        None
                    };
                    let parallax = {
                        let w = &self.state.wallpapers[idx];
                        (self.state.parallax.0 * w.settings.parallax, self.state.parallax.1 * w.settings.parallax)
                    };
                    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("preview") });
                    if let Some(settings) = &settings_override {
                        self.wp_renderer.render_preview_with_settings(queue, &mut encoder, &self.state.wallpapers[idx], settings, self.state.preview_time, parallax, 1.0);
                    } else {
                        self.wp_renderer.render_preview(queue, &mut encoder, &self.state.wallpapers[idx], self.state.preview_time, parallax, 1.0);
                    }
                    queue.submit(Some(encoder.finish()));
                }
            }
        }

        let input = UiInput {
            mouse: self.state.mouse,
            mouse_down: self.state.mouse_down,
            mouse_pressed: self.state.mouse_pressed,
            mouse_released: self.state.mouse_released,
            right_pressed: self.state.right_pressed,
            scroll: self.state.scroll_delta,
            ctrl: self.state.ctrl,
            shift: self.state.shift,
            alt: self.state.alt,
            text: std::mem::take(&mut self.state.text_input),
            keys: std::mem::take(&mut self.state.keys),
        };
        let scale = self.window.scale_factor() as f32;
        let inner = self.window.inner_size();
        if inner.width > 0 && inner.height > 0 {
            self.state.ui_scale = scale;
            self.state.window_size = (inner.width as f32 / scale, inner.height as f32 / scale);
        }
        let logical_w = self.state.window_size.0;
        let logical_h = self.state.window_size.1;
        let time = self.state.start_time.elapsed().as_secs_f32();
        self.ui.begin_frame(logical_w, logical_h, scale, time, input);
        views::draw_app(&mut self.ui, &mut self.state, &mut self.tr);
        self.ui.end_frame();
        if self.ui.cursor != self.last_cursor {
            self.window.set_cursor(self.ui.cursor);
            self.last_cursor = self.ui.cursor;
        }

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(device, &self.surface_config);
                return;
            }
            _ => return,
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let physical_w = self.surface_config.width;
        let physical_h = self.surface_config.height;
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("main frame") });
        self.bg.render(queue, &mut encoder, &view, physical_w, physical_h, time, HEADER_H * scale, TITLE_H * scale);
        self.ui_renderer.render(device, queue, &mut encoder, &view, physical_w, physical_h, scale, time, &self.ui.draws);
        queue.submit(Some(encoder.finish()));
        queue.present(frame);

        self.fps_frames += 1;
        let elapsed = self.fps_time.elapsed().as_secs_f32();
        if elapsed >= 0.5 {
            let fps = self.fps_frames as f32 / elapsed;
            self.state.stats.render_fps = fps;
            self.state.stats.frame_time_ms = if fps > 0.1 { 1000.0 / fps } else { 0.0 };
            self.fps_frames = 0;
            self.fps_time = Instant::now();
        }
        self.state.mouse_pressed = false;
        self.state.mouse_released = false;
        self.state.right_pressed = false;
        self.state.scroll_delta = 0.0;
    }

    fn render_wallpaper_window(&mut self) {
        let Some(applied) = self.state.applied else { return };
        if applied >= self.state.wallpapers.len() {
            return;
        }
        if self.state.settings.pause_on_fullscreen && platform::foreground_is_fullscreen(self.main_hwnd) {
            self.state.stats.paused = true;
            return;
        }
        self.state.stats.paused = false;
        let Some(ww) = self.wallpaper_window.as_mut() else { return };
        let frame = match ww.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                ww.surface.configure(&self.gpu.device, &ww.config);
                return;
            }
            _ => return,
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let (rw, rh) = self.state.effective_render_size();
        let is_video = self.state.wallpapers[applied].is_video();
        if is_video {
            if self.video_playback.is_none() {
                if let Some(path) = self.state.wallpapers[applied].video_path().map(|s| s.to_string()) {
                    match VideoPlayback::new(&self.gpu.device, &self.gpu.queue, std::path::Path::new(&path)) {
                        Ok(pb) => self.video_playback = Some(pb),
                        Err(e) => {
                            self.state.show_toast(format!("Video playback failed: {e}"), ToastKind::Error);
                            return;
                        }
                    }
                }
            }
            let Some(video) = self.video_playback.as_mut() else { return };
            video.update(&self.gpu.queue);
            let blend = video.blend();
            let slot = video.current_slot();
            let mut encoder = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("desktop video frame") });
            self.wp_renderer.render_video_desktop(
                &self.gpu.device,
                &self.gpu.queue,
                &mut encoder,
                &view,
                rw,
                rh,
                video.renderer(),
                slot,
                blend,
            );
            self.gpu.queue.submit(Some(encoder.finish()));
            self.gpu.queue.present(frame);
            ww.frames += 1;
            let elapsed = ww.fps_time.elapsed().as_secs_f32();
            if elapsed >= 0.5 {
                ww.fps = ww.frames as f32 / elapsed;
                self.state.stats.desktop_fps = ww.fps;
                ww.frames = 0;
                ww.fps_time = Instant::now();
            }
            return;
        }
        self.video_playback = None;
        let quality = (self.state.stats.effective_quality * self.state.settings.quality.factor()).clamp(0.3, 1.0);
        let parallax = {
            let w = &self.state.wallpapers[applied];
            (self.state.parallax.0 * w.settings.parallax, self.state.parallax.1 * w.settings.parallax)
        };
        let mut encoder = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("desktop frame") });
        self.wp_renderer.render_desktop(
            &self.gpu.device,
            &self.gpu.queue,
            &mut encoder,
            &view,
            rw,
            rh,
            &self.state.wallpapers[applied],
            self.state.desktop_time,
            parallax,
            quality,
        );
        self.gpu.queue.submit(Some(encoder.finish()));
        self.gpu.queue.present(frame);
        ww.frames += 1;
        let elapsed = ww.fps_time.elapsed().as_secs_f32();
        if elapsed >= 0.5 {
            ww.fps = ww.frames as f32 / elapsed;
            self.state.stats.desktop_fps = ww.fps;
            ww.frames = 0;
            ww.fps_time = Instant::now();
        }
    }

    fn process_actions(&mut self, event_loop: &ActiveEventLoop) {
        let actions: Vec<Action> = self.state.actions.drain(..).collect();
        for action in actions {
            match action {
                Action::ApplyDesktop(idx) => self.apply_desktop(event_loop, idx),
                Action::StopDesktop => self.stop_desktop(true),
                Action::ReapplyDesktop => {
                    if let Some(idx) = self.state.applied {
                        self.apply_desktop(event_loop, idx);
                    }
                }
                Action::ImportWallpaper => self.import_wallpaper(),
                Action::SaveLibrary => self.persist_library(),
                Action::SaveSettings => save_settings(&self.state.settings),
                Action::ApplySettings => self.apply_settings_runtime(),
                Action::LoadPlaylist => self.load_playlist_dialog(),
                Action::SavePlaylist => self.save_playlist_dialog(),
                Action::SetStartWithWindows(enable) => match platform::set_start_with_windows(enable) {
                    Ok(_) => self.state.show_toast(if enable { "Start with Windows enabled" } else { "Start with Windows disabled" }, ToastKind::Success),
                    Err(e) => self.state.show_toast(format!("Startup setting failed: {e}"), ToastKind::Error),
                },
                Action::Minimize => {
                    self.minimized = true;
                    self.window.set_minimized(true);
                }
                Action::Maximize => {
                    let max = self.window.is_maximized();
                    self.window.set_maximized(!max);
                    self.state.maximized = !max;
                }
                Action::Close | Action::Quit => {
                    self.shutdown();
                    event_loop.exit();
                }
                Action::OpenSettings => {
                    self.state.modal = Some(Modal::Settings);
                    self.state.search_focused = false;
                }
                Action::OpenDisplays => {
                    self.state.modal = Some(Modal::Displays);
                    self.state.search_focused = false;
                }
                Action::OpenMobile => {
                    self.state.modal = Some(Modal::Mobile);
                    self.state.search_focused = false;
                }
                Action::OpenPlaylist => {
                    self.state.modal = Some(Modal::Playlist);
                    self.state.search_focused = false;
                }
                Action::OpenEditor(idx) => {
                    if idx < self.state.wallpapers.len() {
                        self.state.selected = Some(idx);
                        self.state.editor_index = Some(idx);
                        self.state.editor_draft = Some(self.state.wallpapers[idx].settings.clone());
                        self.state.modal = Some(Modal::Editor);
                        self.state.search_focused = false;
                    }
                }
                Action::ToggleRemote(enable) => self.toggle_remote(enable),
                Action::ShowToast(msg) => self.state.show_toast(msg, ToastKind::Info),
            }
        }
    }

    fn apply_settings_runtime(&mut self) {
        self.state.settings.clamp();
        self.state.stats.target_fps = self.state.settings.fps_cap;
        self.state.stats.memory_budget_mb = self.state.settings.memory_budget_mb;
        self.frame_interval = Duration::from_secs_f64(1.0 / self.state.settings.fps_cap.max(1) as f64);
        self.state.stats.effective_quality = 1.0;
        self.state.stats.effective_scale = 1.0;
        self.state.memory_guard_triggered = false;
        let main_caps = self.surface.get_capabilities(&self.gpu.adapter);
        let main_mode = choose_present_mode(&main_caps, self.state.settings.vsync);
        if self.surface_config.present_mode != main_mode {
            self.surface_config.present_mode = main_mode;
            self.surface.configure(&self.gpu.device, &self.surface_config);
        }
        if let Some(ww) = self.wallpaper_window.as_mut() {
            let wp_caps = ww.surface.get_capabilities(&self.gpu.adapter);
            let wp_mode = choose_present_mode(&wp_caps, self.state.settings.vsync);
            if ww.config.present_mode != wp_mode {
                ww.config.present_mode = wp_mode;
                ww.surface.configure(&self.gpu.device, &ww.config);
            }
        }
        let (rw, rh) = self.state.effective_render_size();
        self.state.stats.render_width = rw;
        self.state.stats.render_height = rh;
        save_settings(&self.state.settings);
    }

    fn apply_desktop(&mut self, event_loop: &ActiveEventLoop, idx: usize) {
        if idx >= self.state.wallpapers.len() {
            return;
        }
        self.stop_desktop(false);
        let video_playback = if self.state.wallpapers[idx].is_video() {
            let path = self.state.wallpapers[idx].video_path().unwrap_or("").to_string();
            match VideoPlayback::new(&self.gpu.device, &self.gpu.queue, std::path::Path::new(&path)) {
                Ok(pb) => Some(pb),
                Err(e) => {
                    self.state.show_toast(format!("Video playback failed: {e}"), ToastKind::Error);
                    return;
                }
            }
        } else {
            None
        };
        let monitor = self.state.target_monitor();
        let attrs = Window::default_attributes()
            .with_title("DynamicWallpaper Desktop")
            .with_decorations(false)
            .with_resizable(false)
            .with_visible(false)
            .with_inner_size(PhysicalSize::new(monitor.width.max(1), monitor.height.max(1)))
            .with_position(PhysicalPosition::new(monitor.x, monitor.y));
        #[cfg(windows)]
        let attrs = {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs.with_skip_taskbar(true)
        };
        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.state.show_toast(format!("Could not create wallpaper window: {e}"), ToastKind::Error);
                return;
            }
        };
        let hwnd = window_hwnd(&window);
        let surface = match self.gpu.create_surface(window.clone()) {
            Ok(s) => s,
            Err(e) => {
                self.state.show_toast(format!("Could not create wallpaper surface: {e}"), ToastKind::Error);
                return;
            }
        };
        let config = configure_surface(&surface, &self.gpu.device, &self.gpu.adapter, monitor.width.max(1), monitor.height.max(1), self.state.settings.vsync);
        let attachment = match platform::attach_window_to_desktop(hwnd, &monitor) {
            Ok(a) => a,
            Err(e) => {
                self.state.show_toast(format!("Desktop attach failed: {e}"), ToastKind::Error);
                return;
            }
        };

        let (rw, rh) = self.state.effective_render_size();
        self.wp_renderer.ensure_desktop_target(&self.gpu.device, rw, rh);
        let now = Instant::now();
        self.wallpaper_window = Some(WallpaperWindow {
            window,
            surface,
            config,
            hwnd,
            _attachment: attachment,
            frames: 0,
            fps_time: now,
            fps: 0.0,
        });
        self.video_playback = video_playback;
        self.state.applied = Some(idx);
        self.state.stats.desktop_active = true;
        self.state.stats.desktop_fps = 0.0;
        self.state.desktop_time = 0.0;
        self.state.selected = Some(idx);
        let title = self.state.wallpapers[idx].title.clone();
        self.state.show_toast(format!("{title} applied to {}", monitor.name), ToastKind::Success);
        self.persist_library();
    }

    fn stop_desktop(&mut self, notify: bool) {
        self.video_playback = None;
        if let Some(ww) = self.wallpaper_window.take() {
            platform::detach_window_from_desktop(ww.hwnd);
            drop(ww);
        }
        self.wp_renderer.drop_desktop_target();
        let was_active = self.state.applied.is_some();
        self.state.applied = None;
        self.state.stats.desktop_active = false;
        self.state.stats.desktop_fps = 0.0;
        self.state.stats.paused = false;
        if notify && was_active {
            self.state.show_toast("Desktop wallpaper stopped", ToastKind::Info);
        }
        if was_active {
            self.persist_library();
        }
    }

    fn import_wallpaper(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter("Wallpapers (PNG, JPG, WebP, BMP, GIF, MP4)", &["png", "jpg", "jpeg", "webp", "bmp", "gif", "mp4", "m4v"])
            .set_title("Open Wallpaper")
            .pick_file();
        let Some(path) = picked else { return };
        match import_wallpaper_file(&self.wp_renderer, &self.gpu.device, &self.gpu.queue, &path) {
            Ok(w) => {
                if let Some(t) = &w.thumb {
                    self.ui_renderer.register_texture(&self.gpu.device, TextureKey::Thumb(w.id), &t.view);
                }
                let title = w.title.clone();
                let idx = self.state.wallpapers.len();
                self.state.wallpapers.push(w);
                self.state.selected = Some(idx);
                self.state.tab = Tab::Installed;
                self.state.filter_category = None;
                self.state.search.clear();
                self.state.show_toast(format!("Imported {title}"), ToastKind::Success);
                self.persist_library();
            }
            Err(e) => self.state.show_toast(format!("Import failed: {e}"), ToastKind::Error),
        }
        platform::trim_working_set();
    }

    fn load_playlist_dialog(&mut self) {
        let picked = rfd::FileDialog::new().add_filter("DynamicWallpaper playlist", &["json"]).set_title("Load Playlist").pick_file();
        let Some(path) = picked else { return };
        match std::fs::read_to_string(&path).ok().and_then(|txt| serde_json::from_str::<PlaylistFile>(&txt).ok()) {
            Some(file) => {
                let valid: Vec<String> = file
                    .playlist
                    .into_iter()
                    .filter(|key| self.state.wallpapers.iter().any(|w| &wallpaper_key(w) == key))
                    .collect();
                let count = valid.len();
                self.state.playlist = valid;
                self.state.playlist_settings = file.settings;
                self.state.playlist_index = 0;
                self.state.playlist_last_switch = Instant::now();
                self.state.show_toast(format!("Playlist loaded ({count} items)"), ToastKind::Success);
                self.persist_library();
            }
            None => self.state.show_toast("Could not read playlist file", ToastKind::Error),
        }
        platform::trim_working_set();
    }

    fn save_playlist_dialog(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter("DynamicWallpaper playlist", &["json"])
            .set_file_name("playlist.json")
            .set_title("Save Playlist")
            .save_file();
        let Some(path) = picked else { return };
        let file = PlaylistFile {
            playlist: self.state.playlist.clone(),
            settings: self.state.playlist_settings.clone(),
        };
        match serde_json::to_string_pretty(&file).map_err(|e| e.to_string()).and_then(|txt| std::fs::write(&path, txt).map_err(|e| e.to_string())) {
            Ok(_) => self.state.show_toast("Playlist saved", ToastKind::Success),
            Err(e) => self.state.show_toast(format!("Could not save playlist: {e}"), ToastKind::Error),
        }
        platform::trim_working_set();
    }

    fn toggle_remote(&mut self, enable: bool) {
        if enable {
            if self.remote.is_some() {
                return;
            }
            match RemoteServer::start(8765) {
                Ok(server) => {
                    self.state.mobile_url = server.url.clone();
                    self.state.mobile_remote_enabled = true;
                    self.remote = Some(server);
                    self.state.show_toast("Local remote enabled", ToastKind::Success);
                    self.last_remote_snapshot = None;
                }
                Err(e) => {
                    self.state.mobile_remote_enabled = false;
                    self.state.show_toast(format!("Remote failed: {e}"), ToastKind::Error);
                }
            }
        } else {
            if let Some(mut server) = self.remote.take() {
                server.stop();
            }
            self.state.mobile_remote_enabled = false;
            self.state.show_toast("Local remote disabled", ToastKind::Info);
        }
    }

    fn process_remote_commands(&mut self, event_loop: &ActiveEventLoop) {
        let Some(remote) = &self.remote else { return };
        let commands = remote.poll_commands();
        for cmd in commands {
            match cmd {
                RemoteCommand::Select(idx) => {
                    if idx < self.state.wallpapers.len() {
                        self.state.selected = Some(idx);
                    }
                }
                RemoteCommand::Apply(idx) => self.apply_desktop(event_loop, idx),
                RemoteCommand::Stop => self.stop_desktop(true),
                RemoteCommand::PlayPlaylist => {
                    self.state.playlist_settings.auto_rotate = true;
                    self.state.playlist_last_switch = Instant::now();
                    if self.state.applied.is_none() {
                        if let Some(first) = self.state.playlist_indices().first().copied() {
                            self.apply_desktop(event_loop, first);
                        }
                    }
                    self.persist_library();
                }
                RemoteCommand::PausePlaylist => {
                    self.state.playlist_settings.auto_rotate = false;
                    self.persist_library();
                }
            }
        }
    }

    fn update_remote_snapshot(&mut self) {
        let Some(remote) = &self.remote else { return };
        let key = (self.state.wallpapers.len(), self.state.selected, self.state.applied, self.state.playlist_settings.auto_rotate);
        if self.last_remote_snapshot == Some(key) {
            return;
        }
        self.last_remote_snapshot = Some(key);
        let snapshot = RemoteSnapshot {
            wallpapers: self
                .state
                .wallpapers
                .iter()
                .enumerate()
                .map(|(i, w)| RemoteWallpaper {
                    index: i,
                    title: w.title.clone(),
                    kind: w.kind_label().to_string(),
                })
                .collect(),
            selected: self.state.selected,
            applied: self.state.applied,
            auto_rotate: self.state.playlist_settings.auto_rotate,
        };
        remote.update_snapshot(snapshot);
    }

    fn persist_library(&mut self) {
        let mut lib = PersistedLibrary::default();
        for w in &self.state.wallpapers {
            if w.built_in {
                lib.builtin_settings.insert(wallpaper_key(w), w.settings.clone());
            } else {
                lib.imported.push(make_persisted_wallpaper(w));
            }
        }
        lib.playlist = self.state.playlist.clone();
        lib.playlist_settings = self.state.playlist_settings.clone();
        lib.selected_key = self.state.selected.and_then(|i| self.state.wallpapers.get(i)).map(wallpaper_key);
        lib.applied_key = self.state.applied.and_then(|i| self.state.wallpapers.get(i)).map(wallpaper_key);
        save_library(&lib);
        self.last_saved_selected_key = lib.selected_key.clone();
        self.last_saved_applied_key = lib.applied_key.clone();
    }

    fn sync_persisted_selection(&mut self) {
        let selected_key = self.state.selected.and_then(|i| self.state.wallpapers.get(i)).map(wallpaper_key);
        let applied_key = self.state.applied.and_then(|i| self.state.wallpapers.get(i)).map(wallpaper_key);
        if selected_key != self.last_saved_selected_key || applied_key != self.last_saved_applied_key {
            self.persist_library();
        }
    }

    fn shutdown(&mut self) {
        self.stop_desktop(false);
        self.persist_library();
        save_settings(&self.state.settings);
        if let Some(mut remote) = self.remote.take() {
            remote.stop();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        let is_main = window_id == self.window.id();
        let is_wallpaper = self.wallpaper_window.as_ref().map(|w| w.window.id() == window_id).unwrap_or(false);
        if is_wallpaper {
            match event {
                WindowEvent::CloseRequested => {}
                WindowEvent::Resized(size) => {
                    if size.width > 0 && size.height > 0 {
                        if let Some(ww) = self.wallpaper_window.as_mut() {
                            ww.config.width = size.width;
                            ww.config.height = size.height;
                            ww.surface.configure(&self.gpu.device, &ww.config);
                        }
                    }
                }
                _ => {}
            }
            return;
        }
        if !is_main {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                self.shutdown();
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if size.width == 0 || size.height == 0 {
                    self.minimized = true;
                } else {
                    self.minimized = false;
                    self.surface_config.width = size.width;
                    self.surface_config.height = size.height;
                    self.surface.configure(&self.gpu.device, &self.surface_config);
                    let scale = self.window.scale_factor() as f32;
                    self.state.ui_scale = scale;
                    self.state.window_size = (size.width as f32 / scale, size.height as f32 / scale);
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                let scale = self.window.scale_factor() as f32;
                self.state.ui_scale = scale;
                let inner = self.window.inner_size();
                self.state.window_size = (inner.width as f32 / scale, inner.height as f32 / scale);
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = self.state.ui_scale.max(0.5);
                let mx = position.x as f32 / scale;
                let my = position.y as f32 / scale;
                self.state.mouse = (mx, my);
                let w = self.state.window_size.0.max(1.0);
                let h = self.state.window_size.1.max(1.0);
                self.state.parallax_target = (((mx / w) * 2.0 - 1.0).clamp(-1.0, 1.0), ((my / h) * 2.0 - 1.0).clamp(-1.0, 1.0));
            }
            WindowEvent::CursorLeft { .. } => {
                self.state.mouse = (-1000.0, -1000.0);
            }
            WindowEvent::MouseInput { state, button, .. } => match (button, state) {
                (MouseButton::Left, ElementState::Pressed) => {
                    self.state.mouse_down = true;
                    self.state.mouse_pressed = true;
                    self.handle_title_drag();
                }
                (MouseButton::Left, ElementState::Released) => {
                    self.state.mouse_down = false;
                    self.state.mouse_released = true;
                }
                (MouseButton::Right, ElementState::Pressed) => {
                    self.state.right_pressed = true;
                }
                _ => {}
            },
            WindowEvent::MouseWheel { delta, .. } => match delta {
                MouseScrollDelta::LineDelta(_, y) => self.state.scroll_delta += y * 42.0,
                MouseScrollDelta::PixelDelta(p) => self.state.scroll_delta += p.y as f32,
            },
            WindowEvent::ModifiersChanged(mods) => {
                let s = mods.state();
                self.state.ctrl = s.control_key();
                self.state.shift = s.shift_key();
                self.state.alt = s.alt_key();
            }
            WindowEvent::KeyboardInput { event, .. } => self.handle_key(event),
            WindowEvent::Occluded(occ) => {
                self.occluded = occ;
                self.state.occluded = occ;
            }
            WindowEvent::Focused(focused) => {
                if !focused {
                    self.state.mouse_down = false;
                }
            }
            _ => {}
        }
    }

    fn handle_title_drag(&mut self) {
        let (mx, my) = self.state.mouse;
        let (w, h) = self.state.window_size;
        let edge = 6.0;
        let dir = if my <= edge && mx <= edge {
            Some(ResizeDirection::NorthWest)
        } else if my <= edge && mx >= w - edge {
            Some(ResizeDirection::NorthEast)
        } else if my >= h - edge && mx <= edge {
            Some(ResizeDirection::SouthWest)
        } else if my >= h - edge && mx >= w - edge {
            Some(ResizeDirection::SouthEast)
        } else if my <= edge {
            Some(ResizeDirection::North)
        } else if my >= h - edge {
            Some(ResizeDirection::South)
        } else if mx <= edge {
            Some(ResizeDirection::West)
        } else if mx >= w - edge {
            Some(ResizeDirection::East)
        } else {
            None
        };
        if let Some(dir) = dir {
            let _ = self.window.drag_resize_window(dir);
            self.state.mouse_down = false;
            self.state.mouse_pressed = false;
            return;
        }
        if my < TITLE_H {
            let over_controls = mx >= w - 168.0;
            if !over_controls {
                let now = Instant::now();
                let double = self.last_title_click.map(|t| now.duration_since(t) < Duration::from_millis(380)).unwrap_or(false);
                self.last_title_click = Some(now);
                if double {
                    let max = self.window.is_maximized();
                    self.window.set_maximized(!max);
                    self.state.maximized = !max;
                } else {
                    let _ = self.window.drag_window();
                }
                self.state.mouse_down = false;
                self.state.mouse_pressed = false;
            }
        }
    }

    fn handle_key(&mut self, event: KeyEvent) {
        if event.state != ElementState::Pressed {
            return;
        }
        let ctrl = self.state.ctrl;
        if ctrl {
            if let Key::Character(ch) = &event.logical_key {
                match ch.to_ascii_lowercase().as_str() {
                    "f" => {
                        if self.state.modal.is_none() {
                            self.state.search_focused = true;
                        }
                        return;
                    }
                    "o" => {
                        self.state.push_action(Action::ImportWallpaper);
                        return;
                    }
                    "," => {
                        self.state.push_action(Action::OpenSettings);
                        return;
                    }
                    "s" => {
                        self.state.push_action(Action::SaveLibrary);
                        return;
                    }
                    "q" => {
                        self.state.push_action(Action::Quit);
                        return;
                    }
                    _ => {}
                }
            }
        }
        match &event.logical_key {
            Key::Named(NamedKey::Backspace) => self.state.keys.push(UiKey::Backspace),
            Key::Named(NamedKey::Delete) => self.state.keys.push(UiKey::Delete),
            Key::Named(NamedKey::Enter) => self.state.keys.push(UiKey::Enter),
            Key::Named(NamedKey::Escape) => self.state.keys.push(UiKey::Escape),
            Key::Named(NamedKey::Tab) => self.state.keys.push(UiKey::Tab),
            Key::Named(NamedKey::ArrowLeft) => self.state.keys.push(UiKey::Left),
            Key::Named(NamedKey::ArrowRight) => self.state.keys.push(UiKey::Right),
            Key::Named(NamedKey::ArrowUp) => self.state.keys.push(UiKey::Up),
            Key::Named(NamedKey::ArrowDown) => self.state.keys.push(UiKey::Down),
            Key::Named(NamedKey::Home) => self.state.keys.push(UiKey::Home),
            Key::Named(NamedKey::End) => self.state.keys.push(UiKey::End),
            _ => {}
        }
        if let Some(text) = &event.text {
            if !ctrl {
                for ch in text.chars() {
                    if !ch.is_control() {
                        self.state.text_input.push(ch);
                    }
                }
            }
        }
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub fn run() -> Result<(), String> {
    let event_loop = winit::event_loop::EventLoop::new().map_err(|e| format!("EventLoop::new failed: {e}"))?;
    event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now()));
    let mut app = App::new();
    event_loop.run_app(&mut app).map_err(|e| format!("run_app failed: {e}"))
}
