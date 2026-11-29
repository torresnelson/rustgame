# Restyle the board and toy games

Request: give Four in a Row and Sand Simulator the 8-bit
home console look of the `rustgame-pixel-art` skill (Skyfire is the
quality bar), one strong pass each, with the shared `sandbox_ui::pixel`
toolkit. Gameplay, rules, simulation, controls, sounds and hit areas stay
as they are; drawing stays cheap on the big sand grid. (Game of Life was
first in this group and moved to its own branch.)

## Shared

- Each game gets `palette.rs` (master colours only, named sub-palettes
  `[dark, mid, light]`, a title `Logo`), `sprites.rs` (rows of `.abc`),
  and its drawing moves to `game/draw.rs`.
- Title screens use `pixel::logo`, a tagline, a prompt blinking on two
  thirds of the time and a short legend where it helps.
- A `screenshots` test per game (`RUSTGAME_SHOTS`), before and after
  shots of every screen in both layouts.
- Tests: every sprite passes `Sprite::check`, every sub-palette is master
  colours, every screen draws in both layouts, nothing on the field draws
  outside it, every text is drawable.
- Landing card `picture`s redrawn with the existing `PALETTE` letters.

## Four in a Row

- A table of dark wooden planks (seams, joints, grain placed by `hash`).
- The board: a black drop shadow, a bevelled blue frame, a hollow behind
  the face; the discs are drawn behind the face, which is strips between
  the holes plus a `FACE` sprite per hole (lip shadowed top left, lit
  bottom right), so a falling disc shows only through the holes.
- Discs: an 18 x 18 `DISC` sprite at scale 2 (rim, lit edge, groove,
  glint), red `[MAROON, SCARLET, SALMON]`, yellow `[BROWN, GOLD, CREAM]`.
- A landed disc springs up 4, 6, 4, 2 px over a few steps (`landed`,
  display only; the core and the landing sound are unchanged).
- The winning discs flash with `flash(palette)` and a glowing bar joins
  them (gold and white on, brown and gold off).
- A result banner opens in the cursor row (`banner::opening`, `plate`):
  green for a win, red for a loss, teal for a draw, the winner's disc
  colours for two players, with how to start the next game.
- Menu: the logo, a tagline, disc stacks as decoration, a disc marker on
  the chosen mode with a gold frame, blinking prompt.

## Sand Simulator

- Back wall `SPACE` with faint `DUSK` seams every 8 rows; a metal frame
  and a lip over the tool palette.
- Cells drawn as runs of one colour per row (empty cells show the wall
  in the same runs, so every pixel is written once), one-pixel top and
  bottom lines also in runs, then side edges and cracks on stone only:
  - sand: three tones from the grain's shade (speckled);
  - water: `BLUE` with `AZURE` ripples (a quarter dither shifting
    sideways over time), a lit `SKY` surface with moving `ICE` glints;
  - stone: `GREY` blocks with lit top and left edges, shadowed bottom and
    right edges where they meet other things, and a crack in one cell
    of four (by position, so they stay put).
- Tool palette: boxed buttons, tools with an 8 x 8 icon (pile, drop,
  blocks, eraser), the chosen tool and PLAY framed in gold.
- Title: graded logo, tagline, blinking prompt, a legend of the four
  tools, the credit, speckled dunes along the bottom. Pause: a boxed
  PAUSED with a GOLD heading.

## Performance

A throwaway probe (not committed) drew a full 160 x 120 world of four
materials in stripes 100 times, in the test profile (opt-level 1 for
workspace crates). The old one-rect-per-cell loop and the new runs cost
about the same: 0.62 to 0.87 ms against 0.69 to 0.93 ms per frame
(at opt-level 3 the runs were faster). Outlining the long key help line
cost 0.2 ms a frame, so it keeps a drop shadow; only the status line is
outlined.
