struct VideoParams {
    blend: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0) var<uniform> params: VideoParams;
@group(0) @binding(1) var tex_y_a: texture_2d<f32>;
@group(0) @binding(2) var tex_uv_a: texture_2d<f32>;
@group(0) @binding(3) var tex_y_b: texture_2d<f32>;
@group(0) @binding(4) var tex_uv_b: texture_2d<f32>;
@group(0) @binding(5) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) idx: u32) -> VsOut {
    var out: VsOut;
    let x = f32((idx << 1u) & 2u);
    let y = f32(idx & 2u);
    out.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    out.uv = vec2<f32>(x, y);
    return out;
}

fn yuv_to_rgb(y: f32, uv: vec2<f32>) -> vec3<f32> {
    let yf = (y - 0.0625) * 1.164383;
    let u = uv.x - 0.5;
    let v = uv.y - 0.5;
    let r = yf + 1.792741 * v;
    let g = yf - 0.213249 * u - 0.532909 * v;
    let b = yf + 2.112402 * u;
    return clamp(vec3<f32>(r, g, b), vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_video(in: VsOut) -> @location(0) vec4<f32> {
    let y_a = textureSample(tex_y_a, samp, in.uv).r;
    let uv_a = textureSample(tex_uv_a, samp, in.uv).rg;
    let y_b = textureSample(tex_y_b, samp, in.uv).r;
    let uv_b = textureSample(tex_uv_b, samp, in.uv).rg;
    let y = mix(y_a, y_b, params.blend);
    let uv = mix(uv_a, uv_b, params.blend);
    return vec4<f32>(yuv_to_rgb(y, uv), 1.0);
}
