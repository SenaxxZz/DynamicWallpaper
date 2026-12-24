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
