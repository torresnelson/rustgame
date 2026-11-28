Add Crates, a box-pushing puzzle

- Add `crates/crates-core`: a grid of walls, floor and goals, a worker
  that pushes one crate at a time (no pulling, no crate into crate),
  unlimited undo, restart, move and push counts, `Sound` events, best
  moves per level as a line of numbers (`best_text`, `parse_bests`,
  `record`) and unlocking (`unlocked`)
- Add 15 original levels in plain text (`levels.txt`, header
  `; NAME MOVES`), from 1 crate in 3 moves to 4 and 5 crates in 41 to 60
  moves; a bounded breadth-first search in the tests proves each is
  solvable in exactly its stated fewest moves
- Add `games/crates`: play screen with LEVEL, MOVES and BEST, a solved
  box, a level select of unlocked levels, 8x8 pixel sprites, landscape
  and portrait layouts, keys, swipes that keep walking while dragged,
  UNDO, RESTART and LEVELS buttons, a repeating d-pad in portrait, and
  saves under `crates.best`
- Add sounds made in code (`sounds.rs`): step, push, goal, bump, undo,
  solved; `m` mutes (`s` is down in WASD)
- Register the game in the workspace, `xtask` `GAMES` (`/crates/`), the
  README and the `pages.yml` comment

## Deferred

- Played through the tests and the web build only, not on a phone
- No move animation; moves are instant like the other grid games

## Stats

- 1 commit, 2 new crates (`crates-core`, `crates`)
- 35 new tests (16 in `crates-core`, 19 in `crates`); full checks in the
  PR description

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
