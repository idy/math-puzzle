//! Graceful Trees, after Ed Pegg Jr.'s "Rulers, Arrays, and Gracefulness"
//! on MathPuzzle.com.
//!
//! Label the circles of a tree with different numbers from 0 up to the
//! number of lines, so that the differences along the lines are all
//! different: exactly 1, 2, 3, … The Graceful Tree Conjecture says every
//! tree can be labelled this way, and nobody has proved it yet.

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::text::Align;
use crate::tray::Tray;
use crate::ui::{self, Btn, Ctx, Theme};
use raylib_sys::{Color, Rectangle};

pub const ID: &str = "graceful";

pub struct Level {
    pub name: T,
    pub win: T,
    pub theme: Theme,
    /// Circle positions in a 4×3 box.
    pub nodes: &'static [(f32, f32)],
    pub edges: &'static [(usize, usize)],
    pub givens: &'static [(usize, u32)],
}

pub const LEVELS: [Level; 6] = [
    Level {
        name: T::G1Name,
        win: T::G1Win,
        theme: Theme::Play,
        nodes: &[(0.2, 2.2), (1.4, 0.8), (2.6, 2.2), (3.8, 0.8)],
        edges: &[(0, 1), (1, 2), (2, 3)],
        givens: &[(0, 0)],
    },
    Level {
        name: T::G2Name,
        win: T::G2Win,
        theme: Theme::Play,
        nodes: &[(2.0, 1.5), (0.6, 0.3), (3.4, 0.3), (0.6, 2.7), (3.4, 2.7)],
        edges: &[(0, 1), (0, 2), (0, 3), (0, 4)],
        givens: &[],
    },
    Level {
        name: T::G3Name,
        win: T::G3Win,
        theme: Theme::Studio,
        nodes: &[(2.0, 1.1), (0.5, 0.2), (3.5, 0.2), (2.0, 2.0), (0.9, 2.85), (3.1, 2.85)],
        edges: &[(0, 1), (0, 2), (0, 3), (3, 4), (3, 5)],
        givens: &[],
    },
    Level {
        name: T::G4Name,
        win: T::G4Win,
        theme: Theme::Studio,
        nodes: &[(0.7, 1.5), (2.0, 1.5), (3.3, 1.5), (0.1, 0.3), (0.1, 2.7), (2.0, 0.2), (3.9, 2.7)],
        edges: &[(0, 1), (1, 2), (0, 3), (0, 4), (1, 5), (2, 6)],
        givens: &[],
    },
    Level {
        name: T::G5Name,
        win: T::G5Win,
        theme: Theme::Expert,
        nodes: &[
            (2.0, 0.2),
            (1.0, 1.1),
            (3.0, 1.1),
            (0.4, 2.0),
            (1.6, 2.0),
            (3.0, 2.0),
            (0.4, 2.9),
            (2.5, 2.9),
            (3.5, 2.9),
        ],
        edges: &[(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (3, 6), (5, 7), (5, 8)],
        givens: &[],
    },
    Level {
        name: T::G6Name,
        win: T::G6Win,
        theme: Theme::Expert,
        nodes: &[
            (2.0, 1.45),
            (1.0, 0.7),
            (3.0, 0.7),
            (2.0, 2.4),
            (0.15, 0.15),
            (0.3, 1.6),
            (3.85, 0.15),
            (3.7, 1.6),
            (1.0, 2.9),
            (3.0, 2.9),
        ],
        edges: &[(0, 1), (0, 2), (0, 3), (1, 4), (1, 5), (2, 6), (2, 7), (3, 8), (3, 9)],
        givens: &[],
    },
];

impl Level {
    pub fn m(&self) -> u32 {
        self.edges.len() as u32
    }

    fn start(&self) -> Vec<Option<u32>> {
        let mut labels = vec![None; self.nodes.len()];
        for &(node, value) in self.givens {
            labels[node] = Some(value);
        }
        labels
    }
}

pub fn describe(ctx: &Ctx, level: usize) -> String {
    let l = &LEVELS[level];
    fill(ctx.t(T::GracefulRules), &[("m", l.m().to_string())])
}

/// Completes `labels` into a graceful labelling, or None.
pub fn solve(l: &Level, labels: &[Option<u32>]) -> Option<Vec<u32>> {
    let m = l.m();
    let mut used_labels = 0u32;
    for v in labels.iter().flatten() {
        if *v > m || used_labels & 1 << v != 0 {
            return None;
        }
        used_labels |= 1 << v;
    }
    let mut used_diffs = 0u32;
    for &(a, b) in l.edges {
        if let (Some(x), Some(y)) = (labels[a], labels[b]) {
            let d = x.abs_diff(y);
            if d == 0 || used_diffs & 1 << d != 0 {
                return None;
            }
            used_diffs |= 1 << d;
        }
    }
    // Label the circles in an order where each one touches an earlier one.
    let mut order = Vec::new();
    let mut seen = vec![false; l.nodes.len()];
    let first = (0..l.nodes.len()).find(|&n| labels[n].is_none());
    let Some(first) = first else { return Some(labels.iter().map(|v| v.unwrap_or(0)).collect()) };
    let mut stack = vec![first];
    seen[first] = true;
    while let Some(n) = stack.pop() {
        order.push(n);
        for &(a, b) in l.edges {
            for (x, y) in [(a, b), (b, a)] {
                if x == n && !seen[y] {
                    seen[y] = true;
                    stack.push(y);
                }
            }
        }
    }
    order.retain(|&n| labels[n].is_none());

    fn go(l: &Level, order: &[usize], at: usize, cur: &mut Vec<Option<u32>>, labels: u32, diffs: u32) -> bool {
        if at == order.len() {
            return true;
        }
        let node = order[at];
        for v in 0..=l.m() {
            if labels & 1 << v != 0 {
                continue;
            }
            let mut d = diffs;
            let mut ok = true;
            for &(a, b) in l.edges {
                let other = if a == node {
                    b
                } else if b == node {
                    a
                } else {
                    continue;
                };
                if let Some(w) = cur[other] {
                    let diff = v.abs_diff(w);
                    if diff == 0 || d & 1 << diff != 0 {
                        ok = false;
                        break;
                    }
                    d |= 1 << diff;
                }
            }
            if ok {
                cur[node] = Some(v);
                if go(l, order, at + 1, cur, labels | 1 << v, d) {
                    return true;
                }
                cur[node] = None;
            }
        }
        false
    }

    let mut cur = labels.to_vec();
    go(l, &order, 0, &mut cur, used_labels, used_diffs).then(|| cur.iter().map(|v| v.unwrap_or(0)).collect())
}

pub struct Scene {
    pub level: usize,
    labels: Vec<Option<u32>>,
    fixed: Vec<bool>,
    cursor: usize,
    tray: Tray,
    picking: bool,
    time: f32,
    toast: Option<(String, f32, Color)>,
    pop: Vec<f32>,
    won: bool,
}

const BOARD: Rectangle = Rectangle { x: 22.0, y: 70.0, width: 350.0, height: 344.0 };
const PANEL_X: f32 = 388.0;
const NODE_R: f32 = 25.0;

fn node_pos(l: &Level, i: usize) -> (f32, f32) {
    let (x, y) = l.nodes[i];
    let (pad_x, pad_y) = (48.0, 46.0);
    let ux = (BOARD.width - pad_x * 2.0) / 4.0;
    let uy = (BOARD.height - pad_y * 2.0) / 3.0;
    (BOARD.x + pad_x + x * ux, BOARD.y + pad_y + y * uy)
}

impl Scene {
    pub fn new(level: usize) -> Scene {
        let l = &LEVELS[level];
        let labels = l.start();
        let fixed = labels.iter().map(Option::is_some).collect();
        let cursor = (0..labels.len()).find(|&n| labels[n].is_none()).unwrap_or(0);
        let count = l.m() as usize + 1;
        Scene {
            level,
            labels,
            fixed,
            cursor,
            tray: Tray::new((0..count as u32).collect(), 5),
            picking: false,
            time: 0.0,
            toast: None,
            pop: vec![9.0; l.nodes.len()],
            won: false,
        }
    }

    fn l(&self) -> &'static Level {
        &LEVELS[self.level]
    }

    fn used(&self, v: u32) -> bool {
        self.labels.contains(&Some(v))
    }

    fn say(&mut self, text: &str, color: Color) {
        self.toast = Some((text.to_string(), 0.0, color));
    }

    /// The difference on each line, when both its ends are labelled.
    fn diffs(&self) -> Vec<Option<u32>> {
        self.l().edges.iter().map(|&(a, b)| Some(self.labels[a]?.abs_diff(self.labels[b]?))).collect()
    }

    fn repeated(&self, d: u32) -> bool {
        self.diffs().iter().filter(|x| **x == Some(d)).count() > 1
    }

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
        for p in &mut self.pop {
            *p += dt;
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
        let dir = if input.left {
            Some((-1.0, 0.0))
        } else if input.right {
            Some((1.0, 0.0))
        } else if input.up {
            Some((0.0, -1.0))
        } else if input.down {
            Some((0.0, 1.0))
        } else {
            None
        };
        if let Some(dir) = dir {
            if let Some(next) = self.neighbour(dir) {
                self.cursor = next;
                out.push(Event::Sfx(Sfx::Tick));
            }
        }
        if input.a {
            if self.fixed[self.cursor] {
                out.push(Event::Sfx(Sfx::Oops));
                self.say(tr(lang, T::NumberGiven), SKY);
            } else if self.labels[self.cursor].take().is_some() {
                out.push(Event::Sfx(Sfx::Boop));
            } else {
                self.picking = true;
                let labels = &self.labels;
                self.tray.select_free(|v| labels.contains(&Some(v)));
                out.push(Event::Sfx(Sfx::Pop));
            }
        }
        if input.x {
            self.hint(lang, out);
        }
    }

    /// The circle nearest the cursor in direction `dir`.
    fn neighbour(&self, dir: (f32, f32)) -> Option<usize> {
        let l = self.l();
        let (cx, cy) = l.nodes[self.cursor];
        (0..l.nodes.len())
            .filter(|&i| i != self.cursor)
            .filter_map(|i| {
                let (dx, dy) = (l.nodes[i].0 - cx, l.nodes[i].1 - cy);
                let along = dx * dir.0 + dy * dir.1;
                let across = (dx * dir.1 - dy * dir.0).abs();
                (along > 0.05 && across <= along * 2.5).then_some((i, along + across * 2.0))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    fn place(&mut self, node: usize, value: u32, lang: Lang, out: &mut Vec<Event>) {
        let before: Vec<Option<u32>> = self.diffs();
        self.labels[node] = Some(value);
        self.pop[node] = 0.0;
        out.push(Event::Sfx(Sfx::Pop));
        let after = self.diffs();
        let mut clash = false;
        for (i, d) in after.iter().enumerate() {
            if let (Some(d), None) = (d, before[i]) {
                if self.repeated(*d) {
                    clash = true;
                } else {
                    let (a, b) = self.l().edges[i];
                    let (pa, pb) = (node_pos(self.l(), a), node_pos(self.l(), b));
                    out.push(Event::Burst((pa.0 + pb.0) / 2.0, (pa.1 + pb.1) / 2.0, MINT));
                    out.push(Event::Sfx(Sfx::Chime((*d as usize).min(9))));
                }
            }
        }
        if clash {
            out.push(Event::Sfx(Sfx::Oops));
            self.say(tr(lang, T::GracefulRepeat), CORAL);
        }
        if self.labels.iter().all(Option::is_some) {
            let mut found: Vec<u32> = after.iter().flatten().copied().collect();
            found.sort();
            if found == (1..=self.l().m()).collect::<Vec<_>>() {
                self.won = true;
                out.push(Event::Won(tr(lang, self.l().win).to_string()));
            } else if !clash {
                out.push(Event::Sfx(Sfx::Oops));
                self.say(tr(lang, T::GracefulRepeat), CORAL);
            }
        }
    }

    fn hint(&mut self, lang: Lang, out: &mut Vec<Event>) {
        let l = self.l();
        let from = l.nodes[self.cursor];
        let near = |n: usize| {
            let (x, y) = l.nodes[n];
            ((x - from.0).powi(2) + (y - from.1).powi(2) * 100.0) as i32
        };
        if let Some(answer) = solve(l, &self.labels) {
            if let Some(node) = (0..l.nodes.len()).filter(|&n| self.labels[n].is_none()).min_by_key(|&n| near(n)) {
                self.cursor = node;
                out.push(Event::Sfx(Sfx::Chime(4)));
                self.say(tr(lang, T::NumberHintPlace), SKY);
                self.place(node, answer[node], lang, out);
            }
            return;
        }
        // Take back the label whose removal leaves a board that can still
        // be finished; failing that, the nearest one.
        let placed: Vec<usize> = (0..l.nodes.len()).filter(|&n| !self.fixed[n] && self.labels[n].is_some()).collect();
        let removable = placed.iter().copied().filter(|&n| {
            let mut rest = self.labels.clone();
            rest[n] = None;
            solve(l, &rest).is_some()
        });
        let pick = removable.min_by_key(|&n| near(n)).or_else(|| placed.iter().copied().min_by_key(|&n| near(n)));
        if let Some(node) = pick {
            self.cursor = node;
            self.labels[node] = None;
            out.push(Event::Sfx(Sfx::Whoosh));
            self.say(tr(lang, T::NumberHintMove), SKY);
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
        let found = self.found().len();
        ui::header(ctx, ctx.t(l.name), MINT, Some(&format!("{found}/{}", l.m())));
        self.draw_tree(ctx);
        self.draw_panel(ctx);
        if let Some((text, age, color)) = &self.toast {
            ui::toast(ctx, text, W / 2.0, 424.0, *age, 2.4, *color);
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

    /// The differences on the board that appear on exactly one line.
    fn found(&self) -> Vec<u32> {
        let diffs = self.diffs();
        let mut out: Vec<u32> = diffs.iter().flatten().copied().filter(|&d| !self.repeated(d)).collect();
        out.sort();
        out.dedup();
        out
    }

    fn draw_tree(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let l = self.l();
        if theme == Theme::Play {
            panel(BOARD, 20.0, PAPER);
        } else {
            ui::work_panel(BOARD, theme, false);
        }
        let diffs = self.diffs();
        let line_ink = if theme == Theme::Expert { fade(theme.muted(), 0.6) } else { fade(INK_SOFT, 0.5) };
        for (i, &(a, b)) in l.edges.iter().enumerate() {
            let (pa, pb) = (node_pos(l, a), node_pos(l, b));
            let color = match diffs[i] {
                Some(d) if self.repeated(d) => CORAL,
                Some(_) => MINT,
                None => line_ink,
            };
            stroke(pa.0, pa.1, pb.0, pb.1, if diffs[i].is_some() { 5.0 } else { 3.5 }, color);
        }
        for (i, &(a, b)) in l.edges.iter().enumerate() {
            let Some(d) = diffs[i] else { continue };
            let (pa, pb) = (node_pos(l, a), node_pos(l, b));
            let (mx, my) = ((pa.0 + pb.0) / 2.0, (pa.1 + pb.1) / 2.0);
            let color = if self.repeated(d) { CORAL } else { MINT };
            let label = d.to_string();
            let w = ctx.fonts.width(&label, 15.0).max(10.0) + 14.0;
            let r = rect(mx - w / 2.0, my - 11.0, w, 22.0);
            rounded(r, if theme == Theme::Play { 11.0 } else { 4.0 }, color);
        }
        for (i, &(a, b)) in l.edges.iter().enumerate() {
            let Some(d) = diffs[i] else { continue };
            let (pa, pb) = (node_pos(l, a), node_pos(l, b));
            let (mx, my) = ((pa.0 + pb.0) / 2.0, (pa.1 + pb.1) / 2.0);
            ctx.fonts.draw(&d.to_string(), mx, my, 15.0, PAPER, Align::Center);
        }
        for n in 0..l.nodes.len() {
            let (x, y) = node_pos(l, n);
            let k = ease_out_back((self.pop[n] / 0.3).min(1.0)).max(0.6);
            let fill = match (self.labels[n], theme) {
                (None, Theme::Play) => fade(LINE, 0.9),
                (None, _) => theme.bg(),
                (Some(_), _) if self.fixed[n] => WOOD,
                (Some(v), Theme::Play) => FRIENDS[v as usize % FRIENDS.len()],
                (Some(_), _) => theme.surface(),
            };
            let nr = NODE_R * k;
            if theme == Theme::Play {
                circle(x, y + 3.0 * k, nr, fade(INK, 0.14));
            }
            circle(x, y, nr, fill);
            if theme != Theme::Play {
                ring(x, y, nr, 1.5 * k, fade(theme.muted(), 0.6));
            }
        }
        for n in 0..l.nodes.len() {
            let (x, y) = node_pos(l, n);
            let k = ease_out_back((self.pop[n] / 0.3).min(1.0)).max(0.6);
            let ink = match (self.labels[n], theme) {
                (None, Theme::Play) => INK_SOFT,
                (None, _) => theme.muted(),
                (Some(_), _) if self.fixed[n] => INK,
                (Some(_), Theme::Play) => PAPER,
                (Some(_), _) => theme.ink(),
            };
            let text = self.labels[n].map_or("?".to_string(), |v| v.to_string());
            if (k - 1.0).abs() > 1e-3 {
                with_transform(x, y, 0.0, k, k, || {
                    ctx.fonts.draw(&text, 0.0, 0.0, 23.0, ink, Align::Center);
                });
            } else {
                ctx.fonts.draw(&text, x, y, 23.0, ink, Align::Center);
            }
        }
        if !self.won {
            let (x, y) = node_pos(l, self.cursor);
            let pulse = (ctx.time * 6.0).sin() * 1.5;
            let color = if self.picking {
                SUN
            } else if theme == Theme::Expert {
                theme.accent()
            } else {
                INK
            };
            ring(x, y, NODE_R + 6.0 + pulse, if self.picking { 4.5 } else { 3.5 }, color);
        }
    }

    fn draw_panel(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let l = self.l();
        let goal = rect(PANEL_X, 70.0, W - PANEL_X - 18.0, 112.0);
        if theme == Theme::Play {
            panel(goal, 18.0, PAPER);
        } else {
            ui::work_panel(goal, theme, false);
        }
        let muted = if theme == Theme::Play { INK_SOFT } else { theme.muted() };
        let found = self.found();
        let m = l.m() as usize;
        let cols = m.min(5);
        let rows = m.div_ceil(cols);
        let (cw, ch, gap) = (34.0, 28.0, 6.0);
        let top = goal.y + 38.0 + if rows == 1 { 14.0 } else { 0.0 };
        let badge_rect = |d: usize| {
            let (col, row) = ((d - 1) % cols, (d - 1) / cols);
            let in_row = if row == rows - 1 { m - row * cols } else { cols };
            let row_w = in_row as f32 * cw + (in_row as f32 - 1.0) * gap;
            let x = goal.x + (goal.width - row_w) / 2.0 + col as f32 * (cw + gap);
            rect(x, top + row as f32 * (ch + gap), cw, ch)
        };
        for d in 1..=m {
            let r = badge_rect(d);
            if found.contains(&(d as u32)) {
                rounded(r, if theme == Theme::Play { 14.0 } else { 4.0 }, MINT);
            } else {
                rounded_outline(r, if theme == Theme::Play { 14.0 } else { 4.0 }, 1.5, fade(muted, 0.5));
            }
        }
        ctx.fonts.draw(ctx.t(T::GracefulGoal), goal.x + goal.width / 2.0, goal.y + 20.0, 15.0, muted, Align::Center);
        for d in 1..=m {
            let r = badge_rect(d);
            let on = found.contains(&(d as u32));
            let ink = if on { PAPER } else { fade(muted, 0.7) };
            ctx.fonts.draw(&d.to_string(), r.x + cw / 2.0, r.y + ch / 2.0, 16.0, ink, Align::Center);
        }
        let area = rect(PANEL_X + 6.0, 200.0, W - PANEL_X - 30.0, 150.0);
        let labels = &self.labels;
        self.tray.draw(ctx, area, self.picking, |v| labels.contains(&Some(v)), |v| FRIENDS[v as usize % FRIENDS.len()]);
        if !self.picking {
            let note = fill(ctx.t(T::GracefulUse), &[("m", l.m().to_string())]);
            ctx.fonts.paragraph(
                &note,
                PANEL_X + (W - PANEL_X - 18.0) / 2.0,
                362.0,
                14.0,
                W - PANEL_X - 30.0,
                muted,
                Align::Center,
            );
        }
    }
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

/// A labelled tree for cards and previews, drawn in `r`.
pub fn art(ctx: &Ctx, r: Rectangle, level: usize) {
    let l = &LEVELS[level.min(LEVELS.len() - 1)];
    let labels = art_solution(level);
    let pos = |i: usize| {
        let (x, y) = l.nodes[i];
        (r.x + 18.0 + x / 4.0 * (r.width - 36.0), r.y + 16.0 + y / 3.0 * (r.height - 32.0))
    };
    for &(a, b) in l.edges {
        let (pa, pb) = (pos(a), pos(b));
        stroke(pa.0, pa.1, pb.0, pb.1, 3.0, MINT);
    }
    let s = (r.height / 9.0).clamp(8.0, 14.0);
    for (i, v) in labels.iter().enumerate() {
        let (x, y) = pos(i);
        circle(x, y, s, FRIENDS[*v as usize % FRIENDS.len()]);
    }
    for (i, v) in labels.iter().enumerate() {
        let (x, y) = pos(i);
        ctx.fonts.draw(&v.to_string(), x, y, s * 1.1, PAPER, Align::Center);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graceful(l: &Level, labels: &[u32]) -> bool {
        let mut d: Vec<u32> = l.edges.iter().map(|&(a, b)| labels[a].abs_diff(labels[b])).collect();
        d.sort();
        let mut seen = labels.to_vec();
        seen.sort();
        seen.dedup();
        seen.len() == labels.len() && d == (1..=l.m()).collect::<Vec<_>>()
    }

    #[test]
    fn every_level_is_a_tree_with_a_graceful_labelling() {
        for (i, l) in LEVELS.iter().enumerate() {
            assert_eq!(l.edges.len() + 1, l.nodes.len(), "level {i} is a tree");
            let labels = solve(l, &l.start()).unwrap_or_else(|| panic!("level {i}"));
            assert!(graceful(l, &labels), "level {i}: {labels:?}");
        }
    }

    #[test]
    fn hints_finish_every_level_from_a_bad_start() {
        for level in 0..LEVELS.len() {
            let mut scene = Scene::new(level);
            let mut out = Vec::new();
            let free: Vec<usize> = (0..scene.labels.len()).filter(|&n| scene.labels[n].is_none()).collect();
            let values: Vec<u32> = (0..=scene.l().m()).filter(|v| !scene.used(*v)).collect();
            // Two neighbours labelled one apart, then more of the same.
            scene.labels[free[0]] = Some(values[0]);
            scene.labels[free[1]] = Some(values[1]);
            for _ in 0..60 {
                if scene.won {
                    break;
                }
                scene.hint(Lang::En, &mut out);
            }
            assert!(scene.won, "level {level}");
        }
    }

    #[test]
    fn the_cursor_moves_between_circles() {
        let mut scene = Scene::new(1);
        scene.cursor = 0;
        assert_eq!(scene.neighbour((1.0, 0.0)).map(|n| LEVELS[1].nodes[n].0 > 2.0), Some(true));
        assert_eq!(scene.neighbour((0.0, -1.0)).map(|n| LEVELS[1].nodes[n].1 < 1.0), Some(true));
    }
}
