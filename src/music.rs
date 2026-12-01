//! Looping background music, generated with Forge (ElevenLabs) and embedded
//! like the voice guides: a bright track for the playful screens and a
//! focused electronic one for the Studio and Expert levels. Tracks change
//! through a short fade, and the music ducks under a voice guide.

use raylib_sys as ray;

const VOLUME: f32 = 0.32;
const DUCKED: f32 = 0.08;
const FADE_PER_SECOND: f32 = 0.8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    Bright,
    Focus,
}

impl Track {
    fn audio(self) -> &'static [u8] {
        match self {
            Self::Bright => include_bytes!("../assets/music/bright.mp3"),
            Self::Focus => include_bytes!("../assets/music/focus.mp3"),
        }
    }
}

pub struct Music {
    pub on: bool,
    playing: Option<(Track, ray::Music)>,
    gain: f32,
}

impl Music {
    pub fn new(on: bool) -> Music {
        Music { on, playing: None, gain: 0.0 }
    }

    /// Streams the wanted track, fading toward its volume: silence while off
    /// or before a track change, a low level under a voice guide.
    pub fn tick(&mut self, wanted: Track, ducked: bool, dt: f32) {
        let switching = self.playing.is_some_and(|(track, _)| track != wanted);
        let target = if !self.on || switching {
            0.0
        } else if ducked {
            DUCKED
        } else {
            VOLUME
        };
        let step = FADE_PER_SECOND * dt.min(0.1);
        self.gain = if self.gain < target { (self.gain + step).min(target) } else { (self.gain - step).max(target) };
        if self.gain <= 0.0 && (switching || !self.on) {
            self.stop();
        }
        if self.on && self.playing.is_none() {
            self.start(wanted);
        }
        if let Some((_, music)) = self.playing {
            unsafe {
                ray::SetMusicVolume(music, self.gain);
                ray::UpdateMusicStream(music);
            }
        }
    }

    fn start(&mut self, track: Track) {
        let audio = track.audio();
        unsafe {
            let mut music = ray::LoadMusicStreamFromMemory(c".mp3".as_ptr(), audio.as_ptr(), audio.len() as i32);
            if ray::IsMusicValid(music) {
                music.looping = true;
                ray::SetMusicVolume(music, 0.0);
                ray::PlayMusicStream(music);
                self.playing = Some((track, music));
                self.gain = 0.0;
            } else {
                self.on = false;
            }
        }
    }

    fn stop(&mut self) {
        if let Some((_, music)) = self.playing.take() {
            unsafe {
                ray::StopMusicStream(music);
                ray::UnloadMusicStream(music);
            }
        }
    }
}

impl Drop for Music {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_tracks_decode_as_loops_of_a_reasonable_length() {
        for track in [Track::Bright, Track::Focus] {
            let audio = track.audio();
            unsafe {
                let wave = ray::LoadWaveFromMemory(c".mp3".as_ptr(), audio.as_ptr(), audio.len() as i32);
                assert!(ray::IsWaveValid(wave));
                let seconds = wave.frameCount as f32 / wave.sampleRate as f32;
                assert!((10.0..40.0).contains(&seconds), "{track:?} lasts {seconds} s");
                ray::UnloadWave(wave);
            }
        }
    }
}
