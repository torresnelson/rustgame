Skyfire round seven: nothing hides the ship, a gentler NORMAL

- `SHIELD GONE` draws under everything that flies, as outlined gold
  letters with no plate, while the ship blinks after its shield broke,
  in every mode (R1, R2, R14): no frame hides the ship or a bullet; it
  was an opaque plate over the play for 90 steps against a 60-step
  grace
- The shatter is bigger and felt: 12 shards of 2 x 2 px, 20 px out
  over 18 steps (864 lit pixels, from 384), with a 3-step freeze and a
  1 px, 6-step shake, an elite kill's (R13)
- The game over box grows from 236 to 250 px so `TAP TO FLY AGAIN`
  sits 5 px below the chip's moat (437 lit pixels inside it before,
  0 now; R9); a tap in the moat lights the call to start gold for 20
  steps and plays a soft `nudge` blip, on the title too (R10)
- The pause CARGO list names the newest items first, 4 sideways and
  3 upright (12 px above the upright item row), titled `CARGO 3 OF 7`
  when not all are named (R11)
- A CADET clear losing at most one ship says `NOW TRY NORMAL`
  (`CADET_GRADUATE_LOSSES`); more losses get `NEXT: 1 LOSS MAX`
  (decision 1 C; careers of the lapsing pilot: median 8 -> 3 CADET
  runs to graduate, R3)
- Rookie shields (part A, `LAUNCH_SHIELD_UNTIL` 3): a new pilot's
  NORMAL ships respawn shielded in sectors 1 and 2 until a NORMAL run
  reaches sector 3 (lapsing pilot: sector 1 ends 25 -> 7, median run
  86.1 -> 127.9 s, reach sector 3 34 -> 55 of 100; new for a median
  of 2 runs, R4 to R6); runs without the launch shield play exactly as
  before (R7)
- The title says `ROOKIE SHIELD ON` while a new pilot has NORMAL
  picked, and the run that first reaches sector 3 ends with the tip
  `ROOKIE DAYS OVER` (finding 5)
- The chain hints (decision 2 A): `CHAIN WAITS UP HIGH` the first time
  in a CADET run the gauge holds, `CHAIN NEVER WAITS` the first time a
  rookie's NORMAL chain drains in a lull (`Field::in_lull`, part A);
  once a run, not gated by the first-run hints (R8)
- README and `plans/claude/skyfire.md` describe all of it

## Deferred

- The browser pass (F) and the QA pass (T) of section 3, and the
  game-critic's re-critique with the human checks of section 6.
- `games/skyfire/src/main.rs`'s module doc still says NORMAL is
  offered after a lap with no ship lost and that a new pilot's first
  ship alone is shielded; the file was outside these parts.

## Stats

- Part A: 3 commits (`Field::in_lull`, `probe_careers`, rookie
  shields); part B1: 5 commits (PR #109); part B2: 7 commits.
- `rustgame-checks` on `skyfire-round7-cadet` (A, B1 and B2 with
  master merged): fmt, clippy native and wasm32, tests, docs and the
  wasm build all pass; 2257 tests passed, 0 failed (skyfire 258, 6
  ignored).

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
