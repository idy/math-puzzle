//! UI text in game-canvas coordinates and the two hand-lettered title faces.

use crate::gfx;
use crate::i18n::{self, tr, Lang, T};
use raylib_sys::{self as ffi, Color, Font, Vector2};
use rayui::paint::Painter;
use rayui::platform::fonts::{Fonts as UiFonts, Weight};
use std::{cell::RefCell, ffi::CString};

const LATIN: &[u8] = include_bytes!("../assets/fonts/VarelaRound-Regular.ttf");
const CJK: &[u8] = include_bytes!("../assets/fonts/ZCOOLKuaiLe-Regular.ttf");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

struct TitleFace {
    font: Font,
    label: CString,
    middle: f32,
    scale: f32,
}

impl TitleFace {
    fn new(lang: Lang, zoom: f32) -> Self {
        let (bytes, probe, scale) = match lang {
            Lang::En => (LATIN, 'H', 1.0),
            Lang::Zh => (CJK, '中', 1.08),
        };
        let label = CString::new(tr(lang, T::AppName)).unwrap();
        let chars: std::collections::BTreeSet<_> = tr(lang, T::AppName).chars().chain([probe]).collect();
        let points: Vec<_> = chars.into_iter().map(|c| c as i32).collect();
        let pixels = (54.0 * zoom * scale).round() as i32;
        unsafe {
            let font = ffi::LoadFontFromMemory(
                c".ttf".as_ptr(),
                bytes.as_ptr(),
                bytes.len() as i32,
                pixels,
                points.as_ptr(),
                points.len() as i32,
            );
            ffi::SetTextureFilter(font.texture, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            let glyph = ffi::GetGlyphInfo(font, probe as i32);
            let height = ffi::GetGlyphAtlasRec(font, probe as i32).height;
            Self { font, label, middle: (glyph.offsetY as f32 + height / 2.0) / pixels as f32, scale }
        }
    }
}

impl Drop for TitleFace {
    fn drop(&mut self) {
        unsafe { ffi::UnloadFont(self.font) };
    }
}

fn labels(lang: Lang) -> impl Iterator<Item = &'static str> {
    i18n::ALL.iter().map(move |&label| tr(lang, label)).chain(["×·"])
}

pub struct Fonts {
    painter: RefCell<Painter>,
    english_title: TitleFace,
    chinese_title: TitleFace,
}

impl Fonts {
    pub fn new(lang: Lang, zoom: f32) -> Self {
        let mut painter = Painter::new(UiFonts::new(labels(lang)), rayui::theme::Theme::light());
        painter.scale = 1.0;
        painter.dpi = zoom;
        Self {
            painter: RefCell::new(painter),
            english_title: TitleFace::new(Lang::En, zoom),
            chinese_title: TitleFace::new(Lang::Zh, zoom),
        }
    }

    pub fn begin_frame(&mut self, zoom: f32) {
        let painter = self.painter.get_mut();
        if painter.dpi != zoom {
            painter.resize();
            painter.scale = 1.0;
            painter.dpi = zoom;
        }
        painter.begin_frame();
    }

    pub fn title(&self, lang: Lang, x: f32, cy: f32, size: f32, color: Color, shadow: Option<Color>) {
        let face = if lang == Lang::Zh { &self.chinese_title } else { &self.english_title };
        let size = size * face.scale;
        unsafe {
            let width = ffi::MeasureTextEx(face.font, face.label.as_ptr(), size, 0.0).x;
            let pos = Vector2 { x: x - width / 2.0, y: cy - face.middle * size };
            if let Some(shadow) = shadow {
                let offset = Vector2 { x: pos.x, y: pos.y + (size / face.scale / 14.0).max(1.5) };
                ffi::DrawTextEx(face.font, face.label.as_ptr(), offset, size, 0.0, shadow);
            }
            ffi::DrawTextEx(face.font, face.label.as_ptr(), pos, size, 0.0, color);
        }
    }

    fn weight(size: f32) -> Weight {
        if size >= 24.0 {
            Weight::Bold
        } else {
            Weight::Regular
        }
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        self.painter.borrow_mut().measure(text, size, Self::weight(size))
    }

    pub fn draw(&self, text: &str, x: f32, cy: f32, size: f32, color: Color, align: Align) {
        if gfx::untransformed() {
            let w = self.width(text, size);
            let x0 = match align {
                Align::Left => x,
                Align::Center => x - w / 2.0,
                Align::Right => x - w,
            };
            if gfx::off_canvas(x0, cy - size, x0 + w, cy + size) {
                return;
            }
        }
        let mut painter = self.painter.borrow_mut();
        let weight = Self::weight(size);
        match align {
            Align::Left => painter.text_mid(text, x, cy, size, weight, color),
            Align::Center => painter.text_center(text, x, cy, size, weight, color),
            Align::Right => painter.text_right(text, x, cy, size, weight, color),
        };
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_shadowed(&self, text: &str, x: f32, y: f32, size: f32, color: Color, shadow: Color, align: Align) {
        self.draw(text, x, y + (size / 14.0).max(1.5), size, shadow, align);
        self.draw(text, x, y, size, color, align);
    }

    pub fn lines(&self, text: &str, size: f32, max: f32) -> Vec<String> {
        wrap(text, max, |line| self.width(line, size))
    }

    pub fn lead(size: f32) -> f32 {
        size * 1.42
    }

    pub fn draw_lines(&self, lines: &[String], x: f32, y: f32, size: f32, color: Color, align: Align) -> f32 {
        let lead = Self::lead(size);
        for (index, line) in lines.iter().enumerate() {
            self.draw(line, x, y + (index as f32 + 0.5) * lead, size, color, align);
        }
        lines.len() as f32 * lead
    }

    #[allow(clippy::too_many_arguments)]
    pub fn paragraph(&self, text: &str, x: f32, y: f32, size: f32, max: f32, color: Color, align: Align) -> f32 {
        let lines = self.lines(text, size, max);
        self.draw_lines(&lines, x, y, size, color, align)
    }
}

fn wrap(text: &str, max: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        let mut chars = paragraph.chars().peekable();
        while let Some(first) = chars.next() {
            let mut token = String::from(first);
            if first < '\u{2e80}' && first != ' ' {
                while let Some(next) = chars.next_if(|&c| c < '\u{2e80}' && c != ' ') {
                    token.push(next);
                }
            }
            while let Some(next) = chars.next_if(|&c| "，。！？、；：）》”…%".contains(c)) {
                token.push(next);
            }
            let candidate = format!("{line}{token}");
            if !line.is_empty() && width(candidate.trim_end()) > max {
                lines.push(line.trim_end().into());
                line = token.trim_start().into();
            } else {
                line = candidate;
            }
        }
        lines.push(line.trim_end().into());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path, process::Command};
    use ttf_parser::Face;

    #[test]
    fn title_and_shared_faces_cover_the_game() {
        for (lang, bytes) in [(Lang::En, LATIN), (Lang::Zh, CJK)] {
            let face = Face::parse(bytes, 0).unwrap();
            assert!(tr(lang, T::AppName).chars().all(|glyph| face.glyph_index(glyph).is_some()));
        }
        let output = Command::new(env!("CARGO"))
            .args(["metadata", "--format-version=1", "--locked", "--filter-platform", env!("MATHPUZZLE_BUILD_TARGET")])
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let rayui = metadata["packages"].as_array().unwrap().iter().find(|pkg| pkg["name"] == "rayui").unwrap();
        let fonts = Path::new(rayui["manifest_path"].as_str().unwrap()).parent().unwrap().join("fonts");
        let droid = fs::read(fonts.join("DroidSansFallbackFull.ttf")).unwrap();
        let cjk = Face::parse(&droid, 0).unwrap();
        for name in ["Inter-Regular.ttf", "Inter-SemiBold.ttf"] {
            let bytes = fs::read(fonts.join(name)).unwrap();
            let latin = Face::parse(&bytes, 0).unwrap();
            for glyph in labels(Lang::Zh).chain(labels(Lang::En)).flat_map(str::chars).chain(' '..='~') {
                let face = if glyph < '\u{2e80}' { &latin } else { &cjk };
                assert!(glyph.is_control() || face.glyph_index(glyph).is_some(), "{name}: {glyph}");
            }
        }
    }

    #[test]
    fn chinese_wraps_by_character_and_keeps_punctuation_attached() {
        assert_eq!(wrap("一二三四，五六", 4.0, |line| line.chars().count() as f32), ["一二三", "四，五六"]);
    }

    #[test]
    fn latin_wraps_by_word() {
        assert_eq!(wrap("make every length count", 12.0, |line| line.len() as f32), ["make every", "length count"]);
    }

    #[test]
    fn ui_fonts_preseeds_all_known_strings() {
        use crate::source;

        let sources = [
            source::RULER.short,
            source::POLY.short,
            source::TILING.short,
            source::THREE_COLOR.short,
            source::MAGIC.short,
            source::QUEENS.short,
            source::GRACEFUL.short,
            source::COINS.short,
            source::DICE.short,
            source::PACKING.short,
            source::ROLLING.short,
            source::SLIDING.short,
            source::KOBON.short,
        ];
        for lang in [Lang::Zh, Lang::En] {
            let mut fonts = UiFonts::new(labels(lang));
            for &key in i18n::ALL {
                let text = tr(lang, key);
                assert!(!fonts.ensure(text), "{lang:?} {key:?} triggered runtime font atlas rebuild: {text}");
            }
            for short in sources {
                assert!(!fonts.ensure(short), "{lang:?} source short triggered rebuild: {short}");
            }
            assert!(!fonts.ensure("×·"), "{lang:?} extra glyphs triggered rebuild");
            let ascii: String = (' '..='~').collect();
            assert!(!fonts.ensure(&ascii), "{lang:?} ASCII triggered rebuild");
        }
    }
}
