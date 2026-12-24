use std::time::Instant;

use crate::library::{wallpaper_key, AppSettings, PlaylistSettings};
use crate::platform::MonitorInfo;
use crate::ui::UiKey;
use crate::wallpaper::{Wallpaper, WallpaperSettings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Installed,
    Discover,
    Workshop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortBy {
    Name,
    RecentlyAdded,
    Type,
    Category,
}

impl SortBy {
    pub fn label(self) -> &'static str {
        match self {
            SortBy::Name => "Name",
            SortBy::RecentlyAdded => "Recently added",
            SortBy::Type => "Type",
            SortBy::Category => "Category",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modal {
    Settings,
    Editor,
    Displays,
    Playlist,
    Mobile,
}

#[derive(Clone, Debug)]
pub enum Action {
    ApplyDesktop(usize),
    StopDesktop,
    ReapplyDesktop,
    ImportWallpaper,
    SaveLibrary,
    SaveSettings,
    ApplySettings,
    LoadPlaylist,
    SavePlaylist,
    SetStartWithWindows(bool),
    Minimize,
    Maximize,
    Close,
    Quit,
    OpenSettings,
    OpenDisplays,
    OpenMobile,
    OpenPlaylist,
    OpenEditor(usize),
    ToggleRemote(bool),
    ShowToast(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub message: String,
    pub kind: ToastKind,
    pub created: Instant,
}

#[derive(Clone, Debug, Default)]
pub struct EngineStats {
    pub render_fps: f32,
    pub desktop_fps: f32,
    pub frame_time_ms: f32,
    pub memory_mb: f32,
    pub peak_memory_mb: f32,
    pub private_mb: f32,
    pub render_width: u32,
    pub render_height: u32,
    pub effective_quality: f32,
    pub effective_scale: f32,
    pub target_fps: u32,
    pub memory_budget_mb: u32,
    pub gpu_name: String,
    pub backend: String,
    pub desktop_active: bool,
    pub paused: bool,
}

pub struct AppState {
    pub wallpapers: Vec<Wallpaper>,
    pub selected: Option<usize>,
    pub applied: Option<usize>,
    pub tab: Tab,
    pub search: String,
    pub search_focused: bool,
    pub sort: SortBy,
    pub sort_asc: bool,
    pub filter_category: Option<String>,
    pub filter_open: bool,
    pub sort_open: bool,
    pub quick_panel_open: bool,
    pub context_menu: Option<(usize, f32, f32)>,
    pub modal: Option<Modal>,
    pub settings: AppSettings,
    pub playlist: Vec<String>,
    pub playlist_settings: PlaylistSettings,
    pub playlist_index: usize,
    pub playlist_last_switch: Instant,
    pub toast: Option<Toast>,
    pub stats: EngineStats,
    pub monitors: Vec<MonitorInfo>,
    pub editor_index: Option<usize>,
    pub editor_draft: Option<WallpaperSettings>,
    pub mobile_remote_enabled: bool,
    pub mobile_url: String,
    pub actions: Vec<Action>,
    pub window_size: (f32, f32),
    pub ui_scale: f32,
    pub mouse: (f32, f32),
    pub mouse_down: bool,
    pub mouse_pressed: bool,
    pub mouse_released: bool,
    pub right_pressed: bool,
    pub scroll_delta: f32,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub text_input: String,
    pub keys: Vec<UiKey>,
    pub maximized: bool,
    pub occluded: bool,
    pub tooltip: Option<(String, f32, f32)>,
    pub preview_time: f32,
    pub desktop_time: f32,
    pub parallax: (f32, f32),
    pub parallax_target: (f32, f32),
    pub start_time: Instant,
    pub memory_guard_triggered: bool,
}

impl AppState {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        wallpapers: Vec<Wallpaper>,
        settings: AppSettings,
        playlist: Vec<String>,
        playlist_settings: PlaylistSettings,
        monitors: Vec<MonitorInfo>,
        gpu_name: String,
        backend: String,
        selected: Option<usize>,
        applied: Option<usize>,
    ) -> Self {
        let now = Instant::now();
        let mut stats = EngineStats::default();
        stats.target_fps = settings.fps_cap;
        stats.memory_budget_mb = settings.memory_budget_mb;
        stats.effective_quality = 1.0;
        stats.effective_scale = 1.0;
        stats.gpu_name = gpu_name;
        stats.backend = backend;
        stats.desktop_active = applied.is_some();
        let monitor = monitors.get(settings.target_display.min(monitors.len().saturating_sub(1))).cloned().unwrap_or(MonitorInfo {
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
        let (rw, rh) = settings.resolution.dimensions(&monitor);
        stats.render_width = rw;
        stats.render_height = rh;
        let ip = crate::platform::local_ip().unwrap_or_else(|| "127.0.0.1".to_string());
        Self {
            wallpapers,
            selected,
            applied,
            tab: Tab::Installed,
            search: String::new(),
            search_focused: false,
            sort: SortBy::Name,
            sort_asc: true,
            filter_category: None,
            filter_open: false,
            sort_open: false,
            quick_panel_open: false,
            context_menu: None,
            modal: None,
            settings,
            playlist,
            playlist_settings,
            playlist_index: 0,
            playlist_last_switch: now,
            toast: None,
            stats,
            monitors,
            editor_index: None,
            editor_draft: None,
            mobile_remote_enabled: false,
            mobile_url: format!("http://{ip}:8765"),
            actions: Vec::new(),
            window_size: (1152.0, 864.0),
            ui_scale: 1.0,
            mouse: (-1000.0, -1000.0),
            mouse_down: false,
            mouse_pressed: false,
            mouse_released: false,
            right_pressed: false,
            scroll_delta: 0.0,
            ctrl: false,
            shift: false,
            alt: false,
            text_input: String::new(),
            keys: Vec::new(),
            maximized: false,
            occluded: false,
            tooltip: None,
            preview_time: 0.0,
            desktop_time: 0.0,
            parallax: (0.0, 0.0),
            parallax_target: (0.0, 0.0),
            start_time: now,
            memory_guard_triggered: false,
        }
    }

    pub fn push_action(&mut self, action: Action) {
        self.actions.push(action);
    }

    pub fn show_toast(&mut self, message: impl Into<String>, kind: ToastKind) {
        self.toast = Some(Toast {
            message: message.into(),
            kind,
            created: Instant::now(),
        });
    }

    pub fn target_monitor(&self) -> MonitorInfo {
        self.monitors
            .get(self.settings.target_display.min(self.monitors.len().saturating_sub(1)))
            .cloned()
            .unwrap_or(MonitorInfo {
                index: 0,
                name: "Monitor 1".to_string(),
                device_name: String::new(),
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                refresh_hz: 60,
                is_primary: true,
            })
    }

    pub fn effective_render_size(&self) -> (u32, u32) {
        if let Some(idx) = self.applied {
            if self.wallpapers.get(idx).map(|w| w.is_video()).unwrap_or(false) {
                return (1920, 1080);
            }
        }
        let monitor = self.target_monitor();
        let (w, h) = self.settings.resolution.dimensions(&monitor);
        let scale = self.stats.effective_scale.clamp(0.5, 1.0);
        let rw = ((w as f32 * scale).round() as u32).max(640);
        let rh = ((h as f32 * scale).round() as u32).max(360);
        (rw, rh)
    }

    pub fn live_fps(&self) -> f32 {
        if self.stats.desktop_active {
            self.stats.desktop_fps
        } else {
            self.stats.render_fps
        }
    }

    pub fn add_to_playlist(&mut self, key: String) -> bool {
        if self.playlist.iter().any(|k| k == &key) {
            return false;
        }
        self.playlist.push(key);
        true
    }

    pub fn remove_from_playlist(&mut self, key: &str) {
        self.playlist.retain(|k| k != key);
    }

    pub fn is_in_playlist(&self, key: &str) -> bool {
        self.playlist.iter().any(|k| k == key)
    }

    pub fn filtered_indices(&self) -> Vec<usize> {
        let query = self.search.trim().to_lowercase();
        let mut indices: Vec<usize> = (0..self.wallpapers.len())
            .filter(|&i| {
                let w = &self.wallpapers[i];
                match self.tab {
                    Tab::Installed => true,
                    Tab::Discover => w.built_in,
                    Tab::Workshop => !w.built_in,
                }
            })
            .filter(|&i| {
                let w = &self.wallpapers[i];
                match &self.filter_category {
                    Some(cat) if cat != "All" => w.category.eq_ignore_ascii_case(cat),
                    _ => true,
                }
            })
            .filter(|&i| {
                if query.is_empty() {
                    return true;
                }
                let w = &self.wallpapers[i];
                w.title.to_lowercase().contains(&query)
                    || w.author.to_lowercase().contains(&query)
                    || w.category.to_lowercase().contains(&query)
                    || w.kind_label().to_lowercase().contains(&query)
                    || w.tags.iter().any(|t| t.to_lowercase().contains(&query))
            })
            .collect();
        indices.sort_by(|&a, &b| {
            let wa = &self.wallpapers[a];
            let wb = &self.wallpapers[b];
            let ord = match self.sort {
                SortBy::Name => wa.title.to_lowercase().cmp(&wb.title.to_lowercase()),
                SortBy::RecentlyAdded => wb.added_at.cmp(&wa.added_at).then_with(|| wa.title.to_lowercase().cmp(&wb.title.to_lowercase())),
                SortBy::Type => wa.kind_label().cmp(wb.kind_label()).then_with(|| wa.title.to_lowercase().cmp(&wb.title.to_lowercase())),
                SortBy::Category => wa.category.to_lowercase().cmp(&wb.category.to_lowercase()).then_with(|| wa.title.to_lowercase().cmp(&wb.title.to_lowercase())),
            };
            if self.sort_asc {
                ord
            } else {
                ord.reverse()
            }
        });
        indices
    }

    pub fn playlist_indices(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for key in &self.playlist {
            if let Some(idx) = self.wallpapers.iter().position(|w| &wallpaper_key(w) == key) {
                out.push(idx);
            }
        }
        out
    }
}
