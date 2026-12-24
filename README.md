# DynamicWallpaper 1.0 — Rust Edition

A native Windows animated wallpaper engine written in Rust, inspired by the Wallpaper Engine 2.x interface. It renders original procedural 4K scenes at a 120 FPS target while keeping the process working set under a 200 MB budget.

![DynamicWallpaper UI](docs/screenshot.png)

## Highlights

- **Native Rust + wgpu** — no Electron, no web runtime, no Steam dependency.
- **12 original procedural scenes** — Aurora Borealis, Neon City, Liquid Ink, Synthwave Grid, Deep Nebula, Ocean Sunset, Sakura Dream, Matrix Rain, Magma Lamp, Snowfall Cabin, Silk Waves and Fireflies Forest.
- **4K UHD render target** — 3840 × 2160 offscreen rendering, blitted to the target display. 120 FPS frame cap with uncapped headroom.
- **MP4 / H.264 video wallpapers** — import MP4/M4V files; 4K sources are transcoded once to a 1080p H.264 playback copy, decoded with Windows Media Foundation, and presented at 120 FPS with two-frame crossfade interpolation and a GPU YUV→RGB shader.
- **200 MB working set budget** — live memory meter, adaptive quality/scale guard, working set trimming after file dialogs and imports.
- **Windows desktop integration** — Windows 11 24H2+ raised-desktop embedding (layered child of `Progman`, z-ordered below `SHELLDLL_DefView`) with a classic `WorkerW` fallback for older Windows builds.
- **Wallpaper Engine-style UI** — custom borderless window, title bar, Monitor 1 header, Installed / Discover / Workshop tabs, search, category filter, sort, 6-column card grid, live preview panel, playlist controls, editor, settings, displays and mobile companion modals.
- **Live wallpaper editor** — speed, zoom, brightness, saturation, hue, parallax, quality, tint presets and tint strength with live preview and save.
- **Playlist** — add/remove wallpapers, auto-rotate, shuffle, interval, play now, save/load JSON.
- **Import** — PNG, JPG/JPEG, WebP, BMP, animated GIF and MP4/M4V video. GIFs are decoded once and capped at 32 MB / 80 frames / 1280 × 720. 4K videos are transcoded to 1080p H.264 on import to keep the decoder working set low; the original file is left untouched.
- **Local mobile remote** — opt-in HTTP server on port 8765 to select, apply, stop and control the playlist from a phone on the same Wi-Fi. No cloud connection.
- **Start with Windows** — writes/removes the `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` entry.
- **CLI tools** — headless screenshots, 4K benchmark, file import and monitor enumeration.

## Requirements

- Windows 10 or Windows 11 (Windows 11 24H2+ recommended for desktop embedding).
- A GPU with DirectX 12 or Vulkan support. DirectX 12 is the default backend on Windows; Vulkan is used as a fallback.
- Rust stable toolchain (edition 2021) to build from source.

## Build

```powershell
cargo build --release
```

The binary is written to `target\release\DynamicWallpaper.exe`.

## Run

```powershell
.\target\release\DynamicWallpaper.exe
```

The window opens centered on the primary monitor. Select a wallpaper, then click **Apply to Desktop** or double-click its card. Use **Stop** to restore the normal desktop.

### CLI

```powershell
# Headless UI screenshot
.\target\release\DynamicWallpaper.exe --screenshot ui.png --state initial --width 1152 --height 864

# 4K benchmark (all scenes, 120 frames each)
.\target\release\DynamicWallpaper.exe --benchmark --benchmark-frames 120 --benchmark-out benchmark_report.txt --benchmark-json benchmark.json

# Import a wallpaper into the local library (images, GIFs and MP4/M4V video)
.\target\release\DynamicWallpaper.exe --import C:\path\to\wallpaper.png

# Inspect a video file and decode its first frame
.\target\release\DynamicWallpaper.exe --video-info C:\path\to\video.mp4
.\target\release\DynamicWallpaper.exe --video-test C:\path\to\video.mp4 --out frame.png

# Transcode a video to a 1080p H.264 playback copy
.\target\release\DynamicWallpaper.exe --video-transcode C:\path\to\video.mp4 --out video_1080p.mp4

# List detected monitors
.\target\release\DynamicWallpaper.exe --monitors
```

Screenshot states: `initial`, `selected`, `applied`, `settings`, `editor`, `displays`, `playlist`, `discover`, `workshop`, `mobile`.

## Benchmark

Measured on Windows 11 (build 26300), NVIDIA GeForce RTX 4050 Laptop GPU, 1920 × 1080 display, DirectX 12 backend, release build. Each scene renders 120 frames at 3840 × 2160 into the offscreen target and blits to a 1920 × 1080 output surface.

| Scene | Pipelined ms | Pipelined FPS | Serial ms | P95 ms | Working set MB |
|---|---:|---:|---:|---:|---:|
| Aurora Borealis | 2.79 | 358.1 | 2.58 | 2.93 | 97.1 |
| Neon City | 1.13 | 884.6 | 1.34 | 1.66 | 100.9 |
| Liquid Ink | 2.55 | 392.6 | 2.82 | 3.22 | 103.5 |
| Synthwave Grid | 1.64 | 610.2 | 1.89 | 2.26 | 105.6 |
| Deep Nebula | 2.78 | 359.9 | 3.07 | 3.39 | 105.9 |
| Ocean Sunset | 1.15 | 871.2 | 1.34 | 1.57 | 106.0 |
| Sakura Dream | 1.94 | 514.7 | 2.19 | 2.57 | 106.0 |
| Matrix Rain | 0.48 | 2097.5 | 0.70 | 0.99 | 106.0 |
| Magma Lamp | 0.98 | 1020.5 | 1.15 | 1.42 | 106.1 |
| Snowfall Cabin | 1.85 | 539.9 | 2.10 | 2.51 | 106.1 |
| Silk Waves | 0.55 | 1833.5 | 0.73 | 0.98 | 106.1 |
| Fireflies Forest | 1.58 | 631.5 | 1.81 | 2.28 | 106.1 |

- **12 / 12 scenes meet the 120 FPS target** (8.33 ms frame budget). Minimum 358.1 FPS, average 842.9 FPS, maximum 2097.5 FPS.
- **Peak working set: 120.7 MB** — under the 200 MB budget. Peak private commit is 204.8 MB (GPU driver allocations); the budget is enforced on working set, the metric shown in Task Manager's memory column.
- **Live app with 4K desktop wallpaper active: 120.0 FPS, 8.3 ms frame time, 141 MB working set** (peak 144 MB). Task Manager reports ~72 MB private working set.
- **Live app with 1080p video wallpaper active: 119.3 FPS, 8.4 ms frame time, 141 MB working set** (peak 284 MB during startup/decoder initialization; the memory guard trims the working set to ~141 MB).
- **Vulkan fallback benchmark:** 12 / 12 scenes meet 120 FPS, minimum 291.9 FPS, average 745.2 FPS, maximum 1971.7 FPS, peak working set 139.8 MB.

See [BENCHMARK.md](BENCHMARK.md) for the full report and methodology.

## Architecture

| Module | Responsibility |
|---|---|
| `src/main.rs` | CLI entry points (`--screenshot`, `--benchmark`, `--import`, `--monitors`) and app startup. |
| `src/app.rs` | Windowed runtime, event loop, frame pacing, desktop apply/stop, import, playlist dialogs, remote commands, memory guard, FPS stats. |
| `src/gpu.rs` | wgpu instance/adapter/device setup, DX12-first backend selection, texture helpers, readback and PNG saving. |
| `src/wallpaper.rs` | Procedural/textured wallpaper renderer, 4K desktop target, preview target, thumbnails, media/GIF loading, scene metadata. |
| `src/video.rs` | Media Foundation MP4/H.264 decoder, 1080p transcode, NV12→RGBA conversion, GPU video renderer and 120 FPS frame interpolation. |
| `src/shaders/wallpaper.wgsl` | 12 procedural scene shaders plus textured image/GIF rendering. |
| `src/shaders/video.wgsl` | NV12 Y/UV sampling, BT.709 YUV→RGB conversion and two-frame crossfade interpolation. |
| `src/shaders/ui.wgsl`, `bg.wgsl`, `blit.wgsl` | UI quad batching, animated background, desktop blit. |
| `src/views.rs` | All UI drawing: title bar, header, tabs, grid, preview panel, modals, popovers, toasts. |
| `src/ui.rs` | Immediate-mode UI interaction, draw list, glyph/texture batching, clipping, tooltips. |
| `src/text.rs` | `ab_glyph` glyph atlas and text layout. |
| `src/state.rs` | `AppState`, actions, filtering/sorting, playlist helpers, stats. |
| `src/library.rs` | Settings/library persistence, import pipeline, playlist files. |
| `src/platform.rs` | Windows desktop embedding, monitor enumeration, process memory, working set trimming, registry startup, fullscreen detection. |
| `src/remote.rs` | Local HTTP remote server and HTML page. |
| `src/benchmark.rs` | Headless 4K benchmark and report generation. |
| `src/headless.rs` | Headless UI screenshot renderer. |
| `src/assets.rs` | Procedurally generated icons, snowflake pattern and app icon. |
| `src/theme.rs` | Color palette. |

### Rendering pipeline

1. The selected wallpaper is rendered every frame into a 640 × 360 preview texture for the UI.
2. When applied, procedural and image/GIF wallpapers are rendered into a 3840 × 2160 offscreen target at the configured quality/scale, then blitted to the desktop surface.
3. Video wallpapers use a 1920 × 1080 desktop target. The Media Foundation decoder thread produces 1080p NV12 frames into a bounded channel; the render thread uploads Y and UV planes to two GPU texture slots and blends the current and next frame in `video.wgsl` for 120 FPS presentation. The 1080p target keeps the decoder DPB and GPU textures small.
4. The main window UI is rendered with a custom quad/glyph batcher. When the desktop wallpaper is active, the main window is rendered every fourth frame so the desktop keeps the full 120 FPS budget; the UI remains responsive at ~30 FPS.
5. Frame pacing uses a fixed 120 Hz deadline with catch-up (no oversleep when a frame runs long).

### Desktop embedding

- **Windows 11 24H2+ (raised desktop):** `Progman` owns `SHELLDLL_DefView` and a child `WorkerW`. The wallpaper window is converted to `WS_CHILD`, given `WS_EX_LAYERED` with `SetLayeredWindowAttributes(alpha = 255)`, parented to `Progman`, and inserted directly below `SHELLDLL_DefView` with `SetWindowPos`. DirectX 12 is required for the swapchain to be composited in this subtree.
- **Classic Windows 10 / Windows 11 ≤ 23H2:** the window is parented to the top-level `WorkerW` behind the desktop icons.

## Limitations

- **Video support is MP4/M4V H.264 only.** WebM/VP9/AV1 are not supported. 4K sources are transcoded to a 1080p H.264 playback copy on import; the original file is left untouched. Video wallpapers play as-is (the editor controls are disabled for video) and have no audio.
- **4K is validated offscreen.** The test machine has a 1920 × 1080 display, so the 4K target is rendered offscreen and downscaled to the display. Native 4K panel output was not tested.
- **Windows 11 24H2+ desktop embedding requires DX12.** The Vulkan swapchain is not composited on the layered `Progman` child; Vulkan remains available for headless rendering and as a fallback on older desktop layouts.
- **Workshop tab is local.** It shows imported wallpapers and is not connected to the Steam Workshop.
- **One target display at a time.** Multi-monitor enumeration and target selection are supported, but only the selected monitor receives the animated wallpaper.
- **Mobile remote is a local HTTP page**, not a native mobile app. Windows Firewall may prompt for LAN access; localhost works without allowing it.
- **GIF playback is memory-capped** (32 MB / 80 frames / 1280 × 720). Very long or high-resolution GIFs are downscaled and frame-sampled.
- **No audio, no Steam integration, no cloud sync.**

## License

MIT
