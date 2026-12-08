//! Squares in a Box, inspired by Ed Pegg Jr.'s "Math Games: Square Packing"
//! on MathPuzzle.com.
//!
//! Push unit squares into the smallest square box. The left wall and the
//! floor stay put; the right and top of the frame follow the squares, so the
//! box is always the smallest square holding them all. Five squares need a
//! side of 3 kept straight, but only 2 + 1/√2 with the middle one turned.
//! The records come from Erich Friedman's "Packing Unit Squares in Squares".

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx, Theme};
use raylib_sys::{Color, Rectangle};
use std::f64::consts::FRAC_1_SQRT_2;

pub const ID: &str = "packing";

pub struct Level {
    pub name: T,
    pub rules: T,
    pub win: T,
    pub theme: Theme,
    pub squares: usize,
    /// The largest box side that wins.
    pub target: f64,
}

pub const LEVELS: [Level; 4] = [
    Level { name: T::Pack1, rules: T::Pack1Rules, win: T::Pack1Win, theme: Theme::Play, squares: 4, target: 2.0 },
    Level { name: T::Pack2, rules: T::Pack2Rules, win: T::Pack2Win, theme: Theme::Play, squares: 5, target: 2.75 },
    Level { name: T::Pack3, rules: T::Pack3Rules, win: T::Pack3Win, theme: Theme::Studio, squares: 10, target: 3.75 },
    Level { name: T::Pack4, rules: T::Pack4Rules, win: T::Pack4Win, theme: Theme::Expert, squares: 17, target: 4.75 },
];

/// A unit square: its centre, with the floor at y = 0, and its turn in
/// degrees, anticlockwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Square {
    pub x: f64,
    pub y: f64,
    pub deg: f64,
}

impl Square {
    const fn at(x: f64, y: f64, deg: f64) -> Square {
        Square { x, y, deg }
    }

    pub fn corners(&self) -> [(f64, f64); 4] {
        let (sin, cos) = self.deg.to_radians().sin_cos();
        [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
            .map(|(u, v)| (self.x + u * cos - v * sin, self.y + u * sin + v * cos))
    }

    fn axes(&self) -> [(f64, f64); 2] {
        let (sin, cos) = self.deg.to_radians().sin_cos();
        [(cos, sin), (-sin, cos)]
    }
}

/// Squares may touch; they overlap only when they cross by more than this.
const EPS: f64 = 1e-6;

/// Whether two squares overlap, by the separating axis test.
pub fn overlap(a: &Square, b: &Square) -> bool {
    let (ca, cb) = (a.corners(), b.corners());
    a.axes().iter().chain(b.axes().iter()).all(|&(ax, ay)| {
        let project = |c: &[(f64, f64); 4]| {
            c.iter().fold((f64::MAX, f64::MIN), |(lo, hi), &(x, y)| {
                let d = x * ax + y * ay;
                (lo.min(d), hi.max(d))
            })
        };
        let ((a0, a1), (b0, b1)) = (project(&ca), project(&cb));
        a0.max(b0) < a1.min(b1) - EPS
    })
}

/// The side of the smallest box with its corner at the origin that holds them all.
pub fn side(squares: &[Square]) -> f64 {
    squares.iter().flat_map(|s| s.corners()).fold(0.0, |m: f64, (x, y)| m.max(x).max(y))
}

/// A known packing that reaches each level's target.
pub fn reference(level: usize) -> Vec<Square> {
    let mut out = Vec::new();
    match level {
        0 => {
            for (x, y) in [(0.5, 0.5), (1.5, 0.5), (0.5, 1.5), (1.5, 1.5)] {
                out.push(Square::at(x, y, 0.0));
            }
        }
        1 => {
            // Four corners and a turned square in the middle: 2 + 1/√2.
            let s = 2.0 + FRAC_1_SQRT_2;
            for (x, y) in [(0.5, 0.5), (s - 0.5, 0.5), (0.5, s - 0.5), (s - 0.5, s - 0.5)] {
                out.push(Square::at(x, y, 0.0));
            }
            out.push(Square::at(s / 2.0, s / 2.0, 45.0));
        }
        _ => {
            // A staircase in two corners and a band of turned squares
            // along the diagonal between them: n - 1 + 1/√2.
            let steps = if level == 2 { 2 } else { 3 };
            let s = steps as f64 + 1.0 + FRAC_1_SQRT_2;
            for row in 0..steps {
                for col in 0..steps - row {
                    let (x, y) = (col as f64 + 0.5, row as f64 + 0.5);
                    out.push(Square::at(x, y, 0.0));
                    out.push(Square::at(s - x, s - y, 0.0));
                }
            }
            for k in 1..=steps + 2 {
                let t = k as f64 * FRAC_1_SQRT_2;
                out.push(Square::at(t, s - t, 45.0));
            }
        }
    }
    out
}

/// The loose grid the squares start in.
fn start(n: usize) -> Vec<Square> {
    let cols = (n as f64).sqrt().ceil() as usize;
    (0..n).map(|i| Square::at(0.65 + 1.3 * (i % cols) as f64, 0.65 + 1.3 * (i / cols) as f64, 0.0)).collect()
}

/// How far a held square moves for one press, and turns.
const STEP: f64 = 0.05;
const TURN: f64 = 5.0;

pub struct Scene {
    pub level: usize,
    squares: Vec<Square>,
    sel: usize,
    /// The square in hand and where it was picked up.
    held: Option<Square>,
    /// The box as drawn, easing towards the real side.
    shown: f64,
    /// How far the box reaches on screen, in units.
    room: f64,
    ghosts: usize,
    shake: f32,
    toast: Option<(String, f32, Color)>,
    won: bool,
    time: f32,
}

impl Scene {
    pub fn new(level: usize) -> Scene {
        let squares = start(LEVELS[level].squares);
        let side = side(&squares);
        Scene {
            level,
            squares,
            sel: 0,
            held: None,
            shown: side,
            room: side + 0.6,
            ghosts: 0,
            shake: 0.0,
            toast: None,
            won: false,
            time: 0.0,
        }
    }

    fn l(&self) -> &'static Level {
        &LEVELS[self.level]
    }

    fn side(&self) -> f64 {
        side(&self.squares)
    }

    /// Whether square `i` may stand at `s`: inside the walls and the room on
    /// screen, crossing no other square.
    fn fits(&self, i: usize, s: &Square) -> bool {
        let inside = s.corners().iter().all(|&(x, y)| x >= -EPS && y >= -EPS && x <= self.room && y <= self.room);
        inside && self.squares.iter().enumerate().all(|(j, other)| j == i || !overlap(s, other))
    }

    /// Moves the held square by (dx, dy), stopping where it first touches.
    fn slide(&mut self, dx: f64, dy: f64) -> bool {
        let here = self.squares[self.sel];
        let moved = |t: f64| Square { x: here.x + dx * t, y: here.y + dy * t, ..here };
        if self.fits(self.sel, &moved(1.0)) {
            self.squares[self.sel] = moved(1.0);
            return true;
        }
        let (mut lo, mut hi) = (0.0, 1.0);
        while (hi - lo) * STEP > 1e-5 {
            let mid = (lo + hi) / 2.0;
            if self.fits(self.sel, &moved(mid)) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        self.squares[self.sel] = moved(lo);
        lo * STEP > 1e-4
    }

    fn turn(&mut self, by: f64) -> bool {
        let here = self.squares[self.sel];
        let turned = Square { deg: (here.deg + by).rem_euclid(360.0), ..here };
        let ok = self.fits(self.sel, &turned);
        if ok {
            self.squares[self.sel] = turned;
        }
        ok
    }

    /// The nearest square in the direction (dx, dy), within a wide cone.
    fn nearest(&self, dx: f64, dy: f64) -> Option<usize> {
        let here = self.squares[self.sel];
        (0..self.squares.len())
            .filter(|&j| j != self.sel)
            .filter_map(|j| {
                let (ox, oy) = (self.squares[j].x - here.x, self.squares[j].y - here.y);
                let dist = ox.hypot(oy);
                let along = ox * dx + oy * dy;
                (along > 0.5 * dist && dist > 1e-9).then_some((j, dist))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(j, _)| j)
    }

    /// B puts a held square back where it was picked up.
    pub fn cancel(&mut self) -> bool {
        match self.held.take() {
            Some(before) => {
                self.squares[self.sel] = before;
                true
            }
            None => false,
        }
    }

    pub fn update(&mut self, lang: Lang, input: &Input, dt: f32, out: &mut Vec<Event>) {
        self.time += dt;
        self.shake = (self.shake - dt).max(0.0);
        self.shown += (self.side() - self.shown) * (1.0 - (-14.0 * dt as f64).exp());
        if let Some(t) = &mut self.toast {
            t.1 += dt;
            if t.1 > 2.6 {
                self.toast = None;
            }
        }
        if self.won {
            return;
        }
        let dir = [(input.left, -1.0, 0.0), (input.right, 1.0, 0.0), (input.up, 0.0, 1.0), (input.down, 0.0, -1.0)];
        if self.held.is_some() {
            for &(pressed, dx, dy) in &dir {
                if pressed && !self.slide(dx * STEP, dy * STEP) {
                    out.push(Event::Sfx(Sfx::Tick));
                }
            }
            for (pressed, by) in [(input.l, TURN), (input.r, -TURN)] {
                if pressed && !self.turn(by) {
                    self.shake = 0.3;
                    out.push(Event::Sfx(Sfx::Oops));
                }
            }
            if input.a {
                self.held = None;
                out.push(Event::Sfx(Sfx::Pop));
                if self.side() <= self.l().target + 1e-9 {
                    self.won = true;
                    out.push(Event::Won(tr(lang, self.l().win).to_string()));
                }
            }
        } else {
            for &(pressed, dx, dy) in &dir {
                if pressed {
                    if let Some(j) = self.nearest(dx, dy) {
                        self.sel = j;
                        out.push(Event::Sfx(Sfx::Tick));
                    }
                }
            }
            if input.a {
                self.held = Some(self.squares[self.sel]);
                out.push(Event::Sfx(Sfx::Pop));
            }
        }
        if input.x {
            let n = self.squares.len();
            self.ghosts = (self.ghosts + 1).min(n);
            out.push(Event::Sfx(Sfx::Chime(4)));
            self.toast = Some((tr(lang, T::PackHintShown).to_string(), 0.0, SKY));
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
        ui::header(ctx, ctx.t(l.name), SKY, Some(&fill(ctx.t(T::PackCount), &[("n", l.squares.to_string())])));
        ui::bubble(ctx, ctx.t(l.rules), 64.0, SKY);
        self.draw_box(ctx);
        self.draw_panel(ctx);
        if let Some((text, age, color)) = &self.toast {
            ui::toast(ctx, text, 196.0, 424.0, *age, 2.6, *color);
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
                (Btn::Dpad, ctx.t(T::PackChoose)),
                (Btn::A, ctx.t(T::TileTake)),
                (Btn::X, ctx.t(T::HintHint)),
                (Btn::Y, ctx.t(T::HintSource)),
                (Btn::B, ctx.t(T::HintMenu)),
            ]
        };
        ui::hints(ctx, &items);
    }

    /// Pixels per unit and the box's corner on screen.
    fn frame(&self) -> (f32, f32, f32) {
        let unit = (300.0 / self.room as f32).floor();
        (unit, 44.0, 418.0)
    }

    fn draw_box(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let (unit, ox, oy) = self.frame();
        let to = |x: f64, y: f64| (ox + x as f32 * unit, oy - y as f32 * unit);
        let room = self.room as f32 * unit;
        let (ink, muted) = if theme == Theme::Play { (INK, INK_SOFT) } else { (theme.ink(), theme.muted()) };
        let floor = rect(ox, oy - room, room, room);
        if theme == Theme::Play {
            rounded(
                rect(floor.x - 10.0, floor.y - 10.0, floor.width + 20.0, floor.height + 20.0),
                14.0,
                fade(PAPER, 0.7),
            );
        } else {
            ui::work_panel(rect(floor.x - 10.0, floor.y - 10.0, floor.width + 20.0, floor.height + 20.0), theme, false);
        }
        // The target, a faint square to aim for.
        let target = self.l().target as f32 * unit;
        fill_rect(rect(ox, oy - target, target, target), fade(MINT, if theme == Theme::Expert { 0.12 } else { 0.16 }));
        // The box, following the squares.
        let side = self.shown as f32 * unit;
        let fits = self.side() <= self.l().target + 1e-9;
        let edge = if fits { MINT } else { SKY };
        fill_rect(rect(ox, oy - side, side, side), fade(edge, 0.1));
        dashed(ox + side, oy, ox + side, oy - side, 3.0, 7.0, edge);
        dashed(ox, oy - side, ox + side, oy - side, 3.0, 7.0, edge);
        // The fixed walls.
        rounded(rect(ox - 6.0, oy - room, 6.0, room + 6.0), 2.0, ink);
        rounded(rect(ox - 6.0, oy, room + 6.0, 6.0), 2.0, ink);
        for g in reference(self.level).iter().take(self.ghosts) {
            let (x, y) = to(g.x, g.y);
            rect_rot(x, y, unit - 2.0, unit - 2.0, -g.deg as f32, fade(muted, 0.22));
        }
        for (i, s) in self.squares.iter().enumerate() {
            let held = self.held.is_some() && i == self.sel;
            let wobble = if held && self.shake > 0.0 { (self.time * 50.0).sin() * 4.0 * self.shake / 0.3 } else { 0.0 };
            let (x, y) = to(s.x, s.y);
            let color = FRIENDS[i % FRIENDS.len()];
            with_transform(x, y, -s.deg as f32 + wobble, 1.0, 1.0, || {
                tile(unit, color, held, ctx.time + i as f32);
            });
        }
        if let Some(s) = self.squares.get(self.sel) {
            let (x, y) = to(s.x, s.y);
            let pulse = (ctx.time * 6.0).sin() * 1.5;
            let ring = if self.held.is_some() {
                CORAL
            } else if theme == Theme::Expert {
                theme.accent()
            } else {
                ink
            };
            with_transform(x, y, -s.deg as f32, 1.0, 1.0, || {
                let r = unit / 2.0 + 4.0 + pulse;
                rounded_outline(rect(-r, -r, r * 2.0, r * 2.0), unit * 0.2, 3.0, ring);
            });
        }
    }

    fn draw_panel(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let area = rect(388.0, 118.0, W - 388.0 - 18.0, 300.0);
        if theme == Theme::Play {
            panel(area, 18.0, PAPER);
        } else {
            ui::work_panel(area, theme, false);
        }
        let (ink, muted) = if theme == Theme::Play { (INK, INK_SOFT) } else { (theme.ink(), theme.muted()) };
        let fits = self.side() <= self.l().target + 1e-9;
        let x = area.x + area.width / 2.0;
        rounded(
            rect(area.x + 16.0, area.y + 200.0, area.width - 32.0, 34.0),
            17.0,
            fade(if fits { MINT } else { SKY }, 0.2),
        );
        ctx.fonts.draw(ctx.t(T::PackSide), x, area.y + 28.0, 17.0, muted, Align::Center);
        ctx.fonts.draw(
            &format!("{:.3}", self.side()),
            x,
            area.y + 84.0,
            50.0,
            if fits { MINT } else { ink },
            Align::Center,
        );
        let goal = fill(ctx.t(T::PackTarget), &[("t", format!("{:.3}", self.l().target))]);
        ctx.fonts.draw(&goal, x, area.y + 140.0, 18.0, ink, Align::Center);
        let held = if self.held.is_some() { ctx.t(T::PackHolding) } else { ctx.t(T::PackNotHolding) };
        ctx.fonts.draw(held, x, area.y + 170.0, 14.0, muted, Align::Center);
        let status = if fits { ctx.t(T::PackFits) } else { ctx.t(T::PackTooBig) };
        ctx.fonts.draw(status, x, area.y + 217.0, 15.0, ink, Align::Center);
        let turned = self.squares.get(self.sel).map_or(0.0, |s| s.deg);
        let angle = fill(ctx.t(T::PackAngle), &[("d", format!("{}", turned.round() as i32))]);
        ctx.fonts.draw(&angle, x, area.y + 264.0, 15.0, muted, Align::Center);
    }

    /// Puts the first `count` squares where the reference packing has them,
    /// for screenshots, and selects the last of those.
    pub fn show_reference(&mut self, count: usize) {
        let reference = reference(self.level);
        for (i, s) in reference.into_iter().take(count).enumerate() {
            self.squares[i] = s;
        }
        self.sel = count.saturating_sub(1);
        self.shown = self.side();
    }
}

/// One square friend, centred on the origin, `unit` wide.
fn tile(unit: f32, color: Color, lifted: bool, time: f32) {
    let h = unit / 2.0;
    let r = unit * 0.16;
    let lift = if lifted { unit * 0.08 } else { 0.0 };
    rounded(rect(-h, -h + unit * 0.06, unit, unit), r, fade(INK, if lifted { 0.22 } else { 0.14 }));
    rounded(rect(-h, -h - lift, unit, unit), r, color);
    rounded(rect(-h + unit * 0.1, -h + unit * 0.08 - lift, unit * 0.34, unit * 0.15), unit * 0.07, fade(PAPER, 0.35));
    if unit >= 30.0 {
        let blink = (time * 0.6).rem_euclid(1.0) < 0.05;
        face(0.0, unit * 0.06 - lift, unit * 0.78, ((time * 0.8).sin() * 0.8, 0.2), 1.0, blink);
    }
}

pub fn describe(ctx: &Ctx, level: usize) -> String {
    ctx.t(LEVELS[level].rules).to_string()
}

/// The level's reference packing in its box, for cards and the level path.
pub fn art(r: Rectangle, level: usize) {
    let squares = reference(level.min(LEVELS.len() - 1));
    let side = side(&squares) as f32;
    let unit = ((r.height - 26.0) / side).min((r.width - 26.0) / side);
    let (ox, oy) = (r.x + (r.width - side * unit) / 2.0, r.y + (r.height + side * unit) / 2.0);
    fill_rect(rect(ox, oy - side * unit, side * unit, side * unit), fade(PAPER, 0.7));
    rounded(rect(ox - 3.0, oy - side * unit, 3.0, side * unit + 3.0), 1.0, INK_SOFT);
    rounded(rect(ox - 3.0, oy, side * unit + 3.0, 3.0), 1.0, INK_SOFT);
    for (i, s) in squares.iter().enumerate() {
        let (x, y) = (ox + s.x as f32 * unit, oy - s.y as f32 * unit);
        rect_rot(x, y, unit - 1.5, unit - 1.5, -s.deg as f32, FRIENDS[i % FRIENDS.len()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_may_touch_but_not_cross() {
        let a = Square::at(0.5, 0.5, 0.0);
        assert!(!overlap(&a, &Square::at(1.5, 0.5, 0.0)), "side by side");
        assert!(overlap(&a, &Square::at(1.49, 0.5, 0.0)));
        // A turned square reaches 1/√2 from its centre.
        assert!(!overlap(&a, &Square::at(1.0 + FRAC_1_SQRT_2, 0.5, 45.0)));
        assert!(overlap(&a, &Square::at(1.0 + FRAC_1_SQRT_2 - 0.01, 0.5, 45.0)));
    }

    #[test]
    fn every_reference_packing_fits_and_reaches_its_target() {
        for (level, l) in LEVELS.iter().enumerate() {
            let squares = reference(level);
            assert_eq!(squares.len(), l.squares, "level {level}");
            for (i, a) in squares.iter().enumerate() {
                assert!(a.corners().iter().all(|&(x, y)| x >= -EPS && y >= -EPS), "level {level} square {i}");
                for b in &squares[i + 1..] {
                    assert!(!overlap(a, b), "level {level}: {a:?} {b:?}");
                }
            }
            assert!(side(&squares) <= l.target, "level {level}: {}", side(&squares));
        }
        // 2 + 1/√2, 3 + 1/√2 and 4 + 1/√2.
        for (level, want) in [(1, 2.0), (2, 3.0), (3, 4.0)] {
            assert!((side(&reference(level)) - want - FRAC_1_SQRT_2).abs() < 1e-9);
        }
        for (level, l) in LEVELS.iter().enumerate() {
            assert!(side(&start(l.squares)) > l.target + 0.3, "level {level} starts loose");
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
    fn a_pushed_square_stops_touching_and_a_blocked_one_cannot_turn() {
        let mut scene = Scene::new(0);
        // Square 1 sits at x = 1.95; push it left towards square 0 at 0.65.
        scene.sel = 1;
        press(&mut scene, |i| i.a = true);
        for _ in 0..40 {
            press(&mut scene, |i| i.left = true);
        }
        let gap = scene.squares[1].x - scene.squares[0].x;
        assert!((gap - 1.0).abs() < 1e-4, "stopped touching: {gap}");
        let before = scene.squares[1];
        press(&mut scene, |i| i.l = true);
        assert_eq!(scene.squares[1], before, "turning would cross the neighbour");
        // B puts it back where it was picked up.
        assert!(scene.cancel());
        assert!((scene.squares[1].x - 1.95).abs() < 1e-9);
    }

    #[test]
    fn sliding_the_last_corner_in_wins_five_squares() {
        let mut scene = Scene::new(1);
        let goal = reference(1);
        // Four squares where the reference has them, the turned one included;
        // the fifth waits off to the right.
        for i in [0, 2, 3, 4] {
            scene.squares[i] = goal[i];
        }
        scene.squares[1] = Square::at(3.8, 0.5, 0.0);
        scene.sel = 1;
        press(&mut scene, |i| i.a = true);
        for _ in 0..40 {
            press(&mut scene, |i| i.left = true);
        }
        assert!((scene.squares[1].x - goal[1].x).abs() < 1e-4, "it stops against the turned square");
        let events = press(&mut scene, |i| i.a = true);
        assert!(events.iter().any(|e| matches!(e, Event::Won(_))), "side {}", scene.side());
        assert!(scene.side() < 2.708);
    }

    #[test]
    fn walls_hold_and_the_frame_follows() {
        let mut scene = Scene::new(0);
        press(&mut scene, |i| i.a = true);
        for _ in 0..30 {
            press(&mut scene, |i| i.left = true);
            press(&mut scene, |i| i.down = true);
        }
        assert!((scene.squares[0].x - 0.5).abs() < 1e-4 && (scene.squares[0].y - 0.5).abs() < 1e-4);
        assert!((scene.side() - 2.45).abs() < 1e-9, "the far squares set the side");
    }
}
