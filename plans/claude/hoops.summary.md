Add Hoops, 2-on-2 arcade basketball

- Add `crates/hoops-core`: a 640 x 280 side-view court with a hoop at
  each end (rim radius 9 at height 64, board behind), team 0 attacking
  right and team 1 left, positions and speeds in court px per 1/60 s step
- Fly the ball in `ball::fly` substeps of at most 2 px off two rims,
  two boards, the floor and the walls; `launch` gives the exact arc to
  a target in a number of steps
- Roll every shot by `shot_chance` (distance, release timing against
  the top of the jump, nearest defender, hot hand, computer aim), aim
  makes at the rim's centre and misses at its front, back or side; only
  a make can drop through, anything else rattles out
- Count 3 beyond `THREE_RANGE` 130; dunk within `DUNK_RANGE` 34 (or
  `TURBO_DUNK_RANGE` 80 on turbo) with a scripted leap, a 2-point slam,
  board shake and screen flash, stuffed by a defender in the air
- Add turbo (speed, higher jumps, better steals, long dunks), steals,
  blocks on rising shots and shooters, rebounds off iron, passes safe for
  their first `PASS_SAFE` steps, and body contact between opponents
- Make a player hot after `HOT_STREAK` 3 baskets in a row (better
  odds, a burning ball) until the other team scores
- Run four 2-minute quarters, overtime on a tie, an 18 second shot clock
  with a violation, dead balls and breaks; a shot up at the buzzer counts
- Add `hoops_core::ai`: drive and dodge, dunk, shoot by expected odds or
  late in the clock, pass out of pressure, spread off the ball, guard
  between man and hoop reading ahead, double-team from level 3, steal,
  block and chase rebounds; `Skill::level` grows from 1 to 8 and
  `Skill::PARTNER` plays the person's teammate
- Add `games/hoops`: a run of games against rising levels that banks
  each winning margin and ends on a loss, the best run saved as
  `hoops.best`; keys (arrows/WASD, X/K/space, Z/J, shift/C/L, P, Q, M,
  Esc) and touch (a floating stick on the left half, PASS/STEAL, SHOOT
  and TURBO pads on the right), landscape and portrait layouts
- Draw an original look with `sandbox_ui::pixel`: a night arena with a
  cheering parallax crowd, a leaning plank floor with lines, paint and
  arcs, poles, slanted boards, rims and swaying nets, two-layer 16 x 24
  players in four poses, a flaming hot ball, turbo streaks, HUD boxes,
  banners and a HOOPS logo
- Add 19 synthesised sounds (dribble, swish, rim clang, board, dunk,
  buzzer, whistle, hot and more)
- Register the game in the root `Cargo.toml`, the `xtask` `GAMES` table
  (Arcade, VS CPU, on-screen pads, after Tanks) and site tree, the
  `pages.yml` comment and the `widgets` module doc; update the README
  game list, controls, layout, run list and new-games paragraph

## Deferred

- No fouls, free throws, inbound passes or change of ends at half time
- The computer was balanced against itself in a probe, not against a
  person: no display was available, so play is covered by tests,
  screenshots and the browser build
- Players are 16 x 24; bigger sprites would need a bigger court view

## Stats

- 1 commit
- 32 tests in `hoops-core` and 29 in `hoops`, all passing
- `checks.sh` (full): fmt, clippy, test, docs, clippy-wasm32 and
  build-wasm32 all pass; 1525 tests passed, 0 failed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
