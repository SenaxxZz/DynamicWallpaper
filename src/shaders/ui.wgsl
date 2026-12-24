struct Globals {
    screen: vec4<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct Instance {
    @location(0) rect: vec4<f32>,
    @location(1) uv: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) color2: vec4<f32>,
    @location(4) params: vec4<f32>,
    @location(5) extra: vec4<f32>,
    @location(6) clip: vec4<f32>,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) color2: vec4<f32>,
    @location(4) params: vec4<f32>,
    @location(5) extra: vec4<f32>,
    @location(6) clip: vec4<f32>,
    @location(7) rect: vec4<f32>,
    @location(8) screen_pos: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, inst: Instance) -> VsOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0)
    );
    let c = corners[vi];
    let pos_px = inst.rect.xy + c * inst.rect.zw;
    let ndc = vec2<f32>(
        pos_px.x / globals.screen.x * 2.0 - 1.0,
        1.0 - pos_px.y / globals.screen.y * 2.0
    );
    var out: VsOut;
    out.pos = vec4<f32>(ndc, 0.0, 1.0);
    out.local = c * inst.rect.zw;
    out.uv = mix(inst.uv.xy, inst.uv.zw, c);
    out.color = inst.color;
    out.color2 = inst.color2;
    out.params = inst.params;
    out.extra = inst.extra;
    out.clip = inst.clip;
    out.rect = inst.rect;
    out.screen_pos = pos_px;
    return out;
}

fn sd_round_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - (half - vec2<f32>(r));
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    if (in.clip.z <= 0.0 || in.clip.w <= 0.0) {
        discard;
    }
    if (in.screen_pos.x < in.clip.x || in.screen_pos.y < in.clip.y ||
        in.screen_pos.x > in.clip.x + in.clip.z || in.screen_pos.y > in.clip.y + in.clip.w) {
        discard;
    }
    let kind = i32(round(in.params.z));
    let tex_sample = textureSample(tex, samp, in.uv);
    if (kind == 3) {
        return vec4<f32>(in.color.rgb, tex_sample.r * in.color.a);
    }
    let half = in.rect.zw * 0.5;
    let p = in.local - half;
    let r = min(in.params.x, min(half.x, half.y));
    let d = sd_round_box(p, half, r);
    if (kind == 2) {
        let mask = clamp(0.5 - d, 0.0, 1.0);
        return vec4<f32>(tex_sample.rgb * in.color.rgb, tex_sample.a * in.color.a * mask);
    }
    if (kind == 4) {
        let blur = max(in.extra.x, 0.5);
        let spread = in.extra.z;
        let half2 = half + vec2<f32>(spread);
        let d2 = sd_round_box(p - vec2<f32>(0.0, in.extra.y), half2, r + spread);
        let alpha = smoothstep(blur, 0.0, d2) * in.color.a;
        return vec4<f32>(in.color.rgb, alpha);
    }
    if (kind == 1) {
        let b = max(in.params.y, 0.5);
        let band = clamp(d + b + 0.5, 0.0, 1.0) * clamp(0.5 - d, 0.0, 1.0);
        return vec4<f32>(in.color.rgb, band * in.color.a);
    }
    let aa = clamp(0.5 - d, 0.0, 1.0);
    var rgb = in.color.rgb;
    if (in.extra.z > 0.5) {
        let t = clamp(in.local.y / max(in.rect.w, 1.0), 0.0, 1.0);
        rgb = mix(in.color.rgb, in.color2.rgb, t);
    }
    return vec4<f32>(rgb, aa * in.color.a);
}
