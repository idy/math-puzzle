//! Kobon Triangles, adapted from Ed Pegg Jr.'s "Math Games: Kobon Triangles"
//! on MathPuzzle.com (2006).
//!
//! Arrange n straight lines on a board to enclose as many non-overlapping
//! triangles as possible. Every elementary triangular face strictly inside the
//! board with a visible inradius fills with stained-glass colour in real time.
//! Levels use 3, 4, 5, 6, 7 and 9 lines (targets 1, 2, 5, 7, 11 and 21), each
//! verified to have a simple (no triple intersections), open-neighbourhood
//! solution on the exact handheld grid (STEP = 0.025, TURN = 2°).

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx, Theme};
use raylib_sys::{Color, Rectangle};

pub const ID: &str = "kobon";

pub const STEP: f64 = 0.025;
pub const TURN: f64 = 2.0;
const HANDLE_LIMIT: f64 = 0.85;
const BOUND: f64 = 0.96;
const MIN_INRADIUS: f64 = 0.008;
const EPS: f64 = 1e-9;

pub struct Level {
    pub name: T,
    pub rules: T,
    pub win: T,
    pub theme: Theme,
    pub lines: usize,
    pub target: usize,
    pub upper: usize,
}

pub const LEVELS: [Level; 6] = [
    Level {
        name: T::Kobon1,
        rules: T::Kobon1Rules,
        win: T::Kobon1Win,
        theme: Theme::Play,
        lines: 3,
        target: 1,
        upper: 1,
    },
    Level {
        name: T::Kobon2,
        rules: T::Kobon2Rules,
        win: T::Kobon2Win,
        theme: Theme::Play,
        lines: 4,
        target: 2,
        upper: 2,
    },
    Level {
        name: T::Kobon3,
        rules: T::Kobon3Rules,
        win: T::Kobon3Win,
        theme: Theme::Play,
        lines: 5,
        target: 5,
        upper: 5,
    },
    Level {
        name: T::Kobon4,
        rules: T::Kobon4Rules,
        win: T::Kobon4Win,
        theme: Theme::Studio,
        lines: 6,
        target: 7,
        upper: 8,
    },
    Level {
        name: T::Kobon5,
        rules: T::Kobon5Rules,
        win: T::Kobon5Win,
        theme: Theme::Studio,
        lines: 7,
        target: 11,
        upper: 11,
    },
    Level {
        name: T::Kobon6,
        rules: T::Kobon6Rules,
        win: T::Kobon6Win,
        theme: Theme::Expert,
        lines: 9,
        target: 21,
        upper: 21,
    },
];

/// An infinite line anchored at `(x, y)` in board coordinates `[-1, 1]^2` with
/// direction angle `deg` in `[0, 180)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub x: f64,
    pub y: f64,
    pub deg: f64,
}

impl Line {
    pub const fn at(x: f64, y: f64, deg: f64) -> Line {
        Line { x, y, deg }
    }

    /// Unit normal equation `a*X + b*Y + c = 0`.
    fn eq(&self) -> (f64, f64, f64) {
        let (sin, cos) = self.deg.to_radians().sin_cos();
        let (a, b) = (-sin, cos);
        (a, b, -(a * self.x + b * self.y))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Tri {
    pub pts: [(f64, f64); 3],
    #[cfg_attr(not(test), allow(dead_code))]
    pub inradius: f64,
}

#[derive(Default)]
pub struct Eval {
    pub triangles: Vec<Tri>,
    pub overlap: bool,
}

fn intersect(l1: (f64, f64, f64), l2: (f64, f64, f64)) -> Option<(f64, f64)> {
    let det = l1.0 * l2.1 - l2.0 * l1.1;
    if det.abs() < 1e-9 {
        return None;
    }
    Some(((l1.1 * l2.2 - l2.1 * l1.2) / det, (l1.2 * l2.0 - l2.2 * l1.0) / det))
}

/// Finds every elementary (non-overlapping) triangular face of `lines` whose
/// three vertices lie inside `[-BOUND, BOUND]^2` and whose inradius reaches
/// `MIN_INRADIUS`. Rejects arrangements with two coincident lines.
pub fn evaluate(lines: &[Line]) -> Eval {
    let eqs: Vec<(f64, f64, f64)> = lines.iter().map(Line::eq).collect();
    let n = eqs.len();
    for i in 0..n {
        let (a1, b1, c1) = eqs[i];
        for &(a2, b2, c2) in &eqs[i + 1..] {
            if (a1 * b2 - a2 * b1).abs() < 0.0087 {
                let dot = a1 * a2 + b1 * b2;
                let dist = if dot > 0.0 { (c1 - c2).abs() } else { (c1 + c2).abs() };
                if dist < 0.01 {
                    return Eval { triangles: Vec::new(), overlap: true };
                }
            }
        }
    }

    let mut pts = vec![vec![None; n]; n];
    for i in 0..n {
        for j in (i + 1)..n {
            if let Some(p) = intersect(eqs[i], eqs[j]) {
                if p.0.abs() <= BOUND && p.1.abs() <= BOUND {
                    pts[i][j] = Some(p);
                    pts[j][i] = Some(p);
                }
            }
        }
    }

    let mut triangles = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let Some(pij) = pts[i][j] else { continue };
            for k in (j + 1)..n {
                let (Some(pjk), Some(pki)) = (pts[j][k], pts[k][i]) else { continue };
                let area = 0.5 * ((pjk.0 - pij.0) * (pki.1 - pij.1) - (pki.0 - pij.0) * (pjk.1 - pij.1)).abs();
                let perim = (pjk.0 - pij.0).hypot(pjk.1 - pij.1)
                    + (pki.0 - pjk.0).hypot(pki.1 - pjk.1)
                    + (pij.0 - pki.0).hypot(pij.1 - pki.1);
                if perim < 1e-8 {
                    continue;
                }
                let inradius = 2.0 * area / perim;
                if inradius < MIN_INRADIUS {
                    continue;
                }
                let mut cut = false;
                for (m, &(a, b, c)) in eqs.iter().enumerate() {
                    if m == i || m == j || m == k {
                        continue;
                    }
                    let d1 = a * pij.0 + b * pij.1 + c;
                    let d2 = a * pjk.0 + b * pjk.1 + c;
                    let d3 = a * pki.0 + b * pki.1 + c;
                    if d1.min(d2).min(d3) < -EPS && d1.max(d2).max(d3) > EPS {
                        cut = true;
                        break;
                    }
                }
                if !cut {
                    triangles.push(Tri { pts: [pij, pjk, pki], inradius });
                }
            }
        }
    }
    Eval { triangles, overlap: false }
}

/// Verified simple reference arrangement for `level`, quantized to `(STEP, TURN)`.
pub fn reference(level: usize) -> Vec<Line> {
    let raw: &[(f64, f64, f64)] = match level {
        0 => &[(0.0, 0.275, 0.0), (-0.25, -0.15, 120.0), (0.25, -0.15, 60.0)],
        1 => &[(0.0, 0.0, 32.0), (0.0, 0.0, 148.0), (-0.45, 0.0, 90.0), (0.45, 0.0, 90.0)],
        2 => &[(0.0, 0.25, 0.0), (-0.25, 0.075, 72.0), (-0.15, -0.2, 144.0), (0.15, -0.2, 36.0), (0.25, 0.075, 108.0)],
        3 => &[
            (0.0, 0.1, 0.0),
            (-0.075, -0.05, 120.0),
            (0.075, -0.05, 60.0),
            (-0.175, 0.25, 34.0),
            (-0.125, -0.275, 154.0),
            (0.3, 0.025, 94.0),
        ],
        4 => &[
            (0.0, -0.325, 0.0),
            (0.225, 0.175, 126.0),
            (-0.225, 0.175, 54.0),
            (-0.125, -0.025, 100.0),
            (0.125, -0.025, 80.0),
            (-0.15, 0.05, 144.0),
            (0.15, 0.05, 36.0),
        ],
        _ => &[
            (0.1, -0.55, 90.0),
            (0.425, 0.35, 30.0),
            (0.425, -0.35, 150.0),
            (-0.2, 0.7, 126.0),
            (-0.45, -0.35, 66.0),
            (-0.7, -0.325, 6.0),
            (0.55, -0.05, 164.0),
            (-0.2, 0.375, 104.0),
            (-0.575, -0.7, 44.0),
        ],
    };
    raw.iter().map(|&(x, y, deg)| Line::at(x, y, deg)).collect()
}

/// Evenly spaced parallel starting lines (guaranteed 0 triangles), quantized to `STEP`.
pub fn start(n: usize) -> Vec<Line> {
    (0..n)
        .map(|i| {
            let y = ((-0.60 + 1.20 * i as f64 / (n - 1) as f64) / STEP).round() * STEP;
            let x = ((-0.35 + 0.70 * ((i % 3) as f64 / 2.0)) / STEP).round() * STEP;
            Line::at(x, y, 0.0)
        })
        .collect()
}

/// Clips infinite line `l` to the square `[-limit, limit]^2` using Liang–Barsky.
fn clip_line(l: &Line, limit: f64) -> Option<((f64, f64), (f64, f64))> {
    let (sin, cos) = l.deg.to_radians().sin_cos();
    let (dx, dy) = (cos, sin);
    let mut t0 = -10.0_f64;
    let mut t1 = 10.0_f64;
    let checks = [(-dx, l.x + limit), (dx, limit - l.x), (-dy, l.y + limit), (dy, limit - l.y)];
    for (p, q) in checks {
        if p.abs() < 1e-12 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
            if t0 > t1 {
                return None;
            }
        }
    }
    Some(((l.x + t0 * dx, l.y + t0 * dy), (l.x + t1 * dx, l.y + t1 * dy)))
}

pub struct Scene {
    pub level: usize,
    pub lines: Vec<Line>,
    pub sel: usize,
    pub held: Option<Line>,
    pub eval: Eval,
    best_seen: usize,
    pub ghosts: usize,
    toast: Option<(String, f32, Color)>,
    pub won: bool,
    time: f32,
}

impl Scene {
    pub fn new(level: usize) -> Scene {
        let lines = start(LEVELS[level].lines);
        let eval = evaluate(&lines);
        Scene { level, lines, sel: 0, held: None, eval, best_seen: 0, ghosts: 0, toast: None, won: false, time: 0.0 }
    }

    fn l(&self) -> &'static Level {
        &LEVELS[self.level]
    }

    /// B snaps a held line back to where it was picked up.
    pub fn cancel(&mut self) -> bool {
        match self.held.take() {
            Some(before) => {
                self.lines[self.sel] = before;
                self.eval = evaluate(&self.lines);
                true
            }
            None => false,
        }
    }

    /// Sets all lines to the verified reference solution, for screenshots.
    pub fn show_reference(&mut self) {
        self.lines = reference(self.level);
        self.sel = 0;
        self.held = None;
        self.eval = evaluate(&self.lines);
        self.best_seen = self.eval.triangles.len();
    }

    fn nearest(&self, dx: f64, dy: f64) -> Option<usize> {
        let here = self.lines[self.sel];
        let pick = |min_cos: f64| {
            (0..self.lines.len())
                .filter(|&j| j != self.sel)
                .filter_map(|j| {
                    let (ox, oy) = (self.lines[j].x - here.x, self.lines[j].y - here.y);
                    let dist = ox.hypot(oy);
                    let along = ox * dx + oy * dy;
                    (along > min_cos * dist && dist > 1e-6).then_some((j, dist))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(j, _)| j)
        };
        pick(0.45).or_else(|| pick(0.05))
    }

    fn board_rect() -> Rectangle {
        rect(42.0, 118.0, 300.0, 300.0)
    }

    fn recompute(&mut self, lang: Lang, out: &mut Vec<Event>) {
        let prev = self.eval.triangles.len();
        self.eval = evaluate(&self.lines);
        if self.eval.overlap {
            self.toast = Some((tr(lang, T::KobonOverlap).to_string(), 0.0, CORAL));
            out.push(Event::Sfx(Sfx::Oops));
            return;
        }
        let now = self.eval.triangles.len();
        if now > self.best_seen {
            self.best_seen = now;
            let step = (now.min(7)).saturating_sub(1);
            out.push(Event::Sfx(Sfx::Chime(step)));
        } else if now != prev {
            out.push(Event::Sfx(Sfx::Tick));
        }
    }

    pub fn update(&mut self, lang: Lang, input: &Input, dt: f32, out: &mut Vec<Event>) {
        self.time += dt;
        if let Some(t) = &mut self.toast {
            t.1 += dt;
            if t.1 > 2.6 {
                self.toast = None;
            }
        }
        if self.won {
            return;
        }

        if input.x {
            let n = self.lines.len();
            self.ghosts = (self.ghosts + 1).min(n);
            out.push(Event::Sfx(Sfx::Chime(4)));
            self.toast = Some((tr(lang, T::KobonHintShown).to_string(), 0.0, SKY));
        }

        let dirs = [(input.left, -1.0, 0.0), (input.right, 1.0, 0.0), (input.up, 0.0, 1.0), (input.down, 0.0, -1.0)];
        if self.held.is_some() {
            let mut changed = false;
            for &(pressed, dx, dy) in &dirs {
                if pressed {
                    let l = &mut self.lines[self.sel];
                    let nx = ((l.x + dx * STEP) / STEP).round() * STEP;
                    let ny = ((l.y + dy * STEP) / STEP).round() * STEP;
                    let nx = nx.clamp(-HANDLE_LIMIT, HANDLE_LIMIT);
                    let ny = ny.clamp(-HANDLE_LIMIT, HANDLE_LIMIT);
                    if (nx - l.x).abs() > 1e-9 || (ny - l.y).abs() > 1e-9 {
                        l.x = nx;
                        l.y = ny;
                        changed = true;
                    }
                }
            }
            for (pressed, by) in [(input.l, TURN), (input.r, -TURN)] {
                if pressed {
                    let l = &mut self.lines[self.sel];
                    l.deg = (l.deg + by).rem_euclid(180.0);
                    changed = true;
                }
            }
            if changed {
                self.recompute(lang, out);
            }
            if input.a {
                self.held = None;
                out.push(Event::Sfx(Sfx::Pop));
                if !self.eval.overlap && self.eval.triangles.len() >= self.l().target {
                    self.won = true;
                    let br = Self::board_rect();
                    out.push(Event::Burst(br.x + br.width * 0.5, br.y + br.height * 0.5, PINK));
                    out.push(Event::Won(tr(lang, self.l().win).to_string()));
                }
            }
        } else {
            let n = self.lines.len();
            if input.l {
                self.sel = (self.sel + n - 1) % n;
                out.push(Event::Sfx(Sfx::Tick));
            } else if input.r {
                self.sel = (self.sel + 1) % n;
                out.push(Event::Sfx(Sfx::Tick));
            } else {
                for &(pressed, dx, dy) in &dirs {
                    if pressed {
                        if let Some(j) = self.nearest(dx, dy) {
                            self.sel = j;
                            out.push(Event::Sfx(Sfx::Tick));
                        }
                    }
                }
            }
            if input.a {
                self.held = Some(self.lines[self.sel]);
                out.push(Event::Sfx(Sfx::Pop));
            }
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
        let note = fill(
            ctx.t(T::KobonCountNote),
            &[("k", self.eval.triangles.len().to_string()), ("n", l.target.to_string())],
        );
        ui::header(ctx, ctx.t(l.name), PINK, Some(&note));
        ui::bubble(ctx, ctx.t(l.rules), 64.0, PINK);
        self.draw_board(ctx);
        self.draw_panel(ctx);
        if let Some((text, age, color)) = &self.toast {
            ui::toast(ctx, text, 192.0, 424.0, *age, 2.6, *color);
        }
        let items: Vec<(Btn, &str)> = if self.held.is_some() {
            vec![
                (Btn::Dpad, ctx.t(T::TileMove)),
                (Btn::A, ctx.t(T::TilePlace)),
                (Btn::L, ctx.t(T::PackTurnLeft)),
                (Btn::R, ctx.t(T::PackTurnRight)),
                (Btn::B, ctx.t(T::PackPutBack)),
            ]
        } else {
            vec![
                (Btn::Dpad, ctx.t(T::KobonChoose)),
                (Btn::L, ctx.t(T::KobonCycle)),
                (Btn::A, ctx.t(T::TileTake)),
                (Btn::X, ctx.t(T::HintHint)),
                (Btn::Y, ctx.t(T::HintSource)),
                (Btn::B, ctx.t(T::HintMenu)),
            ]
        };
        ui::hints(ctx, &items);
    }

    fn draw_board(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let area = Self::board_rect();
        if ctx.occludes(area) {
            return;
        }
        if theme == Theme::Play {
            panel(area, 16.0, PAPER);
        } else {
            ui::work_panel(area, theme, false);
        }
        let pad = 10.0;
        let inner = rect(area.x + pad, area.y + pad, area.width - pad * 2.0, area.height - pad * 2.0);
        let half = inner.width * 0.5;
        let cx = inner.x + half;
        let cy = inner.y + half;
        let to = |(x, y): (f64, f64)| v(cx + x as f32 * half, cy - y as f32 * half);

        // Subtle inner scoring boundary at BOUND = 0.96.
        let bhalf = half * BOUND as f32;
        rounded_outline(
            rect(cx - bhalf, cy - bhalf, bhalf * 2.0, bhalf * 2.0),
            6.0,
            1.0,
            fade(if theme == Theme::Play { INK_SOFT } else { theme.muted() }, 0.25),
        );

        // Ghost guide lines from reference(level).
        if self.ghosts > 0 {
            let gcol = fade(if theme == Theme::Expert { theme.accent() } else { SKY }, 0.52);
            for gl in reference(self.level).iter().take(self.ghosts) {
                if let Some((a, b)) = clip_line(gl, BOUND) {
                    let (pa, pb) = (to(a), to(b));
                    dashed(pa.x, pa.y, pb.x, pb.y, 2.0, 6.0, gcol);
                }
            }
        }

        // Filled non-overlapping elementary triangles.
        let alpha = if theme == Theme::Expert { 0.44 } else { 0.36 };
        for (i, tri) in self.eval.triangles.iter().enumerate() {
            let p0 = to(tri.pts[0]);
            let p1 = to(tri.pts[1]);
            let p2 = to(tri.pts[2]);
            triangle(p0, p1, p2, fade(FRIENDS[i % FRIENDS.len()], alpha));
        }

        // Straight lines clipped cleanly to the inner scoring frame.
        let base_ink = if theme == Theme::Play { INK } else { theme.ink() };
        let sel_col = if self.held.is_some() {
            CORAL
        } else if theme == Theme::Expert {
            theme.accent()
        } else {
            PINK
        };
        for (i, l) in self.lines.iter().enumerate() {
            if let Some((a, b)) = clip_line(l, BOUND) {
                let (pa, pb) = (to(a), to(b));
                let is_sel = i == self.sel;
                line(
                    pa.x,
                    pa.y,
                    pb.x,
                    pb.y,
                    if is_sel { 3.0 } else { 1.9 },
                    if is_sel { sel_col } else { fade(base_ink, 0.85) },
                );
            }
        }

        // Handle beads.
        let pulse = (ctx.time * 5.0).sin() * 1.5;
        for (i, l) in self.lines.iter().enumerate() {
            let p = to((l.x, l.y));
            let is_sel = i == self.sel;
            if is_sel {
                let hr = if self.held.is_some() { 13.0 + pulse } else { 11.0 + pulse * 0.6 };
                ring(p.x, p.y, hr, 2.5, fade(sel_col, 0.85));
                circle(p.x, p.y, 9.0, sel_col);
                ctx.fonts.draw(&(i + 1).to_string(), p.x, p.y, 13.0, PAPER, Align::Center);
            } else {
                let fill_col = if theme == Theme::Expert { theme.surface() } else { PAPER };
                circle(p.x, p.y, 7.5, fill_col);
                ring(p.x, p.y, 7.5, 1.8, fade(base_ink, 0.75));
                ctx.fonts.draw(&(i + 1).to_string(), p.x, p.y, 11.0, base_ink, Align::Center);
            }
        }
    }

    fn draw_panel(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let area = rect(366.0, 118.0, W - 366.0 - 20.0, 300.0);
        if ctx.occludes(area) {
            return;
        }
        if theme == Theme::Play {
            panel(area, 18.0, PAPER);
        } else {
            ui::work_panel(area, theme, false);
        }
        let l = self.l();
        let count = self.eval.triangles.len();
        let ready = !self.eval.overlap && count >= l.target;
        let (ink, muted) = if theme == Theme::Play { (INK, INK_SOFT) } else { (theme.ink(), theme.muted()) };
        let cx = area.x + area.width * 0.5;

        ctx.fonts.draw(ctx.t(T::KobonPanelTitle), cx, area.y + 28.0, 16.0, muted, Align::Center);
        let big = format!("{count} / {}", l.target);
        ctx.fonts.draw(&big, cx, area.y + 80.0, 44.0, if ready { MINT } else { ink }, Align::Center);

        // Progress bar.
        let bar = rect(area.x + 22.0, area.y + 116.0, area.width - 44.0, 12.0);
        rounded(bar, 6.0, fade(muted, 0.22));
        let frac = (count as f32 / l.target.max(1) as f32).clamp(0.0, 1.0);
        if frac > 0.0 {
            rounded(rect(bar.x, bar.y, (bar.width * frac).max(12.0), bar.height), 6.0, if ready { MINT } else { PINK });
        }

        // Status pill.
        let pill = rect(area.x + 18.0, area.y + 144.0, area.width - 36.0, 36.0);
        let pill_col = if ready {
            MINT
        } else if self.held.is_some() {
            CORAL
        } else {
            PINK
        };
        rounded(pill, 18.0, fade(pill_col, 0.20));
        let status = if ready && self.held.is_some() {
            ctx.t(T::KobonReady)
        } else if self.held.is_some() {
            ctx.t(T::PackHolding)
        } else {
            ctx.t(T::KobonNotHolding)
        };
        ctx.fonts.draw(status, cx, pill.y + 18.0, 15.0, ink, Align::Center);

        let deg = self.lines[self.sel].deg.round() as i32;
        let line_note = fill(ctx.t(T::KobonLineInfo), &[("i", (self.sel + 1).to_string()), ("d", deg.to_string())]);
        ctx.fonts.draw(&line_note, cx, area.y + 210.0, 16.0, ink, Align::Center);

        let bound_note = fill(ctx.t(T::KobonUpperNote), &[("n", l.lines.to_string()), ("u", l.upper.to_string())]);
        ctx.fonts.paragraph(&bound_note, cx, area.y + 238.0, 14.0, area.width - 30.0, muted, Align::Center);
    }
}

pub fn describe(ctx: &Ctx, level: usize) -> String {
    ctx.t(LEVELS[level].rules).to_string()
}

/// Stained-glass miniature of `level`'s verified Kobon arrangement, for cards
/// and the level path.
pub fn art(r: Rectangle, level: usize) {
    let idx = level.min(LEVELS.len() - 1);
    let lines = reference(idx);
    let eval = evaluate(&lines);
    let side = (r.width - 22.0).min(r.height - 22.0);
    let half = side * 0.5;
    let cx = r.x + r.width * 0.5;
    let cy = r.y + r.height * 0.5;
    let to = |(x, y): (f64, f64)| v(cx + x as f32 * half, cy - y as f32 * half);
    let dark = LEVELS[idx].theme == Theme::Expert;
    rounded(
        rect(cx - half - 4.0, cy - half - 4.0, side + 8.0, side + 8.0),
        8.0,
        if dark { rgb(0x152336) } else { PAPER },
    );
    for (i, tri) in eval.triangles.iter().enumerate() {
        triangle(to(tri.pts[0]), to(tri.pts[1]), to(tri.pts[2]), fade(FRIENDS[i % FRIENDS.len()], 0.48));
    }
    let lcol = if dark { fade(rgb(0xDCEAF8), 0.85) } else { fade(INK, 0.78) };
    for l in &lines {
        if let Some((a, b)) = clip_line(l, BOUND) {
            let (pa, pb) = (to(a), to(b));
            line(pa.x, pa.y, pb.x, pb.y, 1.3, lcol);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_starts_at_zero_and_reference_hits_target_on_grid() {
        for (i, l) in LEVELS.iter().enumerate() {
            let st = start(l.lines);
            assert_eq!(st.len(), l.lines);
            let se = evaluate(&st);
            assert!(!se.overlap && se.triangles.is_empty(), "level {i} start has triangles");

            let r = reference(i);
            assert_eq!(r.len(), l.lines);
            for line in &r {
                assert!((line.x / STEP - (line.x / STEP).round()).abs() < 1e-6, "level {i} x off grid: {}", line.x);
                assert!((line.y / STEP - (line.y / STEP).round()).abs() < 1e-6, "level {i} y off grid: {}", line.y);
                assert!(
                    (line.deg / TURN - (line.deg / TURN).round()).abs() < 1e-6,
                    "level {i} deg off grid: {}",
                    line.deg
                );
            }
            let re = evaluate(&r);
            assert!(!re.overlap, "level {i} reference overlapped");
            assert_eq!(re.triangles.len(), l.target, "level {i} triangle count mismatch");
            let min_ir = re.triangles.iter().map(|t| t.inradius).fold(f64::MAX, f64::min);
            assert!(min_ir >= 0.015, "level {i} min inradius too small: {min_ir}");
        }
    }

    #[test]
    fn degenerate_triple_point_and_overlap_are_not_counted() {
        // Three concurrent lines through the origin make 0 triangles.
        let concurrent = [Line::at(0.0, 0.0, 0.0), Line::at(0.0, 0.0, 60.0), Line::at(0.0, 0.0, 120.0)];
        assert_eq!(evaluate(&concurrent).triangles.len(), 0);
        // Two coincident lines trigger overlap and 0 counted triangles.
        let dup =
            [Line::at(0.0, 0.25, 0.0), Line::at(0.0, 0.25, 0.0), Line::at(-0.2, 0.0, 60.0), Line::at(0.2, 0.0, 120.0)];
        let e = evaluate(&dup);
        assert!(e.overlap && e.triangles.is_empty());
        // A triangle whose vertices sit far outside [-BOUND, BOUND] is ignored.
        let huge = [Line::at(0.0, 0.9, 0.0), Line::at(-0.9, 0.0, 88.0), Line::at(0.9, 0.0, 92.0)];
        assert_eq!(evaluate(&huge).triangles.len(), 0);
    }

    fn press(scene: &mut Scene, f: impl Fn(&mut Input)) -> Vec<Event> {
        let mut out = Vec::new();
        let mut input = Input::default();
        f(&mut input);
        scene.update(Lang::En, &input, 1.0 / 60.0, &mut out);
        out
    }

    #[test]
    fn cancel_restores_line_and_placing_target_wins() {
        let mut s = Scene::new(0);
        let before = s.lines[0];
        press(&mut s, |i| i.a = true);
        press(&mut s, |i| i.right = true);
        press(&mut s, |i| i.l = true);
        assert_ne!(s.lines[0], before);
        assert!(s.cancel());
        assert_eq!(s.lines[0], before);
        assert!(!s.cancel());

        // Set up two of the three reference lines, then rotate & place the third.
        let goal = reference(0);
        s.lines[0] = goal[0];
        s.lines[1] = goal[1];
        s.lines[2] = Line::at(goal[2].x, goal[2].y, goal[2].deg - TURN);
        s.sel = 2;
        press(&mut s, |i| i.a = true);
        press(&mut s, |i| i.l = true);
        assert_eq!(s.eval.triangles.len(), 1);
        let ev = press(&mut s, |i| i.a = true);
        assert!(ev.iter().any(|e| matches!(e, Event::Won(_))));
        assert!(s.won);
    }
}
