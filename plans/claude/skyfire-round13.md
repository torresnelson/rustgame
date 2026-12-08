# Skyfire round thirteen: a smaller rookie peak, and a core that answers "from here?"

**Status (2026-12-07):** parts A, G and D built on
`skyfire-round13-core` (section 10, "As built"); U, T and C to come.
Every number in sections 1 to 9 comes from
throwaway probes on a scratch copy of the core at 0bc3326 (master
dff8574 plus the round twelve critique; section 8).

The game-critic's round twelve critique
(`reviews/skyfire-critique-round12.md`, branch
`skyfire-critique-round12`, PR #123, verdict **Recommended**) ranks four
problems and one small one. This plan takes problems 1 and 4. The
ui-expert plans problem 2 (the upright double tap on the game over's
HANGAR), problem 3 (item and record plates unread in fights) and the
probe's `SECTOR CLEAR` overcount separately in `plans/claude/ui/`.

1. **The newcomer gets worse for several runs.** In `probe_careers` a
   learning pilot (lapse 0.6 to 0.3) scores a median 43 050 on run 1
   and 21 400 on run 4. One run reaching sector 3 ends the rookie
   shields, so the first good run is paid for with a harder game.
4. **On lap 2 and later the hot core marks the whole wave.** Every
   flier carries it, so it no longer singles anything out, and it does
   not show that a kill up close draws no revenge.

**Fixed by the user, not reopened:** `MAX_LEVEL` 1; three families;
`PLATE_FROM` 3; the gear grace; round ten's HOUND and act-two easing;
`EXTRA_SHIP_FIRST` 60 000; the route; harder than round seven; no new
meta-progression. **Binding:** round eight's decision 7 (no newcomer
aid beyond the rookie shields), kept as round eleven's 3 A and round
twelve's 1 A. Round twelve's study of aids that reopen it (its options
C and D) is not re-run. Its numbers are restated once, as decision 1
D, so the user can decide again on the career evidence.

**Four results to read first.**

- **The dip is the size of the aid, not the moment it ends.** A bare
  run (no rookie shields) by the learning pilot scores a median 19 000
  to 21 000 on runs 2 to 4, whatever the graduation rule. A rookie run
  scores 43 000: the shields of sectors 1 and 2 double run 1. Every
  career falls to that bare plateau. The rules differ only in how high
  run 1 stands above it and for how many runs. Graduating sooner (at
  sector 2, or after one run) makes the fall steeper: runs 2 to 4 are
  44 to 49 % of run 1 (2.2).
- **Shrinking the rookie shields softens the fall without reopening
  decision 7.** This is less aid, not more. Shields in sector 1 only
  (graduation still at sector 3): runs 2 to 4 are 81, 76 and 66 % of
  run 1, against 69, 60 and 50 % now. Run 4 still misses the 75 %
  target. A shield on the first ship only meets it (99, 110, 102 %).
  Both do it mainly by lowering run 1 (43 050 to 34 700 or 23 300).
  Runs 2 to 4 stay within 7 000 of today. Career clears are 93 and 90
  against 90 now (2.2).
- **No presentation change moves a bot, but the game over's news
  can.** Today a pilot's runs 3 and 4 show `NEW BEST!` for 51 and 35 of
  200 pilots. The rest read `MISSED BY` a median 71 and 79 % of their
  best, which is the shielded run 1. If a bare run is judged against
  bare runs only, runs 3 and 4 bring good news to 145 and 108 pilots
  (90 and 79 not counting a pilot's first bare run) (2.3).
- **Problem 4: on lap 2 the core is out of reach in 7 % of sightings.**
  For the greedy bot, 7.0 % of the hot fliers on screen are within the
  revenge distance of the ship (safe bot 5.5 %), and 6.3 % of its
  avenging kills are point-blank (safe 2.3 %). A core that goes out in
  that zone singles out the flier the pilot may kill for free, and
  draws the zone's edge around the ship (3.3).

Sources for every number:

- `crates/skyfire-core/src/lib.rs`: `LAUNCH_SHIELD_UNTIL` (3),
  `Field::launch_shield`, `Field::tick` (the `rookie` respawn shield),
  `Field::revenge`, `Field::may_fire`, `revenge_distance`,
  `SAFE_FIRE_DISTANCE` (64), `REVENGE_MAX` (6), `SPITE_SHARES`,
  `Enemy::avenges`, `SHIP_SPEED` (2.5), `DRAG_SPEED` (5), `DART_SPEED`
  (2).
- `games/skyfire/src/game.rs`: `LAUNCH_SHIELD_SECTOR`,
  `launch_shielded`, `rookie_days_over`, `ROOKIE_LINE`,
  `ROOKIE_DONE_TIP`, `CADET_TIP_RUNS`, the run start (`rookie_run`);
  `game/progress.rs` (`Progress`); `game/hangar.rs` (`goals`, the
  pinned `REACH SECTOR 3`); `game/draw.rs` (`fires_back`, the hot core,
  `summary_page`, `summary_tip`); `game/draw/wall.rs` (`ROOKIE_LINE`).
- `crates/skyfire-core/src/tests.rs` (`probe_careers`,
  `probe_metrics`) and `tests/bots.rs`.
- The probes of section 8.

## 1. Targets

As round twelve (its section 1): the career is the main measure
(decision 3 A of round twelve), and the every-run rookie row is
reported. 200 pilots, 8 lap 1 runs each, `SKYFIRE_PROBE_SEEDS=200`.

| # | Measure | Now | Target |
|---|---|---|---|
| N1 | Learning career (lapse 0.6 to 0.3): median of runs 2, 3, 4 against run 1 | 29 900, 25 650, 21 400 against 43 050 (69, 60, 50 %) | each at least 75 % of run 1 |
| N1b | The same, absolute | as above | runs 2 to 4 not lower than now |
| N2 | Learning career: lap 1 clears; failed runs ending in sectors 1 and 2 | 90; 1 030 | report (higher; lower) |
| N5 (new) | Learning career, runs 2 to 4: pilots whose game over shows good news (a new best) | 90, 51, 35 | higher |
| N3 | Rookie 0.6, every run: sector 4 ends / reach | 45 / 79 (57 %) | report |
| P1 | Lap 1 wins, greedy / safe / aiming (no rookie shields) | 62 / 54 / 57 | within 6 |
| P2 | Practised career (0.2): clears over 1 600 runs; rookie runs | 514; 213 | clears within 10 % |
| H1 (new) | Lap 2 and later: on-screen hot fliers whose kill would draw no revenge for the distance alone | all show the same core | they look different |

N1b is new. Round twelve's N1 is a ratio, and a ratio can be met by
lowering run 1. N1b says whether the newcomer's later runs got better
or only the first one got worse.

## 2. Diagnosis (probes)

### 2.1 What the newcomer sees today

The career's game over, page 0, reads `BEST <n>` and `MISSED BY <gap>`
against the pilot's best, which for a new pilot is almost always the
shielded run 1. The probe counts what each run would show (the
learning career, 200 pilots):

| Run | 2 | 3 | 4 | 5 | 8 |
|---|---|---|---|---|---|
| Still rookie | 101 | 46 | 17 | 8 | 0 |
| `NEW BEST!` | 90 | 51 | 35 | 29 | 42 |
| A sector further than any run before | 68 | 42 | 26 | 21 | 31 |
| Median run as % of the best so far | 74 | 29 | 21 | 22 | 28 |

From run 3, the typical run scores about a quarter of the number on the
screen, and three pilots in four see `MISSED BY`. The hangar adds to
it: the pinned newcomer goal `REACH SECTOR 3 / YOU 2 OF 3` is the very
condition that ends the shields (round twelve, 3.3), and after it the
pinned `NORMAL: SECTOR 4 / YOU 3 OF 4` stops moving, because bare runs
end in sectors 1 and 2. So the game tells the newcomer twice that they
are going backwards: in the score, then in the goal.

### 2.2 Rules that respect decision 7, probed

Only two levers change the rookie shields without adding aid: graduate
sooner (`SKYFIRE_PROBE_GRADUATE`), or shrink the shield inside a rookie
run (`K_UNTIL`, the scratch knob for `LAUNCH_SHIELD_UNTIL`: the rookie's
respawn shields last while the sector is under it; 1 leaves only the
first ship's launch shield). Graduation is 0 for "never a rookie".

**Learning career** (lapse 0.6 falling to 0.3):

| In-run shield; graduation | Medians runs 1-4 (k) | Runs 2-4 % of run 1 | Still rookie at runs 2; 4; 8 | Rookie runs | Clears | s1+s2 ends | Run 1 s1 ends |
|---|---|---|---|---|---|---|---|
| **sectors 1-2; at sector 3 (now)** | **43.0, 29.9, 25.6, 21.4** | **69, 60, 50** | 101; 17; 0 | 376 | 90 | 1 030 | 12 |
| sectors 1-2; at sector 2 | 43.0, 20.4, 19.0, 21.2 | 47, 44, 49 | 12; 0; 0 | 212 | 85 | 1 094 | 12 |
| sectors 1-2; after run 1 | 43.0, 19.3, 19.0, 21.2 | 45, 44, 49 | 0; 0; 0 | 200 | 85 | 1 095 | 12 |
| **sector 1 only; at sector 3** | **34.7, 28.1, 26.2, 23.0** | **81, 76, 66** | 116; 35; 1 | 450 | 93 | 1 045 | 12 |
| sector 1 only; at sector 2 | 34.7, 20.4, 19.0, 21.2 | 59, 55, 61 | 12; 0; 0 | 212 | 84 | 1 108 | 12 |
| **first ship only; at sector 3** | **23.3, 23.0, 25.6, 23.7** | **99, 110, 102** | 142; 68; 7 | 604 | 90 | 1 087 | 57 |
| none (never a rookie) | 9.3, 19.3, 19.0, 21.2 | 208, 204, 228 | 0; 0; 0 | 0 | 85 | 1 158 | 114 |

Runs 5 to 8 (k): now 25.1, 26.6, 27.9, 36.8; sector 1 only 25.2, 27.1,
28.1, 36.8; first ship only 25.7, 28.1, 28.3, 36.8. By run 5 every
rule has the same pilot.

**Fixed lapse 0.6** (a pilot who does not improve), medians runs 1-4
(k), clears: now 43.0, 26.9, 21.1, 14.8, 14 clears; sector 1 only 34.7,
26.4, 21.4, 17.4, 14; first ship only 23.3, 20.6, 21.1, 16.8, 9; none
9.3, 10.2, 9.5, 8.1, 9.

**Practised career** (0.2): clears and rookie runs over 1 600 runs:
now 514 and 213; sector 1 only 505 and 238; first ship only 498 and
255; none 475 and 0. **Rookie row** (rookie 0.6 on every run, the
critic's N3): now 45 / 79 (57 %), 4 clears; sector 1 only 43 / 71
(61 %), 4 clears; first ship only 31 / 48 (65 %), 2 clears (round
twelve's 2.1). P1 is untouched by every row: the greedy, safe and
aiming rows never have rookie shields.

**Findings.**

- **Graduating sooner is worse.** It removes the rookie runs 2 and 3
  that half the pilots still get today. Runs 2 to 4 drop to the bare
  plateau (about 19 000 to 21 000), so the fall is steeper.
- **A smaller shield is the only rule lever inside decision 7 that
  softens the fall.** Shields in sector 1 only keep the first contact
  as it is (run 1 still ends in sector 1 for 12 pilots of 200). Run 1
  falls 43 050 to 34 700, runs 3 and 4 rise a little (25 650 to 26 250,
  21 400 to 23 000), and run 2 falls a little (29 900 to 28 150). A
  rookie run now reaches sector 3 less often, so pilots keep the
  smaller shield longer (still rookie at run 4: 17 to 35). Clears 90 to
  93. It meets N1 for runs 2 and 3, not run 4 (66 %). N1b: mixed.
- **The first ship's shield alone meets N1** (99, 110, 102 %), but at
  the cost of first contact: run 1 ends in sector 1 for 57 pilots of
  200, not 12. Run 2 falls to 23 000 (from 29 900); runs 3 and 4 equal
  or beat today. N1b fails at run 2.
- **No shields at all** meets N1 only on paper: run 1 scores 9 300 and
  ends in sector 1 for 114 of 200. It is listed in section 9.
- **What none of them do:** lift runs 2 to 4 above the bare plateau.
  Only more aid does that (decision 1 D). Medians here sit on a gap
  between runs ending in sector 1 (about 5 000) and sector 2 (about
  20 000), so a small change in the mix moves a median by thousands;
  read the sector ends beside them.

### 2.3 The graduation moment and the yardstick (presentation)

Bots do not read goals, banners or tips, so **no presentation change
moves N1 to N3 or P1 to P2 by construction**. What the probe can count
is the news the game over would give. Today's yardstick is the pilot's
best of any run. The alternative is a **bare best**: a run without
rookie shields is judged against earlier runs without them only; a
rookie run is judged as today; a pilot's first bare run sets the bare
best.

| Run (learning career) | 2 | 3 | 4 | 5 | 8 |
|---|---|---|---|---|---|
| Good news now (`NEW BEST!`) | 90 | 51 | 35 | 29 | 42 |
| Good news with a bare best | 183 | 145 | 108 | 82 | 62 |
| of which a first bare run (always news) | 99 | 55 | 29 | 9 | 1 |
| Median run as % of the number shown, now | 74 | 29 | 21 | 22 | 28 |
| Median run as % of the number shown, bare best | 239 | 144 | 94 | 62 | 44 |
| A sector further than any comparable run, bare best | 161 | 117 | 87 | 63 | 44 |

Without the first bare runs, the good news on runs 3 and 4 still goes
from 51 and 35 to 90 and 79. A pilot who never improves (fixed 0.6)
gets 129 and 91 against 48 and 29: chance alone makes some records, as
in any best-score game. With shields in sector 1 only, the bare best
gives 172, 141 and 108 on runs 2 to 4.

**Finding.** The bare best changes what the screen says after
graduation from "you are three quarters short" to "you are at or near
your mark" for most pilots, without touching play. It is still one
pilot's word against the bots: whether a person keeps going is human
check 1.

## 3. Design

### 3.1 Problem 1: the rule (decision 1)

- **A. Keep the rules.** As round twelve's 1 A.
- **B. Rookie shields in sector 1 only** (respects decision 7: less
  aid). A new pilot's NORMAL run still comes with rookie shields until a
  run reaches sector 3, but inside a rookie run only the first ship and
  the ships lost in sector 1 come shielded. The cliff moves from the
  sector 3 title to the sector 2 title, where the danger is 1 to 2 (it
  is 4 to 5 at sector 3). Constants: `LAUNCH_SHIELD_UNTIL` 3 -> 2; the
  graduation gets its own core constant, `ROOKIE_GRADUATE` 3, because
  today the game's `LAUNCH_SHIELD_SECTOR` is defined as
  `LAUNCH_SHIELD_UNTIL` and `probe_careers` defaults to it.
- **C. A rookie shield on the first ship only** (respects decision 7:
  less aid). As B with `LAUNCH_SHIELD_UNTIL` 1: no rookie respawn
  shields; the graduation only ends the first ship's shield.
- **D. Reopen decision 7: round twelve's option C** (rookie shields
  until the first NORMAL win, the last ship shielded in sectors 3 and
  4). Its numbers, from round twelve's section 6: medians 45 000, 55 000
  and 49 000 on runs 2 to 4 (105, 128, 114 % of run 1); learning clears
  90 -> 160; s1+s2 ends 1 030 -> 675; N3 57 -> 42 %; P1 unchanged; P2
  514 -> 561 clears; a pilot at fixed lapse 0.6 keeps the shields at run
  8 in 168 of 200 careers. Its least form, round twelve's D (graduate at
  sector 5, cliff kept): 36 000, 40 000, 35 000 (meets N1), N3 57 %.

### 3.2 Problem 1: the graduation as a promotion (decision 2)

This is presentation. It works with any of A to D (with D, it moves to
the first win). Each item names its owner; the wording is the
ui-expert's, the meaning is set here.

1. **The pinned goal before graduation promises a promotion, not a
   prize.** `REACH SECTOR 3 / YOU 2 OF 3` stays the newcomer's goal (it
   is still the condition), but its first line names what it earns,
   for example `EARN YOUR WINGS`. The player then chases a harder game
   knowingly, as an arcade rank-up. (ui-expert, `hangar::goals`.)
2. **The graduation's game over is a moment, not a tip.** The run that
   graduates shows a green headline line (for example `WINGS EARNED`)
   in place of the best-score line pair, and the tip says what changes
   (for example `NEXT RUN: NO ROOKIE SHIELD`). This replaces
   `ROOKIE_DONE_TIP` (`ROOKIE DAYS OVER`). The best jingle stays for a
   real new best; the moment reuses the medal chime (no new sound).
   (ui-expert, `summary_page`, `summary_tip`.)
3. **The first bare launch says so.** On the title and hangar, the
   tagline slot that shows `ROOKIE SHIELD ON` shows a one-time
   `ROOKIE SHIELD OFF` until the first bare run starts. (ui-expert,
   `draw/wall.rs`; game rule: `Game::first_bare_launch()`.)
4. **A bare best (the yardstick).** `Progress::bare`: the best NORMAL
   (heat 0, not DAILY) score of a run without rookie shields. On the
   game over of such a run, while `bare` is under the NORMAL best, page
   0 reads `BARE BEST <n>` and `MISSED BY` against it, or a green
   `NEW BARE BEST!` (no best jingle). Once `bare` reaches the NORMAL
   best the two are one, and the lines are today's. The first bare run
   reads `BARE BEST SET`. The pinned hangar goal `BEAT YOUR BEST`
   becomes `BEAT YOUR BARE BEST` while the two differ. It unlocks
   nothing and is not shown anywhere else, so it is a record, not
   meta-progression; it is listed as an option because it adds a save
   field. Save rule: a save without `bare` whose `normal` is at least
   3 reads `bare` as its NORMAL best (a veteran never sees
   `BARE BEST SET`). (game rule: `Progress::bare`, its load rule,
   `Game::yardstick()`; drawing: ui-expert.)

The `TRY CADET` tip after two runs ending in sector 1
(`CADET_TIP_RUNS` 2) stays. It is the game's existing soft landing,
and after graduation it already shows for the pilots who need it.

### 3.3 Problem 4: what the core means from lap 2 (decision 3)

Round twelve gave every flier that fires back the hot core, so on lap
2 the mark says only what the lap title already said. The README's
exception (a kill up close draws no revenge) has no picture, and the
core no longer asks the player to choose between fliers.

**The meaning, from lap 1 sector 4 on: a lit core means "kill me from
here and I fire back"; a dark core means "I cannot".** The core is lit
while the flier is outside the revenge distance of the ship, and out
inside it. Lap 1's spite fliers follow the same rule, so the lesson
runs teach, test, twist: sector 4 shows a few lit cores (teach); lap 2
lights them all (test); diving close turns them out (twist, the
point-blank answer, which until now was text). On later laps the
distance grows with the revenge bullet's speed (64 px on lap 2, 78 px
from lap 5, `revenge_distance`), and the dark zone grows with it on
its own.

- **Only the distance shows.** `Field::revenge` also stays silent when
  `REVENGE_MAX` bullets fly (17 % of the greedy bot's lap 2 avenging
  kills), during a bomb, while the ship is away and in a lull (25 %
  together). These are states of the moment that would flicker every
  core at once, so they do not show. A lit core is a warning that may
  not fire; **a dark core is a promise and must never fire.**
- **The promise holds across a step.** The core goes out a margin
  inside the distance: `DEFUSE_MARGIN`, first guess 8 px (one step of
  closing at most: `DRAG_SPEED` 5 plus a dart's `DART_SPEED` 2, rounded
  up; the builder checks the fastest flier on later laps). A core drawn
  dark on one frame cannot fire on the next step at 60 frames a second.
- **Seen how often.** Greedy bot, lap 2 and later, 200 seeds: about 2.4
  hot fliers on screen in each step that has one; 7.0 % of those
  sightings are within the revenge distance (safe bot: 3.3 a step,
  5.5 %). Lap 1 spite kills that were point-blank: 10.0 % (greedy),
  4.2 % (safe). So most cores stay lit, and the dark one is the flier
  near the ship, where the eye already is.
- **Readability is the ui-expert's.** Lit against dark differs by
  presence, not hue (colour-blind safe). Whether a 2 x 2 px core reads
  at phone size is the critic's human check 3 and the ui-expert's call
  (size, a one-frame flash as it goes out).
- **No sound.** The change can happen several times a second; sounds
  stay for events.

Core API (so the drawing can never disagree with the rule):
`Field::fires_back_now(&self, enemy: &Enemy) -> bool`: true when the
enemy would fire revenge as it dies for its kind, lap and spite flag,
and it is at least `revenge_distance(lap) - DEFUSE_MARGIN` from the
ship. `games/skyfire/src/game/draw.rs`'s `fires_back(lap, enemy)` is
replaced by a call to it.

## 4. Work split

Every cargo, checks.sh, probe or screenshot run is wrapped in
`flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`.
Each worktree has its own `target/`. Waits are on a file or a PID,
never `pgrep -f` or `pkill -f`. Only part D edits this plan, the
README and `plans/claude/skyfire.md`.

| Part | Agent | Owns (only these files) | Items | Lines |
|---|---|---|---|---|
| A, core | `game-rust-dev` | `crates/skyfire-core/**` | decision 1 B or C: `LAUNCH_SHIELD_UNTIL`, new `ROOKIE_GRADUATE` 3 (and `probe_careers`' default graduation); decision 3 B: `DEFUSE_MARGIN`, `Field::fires_back_now`; tests (section 5) | about 20, plus about 60 of tests |
| G, game rule | A's agent | `games/skyfire/src/game.rs` (`LAUNCH_SHIELD_SECTOR` = `ROOKIE_GRADUATE`, `rookie_days_over`, `first_bare_launch`, `yardstick`), `game/progress.rs` (`bare` and its load rule), `game/tests/cadet.rs`, `main.rs` (module doc) | decision 2 B or C | about 40, plus about 60 of tests |
| U, interface | `ui-expert` | `game/hangar.rs`, `game/draw.rs`, `game/draw/wall.rs`, the strings next to `ROOKIE_LINE` in `game.rs` | decision 2's wording and drawing; decision 3's lit and dark core through `fires_back_now`; screenshots | their spec |
| D, docs | A's agent, after A, G, U | `README.md` (rookie rule, the core's meaning), `plans/claude/skyfire.md`, this plan, `skyfire-round13.summary.md` | as built | about 25 |
| T, QA | `game-tester` | tests only | a dark core never fires (a seed sweep); a veteran's save never reads `BARE BEST SET`; `ROOKIE SHIELD OFF` shows once; rookie shields end at the sector 2 title (B); a soak | report |
| C, critic | `game-critic` | `plans/claude/reviews/` | re-critique with section 1's rows | review |

### Interfaces

- `skyfire_core::ROOKIE_GRADUATE: u32` (A to G), and
  `LAUNCH_SHIELD_UNTIL` with its new value.
- `Field::fires_back_now(&self, enemy: &Enemy) -> bool` and
  `skyfire_core::DEFUSE_MARGIN: f32` (A to U).
- `Game::yardstick(&self) -> Yardstick` (G to U): which best the game
  over compares with (`Best`, `Bare`, `BareSet`), its value and whether
  this run beat it; `Game::first_bare_launch(&self) -> bool`;
  `Game::rookie_days_over` keeps its signature (G to U).

### Branch and merge

`skyfire-round13` (this plan) from master dff8574 plus the critique
(0bc3326). One PR for A, G and D. U on the ui-expert's branch, merged
second: U's `game.rs` lines are strings beside `ROOKIE_LINE`; G edits
functions further down. U's own problems 2 and 3 also touch
`draw.rs`; the ui-expert sequences those. Merge only when the user
asks (`rustgame-ship`).

### Cut lines

Keep decision 3 B's core rule and its test, and decision 2 item 2 (the
graduation moment). Drop the bare best (item 4) first, then the
tagline (item 3).

## 5. Verification

1. **Checks.** `rustgame-checks` in full on the branch, quoted in the
   PR.
2. **Probes.** A re-runs the chosen rows on the real code at
   `SKYFIRE_PROBE_SEEDS=200`: `probe_careers` (learning, 0.6 and 0.2)
   and `probe_metrics` (rookie 0.6; plain, for P1). Rows must match
   section 2.2 within 6 runs or wins; otherwise A says why before D.
3. **Tests that fail today** (with the recommended options):
   - core `rookie_ships_come_shielded_only_in_sector_1` (B; the first
     ship and a sector 1 respawn shielded, a sector 2 respawn not);
   - core `a_dark_core_never_fires_back`: a seed sweep over lap 2 runs
     (greedy bot): every avenging kill whose enemy was not
     `fires_back_now` on the step before draws no revenge bullet;
   - core `the_core_goes_dark_inside_the_revenge_distance` (and is lit
     outside it; never on a ground gun, freighter or minion; lap 1 only
     on spite fliers);
   - game `rookie_shields_still_end_at_sector_3` (the graduation keeps
     its sector after `LAUNCH_SHIELD_UNTIL` changes);
   - game `a_bare_run_is_judged_against_the_bare_best`,
     `a_veterans_save_reads_its_best_as_bare`,
     `the_first_bare_launch_says_rookie_shield_off`.
   Kept green, rewritten where they pin the old sector and said so in
   the PR: `rookie_ships_come_shielded_until_sector_3`,
   `the_launch_shield_stops_at_sector_three`,
   `every_flier_that_fires_back_shows_its_core`, the soaks in
   `tests/qa.rs`.
4. **Screenshots** (U's): the graduation game over and the hangar
   after it, in both layouts; lap 2's first wave with the ship close to
   one flier (one dark core).
5. **T's QA pass** and **C's re-critique**.

## 6. Open decisions for the user

**Taken (2026-12-07, the user):** decision 1 B (rookie shields in
sector 1 only; graduation stays at sector 3 as `ROOKIE_GRADUATE`),
decision 2 C (the graduation as a promotion plus a saved bare best),
decision 3 B (a lit core only where a kill fires back, from lap 1;
drawn as the ui-expert's D3 C: a 4 x 4 keyed core, silver up close).

**Decision 1: the newcomer's rule**

| Option | Respects decision 7 | N1: runs 2-4 % of run 1 (medians, k) | Run 1 s1 ends | Learning clears; s1+s2 ends | P2 clears | N3 |
|---|---|---|---|---|---|---|
| A. Keep | yes | 69, 60, 50 (43.0 then 29.9, 25.6, 21.4): fails | 12 | 90; 1 030 | 514 | 57 % |
| **B. Rookie shields in sector 1 only** | yes (less aid) | 81, 76, 66 (34.7 then 28.1, 26.2, 23.0): fails at run 4 | 12 | 93; 1 045 | 505 | 61 % |
| C. A rookie shield on the first ship only | yes (less aid) | 99, 110, 102 (23.3 then 23.0, 25.6, 23.7): **meets** | 57 | 90; 1 087 | 498 | 65 % |
| D. Round twelve's C: shields until the first NORMAL win, last ship shielded in sectors 3-4 | **no, reopens it** | 105, 128, 114 (43.0 then 45, 55, 49): meets, and runs 2-4 rise | 12 | 160; 675 | 561 | 42 % |

**Plainly:** of the options that respect decision 7, only C meets the
75 % target, and only by lowering run 1. None raises the later runs:
runs 2 to 4 stay within 7 000 of today's under B and C. Only D raises
them, and it reopens decision 7.

**Recommendation: B.** It halves the step from the shielded run to the
bare ones without changing the first contact: run 1 still ends in
sector 1 for 12 pilots of 200, and the shield still covers the danger 0
to 1 sector that teaches the verbs. The shield then ends at the sector 2
title, a gentler place than sector 3's danger 4, and career clears hold
(93). C meets the number, but almost a third of first runs would end in
sector 1, which is the first ten seconds the game protects. If human
check 1 shows the newcomer stopping even with B and decision 2, the
next step is D, not C.

**Decision 2: the graduation's presentation** (with any option of
decision 1)

| Option | What changes | N5: good news on runs 2, 3, 4 |
|---|---|---|
| A. As now | `ROOKIE DAYS OVER` as a tip | 90, 51, 35 |
| B. A promotion, in words | 3.2 items 1 to 3: the pinned goal names the promotion, the graduation game over is a moment, `ROOKIE SHIELD OFF` on the next launch | as A (words only) |
| **C. B plus a bare best** | 3.2 item 4: a bare run is judged against bare runs | 183, 145, 108 (84, 90, 79 not counting first bare runs) |

**Recommendation: C.** The newcomer's runs after graduation are worse
for a reason the game itself set, and today the game over says so in
every run: a median 21 to 29 % of the number shown. C keeps the record
honest (the real best is unchanged and still the one the title shows)
and gives the bare runs a mark they can reach. It adds one save field
and unlocks nothing. B alone costs only words, if the user would
rather not add a field.

**Decision 3: what the hot core means from lap 2**

| Option | The core shows | H1 | Cost |
|---|---|---|---|
| A. Keep | every flier that fires back (round twelve) | fails: all alike | none |
| **B. Lit only where a kill fires back** | out inside the revenge distance (less `DEFUSE_MARGIN`), on lap 1's spite fliers and from lap 2 | about 7 % of sightings dark, the fliers near the ship | about 15 lines of core and tests, a few of drawing |
| C. B plus a ring | B, and a faint ring at the revenge distance around the ship from lap 2 | as B, and the zone shows before a flier enters it | B plus a ring drawn every frame over the busiest screens |
| D. None from lap 2 | the lap title only; the core stays a lap 1 lesson | fails: no picture of the exception | about 3 lines |

**Recommendation: B.** The core goes back to singling out a choice:
which flier the pilot may kill for free. The exception gets a picture,
and the zone grows on later laps by the same rule that sets the
bullets. A dark core is a promise the core crate tests. C adds clutter
around the ship, where the bullets are; D throws away the one cue lap 1
built.

## 7. Human checks

| Check | Bears on | If yes | If no |
|---|---|---|---|
| 1. A newcomer, a fresh save, five NORMAL runs. Note each run's end, when the shields end and what the game over says. Do runs 2 to 5 feel like a fall, and does the player stop? | decisions 1 and 2 | the chosen options stand | decision 1 D |
| 2. The graduation's game over and the next launch: does the player say what changed and why the next run is harder? | decision 2 | done | the ui-expert rewords |
| 3. Lap 2's first wave on a phone, the ship flown up close to a flier: is the core seen to go out, and does the player say what it means? | decision 3 | done | a bigger core or a flash as it goes out (ui-expert); C if the zone itself is not understood |
| 4. An experienced player, lap 2: do they start flying close to fliers to put the cores out? | decision 3 | the choice is real | report only |

## 8. Probe evidence

**The probe.** A copy of `crates/skyfire-core` at 0bc3326 as a
standalone crate in the session scratchpad (`r13/core`, its own
`Cargo.toml` and target directory; nothing committed). Its diff is
`r13/probe-r13.patch`:

- `K_UNTIL`: the rookie respawn shield's sector (`LAUNCH_SHIELD_UNTIL`)
  in `Field::tick`.
- `probe_careers` prints two more lines per run 2 to 8: `news` (new
  best, a sector further, bare runs, first bare runs, a new bare best,
  the median run as % of the best so far) and `yard` (the same against
  the bare best).
- Counters in `Field::revenge` (each avenging kill: fired, too close,
  the cap, other) and in `Field::step` (lap 2 and later: hot fliers on
  screen, and those inside `revenge_distance`), read by a new
  `probe_r13_core` (greedy, safe and aiming bots at lapse 0.2, laps 1
  and 2, seeds 1 to 200).

Every run used `SKYFIRE_PROBE_SEEDS=200`. With every knob at its
default the copy reproduces round twelve's as-built career rows
exactly (learning medians 43 050, 29 900, 25 650, 21 400; 90 clears;
1 030 s1+s2 ends; sector 4 190 / 436) and its rookie 0.6 row (ends 16,
82, 23, 45, 10, 15, 0, 5; 4 clears). Logs are in `r13/logs/`, the
runners `r13/batch.sh` and `batch2.sh`, the tables from `r13/tab.py`
and `tab2.py`.

**`probe_r13_core`, laps 2 and later** (avenging kills by the gate that
stopped them):

| Bot | Kills | Fired | Too close | The cap | Other (bomb, ship away, lull) | Sightings a step | Sightings too close |
|---|---|---|---|---|---|---|---|
| greedy | 78 657 | 40 504 (51 %) | 4 939 (6.3 %) | 13 453 (17 %) | 19 761 (25 %) | 2.37 | 7.0 % |
| safe | 52 505 | 29 630 (56 %) | 1 197 (2.3 %) | 11 600 (22 %) | 10 078 (19 %) | 3.31 | 5.5 % |
| aiming | 79 654 | 41 418 (52 %) | 5 606 (7.0 %) | 12 874 (16 %) | 19 756 (25 %) | 2.42 | 7.9 % |

Lap 1 spite kills too close: greedy 3 124 of 31 270 (10.0 %), safe
1 422 of 33 591 (4.2 %), aiming 2 584 of 29 982 (8.6 %).

## 9. Not now

- **No rookie shields at all.** Respects decision 7, and meets N1 on
  paper (run 1 9 300, runs 2 to 4 above it), but run 1 ends in sector 1
  for 114 pilots of 200 (now 12).
- **Graduating sooner** (at sector 2, or after one run): a steeper fall
  (2.2).
- **Graduation as the pilot's choice** (an opt-out of the rookie
  shields): a pilot who never opts out keeps an aid forever, so it
  reopens decision 7, with no number to judge it by.
- **The dark core as a rule change** (for example points for a kill
  with the core out): a new scoring rule; first see whether people use
  the cue (human check 4).
- **A sound when a core goes out**: too frequent to stay an event.
- **A bare-ship sector ladder** in place of the bare best (`deeper`
  rows in 2.3: 161, 117, 87 against 68, 42, 26 now): the bare best
  reuses the game over's existing lines, so it is the smaller change.

## 10. As built (A, G, D)

Branch `skyfire-round13-core`, on the plan's e1a3785.

**A, core.**

- `LAUNCH_SHIELD_UNTIL` 3 -> 2; new `ROOKIE_GRADUATE` 3, the default
  of `probe_careers`' `SKYFIRE_PROBE_GRADUATE`.
- `Field::fires_back_now(&self, enemy: &Enemy) -> bool` and
  `DEFUSE_MARGIN`. **The margin is 12 px, not the first guess 8.** The
  builder's check of the fastest closing in one step: the ship drags at
  most `items::DRAG_MAX` 6 px on each axis, 8.5 px on a diagonal (8 had
  counted a straight drag at `DRAG_SPEED` 5); the fastest flier at the
  top danger is a sweeper, 1.8 x 1.45 across while dipping 1.9 px, 3.2
  px a step (a dart 2.9, a hunter 2.1). 8.5 + 3.2 = 11.7. The dark zone
  is 52 px round the ship on lap 2 (not 56), 66 px from lap 5.
- While the ship is away the core reads its distance from `SHIP_START`,
  where the next ship comes in: a respawn moves the ship further than
  any margin, so measuring from the wreck would break the promise.
- `Field::revenge` and `fires_back_now` share one kind, lap and spite
  rule (`Field::avenging`). Under `cfg(test)` the field logs each
  kill's check (enemy id, fired), so the sweep is exact.
- Tests: `rookie_ships_come_shielded_only_in_sector_1` (rewritten
  from `..._until_sector_3`); `tests/round13.rs`:
  `the_defuse_margin_covers_a_step_of_closing`,
  `the_core_goes_dark_inside_the_revenge_distance`,
  `a_dark_core_is_never_shot_into_revenge`, and
  `a_dark_core_never_fires_back`. The sweep runs laps 2 and 5 at the
  top danger, seeds 1 to 4, with a ship dragging at `DRAG_MAX` at the
  nearest flier for 12 steps, then away from it for 12. That flight
  closes and opens gaps faster than the greedy bot. 64 kills of dark
  fliers fire nothing. The sweep fails at a margin of 0 and passes at
  4, 8 and 12. Round nine's grace test now pins
  `GEAR_EARLY_UNTIL == ROOKIE_GRADUATE` and
  `LAUNCH_SHIELD_UNTIL < GEAR_EARLY_UNTIL`.

**G, game rule.**

- `LAUNCH_SHIELD_SECTOR` = `skyfire_core::ROOKIE_GRADUATE`.
- `Progress::bare: Option<u32>`, saved as `bare=<n>`. A graduate
  before its first bare run saves `bare=-`, read as `None`.
  `Progress::settle_bare(saved, best)` is the load rule: a save with
  no `bare` field at all, with `normal` at least 3, reads its NORMAL
  best. Without the `bare=-` marker, a graduate who quit before the
  next launch would reload as a veteran and lose `BARE BEST SET`.
- `Game::first_bare_launch(&self) -> bool`: NORMAL picked, heat 0,
  past the rookie runs, no bare best yet. It holds until that run
  starts; the run's first step already sets the bare best (0).
- `Game::yardstick(&self) -> Yardstick` with `Yardstick { mark: Mark,
  value: u32, beaten: bool }` and `Mark::{Best, Bare, BareSet}`. A run
  counts as bare when it is not a rookie run, not CADET, not DAILY and
  at heat 0. `Best` is `old_best` and `new_best`, as the game over has
  them today. `Bare` applies when the bare best, as the run started, was
  under `old_best`: `value` is that bare best, and `beaten` means the
  score passed it. `BareSet` is a first bare run: `value` is its score
  and `beaten` is true. A new NORMAL best is always `Best`. The bare
  best is kept live in `pass_best`.
- Tests in `tests/cadet.rs`: `rookie_shields_still_end_at_sector_3`,
  `a_bare_run_is_judged_against_the_bare_best`,
  `a_daily_run_leaves_the_bare_best_alone`,
  `a_veterans_save_reads_its_best_as_bare`,
  `the_first_bare_launch_is_flagged_until_it_starts` (the rule; the
  plan's `..._says_rookie_shield_off` is a drawing test, U's).
  Outside G's files, two test edits for the new field: the progress
  round trip in `game/tests.rs` and the old-save test in
  `game/tests/hub.rs` (`bare` is now filled in, like `seen` and `lit`).

**Probes, on the real code at `SKYFIRE_PROBE_SEEDS=200`.** Equal to
section 2.2's "sector 1 only; at sector 3" row:

| Row | Plan (2.2) | As built |
|---|---|---|
| Learning, medians runs 1-4 | 34.7, 28.1, 26.2, 23.0 k | 34 700, 28 150, 26 250, 23 000 |
| Learning, runs 2-4 % of run 1 | 81, 76, 66 | 81, 76, 66 |
| Learning, still rookie at runs 2; 4; 8 | 116; 35; 1 | 116; 35; 1 |
| Learning, rookie runs; clears; s1+s2 ends; run 1 s1 ends | 450; 93; 1 045; 12 | 450; 93; 1 045; 12 |
| Fixed 0.6, medians runs 1-4; clears | 34.7, 26.4, 21.4, 17.4; 14 | 34 700, 26 350, 21 400, 17 400; 14 |
| Practised 0.2, clears; rookie runs | 505; 238 | 505; 238 |
| Rookie 0.6 every run, s4 ends / reach; clears | 43 / 71 (61 %); 4 | 43 / 71 (61 %); 4 |
| P1, greedy / safe / aiming wins | 62 / 54 / 57 | 62 / 54 / 57 |

N1 is met for runs 2 and 3 but not for run 4 (66 %), as the plan said.
N1b is mixed: run 2 is 1 750 lower than today, and runs 3 and 4 are 600
and 1 600 higher. N5 (the good news with a bare best) comes from the
scratch probe's `news` lines, which the real `probe_careers` does not
print, so it was not re-run.

**Open for U** (the ui-expert):

- `game/hangar.rs` still reads `LAUNCH_SHIELD_UNTIL` for the pinned
  newcomer goal. With its new value 2, the goal reads `REACH SECTOR 2`.
  `hangar::tests::the_pinned_goal_takes_the_first_rule_that_applies`
  fails on this branch until that file reads `ROOKIE_GRADUATE` (or
  `LAUNCH_SHIELD_SECTOR`). The file is U's, so it was not edited here.
- `draw.rs`'s `fires_back(lap, enemy)` is to be replaced by
  `Field::fires_back_now`.
- Test games built with `veteran()` (`progress.normal = 3`, no load)
  have `bare` unset, so `first_bare_launch()` is true for them and
  their first NORMAL run reads `BareSet`. Drawing tests that expect a
  veteran's screens should set `progress.bare = Some(game.best)`.
