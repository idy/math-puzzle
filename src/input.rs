//! Controls read through `gizlet-device-input` and turned into the presses and
//! repeating directions the screens read. Auto-repeat adapted from The Little
//! Prince (MIT, see `third_party/little-prince-LICENSE.txt`).
//!
//! Default keyboard mapping (from `gizlet-device-input`): arrows or WASD move;
//! Space, Enter or K is A; Backspace or J is B; I is X; U is Y; Q / E are
//! L1 / R1; O is Select; P is Start. Custom mappings come from
//! `GIZLET_INPUT_CONFIG`, and controller A/B swapping from `GIZLET_SWAP_AB`.

use gizlet_device_input::{self as device, Button, Frame, InputConfig, BUTTONS};

const DIRS: [Button; 4] = [Button::Up, Button::Down, Button::Left, Button::Right];
/// Left-stick threshold after `gizlet-device-input`'s dead zone (0.5 after the
/// default 0.2 dead zone matches the original 0.6 raw deflection).
const STICK: f32 = 0.5;

/// Menu auto-repeat for one direction: how long it has now been held, and
/// whether it repeats this frame. It repeats only while still held, first
/// after 0.38 s and then every 0.11 s.
fn repeat(held: f32, down: bool, dt: f32) -> (f32, bool) {
    const FIRST: f32 = 0.38;
    const EVERY: f32 = 0.11;
    if !down {
        return (0.0, false);
    }
    let now = held + dt;
    let fires = held >= FIRST && ((held - FIRST) / EVERY).floor() != ((now - FIRST) / EVERY).floor();
    (now, fires)
}

/// Whether the resolved controller mapping swaps A (east) and B (south).
/// Derived from `InputConfig` so file-based mappings take precedence over
/// `GIZLET_SWAP_AB` without reading the environment variable directly.
fn is_ab_swapped(config: &InputConfig) -> bool {
    let (Some(east), Some(south)) = (device::position_index("east"), device::position_index("south")) else {
        return false;
    };
    let a = &config.gamepad[Button::A as usize];
    let b = &config.gamepad[Button::B as usize];
    a.contains(&south) && !a.contains(&east) && b.contains(&east) && !b.contains(&south)
}

/// What the screens read each frame: a direction stepped (pressed or
/// repeating) and the buttons pressed this frame, after the A/B swap.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Input {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub a: bool,
    pub b: bool,
    pub x: bool,
    pub y: bool,
    pub l: bool,
    pub r: bool,
    pub start: bool,
    pub select: bool,
    /// Any button or direction at all, to skip animations.
    pub any: bool,
}

pub struct Controls {
    device: device::Input,
    down: [bool; BUTTONS],
    pressed: [bool; BUTTONS],
    held: [f32; 4],
    repeat: [bool; 4],
}

impl Default for Controls {
    fn default() -> Self {
        Self::with_device(device::Input::default())
    }
}

impl Controls {
    pub fn new() -> Controls {
        Controls::default()
    }

    fn with_device(device: device::Input) -> Controls {
        Controls { device, down: [false; BUTTONS], pressed: [false; BUTTONS], held: [0.0; 4], repeat: [false; 4] }
    }

    #[cfg(test)]
    fn with_config(config: InputConfig) -> Controls {
        Self::with_device(device::Input::new(config))
    }

    pub fn swap_ab(&self) -> bool {
        is_ab_swapped(&self.device.config)
    }

    pub fn poll(&mut self, dt: f32, time: f64) {
        let frame = self.device.read(time, false);
        self.apply(&frame, dt);
    }

    fn apply(&mut self, frame: &Frame, dt: f32) {
        let mut down = frame.mapped.buttons;
        let (x, y) = frame.mapped.sticks[0];
        if y < -STICK {
            down[Button::Up as usize] = true;
        }
        if y > STICK {
            down[Button::Down as usize] = true;
        }
        if x < -STICK {
            down[Button::Left as usize] = true;
        }
        if x > STICK {
            down[Button::Right as usize] = true;
        }
        let prev = self.down;
        self.down = down;
        for (i, slot) in self.pressed.iter_mut().enumerate() {
            *slot = frame.presses[i] || (down[i] && !prev[i]);
        }
        for (i, d) in DIRS.iter().enumerate() {
            let idx = *d as usize;
            let held = if frame.presses[idx] { 0.0 } else { self.held[i] };
            (self.held[i], self.repeat[i]) = repeat(held, down[idx], dt);
        }
    }

    fn pressed(&self, b: Button) -> bool {
        self.pressed[b as usize]
    }

    fn nav(&self, b: Button) -> bool {
        self.pressed(b) || DIRS.iter().position(|d| *d == b).is_some_and(|i| self.repeat[i])
    }

    pub fn input(&self) -> Input {
        let mut i = Input {
            up: self.nav(Button::Up),
            down: self.nav(Button::Down),
            left: self.nav(Button::Left),
            right: self.nav(Button::Right),
            a: self.pressed(Button::A),
            b: self.pressed(Button::B),
            x: self.pressed(Button::X),
            y: self.pressed(Button::Y),
            l: self.pressed(Button::L1),
            r: self.pressed(Button::R1),
            start: self.pressed(Button::Start),
            select: self.pressed(Button::Select),
            any: false,
        };
        i.any = i.up || i.down || i.left || i.right || i.a || i.b || i.x || i.y || i.l || i.r || i.start;
        i
    }
}

#[cfg(test)]
mod tests {
    use super::{repeat, Controls, Input};
    use gizlet_device_input::{self as device, InputConfig, Pad, Raw};

    fn step(controls: &mut Controls, raw: &Raw, presses: &Pad, dt: f32) -> Input {
        let frame = controls.device.resolve(raw, presses);
        controls.apply(&frame, dt);
        controls.input()
    }

    fn run(frames: usize) -> (usize, bool) {
        let (mut held, mut n) = (0.0, 0);
        for _ in 0..frames {
            let (h, fires) = repeat(held, true, 1.0 / 60.0);
            held = h;
            n += fires as usize;
        }
        (n, repeat(held, false, 1.0 / 60.0).1)
    }

    #[test]
    fn repeats_while_held_only() {
        assert_eq!(run(20).0, 0, "no repeat before 0.38 s");
        let (n, on_release) = run(60);
        assert!((5..=6).contains(&n), "about one repeat per 0.11 s after 0.38 s, got {n}");
        assert!(!on_release, "releasing a held direction must not step the cursor");
    }

    #[test]
    fn default_keyboard_uses_device_input_bindings_and_ignores_reserved_keys() {
        type Check = fn(&Input) -> bool;
        let cases: &[(&str, Check)] = &[
            ("ArrowUp", |i| i.up),
            ("KeyW", |i| i.up),
            ("ArrowDown", |i| i.down),
            ("KeyS", |i| i.down),
            ("ArrowLeft", |i| i.left),
            ("KeyA", |i| i.left),
            ("ArrowRight", |i| i.right),
            ("KeyD", |i| i.right),
            ("Space", |i| i.a),
            ("Enter", |i| i.a),
            ("KeyK", |i| i.a),
            ("Backspace", |i| i.b),
            ("KeyJ", |i| i.b),
            ("KeyI", |i| i.x),
            ("KeyU", |i| i.y),
            ("KeyQ", |i| i.l),
            ("KeyE", |i| i.r),
            ("KeyO", |i| i.select),
            ("KeyP", |i| i.start),
        ];
        for &(key, check) in cases {
            let mut controls = Controls::with_config(InputConfig::default());
            let mut raw = Raw::default();
            raw.set_key(key);
            let input = step(&mut controls, &raw, &Pad::default(), 1.0 / 60.0);
            assert!(check(&input), "expected {key} to trigger its button: {input:?}");
        }

        // Escape, Tab, modifiers, F-keys and legacy KeyL must not trigger anything.
        let mut controls = Controls::with_config(InputConfig::default());
        let mut raw = Raw::default();
        for key in ["Escape", "Tab", "KeyL", "F1", "ShiftLeft", "ControlLeft", "AltLeft", "MetaLeft"] {
            raw.set_key(key);
        }
        assert_eq!(step(&mut controls, &raw, &Pad::default(), 1.0 / 60.0), Input::default());
    }

    #[test]
    fn custom_config_rebinds_keys_and_drops_reserved_keys() {
        let config = InputConfig::parse(
            r#"{
                "version": 1,
                "keyboard": {
                    "r1": ["KeyL"],
                    "b": ["Escape"],
                    "select": ["Tab", "KeyM"]
                }
            }"#,
        )
        .unwrap();
        let mut controls = Controls::with_config(config);

        let mut raw = Raw::default();
        raw.set_key("KeyL");
        assert!(step(&mut controls, &raw, &Pad::default(), 1.0 / 60.0).r);

        // Reserved-only binding for B falls back to default (Backspace / J); Escape stays unbound.
        let mut raw = Raw::default();
        raw.set_key("Escape");
        assert!(!step(&mut controls, &raw, &Pad::default(), 1.0 / 60.0).b);
        let mut raw = Raw::default();
        raw.set_key("KeyJ");
        assert!(step(&mut controls, &raw, &Pad::default(), 1.0 / 60.0).b);

        // Tab is dropped from Select, leaving KeyM.
        let mut raw = Raw::default();
        raw.set_key("Tab");
        assert!(!step(&mut controls, &raw, &Pad::default(), 1.0 / 60.0).select);
        let mut raw = Raw::default();
        raw.set_key("KeyM");
        assert!(step(&mut controls, &raw, &Pad::default(), 1.0 / 60.0).select);
    }

    #[test]
    fn swap_ab_follows_resolved_config_and_respects_file_precedence() {
        let east = device::position_index("east").unwrap();
        let south = device::position_index("south").unwrap();

        let mut default = Controls::with_config(InputConfig::default());
        assert!(!default.swap_ab());
        let mut pad = Pad::default();
        pad.buttons[east] = true;
        assert!(step(&mut default, &Raw { keys: 0, pads: vec![pad] }, &Pad::default(), 1.0 / 60.0).a);

        // Simulated GIZLET_SWAP_AB=1 on default config swaps controller east/south but leaves keyboard alone.
        let mut swapped_cfg = InputConfig::default();
        swapped_cfg.swap_ab(true);
        let mut swapped = Controls::with_config(swapped_cfg);
        assert!(swapped.swap_ab());
        let mut pad = Pad::default();
        pad.buttons[south] = true;
        let input = step(&mut swapped, &Raw { keys: 0, pads: vec![pad] }, &Pad::default(), 1.0 / 60.0);
        assert!(input.a && !input.b);
        step(&mut swapped, &Raw::default(), &Pad::default(), 1.0 / 60.0);
        let mut raw = Raw::default();
        raw.set_key("KeyK");
        let input = step(&mut swapped, &raw, &Pad::default(), 1.0 / 60.0);
        assert!(input.a && !input.b);
        step(&mut swapped, &Raw::default(), &Pad::default(), 1.0 / 60.0);
        let mut raw = Raw::default();
        raw.set_key("KeyJ");
        let input = step(&mut swapped, &raw, &Pad::default(), 1.0 / 60.0);
        assert!(input.b && !input.a);

        // File-based config ignores GIZLET_SWAP_AB unless the file itself swaps A and B.
        let mut file_default = InputConfig::parse(r#"{"version": 1}"#).unwrap();
        file_default.swap_ab(true);
        assert!(!Controls::with_config(file_default).swap_ab());

        let file_swapped = InputConfig::parse(r#"{"version": 1, "gamepad": {"a": ["south"], "b": ["east"]}}"#).unwrap();
        assert!(Controls::with_config(file_swapped).swap_ab());
    }

    #[test]
    fn quick_taps_and_represses_are_not_lost() {
        let east = device::position_index("east").unwrap();
        let dpad_right = device::position_index("dpad_right").unwrap();
        let mut controls = Controls::with_config(InputConfig::default());

        let mut tap_a = Pad::default();
        tap_a.buttons[east] = true;
        assert!(step(&mut controls, &Raw::default(), &tap_a, 1.0 / 60.0).a);
        assert!(step(&mut controls, &Raw::default(), &tap_a, 1.0 / 60.0).a);
        assert!(!step(&mut controls, &Raw::default(), &Pad::default(), 1.0 / 60.0).a);

        // Holding right and re-pressing between frames fires immediately and restarts repeat delay.
        let mut held_right = Pad::default();
        held_right.buttons[dpad_right] = true;
        let raw_right = Raw { keys: 0, pads: vec![held_right] };
        assert!(step(&mut controls, &raw_right, &held_right, 0.1).right);
        for _ in 0..3 {
            step(&mut controls, &raw_right, &Pad::default(), 0.1);
        }
        assert!(step(&mut controls, &raw_right, &held_right, 0.1).right);
        assert!(!step(&mut controls, &raw_right, &Pad::default(), 0.1).right);
    }

    #[test]
    fn left_stick_respects_configured_deadzone_and_keeps_active_controller() {
        let idle = Pad::default();
        let mut pushed = Pad::default();
        pushed.axes[0] = 0.7;

        let mut controls = Controls::with_config(InputConfig::default());
        assert!(step(&mut controls, &Raw { keys: 0, pads: vec![idle, pushed] }, &Pad::default(), 1.0 / 60.0).right);

        // Raising the left-stick deadzone to 0.7 suppresses a 0.7 deflection, while 0.9 still moves.
        let high_dz = InputConfig::parse(r#"{"version": 1, "sticks": {"left": {"deadzone": 0.7}}}"#).unwrap();
        let mut controls = Controls::with_config(high_dz);
        assert!(!step(&mut controls, &Raw { keys: 0, pads: vec![pushed] }, &Pad::default(), 1.0 / 60.0).right);
        pushed.axes[0] = 0.9;
        assert!(step(&mut controls, &Raw { keys: 0, pads: vec![pushed] }, &Pad::default(), 1.0 / 60.0).right);
    }
}
