Add Kick, a 5-a-side arcade soccer game

- Add `crates/kick-core`: a 560 x 336 indoor pitch walled by boards,
  goals 72 px wide with posts, a crossbar height and nets; a ball that
  rolls (`FRICTION` 0.975), flies (`GRAVITY` 0.12, `AIR_DRAG`) and
  bounces off boards and posts, moved in substeps of at most 2 px
- Count a goal only when the ball's centre crosses the line between the
  posts under the bar; wide or over, it comes back off the boards
- Keep the dribbler's ball `FOOT` 9 px in front of them, turning with
  them at once; trap slow low balls, glance fast ones off the body,
  protect a ball just won for `PROTECT_STEPS`, then let a defender at the
  ball take it with the side's `steal` chance
- Pass to the teammate most nearly in the facing direction at
  `pass_speed(d)`, which rolls the ball `d` px to arrive at about 1.2
  px/step; slide tackle without the ball, poking it away and flooring
  whoever the slide hits
- Charge shots for up to `CHARGE_STEPS` 40 (4.5 to 8 px/step) and bend
  them for `AFTERTOUCH_STEPS` 30 with the stick: across curls (`CURL`),
  pulled back lifts (`LIFT`)
- Give the human the team 0 outfield player with the ball, the pass
  receiver or the one nearest where the ball is going, never a player on
  the grass, with a `SWITCH_MARGIN` against flicker
- Run kick-offs, goals with a celebration, half time with ends changed
  and full time, two halves of `HALF_STEPS` 3600 steps of play
- Add `kick_core::ai` for both sides: keepers guard the goal-to-ball
  line, stand set for their reaction delay after a kick, then step
  across or dive just fast enough to meet the shot's line, catch soft
  shots and parry hard ones, and roll the ball out; outfield, the
  nearest presses and slides in, the next covers, the rest keep a
  shifting diamond; the dribbler runs at goal, sidesteps, shoots for the
  far corner and passes into open lanes when pressed
- Scale eight CPU levels in speed, think time, aim, keeper reach and
  delay, slides and steals; record the probes behind the keeper and
  tackle numbers in `plans/claude/kick.md`
- Add `games/kick`: a run of matches against levels 1 to 8 (a win moves
  up, a draw replays, a loss ends it), scored by the run's goal
  difference and saved as `kick.best`; arrows or WASD, Z/J/enter pass or
  tackle, X/K/space hold to shoot, p, q, m and esc as in the other games
- Map touch with `zone_at`: the left half is a thumbstick that appears
  where the thumb lands, the right half the nearer of PASS (TACKLE when
  defending) and SHOOT, each finger keeping its job; a shoot tap between
  two steps still shoots
- Follow the ball with an easing camera that leads its travel, clamped
  per layout to the pitch and its stands in whole pixels
- Draw an original look with `sandbox_ui::pixel`: a dark stand with a
  hashed crowd, blue board panels, mown stripes dithered and pinned to
  the pitch, white lines and arcs, netted goals; blue and red kits with
  teal and magenta keepers, five heads, stride frames and flat sprites
  for slides, dives and falls; a lofted ball with its shadow, a marker
  with shot power, a cream and gold goal flash and gold goal banner, a
  KICK logo and a small scene on the ready screen
- Add sounds: kick, shot, tackle, save, post, board, whistle, long
  whistle, a cheer for our goal and a groan for theirs, start, pause,
  resume, win, draw, lose
- Register the game in the root `Cargo.toml`, the `xtask` `GAMES` table
  (Arcade, VS CPU, pads on touch, after Tanks) and site tree, the
  `pages.yml` comment and the `widgets` module doc; update the README
  game list, controls, layout, run list and new-games paragraph

## Deferred

- No fouls, free kicks or penalties: a slide that hits the player before
  the ball only floors them
- No lobbed passes or headers; the pass is always along the ground
- The pitch scrolls the same way in portrait (goals left and right)
  rather than turning to run up the screen
- Not played by a person: no display was available, so the screens are
  covered by the draw tests and screenshots, and the feel by the
  probes in the plan

## Stats

- 1 commit
- 27 tests in `kick-core` and 26 in `kick`, all passing
- `checks.sh` (full): fmt, clippy, tests (1519 passed, 0 failed), docs,
  clippy wasm32 and the wasm32 build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
