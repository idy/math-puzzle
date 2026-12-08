//! Rock-Paper-Scissors Dice, after Ed Pegg Jr.'s "Math Games: Tournament
//! Dice" on MathPuzzle.com.
//!
//! Three dice with the same average beat each other in a circle, so whoever
//! picks first loses. A battle rolls 100 times for the feel of it, then
//! settles the matter on all 36 face pairs. Rolling two dice of a colour at
//! once turns the circle around, and the last level asks for a circle of
//! your own.

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::text::Align;
use crate::tray::Tray;
use crate::ui::{self, Btn, Ctx, Theme};
use raylib_sys::{Color, Rectangle};

pub const ID: &str = "dice";

pub type Die = [u8; 6];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    /// The rows of the Lo Shu square, each number on two faces: red, blue, green.
    LoShu,
    /// Efron's four dice, A to D.
    Efron,
    /// The column's dice: red, green, blue.
    Column,
}

impl Set {
    pub fn dice(self) -> &'static [Die] {
        match self {
            Set::LoShu => &[[2, 2, 4, 4, 9, 9], [3, 3, 5, 5, 7, 7], [1, 1, 6, 6, 8, 8]],
            Set::Efron => &[[4, 4, 4, 4, 0, 0], [3, 3, 3, 3, 3, 3], [6, 6, 2, 2, 2, 2], [5, 5, 5, 1, 1, 1]],
            Set::Column => &[[1, 4, 4, 4, 4, 4], [2, 2, 2, 5, 5, 5], [3, 3, 3, 3, 3, 6]],
        }
    }

    fn color(self, i: usize) -> Color {
        match (self, i) {
            (Set::Efron, _) => [GRAPE, SUN, PINK, MINT][i],
            (Set::LoShu, 0) | (Set::Column, 0) => CORAL,
            (Set::LoShu, 1) | (Set::Column, 2) => SKY,
            _ => MINT,
        }
    }

    fn name(self, lang: Lang, i: usize) -> String {
        match (self, i) {
            (Set::Efron, _) => ["A", "B", "C", "D"][i].to_string(),
            (Set::LoShu, 0) | (Set::Column, 0) => tr(lang, T::DiceRed).to_string(),
            (Set::LoShu, 1) | (Set::Column, 2) => tr(lang, T::DiceBlue).to_string(),
            _ => tr(lang, T::DiceGreen).to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// You pick first and the fox answers with the die that beats yours;
    /// done once every die has been tried and the circle is drawn.
    YouFirst,
    /// The fox picks first, in `order`; pick the die that beats it.
    FoxFirst,
    /// As `FoxFirst`, but each side rolls two dice of its colour.
    Pairs,
    /// Change the faces until the three dice beat each other in a circle.
    Design,
}

pub struct Level {
    pub name: T,
    pub rules: T,
    pub win: T,
    pub theme: Theme,
    pub set: Set,
    pub mode: Mode,
    /// The fox's picks when it picks first.
    pub order: &'static [usize],
}

pub const LEVELS: [Level; 6] = [
    Level {
        name: T::Dice1,
        rules: T::Dice1Rules,
        win: T::Dice1Win,
        theme: Theme::Play,
        set: Set::LoShu,
        mode: Mode::YouFirst,
        order: &[],
    },
    Level {
        name: T::Dice2,
        rules: T::Dice2Rules,
        win: T::Dice2Win,
        theme: Theme::Play,
        set: Set::LoShu,
        mode: Mode::FoxFirst,
        order: &[0, 2, 1],
    },
    Level {
        name: T::Dice3,
        rules: T::Dice3Rules,
        win: T::Dice3Win,
        theme: Theme::Studio,
        set: Set::Efron,
        mode: Mode::FoxFirst,
        order: &[0, 1, 2, 3],
    },
    Level {
        name: T::Dice4,
        rules: T::Dice4Rules,
        win: T::Dice4Win,
        theme: Theme::Studio,
        set: Set::Column,
        mode: Mode::FoxFirst,
        order: &[0, 1, 2],
    },
    Level {
        name: T::Dice5,
        rules: T::Dice5Rules,
        win: T::Dice5Win,
        theme: Theme::Expert,
        set: Set::Column,
        mode: Mode::Pairs,
        order: &[0, 1, 2],
    },
    Level {
        name: T::Dice6,
        rules: T::Dice6Rules,
        win: T::Dice6Win,
        theme: Theme::Expert,
        set: Set::LoShu,
        mode: Mode::Design,
        order: &[],
    },
];

/// Of the 36 face pairs, how many `a` wins and how many `b` wins.
pub fn duel(a: &Die, b: &Die) -> (usize, usize) {
    let mut wins = (0, 0);
    for &x in a {
        for &y in b {
            if x > y {
                wins.0 += 1;
            } else if y > x {
                wins.1 += 1;
            }
        }
    }
    wins
}

/// The sums of two rolls of `d`, as counts out of 36 for each sum.
fn sums(d: &Die) -> [usize; 19] {
    let mut out = [0; 19];
    for &x in d {
        for &y in d {
            out[(x + y) as usize] += 1;
        }
    }
    out
}

/// Of the 1296 ways two dice of `a` meet two dice of `b`, how many each wins.
pub fn duel_pairs(a: &Die, b: &Die) -> (usize, usize) {
    let (sa, sb) = (sums(a), sums(b));
    let mut wins = (0, 0);
    for (x, &na) in sa.iter().enumerate() {
        for (y, &nb) in sb.iter().enumerate() {
            if x > y {
                wins.0 += na * nb;
            } else if y > x {
                wins.1 += na * nb;
            }
        }
    }
    wins
}

/// Whether three dice beat each other in a circle, each by at least `need` of 36.
pub fn circle_of(dice: &[Die], need: usize) -> bool {
    let beats = |a: usize, b: usize| duel(&dice[a], &dice[b]).0 >= need;
    (beats(0, 1) && beats(1, 2) && beats(2, 0)) || (beats(1, 0) && beats(2, 1) && beats(0, 2))
}

/// A small, repeatable random sequence.
struct Rng(u32);

impl Rng {
    fn face(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 % 6) as usize
    }
}

struct Battle {
    you: usize,
    fox: usize,
    /// The 100 rolls: the faces (or sums) shown each time.
    rolls: Vec<(u8, u8)>,
    /// Who wins the 36 face pairs, or the 1296 pairs of pairs.
    grid: (usize, usize),
}

impl Battle {
    fn rolled(&self, n: usize) -> (usize, usize) {
        let shown = &self.rolls[..n.min(self.rolls.len())];
        (shown.iter().filter(|r| r.0 > r.1).count(), shown.iter().filter(|r| r.1 > r.0).count())
    }

    fn won(&self) -> bool {
        self.grid.0 > self.grid.1
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Pick,
    Roll(f32),
    Verdict(f32),
}

pub struct Scene {
    pub level: usize,
    dice: Vec<Die>,
    phase: Phase,
    cursor: usize,
    /// Fox-first rounds won, or (you first) battles fought.
    round: usize,
    tried: Vec<bool>,
    /// The circle as found so far: winner, loser.
    arrows: Vec<(usize, usize)>,
    battle: Option<Battle>,
    toast: Option<(String, f32, Color)>,
    /// The design level: the face under the cursor and the number tray.
    face: (usize, usize),
    tray: Tray,
    picking: bool,
    won: bool,
    time: f32,
}

const ROLL_TIME: f32 = 4.0;
const CELL_TIME: f32 = 0.045;
const BARS_TIME: f32 = 1.5;
/// Each face of the design level starts here.
const START_FACE: u8 = 5;

impl Scene {
    pub fn new(level: usize) -> Scene {
        let l = &LEVELS[level];
        let dice = if l.mode == Mode::Design { vec![[START_FACE; 6]; 3] } else { l.set.dice().to_vec() };
        let n = dice.len();
        let mut scene = Scene {
            level,
            dice,
            phase: Phase::Pick,
            cursor: 0,
            round: 0,
            tried: vec![false; n],
            arrows: Vec::new(),
            battle: None,
            toast: None,
            face: (0, 0),
            tray: Tray::new((1..=9).collect(), 9),
            picking: false,
            won: false,
            time: 0.0,
        };
        scene.cursor = scene.first_free();
        scene
    }

    fn l(&self) -> &'static Level {
        &LEVELS[self.level]
    }

    /// The die the fox holds before you choose, if it picks first.
    fn fox_pick(&self) -> Option<usize> {
        match self.l().mode {
            Mode::FoxFirst | Mode::Pairs => self.l().order.get(self.round).copied(),
            _ => None,
        }
    }

    fn first_free(&self) -> usize {
        (0..self.dice.len()).find(|&i| Some(i) != self.fox_pick()).unwrap_or(0)
    }

    fn pairs(&self) -> bool {
        self.l().mode == Mode::Pairs
    }

    fn duel(&self, a: usize, b: usize) -> (usize, usize) {
        if self.pairs() {
            duel_pairs(&self.dice[a], &self.dice[b])
        } else {
            duel(&self.dice[a], &self.dice[b])
        }
    }

    /// The fox's answer to `you`: the die that wins the most against it.
    fn answer(&self, you: usize) -> usize {
        (0..self.dice.len()).filter(|&f| f != you).max_by_key(|&f| (self.duel(f, you).0, usize::MAX - f)).unwrap_or(0)
    }

    fn say(&mut self, text: String, color: Color) {
        self.toast = Some((text, 0.0, color));
    }

    fn name(&self, lang: Lang, i: usize) -> String {
        self.l().set.name(lang, i)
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
        if self.l().mode == Mode::Design {
            self.update_design(lang, input, out);
            return;
        }
        if input.x {
            self.hint(lang, out);
        }
        match self.phase {
            Phase::Pick => {
                let n = self.dice.len();
                let fox = self.fox_pick();
                let step = |from: usize, dir: isize| -> usize {
                    let mut i = from as isize;
                    loop {
                        i += dir;
                        if i < 0 || i >= n as isize {
                            return from;
                        }
                        if Some(i as usize) != fox {
                            return i as usize;
                        }
                    }
                };
                let before = self.cursor;
                if input.left {
                    self.cursor = step(self.cursor, -1);
                }
                if input.right {
                    self.cursor = step(self.cursor, 1);
                }
                if self.cursor != before {
                    out.push(Event::Sfx(Sfx::Tick));
                }
                if input.a {
                    let you = self.cursor;
                    let fox = fox.unwrap_or_else(|| self.answer(you));
                    self.start(you, fox);
                    out.push(Event::Sfx(Sfx::Whoosh));
                }
            }
            Phase::Roll(t) => {
                let t = if input.a { ROLL_TIME } else { t + dt };
                if t >= ROLL_TIME + 0.4 {
                    self.phase = Phase::Verdict(0.0);
                    out.push(Event::Sfx(Sfx::Pop));
                } else {
                    let tick = |time: f32| (time / ROLL_TIME * 100.0) as usize / 10;
                    if tick(t) != tick(t - dt) && t < ROLL_TIME {
                        out.push(Event::Sfx(Sfx::Tick));
                    }
                    self.phase = Phase::Roll(t);
                }
            }
            Phase::Verdict(t) => {
                let done = t >= self.verdict_time();
                if input.a && !done {
                    self.phase = Phase::Verdict(self.verdict_time());
                } else if input.a {
                    self.next(lang, out);
                } else {
                    let now = t + dt;
                    if now >= self.verdict_time() && !done {
                        let won = self.battle.as_ref().is_some_and(Battle::won);
                        out.push(Event::Sfx(if won { Sfx::Chime(6) } else { Sfx::Boop }));
                    }
                    self.phase = Phase::Verdict(now);
                }
            }
        }
    }

    fn verdict_time(&self) -> f32 {
        if self.pairs() {
            BARS_TIME
        } else {
            36.0 * CELL_TIME
        }
    }

    fn start(&mut self, you: usize, fox: usize) {
        let mut rng =
            Rng(0x9E37_79B9 ^ ((self.level as u32 + 1) * 7919 + self.round as u32 * 104_729 + you as u32 * 31));
        let (a, b) = (self.dice[you], self.dice[fox]);
        let rolls = (0..100)
            .map(|_| {
                if self.pairs() {
                    (a[rng.face()] + a[rng.face()], b[rng.face()] + b[rng.face()])
                } else {
                    (a[rng.face()], b[rng.face()])
                }
            })
            .collect();
        self.battle = Some(Battle { you, fox, rolls, grid: self.duel(you, fox) });
        self.phase = Phase::Roll(0.0);
    }

    fn next(&mut self, lang: Lang, out: &mut Vec<Event>) {
        let Some(b) = self.battle.take() else { return };
        let (winner, loser) = if b.won() { (b.you, b.fox) } else { (b.fox, b.you) };
        if b.grid.0 != b.grid.1 && !self.arrows.contains(&(winner, loser)) {
            self.arrows.push((winner, loser));
        }
        self.phase = Phase::Pick;
        match self.l().mode {
            Mode::YouFirst => {
                self.tried[b.you] = true;
                self.round += 1;
                if self.tried.iter().all(|&t| t) && self.arrows.len() == self.dice.len() {
                    self.finish(lang, out);
                }
            }
            _ if b.won() => {
                self.round += 1;
                if self.round == self.l().order.len() {
                    self.finish(lang, out);
                } else {
                    self.cursor = self.first_free();
                }
            }
            _ => {
                self.say(tr(lang, T::DiceAgain).to_string(), CORAL);
                out.push(Event::Sfx(Sfx::Oops));
            }
        }
    }

    fn finish(&mut self, lang: Lang, out: &mut Vec<Event>) {
        self.won = true;
        out.push(Event::Won(tr(lang, self.l().win).to_string()));
    }

    fn hint(&mut self, lang: Lang, out: &mut Vec<Event>) {
        let text = match (self.l().mode, self.fox_pick()) {
            (Mode::YouFirst, _) => tr(lang, T::DiceHintFirst).to_string(),
            (Mode::Pairs, _) => tr(lang, T::DiceHintPairs).to_string(),
            (_, Some(fox)) if self.level == 1 => fill(tr(lang, T::DiceHintBeats), &[("d", self.name(lang, fox))]),
            _ => tr(lang, T::DiceHintCount).to_string(),
        };
        self.say(text, SKY);
        out.push(Event::Sfx(Sfx::Chime(4)));
    }

    fn update_design(&mut self, lang: Lang, input: &Input, out: &mut Vec<Event>) {
        if input.x {
            self.say(tr(lang, T::DiceHintLoShu).to_string(), SKY);
            out.push(Event::Sfx(Sfx::Chime(4)));
        }
        if self.picking {
            if self.tray.nav(input) {
                out.push(Event::Sfx(Sfx::Tick));
            }
            if input.a {
                let (d, f) = self.face;
                self.dice[d][f] = self.tray.value() as u8;
                self.picking = false;
                out.push(Event::Sfx(Sfx::Pop));
                if self.designed() {
                    self.finish(lang, out);
                }
            }
            return;
        }
        let before = self.face;
        if input.left && self.face.1 > 0 {
            self.face.1 -= 1;
        }
        if input.right && self.face.1 < 5 {
            self.face.1 += 1;
        }
        if input.up && self.face.0 > 0 {
            self.face.0 -= 1;
        }
        if input.down && self.face.0 < 2 {
            self.face.0 += 1;
        }
        if self.face != before {
            out.push(Event::Sfx(Sfx::Tick));
        }
        if input.a {
            let (d, f) = self.face;
            self.tray.sel = self.dice[d][f].clamp(1, 9) as usize - 1;
            self.picking = true;
            out.push(Event::Sfx(Sfx::Pop));
        }
    }

    /// B closes the number tray before it opens the menu.
    pub fn cancel(&mut self) -> bool {
        std::mem::take(&mut self.picking)
    }

    fn designed(&self) -> bool {
        self.dice.iter().all(|d| d.iter().map(|&f| f as usize).sum::<usize>() == 30) && circle_of(&self.dice, 20)
    }

    /// Sets the dice of the design level, for tests.
    #[cfg(test)]
    fn set_faces(&mut self, dice: &[Die]) {
        self.dice = dice.to_vec();
    }

    pub fn draw(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let l = self.l();
        if theme == Theme::Play {
            gradient(rect(0.0, 0.0, W, H), CREAM, PEACH);
        } else {
            ui::workbench(theme);
        }
        let note = match l.mode {
            Mode::YouFirst => format!("{}/{}", self.tried.iter().filter(|&&t| t).count(), self.dice.len()),
            Mode::Design => format!("{}/3", self.arrows_live().iter().filter(|a| a.2).count()),
            _ => format!("{}/{}", self.round, l.order.len()),
        };
        ui::header(ctx, ctx.t(l.name), GRAPE, Some(&note));
        let prompt = self.prompt(ctx);
        ui::bubble(ctx, &prompt, 64.0, GRAPE);
        if l.mode == Mode::Design {
            self.draw_design(ctx);
        } else {
            match self.phase {
                Phase::Pick => self.draw_pick(ctx),
                Phase::Roll(t) => self.draw_roll(ctx, t),
                Phase::Verdict(t) if self.pairs() => self.draw_bars(ctx, t),
                Phase::Verdict(t) => self.draw_grid(ctx, t),
            }
            self.draw_graph(ctx, &self.arrows.iter().map(|&(a, b)| (a, b, true)).collect::<Vec<_>>());
        }
        if let Some((text, age, color)) = &self.toast {
            ui::toast(ctx, text, W / 2.0, 418.0, *age, 2.6, *color);
        }
        let first = match (l.mode, self.phase) {
            (Mode::Design, _) if self.picking => (Btn::A, ctx.t(T::DiceSet)),
            (Mode::Design, _) => (Btn::A, ctx.t(T::DiceEdit)),
            (_, Phase::Pick) => (Btn::A, ctx.t(T::DiceChoose)),
            (_, Phase::Roll(_)) => (Btn::A, ctx.t(T::DiceSkip)),
            (_, Phase::Verdict(t)) if t < self.verdict_time() => (Btn::A, ctx.t(T::DiceSkip)),
            (_, Phase::Verdict(_)) => (Btn::A, ctx.t(T::DiceNext)),
        };
        let back = if self.picking { T::TileCancel } else { T::HintMenu };
        ui::hints(ctx, &[first, (Btn::X, ctx.t(T::HintHint)), (Btn::Y, ctx.t(T::HintSource)), (Btn::B, ctx.t(back))]);
    }

    fn prompt(&self, ctx: &Ctx) -> String {
        let lang = ctx.lang;
        match (self.l().mode, self.phase) {
            (Mode::Design, _) => ctx.t(T::DiceDesignPrompt).to_string(),
            (Mode::YouFirst, Phase::Pick) => ctx.t(T::DicePromptFirst).to_string(),
            (Mode::Pairs, Phase::Pick) => {
                fill(ctx.t(T::DiceFoxPickedPairs), &[("d", self.name(lang, self.fox_pick().unwrap_or(0)))])
            }
            (_, Phase::Pick) => fill(ctx.t(T::DiceFoxPicked), &[("d", self.name(lang, self.fox_pick().unwrap_or(0)))]),
            (_, Phase::Roll(_)) => ctx.t(T::DiceRolling).to_string(),
            (Mode::Pairs, Phase::Verdict(_)) => ctx.t(T::DicePairsPrompt).to_string(),
            (_, Phase::Verdict(_)) => ctx.t(T::DiceGridPrompt).to_string(),
        }
    }

    fn ink(&self, ctx: &Ctx) -> (Color, Color) {
        if ctx.theme == Theme::Play {
            (INK, INK_SOFT)
        } else {
            (ctx.theme.ink(), ctx.theme.muted())
        }
    }

    fn draw_pick(&self, ctx: &Ctx) {
        let set = self.l().set;
        let n = self.dice.len();
        let (w, gap) = (118.0, 18.0);
        let x0 = W / 2.0 - (n as f32 * w + (n as f32 - 1.0) * gap) / 2.0;
        let fox = self.fox_pick();
        let (ink, muted) = self.ink(ctx);
        let card = |i: usize| rect(x0 + i as f32 * (w + gap), 134.0, w, 150.0);
        for i in 0..n {
            let r = card(i);
            let chosen = i == self.cursor && fox != Some(i);
            let lift = if chosen { 6.0 + (ctx.time * 4.0).sin() * 2.0 } else { 0.0 };
            let r = rect(r.x, r.y - lift, r.width, r.height);
            if ctx.theme == Theme::Play {
                panel(r, 18.0, if fox == Some(i) { fade(PAPER, 0.6) } else { PAPER });
            } else {
                ui::work_panel(r, ctx.theme, chosen);
            }
            if chosen {
                rounded_outline(rect(r.x - 4.0, r.y - 4.0, r.width + 8.0, r.height + 8.0), 20.0, 3.5, GRAPE);
            }
            die_shape(r.x + w / 2.0, r.y + 46.0, 62.0, set.color(i), 0.0);
            if fox == Some(i) {
                fox_face(r.x + w - 14.0, r.y + 10.0, 30.0);
            }
        }
        for i in 0..n {
            let r = card(i);
            let lift = if i == self.cursor && fox != Some(i) { 6.0 + (ctx.time * 4.0).sin() * 2.0 } else { 0.0 };
            let y = r.y - lift;
            ctx.fonts.draw(&set.name(ctx.lang, i), r.x + w / 2.0, y + 46.0, 26.0, PAPER, Align::Center);
            let faces = self.dice[i].iter().map(u8::to_string).collect::<Vec<_>>().join(" ");
            ctx.fonts.draw(&faces, r.x + w / 2.0, y + 102.0, 17.0, ink, Align::Center);
            let avg = self.dice[i].iter().map(|&f| f as f32).sum::<f32>() / 6.0;
            let mean = fill(ctx.t(T::DiceMean), &[("m", trim(avg))]);
            ctx.fonts.draw(&mean, r.x + w / 2.0, y + 128.0, 14.0, muted, Align::Center);
        }
    }

    fn draw_roll(&self, ctx: &Ctx, t: f32) {
        let Some(b) = &self.battle else { return };
        let set = self.l().set;
        let (ink, _) = self.ink(ctx);
        let n = ((t / ROLL_TIME).min(1.0) * 100.0) as usize;
        let (you, fox) = b.rolled(n);
        let bar = |y: f32, count: usize, color: Color| {
            let track = rect(150.0, y - 9.0, 300.0, 18.0);
            rounded(track, 9.0, fade(color, 0.18));
            if count > 0 {
                rounded(rect(track.x, track.y, track.width * count as f32 / 100.0, 18.0), 9.0, color);
            }
        };
        bar(138.0, you, set.color(b.you));
        bar(170.0, fox, set.color(b.fox));
        let last = b.rolls.get(n.saturating_sub(1)).copied().unwrap_or((0, 0));
        let spin = if t < ROLL_TIME { (ctx.time * 9.0).sin() * 14.0 } else { 0.0 };
        die_shape(200.0, 262.0, 84.0, set.color(b.you), spin);
        die_shape(400.0, 262.0, 84.0, set.color(b.fox), -spin);
        fox_face(470.0, 300.0, 54.0);
        ctx.fonts.draw(ctx.t(T::DiceYou), 140.0, 138.0, 16.0, ink, Align::Right);
        ctx.fonts.draw(ctx.t(T::DiceFox), 140.0, 170.0, 16.0, ink, Align::Right);
        ctx.fonts.draw(&you.to_string(), 462.0, 138.0, 18.0, ink, Align::Left);
        ctx.fonts.draw(&fox.to_string(), 462.0, 170.0, 18.0, ink, Align::Left);
        ctx.fonts.draw(&last.0.to_string(), 200.0, 262.0, 40.0, PAPER, Align::Center);
        ctx.fonts.draw(&last.1.to_string(), 400.0, 262.0, 40.0, PAPER, Align::Center);
        ctx.fonts.draw(&fill(ctx.t(T::DiceRolled), &[("n", n.to_string())]), 300.0, 330.0, 16.0, ink, Align::Center);
    }

    /// The verdict's words: who won the pairs, and whether 100 rolls lied.
    fn verdict(&self, ctx: &Ctx, b: &Battle) -> (String, String) {
        let score = fill(ctx.t(T::DiceScore), &[("a", b.grid.0.to_string()), ("b", b.grid.1.to_string())]);
        let pairs = [("a", b.grid.0.to_string()), ("b", b.grid.1.to_string())];
        let (rolled_you, rolled_fox) = b.rolled(100);
        let word = if b.grid.0 == b.grid.1 {
            fill(ctx.t(T::DiceTie), &pairs)
        } else if b.won() {
            fill(ctx.t(if self.pairs() { T::DiceWinPairs } else { T::DiceWinGrid }), &pairs)
        } else if rolled_you > rolled_fox {
            ctx.t(T::DiceLucky).to_string()
        } else {
            fill(ctx.t(if self.pairs() { T::DiceLosePairs } else { T::DiceLoseGrid }), &pairs)
        };
        (score, word)
    }

    fn draw_summary(&self, ctx: &Ctx, b: &Battle, shown: bool) {
        let (ink, muted) = self.ink(ctx);
        if !shown {
            return;
        }
        let (score, word) = self.verdict(ctx, b);
        let set = self.l().set;
        let (you, fox) = b.rolled(100);
        rounded(rect(330.0, 152.0, 12.0, 12.0), 3.0, set.color(b.you));
        rounded(rect(330.0, 178.0, 12.0, 12.0), 3.0, set.color(b.fox));
        let side = |who: T, die: usize| {
            fill(ctx.t(T::DiceSide), &[("who", ctx.t(who).to_string()), ("die", set.name(ctx.lang, die))])
        };
        ctx.fonts.draw(&side(T::DiceYou, b.you), 350.0, 158.0, 15.0, ink, Align::Left);
        ctx.fonts.draw(&side(T::DiceFox, b.fox), 350.0, 184.0, 15.0, ink, Align::Left);
        ctx.fonts.draw(&score, 330.0, 222.0, 26.0, ink, Align::Left);
        ctx.fonts.paragraph(&word, 330.0, 244.0, 16.0, 290.0, ink, Align::Left);
        let rolled = fill(ctx.t(T::DiceRolledScore), &[("a", you.to_string()), ("b", fox.to_string())]);
        ctx.fonts.draw(&rolled, 330.0, 290.0, 14.0, muted, Align::Left);
    }

    fn draw_grid(&self, ctx: &Ctx, t: f32) {
        let Some(b) = &self.battle else { return };
        let set = self.l().set;
        let (a, f) = (self.dice[b.you], self.dice[b.fox]);
        let (ca, cf) = (set.color(b.you), set.color(b.fox));
        let (x0, y0, s) = (92.0, 162.0, 32.0);
        let lit = (t / CELL_TIME) as usize;
        let (_, muted) = self.ink(ctx);
        for k in 0..6 {
            rounded(rect(x0 + k as f32 * s + 3.0, y0 - s + 3.0, s - 6.0, s - 6.0), 5.0, cf);
            rounded(rect(x0 - s + 3.0, y0 + k as f32 * s + 3.0, s - 6.0, s - 6.0), 5.0, ca);
        }
        for (row, &mine) in a.iter().enumerate() {
            for (col, &theirs) in f.iter().enumerate() {
                let cell = rect(x0 + col as f32 * s + 1.0, y0 + row as f32 * s + 1.0, s - 2.0, s - 2.0);
                let color = if row * 6 + col >= lit {
                    fade(muted, 0.12)
                } else if mine > theirs {
                    ca
                } else if theirs > mine {
                    cf
                } else {
                    fade(muted, 0.35)
                };
                fill_rect(cell, color);
            }
        }
        for k in 0..6 {
            ctx.fonts.draw(&f[k].to_string(), x0 + (k as f32 + 0.5) * s, y0 - s / 2.0, 15.0, PAPER, Align::Center);
            ctx.fonts.draw(&a[k].to_string(), x0 - s / 2.0, y0 + (k as f32 + 0.5) * s, 15.0, PAPER, Align::Center);
        }
        self.draw_summary(ctx, b, lit >= 36);
    }

    fn draw_bars(&self, ctx: &Ctx, t: f32) {
        let Some(b) = &self.battle else { return };
        let set = self.l().set;
        let (sa, sf) = (sums(&self.dice[b.you]), sums(&self.dice[b.fox]));
        let grow = ease_out_cubic(t / BARS_TIME);
        let (x0, base, bw) = (64.0, 330.0, 22.0);
        let (ink, muted) = self.ink(ctx);
        line(x0 - 6.0, base, x0 + 11.0 * bw + 6.0, base, 1.5, fade(muted, 0.6));
        for sum in 2..=12usize {
            let x = x0 + (sum - 2) as f32 * bw;
            let h = |n: usize| n as f32 / 36.0 * 300.0 * grow;
            if sa[sum] > 0 {
                fill_rect(rect(x + 2.0, base - h(sa[sum]), bw / 2.0 - 2.0, h(sa[sum])), set.color(b.you));
            }
            if sf[sum] > 0 {
                fill_rect(rect(x + bw / 2.0, base - h(sf[sum]), bw / 2.0 - 2.0, h(sf[sum])), set.color(b.fox));
            }
        }
        for sum in (2..=12usize).step_by(2) {
            let x = x0 + (sum - 2) as f32 * bw + bw / 2.0;
            ctx.fonts.draw(&sum.to_string(), x, base + 12.0, 12.0, ink, Align::Center);
        }
        ctx.fonts.draw(ctx.t(T::DiceSumAxis), x0, 140.0, 14.0, muted, Align::Left);
        self.draw_summary(ctx, b, t >= BARS_TIME);
    }

    /// Who beats whom: an arrow from each winner to its loser.
    fn draw_graph(&self, ctx: &Ctx, arrows: &[(usize, usize, bool)]) {
        let set = self.l().set;
        let area = rect(470.0, 300.0, W - 470.0 - 18.0, 128.0);
        if ctx.theme == Theme::Play {
            panel(area, 16.0, PAPER);
        } else {
            ui::work_panel(area, ctx.theme, false);
        }
        let n = self.dice.len();
        let (cx, cy) = (area.x + area.width / 2.0, area.y + 74.0);
        let node = |i: usize| -> (f32, f32) {
            if n == 4 {
                let (dx, dy) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i];
                (cx + dx * 34.0, cy + dy * 26.0)
            } else {
                let angle = (-90.0 + i as f32 * 120.0f32).to_radians();
                (cx + angle.cos() * 40.0, cy + 6.0 + angle.sin() * 34.0)
            }
        };
        let (ink, muted) = self.ink(ctx);
        for &(a, b, strong) in arrows {
            let ((x1, y1), (x2, y2)) = (node(a), node(b));
            let len = (x2 - x1).hypot(y2 - y1).max(1.0);
            let (ux, uy) = ((x2 - x1) / len, (y2 - y1) / len);
            let (sx, sy, ex, ey) = (x1 + ux * 15.0, y1 + uy * 15.0, x2 - ux * 15.0, y2 - uy * 15.0);
            let color = if strong { ink } else { fade(muted, 0.5) };
            stroke(sx, sy, ex - ux * 6.0, ey - uy * 6.0, 2.5, color);
            triangle(
                v(ex, ey),
                v(ex - ux * 9.0 - uy * 5.0, ey - uy * 9.0 + ux * 5.0),
                v(ex - ux * 9.0 + uy * 5.0, ey - uy * 9.0 - ux * 5.0),
                color,
            );
        }
        for i in 0..n {
            let (x, y) = node(i);
            circle(x, y, 12.0, set.color(i));
        }
        ctx.fonts.draw(ctx.t(T::DiceGraph), area.x + 12.0, area.y + 16.0, 14.0, ink, Align::Left);
        for i in 0..n {
            let (x, y) = node(i);
            let label = set.name(ctx.lang, i);
            let short: String = label.chars().take(1).collect();
            ctx.fonts.draw(&short, x, y, 13.0, PAPER, Align::Center);
        }
    }

    /// For the design level: each pair's arrow, and whether it wins by 20.
    fn arrows_live(&self) -> Vec<(usize, usize, bool)> {
        let mut out = Vec::new();
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (x, y) = duel(&self.dice[a], &self.dice[b]);
            if x > y {
                out.push((a, b, x >= 20));
            } else if y > x {
                out.push((b, a, y >= 20));
            }
        }
        out
    }

    fn draw_design(&self, ctx: &Ctx) {
        let set = self.l().set;
        let (ink, muted) = self.ink(ctx);
        let (x0, y0, step, chip) = (96.0, 136.0, 58.0, 42.0);
        let face_rect = |d: usize, f: usize| rect(x0 + f as f32 * (chip + 6.0), y0 + d as f32 * step, chip, chip);
        for d in 0..3 {
            die_shape(56.0, y0 + d as f32 * step + chip / 2.0, 40.0, set.color(d), 0.0);
            for f in 0..6 {
                let r = face_rect(d, f);
                let on = self.face == (d, f);
                rounded(r, 8.0, fade(set.color(d), if on { 0.95 } else { 0.3 }));
                if on {
                    let o = rect(r.x - 3.0, r.y - 3.0, r.width + 6.0, r.height + 6.0);
                    rounded_outline(o, 10.0, 3.0, if self.picking { GRAPE } else { ink });
                }
            }
            let sum: usize = self.dice[d].iter().map(|&f| f as usize).sum();
            let ok = sum == 30;
            rounded(
                rect(390.0, y0 + d as f32 * step + 6.0, 62.0, 30.0),
                15.0,
                fade(if ok { MINT } else { CORAL }, 0.25),
            );
        }
        // The duels of the three pairs, beside the graph.
        let area = rect(470.0, 120.0, W - 470.0 - 18.0, 170.0);
        if ctx.theme == Theme::Play {
            panel(area, 16.0, PAPER);
        } else {
            ui::work_panel(area, ctx.theme, false);
        }
        let tray_area = rect(40.0, 316.0, 412.0, 44.0);
        if self.picking {
            self.tray.draw(ctx, tray_area, true, |_| false, |_| GRAPE);
        }
        self.draw_graph(ctx, &self.arrows_live());
        for (d, die) in self.dice.iter().enumerate() {
            ctx.fonts.draw(&set.name(ctx.lang, d), 56.0, y0 + d as f32 * step + chip / 2.0, 18.0, PAPER, Align::Center);
            for (f, value) in die.iter().enumerate() {
                let r = face_rect(d, f);
                ctx.fonts.draw(&value.to_string(), r.x + chip / 2.0, r.y + chip / 2.0, 20.0, ink, Align::Center);
            }
            let sum: usize = die.iter().map(|&f| f as usize).sum();
            let text = fill(ctx.t(T::DiceSum), &[("s", sum.to_string())]);
            ctx.fonts.draw(&text, 421.0, y0 + d as f32 * step + 21.0, 15.0, ink, Align::Center);
        }
        ctx.fonts.draw(ctx.t(T::DiceDuels), area.x + 12.0, area.y + 18.0, 14.0, ink, Align::Left);
        for (k, (a, b)) in [(0, 1), (1, 2), (2, 0)].into_iter().enumerate() {
            let (x, y) = duel(&self.dice[a], &self.dice[b]);
            let text = format!("{} : {}  {x} : {y}", set.name(ctx.lang, a), set.name(ctx.lang, b));
            let good = x.max(y) >= 20;
            ctx.fonts.draw(
                &text,
                area.x + 12.0,
                area.y + 52.0 + k as f32 * 34.0,
                16.0,
                if good { ink } else { muted },
                Align::Left,
            );
        }
    }
}

/// A number with at most one decimal, without a trailing ".0".
fn trim(x: f32) -> String {
    let s = format!("{x:.1}");
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}

/// A die seen from the front, `s` wide, centred on (x, y), tilted `deg`.
fn die_shape(x: f32, y: f32, s: f32, color: Color, deg: f32) {
    with_transform(x, y, deg, 1.0, 1.0, || {
        rounded(rect(-s / 2.0, -s / 2.0 + s * 0.08, s, s), s * 0.2, fade(INK, 0.18));
        rounded(rect(-s / 2.0, -s / 2.0, s, s), s * 0.2, mix(color, INK, 0.15));
        rounded(rect(-s / 2.0, -s / 2.0, s, s * 0.9), s * 0.2, color);
        rounded(rect(-s * 0.36, -s * 0.4, s * 0.3, s * 0.12), s * 0.06, fade(PAPER, 0.35));
    });
}

/// The fox who plays against you: a head `s` wide centred on (x, y).
fn fox_face(x: f32, y: f32, s: f32) {
    let fur = rgb(0xF08A3C);
    let p = |dx: f32, dy: f32| v(x + dx * s, y + dy * s);
    triangle(p(-0.46, -0.1), p(-0.3, -0.62), p(-0.1, -0.24), fur);
    triangle(p(0.46, -0.1), p(0.3, -0.62), p(0.1, -0.24), fur);
    triangle(p(-0.36, -0.2), p(-0.3, -0.48), p(-0.18, -0.26), INK);
    triangle(p(0.36, -0.2), p(0.3, -0.48), p(0.18, -0.26), INK);
    circle(x, y, s * 0.42, fur);
    triangle(p(-0.42, 0.02), p(0.42, 0.02), p(0.0, 0.42), PAPER);
    circle(x, y + s * 0.34, s * 0.07, INK);
    circle(x - s * 0.16, y - s * 0.06, s * 0.06, INK);
    circle(x + s * 0.16, y - s * 0.06, s * 0.06, INK);
}

pub fn describe(ctx: &Ctx, level: usize) -> String {
    ctx.t(LEVELS[level].rules).to_string()
}

/// Three dice and the fox, for cards and the level path.
pub fn art(r: Rectangle, level: usize) {
    let l = &LEVELS[level.min(LEVELS.len() - 1)];
    let n = l.set.dice().len();
    let s = (r.height * 0.3).min(r.width / (n as f32 + 1.6));
    for i in 0..n {
        let x = r.x + r.width / 2.0 + (i as f32 - (n as f32 - 1.0) / 2.0) * s * 1.25;
        let tilt = [-8.0, 5.0, -3.0, 7.0][i];
        die_shape(x, r.y + r.height * 0.62, s, l.set.color(i), tilt);
    }
    fox_face(r.x + r.width - s * 0.7, r.y + s * 0.7, s * 0.9);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_circles_have_the_counted_wins() {
        let lo = Set::LoShu.dice();
        // Blue beats red, green beats blue, red beats green.
        assert_eq!(duel(&lo[1], &lo[0]), (20, 16));
        assert_eq!(duel(&lo[2], &lo[1]), (20, 16));
        assert_eq!(duel(&lo[0], &lo[2]), (20, 16));
        let ef = Set::Efron.dice();
        for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            assert_eq!(duel(&ef[a], &ef[b]), (24, 12));
        }
        assert_eq!(duel(&ef[1], &ef[3]), (18, 18), "B against D is a tie");
        let col = Set::Column.dice();
        // Green beats red, blue beats green, red beats blue.
        assert_eq!(duel(&col[1], &col[0]), (21, 15));
        assert_eq!(duel(&col[2], &col[1]), (21, 15));
        assert_eq!(duel(&col[0], &col[2]), (25, 11));
        // Two at a time the circle turns around.
        assert_eq!(duel_pairs(&col[0], &col[1]), (765, 531));
        assert_eq!(duel_pairs(&col[1], &col[2]), (765, 531));
        assert_eq!(duel_pairs(&col[2], &col[0]), (671, 625));
    }

    #[test]
    fn the_lo_shu_dice_finish_the_design_level_and_fives_do_not() {
        assert!(circle_of(Set::LoShu.dice(), 20));
        assert!(!circle_of(&[[5; 6]; 3], 20));
        let mut scene = Scene::new(5);
        assert!(!scene.designed());
        scene.set_faces(Set::LoShu.dice());
        assert!(scene.designed());
    }

    fn press(scene: &mut Scene, f: impl Fn(&mut Input)) -> Vec<Event> {
        let mut out = Vec::new();
        let mut input = Input::default();
        f(&mut input);
        scene.update(Lang::En, &input, 1.0 / 60.0, &mut out);
        out
    }

    /// Picks die `i`, skips the rolls and the verdict, and goes on.
    fn battle(scene: &mut Scene, i: usize) -> Vec<Event> {
        while scene.cursor > i {
            press(scene, |input| input.left = true);
        }
        while scene.cursor < i {
            press(scene, |input| input.right = true);
        }
        assert_eq!(scene.cursor, i);
        press(scene, |input| input.a = true);
        press(scene, |input| input.a = true);
        for _ in 0..30 {
            press(scene, |_| {});
        }
        press(scene, |input| input.a = true);
        press(scene, |input| input.a = true)
    }

    #[test]
    fn picking_the_answer_three_times_wins_level_two() {
        let mut scene = Scene::new(1);
        // The fox takes red, green, blue: blue, red and green beat them.
        battle(&mut scene, 2);
        assert_eq!(scene.round, 0, "green loses to red: the round is played again");
        let mut events = Vec::new();
        for answer in [1, 0, 2] {
            events = battle(&mut scene, answer);
        }
        assert!(scene.won && events.iter().any(|e| matches!(e, Event::Won(_))));
    }

    #[test]
    fn going_first_three_times_draws_the_whole_circle() {
        let mut scene = Scene::new(0);
        battle(&mut scene, 0);
        battle(&mut scene, 1);
        assert!(!scene.won);
        battle(&mut scene, 2);
        assert!(scene.won);
        assert_eq!(scene.arrows.len(), 3);
        assert!(scene.arrows.contains(&(1, 0)) && scene.arrows.contains(&(2, 1)) && scene.arrows.contains(&(0, 2)));
    }

    #[test]
    fn typing_the_lo_shu_rows_with_the_tray_wins_the_design_level() {
        let mut scene = Scene::new(5);
        let mut won = false;
        for (d, die) in Set::LoShu.dice().iter().enumerate() {
            for (f, &value) in die.iter().enumerate() {
                while scene.face.0 < d {
                    press(&mut scene, |i| i.down = true);
                }
                while scene.face.1 > f {
                    press(&mut scene, |i| i.left = true);
                }
                while scene.face.1 < f {
                    press(&mut scene, |i| i.right = true);
                }
                press(&mut scene, |i| i.a = true);
                assert!(scene.picking || scene.won);
                while scene.tray.value() > value as u32 {
                    press(&mut scene, |i| i.left = true);
                }
                while scene.tray.value() < value as u32 {
                    press(&mut scene, |i| i.right = true);
                }
                let events = press(&mut scene, |i| i.a = true);
                won |= events.iter().any(|e| matches!(e, Event::Won(_)));
            }
        }
        assert!(won && scene.won);
    }

    #[test]
    fn rolls_repeat_for_the_same_level_and_round() {
        let roll = || {
            let mut scene = Scene::new(3);
            press(&mut scene, |input| input.a = true);
            scene.battle.as_ref().map(|b| b.rolls.clone()).unwrap()
        };
        assert_eq!(roll(), roll());
    }
}
