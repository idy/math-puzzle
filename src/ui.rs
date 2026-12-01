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
}

impl Ctx<'_> {
    pub fn t(&self, t: T) -> &'static str {
        i18n::tr(self.lang, t)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Btn {
    A,
    B,
    X,
    Y,
    Start,
    Dpad,
}

fn badge(ctx: &Ctx, b: Btn, x: f32, y: f32) -> f32 {
    let (label, c) = match (b, ctx.swap_ab) {
        (Btn::A, false) | (Btn::B, true) => ("A", CORAL),
        (Btn::A, true) | (Btn::B, false) => ("B", SUN),
        (Btn::X, _) => ("X", SKY),
        (Btn::Y, _) => ("Y", MINT),
        (Btn::Start, _) => ("START", INK_SOFT),
        (Btn::Dpad, _) => ("", INK_SOFT),
    };
    match b {
        Btn::Start => {
            let w = ctx.fonts.width(label, 13.0) + 14.0;
            rounded(rect(x, y - 10.0, w, 20.0), 10.0, c);
            ctx.fonts.draw(label, x + w / 2.0, y - 8.0, 13.0, PAPER, Align::Center);
            w
        }
        Btn::Dpad => {
            let (cx, cy) = (x + 10.0, y);
            rounded(rect(cx - 3.5, cy - 10.0, 7.0, 20.0), 2.5, c);
            rounded(rect(cx - 10.0, cy - 3.5, 20.0, 7.0), 2.5, c);
            20.0
        }
        _ => {
            circle(x + 10.0, y, 10.0, c);
            ctx.fonts.draw(label, x + 10.0, y - 8.0, 15.0, PAPER, Align::Center);
            20.0
        }
    }
}

/// The row of button hints along the bottom edge, centred.
pub fn hints(ctx: &Ctx, items: &[(Btn, &str)]) {
    if !ctx.show_hints {
        return;
    }
    let size = 15.0;
    let gap = 18.0;
    let total: f32 = items.iter().map(|(_, s)| 20.0 + 6.0 + ctx.fonts.width(s, size)).sum::<f32>()
        + gap * (items.len() as f32 - 1.0);
    let total = total + if items.iter().any(|(b, _)| *b == Btn::Start) { 30.0 } else { 0.0 };
    let y = H - 22.0;
    rounded(rect((W - total) / 2.0 - 14.0, y - 15.0, total + 28.0, 30.0), 15.0, fade(PAPER, 0.85));
    let mut x = (W - total) / 2.0;
    for (b, s) in items {
        x += badge(ctx, *b, x, y) + 6.0;
        ctx.fonts.draw(s, x, y - 9.0, size, INK, Align::Left);
        x += ctx.fonts.width(s, size) + gap;
    }
}

/// The title strip: a coloured tab with the screen's name, and an optional
/// right-hand note such as a score.
pub fn header(ctx: &Ctx, title: &str, color: Color, note: Option<&str>) {
    let w = ctx.fonts.width(title, 24.0) + 40.0;
    panel(rect(18.0, 14.0, w, 42.0), 21.0, color);
    ctx.fonts.draw(title, 38.0, 22.0, 24.0, PAPER, Align::Left);
    if let Some(note) = note {
        let nw = ctx.fonts.width(note, 20.0) + 52.0;
        panel(rect(W - 18.0 - nw, 14.0, nw, 42.0), 21.0, PAPER);
        star(W - 18.0 - nw + 24.0, 35.0, 11.0, SUN);
        ctx.fonts.draw(note, W - 18.0 - nw + 40.0, 24.0, 20.0, INK, Align::Left);
    }
}

/// A rounded speech bubble across the canvas at `y`, with the text wrapped
/// inside. Returns its height.
pub fn bubble(ctx: &Ctx, text: &str, y: f32, accent: Color) -> f32 {
    let size = 17.0;
    let lines = ctx.fonts.lines(text, size, W - 120.0);
    let h = lines.len() as f32 * size * 1.42 + 18.0;
    panel(rect(30.0, y, W - 60.0, h), 16.0, PAPER);
    rounded(rect(30.0, y, 8.0, h), 4.0, accent);
    for (i, l) in lines.iter().enumerate() {
        ctx.fonts.draw(l, 54.0, y + 10.0 + i as f32 * size * 1.42, size, INK, Align::Left);
    }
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
        ctx.fonts.draw(text, 0.0, -h / 2.0 + 7.0, size, fade(PAPER, alpha), Align::Center);
    });
}
