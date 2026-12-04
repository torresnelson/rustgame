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
- docs: the README Skyfire entry, `plans/claude/skyfire.md`'s round
  three rules, the plan's measurements

## Deferred

- A8, the music cues (stage B from lap 2, the boss's final layer):
  waits for the game-music branch's new tracks (an unknown song asserts
  in debug). It needs `Boss::raging()` and `Field::boss_steps_left()`
  (not added yet: A8 adds them).
- Targets missed, measured (see the plan): runs still go long for the
  hunter bot (T1, T2, T3: 15 of 80 greedy runs at the hour cap, was
  40), as its shields take most late hits; risk pays 1.86 to 1.96 on
  80 seeds and 1.74 on 240 (T4, T5); lap 1 wins stay 35 of 80 (T11);
  the lap 1 back half holds at 0.6 to 0.9 hits a minute but does not
  rise (T9). The next round's levers: late shield drops, the fuse, the
  revenge speed.
- `games/skyfire/src/main.rs`'s module doc still says x2 to x4 (that
  file is the music branch's this round).

## Stats

- 15 commits on two stacked branches (`skyfire-round3`: 11,
  `skyfire-round3-look`: 4 and this record)
- `skyfire-round3`: 1 432 lines added, 239 removed; the look: 969
  added, 45 removed
- checks (`checks.sh`) on `skyfire-round3-look`: fmt, clippy native
  and wasm32, tests, docs, the wasm32 build all pass; 1 992 tests pass,
  0 fail (round two ended at 1 956)
- ignored runs, in release: the 80-seed probe, the dodge sweep with
  laps 2 and 4, QA's soak hunt (200 seeds, 200 000 steps, heats 0 and
  3) all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
