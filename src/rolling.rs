//! Rolling Block, inspired by the rolling-block mazes in Ed Pegg Jr.'s
//! "Math Games: Multi-state Mazes" on MathPuzzle.com.
//!
//! A 1×1×2 block tips over its edges across a floating board: standing up,
//! lying along x, lying along y. Every cell under it must be a tile, and it
//! must stand upright on the hole to drop in. The board and the block are
//! real 3D, drawn into an offscreen target before the frame begins (see the
//! knowledge base's raylib performance notes): the tiles as one static mesh,
//! the block as 36 vertices a frame.

use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{fill, tr, Lang, T};
use crate::input::Input;
use crate::sound::Sfx;
use crate::ui::{self, Btn, Ctx, Theme};
use raylib_sys::{self as ffi, Camera3D, Color, Rectangle, Vector3};
use std::collections::{HashMap, VecDeque};

pub const ID: &str = "rolling";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pose {
    Up,
    /// Lying left to right, over (x, y) and (x + 1, y).
    AlongX,
    /// Lying top to bottom, over (x, y) and (x, y + 1).
    AlongY,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Block {
    pub x: i32,
    pub y: i32,
    pub pose: Pose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Right,
    Left,
    Down,
    Up,
}

const DIRS: [Dir; 4] = [Dir::Right, Dir::Left, Dir::Down, Dir::Up];

impl Dir {
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Right => (1, 0),
            Dir::Left => (-1, 0),
            Dir::Down => (0, 1),
            Dir::Up => (0, -1),
        }
    }

    fn letter(self) -> char {
        match self {
            Dir::Right => 'R',
            Dir::Left => 'L',
            Dir::Down => 'D',
            Dir::Up => 'U',
        }
    }
}

impl Block {
    pub fn cells(self) -> Vec<(i32, i32)> {
        match self.pose {
            Pose::Up => vec![(self.x, self.y)],
            Pose::AlongX => vec![(self.x, self.y), (self.x + 1, self.y)],
            Pose::AlongY => vec![(self.x, self.y), (self.x, self.y + 1)],
        }
    }

    /// Where the block lands after tipping over in `d`.
    pub fn roll(self, d: Dir) -> Block {
        let Block { x, y, pose } = self;
        let (dx, dy) = d.delta();
        let at = |x, y, pose| Block { x, y, pose };
        match (pose, d) {
            (Pose::Up, Dir::Right) => at(x + 1, y, Pose::AlongX),
            (Pose::Up, Dir::Left) => at(x - 2, y, Pose::AlongX),
            (Pose::Up, Dir::Down) => at(x, y + 1, Pose::AlongY),
            (Pose::Up, Dir::Up) => at(x, y - 2, Pose::AlongY),
            (Pose::AlongX, Dir::Right) => at(x + 2, y, Pose::Up),
            (Pose::AlongX, Dir::Left) => at(x - 1, y, Pose::Up),
            (Pose::AlongX, _) => at(x, y + dy, Pose::AlongX),
            (Pose::AlongY, Dir::Down) => at(x, y + 2, Pose::Up),
            (Pose::AlongY, Dir::Up) => at(x, y - 1, Pose::Up),
            (Pose::AlongY, _) => at(x + dx, y, Pose::AlongY),
        }
    }

    /// The block's extent in the world: its low corner and its size.
    fn bounds(self) -> ([f32; 3], [f32; 3]) {
        let size = match self.pose {
            Pose::Up => [1.0, 2.0, 1.0],
            Pose::AlongX => [2.0, 1.0, 1.0],
            Pose::AlongY => [1.0, 1.0, 2.0],
        };
        ([self.x as f32, 0.0, self.y as f32], size)
    }
}

pub struct Board {
    pub w: i32,
    pub h: i32,
    tiles: Vec<bool>,
    pub start: Block,
    pub goal: (i32, i32),
}

impl Board {
    /// `o` a tile, `S` the start (a tile, standing), `G` the hole, `.` air.
    pub fn parse(rows: &[&str]) -> Board {
        let (w, h) = (rows[0].len() as i32, rows.len() as i32);
        let mut board = Board {
            w,
            h,
            tiles: vec![false; (w * h) as usize],
            start: Block { x: 0, y: 0, pose: Pose::Up },
            goal: (0, 0),
        };
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.bytes().enumerate() {
                let (x, y) = (x as i32, y as i32);
                board.tiles[(y * w + x) as usize] = c != b'.';
                if c == b'S' {
                    board.start = Block { x, y, pose: Pose::Up };
                }
                if c == b'G' {
                    board.goal = (x, y);
                }
            }
        }
        board
    }

    pub fn tile(&self, (x, y): (i32, i32)) -> bool {
        (0..self.w).contains(&x) && (0..self.h).contains(&y) && self.tiles[(y * self.w + x) as usize]
    }

    pub fn holds(&self, b: Block) -> bool {
        b.cells().into_iter().all(|c| self.tile(c))
    }

    pub fn solved(&self, b: Block) -> bool {
        b.pose == Pose::Up && (b.x, b.y) == self.goal
    }

    /// Breadth-first from `from`: the fewest moves to drop in, how many
    /// shortest ways there are, and the first move of one of them.
    pub fn solve(&self, from: Block) -> Option<(usize, usize, Dir)> {
        let mut seen: HashMap<Block, (usize, usize, Option<Dir>)> = HashMap::new();
        seen.insert(from, (0, 1, None));
        let mut queue = VecDeque::from([from]);
        while let Some(b) = queue.pop_front() {
            if self.solved(b) {
                continue;
            }
            let (d, ways, first) = seen[&b];
            for dir in DIRS {
                let next = b.roll(dir);
                if !self.holds(next) {
                    continue;
                }
                match seen.get_mut(&next) {
                    None => {
                        seen.insert(next, (d + 1, ways, first.or(Some(dir))));
                        queue.push_back(next);
                    }
                    Some(entry) if entry.0 == d + 1 => entry.1 += ways,
                    Some(_) => {}
                }
            }
        }
        let goal = Block { x: self.goal.0, y: self.goal.1, pose: Pose::Up };
        seen.get(&goal).and_then(|&(d, ways, first)| first.map(|f| (d, ways, f)))
    }

    /// One shortest way from `from`, as letters R L D U.
    pub fn path(&self, from: Block) -> String {
        let mut b = from;
        let mut out = String::new();
        while let Some((_, _, dir)) = self.solve(b) {
            out.push(dir.letter());
            b = b.roll(dir);
        }
        out
    }
}

pub struct Level {
    pub name: T,
    pub rules: T,
    pub win: T,
    pub theme: Theme,
    pub board: &'static [&'static str],
    /// The fewest moves; the tests check it by breadth-first search.
    pub best: usize,
}

pub const LEVELS: [Level; 6] = [
    Level {
        name: T::Roll1,
        rules: T::Roll1Rules,
        win: T::Roll1Win,
        theme: Theme::Play,
        board: &["oooooo", "SooGoo", "oooooo"],
        best: 2,
    },
    Level {
        name: T::Roll2,
        rules: T::Roll2Rules,
        win: T::Roll2Win,
        theme: Theme::Play,
        board: &["Sooo.", "ooooo", "ooooo", "..ooG"],
        best: 5,
    },
    Level {
        name: T::Roll3,
        rules: T::Roll3Rules,
        win: T::Roll3Win,
        theme: Theme::Play,
        board: &["oooooo", "oG.ooo", "oooSoo", "oooooo"],
        best: 7,
    },
    Level {
        name: T::Roll4,
        rules: T::Roll4Rules,
        win: T::Roll4Win,
        theme: Theme::Studio,
        board: &["ooS...oGo", "ooo...ooo", "ooooooooo", "ooo...ooo", "ooo...ooo"],
        best: 12,
    },
    Level {
        name: T::Roll5,
        rules: T::Roll5Rules,
        win: T::Roll5Win,
        theme: Theme::Expert,
        board: &[".o.G....o.", ".o.ooooooo", ".oooooooo.", "ooo..ooo..", "oSo.oooo..", "oo.oooooo.", "oo.oooo..."],
        best: 19,
    },
    Level {
        name: T::Roll6,
        rules: T::Roll6Rules,
        win: T::Roll6Win,
        theme: Theme::Expert,
        board: &[".oooooooo.", ".oo.Goooo.", ".o...oo...", ".ooSo.oooo", "ooo...oo..", "oooooooooo", "o.oooooooo"],
        best: 29,
    },
];

/// Seconds for one roll, for a refused roll's wobble, and for the drop.
const ROLL: f32 = 0.18;
const BUMP: f32 = 0.3;
const FALL: f32 = 0.9;
/// How thick the floating tiles are.
const THICK: f32 = 0.35;

struct Roll {
    from: Block,
    dir: Dir,
    t: f32,
    legal: bool,
}

/// The offscreen target, the board's mesh and its material.
struct Gpu {
    target: ffi::RenderTexture2D,
    size: (i32, i32),
    board: BoardMesh,
    material: ffi::Material,
}

impl Drop for Gpu {
    fn drop(&mut self) {
        // raylib frees the mesh's arrays on unload, but Rust owns them.
        let mut mesh = self.board.mesh;
        mesh.vertices = std::ptr::null_mut();
        mesh.texcoords = std::ptr::null_mut();
        mesh.colors = std::ptr::null_mut();
        mesh.indices = std::ptr::null_mut();
        unsafe {
            ffi::UnloadRenderTexture(self.target);
            ffi::UnloadMesh(mesh);
            ffi::UnloadMaterial(self.material);
        }
    }
}

pub struct Scene {
    pub level: usize,
    board: Board,
    block: Block,
    history: Vec<Block>,
    roll: Option<Roll>,
    queued: Option<Dir>,
    falling: Option<f32>,
    dust: Option<f32>,
    hint: Option<Dir>,
    won: bool,
    time: f32,
    gpu: Option<Gpu>,
}

impl Scene {
    pub fn new(level: usize) -> Scene {
        let board = Board::parse(LEVELS[level].board);
        let block = board.start;
        Scene {
            level,
            board,
            block,
            history: Vec::new(),
            roll: None,
            queued: None,
            falling: None,
            dust: None,
            hint: None,
            won: false,
            time: 0.0,
            gpu: None,
        }
    }

    fn l(&self) -> &'static Level {
        &LEVELS[self.level]
    }

    pub fn steps(&self) -> usize {
        self.history.len()
    }

    fn start_roll(&mut self, dir: Dir, out: &mut Vec<Event>) {
        let legal = self.board.holds(self.block.roll(dir));
        self.roll = Some(Roll { from: self.block, dir, t: 0.0, legal });
        self.hint = None;
        out.push(Event::Sfx(if legal { Sfx::Tick } else { Sfx::Oops }));
    }

    pub fn update(&mut self, lang: Lang, input: &Input, dt: f32, out: &mut Vec<Event>) {
        self.time += dt;
        if let Some(t) = &mut self.dust {
            *t += dt;
            if *t > 0.4 {
                self.dust = None;
            }
        }
        if let Some(t) = &mut self.falling {
            *t += dt;
            if *t >= FALL && !self.won {
                self.won = true;
                let done =
                    fill(tr(lang, T::RollDone), &[("k", self.steps().to_string()), ("n", self.l().best.to_string())]);
                out.push(Event::Won(format!("{done}{}", tr(lang, self.l().win))));
            }
            return;
        }
        let pressed =
            [(input.right, Dir::Right), (input.left, Dir::Left), (input.down, Dir::Down), (input.up, Dir::Up)]
                .into_iter()
                .find(|p| p.0)
                .map(|p| p.1);
        if let Some(roll) = &mut self.roll {
            roll.t += dt;
            if pressed.is_some() {
                self.queued = pressed;
            }
            let (legal, done) = (roll.legal, roll.t >= if roll.legal { ROLL } else { BUMP });
            if done {
                let roll = self.roll.take().expect("rolling");
                if legal {
                    self.history.push(roll.from);
                    self.block = roll.from.roll(roll.dir);
                    self.dust = Some(0.0);
                    out.push(Event::Sfx(Sfx::Pop));
                    if self.board.solved(self.block) {
                        self.falling = Some(0.0);
                        self.queued = None;
                        out.push(Event::Sfx(Sfx::Whoosh));
                        return;
                    }
                }
                if let Some(dir) = self.queued.take() {
                    self.start_roll(dir, out);
                }
            }
            return;
        }
        if let Some(dir) = pressed {
            self.start_roll(dir, out);
        } else if input.l {
            if let Some(before) = self.history.pop() {
                self.block = before;
                self.hint = None;
                out.push(Event::Sfx(Sfx::Boop));
            }
        } else if input.x {
            self.hint = self.board.solve(self.block).map(|s| s.2);
            out.push(Event::Sfx(Sfx::Chime(4)));
        }
    }

    fn camera(&self) -> Camera3D {
        let (w, h) = (self.board.w as f32, self.board.h as f32);
        let target = Vector3 { x: w / 2.0 - 0.2, y: 0.4, z: h / 2.0 - 0.6 };
        Camera3D {
            position: Vector3 { x: target.x - 4.0, y: target.y + 10.0, z: target.z + 8.0 },
            target,
            up: Vector3 { x: 0.0, y: 1.0, z: 0.0 },
            fovy: (w * 0.86).max(h * 1.3) + 3.4,
            projection: ffi::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
        }
    }

    fn palette(&self) -> Palette {
        match self.l().theme {
            Theme::Play => Palette {
                sky: (rgb(0xFFE9D6), rgb(0xF7C9A8)),
                tile: rgb(0xFFF7EA),
                seam: rgb(0xE9D2B4),
                block: rgb(0xE08A4E),
                hole: rgb(0x6B4A3A),
                goal: CORAL,
            },
            Theme::Studio => Palette {
                sky: (rgb(0xE9EFEB), rgb(0xC9D5CF)),
                tile: rgb(0xF4F6F5),
                seam: rgb(0xC5CFCA),
                block: rgb(0x3E9C84),
                hole: rgb(0x34443F),
                goal: rgb(0xF08A3C),
            },
            Theme::Expert => Palette {
                sky: (rgb(0x16233A), rgb(0x0A111C)),
                tile: rgb(0x2B3D55),
                seam: rgb(0x8DE6CF),
                block: rgb(0xFFC94A),
                hole: rgb(0x05080D),
                goal: CORAL,
            },
        }
    }

    /// Draws the board and block into the offscreen target. Call before
    /// `BeginDrawing`, with the canvas zoom; the handheld renders at most
    /// 640×480.
    pub fn render(&mut self, zoom: f32, handheld: bool) {
        if unsafe { !ffi::IsWindowReady() } {
            return;
        }
        let cap = if handheld { 640 } else { 1280 };
        let width = (((W * zoom) as i32) / 16 * 16).clamp(320, cap);
        let size = (width, width * 3 / 4);
        if self.gpu.as_ref().is_some_and(|g| g.size != size) {
            self.gpu = None;
        }
        if self.gpu.is_none() {
            self.gpu = Some(self.load(size));
        }
        let palette = self.palette();
        let camera = self.camera();
        let Some(gpu) = &self.gpu else { return };
        unsafe {
            ffi::BeginTextureMode(gpu.target);
            ffi::ClearBackground(palette.sky.1);
            ffi::DrawRectangleGradientV(0, 0, size.0, size.1, palette.sky.0, palette.sky.1);
            ffi::BeginMode3D(camera);
            ffi::rlDisableBackfaceCulling();
            ffi::DrawMesh(gpu.board.mesh, gpu.material, identity());
            self.draw_block(&palette);
            ffi::rlDrawRenderBatchActive();
            ffi::rlEnableBackfaceCulling();
            ffi::EndMode3D();
            ffi::EndTextureMode();
        }
    }

    fn load(&self, size: (i32, i32)) -> Gpu {
        let mut board = board_mesh(&self.board, &self.palette(), self.l().theme == Theme::Expert);
        unsafe {
            let target = ffi::LoadRenderTexture(size.0, size.1);
            ffi::SetTextureFilter(target.texture, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            // The arrays stay alive (and the pointers set) with the mesh:
            // DrawMesh looks at `indices` to choose indexed drawing.
            ffi::UploadMesh(&mut board.mesh, false);
            Gpu { target, size, board, material: ffi::LoadMaterialDefault() }
        }
    }

    /// The block's eight corners and how much it has turned, mid-roll.
    fn block_shape(&self) -> ([[f32; 3]; 8], f32) {
        let (block, turn, dir) = match &self.roll {
            Some(r) if r.legal => (r.from, ease_in_out(r.t / ROLL) * 90.0, Some(r.dir)),
            Some(r) => (r.from, (r.t / BUMP * std::f32::consts::PI).sin() * 24.0, Some(r.dir)),
            None => (self.block, 0.0, None),
        };
        let (lo, size) = block.bounds();
        let drop = self.falling.map_or(0.0, |t| (t / FALL).powi(2) * 4.5);
        let mut corners = [[0.0f32; 3]; 8];
        for (k, c) in corners.iter_mut().enumerate() {
            *c = [
                lo[0] + if k & 1 != 0 { size[0] } else { 0.0 },
                lo[1] + if k & 2 != 0 { size[1] } else { 0.0 } - drop,
                lo[2] + if k & 4 != 0 { size[2] } else { 0.0 },
            ];
        }
        if let Some(dir) = dir {
            let (sin, cos) = turn.to_radians().sin_cos();
            // Tip about the bottom edge on the side it rolls towards.
            for c in corners.iter_mut() {
                let (mut x, mut y, mut z) = (c[0], c[1], c[2]);
                match dir {
                    Dir::Right | Dir::Left => {
                        let pivot = if dir == Dir::Right { lo[0] + size[0] } else { lo[0] };
                        let s = if dir == Dir::Right { sin } else { -sin };
                        let (px, py) = (x - pivot, y);
                        x = pivot + px * cos + py * s;
                        y = -px * s + py * cos;
                    }
                    Dir::Down | Dir::Up => {
                        let pivot = if dir == Dir::Down { lo[2] + size[2] } else { lo[2] };
                        let s = if dir == Dir::Down { sin } else { -sin };
                        let (pz, py) = (z - pivot, y);
                        z = pivot + pz * cos + py * s;
                        y = -pz * s + py * cos;
                    }
                }
                *c = [x, y, z];
            }
        }
        (corners, turn)
    }

    unsafe fn draw_block(&self, palette: &Palette) {
        let (c, _) = self.block_shape();
        // Faces as corner indices, counter-clockwise from outside.
        const FACES: [[usize; 4]; 6] =
            [[2, 6, 7, 3], [0, 1, 5, 4], [4, 5, 7, 6], [0, 2, 3, 1], [1, 3, 7, 5], [0, 4, 6, 2]];
        unsafe {
            if self.falling.is_none() {
                // A soft shadow under the block.
                let cells = self.roll.as_ref().map_or(self.block, |r| r.from).cells();
                ffi::rlBegin(ffi::RL_TRIANGLES as i32);
                ffi::rlColor4ub(0, 0, 0, 40);
                for (x, y) in cells {
                    let (x0, z0, x1, z1) = (x as f32 + 0.06, y as f32 + 0.06, x as f32 + 0.94, y as f32 + 0.94);
                    for p in [(x0, z0), (x0, z1), (x1, z1), (x0, z0), (x1, z1), (x1, z0)] {
                        ffi::rlVertex3f(p.0, 0.006, p.1);
                    }
                }
                ffi::rlEnd();
            }
            ffi::rlBegin(ffi::RL_TRIANGLES as i32);
            for face in FACES {
                let [a, b, d, e] = face.map(|i| c[i]);
                let n = normal(a, b, d);
                let shade = (0.45 + 0.55 * n[1] + 0.35 * n[2] - 0.21 * n[0]).clamp(0.3, 1.0);
                let col = mix(INK, palette.block, shade);
                ffi::rlColor4ub(col.r, col.g, col.b, 255);
                for p in [a, b, d, a, d, e] {
                    ffi::rlVertex3f(p[0], p[1], p[2]);
                }
            }
            ffi::rlEnd();
            if let Some(t) = self.dust {
                let k = t / 0.4;
                let alpha = ((1.0 - k) * 150.0) as u8;
                ffi::rlBegin(ffi::RL_TRIANGLES as i32);
                ffi::rlColor4ub(255, 255, 255, alpha);
                for (x, y) in self.block.cells() {
                    for (dx, dz) in [(-0.1, -0.1), (1.1, -0.1), (-0.1, 1.1), (1.1, 1.1)] {
                        let (cx, cz) =
                            (x as f32 + 0.5 + (dx - 0.5) * (1.0 + k), y as f32 + 0.5 + (dz - 0.5) * (1.0 + k));
                        let s = 0.08 + 0.06 * k;
                        for p in [
                            (cx - s, cz - s),
                            (cx - s, cz + s),
                            (cx + s, cz + s),
                            (cx - s, cz - s),
                            (cx + s, cz + s),
                            (cx + s, cz - s),
                        ] {
                            ffi::rlVertex3f(p.0, 0.03 + k * 0.2, p.1);
                        }
                    }
                }
                ffi::rlEnd();
            }
        }
    }

    /// Where a world point lands on the canvas.
    fn on_canvas(&self, p: Vector3) -> (f32, f32) {
        let (w, h) = self.gpu.as_ref().map_or((640, 480), |g| g.size);
        let s = unsafe { ffi::GetWorldToScreenEx(p, self.camera(), w, h) };
        (s.x * W / w as f32, s.y * H / h as f32)
    }

    pub fn draw(&self, ctx: &Ctx) {
        let theme = ctx.theme;
        let l = self.l();
        match &self.gpu {
            Some(gpu) => unsafe {
                let (w, h) = (gpu.size.0 as f32, gpu.size.1 as f32);
                ffi::DrawTexturePro(
                    gpu.target.texture,
                    Rectangle { x: 0.0, y: 0.0, width: w, height: -h },
                    rect(0.0, 0.0, W, H),
                    v(0.0, 0.0),
                    0.0,
                    PAPER,
                );
            },
            None => gradient(rect(0.0, 0.0, W, H), self.palette().sky.0, self.palette().sky.1),
        }
        let note = fill(ctx.t(T::RollSteps), &[("k", self.steps().to_string())]);
        ui::header(ctx, ctx.t(l.name), MINT, Some(&note));
        ui::bubble(ctx, ctx.t(l.rules), 64.0, MINT);
        if let (Some(dir), Some(_)) = (self.hint, &self.gpu) {
            let (lo, size) = self.block.bounds();
            let centre = Vector3 { x: lo[0] + size[0] / 2.0, y: 0.15, z: lo[2] + size[2] / 2.0 };
            let (dx, dz) = dir.delta();
            let reach = match (self.block.pose, dir) {
                (Pose::AlongX, Dir::Left | Dir::Right) | (Pose::AlongY, Dir::Up | Dir::Down) => 1.6,
                _ => 1.1,
            };
            let tip = Vector3 { x: centre.x + dx as f32 * reach, y: 0.15, z: centre.z + dz as f32 * reach };
            let (a, b) = (self.on_canvas(centre), self.on_canvas(tip));
            let pulse = 0.75 + (ctx.time * 6.0).sin() * 0.25;
            let len = (b.0 - a.0).hypot(b.1 - a.1).max(1.0);
            let (ux, uy) = ((b.0 - a.0) / len, (b.1 - a.1) / len);
            let from = (a.0 + ux * len * 0.3, a.1 + uy * len * 0.3);
            stroke(from.0, from.1, b.0 - ux * 14.0, b.1 - uy * 14.0, 8.0, fade(CORAL, pulse));
            triangle(
                v(b.0 + ux * 4.0, b.1 + uy * 4.0),
                v(b.0 - ux * 20.0 - uy * 13.0, b.1 - uy * 20.0 + ux * 13.0),
                v(b.0 - ux * 20.0 + uy * 13.0, b.1 - uy * 20.0 - ux * 13.0),
                fade(CORAL, pulse),
            );
        }
        let _ = theme;
        ui::hints(
            ctx,
            &[
                (Btn::Dpad, ctx.t(T::RollMove)),
                (Btn::L, ctx.t(T::RollUndo)),
                (Btn::X, ctx.t(T::HintHint)),
                (Btn::Y, ctx.t(T::HintSource)),
                (Btn::B, ctx.t(T::HintMenu)),
            ],
        );
    }

    /// Plays moves given as letters, for screenshots: each roll completes.
    pub fn script(&mut self, moves: &str) {
        let mut out = Vec::new();
        for m in moves.chars() {
            let dir = match m {
                'R' => Dir::Right,
                'L' => Dir::Left,
                'D' => Dir::Down,
                _ => Dir::Up,
            };
            self.start_roll(dir, &mut out);
            if let Some(r) = self.roll.take() {
                if r.legal {
                    self.history.push(r.from);
                    self.block = r.from.roll(r.dir);
                }
            }
        }
    }
}

struct Palette {
    sky: (Color, Color),
    tile: Color,
    seam: Color,
    block: Color,
    hole: Color,
    /// The rim around the hole.
    goal: Color,
}

fn identity() -> ffi::Matrix {
    ffi::Matrix {
        m0: 1.0,
        m4: 0.0,
        m8: 0.0,
        m12: 0.0,
        m1: 0.0,
        m5: 1.0,
        m9: 0.0,
        m13: 0.0,
        m2: 0.0,
        m6: 0.0,
        m10: 1.0,
        m14: 0.0,
        m3: 0.0,
        m7: 0.0,
        m11: 0.0,
        m15: 1.0,
    }
}

fn normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let (u, w) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
    let n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
    [n[0] / len, n[1] / len, n[2] / len]
}

/// The board's mesh and the arrays it points into, kept for its lifetime.
struct BoardMesh {
    mesh: ffi::Mesh,
    _vertices: Vec<f32>,
    _texcoords: Vec<f32>,
    _colors: Vec<u8>,
    _indices: Vec<u16>,
}

/// Every tile as its top (a rim around the hole) and the sides that face the
/// camera, with light baked into the colours.
fn board_mesh(board: &Board, palette: &Palette, glow: bool) -> BoardMesh {
    let mut vertices: Vec<f32> = Vec::new();
    let mut colors: Vec<u8> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();
    let mut quad = |corners: [[f32; 3]; 4], c: Color| {
        let base = (vertices.len() / 3) as u16;
        for p in corners {
            vertices.extend_from_slice(&p);
            colors.extend_from_slice(&[c.r, c.g, c.b, 255]);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };
    let shade = |c: Color, k: f32| mix(INK, c, k);
    for y in 0..board.h {
        for x in 0..board.w {
            if !board.tile((x, y)) {
                continue;
            }
            let (x0, z0, x1, z1) = (x as f32, y as f32, x as f32 + 1.0, y as f32 + 1.0);
            let top = |a: f32, b: f32, c: f32, d: f32| [[a, 0.0, b], [a, 0.0, d], [c, 0.0, d], [c, 0.0, b]];
            if (x, y) == board.goal {
                let r = 0.16;
                quad(top(x0, z0, x1, z0 + r), palette.goal);
                quad(top(x0, z1 - r, x1, z1), palette.goal);
                quad(top(x0, z0 + r, x0 + r, z1 - r), palette.goal);
                quad(top(x1 - r, z0 + r, x1, z1 - r), palette.goal);
                // The far and right walls inside the hole.
                let (hx0, hz0, hx1) = (x0 + r, z0 + r, x1 - r);
                quad([[hx0, 0.0, hz0], [hx1, 0.0, hz0], [hx1, -THICK, hz0], [hx0, -THICK, hz0]], palette.hole);
                quad(
                    [[hx1, 0.0, hz0], [hx1, 0.0, z1 - r], [hx1, -THICK, z1 - r], [hx1, -THICK, hz0]],
                    shade(palette.hole, 0.8),
                );
            } else {
                quad(top(x0, z0, x1, z1), palette.tile);
            }
            // Seams between the tiles, so the cells can be counted.
            let s = if glow { 0.035 } else { 0.025 };
            let seam = palette.seam;
            quad([[x0, 0.002, z0], [x0, 0.002, z0 + s], [x1, 0.002, z0 + s], [x1, 0.002, z0]], seam);
            quad([[x0, 0.002, z0], [x0, 0.002, z1], [x0 + s, 0.002, z1], [x0 + s, 0.002, z0]], seam);
            if glow {
                quad([[x0, 0.002, z1 - s], [x0, 0.002, z1], [x1, 0.002, z1], [x1, 0.002, z1 - s]], seam);
                quad([[x1 - s, 0.002, z0], [x1 - s, 0.002, z1], [x1, 0.002, z1], [x1, 0.002, z0]], seam);
            }
            if !board.tile((x, y + 1)) {
                quad([[x0, 0.0, z1], [x1, 0.0, z1], [x1, -THICK, z1], [x0, -THICK, z1]], shade(palette.tile, 0.78));
            }
            if !board.tile((x - 1, y)) {
                quad([[x0, 0.0, z0], [x0, 0.0, z1], [x0, -THICK, z1], [x0, -THICK, z0]], shade(palette.tile, 0.64));
            }
        }
    }
    let mut texcoords = vec![0.0f32; vertices.len() / 3 * 2];
    let mut mesh: ffi::Mesh = unsafe { std::mem::zeroed() };
    mesh.vertexCount = (vertices.len() / 3) as i32;
    mesh.triangleCount = (indices.len() / 3) as i32;
    mesh.vertices = vertices.as_mut_ptr();
    mesh.texcoords = texcoords.as_mut_ptr();
    mesh.colors = colors.as_mut_ptr();
    mesh.indices = indices.as_mut_ptr();
    BoardMesh { mesh, _vertices: vertices, _texcoords: texcoords, _colors: colors, _indices: indices }
}

pub fn describe(ctx: &Ctx, level: usize) -> String {
    ctx.t(LEVELS[level].rules).to_string()
}

/// The board seen from above at a slant, with the block on its start, for
/// cards and the level path.
pub fn art(r: Rectangle, level: usize) {
    let l = &LEVELS[level.min(LEVELS.len() - 1)];
    let board = Board::parse(l.board);
    let (w, h) = (board.w as f32, board.h as f32);
    let unit = ((r.width - 20.0) / (w + h * 0.35)).min((r.height - 30.0) / (h * 0.62 + 1.4));
    let (ox, oy) = (r.x + (r.width - (w + h * 0.35) * unit) / 2.0 + h * 0.35 * unit, r.y + 22.0 + unit);
    let p = |x: f32, z: f32, y: f32| v(ox + (x - z * 0.35) * unit, oy + (z * 0.62 - y * 0.9) * unit);
    let quad =
        |a: raylib_sys::Vector2, b: raylib_sys::Vector2, c: raylib_sys::Vector2, d: raylib_sys::Vector2, col: Color| {
            triangle(a, b, c, col);
            triangle(a, c, d, col);
        };
    let (tile, edge, side) = match l.theme {
        Theme::Expert => (rgb(0x2B3D55), rgb(0x8DE6CF), rgb(0x1A2738)),
        Theme::Studio => (rgb(0xF4F6F5), rgb(0xB5C2BC), rgb(0x9AA9A2)),
        Theme::Play => (rgb(0xFFF7EA), rgb(0xD9BC98), rgb(0xC9A47C)),
    };
    for y in 0..board.h {
        for x in 0..board.w {
            if !board.tile((x, y)) {
                continue;
            }
            let (x0, z0) = (x as f32, y as f32);
            if !board.tile((x, y + 1)) {
                quad(
                    p(x0, z0 + 1.0, 0.0),
                    p(x0 + 1.0, z0 + 1.0, 0.0),
                    p(x0 + 1.0, z0 + 1.0, -0.3),
                    p(x0, z0 + 1.0, -0.3),
                    side,
                );
            }
            // The seam colour underneath, the tile's face inset on top.
            quad(p(x0, z0, 0.0), p(x0 + 1.0, z0, 0.0), p(x0 + 1.0, z0 + 1.0, 0.0), p(x0, z0 + 1.0, 0.0), edge);
            let col = if (x, y) == board.goal { rgb(0x3B2C25) } else { tile };
            let (a, b) = (0.08, 0.92);
            quad(p(x0 + a, z0 + a, 0.0), p(x0 + b, z0 + a, 0.0), p(x0 + b, z0 + b, 0.0), p(x0 + a, z0 + b, 0.0), col);
        }
    }
    let (sx, sz) = (board.start.x as f32, board.start.y as f32);
    let block = rgb(0xE08A4E);
    quad(
        p(sx, sz + 1.0, 0.0),
        p(sx + 1.0, sz + 1.0, 0.0),
        p(sx + 1.0, sz + 1.0, 2.0),
        p(sx, sz + 1.0, 2.0),
        mix(INK, block, 0.8),
    );
    quad(p(sx, sz, 2.0), p(sx + 1.0, sz, 2.0), p(sx + 1.0, sz + 1.0, 2.0), p(sx, sz + 1.0, 2.0), block);
    quad(p(sx, sz, 0.0), p(sx, sz + 1.0, 0.0), p(sx, sz + 1.0, 2.0), p(sx, sz, 2.0), mix(INK, block, 0.65));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_takes_its_fewest_moves() {
        for (level, l) in LEVELS.iter().enumerate() {
            let board = Board::parse(l.board);
            let (steps, ways, _) = board.solve(board.start).expect("solvable");
            assert_eq!(steps, l.best, "level {level}");
            assert!(ways <= 3, "level {level}: {ways} shortest ways");
        }
    }

    #[test]
    fn the_wrong_way_first_has_one_shortest_way() {
        let board = Board::parse(LEVELS[2].board);
        assert_eq!(board.solve(board.start).map(|s| s.1), Some(1));
        assert_eq!(board.path(board.start), "RULDLLU");
    }

    #[test]
    fn every_tile_can_be_covered_and_the_first_move_leaves_the_hole() {
        for (level, l) in LEVELS.iter().enumerate() {
            let board = Board::parse(l.board);
            let mut seen = std::collections::HashSet::from([board.start]);
            let mut queue = VecDeque::from([board.start]);
            while let Some(b) = queue.pop_front() {
                for dir in DIRS {
                    let next = b.roll(dir);
                    if board.holds(next) && !board.solved(b) && seen.insert(next) {
                        queue.push_back(next);
                    }
                }
            }
            let covered: std::collections::HashSet<_> = seen.iter().flat_map(|b| b.cells()).collect();
            for y in 0..board.h {
                for x in 0..board.w {
                    assert_eq!(board.tile((x, y)), covered.contains(&(x, y)), "level {level} cell ({x}, {y})");
                }
            }
            if level >= 2 {
                // The way starts by moving away from the hole.
                let first = board.start.roll(board.solve(board.start).unwrap().2);
                let far = |b: Block| {
                    let cells = b.cells();
                    let n = cells.len() as f32;
                    let (cx, cy) = (
                        cells.iter().map(|c| c.0 as f32).sum::<f32>() / n,
                        cells.iter().map(|c| c.1 as f32).sum::<f32>() / n,
                    );
                    (cx - board.goal.0 as f32).abs() + (cy - board.goal.1 as f32).abs()
                };
                assert!(far(first) > far(board.start), "level {level}");
            }
        }
    }

    fn press(scene: &mut Scene, f: impl Fn(&mut Input)) -> Vec<Event> {
        let mut out = Vec::new();
        let mut input = Input::default();
        f(&mut input);
        scene.update(Lang::En, &input, 1.0 / 60.0, &mut out);
        for _ in 0..20 {
            scene.update(Lang::En, &Input::default(), 1.0 / 60.0, &mut out);
        }
        out
    }

    fn roll(scene: &mut Scene, letter: char) -> Vec<Event> {
        press(scene, |i| match letter {
            'R' => i.right = true,
            'L' => i.left = true,
            'D' => i.down = true,
            _ => i.up = true,
        })
    }

    #[test]
    fn the_first_three_levels_play_through() {
        for (level, l) in LEVELS.iter().enumerate().take(3) {
            let mut scene = Scene::new(level);
            let board = Board::parse(l.board);
            let mut events = Vec::new();
            for letter in board.path(board.start).chars() {
                events.extend(roll(&mut scene, letter));
            }
            for _ in 0..80 {
                events.extend(press(&mut scene, |_| {}));
            }
            assert!(scene.won, "level {level}");
            assert_eq!(scene.steps(), l.best);
            assert!(events.iter().any(|e| matches!(e, Event::Won(_))));
        }
    }

    #[test]
    fn a_roll_off_the_edge_wobbles_back_and_undo_steps_back() {
        let mut scene = Scene::new(0);
        roll(&mut scene, 'U');
        assert_eq!((scene.block, scene.steps()), (scene.board.start, 0), "off the top edge");
        roll(&mut scene, 'R');
        assert_eq!(scene.steps(), 1);
        press(&mut scene, |i| i.l = true);
        assert_eq!((scene.block, scene.steps()), (scene.board.start, 0));
    }

    #[test]
    fn lying_across_the_hole_does_not_drop_in() {
        let board = Board::parse(LEVELS[0].board);
        let lying = Block { x: 3, y: 1, pose: Pose::AlongX };
        assert!(board.holds(lying) && !board.solved(lying));
    }
}
