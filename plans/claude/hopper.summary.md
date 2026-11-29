Add Hopper, a lane-crossing arcade game

- Add `crates/hopper-core`: a 13 x 13 field of 20 px cells (goal bank
  with five slots, five river lanes of logs and lily pads, a safe strip,
  five road lanes of cars and trucks, the start strip), one hop per input
  with a rest of `HOP_STEPS` and one buffered hop, platforms that carry
  the hopper, deaths by traffic, water, being swept off the field, the
  hedge or a filled slot, and the 30 s crossing timer, scoring for new
  rows, goals, time left and a full bank, three lives, and levels faster
  by `SPEEDUP` up to `MAX_SPEED_FACTOR` (`Field::step`)
- Lay each lane out as evenly spaced items over a period of the field
  width plus the item length plus a cell, so items leave the field whole
  before they wrap; phases come from a seed
- Test the rules without an engine: hops and bounds, the buffered hop,
  row points, near misses and hits, riding, drowning, sweeping, goals
  with the time bonus, the hedge, level clear and speed-up, the timer,
  deaths and game over, wrapping, determinism, and a look-ahead autopilot
  that clears every level up to the speed cap for five seeds without a
  death
- Add `games/hopper`: ready, playing, paused and over screens, landscape
  and portrait layouts (`<` `>` and UP DOWN beside the field when wide, a
  cross of hop buttons under it when upright), keys (arrows, WASD, enter,
  space, p, m, esc), swipes and taps beside the hopper, a timer bar,
  banners, 8-bit sounds (hop, splash, squash, goal, level, start, pause,
  resume, over) with a mute key, best score saved under `hopper.best`,
  also on Esc on the desktop
- Register the game in the workspace, `xtask` `GAMES` (landing page and
  `/hopper/`), the README, the `pages.yml` comment and the widgets doc

## Deferred

- Not played on a phone or a desktop window here; layouts and screens are
  covered by the draw and layout tests and a look at rendered frames
- No sinking platforms or extra lives; easy to add later in the core

## Stats

- 1 commit, 2 new crates (`hopper-core`, `hopper`)
- 691 tests passing after the rebase onto Runner (21 in `hopper-core`,
  18 in `hopper`), 0 failed
- `checks.sh`: fmt, clippy (native and `wasm32`), tests, docs and the
  `wasm32` build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
