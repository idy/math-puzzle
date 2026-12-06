//! Magic Squares, after Ed Pegg Jr.'s "Times Square Magic" on MathPuzzle.com.
//!
//! Fill a grid so that every row, column and both diagonals add up to the
//! same total. It starts with Lo Shu, the 3×3 square, nearly filled in, works
//! up to Dürer's 4×4 square with only the date 1514 left on it, and ends
//! with a multiplicative square where every line multiplies to 4096: the
//! numbers are powers of two, so multiplying them adds their exponents.

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::text::Align;
use crate::tray::Tray;
use crate::ui::{self, Btn, Ctx, Theme};
use raylib_sys::Color;

pub const ID: &str = "magic";

pub struct Level {
    pub n: usize,
    pub name: T,
    pub rules: T,
    pub win: T,
    pub theme: Theme,
    /// Lines multiply rather than add.
    pub product: bool,
    /// Numbers already in the grid, by cell (row-major).
    pub givens: &'static [(usize, u32)],
}

pub const LEVELS: [Level; 6] = [
    Level {
        n: 3,
        name: T::M1Name,
        rules: T::M1Rules,
        win: T::M1Win,
        theme: Theme::Play,
        product: false,
        givens: &[(0, 4), (2, 2), (4, 5), (6, 8), (8, 6)],
    },
    Level {
        n: 3,
        name: T::M2Name,
        rules: T::M2Rules,
        win: T::M2Win,
        theme: Theme::Play,
        product: false,
        givens: &[(0, 2), (5, 1)],
    },
    Level {
        n: 3,
        name: T::M3Name,
        rules: T::M3Rules,
        win: T::M3Win,
        theme: Theme::Studio,
        product: false,
        givens: &[],
    },
    Level {
        n: 4,
        name: T::M4Name,
        rules: T::M4Rules,
        win: T::M4Win,
        theme: Theme::Studio,
        product: false,
        givens: &[(0, 16), (4, 5), (8, 9), (10, 7), (12, 4), (13, 15), (14, 14), (15, 1)],
    },
    Level {
        n: 4,
        name: T::M5Name,
        rules: T::M5Rules,
        win: T::M5Win,
        theme: Theme::Expert,
        product: false,
        givens: &[(13, 15), (14, 14)],
    },
    Level { n: 3, name: T::M6Name, rules: T::M6Rules, win: T::M6Win, theme: Theme::Expert, product: true, givens: &[] },
];

impl Level {
    pub fn values(&self) -> Vec<u32> {
        if self.product {
            (0..9).map(|e| 1 << e).collect()
        } else {
            (1..=(self.n * self.n) as u32).collect()
        }
    }

    pub fn target(&self) -> u64 {
        if self.product {
            4096
        } else {
            let n = self.n as u64;
            n * (n * n + 1) / 2
        }
    }

    fn combine(&self, values: impl Iterator<Item = u32>) -> u64 {
        if self.product {
            values.map(u64::from).product()
        } else {
            values.map(u64::from).sum()
        }
    }

    fn start(&self) -> Vec<Option<u32>> {
        let mut cells = vec![None; self.n * self.n];
        for &(cell, value) in self.givens {
            cells[cell] = Some(value);
        }
        cells
    }
}

/// The rows, columns and two diagonals of an n×n grid, as cell indices.
pub fn lines(n: usize) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = (0..n).map(|r| (0..n).map(|c| r * n + c).collect()).collect();
    out.extend((0..n).map(|c| (0..n).map(|r| r * n + c).collect()));
    out.push((0..n).map(|i| i * n + i).collect());
    out.push((0..n).map(|i| i * n + n - 1 - i).collect());
    out
}

/// The cell `cell` of an n×n grid moves to under symmetry `s` in 0..8:
/// transposed when `s & 4`, rows reversed when `s & 1`, columns when `s & 2`.
fn turn(n: usize, s: usize, cell: usize) -> usize {
    let (r, c) = (cell / n, cell % n);
    let (r, c) = if s & 4 != 0 { (c, r) } else { (r, c) };
    let r = if s & 1 != 0 { n - 1 - r } else { r };
    let c = if s & 2 != 0 { n - 1 - c } else { c };
    r * n + c
}

/// How many cells the solver may try before giving up on a square.
const BUDGET: u32 = 300_000;

/// Completes `cells` into a magic square for `level`, keeping every number
/// already placed, or None when no square has them all (or the search runs
/// out of budget).
pub fn solve(level: &Level, cells: &[Option<u32>]) -> Option<Vec<u32>> {
    let n = level.n;
    // A magic square stays magic when turned or flipped: search in the
    // orientation that puts the placed numbers first.
    let score = |s: usize| -> usize {
        (0..n * n).filter(|&c| cells[c].is_some()).map(|c| (n * n - turn(n, s, c)).pow(2)).sum()
    };
    let s = (0..8).max_by_key(|&s| (score(s), std::cmp::Reverse(s))).unwrap_or(0);
    let mut turned = vec![None; n * n];
    for (cell, value) in cells.iter().enumerate() {
        turned[turn(n, s, cell)] = *value;
    }
    let found = solve_rows(level, &turned)?;
    Some((0..n * n).map(|cell| found[turn(n, s, cell)]).collect())
}

fn solve_rows(level: &Level, cells: &[Option<u32>]) -> Option<Vec<u32>> {
    let n = level.n;
    let values = level.values();
    // A product square is an additive one in the exponents.
    let weights: Vec<u32> = values.iter().map(|&v| if level.product { v.trailing_zeros() } else { v }).collect();
    let target = if level.product { 3 * (n * n - 1) as u32 / 2 } else { level.target() as u32 };
    let mut grid: Vec<Option<usize>> = vec![None; n * n];
    let mut used = 0u32;
    for (cell, value) in cells.iter().enumerate() {
        if let Some(v) = value {
            let k = values.iter().position(|x| x == v)?;
            if used & 1 << k != 0 {
                return None;
            }
            used |= 1 << k;
            grid[cell] = Some(k);
        }
    }
    let fixed: Vec<bool> = grid.iter().map(Option::is_some).collect();

    struct Search<'a> {
        n: usize,
        target: u32,
        weights: &'a [u32],
        fixed: &'a [bool],
        grid: Vec<Option<usize>>,
        used: u32,
        budget: u32,
    }

    impl Search<'_> {
        fn sum(&self, cells: impl Iterator<Item = usize>) -> u32 {
            cells.filter_map(|c| self.grid[c]).map(|k| self.weights[k]).sum()
        }

        /// Whether `need` can still be made from `slots` numbers that are
        /// neither used nor `except`.
        fn reachable(&self, need: u32, slots: usize, except: usize) -> bool {
            if slots == 0 {
                return need == 0;
            }
            let mut free: Vec<u32> = (0..self.weights.len())
                .filter(|&k| k != except && self.used & 1 << k == 0)
                .map(|k| self.weights[k])
                .collect();
            if free.len() < slots {
                return false;
            }
            free.sort_unstable();
            let low: u32 = free[..slots].iter().sum();
            let high: u32 = free[free.len() - slots..].iter().sum();
            (low..=high).contains(&need)
        }

        /// Whether a line with `have` so far (including the new number),
        /// `left` cells still to fill after it, can still hit the target.
        fn line_ok(&self, have: u32, left: usize, free_left: usize, k: usize) -> bool {
            if have > self.target {
                return false;
            }
            if left == 0 {
                return have == self.target;
            }
            // Fixed cells ahead are already counted in `have`.
            free_left == 0 && have == self.target || free_left > 0 && self.reachable(self.target - have, free_left, k)
        }

        fn fits(&self, pos: usize, k: usize) -> bool {
            let n = self.n;
            let w = self.weights[k];
            let (r, c) = (pos / n, pos % n);
            let ahead = |cells: Vec<usize>| -> (u32, usize) {
                let fixed_sum = cells
                    .iter()
                    .filter(|&&x| self.fixed[x])
                    .filter_map(|&x| self.grid[x])
                    .map(|x| self.weights[x])
                    .sum();
                (fixed_sum, cells.iter().filter(|&&x| !self.fixed[x]).count())
            };
            let check = |done: u32, rest: Vec<usize>| {
                let left = rest.len();
                let (fixed_sum, free_left) = ahead(rest);
                self.line_ok(done + w + fixed_sum, left, free_left, k)
            };
            check(self.sum((0..c).map(|j| r * n + j)), (c + 1..n).map(|j| r * n + j).collect())
                && check(self.sum((0..r).map(|i| i * n + c)), (r + 1..n).map(|i| i * n + c).collect())
                && (r != c || check(self.sum((0..r).map(|i| i * n + i)), (r + 1..n).map(|i| i * n + i).collect()))
                && (r + c != n - 1
                    || check(
                        self.sum((0..r).map(|i| i * n + n - 1 - i)),
                        (r + 1..n).map(|i| i * n + n - 1 - i).collect(),
                    ))
        }

        fn go(&mut self, pos: usize) -> bool {
            if pos == self.n * self.n {
                return true;
            }
            if self.budget == 0 {
                return false;
            }
            self.budget -= 1;
            if self.fixed[pos] {
                let k = self.grid[pos].unwrap_or(0);
                return self.fits(pos, k) && self.go(pos + 1);
            }
            for k in 0..self.weights.len() {
                if self.used & 1 << k == 0 && self.fits(pos, k) {
                    self.grid[pos] = Some(k);
                    self.used |= 1 << k;
                    if self.go(pos + 1) {
                        return true;
                    }
                    self.used &= !(1 << k);
                    self.grid[pos] = None;
                }
            }
            false
        }
    }

    let mut search = Search { n, target, weights: &weights, fixed: &fixed, grid, used, budget: BUDGET };
    search.go(0).then(|| search.grid.iter().map(|k| values[k.unwrap_or(0)]).collect())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Open,
    Good,
    Bad,
}

pub struct Scene {
    pub level: usize,
    cells: Vec<Option<u32>>,
    fixed: Vec<bool>,
    cursor: usize,
    tray: Tray,
    picking: bool,
    time: f32,
    toast: Option<(String, f32, Color)>,
    glow: Vec<f32>,
    pop: Vec<f32>,
    won: bool,
}

fn cell_size(n: usize) -> f32 {
    if n == 3 {
        80.0
    } else {
        62.0
    }
}

const GX: f32 = 40.0;
const GY: f32 = 104.0;
const PANEL_X: f32 = 372.0;

impl Scene {
    pub fn new(level: usize) -> Scene {
        let l = &LEVELS[level];
        let cells = l.start();
        let fixed = cells.iter().map(Option::is_some).collect();
        let count = l.n * l.n;
        let cursor = (0..count).find(|&c| cells[c].is_none()).unwrap_or(0);
        Scene {
            level,
            cells,
            fixed,
            cursor,
            tray: Tray::new(l.values(), if l.n == 3 { 3 } else { 4 }),
            picking: false,
            time: 0.0,
            toast: None,
            glow: vec![9.0; 2 * l.n + 2],
            pop: vec![9.0; count],
            won: false,
        }
    }

    fn l(&self) -> &'static Level {
        &LEVELS[self.level]
    }

    fn used(&self, v: u32) -> bool {
        self.cells.contains(&Some(v))
    }

    fn say(&mut self, text: &str, color: Color) {
        self.toast = Some((text.to_string(), 0.0, color));
    }

    fn line_value(&self, line: &[usize]) -> Option<u64> {
        let filled: Vec<u32> = line.iter().filter_map(|&c| self.cells[c]).collect();
        (!filled.is_empty()).then(|| self.l().combine(filled.into_iter()))
    }

    fn state(&self, line: &[usize]) -> State {
        let full = line.iter().all(|&c| self.cells[c].is_some());
        match self.line_value(line) {
            Some(v) if full && v == self.l().target() => State::Good,
            Some(v) if full || v > self.l().target() => State::Bad,
            _ => State::Open,
        }
    }

    fn states(&self) -> Vec<State> {
        lines(self.l().n).iter().map(|line| self.state(line)).collect()
    }

    /// Cancels picking a number; true when there was one to cancel.
    pub fn cancel(&mut self) -> bool {
        std::mem::replace(&mut self.picking, false)
    }

    pub fn update(&mut self, lang: Lang, input: &Input, dt: f32, out: &mut Vec<Event>) {
        self.time += dt;
        if let Some(t) = &mut self.toast {
            t.1 += dt;
            if t.1 > 2.4 {
                self.toast = None;
            }
        }
        for g in self.glow.iter_mut().chain(self.pop.iter_mut()) {
            *g += dt;
        }
        if self.won {
            return;
        }
        if self.picking {
            if self.tray.nav(input) {
                out.push(Event::Sfx(Sfx::Tick));
            }
            if input.a {
                let v = self.tray.value();
                if self.used(v) {
                    out.push(Event::Sfx(Sfx::Oops));
                    self.say(tr(lang, T::NumberUsed), CORAL);
                } else {
                    self.picking = false;
                    self.place(self.cursor, v, lang, out);
                }
            }
            return;
        }
        let n = self.l().n;
        let (mut r, mut c) = (self.cursor / n, self.cursor % n);
        if input.left && c > 0 {
            c -= 1;
        }
        if input.right && c + 1 < n {
            c += 1;
        }
        if input.up && r > 0 {
            r -= 1;
        }
        if input.down && r + 1 < n {
            r += 1;
        }
        if r * n + c != self.cursor {
            self.cursor = r * n + c;
            out.push(Event::Sfx(Sfx::Tick));
        }
        if input.a {
            if self.fixed[self.cursor] {
                out.push(Event::Sfx(Sfx::Oops));
                self.say(tr(lang, T::NumberGiven), SKY);
            } else if self.cells[self.cursor].take().is_some() {
                out.push(Event::Sfx(Sfx::Boop));
            } else {
                self.picking = true;
                let cells = &self.cells;
                self.tray.select_free(|v| cells.contains(&Some(v)));
                out.push(Event::Sfx(Sfx::Pop));
            }
        }
        if input.x {
            self.hint(lang, out);
        }
    }

    fn place(&mut self, cell: usize, value: u32, lang: Lang, out: &mut Vec<Event>) {
        let before = self.states();
        self.cells[cell] = Some(value);
        self.pop[cell] = 0.0;
        out.push(Event::Sfx(Sfx::Pop));
        let after = self.states();
        let all = lines(self.l().n);
        let mut good = 0;
        for (i, line) in all.iter().enumerate() {
            if after[i] == State::Good && before[i] != State::Good {
                self.glow[i] = 0.0;
                good += 1;
                let (x, y) = self.line_centre(line);
                out.push(Event::Burst(x, y, MINT));
            }
        }
        if good > 0 {
            let done = after.iter().filter(|s| **s == State::Good).count();
            out.push(Event::Sfx(Sfx::Chime(2 + done.min(7))));
        }
        if self.cells.iter().all(Option::is_some) {
            if after.iter().all(|s| *s == State::Good) {
                self.won = true;
                out.push(Event::Won(tr(lang, self.l().win).to_string()));
            } else {
                out.push(Event::Sfx(Sfx::Oops));
                self.say(tr(lang, T::MagicAlmost), CORAL);
            }
        }
    }

    fn hint(&mut self, lang: Lang, out: &mut Vec<Event>) {
        let n = self.l().n;
        let near = |cell: usize, cursor: usize| (cell / n).abs_diff(cursor / n) + (cell % n).abs_diff(cursor % n);
        let cursor = self.cursor;
        if let Some(answer) = solve(self.l(), &self.cells) {
            if let Some(cell) = (0..n * n).filter(|&c| self.cells[c].is_none()).min_by_key(|&c| near(c, cursor)) {
                self.cursor = cell;
                out.push(Event::Sfx(Sfx::Chime(4)));
                self.say(tr(lang, T::NumberHintPlace), SKY);
                self.place(cell, answer[cell], lang, out);
            }
        } else if let Some(answer) = solve(self.l(), &self.l().start()) {
            let wrong = (0..n * n)
                .filter(|&c| !self.fixed[c] && self.cells[c].is_some_and(|v| v != answer[c]))
                .min_by_key(|&c| near(c, cursor));
            if let Some(cell) = wrong {
                self.cursor = cell;
                self.cells[cell] = None;
                out.push(Event::Sfx(Sfx::Whoosh));
                self.say(tr(lang, T::NumberHintMove), SKY);
            }
        }
    }

    fn cell_rect(&self, cell: usize) -> raylib_sys::Rectangle {
        let n = self.l().n;
        let s = cell_size(n);
        rect(GX + (cell % n) as f32 * s, GY + (cell / n) as f32 * s, s, s)
    }

    fn line_centre(&self, line: &[usize]) -> (f32, f32) {
        let a = self.cell_rect(line[0]);
        let b = self.cell_rect(line[line.len() - 1]);
        ((a.x + b.x + a.width) / 2.0, (a.y + b.y + a.height) / 2.0)
    }

    pub fn draw(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let l = self.l();
        if theme == Theme::Play {
            gradient(rect(0.0, 0.0, W, H), CREAM, PEACH);
        } else {
            ui::workbench(theme);
        }
        let filled = self.cells.iter().filter(|c| c.is_some()).count();
        ui::header(ctx, ctx.t(l.name), GRAPE, Some(&format!("{filled}/{}", l.n * l.n)));
        self.draw_grid(ctx);
        self.draw_panel(ctx);
        if let Some((text, age, color)) = &self.toast {
            ui::toast(ctx, text, W / 2.0, 418.0, *age, 2.4, *color);
        }
        if self.picking {
            ui::hints(
                ctx,
                &[(Btn::Dpad, ctx.t(T::HintPickNumber)), (Btn::A, ctx.t(T::TilePlace)), (Btn::B, ctx.t(T::HintCancel))],
            );
        } else {
            ui::hints(
                ctx,
                &[
                    (Btn::A, ctx.t(T::HintFill)),
                    (Btn::X, ctx.t(T::HintHint)),
                    (Btn::Y, ctx.t(T::HintSource)),
                    (Btn::B, ctx.t(T::HintMenu)),
                ],
            );
        }
    }

    fn pill_bg(&self, ctx: &Ctx, x: f32, y: f32, line: &[usize]) -> (String, Color) {
        let theme = ctx.theme;
        let state = self.state(line);
        let text = self.line_value(line).map_or("·".to_string(), |v| v.to_string());
        let size = 15.0;
        let w = ctx.fonts.width(&text, size).max(18.0) + 16.0;
        let r = rect(x - w / 2.0, y - 11.0, w, 22.0);
        let (fill, ink) = match state {
            State::Good => (MINT, PAPER),
            State::Bad => (CORAL, PAPER),
            State::Open if theme == Theme::Play => (fade(PAPER, 0.85), INK_SOFT),
            State::Open => (theme.surface(), theme.muted()),
        };
        rounded(r, if theme == Theme::Play { 11.0 } else { 4.0 }, fill);
        (text, ink)
    }

    fn draw_grid(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let l = self.l();
        let n = l.n;
        let s = cell_size(n);
        let size = s * n as f32;
        let frame = rect(GX - 10.0, GY - 10.0, size + 20.0, size + 20.0);
        if theme == Theme::Play {
            panel(frame, 20.0, PAPER);
        } else {
            ui::work_panel(frame, theme, false);
        }
        let all = lines(n);
        for (i, line) in all.iter().enumerate() {
            let g = self.glow[i];
            if g < 1.2 {
                let a = self.cell_rect(line[0]);
                let b = self.cell_rect(line[n - 1]);
                let alpha = 0.55 * (1.0 - g / 1.2);
                stroke(a.x + s / 2.0, a.y + s / 2.0, b.x + s / 2.0, b.y + s / 2.0, s * 0.7, fade(MINT, alpha));
            }
        }
        let big = if n == 3 { 34.0 } else { 27.0 };
        // Pass 1: all cell shapes in ShapeAtlas batch.
        for cell in 0..n * n {
            let r = self.cell_rect(cell);
            let inner = rect(r.x + 4.0, r.y + 4.0, r.width - 8.0, r.height - 8.0);
            let pop = ease_out_back((self.pop[cell] / 0.3).min(1.0));
            match self.cells[cell] {
                None => rounded(
                    inner,
                    if theme == Theme::Play { 12.0 } else { 3.0 },
                    match theme {
                        Theme::Play => fade(LINE, 0.55),
                        _ => theme.bg(),
                    },
                ),
                Some(v) => {
                    let (cx, cy) = (inner.x + inner.width / 2.0, inner.y + inner.height / 2.0);
                    let (bw, bh) = (inner.width * pop, inner.height * pop);
                    let bx = cx - bw / 2.0;
                    let by = cy - bh / 2.0;
                    if theme == Theme::Play {
                        let fill = if self.fixed[cell] { WOOD } else { value_color(l, v) };
                        rounded(rect(bx, by + 3.0 * pop, bw, bh), 12.0 * pop, fade(INK, 0.12));
                        rounded(rect(bx, by, bw, bh), 12.0 * pop, fill);
                    } else {
                        let fill = if self.fixed[cell] { theme.bg() } else { theme.surface() };
                        rounded(rect(bx, by, bw, bh), 3.0 * pop, fill);
                        if !self.fixed[cell] {
                            rounded(rect(bx, by + bh - 3.0 * pop, bw, 3.0 * pop), 1.0 * pop, value_color(l, v));
                        }
                    }
                }
            }
        }
        let r = self.cell_rect(self.cursor);
        let pulse = (ctx.time * 6.0).sin() * 1.5;
        let o = rect(r.x + 1.0 - pulse, r.y + 1.0 - pulse, r.width - 2.0 + pulse * 2.0, r.height - 2.0 + pulse * 2.0);
        if !self.won {
            let ring = if self.picking {
                SUN
            } else if theme == Theme::Play {
                INK
            } else {
                theme.accent()
            };
            rounded_outline(
                o,
                if theme == Theme::Play { 14.0 } else { 5.0 },
                if self.picking { 5.0 } else { 3.5 },
                ring,
            );
        }
        let dim = fade(if theme == Theme::Play { INK_SOFT } else { theme.muted() }, 0.4);
        dashed(GX + size + 6.0, GY + size + 6.0, GX + size + 18.0, GY + size + 18.0, 2.0, 3.0, dim);
        dashed(GX + size + 6.0, GY - 6.0, GX + size + 18.0, GY - 14.0, 2.0, 3.0, dim);
        // Pill backgrounds in the same ShapeAtlas batch.
        let mut pill_labels = Vec::with_capacity(2 * n + 2);
        for i in 0..n {
            let (px, py) = (GX + size + 36.0, GY + (i as f32 + 0.5) * s);
            let (text, ink) = self.pill_bg(ctx, px, py, &all[i]);
            pill_labels.push((px, py, text, ink));
            let (px, py) = (GX + (i as f32 + 0.5) * s, GY + size + 30.0);
            let (text, ink) = self.pill_bg(ctx, px, py, &all[n + i]);
            pill_labels.push((px, py, text, ink));
        }
        for (px, py, idx) in [(GX + size + 36.0, GY + size + 30.0, 2 * n), (GX + size + 36.0, GY - 18.0, 2 * n + 1)] {
            let (text, ink) = self.pill_bg(ctx, px, py, &all[idx]);
            pill_labels.push((px, py, text, ink));
        }
        // Pass 2: all cell numbers and pill labels.
        for cell in 0..n * n {
            let Some(v) = self.cells[cell] else { continue };
            let r = self.cell_rect(cell);
            let inner = rect(r.x + 4.0, r.y + 4.0, r.width - 8.0, r.height - 8.0);
            let pop = ease_out_back((self.pop[cell] / 0.3).min(1.0));
            let label = v.to_string();
            let font_size = if label.len() >= 3 { big * 0.8 } else { big };
            let (cx, cy) = (inner.x + inner.width / 2.0, inner.y + inner.height / 2.0);
            let ink = if theme == Theme::Play {
                if self.fixed[cell] {
                    INK
                } else {
                    PAPER
                }
            } else if self.fixed[cell] {
                theme.muted()
            } else {
                theme.ink()
            };
            if (pop - 1.0).abs() > 1e-3 {
                with_transform(cx, cy, 0.0, pop, pop, || {
                    ctx.fonts.draw(&label, 0.0, 0.0, font_size, ink, Align::Center);
                });
            } else {
                ctx.fonts.draw(&label, cx, cy, font_size, ink, Align::Center);
            }
        }
        for (px, py, text, ink) in pill_labels {
            ctx.fonts.draw(&text, px, py, 15.0, ink, Align::Center);
        }
    }

    fn draw_panel(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let l = self.l();
        let goal = rect(PANEL_X, 72.0, W - PANEL_X - 20.0, 96.0);
        if theme == Theme::Play {
            panel(goal, 18.0, PAPER);
        } else {
            ui::work_panel(goal, theme, false);
        }
        let label = ctx.t(if l.product { T::MagicGoalProduct } else { T::MagicGoalSum });
        ctx.fonts.draw(
            label,
            goal.x + goal.width / 2.0,
            goal.y + 22.0,
            16.0,
            if theme == Theme::Play { INK_SOFT } else { theme.muted() },
            Align::Center,
        );
        let target = l.target().to_string();
        let accent = if theme == Theme::Play { GRAPE } else { theme.accent() };
        if theme == Theme::Play {
            let w = ctx.fonts.width(&target, 36.0) + 40.0;
            rounded(rect(goal.x + (goal.width - w) / 2.0, goal.y + 40.0, w, 44.0), 22.0, accent);
            ctx.fonts.draw(&target, goal.x + goal.width / 2.0, goal.y + 62.0, 36.0, PAPER, Align::Center);
        } else {
            ctx.fonts.draw(&target, goal.x + goal.width / 2.0, goal.y + 62.0, 38.0, accent, Align::Center);
        }
        let area = rect(PANEL_X + 8.0, 190.0, W - PANEL_X - 36.0, 186.0);
        let cells = &self.cells;
        self.tray.draw(ctx, area, self.picking, |v| cells.contains(&Some(v)), |v| value_color(l, v));
    }
}

fn value_color(l: &Level, v: u32) -> Color {
    let i = if l.product { v.trailing_zeros() as usize } else { v as usize - 1 };
    FRIENDS[i % FRIENDS.len()]
}

fn art_solution(level: usize) -> &'static [u32] {
    static SOLUTIONS: [std::sync::OnceLock<Vec<u32>>; LEVELS.len()] =
        [const { std::sync::OnceLock::new() }; LEVELS.len()];
    let index = level.min(LEVELS.len() - 1);
    SOLUTIONS[index].get_or_init(|| {
        let l = &LEVELS[index];
        solve(l, &l.start()).unwrap_or_default()
    })
}

/// A small finished Lo Shu square for cards and previews, in `r`.
pub fn art(ctx: &Ctx, r: raylib_sys::Rectangle, level: usize) {
    let l = &LEVELS[level.min(LEVELS.len() - 1)];
    let square = art_solution(level);
    let n = l.n;
    let s = ((r.width - 24.0) / n as f32).min((r.height - 16.0) / n as f32);
    let (x0, y0) = (r.x + (r.width - s * n as f32) / 2.0, r.y + (r.height - s * n as f32) / 2.0);
    for (i, v) in square.iter().enumerate() {
        let cell = rect(x0 + (i % n) as f32 * s + 2.0, y0 + (i / n) as f32 * s + 2.0, s - 4.0, s - 4.0);
        let given = l.givens.iter().any(|&(c, _)| c == i);
        rounded(cell, s * 0.2, if given || level == 0 { value_color(l, *v) } else { fade(value_color(l, *v), 0.35) });
    }
    for (i, v) in square.iter().enumerate() {
        let cell = rect(x0 + (i % n) as f32 * s + 2.0, y0 + (i / n) as f32 * s + 2.0, s - 4.0, s - 4.0);
        let label = v.to_string();
        let size = if label.len() >= 3 { s * 0.34 } else { s * 0.5 };
        ctx.fonts.draw(&label, cell.x + cell.width / 2.0, cell.y + cell.height / 2.0, size, PAPER, Align::Center);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid(l: &Level, square: &[u32]) -> bool {
        let mut seen = square.to_vec();
        seen.sort();
        seen == l.values() && lines(l.n).iter().all(|line| l.combine(line.iter().map(|&c| square[c])) == l.target())
    }

    #[test]
    fn every_level_has_a_square_that_keeps_its_givens() {
        for (i, l) in LEVELS.iter().enumerate() {
            let start = std::time::Instant::now();
            let square = solve(l, &l.start()).unwrap_or_else(|| panic!("level {i} unsolvable"));
            assert!(valid(l, &square), "level {i}: {square:?}");
            for &(c, v) in l.givens {
                assert_eq!(square[c], v);
            }
            assert!(start.elapsed().as_millis() < 300, "level {i} took {:?}", start.elapsed());
        }
    }

    #[test]
    fn duerer_and_lo_shu_are_magic() {
        let duerer = [16, 3, 2, 13, 5, 10, 11, 8, 9, 6, 7, 12, 4, 15, 14, 1];
        assert!(valid(&LEVELS[3], &duerer));
        assert!(valid(&LEVELS[0], &[4, 9, 2, 3, 5, 7, 8, 1, 6]));
    }

    #[test]
    fn impossible_partials_are_rejected() {
        let mut cells = LEVELS[2].start();
        cells[4] = Some(1);
        assert!(solve(&LEVELS[2], &cells).is_none(), "the centre of a 3×3 square is always 5");
    }

    #[test]
    fn hints_finish_every_level() {
        for level in 0..LEVELS.len() {
            let mut scene = Scene::new(level);
            let mut out = Vec::new();
            // A wrong start: the first free cell gets the first free number.
            let wrong = (0..scene.cells.len()).find(|&c| scene.cells[c].is_none()).unwrap();
            let free = scene.l().values().into_iter().find(|v| !scene.used(*v)).unwrap();
            scene.cells[wrong] = Some(free);
            for _ in 0..40 {
                if scene.won {
                    break;
                }
                scene.hint(Lang::En, &mut out);
            }
            assert!(scene.won, "level {level}");
            assert!(out.iter().any(|e| matches!(e, Event::Won(_))));
        }
    }

    #[test]
    fn picking_a_number_places_it() {
        let mut scene = Scene::new(0);
        let mut out = Vec::new();
        let a = Input { a: true, ..Input::default() };
        scene.update(Lang::Zh, &a, 0.016, &mut out);
        assert!(scene.picking);
        scene.update(Lang::Zh, &a, 0.016, &mut out);
        assert!(!scene.picking);
        assert!(scene.cells[scene.cursor].is_some());
        assert!(!scene.cancel());
    }
}
