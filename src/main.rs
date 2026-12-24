#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod background;
mod benchmark;
mod gpu;
mod headless;
mod library;
mod platform;
mod remote;
mod state;
mod text;
mod theme;
mod ui;
mod video;
mod views;
mod wallpaper;

use std::path::Path;

fn arg_value(args: &[String], key: &str) -> Option<String> {
    args.iter().position(|a| a == key).and_then(|i| args.get(i + 1)).cloned()
}

fn run_import(path: &str) -> Result<(), String> {
    let gpu = gpu::GpuContext::new_headless()?;
    let renderer = wallpaper::WallpaperRenderer::new(&gpu.device, &gpu.queue, wgpu::TextureFormat::Rgba8Unorm);
    let w = library::import_wallpaper_file(&renderer, &gpu.device, &gpu.queue, Path::new(path))?;
    let mut lib = library::load_library();
    lib.imported.push(library::make_persisted_wallpaper(&w));
    library::save_library(&lib);
    println!("Imported: {} ({})", w.title, w.kind_label());
    Ok(())
}

#[cfg(windows)]
fn attach_parent_console() {
    use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
fn attach_parent_console() {}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--monitors") {
        for m in platform::enumerate_monitors() {
            println!("{:?}", m);
        }
        return;
    }
    if let Some(path) = arg_value(&args, "--video-info") {
        match video::probe_video(Path::new(&path)) {
            Ok(info) => println!("{}x{} @ {:.2} fps", info.width, info.height, info.fps),
            Err(e) => {
                eprintln!("video probe failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(path) = arg_value(&args, "--video-test") {
        let out = arg_value(&args, "--out").unwrap_or_else(|| "video_frame.png".to_string());
        match video::decode_first_frame(Path::new(&path)) {
            Ok(frame) => {
                let rgba = video::nv12_to_rgba(&frame, 1920, 1080);
                if let Err(e) = gpu::save_rgba_png(Path::new(&out), 1920, 1080, &rgba) {
                    eprintln!("save failed: {e}");
                    std::process::exit(1);
                }
                println!("decoded {}x{} pts={:.1}ms -> {}", frame.width, frame.height, frame.pts_ms, out);
            }
            Err(e) => {
                eprintln!("video decode failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(path) = arg_value(&args, "--video-test-skip") {
        let skip = arg_value(&args, "--skip").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
        let out = arg_value(&args, "--out").unwrap_or_else(|| "video_frame.png".to_string());
        match video::VideoDecoder::open(Path::new(&path)) {
            Ok(mut decoder) => {
                let mut frame = None;
                for _ in 0..=skip {
                    frame = decoder.recv_timeout(std::time::Duration::from_secs(3));
                    if frame.is_none() {
                        break;
                    }
                }
                if let Some(frame) = frame {
                    let rgba = video::nv12_to_rgba(&frame, 1920, 1080);
                    if let Err(e) = gpu::save_rgba_png(Path::new(&out), 1920, 1080, &rgba) {
                        eprintln!("save failed: {e}");
                        std::process::exit(1);
                    }
                    println!("decoded frame {} pts={:.1}ms -> {}", skip, frame.pts_ms, out);
                } else {
                    eprintln!("no frame decoded");
                    std::process::exit(1);
                }
                decoder.stop();
            }
            Err(e) => {
                eprintln!("video decode failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(path) = arg_value(&args, "--video-transcode") {
        let out = arg_value(&args, "--out").unwrap_or_else(|| "transcoded_1080p.mp4".to_string());
        match video::transcode_video_to_1080p(Path::new(&path), Path::new(&out)) {
            Ok(()) => println!("transcoded -> {}", out),
            Err(e) => {
                eprintln!("video transcode failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(path) = arg_value(&args, "--video-decode-test") {
        match video::VideoDecoder::open(Path::new(&path)) {
            Ok(mut decoder) => {
                let start = std::time::Instant::now();
                let mut count = 0u32;
                let mut last_pts = 0.0f64;
                while count < 90 {
                    if let Some(frame) = decoder.recv_timeout(std::time::Duration::from_secs(3)) {
                        last_pts = frame.pts_ms;
                        count += 1;
                    } else {
                        break;
                    }
                }
                let mem = platform::process_memory();
                println!(
                    "decoded {} frames in {:.2}s last_pts={:.1}ms working_set={:.1}MB peak={:.1}MB",
                    count,
                    start.elapsed().as_secs_f64(),
                    last_pts,
                    mem.working_set_mb,
                    mem.peak_working_set_mb
                );
                decoder.stop();
            }
            Err(e) => {
                eprintln!("video decode test failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(path) = arg_value(&args, "--import") {
        if let Err(e) = run_import(&path) {
            eprintln!("import failed: {e}");
            std::process::exit(1);
        }
        return;
    }
    if args.iter().any(|a| a == "--benchmark") {
        attach_parent_console();
        let opts = benchmark::BenchmarkOptions {
            frames: arg_value(&args, "--benchmark-frames").and_then(|v| v.parse().ok()).unwrap_or(120),
            width: arg_value(&args, "--benchmark-width").and_then(|v| v.parse().ok()).unwrap_or(3840),
            height: arg_value(&args, "--benchmark-height").and_then(|v| v.parse().ok()).unwrap_or(2160),
            output_width: arg_value(&args, "--benchmark-output-width").and_then(|v| v.parse().ok()).unwrap_or(1920),
            output_height: arg_value(&args, "--benchmark-output-height").and_then(|v| v.parse().ok()).unwrap_or(1080),
            scene_filter: arg_value(&args, "--benchmark-scene"),
            out_path: arg_value(&args, "--benchmark-out").or_else(|| Some("benchmark_report.txt".to_string())),
            json_path: arg_value(&args, "--benchmark-json"),
        };
        if let Err(e) = benchmark::run(opts) {
            eprintln!("benchmark failed: {e}");
            std::process::exit(1);
        }
        return;
    }
    if args.iter().any(|a| a == "--screenshot") {
        let path = arg_value(&args, "--screenshot").unwrap_or_else(|| "screenshot.png".to_string());
        let state = arg_value(&args, "--state").unwrap_or_else(|| "initial".to_string());
        let scene = arg_value(&args, "--scene").unwrap_or_else(|| "aurora".to_string());
        let width = arg_value(&args, "--width").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1152);
        let height = arg_value(&args, "--height").and_then(|v| v.parse::<u32>().ok()).unwrap_or(864);
        let mut h = match headless::Headless::new(width, height, &state, &scene) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("headless init failed: {e}");
                std::process::exit(1);
            }
        };
        if let Err(e) = h.render_to_png(Path::new(&path)) {
            eprintln!("screenshot failed: {e}");
            std::process::exit(1);
        }
        println!("saved {path}");
        return;
    }
    if let Err(e) = app::run() {
        eprintln!("DynamicWallpaper failed: {e}");
        std::process::exit(1);
    }
}
