//! The game's screens and how they connect: the title with one card per
//! puzzle, each puzzle's level path, the levels themselves, and the cards
//! that float over them (pause, a win, where a puzzle comes from).

use crate::fx::Fx;
use crate::gfx::*;
use crate::i18n::{Lang, T};
use crate::input::Input;
use crate::music::{Music, Track};
use crate::save::Progress;
use crate::sound::{Sfx, Sounds};
use crate::text::{Align, Fonts};
use crate::ui::{self, Btn, Ctx, Theme};
use crate::voice::{Guide, Voice};
use crate::{coins, dice, graceful, kobon, magic, packing, poly, queens, rolling, ruler, sliding, source, tiling};
use raylib_sys::Color;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Puzzle {
    Ruler,
    Poly,
    Magic,
    Queens,
    Tiling,
    Graceful,
    Coins,
    Dice,
    Packing,
    Rolling,
    Sliding,
    Kobon,
}

impl Puzzle {
    fn guide(self, level: usize) -> Guide {
        match self {
            Self::Ruler if level < 2 => Guide::Measure,
            Self::Ruler => Guide::Ruler,
            Self::Poly => Guide::Squares,
            Self::Tiling if tiling::three_color(level) => Guide::Colors,
            Self::Tiling => Guide::Tiling,
            Self::Magic => Guide::Magic,
            Self::Queens => Guide::Queens,
            Self::Graceful => Guide::Graceful,
            Self::Rolling => Guide::Rolling,
            Self::Packing => Guide::Packing,
            Self::Dice => Guide::Dice,
            Self::Coins => Guide::Coins,
            Self::Sliding => Guide::Sliding,
            Self::Kobon => Guide::Kobon,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Puzzle::Ruler => ruler::ID,
            Puzzle::Poly => poly::ID,
            Puzzle::Tiling => tiling::ID,
            Puzzle::Magic => magic::ID,
            Puzzle::Queens => queens::ID,
            Puzzle::Graceful => graceful::ID,
            Puzzle::Rolling => rolling::ID,
            Puzzle::Packing => packing::ID,
            Puzzle::Dice => dice::ID,
            Puzzle::Coins => coins::ID,
            Puzzle::Sliding => sliding::ID,
            Puzzle::Kobon => kobon::ID,
        }
    }

    /// The number a level's progress is saved under: its place in the list,
    /// except in Tiling Lab, whose first three boards kept their numbers
    /// when easier boards were added in front of them.
    pub fn slot(self, level: usize) -> usize {
        match self {
            Puzzle::Tiling => tiling::LEVELS[level].save,
            _ => level,
        }
    }

    pub fn levels(self) -> usize {
        match self {
            Puzzle::Ruler => ruler::LEVELS.len(),
            Puzzle::Poly => poly::LEVELS.len(),
            Puzzle::Tiling => tiling::LEVELS.len(),
            Puzzle::Magic => magic::LEVELS.len(),
            Puzzle::Queens => queens::LEVELS.len(),
            Puzzle::Graceful => graceful::LEVELS.len(),
            Puzzle::Rolling => rolling::LEVELS.len(),
            Puzzle::Packing => packing::LEVELS.len(),
            Puzzle::Dice => dice::LEVELS.len(),
            Puzzle::Coins => coins::LEVELS.len(),
            Puzzle::Sliding => sliding::LEVELS.len(),
            Puzzle::Kobon => kobon::LEVELS.len(),
        }
    }

    fn name(self) -> T {
        match self {
            Puzzle::Ruler => T::RulerName,
            Puzzle::Poly => T::PolyName,
            Puzzle::Tiling => T::TileName,
            Puzzle::Magic => T::MagicName,
            Puzzle::Queens => T::QueensName,
            Puzzle::Graceful => T::GracefulName,
            Puzzle::Rolling => T::RollingName,
            Puzzle::Packing => T::PackingName,
            Puzzle::Dice => T::DiceName,
            Puzzle::Coins => T::CoinsName,
            Puzzle::Sliding => T::SlidingName,
            Puzzle::Kobon => T::KobonName,
        }
    }

    fn blurb(self) -> T {
        match self {
            Puzzle::Ruler => T::RulerBlurb,
            Puzzle::Poly => T::PolyBlurb,
            Puzzle::Tiling => T::TileBlurb,
            Puzzle::Magic => T::MagicBlurb,
            Puzzle::Queens => T::QueensBlurb,
            Puzzle::Graceful => T::GracefulBlurb,
            Puzzle::Rolling => T::RollingBlurb,
            Puzzle::Packing => T::PackingBlurb,
            Puzzle::Dice => T::DiceBlurb,
            Puzzle::Coins => T::CoinsBlurb,
            Puzzle::Sliding => T::SlidingBlurb,
            Puzzle::Kobon => T::KobonBlurb,
        }
    }

    /// The look of the puzzle's card on the title: playful for the gentle
    /// starts, darker for the ones that open on hard problems.
    fn card_theme(self) -> Theme {
        match self {
            Puzzle::Ruler
            | Puzzle::Poly
            | Puzzle::Magic
            | Puzzle::Coins
            | Puzzle::Dice
            | Puzzle::Packing
            | Puzzle::Rolling
            | Puzzle::Sliding
            | Puzzle::Kobon => Theme::Play,
            Puzzle::Queens => Theme::Studio,
            Puzzle::Tiling | Puzzle::Graceful => Theme::Expert,
        }
    }

    fn level_name(self, i: usize) -> T {
        match self {
            Puzzle::Ruler => ruler::LEVELS[i].name,
            Puzzle::Poly => poly::LEVELS[i].name,
            Puzzle::Tiling => tiling::LEVELS[i].name,
            Puzzle::Magic => magic::LEVELS[i].name,
            Puzzle::Queens => queens::LEVELS[i].name,
            Puzzle::Graceful => graceful::LEVELS[i].name,
            Puzzle::Rolling => rolling::LEVELS[i].name,
            Puzzle::Packing => packing::LEVELS[i].name,
            Puzzle::Dice => dice::LEVELS[i].name,
            Puzzle::Coins => coins::LEVELS[i].name,
            Puzzle::Sliding => sliding::LEVELS[i].name,
            Puzzle::Kobon => kobon::LEVELS[i].name,
        }
    }

    fn color(self) -> Color {
        match self {
            Puzzle::Ruler => CORAL,
            Puzzle::Poly => SKY,
            Puzzle::Tiling => PINK,
            Puzzle::Magic => GRAPE,
            Puzzle::Queens => CORAL,
            Puzzle::Graceful => MINT,
            Puzzle::Rolling => MINT,
            Puzzle::Packing => SKY,
            Puzzle::Dice => GRAPE,
            Puzzle::Coins => GOLD,
            Puzzle::Sliding => CORAL,
            Puzzle::Kobon => PINK,
        }
    }

    fn theme(self, level: usize) -> Theme {
        match self {
            Puzzle::Ruler if level >= 5 => Theme::Expert,
            Puzzle::Ruler if level >= 2 => Theme::Studio,
            Puzzle::Poly if level >= 2 => Theme::Studio,
            Puzzle::Tiling => tiling::LEVELS[level].theme,
            Puzzle::Magic => magic::LEVELS[level].theme,
            Puzzle::Queens => queens::LEVELS[level].theme,
            Puzzle::Graceful => graceful::LEVELS[level].theme,
            Puzzle::Rolling => rolling::LEVELS[level].theme,
            Puzzle::Packing => packing::LEVELS[level].theme,
            Puzzle::Dice => dice::LEVELS[level].theme,
            Puzzle::Coins => coins::LEVELS[level].theme,
            Puzzle::Sliding => sliding::LEVELS[level].theme,
            Puzzle::Kobon => kobon::LEVELS[level].theme,
            _ => Theme::Play,
        }
    }

    fn source(self, level: usize) -> &'static source::Source {
        match self {
            Puzzle::Ruler => &source::RULER,
            Puzzle::Poly => &source::POLY,
            Puzzle::Tiling if tiling::three_color(level) => &source::THREE_COLOR,
            Puzzle::Tiling => &source::TILING,
            Puzzle::Magic => &source::MAGIC,
            Puzzle::Queens => &source::QUEENS,
            Puzzle::Graceful => &source::GRACEFUL,
            Puzzle::Rolling => &source::ROLLING,
            Puzzle::Packing => &source::PACKING,
            Puzzle::Dice => &source::DICE,
            Puzzle::Coins => &source::COINS,
            Puzzle::Sliding => &source::SLIDING,
            Puzzle::Kobon => &source::KOBON,
        }
    }

    fn describe(self, ctx: &Ctx, level: usize) -> String {
        match self {
            Puzzle::Ruler => ruler::describe(ctx, level),
            Puzzle::Poly => poly::describe(ctx, level),
            Puzzle::Tiling => ctx.t(tiling::LEVELS[level].rules).to_string(),
            Puzzle::Magic => ctx.t(magic::LEVELS[level].rules).to_string(),
            Puzzle::Queens => queens::describe(ctx, level),
            Puzzle::Graceful => graceful::describe(ctx, level),
            Puzzle::Rolling => rolling::describe(ctx, level),
            Puzzle::Packing => packing::describe(ctx, level),
            Puzzle::Dice => dice::describe(ctx, level),
            Puzzle::Coins => coins::describe(ctx, level),
            Puzzle::Sliding => sliding::describe(ctx, level),
            Puzzle::Kobon => kobon::describe(ctx, level),
        }
    }

    fn preview(self, ctx: &Ctx, r: raylib_sys::Rectangle, level: usize) {
        match self {
            Puzzle::Ruler => level_preview_ruler(ctx, r, level),
            Puzzle::Poly => level_preview_poly(ctx, r, level),
            Puzzle::Tiling => tiling::level_art(r, level),
            Puzzle::Magic => magic::art(ctx, r, level),
            Puzzle::Queens => queens::art(r, level),
            Puzzle::Graceful => graceful::art(ctx, r, level),
            Puzzle::Rolling => rolling::art(r, level),
            Puzzle::Packing => packing::art(r, level),
            Puzzle::Dice => dice::art(r, level),
            Puzzle::Coins => coins::art(r, level),
            Puzzle::Sliding => sliding::art(r, level),
            Puzzle::Kobon => kobon::art(r, level),
        }
    }
}

pub const PUZZLES: [Puzzle; 12] = [
    Puzzle::Ruler,
    Puzzle::Poly,
    Puzzle::Magic,
    Puzzle::Queens,
    Puzzle::Tiling,
    Puzzle::Graceful,
    Puzzle::Coins,
    Puzzle::Dice,
    Puzzle::Packing,
    Puzzle::Rolling,
    Puzzle::Sliding,
    Puzzle::Kobon,
];

/// Puzzle cards the title shows at once; the rest slide in from the side.
const CARDS_SHOWN: usize = 3;

/// What a level tells the app as it plays.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Sfx(Sfx),
    Burst(f32, f32, Color),
    Won(String),
    Draft(String),
}

pub enum Screen {
    Title,
    Levels(Puzzle),
    Ruler(ruler::Scene),
    Poly(poly::Scene),
    Tiling(tiling::Scene),
    Magic(magic::Scene),
    Queens(queens::Scene),
    Graceful(graceful::Scene),
    Rolling(rolling::Scene),
    Packing(packing::Scene),
    Dice(dice::Scene),
    Coins(coins::Scene),
    Sliding(sliding::Scene),
    Kobon(kobon::Scene),
}

pub enum Overlay {
    Source(Puzzle, f32),
    Pause(usize, f32),
    Win(String, f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PauseItem {
    Keep,
    StartOver,
    Back,
    Voice,
    Music,
}

pub struct App {
    pub lang: Lang,
    pub screen: Screen,
    pub overlay: Option<Overlay>,
    pub progress: Progress,
    pub sounds: Option<Sounds>,
    pub voice: Option<Voice>,
    pub music: Option<Music>,
    pub fx: Fx,
    pub time: f32,
    pub title_sel: usize,
    /// The title carousel's scroll, in cards, eased towards the selection.
    title_scroll: f32,
    pub level_sel: [usize; PUZZLES.len()],
    /// The desktop can quit from the title with B; the handheld uses FN.
    pub desktop: bool,
    pub quit: bool,
    qr: [Vec<Vec<bool>>; PUZZLES.len()],
}

fn puzzle_index(p: Puzzle) -> usize {
    PUZZLES.iter().position(|x| *x == p).unwrap_or(0)
}

impl App {
    pub fn new(lang: Lang, progress: Progress, sounds: Option<Sounds>, desktop: bool) -> App {
        let level_sel = PUZZLES.map(|p| first_unfinished(&progress, p));
        App {
            lang,
            screen: Screen::Title,
            overlay: None,
            progress,
            sounds,
            voice: None,
            music: None,
            fx: Fx::new(),
            time: 0.0,
            title_sel: 0,
            title_scroll: 0.0,
            level_sel,
            desktop,
            quit: false,
            qr: PUZZLES.map(|puzzle| source::qr(puzzle.source(0).url)),
        }
    }

    fn play(&mut self, sfx: Sfx) {
        if let Some(s) = &mut self.sounds {
            s.play(sfx);
        }
    }

    fn stop_voice(&mut self) {
        if let Some(voice) = &mut self.voice {
            voice.stop();
        }
    }

    fn theme(&self) -> Theme {
        match &self.screen {
            Screen::Title => Theme::Play,
            // Every level path is drawn in the playful look; the levels'
            // own looks show as tier tags under their dots.
            Screen::Levels(_) => Theme::Play,
            _ => self.current_puzzle().map_or(Theme::Play, |puzzle| puzzle.theme(self.level_sel[puzzle_index(puzzle)])),
        }
    }

    /// The pause menu's entries, in order.
    fn pause_items(&self) -> Vec<PauseItem> {
        let mut items = vec![PauseItem::Keep, PauseItem::StartOver, PauseItem::Back];
        if self.voice.is_some() {
            items.push(PauseItem::Voice);
        }
        if self.music.is_some() {
            items.push(PauseItem::Music);
        }
        items
    }

    fn is_done(&self, p: Puzzle, level: usize) -> bool {
        self.progress.is_done(p.id(), p.slot(level))
    }

    fn current_puzzle(&self) -> Option<Puzzle> {
        match &self.screen {
            Screen::Title => PUZZLES.get(self.title_sel).copied(),
            Screen::Levels(p) => Some(*p),
            Screen::Ruler(_) => Some(Puzzle::Ruler),
            Screen::Poly(_) => Some(Puzzle::Poly),
            Screen::Tiling(_) => Some(Puzzle::Tiling),
            Screen::Magic(_) => Some(Puzzle::Magic),
            Screen::Queens(_) => Some(Puzzle::Queens),
            Screen::Graceful(_) => Some(Puzzle::Graceful),
            Screen::Rolling(_) => Some(Puzzle::Rolling),
            Screen::Packing(_) => Some(Puzzle::Packing),
            Screen::Dice(_) => Some(Puzzle::Dice),
            Screen::Coins(_) => Some(Puzzle::Coins),
            Screen::Sliding(_) => Some(Puzzle::Sliding),
            Screen::Kobon(_) => Some(Puzzle::Kobon),
        }
    }

    fn current_level(&self) -> Option<(Puzzle, usize)> {
        match &self.screen {
            Screen::Ruler(scene) => Some((Puzzle::Ruler, scene.level)),
            Screen::Poly(scene) => Some((Puzzle::Poly, scene.level)),
            Screen::Tiling(scene) => Some((Puzzle::Tiling, scene.level)),
            Screen::Magic(scene) => Some((Puzzle::Magic, scene.level)),
            Screen::Queens(scene) => Some((Puzzle::Queens, scene.level)),
            Screen::Graceful(scene) => Some((Puzzle::Graceful, scene.level)),
            Screen::Rolling(scene) => Some((Puzzle::Rolling, scene.level)),
            Screen::Packing(scene) => Some((Puzzle::Packing, scene.level)),
            Screen::Dice(scene) => Some((Puzzle::Dice, scene.level)),
            Screen::Coins(scene) => Some((Puzzle::Coins, scene.level)),
            Screen::Sliding(scene) => Some((Puzzle::Sliding, scene.level)),
            Screen::Kobon(scene) => Some((Puzzle::Kobon, scene.level)),
            _ => None,
        }
    }

    pub fn start_level(&mut self, p: Puzzle, level: usize) {
        self.level_sel[puzzle_index(p)] = level;
        self.screen = match p {
            Puzzle::Ruler => Screen::Ruler(ruler::Scene::new(level)),
            Puzzle::Poly => Screen::Poly(poly::Scene::new(level)),
            Puzzle::Tiling => {
                let mut scene = tiling::Scene::new(level);
                if let Some(draft) = self.progress.draft(p.slot(level)) {
                    scene.restore(&draft);
                }
                Screen::Tiling(scene)
            }
            Puzzle::Magic => Screen::Magic(magic::Scene::new(level)),
            Puzzle::Queens => Screen::Queens(queens::Scene::new(level)),
            Puzzle::Graceful => Screen::Graceful(graceful::Scene::new(level)),
            Puzzle::Rolling => Screen::Rolling(rolling::Scene::new(level)),
            Puzzle::Packing => Screen::Packing(packing::Scene::new(level)),
            Puzzle::Dice => Screen::Dice(dice::Scene::new(level)),
            Puzzle::Coins => Screen::Coins(coins::Scene::new(level)),
            Puzzle::Sliding => Screen::Sliding(sliding::Scene::new(level)),
            Puzzle::Kobon => Screen::Kobon(kobon::Scene::new(level)),
        };
        self.overlay = None;
        self.stop_voice();
        if let Some(voice) = &mut self.voice {
            voice.play(p.guide(level), self.lang, false);
        }
    }

    /// Draws what must be drawn offscreen before the frame begins.
    pub fn render_offscreen(&mut self, zoom: f32) {
        if let Screen::Rolling(scene) = &mut self.screen {
            scene.render(zoom, !self.desktop);
        }
    }

    pub fn update(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.fx.update(dt);
        if let Some(voice) = &mut self.voice {
            voice.tick();
        }
        let ducked = self.voice.as_ref().is_some_and(Voice::playing);
        let track = if self.theme() == Theme::Play { Track::Bright } else { Track::Focus };
        if let Some(music) = &mut self.music {
            music.tick(track, ducked, dt);
        }
        self.title_scroll = approach(self.title_scroll, title_first(self.title_sel) as f32, 12.0, dt);
        if let Some(overlay) = &mut self.overlay {
            match overlay {
                Overlay::Source(_, age) | Overlay::Pause(_, age) | Overlay::Win(_, age) => *age += dt,
            }
            self.update_overlay(input);
            return;
        }
        if input.y {
            if let Some(p) = self.current_puzzle() {
                self.stop_voice();
                self.overlay = Some(Overlay::Source(p, 0.0));
                self.play(Sfx::Pop);
                return;
            }
        }
        if input.select {
            if let Some((puzzle, level)) = self.current_level() {
                if let Some(voice) = &mut self.voice {
                    voice.toggle(puzzle.guide(level), self.lang);
                    return;
                }
            }
        }
        match &mut self.screen {
            Screen::Title => self.update_title(input),
            Screen::Levels(p) => {
                let p = *p;
                self.update_levels(p, input);
            }
            _ => {
                if input.b {
                    let cancelled = match &mut self.screen {
                        Screen::Tiling(scene) => scene.cancel_hold(),
                        Screen::Magic(scene) => scene.cancel(),
                        Screen::Graceful(scene) => scene.cancel(),
                        Screen::Packing(scene) => scene.cancel(),
                        Screen::Dice(scene) => scene.cancel(),
                        Screen::Sliding(scene) => scene.cancel(),
                        Screen::Kobon(scene) => scene.cancel(),
                        _ => false,
                    };
                    if cancelled {
                        self.play(Sfx::Boop);
                        return;
                    }
                }
                if input.b || input.start {
                    self.stop_voice();
                    self.overlay = Some(Overlay::Pause(0, 0.0));
                    self.play(Sfx::Pop);
                    return;
                }
                self.update_scene(input, dt);
            }
        }
    }

    fn update_scene(&mut self, input: &Input, dt: f32) {
        let mut events = Vec::new();
        let lang = self.lang;
        let (puzzle, level) = match &mut self.screen {
            Screen::Ruler(s) => {
                s.update(lang, input, dt, &mut events);
                (Puzzle::Ruler, s.level)
            }
            Screen::Poly(s) => {
                s.update(lang, input, dt, &mut events);
                (Puzzle::Poly, s.level)
            }
            Screen::Tiling(scene) => {
                scene.update(lang, input, dt, &mut events);
                (Puzzle::Tiling, scene.level)
            }
            Screen::Magic(scene) => {
                scene.update(lang, input, dt, &mut events);
                (Puzzle::Magic, scene.level)
            }
            Screen::Queens(scene) => {
                scene.update(lang, input, dt, &mut events);
                (Puzzle::Queens, scene.level)
            }
            Screen::Graceful(scene) => {
                scene.update(lang, input, dt, &mut events);
                (Puzzle::Graceful, scene.level)
            }
            Screen::Rolling(scene) => {
                scene.update(lang, input, dt, &mut events);
                (Puzzle::Rolling, scene.level)
            }
            Screen::Packing(scene) => {
                scene.update(lang, input, dt, &mut events);
                (Puzzle::Packing, scene.level)
            }
            Screen::Dice(scene) => {
                scene.update(lang, input, dt, &mut events);
                (Puzzle::Dice, scene.level)
            }
            Screen::Coins(scene) => {
                scene.update(lang, input, dt, &mut events);
                (Puzzle::Coins, scene.level)
            }
            Screen::Sliding(scene) => {
                scene.update(lang, input, dt, &mut events);
                (Puzzle::Sliding, scene.level)
            }
            Screen::Kobon(scene) => {
                scene.update(lang, input, dt, &mut events);
                (Puzzle::Kobon, scene.level)
            }
            _ => return,
        };
        for e in events {
            match e {
                Event::Sfx(s) => self.play(s),
                Event::Burst(x, y, c) => self.fx.burst(x, y, c),
                Event::Draft(draft) => self.progress.save_draft(puzzle.slot(level), &draft),
                Event::Won(text) => {
                    self.stop_voice();
                    self.progress.finish(puzzle.id(), puzzle.slot(level));
                    if puzzle == Puzzle::Tiling {
                        self.progress.save_draft(puzzle.slot(level), "");
                    }
                    self.overlay = Some(Overlay::Win(text, 0.0));
                    if puzzle.theme(level) == Theme::Play {
                        self.fx.confetti();
                    }
                    self.play(Sfx::Tada);
                }
            }
        }
    }

    fn update_overlay(&mut self, input: &Input) {
        let items = self.pause_items();
        let Some(overlay) = &mut self.overlay else { return };
        match overlay {
            Overlay::Source(_, _) => {
                if input.a || input.b || input.y || input.start {
                    self.overlay = None;
                    self.play(Sfx::Boop);
                }
            }
            Overlay::Pause(sel, _) => {
                let count = items.len();
                if input.up && *sel > 0 {
                    *sel -= 1;
                    self.play(Sfx::Tick);
                } else if input.down && *sel + 1 < count {
                    *sel += 1;
                    self.play(Sfx::Tick);
                } else if input.b || input.start {
                    self.overlay = None;
                    self.play(Sfx::Boop);
                } else if input.a {
                    let choice = *sel;
                    let item = items[choice];
                    if item == PauseItem::Music {
                        if let Some(music) = &mut self.music {
                            music.on = !music.on;
                            self.progress.set_music(music.on);
                        }
                        self.play(Sfx::Pop);
                        return;
                    }
                    self.overlay = None;
                    self.play(Sfx::Pop);
                    let current = self.current_level();
                    if let Some((p, level)) = current {
                        match item {
                            PauseItem::StartOver => {
                                if p == Puzzle::Tiling {
                                    self.progress.save_draft(p.slot(level), "");
                                }
                                self.start_level(p, level);
                            }
                            PauseItem::Back => self.screen = Screen::Levels(p),
                            PauseItem::Voice => {
                                if let Some(voice) = &mut self.voice {
                                    voice.play(p.guide(level), self.lang, true);
                                }
                            }
                            PauseItem::Keep | PauseItem::Music => {}
                        }
                    }
                }
            }
            Overlay::Win(_, age) => {
                if *age > 0.9 && (input.a || input.b) {
                    let current = self.current_level();
                    self.overlay = None;
                    self.play(Sfx::Pop);
                    if let Some((p, level)) = current {
                        self.level_sel[puzzle_index(p)] = (level + 1).min(p.levels() - 1);
                        self.screen = Screen::Levels(p);
                    }
                }
            }
        }
    }

    fn update_title(&mut self, input: &Input) {
        let before = self.title_sel;
        if (input.left || input.l) && self.title_sel > 0 {
            self.title_sel -= 1;
        }
        if (input.right || input.r) && self.title_sel + 1 < PUZZLES.len() {
            self.title_sel += 1;
        }
        if self.title_sel != before {
            self.play(Sfx::Tick);
        }
        if input.a {
            self.screen = Screen::Levels(PUZZLES[self.title_sel]);
            self.play(Sfx::Pop);
        }
        if input.b && self.desktop {
            self.quit = true;
        }
    }

    fn update_levels(&mut self, p: Puzzle, input: &Input) {
        let i = puzzle_index(p);
        let before = self.level_sel[i];
        if (input.left || input.up) && self.level_sel[i] > 0 {
            self.level_sel[i] -= 1;
        }
        if (input.right || input.down) && self.level_sel[i] + 1 < p.levels() {
            self.level_sel[i] += 1;
        }
        if self.level_sel[i] != before {
            self.play(Sfx::Tick);
        }
        if input.a {
            self.play(Sfx::Pop);
            self.start_level(p, self.level_sel[i]);
        } else if input.b {
            self.play(Sfx::Boop);
            self.screen = Screen::Title;
        }
    }

    pub fn draw(&self, fonts: &Fonts, swap_ab: bool) {
        let theme = self.theme();
        let occluded = match &self.overlay {
            Some(Overlay::Source(_, age)) => source::cover(theme, *age),
            _ => None,
        };
        let ctx = Ctx {
            fonts,
            lang: self.lang,
            swap_ab,
            time: self.time,
            show_hints: self.overlay.is_none(),
            theme,
            occluded,
        };
        match &self.screen {
            Screen::Title => self.draw_title(&ctx),
            Screen::Levels(p) => self.draw_levels(&ctx, *p),
            Screen::Ruler(s) => s.draw(&ctx),
            Screen::Poly(s) => s.draw(&ctx),
            Screen::Tiling(scene) => scene.draw(&ctx),
            Screen::Magic(scene) => scene.draw(&ctx),
            Screen::Queens(scene) => scene.draw(&ctx),
            Screen::Graceful(scene) => scene.draw(&ctx),
            Screen::Rolling(scene) => scene.draw(&ctx),
            Screen::Packing(scene) => scene.draw(&ctx),
            Screen::Dice(scene) => scene.draw(&ctx),
            Screen::Coins(scene) => scene.draw(&ctx),
            Screen::Sliding(scene) => scene.draw(&ctx),
            Screen::Kobon(scene) => scene.draw(&ctx),
        }
        let ctx = Ctx { show_hints: true, occluded: None, ..ctx };
        match &self.overlay {
            Some(Overlay::Source(p, age)) => {
                let index = puzzle_index(*p);
                source::draw(&ctx, p.source(self.level_sel[index]), &self.qr[index], *age);
            }
            Some(Overlay::Pause(sel, age)) => self.draw_pause(&ctx, *sel, *age),
            Some(Overlay::Win(text, age)) => self.draw_win(&ctx, text, *age),
            None => {}
        }
        self.fx.draw();
    }

    fn draw_title(&self, ctx: &Ctx) {
        backdrop(ctx.time, CREAM, PEACH);
        let bob = (ctx.time * 2.0).sin() * 3.0;
        ctx.fonts.title(ctx.lang, W / 2.0, 58.0 + bob, 54.0, INK, Some(fade(CORAL, 0.35)));
        ctx.fonts.draw(ctx.t(T::Tagline), W / 2.0, 109.0, 17.0, INK_SOFT, Align::Center);
        let (cw, ch, gap) = (184.0, 252.0, 14.0);
        let shown = CARDS_SHOWN as f32;
        let x0 = (W - shown * cw - (shown - 1.0) * gap) / 2.0;
        for (i, &puzzle) in PUZZLES.iter().enumerate() {
            let x = x0 + (i as f32 - self.title_scroll) * (cw + gap);
            if x > W || x + cw < 0.0 {
                continue;
            }
            let selected = i == self.title_sel;
            let lift = if selected { 10.0 + (ctx.time * 4.0).sin() * 2.0 } else { 0.0 };
            let y = 144.0 - lift;
            let card = rect(x, y, cw, ch);
            let theme = puzzle.card_theme();
            // Each part is skipped once the Source card, popping in, hides it:
            // the panel with its shadow, the outline, the art, the text, the
            // stars and the medal swinging over the corner.
            let shows = |r| !ctx.occludes(r);
            if shows(rect(x, y, cw, ch + 5.0)) {
                panel(card, 20.0, theme.surface());
            }
            if selected && shows(rect(x - 8.0, y - 8.0, cw + 16.0, ch + 16.0)) {
                rounded_outline(rect(x - 4.0, y - 4.0, cw + 8.0, ch + 8.0), 24.0, 4.0, puzzle.color());
            }
            let art = rect(x + 10.0, y + 10.0, cw - 20.0, 116.0);
            if shows(rect(art.x - 8.0, art.y - 8.0, art.width + 16.0, art.height + 16.0)) {
                match puzzle {
                    Puzzle::Ruler => card_ruler(ctx, art),
                    Puzzle::Poly => card_poly(ctx, art),
                    // The three-color board, the last level.
                    Puzzle::Tiling => tiling::art(art, tiling::LEVELS.len() - 1),
                    Puzzle::Magic => {
                        rounded(art, 14.0, mix(GRAPE, PAPER, 0.85));
                        magic::art(ctx, art, 0);
                    }
                    Puzzle::Queens => {
                        rounded(art, 14.0, rgb(0xD5E2DA));
                        queens::art(art, 2);
                    }
                    Puzzle::Coins => {
                        rounded(art, 14.0, mix(GOLD, PAPER, 0.82));
                        coins::art(art, 4);
                    }
                    Puzzle::Dice => {
                        rounded(art, 14.0, mix(GRAPE, PAPER, 0.82));
                        dice::art(art, 0);
                    }
                    Puzzle::Packing => {
                        rounded(art, 14.0, mix(SKY, PAPER, 0.82));
                        packing::art(art, 1);
                    }
                    Puzzle::Rolling => {
                        rounded(art, 14.0, mix(MINT, PAPER, 0.82));
                        rolling::art(art, 2);
                    }
                    Puzzle::Graceful => {
                        rounded(art, 14.0, Theme::Expert.bg());
                        graceful::art(ctx, art, 5);
                    }
                    Puzzle::Sliding => {
                        rounded(art, 14.0, mix(CORAL, PAPER, 0.82));
                        sliding::art(art, 4);
                    }
                    Puzzle::Kobon => {
                        rounded(art, 14.0, mix(PINK, PAPER, 0.82));
                        kobon::art(art, 2);
                    }
                }
            }
            if shows(rect(x, y + 130.0, cw, ch - 130.0)) {
                ctx.fonts.draw(ctx.t(puzzle.name()), x + cw / 2.0, y + 148.0, 22.0, theme.ink(), Align::Center);
                ctx.fonts.paragraph(
                    ctx.t(puzzle.blurb()),
                    x + cw / 2.0,
                    y + 166.0,
                    14.0,
                    cw - 28.0,
                    theme.muted(),
                    Align::Center,
                );
            }
            let done: Vec<bool> = (0..puzzle.levels()).map(|k| self.is_done(puzzle, k)).collect();
            if shows(rect(x - 20.0, y + ch - 36.0, cw + 40.0, 34.0)) {
                star_badge(ctx, x + cw / 2.0, y + ch - 20.0, &done, theme);
            }
            if done.iter().all(|d| *d) && shows(rect(x + cw - 38.0, y + 6.0, 48.0, 56.0)) {
                medal(x + cw - 14.0, y + 14.0, ctx.time + i as f32);
            }
        }
        let first = title_first(self.title_sel);
        let chevron = |cx: f32, dir: f32| {
            let bob = (ctx.time * 4.0).sin() * 3.0 * dir;
            let (tip, back) = (cx + bob + dir * 7.0, cx + bob - dir * 7.0);
            stroke(back, 256.0, tip, 270.0, 4.0, INK_SOFT);
            stroke(tip, 270.0, back, 284.0, 4.0, INK_SOFT);
        };
        if first > 0 {
            chevron(10.0, -1.0);
        }
        if first + CARDS_SHOWN < PUZZLES.len() {
            chevron(W - 10.0, 1.0);
        }
        let dots = PUZZLES.len() as f32;
        for (i, puzzle) in PUZZLES.iter().enumerate() {
            let dx = W / 2.0 + (i as f32 - (dots - 1.0) / 2.0) * 18.0;
            if i == self.title_sel {
                rounded(rect(dx - 9.0, 410.0, 18.0, 8.0), 4.0, puzzle.color());
            } else {
                circle(dx, 414.0, 4.0, fade(INK_SOFT, 0.35));
            }
        }
        let mut items = vec![(Btn::A, ctx.t(T::HintOpen))];
        if self.title_sel < PUZZLES.len() {
            items.push((Btn::Y, ctx.t(T::HintSource)));
        }
        if self.desktop {
            items.push((Btn::B, ctx.t(T::HintQuit)));
        }
        ui::hints(ctx, &items);
    }

    fn draw_levels(&self, ctx: &Ctx, p: Puzzle) {
        backdrop(ctx.time, CREAM, PEACH);
        let i = puzzle_index(p);
        let note = format!("{}/{}", self.progress.count(p.id()), p.levels());
        ui::header(ctx, ctx.t(p.name()), p.color(), Some(&note));
        ctx.fonts.draw(ctx.t(T::ChooseLevel), W / 2.0, 86.0, 20.0, INK_SOFT, Align::Center);
        let count = p.levels();
        // Eight dots need a wider, flatter path: the selected ring stays off
        // its neighbours and the lowest tier tag clear of the card below.
        let (span, wave) = if count >= 8 { (560.0, 16.0) } else { (500.0, 22.0) };
        let step = (span / count.max(2) as f32 - 1.0).min(150.0);
        let x0 = W / 2.0 - step * (count as f32 - 1.0) / 2.0;
        let ypos = |k: usize| 160.0 + if count > 3 { (k as f32 * 1.3).sin() * wave } else { 0.0 };
        for k in 0..count.saturating_sub(1) {
            dashed(
                x0 + k as f32 * step,
                ypos(k),
                x0 + (k + 1) as f32 * step,
                ypos(k + 1),
                3.0,
                6.0,
                fade(INK_SOFT, 0.35),
            );
        }
        for k in 0..count {
            let (x, y) = (x0 + k as f32 * step, ypos(k));
            let selected = k == self.level_sel[i];
            let done = self.is_done(p, k);
            let tier = p.theme(k);
            let r = if selected { 30.0 + (ctx.time * 4.0).sin() * 2.0 } else { 25.0 };
            circle(x, y + 4.0, r, fade(INK, 0.15));
            let (fill, ink) = match (done, tier) {
                (true, _) => (p.color(), PAPER),
                (false, Theme::Expert) => (Theme::Expert.surface(), Theme::Expert.ink()),
                (false, _) => (PAPER, INK),
            };
            circle(x, y, r, fill);
            match tier {
                Theme::Expert => ring(x, y, r - 3.0, 2.0, fade(Theme::Expert.accent(), 0.9)),
                Theme::Studio if !done => ring(x, y, r - 3.0, 2.0, fade(Theme::Studio.accent(), 0.6)),
                _ => {}
            }
            if selected {
                ring(x, y, r + 7.0, 4.0, p.color());
            }
            ctx.fonts.draw(&(k + 1).to_string(), x, y, 30.0, ink, Align::Center);
            if done {
                star(x + r * 0.72, y - r * 0.72, 11.0, SUN);
            }
            if tier != Theme::Play && (k == 0 || p.theme(k - 1) != tier) {
                let label = ctx.t(tier.label());
                let w = ctx.fonts.width(label, 13.0) + 14.0;
                let (bg, fg) = if tier == Theme::Expert {
                    (Theme::Expert.bg(), Theme::Expert.accent())
                } else {
                    (Theme::Studio.accent(), PAPER)
                };
                rounded(rect(x - w / 2.0, y + 38.0, w, 20.0), 10.0, bg);
                ctx.fonts.draw(label, x, y + 48.0, 13.0, fg, Align::Center);
            }
        }
        let sel = self.level_sel[i];
        let desc = p.describe(ctx, sel);
        let card = rect(50.0, 236.0, W - 100.0, 176.0);
        panel(card, 20.0, PAPER);
        let preview = rect(card.x + 16.0, card.y + 16.0, 150.0, card.height - 32.0);
        rounded(preview, 14.0, mix(p.color(), PAPER, 0.85));
        p.preview(ctx, preview, sel);
        let tx = preview.x + preview.width + 18.0;
        ctx.fonts.draw(ctx.t(p.level_name(sel)), tx, card.y + 33.0, 24.0, INK, Align::Left);
        let mut bx = tx + ctx.fonts.width(ctx.t(p.level_name(sel)), 24.0) + 10.0;
        let tier = p.theme(sel);
        if tier != Theme::Play {
            let label = ctx.t(tier.label());
            let lw = ctx.fonts.width(label, 14.0) + 16.0;
            let (bg, fg) = if tier == Theme::Expert {
                (Theme::Expert.bg(), Theme::Expert.accent())
            } else {
                (Theme::Studio.accent(), PAPER)
            };
            rounded(rect(bx, card.y + 22.0, lw, 22.0), 11.0, bg);
            ctx.fonts.draw(label, bx + lw / 2.0, card.y + 33.0, 14.0, fg, Align::Center);
            bx += lw + 6.0;
        }
        if self.is_done(p, sel) {
            let done = ctx.t(T::Done);
            let dw = ctx.fonts.width(done, 14.0) + 16.0;
            rounded(rect(bx, card.y + 22.0, dw, 22.0), 11.0, MINT);
            ctx.fonts.draw(done, bx + dw / 2.0, card.y + 33.0, 14.0, PAPER, Align::Center);
        }
        ctx.fonts.paragraph(&desc, tx, card.y + 54.0, 16.0, card.x + card.width - tx - 18.0, INK_SOFT, Align::Left);
        ui::hints(ctx, &[(Btn::A, ctx.t(T::HintPlay)), (Btn::Y, ctx.t(T::HintSource)), (Btn::B, ctx.t(T::HintBack))]);
    }

    fn draw_pause(&self, ctx: &Ctx, sel: usize, age: f32) {
        fill_rect(rect(0.0, 0.0, W, H), fade(INK, 0.4 * (age / 0.2).min(1.0)));
        let k = ease_out_cubic((age / 0.25).min(1.0));
        with_transform(W / 2.0, H / 2.0, 0.0, k, k, || {
            let theme = ctx.theme;
            let items = self.pause_items();
            let extra = (items.len() as f32 - 4.0).max(0.0) * 43.0;
            let top = -130.0 - extra / 2.0;
            panel(
                rect(-150.0, top, 300.0, 250.0 + extra),
                if theme == Theme::Play { 22.0 } else { 8.0 },
                theme.surface(),
            );
            ctx.fonts.draw(ctx.t(T::Paused), 0.0, top + 38.0, 30.0, theme.ink(), Align::Center);
            for (i, item) in items.iter().enumerate() {
                let t = match item {
                    PauseItem::Keep => T::KeepPlaying,
                    PauseItem::StartOver => T::StartOver,
                    PauseItem::Back => T::BackToLevels,
                    PauseItem::Voice => T::VoiceGuide,
                    PauseItem::Music if self.music.as_ref().is_some_and(|music| music.on) => T::MusicOn,
                    PauseItem::Music => T::MusicOff,
                };
                let y = top + 68.0 + i as f32 * 43.0;
                let on = i == sel;
                let area = rect(-120.0, y, 240.0, 38.0);
                if theme == Theme::Play {
                    rounded(area, 22.0, if on { CORAL } else { CREAM });
                } else {
                    ui::work_panel(area, theme, on);
                }
                ctx.fonts.draw(
                    ctx.t(t),
                    0.0,
                    y + 19.0,
                    22.0,
                    if on && theme == Theme::Play { PAPER } else { theme.ink() },
                    Align::Center,
                );
            }
        });
        ui::hints(ctx, &[(Btn::A, ctx.t(T::HintChoose)), (Btn::B, ctx.t(T::HintBack))]);
    }

    fn draw_win(&self, ctx: &Ctx, text: &str, age: f32) {
        if ctx.theme != Theme::Play {
            rounded(rect(0.0, 0.0, W, H), 0.0, fade(INK, 0.55));
            ui::work_panel(rect(91.0, 137.0, 458.0, 195.0), ctx.theme, true);
            for (i, dx) in [-38.0f32, 0.0, 38.0].iter().enumerate() {
                let pop = ease_out_back(((age - 0.2 - i as f32 * 0.12) / 0.3).clamp(0.0, 1.0));
                let r = if i == 1 { 21.0 } else { 15.0 } * pop;
                let y = if i == 1 { 172.0 } else { 179.0 };
                star(W / 2.0 + dx, y, r, SUN);
            }
            ctx.fonts.draw(ctx.t(T::ChallengeComplete), W / 2.0, 219.0, 29.0, ctx.theme.ink(), Align::Center);
            ctx.fonts.paragraph(text, W / 2.0, 251.0, 18.0, 405.0, ctx.theme.muted(), Align::Center);
            if age > 0.9 {
                ui::hints(ctx, &[(Btn::A, ctx.t(T::HintNext))]);
            }
            return;
        }
        fill_rect(rect(0.0, 0.0, W, H), fade(INK, 0.35 * (age / 0.3).min(1.0)));
        let k = ease_out_back(((age - 0.15) / 0.35).clamp(0.0, 1.0));
        with_transform(W / 2.0, H / 2.0 - 10.0, 0.0, k, k, || {
            panel(rect(-230.0, -120.0, 460.0, 250.0), 26.0, CREAM);
            for (i, dx) in [-70.0f32, 0.0, 70.0].iter().enumerate() {
                let pop = ease_out_back(((age - 0.4 - i as f32 * 0.15) / 0.3).clamp(0.0, 1.0));
                let y = if i == 1 { -122.0 } else { -108.0 };
                let r = if i == 1 { 40.0 } else { 30.0 } * pop;
                star(*dx, y + 4.0, r, fade(INK, 0.15));
                star(*dx, y, r, SUN);
            }
            ctx.fonts.draw_shadowed(ctx.t(T::Brilliant), 0.0, -36.0, 40.0, CORAL, fade(INK, 0.15), Align::Center);
            ctx.fonts.paragraph(text, 0.0, 0.0, 18.0, 400.0, INK, Align::Center);
            let hop = (ctx.time * 7.0).sin().abs() * 12.0;
            let sway = (ctx.time * 3.5).sin() * 30.0;
            ruler::caterpillar(sway - 52.0, sway + 52.0, 118.0, ctx.time * 1.6, MINT, 1.0, hop);
        });
        if age > 0.9 {
            ui::hints(ctx, &[(Btn::A, ctx.t(T::HintNext))]);
        }
    }
}

fn first_unfinished(progress: &Progress, p: Puzzle) -> usize {
    (0..p.levels()).find(|&i| !progress.is_done(p.id(), p.slot(i))).unwrap_or(0)
}

/// The first card the title shows with `sel` selected: the selection stays
/// in the middle while there are cards on both sides.
fn title_first(sel: usize) -> usize {
    sel.saturating_sub(1).min(PUZZLES.len() - CARDS_SHOWN)
}

/// One star per level, gold once finished, in a pill centred on (cx, cy).
/// With every level done the pill turns gold and the stars sparkle.
fn star_badge(ctx: &Ctx, cx: f32, cy: f32, done: &[bool], theme: Theme) {
    let all = done.iter().all(|d| *d);
    let (r, step) = (7.5, 19.0);
    let w = step * done.len() as f32 + 12.0;
    let pill = rect(cx - w / 2.0, cy - 12.0, w, 24.0);
    let fill = match (all, theme) {
        (true, _) => SUN,
        (false, Theme::Play) => fade(SUN, 0.22),
        (false, _) => theme.bg(),
    };
    rounded(pill, 12.0, fill);
    if all {
        rounded_outline(pill, 12.0, 2.0, mix(SUN, CORAL, 0.45));
    }
    for (k, &finished) in done.iter().enumerate() {
        let x = pill.x + 6.0 + step * (k as f32 + 0.5);
        if finished {
            let twinkle = if all { 1.0 + (ctx.time * 5.0 + k as f32 * 0.9).sin() * 0.15 } else { 1.0 };
            let color = if all { PAPER } else { SUN };
            star(x, cy + 1.0, r * twinkle, fade(INK, 0.15));
            star(x, cy, r * twinkle, color);
        } else {
            let empty = if theme == Theme::Expert { fade(theme.muted(), 0.35) } else { fade(INK_SOFT, 0.28) };
            star(x, cy, r * 0.8, empty);
        }
    }
}

/// A gold medal on a ribbon, for a puzzle with every level finished.
fn medal(x: f32, y: f32, time: f32) {
    let swing = (time * 2.0).sin() * 6.0;
    with_transform(x, y, swing, 1.0, 1.0, || {
        for (dx, c) in [(-7.0f32, CORAL), (7.0, SKY)] {
            rounded(rect(dx - 5.0, -2.0, 10.0, 26.0), 2.0, c);
        }
        circle(0.0, 22.0, 17.0, fade(INK, 0.18));
        circle(0.0, 20.0, 17.0, mix(SUN, CORAL, 0.25));
        circle(0.0, 20.0, 13.0, SUN);
        star(0.0, 20.0, 9.5, PAPER);
    });
}

fn card_ruler(ctx: &Ctx, r: raylib_sys::Rectangle) {
    rounded(r, 14.0, mix(CORAL, PAPER, 0.85));
    let (x0, x1) = (r.x + 18.0, r.x + r.width - 18.0);
    let y = r.y + 76.0;
    rounded(rect(x0 - 8.0, y, x1 - x0 + 16.0, 28.0), 7.0, WOOD);
    let unit = (x1 - x0) / 6.0;
    for (i, p) in [0, 1, 4, 6].iter().enumerate() {
        let x = x0 + *p as f32 * unit;
        line(x, y, x, y + 12.0, 2.5, INK);
        let _ = i;
        ctx.fonts.draw(&p.to_string(), x, y + 20.0, 13.0, INK, Align::Center);
    }
    for p in [2, 3, 5] {
        let x = x0 + p as f32 * unit;
        dashed(x, y + 1.0, x, y + 10.0, 1.5, 2.0, fade(INK_SOFT, 0.4));
    }
    ruler::caterpillar(x0 + unit, x0 + 4.0 * unit, y - 1.0, ctx.time, MINT, 1.0, 0.0);
}

fn card_poly(ctx: &Ctx, r: raylib_sys::Rectangle) {
    rounded(r, 14.0, mix(SKY, PAPER, 0.85));
    let s = 21.0;
    poly::shape(&[(0, 0), (1, 0), (2, 0), (1, 1)], r.x + 14.0, r.y + 16.0, s, CORAL, ctx.time, true);
    poly::shape(&[(0, 0), (0, 1), (0, 2), (1, 2)], r.x + 96.0, r.y + 14.0, s, MINT, ctx.time + 1.0, true);
    poly::shape(&[(0, 0), (1, 0), (1, 1), (2, 1)], r.x + 30.0, r.y + 66.0, s, GRAPE, ctx.time + 2.0, true);
    poly::shape(&[(0, 0), (1, 0), (0, 1), (1, 1)], r.x + 118.0, r.y + 76.0, s * 0.85, SUN, ctx.time + 3.0, true);
}

fn level_preview_ruler(ctx: &Ctx, r: raylib_sys::Rectangle, level: usize) {
    let l = &ruler::LEVELS[level];
    let (x0, x1) = (r.x + 16.0, r.x + r.width - 16.0);
    let y = r.y + r.height * 0.58;
    rounded(rect(x0 - 8.0, y, x1 - x0 + 16.0, 26.0), 7.0, WOOD);
    let unit = (x1 - x0) / l.len as f32;
    let marks: Vec<u32> = match l.kind {
        ruler::Kind::Measure { marks, .. } => marks.to_vec(),
        ruler::Kind::Design { .. } => vec![0, l.len],
    };
    for p in 0..=l.len {
        let x = x0 + p as f32 * unit;
        if marks.contains(&p) {
            line(x, y, x, y + 12.0, 2.5, INK);
            ctx.fonts.draw(&p.to_string(), x, y + 19.0, 13.0, INK, Align::Center);
        } else {
            circle(x, y + 6.0, 1.5, fade(INK_SOFT, 0.5));
        }
    }
    match l.kind {
        ruler::Kind::Measure { targets, .. } => {
            let n = targets[0];
            ruler::caterpillar(
                x0 + unit,
                x0 + (1 + n) as f32 * unit,
                y - 1.0,
                ctx.time,
                ruler::length_color(n),
                0.6,
                0.0,
            )
        }
        ruler::Kind::Design { marks } => {
            ctx.fonts.draw(&format!("{} cm", l.len), r.x + r.width / 2.0, r.y + 25.0, 20.0, INK, Align::Center);
            for k in 0..marks - 2 {
                let x = r.x + r.width / 2.0 + (k as f32 - (marks - 3) as f32 / 2.0) * 16.0;
                rounded(rect(x - 4.0, r.y + 44.0, 8.0, 22.0), 2.0, SKY);
                rounded(rect(x - 4.0, r.y + 40.0, 8.0, 6.0), 2.0, PINK);
            }
        }
    }
}

fn level_preview_poly(ctx: &Ctx, r: raylib_sys::Rectangle, level: usize) {
    let l = &poly::LEVELS[level];
    let shapes = poly::level_shapes(level);
    let s = match l.n {
        3 => 20.0,
        4 => 15.0,
        _ => 9.5,
    };
    let cols = match l.n {
        3 => 2,
        4 => 3,
        _ => 4,
    };
    let cw = (r.width - 12.0) / cols as f32;
    let rows = shapes.len().div_ceil(cols);
    let rh = (r.height - 12.0) / rows as f32;
    for (i, sh) in shapes.iter().enumerate() {
        let (c, row) = (i % cols, i / cols);
        let cx = r.x + 6.0 + cw * (c as f32 + 0.5);
        let cy = r.y + 6.0 + rh * (row as f32 + 0.5);
        poly::shape_centred(sh, cx, cy, s, fade(FRIENDS[i % FRIENDS.len()], 0.3), ctx.time, false);
    }
    ctx.fonts.draw(&format!("× {}", l.n), r.x + r.width - 10.0, r.y + r.height - 16.0, 17.0, INK_SOFT, Align::Right);
}

/// The Store cover: key art across a 16:9 canvas `vw` wide and 480 tall.
pub fn draw_cover(ctx: &Ctx, vw: f32) {
    gradient(rect(0.0, 0.0, vw, H), rgb(0xFFF1DD), rgb(0xFFD9C2));
    for i in 0..14 {
        let x = (i as f32 * 71.0 + 23.0) % vw;
        let y = (i as f32 * 137.0 + 40.0) % H;
        let c = fade(FRIENDS[i % FRIENDS.len()], 0.18);
        match i % 3 {
            0 => circle(x, y, 10.0 + (i % 4) as f32 * 3.0, c),
            1 => star(x, y, 13.0, c),
            _ => rounded(rect(x - 10.0, y - 10.0, 20.0, 20.0), 5.0, c),
        }
    }
    let cx = vw / 2.0;
    ctx.fonts.title(Lang::Zh, cx, 68.0, 54.0, INK, Some(fade(CORAL, 0.35)));
    ctx.fonts.title(Lang::En, cx, 121.0, 24.0, INK_SOFT, None);
    let (x0, x1, y) = (cx - 300.0, cx + 160.0, 360.0);
    panel(rect(x0 - 22.0, y, x1 - x0 + 44.0, 62.0), 14.0, WOOD);
    rounded(rect(x0 - 22.0, y + 46.0, x1 - x0 + 44.0, 16.0), 8.0, fade(WOOD_DARK, 0.45));
    let unit = (x1 - x0) / 6.0;
    for p in 0..=6u32 {
        let x = x0 + p as f32 * unit;
        if [0, 1, 4, 6].contains(&p) {
            line(x, y, x, y + 26.0, 3.5, INK);
            ctx.fonts.draw(&p.to_string(), x, y + 37.0, 20.0, INK, Align::Center);
        } else {
            dashed(x, y + 2.0, x, y + 20.0, 2.0, 3.0, fade(INK_SOFT, 0.35));
        }
    }
    ruler::caterpillar(x0 + unit, x0 + 4.0 * unit, y - 2.0, 0.35, MINT, 1.0, 0.0);
    let (eq_x, eq_y) = (x0 + 2.5 * unit, y - 110.0);
    panel(rect(eq_x - 70.0, eq_y, 140.0, 40.0), 20.0, MINT);
    ctx.fonts.draw("4 - 1 = 3", eq_x, eq_y + 20.0, 24.0, PAPER, Align::Center);
    let s = 34.0;
    poly::shape(&[(0, 0), (1, 0), (2, 0), (1, 1)], cx + 190.0, 160.0, s, CORAL, 1.3, true);
    poly::shape(&[(0, 0), (0, 1), (0, 2), (1, 2)], cx + 330.0, 200.0, s, SKY, 2.1, true);
    poly::shape(&[(0, 0), (1, 0), (1, 1), (2, 1)], cx + 210.0, 268.0, s, GRAPE, 0.4, true);
    poly::shape(&[(0, 0), (1, 0), (0, 1), (1, 1)], cx - 360.0, 190.0, s, SUN, 3.3, true);
    poly::shape(&[(0, 0), (1, 0), (2, 0), (3, 0)], cx - 390.0, 300.0, s * 0.8, PINK, 0.9, true);
}

/// The Store icon on a 240×240 canvas.
pub fn draw_icon() {
    gradient(rect(0.0, 0.0, 240.0, 240.0), rgb(0xFFD36B), rgb(0xFFA95E));
    circle(196.0, 46.0, 54.0, fade(PAPER, 0.18));
    let (x0, x1, y) = (34.0, 206.0, 150.0);
    rounded(rect(x0 - 16.0, y + 4.0, x1 - x0 + 32.0, 52.0), 12.0, fade(INK, 0.15));
    rounded(rect(x0 - 16.0, y, x1 - x0 + 32.0, 52.0), 12.0, rgb(0xFFF4DD));
    let unit = (x1 - x0) / 6.0;
    for p in [0u32, 1, 4, 6] {
        let x = x0 + p as f32 * unit;
        line(x, y, x, y + 22.0, 5.0, INK);
    }
    ruler::caterpillar(x0 + unit, x0 + 4.0 * unit + 6.0, y - 2.0, 0.35, MINT, 1.0, 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Input;

    fn press(app: &mut App, f: impl Fn(&mut Input)) {
        let mut i = Input::default();
        f(&mut i);
        i.any = true;
        app.update(&i, 1.0 / 60.0);
        app.update(&Input::default(), 1.0 / 60.0);
    }

    fn idle(app: &mut App, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            app.update(&Input::default(), 1.0 / 60.0);
        }
    }

    #[test]
    fn a_full_run_of_the_first_ruler_level_wins_and_saves() {
        let mut app = App::new(Lang::Zh, Progress::memory(), None, true);
        press(&mut app, |i| i.a = true);
        assert!(matches!(app.screen, Screen::Levels(Puzzle::Ruler)));
        press(&mut app, |i| i.a = true);
        assert!(matches!(app.screen, Screen::Ruler(_)));
        let Kind { marks, targets } = level_one();
        for &n in targets {
            idle(&mut app, 0.2);
            // Find a spot that measures n and walk the caterpillar there.
            let goal = (0..=6 - n).find(|p| marks.contains(p) && marks.contains(&(p + n))).unwrap();
            for _ in 0..8 {
                press(&mut app, |i| i.left = true);
            }
            for _ in 0..goal {
                press(&mut app, |i| i.right = true);
            }
            press(&mut app, |i| i.a = true);
            idle(&mut app, 1.5);
        }
        assert!(matches!(app.overlay, Some(Overlay::Win(..))));
        assert!(app.progress.is_done(ruler::ID, 0));
        idle(&mut app, 1.0);
        press(&mut app, |i| i.a = true);
        assert!(matches!(app.screen, Screen::Levels(Puzzle::Ruler)));
        assert_eq!(app.level_sel[0], 1, "the next level is suggested");
    }

    struct Kind {
        marks: &'static [u32],
        targets: &'static [u32],
    }

    fn level_one() -> Kind {
        match ruler::LEVELS[0].kind {
            ruler::Kind::Measure { marks, targets } => Kind { marks, targets },
            _ => unreachable!(),
        }
    }

    #[test]
    fn collecting_every_three_square_shape_wins() {
        let mut app = App::new(Lang::En, Progress::memory(), None, false);
        app.start_level(Puzzle::Poly, 0);
        // Grid 4×4, cursor starts at (2, 2). A line: (2,2) (2,1) (2,0).
        press(&mut app, |i| i.a = true);
        press(&mut app, |i| i.up = true);
        press(&mut app, |i| i.a = true);
        press(&mut app, |i| i.up = true);
        press(&mut app, |i| i.a = true);
        idle(&mut app, 1.5);
        // The same line lying down is a twin, not a new shape.
        press(&mut app, |i| i.a = true);
        press(&mut app, |i| i.right = true);
        press(&mut app, |i| i.a = true);
        press(&mut app, |i| i.left = true);
        press(&mut app, |i| i.left = true);
        press(&mut app, |i| i.a = true);
        idle(&mut app, 3.0);
        assert!(app.overlay.is_none());
        // A corner: (1,0) (1,1) (2,1).
        press(&mut app, |i| i.down = true);
        press(&mut app, |i| i.a = true);
        press(&mut app, |i| i.down = true);
        press(&mut app, |i| i.a = true);
        press(&mut app, |i| i.right = true);
        press(&mut app, |i| i.a = true);
        idle(&mut app, 1.5);
        assert!(matches!(app.overlay, Some(Overlay::Win(..))), "both shapes collected");
        assert!(app.progress.is_done(poly::ID, 0));
    }

    #[test]
    fn pause_menu_restarts_and_leaves_levels() {
        let mut app = App::new(Lang::Zh, Progress::memory(), None, true);
        app.start_level(Puzzle::Ruler, 2);
        press(&mut app, |i| i.b = true);
        assert!(matches!(app.overlay, Some(Overlay::Pause(0, _))));
        press(&mut app, |i| i.down = true);
        press(&mut app, |i| i.down = true);
        press(&mut app, |i| i.a = true);
        assert!(matches!(app.screen, Screen::Levels(Puzzle::Ruler)));
        press(&mut app, |i| i.b = true);
        assert!(matches!(app.screen, Screen::Title));
        press(&mut app, |i| i.b = true);
        assert!(app.quit, "B on the desktop title quits");
    }

    #[test]
    fn every_level_path_uses_the_illustrated_look() {
        let mut app = App::new(Lang::Zh, Progress::memory(), None, false);
        for p in PUZZLES {
            app.screen = Screen::Levels(p);
            assert_eq!(app.theme(), Theme::Play, "{p:?}");
        }
        // The level itself keeps its own look: Tiling Lab's 6×10 board is advanced.
        app.start_level(Puzzle::Tiling, 4);
        assert_eq!(app.theme(), Theme::Studio);
    }

    #[test]
    fn saves_from_0_3_7_land_on_the_same_tiling_boards() {
        let dir = std::env::temp_dir().join(format!("math-puzzle-slots-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // 0.3.7 had the 5×12 relay, the 6×10 board and the three-color board.
        std::fs::write(dir.join("progress.txt"), "tiling 0\ntiling 2\n").unwrap();
        let draft = tiling::reference_draft(4, 3);
        std::fs::write(dir.join("tiling-1.txt"), &draft).unwrap();
        let mut app = App::new(Lang::En, Progress::in_dir(&dir), None, false);
        let done: Vec<usize> = (0..tiling::LEVELS.len()).filter(|&k| app.is_done(Puzzle::Tiling, k)).collect();
        assert_eq!(done, [3, 7]);
        app.start_level(Puzzle::Tiling, 4);
        let Screen::Tiling(scene) = &app.screen else { panic!("the 6×10 board opens") };
        assert_eq!(scene.draft(), draft, "the unfinished 6×10 board comes back");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn handheld_title_ignores_b_and_source_card_opens_and_closes() {
        let mut app = App::new(Lang::Zh, Progress::memory(), None, false);
        press(&mut app, |i| i.b = true);
        assert!(!app.quit);
        press(&mut app, |i| i.right = true);
        press(&mut app, |i| i.y = true);
        assert!(matches!(app.overlay, Some(Overlay::Source(Puzzle::Poly, _))));
        press(&mut app, |i| i.b = true);
        assert!(app.overlay.is_none());
    }
}
