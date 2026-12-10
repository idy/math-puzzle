use crate::i18n::Lang;
use raylib_sys as ray;

#[derive(Clone, Copy)]
pub enum Guide {
    Measure,
    Ruler,
    Squares,
    Tiling,
    Colors,
    Magic,
    Queens,
    Graceful,
    Coins,
    Dice,
    Packing,
    Rolling,
    Sliding,
    Kobon,
}

impl Guide {
    fn audio(self, lang: Lang) -> &'static [u8] {
        match (self, lang) {
            (Self::Measure, Lang::Zh) => include_bytes!("../assets/voice/measure-zh.mp3"),
            (Self::Measure, Lang::En) => include_bytes!("../assets/voice/measure-en.mp3"),
            (Self::Ruler, Lang::Zh) => include_bytes!("../assets/voice/ruler-zh.mp3"),
            (Self::Ruler, Lang::En) => include_bytes!("../assets/voice/ruler-en.mp3"),
            (Self::Squares, Lang::Zh) => include_bytes!("../assets/voice/squares-zh.mp3"),
            (Self::Squares, Lang::En) => include_bytes!("../assets/voice/squares-en.mp3"),
            (Self::Tiling, Lang::Zh) => include_bytes!("../assets/voice/tiling-zh.mp3"),
            (Self::Tiling, Lang::En) => include_bytes!("../assets/voice/tiling-en.mp3"),
            (Self::Colors, Lang::Zh) => include_bytes!("../assets/voice/colors-zh.mp3"),
            (Self::Colors, Lang::En) => include_bytes!("../assets/voice/colors-en.mp3"),
            (Self::Magic, Lang::Zh) => include_bytes!("../assets/voice/magic-zh.mp3"),
            (Self::Magic, Lang::En) => include_bytes!("../assets/voice/magic-en.mp3"),
            (Self::Queens, Lang::Zh) => include_bytes!("../assets/voice/queens-zh.mp3"),
            (Self::Queens, Lang::En) => include_bytes!("../assets/voice/queens-en.mp3"),
            (Self::Graceful, Lang::Zh) => include_bytes!("../assets/voice/graceful-zh.mp3"),
            (Self::Graceful, Lang::En) => include_bytes!("../assets/voice/graceful-en.mp3"),
            (Self::Coins, Lang::Zh) => include_bytes!("../assets/voice/coins-zh.mp3"),
            (Self::Coins, Lang::En) => include_bytes!("../assets/voice/coins-en.mp3"),
            (Self::Dice, Lang::Zh) => include_bytes!("../assets/voice/dice-zh.mp3"),
            (Self::Dice, Lang::En) => include_bytes!("../assets/voice/dice-en.mp3"),
            (Self::Packing, Lang::Zh) => include_bytes!("../assets/voice/packing-zh.mp3"),
            (Self::Packing, Lang::En) => include_bytes!("../assets/voice/packing-en.mp3"),
            (Self::Rolling, Lang::Zh) => include_bytes!("../assets/voice/rolling-zh.mp3"),
            (Self::Rolling, Lang::En) => include_bytes!("../assets/voice/rolling-en.mp3"),
            (Self::Sliding, Lang::Zh) => include_bytes!("../assets/voice/sliding-zh.mp3"),
            (Self::Sliding, Lang::En) => include_bytes!("../assets/voice/sliding-en.mp3"),
            (Self::Kobon, Lang::Zh) => include_bytes!("../assets/voice/kobon-zh.mp3"),
            (Self::Kobon, Lang::En) => include_bytes!("../assets/voice/kobon-en.mp3"),
        }
    }
}

#[derive(Default)]
pub struct Voice {
    playing: Option<ray::Music>,
    /// One bit per guide already heard this session.
    heard: u32,
}

impl Voice {
    pub fn play(&mut self, guide: Guide, lang: Lang, manual: bool) {
        let bit = 1u32 << guide as u8;
        if !manual && self.heard & bit != 0 {
            return;
        }
        self.stop();
        let audio = guide.audio(lang);
        unsafe {
            let mut music = ray::LoadMusicStreamFromMemory(c".mp3".as_ptr(), audio.as_ptr(), audio.len() as i32);
            if ray::IsMusicValid(music) {
                music.looping = false;
                ray::SetMusicVolume(music, 0.8);
                ray::PlayMusicStream(music);
                self.playing = Some(music);
                self.heard |= bit;
            }
        }
    }

    pub fn toggle(&mut self, guide: Guide, lang: Lang) {
        if self.playing.is_some() {
            self.stop();
        } else {
            self.play(guide, lang, true);
        }
    }

    pub fn tick(&mut self) {
        if let Some(music) = self.playing {
            unsafe {
                ray::UpdateMusicStream(music);
                if !ray::IsMusicStreamPlaying(music) {
                    self.stop();
                }
            }
        }
    }

    pub fn playing(&self) -> bool {
        self.playing.is_some()
    }

    pub fn stop(&mut self) {
        if let Some(music) = self.playing.take() {
            unsafe {
                ray::StopMusicStream(music);
                ray::UnloadMusicStream(music);
            }
        }
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_guides_decode_with_raylib_in_both_languages() {
        for guide in [
            Guide::Measure,
            Guide::Ruler,
            Guide::Squares,
            Guide::Tiling,
            Guide::Colors,
            Guide::Magic,
            Guide::Queens,
            Guide::Graceful,
            Guide::Coins,
            Guide::Dice,
            Guide::Packing,
            Guide::Rolling,
            Guide::Sliding,
            Guide::Kobon,
        ] {
            for lang in [Lang::Zh, Lang::En] {
                let audio = guide.audio(lang);
                unsafe {
                    let wave = ray::LoadWaveFromMemory(c".mp3".as_ptr(), audio.as_ptr(), audio.len() as i32);
                    assert!(ray::IsWaveValid(wave));
                    assert!(wave.frameCount > wave.sampleRate * 3);
                    assert_eq!(wave.channels, 1);
                    ray::UnloadWave(wave);
                }
            }
        }
    }
}
