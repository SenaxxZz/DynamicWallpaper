use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::platform::MonitorInfo;
use crate::wallpaper::{
    fnv1a, load_media_file, now_millis, upload_thumbnail, Wallpaper, WallpaperSettings, WallpaperSource, WallpaperRenderer, SCENES,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionPreset {
    Uhd4K,
    Qhd1440p,
    Fhd1080p,
    Native,
}

impl ResolutionPreset {
    pub fn dimensions(self, monitor: &MonitorInfo) -> (u32, u32) {
        match self {
            ResolutionPreset::Uhd4K => (3840, 2160),
            ResolutionPreset::Qhd1440p => (2560, 1440),
            ResolutionPreset::Fhd1080p => (1920, 1080),
            ResolutionPreset::Native => (monitor.width.max(1), monitor.height.max(1)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityPreset {
    Auto,
    Ultra,
    High,
    Balanced,
}

impl QualityPreset {
    pub fn factor(self) -> f32 {
        match self {
            QualityPreset::Auto => 1.0,
            QualityPreset::Ultra => 1.0,
            QualityPreset::High => 0.85,
            QualityPreset::Balanced => 0.65,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            QualityPreset::Auto => "Auto",
            QualityPreset::Ultra => "Ultra",
            QualityPreset::High => "High",
            QualityPreset::Balanced => "Balanced",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppSettings {
    pub resolution: ResolutionPreset,
    pub fps_cap: u32,
    pub quality: QualityPreset,
    pub memory_budget_mb: u32,
    pub vsync: bool,
    pub adaptive_quality: bool,
    pub pause_on_fullscreen: bool,
    pub pause_when_minimized: bool,
    pub apply_on_launch: bool,
    pub start_with_windows: bool,
    pub target_display: usize,
    pub show_perf_overlay: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            resolution: ResolutionPreset::Uhd4K,
            fps_cap: 120,
            quality: QualityPreset::Auto,
            memory_budget_mb: 200,
            vsync: false,
            adaptive_quality: true,
            pause_on_fullscreen: true,
            pause_when_minimized: true,
            apply_on_launch: false,
            start_with_windows: false,
            target_display: 0,
            show_perf_overlay: true,
        }
    }
}

impl AppSettings {
    pub fn clamp(&mut self) {
        self.fps_cap = match self.fps_cap {
            0..=30 => 30,
            31..=60 => 60,
            61..=90 => 90,
            91..=120 => 120,
            _ => 144,
        };
        self.memory_budget_mb = self.memory_budget_mb.clamp(120, 320);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlaylistSettings {
    pub auto_rotate: bool,
    pub interval_secs: u64,
    pub shuffle: bool,
}

impl Default for PlaylistSettings {
    fn default() -> Self {
        Self {
            auto_rotate: false,
            interval_secs: 30,
            shuffle: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlaylistFile {
    pub playlist: Vec<String>,
    pub settings: PlaylistSettings,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PersistedWallpaper {
    pub source: WallpaperSource,
    pub title: String,
    pub settings: WallpaperSettings,
    pub added_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PersistedLibrary {
    pub imported: Vec<PersistedWallpaper>,
    pub builtin_settings: HashMap<String, WallpaperSettings>,
    pub playlist: Vec<String>,
    pub playlist_settings: PlaylistSettings,
    pub selected_key: Option<String>,
    pub applied_key: Option<String>,
}

pub fn app_data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DynamicWallpaper")
}

pub fn wallpapers_dir() -> PathBuf {
    app_data_dir().join("wallpapers")
}

pub fn settings_path() -> PathBuf {
    app_data_dir().join("settings.json")
}

pub fn library_path() -> PathBuf {
    app_data_dir().join("library.json")
}

pub fn load_settings() -> AppSettings {
    let mut s: AppSettings = std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|txt| serde_json::from_str(&txt).ok())
        .unwrap_or_default();
    s.clamp();
    s
}

pub fn save_settings(settings: &AppSettings) {
    let dir = app_data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(txt) = serde_json::to_string_pretty(settings) {
        let _ = std::fs::write(settings_path(), txt);
    }
}

pub fn load_library() -> PersistedLibrary {
    std::fs::read_to_string(library_path())
        .ok()
        .and_then(|txt| serde_json::from_str(&txt).ok())
        .unwrap_or_default()
}

pub fn save_library(lib: &PersistedLibrary) {
    let dir = app_data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(txt) = serde_json::to_string_pretty(lib) {
        let _ = std::fs::write(library_path(), txt);
    }
}

pub fn wallpaper_key(w: &Wallpaper) -> String {
    match &w.source {
        WallpaperSource::Procedural { scene } => format!("scene:{}", SCENES.get(*scene).map(|s| s.id).unwrap_or("unknown")),
        WallpaperSource::Image { path } => format!("import:{path}"),
        WallpaperSource::Gif { path } => format!("import:{path}"),
        WallpaperSource::Video { path } => format!("import:{path}"),
    }
}

pub fn key_for_scene(scene: usize) -> String {
    format!("scene:{}", SCENES.get(scene).map(|s| s.id).unwrap_or("unknown"))
}

pub fn build_builtin_wallpapers(persisted: &PersistedLibrary) -> Vec<Wallpaper> {
    let mut out = Vec::with_capacity(SCENES.len());
    for (i, _) in SCENES.iter().enumerate() {
        let mut w = Wallpaper::from_scene(i);
        let key = key_for_scene(i);
        if let Some(settings) = persisted.builtin_settings.get(&key) {
            w.settings = settings.clone();
            w.settings.clamp();
        }
        out.push(w);
    }
    out
}

fn unique_import_path(file_name: &str) -> PathBuf {
    let dir = wallpapers_dir();
    let _ = std::fs::create_dir_all(&dir);
    let safe: String = file_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let stamp = now_millis();
    dir.join(format!("{stamp}_{safe}"))
}

pub fn import_wallpaper_file(
    renderer: &WallpaperRenderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    source_path: &Path,
) -> Result<Wallpaper, String> {
    let ext = source_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "mp4" | "m4v") {
        return Err(format!("Unsupported file type: .{ext}"));
    }
    if matches!(ext.as_str(), "mp4" | "m4v") {
        let info = crate::video::probe_video(source_path)?;
        let stem = source_path.file_stem().and_then(|s| s.to_str()).unwrap_or("video");
        let out_name = format!("{stem}_1080p.mp4");
        let dest = unique_import_path(&out_name);
        if info.width > 1920 {
            if let Err(e) = crate::video::transcode_video_to_1080p(source_path, &dest) {
                let _ = std::fs::remove_file(&dest);
                return Err(e);
            }
        } else {
            std::fs::copy(source_path, &dest).map_err(|e| format!("copy video failed: {e}"))?;
        }
        let (rgba, tw, th) = video_thumbnail(&dest)?;
        let thumb = upload_thumbnail(renderer, device, queue, &rgba, tw, th);
        let added_at = now_millis();
        let mut w = Wallpaper::from_video(&dest, thumb, added_at);
        let title = source_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Video Wallpaper")
            .replace(['_', '-'], " ");
        if !title.trim().is_empty() {
            w.title = title;
        }
        w.id = fnv1a(&format!("video:{}:{}", dest.to_string_lossy(), added_at));
        return Ok(w);
    }
    let file_name = source_path.file_name().and_then(|s| s.to_str()).unwrap_or("wallpaper");
    let dest = unique_import_path(file_name);
    let stored_path = match std::fs::copy(source_path, &dest) {
        Ok(_) => dest,
        Err(_) => source_path.to_path_buf(),
    };
    let loaded = load_media_file(renderer, device, queue, &stored_path)?;
    let thumb = upload_thumbnail(renderer, device, queue, &loaded.thumb_rgba, loaded.thumb_w, loaded.thumb_h);
    let added_at = now_millis();
    let mut w = Wallpaper::from_imported(&stored_path, loaded.media, thumb, added_at);
    let title = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported Wallpaper")
        .replace(['_', '-'], " ");
    if !title.trim().is_empty() {
        w.title = title;
    }
    w.id = fnv1a(&format!("import:{}:{}", stored_path.to_string_lossy(), added_at));
    Ok(w)
}

pub fn load_imported_wallpaper(
    renderer: &WallpaperRenderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    persisted: &PersistedWallpaper,
) -> Result<Wallpaper, String> {
    let path = match &persisted.source {
        WallpaperSource::Image { path } | WallpaperSource::Gif { path } | WallpaperSource::Video { path } => PathBuf::from(path),
        WallpaperSource::Procedural { .. } => return Err("not an imported wallpaper".to_string()),
    };
    if !path.exists() {
        return Err(format!("Missing file: {}", path.display()));
    }
    if matches!(persisted.source, WallpaperSource::Video { .. }) {
        let (rgba, tw, th) = video_thumbnail(&path)?;
        let thumb = upload_thumbnail(renderer, device, queue, &rgba, tw, th);
        let mut w = Wallpaper::from_video(&path, thumb, persisted.added_at);
        if !persisted.title.trim().is_empty() {
            w.title = persisted.title.clone();
        }
        w.settings = persisted.settings.clone();
        w.settings.clamp();
        w.id = fnv1a(&format!("video:{}:{}", path.to_string_lossy(), persisted.added_at));
        return Ok(w);
    }
    let loaded = load_media_file(renderer, device, queue, &path)?;
    let thumb = upload_thumbnail(renderer, device, queue, &loaded.thumb_rgba, loaded.thumb_w, loaded.thumb_h);
    let mut w = Wallpaper::from_imported(&path, loaded.media, thumb, persisted.added_at);
    if !persisted.title.trim().is_empty() {
        w.title = persisted.title.clone();
    }
    w.settings = persisted.settings.clone();
    w.settings.clamp();
    w.id = fnv1a(&format!("import:{}:{}", path.to_string_lossy(), persisted.added_at));
    Ok(w)
}

fn video_thumbnail(path: &Path) -> Result<(Vec<u8>, u32, u32), String> {
    let frame = crate::video::decode_first_frame(path)?;
    let tw = 384u32;
    let th = 216u32;
    let rgba = crate::video::nv12_to_rgba(&frame, tw, th);
    Ok((rgba, tw, th))
}

pub fn make_persisted_wallpaper(w: &Wallpaper) -> PersistedWallpaper {
    PersistedWallpaper {
        source: w.source.clone(),
        title: w.title.clone(),
        settings: w.settings.clone(),
        added_at: w.added_at,
    }
}
