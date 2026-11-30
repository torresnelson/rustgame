Add Blast, a grid-maze lantern-bomb game

- Add `crates/blast-core`: a 15 x 13 quarry grid (wall round it, pillars
  on even cells, seeded sandstone blocks, every spawn corner's L kept
  free) in exact integer units (`SUB` 16 per pixel); miners walk at
  `WALK_SPEED` 1 px/step (a cell in 16 steps, up to 1.75 px with three
  speed-ups) with corner assist (`ASSIST` 10 px into the next lane) and a
  second held way tried when the first is blocked
- Drop lantern-bombs on the miner's cell up to its capacity; after
  `FUSE_STEPS` 150 they burst in a cross of the range for `FLAME_STEPS`
  30: arms stop before walls, pillars and stones, and on the first block
  (which crumbles for 30 steps, then shows what it hid), bomb (which
  bursts in the same step, chaining) or pickup (which burns); bombs block
  every walker except the miner who just dropped one, until it steps off
- Add pickups with caps: bombs up to 6, range 2 to 7, three speed-ups
- Add the solo levels: slimes wander, bats chase a miner seen in a clear
  line within 6 cells, wisps (from level 4) drift through blocks; the
  exit hides under a block and works only once revealed and every enemy
  is gone; 200 s clock with a hurry at 30 s, time up costs a life; three
  lives; score for blocks, pickups, enemies and 10 per second left
- Add versus: last miner standing wins the round, decided `SETTLE_STEPS`
  45 after the first catch so both caught in the same flames is a draw;
  first to 3 wins; from 60 s left a stone falls every 30 steps along a
  spiral over the two outer rings; time up with both standing is a draw
- Add `blast_core::stick`, a 4-way thumbstick with a dead zone and a
  second way for diagonals; sounds as events, one of each kind per step
- Add `games/blast`: a ready screen picking 1P or 2P (1, 2, arrows,
  enter, space, p or a tap), pause and resume with sounds, q or MENU back
  to the ready screen, esc quits on the desktop keeping a new best and
  pauses in the browser, m mutes; landscape 432 x 240 and portrait
  256 x 456 layouts; touch via `control_at` (alone the left half walks,
  the right half drops; in versus each player owns a half with a stick
  and a BOMB button, player 2 turned to face them upright), each finger
  keeping the control it landed on
- Draw an original 8-bit night quarry with `sandbox_ui::pixel`: gravel,
  granite wall and pillars, sandstone blocks with shadows, an exit hatch,
  gold pickup tablets, caged lanterns with flickering flames and fizzing
  wicks, flame crosses, crumbling blocks, slimes, bats, wisps, helmeted
  miners in blue and lavender, falling squeeze stones, banners and a
  graded logo; a `screenshots` test covers every screen
- Add 18 sounds made with `crates/sfx`
- Register the game in the root `Cargo.toml`, the `xtask` `GAMES` table
  (Arcade, 1P and 2P, Touch, after Arena) and site tree, the `pages.yml`
  comment and the `widgets` module doc; update the README game list,
  new-games paragraph, controls, layout and run list

## Deferred

- No touch button for the sound
- Time up alone costs a life rather than sending in extra enemies
- Not played by a person: no display was available, so the screens are
  covered by the draw tests, the screenshots and CI's browser build

## Stats

- 1 commit
- 37 tests in `blast-core` and 28 in `blast`, all passing; 23 in `xtask`
- `checks.sh -p blast-core -p blast -p xtask --no-wasm` locally (fmt,
  clippy, tests, docs); CI runs the full set with the `wasm32` build

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
