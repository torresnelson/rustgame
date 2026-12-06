Answer Skyfire's round five critique in round six

- CADET's chain (A, B2): in a CADET lull (a sector's waves, no enemy on
  screen) with the ship at or above the QUICK line the chain's gauge
  drains on 1 step in 5 (`CADET_LULL_DRAIN`); low it burns as before.
  While it holds (`Field::gauge_holding`) the gauge on the field's foot
  and in the CHAIN box is mint (`GAUGE_HOLD`)
- CADET's gate (A, B2, decision 1 A): `Field::ships_lost` counts the
  ships a run lost. A CADET clear with none lost says `NOW TRY NORMAL`
  and turns the chip to NORMAL; a clear that lost ships says
  `NEXT: NO SHIP LOST` and the chip stays on CADET
- Launch shield (A, B2, decision 1 B): until one of the pilot's NORMAL
  runs reaches sector 3 (`LAUNCH_SHIELD_SECTOR`, `Progress::normal`,
  saved as `normal=`; CADET runs do not count), a NORMAL run's first
  ship launches shielded (`Field::launch_shield`); later ships do not
- Pellets (P, decision 4 A): the pellet's lit colour ORCHID -> SALMON,
  warm in deuteranopia and protanopia simulations
- Mode chip (B1): `CHIP_SLOP` (4, 6) -> (4, 8), a 48 px target; a
  12 px dead moat (`CHIP_MOAT`) round it where a tap neither steps the
  mode nor starts a run
- END RUN (B1, B2, decision 5 A): a chip under MUSIC in the pause box;
  a first tap (or Q) reads `SURE?` in red for 120 steps, a second ends
  the run as a game over (best and splits kept if beaten, earned
  medals, the over jingle), no TRY CADET loss. TAP TO GO ON sits
  between the chips so END RUN is below the field's middle; the pause
  CARGO list shows 4 items (was 8)
- Shield break (B1): the ring shatters into 8 shards over 12 steps on
  every break; in CADET `SHIELD GONE` stands over the field for 90
  steps or until a new shield
- Probe (A): paired seeds, best of 3, ships lost per run and
  `SKYFIRE_PROBE_LAPSE` for the ladder; `SKYFIRE_PROBE_LAUNCH_SHIELD`
- Screenshots: `paused-end-run`, `paused-end-armed`,
  `shield-shatter-{0,3,6,9}`, `cadet-shield-gone`,
  `chip-moat-{ready,over}` (debug), `over-cadet-graduated`,
  `over-cadet-no-ship-lost`, `cadet-gauge-held`, `launch-shield`, both
  layouts; README controls and blurb, `skyfire.md`, `main.rs` doc

## Targets

| # | Target | Result |
|---|---|---|
| S1 | CADET greedy: x2 share 0.50 to 0.75, within 0.10 of normal | met: 0.65 (normal 0.59) |
| S2 | CADET greedy: CHAIN 25 in at least 8 of 20 | met: 17 of 20 (was 2) |
| S3 | CADET lapsing: x2 at least 0.40, CHAIN 25 in at least 5 | met: 0.55, 13 (were 0.17, 1) |
| S4 | CADET safe bot: x2 at most 0.20 | met: 0.14 |
| S5 | CADET survival rows identical | met |
| S6 | normal pace unchanged by CADET-only changes | met: `full_pace_is_unchanged` holds, normal probe rows byte-identical at 20 and 100 seeds |
| S7 | `NOW TRY NORMAL` only after a clear with no ship lost | met: `a_flawless_cadet_clear_says_try_normal`, `a_cadet_clear_with_losses_asks_for_no_ship_lost` |
| S8 | NORMAL lapsing pilot 0.6 / 0.4, sector-1 ends (100 seeds) | 51 -> 25 / 31 -> 8 with the launch shield (first loss 7.0 -> 21.5 s / 12.1 -> 61.8 s) |
| S9 | a tap in a 12 px moat round the chip does nothing; beyond it starts | met, title and game over, both layouts |
| S10 | chip target at least 44 CSS px down to 308 CSS px tall | met: 48 canvas px, 48.6 CSS at 844 x 340, 44.0 at 844 x 308 |
| S11 | END RUN: two taps or Q twice within 2 s, a game over with the score | met: `end_run_takes_two_taps`, `q_twice_ends_the_run`, `an_ended_run_keeps_its_best`, `an_ended_run_is_no_cadet_tip_loss` |
| S12 | best of 3, greedy higher in at least 60 % of blocks | probe row kept: 25 of 34 |
| S13, S14 | risk per run; drag cap | unchanged (decisions 2 A and 3 A) |
| S15 | a shatter on every shield break; `SHIELD GONE` in CADET for 90 steps | met: `a_shield_break_shatters`, `the_shards_stay_on_the_field`, `cadet_says_shield_gone` |
| S16 | pellet warm in both simulations | met (P): SALMON |
| S17 | death to the next run; one tap off the chip starts | unchanged but for the moat |

## Deferred

- The browser check (F) at 844 x 390, 844 x 340 and 667 x 300 and the
  QA pass (T) on this branch, then the game-critic's re-critique
- Human checks 1 to 4 (section 6 of the plan)

## Stats

- Parts: A 4 commits (`skyfire-round6-core`), P 1 (#105), B1 5 (#106),
  B2 8 (`skyfire-round6-cadet`, with A and master merged in)
- `checks.sh`: all 6 steps pass, 2240 tests pass, 0 fail

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
