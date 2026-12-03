Make Skyfire addictive with rising difficulty

- Research first: `game-researcher` briefs on shooter scoring, rank,
  bombs, readability, bosses, feel and onboarding
  (`research/skyfire-shmup-design.md`) and on web and desktop platform
  features (`research/skyfire-web-platform.md`).
- `game-designer` planned the round (`skyfire-addictive.md`) around five
  pillars: back in the air at once, bravery pays visibly, pressure always
  climbs, always a next goal, fair and honest. The user asked for
  addictive play and for difficulty that rises per sector and over time.
- Workstream B (`frontend`, PR #69): `sandbox_ui::focus`, a paused clock
  (`steps_due_unless`), a fullscreen bridge, audio suspended on hidden
  pages, a screen wake lock, the loading bar fix and a `?debug` line.
- Workstream A (`game-rust-dev`): bots and a balance probe; hit-stop and
  shake on big events only; a kill chain to x4 and double points for
  quick kills; a DANGER level from 0 to 10 that rises per sector and with
  combat time, eases after a lost ship but never below the sector base;
  a sector tally, boss time bonus and boss timeout; pace against the best
  run and a mid-run NEW BEST; progress that opens the shop and derelict
  by play; endless laps after the final; HEAT levels; medals; extra ships
  retuned to 80 000; restart in 31 steps (was 46).
- A12 wires Skyfire to B: a lost-focus edge pauses a game in play, no
  steps run while the page is hidden, FULL and F toggle fullscreen.

## Results (bot probe, seeds 1 to 20)

| Metric | Target | Before | After |
|---|---|---|---|
| Death to next run (steps) | at most 31 | 46 | 31 |
| Greedy: sector reached, median | 4 to 6 | 8 | 4 |
| Greedy: lap 1 wins | 15 to 40 percent | 65 percent | 45 percent |
| Greedy: best chain, median | at least 20 | none | 84 |
| Kill points at x2 or more | at least half | none | 95 percent |
| Risk pays (greedy over safe, score per minute) | at least 1.5 | 1.34 | 2.40 |
| Oracle hits at the danger cap | 0 | 0 at 6 | 0 at 10 |

## Deferred

- Hits per minute still fall after sector 2 for the greedy bot: runs
  that survive are fully geared; tuning against items is the next pass.
- The random bot loses its first ship at 855 steps (target 1 800 to
  3 600); sector 1 was kept unchanged by design.
- Lap 1 wins are 45 percent, a little above the 40 percent target.
- Device tests: tab and app switching, iOS audio interruption,
  fullscreen on Android and iPad, the wake lock, `dvh`; safe-area
  padding not done.
- From the plan: escalating scrap, a ghost of the best run, an attract
  demo, a daily seed, an initials table, gamepad, install and offline,
  music.

## Stats

- 16 commits on `skyfire-addictive` (plus 1 in PR #69), about 4 300
  lines added in 13 files, about half of them tests.
- `checks.sh`: fmt, clippy native and wasm32, tests (1841 passed, 0
  failed), docs and the wasm32 build all pass.

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
