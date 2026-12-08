//! The palette and the small drawing kit every screen shares: soft rounded
//! panels with shadows, button badges, stars and easing curves. Everything is
//! drawn in the 640×480 canvas; `main` scales it to the screen.
//!
//! All 2D primitives batch into a single `RL_QUADS` stream bound to a shared
//! 256×256 procedural `ShapeAtlas` texture so handheld GPUs (Mali-G31 MP2 /
//! Panfrost) stay well inside the 60 FPS dynamic-vertex budget.

use raylib_sys::{self as ffi, Color, Rectangle, Vector2};
use std::cell::{Cell, RefCell};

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
/// Balance Detective's brass and gold.
pub const GOLD: Color = rgb(0xF2A93B);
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

// Off-canvas culling: a shape wholly outside the canvas, such as the far
// side of a title card peeking in at the edge, still costs the GPU its
// vertices. Outside `with_transform` shapes are drawn in canvas coordinates,
// so the ones that cannot show are skipped.
thread_local! {
    static CANVAS: Cell<(f32, f32)> = const { Cell::new((W, H)) };
    static TRANSFORMS: Cell<u32> = const { Cell::new(0) };
}

/// Sets the canvas size shapes are culled against: 640×480 unless a capture
/// draws a wider one.
pub fn set_canvas(w: f32, h: f32) {
    CANVAS.with(|c| c.set((w, h)));
}

/// Whether drawing is in plain canvas coordinates, where culling applies.
pub fn untransformed() -> bool {
    TRANSFORMS.with(Cell::get) == 0
}

/// Whether a shape within (x0, y0)–(x1, y1) cannot reach the canvas. The
/// 2-unit margin keeps antialiased edges just outside it.
pub fn off_canvas(x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
    const MARGIN: f32 = 2.0;
    if !untransformed() {
        return false;
    }
    let (w, h) = CANVAS.with(Cell::get);
    x1 < -MARGIN || y1 < -MARGIN || x0 > w + MARGIN || y0 > h + MARGIN
}

fn rect_off_canvas(r: &Rectangle, grow: f32) -> bool {
    off_canvas(r.x - grow, r.y - grow, r.x + r.width + grow, r.y + r.height + grow)
}

// ---------------------------------------------------------------------------
// Shared procedural 256×256 RGBA8 ShapeAtlas (4×4 grid of 64×64 tiles):
//   (0, 0) Crisp AA disc (r = 29, span = 30.5) + opaque white center texel
//   (1, 0) Crisp AA 5-pointed star (outer = 28, inner = 0.48 * 28, span = 30)
//   (2, 0) Crisp AA rounded square, r/s = 0.2667 (poly::friend, Play cells)
//   (3, 0) Crisp AA rounded square, r/s = 0.08   (tiling tiles, Studio cells)
//   (0, 1) Crisp AA rounded square, r/s = 0.20   (backdrop, Play board, art)
//   (1, 1) Crisp AA 2:1 pill (56×28, poly::friend highlight & hands)
//   (2, 1) Crisp AA 5:4 card (56×44, cr = 6.2; tray slots, chips, goal badges)
//   (3, 1) Crisp AA 5:4 outset outline (52×42.8, cr = 6.1, thick = 2.3; badges)
//   (0, 2) Crisp AA thin ring (ro = 29, ri = 27.0; graceful nodes, level rings)
//   (1, 2) Crisp AA medium ring (ro = 29, ri = 25.5; cursors, panel corners)
//   (2, 2) Crisp AA thick ring (ro = 29, ri = 23.2; focused panel corners)
//   (3, 2) Crisp AA 1.6:1 pill (56×35, cr = 6.4; magic & graceful sum pills)
// ---------------------------------------------------------------------------

const ATLAS_W: usize = 256;
const ATLAS_H: usize = 256;
const ATLAS_WF: f32 = ATLAS_W as f32;
const ATLAS_HF: f32 = ATLAS_H as f32;

const DISC_R: f32 = 29.0;
const DISC_SPAN: f32 = 30.5;
const STAR_R: f32 = 28.0;
const STAR_SPAN: f32 = 30.0;
const BOX_HALF: f32 = 28.0;
const BOX_SPAN: f32 = 30.0;
const PILL_HW: f32 = 28.0;
const PILL_HH: f32 = 14.0;
const PILL_SX: f32 = 30.0;
const PILL_SY: f32 = 16.0;
const CARD_HW: f32 = 28.0;
const CARD_HH: f32 = 22.0;
const CARD_CR: f32 = 6.2;
const CARD_SX: f32 = 30.0;
const CARD_SY: f32 = 24.0;
const OUT_HW: f32 = 26.0;
const OUT_HH: f32 = 21.4;
const OUT_CR: f32 = 6.1;
const OUT_THICK: f32 = 2.3;
const OUT_SX: f32 = 30.0;
const OUT_SY: f32 = 25.5;
const WIDE_HW: f32 = 28.0;
const WIDE_HH: f32 = 17.5;
const WIDE_CR: f32 = 6.4;
const WIDE_SX: f32 = 30.0;
const WIDE_SY: f32 = 19.5;
const RING_RO: f32 = 29.0;
const RING_SPAN: f32 = 30.5;
const RING_THIN_RI: f32 = 27.0;
const RING_MED_RI: f32 = 25.5;
const RING_THICK_RI: f32 = 23.2;

const WHITE_U: f32 = 32.0 / ATLAS_WF;
const WHITE_V: f32 = 32.0 / ATLAS_HF;

struct ShapeAtlas {
    tex: ffi::Texture2D,
}

thread_local! {
    static ATLAS: RefCell<Option<ShapeAtlas>> = const { RefCell::new(None) };
    static GRID_TILES: RefCell<Vec<(u32, u32, u32, ffi::Texture2D)>> = const { RefCell::new(Vec::new()) };
}

fn star_polygon(cx: f32, cy: f32, radius: f32) -> [(f32, f32); 10] {
    let inner = radius * 0.48;
    std::array::from_fn(|i| {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rr = if i % 2 == 0 { radius } else { inner };
        (cx + a.cos() * rr, cy + a.sin() * rr)
    })
}

fn polygon_sdf(x: f32, y: f32, pts: &[(f32, f32)]) -> f32 {
    let mut inside = false;
    let mut min_sq = f32::INFINITY;
    let n = pts.len();
    for i in 0..n {
        let (ax, ay) = pts[i];
        let (bx, by) = pts[(i + 1) % n];
        if (ay > y) != (by > y) {
            let ix = ax + (y - ay) * (bx - ax) / (by - ay);
            if x < ix {
                inside = !inside;
            }
        }
        let (dx, dy) = (bx - ax, by - ay);
        let len_sq = dx * dx + dy * dy;
        let t = if len_sq > 1e-12 { (((x - ax) * dx + (y - ay) * dy) / len_sq).clamp(0.0, 1.0) } else { 0.0 };
        let d_sq = (x - (ax + dx * t)).powi(2) + (y - (ay + dy * t)).powi(2);
        if d_sq < min_sq {
            min_sq = d_sq;
        }
    }
    let dist = min_sq.sqrt();
    if inside {
        -dist
    } else {
        dist
    }
}

fn rounded_box_sdf(x: f32, y: f32, cx: f32, cy: f32, bx: f32, by: f32, cr: f32) -> f32 {
    let qx = (x - cx).abs() - (bx - cr);
    let qy = (y - cy).abs() - (by - cr);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - cr
}

fn shape_atlas_pixels() -> Vec<Color> {
    let star_pts = star_polygon(96.0, 32.0, STAR_R);
    let mut pixels = vec![Color { r: 255, g: 255, b: 255, a: 0 }; ATLAS_W * ATLAS_H];
    for py in 0..ATLAS_H {
        let row = py * ATLAS_W;
        let fy = py as f32 + 0.5;
        let tile_y = py / 64;
        for px in 0..ATLAS_W {
            let fx = px as f32 + 0.5;
            let tile_x = px / 64;
            let cov = match (tile_x, tile_y) {
                (0, 0) => {
                    let d = (fx - 32.0).hypot(fy - 32.0) - DISC_R;
                    (0.5 - d).clamp(0.0, 1.0)
                }
                (1, 0) => (0.5 - polygon_sdf(fx, fy, &star_pts)).clamp(0.0, 1.0),
                (2, 0) => {
                    let d = rounded_box_sdf(fx, fy, 160.0, 32.0, BOX_HALF, BOX_HALF, BOX_HALF * 2.0 * (0.24 / 0.90));
                    (0.5 - d).clamp(0.0, 1.0)
                }
                (3, 0) => {
                    let d = rounded_box_sdf(fx, fy, 224.0, 32.0, BOX_HALF, BOX_HALF, BOX_HALF * 2.0 * 0.08);
                    (0.5 - d).clamp(0.0, 1.0)
                }
                (0, 1) => {
                    let d = rounded_box_sdf(fx, fy, 32.0, 96.0, BOX_HALF, BOX_HALF, BOX_HALF * 2.0 * 0.20);
                    (0.5 - d).clamp(0.0, 1.0)
                }
                (1, 1) => {
                    let d = rounded_box_sdf(fx, fy, 96.0, 96.0, PILL_HW, PILL_HH, PILL_HH);
                    (0.5 - d).clamp(0.0, 1.0)
                }
                (2, 1) => {
                    let d = rounded_box_sdf(fx, fy, 160.0, 96.0, CARD_HW, CARD_HH, CARD_CR);
                    (0.5 - d).clamp(0.0, 1.0)
                }
                (3, 1) => {
                    let d = rounded_box_sdf(fx, fy, 224.0, 96.0, OUT_HW, OUT_HH, OUT_CR);
                    let bd = (d - OUT_THICK * 0.5).abs() - OUT_THICK * 0.5;
                    (0.5 - bd).clamp(0.0, 1.0)
                }
                (0, 2) => {
                    let dist = (fx - 32.0).hypot(fy - 160.0);
                    let bd = (dist - (RING_RO + RING_THIN_RI) * 0.5).abs() - (RING_RO - RING_THIN_RI) * 0.5;
                    (0.5 - bd).clamp(0.0, 1.0)
                }
                (1, 2) => {
                    let dist = (fx - 96.0).hypot(fy - 160.0);
                    let bd = (dist - (RING_RO + RING_MED_RI) * 0.5).abs() - (RING_RO - RING_MED_RI) * 0.5;
                    (0.5 - bd).clamp(0.0, 1.0)
                }
                (2, 2) => {
                    let dist = (fx - 160.0).hypot(fy - 160.0);
                    let bd = (dist - (RING_RO + RING_THICK_RI) * 0.5).abs() - (RING_RO - RING_THICK_RI) * 0.5;
                    (0.5 - bd).clamp(0.0, 1.0)
                }
                (3, 2) => {
                    let d = rounded_box_sdf(fx, fy, 224.0, 160.0, WIDE_HW, WIDE_HH, WIDE_CR);
                    (0.5 - d).clamp(0.0, 1.0)
                }
                _ => 0.0,
            };
            pixels[row + px].a = (cov * 255.0).round() as u8;
        }
    }
    pixels
}

impl ShapeAtlas {
    fn new() -> Option<Self> {
        unsafe {
            if !ffi::IsWindowReady() {
                return None;
            }
            let mut pixels = shape_atlas_pixels();
            let img = ffi::Image {
                data: pixels.as_mut_ptr().cast(),
                width: ATLAS_W as i32,
                height: ATLAS_H as i32,
                mipmaps: 1,
                format: ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
            };
            let tex = ffi::LoadTextureFromImage(img);
            if tex.id == 0 {
                return None;
            }
            ffi::SetTextureFilter(tex, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            ffi::SetTextureWrap(tex, ffi::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
            Some(Self { tex })
        }
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    unsafe fn emit_quad(x0: f32, y0: f32, x1: f32, y1: f32, u0: f32, v0: f32, u1: f32, v1: f32) {
        ffi::rlTexCoord2f(u0, v0);
        ffi::rlVertex2f(x0, y0);
        ffi::rlTexCoord2f(u0, v1);
        ffi::rlVertex2f(x0, y1);
        ffi::rlTexCoord2f(u1, v1);
        ffi::rlVertex2f(x1, y1);
        ffi::rlTexCoord2f(u1, v0);
        ffi::rlVertex2f(x1, y0);
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    unsafe fn emit_quad_rot90(x0: f32, y0: f32, x1: f32, y1: f32, u0: f32, v0: f32, u1: f32, v1: f32) {
        ffi::rlTexCoord2f(u0, v1);
        ffi::rlVertex2f(x0, y0);
        ffi::rlTexCoord2f(u1, v1);
        ffi::rlVertex2f(x0, y1);
        ffi::rlTexCoord2f(u1, v0);
        ffi::rlVertex2f(x1, y1);
        ffi::rlTexCoord2f(u0, v0);
        ffi::rlVertex2f(x1, y0);
    }
}

fn with_atlas<R>(f: impl FnOnce(&ShapeAtlas) -> R) -> Option<R> {
    ATLAS.with(|cell| {
        let mut guard = cell.borrow_mut();
        if guard.is_none() {
            *guard = ShapeAtlas::new();
        }
        guard.as_ref().map(f)
    })
}

fn pack_color(c: Color) -> u32 {
    u32::from_le_bytes([c.r, c.g, c.b, c.a])
}

fn blend_over(dst: Color, src: Color) -> Color {
    let a = src.a as f32 / 255.0;
    let inv = 1.0 - a;
    Color {
        r: (src.r as f32 * a + dst.r as f32 * inv).round() as u8,
        g: (src.g as f32 * a + dst.g as f32 * inv).round() as u8,
        b: (src.b as f32 * a + dst.b as f32 * inv).round() as u8,
        a: 255,
    }
}

fn grid_tile(bg: Color, grid: Color, spacing: f32) -> Option<ffi::Texture2D> {
    if !unsafe { ffi::IsWindowReady() } {
        return None;
    }
    let key = (pack_color(bg), pack_color(grid), spacing.to_bits());
    GRID_TILES.with(|tiles| {
        let mut tiles = tiles.borrow_mut();
        if let Some(&(_, _, _, tex)) = tiles.iter().find(|&&(b, g, s, _)| (b, g, s) == key) {
            return Some(tex);
        }
        const SIZE: usize = 64;
        let half = (0.5 / spacing * SIZE as f32).clamp(0.5, SIZE as f32 * 0.25);
        let cov = |p: usize| -> f32 {
            let lo = p as f32;
            let hi = lo + 1.0;
            let left = (hi.min(half) - lo.max(0.0)).max(0.0);
            let right = (hi.min(SIZE as f32) - lo.max(SIZE as f32 - half)).max(0.0);
            (left + right).clamp(0.0, 1.0)
        };
        let mut pixels = vec![bg; SIZE * SIZE];
        for py in 0..SIZE {
            let vy = cov(py);
            let row = py * SIZE;
            for px in 0..SIZE {
                let vx = cov(px);
                let mut c = bg;
                if vx > 0.0 {
                    c = blend_over(c, fade(grid, vx));
                }
                if vy > 0.0 {
                    c = blend_over(c, fade(grid, vy));
                }
                pixels[row + px] = c;
            }
        }
        let img = ffi::Image {
            data: pixels.as_mut_ptr().cast(),
            width: SIZE as i32,
            height: SIZE as i32,
            mipmaps: 1,
            format: ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
        };
        let tex = unsafe { ffi::LoadTextureFromImage(img) };
        if tex.id == 0 {
            return None;
        }
        unsafe {
            ffi::SetTextureFilter(tex, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            ffi::SetTextureWrap(tex, ffi::TextureWrap::TEXTURE_WRAP_REPEAT as i32);
        }
        tiles.push((key.0, key.1, key.2, tex));
        Some(tex)
    })
}

/// Draws a full-canvas solid background with a repeating 1-unit grid as a
/// single `RL_QUADS` primitive using a cached 64×64 repeating tile texture.
pub fn grid_backdrop(bg: Color, grid: Color, spacing: f32) {
    if let Some(tex) = grid_tile(bg, grid, spacing) {
        let (u1, v1) = (W / spacing, H / spacing);
        unsafe {
            ffi::rlSetTexture(tex.id);
            ffi::rlBegin(ffi::RL_QUADS as i32);
            ffi::rlNormal3f(0.0, 0.0, 1.0);
            ffi::rlColor4ub(255, 255, 255, 255);
            ShapeAtlas::emit_quad(0.0, 0.0, W, H, 0.0, 0.0, u1, v1);
            ffi::rlEnd();
            ffi::rlSetTexture(0);
        }
        return;
    }
    fill_rect(rect(0.0, 0.0, W, H), bg);
    let step = spacing.max(1.0) as i32;
    for column in (0..W as i32).step_by(step as usize) {
        line(column as f32, 0.0, column as f32, H, 1.0, grid);
    }
    for row in (0..H as i32).step_by(step as usize) {
        line(0.0, row as f32, W, row as f32, 1.0, grid);
    }
}

fn ring_tile_center(ratio: f32) -> Option<(f32, f32)> {
    if (0.045..0.095).contains(&ratio) {
        Some((32.0, 160.0))
    } else if (0.095..0.165).contains(&ratio) {
        Some((96.0, 160.0))
    } else if (0.165..=0.245).contains(&ratio) {
        Some((160.0, 160.0))
    } else {
        None
    }
}

/// Releases the shared GPU shape atlas and cached grid tiles. Call before
/// unloading the active render batch and closing the raylib window.
pub fn shutdown() {
    ATLAS.with(|cell| {
        if let Some(atlas) = cell.borrow_mut().take() {
            unsafe { ffi::UnloadTexture(atlas.tex) };
        }
    });
    GRID_TILES.with(|tiles| {
        for (_, _, _, tex) in tiles.borrow_mut().drain(..) {
            unsafe { ffi::UnloadTexture(tex) };
        }
    });
}

fn roundness(r: &Rectangle, radius: f32) -> f32 {
    let m = r.width.min(r.height);
    if m <= 0.0 {
        0.0
    } else {
        (2.0 * radius / m).min(1.0)
    }
}

/// Solid axis-aligned rectangle batched in `RL_QUADS`.
pub fn fill_rect(r: Rectangle, c: Color) {
    if r.width <= 0.0 || r.height <= 0.0 || c.a == 0 || rect_off_canvas(&r, 0.0) {
        return;
    }
    if with_atlas(|atlas| unsafe {
        ffi::rlSetTexture(atlas.tex.id);
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);
        ShapeAtlas::emit_quad(r.x, r.y, r.x + r.width, r.y + r.height, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    })
    .is_none()
    {
        unsafe { ffi::DrawRectangleRec(r, c) };
    }
}

/// A solid rectangle centered at `(cx, cy)` and rotated clockwise by `deg`.
pub fn rect_rot(cx: f32, cy: f32, w: f32, h: f32, deg: f32, c: Color) {
    let reach = w.hypot(h) * 0.5;
    if w <= 0.0 || h <= 0.0 || c.a == 0 || off_canvas(cx - reach, cy - reach, cx + reach, cy + reach) {
        return;
    }
    if with_atlas(|atlas| unsafe {
        let (hw, hh) = (w * 0.5, h * 0.5);
        let (sin, cos) = deg.to_radians().sin_cos();
        let (ux, uy) = (cos * hw, sin * hw);
        let (vx, vy) = (-sin * hh, cos * hh);
        ffi::rlSetTexture(atlas.tex.id);
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlTexCoord2f(WHITE_U, WHITE_V);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);
        ffi::rlVertex2f(cx - ux - vx, cy - uy - vy);
        ffi::rlVertex2f(cx - ux + vx, cy - uy + vy);
        ffi::rlVertex2f(cx + ux + vx, cy + uy + vy);
        ffi::rlVertex2f(cx + ux - vx, cy + uy - vy);
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    })
    .is_none()
    {
        unsafe {
            ffi::DrawRectanglePro(Rectangle { x: cx, y: cy, width: w, height: h }, v(w * 0.5, h * 0.5), deg, c);
        }
    }
}

/// A single filled triangle batched in `RL_QUADS`; vertex winding is normalized.
pub fn triangle(a: Vector2, b: Vector2, c: Vector2, color: Color) {
    if color.a == 0
        || off_canvas(a.x.min(b.x).min(c.x), a.y.min(b.y).min(c.y), a.x.max(b.x).max(c.x), a.y.max(b.y).max(c.y))
    {
        return;
    }
    let cross = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    let (b, c) = if cross > 0.0 { (c, b) } else { (b, c) };
    if with_atlas(|atlas| unsafe {
        ffi::rlSetTexture(atlas.tex.id);
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlTexCoord2f(WHITE_U, WHITE_V);
        ffi::rlColor4ub(color.r, color.g, color.b, color.a);
        ffi::rlVertex2f(a.x, a.y);
        ffi::rlVertex2f(b.x, b.y);
        ffi::rlVertex2f(c.x, c.y);
        ffi::rlVertex2f(c.x, c.y);
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    })
    .is_none()
    {
        unsafe { ffi::DrawTriangle(a, b, c, color) };
    }
}

pub fn rounded(r: Rectangle, radius: f32, c: Color) {
    if r.width <= 0.0 || r.height <= 0.0 || c.a == 0 || rect_off_canvas(&r, 0.0) {
        return;
    }
    let rad = radius.min(r.width * 0.5).min(r.height * 0.5).max(0.0);
    if rad <= 0.8 {
        fill_rect(r, c);
        return;
    }
    if with_atlas(|atlas| unsafe {
        ffi::rlSetTexture(atlas.tex.id);
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);

        let square = (r.width - r.height).abs() <= 1.0;
        if square && rad >= r.width * 0.48 && rad <= 60.0 {
            // Disc (1 quad = 4v).
            let e = rad * (DISC_SPAN / DISC_R);
            let cx = r.x + r.width * 0.5;
            let cy = r.y + r.height * 0.5;
            let u0 = (32.0 - DISC_SPAN) / ATLAS_WF;
            let u1 = (32.0 + DISC_SPAN) / ATLAS_WF;
            let v0 = (32.0 - DISC_SPAN) / ATLAS_HF;
            let v1 = (32.0 + DISC_SPAN) / ATLAS_HF;
            ShapeAtlas::emit_quad(cx - e, cy - e, cx + e, cy + e, u0, v0, u1, v1);
        } else if square && r.width <= 96.0 {
            // Match one of the 3 pre-baked rounded-square tiles (1 quad = 4v).
            let ratio = rad / r.width;
            let tile = if (ratio - (0.24 / 0.90)).abs() <= 0.045 {
                Some((160.0f32, 32.0f32))
            } else if (ratio - 0.20).abs() <= 0.045 {
                Some((32.0, 96.0))
            } else if (ratio - 0.08).abs() <= 0.045 {
                Some((224.0, 32.0))
            } else {
                None
            };
            if let Some((tcx, tcy)) = tile {
                let pad_x = r.width * ((BOX_SPAN - BOX_HALF) / (2.0 * BOX_HALF));
                let pad_y = r.height * ((BOX_SPAN - BOX_HALF) / (2.0 * BOX_HALF));
                ShapeAtlas::emit_quad(
                    r.x - pad_x,
                    r.y - pad_y,
                    r.x + r.width + pad_x,
                    r.y + r.height + pad_y,
                    (tcx - BOX_SPAN) / ATLAS_WF,
                    (tcy - BOX_SPAN) / ATLAS_HF,
                    (tcx + BOX_SPAN) / ATLAS_WF,
                    (tcy + BOX_SPAN) / ATLAS_HF,
                );
            } else {
                emit_rounded_7quad(r, rad);
            }
        } else if rad >= r.height * 0.48
            && r.width > r.height
            && (r.width / r.height - 2.0).abs() <= 0.25
            && r.width <= 96.0
        {
            // Horizontal 2:1 pill (1 quad = 4v).
            let pad_x = r.width * ((PILL_SX - PILL_HW) / (2.0 * PILL_HW));
            let pad_y = r.height * ((PILL_SY - PILL_HH) / (2.0 * PILL_HH));
            ShapeAtlas::emit_quad(
                r.x - pad_x,
                r.y - pad_y,
                r.x + r.width + pad_x,
                r.y + r.height + pad_y,
                (96.0 - PILL_SX) / ATLAS_WF,
                (96.0 - PILL_SY) / ATLAS_HF,
                (96.0 + PILL_SX) / ATLAS_WF,
                (96.0 + PILL_SY) / ATLAS_HF,
            );
        } else if rad >= r.width * 0.48
            && r.height > r.width
            && (r.height / r.width - 2.0).abs() <= 0.25
            && r.height <= 96.0
        {
            // Vertical 2:1 pill (1 quad = 4v, transposed UVs).
            let pad_x = r.width * ((PILL_SY - PILL_HH) / (2.0 * PILL_HH));
            let pad_y = r.height * ((PILL_SX - PILL_HW) / (2.0 * PILL_HW));
            ShapeAtlas::emit_quad_rot90(
                r.x - pad_x,
                r.y - pad_y,
                r.x + r.width + pad_x,
                r.y + r.height + pad_y,
                (96.0 - PILL_SX) / ATLAS_WF,
                (96.0 - PILL_SY) / ATLAS_HF,
                (96.0 + PILL_SX) / ATLAS_WF,
                (96.0 + PILL_SY) / ATLAS_HF,
            );
        } else if r.width <= 96.0
            && r.height <= 96.0
            && (r.width / r.height - 1.21).abs() <= 0.16
            && (rad / r.height - 0.14).abs() <= 0.045
        {
            // 5:4 rounded card (1 quad = 4v).
            let pad_x = r.width * ((CARD_SX - CARD_HW) / (2.0 * CARD_HW));
            let pad_y = r.height * ((CARD_SY - CARD_HH) / (2.0 * CARD_HH));
            ShapeAtlas::emit_quad(
                r.x - pad_x,
                r.y - pad_y,
                r.x + r.width + pad_x,
                r.y + r.height + pad_y,
                (160.0 - CARD_SX) / ATLAS_WF,
                (96.0 - CARD_SY) / ATLAS_HF,
                (160.0 + CARD_SX) / ATLAS_WF,
                (96.0 + CARD_SY) / ATLAS_HF,
            );
        } else if r.width <= 96.0
            && r.height <= 64.0
            && (r.width / r.height - 1.60).abs() <= 0.35
            && (rad / r.height - 0.182).abs() <= 0.045
        {
            // 1.6:1 rounded pill (1 quad = 4v).
            let pad_x = r.width * ((WIDE_SX - WIDE_HW) / (2.0 * WIDE_HW));
            let pad_y = r.height * ((WIDE_SY - WIDE_HH) / (2.0 * WIDE_HH));
            ShapeAtlas::emit_quad(
                r.x - pad_x,
                r.y - pad_y,
                r.x + r.width + pad_x,
                r.y + r.height + pad_y,
                (224.0 - WIDE_SX) / ATLAS_WF,
                (160.0 - WIDE_SY) / ATLAS_HF,
                (224.0 + WIDE_SX) / ATLAS_WF,
                (160.0 + WIDE_SY) / ATLAS_HF,
            );
        } else if rad >= r.height * 0.48 && r.width > r.height && rad <= 56.0 {
            // Horizontal capsule (3 quads = 12v).
            let pad = rad * ((DISC_SPAN - DISC_R) / DISC_R);
            let u0 = (32.0 - DISC_SPAN) / ATLAS_WF;
            let u1 = (32.0 + DISC_SPAN) / ATLAS_WF;
            let v0 = (32.0 - DISC_SPAN) / ATLAS_HF;
            let v1 = (32.0 + DISC_SPAN) / ATLAS_HF;
            let (x0, x1, x2, x3) = (r.x - pad, r.x + rad, r.x + r.width - rad, r.x + r.width + pad);
            let (y0, y3) = (r.y - pad, r.y + r.height + pad);
            ShapeAtlas::emit_quad(x0, y0, x1, y3, u0, v0, WHITE_U, v1);
            if x2 > x1 + 0.01 {
                ShapeAtlas::emit_quad(x1, y0, x2, y3, WHITE_U, v0, WHITE_U, v1);
            }
            ShapeAtlas::emit_quad(x2, y0, x3, y3, WHITE_U, v0, u1, v1);
        } else if rad >= r.width * 0.48 && r.height > r.width && rad <= 56.0 {
            // Vertical capsule (3 quads = 12v).
            let pad = rad * ((DISC_SPAN - DISC_R) / DISC_R);
            let u0 = (32.0 - DISC_SPAN) / ATLAS_WF;
            let u1 = (32.0 + DISC_SPAN) / ATLAS_WF;
            let v0 = (32.0 - DISC_SPAN) / ATLAS_HF;
            let v1 = (32.0 + DISC_SPAN) / ATLAS_HF;
            let (x0, x3) = (r.x - pad, r.x + r.width + pad);
            let (y0, y1, y2, y3) = (r.y - pad, r.y + rad, r.y + r.height - rad, r.y + r.height + pad);
            ShapeAtlas::emit_quad(x0, y0, x3, y1, u0, v0, u1, WHITE_V);
            if y2 > y1 + 0.01 {
                ShapeAtlas::emit_quad(x0, y1, x3, y2, u0, WHITE_V, u1, WHITE_V);
            }
            ShapeAtlas::emit_quad(x0, y2, x3, y3, u0, WHITE_V, u1, v1);
        } else if rad <= 56.0 {
            emit_rounded_7quad(r, rad);
        } else {
            ffi::rlEnd();
            ffi::rlSetTexture(0);
            ffi::DrawRectangleRounded(r, roundness(&r, radius), 8, c);
            return;
        }
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    })
    .is_none()
    {
        unsafe { ffi::DrawRectangleRounded(r, roundness(&r, radius), if radius < 9.0 { 4 } else { 8 }, c) };
    }
}

#[inline]
unsafe fn emit_rounded_7quad(r: Rectangle, rad: f32) {
    let pad = rad * ((DISC_SPAN - DISC_R) / DISC_R);
    let u0 = (32.0 - DISC_SPAN) / ATLAS_WF;
    let u1 = (32.0 + DISC_SPAN) / ATLAS_WF;
    let v0 = (32.0 - DISC_SPAN) / ATLAS_HF;
    let v1 = (32.0 + DISC_SPAN) / ATLAS_HF;
    let (x0, x1, x2, x3) = (r.x - pad, r.x + rad, r.x + r.width - rad, r.x + r.width + pad);
    let (y0, y1, y2, y3) = (r.y - pad, r.y + rad, r.y + r.height - rad, r.y + r.height + pad);
    ShapeAtlas::emit_quad(x0, y0, x1, y1, u0, v0, WHITE_U, WHITE_V);
    if x2 > x1 + 0.01 {
        ShapeAtlas::emit_quad(x1, y0, x2, y1, WHITE_U, v0, WHITE_U, WHITE_V);
    }
    ShapeAtlas::emit_quad(x2, y0, x3, y1, WHITE_U, v0, u1, WHITE_V);
    if y2 > y1 + 0.01 {
        ShapeAtlas::emit_quad(r.x, y1, r.x + r.width, y2, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
    }
    ShapeAtlas::emit_quad(x0, y2, x1, y3, u0, WHITE_V, WHITE_U, v1);
    if x2 > x1 + 0.01 {
        ShapeAtlas::emit_quad(x1, y2, x2, y3, WHITE_U, WHITE_V, WHITE_U, v1);
    }
    ShapeAtlas::emit_quad(x2, y2, x3, y3, WHITE_U, WHITE_V, u1, v1);
}

/// Outset rounded outline matching raylib's `DrawRectangleRoundedLinesEx`
/// geometry (inner radius = `radius`, outer radius = `radius + thick`),
/// batched in `RL_QUADS`.
pub fn rounded_outline(r: Rectangle, radius: f32, thick: f32, c: Color) {
    if r.width <= 0.0 || r.height <= 0.0 || thick <= 0.0 || c.a == 0 || rect_off_canvas(&r, thick) {
        return;
    }
    let ri = radius.min(r.width * 0.5).min(r.height * 0.5).max(0.0);
    let ro = ri + thick;
    if with_atlas(|atlas| unsafe {
        let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.width, r.y + r.height);
        ffi::rlSetTexture(atlas.tex.id);
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlTexCoord2f(WHITE_U, WHITE_V);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);
        if ri <= 0.5 {
            ShapeAtlas::emit_quad(x0 - thick, y0 - thick, x1 + thick, y0, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
            ShapeAtlas::emit_quad(x0 - thick, y1, x1 + thick, y1 + thick, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
            ShapeAtlas::emit_quad(x0 - thick, y0, x0, y1, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
            ShapeAtlas::emit_quad(x1, y0, x1 + thick, y1, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
        } else if r.width <= 96.0
            && r.height <= 96.0
            && (r.width / r.height - 1.215).abs() <= 0.15
            && (ri / r.height - 0.143).abs() <= 0.045
            && (thick / r.height - 0.054).abs() <= 0.015
        {
            // 5:4 outset rounded outline (1 quad = 4v).
            let sx = r.width / (2.0 * OUT_HW);
            let sy = r.height / (2.0 * OUT_HH);
            let cx = r.x + r.width * 0.5;
            let cy = r.y + r.height * 0.5;
            ShapeAtlas::emit_quad(
                cx - OUT_SX * sx,
                cy - OUT_SY * sy,
                cx + OUT_SX * sx,
                cy + OUT_SY * sy,
                (224.0 - OUT_SX) / ATLAS_WF,
                (96.0 - OUT_SY) / ATLAS_HF,
                (224.0 + OUT_SX) / ATLAS_WF,
                (96.0 + OUT_SY) / ATLAS_HF,
            );
        } else if let Some((rcx, rcy)) = (ro <= 60.0).then(|| ring_tile_center(thick / ro)).flatten() {
            // 4 straight edges + 4 single-quad AA quarter-ring corners (8 quads = 32v).
            let (cx0, cx1, cy0, cy1) = (x0 + ri, x1 - ri, y0 + ri, y1 - ri);
            if cx1 > cx0 + 0.01 {
                ShapeAtlas::emit_quad(cx0, y0 - thick, cx1, y0, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
                ShapeAtlas::emit_quad(cx0, y1, cx1, y1 + thick, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
            }
            if cy1 > cy0 + 0.01 {
                ShapeAtlas::emit_quad(x0 - thick, cy0, x0, cy1, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
                ShapeAtlas::emit_quad(x1, cy0, x1 + thick, cy1, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
            }
            let e = ro * (RING_SPAN / RING_RO);
            let uc = rcx / ATLAS_WF;
            let vc = rcy / ATLAS_HF;
            let u0 = (rcx - RING_SPAN) / ATLAS_WF;
            let u1 = (rcx + RING_SPAN) / ATLAS_WF;
            let v0 = (rcy - RING_SPAN) / ATLAS_HF;
            let v1 = (rcy + RING_SPAN) / ATLAS_HF;
            ShapeAtlas::emit_quad(cx0 - e, cy0 - e, cx0, cy0, u0, v0, uc, vc);
            ShapeAtlas::emit_quad(cx1, cy0 - e, cx1 + e, cy0, uc, v0, u1, vc);
            ShapeAtlas::emit_quad(cx1, cy1, cx1 + e, cy1 + e, uc, vc, u1, v1);
            ShapeAtlas::emit_quad(cx0 - e, cy1, cx0, cy1 + e, u0, vc, uc, v1);
        } else {
            use std::f32::consts::{FRAC_PI_2, PI, TAU};
            let segs: usize = if ri <= 2.5 {
                1
            } else if ri <= 5.0 {
                2
            } else if ri <= 12.0 {
                3
            } else {
                4
            };
            if x1 - x0 > 2.0 * ri + 0.01 {
                ShapeAtlas::emit_quad(x0 + ri, y0 - thick, x1 - ri, y0, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
                ShapeAtlas::emit_quad(x0 + ri, y1, x1 - ri, y1 + thick, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
            }
            if y1 - y0 > 2.0 * ri + 0.01 {
                ShapeAtlas::emit_quad(x0 - thick, y0 + ri, x0, y1 - ri, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
                ShapeAtlas::emit_quad(x1, y0 + ri, x1 + thick, y1 - ri, WHITE_U, WHITE_V, WHITE_U, WHITE_V);
            }
            let corners = [
                (x0 + ri, y0 + ri, PI, 3.0 * FRAC_PI_2),
                (x1 - ri, y0 + ri, 3.0 * FRAC_PI_2, TAU),
                (x1 - ri, y1 - ri, 0.0, FRAC_PI_2),
                (x0 + ri, y1 - ri, FRAC_PI_2, PI),
            ];
            for (cx, cy, a_start, a_end) in corners {
                let step = (a_end - a_start) / segs as f32;
                let mut c0 = a_start.cos();
                let mut s0 = a_start.sin();
                for i in 1..=segs {
                    let a = a_start + step * i as f32;
                    let (c1, s1) = (a.cos(), a.sin());
                    ffi::rlVertex2f(cx + c0 * ri, cy + s0 * ri);
                    ffi::rlVertex2f(cx + c1 * ri, cy + s1 * ri);
                    ffi::rlVertex2f(cx + c1 * ro, cy + s1 * ro);
                    ffi::rlVertex2f(cx + c0 * ro, cy + s0 * ro);
                    c0 = c1;
                    s0 = s1;
                }
            }
        }
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    })
    .is_none()
    {
        unsafe {
            ffi::DrawRectangleRoundedLinesEx(r, roundness(&r, radius), if radius < 9.0 { 4 } else { 8 }, thick, c)
        };
    }
}

/// A card with a soft drop shadow under it.
pub fn panel(r: Rectangle, radius: f32, c: Color) {
    rounded(rect(r.x, r.y + 5.0, r.width, r.height), radius, fade(INK, 0.12));
    rounded(r, radius, c);
}

pub fn circle(x: f32, y: f32, r: f32, c: Color) {
    if r <= 0.0 || c.a == 0 || off_canvas(x - r, y - r, x + r, y + r) {
        return;
    }
    if r <= 60.0
        && with_atlas(|atlas| unsafe {
            let e = r * (DISC_SPAN / DISC_R);
            let u0 = (32.0 - DISC_SPAN) / ATLAS_WF;
            let u1 = (32.0 + DISC_SPAN) / ATLAS_WF;
            let v0 = (32.0 - DISC_SPAN) / ATLAS_HF;
            let v1 = (32.0 + DISC_SPAN) / ATLAS_HF;
            ffi::rlSetTexture(atlas.tex.id);
            ffi::rlBegin(ffi::RL_QUADS as i32);
            ffi::rlNormal3f(0.0, 0.0, 1.0);
            ffi::rlColor4ub(c.r, c.g, c.b, c.a);
            ShapeAtlas::emit_quad(x - e, y - e, x + e, y + e, u0, v0, u1, v1);
            ffi::rlEnd();
            ffi::rlSetTexture(0);
        })
        .is_some()
    {
        return;
    }
    unsafe { ffi::DrawCircleSector(v(x, y), r, 0.0, 360.0, if r < 8.0 { 12 } else { 32 }, c) };
}

pub fn ring(x: f32, y: f32, r: f32, thick: f32, c: Color) {
    if r <= 0.0 || thick <= 0.0 || c.a == 0 || off_canvas(x - r, y - r, x + r, y + r) {
        return;
    }
    let ri = (r - thick).max(0.0);
    let ro = r;
    if ro <= 60.0 {
        if let Some((rcx, rcy)) = ring_tile_center(thick / ro) {
            if with_atlas(|atlas| unsafe {
                let e = ro * (RING_SPAN / RING_RO);
                let u0 = (rcx - RING_SPAN) / ATLAS_WF;
                let u1 = (rcx + RING_SPAN) / ATLAS_WF;
                let v0 = (rcy - RING_SPAN) / ATLAS_HF;
                let v1 = (rcy + RING_SPAN) / ATLAS_HF;
                ffi::rlSetTexture(atlas.tex.id);
                ffi::rlBegin(ffi::RL_QUADS as i32);
                ffi::rlNormal3f(0.0, 0.0, 1.0);
                ffi::rlColor4ub(c.r, c.g, c.b, c.a);
                ShapeAtlas::emit_quad(x - e, y - e, x + e, y + e, u0, v0, u1, v1);
                ffi::rlEnd();
                ffi::rlSetTexture(0);
            })
            .is_some()
            {
                return;
            }
        }
    }
    let segs = ((r * 0.7).round() as usize).clamp(14, 24);
    if with_atlas(|atlas| unsafe {
        let step = std::f32::consts::TAU / segs as f32;
        let mut c0 = 1.0f32;
        let mut s0 = 0.0f32;
        ffi::rlSetTexture(atlas.tex.id);
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlTexCoord2f(WHITE_U, WHITE_V);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);
        for i in 1..=segs {
            let a = step * i as f32;
            let (c1, s1) = (a.cos(), a.sin());
            ffi::rlVertex2f(x + c0 * ri, y + s0 * ri);
            ffi::rlVertex2f(x + c1 * ri, y + s1 * ri);
            ffi::rlVertex2f(x + c1 * ro, y + s1 * ro);
            ffi::rlVertex2f(x + c0 * ro, y + s0 * ro);
            c0 = c1;
            s0 = s1;
        }
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    })
    .is_none()
    {
        unsafe { ffi::DrawRing(v(x, y), ri, ro, 0.0, 360.0, 36, c) };
    }
}

pub fn line(x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, c: Color) {
    let half = thick * 0.5;
    if thick <= 0.0
        || c.a == 0
        || off_canvas(x1.min(x2) - half, y1.min(y2) - half, x1.max(x2) + half, y1.max(y2) + half)
    {
        return;
    }
    let (dx, dy) = (x2 - x1, y2 - y1);
    let len = dx.hypot(dy);
    if len <= 1e-4 {
        return;
    }
    if with_atlas(|atlas| unsafe {
        let scale = thick * 0.5 / len;
        let (nx, ny) = (-dy * scale, dx * scale);
        ffi::rlSetTexture(atlas.tex.id);
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlTexCoord2f(WHITE_U, WHITE_V);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);
        ffi::rlVertex2f(x1 - nx, y1 - ny);
        ffi::rlVertex2f(x1 + nx, y1 + ny);
        ffi::rlVertex2f(x2 + nx, y2 + ny);
        ffi::rlVertex2f(x2 - nx, y2 - ny);
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    })
    .is_none()
    {
        unsafe { ffi::DrawLineEx(v(x1, y1), v(x2, y2), thick, c) };
    }
}

/// A line with round caps.
pub fn stroke(x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, c: Color) {
    line(x1, y1, x2, y2, thick, c);
    circle(x1, y1, thick / 2.0, c);
    circle(x2, y2, thick / 2.0, c);
}

/// A quadratic Bézier stroke batched as a connected `RL_QUADS` ribbon.
pub fn quad_bezier(p0: Vector2, p1: Vector2, p2: Vector2, thick: f32, c: Color, segs: usize) {
    // The curve stays inside the triangle of its control points.
    let half = thick * 0.5;
    if thick <= 0.0
        || c.a == 0
        || segs == 0
        || off_canvas(
            p0.x.min(p1.x).min(p2.x) - half,
            p0.y.min(p1.y).min(p2.y) - half,
            p0.x.max(p1.x).max(p2.x) + half,
            p0.y.max(p1.y).max(p2.y) + half,
        )
    {
        return;
    }
    if with_atlas(|atlas| unsafe {
        let n = segs.min(24);
        let mut pts = [Vector2 { x: 0.0, y: 0.0 }; 25];
        for (i, slot) in pts.iter_mut().take(n + 1).enumerate() {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            *slot = Vector2 {
                x: u * u * p0.x + 2.0 * u * t * p1.x + t * t * p2.x,
                y: u * u * p0.y + 2.0 * u * t * p1.y + t * t * p2.y,
            };
        }
        let half = thick * 0.5;
        let mut left = [Vector2 { x: 0.0, y: 0.0 }; 25];
        let mut right = [Vector2 { x: 0.0, y: 0.0 }; 25];
        for i in 0..=n {
            let (tx, ty) = if i == 0 {
                (pts[1].x - pts[0].x, pts[1].y - pts[0].y)
            } else if i == n {
                (pts[n].x - pts[n - 1].x, pts[n].y - pts[n - 1].y)
            } else {
                (pts[i + 1].x - pts[i - 1].x, pts[i + 1].y - pts[i - 1].y)
            };
            let len = tx.hypot(ty).max(1e-5);
            let (nx, ny) = (-ty * half / len, tx * half / len);
            left[i] = Vector2 { x: pts[i].x - nx, y: pts[i].y - ny };
            right[i] = Vector2 { x: pts[i].x + nx, y: pts[i].y + ny };
        }
        ffi::rlSetTexture(atlas.tex.id);
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlTexCoord2f(WHITE_U, WHITE_V);
        ffi::rlColor4ub(c.r, c.g, c.b, c.a);
        for i in 0..n {
            ffi::rlVertex2f(left[i].x, left[i].y);
            ffi::rlVertex2f(right[i].x, right[i].y);
            ffi::rlVertex2f(right[i + 1].x, right[i + 1].y);
            ffi::rlVertex2f(left[i + 1].x, left[i + 1].y);
        }
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    })
    .is_none()
    {
        unsafe { ffi::DrawSplineSegmentBezierQuadratic(p0, p1, p2, thick, c) };
        return;
    }
    if thick >= 2.5 {
        circle(p0.x, p0.y, thick * 0.5, c);
        circle(p2.x, p2.y, thick * 0.5, c);
    }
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
    if r.width <= 0.0 || r.height <= 0.0 || (top.a == 0 && bottom.a == 0) || rect_off_canvas(&r, 0.0) {
        return;
    }
    if with_atlas(|atlas| unsafe {
        ffi::rlSetTexture(atlas.tex.id);
        ffi::rlBegin(ffi::RL_QUADS as i32);
        ffi::rlNormal3f(0.0, 0.0, 1.0);
        ffi::rlTexCoord2f(WHITE_U, WHITE_V);
        ffi::rlColor4ub(top.r, top.g, top.b, top.a);
        ffi::rlVertex2f(r.x, r.y);
        ffi::rlColor4ub(bottom.r, bottom.g, bottom.b, bottom.a);
        ffi::rlVertex2f(r.x, r.y + r.height);
        ffi::rlVertex2f(r.x + r.width, r.y + r.height);
        ffi::rlColor4ub(top.r, top.g, top.b, top.a);
        ffi::rlVertex2f(r.x + r.width, r.y);
        ffi::rlEnd();
        ffi::rlSetTexture(0);
    })
    .is_none()
    {
        unsafe { ffi::DrawRectangleGradientEx(r, top, bottom, bottom, top) };
    }
}

/// A five-pointed star centred on (x, y).
pub fn star(x: f32, y: f32, r: f32, c: Color) {
    if r <= 0.0 || c.a == 0 || off_canvas(x - r, y - r, x + r, y + r) {
        return;
    }
    if r <= 64.0
        && with_atlas(|atlas| unsafe {
            let e = r * (STAR_SPAN / STAR_R);
            let u0 = (96.0 - STAR_SPAN) / ATLAS_WF;
            let u1 = (96.0 + STAR_SPAN) / ATLAS_WF;
            let v0 = (32.0 - STAR_SPAN) / ATLAS_HF;
            let v1 = (32.0 + STAR_SPAN) / ATLAS_HF;
            ffi::rlSetTexture(atlas.tex.id);
            ffi::rlBegin(ffi::RL_QUADS as i32);
            ffi::rlNormal3f(0.0, 0.0, 1.0);
            ffi::rlColor4ub(c.r, c.g, c.b, c.a);
            ShapeAtlas::emit_quad(x - e, y - e, x + e, y + e, u0, v0, u1, v1);
            ffi::rlEnd();
            ffi::rlSetTexture(0);
        })
        .is_some()
    {
        return;
    }
    let pts = star_polygon(x, y, r);
    let centre = v(x, y);
    for i in 0..10 {
        let a = pts[(i + 1) % 10];
        let b = pts[i];
        triangle(centre, v(a.0, a.1), v(b.0, b.1), c);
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
    // A smile a few pixels wide needs no more than three segments.
    let segs = if w < 3.0 { 3 } else { 5 };
    quad_bezier(v(x - w, my), v(x, my + bend * 2.0), v(x + w, my), (s * 0.045).max(1.5), INK, segs);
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
    TRANSFORMS.with(|n| n.set(n.get() + 1));
    draw();
    TRANSFORMS.with(|n| n.set(n.get() - 1));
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

    #[test]
    fn shape_atlas_tiles_are_opaque_inside_and_clean_at_borders() {
        let pixels = shape_atlas_pixels();
        let alpha_at = |x: usize, y: usize| pixels[y * ATLAS_W + x].a;
        // Solid white reference texel at disc center.
        assert_eq!(alpha_at(32, 32), 255);
        // Star center and top tip.
        assert_eq!(alpha_at(96, 32), 255);
        assert!(alpha_at(96, 6) > 0);
        // Rounded square tiles and 2:1 pill centers.
        assert_eq!(alpha_at(160, 32), 255);
        assert_eq!(alpha_at(224, 32), 255);
        assert_eq!(alpha_at(32, 96), 255);
        assert_eq!(alpha_at(96, 96), 255);
        assert_eq!(alpha_at(160, 96), 255);
        assert_eq!(alpha_at(224, 96), 0);
        assert!(alpha_at(224, 73) > 128);
        assert_eq!(alpha_at(32, 160), 0);
        assert!(alpha_at(60, 160) > 128);
        assert_eq!(alpha_at(96, 160), 0);
        assert!(alpha_at(123, 160) > 128);
        assert_eq!(alpha_at(160, 160), 0);
        assert!(alpha_at(186, 160) > 128);
        assert_eq!(alpha_at(224, 160), 255);
        // 1px tile borders stay transparent so bilinear sampling never bleeds.
        for tile_y in 0..4 {
            for tile_x in 0..4 {
                let (x0, y0) = (tile_x * 64, tile_y * 64);
                for k in 0..64 {
                    assert_eq!(alpha_at(x0 + k, y0), 0);
                    assert_eq!(alpha_at(x0 + k, y0 + 63), 0);
                    assert_eq!(alpha_at(x0, y0 + k), 0);
                    assert_eq!(alpha_at(x0 + 63, y0 + k), 0);
                }
            }
        }
    }
}
