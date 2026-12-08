Skyfire round fourteen: fair loot, fresh pools, codes, wipes

- Direction A of `plans/claude/skyfire-runs-design.md`, core side, on
  branch `skyfire-round14-core`; the numbers per phase are in that
  doc's "Round 14 as built", the API in its "Round 14 API"
- Phase 0: `probe_economy` (shops, offers per lap, boss pods, wipes)
  and the value route bot (`SKYFIRE_PROBE_ROUTE=value`, which also
  waits for a dock's pods to land: the plain bot never shops)
- Phase 1: per-sector loot streams; a sector's cargo, boss pods and
  dock pods depend on the seed and the route alone (greedy and safe
  bots on the same seeds hold the same offers)
- Phase 2: an item taken never returns, one left returns next lap; a
  boss whose pool runs short tops up with refits (deviation: replaces
  the gun pod fallback), so every boss leaves 2+ pods in every lap
- Phase 3: 8-symbol seed codes with a check symbol (10 000 round trips,
  every single-symbol typo refused), SEEDED launch that saves nothing,
  rules round 9 keys with the `.r8` bests readable, `skyfire.seed`
- Phase 4: the wipe award (`WIPE_STEPS` 25, a deviation from "any wave
  shot down": that let the greedy bot wipe 77 % and the safe 44 %) and
  SALVAGE 0 to 3 (SALVAGE RIG, new WRECK SCANNER, BLACK MARKET)
- Measured at 200 seeds: wipes greedy 50 %, safe 17 %; value bot lap 1
  shop visits buying 82 % and 69 % (round 13: 78, 65); learning pilot
  runs 2 to 4 at 86, 77, 72 % of run 1; lap 1 ends in sectors 1-2 from
  phase 4 itself +0 to +4 of 200
- A loot reshuffle alone moves 200-seed medians by up to 23 %, so the
  phase 1 "within 5 %" is read against that noise

## Deferred

- Learning pilot run 4 at 72 % (target 75 %): the round 13 rookie gap
- Lap 3 bosses with 2+ items (not refits): 59 % greedy, 81 % safe
- Late-lap shops buy little: their shelves are empty once every item
  has been seen or taken
- UI (ui-expert, `skyfire-ui-round14`): code entry, code display,
  SALVAGE display, wipe feedback and its sound, R8 in the LOG, SEEDED
  labels, a final WRECK SCANNER icon
- Direction B (lane map) and the game-tester's and critic's passes

## Stats

- 5 commits on the plan's 496e33c
- `checks.sh`: all 6 steps pass (fmt, clippy, test, docs, clippy-wasm32,
  build-wasm32), 2 439 tests passed, 0 failed; `skyfire-core` 306 pass
  (5 ignored probes), `skyfire` 386 pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
