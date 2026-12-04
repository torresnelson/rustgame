Make Skyfire's runs end and its bravery show

- probe: the bot goes only for armed pods (three runs sat in a salvage
  to the hour cap); per-lap starts, ships and score, lap 1 score by
  source, lap 2 hits by sector, runs at the cap and run minutes
- chain: the gauge drains twice as fast below the QUICK line
  (`CHAIN_LOW_DRAIN` 2); tiers pay x2, x3 and x5 (`CHAIN_MULS`,
  `Chain::tier`); a boss's fall pays the chain held
  (`CHAIN_TALLY_POINTS` 100 a link times the multiplier, a CHAIN row in
  the tally); quick kills pay x3 (`QUICK_MUL`)
- laps: `LAP_BASE` `[0, 6, 9]` opens lap 2 at lap 1's final base;
  revenge fire from lap 2, the elite tide from 3, the short fuse from 4
  (`lap_banners` queues lap 2's two banners); `GEAR_MAX_BY_LAP`
  `[2, 3]`; promotions count the danger before the cap; under the fuse
  a boss counts at most 2 tenths of gear (QA D2: 21 percent of the
  clock to spare, was 3)
- spite: from lap 1 sector 4 a share of the fliers fire revenge as they
  die (`SPITE_SHARES` `[0, 0, 0, 0.15, 0.35, 0.45, 0, 0.4]`, a stateless
  hash: lap 1's scripts are unchanged), with a hot core pulsing gold
  and scarlet
- ships: at doubling gaps from 80 000, `MAX_LIVES` 4, a ship on a full
  stock pays 20 000 (FULL); the pause box and game over say NEXT SHIP
- look: the QUICK line dashed across the field (dim below, warm
  above), the gauge burning red below it, a chain page on the title's
  legend, a sky that warms with the danger (`WINE`, `EMBER` in the
  master palette), and MK II parts (CORE II's collar, CARRIER II's
  barrels, LANCER II's crown) that open before the third attack
  (`Boss::steps_to`)
- music cues: stage A on lap 1, stage B (`stage2`) on lap 2, then A
  and B by sector (`stage_song`); the boss's final layer
  (`BOSS_LEVEL_FINAL`) once it rages, in the short fuse's last 600
  steps or once a final overloads (`Boss::raging`,
  `Field::boss_steps_left`)
- late laps, so a winning run ends (shields as they are): revenge
  bullets 0.2 px a step faster a lap past lap 2, to 3.4, never fired
  from closer than `revenge_distance` (22.9 steps to arrive); the tide
  0.1 likelier a lap past lap 3, to 0.8, with an elite more a lap;
  columns, sweeps and vee arms 3 fliers bigger on lap 3 and 5 from
  lap 4 (`late_extra`, the cap the dodge oracle's), a vee never wider
  than the field (`VEE_ARM_MAX`)
- shields scarce, the user's next lever: from lap 3 free shields (a
  sector's shield drop, the deflector rim's) are rationed by
  `shield_supply`, `SHIELD_SUPPLY` 3 on lap 3, 1 fewer a lap, at least
  `SHIELD_SUPPLY_MIN` 1; once a lap's are gone its shield drops come as
  scrap; a dock's refit and spare parts are not rationed. Lap 3 says
  SHIELDS SCARCE and the field's foot shows the lap's pips beside the
  shield. Laps 1 and 2 unchanged (script hash, probe lines). On 240
  seeds the greedy winners' median run is 23.6 minutes (34.2), 4
  greedy and 2 safe runs reach the hour cap (22 and 7), late hits a
  minute stay 0.4 to 0.85
- docs: the README Skyfire entry, `plans/claude/skyfire.md`'s round
  three rules, the plan's measurements

## Deferred

- T2 and T3 met with the shield ration (see the plan): greedy
  winners' median run 23.6 minutes, 4 greedy and 2 safe runs of 240 at
  the hour cap. Those 4 reach lap 11 or 12 at the floor of one free
  shield a lap; a floor of 0 (no free shield from lap 6) clears them,
  left for the user. T1 stays 82 of 94 alive at lap 3: every late rule
  starts on lap 3, after the count, and laps 1 and 2 stay as they are.
  The shorter fuse was tried and moved nothing (not kept).
- Risk pays 1.86 to 1.96 on 80 seeds and 1.74 on 240 (T4, T5); lap 1
  wins stay 35 of 80 (T11); the lap 1 back half holds at 0.6 to 0.9
  hits a minute but does not rise (T9).

## Stats

- 27 commits on four stacked branches (`skyfire-round3`: 11,
  `skyfire-round3-look`: 4, `skyfire-round3-late`: 8,
  `skyfire-round3-shields`: 4 with this record)
- `skyfire-round3`: 1 432 lines added, 239 removed; the look: 969
  added, 45 removed; the late branch: about 700 added, 50 removed; the
  shields branch: about 490 added, 30 removed
- checks (`checks.sh`) on `skyfire-round3-shields`: fmt, clippy native
  and wasm32, tests, docs, the wasm32 build all pass; 2 021 tests pass,
  0 fail (2 016 on the late branch; round two ended at 1 956)
- ignored runs, in release: the 240-seed probe after each late and
  shield step, the dodge sweep with laps 2 to 8, QA's soak hunt (200
  seeds, 200 000 steps, heats 0 and 3, at most 45 bullets) and QA's
  music hunt all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
