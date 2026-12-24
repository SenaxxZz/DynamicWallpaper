use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TryRecvError};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct VideoInfo {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
}

#[derive(Clone)]
pub struct VideoFrame {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub pts_ms: f64,
}

pub struct VideoDecoder {
    rx: Receiver<VideoFrame>,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
    pub width: u32,
    pub height: u32,
}

impl VideoDecoder {
    pub fn open(path: &Path) -> Result<Self, String> {
        let info = probe_video(path)?;
        let target_width = info.width.max(1);
        let target_height = info.height.max(1);
        let (tx, rx) = sync_channel::<VideoFrame>(1);
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let path_owned = path.to_path_buf();
        let (init_tx, init_rx) = sync_channel::<Result<(u32, u32, f64), String>>(1);
        let join = std::thread::Builder::new()
            .name("dw-video-decoder".to_string())
            .spawn(move || {
                let result = decoder_thread(path_owned, target_width, target_height, tx, stop_thread, init_tx);
                if let Err(e) = result {
                    eprintln!("video decoder stopped: {e}");
                }
            })
            .map_err(|e| format!("spawn video decoder failed: {e}"))?;
        let (width, height, _fps) = match init_rx.recv_timeout(Duration::from_secs(8)) {
            Ok(Ok(v)) => v,
            Ok(Err(e)) => {
                stop.store(true, Ordering::SeqCst);
                let _ = join.join();
                return Err(e);
            }
            Err(_) => {
                stop.store(true, Ordering::SeqCst);
                let _ = join.join();
                return Err("video decoder did not start in time".to_string());
            }
        };
        Ok(Self {
            rx,
            stop,
            join: Some(join),
            width,
            height,
        })
    }

    pub fn try_recv(&self) -> Option<VideoFrame> {
        match self.rx.try_recv() {
            Ok(frame) => Some(frame),
            Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => None,
        }
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Option<VideoFrame> {
        self.rx.recv_timeout(timeout).ok()
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for VideoDecoder {
    fn drop(&mut self) {
        self.stop();
    }
}

pub struct VideoRenderer {
    pipeline: wgpu::RenderPipeline,
    bind_groups: [wgpu::BindGroup; 2],
    uniform: wgpu::Buffer,
    textures: [[wgpu::Texture; 2]; 2],
    width: u32,
    height: u32,
}

impl VideoRenderer {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, width: u32, height: u32) -> Self {
        let width = (width.max(2)) & !1;
        let height = (height.max(2)) & !1;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("video shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/video.wgsl").into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("video bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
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
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("video pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("video pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_fullscreen"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_video"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("video params"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("video sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let mut textures = Vec::new();
        let mut views = Vec::new();
        for _ in 0..2 {
            let (y_tex, y_view) = crate::gpu::create_texture(
                device,
                width,
                height,
                wgpu::TextureFormat::R8Unorm,
                wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                "video y",
            );
            let (uv_tex, uv_view) = crate::gpu::create_texture(
                device,
                width / 2,
                height / 2,
                wgpu::TextureFormat::Rg8Unorm,
                wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                "video uv",
            );
            textures.push([y_tex, uv_tex]);
            views.push([y_view, uv_view]);
        }
        let textures: [[wgpu::Texture; 2]; 2] = textures.try_into().ok().unwrap();
        let views: [[wgpu::TextureView; 2]; 2] = views.try_into().ok().unwrap();
        let make_bg = |a: usize, b: usize| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("video bind group"),
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&views[a][0]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&views[a][1]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&views[b][0]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::TextureView(&views[b][1]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 5,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                ],
            })
        };
        let bg01 = make_bg(0, 1);
        let bg10 = make_bg(1, 0);
        Self {
            pipeline,
            bind_groups: [bg01, bg10],
            uniform,
            textures,
            width,
            height,
        }
    }

    pub fn upload(&self, queue: &wgpu::Queue, slot: usize, frame: &VideoFrame) {
        let slot = slot & 1;
        if frame.width != self.width || frame.height != self.height {
            return;
        }
        let y_size = (self.width * self.height) as usize;
        let uv_size = (self.width * (self.height / 2)) as usize;
        if frame.data.len() < y_size + uv_size {
            return;
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.textures[slot][0],
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &frame.data[..y_size],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.width),
                rows_per_image: Some(self.height),
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.textures[slot][1],
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &frame.data[y_size..y_size + uv_size],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.width),
                rows_per_image: Some(self.height / 2),
            },
            wgpu::Extent3d {
                width: self.width / 2,
                height: self.height / 2,
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn render(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        current_slot: usize,
        blend: f32,
    ) {
        let params: [f32; 4] = [blend.clamp(0.0, 1.0), 0.0, 0.0, 0.0];
        queue.write_buffer(&self.uniform, 0, bytemuck::cast_slice(&params));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("video pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_groups[current_slot & 1], &[]);
        pass.draw(0..3, 0..1);
    }
}

pub struct VideoPlayback {
    decoder: VideoDecoder,
    renderer: VideoRenderer,
    current_slot: usize,
    next_slot: Option<usize>,
    current_pts_ms: f64,
    next_pts_ms: Option<f64>,
    start_time: Instant,
}

impl VideoPlayback {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, path: &Path) -> Result<Self, String> {
        let decoder = VideoDecoder::open(path)?;
        let width = (decoder.width.max(2)) & !1;
        let height = (decoder.height.max(2)) & !1;
        let renderer = VideoRenderer::new(device, wgpu::TextureFormat::Rgba8Unorm, width, height);
        let first = decoder
            .recv_timeout(Duration::from_secs(4))
            .ok_or_else(|| "video decoder produced no frames".to_string())?;
        renderer.upload(queue, 0, &first);
        let current_pts_ms = first.pts_ms.max(0.0);
        let start_time = Instant::now() - Duration::from_millis(current_pts_ms as u64);
        let mut playback = Self {
            decoder,
            renderer,
            current_slot: 0,
            next_slot: None,
            current_pts_ms,
            next_pts_ms: None,
            start_time,
        };
        if let Some(frame) = playback.decoder.try_recv() {
            playback.renderer.upload(queue, 1, &frame);
            playback.next_slot = Some(1);
            playback.next_pts_ms = Some(frame.pts_ms);
        }
        Ok(playback)
    }

    pub fn update(&mut self, queue: &wgpu::Queue) {
        if self.next_slot.is_none() {
            if let Some(frame) = self.decoder.try_recv() {
                let slot = 1 - self.current_slot;
                self.renderer.upload(queue, slot, &frame);
                self.next_slot = Some(slot);
                self.next_pts_ms = Some(frame.pts_ms);
            }
        }
        loop {
            let Some(next_slot) = self.next_slot else { break };
            let Some(next_pts) = self.next_pts_ms else { break };
            let elapsed = self.start_time.elapsed().as_secs_f64() * 1000.0;
            if elapsed < next_pts {
                break;
            }
            self.current_slot = next_slot;
            self.current_pts_ms = next_pts;
            self.next_slot = None;
            self.next_pts_ms = None;
            if let Some(frame) = self.decoder.try_recv() {
                let slot = 1 - self.current_slot;
                self.renderer.upload(queue, slot, &frame);
                self.next_slot = Some(slot);
                self.next_pts_ms = Some(frame.pts_ms);
            } else {
                break;
            }
        }
    }

    pub fn blend(&self) -> f32 {
        let Some(next_pts) = self.next_pts_ms else { return 0.0 };
        let elapsed = self.start_time.elapsed().as_secs_f64() * 1000.0;
        let span = (next_pts - self.current_pts_ms).max(1.0);
        ((elapsed - self.current_pts_ms) / span).clamp(0.0, 1.0) as f32
    }

    pub fn current_slot(&self) -> usize {
        self.current_slot
    }

    pub fn renderer(&self) -> &VideoRenderer {
        &self.renderer
    }

}

pub fn probe_video(path: &Path) -> Result<VideoInfo, String> {
    with_media_foundation(|| {
        let reader = create_reader(path, 0, 0)?;
        let native = unsafe { reader.GetNativeMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, 0) }
            .map_err(|e| format!("GetNativeMediaType failed: {e}"))?;
        let frame_size = unsafe { native.GetUINT64(&MF_MT_FRAME_SIZE) }.unwrap_or(0);
        let width = (frame_size >> 32) as u32;
        let height = (frame_size & 0xFFFF_FFFF) as u32;
        let frame_rate = unsafe { native.GetUINT64(&MF_MT_FRAME_RATE) }.unwrap_or((30u64 << 32) | 1);
        let fps = (frame_rate >> 32) as f64 / (frame_rate & 0xFFFF_FFFF).max(1) as f64;
        Ok(VideoInfo {
            width,
            height,
            fps,
        })
    })
}

pub fn decode_first_frame(path: &Path) -> Result<VideoFrame, String> {
    let info = probe_video(path)?;
    with_media_foundation(|| {
        let (reader, width, height, stride, _fps) = create_reader_with_info(path, info.width.max(1), info.height.max(1))?;
        let mut actual_stream = 0u32;
        let mut flags = 0u32;
        let mut timestamp = 0i64;
        let mut sample: Option<IMFSample> = None;
        unsafe {
            reader
                .ReadSample(
                    MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32,
                    0,
                    Some(&mut actual_stream),
                    Some(&mut flags),
                    Some(&mut timestamp),
                    Some(&mut sample),
                )
                .map_err(|e| format!("ReadSample failed: {e}"))?;
        }
        let sample = sample.ok_or_else(|| "video contains no decodable frame".to_string())?;
        let frame = extract_frame(&sample, width, height, stride, timestamp as f64 / 10000.0)?;
        Ok(frame)
    })
}

fn decoder_thread(
    path: std::path::PathBuf,
    target_width: u32,
    target_height: u32,
    tx: SyncSender<VideoFrame>,
    stop: Arc<AtomicBool>,
    init_tx: SyncSender<Result<(u32, u32, f64), String>>,
) -> Result<(), String> {
    let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
    if let Err(e) = unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) } {
        let _ = init_tx.send(Err(format!("MFStartup failed: {e}")));
        if com_ok {
            unsafe { CoUninitialize() };
        }
        return Err(format!("MFStartup failed: {e}"));
    }
    let result = (|| -> Result<(), String> {
        let mut loop_offset_ms = 0.0f64;
        let mut base_pts_ms: Option<f64> = None;
        let mut first = true;
        loop {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            let (reader, width, height, _stride, fps) = match create_reader_with_info(&path, target_width, target_height) {
                Ok(v) => v,
                Err(e) => {
                    if first {
                        let _ = init_tx.send(Err(e.clone()));
                    }
                    return Err(e);
                }
            };
            let out_width = if width > 1920 { 1920 } else { width & !1 };
            let out_height = if width > 1920 {
                (((height as u64 * out_width as u64) / width.max(1) as u64) as u32) & !1
            } else {
                height & !1
            };
            if first {
                let _ = init_tx.send(Ok((out_width.max(2), out_height.max(2), fps)));
                first = false;
            }
            let frame_interval_ms = 1000.0 / fps.max(1.0);
            let mut last_pts_ms = 0.0f64;
            loop {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let mut actual_stream = 0u32;
                let mut flags = 0u32;
                let mut timestamp = 0i64;
                let mut sample: Option<IMFSample> = None;
                if let Err(e) = unsafe {
                    reader.ReadSample(
                        MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32,
                        0,
                        Some(&mut actual_stream),
                        Some(&mut flags),
                        Some(&mut timestamp),
                        Some(&mut sample),
                    )
                } {
                    return Err(format!("ReadSample failed: {e}"));
                }
                if (flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
                    break;
                }
                if let Some(sample) = sample {
                    let pts_ms = timestamp as f64 / 10000.0;
                    let normalized = match base_pts_ms {
                        Some(base) => (pts_ms - base).max(0.0),
                        None => {
                            base_pts_ms = Some(pts_ms);
                            0.0
                        }
                    };
                    last_pts_ms = normalized;
                    let mut frame = extract_frame_downscaled(&sample, width, height, out_width.max(2), out_height.max(2), loop_offset_ms + normalized)?;
                    loop {
                        if stop.load(Ordering::SeqCst) {
                            return Ok(());
                        }
                        match tx.try_send(frame) {
                            Ok(()) => break,
                            Err(std::sync::mpsc::TrySendError::Full(returned)) => {
                                frame = returned;
                                std::thread::sleep(Duration::from_millis(2));
                            }
                            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => return Ok(()),
                        }
                    }
                }
            }
            if stop.load(Ordering::SeqCst) {
                break;
            }
            loop_offset_ms += last_pts_ms + frame_interval_ms;
        }
        Ok(())
    })();
    let _ = unsafe { MFShutdown() };
    if com_ok {
        unsafe { CoUninitialize() };
    }
    result
}

fn with_media_foundation<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
    if let Err(e) = unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) } {
        if com_ok {
            unsafe { CoUninitialize() };
        }
        return Err(format!("MFStartup failed: {e}"));
    }
    let result = f();
    let _ = unsafe { MFShutdown() };
    if com_ok {
        unsafe { CoUninitialize() };
    }
    result
}

fn create_reader(path: &Path, target_width: u32, target_height: u32) -> Result<IMFSourceReader, String> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut attrs: Option<IMFAttributes> = None;
    unsafe { MFCreateAttributes(&mut attrs, 1) }.map_err(|e| format!("MFCreateAttributes failed: {e}"))?;
    let attrs = attrs.ok_or_else(|| "MFCreateAttributes returned null".to_string())?;
    let _ = unsafe { attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1) };
    let reader = unsafe { MFCreateSourceReaderFromURL(PCWSTR(wide.as_ptr()), &attrs) }
        .map_err(|e| format!("MFCreateSourceReaderFromURL failed: {e}"))?;
    let _ = unsafe { reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false) };
    let _ = unsafe { reader.SetStreamSelection(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, true) };
    if target_width > 0 && target_height > 0 {
        let media_type = unsafe { MFCreateMediaType() }.map_err(|e| format!("MFCreateMediaType failed: {e}"))?;
        unsafe {
            media_type
                .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                .map_err(|e| format!("SetGUID major failed: {e}"))?;
            media_type
                .SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12)
                .map_err(|e| format!("SetGUID subtype failed: {e}"))?;
            media_type
                .SetUINT64(&MF_MT_FRAME_SIZE, ((target_width as u64) << 32) | target_height as u64)
                .map_err(|e| format!("SetUINT64 frame size failed: {e}"))?;
        }
        unsafe { reader.SetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, None, &media_type) }
            .map_err(|e| format!("SetCurrentMediaType failed: {e}"))?;
    }
    Ok(reader)
}

fn create_reader_with_info(
    path: &Path,
    target_width: u32,
    target_height: u32,
) -> Result<(IMFSourceReader, u32, u32, i32, f64), String> {
    let reader = create_reader(path, target_width, target_height)?;
    let current = unsafe { reader.GetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32) }
        .map_err(|e| format!("GetCurrentMediaType failed: {e}"))?;
    let frame_size = unsafe { current.GetUINT64(&MF_MT_FRAME_SIZE) }.unwrap_or(0);
    let mut width = (frame_size >> 32) as u32;
    let mut height = (frame_size & 0xFFFF_FFFF) as u32;
    if width == 0 || height == 0 {
        width = target_width.max(1);
        height = target_height.max(1);
    }
    let stride = unsafe { current.GetUINT32(&MF_MT_DEFAULT_STRIDE) }.unwrap_or(width * 4) as i32;
    let frame_rate = unsafe { current.GetUINT64(&MF_MT_FRAME_RATE) }.unwrap_or((30u64 << 32) | 1);
    let fps = (frame_rate >> 32) as f64 / (frame_rate & 0xFFFF_FFFF).max(1) as f64;
    Ok((reader, width, height, stride, fps))
}

fn extract_frame(sample: &IMFSample, width: u32, height: u32, _stride: i32, pts_ms: f64) -> Result<VideoFrame, String> {
    let buffer = unsafe { sample.ConvertToContiguousBuffer() }.map_err(|e| format!("ConvertToContiguousBuffer failed: {e}"))?;
    let mut ptr: *mut u8 = std::ptr::null_mut();
    let mut max_len = 0u32;
    let mut cur_len = 0u32;
    unsafe { buffer.Lock(&mut ptr, Some(&mut max_len), Some(&mut cur_len)) }
        .map_err(|e| format!("IMFMediaBuffer::Lock failed: {e}"))?;
    let y_stride = width as usize;
    let uv_stride = width as usize;
    let h = height as usize;
    let aligned_h = (h + 15) & !15;
    let y_size = y_stride * h;
    let uv_offset = y_stride * aligned_h;
    let uv_size = uv_stride * (h / 2);
    let mut data = vec![0u8; y_size + uv_size];
    if !ptr.is_null() && cur_len as usize >= uv_offset + uv_size {
        let src = unsafe { std::slice::from_raw_parts(ptr, cur_len as usize) };
        for row in 0..h {
            let start = row * y_stride;
            data[row * y_stride..(row + 1) * y_stride].copy_from_slice(&src[start..start + y_stride]);
        }
        for row in 0..(h / 2) {
            let start = uv_offset + row * uv_stride;
            data[y_size + row * uv_stride..y_size + (row + 1) * uv_stride].copy_from_slice(&src[start..start + uv_stride]);
        }
    }
    let _ = unsafe { buffer.Unlock() };
    Ok(VideoFrame {
        data,
        width,
        height,
        pts_ms,
    })
}

fn downscale_nv12_planes(src_y: &[u8], y_stride: usize, src_uv: &[u8], uv_stride: usize, w: usize, h: usize, ow: usize, oh: usize) -> Vec<u8> {
    let out_y_size = ow * oh;
    let out_uv_size = ow * (oh / 2);
    let mut out = vec![0u8; out_y_size + out_uv_size];
    if w == 0 || h == 0 || ow == 0 || oh == 0 {
        return out;
    }
    if w == ow * 2 && h == oh * 2 {
        for oy in 0..oh {
            let sy = oy * 2;
            let row0 = sy * y_stride;
            let row1 = (sy + 1) * y_stride;
            let dst_row = oy * ow;
            for ox in 0..ow {
                let sx = ox * 2;
                let sum = src_y[row0 + sx] as u32
                    + src_y[row0 + sx + 1] as u32
                    + src_y[row1 + sx] as u32
                    + src_y[row1 + sx + 1] as u32;
                out[dst_row + ox] = ((sum + 2) >> 2) as u8;
            }
        }
        let out_uvw = ow / 2;
        let out_uvh = oh / 2;
        for oy in 0..out_uvh {
            let sy = oy * 2;
            let row0 = sy * uv_stride;
            let row1 = (sy + 1) * uv_stride;
            let dst_row = out_y_size + oy * ow;
            for ox in 0..out_uvw {
                let sx = ox * 4;
                let i00 = row0 + sx;
                let i01 = i00 + 2;
                let i10 = row1 + sx;
                let i11 = i10 + 2;
                let u = (src_uv[i00] as u32 + src_uv[i01] as u32 + src_uv[i10] as u32 + src_uv[i11] as u32 + 2) >> 2;
                let v = (src_uv[i00 + 1] as u32 + src_uv[i01 + 1] as u32 + src_uv[i10 + 1] as u32 + src_uv[i11 + 1] as u32 + 2) >> 2;
                out[dst_row + ox * 2] = u as u8;
                out[dst_row + ox * 2 + 1] = v as u8;
            }
        }
        return out;
    }
    for oy in 0..oh {
        let sy0 = oy * h / oh;
        let sy1 = ((oy + 1) * h / oh).max(sy0 + 1).min(h);
        for ox in 0..ow {
            let sx0 = ox * w / ow;
            let sx1 = ((ox + 1) * w / ow).max(sx0 + 1).min(w);
            let mut sum = 0u32;
            let mut count = 0u32;
            for sy in sy0..sy1 {
                let row = sy * y_stride;
                for sx in sx0..sx1 {
                    sum += src_y[row + sx] as u32;
                    count += 1;
                }
            }
            out[oy * ow + ox] = (sum / count.max(1)) as u8;
        }
    }
    let uvw = w / 2;
    let uvh = h / 2;
    let out_uvw = ow / 2;
    let out_uvh = oh / 2;
    for oy in 0..out_uvh {
        let sy0 = oy * uvh / out_uvh.max(1);
        let sy1 = ((oy + 1) * uvh / out_uvh.max(1)).max(sy0 + 1).min(uvh);
        for ox in 0..out_uvw {
            let sx0 = ox * uvw / out_uvw.max(1);
            let sx1 = ((ox + 1) * uvw / out_uvw.max(1)).max(sx0 + 1).min(uvw);
            let mut su = 0u32;
            let mut sv = 0u32;
            let mut count = 0u32;
            for sy in sy0..sy1 {
                let row = sy * uv_stride;
                for sx in sx0..sx1 {
                    let idx = row + sx * 2;
                    su += src_uv[idx] as u32;
                    sv += src_uv[idx + 1] as u32;
                    count += 1;
                }
            }
            let c = count.max(1);
            let dst = out_y_size + oy * ow + ox * 2;
            out[dst] = (su / c) as u8;
            out[dst + 1] = (sv / c) as u8;
        }
    }
    out
}

fn extract_frame_downscaled(
    sample: &IMFSample,
    width: u32,
    height: u32,
    out_width: u32,
    out_height: u32,
    pts_ms: f64,
) -> Result<VideoFrame, String> {
    let buffer = unsafe { sample.ConvertToContiguousBuffer() }.map_err(|e| format!("ConvertToContiguousBuffer failed: {e}"))?;
    let w = width as usize;
    let h = height as usize;
    let ow = out_width as usize;
    let oh = out_height as usize;
    let mut ptr: *mut u8 = std::ptr::null_mut();
    let mut max_len = 0u32;
    let mut cur_len = 0u32;
    unsafe { buffer.Lock(&mut ptr, Some(&mut max_len), Some(&mut cur_len)) }
        .map_err(|e| format!("IMFMediaBuffer::Lock failed: {e}"))?;
    let y_size = w * h;
    let aligned_h = (h + 15) & !15;
    let uv_offset = w * aligned_h;
    let uv_size = w * (h / 2);
    let mut data = vec![0u8; ow * oh + ow * (oh / 2)];
    if !ptr.is_null() && cur_len as usize >= uv_offset + uv_size {
        let src = unsafe { std::slice::from_raw_parts(ptr, cur_len as usize) };
        data = downscale_nv12_planes(&src[..y_size], w, &src[uv_offset..uv_offset + uv_size], w, w, h, ow, oh);
    }
    let _ = unsafe { buffer.Unlock() };
    Ok(VideoFrame {
        data,
        width: out_width,
        height: out_height,
        pts_ms,
    })
}

pub fn transcode_video_to_1080p(input: &Path, output: &Path) -> Result<(), String> {
    let info = probe_video(input)?;
    let out_w = 1920u32;
    let out_h = 1080u32;
    let fps = info.fps.max(1.0);
    let fps_int = fps.round().max(1.0) as u64;
    with_media_foundation(|| {
        let (reader, width, height, _stride, _fps) = create_reader_with_info(input, info.width.max(1), info.height.max(1))?;
        let wide_out: Vec<u16> = output.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let mut writer_attrs: Option<IMFAttributes> = None;
        unsafe { MFCreateAttributes(&mut writer_attrs, 1) }.map_err(|e| format!("MFCreateAttributes failed: {e}"))?;
        let writer_attrs = writer_attrs.ok_or_else(|| "MFCreateAttributes returned null".to_string())?;
        let _ = unsafe { writer_attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 0) };
        let writer = unsafe { MFCreateSinkWriterFromURL(PCWSTR(wide_out.as_ptr()), None, &writer_attrs) }
            .map_err(|e| format!("MFCreateSinkWriterFromURL failed: {e}"))?;
        let out_type = unsafe { MFCreateMediaType() }.map_err(|e| format!("MFCreateMediaType failed: {e}"))?;
        unsafe {
            out_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| format!("SetGUID major failed: {e}"))?;
            out_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264).map_err(|e| format!("SetGUID subtype failed: {e}"))?;
            out_type.SetUINT32(&MF_MT_AVG_BITRATE, 8_000_000).map_err(|e| format!("SetUINT32 bitrate failed: {e}"))?;
            out_type
                .SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
                .map_err(|e| format!("SetUINT32 interlace failed: {e}"))?;
            out_type
                .SetUINT64(&MF_MT_FRAME_SIZE, ((out_w as u64) << 32) | out_h as u64)
                .map_err(|e| format!("SetUINT64 frame size failed: {e}"))?;
            out_type
                .SetUINT64(&MF_MT_FRAME_RATE, (fps_int << 32) | 1)
                .map_err(|e| format!("SetUINT64 frame rate failed: {e}"))?;
            out_type
                .SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1)
                .map_err(|e| format!("SetUINT64 aspect failed: {e}"))?;
            out_type
                .SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)
                .map_err(|e| format!("SetUINT32 profile failed: {e}"))?;
        }
        let stream = unsafe { writer.AddStream(&out_type) }.map_err(|e| format!("AddStream failed: {e}"))?;
        let in_type = unsafe { MFCreateMediaType() }.map_err(|e| format!("MFCreateMediaType failed: {e}"))?;
        unsafe {
            in_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| format!("SetGUID major failed: {e}"))?;
            in_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_IYUV).map_err(|e| format!("SetGUID subtype failed: {e}"))?;
            in_type
                .SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
                .map_err(|e| format!("SetUINT32 interlace failed: {e}"))?;
            in_type
                .SetUINT64(&MF_MT_FRAME_SIZE, ((out_w as u64) << 32) | out_h as u64)
                .map_err(|e| format!("SetUINT64 frame size failed: {e}"))?;
            in_type
                .SetUINT64(&MF_MT_FRAME_RATE, (fps_int << 32) | 1)
                .map_err(|e| format!("SetUINT64 frame rate failed: {e}"))?;
            in_type
                .SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1)
                .map_err(|e| format!("SetUINT64 aspect failed: {e}"))?;
            in_type
                .SetUINT32(&MF_MT_DEFAULT_STRIDE, out_w)
                .map_err(|e| format!("SetUINT32 stride failed: {e}"))?;
        }
        unsafe { writer.SetInputMediaType(stream, &in_type, None) }.map_err(|e| format!("SetInputMediaType failed: {e}"))?;
        unsafe { writer.BeginWriting() }.map_err(|e| format!("BeginWriting failed: {e}"))?;
        let frame_duration = (10_000_000.0 / fps) as i64;
        let mut base_pts: Option<f64> = None;
        let mut count = 0u32;
        loop {
            let mut actual_stream = 0u32;
            let mut flags = 0u32;
            let mut timestamp = 0i64;
            let mut sample: Option<IMFSample> = None;
            unsafe {
                reader
                    .ReadSample(
                        MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32,
                        0,
                        Some(&mut actual_stream),
                        Some(&mut flags),
                        Some(&mut timestamp),
                        Some(&mut sample),
                    )
                    .map_err(|e| format!("ReadSample failed: {e}"))?;
            }
            if (flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
                break;
            }
            let Some(sample) = sample else { continue };
            let pts_ms = timestamp as f64 / 10000.0;
            let normalized = match base_pts {
                Some(base) => (pts_ms - base).max(0.0),
                None => {
                    base_pts = Some(pts_ms);
                    0.0
                }
            };
            let frame = extract_frame_downscaled(&sample, width, height, out_w, out_h, normalized)?;
            let w = out_w as usize;
            let h = out_h as usize;
            let y_size = w * h;
            let u_size = (w / 2) * (h / 2);
            let mut iyuv = vec![0u8; y_size + 2 * u_size];
            iyuv[..y_size].copy_from_slice(&frame.data[..y_size]);
            for i in 0..u_size {
                iyuv[y_size + i] = frame.data[y_size + i * 2];
                iyuv[y_size + u_size + i] = frame.data[y_size + i * 2 + 1];
            }
            let buffer = unsafe { MFCreate2DMediaBuffer(out_w, out_h, 0x56555949, false) }
                .map_err(|e| format!("MFCreate2DMediaBuffer failed: {e}"))?;
            let buffer2d: IMF2DBuffer = buffer.cast().map_err(|e| format!("cast IMF2DBuffer failed: {e}"))?;
            let mut scanline0: *mut u8 = std::ptr::null_mut();
            let mut pitch: i32 = 0;
            unsafe { buffer2d.Lock2D(&mut scanline0, &mut pitch) }.map_err(|e| format!("Lock2D failed: {e}"))?;
            let pitch = pitch.max(0) as usize;
            if !scanline0.is_null() && pitch >= w {
                for row in 0..h {
                    unsafe { std::ptr::copy_nonoverlapping(iyuv.as_ptr().add(row * w), scanline0.add(row * pitch), w) };
                }
                let u_dst = unsafe { scanline0.add(pitch * h) };
                let u_pitch = pitch / 2;
                for row in 0..(h / 2) {
                    unsafe { std::ptr::copy_nonoverlapping(iyuv.as_ptr().add(y_size + row * (w / 2)), u_dst.add(row * u_pitch), w / 2) };
                }
                let v_dst = unsafe { u_dst.add(u_pitch * (h / 2)) };
                for row in 0..(h / 2) {
                    unsafe { std::ptr::copy_nonoverlapping(iyuv.as_ptr().add(y_size + u_size + row * (w / 2)), v_dst.add(row * u_pitch), w / 2) };
                }
            }
            unsafe { buffer2d.Unlock2D() }.map_err(|e| format!("Unlock2D failed: {e}"))?;
            unsafe { buffer.SetCurrentLength(frame.data.len() as u32) }.map_err(|e| format!("SetCurrentLength failed: {e}"))?;
            let out_sample = unsafe { MFCreateSample() }.map_err(|e| format!("MFCreateSample failed: {e}"))?;
            unsafe { out_sample.AddBuffer(&buffer) }.map_err(|e| format!("AddBuffer failed: {e}"))?;
            let sample_time = (normalized * 10000.0).round() as i64;
            unsafe { out_sample.SetSampleTime(sample_time) }.map_err(|e| format!("SetSampleTime failed: {e}"))?;
            unsafe { out_sample.SetSampleDuration(frame_duration) }.map_err(|e| format!("SetSampleDuration failed: {e}"))?;
            unsafe { writer.WriteSample(stream, &out_sample) }.map_err(|e| format!("WriteSample failed: {e}"))?;
            count += 1;
        }
        unsafe { writer.Finalize() }.map_err(|e| format!("Finalize failed: {e}"))?;
        let _ = count;
        Ok(())
    })
}

pub fn nv12_to_rgba(frame: &VideoFrame, out_width: u32, out_height: u32) -> Vec<u8> {
    let w = frame.width.max(1) as usize;
    let h = frame.height.max(1) as usize;
    let y_size = w * h;
    let uv_size = w * (h / 2);
    if frame.data.len() < y_size + uv_size {
        return vec![0u8; (out_width * out_height * 4) as usize];
    }
    let ow = out_width.max(1) as usize;
    let oh = out_height.max(1) as usize;
    let mut out = vec![0u8; ow * oh * 4];
    for oy in 0..oh {
        let sy = (oy * h / oh).min(h - 1);
        for ox in 0..ow {
            let sx = (ox * w / ow).min(w - 1);
            let y = frame.data[sy * w + sx] as f32;
            let uv_idx = y_size + (sy / 2) * w + (sx & !1);
            let u = frame.data[uv_idx] as f32;
            let v = frame.data[uv_idx + 1] as f32;
            let yf = (y - 16.0) * 1.164383;
            let uf = u - 128.0;
            let vf = v - 128.0;
            let r = (yf + 1.792741 * vf).clamp(0.0, 255.0) as u8;
            let g = (yf - 0.213249 * uf - 0.532909 * vf).clamp(0.0, 255.0) as u8;
            let b = (yf + 2.112402 * uf).clamp(0.0, 255.0) as u8;
            let dst = (oy * ow + ox) * 4;
            out[dst] = r;
            out[dst + 1] = g;
            out[dst + 2] = b;
            out[dst + 3] = 255;
        }
    }
    out
}

use windows::core::{Interface, PCWSTR};
use windows::Win32::Media::MediaFoundation::{
    IMF2DBuffer, IMFAttributes, IMFSourceReader, IMFSample, MFCreate2DMediaBuffer, MFCreateAttributes, MFCreateMediaType, MFCreateSample,
    MFCreateSinkWriterFromURL, MFCreateSourceReaderFromURL, MFMediaType_Video, MFStartup, MFShutdown, MFVideoFormat_H264, MFVideoFormat_IYUV,
    MFVideoFormat_NV12, MFVideoInterlace_Progressive, MF_MT_AVG_BITRATE, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE,
    MF_MT_MAJOR_TYPE, MF_MT_MPEG2_PROFILE, MF_MT_PIXEL_ASPECT_RATIO, MF_MT_SUBTYPE, MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS,
    MF_SOURCE_READERF_ENDOFSTREAM, MF_SOURCE_READER_ALL_STREAMS, MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, MF_SOURCE_READER_FIRST_VIDEO_STREAM,
    MFSTARTUP_FULL, MF_VERSION, eAVEncH264VProfile_High,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use std::os::windows::ffi::OsStrExt;
