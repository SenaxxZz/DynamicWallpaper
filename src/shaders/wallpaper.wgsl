struct Uniforms {
    res: vec4<f32>,    // width, height, aspect, time
    motion: vec4<f32>, // speed, zoom, parallax_x, parallax_y
    grade: vec4<f32>,  // brightness, saturation, hue, quality
    tint: vec4<f32>,   // r, g, b, strength
    info: vec4<f32>,   // scene, seed, motion_amount, unused
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) vi: u32) -> VsOut {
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

fn hash11(p: f32) -> f32 {
    var p3 = fract(vec3<f32>(p) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    var p3 = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

fn rot(a: f32) -> mat2x2<f32> {
    let c = cos(a);
    let s = sin(a);
    return mat2x2<f32>(c, -s, s, c);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

fn fbm3(p0: vec2<f32>) -> f32 {
    var p = p0;
    var a = 0.5;
    var s = 0.0;
    for (var i = 0; i < 3; i++) {
        s += a * noise(p);
        p = rot(0.55) * p * 2.03 + vec2<f32>(17.3, 9.1);
        a *= 0.5;
    }
    return s / 0.875;
}

fn fbm4(p0: vec2<f32>) -> f32 {
    var p = p0;
    var a = 0.5;
    var s = 0.0;
    for (var i = 0; i < 4; i++) {
        s += a * noise(p);
        p = rot(0.55) * p * 2.03 + vec2<f32>(17.3, 9.1);
        a *= 0.5;
    }
    return s / 0.9375;
}

fn sd_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.00001), 0.0, 1.0);
    return length(pa - ba * h);
}

fn sd_box(p: vec2<f32>, b: vec2<f32>) -> f32 {
    let d = abs(p) - b;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
}

fn star_layer(p: vec2<f32>, scale: f32, t: f32) -> vec3<f32> {
    let g = p * scale;
    let cell = floor(g);
    let f = fract(g) - 0.5;
    let rnd = hash22(cell);
    let pos = (rnd - 0.5) * 0.72;
    let d = length(f - pos);
    let bright = hash21(cell + 17.3);
    let twinkle = 0.65 + 0.35 * sin(t * (1.0 + bright * 3.0) + bright * 30.0);
    let star = smoothstep(0.055, 0.0, d) * step(0.86, bright) * twinkle;
    let col = mix(vec3<f32>(0.7, 0.85, 1.0), vec3<f32>(1.0, 0.9, 0.75), hash21(cell + 5.1));
    return col * star * (0.5 + bright);
}

fn stars(p: vec2<f32>, t: f32) -> vec3<f32> {
    return star_layer(p, 38.0, t) + star_layer(p + vec2<f32>(3.1, 1.7), 67.0, t) * 0.7 + star_layer(p + vec2<f32>(8.3, 4.2), 120.0, t) * 0.45;
}

fn apply_grade(c0: vec3<f32>) -> vec3<f32> {
    var c = c0 * u.grade.x;
    let l = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    c = mix(vec3<f32>(l), c, u.grade.y);
    let angle = radians(u.grade.z);
    let k = vec3<f32>(0.57735027, 0.57735027, 0.57735027);
    let ca = cos(angle);
    let sa = sin(angle);
    c = c * ca + cross(k, c) * sa + k * dot(k, c) * (1.0 - ca);
    c = mix(c, c * u.tint.rgb, u.tint.a);
    return max(c, vec3<f32>(0.0));
}

// ---------------------------------------------------------------- 0: Aurora

fn scene_aurora(p: vec2<f32>, t: f32) -> vec3<f32> {
    let horizon = 0.14;
    var col = mix(vec3<f32>(0.012, 0.025, 0.075), vec3<f32>(0.03, 0.10, 0.16), smoothstep(-0.5, horizon, p.y));
    col += stars(p + vec2<f32>(0.0, 0.05), t) * smoothstep(horizon + 0.05, -0.1, p.y) * 0.9;

    let n1 = fbm3(vec2<f32>(p.x * 2.2 + t * 0.08, p.y * 1.4 - t * 0.05));
    let y1 = -0.02 + 0.16 * sin(p.x * 2.4 + t * 0.35) + 0.06 * sin(p.x * 5.3 - t * 0.55) + 0.05 * (n1 - 0.5);
    let d1 = abs(p.y - y1);
    let curtain1 = exp(-d1 * d1 * 20.0);
    let rays1 = 0.5 + 0.5 * sin(p.x * 17.0 + sin(p.y * 9.0 + t * 1.1) * 2.2 + n1 * 5.0 + t * 1.2);
    let a1 = curtain1 * pow(max(rays1, 0.0), 2.4) * (0.55 + 0.45 * n1);
    let green = vec3<f32>(0.10, 1.0, 0.55);
    let teal = vec3<f32>(0.15, 0.75, 0.95);
    let violet = vec3<f32>(0.55, 0.25, 1.0);
    col += mix(green, teal, smoothstep(-0.1, 0.25, p.y)) * a1 * 1.25;

    let n2 = fbm3(vec2<f32>(p.x * 1.8 - t * 0.06 + 4.0, p.y * 1.2 + t * 0.04));
    let y2 = 0.06 + 0.12 * sin(p.x * 1.9 - t * 0.25 + 1.3) + 0.05 * sin(p.x * 4.1 + t * 0.4) + 0.05 * (n2 - 0.5);
    let d2 = abs(p.y - y2);
    let curtain2 = exp(-d2 * d2 * 24.0);
    let rays2 = 0.5 + 0.5 * sin(p.x * 14.0 + sin(p.y * 7.0 - t * 0.9) * 2.0 - n2 * 5.0 - t * 1.0 + 2.0);
    let a2 = curtain2 * pow(max(rays2, 0.0), 2.5) * (0.5 + 0.5 * n2);
    col += mix(violet, vec3<f32>(0.95, 0.3, 0.75), smoothstep(-0.1, 0.3, p.y)) * a2 * 0.85;

    col += vec3<f32>(0.05, 0.22, 0.25) * exp(-abs(p.y - horizon) * 14.0) * 0.6;

    let ridge = horizon - 0.02 + 0.10 * fbm3(vec2<f32>(p.x * 2.6 + 2.0, 0.0)) + 0.04 * sin(p.x * 6.0 + 1.0);
    let ridge2 = horizon - 0.08 + 0.08 * fbm3(vec2<f32>(p.x * 4.0 + 7.0, 0.0)) + 0.03 * sin(p.x * 9.0);
    if (p.y > ridge) {
        let snow = smoothstep(ridge + 0.015, ridge, p.y) * 0.25;
        col = mix(vec3<f32>(0.015, 0.025, 0.055), vec3<f32>(0.05, 0.09, 0.14), smoothstep(ridge, 0.5, p.y));
        col += vec3<f32>(0.25, 0.45, 0.55) * snow;
    }
    if (p.y > ridge2) {
        col = mix(vec3<f32>(0.008, 0.014, 0.03), vec3<f32>(0.02, 0.04, 0.07), smoothstep(ridge2, 0.5, p.y));
    }
    let lake_y = 0.34;
    if (p.y > lake_y) {
        let w = p.y - lake_y;
        let ripple = sin(p.x * 40.0 + w * 120.0 + t * 1.5) * 0.5 + 0.5;
        let refl = mix(vec3<f32>(0.02, 0.08, 0.12), vec3<f32>(0.05, 0.22, 0.25), ripple * 0.6 + 0.2);
        col = mix(col, refl, smoothstep(lake_y, lake_y + 0.03, p.y) * 0.85);
        col += vec3<f32>(0.1, 0.4, 0.35) * exp(-abs(p.x) * 3.0) * ripple * 0.15 * smoothstep(lake_y, 0.5, p.y);
    }
    return col;
}

// ---------------------------------------------------------------- 1: Neon City

fn building_layer(p: vec2<f32>, t: f32, scale: f32, base_y: f32, height: f32, seed: f32, col_dark: vec3<f32>, win_col: vec3<f32>, win_density: f32) -> vec4<f32> {
    let x = p.x * scale + seed;
    let cell = floor(x);
    let fx = fract(x);
    let rnd = hash21(vec2<f32>(cell, seed));
    let h = height * (0.35 + 0.65 * rnd);
    let top = base_y - h;
    let bx = abs(fx - 0.5);
    if (p.y > top && p.y < base_y && bx < 0.43) {
        var c = col_dark * (0.72 + 0.28 * fx);
        c += vec3<f32>(0.15, 0.2, 0.3) * smoothstep(top + 0.006, top, p.y) * 0.5;
        let wx = fx * 7.0;
        let wy = (p.y - top) * 54.0;
        let wcell = vec2<f32>(floor(wx), floor(wy));
        let wf = vec2<f32>(fract(wx), fract(wy));
        let lit = step(1.0 - win_density, hash21(wcell + cell * 13.7 + seed));
        let win = step(0.26, wf.x) * step(wf.x, 0.74) * step(0.28, wf.y) * step(wf.y, 0.72);
        let flicker = 0.8 + 0.2 * sin(t * 2.0 + hash21(wcell + 3.0) * 20.0);
        c += win_col * lit * win * flicker * 1.35;
        let edge = smoothstep(0.035, 0.0, min(fx, 1.0 - fx));
        c += win_col * edge * 0.45 * step(0.55, rnd);
        let sign_y = top + 0.035 + 0.012 * sin(t * 1.7 + cell);
        let sign = smoothstep(0.010, 0.0, abs(p.y - sign_y)) * step(0.18, fx) * step(fx, 0.82);
        c += win_col * sign * 1.6 * step(0.68, rnd);
        return vec4<f32>(c, 1.0);
    }
    return vec4<f32>(0.0, 0.0, 0.0, 0.0);
}

fn scene_neon(p: vec2<f32>, t: f32) -> vec3<f32> {
    let horizon = 0.12;
    var col = mix(vec3<f32>(0.025, 0.015, 0.09), vec3<f32>(0.22, 0.04, 0.28), smoothstep(-0.5, 0.0, p.y));
    col = mix(col, vec3<f32>(0.95, 0.22, 0.35), smoothstep(-0.05, horizon, p.y) * 0.9);
    col += stars(p + vec2<f32>(0.0, 0.1), t) * smoothstep(horizon, -0.2, p.y) * 0.6;
    let sun = exp(-length((p - vec2<f32>(0.0, horizon)) * vec2<f32>(1.0, 1.8)) * 4.5);
    col += vec3<f32>(1.0, 0.35, 0.25) * sun * 0.55;

    let far = building_layer(p, t, 9.0, horizon, 0.30, 1.0, vec3<f32>(0.10, 0.06, 0.20), vec3<f32>(0.35, 0.55, 1.0), 0.18);
    col = mix(col, far.rgb, far.a * 0.85);
    let mid = building_layer(p, t, 6.0, horizon + 0.03, 0.40, 4.0, vec3<f32>(0.055, 0.035, 0.12), vec3<f32>(1.0, 0.25, 0.65), 0.28);
    col = mix(col, mid.rgb, mid.a);
    let near = building_layer(p, t, 4.0, horizon + 0.08, 0.48, 9.0, vec3<f32>(0.02, 0.015, 0.05), vec3<f32>(0.2, 0.9, 1.0), 0.36);
    col = mix(col, near.rgb, near.a);

    if (p.y > horizon + 0.08) {
        let w = p.y - (horizon + 0.08);
        let refl = 0.5 + 0.5 * sin(p.x * 60.0 + w * 90.0 + t * 2.0);
        let streak = hash21(vec2<f32>(floor(p.x * 24.0), 0.0));
        let neon = mix(vec3<f32>(0.1, 0.8, 1.0), vec3<f32>(1.0, 0.2, 0.6), step(0.5, streak));
        col = mix(vec3<f32>(0.015, 0.012, 0.035), neon * 0.35, refl * 0.35 * (1.0 - w * 1.2));
        col += neon * exp(-abs(p.x) * 4.0) * 0.15 * (1.0 - w);
    }
    let rain_x = p.x * 90.0 + p.y * 25.0 + t * 6.0;
    let rain_y = p.y * 12.0 - t * 14.0;
    let rain = step(0.985, hash21(vec2<f32>(floor(rain_x), floor(rain_y)))) * smoothstep(0.0, 0.2, fract(rain_y));
    col += vec3<f32>(0.5, 0.7, 1.0) * rain * 0.25;
    return col;
}

// ---------------------------------------------------------------- 2: Liquid Ink

fn scene_liquid(p: vec2<f32>, t: f32) -> vec3<f32> {
    let q = vec2<f32>(fbm3(p * 1.6 + vec2<f32>(0.0, t * 0.10)), fbm3(p * 1.6 + vec2<f32>(5.2, 1.3 - t * 0.08)));
    let r = vec2<f32>(fbm3(p * 1.6 + 3.5 * q + vec2<f32>(1.7, 9.2 + t * 0.06)), fbm3(p * 1.6 + 3.5 * q + vec2<f32>(8.3, 2.8 - t * 0.05)));
    let f = fbm4(p * 1.8 + 3.0 * r);
    let v = f + 0.25 * r.x;
    let deep = vec3<f32>(0.015, 0.03, 0.10);
    let blue = vec3<f32>(0.05, 0.35, 0.85);
    let magenta = vec3<f32>(0.85, 0.12, 0.55);
    let gold = vec3<f32>(1.0, 0.65, 0.20);
    let teal = vec3<f32>(0.05, 0.85, 0.75);
    var col = mix(deep, blue, smoothstep(0.25, 0.65, v));
    col = mix(col, magenta, smoothstep(0.45, 0.8, f + 0.2 * q.x) * 0.85);
    col = mix(col, teal, smoothstep(0.55, 0.9, r.y) * 0.45);
    col += gold * pow(smoothstep(0.55, 0.95, f), 3.0) * 0.8;
    let vein = smoothstep(0.035, 0.0, abs(f - 0.5));
    col *= 1.0 - vein * 0.55;
    col += vec3<f32>(0.8, 0.9, 1.0) * pow(smoothstep(0.6, 1.0, f + 0.15 * r.x), 6.0) * 0.35;
    col *= 1.0 - 0.35 * smoothstep(0.35, 0.95, length(p * vec2<f32>(0.8, 1.0)));
    return col;
}

// ---------------------------------------------------------------- 3: Synthwave

fn scene_synth(p: vec2<f32>, t: f32) -> vec3<f32> {
    let horizon = 0.10;
    var col = mix(vec3<f32>(0.02, 0.01, 0.08), vec3<f32>(0.35, 0.05, 0.45), smoothstep(-0.5, 0.0, p.y));
    col = mix(col, vec3<f32>(1.0, 0.25, 0.45), smoothstep(-0.05, horizon, p.y) * 0.9);
    col += stars(p + vec2<f32>(0.0, 0.1), t) * smoothstep(horizon, -0.25, p.y) * 0.8;

    let sun_c = vec2<f32>(0.0, horizon - 0.02);
    let sd = length(p - sun_c);
    let sun_r = 0.19;
    var sun = smoothstep(sun_r, sun_r - 0.008, sd);
    let stripe = step(0.42, fract((p.y - sun_c.y) * 26.0 + 0.2));
    let cut = smoothstep(sun_c.y + 0.02, sun_c.y - 0.02, p.y);
    sun *= mix(1.0, stripe, cut * 0.85);
    let sun_col = mix(vec3<f32>(1.0, 0.85, 0.25), vec3<f32>(1.0, 0.15, 0.55), smoothstep(sun_c.y - 0.18, sun_c.y + 0.12, p.y));
    col = mix(col, sun_col, sun);
    col += vec3<f32>(1.0, 0.25, 0.45) * exp(-sd * 5.0) * 0.45;

    let m1 = horizon - 0.02 + 0.10 * fbm3(vec2<f32>(p.x * 2.5 + 1.0, 0.0)) + 0.04 * sin(p.x * 5.0);
    let m2 = horizon - 0.08 + 0.08 * fbm3(vec2<f32>(p.x * 3.8 + 6.0, 0.0)) + 0.03 * sin(p.x * 8.0);
    if (p.y > m1 && p.y < horizon + 0.02) {
        col = mix(vec3<f32>(0.04, 0.02, 0.12), vec3<f32>(0.12, 0.04, 0.22), smoothstep(m1, horizon, p.y));
    }
    if (p.y > m2 && p.y < horizon + 0.02) {
        col = vec3<f32>(0.02, 0.01, 0.07);
    }
    if (p.y > horizon) {
        let w = p.y - horizon + 0.012;
        let z = 1.0 / w;
        let gx = p.x * z * 0.55;
        let gy = z * 0.55 + t * 1.8;
        let lx = abs(fract(gx) - 0.5);
        let ly = abs(fract(gy) - 0.5);
        let line = smoothstep(0.06, 0.0, lx) + smoothstep(0.06, 0.0, ly);
        let glow = smoothstep(0.18, 0.0, lx) * 0.25 + smoothstep(0.18, 0.0, ly) * 0.25;
        let grid_col = mix(vec3<f32>(0.1, 0.85, 1.0), vec3<f32>(1.0, 0.2, 0.75), smoothstep(0.0, 0.35, p.y - horizon));
        let fade = exp(-w * 3.2);
        col = mix(vec3<f32>(0.02, 0.01, 0.06), grid_col * (line * 1.2 + glow), clamp((line + glow) * fade, 0.0, 1.0));
        col += grid_col * exp(-w * 14.0) * 0.35;
    }
    return col;
}

// ---------------------------------------------------------------- 4: Nebula

fn scene_nebula(p: vec2<f32>, t: f32) -> vec3<f32> {
    let q = vec2<f32>(fbm3(p * 1.3 + vec2<f32>(t * 0.03, 0.0)), fbm3(p * 1.3 + vec2<f32>(3.1, 1.7 - t * 0.02)));
    let f = fbm4(p * 1.7 + 2.2 * q + vec2<f32>(0.0, t * 0.015));
    let g = fbm3(p * 2.4 - 1.8 * q + vec2<f32>(4.0, 2.0));
    let deep = vec3<f32>(0.01, 0.012, 0.045);
    let purple = vec3<f32>(0.35, 0.12, 0.65);
    let pink = vec3<f32>(0.95, 0.25, 0.55);
    let teal = vec3<f32>(0.08, 0.65, 0.75);
    let blue = vec3<f32>(0.12, 0.25, 0.85);
    var col = deep;
    col = mix(col, blue, smoothstep(0.25, 0.65, f) * 0.85);
    col = mix(col, purple, smoothstep(0.45, 0.8, f + 0.15 * q.x) * 0.8);
    col = mix(col, pink, smoothstep(0.55, 0.9, g + 0.2 * f) * 0.55);
    col = mix(col, teal, smoothstep(0.6, 0.95, g) * 0.35);
    let dust = smoothstep(0.42, 0.55, f) * smoothstep(0.62, 0.5, f);
    col *= 1.0 - dust * 0.45;
    let core = exp(-length(p - vec2<f32>(-0.15, 0.05)) * 4.5);
    col += vec3<f32>(0.9, 0.75, 1.0) * core * 0.35;
    col += stars(p, t) * 1.1;
    let sp = vec2<f32>(0.42, -0.22);
    let d = length(p - sp);
    col += vec3<f32>(0.8, 0.9, 1.0) * exp(-d * 28.0) * 1.2;
    col += vec3<f32>(0.5, 0.7, 1.0) * exp(-abs(p.x - sp.x) * 60.0) * exp(-abs(p.y - sp.y) * 8.0) * 0.5;
    col += vec3<f32>(0.5, 0.7, 1.0) * exp(-abs(p.y - sp.y) * 60.0) * exp(-abs(p.x - sp.x) * 8.0) * 0.5;
    col *= 1.0 - 0.3 * smoothstep(0.4, 1.0, length(p));
    return col;
}

// ---------------------------------------------------------------- 5: Ocean Sunset

fn scene_ocean(p: vec2<f32>, t: f32) -> vec3<f32> {
    let horizon = 0.08;
    let sun_c = vec2<f32>(0.0, horizon - 0.015);
    var col = mix(vec3<f32>(0.04, 0.07, 0.25), vec3<f32>(0.35, 0.18, 0.45), smoothstep(-0.5, -0.05, p.y));
    col = mix(col, vec3<f32>(1.0, 0.45, 0.22), smoothstep(-0.1, horizon, p.y) * 0.95);
    let sd = length(p - sun_c);
    let sun = smoothstep(0.115, 0.105, sd);
    col = mix(col, vec3<f32>(1.0, 0.85, 0.55), sun);
    col += vec3<f32>(1.0, 0.45, 0.2) * exp(-sd * 5.5) * 0.55;

    let cl = fbm4(vec2<f32>(p.x * 1.6 + t * 0.015, p.y * 5.0 + 0.5));
    let cloud_mask = smoothstep(0.48, 0.72, cl) * smoothstep(horizon + 0.02, horizon - 0.15, p.y);
    let cloud_col = mix(vec3<f32>(0.18, 0.12, 0.28), vec3<f32>(1.0, 0.55, 0.35), smoothstep(0.5, 0.8, cl) * exp(-abs(p.x) * 1.2));
    col = mix(col, cloud_col, cloud_mask * 0.85);

    if (p.y > horizon) {
        let w = p.y - horizon;
        let z = 1.0 / (w + 0.025);
        let wave = fbm3(vec2<f32>(p.x * z * 0.25 + t * 0.08, z * 1.2 + t * 0.3));
        let wave2 = sin(w * 150.0 + sin(p.x * 7.0 + t * 0.8) * 2.0 + t * 2.0) * 0.5 + 0.5;
        let ocean = mix(vec3<f32>(0.015, 0.06, 0.14), vec3<f32>(0.04, 0.22, 0.32), wave * 0.7 + wave2 * 0.3);
        let refl = exp(-abs(p.x) * 7.0) * (0.35 + 0.65 * pow(wave2, 2.0)) * exp(-w * 2.0);
        col = ocean + vec3<f32>(1.0, 0.55, 0.22) * refl * 1.1;
        col += vec3<f32>(1.0, 0.5, 0.25) * exp(-w * 60.0) * 0.5;
        let spark = step(0.985, hash21(vec2<f32>(floor(p.x * 180.0), floor(w * 90.0 - t * 3.0)))) * exp(-abs(p.x) * 5.0) * exp(-w * 3.0);
        col += vec3<f32>(1.0, 0.8, 0.5) * spark * 1.5;
    }
    let bird1 = sd_segment(p, vec2<f32>(-0.35 + sin(t * 0.2) * 0.05, -0.18), vec2<f32>(-0.30 + sin(t * 0.2) * 0.05, -0.20));
    let bird2 = sd_segment(p, vec2<f32>(-0.30 + sin(t * 0.2) * 0.05, -0.20), vec2<f32>(-0.25 + sin(t * 0.2) * 0.05, -0.18));
    let bird = smoothstep(0.006, 0.0, min(bird1, bird2));
    col = mix(col, vec3<f32>(0.05, 0.04, 0.08), bird * 0.8);
    return col;
}

// ---------------------------------------------------------------- 6: Sakura Dream

fn petal_layer(p: vec2<f32>, t: f32, scale: f32, seed: f32, size: f32) -> vec4<f32> {
    let g = p * scale + vec2<f32>(seed, seed * 0.7);
    let cell = floor(g);
    let f = fract(g) - 0.5;
    let rnd = hash22(cell + seed);
    let speed = 0.25 + 0.35 * rnd.x;
    let sway = sin(t * (0.6 + rnd.y) + rnd.x * 20.0) * 0.16;
    let pos = vec2<f32>((rnd.x - 0.5) * 0.7 + sway, fract(rnd.y - t * speed * 0.25) - 0.5);
    let d = f - pos;
    let ang = t * (0.5 + rnd.x) + rnd.y * 6.28;
    let rd = rot(ang) * d;
    let s = size * (0.55 + 0.45 * rnd.y);
    let petal = smoothstep(0.0, 0.02, s - length(rd * vec2<f32>(1.0, 1.8)));
    let col = mix(vec3<f32>(1.0, 0.62, 0.76), vec3<f32>(1.0, 0.92, 0.95), rnd.x);
    return vec4<f32>(col, petal);
}

fn scene_sakura(p: vec2<f32>, t: f32) -> vec3<f32> {
    let horizon = 0.10;
    var col = mix(vec3<f32>(0.06, 0.05, 0.20), vec3<f32>(0.42, 0.20, 0.48), smoothstep(-0.5, -0.05, p.y));
    col = mix(col, vec3<f32>(1.0, 0.58, 0.68), smoothstep(-0.1, horizon, p.y) * 0.9);
    col += stars(p + vec2<f32>(0.0, 0.1), t) * smoothstep(horizon, -0.2, p.y) * 0.5;

    let moon_c = vec2<f32>(0.36, -0.26);
    let md = length(p - moon_c);
    col += vec3<f32>(1.0, 0.65, 0.8) * exp(-md * 4.0) * 0.35;
    col = mix(col, vec3<f32>(1.0, 0.95, 0.92), smoothstep(0.12, 0.11, md));
    col = mix(col, vec3<f32>(1.0, 0.85, 0.82), smoothstep(0.15, 0.12, md) * 0.25);

    let m1 = horizon - 0.03 + 0.12 * fbm3(vec2<f32>(p.x * 2.2 + 1.0, 0.0)) + 0.04 * sin(p.x * 5.0);
    let m2 = horizon + 0.04 + 0.10 * fbm3(vec2<f32>(p.x * 3.4 + 6.0, 0.0)) + 0.03 * sin(p.x * 8.0);
    if (p.y > m1) {
        col = mix(vec3<f32>(0.18, 0.10, 0.28), vec3<f32>(0.32, 0.18, 0.38), smoothstep(m1, 0.35, p.y));
    }
    if (p.y > m2) {
        col = mix(vec3<f32>(0.10, 0.06, 0.18), vec3<f32>(0.20, 0.10, 0.26), smoothstep(m2, 0.5, p.y));
    }

    // Torii gate silhouette on the right hill
    let gate_c = vec2<f32>(0.34, 0.25);
    let pillar_l = sd_box(p - gate_c - vec2<f32>(-0.075, 0.0), vec2<f32>(0.018, 0.13));
    let pillar_r = sd_box(p - gate_c - vec2<f32>(0.075, 0.0), vec2<f32>(0.018, 0.13));
    let beam_top = sd_box(p - gate_c - vec2<f32>(0.0, -0.135), vec2<f32>(0.135, 0.020));
    let beam_mid = sd_box(p - gate_c - vec2<f32>(0.0, -0.075), vec2<f32>(0.105, 0.014));
    let gate = min(min(pillar_l, pillar_r), min(beam_top, beam_mid));
    if (gate < 0.0) {
        col = vec3<f32>(0.16, 0.035, 0.08);
        col += vec3<f32>(0.5, 0.15, 0.25) * smoothstep(-0.012, 0.0, gate) * 0.35;
    }

    // Lake reflection
    let lake_y = 0.32;
    if (p.y > lake_y) {
        let w = p.y - lake_y;
        let ripple = sin(p.x * 42.0 + w * 130.0 + t * 1.6) * 0.5 + 0.5;
        let refl = mix(vec3<f32>(0.10, 0.06, 0.20), vec3<f32>(0.55, 0.28, 0.45), ripple * 0.5 + 0.2);
        col = mix(col, refl, smoothstep(lake_y, lake_y + 0.025, p.y) * 0.88);
        col += vec3<f32>(1.0, 0.65, 0.75) * exp(-abs(p.x - 0.36) * 6.0) * ripple * 0.18 * smoothstep(lake_y, 0.5, p.y);
    }

    let p1 = petal_layer(p, t, 4.2, 1.0, 0.085);
    let p2 = petal_layer(p, t, 6.5, 4.0, 0.065);
    let p3 = petal_layer(p, t, 9.5, 9.0, 0.048);
    col = mix(col, p1.rgb, p1.a * 0.9);
    col = mix(col, p2.rgb, p2.a * 0.8);
    col = mix(col, p3.rgb, p3.a * 0.65);
    return col;
}

// ---------------------------------------------------------------- 7: Matrix Rain

fn scene_matrix(p: vec2<f32>, t: f32) -> vec3<f32> {
    var col = vec3<f32>(0.004, 0.015, 0.010);
    let cols = 36.0;
    let x = (p.x + 0.5) * cols;
    let col_id = floor(x);
    let fx = fract(x);
    let speed = 0.55 + hash11(col_id * 1.37) * 1.1;
    let offset = hash11(col_id * 7.13 + 2.0) * 20.0;
    let y = (p.y + 0.5) * 7.0 - t * speed - offset;
    let row = floor(y);
    let fy = fract(y);
    let trail = exp(-max(0.9 - fy, 0.0) * 5.0) * step(fy, 0.9);
    let head = smoothstep(0.08, 0.0, abs(fy - 0.9));
    let bright = trail * 0.8 + head * 1.2;
    let gx = fract(x);
    let cx = floor(gx * 3.0);
    let cy = floor(fy * 4.0);
    let on = step(0.52, hash21(vec2<f32>(col_id * 3.0 + cx, row * 4.0 + cy)));
    let pad = step(0.12, gx) * step(gx, 0.88) * step(0.08, fy) * step(fy, 0.92);
    let glyph = on * pad;
    let green = mix(vec3<f32>(0.10, 0.95, 0.40), vec3<f32>(0.25, 1.0, 0.70), hash11(col_id * 3.1));
    col += green * bright * glyph * 1.25;
    col += green * bright * 0.12 * pad;
    col += green * exp(-max(0.9 - fy, 0.0) * 3.0) * 0.04 * step(fy, 0.9);
    col *= 1.0 - 0.35 * smoothstep(0.4, 1.0, length(p));
    return col;
}

// ---------------------------------------------------------------- 8: Magma Lamp

fn scene_magma(p: vec2<f32>, t: f32) -> vec3<f32> {
    var centers = array<vec2<f32>, 5>(
        vec2<f32>(-0.45, -0.25), vec2<f32>(0.35, -0.30), vec2<f32>(-0.10, 0.25), vec2<f32>(0.50, 0.20), vec2<f32>(-0.55, 0.30)
    );
    var radii = array<f32, 5>(0.17, 0.14, 0.20, 0.13, 0.11);
    var field = 0.0;
    for (var i = 0; i < 5; i++) {
        let fi = f32(i);
        let c = centers[i] + vec2<f32>(sin(t * (0.23 + fi * 0.07) + fi * 1.7) * 0.16, cos(t * (0.19 + fi * 0.05) + fi * 2.3) * 0.14);
        let r = radii[i] * (0.85 + 0.15 * sin(t * 0.4 + fi * 1.3));
        let d = p - c;
        field += (r * r) / (dot(d, d) + 0.002);
    }
    let n = fbm3(p * 3.0 + vec2<f32>(t * 0.05, -t * 0.04));
    let f = field + (n - 0.5) * 0.55;
    let lava = smoothstep(0.9, 1.5, f);
    let hot = smoothstep(1.3, 2.4, f);
    let dark = vec3<f32>(0.035, 0.012, 0.015);
    let red = vec3<f32>(0.75, 0.10, 0.03);
    let orange = vec3<f32>(1.0, 0.42, 0.06);
    let yellow = vec3<f32>(1.0, 0.88, 0.45);
    var col = mix(dark, red, smoothstep(0.35, 0.9, f) * 0.7);
    col = mix(col, orange, lava * 0.9);
    col = mix(col, yellow, hot * 0.85);
    col += vec3<f32>(1.0, 0.25, 0.05) * smoothstep(0.2, 0.9, f) * (1.0 - lava) * 0.35;
    col += vec3<f32>(1.0, 0.9, 0.7) * pow(hot, 3.0) * 0.25;
    col *= 0.85 + 0.15 * n;
    col *= 1.0 - 0.35 * smoothstep(0.4, 1.0, length(p));
    return col;
}

// ---------------------------------------------------------------- 9: Snowfall

fn snow_layer(p: vec2<f32>, t: f32, scale: f32, seed: f32, size: f32) -> f32 {
    let g = p * scale + vec2<f32>(seed, seed * 0.3);
    let cell = floor(g);
    let f = fract(g) - 0.5;
    let rnd = hash22(cell + seed);
    let speed = 0.18 + 0.25 * rnd.x;
    let sway = sin(t * (0.5 + rnd.y) + rnd.x * 20.0) * 0.22;
    let pos = vec2<f32>((rnd.x - 0.5) * 0.7 + sway, fract(rnd.y + t * speed * 0.35) - 0.5);
    let d = length(f - pos);
    let s = size * (0.55 + 0.45 * rnd.y);
    return smoothstep(s, 0.0, d);
}

fn scene_snow(p: vec2<f32>, t: f32) -> vec3<f32> {
    let horizon = 0.12;
    var col = mix(vec3<f32>(0.015, 0.035, 0.09), vec3<f32>(0.08, 0.17, 0.28), smoothstep(-0.5, horizon, p.y));
    col += stars(p + vec2<f32>(0.0, 0.1), t) * smoothstep(horizon, -0.2, p.y) * 0.7;

    let moon_c = vec2<f32>(0.42, -0.28);
    let md = length(p - moon_c);
    col += vec3<f32>(0.55, 0.72, 0.95) * exp(-md * 4.5) * 0.35;
    col = mix(col, vec3<f32>(0.92, 0.96, 1.0), smoothstep(0.105, 0.095, md));
    col += vec3<f32>(0.7, 0.85, 1.0) * smoothstep(0.13, 0.10, md) * 0.15;

    let m1 = horizon - 0.02 + 0.16 * fbm3(vec2<f32>(p.x * 2.2 + 1.0, 0.0)) + 0.05 * sin(p.x * 5.0);
    let m2 = horizon + 0.06 + 0.12 * fbm3(vec2<f32>(p.x * 3.4 + 6.0, 0.0)) + 0.04 * sin(p.x * 8.0);
    if (p.y > m1) {
        let snow = smoothstep(m1 + 0.03, m1, p.y);
        col = mix(vec3<f32>(0.06, 0.12, 0.22), vec3<f32>(0.55, 0.68, 0.82), snow * 0.55 + 0.15);
        col *= 0.8 + 0.2 * smoothstep(m1, 0.5, p.y);
    }
    if (p.y > m2) {
        let snow = smoothstep(m2 + 0.025, m2, p.y);
        col = mix(vec3<f32>(0.04, 0.09, 0.16), vec3<f32>(0.72, 0.82, 0.92), snow * 0.65 + 0.1);
    }

    let cab = vec2<f32>(0.30, 0.31);
    let house = sd_box(p - cab, vec2<f32>(0.075, 0.055));
    let roof_top = cab.y - 0.135;
    let roof_base = cab.y - 0.05;
    let roof_inside = p.y > roof_top && p.y < roof_base && abs(p.x - cab.x) < (p.y - roof_top) / (roof_base - roof_top) * 0.105;
    if (house < 0.0 || roof_inside) {
        col = vec3<f32>(0.035, 0.045, 0.07);
        let win = sd_box(p - cab - vec2<f32>(-0.025, -0.005), vec2<f32>(0.018, 0.022));
        if (win < 0.0) {
            col = vec3<f32>(1.0, 0.72, 0.32);
        }
        col += vec3<f32>(1.0, 0.55, 0.2) * exp(-abs(win) * 60.0) * 0.35;
    }
    if (p.y > 0.38) {
        let g = smoothstep(0.38, 0.5, p.y);
        col = mix(col, vec3<f32>(0.55, 0.68, 0.82), g * 0.55);
    }

    let s1 = snow_layer(p, t, 5.0, 1.0, 0.055);
    let s2 = snow_layer(p, t, 8.0, 3.0, 0.045);
    let s3 = snow_layer(p, t, 12.0, 7.0, 0.035);
    col += vec3<f32>(0.85, 0.93, 1.0) * (s1 * 0.65 + s2 * 0.5 + s3 * 0.4);
    return col;
}

// ---------------------------------------------------------------- 10: Silk Waves

fn scene_silk(p: vec2<f32>, t: f32) -> vec3<f32> {
    var col = mix(vec3<f32>(0.015, 0.02, 0.06), vec3<f32>(0.04, 0.02, 0.10), smoothstep(-0.5, 0.5, p.y));
    var colors = array<vec3<f32>, 5>(
        vec3<f32>(0.1, 0.85, 1.0), vec3<f32>(0.55, 0.35, 1.0), vec3<f32>(1.0, 0.25, 0.65), vec3<f32>(1.0, 0.65, 0.25), vec3<f32>(0.2, 1.0, 0.75)
    );
    for (var i = 0; i < 5; i++) {
        let fi = f32(i);
        let phase = t * (0.35 + fi * 0.07) + fi * 1.7;
        let warp = 0.5 + 0.5 * sin(p.x * 3.0 + fi * 2.0 + t * 0.2);
        let y = sin(p.x * (2.6 + fi * 0.55) + phase) * (0.16 + 0.03 * fi) + (fi - 2.0) * 0.11 + (warp - 0.5) * 0.18;
        let d = abs(p.y - y);
        let ribbon = smoothstep(0.055, 0.0, d);
        let core = smoothstep(0.018, 0.0, d);
        let glow = exp(-d * 14.0) * 0.35;
        col += colors[i] * (ribbon * 0.55 + core * 0.8 + glow);
    }
    col += (hash21(p * 900.0) - 0.5) * 0.015;
    col *= 1.0 - 0.25 * smoothstep(0.4, 1.0, length(p));
    return col;
}

// ---------------------------------------------------------------- 11: Fireflies Forest

fn firefly_layer(p: vec2<f32>, t: f32, scale: f32, seed: f32) -> vec3<f32> {
    let g = p * scale + vec2<f32>(seed, seed * 0.6);
    let cell = floor(g);
    let f = fract(g) - 0.5;
    let rnd = hash22(cell + seed);
    let pos = (rnd - 0.5) * 0.7 + vec2<f32>(sin(t * (0.3 + rnd.x) + rnd.y * 20.0) * 0.12, cos(t * (0.25 + rnd.y) + rnd.x * 20.0) * 0.10);
    let d = length(f - pos);
    let pulse = 0.55 + 0.45 * sin(t * (1.2 + rnd.x * 2.0) + rnd.y * 30.0);
    let glow = exp(-d * 18.0) * 0.8 + smoothstep(0.035, 0.0, d) * 1.2;
    let col = mix(vec3<f32>(0.75, 1.0, 0.35), vec3<f32>(1.0, 0.85, 0.35), rnd.x);
    return col * glow * pulse * step(0.35, rnd.y);
}

fn scene_fireflies(p: vec2<f32>, t: f32) -> vec3<f32> {
    let horizon = 0.16;
    var col = mix(vec3<f32>(0.01, 0.025, 0.035), vec3<f32>(0.03, 0.09, 0.08), smoothstep(-0.5, horizon, p.y));
    let moon_c = vec2<f32>(-0.35, -0.28);
    let md = length(p - moon_c);
    col += vec3<f32>(0.35, 0.55, 0.5) * exp(-md * 3.5) * 0.35;
    col = mix(col, vec3<f32>(0.75, 0.9, 0.85), smoothstep(0.08, 0.07, md));
    let mist = fbm3(vec2<f32>(p.x * 1.5 + t * 0.03, p.y * 3.0 + t * 0.02));
    col += vec3<f32>(0.12, 0.25, 0.22) * smoothstep(0.45, 0.8, mist) * smoothstep(-0.1, 0.35, p.y) * 0.45;
    let ridge = horizon + 0.02 + 0.10 * fbm3(vec2<f32>(p.x * 2.0 + 3.0, 0.0)) + 0.04 * sin(p.x * 7.0);
    if (p.y > ridge) {
        col = mix(vec3<f32>(0.008, 0.02, 0.025), vec3<f32>(0.015, 0.04, 0.04), smoothstep(ridge, 0.5, p.y));
        let tx = p.x * 14.0 + 2.0;
        let tcell = floor(tx);
        let tf = fract(tx) - 0.5;
        let th = 0.10 + 0.12 * hash11(tcell * 3.7);
        let trunk = smoothstep(0.035, 0.0, abs(tf)) * step(ridge - th, p.y);
        col = mix(col, vec3<f32>(0.004, 0.012, 0.015), trunk * 0.9);
    }
    col += firefly_layer(p, t, 4.5, 1.0) * 0.9;
    col += firefly_layer(p, t, 7.0, 4.0) * 0.65;
    col += firefly_layer(p, t, 10.0, 9.0) * 0.45;
    col *= 1.0 - 0.35 * smoothstep(0.4, 1.0, length(p));
    return col;
}

fn scene_color(scene: i32, p: vec2<f32>, t: f32) -> vec3<f32> {
    switch (scene) {
        case 0: { return scene_aurora(p, t); }
        case 1: { return scene_neon(p, t); }
        case 2: { return scene_liquid(p, t); }
        case 3: { return scene_synth(p, t); }
        case 4: { return scene_nebula(p, t); }
        case 5: { return scene_ocean(p, t); }
        case 6: { return scene_sakura(p, t); }
        case 7: { return scene_matrix(p, t); }
        case 8: { return scene_magma(p, t); }
        case 9: { return scene_snow(p, t); }
        case 10: { return scene_silk(p, t); }
        case 11: { return scene_fireflies(p, t); }
        default: { return scene_aurora(p, t); }
    }
}

@fragment
fn fs_procedural(in: VsOut) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let aspect = u.res.z;
    let t = u.res.w * u.motion.x;
    var p = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);
    p = p / max(u.motion.y, 0.2) + vec2<f32>(u.motion.z, u.motion.w) * 0.025;
    let c = scene_color(i32(u.info.x), p, t);
    return vec4<f32>(apply_grade(c), 1.0);
}

@fragment
fn fs_textured(in: VsOut) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let t = u.res.w * u.motion.x;
    let motion_amount = u.info.z;
    let zoom = mix(1.0, max(u.motion.y, 1.0) + 0.06 * (0.5 + 0.5 * sin(t * 0.12)), motion_amount);
    var uv2 = (uv - 0.5) / zoom + 0.5;
    uv2 += vec2<f32>(sin(t * 0.07) * 0.015, cos(t * 0.05) * 0.01) * motion_amount;
    uv2 += vec2<f32>(u.motion.z, u.motion.w) * 0.012;
    let c = textureSample(tex, samp, clamp(uv2, vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
    let vig = 1.0 - 0.12 * smoothstep(0.45, 1.0, length(uv - 0.5));
    return vec4<f32>(apply_grade(c * vig), 1.0);
}
