# Skyfire round three: runs that end, bravery that pays, a top with no lull, heat you can see and hear

Round two (`skyfire-round2.md`, `.summary.md`) made the chain a thing
you fight for, made gear draw danger, gave laps 2 to 5 new content,
rebuilt the game over screen and added music. The critic's re-review
(`reviews/skyfire.md`, 7.5/10) and QA (`skyfire-test-report-round2.md`,
D1 to D6) name what keeps it from 8: a pilot who wins lap 1 cannot lose
(every greedy winner plays to the one-hour probe cap with 80 to 116 extra
ships); bravery pays 1.6 times timidity, not 2; lap 2 is the calmest
stretch of the game, just where the MK II bosses debut; the new rules
(gauge, QUICK) are invisible; the field never shows the danger; and the
soundtrack has one stage loop for the whole run and a boss theme that
does not react.

The user approved all five of the critic's changes for this round. The
standing goals: "one more go" play, and difficulty that rises per
sector and over time.

Two agents work in parallel:

- **A, `game-rust-dev`**: `crates/skyfire-core`, `games/skyfire` except
  `main.rs` and `music.rs`, two master colours in
  `crates/sandbox-ui/src/pixel/palette.rs`, the README Skyfire entry,
  `plans/claude/skyfire.md` (every section but `## Music`), this plan's
  `## Measurements`. Items A0 to A9.
- **M, `game-music`**: `games/skyfire/src/music.rs`, `crates/sfx`, the
  music half of `crates/sandbox-ui` (`music.rs`, `audio.rs`),
  `games/skyfire/src/main.rs` (only if lazy rendering needs it),
  `plans/claude/music-engine.md`, the `## Music` section of
  `plans/claude/skyfire.md`. Items M0 to M5.

Section 5 fixes the interface so neither edits the other's files.

## 1. Pillars and targets

### Pillars (round two's, with one added)

1. **Back in the air at once.** Unchanged: 31 steps and one press from
   game over to play.
2. **Bravery pays double, visibly.** Flying high and holding the top
   tier should finish with clearly twice the score of hiding low. The
   timid pilot's multiplier slips; the brave one's grows into a tally.
3. **Pressure always climbs, for everyone.** Per sector, with time and
   with gear; each lap starts where the last one ended, never calmer.
4. **Every run ends.** (new) Ships are precious late. A winner earns a
   few more laps, not an hour. The death at lap 3 or 4 is the one you
   want to avenge.
5. **Feel it without reading it.** The QUICK line is drawn, the sky
   warms with the danger, the music gets heavier, changes with the lap
   and rises as the boss weakens or its clock runs out.
6. **Always a next goal.** Game over names the gap, the medals, the
   next ship's score.
7. **Fair and honest.** Everything that raises the danger shows on the
   meter; every new attack is proven dodgeable at danger 10.

### Today (probe on master 7a64277, rerun for this plan)

`nix-shell --run "cargo test -p skyfire-core --release probe_metrics --
--ignored --nocapture"`, seeds 1 to 20 (matches the critic's and QA's
numbers exactly), and with `SKYFIRE_PROBE_SEEDS=80` (the round two
lesson: per-sector rates swing by 0.3 on 20 seeds, so every balance
decision this round is made on 80). 13.7 s wall time for 20 seeds,
about 15 s for 80 (threads).

| Metric | Greedy, 20 seeds | Greedy, 80 | Safe, 20 | Safe, 80 |
|---|---|---|---|---|
| Lap 1 wins | 9 | 38 | 9 | 35 |
| Lap 1 winners alive at lap 3 | 9 of 9 | 38 of 38 | 7 of 9 | 29 of 35 |
| Runs at the one-hour cap (216 000 steps) | 10 (9 winners, 1 probe artefact, below) | 40 (37 winners, 3 artefacts) | 5 | 25 |
| Winners' run length, median | the cap | the cap | the cap (5 of 9 winners) | the cap |
| Extra ships, a winner's run | 80 to 116 | 47 to 116 | 1 to 82 | |
| Lap 1 score per minute, mean | 37 897 | 38 985 | 23 588 | 23 296 |
| Risk pays, score per minute greedy / safe | 1.61 | 1.67 | | |
| Risk pays, winners' median (lap 1 win) | 1.62 (350 600 / 216 600) | 1.54 (346 000 / 225 350) | | |
| Kill points at x2 or more, lap 1 | 58 percent | 58 | 39 | 37 |
| Kill points at x3 or more, lap 1 | 26 percent | 29 | 13 | 13 |
| QUICK share of kills, lap 1 | 26.1 percent | 25.5 | 0.0 | 0.0 |
| Best chain, lap 1, median | 34 | 35 | 28 | 25 |
| Greedy run ends by lap 1 sector 1..8 | 0 6 2 2 1 0 0 0 | 4 15 6 13 1 3 0 0 | | |

Hits per minute of combat (80 seeds; pooled combat steps in the CSV):

| Bot | S1 | S2 | S3 | S4 | S5 | S6 | S8 | Lap 2 | Lap 3 | Lap 4+ |
|---|---|---|---|---|---|---|---|---|---|---|
| Greedy, 80 seeds | 1.35 | 1.00 | 0.71 | 0.80 | 0.50 | 0.46 | 0.36 | 0.18 | 0.57 | 0.56 |
| Greedy, 20 seeds | 1.15 | 0.99 | 0.38 | 0.56 | 0.29 | 0.14 | 0.51 | 0.15 | 0.49 | 0.51 |
| Safe, 80 seeds | 0.11 | 0.51 | 0.95 | 0.99 | 1.08 | 1.16 | 1.27 | 0.47 | 0.91 | 0.84 |

Greedy median power at sector start (80 seeds): 0 2 4 5 7 8 9 9, then
lap 2: 10 11 12 12. The danger of the longest greedy run (seed 19,
sector, start, boss, end): lap 1 sector 8 at 9; lap 2 sector 1 **drops
to 6**, then 8, 9, 10 and 10 from lap 2 sector 5 on. That drop is the
lull.

Run timing: a greedy run at the cap reaches lap 11 or 12, so a later lap
takes about 5.5 minutes; safe winners that die early in lap 2 do so at
26 600 to 39 600 steps, so lap 1 takes about 6 to 7 minutes. A0 measures
lap times directly.

**Probe artefact found while preparing this plan** (not a game bug):
greedy seed 5 sits in lap 1 sector 3's salvage from about step 4 000 to
the cap. The boss's swapped active (`Dilator`, set 19, price 0) lies
under the ship, unarmed (`armed` needs the ship to move
`PEDESTAL_ARM` away first); `errand` in `tests/bots.rs` targets the
first stopped, affordable pod without checking `armed`, so the bot
holds still on it forever. A human moves; the game is not stuck. Three
of the 40 greedy cap runs on 80 seeds are this. Fixed in A0 (the bot
skips unarmed pods), and today's numbers are re-recorded after it.

### Targets for this round

Bots' rules (`LAPSE` 0.2, `HUNT_Y`, `HOME`, `SHORT_HORIZON`) are not
tuned to meet a target. Decisions on 80 seeds; the 20-seed table is
reported for continuity.

| # | Metric | Today (80 seeds) | Target |
|---|---|---|---|
| T1 | Greedy lap 1 winners alive at the start of lap 3 | 38 of 38 | at most half |
| T2 | A greedy winner's run length, median | the hour cap | 15 to 25 minutes (54 000 to 90 000 steps) |
| T3 | Runs reaching the one-hour cap, any bot | greedy 40 (37 real), safe 25 | 0 |
| T4 | Risk pays, lap 1 score per minute greedy / safe | 1.67 (20 seeds 1.61) | at least 2.0 |
| T5 | Risk pays, winners' median score at the lap 1 win | 1.54 (1.62) | at least 2.0 |
| T6 | Kill points at x2 or more, safe, lap 1 | 37 percent (39) | at most 25 |
| T7 | Kill points at x2 or more, greedy, lap 1 | 58 percent | 40 to 60 |
| T8 | Greedy hits per minute, lap 2 | 0.18 | at least lap 1 sector 8's (same run) |
| T9 | Greedy hits per minute, lap 1 fight sectors 3 to 8 | 0.71 0.80 0.50 0.46 0.36 | each at least 90 percent of the fight sector before, and sector 8 at least sector 3 |
| T10 | Greedy run ends in one lap 1 sector, most (QA D6) | 15 of 80 (sector 2) | at most 20 of 80 (5 per 20) |
| T11 | Lap 1 wins, greedy and safe (QA D6) | 38 and 35 of 80 | 20 to 32 of 80 each (5 to 8 per 20) |
| T12 | Short fuse: share of the boss clock left when the plain gun with the most gear downs the toughest boss at the floor (QA D2) | 2.8 to 4.0 percent (2 303 to 2 334 of 2 400 steps) | at least 20 percent |
| T13 | The danger at the start of lap 2 sector 1, greedy median | 6 (lap 1 sector 8 ended at 9) | at least lap 1 sector 8's end, less 1 |
| T14 | MK II bosses | colour swaps | each has a part or pose the first form lacks (a silhouette test) |
| T15 | QUICK line on the field | two 2 x 1 px ticks | a dashed line across the field that brightens while the ship is above it |
| T16 | Title legend | drops and pickups only | a page for the gauge, QUICK, the low drain and the sky |
| T17 | The sky at DANGER 10 | identical to DANGER 0 | four moods, bullets and pickups pass a contrast test on each |
| T18 | Stage music level 3 against level 1, RMS | +1.1 dB (0.074 to 0.084) | at least +3 dB |
| T19 | Boss music against the stage, RMS | boss 0.074, at the calm stage's level | boss level 1 at least stage level 2; boss level 2 at least stage level 3 plus 1 dB |
| T20 | Stage arrangements | one 25.6 s loop for every sector of every lap | two (A and B), B from lap 2 |
| T21 | Boss music reacts | no | a final layer at a third of the boss's health, in the short fuse's last 10 s and when a final overloads |
| T22 | Music memory and start-up | 10.03 MB, 72 to 91 ms render in wasm | at most 24 MB, at most 300 ms in wasm |
| T23 | Death to next run | 31 steps | at most 31 (unchanged) |

## 2. Scope and sizes

Lines are estimates with tests.

| # | Item | Critic change | Size | Lines | Owner |
|---|---|---|---|---|---|
| A0 | Probe upgrades and the salvage artefact | all | S | 150 | A |
| A1 | Bravery pays double: low drain, x5 top tier, chain tally | 2 | M | 300 | A |
| A2 | No lull: lap 2 starts hot, twists one lap earlier, gear ceiling by lap, fuse margin (D2) | 3 | M | 300 | A |
| A3 | Lap 1's back half: spite enemies teach revenge fire | 3 | M | 300 | A |
| A4 | Every run ends: a growing ship schedule, a stock of 5 | 1 | S | 200 | A |
| A5 | MK II bosses: a new part and an attack pose each | 3 | M | 300 | A |
| A6 | Teach the chain: the QUICK line, the burning gauge, the legend page | 4 | M | 250 | A |
| A7 | The warming sky (two master colours) | 4 | M | 250 | A |
| A8 | Music cues: stage B by lap, the boss's final layer | 5 | S | 150 | A |
| A9 | Docs, screenshots, measurements, summary | all | S | 100 | A |
| M0 | Measure the music: RMS, brightness, peak per level, as tests | 5 | S | 150 | M |
| M1 | Heavier levels: remix stage levels 1 to 3 | 5 | S | 120 | M |
| M2 | Stage B: a second arrangement for lap 2 on | 5 | M | 300 | M |
| M3 | Boss: 16 bars and a final layer | 5 | M | 250 | M |
| M4 | Budget and start-up: measure; lazy render only if needed | 5 | S | 0 to 150 | M |
| M5 | WAVs and the listening sheet for the user | 5 | S | 50 | M |

Totals: A about 2 300 lines, M about 900 to 1 050.

## 3. Workstream A: `game-rust-dev`

Rules of the road (as rounds one and two): logic in
`crates/skyfire-core`; the game crate maps input and draws; fixed steps;
each constant gets a doc comment saying what it means in play; one
commit per item with its tests, the failing-first test first; a new
sound in `sounds.rs` and `every_sound_the_game_plays_exists_and_is_audible`;
new screens in `every_screen_draws_in_both_layouts` and `screenshots`;
on-screen text passes `text::drawable`. New random choices use
stateless hashes of the course seed (as `promote_roll`), never
`Field.rng`, so lap 1 scripts stay byte-identical (the 200-seed hash
test keeps passing).

**Order matters for tuning.** The ship schedule (A4) reads the score,
and the score moves with A1 and the danger with A2 and A3. So: A1, then
A2, then A3, then A4 last among the rules, each probed on 80 seeds and
recorded under `## Measurements` before the next. Change one constant
at a time inside an item.

### A0. Probe upgrades and the salvage artefact (S)

In `crates/skyfire-core/src/tests/bots.rs` and `probe_metrics`:

- `errand` targets only pods that are stopped, **armed** and affordable
  (the seed 5 artefact above). Failing-first test:
  `the_probe_bot_never_waits_on_an_unarmed_pod` (greedy seed 5 leaves
  lap 1 sector 3 within 3 000 steps of its salvage).
- Per run: the step each lap starts (`lap_starts: Vec<u32>`), the
  score at each lap start, ships earned and lost per lap.
- Kills: `points_x4` (the top tier, whatever it pays after A1).
- Score by source over lap 1: kills, bosses, tally (time, no miss, no
  bomb, and A1's chain row), victory. This shows which lever moves
  risk pays.
- Summary lines: runs at the cap per bot; winners' run length (min,
  median, max, in minutes); lap 1 winners alive at lap 3 (kept);
  minutes to lap 2 and lap 3 start (median); hits per minute by lap 2
  sector (lap 2 sector 1 to 8, to see the lap 2 curve) as well as by
  lap; the danger at each lap 2 sector start, median over greedy
  winners (T13); a T9 check line (each fight sector over the one before).
- Re-record today's numbers after the bot fix (only seed 5 style runs
  should change) as the round's "before" row.

The probe stays `#[ignore]` and print-only.

### A1. Bravery pays double (M, probe)

**Player words**: hide at the bottom and your gauge burns twice as fast;
hold the top tier and it pays x5, not x4; and when the boss falls, the
chain you still hold pays a CHAIN bonus in the tally, links times the
multiplier.

Steps, one at a time, probe after each, stop when T4 to T7 are met:

1. **Low drain.** While the chain's gauge drains (`chain_drains`) and
   the ship's centre is below `QUICK_LINE` (`ship.y > QUICK_LINE`), the
   gauge loses `CHAIN_LOW_DRAIN` steps a step instead of one. Above the
   line nothing changes. In `drain_chain`: `saturating_sub(drain)`.
   Expected: the safe bot (home at the bottom) drops tiers about twice
   as often; T6 falls towards 25. The hunter (`HUNT_Y` 180, above the
   line) is touched only while dodging low.
2. **x5 at the top.** `CHAIN_MULS: [u32; 4] = [1, 2, 3, 5]` replaces
   `CHAIN_MAX_MUL`; `Chain::mul` returns `CHAIN_MULS[tiers]`.
   `floor_below` keys on the tier index, not the multiplier value (it
   matches on `mul` today: rewrite it on `tier()`, a new
   `Chain::tier() -> usize` 0 to 3, so x5 drops to x3's floor, 20
   links). Every `mul >= 2` style check that means "tier 1 or more"
   moves to `tier() >= 1` (grep `mul()` in the core and game crates:
   the HUD colour by tier, the callouts, `Sound::ChainUp(mul)`,
   `Sound::ChainDrop(mul)`, the bots' x2 / x3 counters, the medals).
   The HUD shows `X5`; the tier colours stay four (dim, green, gold,
   white and red).
3. **Chain tally.** `Tally.chain_bonus = chain.links * CHAIN_TALLY_POINTS
   * chain.mul()` at the boss's fall (links after the boss's own 5),
   added to `Tally::bonus()`. The tally panel gains one row,
   `CHAIN 34 X3   10200` (both layouts; the panel must still fit, test
   `the_tally_fits_in_both_layouts` or the existing panel test). The
   final's tally pays it too.
4. **Reserve, only if T4 is still under 2.0**: `QUICK_MUL` 2 -> 3 (the
   safe bot earns no QUICK kills, so this is pure reward for flying
   high). Do not touch the tier thresholds `[8, 20, 40]` or
   `CHAIN_STEPS` 75: reaching the tiers is already as hard as round two
   wanted.

If T7 rises over 60 after step 2 (the hunter's x5 kills weigh more),
keep x5 and lower nothing: report it. T7's band was set for "how often
you hold x2", and x5 inflating the share is the intended reward; the
reviewer judges it. If T11 (lap 1 wins) climbs, that is A3 and A4's job.

| Name | Old | New | Unit | Why |
|---|---|---|---|---|
| `CHAIN_LOW_DRAIN` | none (1) | 2 | gauge steps per step below the line | hanging back costs: the 75-step window becomes 37.5 steps, under a typical wave gap (40 to 90), so a low pilot drops a tier between most waves |
| `CHAIN_MULS` | x1 to x4 (`CHAIN_MAX_MUL` 4) | `[1, 2, 3, 5]` | multiplier per tier | pay more at the top rather than reach it sooner; x4 to x5 is +25 percent on the brave pilot's best kills |
| `CHAIN_TALLY_POINTS` | none | 100 | points per link, times the multiplier, at a boss's fall | a chain held through the boss pays: greedy's median 34 links at x3 is 10 200, a timid 12 at x2 is 2 400; grows with the tier held |
| `QUICK_MUL` (reserve) | 2 | 3 | multiplier | only if T4 is short after steps 1 to 3 |

Arithmetic for the expectation (round two's probe): greedy lap 1 kill
points are 58 percent at x2 or more and 26 percent at x3 or more; safe
39 and 13. The low drain mostly removes safe's x2 time (target 25), the
x5 adds about +3 percent to greedy's kill points, the tally about +7 to
10 percent to greedy's lap 1 score (a fight sector averages about 44 000
points for a lap 1 winner) and about +3 percent to safe's. A0's score by
source checks this before and after each step.

Failing-first tests (core):
`below_the_quick_line_the_gauge_drains_twice_as_fast`;
`above_the_quick_line_the_gauge_drains_as_before`;
`the_top_tier_pays_five`;
`a_drop_from_the_top_tier_lands_on_the_third_tiers_floor`;
`a_boss_fall_pays_the_chain_held_times_its_multiplier`;
`a_lost_ship_leaves_no_chain_bonus` (the tally after an O1 fall on a
lost ship pays 0 for the chain). Game: `the_hud_shows_x5_in_the_top_tiers_colour`,
the tally row in both layouts. QA's soak invariant "each drop costs
exactly one tier" is restated on `tier()`.

### A2. No lull at the top (M, probe)

**Player words**: lap 2 opens as hot as lap 1's final; revenge fire
arrives with the MK II bosses; the elite tide and the short fuse come a
lap sooner; the stronger your ship, the hotter lap 2 runs; and the short
fuse is tight, never unwinnable.

Rules, each its own commit and probe:

1. **Lap base table.** `LAP_BASE: [u32; 3] = [0, 6, 9]` (lap 1, lap 2,
   lap 3 and later) replaces `LAP_STEP` in `Field::base_for`: `base =
   difficulty(stage) + harder + LAP_BASE[lap] + HEAT_STEP * heat`,
   capped at `DANGER_MAX`. Lap 2 base by sector: 6 7 8 9 10 10 (dock)
   10; lap 3 on: 9, then 10. Today lap 2 is 3 4 5 6 7 8 9 9. With the
   run ramp (`RISE_MAX` 1.5, nearly full by lap 2) and gear, lap 2
   sector 1 starts at 9 or 10 live, where lap 1 ended (T13). Boss hit
   points follow the base (`boss_hp`), so lap 2's MK II bosses arrive
   with 200 to 240 hits instead of 140 to 210: the showpiece is now
   also the hardest fight.
2. **Twists one lap sooner.** `REVENGE_LAP` 3 -> 2, `TIDE_LAP` 4 -> 3,
   `FUSE_LAP` 5 -> 4. Revenge fire is the twist that hits a bold
   pilot (it lifted greedy's lap 3 from 0.15 to 0.57 hits a minute in
   round two), so it is the lever for T8. `lap_banner` in `game.rs`
   becomes `lap_banners(lap) -> &'static [&'static str]` because lap 2
   now has two (`BOSSES MK II`, then `REVENGE FIRE`: the match arms
   would collide, `SECOND_FORM_LAP == REVENGE_LAP`). The banners queue
   as today's `next_banners` do. The medals (`game/medals.rs`) and the
   game over "where you reached" text need no change; check any test
   that hard-codes lap 3, 4 or 5 for a twist.
3. **Gear ceiling by lap.** `GEAR_MAX_BY_LAP: [f32; 2] = [2.0, 3.0]`
   (lap 1, lap 2 and later) replaces `GEAR_MAX`. In lap 2 sector 1 a
   ship at power 10 to 12 (greedy's median) is pushed to 10 at once.
   Also, the elite promotion (`Field::promotion`) reads the danger
   over the base **before the cap** (`danger_raw() - base`), still
   within `HEAT_ELITE_MAX`: at base 10 today `over` is 0 and promotions
   stop, so a strong ship at the top meets no more elites than a weak
   one. Now gear and time over the cap still bring elites.
4. **Fuse margin (QA D2).** From `FUSE_LAP` a boss's hit points count
   at most `FUSE_GEAR_HP_OVER_MAX` 2 tenths of gear (x1.2), not 5
   (x1.5): the clock is the late game's danger, and the boss stops
   growing with the gear. The toughest boss at the floor then has
   240 x 1.2 = 288 hits: about 1 730 steps of unbroken plain-gun fire
   (6 steps a hit, QA's measure: 360 hits took 2 160) plus about 150
   steps of entry, so about 1 880 of 2 400, leaving 22 percent (T12).
   `FUSE_STEP` 300 and `FUSE_FLOOR` 2 400 stay: lap 4 2 700, lap 5 on
   2 400.

| Name | Old | New | Unit | Why |
|---|---|---|---|---|
| `LAP_STEP` | 3 | removed | | replaced by the table |
| `LAP_BASE` | lap 1, 2, 3: 0, 3, 6 | `[0, 6, 9]` | danger levels added to every base | lap 2 starts at lap 1's final base (stage 7 and later: `MAX_DIFFICULTY` 6), so the run never cools between laps |
| `REVENGE_LAP` | 3 | 2 | lap | the twist that presses a bold pilot, with the MK II bosses |
| `TIDE_LAP` | 4 | 3 | lap | lap 3 keeps a new rule |
| `FUSE_LAP` | 5 | 4 | lap | runs now end around laps 3 and 4 (A4), so players meet it |
| `GEAR_MAX` | 2.0 | `GEAR_MAX_BY_LAP` `[2.0, 3.0]` | danger levels | a geared ship at lap 2 sector 1 reaches 10 |
| promotion's `over` | `difficulty() - base` (capped) | `danger_raw() - base` (uncapped), chance still at most 0.2 | levels | gear keeps meaning more elites at the cap |
| `FUSE_GEAR_HP_OVER_MAX` | (5, as `GEAR_HP_OVER_MAX`) | 2 from `FUSE_LAP` | tenths of boss hit points | QA D2: 22 percent of the clock to spare at the floor |

Failing-first tests (core):
`lap_two_sector_one_starts_at_lap_one_finals_base`;
`lap_bases_never_fall_from_one_lap_to_the_next` (every sector, laps 1
to 6, heats 0 to 3);
`revenge_fire_starts_on_lap_two`, `the_tide_on_lap_three`,
`the_fuse_on_lap_four` (the existing lap-twist tests, moved);
`a_strong_ship_meets_elites_at_the_cap` (base 10, power 12: chance
above 0);
`a_geared_plain_gun_downs_a_short_fuse_boss_with_a_fifth_of_the_clock_left`
(rewrites QA's `a_geared_plain_gun_still_downs_a_short_fuse_boss_in_time`:
every kind, lap 6, base 10, at most 80 percent of `boss_timeout()`).
Game: `lap_two_shows_both_banners`. Fairness: the existing lap 5
firing oracle runs at lap 4 and lap 5 (every twist on), 0 hits and at
most `BULLETS_READABLE` 48 bullets; the ignored 20-seed sweep with laps
2 and 4 added.

Probe after each of 1 to 3: T8 (lap 2 against lap 1 sector 8), T13,
lap 2 by sector, T1 and T2 (these move here too: lap 2 now costs
ships).

### A3. Lap 1's back half: spite enemies teach revenge fire (M, probe)

Round two showed that raising the danger number does not hit the hunter
(its deaths are its lapses at 12-step lookahead, and danger 10 is fully
dodgeable); what did hit it was revenge fire. So the lap 1 back half
gets a preview of revenge, which is also good teaching: **teach** it in
lap 1 on a few marked enemies, **test** it on every air enemy from lap
2, **twist** it with the tide and the fuse.

**Player words**: from sector 4, some enemies glow with a hot core.
Shoot one from afar and it spits one slow aimed shot as it dies; kill it
point-blank and it does not. More of them each sector.

Rule (`crates/skyfire-core`): an air enemy that could fire revenge
(same kinds as `REVENGE_LAP`'s rule) is a **spite** enemy in lap 1 if
`spite_roll(course_seed, id) < SPITE_SHARES[stage - 1]` (a stateless
hash with `SPITE_SALT`, like `promote_roll`; scripts unchanged). A
dying spite enemy runs the revenge code path with every revenge rule
(not within `SAFE_FIRE_DISTANCE`, at most `REVENGE_MAX` revenge bullets
in flight, bullet speed by the danger capped at `REVENGE_SPEED_MAX`).
From `REVENGE_LAP` every such enemy fires, so `spite` is then moot.
`Enemy::spite: bool` is public for drawing.

Drawing (`games/skyfire`): a spite enemy draws a 2 x 2 core in
`SCARLET` blinking on `frame(steps, 8, 2)` (offset by x, like the
idles), inside its sprite, so its silhouette and hit box are unchanged.
Revenge bullets already have their look.

| Name | Value | Unit | Why |
|---|---|---|---|
| `SPITE_SHARES` | `[0.0, 0.0, 0.0, 0.15, 0.25, 0.35, 0.0, 0.5]` | share of air enemies, by lap 1 sector (7 is the dock) | appears alone and rare in sector 4 (after the sector 3 wall of round one is past), rising with the sector to half in the final: the hunter's falling curve (0.80, 0.50, 0.46, 0.36) gets its pressure back where it fell |
| `SPITE_SALT` | a new 64-bit salt | | independent of the elite roll |

If T9 overshoots (a sector far above the one before) or T11 falls under
20 of 80, step the share down 0.05 at a time from the top; if T9 is
still short, raise sector 5 and 6 first.

Failing-first tests (core): `no_spite_enemy_before_sector_four`;
`spite_enemies_follow_the_shares` (over 200 seeds, the share per sector
within 0.05 of the table); `a_spite_enemy_killed_point_blank_fires_nothing`;
`a_spite_enemy_shot_from_afar_fires_one_aimed_bullet`;
`lap_one_scripts_are_unchanged` (the existing hash test passes as is);
`every_lap_one_sector_with_spite_can_be_dodged` (the firing oracle at
lap 1 sector 8, danger 10, share 0.5: 0 hits, at most 48 bullets).
Game: the core blinks, the sprite size is unchanged
(`sprites_match_their_hit_boxes`), a screenshot of sector 5 with spite
enemies in both layouts.

### A4. Every run ends (S, probe; last of the rules)

**Player words**: your first spare ship comes at 80 000, the next at
240 000, then 480 000, 800 000 and so on: each costs 80 000 more than
the last. You hold five ships at most; a ship earned with five in hand
pays 20 000 instead. The pause box and the game over screen say when
the next one comes.

Rule (`check_extra_life`): `ships_earned` counts ships given by the
score; on each, `next_extra += EXTRA_SHIP_FIRST + EXTRA_SHIP_GROWTH *
ships_earned` (gaps 80 000, 160 000, 240 000, ...; the nth ship at
40 000 x n x (n + 1)). At `MAX_LIVES` the ship becomes
`FULL_STOCK_POINTS` with a pop `FULL` over the ship and the extra ship
sound. One ship a step at most, as today. `Field::next_ship_at() ->
u32` is public for the HUD.

Why this schedule (arithmetic with today's probe, to be confirmed by
A0's per-lap scores): a greedy winner reaches the lap 1 win at about
350 000 points (after A1 a little more): 2 ships, against 4 today. The
nth threshold grows with n squared while late laps score about 240 000
a minute, so over an hour's 14 million points a run would earn about 18
ships, not 116, and late gaps of 1.2 to 1.4 million mean one ship every
5 or 6 minutes at lap 4, against 0.5 to 1 hits a minute after A2 and A3.
Arriving at lap 3 (about 12 minutes in) with 2 to 4 ships and losing
net 2 to 3 ships a lap, the median winner should fall in lap 3 or 4,
which is 15 to 25 minutes (T2).

| Name | Old | New | Unit | Why |
|---|---|---|---|---|
| `EXTRA_LIFE_EVERY` | 80 000, flat | removed | points | flat ships outran every danger (80 to 116 a run) |
| `EXTRA_SHIP_FIRST` | | 80 000 | points | the first spare comes as today, in sector 3 or 4 of a good lap 1 |
| `EXTRA_SHIP_GROWTH` | | 80 000 | points added to each gap | gaps 80k, 160k, 240k...: ships slow as the score explodes |
| `MAX_LIVES` | 9 | 5 | ships | a stock of 9 refilled three times a minute made late hits free; 5 is a buffer, not a bank |
| `FULL_STOCK_POINTS` | | 20 000 | points | a ship earned on a full stock is not wasted |

Fallback, in order, if T1 or T2 miss: (a) steeper, gaps doubling
(`EXTRA_SHIP_GROWTH` becomes a factor 2: 80k, 240k, 560k, 1.2M, 2.48M);
(b) `MAX_LIVES` 4. If runs end too soon (T2 under 15 minutes, or T11
under 20 of 80): `EXTRA_SHIP_GROWTH` 60 000. Never touch `START_LIVES`
3 (the first 10 seconds and sector 2 stay as they are).

Failing-first tests (core): `each_extra_ship_costs_more_than_the_last`
(thresholds 80k, 240k, 480k, 800k granted once each);
`the_stock_holds_five_ships_at_most`;
`a_ship_earned_on_a_full_stock_pays_points`;
`a_big_score_jump_grants_one_ship_a_step` (a victory bonus that passes
two thresholds grants them on two steps). Game: the pause box shows
`NEXT SHIP 480000` and the game over box shows it when the run ended
with no ship earned past it (both layouts; the HUD's lives row draws 5
icons, no `X9` fallback needed but kept). QA soak invariant: lives
never over 5.

### A5. MK II bosses: a part and a pose each (M)

**Player words**: a second-form boss looks rebuilt, not repainted: it
has new hardware for its new attack, and that hardware opens before it
fires.

Art (`games/skyfire/src/sprites.rs`, drawn in `draw_boss` after the
body, as the ports and holes are): one overlay sprite per kind, two
frames (closed, open), drawn only for `boss.lap >= SECOND_FORM_LAP`,
within the 64 x 32 boss box (hit box unchanged):

| Boss | Third attack (borrowed) | New part | Open pose |
|---|---|---|---|
| `CORE II` | Ring | a segmented collar of armour plates round the dome, 4 plates | the plates slide apart, showing the hot ring emitter (`FIRE` colours) |
| `CARRIER II` | Sweep | a twin-barrel turret slung under the hull centre | barrels drop and their muzzles glow |
| `LANCER II` | Fan | a crown of three nozzles on top | nozzles flare open in a fan |

The open frame shows from `MK2_POSE_STEPS` 30 steps before the third
attack's first volley until it ends: a telegraph, not only decoration.
This needs one core getter: `Boss::attack()` and the steps to its next
volley, or `Boss::winding_up(attack) -> bool` (pure, read-only); no
rule changes.

Each part is three colours plus clear in the boss's own sub-palette
(`palette::boss_armour` for MK II), lit from the top left, dark outline
where it meets the body.

Tests (game): `every_second_form_boss_has_a_part_the_first_lacks` (draw
each kind at laps 1 and 2 with a single solid palette; the masks differ
by at least 40 px); `the_mk2_part_opens_before_the_third_attack`
(the open frame shows `MK2_POSE_STEPS` before the volley);
`every_sprite_has_three_colours_and_clear`;
`sprites_match_their_hit_boxes`; `nothing_on_the_field_draws_outside_it`;
F3's name test stays green. Screenshots: each MK II closed and open, both
layouts.

### A6. Teach the chain (M)

**Player words**: a faint dashed line crosses the field; fly above it
and it lights up gold (your kills can be QUICK, and your gauge drains
at the normal rate); drop below it and the gauge bar under the field
burns red-hot. The title screen explains it on its second page.

1. **The QUICK line** (`draw_quick_line`): dashes `QUICK_DASH` 3 px on,
   `QUICK_GAP` 5 px off, 1 px tall, across the field at `QUICK_LINE`,
   anchored to the field (no scrolling), drawn behind enemies, bullets,
   drops and the ship. `NIGHT` while the ship is below the line,
   `BROWN` while above. The gold edge ticks stay. Not on the ready
   screen; drawn in play, pause and the boss fight; not in docks,
   salvage, the route or the victory (no chain there).
2. **The burning gauge**: while the low drain applies (A1 rule 1), the
   field gauge (A11 of round two) draws in `SCARLET` alternating with
   its tier colour every 4 steps. Pure drawing from `Field` state
   (`ship.y`, `chain_drains()` made public as `Field::chain_draining()`).
3. **The title legend, page two**: the legend alternates every
   `LEGEND_PAGE_STEPS` 240 steps (4 s) between today's page (drops and
   three pickups) and a chain page, four lines, each an icon and one
   line (at most 24 characters, upper case, `text::drawable`):
   - a small tier-coloured gauge bar: `KEEP KILLING: X2 X3 X5`
   - a gold dashed line: `FLY ABOVE IT: QUICK X2`
   - a red-hot gauge bar: `BELOW IT THE GAUGE BURNS`
   - a swatch of the fury sky (A7): `RED SKY: DANGER UP`
   If A1 step 4 raised `QUICK_MUL`, the second line reads its value
   from the constant (format, not a literal).

| Name | Value | Unit | Why |
|---|---|---|---|
| `QUICK_DASH`, `QUICK_GAP` | 3, 5 | px | reads as a line at a glance, too sparse to hide a 4 px bullet |
| line colours | `NIGHT` below, `BROWN` above | master | faint when off, warm when on; neither matches a bullet or a gold pickup |
| `LEGEND_PAGE_STEPS` | 240 | steps | two pages within 8 s, the time a player reads a title |

Tests (game): `the_quick_line_crosses_the_field` (at least 35 percent
of the field width lit on the line's row); `the_quick_line_lights_above_it`;
`the_quick_line_never_covers_a_bullet` (a bullet on the line's row
draws over it); `the_gauge_burns_below_the_line`;
`the_title_legend_turns_its_page`; `every_legend_line_fits_in_both_layouts`.
Screenshots: ready page 2, play below and above the line, both
layouts.

### A7. The warming sky (M)

As specified in round two's A12 (`skyfire-round2.md`, section 3, A12),
unchanged except where noted:

- Moods from the live danger: calm 0 to 2, tense 3 to 5, hot 6 to 8,
  fury 9 to 10; nebula core and edge, far stars, and a dithered haze on
  the field's left and right 12 px (none, `Dither::Quarter`,
  `Dither::Quarter`, `Dither::Half`).
- New master colours in `crates/sandbox-ui/src/pixel/palette.rs`, with
  names, roles and entries in `MASTER` (count 39 -> 41):
  `WINE` (72, 16, 40) "a hot sky" and `EMBER` (56, 12, 20) "the hottest
  sky". The xtask `PALETTE` test (landing page colours must be master)
  is unaffected; check `MASTER`'s length is not hard-coded elsewhere
  (`grep -rn 'MASTER' crates xtask`).
- Mood changes blend over `SKY_FADE` 30 steps (old, then a half dither
  of both for 10 steps, then new).
- The sky's mood is read from `Field::difficulty()`, so a lost ship's
  ease cools it for 6 s: honest, it is the danger shown on the meter.

Tests: `the_sky_mood_follows_the_danger`; `every_sky_colour_is_master`;
`enemy_bullets_and_pickups_stand_out_on_every_sky` (luminance difference
between every enemy bullet colour, revenge bullet, pickup and the
QUICK line's lit colour and each sky colour at least the calm sky's
smallest difference today; plus in `sandbox-ui`,
`the_sky_colours_are_dark` (each under the calm nebula core's luminance
times two)). Screenshots: play at D 0, 4, 7 and 10, a boss at D 10 and
an MK II boss at D 10 (where most bullets fly), both layouts. If a
bullet colour fails, change the sky colour, never the bullet.

### A8. Music cues (S, after M2 and M3 merge, see section 5)

In `games/skyfire/src/game/cues.rs` (A owns it):

- `SONG_STAGE_B: &str = "stage2"`, added to `MUSIC_NAMES` (8 names).
- `stage_song(lap, stage) -> &'static str`: lap 1 `SONG_STAGE`; lap 2
  `SONG_STAGE_B`; lap 3 and later alternate by sector (odd sectors A,
  even sectors B). The level rule (`stage_level`, `MUSIC_LEVELS`,
  `LAP_LEVEL_MIN`) is unchanged and applies to both songs.
- The boss cue's level: `BOSS_LEVEL_FINAL` 2 when any of: the boss is
  under `RAGE_HP` of its hit points (the same third that makes it
  rage: one rule, heard and seen); the boss clock has at most
  `FUSE_ALARM_STEPS` 600 steps left and the lap is at least `FUSE_LAP`
  (the short fuse's last 10 s); the final has overloaded
  (`Field::overloaded()`). Otherwise 1. The level never drops within a
  fight (all three conditions only become true).
- Core getters this needs (read-only): `Boss::raging() -> bool` (the
  existing test at lib.rs 2553 moved into a method) and
  `Field::boss_steps_left() -> Option<u32>` (`None` for the final).

| Name | Value | Unit | Why |
|---|---|---|---|
| `SONG_STAGE_B` | `"stage2"` | track name | M's second arrangement |
| `BOSS_LEVEL_FINAL` | 2 | music level | the boss's final layer |
| `FUSE_ALARM_STEPS` | 600 | steps (10 s) | the last stretch of a short fuse; a bar at 180 BPM is 80 steps, so the layer lands within 1.3 s |

Tests (game): `lap_one_plays_stage_a_and_lap_two_stage_b`;
`lap_three_alternates_the_stage_by_sector`;
`a_raging_boss_brings_the_final_layer`;
`the_short_fuses_last_ten_seconds_bring_the_final_layer`;
`an_overloaded_final_brings_the_final_layer`;
`the_boss_layer_never_drops_within_a_fight`; and QA's
`music_session` restated (cue equals the rules, every step).
`every_song_and_jingle_the_game_asks_for_exists` (M's test) passes with
the new name.

### A9. Docs, screenshots, measurements, summary (S)

README Skyfire entry (ships at growing scores, five at most; x5; the
QUICK line; the sky), `plans/claude/skyfire.md` rules sections, this
plan's `## Measurements` (before and after each probed item, 80 seeds,
with the commit), `skyfire-round3.summary.md`. Screenshots in both
layouts of every new screen (listed in section 6).

## 4. Workstream M: `game-music`

The soundtrack's motif (E, B, A, B, D, E) and voice rules (two pulses,
a triangle, noise; never more than four voices at once in any level)
stay. Nobody has listened to round two's music yet, so this round's
targets are **measurable** (RMS, brightness, peak, length, memory) and
leave named gains and tempos for the user's ears to adjust after.

### M0. Measure the music (S, first)

Add to `crates/sfx` (bevy-free, tested): `pub fn rms(&[f32]) -> f32`,
`pub fn peak(&[f32]) -> f32`, `pub fn crossings_per_second(&[f32]) ->
f32` (zero-crossing rate, the brightness proxy the critic used), and
`pub fn db(ratio: f32) -> f32`. In `games/skyfire/src/music.rs` an
ignored test `print_the_mix` prints, for every track and every level,
length, RMS, peak and crossings per second, so before and after numbers
go into this plan.

Record today's numbers first (the critic's: RMS 0.074 at stage level 1,
0.084 at level 3, boss 0.074; peaks 0.24 to 0.32).

### M1. Heavier top levels (S)

Remix the stage's stems so level 3 is heavier, not only busier: level 1
thinner (lead and bass, soft hats), level 3 with the bass doubled in
octaves on every beat, a sustained harmony under the lead, kick and
snare on the noise voice at full kit gain. Gains are named constants;
the sum stays under `PEAK` 0.35 at every level.

Targets (tests in `music.rs`, failing first against today's mix):

- `the_stage_gets_louder_with_each_level`: RMS level 2 at least +1.5
  dB over level 1; level 3 at least +3 dB over level 1 (T18).
- `the_stage_gets_brighter_with_each_level`: crossings per second of
  level 3 at least 1.2 times level 1.
- `the_music_stays_under_its_peak_at_every_level` (kept).

### M2. Stage B (M)

A second stage arrangement, `stage2`, for lap 2 on (A8 alternates them
from lap 3). The same motif, so the run still has one identity, but a
new arrangement a player hears as "the game moved up a gear":

- Key: a whole step up (F sharp minor) or the relative major's colour in
  the B part; tempo at least stage A's (6 frames per row, 150 BPM; 5
  frames is 180 BPM, the boss's: pick 6 with a busier groove, or 5 if it
  stays distinct from the boss).
- Form at least 16 bars, a different drum pattern and bass line, a
  counter-melody on the harmony voice in place of chord arpeggios in
  its A sections.
- Three stems and three levels exactly as stage A (calm core, harmony,
  hot core), so `MUSIC_LEVELS` and the level rule apply unchanged.

Tests: `stage_b_has_three_levels_like_stage_a`;
`stage_b_is_not_stage_a` (fewer than half of B's lead rows equal A's at
the same row, or a different key: compare the note numbers);
seams continuous, whole bars, every stem audible, peaks, at most four
voices per level (the existing tests extended to every track); M1's
loudness and brightness rules hold for B too.

### M3. Boss: 16 bars and a final layer (M)

- Lengthen `boss` from 8 bars (10.7 s) to 16 (21.3 s at 180 BPM): a B
  section that climbs, so a 50 s fight hears the loop about twice, not
  five times.
- Two levels. Level 1: today's arrangement, remixed heavier (T19: RMS
  at least stage level 2's). Level 2, the final layer (A8 cues it at a
  third of the boss's health, in the short fuse's last 10 s, and when a
  final overloads): a stem swap like the stage's hot core (the same
  lead, the bass in driving octaves, a sixteenth-note hat and a snare
  roll in the last bar, the harmony an octave up), at least stage level
  3 plus 1 dB. At most four voices.

Tests: `the_boss_loop_is_sixteen_bars`;
`the_boss_has_a_final_layer_heavier_than_the_stage_top` (T19);
`the_boss_final_layer_shares_the_lead` (like the stage's cores, so the
swap at a bar line is heard as the band pushing, not a new song).

### M4. Budget and start-up (S, measure; build only if needed)

Today 2 506 350 samples, 10.03 MB, 72 to 91 ms in wasm. Expected after
M2 and M3: stage B 3 stems of 470 400 to 564 480 samples (1.41 to 1.69
million), boss 3 stems of 470 400 (1.41 million, replacing 235 200):
about 5.4 million samples, about 21.5 MB, about 160 to 200 ms in wasm
by proportion.

- `the_music_budget_is_under_ten_megabytes` becomes
  `..._under_twenty_four_megabytes` (T22), with this arithmetic in its
  doc comment.
- Time the render natively and in wasm as round two did
  (`music-engine.md`). If wasm exceeds 300 ms: add
  `Music::add_tracks(Vec<Track>)` to `sandbox_ui::music` (new tracks
  appended, no state lost; a test), render the title and stage A at
  start-up and the rest one track per frame after the first frame, from
  `main.rs` (M owns it). A `want` of a track not yet added waits
  silently (a test), so the cue may arrive first.
- Report wasm size (`wasm-opt -Oz`, gzip) before and after.

### M5. WAVs and the listening sheet (S)

Into the session scratchpad: every track at every level, each loop
twice back to back (to hear the seam), and two montages: the stage
stepping 1 -> 2 -> 3 on bar lines, and the boss 1 -> 2. In this plan's
`## Measurements`, a short listening sheet for the user: what to listen
for in each file, and which named constants to change for each likely
complaint (a gain per voice, the tempo per song, `DUCK_GAIN`). The
user's ear test (seams, bar cross-fades, ducking, music against effects
on phone speakers) remains open and is listed as such.

## 5. The interface between A and M

### Files

| Path | Owner | Notes |
|---|---|---|
| `crates/skyfire-core/**` | A | |
| `games/skyfire/src/{game.rs, game/**, backdrop.rs, palette.rs, sprites.rs, sounds.rs}` | A | includes `game/cues.rs` and `game/tests/qa.rs` |
| `crates/sandbox-ui/src/pixel/palette.rs` | A | `WINE`, `EMBER` |
| `games/skyfire/src/music.rs` | M | keeps `pub fn tracks()`, `DUCK_UNDER`, `DUCK_SECONDS` (cues.rs imports them) |
| `games/skyfire/src/main.rs` | M | only if M4 needs lazy rendering; A does not touch it |
| `crates/sfx/**`, `crates/sandbox-ui/src/{music.rs, audio.rs}` | M | |
| README Skyfire entry | A | M adds no line this round |
| `plans/claude/skyfire.md` | A, except `## Music` | M edits only `## Music` |
| `plans/claude/music-engine.md` | M | |
| this plan's `## Measurements` | both, in separate subsections (`### A...`, `### M...`) | |

Nobody else edits `main.rs`: `Game::cue_music` (in `cues.rs`) already
does the whole per-frame hand-off, and `main.rs` only calls it.

### What M provides (track names and levels)

| Track | Levels | Level meaning | Exists today |
|---|---|---|---|
| `stage` | 3 | 1 calm, 2 plus harmony, 3 hot | yes (remixed in M1) |
| `stage2` | 3 | the same three meanings | new (M2) |
| `boss` | 2 | 1 the fight, 2 the final layer | 1 level today (M3 adds 2) |
| `title`, `clear`, `over`, `best`, `victory` | 1 | | yes, unchanged |

The engine clamps a level to the track's levels (`Music::want`), so A
asking `boss` at level 2 before M3 lands plays level 1: harmless. An
unknown song name asserts in debug builds, so A8's `stage2` must not
merge before M2.

### What A provides (in `cues.rs`, A8)

```rust
pub const SONG_STAGE_B: &str = "stage2";
/// Every song and jingle the game asks for (M's test checks them).
pub const MUSIC_NAMES: [&str; 8] = [SONG_TITLE, SONG_STAGE, SONG_STAGE_B,
    SONG_BOSS, JINGLE_CLEAR, JINGLE_OVER, JINGLE_BEST, JINGLE_VICTORY];
/// The boss's final layer.
pub const BOSS_LEVEL_FINAL: u8 = 2;
/// The short fuse's last stretch that brings the final layer (10 s).
pub const FUSE_ALARM_STEPS: u32 = 600;
/// The stage song for a sector: A on lap 1, B on lap 2, then by sector.
pub fn stage_song(lap: u32, stage: u32) -> &'static str;
```

`MusicCue { song, level, paused }` is unchanged; `Game::music()` fills
`song` with `stage_song(..)` in the waves and `level` with 1 or
`BOSS_LEVEL_FINAL` in a boss fight.

### Parallel order

1. A0 to A7 and M0 to M3 run in parallel; they share no file.
2. M's PR (M0 to M5) merges first if it is ready first: `stage2` and the
   boss's second level are rendered but not asked for yet; nothing
   changes in play except the remixed levels.
3. A8 is the last commit of A's second PR. If M has not merged when A's
   second PR is otherwise ready, A8 moves to a small PR of its own after
   M merges (about 150 lines), and the rest ships.

## 6. Verification

- **Checks** on each PR before it is opened:
  `.claude/skills/rustgame-checks/scripts/checks.sh` (fmt, clippy
  native and wasm32, tests, docs, the wasm32 build); report the exact
  totals (round two ended at 1 956 tests).
- **Probe, before and after**, 80 seeds
  (`SKYFIRE_PROBE_SEEDS=80 nix-shell --run "cargo test -p skyfire-core
  --release probe_metrics -- --ignored --nocapture"`), CSV in the
  session scratchpad: A0 (the new before row), after each step of A1,
  after each rule of A2, after A3, after A4, and at the end. The
  section 1 target table is filled in with "after" values. The 20-seed
  table is reported once at the end for continuity with the critic.
- **Fairness**: `every_wave_and_boss_attack_can_be_dodged_at_danger_max`
  and the firing oracles (lap 1 sector 8 with spite at 0.5; laps 2, 4
  and 5 with every twist from its new lap): 0 hits, at most 48 bullets;
  the ignored `every_seed_can_be_dodged` sweep with laps 2 and 4 added,
  run by hand in release; T12's fuse test.
- **Soak**: QA's `qa_soak_hunt` (200 seeds, 200 000 steps, heats 0 and
  3) with its invariants updated: tiers via `tier()`; revenge bullets
  only from lap 2 or from a spite enemy; lives at most 5; the base never
  falls from a lap to the next; the boss hit point formula with
  `FUSE_GEAR_HP_OVER_MAX` from `FUSE_LAP`; the boss music level never
  drops within a fight (`qa_music_hunt`).
- **Screenshots** (`shots.sh skyfire`), both layouts, each one read: the
  QUICK line below and above, the burning gauge, title page 2, the HUD
  at X5, the tally with its CHAIN row, the sky at D 0, 4, 7 and 10, a
  boss and an MK II boss at D 10 (bullets against the fury sky), each
  MK II closed and open, spite enemies in sector 5, the lap 2 double
  banner, the pause box and game over with `NEXT SHIP`. Compare the
  unchanged screens byte for byte against the "before" PPMs.
- **Music**: M0's table before and after (RMS, peak, crossings per
  second for every track and level, T18, T19); seams, budget and
  render time (T22); WAVs and the listening sheet (M5). Say plainly
  that nobody has listened.
- **Then `game-tester`**: a QA pass on the merged result: the low drain
  (can a pilot hover exactly on the line? the comparison is `>` so the
  line counts as above), x5 drops landing on 20 links, the chain tally
  on an O1 fall, extra ships across big jumps and at a full stock,
  revenge on lap 2 with the MK II third attacks, spite counts near
  `REVENGE_MAX`, the fuse margin with the worst gear, the sky's
  contrast in motion, the boss music's final layer, `stage2` from lap
  2, music lazy render if built; QA's D3, D4, D5 rechecked.
- **Then `game-reviewer`**: a re-review in
  `plans/claude/reviews/skyfire.md` against this round's pillars. The
  bar: **8/10 or better**, with "a winner cannot lose", "lap 2 is a
  lull", "bravery pays less", "the rules are invisible" and "the field
  never shows the danger" no longer named as gaps.

## 7. Order of work

A (one branch per PR, one commit per item step):

1. A0 probe and the bot fix; record the before row (80 and 20 seeds).
2. A1 steps 1, 2, 3 (and 4 only if needed), probe after each.
3. A2 rules 1 to 4, probe after 1 to 3.
4. A3, probe; tune `SPITE_SHARES` if T9 or T11 miss.
5. A4, probe; fallbacks in order if T1 to T3 miss. PR 1.
6. A5, A6, A7: art and teaching; screenshots.
7. A8 when M has merged; A9. PR 2 (or A8 split off, section 5).

M (in parallel): M0, then M1, then M2 and M3, M4, M5. One PR.

Then `game-tester`, then `game-reviewer`, then the user decides on
merging.

## 8. Risks, and what to cut

| Risk | Mitigation |
|---|---|
| Runs now end too soon; lap 1 wins fall under 20 of 80 (A3 and A4 together) | A4 is tuned last on top of A1 to A3; `EXTRA_SHIP_GROWTH` 60 000 and smaller `SPITE_SHARES` are the knobs; `START_LIVES`, sector 1 and sector 2 are untouched |
| The low drain feels like a punishment for dodging | it applies only while draining (never in breathers), the line and the burning gauge show it, the drop is still one tier with the 45-step second chance; if QA finds it harsh, `CHAIN_LOW_DRAIN` stays 2 but the line moves down to y 220 (more room above) before anything else |
| x5 pushes greedy's x2-or-more share over 60 (T7) | report rather than undo: the share measures how often a tier is held, x5 weighs it; the reviewer judges |
| Lap 2 at base 6 to 10 with revenge is a wall, not a step | probe after each A2 rule; `LAP_BASE[1]` 5 is the fallback, then revenge stays at lap 2 and `GEAR_MAX_BY_LAP` drops to 2.5 |
| Spite enemies read as random punishment | a visible blinking core, first in sector 4 at 15 percent (alone and rare), every revenge rule (point-blank safe, at most 6 bullets, 23 steps to react) |
| Lap 1 determinism | spite and every new roll are stateless hashes; the 200-seed script hash test must pass unchanged |
| The sky hides bullets | dark colours, the contrast test, screenshots at fury with an MK II boss; change the sky, never a bullet |
| MK II parts collide with the boss's health bar or name (F3) | parts stay inside the 64 x 32 box; F3's test runs; screenshots |
| `MASTER` grows to 41 and something counted 39 | grep before editing; xtask's palette test runs in checks |
| Music memory on phones (about 21.5 MB) | M4 measures; lazy render path; fall back to 12-bar stage B if still over |
| A8 waits on M | A8 is last and can be its own small PR; the engine clamps levels so nothing breaks in between |
| Nobody has heard the music | measurable targets only; named gains; the listening sheet; the user's ear test stays listed as open |

**Cut line.** At most about 2 500 lines per PR (with tests).

- **PR A1, the rules** (`skyfire-round3`): A0, A1, A2, A3, A4, about
  1 250 lines. These carry every probe target (T1 to T13) and must land
  together for the ship schedule to be tuned on the final danger.
- **PR A2, show it** (`skyfire-round3-look`, stacked on A1): A5, A6, A7,
  A8, A9, about 1 050 lines.
- **PR M** (`skyfire-music2`): M0 to M5, about 900 to 1 050 lines.

If PR A1 grows past 2 500 lines, A3 moves to PR A2 (A4 is then tuned
without spite and re-checked after A3). If PR A2 grows, A5 (MK II
parts) moves to a third PR. Never cut A0, A1 steps 1 to 3, A2 rules 1
and 2, or A4: they are the approved core. M's cut order: M4's lazy
render (only if not needed), then the boss's B section (keep the final
layer), then stage B's length (12 bars); M0 and M1 are never cut.

## 9. Deferred

- The daily or fixed seed with its own best (critic's round one item
  5): it waits until runs end (this round), so the board compares
  skill, not stamina. Next round's first candidate.
- QA D3 (a bomb's kills can save a tier), D4 (the gauge drains before
  the shots, a 74-step window) and D5 (a fast restart plays under the
  over jingle): noted, not changed; QA rechecks them.
- A tempo step for the stage at the short fuse (a second render),
  per-voice ducking that keeps the bass, music for the other games.
- A fourth boss kind, new enemy kinds for late laps.
- Attract demo with the greedy bot; initials table; a ghost of the best
  run; medal-gated ship colours.
- Reduced-motion setting for the shake, the callouts and the sky's fade.
- Device tests still open from rounds one and two (the browser, phones,
  iOS audio, the ear test).

## Measurements

Filled in by A (probe, 80 seeds unless noted, with the commit) and M
(the mix table, budget, render time, wasm size, the listening sheet).

### Before (master 7a64277, the probe as it is)

Section 1's tables. Re-recorded after A0's bot fix as the round's
baseline.

The probe on master 7a64277 reproduces section 1's tables exactly (80
seeds: greedy wins 38, 38 of 38 alive at lap 3, 40 runs at the cap;
risk pays 1.67 and 1.54).

### A, the rules (`skyfire-round3`)

80 seeds, `SKYFIRE_PROBE_SEEDS=80 nix-shell --run "cargo test -p
skyfire-core --release probe_metrics -- --ignored --nocapture"`, about
25 s with the release build. Logs in the session scratchpad
(`probe/pNN-*.txt`). Columns: T1 greedy lap 1 winners alive at lap 3;
T2 greedy winners' run minutes, median (min to max); T3 runs at the cap
greedy / safe; T4 risk pays, lap 1 score a minute; T5 risk pays,
winners' median at the lap 1 win; T6 safe x2 share; T7 greedy x2
share; T8 greedy hits a minute, lap 2 against lap 1 sector 8; T9 the
fight sectors that miss (each at least 0.9 of the one before; 8 at
least 3); T10 the most greedy runs ending in one lap 1 sector; T11 lap
1 wins greedy / safe; T13 greedy winners' median danger at lap 2
sector 1's start (lap 1 sector 8's end); and greedy hits a minute on
lap 3.

| Step | Commit | T1 | T2 | T3 | T4 | T5 | T6 | T7 | T8 | T9 | T10 | T11 | T13 | Lap 3 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| master | 7a64277 | 38 of 38 | 60.0 | 40 / 25 | 1.67 | 1.54 | 0.37 | 0.58 | 0.18 vs 0.36 | 5/4, 6/5, 8/6, 8/3 | 15 | 38 / 35 | 6 (9) | 0.57 |
| A0 bot fix (before row) | 4e19899 | 40 of 40 | 60.0 (24.9 to 60.0) | 39 / 26 | 1.74 | 1.54 | 0.38 | 0.59 | 0.14 vs 0.44 | 5/4 0.80, 6/5 0.77, 8/6 0.88, 8/3 0.66 | 15 | 40 / 35 | 6 (9) | 0.58 |
| A1.1 low drain | 8462c7f | 40 of 40 | 60.0 | 39 / 23 | 1.88 | 1.61 | 0.23 | 0.59 | 0.14 vs 0.44 | as A0 | 15 | 40 / 33 | 6 (9) | 0.58 |
| A1.2 x5 | 8b30038 | 40 of 40 | 60.0 | 39 / 23 | 1.90 | 1.62 | 0.23 | 0.59 | 0.14 vs 0.44 | as A0 | 15 | 40 / 33 | 6 (9) | 0.58 |
| A1.3 chain tally | 67de099 | 40 of 40 | 60.0 | 39 / 25 | 1.91 | 1.61 | 0.23 | 0.59 | 0.14 vs 0.44 | as A0 | 15 | 40 / 34 | 6 (9) | 0.58 |
| A1.4 `QUICK_MUL` 3 | 296e780 | 42 of 42 | 60.0 (25.1 to 60.0) | 41 / 25 | 2.13 | 1.79 | 0.23 | 0.60 | 0.14 vs 0.43 | 5/4 0.76, 6/5 0.79, 8/6 0.88, 8/3 0.66 | 15 | 42 / 34 | 6 (9) | 0.57 |

A0 notes. The bot fix frees the three artefact runs (greedy seeds 5, 26
and 39 sat in a salvage to the cap; 5 and 26 now win lap 1, 39 dies in
sector 8) and changes the later salvages of others (16 greedy and 3 safe
rows differ): greedy wins 38 -> 40, safe 35 -> 35. The probe's kill
shares (x2, x3, top tier) count each boss's first blast too (it lasts
`2 * POP_STEPS`, so `Kills::count` meets it at `POP_STEPS` 18 steps
after the fall); rounds two and three both do, so the shares compare,
and the by-source line takes the bosses out of the kills. Lap 1 score
by source at A0, greedy: kills 0.51, bosses 0.19, boss time 0.08, no
miss 0.08, no bomb 0.03, victory 0.11; safe: 0.39, 0.26, 0.08, 0.10,
0.05, 0.11. Lap 2 starts at 5.7 min (greedy) and 6.8 (safe), lap 3 at
11.4 and 12.7.

A1 notes. The low drain touches the hunter not at all (it flies at
`HUNT_Y` 180, above the line; its runs are identical to the step but
for three scores): it is the timid pilot's tax, safe's x2 share 0.38 ->
0.23. x5 adds little (the top tier is 9 percent of greedy's kill
points). The chain tally is 2.3 percent of greedy's lap 1 score and 1.7
of safe's (the plan guessed 7 to 10: chains at a boss's fall are short,
the boss fight drains them). So the reserve step 4 was needed:
`QUICK_MUL` 3 met T4 (2.13). T5 stays short (1.79): the plan's levers
are used up; safe's winners take a minute longer over lap 1, which the
per-minute ratio counts and the score ratio does not. T7 sits at the
band's top (0.60). Lap 1 wins rose 40 -> 42 (more points, more ships):
A4's job.
| A2.1 `LAP_BASE` | dc13f66 | 41 of 42 | 60.0 (8.2 to 60.0) | 38 / 26 | 2.13 | 1.79 | 0.23 | 0.60 | 0.14 vs 0.43 | 5/4, 6/5, 8/6, 8/3 | 15 | 42 / 34 | 9 (9) | 0.59 |
| A2.2 twists a lap sooner | f94ebc7 | 40 of 42 | 60.0 (8.3 to 60.0) | 39 / 24 | 2.13 | 1.79 | 0.23 | 0.60 | 0.66 vs 0.43 | as A2.1 | 15 | 42 / 34 | 9 (9) | 0.48 |
| A2.3 gear ceiling, elites at the cap | cfa511b | 41 of 42 | 60.0 (8.9 to 60.0) | 40 / 25 | 2.13 | 1.79 | 0.23 | 0.60 | 0.49 vs 0.43 | as A2.1 | 15 | 42 / 34 | 10 (9) | 0.53 |
| A2.4 fuse cap (not probed by the plan; no lap 1 change) | e5379f9 | | | | | | | | | | | | | |
| A3 spite, tuned shares | 34a77cd | 35 of 35 | 60.0 (60.0 to 60.0) | 35 / 24 | 1.97 | 1.84 | 0.23 | 0.59 | 0.55 vs 0.74 | 5/4 0.74, 6/5 0.79 | 16 | 35 / 36 | 10 (9) | 0.56 |
| A4 as planned (growth 80 000, stock 5) | not committed | 31 of 35 | 60.0 (6.3 to 60.0) | 28 / 10 | 1.96 | 1.84 | 0.23 | 0.59 | 0.55 vs 0.68 | 5/4 0.69, 6/5 0.85 | 16 | 35 / 35 | 10 (9) | 0.53 |
| A4 fallback (a), doubling gaps | not committed | 31 of 35 | 60.0 (6.3 to 60.0) | 22 / 3 | 1.96 | 1.84 | 0.23 | 0.59 | 0.54 vs 0.68 | as above | 16 | 35 / 35 | 10 (9) | 0.53 |
| A4 fallbacks (a) and (b), stock 4: the rules' end | e6130c4 | 31 of 35 | 52.1 (6.3 to 60.0) | 15 / 3 | 1.96 | 1.86 | 0.23 | 0.59 | 0.54 vs 0.65 | 5/4 0.69, 6/5 0.85 | 16 | 35 / 35 | 10 (9) | 0.53 |

A2 notes. `LAP_BASE` alone met T13 but left lap 2 a lull for the hunter
(0.14 hits a minute: danger 10 is fully dodgeable for it). Revenge fire
on lap 2 was the lever, as the plan expected: 0.66 (T8 met); the gear
ceiling then took it to 0.49, still over lap 1 sector 8. T12, measured
by QA's `short_fuse_kill` (lap 6, base 10, the plain gun with the most
gear, entry included), every kind and seeds 1 to 3: 1 853 to 1 896
steps of 2 400, 21.0 to 22.8 percent of the clock left (was 2.8 to
4.0).

A3 notes. On 80 seeds a single sector's rate is noise: sector 5 has
about 60 000 pooled combat steps (some 10 hits), and moved 0.48 to 0.72
when only sector 4's share changed. So the shares were chosen on 240
seeds (each about 3 minutes):

| Spite shares, sectors 4 5 6 8 | 240 seeds: greedy hits a minute, lap 1 sectors 3 4 5 6 8 | Lap 2 | T4 |
|---|---|---|---|
| none (at A2.3) | 0.89 0.80 0.42 0.39 0.33 | 0.54 | 1.75 |
| the plan's 0.15 0.25 0.35 0.5 | 0.89 0.93 0.71 0.59 0.67 | 0.64 | 1.75 |
| 0.15 0.35 0.45 0.4 (chosen) | 0.89 0.93 0.75 0.59 0.57 | 0.61 | 1.75 |
| 0.10 0.35 0.60 0.4 | 0.89 0.88 0.58 0.73 0.56 | 0.58 | 1.78 |

The plan's final share of 0.5 put sector 8 over lap 2 (T8); sectors 5
and 6 sat under sector 4. With the chosen shares lap 2 stays over
sector 8 on 240 seeds (on 80 it does not: 0.55 against 0.74). T9 cannot
be met as written: sector 3 (greedy's first pick, a hard fight half the
time) runs at 0.89 on 240 seeds, so "sector 8 at least sector 3" would
need sector 8 near 0.9, over lap 2's 0.6 (T8). The back half now holds
at 0.6 to 0.9 hits a minute instead of falling to 0.33; it falls a
little from sector 4 to 6 rather than rising.

A4 notes. The plan's schedule left 28 greedy runs at the hour cap: the
hunter loses about half a ship a lap from lap 2 on (its shields take
some 80 percent of its hits: lap 4 on, about 540 hits and 95 ships
lost over the runs), not the net 2 to 3 the plan assumed, so no ship
schedule alone ends its runs. Both fallbacks, in the plan's order,
were applied: doubling gaps (`EXTRA_SHIP_FIRST` 80 000, each gap twice
the last; `EXTRA_SHIP_GROWTH` dropped) and `MAX_LIVES` 4. Greedy runs at
the cap 35 -> 15, safe 24 -> 3; the greedy winners' median run 52
minutes, the safe winners' 17.

### A, the rules' end (e6130c4), against the targets

| # | Target | 20 seeds | 80 seeds | 240 seeds | Met? |
|---|---|---|---|---|---|
| T1 | greedy lap 1 winners alive at lap 3, at most half | 6 of 9 | 31 of 35 | 82 of 94 | no |
| T2 | greedy winners' run, median 15 to 25 min | 31.3 | 52.1 | 59.2 | no |
| T3 | runs at the cap, any bot: 0 | 1 / 0 | 15 / 3 | 46 / 8 | no (was 40 / 25) |
| T4 | risk pays, score a minute, at least 2.0 | 2.05 | 1.96 | 1.74 | no on 80 and 240 (2.13 on 80 before A3) |
| T5 | risk pays, winners, at least 2.0 | 1.78 | 1.86 | 1.78 | no (was 1.54) |
| T6 | safe x2 share at most 0.25 | 0.25 | 0.23 | 0.25 | yes |
| T7 | greedy x2 share 0.40 to 0.60 | 0.60 | 0.59 | 0.58 | yes |
| T8 | greedy lap 2 hits a minute at least lap 1 sector 8's | 0.63 vs 0.51 | 0.54 vs 0.65 | 0.57 vs 0.54 | on 20 and 240, not 80 |
| T9 | lap 1 fight sectors 4 to 8 rising | | 5/4 0.69, 6/5 0.85 | 5/4 0.80, 6/5 0.78, 8/3 0.60 | no (see A3 notes) |
| T10 | greedy ends in one lap 1 sector at most 20 of 80 | 6 of 20 | 16 | 63 of 240 (21 per 80) | on 80; just over on 240 |
| T11 | lap 1 wins 20 to 32 of 80, each bot | 9 / 8 | 35 / 35 | 94 / 106 | no (over) |
| T12 | short fuse, at least 20 percent of the clock left | | 21.0 to 22.8 | | yes |
| T13 | lap 2 sector 1 danger at least lap 1 sector 8's end less 1 | 10 (9) | 10 (9) | 10 (9) | yes |
| T23 | death to next run, 31 steps | | unchanged | | yes |

Note on T4: on seeds 1 to 80 A1 met it (2.13); on 240 seeds the same
rules give 1.75. The 80-seed ratio of mean score a minute swings with a
few early deaths. Bravery pays about 1.75 to 1.85 times timidity, up
from 1.61 to 1.67; the plan's A1 levers are used up.

What would end the hunter's runs (for the next round to decide): the
late game's losses, not the ships given. Candidates: fewer shield drops
late (the shield takes most hits), the short fuse sooner, or revenge
bullets faster from lap 3.

Checks on the rules' end: `every_seed_can_be_dodged` (ignored, 20 seeds,
laps 2 and 4 added, release) passes; QA's `qa_soak_hunt` (200 seeds,
200 000 steps, hunter, masher and idle) passes at heat 0 and heat 3
with the invariants updated (tiers by `tier()`, lap 1 revenge only as a
spite enemy dies, lives at most `MAX_LIVES`, the fuse's hit point cap):
at most 39 bullets at once, danger at most 10.

### A, the look (`skyfire-round3-look`)

Screenshots (`shots.sh skyfire`, both layouts, each looked at): the
spite cores in sector 5, the pause box with NEXT SHIP, game over with
NEXT SHIP, the FULL pop, the HUD at X5, the tally's CHAIN row, the
title's chain page, the QUICK line below and above with the burning
gauge, the sky at danger 0, 4, 7 and 10, a boss at 10, each MK II
closed and open over the fury sky. Against master's 116 screens, the
ones with no fight on them are byte for byte the same (title, title at
heat and full screen, the four docks, the route, the escape: 9 a
layout); every fight screen changes (the dashed QUICK line).

Look notes. Scarlet alone did not read on a red dart, so a spite core
pulses gold and scarlet. `WINE` is (68, 16, 40), not the plan's
(72, 16, 40): at 72 it was a hair brighter than the calm nebula and
scarlet lost contrast (the contrast test failed; the sky changed, not
the bullet). The MK II parts sit where the first form is clear inside
its box (so the silhouette changes; the masks differ by 44 to 66 px,
closed or open);
LANCER II's crown is on its shoulders and head, as nothing can go above
its box. The open pose flickers gold and white so the telegraph shows
at 1x. Four ships do not fit the narrow LIVES boxes as icons: they show
one icon and X4, as nine did.

### A, checks

`checks.sh` on `skyfire-round3` (e6130c4): fmt, clippy, test, docs,
clippy-wasm32, build-wasm32 all pass, 1 979 tests passed, 0 failed. On
`skyfire-round3-look` (63e062a): all six pass, 1 992 tests passed, 0
failed. Nothing pushed; A8 waits for the music branch.

### A8 and the late laps (`skyfire-round3-late`)

A8 as planned (eac9818): `stage_song` (A on lap 1, B on lap 2, then A
on odd sectors and B on even ones), the boss at `BOSS_LEVEL_FINAL` 2
once it rages, in the short fuse's last `FUSE_ALARM_STEPS` 600 steps,
or once a final overloads; `Boss::raging` (moved out of
`Field::boss_act`) and `Field::boss_steps_left`. QA's music session
restates the rules and checks that the boss level never drops within a
fight.

The user's decision on runs that never end: harder late laps, shields
as they are. Levers in the user's order, one at a time, each probed on
240 seeds (`SKYFIRE_PROBE_SEEDS=240`, about 40 s in release; logs
`probe/l*.txt` in the session scratchpad). Laps 1 and 2 are byte for
byte the same run in every step below (every lap 1 and lap 2 line of
the probe is identical), so T4 to T13 do not move.

| Step | Commit | Greedy at the cap | Safe at the cap | Greedy winners' run, median min | Greedy hits a minute, lap 3 / lap 4 on | Safe, lap 3 / lap 4 on |
|---|---|---|---|---|---|---|
| before (look branch) | 5f58045 | 46 | 8 | 59.2 | 0.49 / 0.49 | 0.85 / 0.72 |
| 1. revenge 0.2 faster a lap past 2, to 3.4 | 3f79a04 | 45 | 6 | 58.5 | 0.49 / 0.51 | 0.84 / 0.83 |
| 2. fuse step 450, floor 2 100 (gear cap 0 to keep T12) | not kept | 45 | 10 | 58.1 | 0.49 / 0.45 | 0.84 / 0.77 |
| 3. tide 0.1 a lap to 0.8, one more elite a lap to +6 | d81554a | 45 | 8 | 52.6 | 0.49 / 0.50 | 0.84 / 0.79 |
| 4. bigger waves, 3 a lap from lap 3 to 9 | 9646760 | 14 | 4 | 29.2 | 0.72 / 0.81 | 0.82 / 0.92 |
| 4b. vees fit the field (`VEE_ARM_MAX` 7) | (in 1246622) | 15 | 4 | 33.6 | 0.72 / 0.75 | 0.89 / 0.90 |
| 4c. bigger waves capped at 5 (the oracle's) | 1246622 | 22 | 7 | 34.2 | 0.72 / 0.70 | 0.89 / 0.80 |

Where the late hunter's hits come from (a throwaway count on 120
greedy seeds, real steps only, with steps 1, 3 and 4 on): from lap 4,
72 percent are revenge bullets, 25 other bullets, 3 rams; 79 percent
land on a shield. So revenge fire is the lever, and the shield is why
no lever bites hard.

Notes.

- Step 1 keeps the reaction arithmetic: a revenge bullet never fires
  from closer than `revenge_distance` = the lap's top speed times
  `REVENGE_WARN_STEPS` (64 / 2.8 = 22.9 steps, a 20-step reaction plus
  2 steps to sidestep its width, 5 px at 2.5 px a step). At 3.4 px a
  step the point-blank zone is 78 px, which cancels most of the speed
  for a hunter at `HUNT_Y`: without the wider zone the same speeds
  gave 30 cap runs (median 43.9), which would break the arithmetic
  (64 / 3.4 = 18.8 steps). Kept: it is fair and rewards the brave.
- Step 2 changes nothing that ends a run (an escape costs points and a
  pod, not a ship); the fuse is unchanged, T12 stays 21.0 to 22.8.
- Step 4's waves: at 9 extras (and at 12, 4 a lap) runs ended sooner
  (median 26.1 to 29.2, cap 12 to 14) but vees spawned darts off both
  sides of the field, and the firing oracle at danger 10 took hits:
  at 9, 3 on seeds 1 to 80 (laps 5, 6, 8); at 12, one on the 20-seed
  sweep (lap 8); 4 extras on lap 3 took one at lap 3's danger 10
  dodge. Capped at 6 and at 4 it took one each on 80 seeds; at 5 none
  on seeds 1 to 240 (laps 3 to 8, sectors 3 and 6 firing, lap 3
  sectors 5 to 7 dodging), at most 43 bullets at once. So 5, with the
  oracle's margin thin (the search is not monotone in the extras).
- Diagnostic only, not kept (outside the user's list): `REVENGE_MAX`
  2 more a lap past 2 (to 12) on top of step 4 at 9: cap 11, median
  27.0. Elites at their most (0.2 a lap to 1.0, 3 more a lap): no
  better than step 3.

### The late laps against the targets (240 seeds, 1246622)

| # | Target | Before | After | Met? |
|---|---|---|---|---|
| T1 | greedy lap 1 winners alive at lap 3, at most half | 82 of 94 | 82 of 94 | no: lap 3 starts before any late rule, and laps 1 and 2 stay as they are |
| T2 | greedy winners' run, median 15 to 25 min | 59.2 | 34.2 | no, closer; safe winners 16.7 |
| T3 | no run at the hour cap (a handful at most) | 46 / 8 / 0 | 22 / 7 / 0 (greedy, safe, random) | no, halved |
| T4 | risk pays, score a minute, at least 2.0 | 1.74 | 1.74 | as before |
| T5 | risk pays, winners, at least 2.0 | 1.78 | 1.78 | as before |
| T6 | safe x2 share at most 0.25 | 0.25 | 0.25 | yes |
| T7 | greedy x2 share 0.40 to 0.60 | 0.58 | 0.58 | yes |
| T8 | greedy lap 2 hits a minute at least lap 1 sector 8's | 0.57 vs 0.54 | 0.57 vs 0.54 | yes |
| T10 | greedy ends in one lap 1 sector, at most 20 of 80 | 63 of 240 | 63 of 240 | as before |
| T11 | lap 1 wins 20 to 32 of 80, each bot | 94 / 106 of 240 | 94 / 106 | as before |
| T12 | short fuse, at least 20 percent left | 21.0 to 22.8 | unchanged (the fuse test passes) | yes |
| T13 | lap 2 sector 1 danger at least lap 1 sector 8's end less 1 | 10 (9) | 10 (9) | yes |

Greedy runs now end spread over laps 3 to 7 (runs ending in lap 3 to 7:
8, 12, 8, 7, 6; was 4, 4, 3, 5, 4), lap 8 or later 41 (was 62). What
would reach T2 and T3 (for the user to decide): fewer shield drops
late (79 percent of late hits land on one), or more revenge bullets in
flight late.

Fairness: `late_laps_can_be_dodged_at_danger_max` (laps 3, 6, 7 and
8, firing) in the test suite; the ignored `every_seed_can_be_dodged`
(20 seeds, laps 3 to 8 added, release) passes; QA's `qa_soak_hunt`
(200 seeds, 200 000 steps, ships kept) passes at heats 0 and 3: 600
runs each, up to lap 11, danger at most 10, at most 44 bullets at once.
`a_faster_revenge_bullet_still_leaves_time_to_react` checks every gap
from 40 to 120 px on laps 2 to 8.

Screenshots (`shots.sh skyfire`, looked at): `late-lap3` and
`late-lap5` in both layouts, danger 10, the fury sky, a vee and a
sweep coming in, the ship firing and revenge fire flying back; the vee
fits the field, the bullets read.

### Shields scarce (`skyfire-round3-shields`)

The user's decision on runs that still do not end: "Fewer shields
later". Where a late lap's shields came from (the probe now counts
them by source, 240 seeds, 1246622): of the greedy bot's 175 shields
on lap 3, 131 came at a sector's start (the deflector rim's fresh
shield) and 44 from the sector's shield drop; none from pods or docks
(the bot never bought a refit late). From lap 4 to 8, 75 percent of
greedy hits landed on a shield. So the rule rations every free shield,
the rim's as well as the drop's; a shield bought at a repair dock and
spare parts' (paid or one-off) are not rationed.

The rule: from `SHIELD_LAP` 3 a lap gives at most `shield_supply(lap)`
free shields, `SHIELD_SUPPLY` less `SHIELD_SUPPLY_STEP` a lap after,
at least `SHIELD_SUPPLY_MIN`; `Field::free_shields` counts them and
resets each lap; once they are gone the rim gives none and a wave's
shield drop comes as scrap (decided as the wave comes in, so what the
marked enemy shows is what it drops). Laps 1 and 2 are untouched: the
200-seed script hash test passes, and every lap 1 and lap 2 line of
the probe is identical in each step below (diffed).

One step at a time on 240 seeds (`SKYFIRE_PROBE_SEEDS=240`, release):

| Step | Commit | Greedy at the cap | Safe at the cap | Greedy winners' run, median min | Safe winners', median min | Greedy alive at lap 3 |
|---|---|---|---|---|---|---|
| before (late branch) | 276c7d6 | 22 | 7 | 34.2 | 16.7 | 82 of 94 |
| 1. supply 4 a lap, 1 fewer a lap, floor 1 | 49ec99b | 4 | 2 | 25.5 | 16.7 | 82 of 94 |
| 2. supply 3 (lap 3 3, lap 4 2, then 1) | a6248db | 4 | 2 | 23.6 | 15.9 | 82 of 94 |
| diagnostic: step 2 with floor 0 (not kept) | | 0 | 1 | 23.6 | 15.9 | 82 of 94 |

Hits a minute by lap, laps 3 to 8 (and the shields: drops + pods +
sector starts / hits a shield took, summed over the runs that reached
the lap):

| Step | Greedy, laps 3 to 8 | Safe, laps 3 to 8 |
|---|---|---|
| before | 0.72 0.81 0.76 0.64 0.65 0.72 | 0.89 0.88 0.97 0.84 0.69 0.66 |
| 1 | 0.72 0.85 0.70 0.72 0.57 0.64 | 0.86 0.87 0.84 0.77 0.47 0.45 |
| 2 | 0.71 0.84 0.67 0.76 0.53 0.40 | 0.87 0.83 0.76 0.54 0.69 0.30 |

| Step | Greedy shields, lap 3 / 4 / 5 / 6 | Greedy ships lost, lap 3 / 4 / 5 / 6+ |
|---|---|---|
| before | 44+0+131/187, 51+0+126/182, 37+0+117/160, 26+0+83/115 | 88, 83, 50, 147 |
| 1 | 43+0+126/182, 44+0+106/161, 21+0+66/101, 7+0+24/48 | 93, 104, 62, 122 |
| 2 | 41+0+119/173, 37+0+77/130, 13+0+21/57, 6+0+10/28 | 97, 129, 72, 70 |

Notes.

- The hits a minute do not jump: the late laps stay between 0.4 and
  0.85 for both bots (lap 1 opens at 1.24 for the greedy bot, the
  lap 1 back half 0.54 to 0.93), so no lap is a wall; what changes is
  where a hit lands. Greedy hits on a shield, laps 4 to 8: 75 percent
  before, 46 percent after step 2 (231 of about 500).
- Greedy runs now end over laps 4 to 6 (runs ending in lap 3 to 8: 9,
  21, 24, 15, 7, 6; before 8, 12, 8, 7, 6, 41).
- The 4 greedy runs still at the cap (seeds 32, 95, 183, 224) reach
  lap 11 or 12 having taken very few hits: they are at the floor (one
  free shield a lap) from lap 5 on, so only the floor reaches them.
  Floor 0 (no free shield at all from lap 6) clears them and leaves the
  median where it is; kept at 1, for the user to decide.
- Step 1 already met T3; step 2 brings T2 inside the target without a
  deeper cut (winners still reach lap 3: 82 of 94, unchanged).

Against the targets (240 seeds, a6248db):

| # | Target | Before (late branch) | After | Met? |
|---|---|---|---|---|
| T1 | greedy lap 1 winners alive at lap 3, at most half | 82 of 94 | 82 of 94 | no: the ration starts on lap 3, after the count |
| T2 | greedy winners' run, median 15 to 25 min | 34.2 | 23.6 | yes (safe 15.9) |
| T3 | no run at the hour cap (a handful at most) | 22 / 7 / 0 | 4 / 2 / 0 (greedy, safe, random) | yes, a handful |
| T4, T5 | risk pays | 1.74, 1.78 | 1.74, 1.78 | as before (laps 1 and 2 only) |

Fairness: the dodge oracle (`every_seed_can_be_dodged`, 20 seeds,
laps 3 to 8 firing at danger 10, release) takes no hit, at most
`BULLETS_READABLE` bullets; QA's `qa_soak_hunt` (200 seeds, 200 000
steps, ships kept) passes at heats 0 and 3: 600 runs each, up to lap
11, danger at most 10, at most 45 and 44 bullets at once. The ration
changes no enemy and no bullet, only which pickup a marked enemy
carries and whether the rim's shield comes.

Readable: lap 3 queues SHIELDS SCARCE after ELITE TIDE; from lap 3 the
field's foot shows the lap's free shields as pips after the shield
icon (lit while left, dark once taken), and the empty slot dark.
Screenshots (`shots.sh skyfire`, looked at): `late-lap3` (two of three
pips left, shield held) and `late-lap5` (one pip), `shields-scarce`
(the banner open, none held, three dark pips), in both layouts; every
other screen is byte for byte as before.
