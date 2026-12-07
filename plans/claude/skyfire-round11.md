# Skyfire round eleven: the sector 4 wall is an attrition clock, not a sector

**Status (2026-12-07):** built, parts A, G and D (decisions 1 A, 2 A,
3 A; section 9, "As built"). The QA pass (T), the re-critique (C) and
the human checks (section 6) are still to come. The numbers of
sections 1 to 7 come from throwaway probes on a scratch copy of the
core at 65094b0 (master 7c5ca2f plus the round ten critique; section
7); section 9 has the real code's.

The game-critic's round ten critique
(`reviews/skyfire-critique-round10.md`, branch
`skyfire-critique-round10`, PR #119, verdict **Recommended**) ranks five
problems. This plan takes problem 1; the ui-expert plans problems 2 to 5
(the hangar's tap rule, lap 2's banner queue and the `qa_banner_timing`
failure, the upright LAUNCH plate, the small print) separately in
`plans/claude/ui/`.

1. **The newcomer's wall moved from sector 3 to sector 4, not fallen.**
   The rookie lapsing bot clears lap 1 in 3 of 200 runs, and 59 % of
   its runs that reach sector 4 end there. Easing act two's first fight
   cut greedy deaths in sector 3 from 28 to 21, but sector 4's rose
   from 28 to 36; wins barely moved (greedy 56 -> 58).

The critic's human check 4 (the HOUND from the QUICK line and from the
bottom) is looked at only to see whether the probes still show an
issue. They do not (section 2.5), so it stays a human check.

**Fixed by the user, not reopened:** the gun cap (`MAX_LEVEL` 1); three
families; plating from sector 3 (`PLATE_FROM` 3); round nine's gear
grace; round ten's decisions (a short HOUND seek from low plus QUICK
for the HOUND; act two's first fight eased by 1 level; no newcomer aid,
round eight decision 7); the game stays clearly harder than round seven
(lap 1 wins there: greedy 77, safe 98; now 58 and 49); no new
meta-progression.

**Four results to read first.**

- **Sector 4 is where the route puts act two's opening, not where the
  game gets harder.** Sector 3 is a fight or a dock, so a run that
  docks there opens act two in sector 4. The rookie loses 69 % of the
  runs that reach sector 4 after a dock (37 of 54) and 36 % after a
  sector 3 fight (8 of 22). Counted through the opening fight, both
  paths lose the same share: 34 of 48 fight-path runs (71 %) and 37 of
  54 dock-path runs (69 %) end by sector 4's end. Swapping the route's
  depths 1 and 2 (act two always opens in sector 3) puts the same pile
  back in sector 3 (rookie 60 % there, 24 % in sector 4). It is the
  same wall round ten found; round ten's ease shrank it for the
  practised bots, not for the newcomer.
- **No content in sector 4 moves the newcomer bot.** Patrol, hard or
  nest; no elites; no gunners; no spite fire; hard and nest at the
  plain base; a smaller budget; a level off; a level off the second
  fight: the rookie's sector 4 ends stay 55 to 61 % of 200 seeds (now
  59 %), act two's opening 59 to 64 % (now 62 %).
- **The deaths are fair, and they are the pilot's.** Of every ship lost
  in lap 1 sectors 1 to 6, at most 4 per bot and sector came while the
  bot had looked at its last replan (12 steps ahead); the rest came on
  a lapse. No ship was lost to a bullet younger than 20 steps (median
  age at impact 46 to 108 steps). The killers are the game's core
  threats: in sector 4, dart bullets and dart rams take 61 of the
  rookie's 113 ships; no single new element dominates.
- **The mechanism is an attrition clock.** An unshielded pilot loses
  about the same share of ships in every lap 1 fight (greedy: 0.82 a
  sector 2, 0.74 in act two's opening). Three ships, no extra ship
  before 80 000 points (the greedy bot earns 89 ships over 200 lap 1s,
  safe ones 25), so the stock runs out around the fourth
  fight, and the route makes sector 4 the first fight every path must
  take after the rookie shields stop. For the newcomer it is worse:
  rookie shields soak half of act one's hits (sector 2: 357 hits, 180
  ships), then stop; act two's opening costs it 1.36 ships a fight
  against 0.98 in sector 2, and it arrives with 1 ship a third of the
  time. Only rules that change ships move it, and those move the
  practised bots more (one probe, a top-up to 3 ships at act two:
  rookie sector 4 59 -> 49 %, rookie clears 3 -> 5, greedy wins 58 ->
  76).

Sources for every number:

- `crates/skyfire-core/src/lib.rs`: `EXTRA_SHIP_FIRST`,
  `check_extra_life`, `next_ship_at`, `START_LIVES`, `MAX_LIVES`,
  `LAUNCH_SHIELD_UNTIL`, `hit_ship`, `SPITE_SHARES`, `spite_share`,
  `promotion`, `base_for`, `ACT_TWO_EASE`, `act_two_opening`,
  `danger_raw`, `start_stage`, `plan_script`, `tally_for`.
- `crates/skyfire-core/src/route.rs`: `Route::new` (depth 0 a patrol
  and a hard fight, depth 1 a fight and a dock, depth 2 two different
  fights, depth 3 a fight and a dock, depth 4 two fights, depth 5 two
  supply docks), `FIGHTS`, `DOCKS`.
- `crates/skyfire-core/src/stages.rs`: `BUDGETS`, `GUNNER_FROM`.
- `crates/skyfire-core/src/tests/bots.rs` (`errand` takes the left
  card, `steer`, `SHORT_HORIZON` 12, `REPLAN` 4 in `tests.rs`),
  `tests.rs` (`probe_metrics`), `tests/qa.rs` (the ship ladder tests).
- `games/skyfire/src/main.rs` (module doc: "a spare at 80 000"),
  `games/skyfire/src/game/draw.rs` (`NEXT SHIP` label).
- The probes of section 7, on a scratch copy of the core at 65094b0.

## 1. Targets

Bot rows use seeds 1 to 200 at NORMAL unless a row says otherwise;
square brackets are 400 seeds. The bots are round ten's: **greedy**
(lapse 0.2, hunts high), **safe** (hugs the bottom), **aiming** (lines
up the toughest enemy), **rookie 0.6 / 0.4** (the greedy bot at that
lapse with rookie shields, lap 1 only). **Act two's opening** is the
first lap 1 fight at or past sector 3, wherever the route puts it
(round ten's probe line). "Planned" is decision 1 A alone (the first
extra ship at 60 000; section 7, table 1).

| # | Measure | Round 7 | Round 10 (now) | Target | Planned |
|---|---|---|---|---|---|
| W1 | Lap 1 wins greedy; safe; aiming | 77; 98; | 58; 49; 51 [118; 105; 108] | within 6 [12] of now, never back to round 7 | 62; 54; 57 [122; 114; 117] |
| W2 | Rookie 0.6: act two's opening, ends / reach | | 63 / 102 (62 %) [117 / 192, 61 %] | lower; report | 57 / 102 (56 %) [107 / 192, 56 %] |
| W3 | Rookie 0.4: act two's opening, ends / reach | | 79 / 156 (51 %) [152 / 298] | lower; report | 72 / 156 (46 %) [134 / 298, 45 %] |
| W4 | Rookie 0.6: sector 4 ends / reach (the critic's row) | 22 / 88 (25 %) | 45 / 76 (59 %) [88 / 145, 61 %] | under sector 2's 45 % | 45 / 79 (57 %) [86 / 149, 58 %]: **not met** |
| W5 | Rookie 0.6 clears; rookie 0.4 clears | 33; 76 | 3; 31 [5; 58] | report | 4; 31 [7; 57] |
| W6 | Greedy: act two's opening ends / reach; sector 4 ends / reach | ; 30 / 116 | 49 / 136 (36 %); 36 / 115 (31 %) [97 / 270; 69 / 228] | each lower | 42 / 136 (31 %); 34 / 119 (29 %) [89 / 270; 66 / 232] |
| W7 | Losses while the bot looked; bullet losses under 20 steps old | | at most 4 per bot and sector; 0 | unchanged (fairness) | unchanged (no rule touches threats) |
| W8 | Late laps: greedy runs at the hour cap; winners' median minutes; lap 3 reached | | 0; 13.5; 32 | runs still end | 0; 12.5; 32 |
| W9 | HOUND held, greedy and safe median / the FAN's | | 1.05; 1.02 | unchanged | unchanged (no HOUND rule) |

W4 is not met by any rule inside the user's constraints (section 2.3).
The plan proposes to judge the newcomer by W2, W3 and the human check
instead (decision 3).

## 2. Diagnosis and design

### 2.1 Where act two opens (why the number says "sector 4")

The route's depths fix where fights can be. Lap 1: sector 1 a patrol;
sector 2 a patrol or a hard fight; **sector 3 a fight or a dock**;
**sector 4 two different fights** (from patrol, hard, nest); sector 5 a
fight or a dock; sector 6 two fights; sector 7 two docks; the final.
So sector 4 is the first sector after the rookie shields that every
path must fight, and for a pilot who docks in sector 3 it is act two's
opening.

| 200 seeds | s3 fight: s3 ends / reach | then s4 ends / reach | s3 dock: s4 ends / reach | Act two's opening ends / reach |
|---|---|---|---|---|
| Greedy | 21 / 68 | 8 / 47 | 28 / 68 (41 %) | 49 / 136 (36 %) |
| Safe | 16 / 95 | 16 / 79 | 18 / 99 | 34 / 194 (18 %) |
| Aiming | 19 / 62 | 4 / 43 | 19 / 66 | 38 / 128 (30 %) |
| Rookie 0.6 | 26 / 48 | 8 / 22 | 37 / 54 (69 %) | 63 / 102 (62 %) |
| Rookie 0.4 | 36 / 74 | 12 / 38 | 43 / 82 | 79 / 156 (51 %) |

Forcing the sector 3 pick shows the same: always the dock, the rookie's
opening (now in sector 4) ends 70 of 112 (62 %); always the fight, it
ends 56 of 84 in sector 3 (67 %). Swapping depths 1 and 2 (sector 3
two fights, sector 4 a fight or a dock) moves the pile to sector 3:
rookie 61 of 102 there (60 %) and 10 of 41 in sector 4 (24 %); greedy
54 of 134 (40 %) and 8 of 80 (10 %).

**Finding.** The critic's sector 4 row counts act two's opening for
the docking half and its second fight for the other half. The wall is
act two's opening, wherever it falls, as round ten said; the ease made
it smaller for the practised bots (greedy opening ends 36 % against 40
% for round nine's forced fight) but not for the newcomer.

### 2.2 What kills there (no new killer, no unfair death)

Ships lost (and hits a shield took) in lap 1 sector 4, 200 seeds, by
what hit the ship. "Rams" are collisions; "boss" is every loss in the
boss leg.

| Cause | Rookie 0.6, sector 2 | Rookie 0.6, sector 4 | Greedy, sector 4 | Safe, sector 4 |
|---|---|---|---|---|
| Dart bullets | 64 (+55) | 37 (+20) | 30 (+4) | 56 (+25) |
| Dart rams | 66 (+79) | 24 (+6) | 21 (+7) | 2 |
| Turret bullets | 18 (+17) | 11 (+5) | 7 (+4) | 12 (+13) |
| Gunner elites' bullets | 3 (+3) | 13 (+3) | 3 (+1) | 7 (+5) |
| Gunship bullets | 4 (+1) | 5 (+4) | 3 | 4 (+1) |
| Spite (revenge) bullets | | 5 (+6) | 4 (+1) | 10 (+6) |
| Mines | 2 (+1) | 4 | 1 | 1 (+1) |
| Boss leg (all causes) | 23 | 13 | 12 | 51 |
| **Ships lost; hits** | **180; 357** | **113; 157** | **81; 102** | **141; 208** |

Every bot, every sector 1 to 6: ships lost while the bot's last replan
looked ahead (rather than lapsed) 0 to 4; bullets that killed were
fired a median 46 to 108 steps before impact, none under 20
(`REACTION_STEPS`). The bots' 12-step look-ahead dodges what the game
throws; what kills is not looking. That is the design working as
intended (fair failure); it also means content levers in sector 4 have
little to bite on, which section 7, table 2 confirms: gunners off, all
elites off, spite off, hard and nest at the plain base, a smaller
budget, a level off sector 4, a level off act two's second fight each
leave the rookie's opening ends within 59 to 64 %.

### 2.3 The attrition clock (why only ships move the newcomer)

Ships lost a fight, lap 1, 200 seeds (lost over reach):

| Pilot | Sector 1 | Sector 2 | Act two's opening | Its second fight |
|---|---|---|---|---|
| Greedy (no rookie shields) | 1.00 | 0.82 | 0.74 | 0.56 |
| Rookie 0.2 (greedy with rookie shields) | 0.20 | 0.58 | 0.81 | 0.69 |
| Rookie 0.6 | 1.19 | 0.98 | 1.36 | 1.51 |

An unshielded pilot's loss rate is flat to falling through lap 1, so
its run ends where the losses add up to the stock: three ships, and
the first extra ship at 80 000 points comes late (greedy lap 1s earn
89 ships over 200 runs, safe ones 25). The newcomer's rate
jumps at act two because the rookie shields stop: every ship took two
hits in act one and takes one from sector 3. The rookie arrives at
sector 4 with 1 ship in 25 of 76 runs (19 of them end there, 76 %),
with 2 in 27 (15 end, 56 %), with 3 in 21 (11 end, 52 %).

The skill ladder shows why this reads as a wall to a learning player
(rookie shields on, act two's opening ends over reach; where failed
runs end):

| Lapse | Clears | Opening ends | Sector 2 ends | Sector 4 ends | Failed runs ending in act two's opening |
|---|---|---|---|---|---|
| 0.6 | 3 | 62 % | 82 | 45 | 63 of 197 (32 %) |
| 0.5 | 12 | 58 % | 58 | 56 | 77 of 188 (41 %) |
| 0.4 | 31 | 51 % | 42 | 55 | 79 of 169 (47 %) |
| 0.3 | 50 | 47 % | 21 | 51 | 84 of 150 (56 %) |
| 0.2 | 92 | 29 % | 7 | 33 | 56 of 108 (52 %) |

From lapse 0.5 to 0.2 about half of all failed runs end in that one
fight, and from lapse 0.4 to 0.2 sector 4 is the commonest end sector: a
plateau, where getting better shows mainly as more clears, not as runs
that end deeper. That is the experience the critic's human check 2
fears.

**Why no aid is proposed.** Rookie shields through act two's opening
(round ten, table 3) left the rookie at 64 % in sector 4. A top-up to
3 ships at act two moved it to 49 % but raised greedy wins 58 -> 76. A
shield for a fight started on the last ship moved the rookie 1 point
and greedy wins +11. Ships the bot cannot earn do not reach it, and
ships everyone gets make the game easier for everyone first.

### 2.4 The rule proposed: the first extra ship at 60 000 (decision 1 A)

The arcade answer to an attrition clock is a ship in reach of an
average game, earned by score (principle 9: extra lives at milestones,
lives for skill). Today's 80 000 sits past where most runs end. At
60 000:

- the ladder becomes 60 000, 180 000, 420 000, 900 000, 1 860 000, 3 780
  000 (gaps still doubling from 60 000: `EXTRA_SHIP_FIRST << n`), so
  late laps keep their economy (W8: no run at the cap, lap 3 reached
  by the same 32 greedy runs, winners' median 13.5 -> 12.5 min);
- lap 1 ships earned over 200 runs: greedy 89 -> 103, safe 25 -> 55;
- act two's opening: greedy ends 36 -> 31 %, rookie 0.4 51 -> 46 %,
  rookie 0.6 62 -> 56 %; lap 1 wins +4, +5, +6 (200 seeds) and +4, +9,
  +9 (400), inside W1's band and far under round seven's;
- the critic's sector 4 row moves 59 -> 57 % (W4 stays unmet).

It is one constant, not a new rule, and it pays the pilot who scores
(chains, QUICK kills) before the clock runs out, which is the game's
risk and reward. The `NEXT SHIP 60000` label already shows the goal on
the HUD.

| Constant or code | Old | New | Why |
|---|---|---|---|
| `EXTRA_SHIP_FIRST` | 80 000 | 60 000 | first ship before act two's attrition point; 50 000 (decision 1 B) gives greedy +7 wins at 200 seeds, past W1's band |
| `EXTRA_SHIP_FIRST`'s doc comment | 80 000, 240 000, 560 000, 1 200 000, 2 480 000 | 60 000, 180 000, 420 000, 900 000, 1 860 000 | the ladder |
| `check_extra_life`, `MAX_LIVES`, `FULL_STOCK_POINTS` | | unchanged | |

**Banners and sounds.** None change. `ExtraLife` sounds earlier in more
runs; the `NEXT SHIP` label shows 60000 at the start.

### 2.5 The HOUND (critic's human check 4): no remaining issue in the probes

HOUND held all run against the FAN held all run, 200 seeds, at
65094b0: greedy median 68 450 against 65 350 (1.05), safe 79 850
against 78 400 (1.02), wins 54 / 45 / 51 against 56 / 58 / 54. These
are round ten's as-built rows exactly. Nothing for this round; human
check 4 stays as the critic wrote it.

## 3. Work split

One build part (if decision 1 is A or B), then docs, QA and the critic.
Every cargo, checks.sh, probe or screenshot run is wrapped in
`flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`.
Each worktree has its own `target/`. Waits are on a file or a PID,
never `pgrep -f` or `pkill -f`. Only part D edits this plan,
`plans/claude/skyfire.md` and the README.

| Part | Agent | Owns (only these files) | Items | Lines |
|---|---|---|---|---|
| A, core | `game-rust-dev` | `crates/skyfire-core/**` | `EXTRA_SHIP_FIRST` and its doc (2.4); the ship ladder tests in `tests/qa.rs` (`ship_mark`'s doc, the explicit 80 000 / 240 000 ... sequence, the 80 000 soak score); in `probe_metrics` a line of ships lost a fight by lap 1 sector and for act two's opening (section 2.3's table); if decision 2 is B, `Route::new`'s depths 1 and 2 and the shop fallback | about 10, plus about 40 of tests |
| G, game | A's agent | `games/skyfire/src/main.rs` (module doc only) | "a spare at 80 000 points" -> 60 000 | 1 |
| D, docs | A's agent, after A | `README.md`, `plans/claude/skyfire.md`, this plan, `plans/claude/skyfire-round11.summary.md` | the ladder in the rules section, round eleven's section | about 20 |
| T, QA | `game-tester` | tests only, for bugs found | after D: the first ship at 60 000 exactly once; a full stock at 60 000 pays `FULL_STOCK_POINTS`; the `NEXT SHIP` label at 7 digits in both layouts; a soak (every run still ends) | report |
| C, critic | `game-critic` | `plans/claude/reviews/` | re-critique against 65094b0, same seeds, section 1's rows plus the critic's own | review |

The ui-expert's work (critique problems 2 to 5) is independent; no
file is shared (the `NEXT SHIP` label's text is the core's number, not
a string).

### Interfaces

None new. `EXTRA_SHIP_FIRST` stays `pub const` and
`Field::next_ship_at` is unchanged.

### Branch and merge

`skyfire-round11` from master (after the critique's PR #119 and the
ui-expert's branch, if they merge first; no shared files). One PR.
Merge only when the user asks (`rustgame-ship`).

### Cut lines

None needed: one constant. If decision 1 is C and decision 2 is A,
the round ships docs and the probe line only.

## 4. Verification

1. **Checks.** `rustgame-checks` in full on the branch, quoted in the
   PR.
2. **Probes.** A re-runs section 7, table 1 at 200 and 400 seeds on the
   real code (normal; rookie 0.6 and 0.4) and `probe_metrics`' late-lap
   lines. Rows must match within 6 wins or runs at 200 seeds; if not, A
   says why before D.
3. **Tests that fail today.**
   - `the_first_ship_comes_at_60_000` (the ladder 60 000, 180 000, 420
     000, 900 000, 1 860 000; replaces the explicit 80 000 sequence in
     `tests/qa.rs`);
   - `a_run_scoring_60_000_in_sector_2_holds_four_ships` (a scripted
     score reaching the mark in lap 1 grants exactly one ship).
   Kept green: `every_run_ends` style soaks in `tests/qa.rs`, the
   `NEXT SHIP` width test in `games/skyfire/src/game/tests.rs`
   (`NEXT SHIP 2480000` -> the widest mark now shown, `3780000`, the
   same width).
4. **Screenshots.** None needed beyond T's check of the `NEXT SHIP`
   label; nothing else draws differently.
5. **T's QA pass** and **C's re-critique** on `skyfire-round11`.

## 5. Open decisions for the user

Three decisions. Everything else in section 2 is diagnosis and follows
the plan unless the user says otherwise.

**Taken (2026-12-07, the user):** decision 1 A (`EXTRA_SHIP_FIRST`
60 000), decision 2 A (keep the route), decision 3 A (judge by act
two's first fight and the skill ladder; no newcomer aid; a human
newcomer check decides).

### Decision 1: the first extra ship

Round ten's other rules, 200 seeds [400]. Opening is act two's
opening fight, ends over reach.

| Option | Rule | Wins greedy / safe / aiming | Greedy opening; s4 ends | Rookie 0.6 opening; s4; clears | Rookie 0.4 opening; clears |
|---|---|---|---|---|---|
| **A. 60 000** | 2.4 | 62 / 54 / 57 [122 / 114 / 117] | 31 %; 29 % [33 %; 28 %] | 56 %; 57 %; 4 [56 %; 58 %; 7] | 46 %; 31 [45 %; 57] |
| B. 50 000 | the same, sooner | 65 / 58 / 62 | 28 %; 25 % | 55 %; 54 %; 4 | 44 %; 32 |
| C. 40 000 | sooner still | 71 / 65 / 61 | 26 %; 22 % | 55 %; 54 %; 5 | |
| D. Keep 80 000 | | 58 / 49 / 51 [118 / 105 / 108] | 36 %; 31 % [36 %; 30 %] | 62 %; 59 %; 3 [61 %; 61 %; 5] | 51 %; 31 [51 %; 58] |

**Recommendation: A.** It is the only lever probed that lowers act two's
opening for every pilot on the ladder while staying inside the "within
6 [12] wins" band, it costs one constant, and it pays the scoring
pilot, so it rewards the risk the game asks for. B and C push the
practised bots past the band (greedy +7 and +13 at 200 seeds) for
little more newcomer gain. D is honest too: the wall is a skill gate
the user chose, and the human check decides (decision 3).

### Decision 2: the route's rhythm around act two's opening

Round ten's other rules, 200 seeds [400].

| Option | Rule | Wins greedy / safe / aiming | Pile of ends | Rookie 0.6: s3; s4; opening |
|---|---|---|---|---|
| **A. Keep** | sector 3 a fight or a dock, sector 4 two fights | 58 / 49 / 51 [118 / 105 / 108] | sector 4 | 25 %; 59 %; 62 % |
| B. Swap depths 1 and 2 | sector 3 two fights (act two always opens there, eased), sector 4 a fight or a dock (the breather after it) | 51 / 57 / 57 [110 / 120 / 117] | sector 3 | 60 %; 24 %; 60 % |
| C. Sector 4 always offers a patrol | depth 2's pair always holds PATROL (pilot who takes it, probed) | 50 / 43 / 65 | sector 4 | 26 %; 64 %; 63 % |

**Recommendation: A.** B gives act two a cleaner rhythm (one opening,
always eased, then a dock to breathe) and moves the critic's number
from sector 4 back to sector 3, but it is the same wall in a new place
(the rookie's opening 62 -> 60 %), it costs the greedy bot 8 wins at
400 seeds, and it changes every route the players know. C gives the
cautious pilot an always-easy card, but the bots that take it are not
helped (the patrol's fight kills as often as the hard one's for these
pilots, section 2.2) and safe wins fall. With decision 1 A, B was
probed too: 57 / 64 / 62 wins, rookie opening 54 %, clears 3.

### Decision 3: how the newcomer is judged from here

| Option | What changes | Cost |
|---|---|---|
| **A. Judge by act two's opening and the ladder; keep round eight's decision 7** | the per-sector row W4 is reported but no longer a target; W2, W3 and the ladder (section 2.3) are; human check 2 (the critic's) decides whether a person-shaped aid comes next round | none |
| B. A shield on the last ship at each act two fight | universal rule: a lap 1 fight from sector 3 started on the last ship starts shielded | greedy wins +11 at 200 seeds; rookie sector 4 59 -> 57 %, clears 3 |
| C. Reopen decision 7: rookie shields through act two's opening | the round ten probe | rookie sector 4 64 %, clears 2 (no gain) |

**Recommendation: A.** The probes have now shown, from two rounds and
three angles (danger, content, ships), that the lapse 0.6 bot is below
NORMAL's floor by the user's design and that its hit rate is set by
its lapses, not by the game's threats. A person learns; the bot does
not. The fair test is a person's five runs (human check 1 below). B is
an aid in all but name and makes the game easier for the practised
bots first; C buys nothing measurable.

## 6. Human checks

| Check | Bears on | If yes | If no |
|---|---|---|---|
| 1. A newcomer, two CADET laps, then five NORMAL runs (the critic's check 2). Where does each run end? Does any run end deeper than the one before? | decisions 1 and 3 | runs move deeper, or the player wants another go after an act two loss: done | runs end in act two's opening and the player quits: next round, a person-shaped aid there (decision 3 B, or a new one), shown to the user first |
| 2. With decision 1 A: an experienced player's NORMAL run. Does the first ship come during act one or act two's opening, and does it feel earned? | decision 1 | earned, and the `NEXT SHIP` goal pulls play: done | it comes without notice: a short EXTRA SHIP banner check with the ui-expert |
| 3. With decision 2 B only: does the dock after act two's opening read as a breather? | decision 2 | done | keep A |
| 4. The HOUND from the QUICK line and from the bottom (the critic's check 4) | none this round | the line scores more: done | round ten's `HOUND_SEEK_LOW` lever (20, or 23 to 24) |

## 7. Probe evidence

**The probe.** A scratch copy of `crates/skyfire-core` at 65094b0 as a
standalone crate (`skyfire-probe11`, its own `Cargo.toml` and target
directory, nothing committed). It adds, for the probe only: a source on
each bullet (enemy kind, elite, boss attack, mine, spite) and its
firing step; a hit log in `hit_ship` (lap, sector, cause, ship lost,
boss leg, node, danger, the killer's age); in the bots, each run's
arrival at every sector (ships, shield, bombs, power, node, gun level)
and whether the bot's last replan lapsed at each hit; a test
`probe_causes` printing all of it. Knobs read from the environment:
`K_SPITE4`, `K_TRIM4`, `K_ACT2_2` (levels off act two's second fight),
`K_XFIRST`, `K_NOGUN4`, `K_ELITE4`, `K_HARD4`, `K_D2_PATROL`, `K_REFIT`
(ships at least this many at sector 3), `K_BUD4`, `K_SWAP12`,
`K_LASTSHIELD`, `K_ACT2_S4`, and for the bots `K_PICK` (1 a dock over a
fight and the easier fight, 2 the patrol when two fights are offered,
3 a fight over a dock and the harder fight). The diff is
`r11/probe-r11.patch` in the session scratchpad
(`/tmp/claude-1001/-home-nelson-repos-personal-rustgame/21089a3d-7371-4ebb-9510-99ea3fc5668b/scratchpad/`),
logs under `r11/logs/`, the runner `r11/run.sh`. With every knob at its
default it reproduces round ten's as-built rows (greedy 58, safe 49,
aiming 51 wins; [118, 105, 108]; rookie 0.6 sector 4 45 / 76 and 3
clears; rookie 0.4 31 clears; HOUND and FAN medians of section 2.5).

**Table 1, the recommended pick** (decision 1 A), 200 seeds [400].

| Row | Round 10 (now) | Planned |
|---|---|---|
| Greedy run ends by lap 1 sector (1 to 8); wins | 9, 55, 21, 36, 4, 8, 0, 9; 58 | 9, 55, 17, 34, 4, 12, 0, 7; 62 |
| Safe run ends; wins | 0, 6, 16, 34, 26, 41, 0, 28; 49 | 0, 6, 16, 33, 17, 41, 0, 33; 54 |
| Aiming run ends; wins | 12, 60, 19, 23, 5, 20, 0, 10; 51 | 12, 60, 16, 25, 4, 19, 0, 7; 57 |
| Rookie 0.6 run ends; clears | 16, 82, 26, 45, 11, 12, 0, 5; 3 | 16, 82, 23, 45, 10, 15, 0, 5; 4 |
| Rookie 0.4 run ends; clears | 2, 42, 36, 55, 9, 17, 0, 8; 31 | 2, 42, 32, 56, 10, 17, 0, 10; 31 |
| Act two's 1st / 2nd / 3rd fight, ends / reach: greedy | 49 / 136, 14 / 87, 5 / 60 | 42 / 136, 15 / 94, 9 / 64 |
| the same: rookie 0.6 | 63 / 102, 19 / 39, 12 / 18 | 57 / 102, 23 / 45, 12 / 20 |
| 400 seeds: wins G / S / A; rookie 0.6 opening, clears; rookie 0.4 opening, clears | 118 / 105 / 108; 117 / 192, 5; 152 / 298, 58 | 122 / 114 / 117; 107 / 192, 7; 134 / 298, 57 |
| Lap 1 ships earned (200 runs): greedy; safe | 89; 25 | 103; 55 |
| Late laps: greedy runs ending in lap 1..8; winners' median minutes | 142, 26, 12, 12, 6, 0, 1, 1; 13.5 | 138, 30, 11, 13, 6, 0, 1, 1; 12.5 |

**Table 2, every lever probed** (round ten's other rules, 200 seeds).
Wins; greedy act two's opening ends / reach; rookie 0.6 sector 4 ends /
reach, opening ends / reach, clears.

| Lever | G / S / A wins | Greedy opening | Rookie s4 | Rookie opening | Rookie clears |
|---|---|---|---|---|---|
| none (round ten) | 58 / 49 / 51 | 49 / 136 | 45 / 76 (59 %) | 63 / 102 | 3 |
| bots always dock in sector 3, easier fights (`K_PICK` 1) | 49 / 48 / 58 | 52 / 140 | 70 / 112 (62 %) | 70 / 112 | 1 |
| bots take the patrol when offered (`K_PICK` 2) | 54 / 47 / 66 | 51 / 140 | 48 / 83 (58 %) | 66 / 112 | 3 |
| bots always fight, harder card (`K_PICK` 3) | 41 / 52 / 44 | 41 / 108 | 12 / 28 (43 %) | 56 / 84 | 2 |
| sector 4 always offers a patrol | 59 / 49 / 49 | 49 / 136 | 45 / 76 (59 %) | 63 / 102 | 4 |
| the same, bots take it (2 C) | 50 / 43 / 65 | 54 / 140 | 53 / 83 (64 %) | 71 / 112 | 5 |
| no spite in sector 4 | 59 / 52 / 55 | 49 / 136 | 45 / 76 (59 %) | 62 / 102 | 2 |
| no gunner elites in sector 4 | 57 / 53 / 54 | 48 / 136 | 46 / 76 (61 %) | 65 / 102 | 4 |
| no elites in sector 4 | 57 / 45 / 54 | 52 / 136 | 46 / 76 (61 %) | 65 / 102 | 2 |
| hard and nest at the plain base in sector 4 | 54 / 58 / 56 | 54 / 136 | 43 / 76 (57 %) | 61 / 102 | 4 |
| sector 4 a level less | 54 / 52 / 59 | 47 / 136 | 42 / 76 (55 %) | 61 / 102 | 6 |
| act two's second fight a level less | 54 / 53 / 62 | 49 / 136 | 44 / 76 (58 %) | 63 / 102 | 3 |
| act two's opening a level less again when in sector 4 | 59 / 48 / 56 | 47 / 136 | 43 / 76 (57 %) | 61 / 102 | 6 |
| sector 4 budget 24 | 57 / 55 / 53 | 50 / 136 | 44 / 76 (58 %) | 60 / 102 | 5 |
| swap route depths 1 and 2 (2 B) | 51 / 57 / 57 | 54 / 134 | 10 / 41 (24 %) | 61 / 102 | 3 |
| a shield on the last ship at act two fights (3 B) | 69 / 53 / 58 | 40 / 136 | 44 / 77 (57 %) | 61 / 102 | 3 |
| ships topped up to 2 at sector 3 | 65 / 50 / 56 | 41 / 136 | 40 / 78 (51 %) | 56 / 102 | 4 |
| ships topped up to 3 at sector 3 | 76 / 57 / 73 | 26 / 136 | 41 / 83 (49 %) | 48 / 102 | 5 |
| first extra ship at 40 000 | 71 / 65 / 61 | 36 / 136 | 45 / 83 (54 %) | 59 / 107 | 5 |
| first extra ship at 50 000 (1 B) | 65 / 58 / 62 | 38 / 136 | 43 / 79 (54 %) | 56 / 102 | 4 |
| **first extra ship at 60 000 (1 A)** | 62 / 54 / 57 | 42 / 136 | 45 / 79 (57 %) | 57 / 102 | 4 |
| 60 000 and the swap | 57 / 64 / 62 | 43 / 134 | 14 / 47 (30 %) | 55 / 102 | 3 |

At 400 seeds: round ten 118 / 105 / 108, the swap 110 / 120 / 117,
60 000 122 / 114 / 117 (section 1).

**Table 3, arrival at sector 4** (lap 1, 200 seeds): runs arriving with
1, 2, 3, 4 ships, and how many of each end there.

| Pilot | Arrive 1 / 2 / 3 / 4 | End there |
|---|---|---|
| Greedy | 38 / 36 / 32 / 9 | 21 / 12 / 3 / 0 |
| Safe | 24 / 42 / 112 / 0 | 16 / 11 / 7 / 0 |
| Aiming | 26 / 39 / 35 / 9 | 12 / 9 / 2 / 0 |
| Rookie 0.6 | 25 / 27 / 21 / 3 | 19 / 15 / 11 / 0 |
| Rookie 0.4 | 31 / 41 / 39 / 9 | 24 / 21 / 9 / 1 |

## 8. Not now

- **Content changes in sector 4** (no spite, no gunners, no elites,
  plain base for hard and nest, a smaller budget, a level off): probed
  (table 2); none moves the newcomer, and each removes a lesson
  (sector 4 is where spite fire is taught).
- **A ship or a shield handed out at act two** (top-up, last-ship
  shield): probed; the practised bots gain far more than the newcomer.
  Round eight's decision 7 stands unless the user picks decision 3 B.
- **A continue** (keep flying after the last ship with the score
  reset): the classic arcade answer to a newcomer wall, but it is an
  aid and a new screen; only if human check 1 shows players quitting.
- **A permanent cause breakdown in the core** (bullet sources, the
  killer's age): the probe needed fields on `Bullet` and `Field`; worth
  it only if QA wants to pin "no ship lost to a bullet under 20 steps
  old" as a test. The probe patch is the starting point.
- **Bots that learn** (lapse falling run after run, as `probe_careers`
  could do): would answer "does a learning pilot plateau" directly; a
  QA tool, not a rule.

## 9. As built

Branch `skyfire-round11-core` (to merge into `skyfire-round11`), on
the plan's commit 4015b51.

- `EXTRA_SHIP_FIRST` 80 000 -> 60 000, its doc comment giving the new
  ladder and why. `check_extra_life`, `MAX_LIVES` and
  `FULL_STOCK_POINTS` are unchanged.
- Tests: `tests/qa.rs` gains `the_first_ship_comes_at_60_000` (the
  ladder 60 000 to 3 780 000, replacing the explicit 80 000 sequence)
  and `a_run_scoring_60_000_in_sector_2_holds_four_ships`;
  `ship_mark`'s doc and `ships_come_at_doubling_marks_until_the_score_tops_out`
  follow the new ladder (16 ships before the marks pass `u32::MAX`,
  the last at 3 932 100 000; was 15). In `tests.rs`,
  `each_extra_ship_costs_more_than_the_last` and
  `a_big_score_jump_grants_one_ship_a_step` use the new marks. The
  `80_000` in `every_step_of_a_soak_keeps_the_invariants` is a step
  count, not a score, and stays.
- `probe_metrics` prints `<bot> ships lost a fight, lap 1:`: each lap 1
  fight sector's ships lost over the runs reaching it, then act two's
  opening and second fight. With the constant at 80 000 it reproduces
  section 2.3's table (greedy 1.00, 0.82, 0.74, 0.56; rookie 0.2
  0.20, 0.58, 0.81, 0.69; rookie 0.6 1.18, 0.98, 1.36, 1.51).
- `games/skyfire/src/main.rs`'s module doc says 60 000. The `NEXT
  SHIP 2480000` width test in `games/skyfire/src/game/tests.rs` is
  left as it is: 2 480 000 is no longer a mark, but it has seven
  digits like 3 780 000, the widest now shown, so the width it checks
  is the same (the game crate is the ui-expert's this round).
  `the_pause_box_and_game_over_say_when_the_next_ship_comes` in that
  file fails: at a score of 250 000 it expects `NEXT SHIP 560000`,
  and the line now reads `NEXT SHIP 420000`. The fix is that one
  literal; it is left to whoever merges with the ui-expert's work.
- Docs: README (the ladder), `plans/claude/skyfire.md` (the Ships rule
  and a round eleven section).

**Measured on the real code** (`probe_metrics`, `SKYFIRE_PROBE_SEEDS`
200 and 400; rookie rows with `SKYFIRE_PROBE_LAUNCH_SHIELD=1` and
`SKYFIRE_PROBE_LAPSE` 0.6 or 0.4), against section 1's planned column.
Every row equals the planned one.

| # | Measure | Planned | Built, 200 seeds | Built, 400 seeds |
|---|---|---|---|---|
| W1 | Lap 1 wins greedy; safe; aiming | 62; 54; 57 [122; 114; 117] | 62; 54; 57 | 122; 114; 117 |
| W2 | Rookie 0.6: act two's opening, ends / reach | 57 / 102 (56 %) [107 / 192] | 57 / 102 (56 %) | 107 / 192 (56 %) |
| W3 | Rookie 0.4: act two's opening, ends / reach | 72 / 156 (46 %) [134 / 298] | 72 / 156 (46 %) | 134 / 298 (45 %) |
| W4 | Rookie 0.6: sector 4 ends / reach | 45 / 79 (57 %) | 45 / 79 (57 %): not met, as planned | |
| W5 | Rookie 0.6 clears; rookie 0.4 clears | 4; 31 [7; 57] | 4; 31 | 7; 57 |
| W6 | Greedy: act two's opening; sector 4 | 42 / 136 (31 %); 34 / 119 (29 %) | 42 / 136 (31 %); 34 / 119 (29 %) | |
| W8 | Greedy runs at the cap; winners' median minutes; lap 3 reached | 0; 12.5; 32 | 0; 12.5; 32 | |
| | Lap 1 ships earned, greedy; safe | 103; 55 | 103; 55 | |
| | Greedy runs ending in lap 1..8 | 138, 30, 11, 13, 6, 0, 1, 1 | the same | |

Run ends by lap 1 sector (1 to 8), 200 seeds, equal to table 1's
planned column: greedy 9, 55, 17, 34, 4, 12, 0, 7; safe 0, 6, 16, 33,
17, 41, 0, 33; aiming 12, 60, 16, 25, 4, 19, 0, 7; rookie 0.6 16, 82,
23, 45, 10, 15, 0, 5; rookie 0.4 2, 42, 32, 56, 10, 17, 0, 10. W7 and
W9 read threats and the HOUND, which no rule here touches.

Ships lost a fight (the new line, 200 seeds; lap 1 sector 1, sector
2, act two's opening, its second fight):

| Pilot | 80 000 (round ten) | 60 000 (built) |
|---|---|---|
| Greedy | 1.00, 0.82, 0.74, 0.56 | 1.00, 0.82, 0.79, 0.56 |
| Rookie 0.2 | 0.20, 0.58, 0.81, 0.69 | 0.20, 0.58, 0.83, 0.72 |
| Rookie 0.6 | 1.18, 0.98, 1.36, 1.51 | 1.18, 0.98, 1.65, 1.44 |
| Rookie 0.4 | | 0.64, 0.87, 1.28, 1.07 |

The rate in act two's opening rises with the earlier ship because it
counts ships lost, and a run that brings a fourth ship there has one
more to lose; what falls is the share of runs that end there (W2, W3,
W6).
