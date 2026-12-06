//! "Where this puzzle comes from": the card that credits each puzzle's
//! original on MathPuzzle.com, with a QR code a parent can scan from the
//! handheld's screen.

use crate::gfx::*;
use crate::i18n::T;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx};
use qrcodegen::{QrCode, QrCodeEcc};
use raylib_sys::{self as ffi, Color};
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static QR_TEXTURES: RefCell<HashMap<&'static str, ffi::Texture2D>> = RefCell::new(HashMap::new());
}

/// Releases cached QR code textures before `CloseWindow`.
pub fn shutdown() {
    QR_TEXTURES.with(|cache| {
        for (_, tex) in cache.borrow_mut().drain() {
            unsafe { ffi::UnloadTexture(tex) };
        }
    });
}

pub struct Source {
    pub name: T,
    pub by: T,
    pub idea: T,
    pub url: &'static str,
    pub short: &'static str,
}

pub const RULER: Source = Source {
    name: T::RulerSourceName,
    by: T::RulerSourceBy,
    idea: T::RulerSourceIdea,
    url: "https://www.mathpuzzle.com/MAA/30-Rulers%20and%20Arrays/mathgames_11_15_04.html",
    short: "mathpuzzle.com · Rulers and Gracefulness",
};

pub const POLY: Source = Source {
    name: T::PolySourceName,
    by: T::PolySourceBy,
    idea: T::PolySourceIdea,
    url: "https://www.mathpuzzle.com/polyom.htm",
    short: "mathpuzzle.com/polyom.htm",
};

pub const TILING: Source =
    Source { name: T::TileSourceName, by: T::PolySourceBy, idea: T::TileSourceIdea, url: POLY.url, short: POLY.short };

pub const THREE_COLOR: Source =
    Source { name: T::TileColor, by: T::ColorSourceBy, idea: T::ColorSourceIdea, url: POLY.url, short: POLY.short };

pub const MAGIC: Source = Source {
    name: T::MagicSourceName,
    by: T::MagicSourceBy,
    idea: T::MagicSourceIdea,
    url: "https://www.mathpuzzle.com/MAA/43-Multiplicative%20Magic%20Squares/mathgames_11_07_05.html",
    short: "mathpuzzle.com · Times Square Magic",
};

pub const QUEENS: Source = Source {
    name: T::QueensSourceName,
    by: T::QueensSourceBy,
    idea: T::QueensSourceIdea,
    url: "https://www.mathpuzzle.com/MAA/36-Chessboard%20Tasks/mathgames_04_11_05.html",
    short: "mathpuzzle.com · Chessboard Tasks",
};

pub const GRACEFUL: Source = Source {
    name: T::GracefulSourceName,
    by: T::RulerSourceBy,
    idea: T::GracefulSourceIdea,
    url: RULER.url,
    short: RULER.short,
};

/// The QR modules for `url`, dark as true, row by row.
pub fn qr(url: &str) -> Vec<Vec<bool>> {
    match QrCode::encode_text(url, QrCodeEcc::Medium) {
        Ok(code) => {
            let n = code.size();
            (0..n).map(|y| (0..n).map(|x| code.get_module(x, y)).collect()).collect()
        }
        Err(_) => Vec::new(),
    }
}

fn qr_texture(url: &'static str, modules: &[Vec<bool>]) -> Option<ffi::Texture2D> {
    if modules.is_empty() || !unsafe { ffi::IsWindowReady() } {
        return None;
    }
    QR_TEXTURES.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(&tex) = cache.get(url) {
            return Some(tex);
        }
        let n = modules.len();
        let mut pixels = vec![PAPER; n * n];
        for (row, line) in modules.iter().enumerate() {
            for (col, &dark) in line.iter().enumerate() {
                if dark {
                    pixels[row * n + col] = INK;
                }
            }
        }
        let img = ffi::Image {
            data: pixels.as_mut_ptr().cast(),
            width: n as i32,
            height: n as i32,
            mipmaps: 1,
            format: ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
        };
        let tex = unsafe { ffi::LoadTextureFromImage(img) };
        if tex.id == 0 {
            return None;
        }
        unsafe {
            ffi::SetTextureFilter(tex, ffi::TextureFilter::TEXTURE_FILTER_POINT as i32);
            ffi::SetTextureWrap(tex, ffi::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
        }
        cache.insert(url, tex);
        Some(tex)
    })
}

fn draw_qr(url: &'static str, modules: &[Vec<bool>], x: f32, y: f32, size: f32) {
    panel(rect(x - 10.0, y - 10.0, size + 20.0, size + 20.0), 12.0, PAPER);
    if let Some(tex) = qr_texture(url, modules) {
        let src = rect(0.0, 0.0, tex.width as f32, tex.height as f32);
        let dst = rect(x, y, size, size);
        unsafe { ffi::DrawTexturePro(tex, src, dst, v(0.0, 0.0), 0.0, Color { r: 255, g: 255, b: 255, a: 255 }) };
        return;
    }
    let n = modules.len().max(1) as f32;
    let m = size / n;
    for (row, line) in modules.iter().enumerate() {
        for (col, dark) in line.iter().enumerate() {
            if *dark {
                fill_rect(rect(x + col as f32 * m, y + row as f32 * m, m + 0.3, m + 0.3), INK);
            }
        }
    }
}

/// Opaque inner band covered by the Source card once its entrance animation has
/// settled; underlying elements strictly inside it are invisible.
pub fn occluded_rect(theme: ui::Theme, age: f32) -> Option<raylib_sys::Rectangle> {
    if age < 0.3 {
        return None;
    }
    let radius = if theme == ui::Theme::Play { 22.0 } else { 8.0 };
    Some(rect(W / 2.0 - 290.0, H / 2.0 - 214.0 + radius, 580.0, 404.0 - 2.0 * radius))
}

/// Draws the card; `age` animates it in.
pub fn draw(ctx: &Ctx, src: &Source, modules: &[Vec<bool>], age: f32) {
    let k = ease_out_back((age / 0.3).min(1.0));
    let scrim = fade(INK, 0.45 * (age / 0.2).min(1.0));
    if let Some(occ) = occluded_rect(ctx.theme, age) {
        // Hollow out the scrim behind the opaque card to avoid full-screen overdraw.
        fill_rect(rect(0.0, 0.0, W, occ.y), scrim);
        fill_rect(rect(0.0, occ.y + occ.height, W, H - (occ.y + occ.height)), scrim);
        fill_rect(rect(0.0, occ.y, occ.x, occ.height), scrim);
        fill_rect(rect(occ.x + occ.width, occ.y, W - (occ.x + occ.width), occ.height), scrim);
    } else {
        fill_rect(rect(0.0, 0.0, W, H), scrim);
    }
    with_transform(W / 2.0, H / 2.0, 0.0, k, k, || {
        let (x, y, w, h) = (-290.0, -214.0, 580.0, 404.0);
        let radius = if ctx.theme == ui::Theme::Play { 22.0 } else { 8.0 };
        let header = if ctx.theme == ui::Theme::Play { SUN } else { ctx.theme.accent() };
        panel(rect(x, y, w, h), radius, if ctx.theme == ui::Theme::Play { CREAM } else { ctx.theme.surface() });
        rounded(rect(x, y, w, 52.0), radius, header);
        rounded(rect(x, y + 30.0, w, 22.0), 0.0, header);
        let title_ink = if ctx.theme == ui::Theme::Studio { PAPER } else { INK };
        ctx.fonts.draw(ctx.t(T::SourceTitle), x + 26.0, y + 26.0, 24.0, title_ink, Align::Left);
        let col = 330.0;
        let mut cy = y + 70.0;
        ctx.fonts.draw(ctx.t(src.name), x + 26.0, cy + 14.0, 24.0, ctx.theme.accent(), Align::Left);
        cy += 38.0;
        cy += ctx.fonts.paragraph(ctx.t(src.by), x + 26.0, cy, 15.0, col, ctx.theme.muted(), Align::Left) + 8.0;
        cy += ctx.fonts.paragraph(ctx.t(src.idea), x + 26.0, cy, 16.0, col, ctx.theme.ink(), Align::Left);
        let _ = cy;
        ctx.fonts.paragraph(
            ctx.t(T::SourceCredit),
            x + 26.0,
            y + h - 66.0,
            13.0,
            w - 52.0,
            ctx.theme.muted(),
            Align::Left,
        );
        let qs = 150.0;
        let (qx, qy) = (x + w - 26.0 - qs - 4.0, y + 84.0);
        draw_qr(src.url, modules, qx, qy, qs);
        ctx.fonts.draw(ctx.t(T::SourceScan), qx + qs / 2.0, qy + qs + 28.0, 17.0, ctx.theme.ink(), Align::Center);
        ctx.fonts.paragraph(
            src.short,
            qx + qs / 2.0,
            qy + qs + 40.0,
            13.0,
            qs + 30.0,
            ctx.theme.muted(),
            Align::Center,
        );
    });
    ui::hints(ctx, &[(Btn::B, ctx.t(T::HintClose))]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_link_to_mathpuzzle_and_encode_as_qr() {
        for s in [RULER, POLY, TILING, THREE_COLOR] {
            assert!(s.url.starts_with("https://www.mathpuzzle.com/"));
            let m = qr(s.url);
            assert!(m.len() >= 21 && m.iter().all(|r| r.len() == m.len()));
        }
    }
}
