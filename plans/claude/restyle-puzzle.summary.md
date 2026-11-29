Restyle Tetris, Merge and Lights

- Give each game `palette.rs` (named master-colour sub-palettes and a
  `Logo`) and `sprites.rs` (`.abc` art), drawn with `sandbox_ui::pixel`.
- Merge: tiled diamond backdrop, raised lavender frame, slots sunk in a
  tray, chunky bevelled tiles with shadow and glint on a warm-to-cool
  ramp (gold 2048, silver beyond), merged tiles swell and spark, new
  tiles grow in, a logo and tagline, a HOW TO box with the colour ramp,
  boards dimmed under the end boxes.
- Add `merge_core::merges` (pure, tested) for where merges land.
- Lights: perforated grille backdrop, riveted steel panel, glass lamps
  (lit spheres) in sunken sockets, lit lamps glowing onto the panel, a
  press's cross flaring or cooling like embers for `TOGGLE_MS`; the game
  gets `update(now_ms)` for that, wired in `main.rs`.
- Tetris: original per-piece three-colour palettes, bevelled blocks with
  a sunken centre and glint, a stone-brick well with shaded columns, rows
  about to clear blinking white then dithered, a logo title screen with a
  tagline, a two-thirds blinking prompt and a row of piece blocks, dim
  blocks falling behind, gold headings over a dimmed well; `draw.rs`
  uses master colours only and drops `shade`.
- Update the three landing card pictures in the xtask `GAMES` table.
- Add tests: `screenshots`, sprites pass `Sprite::check`, palettes and
  logos are master colours, texts drawable, nothing draws outside the
  board, merge pop, lamp flare, line clear blink, piece palettes.

## Deferred

- Crates and Minesweeper moved to a separate change.
- Merge and Lights start straight into play, so they get a logo,
  tagline and legend in their panels rather than a tap-through title
  screen (which would change the controls).

## Stats

- Commits: 3 (one per game) plus this record.
- Checks: scoped native `checks.sh --no-wasm` for the touched crates; CI
  runs the full suite with wasm32.

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
