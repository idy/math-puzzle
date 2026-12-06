//! The Missing Marks, after Ed Pegg Jr.'s sparse rulers on MathPuzzle.com.
//!
//! First the child measures caterpillars with a ruler that has lost most of
//! its marks, finding that 4 − 1 = 3 still measures 3. Then they design
//! their own ruler: a fixed length, a fixed number of marks, and every whole
//! length from 1 up to the full length must be measurable between two marks.

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx};
use raylib_sys::Color;
use std::collections::BTreeSet;

pub const ID: &str = "ruler";

pub enum Kind {
    /// Measure each target length with the given marks.
    Measure { marks: &'static [u32], targets: &'static [u32] },
    /// Draw a ruler with this many marks in all, the two ends included.
    Design { marks: usize },
}

pub struct Level {
    pub len: u32,
    pub name: T,
    pub kind: Kind,
}

pub const LEVELS: [Level; 7] = [
    Level { len: 6, name: T::R1Name, kind: Kind::Measure { marks: &[0, 1, 4, 6], targets: &[3, 2, 5, 1, 4, 6] } },
    Level { len: 9, name: T::R2Name, kind: Kind::Measure { marks: &[0, 1, 2, 6, 9], targets: &[3, 7, 4, 8, 5] } },
    Level { len: 6, name: T::R3Name, kind: Kind::Design { marks: 4 } },
    Level { len: 9, name: T::R4Name, kind: Kind::Design { marks: 5 } },
    Level { len: 13, name: T::R5Name, kind: Kind::Design { marks: 6 } },
    Level { len: 17, name: T::R6Name, kind: Kind::Design { marks: 7 } },
    Level { len: 23, name: T::R7Name, kind: Kind::Design { marks: 8 } },
];

pub fn describe(ctx: &Ctx, level: usize) -> String {
    let l = &LEVELS[level];
    match l.kind {
        Kind::Measure { .. } => ctx.t(if level == 0 { T::R1Desc } else { T::R2Desc }).to_string(),
        Kind::Design { marks } => fill(ctx.t(T::DesignDesc), &[("len", l.len.to_string()), ("m", marks.to_string())]),
    }
}

/// Every distance between two of the marks.
pub fn measurable(marks: &[u32]) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    for (i, a) in marks.iter().enumerate() {
        for b in &marks[i + 1..] {
            out.insert(a.abs_diff(*b));
        }
    }
    out.remove(&0);
    out
}

pub fn complete(marks: &[u32], len: u32) -> bool {
    let mut distances = 0u64;
    for (index, left) in marks.iter().enumerate() {
        for right in &marks[index + 1..] {
            let distance = left.abs_diff(*right);
            if distance <= len {
                distances |= 1 << distance;
            }
        }
    }
    let required = (2u64 << len).wrapping_sub(2);
    distances & required == required
}

/// All rulers of length `len` with `count` marks (ends included) that
/// measure every length, each as its sorted marks.
pub fn solutions(len: u32, count: usize) -> Vec<Vec<u32>> {
    fn go(len: u32, need: usize, from: u32, cur: &mut Vec<u32>, out: &mut Vec<Vec<u32>>) {
        if need == 0 {
            let mut marks = cur.clone();
            marks.push(len);
            if complete(&marks, len) {
                out.push(marks);
            }
            return;
        }
        for p in from..len {
            if (len - p) as usize >= need {
                cur.push(p);
                go(len, need - 1, p + 1, cur, out);
                cur.pop();
            }
        }
    }
    let mut out = Vec::new();
    if count >= 2 {
        go(len, count - 2, 1, &mut vec![0], &mut out);
    }
    out
}

/// The next step towards a solution from `current` interior marks: a
/// position and whether to draw (true) or erase (false) a mark there.
pub fn hint(solutions: &[Vec<u32>], current: &[u32], budget: usize, cursor: u32) -> Option<(u32, bool)> {
    let cur: BTreeSet<u32> = current.iter().copied().collect();
    let best = solutions.iter().max_by_key(|s| {
        let overlap = s.iter().filter(|p| cur.contains(p)).count();
        (overlap, std::cmp::Reverse(s.iter().map(|p| p.abs_diff(cursor)).min().unwrap_or(0)))
    })?;
    let wanted: BTreeSet<u32> = best[1..best.len() - 1].iter().copied().collect();
    let nearest = |set: Vec<u32>| set.into_iter().min_by_key(|p| p.abs_diff(cursor));
    let extra: Vec<u32> = cur.difference(&wanted).copied().collect();
    let missing: Vec<u32> = wanted.difference(&cur).copied().collect();
    if cur.len() < budget {
        if let Some(p) = nearest(missing) {
            return Some((p, true));
        }
    }
    nearest(extra).map(|p| (p, false))
}

const X0: f32 = 66.0;
const X1: f32 = 574.0;
const RY: f32 = 322.0;

fn unit(len: u32) -> f32 {
    (X1 - X0) / len as f32
}

fn px(len: u32, p: f32) -> f32 {
    X0 + p * unit(len)
}

pub fn length_color(n: u32) -> Color {
    FRIENDS[n as usize % FRIENDS.len()]
}

/// A caterpillar whose tail tip is at `xt` and nose at `xh`, standing on
/// `base`. `mood` 1 smiles; `hop` lifts it.
pub fn caterpillar(xt: f32, xh: f32, base: f32, time: f32, color: Color, mood: f32, hop: f32) {
    let len = (xh - xt).max(10.0);
    let r = (len / 5.0).clamp(6.5, 14.0);
    let rh = r * 1.3;
    let first = xt + r;
    let head = xh - rh;
    let count = (((head - first) / (r * 1.45)).ceil() as usize).max(1);
    let step = (head - first) / count as f32;
    let light = mix(color, PAPER, 0.3);
    let base = base - hop;
    for i in 0..count {
        let x = first + step * i as f32;
        let bob = ((time * 7.0) - i as f32 * 0.9).sin().max(0.0) * r * 0.28;
        let y = base - r - bob;
        stroke(x - r * 0.25, y + r * 0.7, x - r * 0.35, base - 1.0, (r * 0.22).max(1.5), INK);
        circle(x, y, r, if i % 2 == 0 { color } else { light });
        circle(x - r * 0.3, y - r * 0.35, r * 0.25, fade(PAPER, 0.5));
    }
    let hy = base - rh - (time * 7.0).sin().max(0.0) * r * 0.15;
    for side in [-1.0, 1.0] {
        let (ax, ay) = (head + side * rh * 0.35 + rh * 0.2, hy - rh * 0.85);
        let (tx, ty) = (ax + side * rh * 0.25 + rh * 0.25, ay - rh * 0.6 + (time * 5.0 + side).sin() * 1.5);
        stroke(ax, ay, tx, ty, (rh * 0.12).max(1.5), INK);
        circle(tx, ty, rh * 0.18, SUN);
    }
    circle(head, hy, rh, color);
    circle(head - rh * 0.3, hy - rh * 0.4, rh * 0.25, fade(PAPER, 0.5));
    let blink = (time * 0.7).fract() < 0.04;
    face(head + rh * 0.12, hy + rh * 0.05, rh * 1.6, (0.6, 0.0), mood, blink);
}

/// The wooden ruler: bold marks with their numbers, and either faint ghosts
/// where marks are missing (`ghosts`) or slots for new marks.
pub fn draw_ruler(ctx: &Ctx, len: u32, marks: &[bool], ghosts: bool) {
    panel(rect(X0 - 24.0, RY, X1 - X0 + 48.0, 66.0), 14.0, WOOD);
    rounded(rect(X0 - 24.0, RY + 50.0, X1 - X0 + 48.0, 16.0), 8.0, fade(WOOD_DARK, 0.45));
    let size = if len > 17 {
        13.0
    } else if len > 9 {
        15.0
    } else {
        18.0
    };
    for p in 0..=len {
        let x = px(len, p as f32);
        if marks[p as usize] {
            line(x, RY, x, RY + 26.0, 3.0, INK);
        } else if ghosts {
            dashed(x, RY + 2.0, x, RY + 20.0, 2.0, 3.0, fade(INK_SOFT, 0.35));
        } else {
            circle(x, RY + 9.0, 2.5, fade(INK_SOFT, 0.45));
        }
    }
    for p in 0..=len {
        if marks[p as usize] {
            ctx.fonts.draw(&p.to_string(), px(len, p as f32), RY + 38.0, size, INK, Align::Center);
        }
    }
}

struct Flash {
    a: u32,
    b: u32,
    age: f32,
}

struct Measure {
    marks: Vec<u32>,
    targets: Vec<u32>,
    idx: usize,
    pos: u32,
    shown: f32,
    wiggle: f32,
    success: Option<f32>,
    won: bool,
}

struct Design {
    budget: usize,
    on: Vec<bool>,
    cursor: u32,
    cursor_x: f32,
    lit_at: Vec<Option<f32>>,
    sols: Vec<Vec<u32>>,
    hint: Option<(u32, f32)>,
    won: bool,
}

enum Mode {
    Measure(Measure),
    Design(Design),
}

pub struct Scene {
    pub level: usize,
    len: u32,
    mode: Mode,
    time: f32,
    toast: Option<(String, f32, Color)>,
    flashes: Vec<Flash>,
}

fn start_pos(marks: &[u32], len: u32, n: u32) -> u32 {
    let aligned = |p: u32| marks.contains(&p) && marks.contains(&(p + n));
    (0..=len - n).filter(|p| !aligned(*p)).min_by_key(|p| (2 * p + n).abs_diff(len)).unwrap_or(0)
}

impl Scene {
    pub fn new(level: usize) -> Scene {
        let l = &LEVELS[level];
        let mode = match l.kind {
            Kind::Measure { marks, targets } => {
                let pos = start_pos(marks, l.len, targets[0]);
                Mode::Measure(Measure {
                    marks: marks.to_vec(),
                    targets: targets.to_vec(),
                    idx: 0,
                    pos,
                    shown: -(targets[0] as f32) - 1.0,
                    wiggle: 0.0,
                    success: None,
                    won: false,
                })
            }
            Kind::Design { marks } => {
                let mut on = vec![false; l.len as usize + 1];
                on[0] = true;
                on[l.len as usize] = true;
                let cursor = l.len / 2;
                Mode::Design(Design {
                    budget: marks - 2,
                    on,
                    cursor,
                    cursor_x: cursor as f32,
                    lit_at: vec![None; l.len as usize + 1],
                    sols: solutions(l.len, marks),
                    hint: None,
                    won: false,
                })
            }
        };
        let mut s = Scene { level, len: l.len, mode, time: 0.0, toast: None, flashes: Vec::new() };
        if let Mode::Design(d) = &mut s.mode {
            for n in measurable(&marks_of(&d.on)) {
                d.lit_at[n as usize] = Some(-10.0);
            }
        }
        s
    }

    fn say(&mut self, text: String, color: Color) {
        self.toast = Some((text, 0.0, color));
    }

    pub fn update(&mut self, lang: Lang, input: &Input, dt: f32, out: &mut Vec<Event>) {
        self.time += dt;
        if let Some(t) = &mut self.toast {
            t.1 += dt;
            if t.1 > 1.8 {
                self.toast = None;
            }
        }
        for f in &mut self.flashes {
            f.age += dt;
        }
        self.flashes.retain(|f| f.age < 1.6);
        let len = self.len;
        match &mut self.mode {
            Mode::Measure(m) => {
                let mut say = None;
                m.wiggle = (m.wiggle - dt * 2.5).max(0.0);
                if m.won {
                    return;
                }
                if let Some(t) = &mut m.success {
                    *t += dt;
                    if *t > 1.3 {
                        m.success = None;
                        m.idx += 1;
                        if m.idx == m.targets.len() {
                            m.won = true;
                            out.push(Event::Won(fill(
                                tr(lang, T::MeasureWin),
                                &[("m", m.marks.len().to_string()), ("len", len.to_string())],
                            )));
                        } else {
                            let n = m.targets[m.idx];
                            m.pos = start_pos(&m.marks, len, n);
                            m.shown = -(n as f32) - 1.0;
                        }
                    }
                } else {
                    let n = m.targets[m.idx];
                    let before = m.pos;
                    if input.left && m.pos > 0 {
                        m.pos -= 1;
                    }
                    if input.right && m.pos + n < len {
                        m.pos += 1;
                    }
                    let aligned = m.marks.contains(&m.pos) && m.marks.contains(&(m.pos + n));
                    if m.pos != before {
                        out.push(Event::Sfx(if aligned { Sfx::Pop } else { Sfx::Tick }));
                    }
                    if input.a {
                        if aligned {
                            m.success = Some(0.0);
                            out.push(Event::Sfx(Sfx::Chime(n as usize)));
                            out.push(Event::Burst(px(len, m.pos as f32), RY - 6.0, length_color(n)));
                            out.push(Event::Burst(px(len, (m.pos + n) as f32), RY - 6.0, length_color(n)));
                            self.flashes.push(Flash { a: m.pos, b: m.pos + n, age: 0.0 });
                            say = Some((tr(lang, T::Measured).to_string(), MINT));
                        } else {
                            m.wiggle = 1.0;
                            out.push(Event::Sfx(Sfx::Oops));
                            say = Some((tr(lang, T::NotAligned).to_string(), CORAL));
                        }
                    }
                }
                let target = m.pos as f32;
                m.shown = approach(m.shown, target, 12.0, dt);
                if let Some((s, c)) = say {
                    self.say(s, c);
                }
            }
            Mode::Design(d) => {
                d.cursor_x = approach(d.cursor_x, d.cursor as f32, 18.0, dt);
                if let Some(h) = &mut d.hint {
                    h.1 += dt;
                    if h.1 > 3.0 {
                        d.hint = None;
                    }
                }
                if d.won {
                    return;
                }
                let mut say = None;
                if input.left && d.cursor > 1 {
                    d.cursor -= 1;
                    out.push(Event::Sfx(Sfx::Tick));
                }
                if input.right && d.cursor < len - 1 {
                    d.cursor += 1;
                    out.push(Event::Sfx(Sfx::Tick));
                }
                if input.a {
                    let c = d.cursor as usize;
                    let placed = d.on.iter().filter(|x| **x).count() - 2;
                    let before = measurable(&marks_of(&d.on));
                    if d.on[c] {
                        d.on[c] = false;
                        out.push(Event::Sfx(Sfx::Boop));
                    } else if placed < d.budget {
                        d.on[c] = true;
                        out.push(Event::Sfx(Sfx::Pop));
                        out.push(Event::Burst(px(len, c as f32), RY, SUN));
                    } else {
                        out.push(Event::Sfx(Sfx::Oops));
                        say = Some((tr(lang, T::NoMarksLeft).to_string(), CORAL));
                    }
                    let marks = marks_of(&d.on);
                    let after = measurable(&marks);
                    for n in 1..=len {
                        let lit = after.contains(&n);
                        if lit && d.lit_at[n as usize].is_none() {
                            d.lit_at[n as usize] = Some(self.time);
                        } else if !lit {
                            d.lit_at[n as usize] = None;
                        }
                    }
                    let fresh: Vec<u32> = after.difference(&before).copied().collect();
                    self.flashes.clear();
                    if let Some(&top) = fresh.last() {
                        out.push(Event::Sfx(Sfx::Chime((fresh.len() + 1).min(9))));
                        let _ = top;
                    }
                    for n in fresh {
                        let pair = marks
                            .iter()
                            .filter(|a| marks.contains(&(*a + n)))
                            .min_by_key(|a| (**a).abs_diff(d.cursor).min((**a + n).abs_diff(d.cursor)))
                            .copied();
                        if let Some(a) = pair {
                            self.flashes.push(Flash { a, b: a + n, age: 0.0 });
                        }
                    }
                    if complete(&marks, len) {
                        d.won = true;
                        d.hint = None;
                        out.push(Event::Won(fill(
                            tr(lang, T::DesignWin),
                            &[("m", marks.len().to_string()), ("len", len.to_string())],
                        )));
                    }
                }
                if input.x {
                    let current: Vec<u32> = (1..len).filter(|p| d.on[*p as usize]).collect();
                    if let Some((p, add)) = hint(&d.sols, &current, d.budget, d.cursor) {
                        d.cursor = p;
                        d.hint = Some((p, 0.0));
                        out.push(Event::Sfx(Sfx::Chime(4)));
                        say = Some((tr(lang, if add { T::HintHere } else { T::HintErase }).to_string(), SKY));
                    }
                }
                if let Some((s, c)) = say {
                    self.say(s, c);
                }
            }
        }
    }

    pub fn draw(&self, ctx: &Ctx) {
        if let Mode::Design(design) = &self.mode {
            self.draw_studio(ctx, design);
            return;
        }
        backdrop(ctx.time, CREAM, PEACH);
        let len = self.len;
        let name = ctx.t(LEVELS[self.level].name);
        match &self.mode {
            Mode::Measure(m) => {
                let note = format!("{}/{}", m.idx.min(m.targets.len()), m.targets.len());
                ui::header(ctx, name, CORAL, Some(&note));
                let n = m.targets[m.idx.min(m.targets.len() - 1)];
                ui::bubble(ctx, &fill(ctx.t(T::MeasureGoal), &[("n", n.to_string())]), 70.0, length_color(n));
                self.draw_targets(ctx, m);
                let marks: Vec<bool> = (0..=len).map(|p| m.marks.contains(&p)).collect();
                draw_ruler(ctx, len, &marks, true);
                self.draw_flashes(ctx);
                if !m.won {
                    self.draw_caterpillar(ctx, m, n);
                }
                ui::hints(
                    ctx,
                    &[
                        (Btn::Dpad, ctx.t(T::HintMeasure)),
                        (Btn::A, ctx.t(T::HintMeasure)),
                        (Btn::Y, ctx.t(T::HintSource)),
                        (Btn::B, ctx.t(T::HintMenu)),
                    ][1..],
                );
            }
            Mode::Design(_) => unreachable!(),
        }
        if let Some((text, age, color)) = &self.toast {
            ui::toast(ctx, text, W / 2.0, 412.0, *age, 1.8, *color);
        }
    }

    fn draw_studio(&self, ctx: &Ctx, design: &Design) {
        let theme = ctx.theme;
        ui::workbench(theme);
        let covered = design.lit_at.iter().flatten().count();
        ui::header(ctx, ctx.t(LEVELS[self.level].name), theme.accent(), Some(&format!("{covered} / {}", self.len)));
        ui::bubble(ctx, &describe(ctx, self.level), 65.0, theme.accent());
        ui::work_panel(rect(30.0, 139.0, 580.0, 88.0), theme, false);
        ctx.fonts.draw(ctx.t(T::RulerCoverage), 46.0, 158.0, 16.0, theme.ink(), Align::Left);
        let marks_left = design.budget + 2 - design.on.iter().filter(|&&marked| marked).count();
        let note = fill(ctx.t(T::MarksLeft), &[("k", marks_left.to_string())]);
        ctx.fonts.draw(&note, 593.0, 158.0, 16.0, theme.muted(), Align::Right);
        let step = (550.0 / self.len as f32).min(55.0);
        let left = (W - step * self.len as f32) / 2.0;
        for length in 1..=self.len {
            let area = rect(left + (length - 1) as f32 * step + 2.0, 174.0, step - 4.0, 34.0);
            let lit = design.lit_at[length as usize].is_some();
            rounded(area, 4.0, if lit { theme.accent() } else { theme.bg() });
        }
        ui::work_panel(rect(42.0, RY - 8.0, 556.0, 77.0), theme, false);
        let cursor = px(self.len, design.cursor_x);
        let cursor_width = unit(self.len).min(28.0);
        rounded(rect(cursor - cursor_width / 2.0, RY - 5.0, cursor_width, 70.0), 3.0, fade(theme.accent(), 0.24));
        for position in 0..=self.len {
            let x = px(self.len, position as f32);
            let marked = design.on[position as usize];
            line(x, RY, x, RY + if marked { 23.0 } else { 9.0 }, if marked { 3.0 } else { 1.0 }, theme.muted());
        }
        for length in 1..=self.len {
            let area = rect(left + (length - 1) as f32 * step + 2.0, 174.0, step - 4.0, 34.0);
            let lit = design.lit_at[length as usize].is_some();
            let ink = if lit && theme == ui::Theme::Studio {
                PAPER
            } else if lit {
                theme.bg()
            } else {
                theme.muted()
            };
            ctx.fonts.draw(&length.to_string(), area.x + area.width / 2.0, 191.0, 15.0, ink, Align::Center);
        }
        for position in 0..=self.len {
            let x = px(self.len, position as f32);
            let marked = design.on[position as usize];
            ctx.fonts.draw(
                &position.to_string(),
                x,
                RY + 42.0,
                14.0,
                if marked { theme.ink() } else { theme.muted() },
                Align::Center,
            );
        }
        self.draw_flashes(ctx);
        if let Some((position, _)) = design.hint {
            ring(px(self.len, position as f32), RY + 43.0, 13.0, 2.0, theme.accent());
        }
        if let Some((text, age, color)) = &self.toast {
            ui::toast(ctx, text, W / 2.0, 419.0, *age, 1.8, *color);
        }
        ui::hints(
            ctx,
            &[
                (Btn::A, ctx.t(T::HintMark)),
                (Btn::X, ctx.t(T::HintHint)),
                (Btn::Y, ctx.t(T::HintSource)),
                (Btn::B, ctx.t(T::HintMenu)),
            ],
        );
    }

    fn draw_targets(&self, ctx: &Ctx, m: &Measure) {
        let count = m.targets.len();
        let step = 46.0;
        let x0 = W / 2.0 - step * (count as f32 - 1.0) / 2.0;
        let y = 168.0;
        for (i, &n) in m.targets.iter().enumerate() {
            let x = x0 + i as f32 * step;
            let done = i < m.idx || (i == m.idx && m.success.is_some()) || m.won;
            let current = i == m.idx && !m.won;
            let r = if current { 18.0 + (ctx.time * 4.0).sin() * 1.5 } else { 16.0 };
            if done {
                circle(x, y + 2.0, r, fade(INK, 0.12));
                circle(x, y, r, length_color(n));
                circle(x + r * 0.75, y - r * 0.75, 8.0, MINT);
                check(x + r * 0.75, y - r * 0.75, 9.0, 2.5, PAPER);
            } else {
                circle(x, y, r, PAPER);
                ring(x, y, r, if current { 3.5 } else { 2.0 }, if current { length_color(n) } else { LINE });
            }
        }
        for (i, &n) in m.targets.iter().enumerate() {
            let x = x0 + i as f32 * step;
            let done = i < m.idx || (i == m.idx && m.success.is_some()) || m.won;
            let current = i == m.idx && !m.won;
            let ink = if done {
                PAPER
            } else if current {
                INK
            } else {
                INK_SOFT
            };
            ctx.fonts.draw(&n.to_string(), x, y, 20.0, ink, Align::Center);
        }
    }

    fn draw_caterpillar(&self, ctx: &Ctx, m: &Measure, n: u32) {
        let len = self.len;
        let wig = (ctx.time * 40.0).sin() * m.wiggle * 6.0;
        let xt = px(len, m.shown) + wig;
        let xh = px(len, m.shown + n as f32) + wig;
        let settled = (m.shown - m.pos as f32).abs() < 0.05;
        let aligned = m.marks.contains(&m.pos) && m.marks.contains(&(m.pos + n));
        let hop = m.success.map(|t| (t / 0.45 * std::f32::consts::PI).sin().max(0.0) * 26.0).unwrap_or(0.0);
        if settled {
            for (p, x) in [(m.pos, xt), (m.pos + n, xh)] {
                let on = m.marks.contains(&p);
                let c = if on { MINT } else { fade(CORAL, 0.7) };
                dashed(x, RY - 64.0, x, RY + 2.0, 2.5, 4.0, c);
                if on {
                    circle(x, RY, 6.0, MINT);
                }
            }
        }
        let mood = if m.success.is_some() || aligned {
            1.0
        } else if m.wiggle > 0.0 {
            -0.6
        } else {
            0.4
        };
        caterpillar(xt, xh, RY - 2.0, ctx.time, length_color(n), mood, hop);
        if settled && aligned {
            let eq = format!("{} - {} = {}", m.pos + n, m.pos, n);
            let w = ctx.fonts.width(&eq, 22.0) + 30.0;
            let cx = ((xt + xh) / 2.0).clamp(30.0 + w / 2.0, W - 30.0 - w / 2.0);
            let y = RY - 104.0 - hop * 0.5;
            panel(rect(cx - w / 2.0, y, w, 34.0), 17.0, MINT);
            ctx.fonts.draw(&eq, cx, y + 17.0, 22.0, PAPER, Align::Center);
            if m.success.is_none() {
                ctx.fonts.draw(ctx.t(T::Aligned), cx, y - 14.0, 17.0, MINT, Align::Center);
            }
        }
    }

    fn draw_flashes(&self, ctx: &Ctx) {
        let len = self.len;
        for f in &self.flashes {
            let n = f.b - f.a;
            let alpha = (1.0 - (f.age - 1.0) / 0.6).clamp(0.0, 1.0);
            let grow = ease_out_cubic(f.age / 0.35);
            let (xa, xb) = (px(len, f.a as f32), px(len, f.b as f32));
            let h = (24.0 + (xb - xa) * 0.18).min(70.0) * grow;
            let c = fade(if ctx.theme == ui::Theme::Play { length_color(n) } else { ctx.theme.accent() }, alpha);
            let mid = (xa + xb) / 2.0;
            quad_bezier(v(xa, RY - 2.0), v(mid, RY - 2.0 - h * 2.0), v(xb, RY - 2.0), 4.0, c, 12);
            circle(mid, RY - 2.0 - h, 13.0, c);
        }
        for f in &self.flashes {
            let n = f.b - f.a;
            let alpha = (1.0 - (f.age - 1.0) / 0.6).clamp(0.0, 1.0);
            let grow = ease_out_cubic(f.age / 0.35);
            let (xa, xb) = (px(len, f.a as f32), px(len, f.b as f32));
            let h = (24.0 + (xb - xa) * 0.18).min(70.0) * grow;
            let mid = (xa + xb) / 2.0;
            ctx.fonts.draw(&n.to_string(), mid, RY - 2.0 - h, 17.0, fade(PAPER, alpha), Align::Center);
        }
    }
}

fn marks_of(on: &[bool]) -> Vec<u32> {
    on.iter().enumerate().filter(|(_, x)| **x).map(|(i, _)| i as u32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measure_levels_measure_every_target_and_hide_some_marks() {
        for l in &LEVELS {
            if let Kind::Measure { marks, targets } = l.kind {
                assert!(complete(marks, l.len), "{:?}", l.name);
                assert_eq!(marks.first(), Some(&0));
                assert_eq!(marks.last(), Some(&l.len));
                let m = measurable(marks);
                for t in targets {
                    assert!(m.contains(t));
                    assert!(*t <= l.len);
                }
                assert!(targets.iter().any(|t| !marks.contains(t)), "some target must be a missing mark");
            }
        }
    }

    #[test]
    fn every_design_level_has_a_solution_and_none_with_fewer_marks() {
        for l in &LEVELS {
            if let Kind::Design { marks } = l.kind {
                let sols = solutions(l.len, marks);
                assert!(!sols.is_empty(), "{:?} is unsolvable", l.name);
                assert!(sols.iter().all(|s| s.len() == marks && complete(s, l.len)));
                assert!(solutions(l.len, marks - 1).is_empty(), "{:?} could use fewer marks", l.name);
            }
        }
    }

    #[test]
    fn six_with_four_marks_has_exactly_the_two_mirror_rulers() {
        assert_eq!(solutions(6, 4), vec![vec![0, 1, 4, 6], vec![0, 2, 5, 6]]);
    }

    #[test]
    fn following_hints_always_reaches_a_solution() {
        for l in &LEVELS {
            let Kind::Design { marks } = l.kind else { continue };
            let sols = solutions(l.len, marks);
            let budget = marks - 2;
            // Start from a deliberately bad full ruler: marks bunched at the start.
            let mut cur: Vec<u32> = (1..=budget as u32).collect();
            let mut steps = 0;
            loop {
                let mut all = vec![0];
                all.extend(&cur);
                all.push(l.len);
                all.sort();
                if complete(&all, l.len) {
                    break;
                }
                let (p, add) = hint(&sols, &cur, budget, 1).expect("a hint");
                if add {
                    assert!(!cur.contains(&p) && cur.len() < budget);
                    cur.push(p);
                } else {
                    assert!(cur.contains(&p));
                    cur.retain(|x| *x != p);
                }
                steps += 1;
                assert!(steps <= 2 * budget + 1, "{:?}: hints wander", l.name);
            }
        }
    }

    #[test]
    fn caterpillars_start_away_from_a_measuring_spot_when_they_can() {
        let marks = [0, 1, 4, 6];
        for n in 1..6 {
            let p = start_pos(&marks, 6, n);
            assert!(!(marks.contains(&p) && marks.contains(&(p + n))), "length {n} starts lined up");
        }
        assert_eq!(start_pos(&marks, 6, 6), 0);
    }
}
