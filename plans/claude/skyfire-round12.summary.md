Skyfire round twelve: measure the newcomer by careers

- No rule or constant changes (decision 1 A): the rookie shields still
  end once a NORMAL run reaches sector 3, and round eight's decision 7
  (no newcomer aid) stands
- The career probe is the main measure of the newcomer (decision 3 A):
  `probe_careers` plays 8 full lap 1 runs per pilot (seeds
  `1000 + 37c + i`), each a rookie run only while the game's rule says
  so (`SKYFIRE_PROBE_GRADUATE`, sector 3 by default; 9 is the first
  clear), with a fixed lapse or a learning one
  (`SKYFIRE_PROBE_LAPSE` to `SKYFIRE_PROBE_LAPSE_TO`)
- It prints per run the pilots still rookie, ends by sector, clears,
  runs that earned a ship (`RunStats::first_ship`, new) and the median
  score; then all runs' ends, the sector 1 and 2 ends and sector 4's
  ends over arrivals
- As built (200 pilots), equal to the plan's section 2.2 row for row:
  lapse 0.6 still rookie 200, 101, 52, 29, 18, 8, 6, 6 and median
  scores 43 050, 26 950, 21 050, 14 750; learning (0.6 -> 0.3) median
  scores 43 050, 29 900, 25 650, 21 400 (N1: 69, 60, 50 % of run 1),
  90 clears, 1 030 of 1 510 failed runs in sectors 1 and 2, sector 4
  190 / 436; lapse 0.2: 514 clears, 213 rookie runs, run 1 252 050 ->
  run 2 70 100
- `plans/claude/skyfire.md` gains round twelve's section; the README
  is unchanged (its rookie rule still holds)

## Deferred

- N1 to N4 stay unmet, as section 3.1 said of option A: the learning
  pilot's runs 2 to 4 score 69, 60 and 50 % of run 1 (target 75 %),
  and the rookie 0.6 row's sector 4 ends stay at 57 %
- Human check 1 (a newcomer's five NORMAL runs on a fresh save, and
  when `ROOKIE DAYS OVER` shows) decides whether decision 1 is
  reopened (option C or D)
- The game-critic's re-critique (C) reads the career rows

## Stats

- 2 commits (1 probe, 1 docs) on the plan's commit e88e572
- `checks.sh`: all 6 steps pass (fmt, clippy, test, docs,
  clippy-wasm32, build-wasm32); 2 388 tests passed, 0 failed
- `skyfire-core`: 287 tests pass, 4 ignored (the probes); no test
  added, since no rule changed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
