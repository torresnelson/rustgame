Add Trails, a light-trail duel

- Add `crates/trails-core`: a walled 40x30 grid, two riders moving a
  cell at a time on a fixed tick (`START_SPEED` 120 to `MAX_SPEED` 200
  thousandths of a cell per tick, +1 every 40 ticks), queued quarter
  turns that never reverse, solid trails, crashes judged against the
  board before the tick so simultaneous and head-on crashes are draws,
  a boost meter (`BOOST_FULL` 180, drain 3, recharge 1, start at 30),
  `Duel` rounds to `WIN_ROUNDS` 5 and sound events
- Add `trails_core::computer`: free cells only, scored by flood-fill
  room capped per `Level` (12, 80, whole grid), near-best ties split by
  a straight bonus, seeded jitter and, on hard, cutting across the
  other rider's path; random wandering on easy and medium, boosts on
  long free runs
- Add `games/trails`: a mode menu (1P easy, medium, hard, 2 players),
  round countdown and result banners, pause, match over with rematch
  and menu, the best streak of rounds won against the computer saved at
  the match end and on Esc quit on the desktop
- Add keyboard controls (1P arrows or WASD with space or shift to
  boost; 2P WASD with left shift and arrows with right shift or enter)
  and touch (`fingers`: swipe to turn towards it, hold still to boost,
  each finger owned by the half of the screen it landed in)
- Add the portrait layout with the board turned a quarter turn, player
  one at the bottom and the top player's strip drawn upside down in 2P
- Draw a dark circuit-grid floor, glowing blue and amber trails with
  white-hot ends, gliding 3-colour light bikes with canopies and boost
  flames, fire bursts at crashes and trails fading to grey
- Add sounds: turn, boost, crash, round, draw, match, over, start,
  pause, resume, and m to mute
- Register the game in the workspace, the xtask `GAMES` table and site
  tree, `pages.yml`, the `widgets` doc and the README

## Stats

- Commits: 1
- Tests: 26 in `trails-core`, 34 in `trails`, 23 in `xtask` (83 passing)
- Checks: `checks.sh -p trails-core -p trails -p xtask --no-wasm` passes (fmt, clippy, tests); CI runs the full set with wasm32

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
