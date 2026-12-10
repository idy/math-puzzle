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

pub const COINS: Source = Source {
    name: T::CoinsSourceName,
    by: T::CoinsSourceBy,
    idea: T::CoinsSourceIdea,
    url: "https://www.mathpuzzle.com/coin.html",
    short: "mathpuzzle.com/coin.html",
};

pub const DICE: Source = Source {
    name: T::DiceSourceName,
    by: T::DiceSourceBy,
    idea: T::DiceSourceIdea,
    url: "https://www.mathpuzzle.com/MAA/39-Tournament%20Dice/mathgames_07_11_05.html",
    short: "mathpuzzle.com · Tournament Dice",
};

pub const PACKING: Source = Source {
    name: T::PackingSourceName,
    by: T::PackingSourceBy,
    idea: T::PackingSourceIdea,
    url: "https://www.mathpuzzle.com/MAA/06-Square%20Packing/mathgames_12_01_03.html",
    short: "mathpuzzle.com · Square Packing",
};

pub const ROLLING: Source = Source {
    name: T::RollingSourceName,
    by: T::RollingSourceBy,
    idea: T::RollingSourceIdea,
    url: "https://www.mathpuzzle.com/MAA/05-Multi-state%20Mazes/mathgames_11_24_03.html",
    short: "mathpuzzle.com · Multi-state Mazes",
};

pub const SLIDING: Source = Source {
    name: T::SlidingSourceName,
    by: T::SlidingSourceBy,
    idea: T::SlidingSourceIdea,
    url: "https://www.mathpuzzle.com/MAA/31-Sliding%20Block%20Puzzles/mathgames_12_13_04.html",
    short: "mathpuzzle.com · Sliding-block Puzzles",
};

pub const KOBON: Source = Source {
    name: T::KobonSourceName,
    by: T::KobonSourceBy,
    idea: T::KobonSourceIdea,
    url: "https://www.mathpuzzle.com/MAA/45-Kobon/mathgames_02_08_06.html",
    short: "mathpuzzle.com · Kobon Triangles",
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

/// The card in its own coordinates, centred on the canvas: (x, y, w, h).
const CARD: (f32, f32, f32, f32) = (-290.0, -214.0, 580.0, 404.0);

fn radius(theme: ui::Theme) -> f32 {
    if theme == ui::Theme::Play {
        22.0
    } else {
        8.0
    }
}

/// How large the card is `age` seconds after it opens: it pops in over 0.3 s.
fn scale(age: f32) -> f32 {
    ease_out_back((age / 0.3).min(1.0))
}

/// What the opaque card hides of the screen beneath it, from its first
/// frames as it pops in, so that screen can skip drawing what cannot show.
pub fn cover(theme: ui::Theme, age: f32) -> Option<ui::Cover> {
    let k = scale(age);
    if k <= 0.05 {
        return None;
    }
    let (x, y, w, h) = CARD;
    Some(ui::Cover::rounded(rect(W / 2.0 + x * k, H / 2.0 + y * k, w * k, h * k), radius(theme) * k))
}

/// Draws the card; `age` animates it in.
pub fn draw(ctx: &Ctx, src: &Source, modules: &[Vec<bool>], age: f32) {
    let k = scale(age);
    let scrim = fade(INK, 0.45 * (age / 0.2).min(1.0));
    if let Some(occ) = cover(ctx.theme, age).map(|cover| cover.wide) {
        // Hollow out the scrim behind the opaque card to avoid full-screen overdraw.
        fill_rect(rect(0.0, 0.0, W, occ.y), scrim);
        fill_rect(rect(0.0, occ.y + occ.height, W, H - (occ.y + occ.height)), scrim);
        fill_rect(rect(0.0, occ.y, occ.x, occ.height), scrim);
        fill_rect(rect(occ.x + occ.width, occ.y, W - (occ.x + occ.width), occ.height), scrim);
    } else {
        fill_rect(rect(0.0, 0.0, W, H), scrim);
    }
    // The frame Y is pressed the card has no size yet.
    if k <= 0.001 {
        ui::hints(ctx, &[(Btn::B, ctx.t(T::HintClose))]);
        return;
    }
    with_transform(W / 2.0, H / 2.0, 0.0, k, k, || {
        let (x, y, w, h) = CARD;
        let radius = radius(ctx.theme);
        let header = if ctx.theme == ui::Theme::Play { SUN } else { ctx.theme.accent() };
        panel(rect(x, y, w, h), radius, if ctx.theme == ui::Theme::Play { CREAM } else { ctx.theme.surface() });
        rounded(rect(x, y, w, 52.0), radius, header);
        rounded(rect(x, y + 30.0, w, 22.0), 0.0, header);
        let qs = 150.0;
        let (qx, qy) = (x + w - 26.0 - qs - 4.0, y + 84.0);
        draw_qr(src.url, modules, qx, qy, qs);
        // Under half its size, in the first two frames of the pop-in, the
        // card's text is too small to read but would cost as many vertices
        // as the screen beneath; it comes in with the next frame.
        if k < 0.5 {
            return;
        }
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
        for s in [RULER, POLY, TILING, THREE_COLOR, COINS, DICE, PACKING, ROLLING, SLIDING, KOBON] {
            assert!(s.url.starts_with("https://www.mathpuzzle.com/"));
            let m = qr(s.url);
            assert!(m.len() >= 21 && m.iter().all(|r| r.len() == m.len()));
        }
    }
}
