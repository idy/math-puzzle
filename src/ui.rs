//! Pieces every screen shares: the drawing context, the button hint bar at
//! the bottom, the title strip at the top and the speech bubble.

use crate::gfx::{self, *};
use crate::i18n::{self, Lang, T};
use crate::text::{Align, Fonts};
use raylib_sys::Color;

pub struct Ctx<'a> {
    pub fonts: &'a Fonts,
    pub lang: Lang,
    pub swap_ab: bool,
    pub time: f32,
    /// False under an overlay card, which shows its own hints instead.
    pub show_hints: bool,
    pub theme: Theme,
    /// Where an opaque overlay card hides the screen; items wholly inside
    /// are skipped.
    pub occluded: Option<Cover>,
}

/// The part of the screen an opaque rounded card hides: everything inside
/// its rectangle except the four corner squares its radius rounds off,
/// which is the union of a wide band and a tall band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover {
    pub wide: raylib_sys::Rectangle,
    pub tall: raylib_sys::Rectangle,
}

impl Cover {
    /// The cover of a card `r` with corner `radius`, kept 1 unit inside its
    /// antialiased edge.
    pub fn rounded(r: raylib_sys::Rectangle, radius: f32) -> Cover {
        let r = rect(r.x + 1.0, r.y + 1.0, r.width - 2.0, r.height - 2.0);
        Cover {
            wide: rect(r.x, r.y + radius, r.width, r.height - 2.0 * radius),
            tall: rect(r.x + radius, r.y, r.width - 2.0 * radius, r.height),
        }
    }

    pub fn hides(&self, r: raylib_sys::Rectangle) -> bool {
        let inside = |o: raylib_sys::Rectangle| {
            o.width > 0.0
                && o.height > 0.0
                && r.x >= o.x
                && r.y >= o.y
                && r.x + r.width <= o.x + o.width
                && r.y + r.height <= o.y + o.height
        };
        inside(self.wide) || inside(self.tall)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Play,
    Studio,
    Expert,
}

impl Theme {
    pub fn bg(self) -> Color {
        match self {
            Self::Play => CREAM,
            Self::Studio => rgb(0xE5EBE7),
            Self::Expert => rgb(0x101A28),
        }
    }

    pub fn surface(self) -> Color {
        match self {
            Self::Play => PAPER,
            Self::Studio => rgb(0xF9FAF6),
            Self::Expert => rgb(0x202F42),
        }
    }

    pub fn ink(self) -> Color {
        if self == Self::Expert {
            rgb(0xEDF4F9)
        } else {
            rgb(0x203837)
        }
    }

    pub fn muted(self) -> Color {
        if self == Self::Expert {
            rgb(0xAEC0D3)
        } else {
            rgb(0x486460)
        }
    }

    pub fn accent(self) -> Color {
        if self == Self::Expert {
            rgb(0x8DE6CF)
        } else {
            rgb(0x276960)
        }
    }

    pub fn label(self) -> T {
        match self {
            Self::Play => T::TierPlay,
            Self::Studio => T::TierStudio,
            Self::Expert => T::TierExpert,
        }
    }
}

pub fn workbench(theme: Theme) {
    let grid = fade(theme.muted(), if theme == Theme::Expert { 0.17 } else { 0.10 });
    grid_backdrop(theme.bg(), grid, 20.0);
}

pub fn work_panel(area: raylib_sys::Rectangle, theme: Theme, focused: bool) {
    rounded(area, 8.0, theme.surface());
    let border = if focused { theme.accent() } else { fade(theme.muted(), 0.40) };
    rounded_outline(area, 8.0, if focused { 2.0 } else { 1.0 }, border);
}

impl Ctx<'_> {
    pub fn t(&self, t: T) -> &'static str {
        i18n::tr(self.lang, t)
    }

    pub fn occludes(&self, r: raylib_sys::Rectangle) -> bool {
        self.occluded.is_some_and(|cover| cover.hides(r))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Btn {
    A,
    B,
    X,
    Y,
    L,
    R,
    Start,
    Dpad,
}

fn badge_spec(ctx: &Ctx, b: Btn) -> (&'static str, Color, f32) {
    let (label, c) = match (b, ctx.swap_ab) {
        (Btn::A, false) | (Btn::B, true) => ("A", CORAL),
        (Btn::A, true) | (Btn::B, false) => ("B", SUN),
        (Btn::X, _) => ("X", SKY),
        (Btn::Y, _) => ("Y", MINT),
        (Btn::L, _) => ("L", SKY),
        (Btn::R, _) => ("R", GRAPE),
        (Btn::Start, _) => ("START", INK_SOFT),
        (Btn::Dpad, _) => ("", INK_SOFT),
    };
    let w = if b == Btn::Start { ctx.fonts.width(label, 13.0) + 14.0 } else { 20.0 };
    (label, c, w)
}

fn draw_badge_shape(ctx: &Ctx, b: Btn, x: f32, y: f32, w: f32, c: Color) {
    match b {
        Btn::Start => rounded(rect(x, y - 10.0, w, 20.0), 10.0, c),
        Btn::Dpad => {
            let (cx, cy) = (x + 10.0, y);
            rounded(rect(cx - 3.5, cy - 10.0, 7.0, 20.0), 2.5, c);
            rounded(rect(cx - 10.0, cy - 3.5, 20.0, 7.0), 2.5, c);
        }
        _ => {
            if ctx.theme == Theme::Play {
                circle(x + 10.0, y, 10.0, c);
            } else {
                rounded(rect(x, y - 10.0, 20.0, 20.0), 4.0, c);
            }
        }
    }
}

/// The row of button hints along the bottom edge, centred.
pub fn hints(ctx: &Ctx, items: &[(Btn, &str)]) {
    if !ctx.show_hints {
        return;
    }
    let size = if items.len() > 5 { 13.0 } else { 15.0 };
    let gap = if ctx.theme == Theme::Play { 18.0 } else { 12.0 };
    let total = items
        .iter()
        .map(|(button, text)| {
            let (_, _, width) = badge_spec(ctx, *button);
            width + 6.0 + ctx.fonts.width(text, size)
        })
        .sum::<f32>()
        + gap * items.len().saturating_sub(1) as f32;
    let y = H - 22.0;
    let area = rect((W - total) / 2.0 - 14.0, y - 15.0, total + 28.0, 30.0);
    if ctx.theme == Theme::Play {
        rounded(area, 15.0, fade(PAPER, 0.85));
    } else {
        work_panel(area, ctx.theme, false);
    }
    // Pass 1: all badge shapes in the ShapeAtlas batch.
    let mut x = (W - total) / 2.0;
    for (b, s) in items {
        let (_, c, w) = badge_spec(ctx, *b);
        draw_badge_shape(ctx, *b, x, y, w, c);
        x += w + 6.0 + ctx.fonts.width(s, size) + gap;
    }
    // Pass 2: all badge letters and hint labels.
    let text_ink = if ctx.theme == Theme::Play { INK } else { ctx.theme.ink() };
    let badge_ink = if ctx.theme == Theme::Play { PAPER } else { INK };
    let mut x = (W - total) / 2.0;
    for (b, s) in items {
        let (label, _, w) = badge_spec(ctx, *b);
        match b {
            Btn::Start => ctx.fonts.draw(label, x + w / 2.0, y, 13.0, PAPER, Align::Center),
            Btn::Dpad => {}
            _ => ctx.fonts.draw(label, x + 10.0, y, 15.0, badge_ink, Align::Center),
        }
        x += w + 6.0;
        ctx.fonts.draw(s, x, y, size, text_ink, Align::Left);
        x += ctx.fonts.width(s, size) + gap;
    }
}

/// The title strip: a coloured tab with the screen's name, and an optional
/// right-hand note such as a score.
pub fn header(ctx: &Ctx, title: &str, color: Color, note: Option<&str>) {
    if ctx.theme != Theme::Play {
        rounded(rect(0.0, 0.0, W, 56.0), 0.0, ctx.theme.surface());
        line(0.0, 56.0, W, 56.0, 1.0, fade(ctx.theme.muted(), 0.45));
        rounded(rect(20.0, 15.0, 3.0, 26.0), 1.0, ctx.theme.accent());
        ctx.fonts.draw(title, 32.0, 28.0, 25.0, ctx.theme.ink(), Align::Left);
        if let Some(note) = note {
            ctx.fonts.draw(note, W - 22.0, 28.0, 19.0, ctx.theme.accent(), Align::Right);
        }
        return;
    }
    let w = ctx.fonts.width(title, 24.0) + 40.0;
    panel(rect(18.0, 14.0, w, 42.0), 21.0, color);
    ctx.fonts.draw(title, 38.0, 35.0, 24.0, PAPER, Align::Left);
    if let Some(note) = note {
        let nw = ctx.fonts.width(note, 20.0) + 52.0;
        panel(rect(W - 18.0 - nw, 14.0, nw, 42.0), 21.0, PAPER);
        star(W - 18.0 - nw + 24.0, 35.0, 11.0, SUN);
        ctx.fonts.draw(note, W - 18.0 - nw + 40.0, 35.0, 20.0, INK, Align::Left);
    }
}

/// A rounded speech bubble across the canvas at `y`, with the text wrapped
/// inside. Returns its height.
pub fn bubble(ctx: &Ctx, text: &str, y: f32, accent: Color) -> f32 {
    let size = 17.0;
    let pad = 8.0;
    let lines = ctx.fonts.lines(text, size, W - 120.0);
    let h = lines.len() as f32 * Fonts::lead(size) + pad * 2.0;
    let area = rect(30.0, y, W - 60.0, h);
    if ctx.occludes(area) {
        return h;
    }
    if ctx.theme == Theme::Play {
        panel(area, 16.0, PAPER);
        rounded(rect(30.0, y, 8.0, h), 4.0, accent);
    } else {
        work_panel(area, ctx.theme, false);
    }
    ctx.fonts.draw_lines(&lines, 54.0, y + pad, size, ctx.theme.ink(), Align::Left);
    h
}

/// A transient note that pops in: grows with a little overshoot, then
/// fades away over its last 0.4 seconds.
pub fn toast(ctx: &Ctx, text: &str, x: f32, y: f32, age: f32, life: f32, color: Color) {
    let grow = gfx::ease_out_back((age / 0.25).min(1.0));
    let alpha = ((life - age) / 0.4).clamp(0.0, 1.0);
    let size = 19.0;
    let w = ctx.fonts.width(text, size) + 32.0;
    let h = 36.0;
    gfx::with_transform(x, y, 0.0, grow, grow, || {
        rounded(rect(-w / 2.0, -h / 2.0 + 3.0, w, h), h / 2.0, fade(INK, 0.15 * alpha));
        rounded(rect(-w / 2.0, -h / 2.0, w, h), h / 2.0, fade(color, alpha));
        ctx.fonts.draw(text, 0.0, 0.0, size, fade(PAPER, alpha), Align::Center);
    });
}
