//! Scenes set up for screenshots and Store art: `MATHPUZZLE_SCENE` names one
//! and the game plays scripted presses into it before the frame is saved.

use crate::app::{App, Puzzle, Screen};
use crate::input::Input;
use crate::{coins, kobon, packing, rolling, sliding, tiling};

pub const SCENES: &[&str] = &[
    "title",
    "title-more",
    "title-end",
    "levels",
    "levels-graceful",
    "levels-tiling",
    "levels-pick",
    "ruler",
    "design",
    "master",
    "poly",
    "poly-stress",
    "twin",
    "tiles",
    "tiling-level",
    "three-color",
    "color-source",
    "source",
    "win",
    "magic",
    "magic-expert",
    "queens",
    "queens-cover",
    "graceful",
    "graceful-expert",
    "coins",
    "coins-start",
    "dice",
    "dice-double",
    "dice-design",
    "packing",
    "packing-start",
    "packing-expert",
    "rolling",
    "rolling-expert",
    "sliding",
    "sliding-start",
    "sliding-expert",
    "kobon",
    "kobon-start",
    "kobon-expert",
    "cover",
    "icon",
];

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

fn tap(app: &mut App, s: &str) {
    match s {
        "a" => press(app, |i| i.a = true),
        "l" => press(app, |i| i.left = true),
        "r" => press(app, |i| i.right = true),
        "u" => press(app, |i| i.up = true),
        "d" => press(app, |i| i.down = true),
        _ => {}
    }
}

fn taps(app: &mut App, s: &str) {
    for c in s.split_whitespace() {
        tap(app, c);
    }
}

/// The level `MATHPUZZLE_LEVEL` names, counting from 0, or `default`.
fn chosen_level(default: usize) -> usize {
    std::env::var("MATHPUZZLE_LEVEL").ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

pub fn setup(app: &mut App, scene: &str) {
    if !SCENES.contains(&scene) {
        eprintln!("math-puzzle: unknown scene {scene}; one of {}", SCENES.join(", "));
    }
    match scene {
        "title" | "title-more" | "title-end" => {
            for level in 0..7 {
                app.progress.finish("ruler", level);
            }
            app.progress.finish("poly", 0);
            app.progress.finish("magic", 0);
            app.progress.finish("magic", 1);
            if scene == "title-more" {
                taps(app, "r r r r");
            }
            if scene == "title-end" {
                taps(app, "r r r r r r r r r r r");
            }
            idle(app, 1.0);
        }
        "magic" => {
            app.start_level(Puzzle::Magic, 0);
            taps(app, "r a d");
            idle(app, 0.4);
        }
        "magic-expert" => {
            app.start_level(Puzzle::Magic, 4);
            taps(app, "a r a d a");
            idle(app, 0.4);
        }
        "queens" => {
            app.start_level(Puzzle::Queens, 3);
            taps(app, "a r r a d a l l l l a");
            idle(app, 0.4);
        }
        "queens-cover" => {
            app.start_level(Puzzle::Queens, 4);
            taps(app, "a d d a r r r a");
            idle(app, 0.4);
        }
        "graceful" | "graceful-expert" => {
            app.start_level(Puzzle::Graceful, if scene == "graceful" { 1 } else { 5 });
            taps(app, "a a r a r r a");
            idle(app, 0.4);
        }
        "levels" => {
            app.progress.finish("ruler", 0);
            app.progress.finish("ruler", 1);
            app.level_sel[0] = 2;
            app.screen = Screen::Levels(Puzzle::Ruler);
            idle(app, 1.0);
        }
        "levels-graceful" => {
            app.progress.finish("graceful", 0);
            app.progress.finish("graceful", 1);
            let index = crate::app::PUZZLES.iter().position(|p| *p == Puzzle::Graceful).unwrap_or(0);
            app.level_sel[index] = chosen_level(2);
            app.screen = Screen::Levels(Puzzle::Graceful);
            idle(app, 1.0);
        }
        "levels-pick" => {
            // The level path of the puzzle MATHPUZZLE_LEVEL names, by its place on the title.
            let puzzles = crate::app::PUZZLES;
            let p = puzzles[chosen_level(6).min(puzzles.len() - 1)];
            app.progress.finish(p.id(), p.slot(0));
            app.screen = Screen::Levels(p);
            idle(app, 1.0);
        }
        "levels-tiling" => {
            // The 3×5 box is done; MATHPUZZLE_LEVEL picks the selected dot.
            app.progress.finish("tiling", Puzzle::Tiling.slot(0));
            let index = crate::app::PUZZLES.iter().position(|p| *p == Puzzle::Tiling).unwrap_or(0);
            app.level_sel[index] = chosen_level(5).min(tiling::LEVELS.len() - 1);
            app.screen = Screen::Levels(Puzzle::Tiling);
            idle(app, 1.0);
        }
        "ruler" => {
            app.start_level(Puzzle::Ruler, 0);
            // Measure 3 with the marks 1 and 4.
            idle(app, 0.4);
            taps(app, "l l l l l l r");
            idle(app, 1.2);
        }
        "design" => {
            app.start_level(Puzzle::Ruler, 4);
            // 13 cm with 6 marks: draw 1, 6 and 9 of the ruler 0 1 6 9 11 13.
            idle(app, 0.3);
            taps(app, "l l l l l l l l l l l l a r r r r r a r r r a");
            idle(app, 0.25);
        }
        "master" => {
            app.start_level(Puzzle::Ruler, 6);
            taps(app, "a l l l l a r r a");
            idle(app, 1.1);
        }
        "tiles" | "three-color" | "color-source" => {
            // The 6×10 board and the three-color board.
            let three_color = scene != "tiles";
            let level = if three_color { tiling::LEVELS.len() - 1 } else { 4 };
            app.start_level(Puzzle::Tiling, level);
            if let Screen::Tiling(board) = &mut app.screen {
                board.restore(&tiling::reference_draft(level, if three_color { 8 } else { 6 }));
            }
            if scene == "color-source" {
                press(app, |input| input.y = true);
            } else if three_color {
                tap(app, "a");
            }
            idle(app, 0.6);
        }
        "tiling-level" => {
            let level = chosen_level(0).min(tiling::LEVELS.len() - 1);
            app.start_level(Puzzle::Tiling, level);
            if let Screen::Tiling(board) = &mut app.screen {
                board.restore(&tiling::reference_draft(level, 2));
            }
            idle(app, 0.6);
        }
        "coins" | "coins-start" => {
            // Twelve coins: four against four, then the labels it leaves.
            app.start_level(Puzzle::Coins, chosen_level(4).min(coins::LEVELS.len() - 1));
            if scene == "coins" {
                if let Screen::Coins(board) = &mut app.screen {
                    board.stage(&[1, 2, 3, 4], &[5, 6, 7, 8]);
                }
                tap(app, "a");
                idle(app, 1.6);
                tap(app, "d");
            }
            idle(app, 0.4);
        }
        "dice" => {
            // You take red; the fox answers with blue; the 36 pairs decide.
            app.start_level(Puzzle::Dice, 0);
            tap(app, "a");
            idle(app, 4.6);
            idle(app, 2.0);
        }
        "dice-double" => {
            // The fox takes red; two blue dice beat two red ones.
            app.start_level(Puzzle::Dice, 4);
            taps(app, "r a");
            idle(app, 4.6);
            idle(app, 1.8);
        }
        "dice-design" => {
            app.start_level(Puzzle::Dice, 5);
            taps(app, "a l l l a");
            idle(app, 0.4);
            taps(app, "r a");
            idle(app, 0.3);
        }
        "packing" | "packing-expert" | "packing-start" => {
            // Five squares at 2.707 with the middle one turned, or all seventeen.
            let level = match scene {
                "packing" => 1,
                "packing-expert" => 3,
                _ => chosen_level(1).min(packing::LEVELS.len() - 1),
            };
            app.start_level(Puzzle::Packing, level);
            if scene != "packing-start" {
                if let Screen::Packing(board) = &mut app.screen {
                    board.show_reference(packing::LEVELS[level].squares);
                }
            }
            idle(app, 0.6);
        }
        "rolling" => {
            // The Wrong Way First, before the first move.
            app.start_level(Puzzle::Rolling, chosen_level(2).min(rolling::LEVELS.len() - 1));
            idle(app, 0.5);
        }
        "rolling-expert" => {
            // Halfway along the longest board, with the hint showing.
            let level = rolling::LEVELS.len() - 1;
            app.start_level(Puzzle::Rolling, level);
            if let Screen::Rolling(board) = &mut app.screen {
                let way = rolling::Board::parse(rolling::LEVELS[level].board);
                let path = way.path(way.start);
                board.script(&path[..path.len() / 2]);
            }
            press(app, |i| i.x = true);
            idle(app, 0.3);
        }
        "sliding" | "sliding-start" | "sliding-expert" => {
            let level = match scene {
                "sliding" => 4,
                "sliding-expert" => sliding::LEVELS.len() - 1,
                _ => chosen_level(4).min(sliding::LEVELS.len() - 1),
            };
            app.start_level(Puzzle::Sliding, level);
            if scene != "sliding-start" {
                if let Screen::Sliding(board) = &mut app.screen {
                    board.apply_moves(if scene == "sliding-expert" { 18 } else { 10 });
                }
                press(app, |i| i.x = true);
            }
            idle(app, 0.4);
        }
        "kobon" | "kobon-start" | "kobon-expert" => {
            let level = match scene {
                "kobon" => 2,
                "kobon-expert" => kobon::LEVELS.len() - 1,
                _ => chosen_level(2).min(kobon::LEVELS.len() - 1),
            };
            app.start_level(Puzzle::Kobon, level);
            if scene != "kobon-start" {
                if let Screen::Kobon(board) = &mut app.screen {
                    board.show_reference();
                }
            }
            idle(app, 0.4);
        }
        "poly-stress" => {
            app.start_level(Puzzle::Poly, 2);
            if let Screen::Poly(board) = &mut app.screen {
                board.setup_stress();
            }
            idle(app, 0.5);
        }
        "poly" | "twin" => {
            app.start_level(Puzzle::Poly, 1);
            // Grid 5×5 from (2, 2): a T, then a square.
            taps(app, "a l a l a r d a");
            idle(app, 1.5);
            taps(app, "u a r a d a l a");
            idle(app, 1.5);
            if scene == "twin" {
                // The T again, pointing up: a twin of the first one.
                taps(app, "u u a r a r a u l a");
                idle(app, 1.4);
            } else {
                taps(app, "l a u a u a");
                idle(app, 0.3);
            }
        }
        "source" => {
            app.screen = Screen::Levels(Puzzle::Ruler);
            press(app, |i| i.y = true);
            idle(app, 0.6);
        }
        "win" => {
            app.start_level(Puzzle::Ruler, 2);
            // 6 cm with 4 marks: draw 1 and 4.
            idle(app, 0.2);
            taps(app, "l l l l a r r r a");
            idle(app, 1.3);
        }
        _ => idle(app, 1.0),
    }
}
