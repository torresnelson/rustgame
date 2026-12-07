Skyfire round nine: a curve through sector 2, a HOUND that closes in

- The gear's grace: at NORMAL, lap 1 sectors 1 and 2 count
  `GEAR_FREE_EARLY` 3 power free (a level 1 gun and two items, round
  seven's value) before `GEAR_EARLY_UNTIL` 3; from sector 3, with the
  plates and the rookie shields, `GEAR_FREE` 1 bites as in round eight
  (decision 1 A). The first boss's item no longer tips sector 2 a
  danger level up
- The HOUND: a dart seeks for `HOUND_SEEK_STEPS` 25 steps (150 px,
  `Shot::seek`, kept by its shards), then flies straight, or turns at
  a SEEKER CHIP's own rate when one is held; while it seeks it takes
  the nearest small flier, and a heavy or the boss only when nothing
  small is in range (decision 2 A). `HOMES ON SMALL` is now true, and
  the darts find the gunships' row from the QUICK line, not the floor
- CADET: a lost ship keeps its gun level, and a clear losing at most
  `CADET_GRADUATE_LOSSES` 2 ships graduates (`NEXT: 2 LOSS MAX` after
  more; decision 3 D)
- `probe_metrics` prints a line per lap 1 sector 1 to 4 (reach, median
  danger at start, boss and end, ships lost and hits a minute, the gun
  level 0 share); `probe_careers` adds the gate at 2 losses
- As built (200 seeds, NORMAL): greedy sector 2 hits a minute 1.88 ->
  1.37 (sector 1 1.25, sector 3 1.50), its danger there 2/3/3 -> 1/2/2,
  runs ending there 82 -> 55, wins 47 -> 56; safe wins 52 -> 47;
  lapsing sector 1 ends 100, unchanged; rookie 0.6 sector 2 ends 98 ->
  82, reaching sector 3 86 -> 102; CADET lapsing clears 63 -> 93;
  careers 0.6 pass the CADET gate 30 of 30 at a median of 2 runs
- HOUND held all run, safe bot: median score 1.51 -> 1.23 times the
  FAN's (400 seeds: 1.41 -> 1.07), kills a fight minute 1.37 -> 1.28;
  every family's wins within 0.91 to 1.18 of the FAN's
- The pod letters, pod colours, dart keyline, spent-dart look, level
  pips and the flavour line are unchanged: section 2.4 was cut
- README, `plans/claude/skyfire.md` and the module docs describe it

## Deferred

- HOUND kills a fight minute sit at 1.28 x the FAN's, a little over
  the 1.25 target: the SEEKER CHIP keeps turning a spent dart (the
  plan's rule, not in its probe); with spent darts straight it is 1.25
- Section 2.4 (readability), the browser pass (F), the QA pass (T),
  the game-critic's re-critique and the human checks of section 6

## Stats

- 7 commits (5 core, 1 game, 1 docs) on the plan's commit
- `checks.sh`: all 6 steps pass, 2 302 tests passed, 0 failed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
