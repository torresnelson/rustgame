# Restyle Game of Life

## Request

Improve the graphics of Game of Life with the 8-bit home console era as
the reference, following the `rustgame-pixel-art` skill and the shared
`sandbox_ui::pixel` toolkit, with Skyfire, Snake, Bricks and Pinball as
the bar. One strong pass, then ship. Rules, simulation, controls, sounds
(there are none) and hit areas stay as they are.

## Shape

- `games/game-of-life/src/palette.rs`: sub-palettes `[dark, mid, light]`
  and single colours, all master colours, and the title `Logo`.
- `games/game-of-life/src/sprites.rs`: the cell bead, two afterglow
  frames and the grid pad, rows of `.abc` under `#[rustfmt::skip]`.
- `games/game-of-life/src/game/draw.rs`: all drawing moves here out of
  `game.rs`, which keeps layouts, input and the update.

## Design

- **Field**: the board stays at (0, 0), 50 x 50 slots of 12 px, 1 px
  apart, so `cell_at` and every hit area are unchanged. A dim circuit
  board: `SPACE` base, a fine `DUSK` grid in the 1 px gaps, a bold
  `SLATE` line every tenth cell with a small pad where bold lines cross,
  a `GREY` frame on the outer pixel. A cell is a 10 x 10 sprite inset 1
  px in its slot, so the frame and grid always show.
- **Cells**: a rounded bead lit from the top left. A newborn cell (born
  this generation, or drawn by hand) is a bright `GREEN`/`LIME`/`WHITE`
  spark; a cell that has lived longer is `FOREST`/`GREEN`/`LIME`; a cell
  that just died leaves a teal afterglow that shrinks over two
  generations (`AFTERGLOW = 2`).
- **Ages** (game crate only): `Ages`, one `i8` per cell, positive =
  generations alive, negative = afterglow left, 0 = dark. `next_age`
  is a pure function; `Ages::advance` runs once per generation (2500
  lookups), `set` on a hand toggle, `clear` on CLEAR, `settled` when a
  pattern loads (its cells count as steady). The `life` crate is
  untouched.
- **HUD**: the status strip is a `draw_box` with the status text, a
  seven-pip speed meter (green running, gold paused), the pattern name
  and the desktop keys. Buttons are boxes; RUN green, PAUSE gold, the
  speed buttons sky, CLEAR red, the rest white; labels keep their scales.
- **Info plate**: over an empty board, a blue plate says "TAP CELLS TO
  DRAW" (browser) or "CLICK CELLS TO DRAW"; it goes as soon as a cell
  lives.
- **Picker (title screen)**: the GAME OF LIFE logo between two gliders
  of cell sprites, a tagline, the pattern list in a "PATTERNS" box with
  a newborn cell as the cursor, the preview in a "PREVIEW" box drawn as
  lit beads on the board colour, the description, the START box, a
  three-line legend (newborn, alive, just died) and the old hint as a
  blinking prompt. `Game` keeps `now_ms` from `update` for the blink.

## Performance

Drawing goes in runs: the grid is 98 line fills plus 16 pads, each lit
cell a sprite of about 30 single-colour runs, and dark cells cost
nothing (before, all 2500 slots were filled every frame). Measured with
a throwaway probe (300 draws of a 30% random soup, 6 generations on,
dev profile): see the summary.

## Tests

Sprites pass `check` and frames share a size; every colour is a master
colour; cell sprites fit inside their slots (board size pinned);
nothing on the field draws outside it, and the frame and grid show with
every cell lit; every text is in the font; every screen draws in both
layouts, desktop and browser; the afterglow fades over `AFTERGLOW`
generations and a reborn cell is newborn; a blinker shows newborn,
steady and afterglow cells; ages follow the cells through steps, clear
and a hand toggle; a `screenshots` test for `shots.sh`.
