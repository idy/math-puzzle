use crate::app::Event;
use crate::gfx::*;
use crate::i18n::{tr, Lang, T};
use crate::input::Input;
use crate::poly::{self, Cells};
use crate::sound::Sfx;
use crate::text::Align;
use crate::ui::{self, Btn, Ctx, Theme};
use raylib_sys::{Color, Rectangle};

pub const ID: &str = "tiling";

pub struct Level {
    pub name: T,
    pub rules: T,
    pub win: T,
    pub theme: Theme,
    /// The number progress and unfinished boards are saved under. The three
    /// boards of 0.3.7 keep 0, 1 and 2 wherever they now stand in the list.
    pub save: usize,
    /// One reference solution, a letter per piece; `.` is not part of the board.
    layout: &'static [&'static str],
    colors: &'static [u8],
    fixed: &'static [u8],
}

pub const LEVELS: [Level; 8] = [
    Level {
        name: T::TileBox,
        rules: T::TileBoxRules,
        win: T::TileBoxWin,
        theme: Theme::Play,
        save: 3,
        layout: &["UUVVV", "UPPPV", "UUPPV"],
        colors: &[],
        fixed: &[],
    },
    Level {
        name: T::TileFour,
        rules: T::TileFourRules,
        win: T::TileFourWin,
        theme: Theme::Play,
        save: 4,
        layout: &["FYYYY", "FFFYT", "LFTTT", "LLLLT"],
        colors: &[],
        fixed: &[],
    },
    Level {
        name: T::TileHalf,
        rules: T::TileHalfRules,
        win: T::TileHalfWin,
        theme: Theme::Play,
        save: 5,
        layout: &["UUXVVV", "UXXXFV", "UUXFFV", "PPNNFF", "PPPNNN"],
        colors: &[],
        fixed: &[],
    },
    Level {
        name: T::TileGuide,
        rules: T::TileGuideRules,
        win: T::TileGuideWin,
        theme: Theme::Studio,
        save: 0,
        layout: &["VVVUUXIIIIIZ", "LLVUXXXFFZZZ", "LTVUUXFFWZPP", "LTTTYNNFWWPP", "LTYYYYNNNWWP"],
        colors: &[],
        fixed: b"ILPZ",
    },
    Level {
        name: T::TileFull,
        rules: T::TileFullRules,
        win: T::TileFullWin,
        theme: Theme::Studio,
        save: 1,
        layout: &["IIIIIPPPLL", "ZYYYYXPPWL", "ZZZYXXXWWL", "VUZUTXWWFL", "VUUUTNNFFF", "VVVTTTNNNF"],
        colors: &[],
        fixed: &[],
    },
    Level {
        name: T::TileHole,
        rules: T::TileHoleRules,
        win: T::TileHoleWin,
        theme: Theme::Studio,
        save: 6,
        layout: &["UUXNNNLL", "UXXXFNNL", "UUXFFFTL", "IPP..FTL", "IPP..TTT", "IPWWZVVV", "IWWYZZZV", "IWYYYYZV"],
        colors: &[],
        fixed: &[],
    },
    Level {
        name: T::TileTwo,
        rules: T::TileTwoRules,
        win: T::TileTwoWin,
        theme: Theme::Expert,
        save: 7,
        layout: &["UUUPP.YYYYI", "UXUPP.LLYZI", "XXXNP.LZZZI", "VXFNN.LZWTI", "VFFFN.LWWTI", "VVVFN.WWTTT"],
        colors: &[],
        fixed: &[],
    },
    Level {
        name: T::TileColor,
        rules: T::TileColorRules,
        win: T::TileColorWin,
        theme: Theme::Expert,
        save: 2,
        layout: &["AADEEEJKKL", "BADDEJJJKL", "BADHIIMMKL", "BBHHHINMML", "CCFFFINNOO", "CCFGGGGNOO"],
        colors: b"201012110202120",
        fixed: &[],
    },
];

const TILE_COLORS: [Color; 6] =
    [rgb(0x67A89C), rgb(0xE1AE66), rgb(0xA597CC), rgb(0x7FAED3), rgb(0xD18C88), rgb(0xA8AE75)];
const THREE_COLORS: [Color; 3] = [rgb(0x70CFBD), rgb(0xE9B868), rgb(0xC2A5F5)];
/// Whether a level is the three-color board, with its own rule and source.
pub fn three_color(level: usize) -> bool {
    !LEVELS[level].colors.is_empty()
}

const PLAY_COLORS: [Color; 6] = [CORAL, SUN, MINT, SKY, GRAPE, PINK];
const CONFLICT: Color = rgb(0xFF817D);
const TRAY_COLUMNS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pose {
    column: i32,
    row: i32,
    orientation: u8,
}

impl Pose {
    fn shifted(self, cell: (i32, i32)) -> (i32, i32) {
        (self.column + cell.0, self.row + cell.1)
    }
}

struct Piece {
    label: char,
    color: usize,
    shape: Cells,
    orientations: [Cells; 8],
    pose: Option<Pose>,
    fixed: bool,
}

#[derive(Clone, Copy)]
struct Held {
    index: usize,
    before: Option<Pose>,
    pose: Pose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Invalid {
    Outside,
    Overlap,
    Neighbor,
}

pub struct Scene {
    pub level: usize,
    columns: i32,
    rows: i32,
    pieces: Vec<Piece>,
    selected: usize,
    cursor: (i32, i32),
    tray: bool,
    held: Option<Held>,
    notice: Option<(T, f32)>,
    won: bool,
}

fn parse_layout(level: &Level) -> Vec<(char, Cells)> {
    let mut groups = std::collections::BTreeMap::<char, Cells>::new();
    for (row, line) in level.layout.iter().enumerate() {
        for (column, label) in line.chars().enumerate().filter(|(_, label)| *label != '.') {
            groups.entry(label).or_default().push((column as i32, row as i32));
        }
    }
    groups.into_iter().collect()
}

fn origin(cells: &[(i32, i32)]) -> (i32, i32) {
    (
        cells.iter().map(|cell| cell.0).min().unwrap_or_default(),
        cells.iter().map(|cell| cell.1).min().unwrap_or_default(),
    )
}

fn cells_at(piece: &Piece, pose: Pose) -> impl Iterator<Item = (i32, i32)> + '_ {
    piece.orientations[pose.orientation as usize].iter().map(move |&cell| pose.shifted(cell))
}

impl Scene {
    pub fn new(level: usize) -> Self {
        let config = &LEVELS[level];
        let pieces = parse_layout(config)
            .into_iter()
            .enumerate()
            .map(|(index, (label, cells))| {
                let fixed = config.fixed.contains(&(label as u8));
                let (column, row) = origin(&cells);
                let pose = fixed.then_some(Pose { column, row, orientation: 0 });
                let color = config.colors.get(index).map_or(index % TILE_COLORS.len(), |digit| (digit - b'0') as usize);
                let shape = if fixed { poly::normalize(&cells) } else { poly::canonical(&cells) };
                let orientations =
                    std::array::from_fn(|rotation| poly::normalize(&poly::transform(&shape, rotation as u8)));
                Piece { label, color, shape, orientations, pose, fixed }
            })
            .collect::<Vec<_>>();
        let selected = pieces.iter().position(|piece| !piece.fixed).unwrap_or_default();
        Self {
            level,
            columns: config.layout[0].len() as i32,
            rows: config.layout.len() as i32,
            pieces,
            selected,
            cursor: (0, 0),
            tray: true,
            held: None,
            notice: None,
            won: false,
        }
    }

    fn three_color(&self) -> bool {
        three_color(self.level)
    }

    fn occupancy(&self) -> Vec<Option<usize>> {
        let mut board = vec![None; (self.columns * self.rows) as usize];
        for (index, piece) in self.pieces.iter().enumerate() {
            if let Some(pose) = piece.pose {
                for (column, row) in cells_at(piece, pose) {
                    board[self.cell_index((column, row)).expect("placed inside board")] = Some(index);
                }
            }
        }
        board
    }

    fn cell_index(&self, (column, row): (i32, i32)) -> Option<usize> {
        ((0..self.columns).contains(&column) && (0..self.rows).contains(&row) && !self.hole((column, row)))
            .then_some((row * self.columns + column) as usize)
    }

    fn hole(&self, (column, row): (i32, i32)) -> bool {
        LEVELS[self.level].layout[row as usize].as_bytes()[column as usize] == b'.'
    }

    fn validate(&self, held: Held) -> Result<(), Invalid> {
        let piece = &self.pieces[held.index];
        let board = self.occupancy();
        for cell in cells_at(piece, held.pose) {
            let position = self.cell_index(cell).ok_or(Invalid::Outside)?;
            if board[position].is_some() {
                return Err(Invalid::Overlap);
            }
        }
        if self.three_color() {
            for (column, row) in cells_at(piece, held.pose) {
                for neighbor in [(column - 1, row), (column + 1, row), (column, row - 1), (column, row + 1)] {
                    if let Some(index) = self.cell_index(neighbor).and_then(|position| board[position]) {
                        if self.pieces[index].color == piece.color {
                            return Err(Invalid::Neighbor);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn clamp_pose(&self, mut held: Held) -> Held {
        let shape = &self.pieces[held.index].orientations[held.pose.orientation as usize];
        let max_column = shape.iter().map(|cell| cell.0).max().unwrap_or_default();
        let max_row = shape.iter().map(|cell| cell.1).max().unwrap_or_default();
        held.pose.column = held.pose.column.clamp(0, self.columns - 1 - max_column);
        held.pose.row = held.pose.row.clamp(0, self.rows - 1 - max_row);
        held
    }

    pub fn cancel_hold(&mut self) -> bool {
        if let Some(held) = self.held.take() {
            self.pieces[held.index].pose = held.before;
            self.tray = held.before.is_none();
            self.notice = None;
            true
        } else {
            false
        }
    }

    pub fn update(&mut self, lang: Lang, input: &Input, dt: f32, events: &mut Vec<Event>) {
        if let Some((_, time)) = &mut self.notice {
            *time -= dt;
            if *time <= 0.0 {
                self.notice = None;
            }
        }
        if self.won {
            return;
        }
        let horizontal = i32::from(input.right) - i32::from(input.left);
        let vertical = i32::from(input.down) - i32::from(input.up);
        if let Some(mut held) = self.held {
            held.pose.column += horizontal;
            held.pose.row += vertical;
            if input.l {
                held.pose.orientation = (held.pose.orientation & 4) | ((held.pose.orientation + 1) & 3);
            }
            if input.r {
                held.pose.orientation = ((held.pose.orientation ^ 4) & 4) | ((4 - (held.pose.orientation & 3)) & 3);
            }
            held = self.clamp_pose(held);
            self.held = Some(held);
            if input.a {
                match self.validate(held) {
                    Ok(()) => {
                        self.pieces[held.index].pose = Some(held.pose);
                        self.cursor = cells_at(&self.pieces[held.index], held.pose).next().expect("piece has cells");
                        self.held = None;
                        events.push(Event::Sfx(Sfx::Pop));
                        if self.pieces.iter().all(|piece| piece.pose.is_some()) {
                            self.won = true;
                            events.push(Event::Won(tr(lang, LEVELS[self.level].win).to_string()));
                        } else {
                            events.push(Event::Draft(self.draft()));
                        }
                    }
                    Err(_) => events.push(Event::Sfx(Sfx::Oops)),
                }
            } else if input.x {
                self.held = None;
                self.tray = true;
                events.push(Event::Draft(self.draft()));
                events.push(Event::Sfx(Sfx::Boop));
            }
            return;
        }

        if input.x {
            self.tray = !self.tray;
            self.notice = None;
            events.push(Event::Sfx(Sfx::Tick));
        }
        if self.tray {
            let column = (self.selected % TRAY_COLUMNS) as i32 + horizontal;
            let row = (self.selected / TRAY_COLUMNS) as i32 + vertical;
            if (0..TRAY_COLUMNS as i32).contains(&column) && row >= 0 {
                let next = row as usize * TRAY_COLUMNS + column as usize;
                if next < self.pieces.len() {
                    self.selected = next;
                }
            }
        } else {
            self.cursor.0 = (self.cursor.0 + horizontal).clamp(0, self.columns - 1);
            self.cursor.1 = (self.cursor.1 + vertical).clamp(0, self.rows - 1);
        }
        if !input.a {
            return;
        }
        let index = if self.tray {
            let piece = &self.pieces[self.selected];
            if piece.pose.is_some() {
                self.notice = Some((if piece.fixed { T::TileFixed } else { T::TilePlaced }, 2.2));
                return;
            }
            self.selected
        } else {
            let board = self.occupancy();
            let Some(index) = self.cell_index(self.cursor).and_then(|position| board[position]) else {
                self.notice = Some((T::TileEmpty, 2.2));
                return;
            };
            if self.pieces[index].fixed {
                self.notice = Some((T::TileFixed, 2.2));
                return;
            }
            index
        };
        let before = self.pieces[index].pose.take();
        let pose = before.unwrap_or(Pose { column: self.cursor.0, row: self.cursor.1, orientation: 0 });
        self.held = Some(self.clamp_pose(Held { index, before, pose }));
        self.tray = false;
        self.notice = None;
        self.selected = index;
        events.push(Event::Sfx(Sfx::Pop));
    }

    pub fn draft(&self) -> String {
        self.pieces
            .iter()
            .enumerate()
            .filter(|(_, piece)| !piece.fixed)
            .filter_map(|(index, piece)| {
                let pose = piece.pose.or_else(|| self.held.filter(|held| held.index == index)?.before)?;
                Some(format!("{index} {} {} {}\n", pose.column, pose.row, pose.orientation))
            })
            .collect()
    }

    pub fn restore(&mut self, draft: &str) {
        for line in draft.lines().take(self.pieces.len()) {
            let fields = line.split_whitespace().collect::<Vec<_>>();
            let [index, column, row, orientation] = fields.as_slice() else { continue };
            let (Ok(index), Ok(column), Ok(row), Ok(orientation)) =
                (index.parse::<usize>(), column.parse::<i32>(), row.parse::<i32>(), orientation.parse::<u8>())
            else {
                continue;
            };
            if !(0..self.columns).contains(&column) || !(0..self.rows).contains(&row) || orientation >= 8 {
                continue;
            }
            if self.pieces.get(index).is_none_or(|piece| piece.pose.is_some() || piece.fixed) {
                continue;
            }
            let pose = Pose { column, row, orientation };
            if self.validate(Held { index, before: None, pose }).is_ok() {
                self.pieces[index].pose = Some(pose);
            }
        }
        if let Some(index) = self.pieces.iter().position(|piece| piece.pose.is_none()) {
            self.selected = index;
        }
    }

    pub fn draw(&self, ctx: &Ctx) {
        let config = &LEVELS[self.level];
        if ctx.theme == Theme::Play {
            gradient(rect(0.0, 0.0, W, H), CREAM, PEACH);
        } else {
            ui::workbench(ctx.theme);
        }
        let placed = self.pieces.iter().filter(|piece| piece.pose.is_some()).count();
        let accent = if ctx.theme == Theme::Play { PINK } else { ctx.theme.accent() };
        ui::header(ctx, ctx.t(config.name), accent, Some(&format!("{placed} / {}", self.pieces.len())));
        ui::bubble(ctx, ctx.t(config.rules), 65.0, accent);
        let (board, pitch) = self.board_rect();
        let placement = self.held.map(|held| self.validate(held));
        self.draw_board(ctx, board, pitch, placement.is_some_and(|result| result.is_ok()));
        self.draw_tray(ctx);
        let (status, danger) = if let Some(result) = placement {
            match result {
                Ok(()) => (T::TileReady, false),
                Err(Invalid::Outside) => (T::TileOutside, true),
                Err(Invalid::Overlap) => (T::TileOverlap, true),
                Err(Invalid::Neighbor) => (T::TileNeighbor, true),
            }
        } else {
            (self.notice.map_or(if self.tray { T::TilePick } else { T::TileLift }, |(text, _)| text), false)
        };
        let status_color = if danger { CONFLICT } else { ctx.theme.muted() };
        ctx.fonts.draw(ctx.t(status), W / 2.0, 420.0, 16.0, status_color, Align::Center);
        if self.held.is_some() {
            ui::hints(
                ctx,
                &[
                    (Btn::Dpad, ctx.t(T::TileMove)),
                    (Btn::A, ctx.t(T::TilePlace)),
                    (Btn::L, ctx.t(T::TileRotate)),
                    (Btn::R, ctx.t(T::TileFlip)),
                    (Btn::X, ctx.t(T::TileReturn)),
                    (Btn::B, ctx.t(T::TileCancel)),
                ],
            );
        } else {
            ui::hints(
                ctx,
                &[
                    (Btn::A, ctx.t(if self.tray { T::TileTake } else { T::TileLiftShort })),
                    (Btn::X, ctx.t(T::TileSwitch)),
                    (Btn::Y, ctx.t(T::HintSource)),
                    (Btn::B, ctx.t(T::HintMenu)),
                ],
            );
        }
    }

    fn board_rect(&self) -> (Rectangle, f32) {
        let pitch = (381.0 / self.columns as f32).min(250.0 / self.rows as f32).min(43.0).floor();
        let (width, height) = (pitch * self.columns as f32, pitch * self.rows as f32);
        (rect(223.0 - width / 2.0, 264.0 - height / 2.0, width, height), pitch)
    }

    fn draw_board(&self, ctx: &Ctx, board: Rectangle, pitch: f32, fits: bool) {
        let frame = rect(20.0, 129.0, 406.0, 270.0);
        ui::work_panel(frame, ctx.theme, !self.tray);
        if ctx.occludes(board) {
            return;
        }
        let index = self.occupancy();
        rounded(board, 0.0, ctx.theme.bg());
        let grid = fade(ctx.theme.muted(), 0.29);
        for column in 0..=self.columns {
            let left = board.x + column as f32 * pitch;
            line(left, board.y, left, board.y + board.height, 1.0, grid);
        }
        for row in 0..=self.rows {
            let top = board.y + row as f32 * pitch;
            line(board.x, top, board.x + board.width, top, 1.0, grid);
        }
        for row in 0..self.rows {
            for column in 0..self.columns {
                let (left, top) = (board.x + column as f32 * pitch, board.y + row as f32 * pitch);
                if self.hole((column, row)) {
                    fill_rect(rect(left + 1.0, top + 1.0, pitch - 1.0, pitch - 1.0), ctx.theme.surface());
                } else if index[(row * self.columns + column) as usize].is_none() {
                    circle(left + pitch / 2.0, top + pitch / 2.0, 1.2, fade(ctx.theme.muted(), 0.5));
                }
            }
        }
        for piece in &self.pieces {
            if let Some(pose) = piece.pose {
                let position = (board.x + pose.column as f32 * pitch, board.y + pose.row as f32 * pitch);
                draw_piece(&piece.orientations[pose.orientation as usize], position, pitch, self.color(piece), false);
                if piece.fixed {
                    let (column, row) = cells_at(piece, pose).next().expect("piece has cells");
                    let center = (board.x + (column as f32 + 0.5) * pitch, board.y + (row as f32 + 0.5) * pitch);
                    circle(center.0 + pitch * 0.27, center.1 - pitch * 0.27, 2.5, INK);
                }
            }
        }
        if let Some(held) = self.held {
            let piece = &self.pieces[held.index];
            let color = if fits { self.color(piece) } else { CONFLICT };
            let pose = held.pose;
            let position = (board.x + pose.column as f32 * pitch, board.y + pose.row as f32 * pitch);
            draw_piece(&piece.orientations[pose.orientation as usize], position, pitch, color, true);
        } else if !self.tray {
            let (left, top) = (board.x + self.cursor.0 as f32 * pitch, board.y + self.cursor.1 as f32 * pitch);
            rounded_outline(rect(left + 3.0, top + 3.0, pitch - 6.0, pitch - 6.0), 3.0, 2.5, ctx.theme.accent());
        }
        for piece in &self.pieces {
            if let Some(pose) = piece.pose {
                let (column, row) = cells_at(piece, pose).next().expect("piece has cells");
                let center = (board.x + (column as f32 + 0.5) * pitch, board.y + (row as f32 + 0.5) * pitch);
                ctx.fonts.draw(&piece.label.to_string(), center.0, center.1, 14.0, INK, Align::Center);
            }
        }
    }

    fn color(&self, piece: &Piece) -> Color {
        if self.three_color() {
            THREE_COLORS[piece.color]
        } else if LEVELS[self.level].theme == Theme::Play {
            PLAY_COLORS[piece.color]
        } else {
            TILE_COLORS[piece.color]
        }
    }

    fn draw_tray(&self, ctx: &Ctx) {
        ui::work_panel(rect(440.0, 129.0, 180.0, 270.0), ctx.theme, self.tray);
        if ctx.occludes(rect(450.0, 140.0, 159.0, 246.0)) {
            return;
        }
        for (index, piece) in self.pieces.iter().enumerate() {
            let (left, top) =
                (452.0 + (index % TRAY_COLUMNS) as f32 * 53.0, 168.0 + (index / TRAY_COLUMNS) as f32 * 44.0);
            let focused = self.tray && self.selected == index;
            let slot = rect(left, top, 49.0, 39.0);
            rounded(slot, 5.0, ctx.theme.bg());
            if focused {
                rounded_outline(slot, 5.0, 2.0, ctx.theme.accent());
            }
            let color = self.color(piece);
            let inactive = piece.pose.is_some() || self.held.is_some_and(|held| held.index == index);
            let (cols, rows) = dimensions(&piece.shape);
            let pitch = (31.0 / cols).min(22.0 / rows).min(8.0);
            draw_piece(
                &piece.shape,
                (left + 30.0 - cols * pitch / 2.0, top + 19.5 - rows * pitch / 2.0),
                pitch,
                if inactive { fade(color, 0.26) } else { color },
                false,
            );
        }
        ctx.fonts.draw(ctx.t(T::TileTray), 454.0, 150.0, 18.0, ctx.theme.ink(), Align::Left);
        for (index, piece) in self.pieces.iter().enumerate() {
            let (left, top) =
                (452.0 + (index % TRAY_COLUMNS) as f32 * 53.0, 168.0 + (index / TRAY_COLUMNS) as f32 * 44.0);
            let inactive = piece.pose.is_some() || self.held.is_some_and(|held| held.index == index);
            ctx.fonts.draw(
                &piece.label.to_string(),
                left + 9.0,
                top + 19.5,
                12.0,
                if inactive { ctx.theme.muted() } else { ctx.theme.ink() },
                Align::Center,
            );
        }
    }
}

fn dimensions(cells: &[(i32, i32)]) -> (f32, f32) {
    (
        (1 + cells.iter().map(|cell| cell.0).max().unwrap_or_default()) as f32,
        (1 + cells.iter().map(|cell| cell.1).max().unwrap_or_default()) as f32,
    )
}

fn draw_piece(cells: &[(i32, i32)], origin: (f32, f32), pitch: f32, color: Color, ghost: bool) {
    let inset = (pitch * 0.07).clamp(0.5, 2.0);
    let fill = if ghost { fade(color, 0.55) } else { color };
    if !ghost && inset <= 0.8 {
        // Sharp-cornered mini-pieces: merge contiguous horizontal runs without
        // overlapping translucent fills.
        for &(column, row) in cells {
            if !cells.contains(&(column - 1, row)) {
                let mut end = column;
                while cells.contains(&(end + 1, row)) {
                    end += 1;
                }
                let left = origin.0 + column as f32 * pitch + inset;
                let top = origin.1 + row as f32 * pitch + inset;
                let width = (end - column + 1) as f32 * pitch - 2.0 * inset;
                fill_rect(rect(left, top, width, pitch - 2.0 * inset), fill);
            }
            if cells.contains(&(column, row + 1)) {
                let left = origin.0 + column as f32 * pitch + inset;
                let top = origin.1 + (row + 1) as f32 * pitch - inset;
                fill_rect(rect(left, top, pitch - 2.0 * inset, inset * 2.0), fill);
            }
        }
        return;
    }
    for &(column, row) in cells {
        let (left, top) = (origin.0 + column as f32 * pitch, origin.1 + row as f32 * pitch);
        let tile = rect(left + inset, top + inset, pitch - 2.0 * inset, pitch - 2.0 * inset);
        rounded(tile, inset, fill);
        if ghost {
            rounded_outline(tile, inset, 1.8, color);
        } else {
            if cells.contains(&(column + 1, row)) {
                rounded(rect(left + pitch - inset, top + inset, inset * 2.0, pitch - inset * 2.0), 0.0, fill);
            }
            if cells.contains(&(column, row + 1)) {
                rounded(rect(left + inset, top + pitch - inset, pitch - inset * 2.0, inset * 2.0), 0.0, fill);
            }
        }
    }
}

type PieceGroup = (char, Vec<(i32, i32)>);

fn art_groups(level: usize) -> &'static [PieceGroup] {
    static GROUPS: [std::sync::OnceLock<Vec<PieceGroup>>; LEVELS.len()] =
        [const { std::sync::OnceLock::new() }; LEVELS.len()];
    GROUPS[level].get_or_init(|| parse_layout(&LEVELS[level]))
}

/// A level's board on its own backdrop, for the title card.
pub fn art(area: Rectangle, level: usize) {
    draw_art(area, level, true)
}

/// A level's board as white cells on whatever card is behind it, for the
/// level path's preview.
pub fn level_art(area: Rectangle, level: usize) {
    draw_art(area, level, false)
}

fn draw_art(area: Rectangle, level: usize, backdrop: bool) {
    let config = &LEVELS[level];
    let groups = art_groups(level);
    let (cols, rows) = (config.layout[0].len() as f32, config.layout.len() as f32);
    let pitch = ((area.width - 22.0) / cols).min((area.height - 24.0) / rows).floor();
    let (left, top) = (area.x + (area.width - cols * pitch) / 2.0, area.y + (area.height - rows * pitch) / 2.0);
    if backdrop {
        rounded(area, 10.0, config.theme.bg());
    } else {
        rounded(rect(left - 6.0, top - 6.0, cols * pitch + 12.0, rows * pitch + 12.0), 10.0, fade(PAPER, 0.75));
        for (r, line) in config.layout.iter().enumerate() {
            for (c, _) in line.bytes().enumerate().filter(|&(_, label)| label != b'.') {
                let (x, y) = (left + c as f32 * pitch, top + r as f32 * pitch);
                rounded(rect(x + 1.0, y + 1.0, pitch - 2.0, pitch - 2.0), 3.0, fade(INK, 0.06));
            }
        }
    }
    for (index, (_, cells)) in groups.iter().enumerate().filter(|(index, _)| index % 3 == 0) {
        let color = config.colors.get(index).map_or(
            if config.theme == Theme::Play { PLAY_COLORS[index % 6] } else { TILE_COLORS[index % TILE_COLORS.len()] },
            |digit| THREE_COLORS[(digit - b'0') as usize],
        );
        draw_piece(cells, (left, top), pitch, color, false);
    }
}

pub(crate) fn reference_draft(level: usize, limit: usize) -> String {
    let scene = Scene::new(level);
    parse_layout(&LEVELS[level])
        .into_iter()
        .enumerate()
        .filter(|(index, _)| !scene.pieces[*index].fixed)
        .take(limit)
        .map(|(index, (_, cells))| {
            let (column, row) = origin(&cells);
            let orientation = poly::symmetry(&scene.pieces[index].shape, &cells).unwrap();
            format!("{index} {column} {row} {orientation}\n")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_layout_fills_the_board_and_respects_its_givens() {
        for level in 0..LEVELS.len() {
            let mut scene = Scene::new(level);
            let fixed = scene.pieces.iter().map(|piece| piece.pose).collect::<Vec<_>>();
            scene.restore(&reference_draft(level, usize::MAX));
            let board = scene.occupancy();
            for row in 0..scene.rows {
                for column in 0..scene.columns {
                    let filled = board[(row * scene.columns + column) as usize].is_some();
                    assert_eq!(filled, !scene.hole((column, row)), "level {level} cell ({column}, {row})");
                }
            }
            for (index, piece) in scene.pieces.iter().enumerate() {
                assert!(poly::connected(&piece.shape));
                assert_eq!(piece.shape.len(), if scene.three_color() { 4 } else { 5 });
                if piece.fixed {
                    assert_eq!(piece.pose, fixed[index]);
                }
            }
            let distinct: BTreeSet<_> = scene.pieces.iter().map(|piece| poly::canonical(&piece.shape)).collect();
            assert_eq!(distinct.len(), if scene.three_color() { 5 } else { scene.pieces.len() });
        }
    }

    #[test]
    fn saves_keep_the_numbers_of_the_first_three_boards() {
        let slots: BTreeSet<_> = LEVELS.iter().map(|level| level.save).collect();
        assert_eq!(slots, (0..LEVELS.len()).collect());
        let at = |name| LEVELS.iter().find(|level| level.name == name).unwrap().save;
        assert_eq!((at(T::TileGuide), at(T::TileFull), at(T::TileColor)), (0, 1, 2));
    }

    /// Every way to finish a level's board, counting rotated and reflected
    /// boards separately: an exact cover on a bitboard, always filling the
    /// first empty cell.
    fn tilings(level: usize) -> usize {
        let scene = Scene::new(level);
        let (columns, rows) = (scene.columns, scene.rows);
        let bit = |(x, y): (i32, i32)| 1u128 << (y * columns + x);
        let mut filled = 0u128;
        for row in 0..rows {
            for column in 0..columns {
                let index = (row * columns + column) as usize;
                if scene.hole((column, row)) || scene.occupancy()[index].is_some() {
                    filled |= bit((column, row));
                }
            }
        }
        let cells = (columns * rows) as usize;
        let free: Vec<usize> = (0..scene.pieces.len()).filter(|&index| !scene.pieces[index].fixed).collect();
        // placements[k][cell]: the piece's placements whose first cell is `cell`.
        let placements: Vec<Vec<Vec<u128>>> = free
            .iter()
            .map(|&index| {
                let mut by_cell = vec![Vec::new(); cells];
                let mut shapes: Vec<Cells> = scene.pieces[index].orientations.to_vec();
                shapes.sort();
                shapes.dedup();
                for shape in shapes {
                    for y in 0..rows {
                        for x in 0..columns {
                            let moved: Vec<(i32, i32)> = shape.iter().map(|&(cx, cy)| (cx + x, cy + y)).collect();
                            if moved.iter().all(|&(cx, cy)| cx < columns && cy < rows) {
                                let mask = moved.iter().fold(0, |mask, &cell| mask | bit(cell));
                                by_cell[mask.trailing_zeros() as usize].push(mask);
                            }
                        }
                    }
                }
                by_cell
            })
            .collect();
        let full = if cells == 128 { u128::MAX } else { (1u128 << cells) - 1 };
        fn go(filled: u128, full: u128, used: u32, placements: &[Vec<Vec<u128>>]) -> usize {
            if filled == full {
                return 1;
            }
            let first = (!filled).trailing_zeros() as usize;
            let mut count = 0;
            for (k, by_cell) in placements.iter().enumerate() {
                if used & 1 << k == 0 {
                    for &mask in &by_cell[first] {
                        if mask & filled == 0 {
                            count += go(filled | mask, full, used | 1 << k, placements);
                        }
                    }
                }
            }
            count
        }
        go(filled, full, 0, &placements)
    }

    #[test]
    fn small_boards_have_the_counted_tilings() {
        // 3×5 and 4×5 have one tiling, 5×6 two, the 5×12 relay two, and the
        // two 5×6 boxes one split with 2 × 1 tilings, each counted with its
        // rotations, reflections and the two groups swapped.
        for (level, count) in [(0, 4), (1, 4), (2, 8), (3, 2), (6, 64)] {
            assert_eq!(tilings(level), count, "level {level}");
        }
    }

    #[test]
    fn pieces_cannot_cover_the_holes_in_a_board() {
        for (level, hole, beside) in [(5, (3, 3), (2, 3)), (6, (5, 0), (4, 0))] {
            let mut scene = Scene::new(level);
            scene.pieces[0].orientations[0] = vec![(0, 0)];
            let mut held = Held { index: 0, before: None, pose: Pose { column: hole.0, row: hole.1, orientation: 0 } };
            assert_eq!(scene.validate(held), Err(Invalid::Outside), "level {level}");
            held.pose = Pose { column: beside.0, row: beside.1, orientation: 0 };
            assert_eq!(scene.validate(held), Ok(()), "level {level}");
        }
    }

    #[test]
    fn overlap_and_same_color_edges_are_invalid_but_corner_contact_is_allowed() {
        let mut scene = Scene::new(7);
        let same: Vec<_> = (0..scene.pieces.len()).filter(|&index| scene.pieces[index].color == 0).collect();
        scene.pieces[same[0]].orientations[0] = vec![(0, 0)];
        scene.pieces[same[1]].orientations[0] = vec![(0, 0)];
        let pose = Pose { column: 3, row: 3, orientation: 0 };
        scene.pieces[same[0]].pose = Some(pose);
        let mut held = Held { index: same[1], before: None, pose };
        assert_eq!(scene.validate(held), Err(Invalid::Overlap));
        held.pose.column += 1;
        assert_eq!(scene.validate(held), Err(Invalid::Neighbor));
        held.pose.row += 1;
        assert_eq!(scene.validate(held), Ok(()));
        held.pose.row = 6;
        assert_eq!(scene.validate(held), Err(Invalid::Outside));
    }

    #[test]
    fn discarded_move_restores_exact_piece_and_draft() {
        let mut scene = Scene::new(0);
        scene.restore(&reference_draft(0, 1));
        let before = scene.draft();
        let index = scene.pieces.iter().position(|piece| !piece.fixed && piece.pose.is_some()).unwrap();
        let pose = scene.pieces[index].pose.unwrap();
        scene.cursor = cells_at(&scene.pieces[index], pose).next().unwrap();
        scene.tray = false;
        let mut events = Vec::new();
        scene.update(Lang::En, &Input { a: true, ..Input::default() }, 0.0, &mut events);
        scene.update(Lang::En, &Input { l: true, r: true, right: true, ..Input::default() }, 0.0, &mut events);
        assert_eq!(scene.draft(), before);
        assert!(scene.cancel_hold());
        assert_eq!(scene.pieces[index].pose, Some(pose));
        let mut reopened = Scene::new(0);
        reopened.restore(&format!("999 0 0 0\n{before}1 2147483647 0 0\n"));
        assert_eq!(reopened.draft(), before);
    }

    #[test]
    fn placing_the_final_piece_through_controls_wins_each_board() {
        for level in 0..LEVELS.len() {
            let mut scene = Scene::new(level);
            let draft = reference_draft(level, usize::MAX);
            scene.restore(&reference_draft(level, draft.lines().count() - 1));
            let fields: Vec<i32> =
                draft.lines().last().unwrap().split_whitespace().map(|field| field.parse().unwrap()).collect();
            let mut events = Vec::new();
            scene.update(Lang::En, &Input { a: true, ..Input::default() }, 0.0, &mut events);
            assert_eq!(scene.held.unwrap().index, fields[0] as usize);
            if fields[3] >= 4 {
                scene.update(Lang::En, &Input { r: true, ..Input::default() }, 0.0, &mut events);
            }
            for _ in 0..fields[3] % 4 {
                scene.update(Lang::En, &Input { l: true, ..Input::default() }, 0.0, &mut events);
            }
            for _ in 0..fields[1] {
                scene.update(Lang::En, &Input { right: true, ..Input::default() }, 0.0, &mut events);
            }
            for _ in 0..fields[2] {
                scene.update(Lang::En, &Input { down: true, ..Input::default() }, 0.0, &mut events);
            }
            scene.update(Lang::En, &Input { a: true, ..Input::default() }, 0.0, &mut events);
            assert!(scene.won, "level {level}: got {:?}, needed {fields:?}", scene.held.map(|held| held.pose));
            assert!(events.iter().any(|event| matches!(event, Event::Won(_))));
        }
    }
}
