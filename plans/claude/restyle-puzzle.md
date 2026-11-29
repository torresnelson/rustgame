# Restyle the puzzle games: Tetris, Merge, Lights

## Request

Improve the graphics of Tetris, Merge and Lights with the 8-bit home
console era as the reference, following the `rustgame-pixel-art` skill
and the shared `sandbox_ui::pixel` toolkit (Skyfire is the quality bar).
One strong pass per game; gameplay, rules, controls, sounds and hit areas
stay as they are. (Crates and Minesweeper were first planned here too and
moved to a separate change.)

## Shared approach

- Each game gets `palette.rs` (named `[dark, mid, light]` sub-palettes of
  master colours and a `Logo`) and `sprites.rs` (`.abc` art under
  `#[rustfmt::skip]`, an `all()` list for tests).
- A tiled backdrop over the whole canvas, a bevelled frame round the
  board lit from the top left, a pixel logo with a tagline, the existing
  `draw_box` HUD panels, and a dimmed (dithered) board under pause, win
  and game over boxes with GOLD headings.
- Each game keeps its own family colour so they read apart: Merge violet
  diamonds and a lavender frame, Lights a riveted steel panel on a
  perforated grille, Tetris a quilted backdrop and a stone well.
- Merge and Lights start straight into play (no title screen to tap
  through, which would change the controls), so their logo, tagline and
  legend live in the side or top panel. Tetris's menu is its title screen.

## Per game

- **Merge**: chunky tiles with a drop shadow, clipped corners, bevel and
  glint, in an 11-step ramp from earth browns through reds and violets to
  blues and greens, gold for 2048, silver beyond. Slots sunk into a tray
  in a raised frame. New tiles grow in; merged tiles swell by `SWELL` px
  and throw sparks for `POP_MS`. `merge_core::merges` (new, pure, tested)
  says where merges land. The help sits in a HOW TO box with the ramp.
- **Lights**: a riveted steel panel; each lamp a lit glass sphere sunk in
  a socket. Lit lamps glow onto the panel (dithered); the lamps a press
  just switched flare (on) or cool like embers (off) for `TOGGLE_MS`. The
  game gets `update(now_ms)` for that (look only).
- **Tetris**: original per-piece palettes (not any official colours),
  bevelled blocks with a sunken centre and glint, a stone-brick well with
  dark and light columns, rows about to clear blinking white and then
  dithered, a logo title screen with a tagline, a blinking prompt and a
  row of piece blocks, menu blocks falling dimmed behind. The private
  `draw.rs` copies stay (its `Paint` view for the centred menu needs
  them), now with master colours only; `shade` goes.

## Constants (new, look only)

| Game | Constant | Value | Why |
| --- | --- | --- | --- |
| merge | `SWELL` | 3 px | a merged tile pops past its slot, inside the 8 px gap |
| merge | `FRAME` | 5 px | raised frame inside the 8 px board margin |
| lights | `TOGGLE_MS` | 160 ms | about 10 steps of flare after a press |
| lights | `GLOW` | 3 px | half the 6 px gap |
| tetris | `FRAME` | 5 px | the well frame the layout already reserves |

## Tests

Per game: `screenshots`, every sprite passes `Sprite::check`, every
palette and logo colour is a master colour, texts drawable, nothing on the
board draws outside it, plus a test for each effect (merge pop, lamp
flare, line clear flash).
