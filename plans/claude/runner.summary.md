Add Runner, an endless side-scroller

- Add `crates/runner-core`: a runner with a tapped hop (32 px, 23
  steps) and a held jump up to a cap (`HOLD_BOOST` for at most
  `HOLD_STEPS`: 65 px, 37 steps), ducking that shrinks the hit box and
  dives in the air, a jump buffer, a speed that ramps with distance
  (`speed_at`, 3 to 6 px per step over 36 000 px), and a seeded course
  (`Course`) of blocks, gaps and flyers with gems, spaced and sized from
  the speed at each obstacle so it can always be cleared
- Test the rules without an engine: hop and held jump heights, the hold
  cap, letting go, gravity and the fall cap, the jump buffer, ducking,
  dives, flyers, blocks, gaps, a toe on the edge, gems, the speed ramp,
  scoring and ticks, deterministic courses, the easy start, spacing, and
  clearability: a full jump clears every block at every speed and the
  widest gap with room to spare, `MIN_SPACING_STEPS` fits a full jump
  plus `LAND_STEPS`, and an autopilot that only looks ahead runs 56 000
  px (past top speed) on 20 seeds without a crash
- Add `games/runner`: ready, playing, paused and over screens, landscape
  (DUCK left, JUMP right) and portrait (JUMP over DUCK) layouts, keys
  (space, up, W jump; down, S duck; enter, p, m, esc), touch (a press
  anywhere jumps and holding goes higher, DUCK ducks, swipes down and up
  swap the two), a robot runner, flapping flyers, gems and parallax
  hills, banners every 500 m and on a new best, the best saved under
  `runner.best` (also on Esc on the desktop)
- Add 8-bit sounds: jump, land, duck, gem, tick (every 100 m), best,
  hit, fall, start, pause, resume and over, with `m` to mute
- Register the game in the workspace, `xtask` `GAMES` (landing page and
  `/runner/`), the README, the `pages.yml` comment and the widgets doc

## Deferred

- Not played on a phone or a desktop window here; layouts, input and
  screens are covered by the draw, layout and input tests

## Stats

- 1 commit, 2 new crates (`runner-core`, `runner`)
- 652 tests passing (23 in `runner-core`, 17 in `runner`), 0 failed
- `checks.sh`: fmt, clippy (native and `wasm32`), tests, docs and the
  `wasm32` build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
