Restyle Game of Life

- Split drawing into `palette.rs` (master colours, the title `Logo`),
  `sprites.rs` (cell bead, two afterglow frames, grid pad) and
  `game/draw.rs`, built on `sandbox_ui::pixel` and `widgets`
- Draw the board as a dim circuit board: fine grid in the gaps, a bold
  line every tenth cell with pads where they cross, a grey frame; the
  board, its slots and `cell_at` are unchanged
- Draw live cells as glowing beads lit from the top left: a newborn
  spark, a steady glow, and a teal afterglow that shrinks over two
  generations after a cell dies
- Keep the look history in the game crate as `Ages` (one `i8` per
  cell, `next_age` pure); the `life` crate is untouched
- Turn cell sprites into merged single-colour runs once (`LazyLock`)
  and fill them unclipped, and fill only the canvas under the field, so
  a busy board draws in about the same time as before
- Restyle the HUD (status box with a seven-pip speed meter, pattern
  name, keys), the buttons (RUN green, PAUSE gold, speed sky, CLEAR
  red) and add an info plate over an empty board
- Make the picker a title screen: logo between two gliders, tagline,
  boxed pattern list with a cell cursor, boxed preview of lit beads,
  START box, a three-line cell legend and the hint as a blinking prompt
- Upper-case catalogue texts when drawn and spell `%` as `PCT`, which
  the font lacks
- Redraw the landing card picture; note the restyle in the README
- Add tests: sprites well formed, master palette, cells fit their
  slots, nothing drawn outside the field, every text in the font, every
  screen in both layouts, afterglow fading, a blinker's three shades,
  ages following the cells, runs matching the sprites, and a
  `screenshots` test

## Stats

- Frame time (dev profile, 30% random soup 6 generations on, best of
  40 batches of 20 draws, shared machine): before about 0.41 ms per
  board frame; first draft 0.79 to 0.83 ms; after the run tables and
  single fill 0.43 ms
- `checks.sh --no-wasm -p game-of-life -p life -p xtask`: see the PR

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
