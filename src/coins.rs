//! Balance Detective, inspired by Ed Pegg Jr.'s TROY coin-weighing game on
//! MathPuzzle.com.
//!
//! One coin among identical gold coins is fake, lighter or heavier. A balance
//! with no weights may be used a few times. The fake is not hidden in advance:
//! each weighing comes out the way that leaves the most possibilities (ties
//! go balance, left down, right down), so only a plan that works however the
//! scale tips can win, and every replay comes out the same.

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx, Theme};
use raylib_sys::{Color, Rectangle};
use std::collections::HashMap;

pub const ID: &str = "coins";

pub struct Level {
    pub name: T,
    pub rules: T,
    pub win: T,
    pub theme: Theme,
    /// Suspect coins, numbered from 1.
    pub coins: usize,
    /// Whether one more coin, known to be real, sits on the table too.
    pub genuine: bool,
    /// Whether the fake is known to be lighter.
    pub light: bool,
    pub weighings: usize,
}

pub const LEVELS: [Level; 6] = [
    Level {
        name: T::Coins1,
        rules: T::Coins1Rules,
        win: T::Coins1Win,
        theme: Theme::Play,
        coins: 3,
        genuine: false,
        light: true,
        weighings: 1,
    },
    Level {
        name: T::Coins2,
        rules: T::Coins2Rules,
        win: T::Coins2Win,
        theme: Theme::Play,
        coins: 8,
        genuine: false,
        light: true,
        weighings: 2,
    },
    Level {
        name: T::Coins3,
        rules: T::Coins3Rules,
        win: T::Coins3Win,
        theme: Theme::Studio,
        coins: 3,
        genuine: false,
        light: false,
        weighings: 2,
    },
    Level {
        name: T::Coins4,
        rules: T::Coins4Rules,
        win: T::Coins4Win,
        theme: Theme::Studio,
        coins: 4,
        genuine: true,
        light: false,
        weighings: 2,
    },
    Level {
        name: T::Coins5,
        rules: T::Coins5Rules,
        win: T::Coins5Win,
        theme: Theme::Expert,
        coins: 12,
        genuine: false,
        light: false,
        weighings: 3,
    },
    Level {
        name: T::Coins6,
        rules: T::Coins6Rules,
        win: T::Coins6Win,
        theme: Theme::Expert,
        coins: 13,
        genuine: true,
        light: false,
        weighings: 3,
    },
];

/// Coins counted by what they may still be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Counts {
    /// Could be the fake, lighter or heavier.
    pub unknown: usize,
    /// Could only be a light fake.
    pub light: usize,
    /// Could only be a heavy fake.
    pub heavy: usize,
    /// Known to be real.
    pub clear: usize,
}

impl Counts {
    fn total(self) -> usize {
        self.unknown + self.light + self.heavy + self.clear
    }

    /// The answers still possible: a coin and which way it is off.
    fn possibilities(self) -> usize {
        2 * self.unknown + self.light + self.heavy
    }
}

/// How many coins of each kind go on each pan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub left: Counts,
    pub right: Counts,
}

/// Which way the scale tipped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    Balance,
    LeftDown,
    RightDown,
}

const TIPS: [Tip; 3] = [Tip::Balance, Tip::LeftDown, Tip::RightDown];

/// What `c` becomes after weighing by `plan` and seeing `tip`.
fn after(c: Counts, plan: &Plan, tip: Tip) -> Counts {
    let (l, r) = (plan.left, plan.right);
    let weighed = |k: fn(Counts) -> usize| k(l) + k(r);
    let total = c.total();
    let next = match tip {
        Tip::Balance => Counts {
            unknown: c.unknown - weighed(|k| k.unknown),
            light: c.light - weighed(|k| k.light),
            heavy: c.heavy - weighed(|k| k.heavy),
            clear: 0,
        },
        // A heavy coin on the left or a light coin on the right.
        Tip::LeftDown => Counts { unknown: 0, light: r.unknown + r.light, heavy: l.unknown + l.heavy, clear: 0 },
        Tip::RightDown => Counts { unknown: 0, light: l.unknown + l.light, heavy: r.unknown + r.heavy, clear: 0 },
    };
    Counts { clear: total - next.unknown - next.light - next.heavy, ..next }
}

/// Every way to load the pans with the same number of coins.
fn plans(c: Counts) -> Vec<Plan> {
    let mut out = Vec::new();
    for size in 1..=c.total() / 2 {
        for lu in 0..=c.unknown.min(size) {
            for ll in 0..=c.light.min(size - lu) {
                for lh in 0..=c.heavy.min(size - lu - ll) {
                    let lc = size - lu - ll - lh;
                    if lc > c.clear {
                        continue;
                    }
                    let left = Counts { unknown: lu, light: ll, heavy: lh, clear: lc };
                    for ru in 0..=(c.unknown - lu).min(size) {
                        for rl in 0..=(c.light - ll).min(size - ru) {
                            for rh in 0..=(c.heavy - lh).min(size - ru - rl) {
                                let rc = size - ru - rl - rh;
                                if lc + rc > c.clear {
                                    continue;
                                }
                                out.push(Plan { left, right: Counts { unknown: ru, light: rl, heavy: rh, clear: rc } });
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// A first weighing that finds the fake whatever the scale shows, if any.
pub fn plan(c: Counts, weighings: usize) -> Option<Plan> {
    fn go(c: Counts, k: usize, memo: &mut HashMap<(Counts, usize), Option<Plan>>) -> Option<Plan> {
        if k == 0 || c.possibilities() <= 1 {
            return None;
        }
        // Three outcomes per weighing: more possibilities than 3^k cannot be told apart.
        if c.possibilities() > 3usize.pow(k as u32) {
            return None;
        }
        if let Some(found) = memo.get(&(c, k)) {
            return *found;
        }
        let found = plans(c).into_iter().find(|p| {
            TIPS.iter().all(|&tip| {
                let next = after(c, p, tip);
                next.possibilities() <= 1 || go(next, k - 1, memo).is_some()
            })
        });
        memo.insert((c, k), found);
        found
    }
    go(c, weighings, &mut HashMap::new())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pan {
    Table,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Unknown,
    Light,
    Heavy,
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cursor {
    Coin(usize),
    Scale,
}

struct Weighing {
    left: Vec<usize>,
    right: Vec<usize>,
    tip: Tip,
}

pub struct Scene {
    pub level: usize,
    pan: Vec<Pan>,
    /// Whether each coin may still be a heavy fake, or a light one.
    heavy: Vec<bool>,
    light: Vec<bool>,
    cursor: Cursor,
    log: Vec<Weighing>,
    /// The beam's angle as drawn, in degrees, and how long the current
    /// weighing has run.
    tilt: f32,
    weighing: Option<f32>,
    wobble: f32,
    hint: Option<String>,
    hint_ready: bool,
    toast: Option<(String, f32, Color)>,
    /// The fake once found, whether it is heavy, and how long ago.
    found: Option<(usize, bool, f32)>,
    /// Two answers that both still fit once the weighings ran out.
    failed: Option<String>,
    won: bool,
    time: f32,
}

/// Seconds from pressing "weigh" until the coins return to the table.
const SETTLE: f32 = 1.25;
/// At most this many coins to a row on the table.
const MAX_ROW: usize = 7;

impl Scene {
    pub fn new(level: usize) -> Scene {
        let l = &LEVELS[level];
        let total = l.coins + usize::from(l.genuine);
        Scene {
            level,
            pan: vec![Pan::Table; total],
            heavy: (0..total).map(|i| i < l.coins && !l.light).collect(),
            light: (0..total).map(|i| i < l.coins).collect(),
            cursor: Cursor::Coin(0),
            log: Vec::new(),
            tilt: 0.0,
            weighing: None,
            wobble: 0.0,
            hint: None,
            hint_ready: false,
            toast: None,
            found: None,
            failed: None,
            won: false,
            time: 0.0,
        }
    }

    /// Puts coins (numbered from 1) on the pans, for screenshots, and points
    /// at the scale.
    pub fn stage(&mut self, left: &[usize], right: &[usize]) {
        for (coins, pan) in [(left, Pan::Left), (right, Pan::Right)] {
            for &n in coins {
                self.pan[n - 1] = pan;
            }
        }
        self.cursor = Cursor::Scale;
    }

    fn l(&self) -> &'static Level {
        &LEVELS[self.level]
    }

    fn total(&self) -> usize {
        self.pan.len()
    }

    /// Coins per row: the rows share them evenly.
    fn columns(&self) -> usize {
        let rows = self.total().div_ceil(MAX_ROW);
        self.total().div_ceil(rows)
    }

    fn kind(&self, i: usize) -> Kind {
        match (self.heavy[i], self.light[i]) {
            (true, true) => Kind::Unknown,
            (false, true) => Kind::Light,
            (true, false) => Kind::Heavy,
            (false, false) => Kind::Clear,
        }
    }

    fn counts(&self) -> Counts {
        let mut c = Counts::default();
        for i in 0..self.total() {
            match self.kind(i) {
                Kind::Unknown => c.unknown += 1,
                Kind::Light => c.light += 1,
                Kind::Heavy => c.heavy += 1,
                Kind::Clear => c.clear += 1,
            }
        }
        c
    }

    fn on(&self, pan: Pan) -> Vec<usize> {
        (0..self.total()).filter(|&i| self.pan[i] == pan).collect()
    }

    /// The answers left: coin and whether it is heavy.
    fn answers(&self) -> Vec<(usize, bool)> {
        let mut out = Vec::new();
        for i in 0..self.total() {
            if self.light[i] {
                out.push((i, false));
            }
            if self.heavy[i] {
                out.push((i, true));
            }
        }
        out
    }

    /// How the scale tips for the coins on it now: the way that keeps the
    /// most answers alive.
    fn tip(&self) -> Tip {
        let (left, right) = (self.on(Pan::Left), self.on(Pan::Right));
        let left_down =
            left.iter().filter(|&&i| self.heavy[i]).count() + right.iter().filter(|&&i| self.light[i]).count();
        let right_down =
            right.iter().filter(|&&i| self.heavy[i]).count() + left.iter().filter(|&&i| self.light[i]).count();
        let balance = self.answers().len() - left_down - right_down;
        if balance >= left_down && balance >= right_down {
            Tip::Balance
        } else if left_down >= right_down {
            Tip::LeftDown
        } else {
            Tip::RightDown
        }
    }

    fn say(&mut self, text: String, color: Color) {
        self.toast = Some((text, 0.0, color));
    }

    pub fn update(&mut self, lang: Lang, input: &Input, dt: f32, out: &mut Vec<Event>) {
        self.time += dt;
        self.wobble = (self.wobble - dt).max(0.0);
        if let Some(t) = &mut self.toast {
            t.1 += dt;
            if t.1 > 2.4 {
                self.toast = None;
            }
        }
        let target = match (self.weighing, self.log.last()) {
            (Some(_), Some(w)) => match w.tip {
                Tip::Balance => 0.0,
                Tip::LeftDown => -11.0,
                Tip::RightDown => 11.0,
            },
            _ => 0.0,
        };
        self.tilt = approach(self.tilt, target, 9.0, dt);
        if let Some(t) = &mut self.weighing {
            let before = *t;
            *t += dt;
            if before < 0.45 && *t >= 0.45 {
                out.push(Event::Sfx(Sfx::Pop));
            }
            if *t >= SETTLE {
                self.weighing = None;
                self.settle(lang, out);
            }
            return;
        }
        if let Some((_, _, age)) = &mut self.found {
            *age += dt;
            if *age >= 1.3 && !self.won {
                self.won = true;
                out.push(Event::Won(tr(lang, LEVELS[self.level].win).to_string()));
            }
            return;
        }
        if self.failed.is_some() {
            if input.a {
                *self = Scene::new(self.level);
                out.push(Event::Sfx(Sfx::Pop));
            }
            return;
        }
        self.navigate(input, out);
        match self.cursor {
            Cursor::Coin(i) => {
                let to = if input.l {
                    Some(if self.pan[i] == Pan::Left { Pan::Table } else { Pan::Left })
                } else if input.r {
                    Some(if self.pan[i] == Pan::Right { Pan::Table } else { Pan::Right })
                } else if input.a {
                    Some(match self.pan[i] {
                        Pan::Table => Pan::Left,
                        Pan::Left => Pan::Right,
                        Pan::Right => Pan::Table,
                    })
                } else {
                    None
                };
                if let Some(to) = to {
                    self.pan[i] = to;
                    out.push(Event::Sfx(if to == Pan::Table { Sfx::Boop } else { Sfx::Pop }));
                }
            }
            Cursor::Scale if input.a => self.weigh(lang, out),
            Cursor::Scale => {}
        }
        if input.x {
            self.hint(lang, out);
        }
    }

    fn navigate(&mut self, input: &Input, out: &mut Vec<Event>) {
        let (total, columns) = (self.total(), self.columns());
        let before = self.cursor;
        self.cursor = match self.cursor {
            Cursor::Scale if input.down => Cursor::Coin(0),
            Cursor::Scale => Cursor::Scale,
            Cursor::Coin(i) => {
                let (row, col) = (i / columns, i % columns);
                if input.up && row == 0 {
                    Cursor::Scale
                } else if input.up {
                    Cursor::Coin(i - columns)
                } else if input.down && i + columns < total {
                    Cursor::Coin(i + columns)
                } else if input.down && (row + 1) * columns < total {
                    Cursor::Coin(total - 1)
                } else if input.left && col > 0 {
                    Cursor::Coin(i - 1)
                } else if input.right && col + 1 < columns && i + 1 < total {
                    Cursor::Coin(i + 1)
                } else {
                    Cursor::Coin(i)
                }
            }
        };
        if self.cursor != before {
            out.push(Event::Sfx(Sfx::Tick));
        }
    }

    fn weigh(&mut self, lang: Lang, out: &mut Vec<Event>) {
        let (left, right) = (self.on(Pan::Left), self.on(Pan::Right));
        if left.is_empty() || left.len() != right.len() {
            self.wobble = 0.5;
            out.push(Event::Sfx(Sfx::Oops));
            let text = if left.is_empty() && right.is_empty() { T::CoinsEmpty } else { T::CoinsUneven };
            self.say(tr(lang, text).to_string(), CORAL);
            return;
        }
        let tip = self.tip();
        self.log.push(Weighing { left, right, tip });
        self.weighing = Some(0.0);
        self.hint = None;
        self.hint_ready = false;
        self.toast = None;
        out.push(Event::Sfx(Sfx::Whoosh));
    }

    /// The coins come back with their new labels; the case may be closed.
    fn settle(&mut self, lang: Lang, out: &mut Vec<Event>) {
        let Some(w) = self.log.last() else { return };
        for i in 0..self.total() {
            let (on_left, on_right) = (w.left.contains(&i), w.right.contains(&i));
            let (heavy, light) = match w.tip {
                Tip::Balance => (!on_left && !on_right, !on_left && !on_right),
                Tip::LeftDown => (on_left, on_right),
                Tip::RightDown => (on_right, on_left),
            };
            self.heavy[i] &= heavy;
            self.light[i] &= light;
        }
        self.pan.iter_mut().for_each(|p| *p = Pan::Table);
        let answers = self.answers();
        if let [(coin, heavy)] = answers[..] {
            self.found = Some((coin, heavy, 0.0));
            self.cursor = Cursor::Coin(coin);
            out.push(Event::Sfx(Sfx::Chime(7)));
        } else if self.log.len() >= self.l().weighings {
            let say = |&(coin, heavy): &(usize, bool)| {
                fill(
                    tr(lang, if heavy { T::CoinsMaybeHeavy } else { T::CoinsMaybeLight }),
                    &[("n", (coin + 1).to_string())],
                )
            };
            self.failed = Some(format!("{} {}", say(&answers[0]), say(&answers[1])));
            out.push(Event::Sfx(Sfx::Oops));
        } else {
            out.push(Event::Sfx(Sfx::Chime(self.log.len() + 2)));
        }
    }

    fn hint(&mut self, lang: Lang, out: &mut Vec<Event>) {
        let left = self.l().weighings - self.log.len();
        let Some(plan) = plan(self.counts(), left) else {
            self.say(tr(lang, T::CoinsTooLate).to_string(), CORAL);
            out.push(Event::Sfx(Sfx::Oops));
            return;
        };
        out.push(Event::Sfx(Sfx::Chime(4)));
        if self.hint_ready {
            self.arrange(&plan);
            self.cursor = Cursor::Scale;
            return;
        }
        self.hint = Some(describe_plan(lang, &plan, self.counts()));
        self.hint_ready = true;
    }

    /// Loads the pans by `plan`, taking the lowest-numbered coins of each kind.
    fn arrange(&mut self, plan: &Plan) {
        self.pan.iter_mut().for_each(|p| *p = Pan::Table);
        for (pan, counts) in [(Pan::Left, plan.left), (Pan::Right, plan.right)] {
            for (kind, n) in [
                (Kind::Unknown, counts.unknown),
                (Kind::Light, counts.light),
                (Kind::Heavy, counts.heavy),
                (Kind::Clear, counts.clear),
            ] {
                let free: Vec<usize> =
                    (0..self.total()).filter(|&i| self.pan[i] == Pan::Table && self.kind(i) == kind).take(n).collect();
                for i in free {
                    self.pan[i] = pan;
                }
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
        let note = fill(ctx.t(T::CoinsCount), &[("k", self.log.len().to_string()), ("n", l.weighings.to_string())]);
        ui::header(ctx, ctx.t(l.name), GOLD, Some(&note));
        let text = self.hint.clone().unwrap_or_else(|| ctx.t(l.rules).to_string());
        ui::bubble(ctx, &text, 64.0, GOLD);
        self.draw_log(ctx);
        self.draw_scale(ctx);
        self.draw_table(ctx);
        if let Some((text, age, color)) = &self.toast {
            ui::toast(ctx, text, W / 2.0, 425.0, *age, 2.4, *color);
        }
        if let Some((coin, heavy, age)) = self.found {
            let text = fill(
                ctx.t(if heavy { T::CoinsFoundHeavy } else { T::CoinsFoundLight }),
                &[("n", (coin + 1).to_string())],
            );
            ui::toast(ctx, &text, W / 2.0, 425.0, age, 99.0, MINT);
        }
        if let Some(answers) = &self.failed {
            self.draw_failed(ctx, answers);
            return;
        }
        let items: Vec<(Btn, &str)> = match self.cursor {
            Cursor::Scale => vec![
                (Btn::A, ctx.t(T::CoinsWeigh)),
                (Btn::X, ctx.t(T::HintHint)),
                (Btn::Y, ctx.t(T::HintSource)),
                (Btn::B, ctx.t(T::HintMenu)),
            ],
            Cursor::Coin(_) => vec![
                (Btn::A, ctx.t(T::CoinsMove)),
                (Btn::L, ctx.t(T::CoinsLeftPan)),
                (Btn::R, ctx.t(T::CoinsRightPan)),
                (Btn::X, ctx.t(T::HintHint)),
                (Btn::B, ctx.t(T::HintMenu)),
            ],
        };
        ui::hints(ctx, &items);
    }

    fn coin_label(&self, ctx: &Ctx, i: usize) -> String {
        if i >= self.l().coins {
            ctx.t(T::CoinsGenuineShort).to_string()
        } else {
            (i + 1).to_string()
        }
    }

    fn slot(&self, i: usize) -> (f32, f32) {
        let (total, columns) = (self.total(), self.columns());
        let rows = total.div_ceil(columns);
        let (row, col) = (i / columns, i % columns);
        let in_row = (total - row * columns).min(columns);
        let x = W / 2.0 + (col as f32 - (in_row as f32 - 1.0) / 2.0) * 76.0;
        let y = if rows == 1 { 352.0 } else { 326.0 + row as f32 * 52.0 };
        (x, y)
    }

    /// Where the beam's ends are, for the current tilt.
    fn ends(&self) -> [(f32, f32); 2] {
        let shake = if self.wobble > 0.0 { (self.time * 40.0).sin() * 4.0 * self.wobble } else { 0.0 };
        let (sin, cos) = (self.tilt + shake).to_radians().sin_cos();
        let (px, py) = PIVOT;
        [(px - BEAM * cos, py - BEAM * sin), (px + BEAM * cos, py + BEAM * sin)]
    }

    fn draw_scale(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let (px, py) = PIVOT;
        let metal = if theme == Theme::Expert { rgb(0xC9A35A) } else { mix(GOLD, INK, 0.3) };
        let selected = self.cursor == Cursor::Scale && self.failed.is_none() && self.found.is_none();
        if selected {
            let pulse = (ctx.time * 6.0).sin() * 2.0;
            let frame = rect(px - 62.0 - pulse, py - 26.0 - pulse, 124.0 + pulse * 2.0, 172.0 + pulse * 2.0);
            rounded_outline(frame, 18.0, 3.0, GOLD);
        }
        rounded(rect(px - 5.0, py, 10.0, 100.0), 3.0, metal);
        rounded(rect(px - 48.0, py + 98.0, 96.0, 14.0), 7.0, metal);
        let ends = self.ends();
        let angle = (ends[1].1 - ends[0].1).atan2(ends[1].0 - ends[0].0).to_degrees();
        rect_rot(px, py, BEAM * 2.0 + 14.0, 8.0, angle, metal);
        circle(px, py, 10.0, metal);
        circle(px, py, 4.0, fade(PAPER, 0.7));
        for (side, &(ex, ey)) in ends.iter().enumerate() {
            let dish_y = ey + DISH;
            stroke(ex, ey, ex - 48.0, dish_y, 2.0, fade(metal, 0.8));
            stroke(ex, ey, ex + 48.0, dish_y, 2.0, fade(metal, 0.8));
            circle(ex, ey, 4.0, metal);
            let pan = if side == 0 { Pan::Left } else { Pan::Right };
            let coins = self.on(pan);
            for (k, &i) in coins.iter().enumerate() {
                let (row, col) = (k / 4, k % 4);
                let in_row = (coins.len() - row * 4).min(4);
                let cx = ex + (col as f32 - (in_row as f32 - 1.0) / 2.0) * 24.0;
                let cy = dish_y - 12.0 - row as f32 * 21.0;
                coin(cx, cy, 11.0, i >= self.l().coins);
            }
            rounded(rect(ex - 58.0, dish_y - 2.0, 116.0, 14.0), 7.0, metal);
            rounded(rect(ex - 52.0, dish_y, 104.0, 4.0), 2.0, fade(PAPER, 0.35));
        }
        let pill = rect(px - 52.0, py + 120.0, 104.0, 26.0);
        rounded(pill, 13.0, if selected { GOLD } else { fade(metal, 0.25) });
        // Weighings left, as dots beside the button.
        for k in 0..self.l().weighings {
            let used = k < self.log.len();
            circle(px + 66.0 + k as f32 * 14.0, py + 133.0, 4.5, if used { fade(metal, 0.35) } else { GOLD });
        }
        // Text after the shapes, so the frame batches them together.
        let ink = if selected {
            PAPER
        } else if theme == Theme::Expert {
            theme.ink()
        } else {
            INK
        };
        ctx.fonts.draw(ctx.t(T::CoinsWeigh), px, py + 133.0, 16.0, ink, Align::Center);
        for (side, &(ex, ey)) in ends.iter().enumerate() {
            let pan = if side == 0 { Pan::Left } else { Pan::Right };
            let coins = self.on(pan);
            for (k, &i) in coins.iter().enumerate() {
                let (row, col) = (k / 4, k % 4);
                let in_row = (coins.len() - row * 4).min(4);
                let cx = ex + (col as f32 - (in_row as f32 - 1.0) / 2.0) * 24.0;
                let cy = ey + DISH - 12.0 - row as f32 * 21.0;
                ctx.fonts.draw(&self.coin_label(ctx, i), cx, cy, 12.0, INK, Align::Center);
            }
        }
    }

    fn draw_table(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let total = self.total();
        let rows = total.div_ceil(self.columns());
        let top = if rows == 1 { 322.0 } else { 298.0 };
        let shelf = rect(24.0, top, W - 48.0, rows as f32 * 52.0 + 6.0);
        if theme == Theme::Play {
            rounded(shelf, 16.0, fade(WOOD, 0.55));
        } else {
            ui::work_panel(shelf, theme, false);
        }
        for i in 0..total {
            let (x, y) = self.slot(i);
            let chosen = self.cursor == Cursor::Coin(i) && self.failed.is_none();
            if chosen {
                let pulse = (ctx.time * 6.0).sin() * 1.5;
                ring(x, y, 27.0 + pulse, 3.0, if theme == Theme::Expert { theme.accent() } else { INK });
            }
            if self.pan[i] == Pan::Table {
                coin(x, y, 21.0, i >= self.l().coins);
            } else {
                ring(x, y, 19.0, 2.0, fade(if theme == Theme::Expert { theme.muted() } else { INK_SOFT }, 0.45));
            }
            if let Some((found, _, age)) = self.found {
                if found == i {
                    let k = ease_out_back((age / 0.4).min(1.0));
                    ring(x, y, 24.0 + 10.0 * k, 4.0, fade(MINT, 0.9));
                }
            }
            self.badge(x + 17.0, y - 17.0, i);
        }
        for i in 0..total {
            let (x, y) = self.slot(i);
            if self.pan[i] == Pan::Table {
                ctx.fonts.draw(&self.coin_label(ctx, i), x, y, 18.0, INK, Align::Center);
            } else {
                let muted = if theme == Theme::Expert { theme.muted() } else { INK_SOFT };
                ctx.fonts.draw(&self.coin_label(ctx, i), x, y, 15.0, muted, Align::Center);
            }
            if self.kind(i) == Kind::Unknown {
                ctx.fonts.draw("?", x + 17.0, y - 17.0, 12.0, PAPER, Align::Center);
            }
        }
    }

    /// The label in a coin's corner, drawn as shapes so no font needs arrows:
    /// ? unknown, an up arrow maybe heavy, a down arrow maybe light, a tick cleared.
    fn badge(&self, x: f32, y: f32, i: usize) {
        match self.kind(i) {
            Kind::Unknown => circle(x, y, 8.0, INK_SOFT),
            Kind::Heavy => {
                circle(x, y, 8.0, CORAL);
                arrow(x, y, -1.0);
            }
            Kind::Light => {
                circle(x, y, 8.0, SKY);
                arrow(x, y, 1.0);
            }
            Kind::Clear => {
                circle(x, y, 8.0, MINT);
                check(x, y, 11.0, 2.0, PAPER);
            }
        }
    }

    fn draw_log(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let area = rect(424.0, 124.0, W - 424.0 - 18.0, 168.0);
        if theme == Theme::Play {
            panel(area, 16.0, PAPER);
        } else {
            ui::work_panel(area, theme, false);
        }
        let (ink, muted) = if theme == Theme::Play { (INK, INK_SOFT) } else { (theme.ink(), theme.muted()) };
        let x = area.x + 14.0;
        let row = |k: usize| area.y + 42.0 + k as f32 * 44.0;
        for k in 0..self.l().weighings {
            let y = row(k);
            circle(x + 8.0, y, 9.0, if k < self.log.len() { GOLD } else { fade(muted, 0.25) });
            if let Some(w) = self.log.get(k) {
                tiny_scale(x + 14.0, y + 20.0, muted);
                let color = match w.tip {
                    Tip::Balance => MINT,
                    Tip::LeftDown | Tip::RightDown => CORAL,
                };
                rounded(rect(area.x + area.width - 64.0, y + 11.0, 52.0, 18.0), 9.0, fade(color, 0.25));
            }
        }
        ctx.fonts.draw(ctx.t(T::CoinsLog), x, area.y + 18.0, 16.0, ink, Align::Left);
        for k in 0..self.l().weighings {
            let y = row(k);
            ctx.fonts.draw(&(k + 1).to_string(), x + 8.0, y, 12.0, PAPER, Align::Center);
            let Some(w) = self.log.get(k) else { continue };
            let list = |coins: &[usize]| coins.iter().map(|&i| self.coin_label(ctx, i)).collect::<Vec<_>>().join(" ");
            ctx.fonts.draw(&list(&w.left), x + 24.0, y, 14.0, ink, Align::Left);
            ctx.fonts.draw(&list(&w.right), x + 24.0, y + 20.0, 14.0, ink, Align::Left);
            let word = match w.tip {
                Tip::Balance => T::CoinsBalanced,
                Tip::LeftDown => T::CoinsLeftDown,
                Tip::RightDown => T::CoinsRightDown,
            };
            ctx.fonts.draw(ctx.t(word), area.x + area.width - 38.0, y + 20.0, 12.0, ink, Align::Center);
        }
    }

    fn draw_failed(&self, ctx: &Ctx, answers: &str) {
        fill_rect(rect(0.0, 0.0, W, H), fade(INK, 0.35));
        let card = rect(W / 2.0 - 190.0, 150.0, 380.0, 170.0);
        panel(card, 22.0, PAPER);
        rounded(rect(card.x, card.y, card.width, 10.0), 5.0, CORAL);
        ctx.fonts.draw(ctx.t(T::CoinsUnsolved), W / 2.0, card.y + 44.0, 28.0, CORAL, Align::Center);
        ctx.fonts.draw(answers, W / 2.0, card.y + 88.0, 20.0, INK, Align::Center);
        ctx.fonts.draw(ctx.t(T::CoinsBothFit), W / 2.0, card.y + 120.0, 16.0, INK_SOFT, Align::Center);
        ui::hints(ctx, &[(Btn::A, ctx.t(T::CoinsRetry)), (Btn::B, ctx.t(T::HintMenu))]);
    }
}

const PIVOT: (f32, f32) = (215.0, 150.0);
const BEAM: f32 = 118.0;
/// How far each dish hangs below its end of the beam.
const DISH: f32 = 64.0;

/// A gold coin, or the mint-green one known to be real.
fn coin(x: f32, y: f32, r: f32, real: bool) {
    let (rim, face) = if real { (mix(MINT, INK, 0.25), MINT) } else { (WOOD_DARK, SUN) };
    circle(x, y + r * 0.12, r, fade(INK, 0.15));
    circle(x, y, r, rim);
    circle(x, y, r * 0.82, face);
    circle(x - r * 0.3, y - r * 0.32, r * 0.22, fade(PAPER, 0.45));
}

/// A small arrow through (x, y): `dir` -1 points up, 1 down.
fn arrow(x: f32, y: f32, dir: f32) {
    stroke(x, y - 4.0 * dir, x, y + 3.0 * dir, 2.0, PAPER);
    triangle(v(x - 4.0, y + 1.0 * dir), v(x + 4.0, y + 1.0 * dir), v(x, y + 5.5 * dir), PAPER);
}

/// The little balance between the two pans in the log.
fn tiny_scale(x: f32, y: f32, c: Color) {
    stroke(x - 6.0, y - 6.0, x + 6.0, y - 6.0, 1.5, c);
    stroke(x, y - 6.0, x, y + 3.0, 1.5, c);
    stroke(x - 4.0, y + 3.0, x + 4.0, y + 3.0, 1.5, c);
}

fn describe_plan(lang: Lang, plan: &Plan, all: Counts) -> String {
    let one_kind = [all.unknown, all.light, all.heavy, all.clear].iter().filter(|&&n| n > 0).count() == 1;
    let size = plan.left.total();
    if one_kind && plan.left == plan.right {
        let rest = all.total() - 2 * size;
        return if rest == 0 {
            fill(tr(lang, T::CoinsHintEachAll), &[("k", size.to_string())])
        } else {
            fill(tr(lang, T::CoinsHintEach), &[("k", size.to_string()), ("r", rest.to_string())])
        };
    }
    let pan = |c: Counts| {
        [
            (c.unknown, T::CoinsKindUnknown),
            (c.light, T::CoinsKindLight),
            (c.heavy, T::CoinsKindHeavy),
            (c.clear, T::CoinsKindClear),
        ]
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|&(n, t)| fill(tr(lang, t), &[("k", n.to_string())]))
        .collect::<Vec<_>>()
        .join(tr(lang, T::CoinsAnd))
    };
    fill(tr(lang, T::CoinsHintPans), &[("left", pan(plan.left)), ("right", pan(plan.right))])
}

pub fn describe(ctx: &Ctx, level: usize) -> String {
    ctx.t(LEVELS[level].rules).to_string()
}

/// A balance holding a few coins, for cards and the level path.
pub fn art(r: Rectangle, level: usize) {
    let l = &LEVELS[level.min(LEVELS.len() - 1)];
    let (cx, cy) = (r.x + r.width / 2.0, r.y + r.height * 0.36);
    let s = (r.height / 120.0).min(r.width / 150.0);
    let metal = mix(GOLD, INK, 0.3);
    rounded(rect(cx - 3.0 * s, cy, 6.0 * s, 52.0 * s), 2.0, metal);
    rounded(rect(cx - 26.0 * s, cy + 50.0 * s, 52.0 * s, 8.0 * s), 4.0 * s, metal);
    let tilt: f32 = -8.0;
    rect_rot(cx, cy, 120.0 * s, 5.0 * s, tilt, metal);
    let (sin, cos) = tilt.to_radians().sin_cos();
    for dir in [-1.0f32, 1.0] {
        let (ex, ey) = (cx + dir * 58.0 * s * cos, cy + dir * 58.0 * s * sin);
        stroke(ex, ey, ex - 20.0 * s, ey + 30.0 * s, 1.5, metal);
        stroke(ex, ey, ex + 20.0 * s, ey + 30.0 * s, 1.5, metal);
        for k in 0..2 {
            coin(ex + (k as f32 - 0.5) * 16.0 * s, ey + 24.0 * s, 7.0 * s, false);
        }
        rounded(rect(ex - 25.0 * s, ey + 30.0 * s, 50.0 * s, 6.0 * s), 3.0 * s, metal);
    }
    let shown = l.coins.min(7);
    for k in 0..shown {
        let x = cx + (k as f32 - (shown as f32 - 1.0) / 2.0) * 17.0 * s;
        coin(x, r.y + r.height - 16.0 * s, 7.0 * s, false);
    }
    if l.genuine {
        coin(cx + (shown as f32 / 2.0 + 0.6) * 17.0 * s, r.y + r.height - 16.0 * s, 7.0 * s, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `weighings` more weighings always find the fake from `c`.
    fn solvable(c: Counts, weighings: usize) -> bool {
        plan(c, weighings).is_some() || c.possibilities() <= 1
    }

    fn start(coins: usize, genuine: bool, light: bool) -> Counts {
        if light {
            Counts { light: coins, clear: usize::from(genuine), ..Counts::default() }
        } else {
            Counts { unknown: coins, clear: usize::from(genuine), ..Counts::default() }
        }
    }

    #[test]
    fn every_level_sits_on_the_limit() {
        for l in &LEVELS {
            assert!(solvable(start(l.coins, l.genuine, l.light), l.weighings), "{:?}", l.name);
        }
        // The most coins each kind of level can handle. Eight light coins in
        // two weighings is the one level with a coin to spare.
        assert!(solvable(start(3, false, true), 1) && !solvable(start(4, false, true), 1));
        assert!(solvable(start(9, false, true), 2));
        assert!(!solvable(start(10, false, true), 2));
        assert!(solvable(start(3, false, false), 2) && !solvable(start(4, false, false), 2));
        assert!(solvable(start(4, true, false), 2) && !solvable(start(5, true, false), 2));
        assert!(solvable(start(12, false, false), 3) && !solvable(start(13, false, false), 3));
        assert!(solvable(start(13, true, false), 3) && !solvable(start(14, true, false), 3));
    }

    #[test]
    fn the_classic_twelve_starts_four_against_four() {
        let p = plan(start(12, false, false), 3).unwrap();
        assert_eq!((p.left.total(), p.right.total()), (4, 4));
        let p = plan(start(8, false, true), 2).unwrap();
        assert_eq!((p.left.total(), p.right.total()), (3, 3));
        // With a real coin, every working start weighs unequal numbers of suspects.
        let c = start(4, true, false);
        let works: Vec<Plan> = plans(c)
            .into_iter()
            .filter(|p| {
                TIPS.iter().all(|&tip| plan(after(c, p, tip), 1).is_some() || after(c, p, tip).possibilities() <= 1)
            })
            .collect();
        assert!(!works.is_empty() && works.iter().all(|p| p.left.unknown != p.right.unknown), "{works:?}");
    }

    fn press(scene: &mut Scene, f: impl Fn(&mut Input)) -> Vec<Event> {
        let mut out = Vec::new();
        let mut input = Input::default();
        f(&mut input);
        scene.update(Lang::En, &input, 1.0 / 60.0, &mut out);
        out
    }

    fn idle(scene: &mut Scene, seconds: f32) -> Vec<Event> {
        let mut out = Vec::new();
        for _ in 0..(seconds * 60.0) as usize {
            scene.update(Lang::En, &Input::default(), 1.0 / 60.0, &mut out);
        }
        out
    }

    /// Puts coins (numbered from 1) on the pans and weighs.
    fn weigh(scene: &mut Scene, left: &[usize], right: &[usize]) {
        for (coins, side) in [(left, true), (right, false)] {
            for &n in coins {
                scene.cursor = Cursor::Coin(n - 1);
                press(scene, |i| if side { i.l = true } else { i.r = true });
            }
        }
        scene.cursor = Cursor::Scale;
        press(scene, |i| i.a = true);
        idle(scene, SETTLE + 0.1);
    }

    #[test]
    fn the_same_weighing_comes_out_the_same_way() {
        let tips: Vec<Tip> = (0..2)
            .map(|_| {
                let mut scene = Scene::new(4);
                weigh(&mut scene, &[1, 2, 3, 4], &[5, 6, 7, 8]);
                scene.log[0].tip
            })
            .collect();
        assert_eq!(tips[0], tips[1]);
        // 8 of the 24 answers each way: the tie goes to balance.
        assert_eq!(tips[0], Tip::Balance);
    }

    #[test]
    fn uneven_pans_do_not_count_as_a_weighing() {
        let mut scene = Scene::new(1);
        weigh(&mut scene, &[1, 2], &[3]);
        assert!(scene.log.is_empty());
        assert!(scene.toast.is_some());
    }

    #[test]
    fn four_against_four_cannot_catch_the_light_coin() {
        let mut scene = Scene::new(1);
        weigh(&mut scene, &[1, 2, 3, 4], &[5, 6, 7, 8]);
        assert_eq!(scene.answers().len(), 4);
        weigh(&mut scene, &[1], &[2]);
        assert!(scene.failed.is_some(), "two weighings used, two answers left");
        press(&mut scene, |i| i.a = true);
        assert!(scene.failed.is_none() && scene.log.is_empty(), "A starts over");
    }

    /// Plays a level with the hint alone: X twice, then weigh.
    fn play_with_hints(level: usize) {
        let mut scene = Scene::new(level);
        let mut won = false;
        for _ in 0..LEVELS[level].weighings {
            if scene.found.is_some() {
                break;
            }
            press(&mut scene, |i| i.x = true);
            press(&mut scene, |i| i.x = true);
            assert_eq!(scene.cursor, Cursor::Scale);
            press(&mut scene, |i| i.a = true);
            let events = idle(&mut scene, SETTLE + 1.6);
            won |= events.iter().any(|e| matches!(e, Event::Won(_)));
            assert!(scene.failed.is_none());
        }
        assert!(won && scene.found.is_some(), "level {level}");
    }

    #[test]
    fn hints_solve_eight_and_twelve_coins() {
        play_with_hints(1);
        play_with_hints(4);
        for level in 0..LEVELS.len() {
            play_with_hints(level);
        }
    }

    #[test]
    fn the_first_hint_names_the_pans() {
        let c = start(12, false, false);
        let text = describe_plan(Lang::En, &plan(c, 3).unwrap(), c);
        assert_eq!(text, "Put 4 on each pan and keep 4 off the scale. Press X again to set them out.");
    }
}
