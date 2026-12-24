use std::path::Path;
use std::time::Instant;

use serde::Serialize;

use crate::gpu::{self, GpuContext};
use crate::platform;
use crate::wallpaper::{Wallpaper, WallpaperRenderer, SCENES};

#[derive(Clone, Serialize)]
pub struct SceneBench {
    pub id: String,
    pub title: String,
    pub frames: u32,
    pub pipelined_total_ms: f64,
    pub pipelined_avg_ms: f64,
    pub pipelined_fps: f64,
    pub serial_avg_ms: f64,
    pub serial_p95_ms: f64,
    pub serial_max_ms: f64,
    pub serial_fps: f64,
    pub meets_120: bool,
    pub working_set_mb: f32,
    pub peak_working_set_mb: f32,
    pub private_mb: f32,
}

#[derive(Clone, Serialize)]
pub struct BenchmarkReport {
    pub app: String,
    pub gpu: String,
    pub backend: String,
    pub render_width: u32,
    pub render_height: u32,
    pub output_width: u32,
    pub output_height: u32,
    pub frames_per_scene: u32,
    pub target_fps: u32,
    pub frame_budget_ms: f64,
    pub scenes: Vec<SceneBench>,
    pub scenes_meeting_120: usize,
    pub scene_count: usize,
    pub min_fps: f64,
    pub avg_fps: f64,
    pub max_fps: f64,
    pub peak_working_set_mb: f32,
    pub peak_private_mb: f32,
    pub memory_budget_mb: f32,
    pub memory_under_budget: bool,
    pub all_scenes_meet_120: bool,
}

pub struct BenchmarkOptions {
    pub frames: u32,
    pub width: u32,
    pub height: u32,
    pub output_width: u32,
    pub output_height: u32,
    pub scene_filter: Option<String>,
    pub out_path: Option<String>,
    pub json_path: Option<String>,
}

impl Default for BenchmarkOptions {
    fn default() -> Self {
        Self {
            frames: 120,
            width: 3840,
            height: 2160,
            output_width: 1920,
            output_height: 1080,
            scene_filter: None,
            out_path: None,
            json_path: None,
        }
    }
}

pub fn run(options: BenchmarkOptions) -> Result<(), String> {
    let frames = options.frames.max(10);
    let gpu = GpuContext::new_headless()?;
    let device = &gpu.device;
    let queue = &gpu.queue;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = WallpaperRenderer::new(device, queue, format);
    let (output_texture, output_view) = gpu::create_texture(
        device,
        options.output_width,
        options.output_height,
        format,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
        "benchmark output target",
    );
    let _ = &output_texture;

    let filter = options.scene_filter.as_ref().map(|s| s.to_ascii_lowercase());
    let selected: Vec<usize> = (0..SCENES.len())
        .filter(|i| match &filter {
            Some(f) => {
                let def = &SCENES[*i];
                def.id.to_ascii_lowercase().contains(f)
                    || def.title.to_ascii_lowercase().contains(f)
                    || i.to_string() == *f
            }
            None => true,
        })
        .collect();
    if selected.is_empty() {
        return Err(format!("no scene matches {:?}", options.scene_filter));
    }

    let frame_budget_ms = 1000.0 / 120.0;
    let mut results: Vec<SceneBench> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    lines.push("DynamicWallpaper 1.0 - Rust Edition - 4K benchmark".to_string());
    lines.push(format!("GPU: {} ({})", gpu.info.name, gpu.backend));
    lines.push(format!(
        "Render target: {}x{}  |  Output surface: {}x{}  |  Frames per scene: {}",
        options.width, options.height, options.output_width, options.output_height, frames
    ));
    lines.push(format!("Target: 120 FPS (frame budget {:.2} ms)  |  Memory budget: 200 MB", frame_budget_ms));
    lines.push(String::new());
    lines.push(format!(
        "{:<18} {:>10} {:>10} {:>10} {:>10} {:>10} {:>8} {:>8}",
        "Scene", "Pipe ms", "Pipe FPS", "Serial ms", "P95 ms", "Max ms", "WS MB", "Peak MB"
    ));

    for idx in selected {
        let wallpaper = Wallpaper::from_scene(idx);
        let def = &SCENES[idx];
        for warm in 0..8u32 {
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("benchmark warmup") });
            renderer.render_desktop(
                device,
                queue,
                &mut encoder,
                &output_view,
                options.width,
                options.height,
                &wallpaper,
                warm as f32 / 120.0,
                (0.0, 0.0),
                1.0,
            );
            queue.submit(Some(encoder.finish()));
        }
        device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("poll failed: {e}"))?;

        let start = Instant::now();
        let batch = 4u32;
        for f in 0..frames {
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("benchmark pipelined") });
            renderer.render_desktop(
                device,
                queue,
                &mut encoder,
                &output_view,
                options.width,
                options.height,
                &wallpaper,
                f as f32 / 120.0,
                (0.0, 0.0),
                1.0,
            );
            queue.submit(Some(encoder.finish()));
            if (f + 1) % batch == 0 || f + 1 == frames {
                device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("poll failed: {e}"))?;
            }
        }
        let pipelined_total_ms = start.elapsed().as_secs_f64() * 1000.0;
        let pipelined_avg_ms = pipelined_total_ms / frames as f64;
        let pipelined_fps = 1000.0 / pipelined_avg_ms.max(0.0001);

        let mut serial_times: Vec<f64> = Vec::with_capacity(frames as usize);
        for f in 0..frames {
            let t0 = Instant::now();
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("benchmark serial") });
            renderer.render_desktop(
                device,
                queue,
                &mut encoder,
                &output_view,
                options.width,
                options.height,
                &wallpaper,
                f as f32 / 120.0,
                (0.0, 0.0),
                1.0,
            );
            queue.submit(Some(encoder.finish()));
            device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("poll failed: {e}"))?;
            serial_times.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
        serial_times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let serial_avg_ms = serial_times.iter().sum::<f64>() / serial_times.len() as f64;
        let p95_idx = ((serial_times.len() as f64 * 0.95).ceil() as usize).saturating_sub(1).min(serial_times.len() - 1);
        let serial_p95_ms = serial_times[p95_idx];
        let serial_max_ms = *serial_times.last().unwrap_or(&0.0);
        let serial_fps = 1000.0 / serial_avg_ms.max(0.0001);
        let mem = platform::process_memory();
        let meets_120 = pipelined_avg_ms <= frame_budget_ms && serial_p95_ms <= frame_budget_ms;
        let row = SceneBench {
            id: def.id.to_string(),
            title: def.title.to_string(),
            frames,
            pipelined_total_ms,
            pipelined_avg_ms,
            pipelined_fps,
            serial_avg_ms,
            serial_p95_ms,
            serial_max_ms,
            serial_fps,
            meets_120,
            working_set_mb: mem.working_set_mb,
            peak_working_set_mb: mem.peak_working_set_mb,
            private_mb: mem.private_mb,
        };
        lines.push(format!(
            "{:<18} {:>10.2} {:>10.1} {:>10.2} {:>10.2} {:>10.2} {:>8.1} {:>8.1}",
            row.title, row.pipelined_avg_ms, row.pipelined_fps, row.serial_avg_ms, row.serial_p95_ms, row.serial_max_ms, row.working_set_mb, row.peak_working_set_mb
        ));
        println!(
            "{:<18} pipe {:>6.2} ms ({:>6.1} FPS)  serial {:>6.2} ms  p95 {:>6.2} ms  WS {:>5.1} MB  peak {:>5.1} MB  {}",
            row.title,
            row.pipelined_avg_ms,
            row.pipelined_fps,
            row.serial_avg_ms,
            row.serial_p95_ms,
            row.working_set_mb,
            row.peak_working_set_mb,
            if row.meets_120 { "120 OK" } else { "BELOW 120" }
        );
        results.push(row);
    }

    let scene_count = results.len();
    let scenes_meeting_120 = results.iter().filter(|r| r.meets_120).count();
    let min_fps = results.iter().map(|r| r.pipelined_fps).fold(f64::INFINITY, f64::min);
    let max_fps = results.iter().map(|r| r.pipelined_fps).fold(0.0, f64::max);
    let avg_fps = results.iter().map(|r| r.pipelined_fps).sum::<f64>() / scene_count as f64;
    let peak_working_set_mb = results.iter().map(|r| r.peak_working_set_mb).fold(0.0f32, f32::max);
    let peak_private_mb = results.iter().map(|r| r.private_mb).fold(0.0f32, f32::max);
    let memory_budget_mb = 200.0f32;
    let memory_under_budget = peak_working_set_mb <= memory_budget_mb;
    let all_scenes_meet_120 = scenes_meeting_120 == scene_count;

    lines.push(String::new());
    lines.push(format!(
        "Summary: {}/{} scenes meet 120 FPS  |  FPS min/avg/max: {:.1} / {:.1} / {:.1}",
        scenes_meeting_120, scene_count, min_fps, avg_fps, max_fps
    ));
    lines.push(format!(
        "Memory: peak working set {:.1} MB  |  peak private {:.1} MB  |  budget {:.0} MB  |  {}",
        peak_working_set_mb,
        peak_private_mb,
        memory_budget_mb,
        if memory_under_budget { "UNDER BUDGET" } else { "OVER BUDGET" }
    ));
    lines.push(format!(
        "Verdict: {}",
        if all_scenes_meet_120 && memory_under_budget {
            "PASS - all scenes sustain 120 FPS at 4K within the 200 MB budget"
        } else if memory_under_budget {
            "PARTIAL - memory is under budget, but at least one scene is below 120 FPS"
        } else {
            "FAIL - memory budget exceeded"
        }
    ));

    let report = BenchmarkReport {
        app: "DynamicWallpaper 1.0 - Rust Edition".to_string(),
        gpu: gpu.info.name.clone(),
        backend: gpu.backend.clone(),
        render_width: options.width,
        render_height: options.height,
        output_width: options.output_width,
        output_height: options.output_height,
        frames_per_scene: frames,
        target_fps: 120,
        frame_budget_ms,
        scenes: results,
        scenes_meeting_120,
        scene_count,
        min_fps,
        avg_fps,
        max_fps,
        peak_working_set_mb,
        peak_private_mb,
        memory_budget_mb,
        memory_under_budget,
        all_scenes_meet_120,
    };

    let text = lines.join("\n") + "\n";
    println!("\n{text}");
    if let Some(path) = &options.out_path {
        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        std::fs::write(path, &text).map_err(|e| format!("write benchmark report failed: {e}"))?;
    }
    if let Some(path) = &options.json_path {
        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        let json = serde_json::to_string_pretty(&report).map_err(|e| format!("serialize benchmark failed: {e}"))?;
        std::fs::write(path, json).map_err(|e| format!("write benchmark json failed: {e}"))?;
    }
    Ok(())
}
