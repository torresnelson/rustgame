# Lights

A new puzzle game: a 5x5 grid of lights. Pressing a cell toggles it and its
four neighbours (up, down, left, right; fewer on the edges). The grid is
solved when every light is off. Moves are counted and the best (fewest
moves) is kept. It plays on the desktop and in the browser, phones
included, like the other games.

## Rules crate: `crates/lights-core`

- `Board = [[bool; 5]; 5]`, `true` is lit; `DARK` is the goal.
- `press(board, row, column)` toggles the cross; off-grid presses do
  nothing.
- Only a quarter of the 2^25 patterns can be solved on 5x5 (the press
  matrix has a two-dimensional kernel). So `Puzzle::new` presses each cell
  of a dark grid with chance 1/2: undoing those presses always works.
- `solve(board)` is Gauss-Jordan elimination over GF(2), one equation per
  cell, bits in a `u64` (25 presses plus the right-hand side). The two
  free presses are tried both ways (four answers) and the shortest is
  kept. It returns `None` for unsolvable grids.
- `par` is the length of that shortest answer, shown in the game.
- `MIN_PAR = 7`: a new grid needs at least seven presses, so a deal is
  never trivial; a deal below it is thrown away and dealt again.
- `Puzzle { start, board, moves, par }`; `press` counts a move and stops
  once solved; `reset` goes back to `start` with zero moves.

## Game crate: `games/lights`

- Merge's shape: a `Lights` resource with the `Game` and both layouts, and
  one `Update` system mapping keys and pointer presses to events.
  Turn-based, so there is no clock and no fixed steps.
- Input: a tap or left click presses the cell under it, acting on press
  (not release) so it feels instant. Gaps between cells go to the nearest
  cell, so a finger between two cells still presses one. A right click does
  nothing. Arrows or WASD move a cursor (the first key only shows it);
  space or enter press under it. RESET (r) restarts the same grid; NEW (n)
  deals another. Once solved, a tap on the grid or enter deals a new one.
  m turns the sound off and on. Esc quits on the desktop and does nothing
  in the browser (there is nothing to pause; Merge does the same).
- Best: `lights.best` through `sandbox_ui::storage`, where 0 means none
  yet. A solve saves when there is no best or it took fewer moves; a tie
  does not save.
- Layouts:
  - Landscape 480x360: the grid at (16, 16, 328, 328) with 58 px cells;
    MOVES, BEST and PAR boxes, help, then RESET and NEW down the right.
  - Portrait 360x640: the title, the three boxes in a row, the grid at
    (12, 112, 336, 336) with 60 px cells, and big RESET and NEW thumb
    buttons under it.
- Drawing: lit cells are warm yellow tiles (`draw_tile`), unlit ones dark
  blue; the keyboard cursor is a green ring; when solved an "ALL DARK!"
  box shows the moves, titled NEW BEST when it was one.

## Sound

Added when porting onto the current master, in the pinball and rocks
pattern (`crates/sfx`, `sandbox_ui::audio`). The sounds are UI events, so
the game crate pushes names itself and the rules crate has no `Sound` enum.

- `press`: a 35 ms thin square click falling 1400 -> 1100 Hz, for every
  press that does not solve the grid.
- `solved`: a rising triangle arpeggio C5 E5 G5 C6, instead of the click,
  for the press that turns the last light off.
- `deal`: two short pulse notes for NEW, RESET, the tap that deals after a
  solve, and turning the sound back on.
- Mute is m, not s as in pinball and rocks: s is already "down" in WASD.
  "SOUND OFF" shows in the side column (landscape) or under the help
  (portrait) while it is off. The help lines moved up 6 px in landscape to
  make room.

## Registration

- Root `Cargo.toml` `lights-core` workspace dependency; `xtask` `GAMES`
  entry (`lights`) and site tree doc line; the `pages.yml` comment; the
  `widgets` module doc; README game list, controls, layout, run list and
  the paragraph on games new to this repository.

## Not included

- Hints, which `solve` could provide.
- A touch button for the sound; on a phone it stays on.
