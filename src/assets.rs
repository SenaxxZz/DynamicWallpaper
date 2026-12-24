use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

fn straight_rgba(pixmap: &Pixmap) -> Vec<u8> {
    let mut out = pixmap.data().to_vec();
    for px in out.chunks_exact_mut(4) {
        let a = px[3];
        if a > 0 && a < 255 {
            px[0] = ((px[0] as u32 * 255) / a as u32).min(255) as u8;
            px[1] = ((px[1] as u32 * 255) / a as u32).min(255) as u8;
            px[2] = ((px[2] as u32 * 255) / a as u32).min(255) as u8;
        }
    }
    out
}

fn draw_snowflake(pixmap: &mut Pixmap, cx: f32, cy: f32, radius: f32, rotation: f32, alpha: f32) {
    let color = Color::from_rgba(1.0, 1.0, 1.0, alpha.clamp(0.0, 1.0)).unwrap();
    let paint = Paint {
        shader: tiny_skia::Shader::SolidColor(color),
        anti_alias: true,
        ..Default::default()
    };
    let width = (radius * 0.055).clamp(1.0, 3.2);
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    let mut pb = PathBuilder::new();
    for arm in 0..6 {
        let a = rotation + arm as f32 * std::f32::consts::TAU / 6.0;
        let (dx, dy) = (a.cos(), a.sin());
        let ex = cx + dx * radius;
        let ey = cy + dy * radius;
        pb.move_to(cx, cy);
        pb.line_to(ex, ey);
        for (frac, len, spread) in [(0.42f32, 0.30f32, 0.62f32), (0.68, 0.22, 0.58), (0.86, 0.13, 0.52)] {
            let bx = cx + dx * radius * frac;
            let by = cy + dy * radius * frac;
            for sign in [-1.0f32, 1.0] {
                let ba = a + sign * spread;
                pb.move_to(bx, by);
                pb.line_to(bx + ba.cos() * radius * len, by + ba.sin() * radius * len);
            }
        }
        let tip = 0.10 * radius;
        let pa = a + 0.55;
        let pb_ = a - 0.55;
        pb.move_to(ex, ey);
        pb.line_to(ex + pa.cos() * tip, ey + pa.sin() * tip);
        pb.move_to(ex, ey);
        pb.line_to(ex + pb_.cos() * tip, ey + pb_.sin() * tip);
    }
    if let Some(path) = pb.finish() {
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
    let mut center = PathBuilder::new();
    let r = radius * 0.11;
    for i in 0..6 {
        let a = rotation + i as f32 * std::f32::consts::TAU / 6.0;
        let x = cx + a.cos() * r;
        let y = cy + a.sin() * r;
        if i == 0 {
            center.move_to(x, y);
        } else {
            center.line_to(x, y);
        }
    }
    center.close();
    if let Some(path) = center.finish() {
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

pub fn snowflake_pattern(width: u32, height: u32) -> Vec<u8> {
    let mut pixmap = Pixmap::new(width, height).expect("pattern pixmap");
    let mut seed: u64 = 0x5EED_1234_ABCD_9876;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 33) as u32) as f32 / (u32::MAX as f32)
    };
    let w = width as f32;
    let h = height as f32;
    for i in 0..34 {
        let x = next() * w;
        let y = next() * h;
        let big = i < 7;
        let radius = if big { 46.0 + next() * 34.0 } else { 12.0 + next() * 26.0 };
        let rot = next() * std::f32::consts::TAU;
        let alpha = if big { 0.16 + next() * 0.10 } else { 0.07 + next() * 0.13 };
        for ox in [-w, 0.0, w] {
            for oy in [-h, 0.0, h] {
                let cx = x + ox;
                let cy = y + oy;
                if cx + radius > -4.0 && cx - radius < w + 4.0 && cy + radius > -4.0 && cy - radius < h + 4.0 {
                    draw_snowflake(&mut pixmap, cx, cy, radius, rot, alpha);
                }
            }
        }
    }
    straight_rgba(&pixmap)
}

pub fn steam_icon(size: u32) -> Vec<u8> {
    let mut pixmap = Pixmap::new(size, size).expect("steam icon pixmap");
    let s = size as f32;
    let paint = Paint {
        shader: tiny_skia::Shader::SolidColor(Color::from_rgba(1.0, 1.0, 1.0, 1.0).unwrap()),
        anti_alias: true,
        ..Default::default()
    };
    let stroke = Stroke {
        width: s * 0.075,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    let mut ring = PathBuilder::new();
    ring.push_circle(s * 0.5, s * 0.5, s * 0.40);
    if let Some(path) = ring.finish() {
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
    let mut arm = PathBuilder::new();
    arm.move_to(s * 0.30, s * 0.64);
    arm.line_to(s * 0.64, s * 0.37);
    if let Some(path) = arm.finish() {
        let thick = Stroke {
            width: s * 0.105,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        pixmap.stroke_path(&path, &paint, &thick, Transform::identity(), None);
    }
    let mut small = PathBuilder::new();
    small.push_circle(s * 0.30, s * 0.64, s * 0.115);
    if let Some(path) = small.finish() {
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
    let mut big = PathBuilder::new();
    big.push_circle(s * 0.64, s * 0.37, s * 0.145);
    if let Some(path) = big.finish() {
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
    // Cut a small hole in the big circle to suggest the Steam pivot.
    let mut hole = PathBuilder::new();
    hole.push_circle(s * 0.64, s * 0.37, s * 0.055);
    if let Some(path) = hole.finish() {
        let clear = Paint {
            shader: tiny_skia::Shader::SolidColor(Color::TRANSPARENT),
            blend_mode: tiny_skia::BlendMode::Clear,
            anti_alias: true,
            ..Default::default()
        };
        pixmap.fill_path(&path, &clear, FillRule::Winding, Transform::identity(), None);
    }
    straight_rgba(&pixmap)
}

pub fn app_icon(size: u32) -> Vec<u8> {
    let mut pixmap = Pixmap::new(size, size).expect("app icon pixmap");
    let s = size as f32;
    let mut bg = PathBuilder::new();
    let r = s * 0.22;
    let (x0, y0, x1, y1) = (s * 0.04, s * 0.04, s * 0.96, s * 0.96);
    bg.move_to(x0 + r, y0);
    bg.line_to(x1 - r, y0);
    bg.quad_to(x1, y0, x1, y0 + r);
    bg.line_to(x1, y1 - r);
    bg.quad_to(x1, y1, x1 - r, y1);
    bg.line_to(x0 + r, y1);
    bg.quad_to(x0, y1, x0, y1 - r);
    bg.line_to(x0, y0 + r);
    bg.quad_to(x0, y0, x0 + r, y0);
    bg.close();
    if let Some(path) = bg.finish() {
        let paint = Paint {
            shader: tiny_skia::Shader::SolidColor(Color::from_rgba8(78, 132, 160, 255)),
            anti_alias: true,
            ..Default::default()
        };
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
    let white = Paint {
        shader: tiny_skia::Shader::SolidColor(Color::from_rgba(1.0, 1.0, 1.0, 1.0).unwrap()),
        anti_alias: true,
        ..Default::default()
    };
    let stroke = Stroke {
        width: s * 0.065,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    let mut monitor = PathBuilder::new();
    let (mx0, my0, mx1, my1) = (s * 0.20, s * 0.24, s * 0.80, s * 0.66);
    let mr = s * 0.07;
    monitor.move_to(mx0 + mr, my0);
    monitor.line_to(mx1 - mr, my0);
    monitor.quad_to(mx1, my0, mx1, my0 + mr);
    monitor.line_to(mx1, my1 - mr);
    monitor.quad_to(mx1, my1, mx1 - mr, my1);
    monitor.line_to(mx0 + mr, my1);
    monitor.quad_to(mx0, my1, mx0, my1 - mr);
    monitor.line_to(mx0, my0 + mr);
    monitor.quad_to(mx0, my0, mx0 + mr, my0);
    monitor.close();
    if let Some(path) = monitor.finish() {
        pixmap.stroke_path(&path, &white, &stroke, Transform::identity(), None);
    }
    let mut stand = PathBuilder::new();
    stand.move_to(s * 0.5, s * 0.66);
    stand.line_to(s * 0.5, s * 0.80);
    stand.move_to(s * 0.34, s * 0.80);
    stand.line_to(s * 0.66, s * 0.80);
    if let Some(path) = stand.finish() {
        pixmap.stroke_path(&path, &white, &stroke, Transform::identity(), None);
    }
    let mut play = PathBuilder::new();
    play.move_to(s * 0.43, s * 0.36);
    play.line_to(s * 0.62, s * 0.45);
    play.line_to(s * 0.43, s * 0.54);
    play.close();
    if let Some(path) = play.finish() {
        pixmap.fill_path(&path, &white, FillRule::Winding, Transform::identity(), None);
    }
    straight_rgba(&pixmap)
}
