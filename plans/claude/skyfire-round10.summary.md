Skyfire round ten: a HOUND for the high pilot, a step into act two

- The HOUND's seek follows the ship's height: a dart fired with the
  ship's centre below `QUICK_LINE` seeks `HOUND_SEEK_LOW` 22 steps
  (132 px, short of the zone's top from the floor); from the line or
  above, `HOUND_SEEK_STEPS` 25 as before (`Field::hound_seek`, set at
  firing, kept by shards)
- HOUND kills can be QUICK under every gun's rule: round eight's
  `homed` exception in `damage_by` is gone (decision 1 A), and the
  `FLY HIGH: X3` tip is true for all three guns
- Act two opens with a step: in lap 1 at NORMAL the first fight sector
  at or past `PLATE_FROM` (sector 3, or sector 4 after a dock) counts
  `ACT_TWO_EASE` 1 level less live danger, never under the base
  (`Field::act_two_opening`); its script, boss and route card read the
  base and keep (decision 2 A). No newcomer aid (decision 3 A)
- `probe_metrics` prints every lap 1 sector (1 to 8) and a line for
  act two's first fight wherever the route puts it
- As built (200 seeds, NORMAL), equal to the plan's planned column:
  HOUND held, greedy median 1.05 and score a minute 0.91 times the
  FAN's, safe median 1.23 -> 1.02, gradient 1.52 -> 1.78 (FAN 1.95);
  the meter steps 2 -> 4 into act two (was 2 -> 5), greedy sector 3
  danger 4-4-4, sector 4 5-6-6; wins greedy 58, safe 49, aiming 51
  (400 seeds 118, 105, 108); greedy runs ending in sector 3 21 % ->
  15 %; rookie 0.6 sector 4 ends 71 % -> 59 %, clears 3, rookie 0.4
  clears 21 -> 31; lapsing and CADET unchanged
- Round ten tests in `tests/round10.rs`; round eight's
  `a_hound_dart_never_makes_a_quick_kill` replaced; two tests that
  jumped from sector 1 to a later fight now fly sector 3 first
- README, `plans/claude/skyfire.md`, the core module doc and the
  game's module doc describe it; no game-crate code changed

## Deferred

- Five music tests in `games/skyfire/src/game/tests.rs` fail: their
  helper `in_waves` (under `surged`) jumps from sector 1 to sector 3,
  now act two's eased opening; the game crate was out of this part's
  scope, and the fix belongs in that helper
- Greedy sector 4 ends 31 % (target at most 30 %) and the rookie 0.6
  bot's 59 % at sector 4 (target under 45 %): not met, as the plan
  said (section 2.2); human checks 3 to 5 judge act two
- The QA pass (T), the game-critic's re-critique (C) and the human
  checks of section 6

## Stats

- 5 commits (4 core, 1 docs) on the plan's commits
- `checks.sh`: fmt, clippy, docs, clippy-wasm32 and build-wasm32
  pass; test fails on the five game-crate music tests above (1 741
  passed, 5 failed); `skyfire-core` alone 285 passed, 0 failed
- `probe_careers`: lapse 0.6 graduates CADET at 2 losses 30 of 30
  (median 2 runs), reaches sector 3 within 8 runs 28 of 30

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
