# Skyfire test report, round two: chain tiers, QUICK, gear, laps, game over, music

Branch `skyfire-qa2`, from `master` at 0c48081 (PRs #72, #73 and #74
merged). Tester: `game-tester` (QA). Scope: what round two changed (see
`skyfire-round2.md`): the chain's tier drops, QUICK above the line,
gear danger, laps 2 to 6 and on, the route (sector 2, O3), O1 and O2,
the game over screen and HUD, and the music's cue state machine and
engine.

## 1. Verdict

**Ship with notes.** In 142 million soak steps (laps up to 11, heats 0
and 3) with every invariant checked each step, 10.8 million steps of
real `Game` sessions, a music fuzz of 400 000 frames and the targeted
tests below, nothing crashed, stalled or broke a rule after four fixes.
Four bugs were found and fixed, none a blocker: a lost ship's chain came
back with links (up to x2), DANGER UP sounded on a later pickup when an
ease wore off out of combat, the `CARRIER II` and `LANCER II` names were
cut by the boss health bar, and a boss downed by a bomb left no wreck.
Round one's O1, O2 and O3 hold. No open bug. The late game remains the
main design issue: a lap 1 winner never runs out of ships (D1).

## 2. Coverage

What ran (fixed seeds, fixed steps, no wall clock):

| Scenario | How | Size |
|---|---|---|
| Core soak, every invariant every step | `tests/qa.rs::soak` (hunter, masher, idle; random route picks, pods, dock exits; ships topped up at 3), extended for round two (below) | heat 0: 200 seeds x 3 styles x 200 000 steps, **88 996 730 steps** (94 s release); heat 3 (`SKYFIRE_QA_HEAT=3`): 60 seeds, **26 698 451 steps**; with the revenge distance check: 60 seeds, about 26 M more |
| Committed soak | `every_step_of_a_soak_keeps_the_invariants` | as round one (5 seeds masher and idle, 2 hunters into lap 3, 1 masher) with the new invariants |
| Touch and key sessions | `qa_session_hunt` (round one's session through `handle` and `step`, both layouts) | 200 seeds x 30 000 steps, 15 s |
| Music sessions | new `music_session`: a hunter on keys through the real `Game`, muting, pausing, losing focus, bombing, route picks by key, game over and restart, every frame cued into a real `Music` | committed: 12 000 + 40 000 steps; hunt `qa_music_hunt`: 40 seeds x 120 000 steps (**4.8 M**), half with ships topped up (laps 4 to 6) |
| Music engine fuzz | new `the_music_never_gets_stuck_whatever_the_game_asks` in `sandbox_ui`: random `want`, `jingle`, mute, pause, duck, frames of 1/60 s and stalls of 0.5 to 4.5 s | 20 seeds x 20 000 frames |
| Fairness | `every_seed_can_be_dodged` (ignored, 20 seeds, lap 5 every twist at base 10), the committed oracles, a new plain-gun short-fuse test | all pass |
| Bots | `probe_metrics` rerun (greedy, safe, random, seeds 1 to 20, to the hour cap) | numbers in section 3 |
| Screens | `screenshots` (116 PNGs, both layouts) before and after the fixes; looked at game over (short, best, medals with the HEAT chip and NEW), chain x1 to x4, both callouts, the MK II bosses, QUICK; PPMs compared byte for byte | only the four MK II boss shots changed |
| Checks | full `rustgame-checks` | section 4 |

Invariants added to the soak (`broken` and `round_two` in
`crates/skyfire-core/src/tests/qa.rs`), on top of round one's:

- the gauge drains only in the waves once the sector met its first
  enemy and in a boss fight once the boss is down from its entry; never
  in the warning, salvage, route, jump, dock or victory: each step the
  gauge is unchanged, one less (where it drains), full (a kill), the
  drop gauge or empty;
- each drop (an empty gauge, a shield hit, a bomb) costs exactly one
  tier, counted per cause in the step (a bomb and a shield hit in one
  step may cost two); only a lost ship takes more;
- no links while the ship is out (respawning or game over);
- a QUICK pop only with the ship at or above `QUICK_LINE` and in play;
- revenge bullets: none before lap 3, never more than `REVENGE_MAX`,
  each new one from the safe distance (less one step of motion);
- a boss's hit points on arrival are exactly `boss_hp(base)` (x3/2 for
  the final) x `(10 + over) / 10` with `over` at most 5; the boss clock
  within `FUSE_FLOOR..=BOSS_TIMEOUT` and no boss past it;
- gear in 0..=2; the danger in base..=10 (round one);
- the danger never falls within a sector, now by stage and lap alone
  (the route pick waits for the jump, O3), and the sector's peak never
  falls;
- sector 2 is never a nest.

Music session checks (each step, `game/tests/qa.rs::music_session`):
the cue equals the rules restated (title on ready, silence for
`OVER_JINGLE_STEPS` then the title, the stage at `stage_level(peak,
lap)`, the boss, the title at docks, silence in the warning and the
breathers, `paused` in a pause); the stage never drops a level within a
sector's waves; each jingle only with its event (clear on a fall that is
not the final's, victory on the victory leg, best on the first pass of
the best, over on the game over and always last); `Music` plays exactly
the cued loop and level, is muted with the sound and starts the last
jingle of the frame; a boss that falls shows its tally on that step,
whatever the step reports (O1).

Music fuzz checks (each frame): at most one loop and one jingle, at most
6 players, the loop is the one wanted, gains in 0..=1 and positions
finite, a jingle that may play ends within its length, a level change
lands within a bar of play, and once nothing holds the loop (no jingle,
mute, pause or duck for 0.3 s) it is back at full.

Soak totals after the fixes (heat 0, 200 seeds each):

| Player | Clears | Escapes (lap 5+) | Victories | Ships lost | Max lap | Max bullets | Max enemies | Best chain | Gauge drops | Revenge bullets |
|---|---|---|---|---|---|---|---|---|---|---|
| Hunter | 10 411 | 7 (7) | 1 657 | 43 897 | 11 | 29 | 28 | 111 | 85 573 | 405 140 |
| Masher | 6 923 | 927 (320) | 1 220 | 83 576 | 9 | 34 | 32 | 75 | 50 539 | 241 191 |
| Idle | 0 | 994 | 0 | 28 699 | 1 | 27 | 29 | 10 | 7 | 0 |

At heat 3 (60 seeds): hunter 3 094 clears, 0 escapes, lap 11; masher
281 escapes; max bullets 30. 11 hunter and 9 masher boss falls shared a
step with a lost ship (O1's case); the game showed every one.

Not run, and why:

- **No browser in this session**, so nothing was played in a real
  browser or on a phone, and no music was heard. Device checks still
  needed: the first tap starts the `AudioContext` and the title loop;
  loops have no gap or click at the seam on Web Audio and on the desktop
  (bevy); the stage's layers cross-fade on a bar line; the game over
  jingle then the title; ducking under a bomb and a lost ship is
  audible but not pumping; the sound button silences music and effects
  together and brings them back; a hidden tab or app switch stops the
  music and it resumes in place, with no burst of jingles; iOS audio
  interruptions (a call, the silent switch); the music's volume against
  the effects on phone speakers; touch targets and the HEAT chip on the
  game over box at phone size, portrait and landscape; a cold load with
  the console open; `cargo xtask build-web skyfire` (the checks build
  wasm32, not the page).
- Music was checked as state and samples (cues, engine fuzz, render
  determinism, the over jingle's length, round two's existing seam,
  peak and voice tests), not by ear.

## 3. Findings

### Fixed

#### F1 (major, fixed): a lost ship's chain came back with links, up to x2

- **Steps**: any seed; a chain of any size; lose a ship while shots
  are in flight (or with burning enemies, missiles out, or REACTIVE
  PLATING). Seed 2 hunter soak, step 16 079: 39 links break to 0, then
  the dead ship's shots kill two darts at steps 16 080 and 16 083.
- **Expected**: "a lost ship breaks the whole chain"
  (`skyfire-round2.md` A4): the next ship starts at x1 with no links.
- **Actual**: kills by what the lost ship left behind added links and
  refilled the gauge during the 60-step respawn (75 steps of gauge
  outlast it), and plating's pulse killed after the break. Soak
  (heat 0): 10 435 of 43 897 hunter losses and about 20 000 of 83 576
  masher losses came back with links, up to 11 (hunter) and 14
  (masher), that is x2 on the new ship.
- **Root cause**: `Field::link` added links whatever the ship's state,
  and `hit_ship` broke the chain before the plating pulse.
- **Fix**: `link` adds nothing while the ship is out of play (those
  kills score at x1); on a lost ship the plating pulse goes off first
  (its kills score at the chain as it was, as a bomb's do), then the
  chain breaks. Shield hits are unchanged.
- **Tests**: `a_new_ship_never_comes_in_with_links_from_the_last`,
  `reactive_plating_on_a_lost_ship_leaves_the_chain_broken`; soak
  invariant "no links while the ship is out" (the 138 hunter returns
  with links left are kills on the arrival step, with the ship in play).

#### F2 (minor, fixed): DANGER UP sounds on a later pickup when an ease wears off out of combat

- **Steps**: seed 4, hunter soak, step 35 330: a ship lost in a boss
  fight eases the danger by 1 for 360 steps; the ease ends in the
  salvage. Built by hand: sector 2, `combat` 30 000, ease 1, salvage.
- **Expected**: the meter rises when the ease ends, and the DANGER UP
  sound and flash come with it.
- **Actual**: the meter rises silently (7 to 8 in the soak); the sound
  and flash come later on the next scrap or pod taken, which did not
  raise anything. Found by round one's invariant "a DangerUp only on a
  rise".
- **Root cause**: `ramp_danger` raised the sector's peak only in
  combat; out of combat only `collect` and `take_item` did.
- **Fix**: `ramp_danger` raises the peak every step (combat time still
  counts only in combat). The music reads the peak only in the waves,
  so its levels are unchanged.
- **Test**: `the_danger_up_sounds_when_the_ease_ends_not_on_a_later_pickup`.

#### F3 (minor, fixed): the second-form boss names are cut by the health bar

- **Steps**: lap 2, any sector with a carrier or a lancer boss, either
  layout.
- **Expected**: `CARRIER II` and `LANCER II` in full (the plan: "the
  health bar text must fit").
- **Actual**: the bar starts at field x 56, the name at x 6: `CARRIER
  II` (59 px) loses 20 px of glyphs (it reads `CARRIER I` under the
  bar's frame), `LANCER II` (53 px) its last column. Seen in the
  `boss-carrier-mk2` and `boss-lancer-mk2` screenshots.
- **Fix**: the bar starts 3 px after a longer name (`draw_bar`); names
  of 8 letters or fewer draw exactly as before (the other 112
  screenshots are byte for byte the same).
- **Test**: `a_second_form_boss_name_is_never_hidden_by_its_health_bar`
  (every kind, laps 1 and 2, both layouts).

#### F4 (minor, fixed): a boss downed by a bomb or an active leaves no wreck

- **Steps**: a boss low on hit points; press BOMB (or fire a charged
  pulse or missiles).
- **Expected**: the wreck falls where the boss was, as for a shot.
- **Actual**: no wreck; the clear, tally and medals are kept.
- **Root cause**: `Game::step` read the boss's place after firing the
  queued bomb and active, so a boss they downed was already gone.
- **Fix**: read it before.
- **Test**: `a_boss_downed_by_a_bomb_leaves_its_wreck`.

### Checked and holding (no bug)

- **Chain tiers**: drains only where it may (soak, every step); waits
  for the sector's first enemy after every clear and lap; never drains
  in the warning, salvage, route, jump, dock, victory or while the boss
  enters or escapes; x4 cascades to x1 in `75 + 45 + 45` steps and
  stops (no loop); every drop is one tier per cause. A kill on the
  gauge's last step lands after the drop (pinned by
  `a_kill_on_the_step_the_gauge_runs_out_lands_on_the_lower_tier`, see
  D4). The chain still carries across clears, the route, docks and laps
  by design.
- **QUICK**: never below the line or without a ship in 115 M soak
  steps; followers never, vee darts yes (round two's unit tests).
  Probe: greedy QUICK share 0.26, safe 0.00.
- **Gear**: gear 0 to 2, danger within base..10 every step at heats 0
  and 3; boss hit points match the formula on every arrival.
- **Laps**: hunters to lap 11 at heats 0 and 3; second forms, lap
  blocks, the tide's elites (at most 32 enemies), revenge capped at 6
  and from 64 px less a step, the fuse at 2 700 then 2 400. All 20 seeds
  of the dodge sweep (lap 5, every twist, base 10) at 0 hits and at
  most 48 bullets; the soak never saw more than 34 bullets.
- **Short fuse**: new `a_geared_plain_gun_still_downs_a_short_fuse_boss_in_time`:
  the plain gun with the most gear (no damage items; 360 hits) downs
  every kind on lap 6 at base 10 in 2 303 to 2 334 steps including the
  entry, against a 2 400-step clock (D2).
- **Route**: sector 2 never a nest in any soak step or lap; a pick no
  longer moves the danger before the jump (O3, invariant tightened).
- **O1**: 20 boss falls on the step of a lost ship in the heat 0 soak;
  every fall in the music sessions showed its tally on its step.
- **O2**: the HEAT chip and keys on the game over screen and the save
  under the field's heat hold (round two's tests); the chip sits inside
  the summary box, clear of the buttons, in both layouts (looked at).
- **Game over screen and HUD**: looked at in both layouts: the gap to
  the best, three medals and "+1 MORE MEDAL", the nearest medal with
  "YOU: 6 OF 8", the chip with NEW; X1 to X4 in tier colours, the field
  gauge, both callouts; nothing overlaps the sound or pause buttons.
- **Music**: every cue rule, level monotony, jingle placement, mute and
  pause held in 4.8 M session steps; the engine fuzz found no stuck
  loop, unlanded level or endless jingle; the songs render identically
  twice and finite (`the_music_renders_the_same_every_time_and_finite`);
  the over jingle lasts between 2 and 3 s, so the title comes back
  after it without a long gap (`the_over_jingle_fits_before_the_title_comes_back`).

### Design notes (numbers, for `game-designer`)

1. **D1: a lap 1 winner never runs out of ships.** Probe, seeds 1 to
   20: 9 greedy runs win lap 1 and all 9 are alive at lap 3; all play
   to the one-hour cap (laps 11 and 12, 11.6 M to 14.9 M points),
   earning 80 to 116 extra ships (`EXTRA_LIFE_EVERY` 80 000) while
   losing 0.51 ships a minute from lap 4 on. A growing extra-ship
   schedule (the plan's deferred item) is the lever.
2. **D2: the short fuse leaves 10 percent for a perfect pilot.** At the
   floor (2 400 steps) a d10 boss at x1.5 (360 hits) needs 2 160 steps
   of unbroken plain-gun hits after its entry; any dodging eats the 240
   to spare. In the soak the hunter's 7 escapes were all from lap 5 on
   (0 before), the masher's 320 of 927. Rare in practice (a level 0 gun
   with power 8 is unusual), but a lost ship mid-fight on lap 6 means an
   escape.
3. **D3: a bomb's kills can save a tier.** A bomb scores its kills,
   then drops one tier: at 19 links a bomb that kills one enemy goes
   20 -> 8 (x2 kept), one that kills nothing goes 19 -> 0.
4. **D4: the gauge drains before the shots.** A kill on the step the
   gauge reads 1 lands after the drop; the useful window after a kill
   is 74 steps, not 75.
5. **D5: a fast restart plays under the game over jingle.** Taps fly
   again after `RESTART_STEPS` (30 steps) while the jingle runs 2 to
   3 s; the new run's stage loop waits for it.
6. **Probe misses against round two's targets**: greedy run ends in
   sector 2: 6 of 20 (target at most 5); lap 1 wins 9 of 20 for greedy
   and for safe (target 5 to 8); greedy x2-or-more share of lap 1 kill
   points 0.58 (target 0.40 to 0.60) and safe 0.39 (target at most
   0.25).

## 4. Check results

Full run of `.claude/skills/rustgame-checks/scripts/checks.sh` on the
final tree of `skyfire-qa2` (the first run failed only on clippy's
`manual_range_contains` in the new soak check, fixed):

```
PASS fmt
PASS clippy
PASS test
PASS docs
PASS clippy-wasm32
PASS build-wasm32
tests: 1956 passed, 0 failed
ALL CHECKS PASSED
```

Hunts (ignored tests, release, run by hand):

- `SKYFIRE_QA_SEEDS=200 SKYFIRE_QA_STEPS=200000 cargo test -p
  skyfire-core --release qa_soak_hunt -- --ignored --nocapture`: ok,
  94 s, 88 996 730 steps (the first run failed on F2, the second
  measured F1).
- The same with `SKYFIRE_QA_HEAT=3 SKYFIRE_QA_SEEDS=60`: ok, 28 s.
- `SKYFIRE_QA_SEEDS=40 cargo test -p skyfire --release qa_music_hunt
  -- --ignored --nocapture`: ok, 2.8 s.
- `SKYFIRE_QA_SEEDS=200 cargo test -p skyfire --release
  qa_session_hunt -- --ignored`: ok, 14 s.
- `cargo test -p skyfire-core --release every_seed_can_be_dodged --
  --ignored`: ok, 6 s.
- `cargo test -p skyfire-core --release probe_metrics -- --ignored
  --nocapture`: ok; numbers in D1 and D6.
