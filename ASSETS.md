# Assets and borrowed code

The game draws its own artwork and synthesizes sound effects at launch. The
Store icon, cover and screenshots are rendered by the game itself
(`MATHPUZZLE_SCENE`, see the README).

| Item | Source | License | In the repository |
| --- | --- | --- | --- |
| Varela Round | [google/fonts `ofl/varelaround`](https://github.com/google/fonts/tree/main/ofl/varelaround) | SIL OFL 1.1 | `assets/fonts/VarelaRound-Regular.ttf`, `assets/fonts/VarelaRound-OFL.txt` |
| ZCOOL KuaiLe | [google/fonts `ofl/zcoolkuaile`](https://github.com/google/fonts/tree/main/ofl/zcoolkuaile) | SIL OFL 1.1 | `assets/fonts/ZCOOLKuaiLe-Regular.ttf`, `assets/fonts/ZCOOLKuaiLe-OFL.txt` |
| Input, evdev, font atlas and packaging code | [The Little Prince](https://github.com/li3g/little-prince) (evdev from gizlet/os's launcher) | MIT | `src/input.rs`, `src/evdev.rs`, `src/text.rs`, `scripts/`; notice in `third_party/little-prince-LICENSE.txt` |

The MP3 voice guides in `assets/voice/` use original scripts. Forge generated
the Mandarin narration with Doubao Seed TTS 2.0 and the English narration
with ElevenLabs Multilingual v2.

## Puzzle sources

The puzzle ideas come from [MathPuzzle.com](https://www.mathpuzzle.com/) by
Ed Pegg Jr. and are credited on each puzzle's "Where this puzzle comes from"
card. The game's levels, rules, text and art are our own; no text or images
from MathPuzzle.com are copied.

| Puzzle | Source |
| --- | --- |
| The Missing Marks | Ed Pegg Jr., [“Math Games: Rulers, Arrays, and Gracefulness”](https://www.mathpuzzle.com/MAA/30-Rulers%20and%20Arrays/mathgames_11_15_04.html), 2004, and the Sparse Rulers notes on the [MathPuzzle.com](https://www.mathpuzzle.com/) front page |
| Square Friends | The [Polyforms page](https://www.mathpuzzle.com/polyom.htm) on MathPuzzle.com |
| Tiling Lab | Pentomino tiling references on the [Polyforms page](https://www.mathpuzzle.com/polyom.htm). The expert board follows the shared-edge rule from Ed Pegg Jr.'s three-color puzzle with assistance from Patrick Hamlyn, using a newly designed board and piece set. |
*** Add File: /Users/idy/Repos/github.com/idy/math-puzzle/store/about.en.md
# Math Puzzle House

A house of small math toys for children, about 5 to 9, to play with a parent.
Every puzzle starts from an idea on [MathPuzzle.com](https://www.mathpuzzle.com/)
and says where it comes from.

## The Missing Marks

A ruler has lost most of its marks: only 0, 1, 4 and 6 are left. Can it still
measure a caterpillar 3 cm long? Slide the caterpillar until both ends touch a
mark, and the game shows why: 4 − 1 = 3. Later you design your own rulers with
as few marks as possible, and every length you can measure lights up.

## Square Friends

Place squares that hold hands edge to edge. Each new shape goes into the album.
Build one you already have and it turns and flips on screen until it matches
its twin, because a turned or flipped shape is the same shape. Three squares
make 2 shapes, four make 5, five make 12.

## Tips

- Stuck? Press X for a hint.
- Press Y on any puzzle to see where it comes from, with a QR code to the
  original page.
- Take turns: let your child hide a mark or build a shape, then you guess.

## Credits

Puzzle ideas by Ed Pegg Jr. on MathPuzzle.com. Fonts: Varela Round and
ZCOOL KuaiLe (SIL OFL). Code, art and sound are original and MIT-licensed:
[github.com/idy/math-puzzle](https://github.com/idy/math-puzzle).
