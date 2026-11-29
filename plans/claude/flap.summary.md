Add Flap, a one-button flying game

- Add `crates/flap-core`: a bat under `GRAVITY` 0.15 px/step^2 that each
  flap sets to `FLAP_SPEED` 2.8 px/step up (a 26 px rise), falls capped at
  `MAX_FALL` 4.5, and moves in substeps of at most 2 px tested as a circle
  against the column rectangles, the ceiling and the ground
- Generate gap centres from a seeded `Course`: each within `MAX_SHIFT`
  (60 px) of the last and `EDGE_MARGIN` from the roof and ground; ramp the
  gap from 96 to 72 px and the column speed from 1.5 to 2.1 px/step with
  the score
- Prove reachability in tests: a player tapping at most every 8 steps
  climbs over 60 px and drops over 90 px between columns at the hardest
  speed, and an autopilot limited to that pace passes hundreds of columns
  on 400 seeds at the easiest and the hardest settings
- Add `games/flap`: ready screen with the bat bobbing until the first
  flap, play, pause and game over with score and best; space, up, W, any
  click or a tap anywhere flaps; enter, or p on the ready screen, starts
  with the start sound; esc quits on the desktop keeping a new best and
  pauses in the browser; landscape and portrait layouts
- Draw an original night cave look: a purple bat sprite with two wing
  frames, stone block columns with slabs at the gap, a moon, stars and
  slow hills, a scrolling pebbled ground
- Add 8-bit sounds made with `crates/sfx`: flap, point, hit, game over,
  start, pause, resume and a new-best sting with a banner; s mutes and
  shows "SOUND OFF"
- Keep the best under `flap.best`, saved when a run beats it or on Esc
- Register the game in the root `Cargo.toml`, the `xtask` `GAMES` table
  and site tree, the `pages.yml` comment and the `widgets` module doc;
  update the README game list, controls, layout, run list and the
  paragraph on games new to this repository

## Deferred

- No touch button for the sound
- Not played by a person: no display was available, so the screens are
  covered by the draw tests and the browser build only

## Stats

- 1 commit
- 727 tests passing (18 in `flap-core`, 18 in `flap`), 0 failed
- `checks.sh`: fmt, clippy (native and `wasm32`), tests, docs and the
  `wasm32` build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
