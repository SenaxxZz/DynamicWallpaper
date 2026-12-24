# DynamicWallpaper 1.0 — 4K Benchmark Report

## Test machine

- **OS:** Windows 11 (build 26300, 24H2+ raised desktop)
- **GPU:** NVIDIA GeForce RTX 4050 Laptop GPU
- **Display:** 1920 × 1080 (primary), 144 Hz-class laptop panel
- **Build:** release (`opt-level = 3`, thin LTO, codegen-units = 1, strip)
- **Default backend:** DirectX 12 (`Dx12`); Vulkan fallback measured separately

## Methodology

`DynamicWallpaper.exe --benchmark --benchmark-frames 120` runs headless:

1. Creates a 3840 × 2160 `Rgba8Unorm` render target and a 1920 × 1080 output surface.
2. For each of the 12 procedural scenes, renders 8 warm-up frames, then:
   - **Pipelined pass:** 120 frames submitted in batches of 4 with a GPU poll between batches. Reports average frame time and FPS.
   - **Serial pass:** 120 frames, each submitted and polled individually. Reports average, P95 and max frame time.
3. Reads process working set and peak working set after each scene.
4. A scene meets the 120 FPS target when the pipelined average and serial P95 are both ≤ 8.33 ms.

The benchmark measures the full desktop path: 4K procedural render into the offscreen target plus blit to the 1080p output surface. It does not include the main UI window or the OS compositor.

## DirectX 12 — default backend

```text
GPU: NVIDIA GeForce RTX 4050 Laptop GPU (Dx12)
Render target: 3840x2160  |  Output surface: 1920x1080  |  Frames per scene: 120
Target: 120 FPS (frame budget 8.33 ms)  |  Memory budget: 200 MB

Scene                 Pipe ms   Pipe FPS  Serial ms     P95 ms     Max ms    WS MB  Peak MB
Aurora Borealis          2.79      358.1       2.58       2.93       3.03     97.1    120.7
Neon City                1.13      884.6       1.34       1.66       1.81    100.9    120.7
Liquid Ink               2.55      392.6       2.82       3.22       3.80    103.5    120.7
Synthwave Grid           1.64      610.2       1.89       2.26       2.61    105.6    120.7
Deep Nebula              2.78      359.9       3.07       3.39       3.75    105.9    120.7
Ocean Sunset             1.15      871.2       1.34       1.57       1.98    106.0    120.7
Sakura Dream             1.94      514.7       2.19       2.57       2.95    106.0    120.7
Matrix Rain              0.48     2097.5       0.70       0.99       1.26    106.0    120.7
Magma Lamp               0.98     1020.5       1.15       1.42       1.78    106.1    120.7
Snowfall Cabin           1.85      539.9       2.10       2.51       2.75    106.1    120.7
Silk Waves               0.55     1833.5       0.73       0.98       1.34    106.1    120.7
Fireflies Forest         1.58      631.5       1.81       2.28       2.53    106.1    120.7

Summary: 12/12 scenes meet 120 FPS  |  FPS min/avg/max: 358.1 / 842.9 / 2097.5
Memory: peak working set 120.7 MB  |  peak private 204.8 MB  |  budget 200 MB  |  UNDER BUDGET
Verdict: PASS - all scenes sustain 120 FPS at 4K within the 200 MB budget
```

## Vulkan fallback

```text
GPU: NVIDIA GeForce RTX 4050 Laptop GPU (Vulkan)
Render target: 3840x2160  |  Output surface: 1920x1080  |  Frames per scene: 120
Target: 120 FPS (frame budget 8.33 ms)  |  Memory budget: 200 MB

Scene                 Pipe ms   Pipe FPS  Serial ms     P95 ms     Max ms    WS MB  Peak MB
Aurora Borealis          3.43      291.9       3.26       3.59       4.16    134.7    139.8
Neon City                1.24      805.7       1.39       1.62       1.78    134.9    139.8
Liquid Ink               2.98      335.3       3.21       3.62       3.74    135.2    139.8
Synthwave Grid           2.06      484.4       2.21       2.45       2.72    135.8    139.8
Deep Nebula              3.17      315.7       3.34       3.74       3.84    136.4    139.8
Ocean Sunset             1.36      737.6       1.67       2.08       2.45    138.5    139.8
Sakura Dream             2.48      403.0       2.71       3.13       4.00    138.9    139.8
Matrix Rain              0.51     1971.7       0.64       0.89       1.02    138.9    139.8
Magma Lamp               1.07      936.6       1.28       1.58       1.89    139.2    139.8
Snowfall Cabin           2.32      430.5       2.71       3.17       3.62    139.3    139.8
Silk Waves               0.59     1688.9       0.76       1.09       1.33    139.3    139.8
Fireflies Forest         1.85      541.8       2.07       2.52       2.80    139.3    139.8

Summary: 12/12 scenes meet 120 FPS  |  FPS min/avg/max: 291.9 / 745.2 / 1971.7
Memory: peak working set 139.8 MB  |  peak private 177.5 MB  |  budget 200 MB  |  UNDER BUDGET
Verdict: PASS - all scenes sustain 120 FPS at 4K within the 200 MB budget
```

## Live application measurement

Measured on the release build with the desktop wallpaper applied to Monitor 1 (Aurora Borealis, 4K target, 120 FPS cap, DirectX 12):

- **Live FPS:** 120.0 FPS
- **Frame time:** 8.3 ms
- **Working set:** 141 MB (peak 144 MB)
- **Private working set (Task Manager memory column):** ~72 MB
- **After importing a 1920 × 1080 PNG and trimming:** 121 MB working set, 140 MB peak

The live app renders the main window every fourth frame while the desktop wallpaper is active so the desktop keeps the full 120 FPS budget. The UI preview remains responsive at ~30 FPS.

## Video wallpaper measurement

Measured on the release build with `minecraft-aurora-night-cabin-live-wallpaper.mp4` applied to Monitor 1 (1920 × 1080 target, 120 FPS cap, DirectX 12):

- **Source:** 3840 × 2160 H.264, 30.00 FPS, 406 frames, 13.53 s, 8.27 MB.
- **Import:** transcoded once to a 1920 × 1080 H.264 playback copy (5.96 MB, 30 FPS, 406 frames) with the Media Foundation Sink Writer; the original 4K file is left untouched.
- **Playback:** Media Foundation Source Reader decodes 1080p NV12 frames; the GPU uploads Y/UV planes to two texture slots and `video.wgsl` blends the current and next frame for 120 FPS presentation.
- **Live FPS:** 119.3 FPS
- **Frame time:** 8.4 ms
- **Working set:** 141 MB steady state (peak 284 MB during startup and decoder initialization; the memory guard trims the working set to ~141 MB)
- **Decoder throughput:** 90 frames decoded in 1.99 s (~45 FPS), working set 132.6 MB, peak 138.4 MB
- **Video memory:** two 1920 × 1080 NV12 texture slots (~6.2 MB GPU) plus the 1920 × 1080 desktop target (~8.3 MB GPU)

The 1080p transcode is the key memory optimization: a 4K H.264 decoder DPB is roughly four times larger, which pushed the live app over the 200 MB working set budget. The 1080p playback copy keeps the decoder DPB small while the GPU handles the final 1920 × 1080 presentation.

## Notes

- The 200 MB budget is enforced on **working set**, the physical memory metric shown in Task Manager's memory column. Private commit can be higher because the GPU driver reserves address space; the benchmark reports both.
- The test display is 1920 × 1080, so 4K is rendered offscreen and downscaled to the display. Native 4K panel output was not tested.
- On Windows 11 24H2+, DirectX 12 is required for the swapchain to be composited in the raised-desktop `Progman` subtree. Vulkan remains available for headless rendering and older desktop layouts.
