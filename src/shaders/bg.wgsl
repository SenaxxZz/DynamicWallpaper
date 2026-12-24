struct Globals {
    screen: vec4<f32>, // width, height, time, header_height_px
    extra: vec4<f32>,  // title_height_px, pattern_opacity, snow_amount, unused
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var pattern_tex: texture_2d<f32>;
@group(0) @binding(2) var pattern_samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0)
    );
    let p = positions[vi];
    var out: VsOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let res = globals.screen.xy;
    let time = globals.screen.z;
    let header_h = max(globals.screen.w, 1.0);
    let title_h = globals.extra.x;
    let aspect = res.x / max(res.y, 1.0);

    let deep = vec3<f32>(0.055, 0.098, 0.129);
    let deep2 = vec3<f32>(0.063, 0.112, 0.145);
    var color = mix(deep2, deep, smoothstep(0.18, 0.72, uv.y));

    let hy = clamp((uv.y * res.y) / header_h, 0.0, 1.0);
    let top_left = vec3<f32>(0.305, 0.400, 0.447);
    let top_right = vec3<f32>(0.165, 0.255, 0.298);
    let header_top = mix(top_left, top_right, smoothstep(0.0, 1.0, uv.x));
    let fade = pow(1.0 - hy, 1.55);
    color = mix(color, header_top, fade * 0.96);

    let title_mix = 1.0 - smoothstep(title_h - 1.0, title_h + 1.0, uv.y * res.y);
    color = mix(color, mix(vec3<f32>(0.235, 0.325, 0.365), vec3<f32>(0.145, 0.225, 0.265), uv.x), title_mix * 0.72);

    let pattern_uv = vec2<f32>(uv.x * aspect * 0.82 + time * 0.0018, uv.y * 1.18 + 0.03);
    let pat = textureSample(pattern_tex, pattern_samp, fract(pattern_uv));
    let twinkle = 0.72 + 0.28 * sin(time * 0.65 + uv.x * 17.0 + uv.y * 11.0);
    let pat_alpha = pat.a * fade * globals.extra.y * twinkle;
    color = mix(color, vec3<f32>(0.88, 0.95, 0.98), clamp(pat_alpha, 0.0, 0.75));

    let glow = exp(-length((uv - vec2<f32>(0.18, 0.04)) * vec2<f32>(1.0, 1.6)) * 3.2);
    color += vec3<f32>(0.05, 0.09, 0.11) * glow * 0.55;

    let vig = smoothstep(1.25, 0.35, length((uv - vec2<f32>(0.5, 0.48)) * vec2<f32>(1.0, 1.15)));
    color *= 0.86 + 0.14 * vig;

    return vec4<f32>(color, 1.0);
}
