Skyfire round thirteen: a smaller rookie peak, a core that answers

- Rookie shields in sector 1 only (decision 1 B, less aid, so round
  eight's decision 7 stands): `LAUNCH_SHIELD_UNTIL` 3 -> 2. A rookie
  run's first ship and the ships lost in sector 1 come shielded
- The graduation stays at sector 3 as the new
  `skyfire_core::ROOKIE_GRADUATE`, which the game's
  `LAUNCH_SHIELD_SECTOR` and `probe_careers` now read
- `Field::fires_back_now` and `DEFUSE_MARGIN` 12 (decision 3 B): a
  flier's core is lit only where its kill fires back, and goes dark
  inside `revenge_distance` less the margin. While the ship is away,
  the distance is measured from `SHIP_START`. The margin is 12, not the
  plan's first guess of 8: a diagonal drag at `DRAG_MAX` (8.5) plus a
  sweeper at the top danger (3.2)
- A bare best (decision 2 C): `Progress::bare` (`bare=`, and `bare=-`
  for a graduate before its first bare run) is the best NORMAL (heat 0,
  not DAILY) score of a run without rookie shields.
  `Progress::settle_bare` reads a save from before the field, past the
  rookie runs, as its NORMAL best
- `Game::yardstick() -> Yardstick { mark, value, beaten }` with
  `Mark::{Best, Bare, BareSet}`, and `Game::first_bare_launch()`, for
  the ui-expert to draw the promotion, `ROOKIE SHIELD OFF` and the
  bare-best lines
- Tests: the core's sector 1 shield, the margin's arithmetic, the lit
  and dark rule, and a seed sweep: laps 2 and 5, the ship diving at the
  fliers and away from them at `DRAG_MAX`. In that sweep, 64 kills of
  dark fliers fire nothing; it fails at a margin of 0. The game's
  graduation at sector 3, the bare best through rookie, bare, CADET,
  heat and DAILY runs, a veteran's old save, and the first bare launch
- README (the rookie rule, the bare best, what a lit core means), the
  game's module doc, `plans/claude/skyfire.md` and the plan's "As
  built" section
- Probes on the real code at 200 seeds match the plan's section 2.2
  row exactly. Learning pilot medians are 34 700, 28 150, 26 250 and
  23 000, so runs 2 to 4 score 81, 76 and 66 % of run 1. The learning
  career has 93 clears and 1 045 ends in sectors 1 and 2. Practised
  clears are 505 with 238 rookie runs. In the rookie 0.6 row, 43 of 71
  runs that reach sector 4 end there. P1 is 62 / 54 / 57

## Deferred

- Part U (the ui-expert): the wording and drawing of the promotion,
  `ROOKIE SHIELD OFF`, the bare-best lines and the lit and dark cores.
  `game/hangar.rs`'s pinned newcomer goal still reads
  `LAUNCH_SHIELD_UNTIL` (now 2), so it says `REACH SECTOR 2`, and
  `hangar::tests::the_pinned_goal_takes_the_first_rule_that_applies`
  fails on this branch until U points it at `ROOKIE_GRADUATE`
- N1 at run 4 stays unmet (66 % against 75 %), as the plan said of
  option B; N5 (good news with a bare best) was not re-run, since the
  real `probe_careers` does not print the scratch probe's `news` lines
- Part T (QA) and the game-critic's re-critique; human checks 1 to 4

## Stats

- 4 commits (core, game rule, lint, docs) on the plan's e1a3785
- `checks.sh`: 5 of 6 steps pass (fmt, clippy, docs, clippy-wasm32,
  build-wasm32); test fails on the hangar goal test above. With
  `--no-fail-fast`: 2 403 tests passed, 1 failed
- `skyfire-core`: 291 tests pass, 4 ignored (the probes), 4 new;
  `skyfire`: 365 pass, 1 fails (U's file), 5 new

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
