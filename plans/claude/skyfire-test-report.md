# Skyfire test report: PR #70 systems and PR #69 page hooks

Branch `skyfire-qa`, from `master` at c2decb7. Tester: `game-tester`
(QA). Scope: the chain, quick kills, DANGER, laps, the sector tally and
boss timeout, progress, HEAT, medals and saves, the page wiring, and the
new HUD in both layouts.

## 1. Verdict

**Ship with notes.** In 89 million soak steps (lap 12 at most), 200 touch
and key sessions and the targeted tests below, nothing crashed, stalled
or broke a rule. Four bugs were found. Three are fixed (a save edited
by hand could crash a debug build, the DANGER meter could flash at the
start of a new run, the upright CHAIN strip hid a four-digit chain).
Three bugs stay open, none of them blockers: a boss that falls on the
same step a ship is lost loses its tally, split and medals; a HEAT won
during a session cannot be picked until the app restarts; the DANGER
meter moves during the jump when a route card is picked.

## 2. Coverage

What ran (fixed seeds, fixed steps, no wall clock):

| Scenario | How | Size |
|---|---|---|
| Soak with invariants every step | `tests/qa.rs::soak`: hunter, masher (random keys every step, random bombs and actives) and idle players through `Field::step`; route picks at random, pods and dock exits by errand | 200 seeds x 3 styles x up to 200 000 steps, ships topped up at 3: **88.99 M steps** in release; hunters reached **lap 12**, run sector 90, score 19 090 550, chain 1 057 |
| Committed soak | `every_step_of_a_soak_keeps_the_invariants` | 5 seeds masher and idle (6 000 steps), 2 hunters into lap 3 (80 000 steps), 1 masher 30 000 steps: 0.2 s |
| Bots and probe | `probe_metrics` (greedy, safe, random, seeds 1 to 20) | rerun, numbers below |
| Touch and key sessions | `game/tests/qa.rs::session`: the real `Game` through `handle` and `step`: taps anywhere, drags with two fingers (one let go early), BOMB, ACTIVE and PAUSE buttons, keys, focus losses, game over, restart by tap, both layouts swapped every 900 steps, a draw every 97 steps | 200 seeds x 30 000 steps in release (hunt), 3 x 4 000 committed |
| Edge cases | targeted tests in `game/tests/qa.rs` and `tests/qa.rs` | see findings |
| Screens | the existing `screenshots` test (90 screens) plus a new `qa_screenshots` (four-digit chain, lap 12 at danger 10 with the meter flashing, a lap 12 tally, the game over summary at heat 3 with a new medal, a medal banner), both layouts, looked at | 98 PNGs in the session scratchpad |
| Checks | `rustgame-checks` full script | see section 4 |

Invariants checked on every soak step: ship, shots, bullets, enemies and
boss finite; ship inside its zone; score never falls; `base <= D <= 10`;
danger fraction in 0..1; within a sector (same stage, lap and node) with
no easing the danger never falls; combat time grows by 0 or 1 a step;
chain multiplier matches its links (x2 at 8, x3 at 20, x4 at 40, never
more); gauge at most 90; the chain only shrinks by a hit, a bomb or an
empty gauge; best chain never falls; lives at most 9, bombs within the
cap, scrap at most 99; stage 1..8; lap rises only by 1 and only on
`LapStart`; run sector never falls; only legal leg changes; bounded
lists (shots, bullets, enemies, pops, drops, pods); every `StageClear`
pays its tally at the run's sector number; every `Victory` pays
`(20 000 + 5 000 x ships) x lap`; an escape leaves no tally; at most one
`DangerUp` a step and only on a new peak; no leg lasts past its limit
(waves 3 002, boss 8 000, final 40 000, salvage 3 000, route 645).

Soak totals (200 seeds each, 200 000 steps, ships topped up):

| Player | Clears | Escapes | Victories | Ships lost | Max lap | Max bullets | Max enemies | Danger rises |
|---|---|---|---|---|---|---|---|---|
| Hunter | 11 768 | 0 | 1 879 | 15 518 | 12 | 25 | 28 | 1 887 |
| Masher | 8 042 | 571 | 1 357 | 70 787 | 11 | 35 | 31 | 2 507 |
| Idle | 0 | 993 | 0 | 28 742 | 1 (final) | 29 | 29 | 1 162 |

The idle player never shoots, so every boss escapes at 3 000 steps and
it reaches the lap 1 final, which never escapes by rule; those runs stop
after 10 000 steps of that fight.

Not run, and why:

- **No browser in this session.** Nothing was played in a real browser
  or on a phone. Still needs a device: tab and app switching pausing the
  game and audio (`visibilitychange`, `blur`), no catch-up burst after a
  long hidden tab, iOS audio interruption, the FULL button on Android
  and iPad, the wake lock, `100dvh` and the safe areas, touch target
  feel, and a cold load with the console open. The page logic is
  covered only by the unit tests in `games/skyfire/src/main.rs`
  (`Page::meet`, `Page::steps_due`) and `sandbox_ui::focus`.
- `cargo xtask build-web skyfire` was not run; the `build-wasm32` step
  of the checks builds the wasm target.
- Sound was checked by events (one `DangerUp` a step and only on a new
  peak; the existing `every_sound_the_game_plays_exists_and_is_audible`),
  not by ear.

## 3. Findings

### Fixed

#### F1 (minor, fixed): a hand-edited save crashes a debug build

- **Steps**: save `skyfire.progress` as
  `runs=4294967295;wins=4294967295`, load, start a run (or win one).
- **Expected**: the count stays at its top.
- **Actual**: `attempt to add with overflow` at `game.rs` in `begin`
  (debug); a release build wraps `runs` to 0, so the first-run hints
  show again and the shop locks.
- **Root cause**: `progress.runs += 1` and `progress.wins += 1` on
  numbers read from storage. Now `saturating_add`.
- **Test**: `a_corrupt_progress_save_cannot_overflow_the_counts`; also
  `a_missing_or_garbage_save_loads_as_a_first_run` and
  `a_worse_run_never_overwrites_the_best_or_its_splits` (both passed
  before the fix).

#### F2 (minor, fixed): the DANGER meter flashes at the start of a new run

- **Steps**: let the danger rise (meter flashing for 30 steps) and lose
  the last ship within those steps; tap to fly again after 30 steps.
- **Expected**: the new run's DANGER 0 is still.
- **Actual**: it flashes white and red for the rest of the 30 steps
  (29 left in the test).
- **Root cause**: `Game::go` resets the hit-stop and the shake for a new
  run but not `danger_flash`, which only counts down in play. Now reset.
- **Test**: `a_new_run_starts_with_a_still_danger_meter`.

#### F3 (minor, fixed): a four-digit chain hides under the upright gauge

- **Steps**: portrait layout, chain of 1 000 links or more (hunters
  reached 1 057 in the soak).
- **Expected**: the links count reads in full.
- **Actual**: the gauge bar starts at a fixed x (strip + 76) and covers
  the last digit (`105` then the bar).
- **Root cause**: the count starts at strip + 56 and four digits at
  scale 1 need 24 px. The bar now starts after the count, never left of
  where it was, so chains under 1 000 draw exactly as before.
- **Test**: `a_long_chain_count_is_never_hidden_by_its_gauge`
  (9, 99, 999, 1 057, 9 999 links, gauge empty and full);
  `big_hud_values_stay_inside_their_boxes` (chain, lap 12-8, a
  nine-digit score and DANGER 10 flashing stay inside their boxes in
  both layouts).

### Open

#### O1 (major, rare): a boss that falls as a ship is lost loses its tally, split and medals

- **Steps**: seed 20, hunter soak, step 47 658; seed 27, step 54 597
  (`SKYFIRE_QA_TRACE=1 SKYFIRE_QA_SEEDS=40 SKYFIRE_QA_STEPS=200000
  cargo test -p skyfire-core --release qa_soak_hunt -- --ignored
  --nocapture`). Built by hand: a bullet on the ship and a shot two px
  under a one-hit-point boss: the ship is lost on the step's first
  substep, the boss falls on the second.
- **Expected**: SECTOR CLEAR, the tally counting up, the sector's split,
  the wreck, and the clear's medals (CLEAN SECTOR cannot apply, but FAST
  BOSS, NEST RAIDER, SECOND LAP can).
- **Actual**: `Field::step` returns one event a step and `ShipLost`
  outranks `StageClear`, so `Game::step` never sees the clear: no
  banner, no tally, no split (the next sector's start pads it), no
  wreck, and `medals::earned` (which needs `StageClear`) skips the
  clear's medals. The score and the tally's points are credited.
  The same holds for `GameOver` on the clear's step. A `Victory` cannot
  coincide (the victory leg is safe and clears the bullets).
- **Frequency**: 17 of 11 768 clears for the hunter and 9 of 8 042 for
  the masher, both dying far more than people do: about 1 in 700 to
  900 boss falls for a player who dies often.
- **Evidence**: the ignored test fails with `no tally shown`.
- **Test**: `a_boss_falling_on_the_step_a_ship_is_lost_still_shows_its_tally`
  (`#[ignore]` with the reason).
- **Fix idea** (not small): let the field report every event of a step
  (a list, or a `cleared` flag the game takes), or have `Game::step`
  detect a fresh `Field::tally`. Ranking `StageClear` above `ShipLost`
  would only move the loss of information to SHIP DOWN.

#### O2 (major): a HEAT opened during a session cannot be picked until the app restarts

- **Steps**: win the lap 1 final (banner HEAT 1 OPEN), lose the last
  ship in lap 2, tap or press right on the game over screen.
- **Expected**: a way to pick HEAT 1 for the next run (the plan's A9:
  "win a run and HEAT 1 unlocks").
- **Actual**: the HEAT chip and the left and right keys work only on the
  ready screen (`heat_offered` needs `Phase::Ready`), and a session
  never returns there: game over goes straight into a new run at the
  same heat. On the web the page must be reloaded, on the desktop the
  game quit and started again.
- **Test**: `a_heat_opened_in_a_run_can_be_picked_before_the_next`
  (`#[ignore]`, fails with "the next run is at heat 0").
- **Fix idea**: offer the chip and keys on the game over screen once
  the restart wait is over, or show the ready screen after a run that
  opened a heat. Touches the over screen's layout, so left to the
  designer.

#### O3 (minor): picking a route card moves the DANGER meter before the jump

- **Steps**: any seed; sector 6 a nest (base 6), pick a plain fight on
  the route.
- **Expected**: the meter keeps the cleared sector's level until the
  next sector starts.
- **Actual**: `Field::choose` sets `node` at once while `stage` is still
  the old one, so `base()` during the 180-step jump is the old stage
  with the new node: from a nest to a plain fight the meter drops by 1
  (6 to 5 in the test), from a plain fight to a hard one or a nest it
  rises by 1. Leftover enemies during the jump fire at that level.
  Found by the soak's "danger never falls within a sector" invariant.
- **Test**: `picking_a_route_card_does_not_move_the_danger_before_the_jump`
  (`#[ignore]`).
- **Fix idea**: keep the pick in a separate field and apply it in
  `start_stage`; `field.node` is read by drawing and medals, so it needs
  care.

### Checked and holding (no bug)

- **Chain**: gauge 90, drains only with an enemy on screen or the boss
  in (not entering), never at docks, on the route or after the final;
  tiers at 8, 20 and 40; breaks on a hit, a shield hit, a ram, a bomb or
  an empty gauge; boss hits refill (not once the final overloads);
  minions add links but never refill; boss points take the multiplier
  after its 5 links. It carries across clears, the route, docks and
  laps by design; it breaks on every lost ship, so it cannot survive a
  respawn; pause and a hidden page run no steps. No overflow: the
  longest chain in 89 M steps was 1 057.
- **Quick kills**: by `enemy.age`, which counts from the enemy's arrival
  on the field (not while pending), per enemy, so laps and promoted
  elites keep their own age; minions never quick.
- **DANGER**: always within base..10 (89 M steps); never falls within a
  sector without easing (O3 aside); one `DangerUp` a step at most and
  only past the sector's peak; the meter's flash follows the sound. A
  ship lost on the step the danger rises sounds the rise, then the ease
  shows the level below: by the rules, noted only. Dying over and over
  never takes it under the base and costs only the 59 uncounted respawn
  steps of combat time a loss (`dying_over_and_over_never_takes_the_danger_below_the_base`).
- **Laps**: lap 2 to 12 reached; each victory paid
  `(20 000 + 5 000 x ships before) x lap` (an extra ship granted by the
  victory's own points lands after it); the lap rises only on
  `LapStart`; the danger sits at 10 from lap 3 on; SECTOR `12-8` drops to
  the small font and fits; banners `LAP 12 SECTOR 8` fit.
- **Tally and timeout**: every clear paid its tally at the run's sector
  number; 571 masher and 993 idle escapes left no tally and no points;
  no boss fight past its limit; the final never escaped.
- **Saves**: missing, empty and garbage progress loads as a first run; a
  bad best or splits text reads as none; heat and pick are held to 3; a
  worse run keeps the best and its splits.
- **Page wiring**: a focus loss pauses a game in play quietly, in
  hit-stop (the freeze waits), on the route (the next press resumes, the
  one after picks) and leaves the ready, pause and game over screens
  alone (`losing_focus_in_hitstop_on_the_route_or_over_a_banner_resumes_cleanly`).
- **Restart**: the existing tests hold (31 steps and one press; a held
  fire key never restarts); 200 sessions restarted by tap every time.

### Design notes (numbers, for `game-designer`)

1. **Bottom-hugging still wins.** Probe (seeds 1 to 20): the safe bot
   reaches sector 8 (median) and wins lap 1 in 8 of 20 runs, the greedy
   bot reaches sector 4 and wins 9 of 20. Greedy scores 2.40 times as
   fast (77 936 against 32 449 a minute) but total scores are close
   (108 750 against 103 500). Bravery pays per minute, not per run.
2. **x2 is the default, not a reward.** 95 percent of the greedy bot's
   kill points are at x2 or more (target at least 50 percent); a whole
   column of darts flies into held fire, so quick kills come free.
3. **The item pools run dry in lap 2.** A hunter that takes every pod
   sees its first boss with no pods (a spread drop instead) at run
   sector 10 to 14 (30 seeds: 4 at 10, 10 at 11, 8 at 12, 3 at 13, 5 at
   14). Later laps lose the salvage choice and most dock rewards.
4. **The dilator stretches two clocks.** Enemy age and the boss clock
   both run at half rate while dilated, so the quick-kill window is 90
   steps instead of 45, and FAST BOSS and the time bonus gain up to 90
   steps a use.
5. **Minions add some links.** With the boss refilling the gauge, a
   carrier's darts add about 12 to 14 links over a 3 000-step fight
   (spawn attack half the time, two darts each 240 steps): not a farm.
6. **The game over screen names one new medal**, even when a run earned
   two or three (a long chain earns CHAIN 25 and CHAIN 60 together).
7. **An idle new pilot is gone in 14 to 22 s.** The idle player loses
   all three ships in 813 to 1 302 steps on 4 of 5 seeds: each new
   ship comes in at the start, where the idle one sat, under the same
   column.
8. **No score cap.** Scores are `u32`; the best soak run made 19 M by
   lap 12 (55 minutes with ships topped up). At that pace overflow needs
   about 180 laps (some 14 hours): not reachable, noted only.

## 4. Check results

Full run, `.claude/skills/rustgame-checks/scripts/checks.sh`, on the
final tree of `skyfire-qa` (the first two runs failed only on clippy
lints in the new tests, `collapsible_if` and `type_complexity`, fixed):

```
PASS fmt
PASS clippy
PASS test
PASS docs
PASS clippy-wasm32
PASS build-wasm32
tests: 1852 passed, 0 failed
ALL CHECKS PASSED
```

Hunts (ignored tests, release, run by hand):

- `SKYFIRE_QA_SEEDS=200 SKYFIRE_QA_STEPS=200000 cargo test -p
  skyfire-core --release qa_soak_hunt -- --ignored --nocapture`: ok,
  78 s, 88 994 295 steps.
- `SKYFIRE_QA_SEEDS=200 cargo test -p skyfire --release qa_session_hunt
  -- --ignored`: ok, 200 sessions of 30 000 steps, 15 s.
- `cargo test -p skyfire-core --release probe_metrics -- --ignored
  --nocapture`: ok; greedy sector 4, 9 of 20 wins, best chain 84, x2
  share 0.95; safe sector 8, 8 of 20 wins; random first loss 855 steps.
- The three open bugs' tests fail as described when run with
  `--include-ignored`.
