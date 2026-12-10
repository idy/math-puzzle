//! Sliding Blocks, inspired by Ed Pegg Jr.'s "Math Games: Sliding-block
//! Puzzles" on MathPuzzle.com.
//!
//! Slide wooden blocks inside a framed tray to bring the big 2×2 red block to
//! the exit at the bottom. Sliding the same block continuously counts as one
//! move (piece-move), matching the classic records for Dad's Puzzler (59),
//! Klotski (81) and Gil Dogon's Super-Century (138). Each state packs into a
//! single 60-bit `u64` key so breadth-first search finds an optimal next move
//! instantaneously even on handheld hardware.

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx, Theme};
use raylib_sys::{Color, Rectangle};
use std::collections::{BTreeMap, HashMap, VecDeque};

pub const ID: &str = "sliding";

const MAX_UNDO: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PieceKind {
    Hero = 1,
    Vert = 2,
    Horiz = 3,
    Unit = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub x: u8,
    pub y: u8,
    pub w: u8,
    pub h: u8,
    pub kind: PieceKind,
}

pub struct Level {
    pub name: T,
    pub rules: T,
    pub win: T,
    pub theme: Theme,
    pub rows: &'static [&'static str],
    pub goal: (u8, u8),
    pub optimal: usize,
}

pub const LEVELS: [Level; 6] = [
    Level {
        name: T::Slide1,
        rules: T::Slide1Rules,
        win: T::Slide1Win,
        theme: Theme::Play,
        rows: &["1AA2", "VAAW", "V.3W", "4..5"],
        goal: (1, 2),
        optimal: 7,
    },
    Level {
        name: T::Slide2,
        rules: T::Slide2Rules,
        win: T::Slide2Win,
        theme: Theme::Play,
        rows: &["1AA2", "VAAW", "V34W", "5..6"],
        goal: (1, 2),
        optimal: 12,
    },
    Level {
        name: T::Slide3,
        rules: T::Slide3Rules,
        win: T::Slide3Win,
        theme: Theme::Play,
        rows: &["1AA2", "VAAW", "V34W", "XBBY", "X..Y"],
        goal: (1, 3),
        optimal: 32,
    },
    Level {
        name: T::Slide4,
        rules: T::Slide4Rules,
        win: T::Slide4Win,
        theme: Theme::Studio,
        rows: &["AABB", "AACC", "12..", "VWDD", "VWEE"],
        goal: (0, 3),
        optimal: 59,
    },
    Level {
        name: T::Slide5,
        rules: T::Slide5Rules,
        win: T::Slide5Win,
        theme: Theme::Studio,
        rows: &["VAAW", "VAAW", "XBBY", "X12Y", "3..4"],
        goal: (1, 3),
        optimal: 81,
    },
    Level {
        name: T::Slide6,
        rules: T::Slide6Rules,
        win: T::Slide6Win,
        theme: Theme::Expert,
        rows: &["W123", "WVAA", "XVAA", "XBB4", "..CC"],
        goal: (1, 3),
        optimal: 138,
    },
];

pub struct Board {
    pub w: u8,
    pub h: u8,
    pub pieces: Vec<Piece>,
    pub hero: usize,
    pub goal: (u8, u8),
}

impl Board {
    pub fn parse(rows: &[&str], goal: (u8, u8)) -> Board {
        let h = rows.len() as u8;
        let w = rows[0].len() as u8;
        let mut cells: BTreeMap<u8, Vec<(u8, u8)>> = BTreeMap::new();
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.bytes().enumerate() {
                if ch != b'.' {
                    cells.entry(ch).or_default().push((x as u8, y as u8));
                }
            }
        }
        let mut pieces = Vec::with_capacity(cells.len());
        let mut hero = 0;
        for (ch, list) in cells {
            let x0 = list.iter().map(|c| c.0).min().unwrap();
            let y0 = list.iter().map(|c| c.1).min().unwrap();
            let x1 = list.iter().map(|c| c.0).max().unwrap();
            let y1 = list.iter().map(|c| c.1).max().unwrap();
            let pw = x1 - x0 + 1;
            let ph = y1 - y0 + 1;
            debug_assert_eq!(list.len(), (pw * ph) as usize);
            let kind = if ch == b'A' {
                hero = pieces.len();
                PieceKind::Hero
            } else if pw == 1 && ph == 2 {
                PieceKind::Vert
            } else if pw == 2 && ph == 1 {
                PieceKind::Horiz
            } else {
                PieceKind::Unit
            };
            pieces.push(Piece { x: x0, y: y0, w: pw, h: ph, kind });
        }
        Board { w, h, pieces, hero, goal }
    }

    pub fn start_pos(&self) -> Vec<(u8, u8)> {
        self.pieces.iter().map(|p| (p.x, p.y)).collect()
    }

    fn grid(&self, pos: &[(u8, u8)]) -> [i8; 20] {
        let mut g = [-1i8; 20];
        let w = self.w as usize;
        for (i, &(x, y)) in pos.iter().enumerate() {
            let p = self.pieces[i];
            for dy in 0..p.h {
                for dx in 0..p.w {
                    g[(y + dy) as usize * w + (x + dx) as usize] = i as i8;
                }
            }
        }
        g
    }

    /// Packs the board into 60 bits (3 bits per cell for up to 20 cells),
    /// canonicalising identical piece shapes automatically.
    pub fn canonical_key(&self, pos: &[(u8, u8)]) -> u64 {
        let mut key = 0u64;
        let w = self.w as usize;
        for (i, &(x, y)) in pos.iter().enumerate() {
            let p = self.pieces[i];
            let tag = p.kind as u64;
            for dy in 0..p.h {
                for dx in 0..p.w {
                    let cell = (y + dy) as usize * w + (x + dx) as usize;
                    key |= tag << (cell * 3);
                }
            }
        }
        key
    }

    pub fn can_place(&self, g: &[i8; 20], idx: usize, nx: i32, ny: i32) -> bool {
        let p = self.pieces[idx];
        if nx < 0 || ny < 0 || nx + p.w as i32 > self.w as i32 || ny + p.h as i32 > self.h as i32 {
            return false;
        }
        let w = self.w as usize;
        for dy in 0..p.h as usize {
            let row = (ny as usize + dy) * w;
            for dx in 0..p.w as usize {
                let occ = g[row + nx as usize + dx];
                if occ != -1 && occ != idx as i8 {
                    return false;
                }
            }
        }
        true
    }

    /// All positions piece `idx` can reach in one continuous piece-move
    /// (including slides of two cells or turning a corner).
    fn reachable_piece(&self, pos: &[(u8, u8)], g: &[i8; 20], idx: usize) -> Vec<(u8, u8)> {
        let (x0, y0) = pos[idx];
        let w = self.w as usize;
        let mut seen = [false; 20];
        seen[y0 as usize * w + x0 as usize] = true;
        let mut q = VecDeque::from([(x0, y0)]);
        let mut out = Vec::new();
        while let Some((x, y)) = q.pop_front() {
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if self.can_place(g, idx, nx, ny) {
                    let (ux, uy) = (nx as u8, ny as u8);
                    let id = uy as usize * w + ux as usize;
                    if !seen[id] {
                        seen[id] = true;
                        q.push_back((ux, uy));
                        out.push((ux, uy));
                    }
                }
            }
        }
        out
    }

    /// Shortest sequence of piece-moves from `from` to the goal.
    /// Returns `(distance, first_piece_index, first_target_xy)`.
    pub fn solve(&self, from: &[(u8, u8)]) -> Option<(usize, usize, (u8, u8))> {
        if from[self.hero] == self.goal {
            return Some((0, self.hero, self.goal));
        }
        let start_key = self.canonical_key(from);
        let mut seen: HashMap<u64, ()> = HashMap::with_capacity(4096);
        seen.insert(start_key, ());
        struct BfsNode {
            pos: Vec<(u8, u8)>,
            dist: usize,
            first: Option<(usize, (u8, u8))>,
        }
        let mut q: VecDeque<BfsNode> = VecDeque::new();
        q.push_back(BfsNode { pos: from.to_vec(), dist: 0, first: None });
        while let Some(BfsNode { pos: cur, dist, first }) = q.pop_front() {
            let g = self.grid(&cur);
            for idx in 0..self.pieces.len() {
                for dest in self.reachable_piece(&cur, &g, idx) {
                    let mut next = cur.clone();
                    next[idx] = dest;
                    let first_move = first.unwrap_or((idx, dest));
                    if idx == self.hero && dest == self.goal {
                        return Some((dist + 1, first_move.0, first_move.1));
                    }
                    let key = self.canonical_key(&next);
                    if let std::collections::hash_map::Entry::Vacant(e) = seen.entry(key) {
                        e.insert(());
                        q.push_back(BfsNode { pos: next, dist: dist + 1, first: Some(first_move) });
                    }
                }
            }
        }
        None
    }

    /// Reconstructs one full shortest piece-move path from `from` (used by tests and captures).
    pub fn solve_path(&self, from: &[(u8, u8)]) -> Option<Vec<(usize, (u8, u8))>> {
        if from[self.hero] == self.goal {
            return Some(Vec::new());
        }
        let start_key = self.canonical_key(from);
        let mut parent: HashMap<u64, (u64, usize, (u8, u8))> = HashMap::with_capacity(4096);
        let mut q: VecDeque<(Vec<(u8, u8)>, u64)> = VecDeque::new();
        q.push_back((from.to_vec(), start_key));
        let mut goal_key = None;
        'bfs: while let Some((cur, cur_key)) = q.pop_front() {
            let g = self.grid(&cur);
            for idx in 0..self.pieces.len() {
                for dest in self.reachable_piece(&cur, &g, idx) {
                    let mut next = cur.clone();
                    next[idx] = dest;
                    let key = self.canonical_key(&next);
                    if key == start_key || parent.contains_key(&key) {
                        continue;
                    }
                    parent.insert(key, (cur_key, idx, dest));
                    if idx == self.hero && dest == self.goal {
                        goal_key = Some(key);
                        break 'bfs;
                    }
                    q.push_back((next, key));
                }
            }
        }
        let mut k = goal_key?;
        let mut rev = Vec::new();
        while k != start_key {
            let &(pk, idx, dest) = parent.get(&k)?;
            rev.push((idx, dest));
            k = pk;
        }
        rev.reverse();
        Some(rev)
    }
}

#[derive(Clone)]
struct Undo {
    pos: Vec<(u8, u8)>,
    moves: usize,
    last_moved: Option<usize>,
    sel: usize,
}

pub struct Scene {
    pub level: usize,
    pub board: Board,
    pub pos: Vec<(u8, u8)>,
    shown: Vec<(f32, f32)>,
    pub sel: usize,
    pub held: bool,
    pub moves: usize,
    last_moved: Option<usize>,
    history: Vec<Undo>,
    pub hint: Option<(usize, (u8, u8), usize)>,
    shake: f32,
    pub won: bool,
    time: f32,
}

impl Scene {
    pub fn new(level: usize) -> Scene {
        let l = &LEVELS[level];
        let board = Board::parse(l.rows, l.goal);
        let pos = board.start_pos();
        let shown = pos.iter().map(|&(x, y)| (x as f32, y as f32)).collect();
        let sel = board.hero;
        Scene {
            level,
            board,
            pos,
            shown,
            sel,
            held: false,
            moves: 0,
            last_moved: None,
            history: Vec::new(),
            hint: None,
            shake: 0.0,
            won: false,
            time: 0.0,
        }
    }

    fn l(&self) -> &'static Level {
        &LEVELS[self.level]
    }

    /// B releases a held block without opening the pause menu.
    pub fn cancel(&mut self) -> bool {
        if self.held {
            self.held = false;
            true
        } else {
            false
        }
    }

    fn center(&self, idx: usize) -> (f32, f32) {
        let (x, y) = self.pos[idx];
        let p = self.board.pieces[idx];
        (x as f32 + p.w as f32 * 0.5, y as f32 + p.h as f32 * 0.5)
    }

    fn nearest(&self, dx: f32, dy: f32) -> Option<usize> {
        let (hx, hy) = self.center(self.sel);
        let pick = |min_cos: f32| {
            (0..self.board.pieces.len())
                .filter(|&j| j != self.sel)
                .filter_map(|j| {
                    let (cx, cy) = self.center(j);
                    let (ox, oy) = (cx - hx, cy - hy);
                    let dist = ox.hypot(oy);
                    let along = ox * dx + oy * dy;
                    (along > min_cos * dist && dist > 1e-4).then_some((j, dist))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(j, _)| j)
        };
        pick(0.45).or_else(|| pick(0.05))
    }

    fn undo(&mut self) -> bool {
        let Some(prev) = self.history.pop() else {
            return false;
        };
        self.pos = prev.pos;
        self.moves = prev.moves;
        self.last_moved = prev.last_moved;
        self.sel = prev.sel;
        self.hint = None;
        self.won = false;
        true
    }

    /// Applies scripted piece-moves for screenshots (matching piece positions).
    pub fn apply_moves(&mut self, count: usize) {
        if let Some(path) = self.board.solve_path(&self.pos) {
            for (idx, dest) in path.into_iter().take(count) {
                self.history.push(Undo {
                    pos: self.pos.clone(),
                    moves: self.moves,
                    last_moved: self.last_moved,
                    sel: self.sel,
                });
                self.pos[idx] = dest;
                self.shown[idx] = (dest.0 as f32, dest.1 as f32);
                self.moves += 1;
                self.last_moved = Some(idx);
                self.sel = idx;
            }
        }
    }

    fn tray_geom(&self) -> (f32, f32, f32) {
        let cell = if self.board.h == 4 { 66.0 } else { 54.0 };
        let bw = self.board.w as f32 * cell;
        let bh = self.board.h as f32 * cell;
        let ox = 46.0 + (292.0 - bw) * 0.5;
        let oy = 122.0 + (294.0 - bh) * 0.5;
        (cell, ox, oy)
    }

    pub fn update(&mut self, lang: Lang, input: &Input, dt: f32, out: &mut Vec<Event>) {
        self.time += dt;
        self.shake = (self.shake - dt).max(0.0);
        let k = 1.0 - (-24.0 * dt).exp();
        for (i, &(tx, ty)) in self.pos.iter().enumerate() {
            self.shown[i].0 += (tx as f32 - self.shown[i].0) * k;
            self.shown[i].1 += (ty as f32 - self.shown[i].1) * k;
        }
        if self.won {
            return;
        }

        if input.l {
            if self.undo() {
                out.push(Event::Sfx(Sfx::Boop));
            } else {
                out.push(Event::Sfx(Sfx::Tick));
            }
            return;
        }

        if input.x {
            if let Some((dist, idx, dest)) = self.board.solve(&self.pos) {
                self.hint = Some((idx, dest, dist));
                self.sel = idx;
                self.held = false;
                out.push(Event::Sfx(Sfx::Chime(4)));
            }
            return;
        }

        let dirs = [(input.left, -1i32, 0i32), (input.right, 1, 0), (input.up, 0, -1), (input.down, 0, 1)];
        if self.held {
            for &(pressed, dx, dy) in &dirs {
                if !pressed {
                    continue;
                }
                let (x, y) = self.pos[self.sel];
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                let g = self.board.grid(&self.pos);
                if self.board.can_place(&g, self.sel, nx, ny) {
                    if self.history.len() >= MAX_UNDO {
                        self.history.remove(0);
                    }
                    self.history.push(Undo {
                        pos: self.pos.clone(),
                        moves: self.moves,
                        last_moved: self.last_moved,
                        sel: self.sel,
                    });
                    self.pos[self.sel] = (nx as u8, ny as u8);
                    if self.last_moved != Some(self.sel) {
                        self.moves += 1;
                        self.last_moved = Some(self.sel);
                    }
                    if let Some((hi, hdest, _)) = self.hint {
                        if hi != self.sel || self.pos[self.sel] == hdest {
                            self.hint = None;
                        }
                    }
                    out.push(Event::Sfx(Sfx::Tick));
                    if self.sel == self.board.hero && self.pos[self.sel] == self.board.goal {
                        self.won = true;
                        self.held = false;
                        let (cell, ox, oy) = self.tray_geom();
                        let bx = ox + (self.board.goal.0 as f32 + 1.0) * cell;
                        let by = oy + (self.board.goal.1 as f32 + 1.0) * cell;
                        out.push(Event::Burst(bx, by, CORAL));
                        let summary = fill(
                            tr(lang, T::SlideDone),
                            &[("k", self.moves.to_string()), ("n", self.l().optimal.to_string())],
                        );
                        out.push(Event::Won(format!("{summary}{}", tr(lang, self.l().win))));
                        return;
                    }
                } else {
                    self.shake = 0.22;
                    out.push(Event::Sfx(Sfx::Oops));
                }
            }
            if input.a {
                self.held = false;
                out.push(Event::Sfx(Sfx::Pop));
            }
        } else {
            for &(pressed, dx, dy) in &dirs {
                if pressed {
                    if let Some(j) = self.nearest(dx as f32, dy as f32) {
                        self.sel = j;
                        out.push(Event::Sfx(Sfx::Tick));
                    }
                }
            }
            if input.a {
                self.held = true;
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
        let note = fill(tr(ctx.lang, T::SlideMoves), &[("k", self.moves.to_string())]);
        ui::header(ctx, ctx.t(l.name), CORAL, Some(&note));
        ui::bubble(ctx, ctx.t(l.rules), 64.0, CORAL);
        self.draw_tray(ctx);
        self.draw_panel(ctx);
        let items: Vec<(Btn, &str)> = if self.held {
            vec![
                (Btn::Dpad, ctx.t(T::SlidePush)),
                (Btn::A, ctx.t(T::SlideRelease)),
                (Btn::L, ctx.t(T::RollUndo)),
                (Btn::B, ctx.t(T::SlideRelease)),
            ]
        } else {
            vec![
                (Btn::Dpad, ctx.t(T::SlidePick)),
                (Btn::A, ctx.t(T::SlideGrab)),
                (Btn::L, ctx.t(T::RollUndo)),
                (Btn::X, ctx.t(T::HintHint)),
                (Btn::Y, ctx.t(T::HintSource)),
                (Btn::B, ctx.t(T::HintMenu)),
            ]
        };
        ui::hints(ctx, &items);
    }

    fn draw_tray(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let (cell, ox, oy) = self.tray_geom();
        let bw = self.board.w as f32 * cell;
        let bh = self.board.h as f32 * cell;
        let frame_pad = 10.0;
        let frame = rect(ox - frame_pad, oy - frame_pad, bw + frame_pad * 2.0, bh + frame_pad * 2.0);
        if ctx.occludes(frame) {
            return;
        }
        let (outer_col, inner_col, exit_col) = match theme {
            Theme::Play => (rgb(0x6B4B34), rgb(0x3B2A1E), SUN),
            Theme::Studio => (rgb(0x4D3A2C), rgb(0x2E2219), SUN),
            Theme::Expert => (rgb(0x273A52), rgb(0x131F2E), theme.accent()),
        };
        rounded(rect(frame.x, frame.y + 4.0, frame.width, frame.height), 14.0, fade(INK, 0.22));
        rounded(frame, 14.0, outer_col);
        rounded(rect(ox, oy, bw, bh), 8.0, inner_col);
        // Subtle recessed cell grid inside the tray.
        let grid_col = fade(PAPER, if theme == Theme::Expert { 0.06 } else { 0.05 });
        for gx in 1..self.board.w {
            let x = ox + gx as f32 * cell;
            line(x, oy + 4.0, x, oy + bh - 4.0, 1.0, grid_col);
        }
        for gy in 1..self.board.h {
            let y = oy + gy as f32 * cell;
            line(ox + 4.0, y, ox + bw - 4.0, y, 1.0, grid_col);
        }
        // Exit gate along the bottom frame aligned with goal.0.
        let gx = ox + self.board.goal.0 as f32 * cell;
        rounded(rect(gx + 2.0, oy + bh, cell * 2.0 - 4.0, frame_pad + 1.0), 4.0, exit_col);

        // Draw BFS hint target ghost first so blocks sit above or cleanly aligned.
        if let Some((hi, (hx, hy), _)) = self.hint {
            let p = self.board.pieces[hi];
            let pad = 4.0;
            let gr = rect(
                ox + hx as f32 * cell + pad,
                oy + hy as f32 * cell + pad,
                p.w as f32 * cell - pad * 2.0,
                p.h as f32 * cell - pad * 2.0,
            );
            let pulse = 0.20 + 0.12 * (ctx.time * 5.0).sin().abs();
            rounded(gr, 8.0, fade(SKY, pulse));
            rounded_outline(gr, 8.0, 2.5, SKY);
        }

        let g = self.board.grid(&self.pos);
        for (i, p) in self.board.pieces.iter().enumerate() {
            let (sx, sy) = self.shown[i];
            let is_sel = i == self.sel;
            let lifted = is_sel && self.held;
            let wobble =
                if lifted && self.shake > 0.0 { (self.time * 55.0).sin() * 3.5 * self.shake / 0.22 } else { 0.0 };
            let lift = if lifted { 2.5 } else { 0.0 };
            let pad = 3.0;
            let bx = ox + sx * cell + pad + wobble;
            let by = oy + sy * cell + pad - lift;
            let pw = p.w as f32 * cell - pad * 2.0;
            let ph = p.h as f32 * cell - pad * 2.0;
            let radius = if p.kind == PieceKind::Hero { 10.0 } else { 7.0 };
            let color = piece_color(p.kind, theme);
            // Shadow + main body + top sheen.
            rounded(rect(bx, by + 3.0 + lift * 0.5, pw, ph), radius, fade(INK, 0.28));
            rounded(rect(bx, by, pw, ph), radius, color);
            rounded(rect(bx + 6.0, by + 4.0, (pw - 12.0).max(8.0), 7.0), 3.5, fade(PAPER, 0.28));

            if p.kind == PieceKind::Hero {
                let cx = bx + pw * 0.5;
                let cy = by + ph * 0.52;
                if theme == Theme::Play {
                    let blink = (ctx.time * 0.55).rem_euclid(1.0) < 0.05;
                    face(cx, cy, cell * 1.15, ((ctx.time * 0.7).sin() * 0.6, 0.15), 1.0, blink);
                } else {
                    rounded_outline(rect(bx + 12.0, by + 12.0, pw - 24.0, ph - 24.0), 6.0, 2.0, fade(PAPER, 0.45));
                }
            }

            if let Some((hi, _, _)) = self.hint {
                if hi == i {
                    rounded_outline(rect(bx - 2.0, by - 2.0, pw + 4.0, ph + 4.0), radius + 2.0, 3.0, SKY);
                }
            }
            if is_sel {
                let ring_col = if self.held {
                    SUN
                } else if theme == Theme::Expert {
                    theme.accent()
                } else {
                    PAPER
                };
                let pulse = (ctx.time * 6.0).sin() * 1.0;
                rounded_outline(
                    rect(bx - 2.5 - pulse * 0.5, by - 2.5 - pulse * 0.5, pw + 5.0 + pulse, ph + 5.0 + pulse),
                    radius + 2.0,
                    3.0,
                    ring_col,
                );
                // Show open slide arrows when holding the block.
                if self.held {
                    let (ux, uy) = self.pos[i];
                    let cx = bx + pw * 0.5;
                    let cy = by + ph * 0.5;
                    let arr_col = fade(PAPER, 0.92);
                    for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        if self.board.can_place(&g, i, ux as i32 + dx, uy as i32 + dy) {
                            let tip_x = cx + dx as f32 * (pw * 0.5 + 8.0);
                            let tip_y = cy + dy as f32 * (ph * 0.5 + 8.0);
                            let base_x = cx + dx as f32 * (pw * 0.5 + 1.0);
                            let base_y = cy + dy as f32 * (ph * 0.5 + 1.0);
                            let (px, py) = (-dy as f32 * 5.0, dx as f32 * 5.0);
                            triangle(
                                v(tip_x, tip_y),
                                v(base_x + px, base_y + py),
                                v(base_x - px, base_y - py),
                                arr_col,
                            );
                        }
                    }
                }
            }
        }
    }

    fn draw_panel(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let area = rect(372.0, 118.0, W - 372.0 - 20.0, 300.0);
        if ctx.occludes(area) {
            return;
        }
        if theme == Theme::Play {
            panel(area, 18.0, PAPER);
        } else {
            ui::work_panel(area, theme, false);
        }
        let (ink, muted) = if theme == Theme::Play { (INK, INK_SOFT) } else { (theme.ink(), theme.muted()) };
        let cx = area.x + area.width * 0.5;
        ctx.fonts.draw(ctx.t(T::SlideCountLabel), cx, area.y + 30.0, 16.0, muted, Align::Center);
        ctx.fonts.draw(&self.moves.to_string(), cx, area.y + 84.0, 52.0, ink, Align::Center);
        let best = fill(ctx.t(T::SlideOptimal), &[("n", self.l().optimal.to_string())]);
        ctx.fonts.draw(&best, cx, area.y + 138.0, 17.0, muted, Align::Center);

        let pill = rect(area.x + 18.0, area.y + 166.0, area.width - 36.0, 36.0);
        let pill_col = if self.held { CORAL } else { SKY };
        rounded(pill, 18.0, fade(pill_col, 0.18));
        let status = if self.held { ctx.t(T::SlideHolding) } else { ctx.t(T::SlideNotHolding) };
        ctx.fonts.draw(status, cx, pill.y + 18.0, 15.0, ink, Align::Center);

        let extra = if let Some((_, _, dist)) = self.hint {
            fill(ctx.t(T::SlideHintLeft), &[("n", dist.to_string())])
        } else {
            fill(ctx.t(T::SlideUndoCount), &[("n", self.history.len().to_string())])
        };
        ctx.fonts.paragraph(&extra, cx, area.y + 224.0, 15.0, area.width - 32.0, muted, Align::Center);
    }
}

fn piece_color(kind: PieceKind, theme: Theme) -> Color {
    match (kind, theme) {
        (PieceKind::Hero, _) => CORAL,
        (PieceKind::Vert, Theme::Expert) => rgb(0xD49445),
        (PieceKind::Vert, _) => GOLD,
        (PieceKind::Horiz, Theme::Expert) => rgb(0x3D9988),
        (PieceKind::Horiz, _) => MINT,
        (PieceKind::Unit, Theme::Expert) => rgb(0x5279A8),
        (PieceKind::Unit, _) => WOOD,
    }
}

pub fn describe(ctx: &Ctx, level: usize) -> String {
    ctx.t(LEVELS[level].rules).to_string()
}

/// Miniature wooden tray showing `level`'s blocks and exit, for cards and the level path.
pub fn art(r: Rectangle, level: usize) {
    let l = &LEVELS[level.min(LEVELS.len() - 1)];
    let board = Board::parse(l.rows, l.goal);
    let cell = ((r.height - 20.0) / board.h as f32).min((r.width - 20.0) / board.w as f32);
    let bw = board.w as f32 * cell;
    let bh = board.h as f32 * cell;
    let ox = r.x + (r.width - bw) * 0.5;
    let oy = r.y + (r.height - bh) * 0.5;
    rounded(rect(ox - 5.0, oy - 5.0, bw + 10.0, bh + 10.0), 7.0, rgb(0x5A3F2B));
    rounded(rect(ox, oy, bw, bh), 4.0, rgb(0x2E2219));
    rounded(rect(ox + board.goal.0 as f32 * cell + 1.0, oy + bh, cell * 2.0 - 2.0, 5.0), 2.0, SUN);
    for p in &board.pieces {
        let bx = ox + p.x as f32 * cell + 1.5;
        let by = oy + p.y as f32 * cell + 1.5;
        let pw = p.w as f32 * cell - 3.0;
        let ph = p.h as f32 * cell - 3.0;
        rounded(rect(bx, by, pw, ph), 3.0, piece_color(p.kind, l.theme));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_parses_cleanly_and_matches_optimal_moves() {
        for (i, l) in LEVELS.iter().enumerate() {
            let b = Board::parse(l.rows, l.goal);
            let start = b.start_pos();
            assert_eq!(b.pieces[b.hero].kind, PieceKind::Hero, "level {i}");
            assert_eq!((b.pieces[b.hero].w, b.pieces[b.hero].h), (2, 2), "level {i}");
            let (dist, _, _) = b.solve(&start).unwrap_or_else(|| panic!("level {i} unsolvable"));
            assert_eq!(dist, l.optimal, "level {i} optimal mismatch");
        }
    }

    fn press(scene: &mut Scene, f: impl Fn(&mut Input)) -> Vec<Event> {
        let mut out = Vec::new();
        let mut input = Input::default();
        f(&mut input);
        scene.update(Lang::En, &input, 1.0 / 60.0, &mut out);
        out
    }

    #[test]
    fn sliding_same_block_counts_as_one_move_and_undo_restores() {
        let mut s = Scene::new(0);
        // Level 0: "1AA2", "VAAW", "V.3W", "4..5" — piece '3' is at (2, 2).
        let idx3 = s.board.pieces.iter().position(|p| p.x == 2 && p.y == 2).unwrap();
        s.sel = idx3;
        press(&mut s, |i| i.a = true);
        assert!(s.held);
        // Push left to (1, 2) then down to (1, 3): two cells, one piece-move.
        press(&mut s, |i| i.left = true);
        assert_eq!(s.pos[idx3], (1, 2));
        assert_eq!(s.moves, 1);
        press(&mut s, |i| i.down = true);
        assert_eq!(s.pos[idx3], (1, 3));
        assert_eq!(s.moves, 1);
        // B releases without opening menu.
        assert!(s.cancel());
        assert!(!s.held);
        assert!(!s.cancel());
        // L undoes both steps cleanly.
        press(&mut s, |i| i.l = true);
        assert_eq!(s.pos[idx3], (1, 2));
        assert_eq!(s.moves, 1);
        press(&mut s, |i| i.l = true);
        assert_eq!(s.pos[idx3], (2, 2));
        assert_eq!(s.moves, 0);
    }

    #[test]
    fn optimal_path_wins_level_one_in_seven_moves() {
        let mut s = Scene::new(0);
        let path = s.board.solve_path(&s.pos).unwrap();
        assert_eq!(path.len(), 7);
        let mut won = false;
        for (idx, (tx, ty)) in path {
            s.sel = idx;
            press(&mut s, |i| i.a = true);
            while s.pos[idx] != (tx, ty) {
                let (cx, cy) = s.pos[idx];
                let ev = if tx > cx {
                    press(&mut s, |i| i.right = true)
                } else if tx < cx {
                    press(&mut s, |i| i.left = true)
                } else if ty > cy {
                    press(&mut s, |i| i.down = true)
                } else {
                    press(&mut s, |i| i.up = true)
                };
                if ev.iter().any(|e| matches!(e, Event::Won(_))) {
                    won = true;
                }
            }
            if !won {
                press(&mut s, |i| i.a = true);
            }
        }
        assert!(won && s.won);
        assert_eq!(s.moves, 7);
    }
}
