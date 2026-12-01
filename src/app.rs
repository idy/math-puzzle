//! The game's screens and how they connect: the title with one card per
//! puzzle, each puzzle's level path, the levels themselves, and the cards
//! that float over them (pause, a win, where a puzzle comes from).

use crate::fx::Fx;
use crate::gfx::*;
use crate::i18n::{tr, Lang, T};
use crate::input::Input;
use crate::save::Progress;
use crate::sound::{Sfx, Sounds};
use crate::text::{Align, Fonts};
use crate::ui::{self, Btn, Ctx, Theme};
use crate::voice::{Guide, Voice};
use crate::{poly, ruler, source, tiling};
use raylib_sys::Color;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Puzzle {
    Ruler,
    Poly,
    Tiling,
}

impl Puzzle {
    fn guide(self, level: usize) -> Guide {
        match self {
            Self::Ruler if level < 2 => Guide::Measure,
            Self::Ruler => Guide::Ruler,
            Self::Poly => Guide::Squares,
            Self::Tiling if level == 2 => Guide::Colors,
            Self::Tiling => Guide::Tiling,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Puzzle::Ruler => ruler::ID,
            Puzzle::Poly => poly::ID,
            Puzzle::Tiling => tiling::ID,
        }
    }

    pub fn levels(self) -> usize {
        match self {
            Puzzle::Ruler => ruler::LEVELS.len(),
            Puzzle::Poly => poly::LEVELS.len(),
            Puzzle::Tiling => tiling::LEVELS.len(),
        }
    }

    fn name(self) -> T {
        match self {
            Puzzle::Ruler => T::RulerName,
            Puzzle::Poly => T::PolyName,
            Puzzle::Tiling => T::TileName,
        }
    }

    fn level_name(self, i: usize) -> T {
        match self {
            Puzzle::Ruler => ruler::LEVELS[i].name,
            Puzzle::Poly => poly::LEVELS[i].name,
            Puzzle::Tiling => tiling::LEVELS[i].name,
        }
    }

    fn color(self) -> Color {
        match self {
            Puzzle::Ruler => CORAL,
            Puzzle::Poly => SKY,
            Puzzle::Tiling => Theme::Studio.accent(),
        }
    }

    fn theme(self, level: usize) -> Theme {
        match self {
            Puzzle::Ruler if level >= 5 => Theme::Expert,
            Puzzle::Ruler if level >= 2 => Theme::Studio,
            Puzzle::Poly if level >= 2 => Theme::Studio,
            Puzzle::Tiling => tiling::LEVELS[level].theme,
            _ => Theme::Play,
        }
    }

    fn source(self, level: usize) -> &'static source::Source {
        match self {
            Puzzle::Ruler => &source::RULER,
            Puzzle::Poly => &source::POLY,
            Puzzle::Tiling if tiling::LEVELS[level].theme == Theme::Expert => &source::THREE_COLOR,
            Puzzle::Tiling => &source::TILING,
        }
    }
}

const PUZZLES: [Puzzle; 3] = [Puzzle::Ruler, Puzzle::Poly, Puzzle::Tiling];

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
}

pub enum Overlay {
    Source(Puzzle, f32),
    Pause(usize, f32),
    Win(String, f32),
}

pub struct App {
    pub lang: Lang,
    pub screen: Screen,
    pub overlay: Option<Overlay>,
    pub progress: Progress,
    pub sounds: Option<Sounds>,
    pub voice: Option<Voice>,
    pub fx: Fx,
    pub time: f32,
    pub title_sel: usize,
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
            fx: Fx::new(),
            time: 0.0,
            title_sel: 0,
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

    fn current_puzzle(&self) -> Option<Puzzle> {
        match &self.screen {
            Screen::Title => PUZZLES.get(self.title_sel).copied(),
            Screen::Levels(p) => Some(*p),
            Screen::Ruler(_) => Some(Puzzle::Ruler),
            Screen::Poly(_) => Some(Puzzle::Poly),
            Screen::Tiling(_) => Some(Puzzle::Tiling),
        }
    }

    fn current_level(&self) -> Option<(Puzzle, usize)> {
        match &self.screen {
            Screen::Ruler(scene) => Some((Puzzle::Ruler, scene.level)),
            Screen::Poly(scene) => Some((Puzzle::Poly, scene.level)),
            Screen::Tiling(scene) => Some((Puzzle::Tiling, scene.level)),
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
                if let Some(draft) = self.progress.draft(level) {
                    scene.restore(&draft);
                }
                Screen::Tiling(scene)
            }
        };
        self.overlay = None;
        self.stop_voice();
        if let Some(voice) = &mut self.voice {
            voice.play(p.guide(level), self.lang, false);
        }
    }

    pub fn update(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.fx.update(dt);
        if let Some(voice) = &mut self.voice {
            voice.tick();
        }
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
            Screen::Ruler(_) | Screen::Poly(_) | Screen::Tiling(_) => {
                if input.b {
                    if let Screen::Tiling(scene) = &mut self.screen {
                        if scene.cancel_hold() {
                            self.play(Sfx::Boop);
                            return;
                        }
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
            _ => return,
        };
        for e in events {
            match e {
                Event::Sfx(s) => self.play(s),
                Event::Burst(x, y, c) => self.fx.burst(x, y, c),
                Event::Draft(draft) => self.progress.save_draft(level, &draft),
                Event::Won(text) => {
                    self.stop_voice();
                    self.progress.finish(puzzle.id(), level);
                    if puzzle == Puzzle::Tiling {
                        self.progress.save_draft(level, "");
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
        let Some(overlay) = &mut self.overlay else { return };
        match overlay {
            Overlay::Source(_, _) => {
                if input.a || input.b || input.y || input.start {
                    self.overlay = None;
                    self.play(Sfx::Boop);
                }
            }
            Overlay::Pause(sel, _) => {
                if input.up && *sel > 0 {
                    *sel -= 1;
                    self.play(Sfx::Tick);
                } else if input.down && *sel < if self.voice.is_some() { 3 } else { 2 } {
                    *sel += 1;
                    self.play(Sfx::Tick);
                } else if input.b || input.start {
                    self.overlay = None;
                    self.play(Sfx::Boop);
                } else if input.a {
                    let choice = *sel;
                    self.overlay = None;
                    self.play(Sfx::Pop);
                    let current = self.current_level();
                    if let Some((p, level)) = current {
                        match choice {
                            1 => {
                                if p == Puzzle::Tiling {
                                    self.progress.save_draft(level, "");
                                }
                                self.start_level(p, level);
                            }
                            2 => self.screen = Screen::Levels(p),
                            3 => {
                                if let Some(voice) = &mut self.voice {
                                    voice.play(p.guide(level), self.lang, true);
                                }
                            }
                            _ => {}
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
        if input.left && self.title_sel > 0 {
            self.title_sel -= 1;
        }
        if input.right && self.title_sel + 1 < PUZZLES.len() {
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
        let theme = if matches!(self.screen, Screen::Title) {
            Theme::Play
        } else {
            self.current_puzzle().map_or(Theme::Play, |puzzle| puzzle.theme(self.level_sel[puzzle_index(puzzle)]))
        };
        let ctx = Ctx { fonts, lang: self.lang, swap_ab, time: self.time, show_hints: self.overlay.is_none(), theme };
        match &self.screen {
            Screen::Title => self.draw_title(&ctx),
            Screen::Levels(p) => self.draw_levels(&ctx, *p),
            Screen::Ruler(s) => s.draw(&ctx),
            Screen::Poly(s) => s.draw(&ctx),
            Screen::Tiling(scene) => scene.draw(&ctx),
        }
        let ctx = Ctx { show_hints: true, ..ctx };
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
        ctx.fonts.draw_shadowed(ctx.t(T::AppName), W / 2.0, 58.0 + bob, 54.0, INK, fade(CORAL, 0.35), Align::Center);
        ctx.fonts.draw(ctx.t(T::Tagline), W / 2.0, 109.0, 17.0, INK_SOFT, Align::Center);
        let (cw, ch, gap) = (184.0, 252.0, 14.0);
        let x0 = (W - 3.0 * cw - 2.0 * gap) / 2.0;
        for (i, &puzzle) in PUZZLES.iter().enumerate() {
            let selected = i == self.title_sel;
            let lift = if selected { 10.0 + (ctx.time * 4.0).sin() * 2.0 } else { 0.0 };
            let (x, y) = (x0 + i as f32 * (cw + gap), 144.0 - lift);
            let card = rect(x, y, cw, ch);
            let theme = if puzzle == Puzzle::Tiling { Theme::Expert } else { Theme::Play };
            panel(card, 20.0, theme.surface());
            if selected {
                rounded_outline(rect(x - 4.0, y - 4.0, cw + 8.0, ch + 8.0), 24.0, 4.0, puzzle.color());
            }
            let art = rect(x + 10.0, y + 10.0, cw - 20.0, 116.0);
            let blurb = match puzzle {
                Puzzle::Ruler => {
                    card_ruler(ctx, art);
                    T::RulerBlurb
                }
                Puzzle::Poly => {
                    card_poly(ctx, art);
                    T::PolyBlurb
                }
                Puzzle::Tiling => {
                    tiling::art(art, 2);
                    T::TileBlurb
                }
            };
            ctx.fonts.draw(ctx.t(puzzle.name()), x + cw / 2.0, y + 148.0, 22.0, theme.ink(), Align::Center);
            ctx.fonts.paragraph(ctx.t(blurb), x + cw / 2.0, y + 166.0, 14.0, cw - 28.0, theme.muted(), Align::Center);
            let done = self.progress.count(puzzle.id());
            let score = format!("{done}/{}", puzzle.levels());
            let width = ctx.fonts.width(&score, 16.0) + 34.0;
            let badge = rect(x + (cw - width) / 2.0, y + ch - 32.0, width, 24.0);
            rounded(badge, 12.0, if theme == Theme::Play { fade(SUN, 0.3) } else { theme.bg() });
            check(badge.x + 13.0, y + ch - 20.0, 9.0, 2.0, theme.accent());
            ctx.fonts.draw(&score, badge.x + 25.0, y + ch - 20.0, 16.0, theme.ink(), Align::Left);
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
        if ctx.theme != Theme::Play {
            self.draw_work_levels(ctx, p);
            return;
        }
        backdrop(ctx.time, CREAM, PEACH);
        let i = puzzle_index(p);
        let note = format!("{}/{}", self.progress.count(p.id()), p.levels());
        ui::header(ctx, ctx.t(p.name()), p.color(), Some(&note));
        ctx.fonts.draw(ctx.t(T::ChooseLevel), W / 2.0, 86.0, 20.0, INK_SOFT, Align::Center);
        let count = p.levels();
        let step = (500.0 / count.max(2) as f32 - 1.0).min(150.0);
        let x0 = W / 2.0 - step * (count as f32 - 1.0) / 2.0;
        let ypos = |k: usize| 160.0 + if count > 3 { (k as f32 * 1.3).sin() * 22.0 } else { 0.0 };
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
            let done = self.progress.is_done(p.id(), k);
            let r = if selected { 30.0 + (ctx.time * 4.0).sin() * 2.0 } else { 25.0 };
            circle(x, y + 4.0, r, fade(INK, 0.15));
            circle(x, y, r, if done { p.color() } else { PAPER });
            if selected {
                ring(x, y, r + 7.0, 4.0, p.color());
            }
            ctx.fonts.draw(&(k + 1).to_string(), x, y, 30.0, if done { PAPER } else { INK }, Align::Center);
            if done {
                star(x + r * 0.72, y - r * 0.72, 11.0, SUN);
            }
        }
        let sel = self.level_sel[i];
        let desc = match p {
            Puzzle::Ruler => ruler::describe(ctx, sel),
            Puzzle::Poly => poly::describe(ctx, sel),
            Puzzle::Tiling => ctx.t(tiling::LEVELS[sel].rules).to_string(),
        };
        let card = rect(50.0, 236.0, W - 100.0, 176.0);
        panel(card, 20.0, PAPER);
        let preview = rect(card.x + 16.0, card.y + 16.0, 150.0, card.height - 32.0);
        rounded(preview, 14.0, mix(p.color(), PAPER, 0.85));
        match p {
            Puzzle::Ruler => level_preview_ruler(ctx, preview, sel),
            Puzzle::Poly => level_preview_poly(ctx, preview, sel),
            Puzzle::Tiling => tiling::art(preview, sel),
        }
        let tx = preview.x + preview.width + 18.0;
        ctx.fonts.draw(ctx.t(p.level_name(sel)), tx, card.y + 33.0, 24.0, INK, Align::Left);
        if self.progress.is_done(p.id(), sel) {
            let w = ctx.fonts.width(ctx.t(p.level_name(sel)), 24.0);
            let done = ctx.t(T::Done);
            let dw = ctx.fonts.width(done, 14.0) + 16.0;
            rounded(rect(tx + w + 10.0, card.y + 22.0, dw, 22.0), 11.0, MINT);
            ctx.fonts.draw(done, tx + w + 10.0 + dw / 2.0, card.y + 33.0, 14.0, PAPER, Align::Center);
        }
        ctx.fonts.paragraph(&desc, tx, card.y + 54.0, 16.0, card.x + card.width - tx - 18.0, INK_SOFT, Align::Left);
        ui::hints(ctx, &[(Btn::A, ctx.t(T::HintPlay)), (Btn::Y, ctx.t(T::HintSource)), (Btn::B, ctx.t(T::HintBack))]);
    }

    fn draw_work_levels(&self, ctx: &Ctx, puzzle: Puzzle) {
        let theme = ctx.theme;
        let selected = self.level_sel[puzzle_index(puzzle)];
        ui::workbench(theme);
        ui::header(ctx, ctx.t(puzzle.name()), theme.accent(), Some(ctx.t(theme.label())));
        let step = 590.0 / puzzle.levels() as f32;
        for level in 0..puzzle.levels() {
            let area = rect(25.0 + level as f32 * step, 76.0, step - 6.0, 44.0);
            ui::work_panel(area, theme, level == selected);
            let center = area.x + area.width / 2.0;
            ctx.fonts.draw(&(level + 1).to_string(), center, 98.0, 20.0, theme.ink(), Align::Center);
            if self.progress.is_done(puzzle.id(), level) {
                check(area.x + area.width - 15.0, 98.0, 10.0, 2.0, theme.accent());
            }
        }
        ui::work_panel(rect(25.0, 143.0, 590.0, 275.0), theme, false);
        let preview = rect(45.0, 166.0, 235.0, 226.0);
        let rules = match puzzle {
            Puzzle::Ruler => {
                level_preview_ruler(ctx, preview, selected);
                ruler::describe(ctx, selected)
            }
            Puzzle::Poly => {
                level_preview_poly(ctx, preview, selected);
                poly::describe(ctx, selected)
            }
            Puzzle::Tiling => {
                tiling::art(preview, selected);
                ctx.t(tiling::LEVELS[selected].rules).to_string()
            }
        };
        ctx.fonts.paragraph(ctx.t(puzzle.level_name(selected)), 302.0, 172.0, 24.0, 286.0, theme.ink(), Align::Left);
        ctx.fonts.paragraph(&rules, 302.0, 255.0, 17.0, 286.0, theme.muted(), Align::Left);
        ui::hints(ctx, &[(Btn::A, ctx.t(T::HintPlay)), (Btn::Y, ctx.t(T::HintSource)), (Btn::B, ctx.t(T::HintBack))]);
    }

    fn draw_pause(&self, ctx: &Ctx, sel: usize, age: f32) {
        unsafe { raylib_sys::DrawRectangleRec(rect(0.0, 0.0, W, H), fade(INK, 0.4 * (age / 0.2).min(1.0))) };
        let k = ease_out_cubic((age / 0.25).min(1.0));
        with_transform(W / 2.0, H / 2.0, 0.0, k, k, || {
            let theme = ctx.theme;
            panel(rect(-150.0, -130.0, 300.0, 250.0), if theme == Theme::Play { 22.0 } else { 8.0 }, theme.surface());
            ctx.fonts.draw(ctx.t(T::Paused), 0.0, -92.0, 30.0, theme.ink(), Align::Center);
            let options = [T::KeepPlaying, T::StartOver, T::BackToLevels, T::VoiceGuide];
            let count = if self.voice.is_some() { 4 } else { 3 };
            for (i, t) in options[..count].iter().enumerate() {
                let y = -62.0 + i as f32 * 43.0;
                let on = i == sel;
                let area = rect(-120.0, y, 240.0, 38.0);
                if theme == Theme::Play {
                    rounded(area, 22.0, if on { CORAL } else { CREAM });
                } else {
                    ui::work_panel(area, theme, on);
                }
                ctx.fonts.draw(
                    ctx.t(*t),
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
            check(W / 2.0, 177.0, 23.0, 4.0, ctx.theme.accent());
            ctx.fonts.draw(ctx.t(T::ChallengeComplete), W / 2.0, 219.0, 29.0, ctx.theme.ink(), Align::Center);
            ctx.fonts.paragraph(text, W / 2.0, 251.0, 18.0, 405.0, ctx.theme.muted(), Align::Center);
            if age > 0.9 {
                ui::hints(ctx, &[(Btn::A, ctx.t(T::HintNext))]);
            }
            return;
        }
        unsafe { raylib_sys::DrawRectangleRec(rect(0.0, 0.0, W, H), fade(INK, 0.35 * (age / 0.3).min(1.0))) };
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
    (0..p.levels()).find(|i| !progress.is_done(p.id(), *i)).unwrap_or(0)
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
    ctx.fonts.draw_shadowed(tr(Lang::Zh, T::AppName), cx, 68.0, 54.0, INK, fade(CORAL, 0.35), Align::Center);
    ctx.fonts.draw(tr(Lang::En, T::AppName), cx, 121.0, 24.0, INK_SOFT, Align::Center);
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
