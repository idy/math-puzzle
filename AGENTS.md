# Math Puzzle House

Math puzzles from introductory experiments to expert tiling challenges, each adapted from MathPuzzle.com and credited in the game, in Rust + raylib for Gizlet handhelds and desktops. Setup, controls, and key files are in [README.md](README.md).

## Commands

Run these from the repository root. `./scripts/dev.sh test` must pass before each commit. Also run `./scripts/dev.sh package` after changing the build, packaging, assets, or `gizlet.toml`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the game in a desktop window |
| `./scripts/dev.sh build` | Builds the desktop executable with the committed `Cargo.lock` |
| `./scripts/dev.sh test` | Runs unit tests, glyph coverage and scripted playthroughs without a display |
| `./scripts/dev.sh package` | Writes the `.gzl` packages declared in `gizlet.toml` to `dist/` |

Run `cargo fmt` and `cargo clippy` before committing. After changing anything drawn, render the affected scenes with `MATHPUZZLE_CAPTURE` and look at them.

## Gizlet rules

- `gizlet.toml` describes the app for the Store and devices, as the [format specification](https://github.com/gizlet/gizlet/blob/main/docs/gizlet-toml.md) defines. Keep `id`, the package targets, and the save layout compatible with released versions.
- Every push to `main` publishes `v<version>-dev.<run number>` to the Store's dev channel. Pull requests build and test only. For a stable release, tag a commit on `main` with `v<version>` matching `gizlet.toml`, then raise the plain version for the next development cycle.
- Design for the R36S: a 640×480 screen, every screen usable with the D-pad, A, and B, and keyboard equivalents on desktop. Controls follow `gizlet-device-input` (`GIZLET_INPUT_CONFIG` and, without a mapping file, `GIZLET_SWAP_AB`).
- Keep saves and app state under `GIZLET_SAVE_DIR`. Choose localized text from `GIZLET_LANG`.
- Ship only code and assets the project may redistribute. Record each third-party asset in `ASSETS.md` and keep the license notices of copied code.
- Keep `README.md` and this file current when commands, controls, structure, or rules change.

## Project rules

- Every puzzle credits its MathPuzzle.com source in `src/source.rs`, `ASSETS.md` and the README. Describe the source accurately: say "inspired by" unless the page poses the same question.
- Write the game's own text and art; do not copy text or images from MathPuzzle.com.
- Every string lives in `src/i18n.rs` in both languages. The glyph test checks the title faces and rayui's bundled UI faces.
- Keep puzzle rules testable without a window: scenes update from `Input` and `Lang` only.

Started with [gizlet/skill](https://github.com/gizlet/skill) at dd6ae9c3b94e87efa377e233f9e7d8069fc4c3de. Use its migration guide to adopt newer conventions.
