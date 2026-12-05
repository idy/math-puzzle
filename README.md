# Math Puzzle House · 数学谜题屋

Math puzzles for curious players on Gizlet handhelds and desktops. Start with
short experiments, or jump straight into advanced and expert boards. Every puzzle is adapted from an idea on
[MathPuzzle.com](https://www.mathpuzzle.com/) and credits it in the game: press
Y on any puzzle for its source and a QR code to the original page.

![The Missing Marks](docs/screenshots/ruler.png)

## Puzzles

| Puzzle | Challenge | Source |
| --- | --- | --- |
| **The Missing Marks · 消失的刻度** (7 levels) | Measures caterpillars with a ruler that only has the marks 0, 1, 4 and 6 (4 − 1 = 3), then designs sparse rulers of 6 to 23 cm with as few marks as possible. Every measurable length lights up. | Ed Pegg Jr., [“Math Games: Rulers, Arrays, and Gracefulness”](https://www.mathpuzzle.com/MAA/30-Rulers%20and%20Arrays/mathgames_11_15_04.html) and the Sparse Rulers notes on MathPuzzle.com |
| **Square Friends · 方砖朋友图鉴** (3 levels) | Places 3, 4 or 5 squares that hold hands edge to edge and collects each new shape in an album. A repeat turns and flips on screen until it matches its twin. | The [Polyforms page](https://www.mathpuzzle.com/polyom.htm) on MathPuzzle.com |
| **Tiling Lab · 拼板研究室** (3 levels) | Tile a `5×12` board with four pentominoes fixed, then a bare `6×10` board with all twelve. The final board uses fifteen tetrominoes in three colors, with corner contact allowed and same-color edge contact forbidden. | [Polyforms](https://www.mathpuzzle.com/polyom.htm), including the three-color puzzle by Ed Pegg Jr. with assistance from Patrick Hamlyn. This version uses a newly designed piece set. |
| **Magic Squares · 魔方阵** (6 levels) | Lo Shu nearly filled in, then from two clues, then from nothing; Dürer's 1514 square, the full 4×4 challenge, and a multiplicative square where every line multiplies to 4096. | Ed Pegg Jr., [“Math Games: Times Square Magic”](https://www.mathpuzzle.com/MAA/43-Multiplicative%20Magic%20Squares/mathgames_11_07_05.html), 2005 |
| **Queens · 皇后谜题** (6 levels) | Peaceful queens on 4×4, 5×5, 6×6 and 8×8 boards, then guard the whole chessboard with five queens, and place eight peaceful queens with no three on a line of any slope (8 of the 92 answers). | Ed Pegg Jr., [“Math Games: Chessboard Tasks”](https://www.mathpuzzle.com/MAA/36-Chessboard%20Tasks/mathgames_04_11_05.html), 2005 |
| **Graceful Trees · 优雅树** (6 levels) | Label a tree's circles with different numbers from 0 to the number of lines so the differences along the lines are exactly 1, 2, 3, … The Graceful Tree Conjecture says every tree can be labelled this way; nobody has proved it. | Ed Pegg Jr., [“Math Games: Rulers, Arrays, and Gracefulness”](https://www.mathpuzzle.com/MAA/30-Rulers%20and%20Arrays/mathgames_11_15_04.html), 2004 |

Introductory levels use the illustrated interface. Advanced levels use a light
workbench, and expert levels switch to a dark grid with fewer animations.
The title shows three puzzle cards at a time; press left and right (or L and R)
to slide to the others. Each card has a star per level, and a medal once every
level is finished.

The game's levels, rules, text and art are original; see [ASSETS.md](ASSETS.md).

## Controls

| Handheld | Keyboard | Does |
| --- | --- | --- |
| D-pad, left stick | Arrows, WASD | Move the caterpillar, pencil or cursor; choose a number or a puzzle |
| A | Space, Enter, K | Measure; draw or erase a mark; place or remove a square or a queen; fill or clear a number |
| B | Backspace, J | Cancel a held piece or a number pick, go back, open the level menu, or quit from the desktop title |
| X | I | Hint in the original puzzles. In Tiling Lab, switch between tray and board or return the held piece to the tray |
| Y | U | Where this puzzle comes from |
| L1 / R1 | Q / E | Rotate clockwise / mirror a held tile; previous / next puzzle on the title |
| Start | P | Level menu |
| Select | O | Play or stop the current voice guide |
| FN | | Back to the Gizlet Launcher |

Controls are read through [gizlet-device-input v1.4.2](https://github.com/gizlet/device-input/releases/tag/v1.4.2):
custom mappings come from `GIZLET_INPUT_CONFIG` (with reserved system keys such as
Escape, Tab, F1–F12 and modifiers excluded), and without a mapping file, A and B
on controllers follow the Launcher's swap setting (`GIZLET_SWAP_AB`). The game speaks
Simplified Chinese, or English when `GIZLET_LANG` starts with `en`. Progress is
saved in `progress.txt` under `GIZLET_SAVE_DIR` (`./save` on a desktop run).
Unfinished Tiling Lab boards save after each accepted placement or removal in
`tiling-<level>.txt` in the same directory.

The first visit to each type of puzzle in a session plays a short voice
guide in the interface language. Use Select or the level menu to hear it
again. The sixteen MP3 files are embedded in the executable for offline play.
Set `MATHPUZZLE_VOICE=0` to disable narration while keeping sound effects.

Two looping background tracks play under the game: a bright one on the
introductory screens and a driving electronic one on advanced and expert
levels. They fade between each other and duck under a voice guide. Turn the
music off in the level menu (the choice is saved in `music.txt`) or with
`MATHPUZZLE_MUSIC=0`.

## Platforms

Gizlet OS handhelds (R36S, 640×480), Windows x64, and macOS on Apple silicon
and Intel. The game draws a 640×480 canvas and scales it to any window.
Puzzle text, hints, controls and numbers use [rayui v0.4.1](https://github.com/gizlet/rayui/releases/tag/v0.4.1)
for measurement and drawing. Set `GIZLET_FONT_DIR` to a Runtime directory containing
`GizletSans-Regular.ttf` and `GizletSans-Bold.ttf` to preview handheld typography on
desktop. Older Runtimes and desktops without the font pair use rayui's bundled
faces. The Chinese and English game titles use ZCOOL KuaiLe and Varela Round.

## Develop

Toolchain: Rust 1.88 or newer (developed with 1.100), CMake and libclang for
raylib-sys's desktop raylib build, and Python 3.11 or newer for packaging.

- **macOS**: `xcode-select --install`, `brew install cmake llvm python`, and
  `rustup target add aarch64-apple-darwin x86_64-apple-darwin` for packages.
- **Linux**: `build-essential cmake libclang-dev libgl1-mesa-dev libx11-dev
  libxcursor-dev libxi-dev libxinerama-dev libxrandr-dev` and `python3`.
- **Windows**: Visual Studio's C++ tools, CMake, LLVM (set `LIBCLANG_PATH`) and
  Git Bash to run the scripts.
- **Gizlet OS package**: `zig` 0.17, `rustup target add aarch64-unknown-linux-gnu`,
  and runtime 1's raylib from a [gizlet/os](https://github.com/gizlet/os)
  checkout: `bazel build --config=r36s //runtime:raylib`, then
  `export GIZLET_RAYLIB_LIB=/path/to/os/bazel-bin/runtime`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the game in a desktop window with keyboard and gamepad |
| `./scripts/dev.sh build` | Builds the desktop executable |
| `./scripts/dev.sh test` | Runs the unit tests and scripted playthroughs |
| `./scripts/dev.sh package [TARGET...]` | Writes `.gzl` packages to `dist/`: the Gizlet OS package by default, or the named desktop targets. Set `PYTHON` if `python3` is older than 3.11 |

Install a package on a handheld with `gizlet install dist/<file>.gzl`.

The Store installs stable releases by default. To try a development build, choose the dev channel. Every push to `main` publishes `v<version>-dev.<run number>` there. Maintainers publish a stable release by tagging a commit on `main` with `v<version>` matching `gizlet.toml`.

### Screenshots and Store art

The game renders its own screenshots, cover and icon:

```sh
MATHPUZZLE_CAPTURE=shot.png MATHPUZZLE_SCENE=design ./target/debug/math-puzzle
```

Scenes include `title`, `levels`, `ruler`, `design`, `master`, `poly`,
`poly-stress`, `twin`, `tiles`, `three-color`, `source`, `color-source`,
`win`, `levels-graceful`, `title-more`, `magic`, `magic-expert`, `queens`, `queens-cover`,
`graceful`, `graceful-expert`, `cover` (1920×1080) and `icon` (1024×1024). Other screens capture at
1280×960. `scripts/store-art.sh` regenerates every image in `store/` and
`docs/screenshots/`.

To measure a crowded pentomino album at the handheld's resolution on a desktop:

```sh
MATHPUZZLE_SCENE=poly-stress MATHPUZZLE_WINDOW=640x480 \
  MATHPUZZLE_PROFILE_FRAMES=300 ./scripts/dev.sh run --release
```

The profile reports p95 work time through raylib batch submission and p95
full-frame time including buffer swap and pacing. Desktop timings do not
measure the handheld GPU.

## Key files

| Path | Contents |
| --- | --- |
| `src/ruler.rs` | The Missing Marks: levels, sparse-ruler logic, hints and drawing |
| `src/poly.rs` | Square Friends: polyomino enumeration, symmetry and the album |
| `src/tiling.rs` | Tiling Lab: piece placement, adjacency constraints and resumable boards |
| `src/magic.rs` | Magic Squares: sum and product squares, solver and hints |
| `src/queens.rs` | Queens: peaceful, guarding and no-three-in-line boards, solver and hints |
| `src/graceful.rs` | Graceful Trees: tree layouts, graceful labelling solver and hints |
| `src/tray.rs` | The number tray shared by the number puzzles |
| `src/app.rs` | Title, level paths, pause, win and source cards; Store cover and icon |
| `src/source.rs` | Puzzle credits and QR codes |
| `src/i18n.rs` | Every string in Chinese and English |
| `src/text.rs`, `src/gfx.rs`, `src/ui.rs` | Fonts, drawing kit and shared widgets |
| `src/input.rs` | Controls via `gizlet-device-input` and direction auto-repeat |
| `src/sound.rs` | Sound effects synthesized at start-up |
| `src/voice.rs` | Embedded voice guides and audio streaming |
| `src/music.rs` | Looping background music |
| `gizlet.toml` | Store and package metadata |
| `scripts/package.sh`, `scripts/pack.py` | Package builds |

## Add a puzzle

Pick a puzzle from MathPuzzle.com that a child can discover by playing, write
what they should find out, and add a module like `src/ruler.rs` with its own
`Source` entry so it is credited in the game and in `ASSETS.md`.

## License

MIT, see [LICENSE](LICENSE). Fonts use the SIL Open Font License or Apache License 2.0, and
some input and packaging code comes from The Little Prince (MIT); see
[ASSETS.md](ASSETS.md).
