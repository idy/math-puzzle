//! Sound effects synthesized at start-up, so the game ships no audio files:
//! a soft tick for the cursor, pops for placing and removing, bell chimes on
//! a pentatonic scale, a gentle "oops", a whoosh and a little fanfare. A
//! device without audio stays silent.

use raylib_sys::{self as ffi, Sound, Wave};
use std::f32::consts::TAU;

const RATE: u32 = 22050;
const NOTES: [f32; 10] = [523.25, 587.33, 659.25, 783.99, 880.0, 1046.5, 1174.66, 1318.51, 1567.98, 1760.0];
const VOICES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sfx {
    Tick,
    Pop,
    Boop,
    Chime(usize),
    Oops,
    Whoosh,
    Tada,
}

pub struct Sounds {
    on: bool,
    tick: Vec<Sound>,
    pop: Vec<Sound>,
    boop: Vec<Sound>,
    chimes: Vec<Vec<Sound>>,
    oops: Vec<Sound>,
    whoosh: Vec<Sound>,
    tada: Vec<Sound>,
    next: usize,
}

fn len(seconds: f32) -> usize {
    (seconds * RATE as f32) as usize
}

fn t_of(i: usize) -> f32 {
    i as f32 / RATE as f32
}

fn bell(f: f32, seconds: f32, decay: f32) -> impl Fn(f32) -> f32 {
    move |t| {
        if !(0.0..=seconds).contains(&t) {
            return 0.0;
        }
        let attack = (t * 400.0).min(1.0);
        let a = (TAU * f * t).sin() * 0.6 * (-t * decay).exp();
        let b = (TAU * f * 2.0 * t).sin() * 0.22 * (-t * decay * 1.8).exp();
        let c = (TAU * f * 3.01 * t).sin() * 0.08 * (-t * decay * 3.0).exp();
        (a + b + c) * attack
    }
}

fn tick() -> Vec<f32> {
    (0..len(0.05)).map(|i| (TAU * 1800.0 * t_of(i)).sin() * (-t_of(i) * 90.0).exp() * 0.18).collect()
}

fn sweep(from: f32, to: f32, seconds: f32, decay: f32, gain: f32) -> Vec<f32> {
    let mut ph = 0.0f32;
    (0..len(seconds))
        .map(|i| {
            let t = t_of(i);
            let f = from + (to - from) * (1.0 - (-t * 25.0).exp());
            ph += TAU * f / RATE as f32;
            ph.sin() * (-t * decay).exp() * (t * 600.0).min(1.0) * gain
        })
        .collect()
}

fn chime(f: f32) -> Vec<f32> {
    let b = bell(f, 1.2, 3.2);
    (0..len(1.2)).map(|i| b(t_of(i)) * 0.42).collect()
}

fn oops() -> Vec<f32> {
    let first = bell(392.0, 0.5, 7.0);
    let second = bell(330.0, 0.6, 6.0);
    (0..len(0.6)).map(|i| (first(t_of(i)) + second(t_of(i) - 0.14)) * 0.32).collect()
}

fn whoosh() -> Vec<f32> {
    let mut seed = 0x2545F491u32;
    let mut low = 0.0f32;
    (0..len(0.45))
        .map(|i| {
            let t = t_of(i);
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let noise = (seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
            let k = 0.05 + 0.25 * (t / 0.45);
            low += (noise - low) * k;
            let env = (t / 0.45 * std::f32::consts::PI).sin();
            low * env * 0.5
        })
        .collect()
}

fn tada() -> Vec<f32> {
    let notes = [(0.0, 523.25), (0.11, 659.25), (0.22, 783.99), (0.36, 1046.5), (0.36, 1318.51)];
    let bells: Vec<_> = notes.iter().map(|(at, f)| (*at, bell(*f, 1.4, 2.6))).collect();
    (0..len(1.8))
        .map(|i| {
            let t = t_of(i);
            bells.iter().filter(|(at, _)| t >= *at).map(|(at, b)| b(t - at)).sum::<f32>() * 0.26
        })
        .collect()
}

fn load(samples: &[f32]) -> Vec<Sound> {
    let mut pcm: Vec<i16> = samples.iter().map(|s| (s.clamp(-1.0, 1.0) * 32000.0) as i16).collect();
    let wave = Wave {
        frameCount: pcm.len() as u32,
        sampleRate: RATE,
        sampleSize: 16,
        channels: 1,
        data: pcm.as_mut_ptr() as _,
    };
    // raylib copies the samples into its own buffer.
    let first = unsafe { ffi::LoadSoundFromWave(wave) };
    let mut v = vec![first];
    for _ in 1..VOICES {
        v.push(unsafe { ffi::LoadSoundAlias(first) });
    }
    v
}

impl Sounds {
    pub fn new(on: bool) -> Sounds {
        let make = |s: &dyn Fn() -> Vec<f32>| if on { load(&s()) } else { Vec::new() };
        Sounds {
            on,
            tick: make(&tick),
            pop: make(&|| sweep(320.0, 980.0, 0.22, 16.0, 0.42)),
            boop: make(&|| sweep(620.0, 260.0, 0.2, 18.0, 0.36)),
            chimes: NOTES.iter().map(|f| make(&|| chime(*f))).collect(),
            oops: make(&oops),
            whoosh: make(&whoosh),
            tada: make(&tada),
            next: 0,
        }
    }

    pub fn play(&mut self, sfx: Sfx) {
        if !self.on {
            return;
        }
        self.next = (self.next + 1) % VOICES;
        let set = match sfx {
            Sfx::Tick => &self.tick,
            Sfx::Pop => &self.pop,
            Sfx::Boop => &self.boop,
            Sfx::Chime(i) => &self.chimes[i.min(NOTES.len() - 1)],
            Sfx::Oops => &self.oops,
            Sfx::Whoosh => &self.whoosh,
            Sfx::Tada => &self.tada,
        };
        if let Some(s) = set.get(self.next) {
            unsafe { ffi::PlaySound(*s) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesized_sounds_stay_in_range_and_are_audible() {
        let all = [tick(), sweep(320.0, 980.0, 0.22, 16.0, 0.42), chime(523.25), oops(), whoosh(), tada()];
        for s in all {
            assert!(!s.is_empty());
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak <= 1.0, "clipping: {peak}");
            assert!(peak > 0.05, "too quiet: {peak}");
        }
    }
}
