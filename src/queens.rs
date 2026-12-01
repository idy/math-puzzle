//! Queens, after Ed Pegg Jr.'s "Chessboard Tasks" on MathPuzzle.com.
//!
//! Place queens that cannot capture one another: four on a 4×4 board, then
//! five, six, and the classic eight. The expert boards come from the column:
//! guard every square of the chessboard with only five queens, and place
//! eight peaceful queens with no three of them in a straight line.

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx, Theme};
use raylib_sys::{self as ffi, Color};
use std::sync::OnceLock;

pub const ID: &str = "queens";

pub type Sq = (i32, i32);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goal {
    /// No two queens attack each other.
    Peace,
    /// Every square holds a queen or is attacked by one.
    Cover,
    /// Peaceful, and no three queens on one straight line of any slope.
    NoThree,
}

pub struct Level {
    pub n: i32,
    pub queens: usize,
    pub goal: Goal,
    pub name: T,
    pub rules: T,
    pub win: T,
    pub theme: Theme,
}

pub const LEVELS: [Level; 6] = [
    Level {
        n: 4,
        queens: 4,
        goal: Goal::Peace,
        name: T::Q1Name,
        rules: T::QPeaceRules,
        win: T::Q1Win,
        theme: Theme::Play,
    },
    Level {
        n: 5,
        queens: 5,
        goal: Goal::Peace,
        name: T::Q2Name,
        rules: T::QPeaceRules,
        win: T::Q2Win,
        theme: Theme::Play,
    },
    Level {
        n: 6,
        queens: 6,
        goal: Goal::Peace,
        name: T::Q3Name,
        rules: T::QPeaceRules,
        win: T::Q3Win,
        theme: Theme::Studio,
    },
    Level {
        n: 8,
        queens: 8,
        goal: Goal::Peace,
        name: T::Q4Name,
        rules: T::QPeaceRules,
        win: T::Q4Win,
        theme: Theme::Studio,
    },
    Level {
        n: 8,
        queens: 5,
        goal: Goal::Cover,
        name: T::Q5Name,
        rules: T::QCoverRules,
        win: T::Q5Win,
        theme: Theme::Expert,
    },
    Level {
        n: 8,
        queens: 8,
        goal: Goal::NoThree,
        name: T::Q6Name,
        rules: T::QLineRules,
        win: T::Q6Win,
        theme: Theme::Expert,
    },
];

pub fn describe(ctx: &Ctx, level: usize) -> String {
    let l = &LEVELS[level];
    fill(ctx.t(l.rules), &[("q", l.queens.to_string()), ("n", l.n.to_string())])
}

pub fn attacks(a: Sq, b: Sq) -> bool {
    a != b && (a.0 == b.0 || a.1 == b.1 || (a.0 - b.0).abs() == (a.1 - b.1).abs())
}

pub fn conflicts(queens: &[Sq]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for i in 0..queens.len() {
        for j in i + 1..queens.len() {
            if attacks(queens[i], queens[j]) {
                out.push((i, j));
            }
        }
    }
    out
}

/// Triples of queens on one straight line, each as its two outer queens.
pub fn lines_of_three(queens: &[Sq]) -> Vec<(Sq, Sq)> {
    let mut out = Vec::new();
    for i in 0..queens.len() {
        for j in i + 1..queens.len() {
            for k in j + 1..queens.len() {
                let (a, b, c) = (queens[i], queens[j], queens[k]);
                if (b.0 - a.0) * (c.1 - a.1) == (c.0 - a.0) * (b.1 - a.1) {
                    let mut three = [a, b, c];
                    three.sort();
                    out.push((three[0], three[2]));
                }
            }
        }
    }
    out
}

fn reach(n: i32, q: Sq) -> u64 {
    let mut mask = 0u64;
    for y in 0..n {
        for x in 0..n {
            if (x, y) == q || attacks(q, (x, y)) {
                mask |= 1 << (y * n + x);
            }
        }
    }
    mask
}

pub fn covered(n: i32, queens: &[Sq]) -> u64 {
    queens.iter().fold(0, |m, &q| m | reach(n, q))
}

fn full(n: i32) -> u64 {
    if n * n == 64 {
        u64::MAX
    } else {
        (1u64 << (n * n)) - 1
    }
}

pub fn solved(l: &Level, queens: &[Sq]) -> bool {
    queens.len() == l.queens
        && match l.goal {
            Goal::Peace => conflicts(queens).is_empty(),
            Goal::NoThree => conflicts(queens).is_empty() && lines_of_three(queens).is_empty(),
            Goal::Cover => covered(l.n, queens) == full(l.n),
        }
}

/// Every peaceful arrangement of n queens on an n×n board, row by row.
pub fn peaceful(n: i32) -> Vec<Vec<Sq>> {
    fn go(n: i32, row: i32, cur: &mut Vec<Sq>, out: &mut Vec<Vec<Sq>>) {
        if row == n {
            out.push(cur.clone());
            return;
        }
        for x in 0..n {
            if cur.iter().all(|&q| !attacks(q, (x, row))) {
                cur.push((x, row));
                go(n, row + 1, cur, out);
                cur.pop();
            }
        }
    }
    let mut out = Vec::new();
    go(n, 0, &mut Vec::new(), &mut out);
    out
}

fn level_solutions(level: usize) -> &'static [Vec<Sq>] {
    static ALL: [OnceLock<Vec<Vec<Sq>>>; LEVELS.len()] = [const { OnceLock::new() }; LEVELS.len()];
    ALL[level].get_or_init(|| {
        let l = &LEVELS[level];
        match l.goal {
            Goal::Peace => peaceful(l.n),
            Goal::NoThree => peaceful(l.n).into_iter().filter(|s| lines_of_three(s).is_empty()).collect(),
            Goal::Cover => Vec::new(),
        }
    })
}

/// The queens to add to `placed` so that `count` of them guard the board.
fn complete_cover(n: i32, placed: &[Sq], count: usize) -> Option<Vec<Sq>> {
    if placed.is_empty() && n == 8 && count == 5 {
        // One of the 4860 answers; searching from nothing takes too long on
        // the handheld.
        return Some(vec![(0, 0), (1, 0), (5, 1), (0, 4), (4, 5)]);
    }
    let reaches: Vec<u64> = (0..n * n).map(|s| reach(n, (s % n, s / n))).collect();
    let goal = full(n);
    fn go(reaches: &[u64], from: usize, need: usize, have: u64, goal: u64, pick: &mut Vec<usize>) -> bool {
        if need == 0 {
            return have == goal;
        }
        for s in from..reaches.len() {
            pick.push(s);
            if go(reaches, s + 1, need - 1, have | reaches[s], goal, pick) {
                return true;
            }
            pick.pop();
        }
        false
    }
    let need = count.checked_sub(placed.len())?;
    let have = covered(n, placed);
    let mut pick = Vec::new();
    go(&reaches, 0, need, have, goal, &mut pick).then(|| pick.iter().map(|&s| (s as i32 % n, s as i32 / n)).collect())
}

/// The next step towards a solution: a square and whether to place (true)
/// or remove (false) a queen there.
pub fn hint(level: usize, queens: &[Sq], cursor: Sq) -> Option<(Sq, bool)> {
    let l = &LEVELS[level];
    let dist = |q: &Sq| (q.0 - cursor.0).abs() + (q.1 - cursor.1).abs();
    if l.goal == Goal::Cover {
        if queens.len() < l.queens {
            if let Some(add) = complete_cover(l.n, queens, l.queens) {
                return add.into_iter().min_by_key(dist).map(|q| (q, true));
            }
        }
        let removable = queens.iter().filter(|q| {
            let rest: Vec<Sq> = queens.iter().copied().filter(|r| r != *q).collect();
            rest.len() < l.queens && complete_cover(l.n, &rest, l.queens).is_some()
        });
        return removable
            .min_by_key(|q| dist(q))
            .or_else(|| queens.iter().min_by_key(|q| dist(q)))
            .map(|&q| (q, false));
    }
    let best = level_solutions(level).iter().max_by_key(|s| {
        let overlap = s.iter().filter(|q| queens.contains(q)).count();
        (overlap, std::cmp::Reverse(s.iter().map(dist).min().unwrap_or(0)))
    })?;
    let missing = best.iter().filter(|q| !queens.contains(q)).min_by_key(|q| dist(q));
    let extra = queens.iter().filter(|q| !best.contains(q)).min_by_key(|q| dist(q));
    match (extra, missing) {
        (Some(&q), _) if queens.len() >= l.queens || conflicts(queens).iter().any(|_| true) => Some((q, false)),
        (_, Some(&q)) => Some((q, true)),
        (Some(&q), None) => Some((q, false)),
        (None, None) => None,
    }
}

pub struct Scene {
    pub level: usize,
    queens: Vec<Sq>,
    cursor: Sq,
    shown: (f32, f32),
    time: f32,
    toast: Option<(String, f32, Color)>,
    pop: Vec<f32>,
    won: bool,
}

const BOARD: f32 = 336.0;
const BX: f32 = 28.0;
const BY: f32 = 74.0;
const PANEL_X: f32 = 386.0;

fn cell(n: i32) -> f32 {
    (BOARD / n as f32).min(76.0).floor()
}

fn origin(n: i32) -> (f32, f32) {
    let size = cell(n) * n as f32;
    (BX + (BOARD - size) / 2.0, BY + (BOARD - size) / 2.0)
}

impl Scene {
    pub fn new(level: usize) -> Scene {
        let n = LEVELS[level].n;
        let c = (n / 2 - 1, n / 2 - 1);
        Scene {
            level,
            queens: Vec::new(),
            cursor: c,
            shown: (c.0 as f32, c.1 as f32),
            time: 0.0,
            toast: None,
            pop: Vec::new(),
            won: false,
        }
    }

    fn l(&self) -> &'static Level {
        &LEVELS[self.level]
    }

    fn say(&mut self, text: String, color: Color) {
        self.toast = Some((text, 0.0, color));
    }

    pub fn update(&mut self, lang: Lang, input: &Input, dt: f32, out: &mut Vec<Event>) {
        self.time += dt;
        if let Some(t) = &mut self.toast {
            t.1 += dt;
            if t.1 > 2.4 {
                self.toast = None;
            }
        }
        for p in &mut self.pop {
            *p += dt;
        }
        self.shown.0 = approach(self.shown.0, self.cursor.0 as f32, 20.0, dt);
        self.shown.1 = approach(self.shown.1, self.cursor.1 as f32, 20.0, dt);
        if self.won {
            return;
        }
        let n = self.l().n;
        let before = self.cursor;
        if input.left {
            self.cursor.0 = (self.cursor.0 - 1).max(0);
        }
        if input.right {
            self.cursor.0 = (self.cursor.0 + 1).min(n - 1);
        }
        if input.up {
            self.cursor.1 = (self.cursor.1 - 1).max(0);
        }
        if input.down {
            self.cursor.1 = (self.cursor.1 + 1).min(n - 1);
        }
        if self.cursor != before {
            out.push(Event::Sfx(Sfx::Tick));
        }
        if input.a {
            self.toggle(self.cursor, lang, out);
        }
        if input.x {
            if let Some((sq, place)) = hint(self.level, &self.queens, self.cursor) {
                self.cursor = sq;
                out.push(Event::Sfx(Sfx::Chime(4)));
                self.say(tr(lang, if place { T::QueenHintPlace } else { T::QueenHintMove }).to_string(), SKY);
                if place != self.queens.contains(&sq) {
                    self.toggle(sq, lang, out);
                }
            }
        }
    }

    fn toggle(&mut self, sq: Sq, lang: Lang, out: &mut Vec<Event>) {
        let l = self.l();
        if let Some(i) = self.queens.iter().position(|&q| q == sq) {
            self.queens.remove(i);
            self.pop.remove(i);
            out.push(Event::Sfx(Sfx::Boop));
            return;
        }
        if self.queens.len() >= l.queens {
            out.push(Event::Sfx(Sfx::Oops));
            self.say(fill(tr(lang, T::QueenLimit), &[("q", l.queens.to_string())]), CORAL);
            return;
        }
        self.queens.push(sq);
        self.pop.push(0.0);
        let clash = l.goal != Goal::Cover && self.queens.iter().any(|&q| attacks(q, sq));
        let (ox, oy) = origin(l.n);
        let c = cell(l.n);
        if clash {
            out.push(Event::Sfx(Sfx::Oops));
        } else {
            out.push(Event::Sfx(Sfx::Chime(self.queens.len().min(9))));
            out.push(Event::Burst(ox + (sq.0 as f32 + 0.5) * c, oy + (sq.1 as f32 + 0.5) * c, SUN));
        }
        if solved(l, &self.queens) {
            self.won = true;
            out.push(Event::Won(tr(lang, l.win).to_string()));
        } else if self.queens.len() == l.queens {
            let text = match l.goal {
                Goal::Cover => T::QueenUncovered,
                Goal::NoThree if conflicts(&self.queens).is_empty() => T::QueenLine,
                _ => T::QueenClash,
            };
            self.say(tr(lang, text).to_string(), CORAL);
        }
    }

    pub fn draw(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let l = self.l();
        if theme == Theme::Play {
            gradient(rect(0.0, 0.0, W, H), CREAM, PEACH);
        } else {
            ui::workbench(theme);
        }
        ui::header(ctx, ctx.t(l.name), CORAL, Some(&format!("{}/{}", self.queens.len(), l.queens)));
        self.draw_board(ctx);
        self.draw_panel(ctx);
        if let Some((text, age, color)) = &self.toast {
            ui::toast(ctx, text, W / 2.0, 424.0, *age, 2.4, *color);
        }
        ui::hints(
            ctx,
            &[
                (Btn::A, ctx.t(T::HintQueen)),
                (Btn::X, ctx.t(T::HintHint)),
                (Btn::Y, ctx.t(T::HintSource)),
                (Btn::B, ctx.t(T::HintMenu)),
            ],
        );
    }

    fn draw_board(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let l = self.l();
        let n = l.n;
        let c = cell(n);
        let (ox, oy) = origin(n);
        let size = c * n as f32;
        let frame = rect(ox - 10.0, oy - 10.0, size + 20.0, size + 20.0);
        let (light, dark) = match theme {
            Theme::Play => (rgb(0xFFF3DC), rgb(0xF6D39A)),
            Theme::Studio => (rgb(0xF6F8F3), rgb(0xD5E2DA)),
            Theme::Expert => (rgb(0x2B3D55), rgb(0x1D2B3D)),
        };
        if theme == Theme::Play {
            panel(frame, 18.0, WOOD_DARK);
        } else {
            ui::work_panel(frame, theme, false);
        }
        let guard = if l.goal == Goal::Cover { covered(n, &self.queens) } else { 0 };
        let attacked = if theme == Theme::Play && l.goal != Goal::Cover { covered(n, &self.queens) } else { 0 };
        for y in 0..n {
            for x in 0..n {
                let r = rect(ox + x as f32 * c, oy + y as f32 * c, c, c);
                let base = if (x + y) % 2 == 0 { light } else { dark };
                unsafe { ffi::DrawRectangleRec(r, base) };
                let bit = 1u64 << (y * n + x);
                if l.goal == Goal::Cover {
                    if guard & bit != 0 {
                        unsafe { ffi::DrawRectangleRec(r, fade(MINT, 0.32)) };
                    } else {
                        circle(r.x + c / 2.0, r.y + c / 2.0, c * 0.08, fade(CORAL, 0.8));
                    }
                } else if attacked & bit != 0 {
                    unsafe { ffi::DrawRectangleRec(r, fade(CORAL, 0.13)) };
                }
            }
        }
        let centre = |q: Sq| (ox + (q.0 as f32 + 0.5) * c, oy + (q.1 as f32 + 0.5) * c);
        let pairs = if l.goal == Goal::Cover { Vec::new() } else { conflicts(&self.queens) };
        for &(i, j) in &pairs {
            let (a, b) = (centre(self.queens[i]), centre(self.queens[j]));
            stroke(a.0, a.1, b.0, b.1, 4.0, fade(CORAL, 0.75));
        }
        if l.goal == Goal::NoThree {
            for (a, b) in lines_of_three(&self.queens) {
                let (a, b) = (centre(a), centre(b));
                stroke(a.0, a.1, b.0, b.1, 4.0, fade(GRAPE, 0.8));
            }
        }
        let clashing: Vec<usize> = pairs.iter().flat_map(|&(i, j)| [i, j]).collect();
        for (i, &q) in self.queens.iter().enumerate() {
            let (x, y) = centre(q);
            let k = ease_out_back((self.pop.get(i).copied().unwrap_or(9.0) / 0.3).min(1.0));
            let wobble = if clashing.contains(&i) { (ctx.time * 18.0 + i as f32).sin() * 6.0 } else { 0.0 };
            let body = if clashing.contains(&i) {
                CORAL
            } else {
                match theme {
                    Theme::Play => GRAPE,
                    Theme::Studio => rgb(0x276960),
                    Theme::Expert => SUN,
                }
            };
            with_transform(x, y, wobble, k, k, || crown(0.0, 0.0, c * 0.78, body, theme == Theme::Play));
        }
        if !self.won {
            let (cx, cy) = self.shown;
            let pulse = (ctx.time * 6.0).sin() * 1.5;
            let r = rect(ox + cx * c - pulse, oy + cy * c - pulse, c + pulse * 2.0, c + pulse * 2.0);
            let ring = if theme == Theme::Expert { theme.accent() } else { INK };
            rounded_outline(r, if theme == Theme::Play { c * 0.22 } else { 3.0 }, 3.5, ring);
        }
    }

    fn draw_panel(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let l = self.l();
        let area = rect(PANEL_X, 74.0, W - PANEL_X - 18.0, 336.0);
        if theme == Theme::Play {
            panel(area, 18.0, PAPER);
        } else {
            ui::work_panel(area, theme, false);
        }
        let ink = if theme == Theme::Play { INK } else { theme.ink() };
        let muted = if theme == Theme::Play { INK_SOFT } else { theme.muted() };
        let x = area.x + 16.0;
        let w = area.width - 32.0;
        let bottom = ctx.fonts.paragraph(&describe(ctx, self.level), x, area.y + 14.0, 16.0, w, ink, Align::Left);
        let y = bottom.max(area.y + 120.0) + 12.0;
        let per_row = 4;
        let s = 34.0;
        for i in 0..l.queens {
            let (col, row) = (i % per_row, i / per_row);
            let (qx, qy) = (x + 20.0 + col as f32 * (s + 12.0), y + 20.0 + row as f32 * (s + 8.0));
            let on = i < self.queens.len();
            let body = if !on {
                fade(muted, 0.3)
            } else if theme == Theme::Expert {
                SUN
            } else if theme == Theme::Studio {
                rgb(0x276960)
            } else {
                GRAPE
            };
            crown(qx, qy, s, body, theme == Theme::Play && on);
        }
        let rows = l.queens.div_ceil(per_row) as f32;
        let status_y = y + rows * (s + 8.0) + 30.0;
        let (text, good) = match l.goal {
            Goal::Cover => {
                let guard = covered(l.n, &self.queens).count_ones();
                (
                    fill(ctx.t(T::QueenGuarded), &[("k", guard.to_string()), ("n", (l.n * l.n).to_string())]),
                    guard as i32 == l.n * l.n,
                )
            }
            _ => {
                let pairs = conflicts(&self.queens).len();
                let lines = if l.goal == Goal::NoThree { lines_of_three(&self.queens).len() } else { 0 };
                if pairs > 0 {
                    (fill(ctx.t(T::QueenPairs), &[("k", pairs.to_string())]), false)
                } else if lines > 0 {
                    (fill(ctx.t(T::QueenLines), &[("k", lines.to_string())]), false)
                } else {
                    (ctx.t(T::QueenCalm).to_string(), true)
                }
            }
        };
        let color = if good { MINT } else { CORAL };
        rounded(rect(x, status_y - 15.0, w, 30.0), if theme == Theme::Play { 15.0 } else { 4.0 }, fade(color, 0.2));
        ctx.fonts.draw(
            &text,
            x + w / 2.0,
            status_y,
            16.0,
            if good { mix(MINT, INK, 0.35) } else { mix(CORAL, INK, 0.2) },
            Align::Center,
        );
        if theme == Theme::Expert {
            ctx.fonts.draw(&text, x + w / 2.0, status_y, 16.0, color, Align::Center);
        }
    }
}

fn tri(a: ffi::Vector2, b: ffi::Vector2, c: ffi::Vector2, color: Color) {
    // One of the two windings survives back-face culling.
    unsafe {
        ffi::DrawTriangle(a, b, c, color);
        ffi::DrawTriangle(a, c, b, color);
    }
}

/// A queen's crown `s` wide, centred on (x, y).
pub fn crown(x: f32, y: f32, s: f32, body: Color, shadow: bool) {
    const TIPS: [(f32, f32); 3] = [(-0.34, -0.26), (0.0, -0.36), (0.34, -0.26)];
    let draw = |dy: f32, c: Color| {
        let p = |px: f32, py: f32| v(x + px * s, y + py * s + dy);
        let band = 0.06;
        tri(p(-0.34, band), p(-0.02, band), p(TIPS[0].0, TIPS[0].1), c);
        tri(p(-0.22, band), p(0.22, band), p(TIPS[1].0, TIPS[1].1), c);
        tri(p(0.02, band), p(0.34, band), p(TIPS[2].0, TIPS[2].1), c);
        rounded(rect(x - s * 0.34, y + s * 0.02 + dy, s * 0.68, s * 0.22), s * 0.05, c);
    };
    if shadow {
        draw(s * 0.05, fade(INK, 0.18));
    }
    draw(0.0, body);
    for (px, py) in TIPS {
        circle(x + px * s, y + py * s, s * 0.075, body);
        circle(x + px * s, y + py * s, s * 0.04, fade(PAPER, 0.85));
    }
    rounded(rect(x - s * 0.34, y + s * 0.17, s * 0.68, s * 0.035), 0.0, fade(PAPER, 0.35));
    circle(x, y + s * 0.1, s * 0.05, fade(PAPER, 0.85));
}

/// A small board with a peaceful arrangement, for cards and previews.
pub fn art(r: raylib_sys::Rectangle, level: usize) {
    let l = &LEVELS[level.min(LEVELS.len() - 1)];
    let queens: Vec<Sq> = match l.goal {
        Goal::Cover => vec![(0, 0), (1, 0), (5, 1), (0, 4), (4, 5)],
        _ => level_solutions(level).first().cloned().unwrap_or_default(),
    };
    let n = l.n;
    let c = ((r.height - 16.0) / n as f32).min((r.width - 16.0) / n as f32).floor();
    let (ox, oy) = (r.x + (r.width - c * n as f32) / 2.0, r.y + (r.height - c * n as f32) / 2.0);
    for y in 0..n {
        for x in 0..n {
            let color = if (x + y) % 2 == 0 { rgb(0xFFF3DC) } else { rgb(0xF6D39A) };
            unsafe { ffi::DrawRectangleRec(rect(ox + x as f32 * c, oy + y as f32 * c, c, c), color) };
        }
    }
    for q in queens {
        crown(ox + (q.0 as f32 + 0.5) * c, oy + (q.1 as f32 + 0.5) * c, c * 0.8, GRAPE, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_peaceful_queens() {
        assert_eq!(peaceful(4).len(), 2);
        assert_eq!(peaceful(6).len(), 4);
        assert_eq!(peaceful(8).len(), 92);
        assert_eq!(level_solutions(5).len(), 8, "eight queens with no three in line");
    }

    #[test]
    fn the_stored_cover_guards_the_whole_board() {
        let cover = complete_cover(8, &[], 5).unwrap();
        assert!(solved(&LEVELS[4], &cover));
    }

    #[test]
    fn hints_finish_every_level_from_a_bad_start() {
        for (level, l) in LEVELS.iter().enumerate() {
            let mut queens: Vec<Sq> = vec![(0, 0), (1, 1)];
            for _ in 0..30 {
                if solved(l, &queens) {
                    break;
                }
                let (sq, place) = hint(level, &queens, (0, 0)).expect("a hint");
                if place {
                    assert!(!queens.contains(&sq));
                    queens.push(sq);
                } else {
                    queens.retain(|&q| q != sq);
                }
            }
            assert!(solved(l, &queens), "level {level}: {queens:?}");
        }
    }

    #[test]
    fn three_in_line_finds_any_slope() {
        assert_eq!(lines_of_three(&[(0, 0), (1, 2), (2, 4)]).len(), 1);
        assert!(lines_of_three(&[(0, 0), (1, 2), (2, 3)]).is_empty());
    }
}
