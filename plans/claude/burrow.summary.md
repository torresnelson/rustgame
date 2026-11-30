Add Burrow, a tunnel-digging arcade game

- Add `crates/burrow-core`: a 24 x 14 grid of dirt and tunnel with
  crystals and gold, smooth cell-to-cell movement (`Mover`), digging,
  crystal streaks, boulders that rest, wobble, fall, crush and break into
  gold, sideways pushes into empty tunnel only, beetles out of a corner
  den (walkers path by breadth-first search, diggers tunnel straight at
  the player for a while, capped), a recharging shot that travels only
  along open cells, lives, extra lives, level clear by crystals or by
  enemies, and harder rules per level
- Add `level.rs`: seeded generation with a safe spawn pocket, no boulder
  over, beside or next to the spawn or by the den, every boulder on dirt
- Add `thumbs.rs`: a 4-way thumbstick with a dead zone and per-finger
  controls (`Thumbs<Id>`), as pure functions
- Add `games/burrow`: landscape and portrait layouts, keys (newest
  direction wins), two-thumb touch, pause and resume with sounds, P
  starts from the ready screen, Esc keeps a new best on the desktop and
  pauses in the browser, best score saved
- Add the art with `sandbox_ui::pixel`: layered soil with dithered
  seams, lit tunnel edges, boulders embedded in the earth, a three-layer
  mole in a miner's helmet, walker and digger beetles, crystals that
  glint, gold piles, bursts and points, a night sky and grass strip, a
  BURROW logo and a title legend
- Add 18 sounds made with `sfx`, the dig sound throttled
- Register the game in the root `Cargo.toml`, the xtask `GAMES` table
  (Arcade, 1P, touch) and its module doc, the README, `pages.yml` and the
  `widgets` doc

## Stats

- 1 commit
- burrow-core: 45 tests; burrow: 25 tests (including `screenshots`)
- scoped checks pass locally (fmt, clippy, tests for `burrow-core`,
  `burrow` and `xtask`: 93 tests); CI runs the full suite with wasm32

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
