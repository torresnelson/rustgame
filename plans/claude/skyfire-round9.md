# Skyfire round nine: a curve through sector 2, a HOUND that asks you to close in

**Status (2026-12-06):** built (parts A, B and D, on one branch) with
the user's picks of section 5: decisions 1 A, 2 A and 3 D, section 2.4
cut. Section 9 has the measured numbers. Sections 1 to 8 are the plan
as written; their numbers come from throwaway probes on a scratch copy
of the core at 5c8e208 (section 7).

The game-critic's round eight critique
(`reviews/skyfire-critique-round8.md`, branch `skyfire-critique-round8`,
PR #112, verdict **Recommended**) finds the three guns distinct and none
dominant, and names these problems, ranked:

1. **Sector 2 is a wall inside the rookie-shield window.** From round
   seven to eight, on the same 200 seeds: the greedy bot's hits a minute
   in sector 2 rose 1.36 -> 1.88; greedy runs ending in sector 2 rose
   56 -> 82; rookie 0.6 lap 1 clears fell 33 -> 2; CADET lapsing clears
   fell 102 -> 63; the careers' CADET gate median rose 3 -> 6 runs. The
   critic inferred the cause is the gun cap.
2. **The HOUND pays the pilot who sits low.** Holding it, the safe bot
   scores 1.51 times the FAN's median and kills 58.4 a fight minute
   against 42.7. HOUND kills are already never QUICK; the edge stays.
3. **"HOMES ON SMALL" is false.** `steer` turns a dart to the nearest
   target, plated heavies and the boss included; a dart clinks on a
   plated gunship for 4.7 s.
4. **Readability.** Pod letters are about 7.6 CSS px tall at 1x upright;
   the R pod wears the S pod's exact colours and the F pod the B pod's
   gold. HOUND darts nearly vanish over station decks (stem 1.26:1,
   body 2.8:1). The empty level pip is near-black on black.

**Fixed by the user, not reopened:** the gun stays capped at level 1
(`MAX_LEVEL` 1, at most three shots, `SPREAD_DX` 0.6); the game stays
harder than round seven, so the sector 2 fix must not undo round eight
beyond sector 2's spike (a curve, not a revert); three families; plating
from sector 3, NORMAL only; HOUND kills never QUICK.

**Two results to read first.**

- **The sector 2 wall is the gear, not the gun.** The bots fly most of
  sectors 1 and 2 with a single shot in both rounds: the greedy bot is
  at gun level 0 for 87 % of sector 1 and 62 % of sector 2 today, and
  its mean level in sector 2 was 0.57 of 3 in round seven (the bots do
  not chase pods). What changed in sector 2 is its danger: median 1, 2,
  2 at its start, boss and end in round seven, 2, 3, 3 today. The first
  boss's item now costs `GEAR_STEP` 0.75 danger (`GEAR_FREE` 3 -> 1),
  where in round seven a ship with a low gun and one or two items paid
  nothing. Giving lap 1 sectors 1 and 2 round seven's free power (3)
  puts sector 2 back on round seven's numbers exactly (danger 1, 2, 2;
  hits 1.38 a minute; 56 greedy runs end there) and leaves sector 3 on
  as round eight made it. Thinning sector 2's waves, removing its elites,
  slowing its surge or the run's rise, moving its gun pod first, keeping
  the gun on a lost ship, or a recovery pod each moved it by little or
  nothing (section 7, table 2).
- **A seek that runs out fixes the HOUND's low-pilot edge; weaker homing
  does not.** Darts that seek for 25 steps (150 px) and then fly
  straight, small fliers first, bring the safe bot's HOUND score from
  1.51 to 0.98 times the FAN's (1.41 to 1.15 at 400 seeds) and keep every
  family's wins in the band. `HOUND_HOMING` 0.05, round eight's leftover
  lever, makes it worse (1.58): turning slower does not stop darts
  fired from the bottom finding their mark.

Sources for every number:

- `crates/skyfire-core/src/lib.rs`: `GEAR_FREE`, `CADET_GEAR_FREE`,
  `GEAR_STEP`, `GEAR_MAX_BY_LAP`, `gear_free`, `gear`, `danger_raw`,
  `ramp`, `RISE_MAX`, `RISE_HALF`, `SURGE_MAX`, `LAUNCH_SHIELD_UNTIL`,
  `PLATE_FROM`, `HOUND_HOMING`, `HOUND_LONE_HOMING`, `HOUND_SPEED`,
  `HOMING_RANGE`, `QUICK_LINE`, `PLAYER_TOP`, `GUNSHIP_STOP`, `BOSS_Y`,
  `Family::gun`, `steer`, `hit_ship`, `collect`, `plan_script`,
  `gun_pods`.
- `crates/skyfire-core/src/stages.rs`: `BUDGETS`, `DROPS`,
  `ELITE_CHANCES`, `generate_budget`.
- `crates/skyfire-core/src/tests/bots.rs`, `tests.rs` (`probe_metrics`,
  `probe_careers`), `tests/qa.rs` (`short_fuse_kill`).
- `games/skyfire/src/palette.rs` (`GUN_RAY`, `ITEM_SHIELD`,
  `ITEM_SPREAD`, `ITEM_BOMB`, `BOMB_ICON`, `HOUND`), `sprites.rs`
  (`GUN_POD`, `GUN_LETTERS`, `GUN_LETTER_AT`), `game/draw.rs`
  (`draw_gun_pod`, the level pips), `game.rs` (`flavour`,
  `CADET_GRADUATE_LOSSES`, `CADET_NEXT_TIP`).
- `crates/sandbox-ui/src/pixel/palette.rs` for every colour value; the
  colour-blind distances use the round eight critic's method (`cvd.py`
  in the session scratchpad: Lab distance after the deuteranopia and
  protanopia matrices).
- The probes of section 7, on scratch copies of the core at 5c8e208
  (round eight) and a14050e (round seven).

## 1. Targets

Bot rows use seeds 1 to 200 at NORMAL unless a row says otherwise. The
bots are round eight's: **greedy** (lapse 0.2, hunts under the lowest
enemy), **safe** (hugs the bottom centre), **lapsing** (greedy at lapse
0.6, the newcomer), **rookie 0.6 / 0.4** (the newcomer with rookie
shields, lap 1 only), **aiming** (lines up the toughest enemy). A
**family band** holds one family all run against the FAN. "Planned" is
the probe of the recommended picks together (decisions 1 A, 2 A, 3 D;
section 7, table 1).

| # | Problem | Measure | Round 7 | Today (round 8) | Target | Planned |
|---|---|---|---|---|---|---|
| S1 | 1 | Greedy hits a minute, lap 1 sectors 1 / 2 / 3 | 1.23 / 1.36 / 1.03 | 1.24 / **1.88** / 1.35 | sector 2 at most 1.15 x sector 1, and no sector over 1.15 x the one before | 1.25 / 1.37 / 1.46 (1.10 x, 1.07 x) |
| S2 | 1 | Greedy median danger at sector 2's start / boss / end | 1 / 2 / 2 | 2 / 3 / 3 | round seven's | 1 / 2 / 2 |
| S3 | 1 | Greedy runs ending in sector 2 | 56 | 82 | at most round seven's 56 | 55 |
| S4 | 1 | Greedy and safe lap 1 wins | 77; 98 | 47; 52 | under round seven's (the user's "harder") | 54; 47 |
| S5 | 1 | Danger from sector 3 on (greedy medians, sectors 3 and 4) | 4-5-5; 5-6-6 | 5-5-5; 6-6-6 | unchanged from round 8 | 5-5-5; 6-6-6 |
| S6 | 1 | Lapsing runs ending in sector 1 | 98 | 100 | unchanged (sector 1 is not touched) | 100 |
| S7 | 1 | Rookie 0.6: runs ending in sector 2; reaching sector 3; median run; clears | 76; 108; 127 s; 33 | 98; 86; 103 s; 2 | sector 2 ends and reach near round seven's | 82; 102; 120 s; 2 |
| S8 | 1 | Rookie 0.4: runs ending in sector 2; reaching sector 3; clears | | 55; 143; 24 | | 41; 157; 22 |
| C1 | 1 | CADET lapsing and greedy clears | 102; 175 | 63; 172 | near round seven's | 93; 175 |
| C2 | 1 | Careers 0.6: CADET gate passed within 8 runs (median runs) | 27 of 30 (3) | 21 of 30 (6) at 1 loss | median at most 3 (round seven's own target R3) | 30 of 30 (2), gate at 2 losses |
| C3 | 1 | Careers 0.6: NORMAL runs as a new pilot (median); reach sector 3 within 8 | 2; 29 of 30 | 3; 29 of 30 | at most 2 | 2; 28 of 30 |
| H1 | 2 | HOUND held, safe median score / the FAN's | | **1.51** (1.41 at 400 seeds) | at most 1.25 | 0.98 (1.15 at 400) under round 8's other rules; 1.08 with everything planned |
| H2 | 2 | HOUND held, safe kills a fight minute / the FAN's | | 58.4 / 42.7 = 1.37 | at most 1.25 | 51.8 / 42.7 = 1.21; 53.0 / 42.3 = 1.25 planned |
| H3 | 2 | Family band, wins of greedy, safe, aiming (FAN = 1.00) | | RAY 1.02, 0.87, 0.94; HOUND 0.89, 1.15, 1.04 | each 0.75 to 1.25 | RAY 0.94, 1.18, 1.02; HOUND 1.02, 1.12, 0.96 |
| H4 | 3 | What a HOUND dart seeks | the nearest target, heavies and the boss included | | small fliers first; a heavy or the boss only when no small one is in range | by rule, pinned by tests |
| H5 | 2, 3 | Short-fuse boss, every family at level 0 | | worst 1 894 of 2 400 steps (HOUND) | at most 1 920 (a fifth to spare) | 1 894 (unchanged) |
| R1 | 4 | Pod body colour distance, R against S and F against B (normal, deuteranopia, protanopia) | | 0, 0, 0 for both pairs | every pair of the five pods at least 37 in all three | R-S 75.6, 52.5, 50.8; F-B 58.1, 53.5, 56.2; least pair S-H 37.3 |
| R2 | 4 | Pod letter height | | 5 px (about 7.6 CSS px at 1x upright) | 7 px (about 10.6 CSS px) | 7 px |
| R3 | 4 | HOUND dart over a deck, best of body and keyline contrast (GUNMETAL; BRONZE) | | 2.78; 3.04 | at least 3:1 on both | 3.98; 3.63 (BLACK keyline) |
| R4 | 4 | Empty level pip against black | | 1.15:1 (DUSK) | at least 3:1 | 4.93:1 (a DIM rim) |

## 2. Design, problem by problem

### 2.1 Sector 2: the first item is free until sector 3 (problem 1, decision 1)

**Diagnosis.** The critic inferred the gun cap. The probes say the gear:

| Greedy, lap 1 | Round 7 | Round 8 |
|---|---|---|
| Gun level 0 share of sector 1 / sector 2 fight time | mean level 0.15 / 0.57 (of 3) | 0.87 / 0.62 at level 0 (of 1) |
| Median power at sector 2's start | 2 | 2 |
| Free power at full pace (`GEAR_FREE`) | 3 | 1 |
| Gear at sector 2's start, power 2 | 0 | 0.75 |
| Median danger in sector 2: start / boss / end | 1 / 2 / 2 | 2 / 3 / 3 |
| Hits a minute, sector 2 | 1.36 | 1.88 |

The bots do not chase pods, so in both rounds they fly sector 2 with a
single shot most of the time; the gun cap cannot be what moved their
sector 2. The danger did: the power a ship brings out of the first boss
(a level 0 or 1 gun and one or two items) was free in round seven and
costs 0.75 now. Sector 2's base is 1 and the run's rise adds about 0.44
by its start (`RISE_MAX` 1.5 x 3 000 / (3 000 + 7 200)), so 0.75 more
tips the start over 2 and the surge carries it to 3.

A human who takes pods holds the three-shot gun more than the bots do,
so for people the cap is a second cause; the curve below is measured on
the bots and human check 1 asks the people.

**The rule (decision 1 A, recommended).** In lap 1, sectors 1 and 2, the
free power is round seven's 3: a level 1 gun and two items cost nothing.
From sector 3 it is `GEAR_FREE` 1, as today. Sector 3 is already where
NORMAL's other teeth come in: plating (`PLATE_FROM` 3) and the end of
the rookie shields (`LAUNCH_SHIELD_UNTIL` 3). So NORMAL reads as two
acts: sectors 1 and 2 teach, sector 3 on tests.

For the player: the danger meter does not jump when the first boss's
prize is taken; it jumps at sector 3, with the plates. The meter and
the `DangerUp` sound already show that; no new words.

| Constant or code | Old | New | Why |
|---|---|---|---|
| `GEAR_FREE_EARLY` (new) | | 3 | round seven's free power, the value sector 2 was tuned for |
| `GEAR_EARLY_UNTIL` (new) | | 3: lap 1 sectors before 3 | equal to `PLATE_FROM` and `LAUNCH_SHIELD_UNTIL`; a doc comment on each says the three line up |
| `Field::gear_free` | `GEAR_FREE` at full pace | `GEAR_FREE_EARLY` at full pace in lap 1 before `GEAR_EARLY_UNTIL`, else `GEAR_FREE`; CADET's `CADET_GEAR_FREE` 3 unchanged | one function feeds the gear and the boss's gear hit points |
| `GEAR_FREE` | 1 | 1 | the user's pick, from sector 3 |

**Boss hit points.** `gear_free` also sets how much power adds boss hit
points (`GEAR_HP_DIV`), so sector 1 and 2 bosses fall a little sooner
for a geared ship. Lap 1 boss times, greedy median (slowest tenth):
7.8 s (13.6) -> 7.8 s (15.3); the slowest tenth rose because more runs
reach later bosses.

**What else was probed and why it is not offered** (section 7,
table 2): sector 2 at sector 1's budget (18), no elites in sector 2,
half the surge in sector 2, half the run's rise in sectors 1 and 2, the
sector's first drop made a gun pod, a lost ship keeping its gun level in
sectors 1 and 2, a recovery pod after a lost ship, rookie shields to
sector 4. Each left greedy sector 2 ends at 74 to 82 or the rookie rows
within noise. (One early recovery-pod variant looked strong, 82 -> 60;
it turned out to hand a level 1 gun to ships lost at level 0, so it
measured "a free pod", not recovery.)

### 2.2 CADET: the training lap keeps the gun (problem 1, decision 3)

CADET's sector 2 is not the wall: CADET lapsing runs end there 47
times in both rounds. CADET loses its clears in sectors 3 to 8, where
round seven's gun had grown (mean level 1.2 to 1.4 of 3) and today's
is one shot or three. CADET's gear is already round seven's
(`CADET_GEAR_FREE` 3).

Recommended (decision 3 D):

- **A lost CADET ship keeps its gun level** (`hit_ship`: the level
  drops only at full pace). CADET ships already come shielded; this is
  the same kind of training wheel. CADET lapsing clears 63 -> 93
  (round seven 102), greedy 172 -> 175.
- **The CADET gate passes a clear losing at most 2 ships**
  (`CADET_GRADUATE_LOSSES` 1 -> 2, game crate; `CADET_NEXT_TIP`
  `NEXT: 1 LOSS MAX` -> `NEXT: 2 LOSS MAX`). With the kept gun the
  careers' gate is 30 of 30 at a median of 2 runs, round seven's target
  (R3 there: at most 3). The gun alone gives 23 of 30 at 5.

NORMAL's rule on a lost ship is unchanged: it loses a level.

### 2.3 The HOUND: a seek that runs out, small fliers first (problems 2 and 3, decision 2)

**What the HOUND should ask of the pilot** (the critic's question): to
close in. A dart seeks for its first 25 steps and then flies straight.
At the dart's 6 px a step (`SHOT_SPEED` 8 x `HOUND_SPEED` 0.75) that is
150 px of seeking:

| Ship at | Darts seek up to | What is there |
|---|---|---|
| y 290, hugging the bottom | y 140 (`PLAYER_TOP`) | only what has come down into the ship's zone |
| y 200, the `QUICK_LINE` | y 50 | the gunships' row (`GUNSHIP_STOP` 56) and the boss (`BOSS_Y` 52) |

So the HOUND finds its mark from the QUICK line and not from the floor:
the same lesson the QUICK kill teaches the FAN and the RAY, without
making HOUND kills QUICK. **Small first**: a dart steers to the nearest
target that is neither a heavy (`Kind::plated()` kinds: gunship,
turret, layer, freighter) nor the boss; only when none is within
`HOMING_RANGE` does it take a heavy or the boss. "HOMES ON SMALL"
becomes true, and a HOUND pilot near a plated gunship keeps the darts
on the fliers.

| Constant or code | Old | New | Why |
|---|---|---|---|
| `HOUND_SEEK_STEPS` (new) | unlimited | 25 | 30 left the edge (1.39 x at 400 seeds); 20 dropped the safe bot's wins out of the band (0.53 with small first) |
| `Shot::seek` (new field) | | steps of the family's seek left: 25 on a HOUND dart, 0 on every other shot | counts down in `steer`; drawn by B (2.4) |
| `steer` for HOUND darts | nearest target | small first, then any; only while `seek > 0` | problems 2 and 3 |
| An item's homing on a HOUND dart (SEEKER CHIP) | joins the dart's for its life | joins it during the seek; after the seek the dart turns at the item's own rate alone | items still change each shot (round eight 2.5); not probed: part A probes it (section 4) |
| `HOUND_HOMING`, `HOUND_LONE_HOMING`, damage | 0.06, 0.01, x0.6 / x1.0 | unchanged | 0.05 probed: worse (1.58 x) |
| Other families' homing, wing shots, drones, shards | seek for life | unchanged | |

The level 0 lone dart seeks for 25 steps too; its homing is 0.01, so
the short-fuse boss check is unchanged (worst 1 894 of 2 400 steps,
under 1 920): the test flies at y 170 and the darts reach the boss in
about 20 steps.

**The plated gunship.** A dart that does reach one still does 1 tenth
(6 - `PLATE` 5); the 4.7 s kill stays. The HOUND is the swarm gun and
the RAY the armour gun, as round eight set them; the HOUND pilot now
keeps the swarm role instead of being dragged off it.

### 2.4 Readability (problem 4, no decision)

| Thing | Today | New | Proof |
|---|---|---|---|
| Gun pod letters | 3 x 5 (`GUN_LETTERS`) at `GUN_LETTER_AT` (5, 3) | 5 x 7, the font's upper case F, R, H, white with the black keyline, centred in rows 3 to 9 of the 12 x 12 diamond (columns 3 to 7; the diamond is 6 wide at row 9, 8 at row 3) | `gun_pod_letters_are_five_by_seven`; screenshots |
| R pod | `GUN_RAY` [NAVY, SKY, WHITE] = `ITEM_SHIELD` | [NAVY, BLUE, SKY]: the RAY bolt's blue | distance to the S pod's SKY body 75.6, 52.5, 50.8 |
| B pod and the HUD bomb icon | `ITEM_BOMB`, `BOMB_ICON` [RUST, GOLD, WHITE], the F pod's GOLD body | [UMBER, BRONZE, SAND] | to the F pod 58.1, 53.5, 56.2; BRONZE is a deck tone, so over a bronze deck the keyline carries it (3.63:1), as for every keyed pickup |
| Every pod pair | S-R and F-B identical | every pair of S, R, F, H, B at least 37 in normal, deuteranopia and protanopia (least: S-H 37.3) | `pod_bodies_stand_apart` (the five bodies distinct; the distance table is this plan's) |
| HOUND darts | [GREY, SILVER, WHITE], unkeyed: 1.26 and 2.78:1 on GUNMETAL | drawn keyed in BLACK (`draw_keyed`), as threats are over decks | `hound_darts_stand_out_on_every_hull`: 3.98 on GUNMETAL, 3.63 on BRONZE |
| A dart whose seek ran out | | loses its white tip (draws [GREY, SILVER, SILVER]) | the player sees the seek end; `a_spent_dart_loses_its_glint` |
| Empty level pip | DUSK on black, 1.15:1 | a hollow pip, DIM rim, dark inside | 4.93:1; `the_empty_level_pip_reads_on_black` |
| HOUND flavour line | `HOMES ON SMALL` | `SEEKS SMALL UP CLOSE` (20 characters), if it fits the swap banner at its scale; else `HOMES ON SMALL` stays (now true) | `text::drawable`; screenshot |

The FAN and RAY shots, the plated rim and sparks, and the three shot
palettes are unchanged. No new sound: the seek's end is quiet on
purpose (a sound ten times a second would grate).

## 3. Work split

Two build parts with disjoint files, then docs, browser and QA passes.
Every part commits one item at a time with its failing-first test first,
runs `rustgame-checks` (scoped while working, full before its PR) and
writes its figures in its PR body. Every cargo, xtask, checks.sh, probe
or screenshot run is wrapped in
`flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`.
Each worktree has its own `target/`. Waits are on a file or a PID, never
`pgrep -f` or `pkill -f`. Only part D edits this plan,
`plans/claude/skyfire.md` and the README.

| Part | Agent | Owns (only these files) | Items | Lines |
|---|---|---|---|---|
| A, core | `game-rust-dev` | `crates/skyfire-core/**` | `GEAR_FREE_EARLY`, `GEAR_EARLY_UNTIL`, `gear_free` (2.1); `HOUND_SEEK_STEPS`, `Shot::seek`, `Shot::seeking`, `steer`'s small first (2.3); with decision 3 B or D, the CADET kept gun; tests; in `probe_metrics` a line per lap 1 sector with the median danger at start, boss and end, ships lost and hits a minute and the gun level 0 share (`RunStats::sector_lvl0`); in `probe_careers` the gate at 2 losses | about 80, plus about 150 of tests |
| B, game | `game-rust-dev` with `rustgame-pixel-art` | `games/skyfire/src/game.rs`, `game/draw.rs`, `sprites.rs`, `palette.rs`, `game/tests.rs`, `game/tests/**` | 2.4 in full; with decision 3 C or D, `CADET_GRADUATE_LOSSES` and `CADET_NEXT_TIP`; screenshots | about 120 |
| D, docs | B's agent, after A and B | `README.md`, `plans/claude/skyfire.md`, this plan, `plans/claude/skyfire-round9.summary.md` | the round's rules and numbers as built | about 60 |
| F, browser | `frontend` | none (reports; `web/` only for a defect, said before editing) | headless mobile browser at 390 x 844 and 844 x 390: the pod letters' CSS height, and R against S, F against B on a busy field | report |
| T, QA | `game-tester` | tests only, for bugs found | after D: the gear at each lap 1 sector edge (2 -> 3, lap 2 sector 1), a sector 2 hard node, CADET lost ships at each level and family, HOUND darts with SEEKER CHIP, SHATTER shards from a spent dart, darts with no small target and with only the boss, the short fuse, a soak | report |

No `game-music` part: no sound changes.

### Interfaces (fixed now; any change goes through this plan)

**A provides:**

```rust
// crates/skyfire-core/src/lib.rs
/// Lap 1 sectors before `GEAR_EARLY_UNTIL` count this much power free.
pub const GEAR_FREE_EARLY: u32 = 3;
pub const GEAR_EARLY_UNTIL: u32 = 3;
/// A HOUND dart seeks for this many steps, then flies straight.
pub const HOUND_SEEK_STEPS: u32 = 25;
pub struct Shot { /* ... */ pub seek: u32 }
impl Shot {
    /// A HOUND dart still seeking (`seek > 0`); false for other shots.
    pub fn seeking(&self) -> bool;
}
```

**B uses:** `Shot::seeking` (the spent dart's look) and nothing else
new. A's first commit adds the field and the method (`seeking` returning
`self.seek > 0`, `seek` set in `fire` for HOUND shots), so B can build
on it at once.

### Branches and merge order

1. `skyfire-round9-core` (A) from master (after #112 if merged). Its
   first commit is the interface above, with no rule change.
2. `skyfire-round9-game` (B) from A's first commit.
3. A and B merge into `skyfire-round9`; D goes on top. **The round
   reaches master as one PR**: A alone would change the HOUND with its
   old flavour line, and B alone would show a spent-dart look nothing
   triggers.

Merges only when the user asks (`rustgame-ship`).

### Cut lines

If time runs short, cut in this order: the flavour line change; the
spent dart's look. Never cut the pod colours, the letters or the dart
keyline: they are problem 4.

## 4. Verification

1. **Checks.** `rustgame-checks` in full on the round's branch, quoted
   in the PR.
2. **Probes.** A re-runs section 7, table 1 at 200 seeds on the real
   code (normal, rookie 0.6 and 0.4, CADET, the family band, careers).
   Rows must match within plus or minus 6 wins or runs; if not, A says
   why before B finishes. A also probes the HOUND with SEEKER CHIP
   from the start (100 seeds, round eight table 4's method) and reports
   it against round eight's 54 / 41 and the FAN's 92 / 56.
3. **Tests that fail today.** In the core:
   - `gear_is_free_to_three_power_in_lap_1_sectors_1_and_2`;
   - `gear_bites_from_sector_3_and_in_lap_2` (and CADET's stays 3);
   - `a_hound_dart_seeks_for_25_steps_then_flies_straight`;
   - `a_hound_dart_takes_a_small_flier_over_a_nearer_gunship`;
   - `a_hound_dart_takes_a_heavy_or_the_boss_when_nothing_small_is_near`;
   - `a_seeker_chip_keeps_turning_a_spent_dart_at_its_own_rate`;
   - `other_families_seek_for_life` (FAN with SEEKER CHIP);
   - with decision 3 B or D: `a_lost_cadet_ship_keeps_its_gun`, and
     `a_lost_normal_ship_still_drops_a_level`.

   Kept green: `every_family_downs_the_short_fuse_boss_with_a_fifth_to_spare`,
   the tunnelling sweep. Any pinned full-pace hash or bot-row test that
   moves with the gear rule is updated in the same commit, saying so.

   In the game crate: `gun_pod_letters_are_five_by_seven`,
   `pod_bodies_stand_apart`, `hound_darts_stand_out_on_every_hull`,
   `a_spent_dart_loses_its_glint`, `the_empty_level_pip_reads_on_black`;
   with decision 3 C or D, the CADET clear page tests at 2 losses.
4. **Screenshots** (both layouts), looked at by B and the designer: the
   five pods side by side, on open space and on both deck tones; HOUND
   darts over a deck, seeking and spent; the HUD at gun level 0 and 1;
   the HOUND swap banner; the CADET clear page.
5. **F's browser check** and **T's QA pass** on `skyfire-round9`.
6. **game-critic re-critique** against 205d4aa, same seeds, section 7's
   rows plus the critic's own.

## 5. Open decisions for the user

Three decisions. Everything else in section 2 is craft and follows the
plan unless the user says otherwise.

**Taken (2026-12-06, the user):** decision 1 A, the gear grace (3
power free in lap 1 sectors 1 and 2); decision 2 A, a 25-step seek
with small fliers first; decision 3 D, a lost CADET ship keeps its gun
and the CADET gate allows 2 ships lost. **Section 2.4 (readability) is
cut this round by the user:** the pod letters, the R and B pod colours,
the dart keyline, the spent dart's look and the empty pip stay as they
are, and the HOUND's flavour line stays `HOMES ON SMALL` (now true).
Part B shrinks to the CADET gate (`CADET_GRADUATE_LOSSES`,
`CADET_NEXT_TIP`) and its tests; part F is dropped.

### Decision 1: sector 2's spike

200 seeds, round eight's other rules (section 7, table 2).

| Option | Rule | Greedy: sector 2 ends; wins; hits a minute s1 / s2 / s3 | Danger in sector 2 | Safe wins | Rookie 0.6: s2 ends; reach s3; clears | Rookie 0.4 clears |
|---|---|---|---|---|---|---|
| **A. Gear grace** | lap 1 sectors 1 and 2 count 3 power free (round seven's), then 1 | 56; 55; 1.25 / 1.38 / 1.42 | 1 / 2 / 2 | 56 | 81; 103; 2 | 25 |
| B. Sector 2 trim | sector 2's danger counts one level less in lap 1 (the gear stays) | 56; 52; 1.24 / 1.38 / 1.54 | 1 / 2 / 2 | 56 | 80; 104; 4 | 29 |
| C. Half grace, half trim | 2 power free in sectors 1 and 2, and sector 2 half a level less | 49; 55; 1.25 / 1.33 / 1.35 | 1 / 2 / 2 | 60 | 82; 102; 7 | 30 |
| D. Keep | | 82; 47; 1.24 / 1.88 / 1.35 | 2 / 3 / 3 | 52 | 98; 86; 2 | 24 |
| round seven, for reference | | 56; 77; 1.23 / 1.36 / 1.03 | 1 / 2 / 2 | 98 | 76; 108; 33 | 76 |

**Recommendation: A.** It undoes the cause in the two sectors it
broke and nothing else: sector 2 lands on round seven's numbers, and
sector 3 on is round eight's (danger 5-5-5, then 6-6-6). It is one
rule that lines up with the plates and the rookie shields at sector 3.
B gives the same sector 2 by a hand-made trim that hides the cause and
pushes the wall to sector 3 (1.54). C is the flattest curve and the
kindest to rookies (7 clears) but two rules for one fix.

Rookie clears stay near 2 under every option: the rookie's lap now
ends from sector 3 on, where round eight hardened it on purpose (round
eight decision 7: no newcomer aids). Rookie shields to sector 4 were
probed and change nothing (clears 2, reach sector 3 102).

### Decision 2: the HOUND's edge for a pilot who hangs back

HOUND held all run, round eight's other rules, 200 seeds (400 in
brackets). The FAN: greedy 45, safe 53, aiming 48 wins; safe median
79 400 (78 750 at 400); safe kills a fight minute 42.7.

| Option | Greedy / safe / aiming wins (x FAN) | Safe median score (x FAN) | Safe kills a minute | "HOMES ON SMALL" |
|---|---|---|---|---|
| **A. Seek 25 steps, small first** | 43 / 42 / 46 (0.96 / 0.79 / 0.96) [89 / 81 / 95: 0.85 / 0.79 / 0.84] | 77 650 (0.98) [90 650: 1.15] | 51.8 | true |
| B. Small first only | 39 / 73 / 46 (0.87 / 1.38 / 0.96) | 133 700 (1.68) | 59.0 | true |
| C. `HOUND_HOMING` 0.05 (round eight's lever) | 44 / 67 / 44 (0.98 / 1.26 / 0.92) | 125 250 (1.58) | 57.1 | false |
| D. Accept; change the words to `HOMES ON NEAREST` | 40 / 61 / 50 (0.89 / 1.15 / 1.04) | 120 200 (1.51) [110 700: 1.41] | 58.4 | made true by the words |

**Recommendation: A.** It is the only option that brings the low
pilot's score into the band, and it does it by asking the pilot to fly
up, which is what the QUICK line asks of the other two guns. B makes
the promise true but grows the edge (darts no longer waste time on a
gunship). The safe bot's wins sit at the band's low edge (0.79); if a
person finds the HOUND weak from the QUICK line (human check 2), the
lever is `HOUND_SEEK_STEPS` 27 or 28, not more homing.

### Decision 3: CADET

| Option | CADET lapsing / greedy clears | Careers 0.6: CADET gate within 8 runs (median) | Cost |
|---|---|---|---|
| A. Keep | 63 / 172 | 21 of 30 (6) | the training lap stays much harder than round seven's |
| B. A lost CADET ship keeps its gun level | 93 / 175 | 23 of 30 (5) | none at NORMAL |
| C. Gate at 2 ships lost (`NEXT: 2 LOSS MAX`) | 63 / 172 | 29 of 30 (3) | more pilots reach NORMAL having lost 2 ships in CADET |
| **D. B and C** | 93 / 175 | 30 of 30 (2) | as C |
| round seven, for reference | 102 / 175 | 27 of 30 (3) | |

**Recommendation: D.** CADET teaches the gun NORMAL flies (round
eight's C2) and now also lets a ship keep it, like the shield every
CADET ship gets. With the gun alone the gate's median stays at 5, over
round seven's own target of 3; the looser gate meets it. NORMAL's
sector 2 is gentler under decision 1, and the rookie shields still
cover it, so a graduate with 2 losses meets a fair NORMAL.

## 6. Human checks

| Check | Bears on | If yes | If no |
|---|---|---|---|
| 1. A newcomer, phone upright: two CADET laps, then three NORMAL runs. Where does each NORMAL run end; do they want another go? (the critic's check 1) | decisions 1 and 3 | runs pass sector 2 by the third: done | still stalling in sector 2: the gun is the second cause for people (they hold three shots, the bots do not); option C of decision 1 |
| 2. An experienced player, one NORMAL run with the HOUND from the bottom and one from the QUICK line | decision 2 | the QUICK line run scores more and feels right: done | weak from the QUICK line: `HOUND_SEEK_STEPS` 27 or 28 |
| 3. Phone upright, sectors 2 to 3, pods among pellets: name each pod (F, R, H, S, B) before it reaches the ship | 2.4 | all named in time: done | the letter at scale 2 over the pod, or slower gun pods |
| 4. HOUND over a station deck in sector 1 or 2: follow your darts; can you see when a dart stops seeking? | 2.4 | yes: done | a stronger spent look (GREY body) |
| 5. Sector 2 into sector 3 at NORMAL, holding two items: does sector 3 feel like a fair step up or a new wall? | decision 1 | a step: done | phase the gear in over sector 3 (2 power free there) |

## 7. Probe evidence

**The probe.** A scratch copy of `crates/skyfire-core` at 5c8e208 as a
standalone crate (`skyfire-probe9`, its own `Cargo.toml` and target
directory, nothing committed), with knobs read once from the
environment: `K_GEAR_FREE_UNTIL` and `K_GEAR_FREE_EARLY` (the gear
grace), `K_S2_EASE` (levels off sector 2's raw danger), `K_S2_BUDGET`,
`K_S2_SURGE`, `K_S2_ELITES`, `K_RISE_MUL`, `K_S2_POD_FIRST`,
`K_DEATH_KEEP_UNTIL`, `K_RESPAWN_POD_UNTIL` (with `K_POD_AT`),
`K_ROOKIE_UNTIL`, `K_HOUND_FUEL`, `K_HOUND_SMALL`, `K_HOUND_HOMING`,
`K_CADET_KEEP`. `probe_metrics` gained a line per lap 1 sector (median
danger at start, boss and end; ships lost and hits a minute; the gun
level 0 share) and `probe_careers` the gate at 2 losses. The same lines
went into a copy at a14050e (round seven) for the left-hand columns.
The diff is `r9/probe-r9.patch` in the session scratchpad
(`/tmp/claude-1001/-home-nelson-repos-personal-rustgame/21089a3d-7371-4ebb-9510-99ea3fc5668b/scratchpad/`),
every log under `r9/logs/`. With every knob at its default the copy
reproduces round eight's as-built rows (greedy 47 wins, safe 52,
lapsing sector 1 ends 100, rookie 0.6 clears 2, CADET lapsing 63; the
HOUND safe median 120 200).

**Table 1, the recommended picks together** (decisions 1 A, 2 A, 3 B
in the core; 3 C is the game's gate, read from the careers' 2-loss
row). 200 seeds.

| Row | Round 7 | Round 8 | Planned |
|---|---|---|---|
| Greedy: wins; sector 2 ends; median score | 77; 56; 62 450 | 47; 82; 44 350 | 54; 55; 57 800 |
| Greedy hits a minute s1 / s2 / s3 / s4 | 1.23 / 1.36 / 1.03 / 0.77 | 1.24 / 1.88 / 1.35 / 1.07 | 1.25 / 1.37 / 1.46 / 1.07 |
| Greedy median danger s1, s2, s3, s4 (start/boss/end) | 0-1-1, 1-2-2, 4-5-5, 5-6-6 | 0-1-1, 2-3-3, 5-5-5, 6-6-6 | 0-1-1, 1-2-2, 5-5-5, 6-6-6 |
| Safe: wins; median score | 98; 176 750 | 52; 83 400 | 47; 74 600 |
| Aiming: wins | | 48 | 54 |
| Lapsing: sector 1 ends; sector 2 ends | 98; 62 | 100; 77 | 100; 64 |
| Rookie 0.6: s2 ends; reach s3; median run; clears | 76; 108; 127 s; 33 | 98; 86; 103 s; 2 | 82; 102; 120 s; 2 |
| Rookie 0.4: s2 ends; reach s3; clears | | 55; 143; 24 | 41; 157; 22 |
| CADET: greedy; lapsing clears | 175; 102 | 172; 63 | 175; 93 |
| Careers 0.6: gate at 1 loss; at 2 losses (median runs) | 27 of 30 (3) | 21 (6); 29 (3) | 23 (5); 30 (2) |
| Careers 0.6: NORMAL runs as a new pilot; reach s3 within 8 | 2; 29 | 3; 29 | 2; 28 |
| Careers 0.4: gate at 1 loss; NORMAL new-pilot runs | 30 of 30 (2); 1 | 30 (2); 1 | 30 (2); 1 |
| Lap 1 boss time, greedy median (slowest tenth) | 5.3 s (10.0) | 7.8 s (13.6) | 7.8 s (15.3) |

Family band under the planned rules (each family held all run):

| Family | Greedy wins | Safe wins | Aiming wins | Safe median score | Safe kills a fight minute |
|---|---|---|---|---|---|
| FAN | 54 | 51 | 56 | 85 650 | 42.3 |
| RAY | 51 (0.94) | 60 (1.18) | 57 (1.02) | 85 100 (0.99) | 39.2 |
| HOUND | 55 (1.02) | 57 (1.12) | 54 (0.96) | 92 800 (1.08) | 53.0 (1.25) |

**Table 2, sector 2 levers one at a time** (200 seeds, round eight's
rules otherwise). Greedy wins and sector 2 ends; greedy sector 2 hits a
minute; rookie 0.6 sector 2 ends and clears.

| Lever | Greedy wins | Greedy s2 ends | Greedy s2 hits/min | Rookie 0.6 s2 ends | Rookie 0.6 clears |
|---|---|---|---|---|---|
| none (round 8) | 47 | 82 | 1.88 | 98 | 2 |
| sector 2 budget 21 -> 18 | 38 | 71 | | 89 | 4 |
| no elites in sector 2 | 47 | 81 | | 101 | 2 |
| sector 2 surge x0.5 | 47 | 79 | | 89 | 4 |
| run's rise x0.5 in sectors 1-2 | 46 | 74 | | 96 | 5 |
| sector 2's first two drops gun pods | 51 | 77 | | 97 | 2 |
| lost ship keeps its level, sectors 1-2 | 51 | 74 | | 82 | 4 |
| recovery pod for the lost level, at the top | 48 | 81 | | 94 | 2 |
| recovery pod over the respawn point | 48 | 82 | | 94 | 3 |
| rookie shields to sector 4 (rookies only) | | | | 98 | 1 |
| gear grace at 2 power | 51 | 59 | 1.47 | 83 | 3 |
| **gear grace at 3 power (decision 1 A)** | 55 | 56 | 1.38 | 81 | 2 |
| sector 2 trim 0.5 | 51 | 66 | | 92 | 5 |
| sector 2 trim 0.75 | 50 | 61 | 1.47 | 80 | 3 |
| sector 2 trim 1 (decision 1 B) | 52 | 56 | 1.38 | 80 | 4 |
| grace 2 and trim 0.5 (decision 1 C) | 55 | 49 | 1.33 | 82 | 7 |
| grace 2 and trim 1 | 58 | 52 | 1.25 | 72 | 4 |

**Table 3, the HOUND** (HOUND held all run, round eight's other rules;
200 seeds unless named). Greedy, safe and aiming wins; safe median
score and kills a fight minute.

| Variant | Greedy | Safe | Aiming | Safe median | Safe kills/min |
|---|---|---|---|---|---|
| FAN, reference | 45 | 53 | 48 | 79 400 | 42.7 |
| HOUND today | 40 | 61 | 50 | 120 200 | 58.4 |
| `HOUND_HOMING` 0.05 | 44 | 67 | 44 | 125 250 | 57.1 |
| small first | 39 | 73 | 46 | 133 700 | 59.0 |
| seek 30 | 40 | 52 | 47 | 95 750 | 55.7 |
| seek 25 | 43 | 39 | 51 | 73 000 | 50.9 |
| seek 20 | 38 | 42 | 50 | 80 950 | 48.2 |
| seek 30, small first | 44 | 55 | 47 | 117 250 | 55.2 |
| **seek 25, small first** | 43 | 42 | 46 | 77 650 | 51.8 |
| seek 20, small first | 41 | 28 | 50 | 73 700 | 48.9 |
| 400 seeds: FAN | 105 | 103 | 113 | 78 750 | 42.2 |
| 400 seeds: HOUND today | 88 | 112 | 102 | 110 700 | 58.4 |
| 400 seeds: seek 25, small first | 89 | 81 | 95 | 90 650 | 51.6 |
| 400 seeds: seek 30, small first | 99 | 104 | 101 | 109 500 | 55.0 |

The safe median score is bimodal (a lap 1 win scores about 200 000, a
loss under 100 000), so it jumps with a few wins; kills a minute are
the steadier measure and fall evenly with a shorter seek. Between 30
and 25 steps the seek stops reaching the gunships' row from the floor
(section 2.3's arithmetic), which is where the safe bot's edge goes.

**Table 4, CADET** (200 seeds; careers at lapse 0.6, 30 pilots).

| Variant | Greedy clears | Lapsing clears | Lapsing ends s2 | Gate at 1 loss | Gate at 2 losses |
|---|---|---|---|---|---|
| round 7 | 175 | 102 | 47 | 27 of 30 (3) | |
| round 8 | 172 | 63 | 47 | 21 of 30 (6) | 29 of 30 (3) |
| a lost ship keeps its gun | 175 | 93 | 47 | 24 of 30 (5) | 30 of 30 (3) |

## 8. Not now

- **Rookie aids past sector 2.** Rookie 0.6 clears stay at 2 of 200
  (round seven 33); the loss is in sectors 3 to 8, hardened on purpose.
  Round eight's decision 7 (no aids) stands; human check 1 reopens it
  only if newcomers quit.
- **A recovery pod for the lost level.** Probed (table 2): bots barely
  use it and the critic's wall does not move. It would be fairer for
  people; it stays an idea if human check 1 shows the gun as the cause.
- **A HOUND that never touches heavies.** Small first already keeps the
  darts on the fliers; banning heavies would leave a HOUND with nothing
  to do against a lone turret block.
- **SEEKER CHIP and WING PODS dominance**, plated bosses: as round
  eight left them.
- **Bigger pods.** The pods' 12 px matches `ITEM_SIZE`; a bigger letter
  over the pod is human check 3's fallback, not the first step.

## 9. As built

Part A re-ran the probes on the real code (`probe_metrics` and
`probe_careers` with the lines of section 3; 200 seeds, NORMAL unless
named). With the rules of round eight the new lines reproduce its
as-built rows (greedy 47 wins, 82 ends in sector 2, 1.88 hits a minute
there, danger 2/3/3).

| # | Measure | Round 8 | Planned | Built |
|---|---|---|---|---|
| S1 | Greedy hits a minute, lap 1 sectors 1 / 2 / 3 / 4 | 1.24 / 1.88 / 1.35 / 1.07 | 1.25 / 1.37 / 1.46 / 1.07 | 1.25 / 1.37 / 1.50 / 1.05 (1.10 x, 1.09 x) |
| S2 | Greedy median danger, sectors 1 to 4 (start/boss/end) | 0-1-1, 2-3-3, 5-5-5, 6-6-6 | 0-1-1, 1-2-2, 5-5-5, 6-6-6 | 0-1-1, 1-2-2, 5-5-5, 6-6-6 |
| S3 | Greedy runs ending in sector 2 | 82 | 55 | 55 |
| S4 | Greedy; safe; aiming lap 1 wins | 47; 52; 48 | 54; 47; 54 | 56; 47; 52 |
| | Greedy median score; safe median score | 44 350; 83 400 | 57 800; 74 600 | 57 800; 74 600 |
| S6 | Lapsing: runs ending in sector 1; sector 2 | 100; 77 | 100; 64 | 100; 64 |
| S7 | Rookie 0.6: sector 2 ends; reach sector 3; median run; clears | 98; 86; 103 s; 2 | 82; 102; 120 s; 2 | 82; 102; 120 s; 2 |
| S8 | Rookie 0.4: sector 2 ends; reach sector 3; clears | 55; 143; 24 | 41; 157; 22 | 42; 156; 21 |
| C1 | CADET greedy; lapsing clears | 172; 63 | 175; 93 | 175; 93 |
| C2 | Careers 0.6: CADET gate at 1 loss; at 2 losses (median runs) | 21 (6); 29 (3) | 23 (5); 30 (2) | 23 (5); 30 (2) |
| C3 | Careers 0.6: NORMAL runs as a new pilot; reach sector 3 within 8 | 3; 29 | 2; 28 | 2; 28 |
| | Careers 0.4: CADET gate at 2 losses; NORMAL new-pilot runs | | 30 (2); 1 | 30 (2); 1 |
| | Lap 1 boss time, greedy median (slowest tenth) | 7.8 s (13.6) | 7.8 s (15.3) | 7.8 s (15.3) |
| H5 | Short-fuse boss, worst kill of every family at level 0 | 1 894 of 2 400 | 1 894 | 1 896 (FAN carrier; the HOUND's 1 894) |

Families held all run (FAN = 1.00), 200 seeds; 400 seeds in brackets:

| Family | Greedy wins | Safe wins | Aiming wins | Safe median score | Safe kills a fight minute |
|---|---|---|---|---|---|
| FAN | 54 [116] | 51 [101] | 56 [120] | 85 650 [87 500] | 42.3 [41.9] |
| RAY | 51 (0.94) | 60 (1.18) | 57 (1.02) | 85 100 (0.99) | 39.2 (0.93) |
| HOUND | 51 (0.94) [106: 0.91] | 60 (1.18) [103: 1.02] | 54 (0.96) [112: 0.93] | 105 150 (1.23) [93 400: 1.07] | 54.1 (1.28) [53.2: 1.27] |

- The FAN and RAY rows equal the plan's. The HOUND's differ because of
  one rule the plan's probe did not have: a spent dart with a SEEKER
  CHIP keeps turning at the chip's rate (section 2.3; the probe stopped
  every spent dart). With spent darts flying straight even with the
  chip (a throwaway run, not kept) the HOUND row is 54, 56 and 54
  wins, 94 200 (1.10) and 52.9 kills a minute (1.25), the plan's.
- H1 (safe median score at most 1.25 x the FAN's): 1.23 at 200 seeds,
  1.07 at 400 (round eight 1.51 and 1.41). H2 (kills a fight minute at
  most 1.25 x): 1.28 and 1.27, a little over (round eight 1.37; the
  plan's own estimate was 1.25). H3: every family's wins in the band
  (0.91 to 1.18).
- SEEKER CHIP from the start (100 seeds, greedy / safe wins, the family
  held all run; round eight table 4's method): the HOUND 80 / 48
  (round eight 54 / 41), the FAN 88 / 65 (92 / 56); with no item the
  HOUND 25 / 34 and the FAN 27 / 25. The chip now gives back the
  HOUND's whole-life seek, so it lifts the HOUND more than in round
  eight, still under the FAN with the chip.
- Tests changed because the rules changed on purpose: the gear tests
  `gear_is_free_at_one_power`,
  `a_lost_ship_lowers_the_gear_with_its_spread_level` and
  `taking_an_item_that_raises_the_danger_sounds_danger_up` look at
  sector 3, past the grace; `cadet_bosses_have_half_their_hit_points`
  and the soak's boss hit point invariant count the early free power;
  `FULL_PACE_FIGHTS` is re-recorded; the CADET gate tests graduate at
  2 losses and ask for `NEXT: 2 LOSS MAX` after 3.
