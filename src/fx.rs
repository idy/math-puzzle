//! Little celebrations: bursts of stars where something good happens and
//! confetti raining down when a level is won.

use crate::gfx::*;
use raylib_sys::Color;

struct Part {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    rot: f32,
    spin: f32,
    size: f32,
    color: Color,
    age: f32,
    life: f32,
    confetti: bool,
}

pub struct Fx {
    parts: Vec<Part>,
    seed: u32,
}

impl Fx {
    pub fn new() -> Fx {
        Fx { parts: Vec::new(), seed: 0x9E3779B9 }
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }

    pub fn burst(&mut self, x: f32, y: f32, color: Color) {
        for i in 0..12 {
            let a = i as f32 / 12.0 * std::f32::consts::TAU + self.rand() * 0.4;
            let speed = 90.0 + self.rand() * 110.0;
            let c = if i % 3 == 0 { SUN } else { color };
            let size = 4.0 + self.rand() * 4.0;
            let life = 0.55 + self.rand() * 0.3;
            self.parts.push(Part {
                x,
                y,
                vx: a.cos() * speed,
                vy: a.sin() * speed - 40.0,
                rot: 0.0,
                spin: 0.0,
                size,
                color: c,
                age: 0.0,
                life,
                confetti: false,
            });
        }
    }

    pub fn confetti(&mut self) {
        for i in 0..110 {
            let x = self.rand() * W;
            let y = -20.0 - self.rand() * 260.0;
            let vx = (self.rand() - 0.5) * 80.0;
            let vy = 90.0 + self.rand() * 120.0;
            let spin = (self.rand() - 0.5) * 720.0;
            let size = 5.0 + self.rand() * 5.0;
            let rot = self.rand() * 360.0;
            self.parts.push(Part {
                x,
                y,
                vx,
                vy,
                rot,
                spin,
                size,
                color: FRIENDS[i % FRIENDS.len()],
                age: 0.0,
                life: 4.5,
                confetti: true,
            });
        }
    }

    pub fn update(&mut self, dt: f32) {
        for p in &mut self.parts {
            p.age += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.rot += p.spin * dt;
            if p.confetti {
                p.vx += (p.age * 3.0 + p.size).sin() * 30.0 * dt;
            } else {
                p.vy += 260.0 * dt;
                p.vx *= 1.0 - 2.0 * dt;
            }
        }
        self.parts.retain(|p| p.age < p.life && p.y < H + 30.0);
    }

    pub fn draw(&self) {
        for p in &self.parts {
            let alpha = ((p.life - p.age) / 0.3).clamp(0.0, 1.0);
            if p.confetti {
                let wobble = (p.age * 9.0 + p.size).cos().abs().max(0.2);
                with_transform(p.x, p.y, p.rot, wobble, 1.0, || {
                    rounded(rect(-p.size / 2.0, -p.size * 0.35, p.size, p.size * 0.7), 1.5, fade(p.color, alpha));
                });
            } else {
                star(p.x, p.y, p.size * (1.0 - p.age / p.life * 0.5), fade(p.color, alpha));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particles_expire() {
        let mut fx = Fx::new();
        fx.burst(100.0, 100.0, CORAL);
        fx.confetti();
        assert!(!fx.parts.is_empty());
        for _ in 0..600 {
            fx.update(1.0 / 60.0);
        }
        assert!(fx.parts.is_empty());
    }
}
