//! Square Friends, after the polyominoes on MathPuzzle.com's Polyforms page.
//!
//! The child places n squares that hold hands edge to edge. A new shape is
//! collected into the album; a shape already there is turned and flipped on
//! screen until it matches its twin, which is the whole lesson: turned or
//! flipped shapes are the same shape.

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx};
use raylib_sys::Color;
use std::collections::BTreeSet;
use std::sync::OnceLock;

pub const ID: &str = "poly";

pub type Cells = Vec<(i32, i32)>;

pub struct Level {
    pub n: usize,
    pub name: T,
    pub grid: i32,
    pub win: T,
}

pub const LEVELS: [Level; 3] = [
    Level { n: 3, name: T::P1Name, grid: 4, win: T::PolyWin3 },
    Level { n: 4, name: T::P2Name, grid: 5, win: T::PolyWin4 },
    Level { n: 5, name: T::P3Name, grid: 5, win: T::PolyWin5 },
];

pub fn describe(ctx: &Ctx, level: usize) -> String {
    fill(ctx.t(T::PolyDesc), &[("n", LEVELS[level].n.to_string())])
}

/// Moves the cells so the smallest x and y are 0, sorted.
pub fn normalize(cells: &[(i32, i32)]) -> Cells {
    let mx = cells.iter().map(|c| c.0).min().unwrap_or(0);
    let my = cells.iter().map(|c| c.1).min().unwrap_or(0);
    let mut out: Cells = cells.iter().map(|(x, y)| (x - mx, y - my)).collect();
    out.sort();
    out
}

/// Symmetry `s` in 0..8: mirror left-right first when `s >= 4`, then turn
/// `s % 4` quarter turns clockwise on screen (y grows downwards).
pub fn transform(cells: &[(i32, i32)], s: u8) -> Cells {
    cells
        .iter()
        .map(|&(x, y)| {
            let (mut x, mut y) = if s >= 4 { (-x, y) } else { (x, y) };
            for _ in 0..s % 4 {
                (x, y) = (-y, x);
            }
            (x, y)
        })
        .collect()
}

pub fn canonical(cells: &[(i32, i32)]) -> Cells {
    (0..8).map(|s| normalize(&transform(cells, s))).min().unwrap_or_default()
}

/// The simplest symmetry that turns `from` into `to`, preferring no flip
/// and the fewest turns.
pub fn symmetry(from: &[(i32, i32)], to: &[(i32, i32)]) -> Option<u8> {
    let target = normalize(to);
    [0u8, 1, 3, 2, 4, 5, 7, 6].into_iter().find(|&s| normalize(&transform(from, s)) == target)
}

pub fn connected(cells: &[(i32, i32)]) -> bool {
    let Some(&first) = cells.first() else { return true };
    let set: BTreeSet<(i32, i32)> = cells.iter().copied().collect();
    let mut seen = BTreeSet::from([first]);
    let mut stack = vec![first];
    while let Some((x, y)) = stack.pop() {
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if set.contains(&n) && seen.insert(n) {
                stack.push(n);
            }
        }
    }
    seen.len() == set.len()
}

/// All free polyominoes of `n` cells, each in canonical form.
pub fn enumerate(n: usize) -> Vec<Cells> {
    let mut level: BTreeSet<Cells> = BTreeSet::from([vec![(0, 0)]]);
    for _ in 1..n {
        let mut next = BTreeSet::new();
        for shape in &level {
            for &(x, y) in shape {
                for c in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if !shape.contains(&c) {
                        let mut grown = shape.clone();
                        grown.push(c);
                        next.insert(canonical(&grown));
                    }
                }
            }
        }
        level = next;
    }
    level.into_iter().collect()
}

pub fn level_shapes(level: usize) -> &'static [Cells] {
    static SHAPES: [OnceLock<Vec<Cells>>; LEVELS.len()] = [const { OnceLock::new() }; LEVELS.len()];
    SHAPES[level].get_or_init(|| enumerate(LEVELS[level].n))
}

/// One square friend at (x, y), its top-left corner, `s` wide.
pub fn friend(x: f32, y: f32, s: f32, color: Color, time: f32, faces: bool) {
    let r = s * 0.24;
    rounded(rect(x + s * 0.05, y + s * 0.09, s * 0.9, s * 0.9), r, fade(INK, 0.14));
    rounded(rect(x + s * 0.05, y + s * 0.05, s * 0.9, s * 0.9), r, color);
    rounded(rect(x + s * 0.14, y + s * 0.12, s * 0.32, s * 0.16), s * 0.08, fade(PAPER, 0.35));
    if faces && s >= 18.0 {
        let phase = (x * 0.13 + y * 0.07).sin() * 10.0;
        let blink = ((time + phase) * 0.6).rem_euclid(1.0) < 0.05;
        let look = ((time * 0.8 + phase).sin() * 0.8, 0.2);
        face(x + s / 2.0, y + s * 0.55, s * 0.8, look, 1.0, blink);
    }
}

/// A whole shape: its friends and the little hands between neighbours.
/// `origin` is the top-left of cell (0, 0).
pub fn shape(cells: &[(i32, i32)], ox: f32, oy: f32, s: f32, color: Color, time: f32, faces: bool) {
    let hand = mix(color, INK, 0.25);
    for &(x, y) in cells {
        for (dx, dy) in [(1, 0), (0, 1)] {
            if cells.contains(&(x + dx, y + dy)) {
                let cx = ox + (x as f32 + 0.5 + dx as f32 * 0.5) * s;
                let cy = oy + (y as f32 + 0.5 + dy as f32 * 0.5) * s;
                let (w, h) = if dx == 1 { (s * 0.3, s * 0.16) } else { (s * 0.16, s * 0.3) };
                rounded(rect(cx - w / 2.0, cy - h / 2.0 + s * 0.12 * dx as f32, w, h), s * 0.08, hand);
            }
        }
    }
    for &(x, y) in cells {
        friend(ox + x as f32 * s, oy + y as f32 * s, s, color, time, faces);
    }
}

fn extent(cells: &[(i32, i32)]) -> (i32, i32) {
    let w = cells.iter().map(|c| c.0).max().unwrap_or(0) + 1;
    let h = cells.iter().map(|c| c.1).max().unwrap_or(0) + 1;
    (w, h)
}

/// Draws `cells` centred on (cx, cy), `s` per cell.
pub fn shape_centred(cells: &[(i32, i32)], cx: f32, cy: f32, s: f32, color: Color, time: f32, faces: bool) {
    let (w, h) = extent(cells);
    shape(cells, cx - w as f32 * s / 2.0, cy - h as f32 * s / 2.0, s, color, time, faces);
}

enum Phase {
    Build,
    /// A complete, connected shape waits a moment before it is judged.
    Check(f32),
    /// A new shape flies to its album slot.
    Collect {
        cells: Cells,
        slot: usize,
        t: f32,
    },
    /// A shape already collected turns into its twin's pose.
    Twin {
        cells: Cells,
        slot: usize,
        sym: u8,
        t: f32,
    },
    Won,
}

pub struct Scene {
    pub level: usize,
    n: usize,
    grid: i32,
    on: BTreeSet<(i32, i32)>,
    cursor: (i32, i32),
    cursor_shown: (f32, f32),
    album: Vec<Option<Cells>>,
    found_shapes: Vec<Option<usize>>,
    hint: Option<(usize, usize)>,
    phase: Phase,
    time: f32,
    pulse: Option<(usize, f32)>,
    toast: Option<(String, f32, Color)>,
}

const CELL: f32 = 46.0;
const BOARD_Y: f32 = 142.0;
const ALBUM: (f32, f32, f32, f32) = (322.0, 130.0, 298.0, 270.0);

fn board_x(grid: i32) -> f32 {
    46.0 + (5 - grid) as f32 * CELL / 2.0
}

fn board_y(grid: i32) -> f32 {
    BOARD_Y + (5 - grid) as f32 * CELL / 2.0
}

impl Scene {
    pub(crate) fn setup_stress(&mut self) {
        let shapes = level_shapes(self.level);
        for (index, shape) in shapes.iter().take(shapes.len() - 1).enumerate() {
            self.album[index] = Some(shape.clone());
            self.found_shapes[index] = Some(index);
        }
        self.hint = Some((shapes.len() - 1, shapes.len() - 1));
        self.on.extend([(1, 1), (1, 2), (2, 2), (3, 2)]);
    }

    pub fn new(level: usize) -> Scene {
        let l = &LEVELS[level];
        let count = level_shapes(level).len();
        let c = (l.grid / 2, l.grid / 2);
        Scene {
            level,
            n: l.n,
            grid: l.grid,
            on: BTreeSet::new(),
            cursor: c,
            cursor_shown: (c.0 as f32, c.1 as f32),
            album: vec![None; count],
            found_shapes: vec![None; count],
            hint: None,
            phase: Phase::Build,
            time: 0.0,
            pulse: None,
            toast: None,
        }
    }

    fn slot_rect(&self, i: usize) -> raylib_sys::Rectangle {
        let count = self.album.len();
        let cols = match count {
            0..=2 => 2,
            3..=6 => 3,
            _ => 4,
        };
        let rows = count.div_ceil(cols);
        let (ax, ay, aw, ah) = ALBUM;
        let top = ay + 44.0;
        let gap = 10.0;
        let sw = (aw - 24.0 - gap * (cols as f32 - 1.0)) / cols as f32;
        let sh = ((ah - 56.0 - gap * (rows as f32 - 1.0)) / rows as f32).min(sw * 1.1);
        let row = i / cols;
        let in_row = if row == rows - 1 { count - row * cols } else { cols };
        let col = i % cols;
        let row_w = in_row as f32 * sw + (in_row as f32 - 1.0) * gap;
        let x0 = ax + (aw - row_w) / 2.0;
        rect(x0 + col as f32 * (sw + gap), top + row as f32 * (sh + gap), sw, sh)
    }

    fn slot_color(i: usize) -> Color {
        FRIENDS[i % FRIENDS.len()]
    }

    fn found(&self) -> usize {
        self.album.iter().filter(|s| s.is_some()).count()
    }

    fn say(&mut self, text: String, color: Color) {
        self.toast = Some((text, 0.0, color));
    }

    fn cells(&self) -> Cells {
        self.on.iter().copied().collect()
    }

    pub fn update(&mut self, lang: Lang, input: &Input, dt: f32, out: &mut Vec<Event>) {
        self.time += dt;
        if let Some(t) = &mut self.toast {
            t.1 += dt;
            if t.1 > 2.2 {
                self.toast = None;
            }
        }
        if let Some(p) = &mut self.pulse {
            p.1 += dt;
            if p.1 > 1.0 {
                self.pulse = None;
            }
        }
        let speed = 20.0;
        self.cursor_shown.0 = approach(self.cursor_shown.0, self.cursor.0 as f32, speed, dt);
        self.cursor_shown.1 = approach(self.cursor_shown.1, self.cursor.1 as f32, speed, dt);
        match &mut self.phase {
            Phase::Won => {}
            Phase::Check(t) => {
                *t += dt;
                if *t >= 0.16 || input.a {
                    self.judge(lang, out);
                }
            }
            Phase::Collect { cells, slot, t } => {
                *t += dt;
                if *t >= 0.5 || (*t > 0.10 && input.any) {
                    let (cells, slot) = (normalize(cells), *slot);
                    self.album[slot] = Some(cells);
                    self.pulse = Some((slot, 0.0));
                    out.push(Event::Sfx(Sfx::Chime(3 + self.found().min(6))));
                    let r = self.slot_rect(slot);
                    out.push(Event::Burst(r.x + r.width / 2.0, r.y + r.height / 2.0, Self::slot_color(slot)));
                    if self.hint.is_some_and(|(hint_slot, _)| hint_slot == slot) {
                        self.hint = None;
                    }
                    if self.found() == self.album.len() {
                        self.phase = Phase::Won;
                        out.push(Event::Won(tr(lang, LEVELS[self.level].win).to_string()));
                    } else {
                        self.phase = Phase::Build;
                    }
                }
            }
            Phase::Twin { t, slot, .. } => {
                *t += dt;
                let slot = *slot;
                if *t >= 1.70 || (*t > 0.18 && input.any) {
                    self.phase = Phase::Build;
                    self.pulse = Some((slot, 0.5));
                }
            }
            Phase::Build => self.build(lang, input, out),
        }
    }

    fn build(&mut self, lang: Lang, input: &Input, out: &mut Vec<Event>) {
        let g = self.grid;
        let before = self.cursor;
        if input.left {
            self.cursor.0 = (self.cursor.0 - 1).max(0);
        }
        if input.right {
            self.cursor.0 = (self.cursor.0 + 1).min(g - 1);
        }
        if input.up {
            self.cursor.1 = (self.cursor.1 - 1).max(0);
        }
        if input.down {
            self.cursor.1 = (self.cursor.1 + 1).min(g - 1);
        }
        if self.cursor != before {
            out.push(Event::Sfx(Sfx::Tick));
        }
        if input.a {
            if self.on.remove(&self.cursor) {
                out.push(Event::Sfx(Sfx::Boop));
            } else if self.on.len() < self.n {
                self.on.insert(self.cursor);
                out.push(Event::Sfx(Sfx::Pop));
                if self.on.len() == self.n {
                    if connected(&self.cells()) {
                        self.phase = Phase::Check(0.0);
                    } else {
                        out.push(Event::Sfx(Sfx::Oops));
                        self.say(tr(lang, T::PolyApart).to_string(), CORAL);
                    }
                }
            } else {
                out.push(Event::Sfx(Sfx::Oops));
                let text = if connected(&self.cells()) { T::PolyGoal } else { T::PolyApart };
                self.say(fill(tr(lang, text), &[("n", self.n.to_string())]), CORAL);
            }
        }
        if input.x {
            if let (Some(slot), Some(shape)) =
                (self.album.iter().position(Option::is_none), self.found_shapes.iter().position(Option::is_none))
            {
                self.hint = Some((slot, shape));
                self.pulse = Some((slot, 0.0));
                out.push(Event::Sfx(Sfx::Chime(4)));
                self.say(tr(lang, T::PolyHint).to_string(), SKY);
            }
        }
    }

    fn judge(&mut self, lang: Lang, out: &mut Vec<Event>) {
        let cells = self.cells();
        let canon = canonical(&cells);
        let shape_index = level_shapes(self.level).binary_search(&canon).expect("connected level shape");
        self.on.clear();
        if let Some(slot) = self.found_shapes[shape_index] {
            let twin = self.album[slot].clone().unwrap_or_default();
            let sym = symmetry(&cells, &twin).unwrap_or(0);
            out.push(Event::Sfx(Sfx::Whoosh));
            self.say(tr(lang, T::PolyDup).to_string(), SKY);
            self.phase = Phase::Twin { cells, slot, sym, t: 0.0 };
        } else {
            let slot = match self.hint {
                Some((slot, hinted)) if hinted == shape_index => slot,
                hint => (0..self.album.len())
                    .find(|&index| self.album[index].is_none() && hint.is_none_or(|(slot, _)| slot != index))
                    .expect("unreserved slot for new shape"),
            };
            self.found_shapes[shape_index] = Some(slot);
            out.push(Event::Sfx(Sfx::Whoosh));
            self.say(tr(lang, T::PolyNew).to_string(), MINT);
            self.phase = Phase::Collect { cells, slot, t: 0.0 };
        }
    }

    pub fn draw(&self, ctx: &Ctx) {
        if ctx.theme == ui::Theme::Play {
            gradient(rect(0.0, 0.0, W, H), CREAM, PEACH);
        } else {
            ui::workbench(ctx.theme);
        }
        let level = &LEVELS[self.level];
        let note = format!("{}/{}", self.found(), self.album.len());
        ui::header(ctx, ctx.t(level.name), SKY, Some(&note));
        ui::bubble(ctx, &fill(ctx.t(T::PolyGoal), &[("n", self.n.to_string())]), 70.0, SKY);
        self.draw_board(ctx);
        self.draw_album(ctx);
        self.draw_moving(ctx);
        if let Some((text, age, color)) = &self.toast {
            ui::toast(ctx, text, W / 2.0, 422.0, *age, 2.2, *color);
        }
        ui::hints(
            ctx,
            &[
                (Btn::A, ctx.t(T::HintSquare)),
                (Btn::X, ctx.t(T::HintHint)),
                (Btn::Y, ctx.t(T::HintSource)),
                (Btn::B, ctx.t(T::HintMenu)),
            ],
        );
    }

    fn draw_board(&self, ctx: &Ctx) {
        let g = self.grid;
        let (bx, by) = (board_x(g), board_y(g));
        let size = g as f32 * CELL;
        let playful = ctx.theme == ui::Theme::Play;
        let frame = rect(bx - 12.0, by - 12.0, size + 24.0, size + 24.0);
        if playful {
            panel(frame, 18.0, PAPER);
        } else {
            ui::work_panel(frame, ctx.theme, false);
        }
        for y in 0..g {
            for x in 0..g {
                rounded(
                    rect(bx + x as f32 * CELL + 4.0, by + y as f32 * CELL + 4.0, CELL - 8.0, CELL - 8.0),
                    if playful { 8.0 } else { 2.0 },
                    if playful { fade(LINE, 0.6) } else { ctx.theme.bg() },
                );
            }
        }
        let cells = self.cells();
        let complete = cells.len() == self.n;
        let apart = complete && !connected(&cells);
        let color = if apart { mix(CORAL, PAPER, 0.25) } else { Self::slot_color(self.found()) };
        let jiggle = match self.phase {
            Phase::Check(t) => (t * 30.0).sin() * 3.0,
            _ => 0.0,
        };
        shape(&cells, bx, by - jiggle.abs(), CELL, color, ctx.time, playful);
        if matches!(self.phase, Phase::Build) {
            let (cx, cy) = self.cursor_shown;
            let pulse = (ctx.time * 6.0).sin() * 2.0;
            let r = rect(bx + cx * CELL - pulse, by + cy * CELL - pulse, CELL + pulse * 2.0, CELL + pulse * 2.0);
            rounded_outline(r, 14.0, 4.0, INK);
            rounded_outline(rect(r.x + 3.0, r.y + 3.0, r.width - 6.0, r.height - 6.0), 11.0, 2.0, SUN);
        }
        let count = format!("{} / {}", cells.len(), self.n);
        ctx.fonts.draw(&count, bx + size / 2.0, by + size + 27.0, 17.0, ctx.theme.muted(), Align::Center);
    }

    fn draw_album(&self, ctx: &Ctx) {
        let (ax, ay, aw, ah) = ALBUM;
        let playful = ctx.theme == ui::Theme::Play;
        let frame = rect(ax, ay, aw, ah);
        if playful {
            panel(frame, 18.0, PAPER);
        } else {
            ui::work_panel(frame, ctx.theme, false);
        }
        ctx.fonts.draw(ctx.t(T::Album), ax + 20.0, ay + 24.0, 20.0, ctx.theme.ink(), Align::Left);
        let note = format!("{}/{}", self.found(), self.album.len());
        ctx.fonts.draw(&note, ax + aw - 20.0, ay + 24.0, 17.0, ctx.theme.muted(), Align::Right);
        for i in 0..self.album.len() {
            let r = self.slot_rect(i);
            let pulse = match self.pulse {
                Some((p, t)) if p == i => (1.0 - t).max(0.0),
                _ => 0.0,
            };
            let grow = pulse * 4.0 * (t_wave(pulse));
            let rr = rect(r.x - grow, r.y - grow, r.width + grow * 2.0, r.height + grow * 2.0);
            let filled = self.album[i].is_some();
            let radius = if playful { 12.0 } else { 5.0 };
            rounded(
                rr,
                radius,
                if filled { mix(Self::slot_color(i), ctx.theme.surface(), 0.82) } else { ctx.theme.bg() },
            );
            if pulse > 0.0 {
                rounded_outline(rr, radius, 3.0, fade(Self::slot_color(i), pulse));
            }
            let fit = |cells: &[(i32, i32)]| {
                let (w, h) = extent(cells);
                ((r.width - 14.0) / w as f32).min((r.height - 14.0) / h as f32).min(26.0)
            };
            match &self.album[i] {
                Some(cells) => {
                    let s = fit(cells);
                    shape_centred(
                        cells,
                        r.x + r.width / 2.0,
                        r.y + r.height / 2.0,
                        s,
                        Self::slot_color(i),
                        ctx.time,
                        false,
                    );
                }
                None => {
                    if let Some((_, hinted)) = self.hint.filter(|(slot, _)| *slot == i) {
                        let cells = &level_shapes(self.level)[hinted];
                        let s = fit(cells);
                        let (w, h) = extent(cells);
                        let (ox, oy) =
                            (r.x + r.width / 2.0 - w as f32 * s / 2.0, r.y + r.height / 2.0 - h as f32 * s / 2.0);
                        for (x, y) in cells {
                            rounded(
                                rect(ox + *x as f32 * s + 1.5, oy + *y as f32 * s + 1.5, s - 3.0, s - 3.0),
                                s * 0.22,
                                fade(SKY, 0.35 + 0.15 * (ctx.time * 3.0).sin()),
                            );
                        }
                    } else {
                        ctx.fonts.draw(
                            "?",
                            r.x + r.width / 2.0,
                            r.y + r.height / 2.0,
                            24.0,
                            fade(INK_SOFT, 0.5),
                            Align::Center,
                        );
                    }
                }
            }
        }
    }

    fn draw_moving(&self, ctx: &Ctx) {
        let g = self.grid;
        let (bx, by) = (board_x(g), board_y(g));
        match &self.phase {
            Phase::Collect { cells, slot, t } => {
                let k = ease_in_out(t / 0.5);
                let norm = normalize(cells);
                let (w, h) = extent(&norm);
                let mx = cells.iter().map(|c| c.0).min().unwrap_or(0);
                let my = cells.iter().map(|c| c.1).min().unwrap_or(0);
                let from = (bx + (mx as f32 + w as f32 / 2.0) * CELL, by + (my as f32 + h as f32 / 2.0) * CELL);
                let r = self.slot_rect(*slot);
                let to = (r.x + r.width / 2.0, r.y + r.height / 2.0);
                let s_to = ((r.width - 14.0) / w as f32).min((r.height - 14.0) / h as f32).min(26.0);
                let s = CELL + (s_to - CELL) * k;
                let arc = (k * std::f32::consts::PI).sin() * 70.0;
                let (x, y) = (from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k - arc);
                shape_centred(&norm, x, y, s, Self::slot_color(*slot), ctx.time, ctx.theme == ui::Theme::Play);
            }
            Phase::Twin { cells, slot, sym, t } => {
                let flip = *sym >= 4;
                let turns = (*sym % 4) as f32;
                let angle = if turns == 3.0 { -90.0 } else { turns * 90.0 };
                let norm = normalize(cells);
                let (w, h) = extent(&norm);
                let mx = cells.iter().map(|c| c.0).min().unwrap_or(0);
                let my = cells.iter().map(|c| c.1).min().unwrap_or(0);
                let from = (bx + (mx as f32 + w as f32 / 2.0) * CELL, by + (my as f32 + h as f32 / 2.0) * CELL);
                let centre = (bx + g as f32 * CELL / 2.0, by + g as f32 * CELL / 2.0);
                let k_move = ease_in_out(t / 0.3);
                let (x, y) = (from.0 + (centre.0 - from.0) * k_move, from.1 + (centre.1 - from.1) * k_move);
                let color = Self::slot_color(*slot);
                let flip_t = ((t - 0.25) / 0.35).clamp(0.0, 1.0);
                let turn_t = ease_in_out((t - if flip { 0.62 } else { 0.25 }) / 0.43);
                let (body, sx) = if flip && flip_t >= 0.5 {
                    (normalize(&transform(&norm, 4)), (flip_t * std::f32::consts::PI).cos().abs())
                } else if flip {
                    (norm.clone(), (flip_t * std::f32::consts::PI).cos().abs())
                } else {
                    (norm.clone(), 1.0)
                };
                let fade_out = 1.0 - ((t - 1.45) / 0.25).clamp(0.0, 1.0);
                let scale = 0.9 * (0.4 + 0.6 * fade_out);
                let (bw, bh) = extent(&body);
                let (ox, oy) = (-bw as f32 * CELL / 2.0, -bh as f32 * CELL / 2.0);
                let rot = angle * turn_t;
                with_transform(x, y, rot, sx * scale, scale, || {
                    shape(&body, ox, oy, CELL, fade(color, fade_out), ctx.time, false);
                });
                // Faces stay upright while their shape turns.
                if fade_out > 0.5 && ctx.theme == ui::Theme::Play {
                    let (sin, cos) = rot.to_radians().sin_cos();
                    for (i, (cx, cy)) in body.iter().enumerate() {
                        let lx = (ox + (*cx as f32 + 0.5) * CELL) * sx * scale;
                        let ly = (oy + (*cy as f32 + 0.55) * CELL) * scale;
                        let (fx, fy) = (x + lx * cos - ly * sin, y + lx * sin + ly * cos);
                        let blink = ((ctx.time * 0.6) + i as f32 * 0.37).rem_euclid(1.0) < 0.05;
                        face(fx, fy, CELL * 0.8 * scale * sx.max(0.2), (0.0, 0.2), 1.0, blink);
                    }
                }
                let r = self.slot_rect(*slot);
                let glow = 0.5 + 0.5 * (ctx.time * 8.0).sin();
                rounded_outline(
                    rect(r.x - 4.0, r.y - 4.0, r.width + 8.0, r.height + 8.0),
                    14.0,
                    4.0,
                    fade(color, glow),
                );
            }
            _ => {}
        }
    }
}

fn t_wave(x: f32) -> f32 {
    (x * std::f32::consts::PI).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_free_polyominoes() {
        let counts: Vec<usize> = (1..=6).map(|n| enumerate(n).len()).collect();
        assert_eq!(counts, vec![1, 1, 2, 5, 12, 35]);
    }

    #[test]
    fn levels_fit_their_boards_and_albums() {
        for l in &LEVELS {
            for s in enumerate(l.n) {
                let (w, h) = extent(&s);
                assert!(w.max(h) <= l.grid, "a shape of {} does not fit a {} board", l.n, l.grid);
            }
        }
    }

    #[test]
    fn turned_and_flipped_shapes_share_a_canonical_form() {
        let l = vec![(0, 0), (0, 1), (0, 2), (1, 2)];
        for s in 0..8 {
            let t = transform(&l, s);
            assert_eq!(canonical(&t), canonical(&l));
            let back = symmetry(&l, &t).expect("a symmetry");
            assert_eq!(normalize(&transform(&l, back)), normalize(&t));
        }
        let square = vec![(0, 0), (1, 0), (0, 1), (1, 1)];
        assert_ne!(canonical(&square), canonical(&l));
    }

    #[test]
    fn symmetry_prefers_turning_over_flipping() {
        let t = vec![(0, 0), (1, 0), (2, 0), (1, 1)];
        let turned = transform(&t, 1);
        assert_eq!(symmetry(&t, &turned), Some(1));
        let back = transform(&t, 3);
        assert_eq!(symmetry(&t, &back), Some(3));
        assert_eq!(symmetry(&t, &t), Some(0));
    }

    #[test]
    fn quarter_turn_is_clockwise_on_screen() {
        // Right (+x) turns to down (+y) when y grows downwards.
        assert_eq!(transform(&[(1, 0)], 1), vec![(0, 1)]);
    }

    #[test]
    fn connectivity_is_edge_to_edge() {
        assert!(connected(&[(0, 0), (1, 0), (1, 1)]));
        assert!(!connected(&[(0, 0), (1, 1)]), "corners do not hold hands");
        assert!(!connected(&[(0, 0), (2, 0), (1, 1)]));
    }
}
