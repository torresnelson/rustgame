Add Lights, a 5x5 toggle puzzle

- Add `crates/lights-core`: `press` toggles a cell and its four
  neighbours; `Puzzle::new` deals by pressing random cells of a dark grid,
  so every grid can be solved; `solve` finds the fewest presses by GF(2)
  elimination, which gives each grid its `par` (deals need at least
  `MIN_PAR` = 7)
- Add `games/lights`: tap or click a cell to press it, arrows or WASD and
  space or enter on the desktop, RESET and NEW buttons; landscape and
  portrait layouts with big thumb buttons upright; gaps between cells go
  to the nearest cell for fingers
- Count moves and keep the best (fewest moves) under `lights.best`, saved
  only when a solve beats it
- Add 8-bit sounds made with `crates/sfx`: a click per press, a chime for
  the solving press, a two-note jingle for a deal or reset; m mutes (s is
  "down" in WASD) and shows "SOUND OFF"
- Register the game in the root `Cargo.toml`, the `xtask` `GAMES` table
  and site tree, the `pages.yml` comment and the `widgets` module doc;
  update the README game list, controls, layout, run list and the
  paragraph on games new to this repository

## Deferred

- No hint button, though `solve` could drive one
- No touch button for the sound
- Not played by a person: no display was available, so the screens are
  covered by the draw tests and the browser build only

## Stats

- 1 commit
- 591 tests passing (11 in `lights-core`, 15 in `lights`), 0 failed
- `checks.sh`: fmt, clippy (native and `wasm32`), tests, docs and the
  `wasm32` build all pass
- `cargo xtask build-web lights`: 5.1 MB wasm

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
