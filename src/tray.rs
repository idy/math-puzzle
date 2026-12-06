//! The tray of number chips the number puzzles pick from: a grid of chips,
//! the ones already on the board dimmed, one highlighted while picking.

use crate::gfx::*;
use crate::input::Input;
use crate::text::Align;
use crate::ui::{Ctx, Theme};
use raylib_sys::{Color, Rectangle};

pub struct Tray {
    pub values: Vec<u32>,
    pub cols: usize,
    pub sel: usize,
}

impl Tray {
    pub fn new(values: Vec<u32>, cols: usize) -> Tray {
        Tray { values, cols: cols.max(1), sel: 0 }
    }

    pub fn value(&self) -> u32 {
        self.values[self.sel]
    }

    /// Moves the highlight with the d-pad; true when it moved.
    pub fn nav(&mut self, input: &Input) -> bool {
        let (n, cols, before) = (self.values.len(), self.cols, self.sel);
        if input.left && !self.sel.is_multiple_of(cols) {
            self.sel -= 1;
        }
        if input.right && self.sel % cols + 1 < cols && self.sel + 1 < n {
            self.sel += 1;
        }
        if input.up && self.sel >= cols {
            self.sel -= cols;
        }
        if input.down && self.sel + cols < n {
            self.sel += cols;
        }
        self.sel != before
    }

    /// Keeps the highlight where it is when that chip is free, otherwise
    /// moves it to the nearest free chip.
    pub fn select_free(&mut self, used: impl Fn(u32) -> bool) {
        if !used(self.value()) {
            return;
        }
        let here = self.sel;
        if let Some(best) = (0..self.values.len()).filter(|&i| !used(self.values[i])).min_by_key(|&i| i.abs_diff(here))
        {
            self.sel = best;
        }
    }

    pub fn chip(&self, area: Rectangle, i: usize) -> Rectangle {
        let rows = self.values.len().div_ceil(self.cols);
        let gap = 8.0;
        let w = (area.width - gap * (self.cols as f32 - 1.0)) / self.cols as f32;
        let h = ((area.height - gap * (rows as f32 - 1.0)) / rows as f32).min(52.0);
        rect(area.x + (i % self.cols) as f32 * (w + gap), area.y + (i / self.cols) as f32 * (h + gap), w, h)
    }

    pub fn draw(
        &self,
        ctx: &Ctx,
        area: Rectangle,
        open: bool,
        used: impl Fn(u32) -> bool,
        color: impl Fn(u32) -> Color,
    ) {
        let theme = ctx.theme;
        // Pass 1: all chip backgrounds, shadows and selection outlines in ShapeAtlas batch.
        for (i, &value) in self.values.iter().enumerate() {
            let r = self.chip(area, i);
            let taken = used(value);
            if theme == Theme::Play {
                if taken {
                    rounded(r, r.height / 2.0, fade(LINE, 0.55));
                } else {
                    rounded(rect(r.x, r.y + 3.0, r.width, r.height), r.height / 2.0, fade(INK, 0.14));
                    rounded(r, r.height / 2.0, color(value));
                }
            } else {
                let fill = if taken { theme.bg() } else { theme.surface() };
                let border = fade(theme.muted(), if taken { 0.2 } else { 0.5 });
                rounded(rect(r.x - 1.0, r.y - 1.0, r.width + 2.0, r.height + 2.0), 7.0, border);
                rounded(r, 6.0, fill);
            }
            if open && i == self.sel {
                let pulse = (ctx.time * 6.0).sin() * 1.5 + 2.0;
                let o = rect(
                    r.x - pulse - 2.0,
                    r.y - pulse - 2.0,
                    r.width + pulse * 2.0 + 4.0,
                    r.height + pulse * 2.0 + 4.0,
                );
                let ring = if theme == Theme::Play { INK } else { theme.accent() };
                rounded_outline(o, if theme == Theme::Play { o.height / 2.0 } else { 8.0 }, 3.0, ring);
            }
        }
        // Pass 2: all chip labels in the font atlas batch.
        for (i, &value) in self.values.iter().enumerate() {
            let r = self.chip(area, i);
            let taken = used(value);
            let size = (r.height * 0.5).clamp(15.0, 24.0);
            let label = value.to_string();
            let ink = if theme == Theme::Play {
                if taken {
                    fade(INK_SOFT, 0.6)
                } else {
                    PAPER
                }
            } else if taken {
                fade(theme.muted(), 0.45)
            } else {
                theme.ink()
            };
            ctx.fonts.draw(&label, r.x + r.width / 2.0, r.y + r.height / 2.0, size, ink, Align::Center);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_stays_inside_a_ragged_grid() {
        let mut tray = Tray::new((0..10).collect(), 4);
        let mut i = Input { down: true, ..Input::default() };
        assert!(tray.nav(&i));
        assert!(tray.nav(&i));
        assert_eq!(tray.sel, 8);
        assert!(!tray.nav(&i));
        i = Input { right: true, ..Input::default() };
        tray.nav(&i);
        assert_eq!(tray.sel, 9);
        assert!(!tray.nav(&i), "no chip past the last one");
    }

    #[test]
    fn select_free_moves_to_the_nearest_free_chip() {
        let mut tray = Tray::new((1..=9).collect(), 3);
        tray.sel = 4;
        tray.select_free(|v| v == 5 || v == 4);
        assert_eq!(tray.value(), 6);
    }
}
