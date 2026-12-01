//! The palette and the small drawing kit every screen shares: soft rounded
//! panels with shadows, button badges, stars and easing curves. Everything is
//! drawn in the 640×480 canvas; `main` scales it to the screen.

use raylib_sys::{self as ffi, Color, Rectangle, Vector2};

pub const W: f32 = 640.0;
pub const H: f32 = 480.0;

pub const fn rgb(hex: u32) -> Color {
    Color { r: (hex >> 16) as u8, g: (hex >> 8) as u8, b: hex as u8, a: 255 }
}

pub fn fade(c: Color, alpha: f32) -> Color {
    Color { a: (c.a as f32 * alpha.clamp(0.0, 1.0)) as u8, ..c }
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color { r: l(a.r, b.r), g: l(a.g, b.g), b: l(a.b, b.b), a: l(a.a, b.a) }
}

pub const CREAM: Color = rgb(0xFFF7EC);
pub const PEACH: Color = rgb(0xFFE4D1);
pub const PAPER: Color = rgb(0xFFFFFF);
pub const INK: Color = rgb(0x3B3355);
pub const INK_SOFT: Color = rgb(0x8A7FA6);
pub const LINE: Color = rgb(0xE9DCCF);
pub const CORAL: Color = rgb(0xFF7A6B);
pub const SUN: Color = rgb(0xFFC94A);
pub const MINT: Color = rgb(0x4FCB9B);
pub const SKY: Color = rgb(0x5EADF7);
pub const GRAPE: Color = rgb(0xA184F5);
pub const PINK: Color = rgb(0xFF92BF);
pub const WOOD: Color = rgb(0xFFD98A);
pub const WOOD_DARK: Color = rgb(0xE8B25A);

/// Friendly colours for shapes, in the order they are handed out.
pub const FRIENDS: [Color; 6] = [CORAL, SKY, MINT, GRAPE, SUN, PINK];

pub fn v(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rectangle {
    Rectangle { x, y, width: w, height: h }
}

fn roundness(r: &Rectangle, radius: f32) -> f32 {
    let m = r.width.min(r.height);
    if m <= 0.0 {
        0.0
    } else {
        (2.0 * radius / m).min(1.0)
    }
}

pub fn rounded(r: Rectangle, radius: f32, c: Color) {
    unsafe { ffi::DrawRectangleRounded(r, roundness(&r, radius), if radius < 9.0 { 4 } else { 8 }, c) };
}

pub fn rounded_outline(r: Rectangle, radius: f32, thick: f32, c: Color) {
    unsafe { ffi::DrawRectangleRoundedLinesEx(r, roundness(&r, radius), if radius < 9.0 { 4 } else { 8 }, thick, c) };
}

/// A card with a soft drop shadow under it.
pub fn panel(r: Rectangle, radius: f32, c: Color) {
    rounded(rect(r.x, r.y + 5.0, r.width, r.height), radius, fade(INK, 0.12));
    rounded(r, radius, c);
}

pub fn circle(x: f32, y: f32, r: f32, c: Color) {
    unsafe { ffi::DrawCircleSector(v(x, y), r, 0.0, 360.0, if r < 8.0 { 12 } else { 32 }, c) };
}

pub fn ring(x: f32, y: f32, r: f32, thick: f32, c: Color) {
    unsafe { ffi::DrawRing(v(x, y), r - thick, r, 0.0, 360.0, 36, c) };
}

pub fn line(x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, c: Color) {
    unsafe { ffi::DrawLineEx(v(x1, y1), v(x2, y2), thick, c) };
}

/// A line with round caps.
pub fn stroke(x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, c: Color) {
    line(x1, y1, x2, y2, thick, c);
    circle(x1, y1, thick / 2.0, c);
    circle(x2, y2, thick / 2.0, c);
}

pub fn dashed(x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, dash: f32, c: Color) {
    let len = (x2 - x1).hypot(y2 - y1);
    if len <= 0.0 {
        return;
    }
    let (dx, dy) = ((x2 - x1) / len, (y2 - y1) / len);
    let mut t = 0.0;
    while t < len {
        let e = (t + dash).min(len);
        line(x1 + dx * t, y1 + dy * t, x1 + dx * e, y1 + dy * e, thick, c);
        t += dash * 2.0;
    }
}

pub fn gradient(r: Rectangle, top: Color, bottom: Color) {
    unsafe { ffi::DrawRectangleGradientEx(r, top, bottom, bottom, top) };
}

/// A five-pointed star centred on (x, y).
pub fn star(x: f32, y: f32, r: f32, c: Color) {
    let inner = r * 0.48;
    let point = |i: usize| {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rr = if i.is_multiple_of(2) { r } else { inner };
        v(x + a.cos() * rr, y + a.sin() * rr)
    };
    let centre = v(x, y);
    for i in 0..10 {
        // raylib wants counter-clockwise triangles; y grows downwards.
        unsafe { ffi::DrawTriangle(centre, point(i + 1), point(i), c) };
    }
}

/// A check mark inside a box of side `s` at (x, y), its centre.
pub fn check(x: f32, y: f32, s: f32, thick: f32, c: Color) {
    stroke(x - s * 0.38, y + s * 0.02, x - s * 0.1, y + s * 0.3, thick, c);
    stroke(x - s * 0.1, y + s * 0.3, x + s * 0.4, y - s * 0.3, thick, c);
}

/// Two eyes and a smile, the face every friend wears. `look` shifts the
/// pupils, `mood` 1 smiles, 0 is flat, -1 frowns.
pub fn face(x: f32, y: f32, s: f32, look: (f32, f32), mood: f32, blink: bool) {
    let ex = s * 0.2;
    let ey = -s * 0.08;
    for side in [-1.0, 1.0] {
        let cx = x + side * ex;
        let cy = y + ey;
        if blink {
            stroke(cx - s * 0.06, cy, cx + s * 0.06, cy, s * 0.05, INK);
        } else {
            circle(cx, cy, s * 0.1, PAPER);
            circle(cx + look.0 * s * 0.035, cy + look.1 * s * 0.035, s * 0.06, INK);
        }
    }
    circle(x - s * 0.32, y + s * 0.1, s * 0.07, fade(PINK, 0.7));
    circle(x + s * 0.32, y + s * 0.1, s * 0.07, fade(PINK, 0.7));
    let my = y + s * 0.14;
    let w = s * 0.12;
    let bend = mood * s * 0.08;
    unsafe {
        ffi::DrawSplineSegmentBezierQuadratic(
            v(x - w, my),
            v(x, my + bend * 2.0),
            v(x + w, my),
            (s * 0.045).max(1.5),
            INK,
        )
    };
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Moves `cur` towards `target` with exponential smoothing.
pub fn approach(cur: f32, target: f32, speed: f32, dt: f32) -> f32 {
    cur + (target - cur) * (1.0 - (-speed * dt).exp())
}

/// Draws `draw` in a frame translated to (x, y), rotated by `deg` degrees
/// clockwise and scaled by (sx, sy). Keep both scales positive: raylib culls
/// mirrored triangles.
pub fn with_transform(x: f32, y: f32, deg: f32, sx: f32, sy: f32, draw: impl FnOnce()) {
    unsafe {
        ffi::rlPushMatrix();
        ffi::rlTranslatef(x, y, 0.0);
        ffi::rlRotatef(deg, 0.0, 0.0, 1.0);
        ffi::rlScalef(sx.max(0.001), sy.max(0.001), 1.0);
    }
    draw();
    unsafe { ffi::rlPopMatrix() };
}

/// A soft cream background with faint floating shapes drifting upwards.
pub fn backdrop(time: f32, top: Color, bottom: Color) {
    gradient(rect(0.0, 0.0, W, H), top, bottom);
    const SHAPES: [(f32, f32, f32, f32); 9] = [
        (40.0, 0.0, 14.0, 0.7),
        (120.0, 0.35, 9.0, 1.1),
        (210.0, 0.7, 12.0, 0.8),
        (300.0, 0.15, 8.0, 1.3),
        (380.0, 0.55, 15.0, 0.6),
        (460.0, 0.9, 10.0, 1.0),
        (540.0, 0.25, 13.0, 0.75),
        (600.0, 0.65, 9.0, 1.2),
        (250.0, 0.45, 7.0, 0.9),
    ];
    for (i, (x, phase, size, speed)) in SHAPES.iter().enumerate() {
        let span = H + 80.0;
        let y = H + 40.0 - ((time * 14.0 * speed + phase * span) % span);
        let x = x + (time * 0.6 + i as f32).sin() * 12.0;
        let c = fade(FRIENDS[i % FRIENDS.len()], 0.16);
        match i % 3 {
            0 => circle(x, y, *size, c),
            1 => with_transform(x, y, time * 20.0 * speed, 1.0, 1.0, || {
                rounded(rect(-size, -size, size * 2.0, size * 2.0), size * 0.4, c)
            }),
            _ => star(x, y, size * 1.2, c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_starts_and_ends_in_place() {
        for f in [ease_out_cubic, ease_in_out, ease_out_back] {
            assert!(f(0.0).abs() < 1e-5);
            assert!((f(1.0) - 1.0).abs() < 1e-5);
        }
        assert!(ease_out_back(0.7) > 1.0, "back easing overshoots");
    }

    #[test]
    fn mixing_colours_interpolates_channels() {
        let c = mix(rgb(0x000000), rgb(0xFF8040), 0.5);
        assert_eq!((c.r, c.g, c.b), (128, 64, 32));
        assert_eq!(fade(PAPER, 0.5).a, 127);
    }
}
