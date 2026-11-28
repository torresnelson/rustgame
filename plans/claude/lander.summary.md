Add Lander, a lunar-landing game

- Add `crates/lander-core`: a craft hull under gravity that turns and
  thrusts along its heading, a fuel tank, seeded jagged terrain per level
  with flat pads (48 px x1, 32 px x2, 22 px x4), landing rules on
  vertical speed, horizontal speed and tilt, scoring with the pad
  multiplier, the level and a fuel bonus, three craft, and levels with
  heavier gravity, rougher ground and fewer pads (`Mission::step`)
- Move the craft in substeps of at most 1 px with an exact overlap test
  (a hull corner under the ground or a ground corner inside the hull), so
  it cannot tunnel at any speed
- Test the rules without an engine: physics, fuel, sounds, each landing
  limit alone, feet off the pad, scoring, levels, retry and game over,
  terrain shape over 200 seeds x 10 levels, an autopilot that lands on
  every pad of 25 seeds x 8 levels, 1440 top-speed throws and a 2 px spike
- Add `games/lander`: ready, playing, paused and over screens, landscape
  and portrait layouts with big held `<`, `>` and THRUST buttons
  (multi-touch), readouts green when safe, banners, 8-bit sounds (thrust,
  landed, crash, low fuel, level, game over) with a mute key, best score
  saved under `lander.best`
- Register the game in the workspace, `xtask` `GAMES` (landing page and
  `/lander/`), the README, the `pages.yml` comment and the widgets doc

## Deferred

- Not played on a phone or a desktop window here; layouts and screens are
  covered by the draw and layout tests

## Stats

- 1 commit, 2 new crates (`lander-core`, `lander`)
- 565 tests passing after the rebase onto the other new games (18 in `lander-core`, 18 in `lander`), 0 failed
- `checks.sh`: fmt, clippy (native and `wasm32`), tests, docs and the
  `wasm32` build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
