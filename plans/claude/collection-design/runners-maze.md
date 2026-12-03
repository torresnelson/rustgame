# Runners, maze and driving: runner, flap, hopper, snake, trails, rally

## Features

Checked with grep over `games/<name>/src` (Paused, sfx/Sound, `sound_on`,
`storage::`, `shots::Shots`, `every_screen_draws_in_both_layouts`, ready and
over phases).

| game | pause | sound+mute | saved best | screenshots | both layouts | title+over |
|---|---|---|---|---|---|---|
| runner | yes | partial (mute on `m` key only, no touch mute) | yes | yes | yes | yes |
| flap | yes | partial (mute on `s` key only, no touch mute) | yes | yes | yes | yes |
| hopper | yes | partial (mute on `m` key only, no touch mute) | yes | yes | yes | yes |
| snake | yes | no (no `sounds.rs`, no sfx at all) | yes | yes | yes | yes |
| trails | yes | partial (mute on `m` key only, no touch mute) | yes (best streak) | yes | yes | yes |
| rally | yes | partial (mute key only, no touch mute) | yes | yes | yes | yes |

## Scores

| game | first10s | verb | readability | fairness | curve | risk | juice | scoring | presentation | sound | touch | layouts | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| snake | 4 | 4 | 4 | 4 | 2 | 1 | 2 | 2 | 3 | 1 | 3 | 3 | 33 |
| flap | 4 | 4 | 4 | 4 | 2 | 1 | 2 | 3 | 4 | 3 | 4 | 3 | 38 |
| hopper | 3 | 4 | 4 | 4 | 2 | 3 | 2 | 3 | 4 | 3 | 4 | 4 | 40 |
| runner | 4 | 4 | 4 | 4 | 3 | 2 | 3 | 3 | 4 | 4 | 4 | 4 | 43 |
| trails | 4 | 4 | 4 | 4 | 3 | 4 | 3 | 3 | 4 | 3 | 4 | 4 | 44 |
| rally | 4 | 4 | 4 | 5 | 4 | 4 | 4 | 5 | 4 | 5 | 4 | 4 | 51 |

## Games

### Snake (33)
- Verdict: a clean, well-drawn snake with tight input and nothing to chase; the weakest of the group and the only silent game in it.
- Facts: `START_STEP_MS` 160 minus `SPEEDUP_MS` 4 per meal to `FASTEST_STEP_MS` 70 (`crates/snake-core/src/lib.rs`), so the speed ramp ends after 23 meals ((160 - 70) / 4 = 22.5); `MAX_QUEUED` 2 turns buffered; `score` is the meal count (1 point each); one 20x20 board, no stages; no `sounds.rs`, no `Sound` enum.
- Biggest gap: no sound and a score with no values or choices (sound 1, risk 1).
- Top improvement: add 8-bit sound following `rustgame-sound`: core `Sound { Eat, Turn, Die, Win }` pushed in `Snake::step`/`turn`, game sounds start, pause, resume, over, best, plus `m` mute and "SOUND OFF". Why: sound and juice (principle 8). Proof: core test "eating sounds once per meal", `every_sound_the_game_plays_exists_and_is_audible`. Size S to M (core and game, copy flap's `sounds.rs` shape).
- Second: real point values and a bonus fruit: a meal is worth 10 times the speed tier, and every 5th meal a blinking bonus fruit appears for about 5 s worth 100 to 500 by how fast it is reached (risk and reward, principle 4); also a level banner when the speed cap is reached. Proof: core tests for values and bonus expiry. Size M.

### Flap (38)
- Verdict: the one-button verb feels right and the bob-until-first-flap start is ideal, but after a minute the game stops changing and there is nothing to risk.
- Facts: `GRAVITY` 0.15, `FLAP_SPEED` 2.8, `MAX_FALL` 4.5, `FLYER_RADIUS` 5 (`crates/flap-core/src/lib.rs`); `speed(score)` 1.5 + 0.02 per point capped at `MAX_SPEED` 2.1 at score 30; `gap(score)` 96 - 1 per point floored at `MIN_GAP` 72 at score 24; `SPACING` 120 px, so a column every 80 steps at start, 57 at the cap; 1 point per column; sounds flap, point, hit, best, start, pause, resume, over.
- Biggest gap: the curve is flat after score 30 and every column is worth the same (curve 2, risk 1); a crash has no burst or flash (juice 2).
- Top improvement: a risk target: a glowing firefly in some gaps, placed off the gap centre (near an edge within `EDGE_MARGIN`), worth 5 points and chaining (x2, x3) if taken in consecutive gaps; score pop-up where caught. Why: risk and reward (principle 4), scoring. Proof: core tests for the firefly value, chain reset on a miss, and the existing reachability autopilot still passing on 400 seeds with fireflies placed. Size M (core and game).
- Second: a twist after the cap: from score 30 some columns slide their gap up and down slowly (teach one alone, then every third, then mixed), with a "NIGHT 2" style banner, plus a `Burst` and 3-step hit-stop on the crash. Proof: reachability sweep with moving gaps; screenshot. Size M.

### Hopper (40)
- Verdict: a solid lane-crossing game with forgiving hits and good touch controls, but every level is the same field a little faster.
- Facts: 13x13 cells of `CELL` 20 px, `HOP_STEPS` 8, `HIT_HALF` 6 (a 12 px box in a 20 px cell), `CROSSING_STEPS` 1800 (30 s), `START_LIVES` 3, `ROW_POINTS` 10, `GOAL_POINTS` 50, `TIME_POINTS` 10, `LEVEL_POINTS` 1000; `speed_factor` 1 + `SPEEDUP` 0.2 per level capped at `MAX_SPEED_FACTOR` 2.0 at level 6; `LANES` is one fixed table of 10 lanes (`crates/hopper-core/src/lib.rs`); no extra lives (deferred in `plans/claude/hopper.summary.md`).
- Biggest gap: no new content per level (curve 2) and no extra lives or bonus targets; little juice (no pop-ups, no flash on a squash).
- Top improvement: teach, test, twist by level: level 2 sinking lily pads (blink 30 steps before going under), level 3 a bonus bug that sits in an empty goal slot for a few seconds (+200), level 4 a hostile item on a log; and an extra hopper at 10 000 points. Why: curve and risk (principles 3, 4, 9). Proof: core tests for the level each element first appears, the sink warning always preceding the sink, one life per threshold; the autopilot still clears levels 1 to 6 on five seeds. Size L (M without the hostile).
- Second: a hurry-up when the timer is under 5 s (timer bar turns red and blinks, a ticking sound) and score pop-ups for goals and the time bonus counted up. Proof: sound test, screenshot. Size S.

### Runner (43)
- Verdict: a well-tuned runner with a lovely variable jump and proven-fair courses, but the score is almost all distance, so there is no reason to play greedy.
- Facts: `JUMP_SPEED` 5.4, `GRAVITY` 0.45, `HOLD_BOOST` 0.27 for `HOLD_STEPS` 14 (32 px hop, 65 px full jump), `JUMP_BUFFER` 6, `DIVE_GRAVITY` 0.9 (`crates/runner-core/src/lib.rs`); speed 3 to 6 px/step over `RAMP_DISTANCE` 36 000 px (3 000 m at `PX_PER_METRE` 12); `EASY_UNTIL` 1 800 px; `GEM_POINTS` 10 against 15 to 30 m/s of distance points, so gems are under a tenth of a typical score; banners every 500 m.
- Biggest gap: risk and reward (2): gems sit on the safe arc over obstacles (`gems_over`, 22 px above the top) and are worth little.
- Top improvement: a gem chain: each gem taken without missing one raises a multiplier (x1 to x5 shown in the HUD, reset on a miss), gems worth 25 times the multiplier, and some gem rows placed on the riskier line (low under flyers, or high needing a full hold). Score pop-up where taken. Why: principle 4 and 9. Proof: core tests for chain growth, reset and cap; the 20-seed clearability autopilot still runs 56 000 px; a probe showing a gem-greedy bot scoring at least 1.5 times a safe bot. Size M.
- Second: rhythm by sections: every 500 m a short calm stretch (only gems) and then a denser "climax" set before the banner, instead of uniform spacing; after 3 000 m (top speed) start combining flyer-over-gap pairs. Proof: course seed sweep for clearability; spacing test per section. Size M.

### Trails (44)
- Verdict: a sharp duel with a fair crash rule, a real boost decision, three CPU levels and a proper 2-player phone mode; it lacks an arcade run and impact.
- Facts: 40x30 grid, `START_SPEED` 120 to `MAX_SPEED` 200 thousandths of a cell per tick, +1 every `SPEEDUP_TICKS` 40; boost `BOOST_FULL` 180, drain 3, recharge 1, `BOOST_MIN` 30, `BOOST_FACTOR` 2; `WIN_ROUNDS` 5 (`crates/trails-core/src/lib.rs`); CPU levels by capped flood fill (12, 80, whole grid) in `crates/trails-core/src/computer.rs`; best saved is the streak of rounds won against the CPU.
- Biggest gap: single player has no ladder or score beyond a round count (curve 3, scoring 3); crashes get a burst but no hit-stop or flash.
- Top improvement: a 1P gauntlet: easy, medium, hard back to back, then a "2ND LAP" of hard with a higher start speed, one life per round lost (3 lives), score per round won plus a bonus for the room left when the CPU crashes; best gauntlet score saved. Why: curve and scoring (principles 7 and 9). Proof: core test that each stage's level and start speed follow the table; a draw-tests screen for the gauntlet banner in both layouts. Size M.
- Second: a near-miss bonus and impact: riding a cell beside any trail for N ticks scores and plays a grind sound (risk next to walls); 4 steps of hit-stop and a 2-step flash on a crash. Proof: core test of the grind counter; sound test. Size S to M.

### Rally (51)
- Verdict: the strongest game of the group and close to arcade quality: telegraphed traffic, fuel as a timer, stages, extra cars, a full sound set.
- Facts: `MAX_SPEED` 6, `GEARS` 2, 3.5, 5, `STEER_ACCEL` 0.3, `MAX_STEER` 2.2, `GRIP` 0.8; changers blink `BLINK_STEPS` 45, racers warned `RACER_LEAD` 80 px; `INVULNERABLE_STEPS` 120; `STAGE_LENGTH` 14 400 px (40 s at top speed); `Traffic::caps` 3 + stage up to 8 cars; `HARDEST_STAGE` 9; `OVERTAKE_POINTS` 50, `CAN_POINTS` 100, `CHECKPOINT_BONUS` 1000 times the stage, `CLEAN_BONUS` 2000, `EXTRA_LIFE_EVERY` 20 000 (`crates/rally-core/src/lib.rs`).
- Biggest gap: no score pop-ups (points earned are invisible on the road), and stages differ by counts and theme, not by a new element or a breather.
- Top improvement: overtake chains with pop-ups: overtakes within 120 steps of each other count x2, x3, x4, shown as rising numbers at the passed car and a chain counter. Why: risk at speed (principle 4) and juice (8). Proof: core tests for chain window, cap and reset on a crash. Size S to M.
- Second: a bonus stage after every third stage (end of the theme cycle): no traffic, rows of cans on the racing line, a perfect bonus for taking every can, then the harder loop. Proof: core test that stage 4 starts after a bonus stage and that the bonus stage spawns no traffic. Size M.

## Group notes

- Shared strengths: every game has pause, a saved best, a screenshots test, both layouts and title and over screens; four of the six core crates (runner, flap, hopper, rally) already carry autopilot bots in `tests.rs`, and trails has `computer.rs`; fairness is high everywhere (hit insets, proven-clearable generators, telegraphed traffic).
- Shared gaps: no game has an on-screen mute (mute is a key only, so a phone cannot mute five of them, and snake has no sound at all); no score pop-ups in any game; difficulty curves in runner, flap, hopper and snake are a single capped linear ramp (speed or gap) with no new elements after the cap, no breather and no second lap; risk is weak in the three one-verb games (gems, columns and meals are flat values).
- Cross-game improvement: an attract demo on the title screen driven by the existing autopilots (runner, flap, hopper, rally test bots moved to a small public `demo` function in each core crate; trails uses `computer` for both riders): after about 10 s idle on the title, the bot plays behind "TAP OR PRESS START", any input returns to the title and starts. It makes the title alive (principle 10), shows the verb without text, and reuses tested code. Proof: per game, a test that the demo runs 3 600 steps without crashing on a fixed seed and that one tap from the demo starts a real game; screenshots of the demo in both layouts. Size M per game, smaller for each after the first. A cheaper companion for the whole group: a small speaker button in the pause box that toggles `sound_on` (S per game).
