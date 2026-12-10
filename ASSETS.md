# Assets and borrowed code

The game draws its own artwork and synthesizes sound effects at launch. The
Store icon, cover and screenshots are rendered by the game itself
(`MATHPUZZLE_SCENE`, see the README).

| Item | Source | License | In the repository |
| --- | --- | --- | --- |
| Varela Round | [google/fonts `ofl/varelaround`](https://github.com/google/fonts/tree/main/ofl/varelaround) | SIL OFL 1.1 | `assets/fonts/VarelaRound-Regular.ttf`, `assets/fonts/VarelaRound-OFL.txt` |
| ZCOOL KuaiLe | [google/fonts `ofl/zcoolkuaile`](https://github.com/google/fonts/tree/main/ofl/zcoolkuaile) | SIL OFL 1.1 | `assets/fonts/ZCOOLKuaiLe-Regular.ttf`, `assets/fonts/ZCOOLKuaiLe-OFL.txt` |
| Shared UI text | [rayui v0.4.1](https://github.com/gizlet/rayui/tree/v0.4.1) | MIT | Cargo dependency, notice packaged in `licenses/rayui-MIT.txt` |
| Bundled UI fonts: Inter, Space Grotesk, Droid Sans Fallback | [rayui fonts](https://github.com/gizlet/rayui/tree/v0.4.1/fonts) | SIL OFL 1.1 (Inter and Space Grotesk), Apache 2.0 (Droid) | Embedded by rayui, notices packaged in `licenses/` |
| Controls and input mapping | [gizlet-device-input v1.4.2](https://github.com/gizlet/device-input/tree/v1.4.2) | MIT | Cargo dependency, notice packaged in `licenses/gizlet-device-input-MIT.txt` |
| Input repeat and packaging code | [The Little Prince](https://github.com/li3g/little-prince) | MIT | `src/input.rs`, `scripts/`; notice in `third_party/little-prince-LICENSE.txt` |

The MP3 voice guides in `assets/voice/` use original scripts. Forge generated
the Mandarin narration with Doubao Seed TTS 2.0 and the English narration
with ElevenLabs Multilingual v2, except the English guides of the puzzles
added in 0.3.8 (`coins-en.mp3`, `dice-en.mp3`, `packing-en.mp3`,
`rolling-en.mp3`) and 0.3.9 (`sliding-en.mp3`, `kobon-en.mp3`), voiced by
MiniMax speech-2.8-hd. All were loudness-normalized and converted to mono MP3
with ffmpeg.

The looping background music in `assets/music/` (`bright.mp3` for the
introductory screens, `focus.mp3` for advanced and expert levels) was generated
by Forge with ElevenLabs Sound Effects v2 from original text prompts, then
loudness-normalized and converted to mono MP3 with ffmpeg.

## Puzzle sources

The puzzle ideas come from [MathPuzzle.com](https://www.mathpuzzle.com/) by
Ed Pegg Jr. and are credited on each puzzle's "Where this puzzle comes from"
card. The game's levels, rules, text and art are our own; no text or images
from MathPuzzle.com are copied.

| Puzzle | Source |
| --- | --- |
| The Missing Marks | Ed Pegg Jr., [“Math Games: Rulers, Arrays, and Gracefulness”](https://www.mathpuzzle.com/MAA/30-Rulers%20and%20Arrays/mathgames_11_15_04.html), 2004, and the Sparse Rulers notes on the [MathPuzzle.com](https://www.mathpuzzle.com/) front page |
| Square Friends | The [Polyforms page](https://www.mathpuzzle.com/polyom.htm) on MathPuzzle.com |
| Tiling Lab | Pentomino tiling references on the [Polyforms page](https://www.mathpuzzle.com/polyom.htm). The boards are our own choices among classic pentomino rectangles, the 8×8 board with a central hole (whose 65 tilings Dana Scott counted in 1958) and two 5×6 boxes. The expert board follows the shared-edge rule from Ed Pegg Jr.'s three-color puzzle with assistance from Patrick Hamlyn, using a newly designed board and piece set. |
| Magic Squares | Ed Pegg Jr., [“Math Games: Times Square Magic”](https://www.mathpuzzle.com/MAA/43-Multiplicative%20Magic%20Squares/mathgames_11_07_05.html), 2005 |
| Queens | Ed Pegg Jr., [“Math Games: Chessboard Tasks”](https://www.mathpuzzle.com/MAA/36-Chessboard%20Tasks/mathgames_04_11_05.html), 2005 |
| Graceful Trees | Ed Pegg Jr., [“Math Games: Rulers, Arrays, and Gracefulness”](https://www.mathpuzzle.com/MAA/30-Rulers%20and%20Arrays/mathgames_11_15_04.html), 2004 |
| Balance Detective | Inspired by Ed Pegg Jr.'s [TROY](https://www.mathpuzzle.com/coin.html), a two-player coin-weighing game, 1999 |
| Rock-Paper-Scissors Dice | Ed Pegg Jr., [“Math Games: Tournament Dice”](https://www.mathpuzzle.com/MAA/39-Tournament%20Dice/mathgames_07_11_05.html), 2005: the column's red, green and blue dice and their reversal with two dice. The Lo Shu dice, Efron's four dice (which the column mentions) and the design level are our additions. |
| Squares in a Box | Inspired by Ed Pegg Jr., [“Math Games: Square Packing”](https://www.mathpuzzle.com/MAA/06-Square%20Packing/mathgames_12_01_03.html), 2003; the best known boxes come from Erich Friedman's survey “Packing Unit Squares in Squares”. |
| Rolling Block | Inspired by Robert Abbott's and Erich Friedman's rolling-block mazes, presented in Ed Pegg Jr., [“Math Games: Multi-state Mazes”](https://www.mathpuzzle.com/MAA/05-Multi-state%20Mazes/mathgames_11_24_03.html), 2003. The boards are our own, the last three found by computer search. |
| Sliding Blocks | Inspired by Ed Pegg Jr., [“Math Games: Sliding-block Puzzles”](https://www.mathpuzzle.com/MAA/31-Sliding%20Block%20Puzzles/mathgames_12_13_04.html), 2004. The first three boards are our own warm-ups; levels 4–6 feature the classic 1909 Dad's Puzzler, Klotski and Gil Dogon's 2004 Super-Century. |
| Kobon Triangles | Ed Pegg Jr., [“Math Games: Kobon Triangles”](https://www.mathpuzzle.com/MAA/45-Kobon/mathgames_02_08_06.html), 2006 (on Kobon Fujimura's triangle problem from Martin Gardner's column). Reference arrangements for 3, 4, 5, 6, 7 and 9 lines are computed and quantized independently for handheld play. |
