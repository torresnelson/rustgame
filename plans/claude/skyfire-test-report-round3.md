# Skyfire test report, round three: chain, laps, ships, scarce shields, look, music

Branch `skyfire-qa3`, from `master` at 14946f8 (PRs #76 to #80
merged). Tester: `game-tester` (QA). Scope: what round three changed
(`skyfire-round3.md`, `.summary.md`): the low drain, tiers x1 x2 x3 x5,
the CHAIN tally row and QUICK x3; `LAP_BASE`, revenge from lap 2 with
its speed and point-blank zone per lap, the rising tide, the short fuse
with its gear cap, bigger late waves and spite enemies; the doubling
ship marks, the stock of 4 and FULL; the shield ration from lap 3; the
MK II parts, the QUICK line, the burning gauge, the second legend page,
the warming sky, SHIELDS SCARCE and NEXT SHIP; the music's stage B, the
boss's final layer and its cues.

## 1. Verdict

**Ship with notes.** In 136 million soak steps (laps up to 11, heats 0
and 3) with round one, two and three's invariants checked every step,
16 million steps of real `Game` sessions (music and touch), and the
targeted tests below, nothing crashed, stalled, overflowed or broke a
round three rule. Laps 1 and 2 play byte for byte as before the shield
ration (120 runs hashed every step). One minor bug was fixed (the boss
bar could draw past the field, seen only through a test's setup). The
portrait CHAIN strip's big multiplier does cut its own frame (confirmed,
by design in the code; left for a look decision). No open blocker or
major.

## 2. Coverage

| Scenario | How | Size |
|---|---|---|
| Core soak, every invariant every step | `tests/qa.rs::soak` (hunter, masher, idle; random route picks, pods, dock exits; ships topped up at 3) with round three's invariants (below) | heat 0: 200 seeds x 3 styles x 200 000 steps, **88 996 730 steps** (56 s release); heat 3: 100 seeds, **44 500 505 steps** (108 s); no ships kept (`SKYFIRE_QA_KEEP=0`): 200 seeds, 400 000 cap, **2 316 711 steps** |
| Committed soak | `every_step_of_a_soak_keeps_the_invariants` | as round two, now with round three's checks |
| Laps 1 and 2 unchanged by the ration | a throwaway hash of every step (score, lives, chain, ship, enemy and bullet counts, every drop) to the start of lap 3, at 276c7d6 (before the ration, in a separate worktree and target dir) and at 14946f8 | 60 seeds x hunter and masher, all 120 reach lap 3: **identical** |
| Music sessions | `music_session` through the real `Game` (keys, mute, pause, focus loss, bombs, route picks, game over, restart), every frame cued into a real `Music` | `qa_music_hunt`, 40 seeds x 250 000 steps (**10 M**), half with ships topped up (laps 9 to 12) |
| Touch and key sessions | `qa_session_hunt` (two fingers, one let go early, buttons, pauses, focus losses, restarts, both layouts drawn) | 200 seeds x 30 000 steps (**6 M**) |
| Revenge reaction | new tests play the nearest firing kill out step by step | laps 2 to 10 |
| Ship marks | new test raises the score to every mark | to `u32::MAX` |
| Chain farming | a throwaway probe: the final carrier overloaded, a boss hit every 70 steps, every minion shot | 36 000 steps |
| Screens | `shots.sh skyfire` (156 PNGs) before and after the fix, PPMs compared byte for byte; looked at the CHAIN strip at X1 and X5 (8x crops), the tally's CHAIN row, the pause box and game over with NEXT SHIP, FULL +20000, the title's chain page, the sky at D 10 with a boss, every MK II open, late laps 3 and 5, SHIELDS SCARCE | both layouts |
| Music data | `print_the_mix`, the music module's tests (names, seams, whole bars, 16-bar boss, levels louder and brighter, peaks, four voices, budget) | every track and level |
| Checks | full `rustgame-checks` | section 4 |

Round three invariants added to the soak (`round_three` in
`crates/skyfire-core/src/tests/qa.rs`), on top of rounds one and two:

- ships: at most one a step; `next_ship_at` equals the doubling marks
  restated in `u64` (80 000, 240 000, 560 000, ..., held at `u32::MAX`);
  no step ends with the score past the mark and no ship given; a ship
  only once the score reached its mark; with the stock full it pays
  `FULL_STOCK_POINTS` with a FULL pop and lives stay at most 4;
- shields: free shields never past `shield_supply(lap)`; on a rationed
  lap the shield comes on only from the ration (the count rises) or a
  pod (refit, spare parts); a wave spawned with no free shield left
  never carries a shield;
- tally: `chain_bonus == chain x 100 x chain_mul`, `chain_mul` the
  multiplier of `chain` links, and no chain paid by a ship already out
  at the start of the step;
- revenge: new bullets from at least `revenge_distance(lap)` (was round
  one's 64 px), every revenge bullet at most `revenge_speed_max(lap)`;
- kept from round two: tiers by `tier()`, one tier per drop cause (x5
  falls to 20), the gauge at 1 or `CHAIN_LOW_DRAIN` a step, lives at
  most `MAX_LIVES`, the boss's hit points with `FUSE_GEAR_HP_OVER_MAX`
  from `FUSE_LAP`, lap 1 revenge only as a spite enemy dies.

Soak totals (200 seeds each, ships kept at 3):

| Run | Steps | Clears | Escapes (lap 4+) | Victories | Ships lost | Max lap | Max bullets | Max enemies | Best chain | Biggest CHAIN row | Ships earned (most in a run) | Revenge bullets |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Hunter, heat 0 | 40 M | 10 415 | 0 (0) | 1 654 | 58 613 | 11 | 44 | 49 | 167 | 39 000 | 1 124 (6) | 542 232 |
| Masher, heat 0 | 40 M | 7 116 | 858 (262) | 1 233 | 91 448 | 9 | 45 | 49 | 90 | 7 200 | 879 (5) | 371 869 |
| Idle, heat 0 | 9.0 M | 0 | 994 | 0 | 28 699 | 1 | 27 | 29 | 10 | 0 | 0 | 3 |
| Hunter, heat 3 (100) | 20 M | 5 133 | 0 | 815 | 30 801 | 11 | 35 | 49 | 147 | 32 000 | 559 (6) | 264 904 |
| Masher, heat 3 (100) | 20 M | 3 631 | 483 (93) | 648 | 45 837 | 10 | 42 | 42 | 86 | 7 500 | 457 (5) | 203 649 |

In every run: no boss fall on the step of a lost ship paid a chain
(the chain broke first in every such case), no shield was promised (a
drop falling or a carrier flying) when a lap's ration ran out, no FULL
was paid (the bots never held 4 ships at a mark; the unit tests and the
invariant cover it). The best score in a run was 7 462 150 in 55
minutes.

Not run, and why:

- **No browser in this session**: nothing was played in a real browser
  or on a phone, and no music was heard. Device and listening checks
  still needed: the first tap starts the `AudioContext`; stage A then
  B (lap 2) then A and B by sector; the boss's final layer coming in on
  a bar line at a third of the boss's health and in a short fuse's last
  10 s, and never dropping back; the 16-bar boss loop's seam by ear;
  the 50 ms level cross-fades; ducking under `playerhit`, `bossdown`,
  `bomb` and `elitedown`; the music against the effects on phone
  speakers (stage level 3 and boss level 2 peak at 0.343 and 0.347, just
  under `PEAK` 0.35); the sound button silencing music and effects; a
  hidden tab resuming in place; iOS interruptions; the portrait CHAIN
  strip and the shield pips at phone size; the warming sky's WINE and
  EMBER on a phone screen in daylight (contrast was checked by test and
  screenshot only); touch targets; a cold load with the console open;
  `cargo xtask build-web skyfire` (the checks build wasm32, not the
  page). The listening sheet is `plans/claude/skyfire-listening.md`.

## 3. Findings

### Fixed

#### M2 (minor, fixed): the boss bar can draw past the field

- **Steps**: `screenshots` test, `mk2-core-open` in portrait (any MK II
  shot, both layouts): the test sets `boss.hp = u32::MAX`.
- **Expected**: the health bar stays inside its silver frame and the
  field.
- **Actual**: `draw_bar` lit `cells x part / whole` cells with `part`
  over `whole`, so red cells ran past the bar and over the field's right
  frame (seen at 8x on `portrait-mk2-core-open`).
- **Reach**: only a test can set hit points over the boss's most (the
  soak checks `hp <= max_hp` every step, 136 M steps), so no player saw
  it; the screenshots that are meant to be looked at did.
- **Root cause**: no clamp in `draw_bar`, and a screenshot setup
  outside the rules.
- **Fix**: `draw_bar` lights at most its cells (`part.min(whole)`); the
  MK II screenshots keep the boss's own hit points. Only those 12
  screenshots change (PPMs compared).
- **Test**: `the_boss_bar_never_draws_past_the_field` (failed before
  the clamp, both layouts).

### Open

#### M1 (minor, confirmed, not fixed): the portrait CHAIN strip's multiplier cuts its frame

- **Steps**: portrait layout, any chain (X1 included), any screen in
  play; e.g. `portrait-shields-scarce`, `portrait-chain-x5`.
- **Expected**: the big readout inside its box, as every other HUD box.
- **Actual**: the strip is 15 px tall and the multiplier is drawn at
  scale 2 (14 px) with a black backing "over the frame's lines" (a
  comment in `draw_chain`): it erases the top white and blue lines and
  the left blue line for its width, so "X1" reads as overrunning the
  box's top-left corner. The bottom line stays, so it does not read as a
  deliberate tab. 58 to 72 frame pixels are cut at every chain length.
  In landscape a four-digit chain (unreachable in play: the best chain
  in 136 M steps was 167) touches the inner line by 2 px.
- **Confirmed, ruled out**: no overlap with the sound or pause buttons
  or any other box at X1 to X5, chains up to four digits, the gauge full,
  empty or burning, in either layout
  (`every_chain_tier_and_length_stays_inside_its_box`, passes). Five
  digits spill 14 px in landscape (unreachable).
- **Why not fixed**: the strip has no room for scale 2 and the choice
  is a look one (scale 1 in the strip, or cut the bottom line too so it
  reads as a plate, or a taller strip). For `game-designer` or the pixel
  art pass.
- **Test**: `the_chain_strips_multiplier_never_cuts_its_frame`,
  `#[ignore]` with the reason; it lists every cut (layout, links,
  pixels).

### Checked and holding (no bug)

- **Chain**: below the line the gauge drains 2 a step (soak, every
  step, by the ship's place as the step began); tiers x1 x2 x3 x5, a
  drop from x5 lands on 20; the CHAIN row equals links x 100 x the
  multiplier on every one of 26 295 boss falls at heats 0 and 3 (the
  largest 39 000: 78 links at x5); a fall on the step a ship is lost
  pays no chain when the ship went first (0 exceptions), and a ship
  coming in on the fall's step counts (a soak invariant I first wrote
  too strictly found that case: seed 36, step 16 158, 5 boss links on
  the respawn step, which is right). QUICK x3 only above the line.
- **Farming**: the probe on the final carrier (overloaded, worthless
  minions, a boss hit every 70 steps holding the gauge) adds about 24
  links a minute and broke within two minutes; at x5 that is at most
  about 12 000 points a minute, a third of a lap 1 hunter's rate. No
  loop.
- **Overflow**: chains, tally rows and scores stay far from `u32`: the
  best run scored 7.46 M in 55 minutes, about 1/575 of `u32::MAX`. The
  ship marks saturate: after 15 ships the mark is `u32::MAX` and no
  more ships come, with no panic (`ships_come_at_doubling_marks_until_the_score_tops_out`;
  the 15th mark is 2 621 360 000). The score itself still adds with
  `+=` (a debug panic, a release wrap) at 4.29 billion: hundreds of
  hours of play, so noted, not changed.
- **Laps**: `LAP_BASE` [0, 6, 9] (the existing
  `lap_bases_never_fall_from_one_lap_to_the_next` passes); revenge from
  lap 2 only, every new bullet from at least the lap's distance (64,
  68.6, 73.1, then 77.7 px) and never faster than its lap's top (2.8 to
  3.4); spite revenge on lap 1 only as a spite enemy dies; boss hit
  points on arrival match the formula with the 2 tenths cap from lap 4
  on every arrival; no hunter escape on any lap at heats 0 and 3, so the
  fuse margin holds for it; vees fit the field (`every_vee_fits_the_field`
  and the soak); at most 45 bullets on screen (under
  `BULLETS_READABLE` 48).
- **Reaction arithmetic, by play**: on laps 2 to 10 the nearest kill
  that still fires (the distance plus 0.5 px) touches a still ship in
  its 22nd step, and 0.5 px nearer fires nothing
  (`a_revenge_bullet_never_touches_a_still_ship_within_a_reaction`,
  `a_revenge_bullet_leaves_a_reaction_and_a_sidestep_before_it_touches`).
  See D1 for how thin that is.
- **Ships**: marks at 80 000, 240 000, 560 000, 1 200 000, 2 480 000
  and on, one a step, at most 4 in stock, FULL +20 000 on a full stock
  (unit tests and every soak step); the hunter earned at most 6 in a
  55-minute run (round two: 80 to 116 an hour). NEXT SHIP shows on the
  pause box and game over (looked at, both layouts).
- **Scarce shields**: supply 3, 2, then 1; never exceeded; no shield
  from nowhere; no carrier spawned with none left; no shield promised
  as a ration ran out (0 in all soaks); refits and spare parts give
  theirs (allowed and seen). Laps 1 and 2 byte-identical (120 hashed
  runs).
- **Look**: MK II parts and the open pose (existing tests and
  screenshots); the dashed QUICK line, the burning gauge, the legend's
  chain page, SHIELDS SCARCE with its pips, FULL and NEXT SHIP looked
  at in both layouts; enemy and revenge bullets read against WINE and
  EMBER (`enemy_bullets_and_pickups_stand_out_on_every_sky` and the D 10
  boss and late lap screenshots). The `full-stock` screenshot catches
  its banner 6 steps into its opening, a plate with no text yet: the
  shot's timing, not the game.
- **Music**: in 10 M session steps every cue matched the rules
  restated (`expected_cue`): stage A on lap 1, B on lap 2, A on odd and
  B on even sectors from lap 3; the boss at level 2 on rage, in the
  fuse's last 600 steps (lap 4 on) and on overload; the boss's level
  never dropped within a fight (433 000 final-layer steps of 1.58 M
  boss steps, 27 percent), nor the stage's within a sector; jingles only
  with their events, the over jingle last; `Music` played exactly what
  was cued and was muted with the sound. A boss that times out reports
  0 steps left while it climbs away, so the alarm layer holds to the
  end. Every name in `MUSIC_NAMES` exists; seams continuous; the boss
  loop is 16 bars; every level under `PEAK`.

### Design notes (numbers, for `game-designer`)

1. **D1: revenge's reaction margin is a fraction of a step.**
   `REVENGE_WARN_STEPS` (22.9) counts to the ship's centre; a bullet
   touches `SHIP_HIT + BULLET_R` (5 px) sooner, at 21.1 steps on lap 2
   and 21.4 from lap 5 in continuous time, which lands in the 22nd whole
   step: the promised 20 + 2 holds by 0.1 to 0.4 px. A pilot flying up
   into the bullet closes faster: at key speed 2.5 the contact comes in
   11 to 12 steps, at drag speed 4.0 in 9 to 10. That is the player's
   own move (the bold pilot's), but touch players fly at drag speed. If
   it plays harsh on phones: add `SHIP_HIT + BULLET_R` to
   `revenge_distance`.
2. **D2: from lap 3 the stage music is two thirds stage B.** Docks only
   come on odd sectors (3, 5 and always 7), so A plays in sector 1 and
   in 3 and 5 only when a fight is picked, while B plays in 2, 4, 6 and
   8 every lap: 34.5 percent A, 65.5 percent B over 2.46 M late-lap
   stage steps. A pilot who takes every dock hears A once a lap.
   Alternating by fight count, or by lap, would even it.
3. **D3: late laps carry up to 49 enemies at once** (round two: 32),
   with bullets still at most 45. Nothing broke, but the elite tide and
   the bigger waves stack; worth a look on a phone's frame rate.
4. **D4: chain rows stay small.** The largest CHAIN row in 26 295 falls
   was 39 000 (hunter); the masher's 7 500. The tally's chain is
   mostly the boss's own 5 links plus what survives the fight; as the
   plan measured, it is 2 percent of a score.
5. **D5: FULL is rare.** No soak run held 4 ships at a mark (ships kept
   at 3 and 6 earned at most); a player needs a flawless lap 1 to see
   it.
6. **Rechecked from round two**: D3 (a bomb's kills can save a tier)
   and D4 (the gauge drains before the shots, 74 useful steps; below
   the line about 37) stand as designed; D5 (a fast restart plays under the
   over jingle) unchanged.

## 4. Check results

Baseline on `master` 14946f8 before any change (`checks.sh`): all six
steps pass, 2 021 tests passed, 0 failed.

Full run of `.claude/skills/rustgame-checks/scripts/checks.sh` on the
final tree of `skyfire-qa3`:

```
PASS fmt
PASS clippy
PASS test
PASS docs
PASS clippy-wasm32
PASS build-wasm32
tests: 2026 passed, 0 failed
ALL CHECKS PASSED
```

Hunts (ignored tests, release, run by hand), all ok:

- `SKYFIRE_QA_SEEDS=200 SKYFIRE_QA_STEPS=200000 cargo test -p
  skyfire-core --release qa_soak_hunt -- --ignored --nocapture`: 56 s
  (the first run failed on my own too-strict tally check, seed 36, see
  above; fixed in the check, not the game).
- The same with `SKYFIRE_QA_HEAT=3 SKYFIRE_QA_SEEDS=100`: 108 s.
- The same with `SKYFIRE_QA_KEEP=0 SKYFIRE_QA_STEPS=400000`: 2 s.
- `SKYFIRE_QA_SEEDS=40 SKYFIRE_QA_STEPS=250000 cargo test -p skyfire
  --release qa_music_hunt -- --ignored --nocapture`: ok.
- `SKYFIRE_QA_SEEDS=200 cargo test -p skyfire --release
  qa_session_hunt -- --ignored`: ok.
- `the_chain_strips_multiplier_never_cuts_its_frame` with
  `--include-ignored`: fails as reported (M1).

New tests: `a_revenge_bullet_never_touches_a_still_ship_within_a_reaction`,
`a_revenge_bullet_leaves_a_reaction_and_a_sidestep_before_it_touches`,
`ships_come_at_doubling_marks_until_the_score_tops_out` (core);
`every_chain_tier_and_length_stays_inside_its_box`,
`the_boss_bar_never_draws_past_the_field`, and the ignored
`the_chain_strips_multiplier_never_cuts_its_frame` (game).
