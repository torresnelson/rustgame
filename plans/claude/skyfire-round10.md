# Skyfire round ten: a HOUND that pays the high pilot, an act two that opens with a step

**Status (2026-12-07):** built, parts A and D (decisions 1 A, 2 A,
3 A; section 9, "As built"). The QA pass (T), the re-critique (C) and
the human checks (section 6) are still to come. The numbers of
sections 1 to 7 come from throwaway probes on a scratch copy of the
core at master 0146716 (section 7); section 9 has the real code's.

The game-critic's round nine critique
(`reviews/skyfire-critique-round9.md`, branch
`skyfire-critique-round9`, PR #116, verdict **Recommended**) ranks four
problems. This plan takes two of them; the ui-expert plans problem 1
(the banner queue) and problem 4 (banner words under drones)
separately.

2. **The HOUND still pays the pilot who sits low.** Held all run, the
   safe bot (hugs the bottom) scores 1.23 times the FAN's median and
   kills 1.28 times as many a fight minute; the greedy bot (flies high)
   scores 0.91 times the FAN's median and 0.85 times its score a
   minute. The critic infers the cause: HOUND kills are never QUICK, so
   flying high pays the HOUND less than the other guns.
3. **The newcomer's wall moved to sector 4.** The rookie-shield
   newcomer (lapse 0.6) loses 71 % of the runs that reach sector 4
   (45 % in sector 2); its lap 1 clears are 2 of 200 (round seven 33).
   The danger meter jumps from 2 at sector 2's end to 5 at sector 3's
   start. Every practised bot loses 26 to 28 % of the runs that reach
   sector 4 there.

**Fixed by the user, not reopened:** the gun cap (`MAX_LEVEL` 1); three
families; plating from sector 3 at NORMAL (`PLATE_FROM` 3); the gear
grace of round nine (`GEAR_FREE_EARLY` 3 in lap 1 sectors 1 and 2);
the game stays clearly harder than round seven (lap 1 wins there:
greedy 77, safe 98; now 56 and 47). Round eight's decision 7 (no
newcomer aids) is respected: section 2.2 shapes the curve and adds no
aid. "HOUND kills never QUICK" (round eight) is the one earlier call
this plan offers to change, as decision 1.

**Three results to read first.**

- **The HOUND's edge has two halves, and they need two levers.** Making
  HOUND kills QUICK again pays the high pilot (greedy score 0.91 ->
  1.00 times the FAN's) but leaves the low pilot's edge alone (1.23).
  A shorter seek for darts fired from below the QUICK line (22 steps,
  132 px, instead of 25) removes the low pilot's score edge (1.23 ->
  0.92) and keeps his wins in the band; 20 steps or less takes his wins
  out of it. Together the HOUND's high-over-low gradient (greedy score
  a minute over safe) goes 1.52 -> 1.75, near the FAN's 1.92.
- **The "sector 4 wall" is the first fight of act two, wherever it
  falls.** Sector 3's route pick is a fight or a dock (route depth 1),
  so for about half the runs sector 4 is the first fight after the
  grace, the rookie shields and the plates all end. Forced through a
  dock in sector 3, the greedy bot loses 38 % at sector 4; forced to
  fight sector 3, it loses 40 % there and 12 % at sector 4. The
  critic's "26 to 28 % at sector 4" is the average of the two paths.
  The fix belongs to that first fight, not to a sector number.
- **No rule probed moves the newcomer bot much, and the reason is the
  bot.** The lapse 0.6 pilot takes 3.5 hits a minute in sector 1 at
  danger 0, and 3.3 to 4.2 in sectors 3 and 4 at danger 5 and 6: its
  hit rate barely follows the danger. In round seven it fell to 1.8
  and 1.5 in sectors 3 and 4, because its gun had grown (the user's
  gun cap takes that away). Danger trims of up to 2 levels, smaller
  budgets, longer easing after a lost ship, picking the easy route
  card, and even rookie shields through the first fight of act two (an
  aid, probed for reference) leave its sector 4 losses at 57 to 69 %
  of 200 seeds (64 % at 400 seeds today). The plan smooths the meter
  and the practised bots' step, and hands the newcomer's experience to
  a human check (section 6).

Sources for every number:

- `crates/skyfire-core/src/lib.rs`: `QUICK_AGE`, `QUICK_MUL`,
  `QUICK_LINE`, `Field::quick`, `damage_by` (the `homed` exception),
  `HOUND_SEEK_STEPS`, `Field::fire`, `steer`, `GEAR_FREE`,
  `GEAR_FREE_EARLY`, `GEAR_EARLY_UNTIL`, `GEAR_STEP`, `GEAR_MAX_BY_LAP`,
  `gear`, `danger_raw`, `difficulty`, `ramp`, `RISE_MAX`, `RISE_HALF`,
  `SURGE_MAX`, `EASE_AMOUNT`, `EASE_STEPS`, `PLATE_FROM`,
  `LAUNCH_SHIELD_UNTIL`, `start_stage`, `plan_script`.
- `crates/skyfire-core/src/route.rs`: `Route::new` (depth 1 is a fight
  and a dock, depth 2 two different fights), `DERELICT_FROM`.
- `crates/skyfire-core/src/stages.rs`: `BUDGETS`.
- `crates/skyfire-core/src/tests/bots.rs` (`errand` takes the left
  card), `tests.rs` (`probe_metrics`, `probe_careers`),
  `tests/round8.rs` (`a_hound_dart_never_makes_a_quick_kill`),
  `tests/round9.rs` (the seek tests).
- `README.md` (the HOUND and QUICK paragraphs),
  `games/skyfire/src/game.rs` (`flavour`: `HOMES ON SMALL`),
  `game/draw.rs` (the `FLY HIGH: X3` tip).
- The probes of section 7, on a scratch copy of the core at 0146716;
  round seven's columns are round nine's logs of a14050e.

## 1. Targets

Bot rows use seeds 1 to 200 at NORMAL unless a row says otherwise. The
bots are round nine's: **greedy** (lapse 0.2, hunts under the lowest
enemy, high up), **safe** (hugs the bottom centre), **aiming** (lines
up the toughest enemy), **lapsing** (greedy at lapse 0.6), **rookie 0.6
/ 0.4** (the newcomer with rookie shields, lap 1 only). A **family
band** holds one family all run against the FAN. **"Reach"** for a
sector is the runs not ended before it. "Planned" is the probe of the
recommended picks together (decisions 1 A, 2 A, 3 A; section 7,
table 1). Square brackets are 400 seeds.

| # | Problem | Measure | Round 7 | Round 9 (now) | Target | Planned |
|---|---|---|---|---|---|---|
| H1 | 2 | HOUND held, greedy median score / the FAN's | | 0.91 [0.90] | at least 0.95 | 1.05 (A alone 1.00 [0.98]) |
| H2 | 2 | HOUND held, greedy score a minute / the FAN's | | 0.85 [0.84] | at least 0.90 | 0.91 [0.90] |
| H3 | 2 | HOUND held, safe median score / the FAN's | | 1.23 [1.07] | at most 1.05 | 1.02 (A alone 0.92 [0.95]) |
| H4 | 2 | Gradient: greedy over safe score a minute, HOUND (FAN) | | 1.52 (1.92) [1.58 (1.96)] | within 0.2 of the FAN's | 1.78 (1.95) [1.79 (1.96)] |
| H5 | 2 | Family band, wins of greedy, safe, aiming (FAN = 1.00) | | HOUND 0.94, 1.18, 0.96; RAY 0.94, 1.18, 1.02 | each 0.75 to 1.25 | HOUND 0.96, 0.78, 0.94; RAY 0.95, 0.88, 0.91 |
| H6 | 2 | HOUND held, safe kills a fight minute / the FAN's | | 1.28 | report (round nine's H2 wanted 1.25) | 1.26 |
| H7 | 2 | Short-fuse boss, worst kill of any family at level 0 | | 1 896 of 2 400 | at most 1 920 | unchanged (the test flies above the line) |
| D1 | 3 | Greedy median danger, sector 2 end -> next fight's start | 2 -> 4 | 2 -> **5** | a step of at most 2, as round seven | 2 -> 4 |
| D2 | 3 | Greedy median danger, lap 1 fight sectors 3 / 4 / 5 / 6 (start-boss-end) | 4-5-5, 5-6-6, | 5-5-5, 6-6-6, 7-8-8, 8-9-9 | sector 5 on unchanged | 4-4-4, 5-6-6, 7-8-8, 8-9-9 |
| D3 | 3 | Lap 1 wins: greedy; safe; aiming | 77; 98; | 56; 47; 52 [118; 101; 111] | within 6 [12] of now (not easier) | 58; 49; 51 [117; 107; 105] |
| D4 | 3 | Greedy runs ending in sector 3 / reaching it | 19 / 135 (14 %) | 28 / 136 (21 %) | at most 17 % | 21 / 136 (15 %) |
| D5 | 3 | Runs ending in sector 4 / reaching it: greedy; safe; aiming | 30 / 116 (26 %); 23 / 184 (13 %); | 28 / 108 (26 %); 47 / 179 (26 %); 30 / 109 (28 %) | none over 30 % | 36 / 115 (31 %); 34 / 178 (19 %); 23 / 109 (21 %) |
| D6 | 3 | Rookie 0.6: ends in sector 4 / reaching it | 22 / 88 (25 %) | 56 / 79 (**71 %**) [91 / 143, 64 %] | under sector 2's 45 % | 45 / 76 (59 %) [87 / 144, 60 %]: **not met** (section 2.2) |
| D7 | 3 | Rookie 0.6 lap 1 clears; rookie 0.4 clears | 33; 76 | 2; 21 [4; 39] | report | 3; 31 [2 A alone: 5; 59] |
| D8 | 3 | Lapsing 0.6 runs ending in sector 1; CADET lapsing clears | 98; 102 | 100; 93 | unchanged | 100; 94 |

Two targets are not met by the planned rules: D5 for the greedy bot
(31 %: the eased sector 3 lets more runs reach sector 4, where the
second fight of act two is as before) and D6 (no curve lever probed
gets the newcomer bot under 57 %; section 2.2 says why).

## 2. Design, problem by problem

### 2.1 The HOUND: darts seek less from below the line, and its kills can be QUICK (problem 2, decision 1)

**Diagnosis.** Two separate edges add up to the critic's gradient:

| HOUND held, 200 seeds | Greedy median / FAN | Greedy score a minute / FAN | Safe median / FAN | Safe wins / FAN |
|---|---|---|---|---|
| Round nine (now) | 0.91 | 0.85 | 1.23 | 1.18 |
| HOUND kills QUICK as any gun's | 1.00 | 0.91 | 1.23 | 1.18 |
| Darts fired below the line seek 22 steps | 0.91 | 0.84 | 0.92 | 0.90 |
| Both (decision 1 A) | 1.00 | 0.91 | 0.92 | 0.90 |

The high pilot loses the QUICK pay (the greedy bot's QUICK share of
kills is 0.10 with the HOUND against 0.22 with the FAN). The low pilot
gains from darts that still find what comes down into his zone: at 6
px a step (`SHOT_SPEED` 8 x `HOUND_SPEED` 0.75) a 25-step seek is 150
px, so from y 290 the darts seek up to y 140, `PLAYER_TOP`, the whole
zone the enemies dive through.

**The rule (decision 1 A, recommended).**

- **A dart fired from below the QUICK line seeks 22 steps** (132 px):
  from y 290 it stops seeking at y 158, short of the zone's top; from
  the line it seeks 25 steps as now and reaches the gunships' row (y
  50). The ship's y at the moment of firing sets the dart's seek; its
  shards keep what is left, as now.
- **HOUND kills can be QUICK** under the same rule as every gun's: the
  enemy younger than `QUICK_AGE`, leading its group, the ship at or
  above the line. The round eight exception (`homed` in `damage_by`)
  goes.

For the player: the `FLY HIGH: X3` tip becomes true for all three
guns, and the HOUND rewards the same flying as the FAN and the RAY. No
banner, card or flavour text changes (`HOMES ON SMALL` stays true).
The README's sentence "A HOUND dart's kill is never QUICK: it found its
own mark" goes, and the HOUND's "for their first 150 px" becomes "for
150 px from the QUICK line, 132 from below it".

| Constant or code | Old | New | Why |
|---|---|---|---|
| `HOUND_SEEK_LOW` (new) | | 22 steps | the seek of a dart fired with the ship's centre below `QUICK_LINE`; 20 took the safe bot's wins to 0.75 of the FAN's (band edge), 18 to 0.65, 25 is today |
| `HOUND_SEEK_STEPS` | 25 | 25 | from the line, unchanged |
| `Field::fire` | `shot.seek = HOUND_SEEK_STEPS` | `HOUND_SEEK_STEPS` if `ship.y <= QUICK_LINE`, else `HOUND_SEEK_LOW` | one line |
| `damage_by` | `quick = self.quick(&enemy) && !homed` | `quick = self.quick(&enemy)` (decision 1 A); `&& (!homed \|\| shot seeking)` (decision 1 B) | the critic's problem 2 |
| `QUICK_MUL`, `QUICK_AGE`, `QUICK_LINE` | 3, 45, 200 | unchanged | |

**The kills-a-minute edge stays** (H6: 1.28 -> 1.26). Darts that pick
off the small fliers next to the ship kill more of them whatever the
seek; that is the swarm gun's job (round eight). What goes is the score
it brought the pilot who never flies up.

**Readability.** The shorter seek is invisible: round nine's spent-dart
look (a dart loses its white tip when its seek ends) was cut by the
user. A player flying low sees darts curve a little less; human check
2 asks whether anyone reads it as a bug. If so, the spent-dart look is
the fallback, for the ui-expert (section 8).

### 2.2 Act two opens with a step (problem 3, decision 2)

**Diagnosis.** Lap 1 at NORMAL is two acts since round nine: sectors 1
and 2 teach (the gear grace, rookie shields, no plates), sector 3 on
tests. The route makes act two's first fight sector 3 or sector 4:

| Greedy bot, 200 seeds | Ends in sector 3 / reach | Ends in sector 4 / reach | Wins |
|---|---|---|---|
| The bots' own picks (left card, either) | 28 / 136 (21 %) | 28 / 108 (26 %) | 56 |
| Forced to dock in sector 3 | 0 / 136 | 51 / 136 (38 %) | 56 |
| Forced to fight sector 3 | 54 / 136 (40 %) | 10 / 82 (12 %) | 58 |

At that first fight the danger climbs about 3 levels in one edge:
sector 2 ends near 1 (base) + 0.6 (rise) + 0.7 (surge) = 2.3; act two
opens at 2 (base) + 0.65 (rise) + 2.0 (gear: median power 4 is 3 past
`GEAR_FREE` 1, three quarters each, capped at `GEAR_MAX_BY_LAP` 2.0)
= 4.65, median 5. The grace's end alone is 2 of those 3 levels.

**The rule (decision 2 A, recommended).** **Act two's first fight
counts one level less danger**: in lap 1 at NORMAL, the first fight
sector at or past `PLATE_FROM` (sector 3, or sector 4 after a dock)
subtracts `ACT_TWO_EASE` 1 level from the live danger
(`danger_raw`), never below the sector's base (the `difficulty` clamp
already does that). Its script, its boss's hit points and the route
card's base are unchanged (they read `base`, not the live danger).
From the next fight sector on, nothing changes.

The meter steps 2 -> 4 at the opening of act two, as in round seven
(2 -> 4), instead of 2 -> 5. Lap 1 wins stay where they are (D3); the
eased fight costs the greedy bot fewer runs (sector 3 ends 21 % -> 15
%) and pushes them to the next fight.

| Constant or code | Old | New | Why |
|---|---|---|---|
| `ACT_TWO_EASE` (new) | | 1.0 level | the size of the step; 2 (with 1 on the second fight, decision 2 B) is the flattest meter but raises the safe bot's wins 47 -> 61 |
| `Field::act_two_fights` (new, private) | | fight sectors started in lap 1 at or past `PLATE_FROM`, counted in `start_stage` | so the ease follows the route, not a sector number |
| `Field::danger_raw` | base + ramp + gear - ease | ... - `ACT_TWO_EASE` while lap 1, `Pace::Full`, `act_two_fights == 1` | one term |
| `GEAR_FREE`, `GEAR_FREE_EARLY`, `GEAR_MAX_BY_LAP`, `PLATE_FROM`, `LAUNCH_SHIELD_UNTIL` | | unchanged | fixed by the user |

**Why the newcomer bot stays high (D6 not met).** The rookie 0.6
bot's hits a minute by sector are 3.52, 2.89, 3.33, 4.24 today (danger
0-1, 1-2, 5, 6) and 3.52, 2.89, 2.92, 3.24 with act two eased by 2
levels: the danger moves its hits by a quarter at most. With 3 ships
and no shields from act two on, it loses them at 2.3 to 3.1 a minute,
so its run ends in the first or second unshielded fight wherever the
curve stands. Round seven's newcomer met a smaller wall because its
gun had grown by sector 3 (median power 5, hits a minute 1.82 and 1.51
in sectors 3 and 4); the gun cap removed that on purpose. Even rookie
shields through the first fight of act two, an aid, leave its sector 4
losses at 64 % (section 7, table 3). So the bot cannot say whether a
person's act two feels like a wall; human check 3 does.

**Banners and sounds.** No text changes. The meter shows the eased
level; `DangerUp` still sounds at act two's opening (2 -> 4) and again
when the next fight starts a level higher.

### 2.3 The newcomer (decision 3)

Decision 3 asks whether to leave the newcomer to the human check
(recommended) or reopen round eight's decision 7. Every aid probed is
in section 7, table 3; none brings the rookie bot's clears over 6 of
200.

## 3. Work split

One build part, then docs, QA and the critic. Every cargo, xtask,
checks.sh, probe or screenshot run is wrapped in
`flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`.
Each worktree has its own `target/`. Waits are on a file or a PID,
never `pgrep -f` or `pkill -f`. Only part D edits this plan,
`plans/claude/skyfire.md` and the README.

| Part | Agent | Owns (only these files) | Items | Lines |
|---|---|---|---|---|
| A, core | `game-rust-dev` | `crates/skyfire-core/**` | `HOUND_SEEK_LOW`, `fire`'s seek by the ship's y, the QUICK rule in `damage_by` (2.1); `ACT_TWO_EASE`, `act_two_fights`, `danger_raw` (2.2); tests (section 4); in `probe_metrics` the per-sector line over sectors 1 to 8 and a line for act two's first fight (its sector, reach, ends, danger at start, boss and end) | about 40, plus about 150 of tests |
| D, docs | A's agent, after A | `README.md`, `plans/claude/skyfire.md`, this plan, `plans/claude/skyfire-round10.summary.md` | the round's rules and numbers as built; the README's HOUND and QUICK sentences (2.1) | about 40 |
| T, QA | `game-tester` | tests only, for bugs found | after D: a HOUND dart fired as the ship crosses the line (the seek is fixed at firing), shards of a low dart, a QUICK HOUND kill of a follower and a minion (never quick), act two's first fight after a dock, after a nest, in lap 2 and CADET (no ease), a lost ship in the eased fight (both eases add, the clamp holds the base), a soak | report |
| C, critic | `game-critic` | `plans/claude/reviews/` | re-critique against 0146716, same seeds, section 1's rows plus the critic's own | review |

No game crate part: no drawing, sound or text in `games/skyfire`
changes. The ui-expert's banner work (critique problems 1 and 4) is
independent; neither plan touches the other's files.

### Interfaces

A provides, for tests and the probes only:

```rust
// crates/skyfire-core/src/lib.rs
/// A HOUND dart fired with the ship's centre below `QUICK_LINE` seeks
/// this many steps (132 px), short of the ship's zone's top.
pub const HOUND_SEEK_LOW: u32 = 22;
/// Act two's first fight (lap 1, NORMAL, the first fight sector at or
/// past `PLATE_FROM`) counts this many levels less danger.
pub const ACT_TWO_EASE: f32 = 1.0;
impl Field {
    /// Whether the live danger carries `ACT_TWO_EASE` now.
    pub fn act_two_opening(&self) -> bool;
}
```

### Branch and merge

`skyfire-round10` from master (after the ui-expert's branch if it
merges first; no shared files). One PR. Merge only when the user asks
(`rustgame-ship`).

### Cut lines

None needed: the round is about 40 lines of rules. If decision 1 is
D or decision 2 is D, the other part ships alone.

## 4. Verification

1. **Checks.** `rustgame-checks` in full on the branch, quoted in the
   PR.
2. **Probes.** A re-runs section 7, table 1 at 200 and 400 seeds on the
   real code (normal, rookie 0.6 and 0.4, CADET, the family band with
   FAN, RAY and HOUND). Rows must match within 6 wins or runs at 200
   seeds; if not, A says why before D.
3. **Tests that fail today.** In the core:
   - `a_hound_dart_fired_below_the_quick_line_seeks_22_steps`;
   - `a_hound_dart_fired_at_the_line_seeks_25_steps` (the round nine
     test, with the ship placed at the line on purpose);
   - `a_hound_kill_at_the_quick_line_is_quick` (replaces round eight's
     `a_hound_dart_never_makes_a_quick_kill`; with decision 1 B, also
     `a_spent_hound_dart_kill_is_not_quick`);
   - `a_hound_kill_below_the_line_is_not_quick`;
   - `act_two_opens_a_level_low_in_sector_3`;
   - `act_two_opens_a_level_low_in_sector_4_after_a_dock`;
   - `the_second_fight_of_act_two_has_no_ease`;
   - `cadet_and_lap_2_have_no_act_two_ease`;
   - `the_eased_danger_never_drops_under_the_base`;
   - `act_two_ease_leaves_the_script_and_the_card_alone` (the plan and
     `shown_base_for` equal round nine's).

   Kept green: `every_family_downs_the_short_fuse_boss_with_a_fifth_to_spare`,
   the tunnelling sweep, the round nine seek tests (moved to the line
   where they fire low). `FULL_PACE_FIGHTS` is re-recorded in the
   commit that changes the danger, saying so.
4. **No screenshots needed**: nothing draws differently. D checks the
   README paragraph against the rules.
5. **T's QA pass** and **C's re-critique** on `skyfire-round10`.

## 5. Open decisions for the user

**Taken (2026-12-07, the user):** decision 1 A (a dart fired below the QUICK line seeks 22 steps, from the line 25; HOUND kills can be QUICK again), decision 2 A (act two's first fight in lap 1 at NORMAL counts 1 level less danger), decision 3 A (no newcomer aid; human check).

Three decisions. Everything else in section 2 is craft and follows the
plan unless the user says otherwise.

### Decision 1: the HOUND's high-over-low gradient

HOUND held all run, round nine's other rules, 200 seeds [400]. The FAN:
greedy 54, safe 51, aiming 56 wins [116, 101, 120]; greedy median
65 600, score a minute 34 757; safe median 85 650, score a minute
18 057, kills a fight minute 42.3. The gradient is greedy over safe
score a minute (FAN 1.92 [1.96]).

| Option | Rule | Wins greedy / safe / aiming (x FAN) | Greedy median; a minute (x FAN) | Safe median (x FAN) | Gradient |
|---|---|---|---|---|---|
| **A. Seek 22 below the line, QUICK again** | 2.1 | 51 / 46 / 59 (0.94 / 0.90 / 1.05) [107 / 90 / 120: 0.92 / 0.89 / 1.00] | 1.00; 0.91 [0.98; 0.90] | 0.92 [0.95] | 1.75 [1.79] |
| B. Seek 22 below the line, QUICK only while the dart seeks | closer to round eight's "it found its own mark": a QUICK HOUND kill needs a dart fired from close | 50 / 46 / 57 (0.93 / 0.90 / 1.02) [104 / 90 / 117] | 0.96; 0.88 [0.94; 0.88] | 0.92 [0.95] | 1.70 [1.73] |
| C. QUICK again, seek unchanged | the critic's inferred cause alone | 53 / 60 / 59 (0.98 / 1.18 / 1.05) | 1.00; 0.91 | 1.23 | 1.64 |
| D. Keep | | 51 / 60 / 54 (0.94 / 1.18 / 0.96) [106 / 103 / 112] | 0.91; 0.85 [0.90; 0.84] | 1.23 [1.07] | 1.52 [1.58] |

**Recommendation: A.** It is the only option that both pays the high
pilot like the other guns and takes away the low pilot's score edge,
and it removes a rule (the HOUND's QUICK exception) instead of adding
one. B keeps a trace of round eight's reasoning for a little less pay
(0.88 a minute) and one more condition to explain. C fixes half the
problem. If human check 1 finds the HOUND weak from the bottom, the
lever is `HOUND_SEEK_LOW` 23 or 24.

### Decision 2: the step into act two

Round nine's other rules, 200 seeds [400]. Meter is the greedy bot's
median danger at sector 2's end and at the next fight's start.

| Option | Rule | Wins greedy / safe / aiming | Meter | Greedy danger s3; s4; s5 | Rookie 0.6: s4 ends / reach; clears | Rookie 0.4 clears |
|---|---|---|---|---|---|---|
| **A. Act two opens a level low** | the first fight at or past sector 3 counts 1 level less | 58 / 51 / 50 [117 / 107 / 105] | 2 -> 4 | 4-4-4; 5-6-6; 7-8-8 | 44 / 75 (59 %); 3 [60 %; 5] | 32 [59] |
| B. Act two ramps in | its first fight 2 levels less, its second 1 less | 55 / 61 / 62 [111 / 121 / 128] | 2 -> 3 | 3-3-3; 4-5-5; 6-7-7 | 48 / 77 (62 %); 3 [59 %; 6] | 21 [41] |
| C. Sectors 3 and 4 a level low | by sector number, whatever the route | 53 / 56 / 53 [115 / 107 / 108] | 2 -> 4 | 4-4-4; 5-5-5; 7-8-8 | 43 / 75 (57 %); 3 [60 %; 4] | 29 [59] |
| D. Keep | | 56 / 47 / 52 [118 / 101 / 111] | 2 -> 5 | 5-5-5; 6-6-6; 7-8-8 | 56 / 79 (71 %); 2 [64 %; 4] | 21 [39] |
| round seven, for reference | | 77 / 98 / | 2 -> 4 | 4-5-5; 5-6-6; | 22 / 88 (25 %); 33 | 76 |

**Recommendation: A.** It puts the step where the cliff is (the first
fight after the grace, the shields and the plates, which the route
places in sector 3 or 4), it brings the meter's step back to round
seven's size, and it leaves the game exactly as hard (wins within 2,
and 1 [6] at 400 seeds). B is the flattest meter (no step over 1 level
from sector 2 to the final) but the safe bot's wins rise by 14 [20],
an easier game for the cautious pilot. C gives a ship that docked in
sector 3 only one eased fight and one that fought there two, and moves
sector 4's meter to 5-5-5 then a 2-level jump into sector 5.

### Decision 3: the newcomer bot's act two

| Option | Rule | Rookie 0.6: s4 ends / reach; clears | Practised bots |
|---|---|---|---|
| **A. Leave it to the human check** | decision 2's curve only; round eight's decision 7 stands | as decision 2 | as decision 2 |
| B. Rookie shields through act two's first fight | reopens round eight's decision 7 | 53 / 83 (64 %); 2 | unchanged (rookie only) |
| C. Rookie shields to sector 4 | as B, by sector number | 57 / 83 (69 %); 2 | unchanged |

**Recommendation: A.** No aid probed moves the bot (B and C cost a rule
and buy nothing measurable), and the bot's hit rate does not follow
the danger, so it cannot judge act two for people. Human check 3 is the
measure: if newcomers stall and quit in act two's first fight, the
next round looks at a person-shaped aid there, not at the curve.

## 6. Human checks

| Check | Bears on | If yes | If no |
|---|---|---|---|
| 1. An experienced player, one NORMAL run with the HOUND from the bottom and one from the QUICK line (the critic's check 3) | decision 1 | the line run scores more and feels right: done | the bottom run still wins: `HOUND_SEEK_LOW` 20 (wins band edge); the line run feels weak: `HOUND_SEEK_LOW` 23 or 24 |
| 2. The HOUND flown low, then high, in sectors 1 and 2: does anyone notice the darts curve less from low? Does it feel like a bug? | decision 1 | unnoticed or "they reach further up high": done | "my darts stopped homing": the spent-dart look of round nine (2.4 there), for the ui-expert |
| 3. A newcomer, two CADET laps, then three NORMAL runs (the critic's check 4). Where does each run end, and does the meter's step at act two's opening register? | decisions 2 and 3 | runs reach the second fight of act two by the third run: done | runs end in act two's first fight and the player quits: a person-shaped aid next round (decision 3) |
| 4. Phone upright, sector 2 into act two's first fight at NORMAL, holding two items: a fair step up, or a new wall? (round nine's check 5) | decision 2 | a step: done | a wall: decision 2 B |
| 5. An experienced player, act two's second fight: does the un-eased danger feel like a second cliff? | decision 2 | no: done | yes: decision 2 B |

## 7. Probe evidence

**The probe.** A scratch copy of `crates/skyfire-core` at 0146716 as a
standalone crate (`skyfire-probe10`, its own `Cargo.toml` and target
directory, nothing committed), with knobs read from the environment:
`K_HQ` (0 never QUICK, 1 as any gun, 2 while seeking), `K_HQ_MUL`,
`K_HSEEK_LOW`, `K_HSEEK`, `K_TRIM2` to `K_TRIM5` (levels off a lap 1
sector's live danger), `K_ACT2_TRIM` and `K_ACT2_TRIM2` (off act two's
first and second fights), `K_GCAP3` and `K_GCAP4` (lap 1 gear cap in
sectors 3 and 4, reference only: it touches the grace),
`K_RISE_MAX`, `K_RISE_HALF`, `K_SURGE2` to `K_SURGE4`, `K_BUD3`,
`K_BUD4`, `K_EASE_AMT`, `K_EASE_STEPS`, `K_ROOKIE_UNTIL`,
`K_ROOKIE_ACT2`, `K_D2_NORMAL` (route depth 2 always offers a patrol),
and for the bots `K_PICK` (1 the easier fight card, 2 the harder) and
`K_PICKD` (sector 3: 1 the dock, 2 the fight). `probe_metrics`' per
sector line covers sectors 1 to 8. The diff is `r10/probe-r10.patch`
in the session scratchpad
(`/tmp/claude-1001/-home-nelson-repos-personal-rustgame/21089a3d-7371-4ebb-9510-99ea3fc5668b/scratchpad/`),
every log under `r10/logs/`, the runners `r10/run.sh`, `r10/curve.sh`
and `r10/fam.sh`. With every knob at its default the copy reproduces
round nine's as-built rows (greedy 56, safe 47, aiming 52 wins; rookie
0.6 clears 2; HOUND safe median 105 150 and 54.1 kills a fight
minute).

**Table 1, the recommended picks together** (decisions 1 A, 2 A, 3 A).
200 seeds.

| Row | Round 7 | Round 9 (now) | Planned |
|---|---|---|---|
| Greedy: wins; median score | 77; 62 450 | 56; 57 800 | 58; 62 250 |
| Safe: wins; median score | 98; 176 750 | 47; 74 600 | 49; 78 250 |
| Aiming: wins | | 52 | 51 |
| Greedy run ends by lap 1 sector (1 to 8) | 9, 56, 19, 30, 0, 6, 0, 3 | 9, 55, 28, 28, 6, 15, 0, 3 | 9, 55, 21, 36, 4, 8, 0, 9 |
| Safe run ends | 0, 6, 10, 23, 17, 22, 0, 24 | 0, 5, 16, 47, 18, 37, 0, 30 | 0, 6, 16, 34, 26, 41, 0, 28 |
| Greedy median danger s2, s3, s4 (start-boss-end) | 1-2-2, 4-5-5, 5-6-6 | 1-2-2, 5-5-5, 6-6-6 | 1-2-2, 4-4-4, 5-6-6 |
| Rookie 0.6 run ends; clears | 16, 76, 20, 22, 7, 18, 0, 8; 33 | 16, 82, 23, 56, 9, 10, 0, 2; 2 | 16, 82, 26, 45, 11, 12, 0, 5; 3 |
| Rookie 0.4 clears | 76 | 21 | 31 |
| Lapsing 0.6: sector 1 ends; clears | 98; 10 | 100; 0 | 100; 1 |
| CADET lapsing; greedy clears | 102; 175 | 93; 175 | 94; 175 |

Family band under the planned rules (each family held all run, 200
seeds):

| Family | Greedy wins | Safe wins | Aiming wins | Greedy median; a minute | Safe median; a minute; kills a fight minute |
|---|---|---|---|---|---|
| FAN | 56 | 58 | 54 | 65 350; 35 272 | 78 400; 18 121; 41.3 |
| RAY | 53 (0.95) | 51 (0.88) | 49 (0.91) | 52 300; 33 420 | 71 750; 18 160; 39.2 |
| HOUND | 54 (0.96) | 45 (0.78) | 51 (0.94) | 68 450 (1.05); 32 083 (0.91) | 79 850 (1.02); 18 021 (0.99); 52.1 (1.26) |

**Table 2, the HOUND** (HOUND held all run, round nine's other rules;
200 seeds unless named). Wins; medians; score a minute; QUICK share of
the greedy bot's kills.

| Variant | Greedy / safe / aiming wins | Greedy median; a minute | Safe median; a minute; kills/min | Greedy QUICK share |
|---|---|---|---|---|
| FAN, reference | 54 / 51 / 56 | 65 600; 34 757 | 85 650; 18 057; 42.3 | 0.217 |
| RAY, reference | 51 / 60 / 57 | 50 750; 33 308 | 85 100; 18 652; 39.2 | 0.218 |
| HOUND now | 51 / 60 / 54 | 59 900; 29 370 | 105 150; 19 346; 54.1 | 0.100 |
| QUICK as any gun | 53 / 60 / 59 | 65 600; 31 780 | 105 150; 19 346; 54.1 | 0.219 |
| QUICK while seeking | 52 / 60 / 57 | 62 750; 30 828 | as now | 0.174 |
| QUICK at x2 | 51 / 60 / 56 | 61 300; 30 541 | as now | 0.219 |
| seek below the line 0 | 53 / 26 / 58 | 60 400; 29 519 | 59 600; 14 253; 38.7 | 0.099 |
| seek below 10 | 53 / 30 / 56 | 59 900; 29 379 | 63 450; 14 719; 44.4 | 0.100 |
| seek below 15 | 50 / 34 / | 59 900; 29 243 | 66 900; 15 190; 45.9 | 0.100 |
| seek below 18 | 50 / 33 / | 60 400; 29 394 | 69 350; 15 876; 47.4 | 0.100 |
| seek below 20 | 51 / 38 / | 60 400; 29 417 | 76 900; 17 310; 50.9 | 0.100 |
| seek below 22 | 49 / 46 / 54 | 59 900; 29 239 | 79 050; 18 108; 52.5 | 0.100 |
| **seek below 22, QUICK (1 A)** | 51 / 46 / 59 | 65 600; 31 689 | 79 050; 18 108; 52.5 | 0.220 |
| seek below 22, QUICK while seeking (1 B) | 50 / 46 / 57 | 62 750; 30 729 | 79 050; 18 108; 52.5 | 0.174 |
| seek below 20, QUICK | 53 / 38 / 58 | 65 600; 31 818 | 76 900; 17 310; 50.9 | 0.220 |
| 400 seeds: FAN | 116 / 101 / 120 | 66 650; 35 371 | 87 500; 18 020; 41.9 | 0.219 |
| 400 seeds: HOUND now | 106 / 103 / 112 | 59 800; 29 692 | 93 400; 18 747; 53.2 | 0.098 |
| 400 seeds: 1 A | 107 / 90 / 120 | 65 600; 31 996 | 82 900; 17 914; 52.1 | 0.217 |
| 400 seeds: 1 B | 104 / 90 / 117 | 62 750; 30 969 | 82 900; 17 914; 52.1 | 0.172 |

Between 22 and 20 steps the seek from the floor stops reaching the
band under `PLAYER_TOP` where the divers come in, and the safe bot's
wins fall off (46 -> 38). The safe median is bimodal (a lap 1 win
scores about 200 000), so the 400-seed rows are the steadier read.

**Table 3, act two and the newcomer** (round nine's other rules; 200
seeds). Greedy, safe, aiming wins; greedy danger in sectors 3 and 4;
rookie 0.6 sector 4 ends over reach and clears; rookie 0.4 clears.

| Lever | G / S / A wins | Greedy danger s3; s4 | Rookie 0.6 s4; clears | Rookie 0.4 clears |
|---|---|---|---|---|
| none (round nine) | 56 / 47 / 52 | 5-5-5; 6-6-6 | 56 / 79 (71 %); 2 | 21 |
| **act two's first fight -1 (2 A)** | 58 / 51 / 50 | 4-4-4; 5-6-6 | 44 / 75 (59 %); 3 | 32 |
| act two -2 then -1 (2 B) | 55 / 61 / 62 | 3-3-3; 4-5-5 | 48 / 77 (62 %); 3 | 21 |
| act two -1.5 then -0.5 | 56 / 53 / 58 | 3-4-4; 5-6-6 | 48 / 76 (63 %); 3 | 26 |
| sectors 3 and 4 -1 (2 C) | 53 / 56 / 53 | 4-4-4; 5-5-5 | 43 / 75 (57 %); 3 | 29 |
| sector 3 -1, sector 4 -0.5 | 51 / 60 / 51 | 4-4-4; 5-6-6 | 47 / 75 (63 %); 5 | 21 |
| sectors 3 and 4 -2 | 55 / 53 / 58 | 3-3-3; 4-4-4 | 49 / 77 (64 %); 5 | 25 |
| sectors 3 and 4 -1, budgets 21 and 24 | 58 / 57 / 53 | 4-4-4; 5-5-5 | 43 / 75 (57 %); 3 | 23 |
| budgets 21 and 24 alone | 57 / 49 / 61 | 5-5-5; 6-6-6 | 48 / 79 (61 %); 3 | 28 |
| no surge in sectors 3 and 4 | 57 / 55 / 49 | 5-5-5; 6-6-6 | 47 / 78 (60 %); 3 | 30 |
| run's rise `RISE_MAX` 1.0 | 52 / 53 / 55 | 4-5-5; 5-6-6 | 55 / 81 (68 %); 3 | 27 |
| ease after a lost ship 2 levels | 52 / 55 / 58 | 5-5-5; 6-6-6 | 53 / 76 (70 %); 1 | 24 |
| ease after a lost ship 12 s | 51 / 46 / 50 | 5-5-5; 6-6-6 | 53 / 77 (69 %); 1 | 15 |
| gear cap 0.75 / 1.5 in s3 / s4 (touches the grace) | 50 / 52 / 51 | 4-4-4; 6-6-6 | 48 / 73 (66 %); 2 | 26 |
| no gear in s3 and s4 (touches the grace) | 54 / 61 / 58 | 3-3-3; 4-4-4 | 52 / 78 (67 %); 5 | 26 |
| bots pick the easier fight card | 49 / 43 / 51 | 5-5-5; 5-6-6 | 59 / 85 (69 %); 2 | 24 |
| bots pick the harder fight card | 49 / 52 / 45 | 5-5-5; 6-7-7 | 39 / 54 (72 %); 3 | 22 |
| route depth 2 always offers a patrol | 54 / 49 / 49 | 5-5-5; 5-6-6 | 54 / 79 (68 %); 2 | 20 |
| rookie shields to sector 4 (3 C) | as now | as now | 57 / 83 (69 %); 2 | 22 |
| rookie shields through act two's first fight (3 B) | as now | as now | 53 / 83 (64 %); 2 | 22 |

At 400 seeds: round nine 118 / 101 / 111 wins, rookie 0.6 91 / 143
(64 %) and 4 clears, rookie 0.4 39 clears; 2 A 117 / 107 / 105, 87 /
144 (60 %), 5, 59; 2 B 111 / 121 / 128, 85 / 145 (59 %), 6, 41; 2 C
115 / 107 / 108, 87 / 144 (60 %), 4, 59.

**Table 4, sector 3's route pick** (greedy bot; round nine's rules).

| Sector 3 | Greedy s3 ends / reach | s4 ends / reach | Rookie 0.6 s3; s4 | Wins G / S / A |
|---|---|---|---|---|
| the bots' own pick | 28 / 136 | 28 / 108 | 23 / 102; 56 / 79 | 56 / 47 / 52 |
| always the dock | 0 / 136 | 51 / 136 (38 %) | 0 / 102; 69 / 102 (68 %) | 56 / 51 / 52 |
| always the fight | 54 / 136 (40 %) | 10 / 82 (12 %) | 58 / 102 (57 %); 31 / 44 (70 %) | 58 / 62 / 49 |

**The newcomer's hits a minute** (rookie 0.6, by lap 1 sector 1 to 6):
round seven 3.48, 2.77, 1.82, 1.51, 1.66, 2.16 (median power at
sector 3's start 5); round nine 3.52, 2.89, 3.33, 4.24, 3.55, 3.89
(power 4, the gun at most level 1); act two eased 2 levels 3.52, 2.89,
2.92, 3.24, 3.18, 2.73.

## 8. Not now

- **The spent-dart look** (round nine's 2.4, cut by the user): the
  fallback if human check 2 finds the low seek reads as a bug; the
  ui-expert's call.
- **A lower gear cap through act two's opening** (`GEAR_MAX_BY_LAP`
  ramped in sectors 3 and 4): probed (table 3), it works on the meter
  like the act two ease, but it reopens the gear grace the user fixed.
- **Smaller budgets or a shorter surge in act two's first fight**:
  probed; each moves the curve less than the ease and adds a rule.
- **A route that always offers a patrol at depth 2**: probed; the bots
  barely change, and the hard fight's choice is the route's point.
- **Newcomer aids**: decision 3; round eight's decision 7 stands unless
  the user picks B or C.
- **A cause breakdown of the newcomer's hits** (bullets against rams):
  the probe does not record it; QA could add it if human check 3 shows
  newcomers dying to collisions they never saw.

## 9. As built

Branch `worktree-agent-a36842d7129e85917` (to become
`skyfire-round10`), four core commits and one docs commit on the
plan's merge.

- `HOUND_SEEK_LOW` 22: `Field::hound_seek` gives a dart fired with the
  ship's centre below `QUICK_LINE` 22 steps of seek, from the line or
  above `HOUND_SEEK_STEPS` 25; shards keep what is left.
- `damage_by` drops the `homed` exception: HOUND kills are QUICK under
  every gun's rule. Round eight's `a_hound_dart_never_makes_a_quick_kill`
  is replaced by round ten's two QUICK tests.
- `ACT_TWO_EASE` 1.0, `Field::act_two_fights` (private, counted in
  `start_stage` for lap 1 fight sectors at or past `PLATE_FROM`) and
  `Field::act_two_opening` (lap 1, `Pace::Full`, the first of those,
  a fight node); `danger_raw` subtracts the ease while it holds. The
  `difficulty` clamp keeps the base; script, boss and cards read the
  base.
- `probe_metrics`: the per-sector line covers lap 1 sectors 1 to 8,
  and a new line reports act two's first fight (reach in sector 3 and
  later, ends there, danger start/boss/end).
- Tests: `crates/skyfire-core/src/tests/round10.rs` holds the ten
  tests of section 4.3. Round nine's `volley` helper fires from the
  line (its seek tests expect 25). `gear_raises_the_live_danger_not_the_base`
  and `every_lap_one_sector_with_spite_can_be_dodged` jumped from
  sector 1 straight to a later fight, which is now act two's opening;
  they start sector 3 first, as a run would. `FULL_PACE_FIGHTS` did not
  change (its fights never reach act two), so it is not re-recorded.
- Fixed when merged with the banner work: five music tests in `games/skyfire/src/game/tests.rs`
  (`a_rise_is_in_the_cue_at_once`,
  `a_lost_ship_drops_the_tempo_only_after_the_hold`,
  `a_new_loop_starts_on_its_own_step`, `a_pause_holds_a_pending_fall`,
  `a_dip_shorter_than_the_hold_changes_nothing`) fail: their helper
  `in_waves` (under `surged`) starts sector 3 straight from sector 1,
  which is now act two's opening, a level lower. The game crate was out
  of this part's scope (the ui-expert works there); the fix is in that
  helper (start `PLATE_FROM` once before the sector, as the two core
  tests above do), not in the rule; `in_waves` now does so.
- Docs: README (the HOUND's seek, QUICK for every gun, the act two
  ease), `plans/claude/skyfire.md` (round ten section), the core module
  doc and `games/skyfire/src/main.rs`'s module doc. No game-crate code
  changed.

**Measured on the real code** (`probe_metrics`, NORMAL unless named),
against section 1's planned column:

| # | Measure | Planned | Built, 200 seeds | Built, 400 seeds |
|---|---|---|---|---|
| H1 | HOUND held, greedy median / FAN's | 1.05 | 1.05 (68 450 / 65 350) | 1.02 (69 050 / 67 750) |
| H2 | HOUND held, greedy score a minute / FAN's | 0.91 | 0.91 (32 083 / 35 272) | 0.90 |
| H3 | HOUND held, safe median / FAN's | 1.02 | 1.02 (79 850 / 78 400) | 1.00 |
| H4 | Gradient HOUND (FAN) | 1.78 (1.95) | 1.78 (1.95) | 1.82 (1.98) |
| H5 | Family wins / FAN's, greedy, safe, aiming | HOUND 0.96, 0.78, 0.94; RAY 0.95, 0.88, 0.91 | the same (HOUND 54 / 45 / 51, RAY 53 / 51 / 49, FAN 56 / 58 / 54) | HOUND 0.90, 0.83, 1.00 |
| H6 | HOUND held, safe kills a fight minute / FAN's | 1.26 | 1.26 (52.1 / 41.3) | 1.23 |
| D1 | Greedy danger, sector 2 end -> act two's first fight start | 2 -> 4 | 2 -> 4 | 2 -> 4 |
| D2 | Greedy danger s3; s4; s5; s6 | 4-4-4; 5-6-6; 7-8-8; 8-9-9 | the same | |
| D3 | Lap 1 wins greedy; safe; aiming | 58; 49; 51 [117; 107; 105] | 58; 49; 51 | 118; 105; 108 |
| D4 | Greedy sector 3 ends / reach | 21 / 136 (15 %) | 21 / 136 (15 %) | 42 / 270 (16 %) |
| D5 | Sector 4 ends / reach, greedy; safe; aiming | 31 %; 19 %; 21 % | 36 / 115 (31 %); 34 / 178 (19 %); 23 / 109 (21 %) | |
| D6 | Rookie 0.6 sector 4 ends / reach | 45 / 76 (59 %) [87 / 144] | 45 / 76 (59 %) | 88 / 145 (61 %) |
| D7 | Rookie 0.6 clears; rookie 0.4 clears | 3; 31 | 3; 31 | 5 (0.6) |
| D8 | Lapsing 0.6 sector 1 ends; CADET lapsing clears; CADET greedy | 100; 94; 175 | 100; 94; 175 | |

Act two's first fight (new probe line, 200 seeds): greedy reaches it
136 times (68 in sector 3, 68 later) and 49 runs end there (36 %);
safe 194 (95, 99), 34 end (18 %); aiming 128, 38 end (30 %); rookie
0.6 102, 63 end (62 %). Its median danger is 4/5/5 (start/boss/end)
for the practised bots.

As planned, D5 (greedy 31 %) and D6 (rookie 59 %) stay unmet; section
2.2 says why. H7 is unchanged: `every_family_downs_the_short_fuse_boss_with_a_fifth_to_spare`
passes.

