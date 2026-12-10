# Skyfire round 16: the wall, the long boss and the way back in

A plan, not a build. It answers the round 16 critique
(`plans/claude/reviews/skyfire-critique-round16.md`, verdict "Not
yet") with the eight improvements the user picked from it and from the
research brief (`plans/claude/research/skyfire-improvements.md`).

It builds what `plans/claude/skyfire-endless-design.md` already
designed and decided: fractures (2.9), the damage cap (2.7), the gate
save (2.10), wardens (3.1), tints (3.5), the rookie taper and records
round 10. It changes those designs only where a probe below says they
would fail, and each such change is marked **changed** with its
reason. The art bar is `plans/claude/ui/skyfire-hibit-look.md`. Code
as of master `ea5ed33`.

**How the numbers were made.**
- Every figure marked *measured* comes from a throwaway copy of
  `skyfire-core` in the scratch folder. It carries env-gated
  prototypes of the rules below and runs the existing bots and probes
  (`probe_zones`, `probe_bosses`, `probe_careers`) at
  `SKYFIRE_PROBE_SEEDS=200`, with three extra printouts: reach to zone
  16, hits and ships lost a minute by zone, and the NO-HIT and timeout
  counts.
- The repo was not changed.
- The baseline reproduces the critique's figures exactly: greedy runs
  reaching zones 1 to 8 are 200, 94, 73, 67, 65, 65, 65, 65, and 63
  pass zone 10.

**The candidate** is the measured set this plan proposes:
- fractures from gate 4 (CROWDED, HEAVY SKY, SECOND WIND, THIN HULL),
  one taken at every DIVE, each multiplying the score by 1.5;
- the damage cap at 30 s (24 s in zones 1 and 2);
- three timed phases;
- wardens at 0.6 HP and 10 s on the fight legs.

## 1. Goals and metrics

Each goal is a number a probe or a real test checks.
- "Greedy" is the greedy bot at lapse 0.2 on the left card. It takes
  the first boon, dives always and takes the first fracture card.
- Seeds are 1 to 200.
- Round 14's noise figure stands: a loot reshuffle moves medians up to
  23 %, so targets are bands.
- The probes go in `crates/skyfire-core/src/tests/round16.rs` (section
  6).

Final state after phase 6 (section 6.7). "Baseline" is master before
the round (section 6.1, or the critique where 6.1 has no row); "final"
is the phase 6 branch at `SKYFIRE_PROBE_SEEDS=200` unless it says
1 000.

| # | Goal | Metric | Baseline | Final | Target | Met | Check |
|---|---|---|---|---|---|---|---|
| G1 | Long runs end | greedy runs past zone 10 / past zone 14 / at the hour cap | 63 / 58 / 49 | 19 / 3 / 0 (1 000 seeds: 88 / 7 / 1) | at most 30 / 10 / 0 | yes | `probe_wall` |
| G2 | Dodging THIN HULL delays the end, does not avoid it | the avoiding bot (`SKYFIRE_PROBE_FRACTURE=avoid`): past zone 14 | 58 | 13 (past zone 10: 51; cap 0) | at most 40 | yes | `probe_wall` |
| G3 | No new early wall | greedy runs reaching zone 2 / zone 4 | 94 / 67 | 97 / 70 | at least 85 / 60 | yes | `probe_wall` |
| G4 | Danger rises with depth | greedy ships lost a minute: zones 9-12 over zones 4-6 | 0.14 / 0.09 = 1.5 | 0.65 / 0.24 = 2.7 | at least 2.5 | yes | `probe_wall` |
| G5 | Zone bosses last long enough to read | plain zone boss time to kill, median, zones 1-10, safe, greedy and aiming; p90 | greedy 9.2 s zone 1, 7.5 s zone 6 | greedy 21.0-23.9 s, aiming 20.9-23.9 s, safe 24.1-27.5 s; p90 at most 37.1 s (GILT champions: median 36.5-36.7 s, p90 44.7 s) | median 20 to 40 s; p90 at most 50 s | yes | `probe_bosses_r16` |
| G6 | Wardens stay short | warden time to kill, median, zones 1-10 | (leg bosses 5-13 s) | greedy 7.2-10.2 s, aiming 7.3-10.2 s, safe 8.0-12.3 s | 7 to 14 s | yes | `probe_bosses_r16` |
| G7 | Phases are fought, not skipped by the clock | zone boss phases that time out, all bots | (no phases) | 78 of 5 592 (1.4 %): safe 4.2 %, greedy, aiming and lapsing 0 | under 5 % | yes | `probe_bosses_r16` |
| G8 | NO-HIT is a prize, not a given | zone boss phases with no hit and no bomb, all bots | (no phases) | 86 to 88 % (lapsing 67 %) | set after human check 1 | bot-blind | `probe_bosses_r16` |
| G9 | A zone is a phone session | zone length median, zones 1-10, greedy / safe | 2.48-2.69 / 2.67-3.51 min | 2.94-3.04 / 3.04-3.46 min (aiming 2.96-3.04) | 3.0 to 4.0 min | near: greedy zones 1-3 at 3.00-3.04, zones 4-10 2 to 4 s short | `probe_wall` |
| G10 | Risk pays | greedy mean score, fracture every gate over DIVE CLEAN every gate | - | 28 201 990 / 4 461 361 = 6.3 | at least 1.5 | yes | `probe_wall` |
| G11 | BANK stays a real choice | greedy, banked median score (rung rule) over the median of runs that dived on from FIRST LIGHT | 0.32 (6.1, medians) | 0.96 (21 banked); 1 000 seeds 0.73 (107 banked); paired with the same seed's DIVE run 0.85 | 0.7 to 1.3, on medians | yes (greedy) | `probe_wall`, `SKYFIRE_PROBE_GATE=rung`, `SKYFIRE_PROBE_CSV` |
| G12 | Run 2 is not worse than run 1 | learning pilot (0.6 to 0.3): runs 2, 3, 4 median score over run 1's | 67, 68, 59 % | 103, 121, 109 % | each at least 90 % | yes | `probe_careers_r16` |
| G13 | Help tapers | learning pilots still helped at run 8 | 0 (help stops by run 5) | 156 of 200 | under 160 | yes | `probe_careers_r16` |
| G14 | Fewer, bigger bosses | full bosses a zone entered (wardens apart) | 3.0 | 0.78 to 0.81, none outside leg D | exactly 1 a zone flown | yes | `probe_bosses_r16` |
| G15 | Late runs meet something new | greedy runs reaching zone 6 that met a STACKER and a WALLER | 0 | 64 of 64 (safe 63 of 63, aiming 73 of 73) | at least 95 % | yes | `probe_wall` |
| G16 | No whole-hull flash | held fire on a zone 6 boss: frames with over 25 % of hull pixels in flash inks; flash onsets a part a second | hull white for the whole fight | 0; at most 3 (`PART_FLASH_GAP` 20) | 0; at most 3 | yes | real test (game, phase 2) |
| G17 | Key moments are heard on a phone | `gate`, `bank`, `dive`, `fracture`, `warning`: energy above 500 Hz / below 120 Hz; RMS | DIVE borrows `pick`: 75 % below 120 Hz, -17.3 dB | each at least 60 % / at most 5 %, at least -16 dBFS | at least 60 % / at most 5 %; at least -16 dBFS | yes (by test; human check 5 for the ear) | real test (`sounds.rs`, phase 1) |
| G18 | A run survives a closed tab | save, reload, continue gives the same next zone (map, pods, bosses) as not reloading | no save | `a_resumed_gate_flies_the_same_next_zone` | always | yes | real test (core, phase 3) |

- **Escapes** (decision 4): zone bosses escaping, 28 of 2 022 (1.4 %);
  safe 4.3 %, greedy, aiming and lapsing 0. Target under 5 %: met.

- **G11 is heavy-tailed.** Means over 20 to 43 banked runs swing
  with one huge run, so from phase 1 the probe also prints medians,
  and G11 is judged on them.
- **Near misses kept as targets.** Greedy zones ran 10 s short of G9;
  phase 6 lengthened leg D (`BOSS_LEG_STEPS` 1 200 -> 1 800) and left
  them 0 to 4 s short (6.7).
- **Bot-blind goal.** G8 cannot be judged with bots: they dodge boss
  patterns far better than people.
- **Cut.** The research's "hits a minute rising" metric is replaced by
  ships lost (G4): hits rose only 1.4 times (0.78 to 1.09), because
  most hits land on shields.

## 2. The features

Each subsection gives the rule, its constants (old, new, why) and what
the probe said. Names in `CAPS` are constants in `skyfire-core` unless
it says otherwise.

### 2.1 Fractures: the wall the pilot buys (pick 1)

**Rule.**
- **The gate's third step.** From gate `FRACTURE_GATE` 4 (OUTER DARK)
  on, choosing DIVE opens a third step at the gate: two fracture
  cards.
- **What a fracture is.** One run-wide rule, permanent, with ranks I
  to III. Taking one raises the depth multiplier (+0.25, as every DIVE
  did before) and adds its own pay (decision 3).
- **Before gate 4.** Every DIVE raises the multiplier, as today.
- **DIVE CLEAN.** Whether a third choice, diving with no fracture and
  no rise, is offered, and how often, is decision 2. Measured below:
  unlimited clean dives defeat both the wall and the risk.

The four fractures are design 2.9's own, with ranks added
(**changed**: the design had no ranks, and four fractures alone run
out at gate 7):

| Fracture | Rank I | Each further rank | Max | Alone (measured) |
|---|---|---|---|---|
| CROWDED | +2 enemies on every column, sweep and vee arm (on top of `late_extra`) | +2 | III | barely any (bots dodge it) |
| HEAVY SKY | ship speed and drag x0.9 (2.5 -> 2.25 px a step); +1 bomb held | x0.9 again (1.82 at III); +1 bomb | III | barely any |
| SECOND WIND | an elite shot down further than `SAFE_FIRE_DISTANCE` fires a ring of 6 bullets at 0.8 of the leg's bullet speed | +2 bullets | III | barely any |
| THIN HULL | no shields at all: no drops, refits, SHIELD REFIT boon, help or DEFLECTOR RIM shield | - | I | **the wall** |

**Offer and floors.**
- **Offer**: two cards drawn from the fractures not at their top rank,
  seeded by `FRACTURE_SALT`, the seed and the gate. One card when only
  one is left. When all are maxed (from gate 13 at the earliest), DIVE
  needs no card.
- **HEAVY SKY floor**: never under `HEAVY_SPEED_MIN` 1.75 px a step.
  It applies after the items' clamp (`items::SPEED_MIN` 2.0).
- **SECOND WIND floor**: a ring counts toward `BULLETS_READABLE` 48
  and never fires within `SAFE_FIRE_DISTANCE` of the ship.
- **Heat** (endless decision 6, which waited for fractures): heat n
  starts the run with n fractures at rank I, drawn from the seed,
  never THIN HULL. Heat stops adding danger (`HEAT_STEP` 1 -> 0).

**Why THIN HULL and not DRY DOCKS** (the research's fourth). DRY DOCKS
(no shops) is an economy rule, not a danger. Measured with fractures
from gate 4, greedy, the first card always taken, no cap:

| Fracture set and strength | Past zone 10 | Past zone 14 | At the hour cap |
|---|---|---|---|
| none (today) | 63 | 58 | 49 |
| the research's four: CROWDED, HEAVY SKY, SECOND WIND, DRY DOCKS (+2, x0.9, 6) | 60 | 51 | 26 |
| the same, stronger (+4, x0.85, 10) | 53 | 34 | 17 |
| CROWDED, HEAVY SKY, SECOND WIND, THIN HULL | 27 | 4 | 0 |
| CROWDED, SECOND WIND, THIN HULL, bullets +10 % a rank | 26 | 11 | 2 |
| CROWDED, HEAVY SKY, SECOND WIND, THIN HULL; a bot that dodges THIN HULL | 57 | 29 | 0 |

- **Shields decide.** The bots take about one hit a minute at any
  depth, and a strong ship holds shields from drops, gate refits and
  DEFLECTOR RIM. Only a rule that takes the shields ends runs.
- **People differ.** The dodge fractures still matter to people, who
  are not perfect dodgers (human check 2).

**DIVE CLEAN and the pay** (candidate, multiplier gated as the user
asked):

| Greedy policy from gate 4 | Pay a fracture | Past zone 10 / 14 / hour cap | Mean score |
|---|---|---|---|
| a fracture every gate | +0.25 (additive) | 13 / 1 / 0 | 3 295 904 |
| clean, fracture, clean, ... | +0.25 | 35 / 8 / 4 | 4 177 130 |
| DIVE CLEAN every gate | - | 60 / 49 / 36 | 4 915 335 |
| a fracture every gate | x1.5 a fracture (design 2.5) | 21 / 3 / 0 | 31 586 751 |
| clean, fracture, clean, ... | x1.5 | 36 / 11 / 4 | 18 168 554 |
| DIVE CLEAN every gate | - | 60 / 49 / 36 | 4 915 335 |
| a fracture every gate, dodging THIN HULL | x1.5 | 57 / 21 / 1 | 192 352 920 |

- **Additive pay fails.** With +0.25, a pilot who always dives clean
  flies the hour and scores 1.5 times more than one who takes the
  risk. The wall would then stop nobody who reads the numbers, and the
  risk would not pay (G10).
- **Compounding pays.** With the design's x1.5 a fracture, a pilot
  who takes one at every gate scores 6.4 times the clean diver, and
  every run still ends before the hour cap (G10).
- **Past zone 10 with compounding.** 21 runs against 13 with additive
  pay. Bigger scores reach the extra-ship marks sooner (doubling gaps
  from 60 000), which is fair: a ship bought by risk.
- **Clean dives still defeat the wall.** Unlimited, they fly the hour
  in 36 runs of 200. One in a row still leaves 4 at the cap (decision
  2).
- **Dodging THIN HULL is a real strategy.** It is the best score in
  the table and still walled: past zone 14, 21 runs. Choosing the
  lesser evil is the point of two cards. People will not dodge the
  dodge fractures as well as the bot does.

**Constants.**

| Constant | Old | New | Why |
|---|---|---|---|
| `FRACTURE_GATE` | - | 4 | user's pick (**changed** from the design's 6) |
| depth +0.25 on DIVE from gate 4 | always | with a fracture only | user's pick; design 2.9 |
| `FRACTURE_MUL` | - | x1.5 a fracture rank, compounding (decision 3) | design 2.5; additive pay measured too weak |
| `FRACTURE_RANKS` | - | CROWDED 3, HEAVY SKY 3, SECOND WIND 3, THIN HULL 1 | ten takes, to gate 13 |
| `CROWDED_EXTRA` | - | 2 a rank | probed 2 and 4: both mild |
| `HEAVY_SPEED_MUL` | - | 0.9 a rank | probed 0.9 and 0.85: both mild |
| `HEAVY_SPEED_MIN` | - | 1.75 px a step | 0.7 of `SHIP_SPEED` |
| `WIND_RING` | - | 6, +2 a rank | probed 6 and 10: both mild |
| `HEAT_STEP` | 1 | 0 | heat is fractures now |
| `BANK_POINTS` | 5 000 | 30 000 (phase 6) | G11: at 5 000 banking beat diving on in 7 of 107 paired greedy runs; at 30 000 in 47 (6.7) |
| bank bonus multiplier | none | the current depth and fracture multiplier (`Field::deep`) | **changed**: with compounding, the flat bonus (mean 161 538) was under 1 % of a banked score (mean 18.7 M) |

**Score size.** Compounding reaches x1.5^10 (about x58) at ten
fractures. `Field::deep` already saturates at `u32::MAX`, and the
probe's deepest runs stay under it. Every score addition must
saturate (`score.saturating_add`), and a test pins a 10-fracture zone
14 run under `u32::MAX`.

### 2.2 The long boss: a cap, timed phases, NO-HIT and a part flash (pick 2)

**Damage cap** (design 2.7, retuned):
- **Budget.** Each boss holds an armour budget that refills at
  `max_hp / ARMOR_MIN_STEPS` a step, up to `ARMOR_WINDOW` steps'
  worth. This is a token bucket, so no hit history is kept.
- **Spend.** A hit spends the budget first. The rest of the hit deals
  `ARMOR_FLOOR`, never 0.
- **Bombs** count toward the cap (design). Damage past a phase line is
  lost (the design's phase guard).
- **Shown.** A capped hit sets `Boss::armoured`, which the art shows
  as grey sparks and the armour ring (design 3.6).

**Phases** (new, from the research's timed phases):
- **Three lines.** A zone boss has 3 phases at its HP thirds. These
  are the lines where the hi-bit art already breaks a part and cracks
  a plate (`damage()`, `games/skyfire/src/game/draw/boss.rs`).
- **One attack a phase.** Phase k fires attack k of
  `BossKind::attacks(zone)`. A first form, with two attacks,
  alternates both in phase 3. This replaces the 5 s rotation
  (`ATTACK_STEPS`) for zone bosses. So the MK II third attack, which
  the critique says most pilots never see, is a phase that cannot be
  skipped.
- **The clock.** A phase has `PHASE_STEPS` (15 s). One not cleared by
  then sheds to its line, with no bonus (decision 4). The last phase
  has no clock; `FINAL_OVERLOAD` stays the stall guard.
- **Phase break.** When a line is crossed, every enemy bullet clears,
  the boss holds fire for `PHASE_BREAK_STEPS` 45, and the plate names
  the next attack (`PHASE 2: STREAM`).
- **NO-HIT.** A phase cleared by damage, with no hit on the ship
  (shield hits count) and no bomb, pays `PHASE_BONUS` times the depth
  multiplier, popped at the boss. A warden's single phase pays
  `WARDEN_NO_HIT`.
- **The time bonus goes.** Under a cap every kill takes about the same
  time, so it would pay for nothing.

**Wardens on fight legs** (design 3.1, pick 6): legs A, B and C end
with a warden, not a full boss.
- A warden is a hull with one part: one attack, one phase, no trait.
- Its HP is `WARDEN_HP_SHARE` of `boss_hp(d)`, and its own cap is
  `WARDEN_ARMOR_STEPS`.
- It escapes at `WARDEN_TIMEOUT`, with one pod and no points, as an
  escaped leg boss does today.
- It leaves 2 pods: 3 on HARD, rare on a NEST, as today.

Only leg D has the full zone boss.

| Constant | Old | New | Why |
|---|---|---|---|
| `ARMOR_WINDOW` | - (design 180) | 180 steps | design 2.7 |
| `ARMOR_MIN_STEPS` | - (design 720, 12 s) | 1 800 (30 s); `ARMOR_MIN_EARLY` 1 440 (24 s) in zones 1 and 2, **changed** to 1 560 (26 s) in phase 6 (6.7) | **changed**: measured DPS is three times the design's guess; 24 s gave 16-20 s fights (the floor adds), 30 s gives 21-27 s; 20 s early gave greedy 17.6 s in zone 1 |
| `ARMOR_FLOOR` | - | 10 % | design 2.7 |
| `PHASES` | - | 3 (zone boss), 1 (warden) | the art's damage thirds |
| `PHASE_STEPS` | - | 900 (15 s) | at 30 s a phase takes at least 10 s; timeouts measured 1.1 % |
| `PHASE_BREAK_STEPS` | - | 45 | a breath between attacks; under the 60-step respawn |
| `PHASE_BONUS` | - | 2 000, 3 000, 5 000 | 10 000 a clean zone boss, twice the old best time bonus |
| `WARDEN_NO_HIT` | - | 1 000 | |
| `BOSS_TIME_POINTS` | 5 000 | removed | the cap makes kill time uniform |
| `ATTACK_STEPS` | 300 | 300 (wardens only) | phases drive zone bosses |
| `WARDEN_HP_SHARE` | - | 0.6 of `boss_hp(d)` (48 to 144 hits); **changed** to 0.5 in phase 4 (6.5) | measured 7-10 s; their own narrower hulls (phase 4) made 0.6 miss G13 |
| `WARDEN_ARMOR_STEPS` | - | 600 (10 s) | G6 |
| `WARDEN_TIMEOUT` | `BOSS_TIMEOUT` 3 000 | 1 500 (25 s) | a warden is short |
| pods | 2 or 3 | zone boss 3 (one q2+), warden 2 | design 2.8 item 5 |

**Measured** (greedy unless named):

| Configuration | Reach zone 2 / 4 | Past zone 10 / 14 / hour cap | Zone boss time to kill, median, zones 1, 3, 6 | Zone length median |
|---|---|---|---|---|
| today | 94 / 67 | 63 / 58 / 49 | 10.2, 7.7, 6.3 s (round 15) | 2.50-2.68 min |
| cap 24 s on every boss, phases | 66 / 36 | 28 / 20 / 10 | 20.1, 19.0, 16.5 s (all bosses) | 3.0-3.2 min |
| cap 30 s on every boss, phases, fractures | 54 / 29 | 1 / 0 / 0 | 23.2, 22.7, 23.1 s | - |
| wardens; cap 20 s in zones 1-2, else 30 s; phases; fractures | 112 / 73 | 19 / 1 / 0 | 17.6, 22.8, 22.3 s | 2.77-2.89 min |
| **candidate**: the same with 24 s in zones 1-2 | 110 / 72 | 13 / 1 / 0 (21 / 3 / 0 with x1.5 pay) | 20.2, 22.9, 21.5 s (safe 23.8, 26.5, 24.8) | 2.80-2.86 min |

- **Why wardens ship with the cap.** With the cap on every boss, a
  zone 1 run meets three 20 s bosses before its gate. Greedy runs
  reaching zone 2 fell from 94 to 66 (cap 24 s), and to 54 with 30 s
  and fractures. With wardens they rise to 110.
- **The cap's share.** It takes 63 % of all damage dealt; the floor
  keeps every hit felt.

**Hit flash** (pick 2; art):
- **Today.** Any hit inks the whole hull `FLASHED` for `FLASH_STEPS`
  4, so held fire flashes it 10 to 16 times a second or keeps it
  white.
- **Where the hit landed.** The core reports it (`Boss::struck`, an
  offset from the hull centre).
- **Part flash.** The game flashes only the part on the nearest
  socket, for 2 steps, at most once every `PART_FLASH_GAP` 20 steps a
  part (3 a second, under WCAG 2.3.1's three flashes).
- **Rim.** A hit on no part lights the hull's keyline rim (GLASS step
  5, 2 steps, same limit), never its fill.
- **Armour.** Capped hits show grey sparks at the hit and the armour
  ring.
- `FLASH_STEPS` stays 4 for small enemies.

### 2.3 Newcomer help that grows and tapers (pick 3)

**Rule.** The pilot's help level `H` (0 to `HELP_MAX` 3) is the number
of ships that launch shielded in zone 1, the first ship included.
- **Grows.** A NORMAL run that ends before zone 1's leg D raises it by
  1, up to 3.
- **Tapers.** A run that reaches leg D lowers it by 1.
- **Start.** A new pilot starts at `HELP_START` 3.
- **Untouched.** CADET, assisted and SEEDED runs leave `H` alone.

This replaces the rookie shields (`launch_shield`,
`LAUNCH_SHIELD_UNTIL` 2, `ROOKIE_GRADUATE` 3). Those shielded every
ship in leg A until one run reached leg 3, then stopped at once:
sector-1 deaths went 13, 65, 77, 79 over runs 1 to 4. The endless
design's taper (no single run removes all help) is kept; the trigger
is **changed** from "reached gate 1 twice" to the measured rule.

| Constant | Old | New | Why |
|---|---|---|---|
| `LAUNCH_SHIELD_UNTIL` | 2 (leg A only) | removed | help covers zone 1 |
| `ROOKIE_GRADUATE` | 3 (help stops at once) | removed | `H` tapers one a run |
| `HELP_START` | - | 3 | measured: 2 nearly tripled run 1's leg-1 losses (13 -> 36) |
| `HELP_MAX` | - | 3 | the starting stock |
| `HELP_TAPER_LEG` | - | 4 (zone 1's leg D) | measured below |

Measured (`probe_careers`, learning pilot at lapse 0.6 to 0.3, 200
pilots, runs to FIRST LIGHT):

| Rule | Run 1 median | Runs 2 / 3 / 4 of run 1 | Leg-1 ends, runs 1-4 | Still helped at run 8 |
|---|---|---|---|---|
| today (rookie until leg 3) | 35 200 | 67 / 68 / 59 % | 13, 65, 77, 79 | 0 |
| today, gear danger off | 35 200 | 67 / 66 / 59 % | 13, 66, 78, 79 | 0 |
| H from 2, taper at gate 1 | 33 200 | 120 / 159 / 153 % | 36, 24, 18, 14 | 188 |
| H from 3, taper at leg C | 44 950 | 85 / 93 / 77 % | 13, 24, 20, 30 | 84 |
| **H from 3, taper at leg D** | 44 950 | **93 / 105 / 95 %** | 13, 22, 16, 23 | 146 |
| H from 3, taper at gate 1 | 44 950 | 98 / 121 / 112 % | 13, 20, 14, 13 | 184 |

- **Gear danger is not the cause.** With it off, runs 2 to 4 do not
  move. This settles the research's open inference.
- **Why leg D.** It is the one rule that meets G12 and still weans a
  quarter of pilots by run 8, while the bot's lapse is still 0.3. The
  gate-1 rule almost never lets go.
- **Records.** A run with `H > 0` at launch is not bare (the bare best
  keeps its round 13 meaning). The hangar shows `SHIELDED START 2`
  where it says ROOKIE today.

### 2.4 Sounds, the depth HUD and the README (pick 4)

**Sounds** (`games/skyfire/src/sounds.rs`, `rustgame-sound`). Every one
is new, short and made for a phone speaker: fundamentals at 500 Hz or
above, a fifth or octave on top, no sub-bass (G17).

| Name | When | Shape |
|---|---|---|
| `gate` | `Sound::Gate`, arrival (silent today) | three rising square notes, 0.45 s, +1 semitone a gate, capped at an octave (the research's pitch ladder) |
| `bank` | `Sound::Bank` (borrows `life` today) | a major arpeggio up, then a triangle chime, 0.6 s |
| `dive` | `Sound::Dive` (borrows `pick` today) | a falling pulse sweep, 1 400 to 500 Hz, with a noise tail, 0.35 s |
| `fracture` | `Sound::Fracture` (new) | a noise crack, then a falling minor second at 880 and 831 Hz, 0.3 s |
| `warning` | `Sound::BossWarning` (retuned) | a two-tone siren at 988 and 740 Hz, four cycles, 0.8 s |
| `phase` | `Sound::PhaseBreak` (new) | a short rising sting, 0.2 s |
| `nohit` | `Sound::NoHit` (new) | a bright four-note arpeggio, 0.3 s |
| `armour` | `Sound::Armour` (new) | a dull tick, at most 6 a second, volume 0.1 |
| `warden` | `Sound::WardenWarning` (new) | half the boss siren, 0.4 s |
| `tell` | `Sound::Tell` (new) | a two-note rising chirp, 0.15 s, as a bay or the core opens (the critique's silent tells) |
| `synergy` | `Sound::Synergy` (new, phase 5) | two item chimes a fifth apart, 0.35 s |

- `Sound::Boon` keeps `item`.
- The gate stinger may wait for the next beat of the song if the music
  engine exposes the beat. Otherwise it plays at once; the music track
  decides.

**Depth HUD** (ui-expert):
- **During play.** Upright and in landscape, the HUD shows `Z5-C` and
  the multiplier (`X2.75`) at scale 2. Today upright shows no zone,
  and the multiplier is about 10.7 CSS px in the SCORE title.
- **Fractures.** A row of fracture sigils with rank pips, at most 4.
- **Goal gradient.** The gate and game over add a line such as `2
  GATES TO OUTER DARK`.
- **DIVE card.** It names the next zone's boss (`BOSS: LANCER II`).
  From gate 4 it shows the multiplier with and without a fracture.

**README** (`README.md`, lead): the Skyfire entry and its Controls
line are rewritten for the endless run:
- zones of four legs, the lane map, wardens, the zone boss with phases
  and NO-HIT;
- gates, boons, BANK and DIVE, rungs, fractures, the depth multiplier;
- the gate save and resume, help and assist.

The lap words go. The rewrite lands in phase 6, when the rules are
final.

### 2.5 Gate save and resume (pick 5)

As designed (endless 2.10, decision 5), unchanged:
- **Write.** At each gate's arrival the run saves under
  `skyfire.run.r10`.
- **In flight.** On DIVE the save is marked in flight, with the boon
  and fracture applied.
- **Resume.** The title offers `RESUME ZONE 5`. An in-flight resume
  costs one ship (`RESUME ZONE 5 -1 SHIP`); with one ship left it
  resumes at the gate, boon used.
- **Delete.** Death or BANK deletes the save.
- **SEEDED and DAILY** runs save the same way; a SEEDED run still
  records nothing.
- **Rebuild.** The zone is rebuilt from the seed. Pools reset each
  zone (round 15), so the save holds the items held, not the pools.

Added here:
- The chain does not survive a save; the gate tallies it.
- A new run while a save exists asks `DROP SAVED RUN?`, with SURE? on
  a second press, as END RUN does.

### 2.6 Bigger bosses, shown ahead (pick 6)

- **The legs.** Wardens on fight legs and one zone boss on leg D:
  rules in 2.2. Full bosses fall from 3.3 a zone to 1: about 21 an
  hour at 2.8 minutes a zone, against 75.
- **Shown ahead.** The gate's DIVE card names the next zone's boss,
  from `Map::new(seed, zone + 1).boss`, with its form (`II` from zone
  3) and a champion mark if its beacon will be offered (2.7). The lane
  map already shows this zone's boss at its top.
- **Warden art.** Two small hulls with one socket each:
  - SKIFF: 40 x 20, a chin socket;
  - PICKET: 32 x 28, a crown socket.

  They carry today's part art: TURRET for FAN or STREAM, VENT for
  RING, BAY for darts. Until they are drawn (phase 4), a warden draws
  as its kind's hull with one socket fitted and the rest capped.

| Warden attacks by zone | 1-2 | 3-4 | 5 on |
|---|---|---|---|
| pool (seeded per leg) | FAN, STREAM | + RING, SWEEP | + darts |

### 2.7 More late variety (pick 7)

**New kinds.** Each is taught alone, then tested, then twisted, and
each comes from the endless design's pattern grammar (3.2):

| Kind | First | Test | Twist | Rule | Fairness |
|---|---|---|---|---|---|
| STACKER (16 x 16, 3 hits) | zone 4 leg A, alone | zone 5, with columns | zone 7, led by an elite | dives to y 60; its nose glows for `STACK_LEAD` 40 steps; fires one aimed stack of 3 bullets on one line at 1.6, 2.0 and 2.4 px a step; climbs away | aimed once a stack, never re-aimed; never within `SAFE_FIRE_DISTANCE` |
| WALLER (32 x 16, 12 hits, plated) | zone 6 leg A, alone | zone 7, with hunters | zone 8, two staggered | crosses high; every `WALL_GAP_STEPS` 150 it drops a row of bullets across the field with one gap of `WALL_GAP` 28 px | the gap is 24 px or more, never at a wall, at most 40 px from the last; a dotted marker shows it `WALL_LEAD` 45 steps ahead |
| REGROUP (behaviour) | zone 8 | - | - | a sweeper wave not wiped re-forms at the top and sweeps once more | cut first if phase 5 runs long |

Both kinds get the existing dodgeable-autopilot tests at danger 0 and
10.

**The boss challenge beacon** (research 8):
- **The node.** `Node::Beacon` is a fight node on leg C, from zone 3:
  at most one a zone, never the only node on leg C. **Changed** in
  phase 4 (6.5): never the only node a leg B lane leads to either, so
  it is always a choice.
- **Opting in.** Flying it lights the beacon, and the zone boss comes
  as a champion with one tint drawn from the seed (design 3.5, three
  of its five):
  - EMBER: attacks +1 danger level;
  - QUICK: attack gaps -20 %, never below the tables' floors;
  - GILT: x1.5 HP, with its cap scaled too, so about 1.5 times longer.
- **Reward.** +1 pod (always q2+), boss scrap x2, NO-HIT bonuses x2.
  Bullets keep the enemy-bullet colours whatever the tint.
- **Art.** A hull ramp swap; the EMBER, GILT and QUICK ramps already
  exist in `pixel::ramp`.

**Named synergies** (research 9). Six pairs, each changing a rule, not
a number:
- **On the pod card**: `SYNERGY: SKEWER` when taking it would form
  one.
- **When it forms**: a banner and the `synergy` sound.
- **On the HUD**: a sigil.

| Name | Pair | Rule |
|---|---|---|
| SKEWER | RAY + NEEDLE ROUNDS | RAY bolts pierce 2 more |
| PACK | HOUND + SEEKER CHIP | HOUND darts may home on the boss at any time |
| HALO | FAN + WING PODS | wing shots fan out, +-0.2 rad |
| FORK STORM | SHATTER SHELLS + ARC EMITTER | shards arc too |
| WILDFIRE | THERMITE TIPS + ARC EMITTER | arcs set targets burning |
| BACKLASH | REACTIVE PLATING + PHASE SHUNT | the pulse on a hit is twice as wide |

A synergy adds no gear danger of its own. Under the cap it cannot take
a boss below its band, so it is safe to be strong.

### 2.8 Assist options (pick 8)

**Rule.** Two SETUP rows, apart from CADET and allowed with it:
- **GAME SPEED**: 100, 90, 80 or 70 %. It scales the enemy world
  through `Pace::rate`, as CADET does, so the ship and controls keep
  full speed (decision 5).
- **EXTRA SHIELD**: on or off. One free shield each zone, given at the
  first leg start where the ship has none. THIN HULL does not block
  it: the player set it.

An assisted run is marked with an `ASSIST 80%` tag on the HUD, pause
and game over. It keeps its own records (decision 6, section 3) and
does not change `H`.

| Constant | Old | New | Why |
|---|---|---|---|
| `ASSIST_SPEEDS` | - | 100, 90, 80, 70 % | the user's band; CADET's 75 % sits inside it |
| `ASSIST_SHIELDS` | - | 1 a zone | the research's "one extra shield a zone" |

## 3. Records and save format

The rules change scores and run lengths:
- bosses last three times longer;
- the time bonus becomes NO-HIT;
- fractures gate and multiply the score;
- heat becomes fractures.

So this round is **rules round 10**, as the endless design planned
(its section 4).

**Keys** (all text, as today):

| Key | Status | Content |
|---|---|---|
| `skyfire.best.r10`, `skyfire.splits.r10` | new | NORMAL best and splits; heats as `.h1` to `.h3` |
| `skyfire.best.cadet.r10`, `skyfire.splits.cadet.r10` | new | CADET |
| `skyfire.best.assist.r10` | new | assisted runs (decision 6) |
| `skyfire.daily.r10` | new | DAILY |
| `skyfire.depth.r10` | new | the deepest NORMAL zone and leg, as `7-3` |
| `skyfire.run.r10` | new | the gate save (below) |
| `.r9` keys | read only | shown as `R9` in the LOG |
| `.r8` keys | kept, no longer shown | |
| `skyfire.seed`, `skyfire.music` | unchanged | |

**Progress** (`skyfire.progress`):
- `RULES` goes from 9 to 10, so the title says `NEW RULES` once.
- New fields: `help` (`H`, 0 to 3) and `depth` (zone x 4 + leg).
- Conversions on load (the endless design's): `sector` and `normal`
  become depths with `zone = ceil(sector / 4)`.
- `help` on load: a save with `normal` at or past 3 (the old
  `ROOKIE_GRADUATE`) loads with `help=0`, any other with `help=3`.
- The hangar ladder appends its new parts after `Part::Rack`.

**Run save** (`skyfire.run.r10`): one line of `key=value;` pairs,
version first. Unknown keys are ignored; a bad line is dropped (no
resume).

```
v=1;seed=1234567;mode=n;heat=0;daily=0;code=0;gate=5;flight=1;
score=812300;lives=2;bombs=3;shield=0;earned=3;next=420000;
gun=R;level=1;active=decoy;charge=40;items=fusion.coolant.needle;
scrap=27;fr=C2H0W1T1;dives=6;help=0;assist=100.0;splits=...
```

- `fr` holds each fracture's rank (CROWDED II, HEAVY SKY none, SECOND
  WIND I, THIN HULL); `dives` counts the fractured dives that raised
  the depth.
- `RunSave` lives in the core (`save.rs`, `to_text`, `parse`). The
  game writes the key and adds `splits`.
- `RUN_SAVE_VERSION` is 1. A save of another version is dropped, with
  a one-line notice on the title.

## 4. Build order

The research's order holds: the wall and the cap before new boss
content. One change: wardens ship with the cap, because the cap alone
made zone 1 a wall (2.2). Wardens use the old hulls until phase 4.

Each phase ends with:
- its probes at 200 seeds;
- `rustgame-checks`;
- a `game-tester` pass;
- screenshots in both layouts.

The integration branch is `skyfire-round16`. Tracks branch from it
and merge back at each phase's end. Master gets it when the user asks.

| Phase | Slice | Size | Tracks | Playable result | Done when |
|---|---|---|---|---|---|
| 0 | Seams and the contract: the file moves of 5.0, the core API as stubs, empty test files, `probe_wall`, the baseline in this doc | S | lead, A | none | stubs compile; baseline recorded |
| 1 | **The wall**: fractures, their pay and the DIVE rule, heat as fractures, records round 10 keys; the gate's fracture step, the depth HUD, the DIVE card with the next boss; the `gate`, `bank`, `dive`, `fracture` and `warning` sounds; fracture sigils | M | A, B, C, D | deep runs end | G1, G2, G4, G10, G11, G17 |
| 2 | **The long boss**: cap, phases, phase breaks, NO-HIT, the time bonus out; wardens on fight legs (old hulls, one socket); part and rim flash, armour sparks; the phase plate, NO-HIT pop, tally lines; the `phase`, `nohit`, `armour`, `warden` and `tell` sounds | M | A, B, C, D | bosses read; no early wall | G3, G5-G9, G14, G16 |
| 3 | **The way back in**: help level, assist options, gate save and resume, progress migration; RESUME on the title, SETUP rows, ASSIST tag, SHIELDED START | M | A, B | phone sessions; runs 2-4 | G12, G13, G18 |
| 4 | **Bosses dressed**: SKIFF and PICKET hulls, champion tints, the beacon node, map icon and champion plate | M | A, D, B | the beacon | G6 rechecked; tints read in screenshots |
| 5 | **Late variety**: STACKER, WALLER, REGROUP; six synergies with card, banner and sigil; the `synergy` sound | L | A, D, B, C | zones 4-8 meet new things | G15; dodgeable tests |
| 6 | **Finish**: a tuning pass on every target (G9 first), the README, screenshots, a critique, the summary | S | lead | release | the goals table met or each miss explained |

## 5. Work tracks and file ownership

Four agents work at once, each in its own git worktree off
`skyfire-round16`.
- Every cargo command runs through the shared lock (`flock
  target/.round4-build.lock`).
- No two worktrees share a `CARGO_TARGET_DIR`.
- Each file has one owner. Anyone else asks the owner through the
  interfaces in 5.2.

### 5.0 Phase 0 seams (lead, before the tracks start)

These moves give every track its own files:
1. `sound_name` moves from `game.rs` to `sounds.rs` (track C).
2. The gate's state and input move from `game.rs` to a new
   `game/gate.rs` (track B): `gate_cursor`, `boon_at`, `at_gate`,
   `gate_armed`, `take_boon`, `gate_choose`, `gate_key` and the gate
   tap.
3. Enemy art choice moves from `draw.rs` to a new `game/draw/cast.rs`
   (track D): the kind-to-art table near line 856, and `draw_enemy`.
4. New empty modules are declared once, so no track edits a `mod`
   list:
   - core: `fracture.rs`, `save.rs`, `help.rs`, `synergy.rs`,
     `tests/round16.rs`, `tests/round16_rules.rs`;
   - game: `game/tests/round16_rules.rs`, `round16_ui.rs`,
     `round16_sound.rs`, `round16_art.rs`;
   - art: `sprites/hibit_late.rs`, `sprites/hibit_marks.rs`.
5. `every_sound_the_game_plays_exists_and_is_audible` moves from
   `game/tests.rs` (track B) to `game/tests/round16_sound.rs` (track
   C): every new `Sound` extends its table, and `Sound::Gate` stops
   mapping to `None`.
6. The core API of 5.2 lands as compiling stubs (types, names, empty
   drains), so tracks B, C and D build against it from day one.

**Done in phase 0** (as built):
- Step 2: the methods and constants live in `game/gate.rs`; the
  `gate_cursor` and `boon_at` fields stay declared on `Game` (a struct
  cannot be split across files). `GATE_ARM_STEPS` is re-exported from
  `game` for the tests.
- Step 3: the table keeps its name, `enemy_cast` (5.2's `art_for`);
  `draw_enemy_marks` moved with `draw_enemy`. `draw::enemy_cast` is
  re-exported for the tests.
- Every stub that runs keeps today's play: no card is offered, one
  phase, no cap, nothing saved, help is the rookie shields, assist is
  `Assist::OFF`, the new kinds and the beacon node never come. New
  `Sound`s map to no name (silent) until track C names them.
- Stand-ins until their art lands: STACKER draws as the turret,
  WALLER as the freighter, the beacon node as HARD with the hint
  `CHAMPION`.

### 5.1 Tracks

Game paths are under `games/skyfire/src/`.

| Track | Agent | Owns (alone) | Reads |
|---|---|---|---|
| A, rules | `game-rust-dev`; numbers reviewed by `game-designer` | `crates/skyfire-core/**` except `tests/round16.rs`; `game.rs`, `main.rs`, `game/progress.rs`, `game/medals.rs`, `game/tests/round16_rules.rs` | everything |
| B, screens | `ui-expert` | `game/draw.rs`, `game/draw/map.rs`, `game/draw/scene.rs`, `game/draw/fx.rs`, `game/draw/deck.rs`, `game/draw/wall.rs`, `game/lanes.rs`, `game/gate.rs`, `game/hub.rs`, `game/hangar.rs`, `game/banners.rs`, `game/entry.rs`, `game/tests.rs` (its layout and screenshot tests), `game/tests/round16_ui.rs` | the core API, art functions |
| C, sound | `game-music` | `sounds.rs` (with `sound_name`), `music.rs`, `music/jingles.rs`, `game/cues.rs`, `music/tests.rs`, `game/tests/round16_sound.rs` | `Sound` variants |
| D, art | `gfx-agent` | `sprites/hibit_bosses.rs`, `sprites/hibit_cast.rs`, `sprites/hibit_late.rs`, `sprites/hibit_marks.rs`, `palette.rs`, `palette/*.rs`, `game/draw/boss.rs`, `game/draw/cast.rs`, `game/tests/hibit_bosses.rs`, `game/tests/round16_art.rs` | the core API |
| lead | `game-designer` | `plans/claude/skyfire-round16*.md`, `crates/skyfire-core/src/tests/round16.rs` (probes), `README.md` | everything |
| QA | `game-tester` | additions to `game/tests/qa.rs` and `crates/skyfire-core/src/tests/qa.rs`, one failing test a bug | everything |

### 5.2 Interfaces

All in `skyfire_core` unless named. The phase 0 stubs fix the names;
track A fills them in.

**Fractures** (`fracture.rs`, re-exported):
- `enum Fracture { Crowded, HeavySky, SecondWind, ThinHull }`, with
  `ALL`, `.name()` (at most 11 characters: `CROWDED`, `HEAVY SKY`,
  `SECOND WIND`, `THIN HULL`), `.about(rank)` (at most 20) and
  `.max_rank()`.
- `struct Fractures`, with `.rank(f) -> u8` and `.taken() -> u32`;
  `Field::fractures: Fractures`; `FRACTURE_GATE`.
- `Field::fracture_cards() -> Vec<Fracture>`: the cards on offer
  (empty before gate 4 and away from a gate), from the pure
  `Fracture::offer(seed, gate, &Fractures)`. **Changed** from
  `Gate::fractures`: a field on `Gate` breaks the `Gate { .. }` literal
  in `game/tests/round15_ui.rs`. Also `Fracture::index()`,
  `FRACTURE_SALT` and `FRACTURE_CARDS` (2).
- `Field::dive_with(Option<usize>) -> bool`, with the card's index or
  `None` for a clean dive where decision 2 allows one.
  `Field::dive_clean_open() -> bool` says whether it does.
  `Field::dive()` stays for gates before 4.
- `Field::multiplier_milli() -> u32`: the score multiplier now (depth
  quarters times 1.5 a fracture rank), in thousandths.
  `Field::multiplier_label() -> String` gives `X2.75` or `X17`, and
  `Field::dive_label(fractured: bool) -> String` gives what it becomes,
  for the DIVE card.
- `Sound::Fracture`.

**Bosses and wardens**:
- Phases: `Boss::phase: u8` (1 first), `Boss::phases() -> u8`,
  `Boss::phase_left() -> Option<u32>` (`None` on the last),
  `Boss::phase_attack() -> Attack`, and `Boss::breaking: u32` (steps
  of the phase break left).
- `Attack::name() -> &'static str`: `FAN`, `STREAM`, `RING`, `SWEEP`
  or `DARTS`.
- Hits: `Boss::struck: Option<(i16, i16)>` (this step's last hit, as
  an offset from the centre in px) and `Boss::armoured: u32` (steps
  since a capped hit, `u32::MAX` before any). Added:
  `Boss::capped: u32`, the damage the cap took this fight in tenths,
  for `probe_bosses_r16`'s cap share.
- Kinds: `Boss::warden: Option<Warden>` with `enum Warden { Skiff,
  Picket }` and `.size()`; `Boss::champion: Option<Tint>` with `enum
  Tint { Ember, Quick, Gilt }`.
- `Field::take_phases() -> Vec<PhaseEnd>`, drained each frame like
  `take_wipes`, with `PhaseEnd { phase: u8, timed_out, no_hit, bonus:
  u32, x: f32, y: f32 }`.
- `Tally`: `boss_time` goes; `phases_clean: u8` and `phase_bonus: u32`
  come. Phase 0 adds the two (in `Tally::bonus`) and keeps `boss_time`;
  phase 2 removes it.
- `Field::next_zone_boss() -> (BossKind, &'static str)`: the kind and
  its plate label.
- Sounds: `Sound::PhaseBreak`, `NoHit`, `Armour`, `WardenWarning` and
  `Tell`.

**Help and assist** (`help.rs`):
- `HELP_START`, `HELP_MAX`, `HELP_TAPER_LEG`, and the pure
  `next_help(help: u32, reached_leg: u32, normal: bool) -> u32`
  (`reached_leg` is the run leg, `RunStats::sector`).
- `Field::set_help(ships)`, which replaces `launch_shield`, and
  `Field::helped() -> bool`.
- `struct Assist { speed: u8, shield: bool }`, with `Assist::OFF` (also
  its `Default`), `ASSIST_SPEEDS` and `ASSIST_SHIELDS`.
- `Field::set_assist(Assist)` and `Field::assisted() -> bool`.

**Save** (`save.rs`):
- `struct RunSave` (the fields of section 3), with `.to_text()` and
  `RunSave::parse(&str) -> Option<RunSave>`. Its fields: `seed`,
  `pace` (`mode`), `heat`, `daily`, `seeded` (`code`), `gate`,
  `flight`, `score`, `lives`, `bombs`, `shield`, `earned`, `next`,
  `gun: Family`, `level`, `active: Option<Item>`, `charge`, `items:
  Vec<Item>`, `scrap`, `fractures: Fractures`, `dives`, `help`,
  `assist: Assist`.
- `Field::gate_save() -> Option<RunSave>`: at a gate, not banked.
- `Field::flight_save() -> Option<RunSave>`: after DIVE.
- `Field::resume(&RunSave) -> Field`, with the ship cost applied.
- `RUN_SAVE_VERSION`.

**Variety**:
- `Kind::Stacker` (16 x 16, 3 hits, 300 points) and `Kind::Waller`
  (32 x 16, 12 hits, 800 points, plated), with `Kind::size()`. The
  points are phase 0's pick (2.7 gives none).
- `Field::wall_marks() -> Vec<(f32, u32)>`: each coming wall's gap
  centre and the steps left.
- `Node::Beacon` (named `BEACON`) and `Field::beacon_lit() -> bool`.
- `enum Synergy` (six), with `.name()` (at most 10), `.about()` (at
  most 20) and `.pair() -> (Half, Half)`, `enum Half { Gun(Family),
  Item(Item) }`. **Changed** from `(Item, Item)`: SKEWER, PACK and HALO
  pair a gun family (RAY, HOUND, FAN), not an item.
- `Field::synergies() -> Vec<Synergy>`, and `synergy::forms(gun:
  Family, held: &[Item], offered: Item) -> Option<Synergy>` for the pod
  cards. **Changed** from `items::forms(held, offered)`: it needs the
  gun, and lives beside `Synergy`.
- `Sound::Synergy`.

**Game seams** (owned by A, used by B):
- `Game::resume_offer() -> Option<(u32, bool)>`: the zone, and whether
  resuming costs a ship.
- `Game::resume_run()` and `Game::drop_save()`. **Changed** from
  `Game::resume()`, which already unpauses.
- `Game::assist: Assist`, set from SETUP through `Game::set_assist`.
- `Game::help_level() -> u32` (phase 0: `HELP_MAX` while the rookie
  shields last, else 0).

**Art functions** (owned by D, used by B):
- `draw::boss::draw` takes a `BossLook` that gains `struck`,
  `armoured`, `warden` and `tint`.
- `sprites::hibit_marks`: `fracture_sigil(f, rank)`,
  `synergy_sigil(s)`, `beacon_icon()` and `assist_tag()`.
- `draw::cast::enemy_cast(kind)` (named `art_for` before phase 0)
  covers the new kinds.

**Sound names** (owned by C, used by A's event handling through
`sound_name`): every new `Sound` maps to a name in `sounds()`, and
`every_sound_the_game_plays_exists_and_is_audible` covers them. C's
`round16_sound.rs` adds the phone-band check (G17).

### 5.3 Merge rules

- Track A merges first in each phase. B, C and D rebase on the
  integration branch and merge after.
- Nobody edits another track's files. A missing hook is a one-line
  request to its owner.
- Each track runs `checks.sh -p skyfire-core -p skyfire` before it
  merges. The lead runs the full script at each phase's end.

## 6. Probes (lead)

The probes live in `crates/skyfire-core/src/tests/round16.rs`, all
`#[ignore]`. Run each by hand with `cargo test -p skyfire-core
--release <probe> -- --ignored --nocapture`. The extended probes are
new ones, `probe_bosses_r16` and `probe_careers_r16`; round 15's
`probe_bosses` and the older `probe_careers` stay as they are.
`SKYFIRE_PROBE_PILOT` (`lapsing`, `safe`, `greedy`, `aiming`) runs one
pilot.
- **`probe_wall`**: round 15's `probe_zones` rows, plus:
  - reach to zone 16, and runs at the hour cap;
  - hits and ships lost a minute by zone;
  - mean score;
  - fractures taken by kind;
  - STACKER and WALLER meetings.

  `SKYFIRE_PROBE_FRACTURE` picks the bot's policy: `first` (the
  default), `avoid` (dodge THIN HULL), `alternate` or `clean`.
- **`probe_bosses`** (extended): zone boss and warden rows apart,
  phase timeouts, the capped share of damage, NO-HIT phases and
  champion fights.
- **`probe_careers`** (extended): the help level per run, as in 2.3's
  table.

### 6.1 Phase 0 baseline

Measured on the phase 0 branch (master's rules with the stubs) at
`SKYFIRE_PROBE_SEEDS=200`. The stubs change nothing: the greedy reach
and the rookie career reproduce the critique's figures exactly.

`probe_wall` (gate policy DIVE, fracture policy `first`; no card is
offered yet, so `avoid`, `alternate` and `clean` give the same):

| Pilot | Reaching zones 1-8 | Past zone 10 / 14 / hour cap | Ships lost a minute, zones 9-12 / 4-6 | Zone length median, zones 1-10 (min) | Mean score (median, largest) |
|---|---|---|---|---|---|
| Greedy | 200, 94, 73, 67, 65, 65, 65, 65 | 63 / 58 / 49 | 0.14 / 0.09 = 1.5 | 2.48-2.69 | 14 991 282 (68 150, 62 621 442) |
| Safe | 200, 174, 111, 88, 79, 74, 72, 69 | 60 / 41 / 23 | 0.28 / 0.24 = 1.2 | 2.67-3.51 | 6 478 724 (272 083, 35 078 464) |
| Aiming | 200, 96, 69, 60, 60, 60, 60, 60 | 60 / 56 / 53 | 0.11 / 0.07 = 1.5 | 2.49-2.78 | 14 740 763 (57 700, 61 298 809) |
| Lapsing | 200, 26, 6, 2, 1, 1, 0, 0 | 0 / 0 / 0 | - | 2.53-2.72 | 57 163 (17 000, 2 359 430) |

- **G4** is measured on ships lost a minute of zone time (all legs,
  the run's last zone to its end): 1.5, where section 1's 1.6 came
  from the scratch probe.
- **Largest score** 62.6 M, 1.5 % of `u32::MAX` (section 7's watch).
- **G11** with `SKYFIRE_PROBE_GATE=rung`, greedy: 15 runs bank (mean
  16 234 022, median 16 514 351); the 58 that reach FIRST LIGHT and
  dive on average 41 821 187 (median 52 335 994): banked over dived on
  0.39 by means, 0.32 by medians. Against the DIVE policy's mean
  (14 991 282) the rung policy's (13 377 537) is 0.89.
- **G15**: no STACKER or WALLER flies yet (0 of 65 greedy runs
  reaching zone 6). No fracture is taken.

`probe_bosses_r16` (no wardens, phases or cap yet: phases 0, cap share
0 %, champions 0):

| Pilot | Zone boss time to kill, median (p90), zones 1 / 3 / 6 / 10 | Leg boss median, zones 1 / 6 | Full bosses a zone | Zone bosses escaped |
|---|---|---|---|---|
| Greedy | 9.2 (19.9) / 8.7 (15.4) / 7.5 (10.8) / 7.5 (10.2) s | 10.2 / 5.3 s | 3.01 | 0 of 1 340 |
| Safe | 20.0 (41.0) / 14.6 (32.8) / 10.7 (14.8) / 9.1 (12.4) s | 12.9 / 6.9 s | 3.05 | 0 of 1 260 |
| Aiming | 9.6 (20.1) / 9.1 (14.0) / 7.4 (10.7) / 7.4 (10.2) s | 10.2 / 5.5 s | 2.99 | 0 of 1 301 |

- "Full bosses a zone" counts every non-warden boss over the zones
  entered (the zone a run ends in counts whole), so it reads 3.0 where
  section 1's 3.3 counted zones flown.

`probe_careers_r16` (learning pilot, lapse 0.6 to 0.3, 200 pilots):

| Rule | Run 1 median | Runs 2 / 3 / 4 of run 1 | Leg-1 ends, runs 1-4 | Still helped at run 8 |
|---|---|---|---|---|
| today's rookie shields | 35 200 | 67 / 68 / 59 % | 13, 65, 77, 79 | 0 |
| help level (stub: `next_help` keeps 3, every run is a rookie run) | 35 200 | 98 / 126 / 121 % | 13, 11, 8, 7 | 200 |

The help row only measures the stub (help never tapers); phase 3's
`next_help` replaces it.

### 6.2 Phase 1, track A (the wall)

Measured on `skyfire-r16-p1-a` at `SKYFIRE_PROBE_SEEDS=200`: fractures
from gate 4, no clean dive, x1.5 a rank compounding, the bank bonus at
the multiplier, heat as fractures. There is no cap, no phases and no
wardens yet, so these numbers come from the fractures alone.
`SKYFIRE_PROBE_FRACTURE=clean` and `alternate` use a test-only
counterfactual (`Field::clean_dive`): a dive past the cards with no
fracture and no depth rise.

**Tuned within 2.1's ranges.** At the low ends (CROWDED +2, HEAVY SKY
x0.9, ring 6), greedy ran 34 / 12 / 1 past zone 10 / 14 / the hour
cap, against G1's 30 / 10 / 0. The largest score was 67 % of
`u32::MAX`. At the top of each range the run is walled.

| Constant | Plan | Built | Greedy past 10 / 14 / cap |
|---|---|---|---|
| `CROWDED_EXTRA` | 2 (probed 2, 4) | 4 a rank | 34 / 12 / 1 -> 20 / 7 / 0 |
| `HEAVY_SPEED_MUL` | 0.9 (probed 0.9, 0.85) | 0.85 a rank, floor 1.75 | (same run) |
| `WIND_RING` | 6 (probed 6, 10) | 10, +2 a rank | (same run) |

| Goal | Target | Measured | Met |
|---|---|---|---|
| G1 | greedy past zone 10 / 14 / cap at most 30 / 10 / 0 | 20 / 7 / 0 | yes |
| G2 | avoiding bot past zone 14 at most 40 | 26 (greedy); safe 20, aiming 18 | yes |
| G4 | greedy ships lost a minute, zones 9-12 over 4-6, at least 2.5 | 0.66 / 0.18 = 3.7 (aiming 3.2, safe 2.1) | yes |
| G10 | greedy mean, a fracture every gate over DIVE CLEAN, at least 1.5 | 71 382 774 / 6 404 049 = 11.1 | yes |
| G11 | rung rule, banked over dived on, 0.7 to 1.3 on medians | medians 16 983 168 / 35 685 011 = 0.48; means 1.30 (18 banked, 55 dived) | no (medians) |

- **G11 misses on medians.** Only 18 runs bank. With the plan's
  constants (low ends) the same probe read 0.87 on medians (23 banked).
  The divers that survive the wall score more, but there are fewer of
  them. The bank bonus is still about a tenth of a banked score, even
  at the multiplier. `BANK_POINTS` has no range in the plan, so it was
  left at 5 000. Phase 6 should judge G11 again once the cap and
  wardens are in.
- **Score size (section 7).** The largest greedy score is 1 789 798 451
  (41.7 % of `u32::MAX`). The THIN HULL dodger (`avoid`) reaches
  2 583 847 544 (60.2 %), past the half that section 7 sets as the
  trigger for u64 scores. Every addition saturates, so nothing wraps.
  The lead decides: u64 scores before phase 1 merges, or wait for
  phase 2's cap to shorten those runs.
- **G3** is unchanged (greedy 94 / 73 reach zones 2 and 3; 67 zone 4).
- **G9**: greedy zones 2.49 to 2.69 min (phase 6).

Full rows (`first`, all pilots; reach zones 1-16):

| Pilot | Policy | Reaching zones 1-16 | Past 10 / 14 / cap | Lost a minute 9-12 / 4-6 | Mean (median, largest) |
|---|---|---|---|---|---|
| Greedy | first | 200, 94, 73, 67, 65, 63, 62, 58, 48, 41, 20, 19, 16, 13, 7, 7 | 20 / 7 / 0 | 0.66 / 0.18 = 3.7 | 71 382 774 (68 150, 1 789 798 451) |
| Safe | first | 200, 174, 111, 88, 79, 69, 59, 50, 35, 25, 16, 14, 6, 4, 1, 1 | 16 / 1 / 0 | 0.75 / 0.36 = 2.1 | 19 877 268 (272 083, 1 373 013 257) |
| Aiming | first | 200, 96, 69, 60, 60, 58, 58, 52, 41, 30, 20, 15, 12, 9, 7, 4 | 20 / 7 / 0 | 0.72 / 0.23 = 3.2 | 48 829 375 (57 700, 1 322 360 960) |
| Greedy | avoid | 200, 94, 73, 67, 65, 65, 65, 63, 63, 61, 53, 51, 48, 45, 26, 19 | 53 / 26 / 0 | 0.36 / 0.10 = 3.6 | 191 383 557 (68 150, 2 583 847 544) |
| Greedy | clean | 200, 94, 73, 67, 65, 65, 65, 65, 65, 64, 63, 61, 59, 59, 58, 57 | 63 / 58 / 50 | 0.14 / 0.09 = 1.5 | 6 404 049 (68 150, 24 565 164) |
| Greedy | alternate (low-end constants) | 200, 94, 73, 67, 65, 65, 64, 60, 55, 52, 41, 38, 33, 29, 23, 21 | 41 / 23 / 5 | 0.37 / 0.13 = 2.9 | 38 871 422 |
| Greedy | first, gate rung | 200, 94, 68, 64, 61, 60, 56, 53, 41, 36, 16, 15, 10, 9, 3, 3 | 16 / 3 / 0 | - | 44 420 619 (banked 18, dived 55) |

The lapsing pilot does not move (26 reach zone 2). The `alternate` row
was measured before tuning. With the top-range constants it was not
run again: decision 2 closed clean dives, so it is only a reference.

### 6.3 Phase 2, track A (the long boss)

Measured on `skyfire-r16-p2-a` at `SKYFIRE_PROBE_SEEDS=200`, on top of
phase 1's fractures: the damage cap (24 s in zones 1 and 2, then 30 s),
three timed phases with breaks and NO-HIT, no time bonus, wardens on
the fight legs (old hulls, kind-sized hit box) and the zone boss on
leg D only. Decision 4 as decided: an earlier phase out of time sheds
with no bonus; the last one's boss escapes with no pod and no points,
and the leg still ends at the gate. Every constant is the plan's
(2.2); nothing was retuned.

| Goal | Target | Measured | Met |
|---|---|---|---|
| G1 | greedy past zone 10 / 14 / cap at most 30 / 10 / 0 | 14 / 1 / 0 | yes |
| G2 | avoiding bot past zone 14 at most 40 | 21 (greedy, `avoid`) | yes |
| G3 | greedy reaching zone 2 / 4 at least 85 / 60 | 100 / 62 | yes (zone 4 by 2) |
| G4 | greedy lost a minute 9-12 over 4-6 at least 2.5 | 0.72 / 0.23 = 3.1 (aiming 3.2, safe 1.7; `avoid` 2.6) | yes |
| G5 | zone boss median 20 to 40 s, p90 at most 50 s, zones 1-10 | greedy 19.6-23.8 s, aiming 19.8-24.4 s, safe 23.2-27.0 s; p90 at most 40.2 s (safe, zone 1) | near: greedy zones 1-2 read 19.8 and 19.6 s |
| G6 | warden median 7 to 14 s | greedy 7.8-8.7 s, aiming 7.7-8.6 s, safe 8.1-12.1 s | yes |
| G7 | zone boss phases timed out under 5 %, all bots | 1.7 % of 5 442 (wardens 0.6 % of 4 804); safe zone 2 alone 12.6 % | yes |
| G8 | NO-HIT phases (set after human check 1) | zone bosses 87.5 %, wardens 88.1 % | bot-blind |
| G9 | zone median 3.0 to 4.0 min | greedy 2.80-2.85, aiming 2.81-2.87, safe 2.95-3.47 | no (phase 6) |
| G14 | one full boss a zone | no full boss outside leg D; 0.77 to 0.83 a zone entered (the zone a run ends in counts whole) | yes |
| G16 | no whole-hull flash | core side: `struck` (held while `flash`), `armoured`; the part flash is track D's | track D |
| Escapes | zone bosses escaping under 5 % | 29 of 1 950 (1.5 %): safe 3.8 % (zones 1-3: 5.0, 11.1, 6.8 %), greedy, aiming and lapsing 0 | yes |

- **G5 is a hair short** for greedy and aiming in zones 1 and 2 (19.6
  to 20.0 s). A longer early cap would lift them, but the safe bot
  already times out 12.6 % of its zone 2 phases and escapes 11 % of
  its zone 2 bosses there; the 24 s early cap stays for phase 6 to
  judge with G9.
- **The lapsing pilot** reaches zone 2 in 11 runs of 200 (26 in phase
  1): it meets a 20 s zone boss now. Its zone boss phases never time
  out; it dies in them.
- **Score size (section 7).** The largest greedy score is 826 739 468
  (19.2 % of `u32::MAX`), safe 1 375 940 114 (32.0 %), aiming
  664 315 150 (15.5 %). The THIN HULL dodger (`avoid`) still reaches
  2 284 015 116 (53.2 %, from 60.2 %), past the half that section 7
  sets as the u64 trigger. Every addition saturates.
- **G3** greedy reach zones 1-8: 200, 100, 69, 62, 60, 59, 54, 49
  (phase 1: 200, 94, 73, 67, 65, 63, 62, 58).
- **Cap share**: 55 to 72 % of the damage dealt to greedy's zone
  bosses (the plan's 63 %), 42 to 65 % to wardens.

### 6.4 Phase 3, track A (the way back in)

Measured on `skyfire-r16-p3-a` at `SKYFIRE_PROBE_SEEDS=200`, on top of
phases 1 and 2: the help level (`next_help`, from `HELP_START` 3,
tapering from leg D), assist, the gate save, 64-bit scores (decision 7)
and the CADET cap (decision 8). Nothing of 2.3's constants was retuned.

`probe_careers_r16` (learning pilot, lapse 0.6 to 0.3, 200 pilots):

| Rule | Run 1 median | Runs 2 / 3 / 4 of run 1 | Leg-1 ends, runs 1-4 | Still helped at run 8 |
|---|---|---|---|---|
| the old rookie shields (with phases 1 and 2) | 29 050 | 70 / 75 / 60 % | 15, 70, 83, 82 | 0 |
| **help level, as built** | 34 200 | **102 / 115 / 121 %** | 15, 25, 18, 19 | **155** |

| Goal | Target | Measured | Met |
|---|---|---|---|
| G12 | runs 2, 3, 4 each at least 90 % of run 1 | 102, 115, 121 % (prototype 93, 105, 95 %) | yes |
| G13 | pilots still helped at run 8 under 160 | 155 (prototype 146) | yes, by 5 |
| G18 | save, reload, continue flies the same next zone | `a_resumed_gate_flies_the_same_next_zone` (map, script, pods, bosses, multiplier, danger) | yes (real test) |

- **Help by run** (pilots helped, runs 1-8): 200, 200, 200, 194, 195,
  178, 179, 155. The longer runs of the cap and wardens keep more runs
  ending before leg D than the prototype's, so the taper is slower.
- **Phases 1 and 2 hold.** The probes fly bare (no help, no assist), and
  `probe_wall` and `probe_bosses_r16` reproduce phase 2 exactly: greedy
  past zone 10 / 14 / cap 14 / 1 / 0; greedy reach zones 1-8 200, 100,
  69, 62, 60, 59, 54, 49; zone boss median greedy 19.6-23.8 s, aiming
  19.8-24.4 s, safe 23.2-27.0 s; wardens 7.7-12.1 s; greedy lost a minute
  9-12 over 4-6 3.1.
- **The lapsing pilot** still reaches zone 2 in 11 runs of 200 (the
  probe flies it bare; help is per pilot career, measured above).
- **Score size.** Scores, bests, splits, the tally, the bank bonus and
  the save texts are `u64` (decision 7); the largest probe score (safe,
  1 375 940 114) no longer has a ceiling to watch. Ship marks keep
  doubling past `u32::MAX` (`<< min(40)`), so no ship comes every step.
- **CADET cap** (decision 8): `CADET_ARMOR` 3/5. Zone boss 1 080 steps
  (864 in zones 1-2), warden 360. Under the same strong fire a CADET zone
  3 boss falls in 522 steps against NORMAL's 982, through all three
  phases (`a_cadet_boss_fight_is_three_fifths_as_long`).

**As built** (choices the plan left open):
- **Help.** `Field::set_help(n)` shields ships 1 to n launched in zone
  1; THIN HULL takes it. `Game::help_level()` is `Progress::help` (0 in
  CADET). A run's end moves it through `next_help`, NORMAL only: CADET,
  SEEDED and assisted runs leave it, and so does DAILY. The wings
  (`rookie_days_over`) go to the helped run that takes it to 0.
  `LAUNCH_SHIELD_SECTOR` is now `HELP_TAPER_LEG` (4); old saves migrate
  by `progress::VETERAN_SECTOR` (the old graduation, 3).
- **Assist.** `Field::world_rate()` = pace rate x GAME SPEED, used for
  the world step, the boss beats, the wave clock and the gun plan.
  EXTRA SHIELD: once a zone at the first leg start without one, THIN
  HULL or not. An assisted run keeps `skyfire.best.assist.r10` (and
  `.splits.assist.r10`), lights no medal, win, heat, depth or nearest
  medal, and leaves the help alone. The assist picked is kept in the
  progress (`speed=80;extra=1`), as the scanlines are.
- **Save.** Written at each choosing gate (`gate_save`) and on DIVE
  (`flight_save`) under `skyfire.run.r10`, emptied when the run ends or
  is dropped. The text holds 2.5's fields plus `docks`, `boon`, `card`,
  `claimed`, `combat`, `lost`, `restock` and `rng`, so the zone rebuilds
  exactly. An in-flight resume costs a ship; with one ship left it
  resumes at the gate, the boon used and the dive's card back on offer.
  CADET and DAILY bank themselves at FIRST LIGHT, so they never save;
  SEEDED saves and resumes as SEEDED (still recording nothing).
- **LAUNCH with a save resumes it.** Until track B's `DROP SAVED RUN?`
  lands, LAUNCH (and Enter) on the hangar resume the saved run; a fresh
  run needs `drop_save` first. DAILY and SEEDED launches drop it.

**Phase 3 merge** (tracks A, B and D together):
- The hangar reads the real `Game::resume_offer`: RESUME (LAUNCH's
  place, Space, Enter, P) calls `resume_run`; NEW RUN, FLY TODAY and FLY
  CODE ask `DROP SAVED RUN?` and on SURE? call `drop_save`, then start
  through `begin`, which finds no save and starts once. `begin` still
  resumes a save it is handed and drops one for DAILY and SEEDED, so
  no path starts twice. B's test-only `Hub::fake_save` is gone: the
  tests fly a run to a gate and read its save text back.

### 6.5 Phase 4, track A (bosses dressed)

Measured on `skyfire-r16-p4-a` at `SKYFIRE_PROBE_SEEDS=200`, on top of
phases 1 to 3: wardens hit on their own hulls (`Warden::size()`, SKIFF
40 x 20, PICKET 32 x 28, as 2.6), the beacon on the lane map and the
three champion tints of 2.7. `SKYFIRE_PROBE_BEACON` picks the bots'
beacon policy: `left` (unset; the beacon is any card, so the left-card
bot takes it when it is the left one), `take` or `avoid`.

**As built.**
- **Tints** (`Boss::crown`): EMBER +1 danger on its attacks
  (`EMBER_DANGER`, to `DANGER_MAX`); QUICK gaps x4/5 (`QUICK_GAP`),
  never under `FAN_GAP_FLOOR` or `STREAM_GAP_FLOOR` (ring, sweep and
  dart gaps have no table, so they shorten by a fifth: 64, 96, 192; a
  QUICK sweep's 72 steps still end before the next); GILT x3/2 hit
  points (`GILT_HP`) with its cap, its phase clocks (1 350 steps) and
  its overload guard (`Boss::overload_at`, 5 400) scaled alike, so its
  three phases still end before the guard.
- **Pay**: `CHAMPION_PODS` 1 more pod (4, the first two of quality 2
  or more, laid 50 px apart inside the field), `CHAMPION_PAY` x2 scrap
  (10) and x2 NO-HIT.
- **The tint** comes from the seed and the zone (`Tint::of`, its own
  salt), so the gate can show it a zone ahead.
- **Lit** as the beacon leg starts; out at the gate (`open_gate`) and
  at each new zone. Saves are made only at a gate or in flight from it,
  so no save field is needed and `RUN_SAVE_VERSION` stays 1
  (`the_beacon_needs_no_save_field_it_is_out_at_every_gate`).
- **The beacon fight** is flown at a patrol's danger with a warden's
  two pods; the leg D boss carries the champion.

**Changed** from 2.7 and 2.2, each for a probe:
- **Placement.** "Never the only node on leg C" let the beacon be the
  only node a leg B lane led to: the `avoid` bot still flew it on 41 to
  47 % of offers. The beacon now replaces a patrol or a hard fight of
  leg C (from zone 3) only where every leg B node leading to it leads
  elsewhere too, so it is always a choice (`avoid`: 0 % taken). It
  stands in every zone that has such a node, about 3 in 10 from zone 3
  (19 % with a 0.6 roll on top, judged too rare). It draws from its own
  generator (`BEACON_SALT`), so the rest of the map is unchanged.
- **`WARDEN_HP_SHARE` 3/5 -> 1/2.** On their own narrower hulls the bots
  miss the swaying wardens more. At 3/5 the help taper missed G13 (167
  still helped at run 8, against 155 in phase 3), greedy reach to zone
  2 fell from 100 to 95, and wardens read greedy 7.4-10.4 s, safe 8.0-13.0
  s. At 1/2 all three come back (table below).

| Goal | Target | Phase 3 | Phase 4 (`left`) | Met |
|---|---|---|---|---|
| G1 | greedy past zone 10 / 14 / cap at most 30 / 10 / 0 | 14 / 1 / 0 | 16 / 3 / 0 (`avoid` 17 / 1 / 0, `take` 16 / 1 / 0) | yes |
| G3 | greedy reaching zone 2 / 4 at least 85 / 60 | 100 / 62 | 101 / 68 | yes |
| G4 | greedy lost a minute 9-12 over 4-6 at least 2.5 | 3.1 | 0.74 / 0.23 = 3.2 (aiming 2.8, safe 2.2) | yes |
| G5 | zone boss median 20 to 40 s, p90 at most 50 s | greedy 19.6-23.8 s | greedy 19.6-24.2 s, aiming 19.8-24.0 s, safe 23.1-26.5 s (plain zone bosses; p90 at most 38.1 s) | near, as phase 2 |
| G6 | warden median 7 to 14 s | greedy 7.8-8.7 s, safe 8.1-12.1 s | greedy 7.1-10.2 s, aiming 7.1-10.2 s, safe 7.8-12.3 s | yes |
| G7 | zone boss phases timed out under 5 % | 1.7 % | greedy and aiming 0 %, safe at most 6.2 % in one zone (1.0 % zones 3-10) | yes |
| G9 | zone median 3.0 to 4.0 min | greedy 2.80-2.85 | greedy 2.78-2.85, safe 2.92-3.29 | no (phase 6) |
| G12 | runs 2, 3, 4 at least 90 % of run 1 | 102 / 115 / 121 % | 103 / 121 / 107 % | yes |
| G13 | still helped at run 8 under 160 | 155 | 155 | yes |
| G14 | one full boss a zone | 0.77-0.83 a zone entered | 0.77-0.81 | yes |
| Escapes | zone bosses under 5 % | 1.5 % | 16 of 710 safe (2.3 %), 0 greedy and aiming | yes |

**The beacon and champions** (zone bosses of zones 3 to 10):

| Pilot | Beacon offered / taken (`left`) | Plain median (p90) | EMBER | QUICK | GILT | Champion escapes |
|---|---|---|---|---|---|---|
| Greedy | 92 / 45 (48.9 %) | 23.1 s (25.6) | 23.2 s (27.5) | 24.5 s (26.0) | 33.0 s (37.6) | 0 |
| Aiming | 84 / 42 (50.0 %) | 23.4 s (25.3) | 23.0 s (28.5) | 23.8 s (25.0) | 36.5 s (37.5) | 0 |
| Safe | 83 / 41 (49.4 %) | 25.2 s (29.6) | 24.8 s (29.3) | 25.7 s (29.5) | 38.1 s (42.4) | 0 |

- **GILT** fights last 1.43 to 1.56 times the plain ones (the plan's
  "about 1.5 times"); with `take` its safe p90 reaches 49.2 s, under
  G5's 50 s.
- **EMBER and QUICK** are harder, not longer: their time to kill is the
  plain one's, as the cap sets it. Bots dodge too well to show the
  extra danger (G8's caveat); human check 1 should fly one of each.
- **No champion escaped** and none of their phases timed out, under any
  policy (`take`: 69 to 75 champions a bot in zones 3 to 10).
- **Risk and reward.** Taking every beacon (`take`) costs greedy runs
  little reach (past zone 10: 16, as `left`), and every champion pays
  a q2+ pod more, twice the scrap and twice NO-HIT.
- **Score size.** Largest greedy score 1 795 039 519 (`left`), safe
  392 854 803; 64-bit since phase 3.
- The HUD, pause and game over badges read the run's own assist
  (`Field::assist`), so a resumed run wears its save's; the launch
  banner's `SHIELDED START n` reads `Field::help_ships`, the hangar's
  `Game::help_level`.
- The ASSIST tag is track D's art (`hibit_marks::assist_tag`).
- The hangar's wings goal follows the help level: `WINGS IN n RUNS`,
  `EACH TO SECTOR 4` (`WINGS IN 1 RUN`, `REACH SECTOR 4`), shown while
  NORMAL's help is above 0.
- The LOG lists ASSIST (its best and splits) once an assisted run has
  set a best.

**Merged** (tracks A, B and D on `skyfire-round16`):
- The game reads the beacon from the core (`Field::beacon_lit`); B's
  test switch is gone. The tint is known before the boss spawns
  (`Field::champion_tint`, and `Field::zone_beacon` for an unlit
  beacon on the map), so the HUD mark, the map's marks and the WARNING
  line wear the real tint; `CHAMPION BOSS` (no tint yet) is gone.
- The DIVE card leads its `BOSS` row with the champion mark and the
  tint's name when the next zone offers a beacon (2.6).
- The beacon's route icon is D's mast; a fallen warden or champion
  burns in its own hull and tint (`BossLook::fallen`, `draw_fallen`).
- The map's pay line stays `+1 POD X2 SCRAP`: with `X2 NO-HIT` it is
  25 characters, too wide for the panel at scale 2.

### 6.6 Phase 5, track A (late variety)

Measured on `skyfire-r16-p5-a` at `SKYFIRE_PROBE_SEEDS=200`, on top of
phases 1 to 4 (beacon policy `left`): STACKER, WALLER, REGROUP and the
six synergies of 2.7.

**As built.**
- **STACKER** (`STACKER_SPEED` 2.0 x the stage's speed): dives to
  `STACK_Y` 60, holds; its nose glows `STACK_LEAD` 40 steps
  (`Enemy::stack_lead`); then one stack aimed once, three bullets on one
  line at `STACK_SPEEDS` 1.6, 2.0, 2.4 (times HOT CORE's factor); holds
  `STACK_HOLD` 20 steps and climbs away. A stack due where a gun may not
  fire (a bomb, no ship) is lost, never fired late. Its hold point is 80
  px above the highest the ship flies, past `SAFE_FIRE_DISTANCE` (64).
  A gunner elite adds one bullet `GUNNER_TURN` off the line.
- **WALLER** (`WALLER_SPEED` 0.6, at `WALL_Y` 32): its first wall
  `WALL_FIRST` 60 world steps after it is on the field, then one every
  `WALL_GAP_STEPS` 150. Each gap is fixed `WALL_LEAD` 45 steps ahead
  (`Field::wall_marks`), from a hash (no generator draw), at most
  `WALL_SHIFT` 40 px from the last gap fixed, its centre `WALL_EDGE` 28
  px or more from either side. A wall (`wall_xs`) is 28 to 30 bullets
  `WALL_SPACING` 7.5 px apart, closer than the 8 px even a MICRO HULL
  needs, with one gap `WALL_GAP` 28 px clear edge to edge, falling at
  `WALL_SPEED` 2.0 (145 steps to cross, so one waller's walls never
  overlap). A wall that would take the field past `BULLETS_READABLE`
  waits a step at a time, its mark held at 1.
- **Placement** (`stages::LATE_BLOCKS`, joining the choices from their
  zones): `stackers` (2) from zone 4, opening zone 4's leg A alone
  (`teach_block`, never an elite); `stacker columns` from 5; `stacker
  lead` (three, the last an armoured elite) from 7; `waller` from 6,
  opening zone 6's leg A alone; `waller hunters` (a hunter pack, then
  the waller) from 7; `waller pair` (the second from the other side,
  half a wall beat later) from 8. Zones 1 to 3 plan exactly as before
  (`the_late_kinds_are_taught_alone_then_join_from_their_zones`).
- **REGROUP** (`REGROUP_ZONE` 8): a sweeper that crosses alive re-forms
  just off the side it left at `REGROUP_Y` 30 and sweeps back once.
- **Synergies** derive from the gun and the items. Taking the half that
  forms one sounds `Sound::Synergy` in place of the pickup's `Item` (or
  a gun pod's `PowerUp`; a boon never changes the gun or the items) and
  queues it for the banner (`Field::take_synergies`, kept by the game
  as `Game::synergy`). `Field::synergies` lists them oldest first, by
  when the later half came; the run save gains an optional `gunat` key
  (items held when the gun was last swapped in), read as 0 when absent,
  so `RUN_SAVE_VERSION` stays 1. Rules: SKEWER +2 pierce on RAY bolts
  (`SKEWER_PIERCE`); PACK seeking darts take the boss as a small flier;
  HALO wing shots +-0.2 rad (`HALO_ANGLE`); WILDFIRE arcs set targets
  burning; BACKLASH's plating pulse reaches 140 px (`BACKLASH_REACH`
  2, `Field::pulse_radius`).

**Changed** from 2.7, each for a reason:
- **FORK STORM**: "shards arc too" changed nothing (shards already carry
  their shot's ARC EMITTER). Its arc forks instead: a hit jumps to the
  two nearest other enemies. `about` reads `ARCS FORK IN TWO`.
- **WALLER's test**: "with hunters" at once failed the dodge test at
  danger 0 (a hunter steering into the ship while it holds a 28 px gap,
  with the autopilot not firing). The hunters come first and the waller
  100 steps later.
- **Elite stacker twist**: armoured (the plan names no kind), so the read
  is "kill it before it fires".

| Goal | Target | Phase 4 | Phase 5 | Met |
|---|---|---|---|---|
| G15 | greedy runs reaching zone 6 that met a STACKER and a WALLER, at least 95 % | 0 | 65 of 65 (100 %); safe 65 of 65, aiming 64 of 64 | yes |
| G1 | greedy past zone 10 / 14 / cap at most 30 / 10 / 0 | 16 / 3 / 0 | 19 / 1 / 0 (aiming 26 / 3 / 0, safe 12 / 0 / 0) | yes |
| G3 | greedy reaching zone 2 / 4 at least 85 / 60 | 101 / 68 | 101 / 69 | yes |
| G4 | greedy lost a minute 9-12 over 4-6 at least 2.5 | 3.2 | 0.67 / 0.23 = 2.9 (aiming 3.0, safe 2.1) | yes |
| G5 | zone boss median 20 to 40 s | greedy 19.6-24.2 s | greedy 19.6-24.2 s, aiming 19.9-23.9 s, safe 22.9-26.3 s (plain) | near, as phase 2 |
| G6 | warden median 7 to 14 s | greedy 7.1-10.2 s | greedy 7.3-10.2 s, aiming 7.3-10.2 s, safe 8.0-12.2 s | yes |
| G12 | runs 2, 3, 4 at least 90 % of run 1 | 103 / 121 / 107 % | 103 / 121 / 109 % | yes |
| G13 | still helped at run 8 under 160 | 155 | 156 | yes |
| G14 | one full boss a zone | 0.77-0.81 | 0.79-0.82 | yes |
| Escapes | zone bosses under 5 % | safe 2.3 %, greedy and aiming 0 | safe 18 of 713 (2.5 %), greedy and aiming 0 | yes |

**Synergy formation** (runs of 200 that formed each; the median zone of
first forming in brackets; the bots take the left card, so this is
chance, not intent):

| Pilot | Any | Of runs reaching zone 6 | SKEWER | PACK | HALO | FORK STORM | WILDFIRE | BACKLASH |
|---|---|---|---|---|---|---|---|---|
| Greedy | 89 | 65 of 65 | 71 (4) | 69 (4) | 70 (2) | 70 (4) | 71 (4) | 74 (5) |
| Aiming | 89 | 64 of 64 | 75 (4) | 69 (4) | 72 (2) | 70 (4) | 69 (4) | 66 (4) |
| Safe | 112 | 65 of 65 | 72 (4) | 76 (4) | 74 (3) | 71 (4) | 71 (4) | 69 (5) |
| Lapsing | 14 | - | 3 | 1 | 10 (1) | 1 | 0 | 1 |

- Every run that reaches zone 6 has formed at least one, and a deep run
  forms most of them: the late pools give every pair in time. HALO
  comes earliest (the FAN is the starting gun).
- **Score size.** Largest greedy 707 308 607, aiming 1 114 052 422 (the
  largest), safe 243 777 888; 64-bit since phase 3.
- **Lapsing** reaches zone 2 in 9 runs of 200 (phase 4: 11): HALO forms
  in zone 1 for 10 of its runs, which moves its zone 1 fights.
- No tuning was needed past the changes above: every constant is the
  plan's where 2.7 gives one.

### 6.7 Phase 6, the lead (finish)

Measured on `skyfire-r16-p6-lead` at `SKYFIRE_PROBE_SEEDS=200`, on top
of phases 1 to 5 (beacon policy `left`). The phase 5 merge reproduced
6.6 exactly before any change (greedy reach 200, 101, 73, 69; G9 greedy
2.78-2.86; G11 greedy medians 0.18 on 21 banked runs).

**Tuned** (each within the plan's ranges, or the goal that owns it):

| Constant | Before | After | Why |
|---|---|---|---|
| `BOSS_LEG_STEPS` | 1 200 (20 s) | 1 800 (30 s) | G9: greedy zones 2.78-2.86 -> 2.94-3.04 min |
| `ARMOR_MIN_EARLY` | 1 440 (24 s) | 1 560 (26 s) | G5: greedy zone 1 and 2 bosses 19.9 / 19.6 s -> 21.1 / 21.0 s |
| `BANK_POINTS` | 5 000 | 30 000 | G11: greedy medians 0.37 -> 0.73 (1 000 seeds) |

**Leg D, measured** (greedy unless named; `ARMOR_MIN_EARLY` 1 620 in
the middle rows, 1 500 in the first):

| `BOSS_LEG_STEPS` | G9 zone medians, zones 1-10 | Reach zone 2 / 4 (G3) | Past 10 / 14 / cap |
|---|---|---|---|
| 1 200 (phase 5) | 2.78-2.85 | 101 / 69 | 19 / 1 / 0 |
| 1 500 | 2.86-2.98 | 92 / 55 | 15 / 1 / 0 |
| **1 800** | 2.95-3.04 | 95 / 64 | 16 / 2 / 0 |
| 1 950 | 2.99-3.10 | 94 / 59 | 14 / 1 / 0 |
| 2 100 | 3.03-3.11 | 90 / 58 | 12 / 0 / 0 |
| 2 400 | 3.10-3.18 | 91 / 56 | 16 / 1 / 1 |

- **G9 against G3.** Every second of leg D is more waves at the zone's
  top leg danger, so a longer leg D both lengthens the zone and thins
  early reach. Only 2 100 and up put every greedy zone at 3.0 min, and
  each of those drops zone 4 reach under G3's 60. 1 800 keeps G3 and
  leaves greedy zones 4 to 10 two to four seconds short (2.94-2.99);
  safe flies 3.04-3.46. (`DOCK_STEPS` 1 500 changed nothing: the bots
  leave a dock at once.)
- **Why G9 should be judged by a person.** The bots spend no time at a
  gate, on the lane map or browsing a dock; a person spends seconds at
  each, about four a zone. Human check 6.
- **The early cap.** At 1 500 greedy zone 2 still read 19.8 s; at 1 620
  safe's zone 1 escapes rose to 9.6 % (16 of 166). 1 560 gives greedy
  21.1 / 21.0 s, aiming 20.9 / 21.6 s, safe 26.1 / 24.1 s, and safe
  zone bosses escape 28 of 650 (4.3 %), under decision 4's 5 %.

**G11 re-measured.** At 200 seeds a few banked runs decide the median,
so `probe_wall` gained `SKYFIRE_PROBE_CSV` (one line a run) and G11 was
measured at 1 000 seeds, the rung policy against the DIVE policy on the
same seeds. A run is the same under both policies until it banks, and
the bots never read `BANK_POINTS`, so one pair of runs gives G11 for
any bonus (scaled from the run's own bonus):

| `BANK_POINTS` | Greedy medians, banked / dived on (G11) | Paired: banked over the same seed's DIVE run, median | Banking beat diving on |
|---|---|---|---|
| 5 000 | 4 541 909 / 12 439 500 = 0.37 | 0.43 | 7 of 107 |
| 15 000 | 0.51 | 0.61 | 29 of 107 |
| **30 000** | 9 097 709 / 12 439 500 = 0.73 | 0.85 | 47 of 107 |

- At 200 seeds and 30 000: greedy 0.96 on medians (21 banked, 47 dived
  on); means 5.49, as one deep bank at a big multiplier pulls them.
- **Other pilots** (1 000 seeds, 30 000): aiming medians 2.35, paired
  1.03; safe 0.36, paired 1.50 (it banks at FIRST LIGHT, gate 2, and
  beats its own dive there 103 times in 171). The unpaired median moves
  with the gates each bot banks at; the paired figure is the choice
  itself, and it says BANK is right for a weak run and a coin toss for a
  strong one, which is the design's intent.
- **What it costs.** BANK at FIRST LIGHT with 2 ships pays 360 000 (was
  60 000) times the multiplier; CADET and DAILY bank there by
  themselves, so their bests rise with it (both keep their own).

**Nothing met regresses:**

| Goal | Phase 5 | Phase 6 | Met |
|---|---|---|---|
| G1 | 19 / 1 / 0 | 19 / 3 / 0 (1 000 seeds: 88 / 7 / 1) | yes |
| G2 | 16 | 13 | yes |
| G3 | 101 / 69 | 97 / 70 | yes |
| G4 | 2.9 | 2.7 (aiming 2.6, safe 2.0) | yes |
| G6 | 7.3-12.2 s | 7.2-12.3 s | yes |
| G7 | 1.0 % zones 3-10 | 1.4 % all zones, all bots | yes |
| G10 | - | 28 201 990 / 4 461 361 = 6.3 | yes |
| G12 | 103 / 121 / 109 % | 103 / 121 / 109 % (to the pilot, as phase 5: the learning pilot's median runs end before zone 1's leg D, and the help moves on reaching it, not finishing it) | yes |
| G13 | 156 | 156 | yes |
| G14 | 0.79-0.82 | 0.78-0.81 | yes |
| G15 | 65 of 65 | 64 of 64 | yes |
| Escapes | 2.5 % safe | 4.3 % safe, 0 the others | yes |

- **Score size.** Largest greedy 1 181 223 485, aiming 1 695 490 840;
  the rung policy's largest 2 405 419 156 (a deep bank). Scores are
  64-bit since phase 3.
- **Lapsing** reaches zone 2 in 8 runs of 200 (phase 5: 9).
- **Music** (track C, `skyfire-r16-p6-music`): stage step 5 (180 BPM);
  from lap 2 a run with `DEEP_RANKS` 3 or more fracture ranks opens each
  sector a step higher (`plans/claude/skyfire.md`, Music).

## 7. Risks

- **Bots are not people.**
  - The dodge fractures did almost nothing to the bots; THIN HULL
    carries the wall. People will feel CROWDED and HEAVY SKY more
    (human check 2).
  - If THIN HULL plays as a cliff, the fallback is a graded THIN HULL
    (I: no refits; II: no drops; III: no shields). It is not measured.
- **The early game.** The cap lengthens fights. G3 guards it, and the
  24 s early cap and the wardens exist for it.
- **Score size.** Compounding pay needs saturating adds everywhere
  (2.1). The probe's highest mean score (192 M, the THIN HULL dodger)
  is 4.5 % of `u32::MAX`, but single runs were not printed. From phase
  1, `probe_wall` prints the largest score. If any run passes half of
  `u32::MAX`, scores and records move to `u64` before phase 1 merges.
  - **Phase 1 merge: kept at u32.** Track A's THIN HULL dodger reached
    2 583 847 544 (60.2 % of `u32::MAX`), past that trigger. The lead
    kept scores at u32 for the merge: every addition saturates, so
    nothing wraps, and phase 2's boss cap is expected to shorten those
    runs. The u64 move is to be judged again after phase 2, on
    `probe_wall`'s largest score with the cap in.
  - **Phase 3: moved to u64** (decision 7): scores, bests, splits,
    the tally, the bank bonus and the save texts; the watch is closed.
- **Save cheese.** The in-flight cost is the only guard; QA reloads
  after every loss.
- **Scope.** Phases 1 to 3 answer the critique's items 1 to 5. Phase 5
  is the first to cut: REGROUP, then synergies.

## 8. Human checks

Collected in phase 6 from the plan, every phase's report (6.2 to 6.6),
the risks (7) and the round 16 critique's own list, deduplicated and
ranked by what each could change. Bots cannot answer any of them: they
dodge too well, never learn, and have no eyes or ears.

1. **Read a boss.** On a phone, a zone 3 boss with held fire, in
   daylight: does each phase read, and its plate (`PHASE 2: STREAM`)?
   Do the flashing parts tire the eyes? Do the cracks and bays show,
   and can they name the kind and see it open before its third
   attack? Is 20 to 30 s the right length, or a sponge (G5)? Is NO-HIT
   hard enough to be a prize (G8, which waits on this check)?
2. **Feel the danger.** A skilled player dives from gate 4 for 15
   minutes: when did they last feel in danger? Did CROWDED, HEAVY SKY
   or SECOND WIND feel like a cost (the bots barely notice them)? Does
   THIN HULL play as a choice or as a cliff (the graded fallback of 7
   waits on this)?
3. **Come back.** A fresh save, five NORMAL runs on a phone: is run 3
   better than run 1? Did they notice the shielded start fading
   (G12, G13)?
4. **BANK or DIVE.** At FIRST LIGHT and at OUTER DARK with one ship
   left: does BANK feel worth taking, or is DIVE always right (G11,
   which the bots cannot judge: they bank by rule, not by greed)?
5. **Hear it.** On a phone speaker, eyes closed: can they tell gate,
   BANK, DIVE, a fracture, a phase break and NO-HIT apart, over the
   music as phase 6's sound and music tracks leave it (G17)?
6. **A zone as a session.** Is a zone of about three minutes a good
   phone session, and does leg D's longer run of waves before the boss
   (phase 6, G9) feel like build-up, not a wait?
7. **Resume.** Close the tab in zone 5 and reopen it: is RESUME clear,
   does the ship cost feel fair, and does `DROP SAVED RUN?` ever feel
   like a trap?
8. **Champions.** One EMBER, one QUICK and one GILT boss: do EMBER and
   QUICK feel harder than a plain boss (bots kill them in the plain
   time), and is GILT's half-again length worth its pod?
9. **The late kinds.** In daylight at phone size: does a STACKER's
   nose glow warn in time, and do the WALLER's gap brackets read
   before the wall falls?
10. **Synergies.** Does a player see `SYNERGY: SKEWER` on the pod card
    and choose for it, and feel the rule change once it forms (bots
    form them only by chance)?
11. **Assist.** Does GAME SPEED 70 % feel fair and still fun, and is
    the EXTRA SHIELD noticed when it comes?

## 9. Decisions

1. **The fracture set**
   - CROWDED, HEAVY SKY, SECOND WIND and THIN HULL, the first three
     ranked to III (recommended; THIN HULL is what ends runs)
   - The research's four, with DRY DOCKS in place of THIN HULL
     (measured: 53 to 60 of 200 still past zone 10)
   - All six of the design's, SWERVE and DRY DOCKS included (more
     code, a weaker wall per card)
2. **DIVE without a fracture, from gate 4**
   - No clean dive: from gate 4, to DIVE is to take one of the two
     cards, and BANK is the way out (recommended; measured with x1.5
     pay: 21 past zone 10, 0 at the hour cap)
   - At most one clean dive in a row (36 past zone 10, 4 at the hour
     cap)
   - Unlimited clean dives, as the pick was worded (60 past zone 10,
     36 at the hour cap)
3. **What a fracture pays**
   - x1.5 a fracture rank, compounding, on top of the gated +0.25 a
     zone (recommended; the endless design's 2.5; risk pays 6.4 to 1)
   - +0.25 a fracture, additive (diving clean outscores it 1.5 to 1)
4. **A phase that times out**
   - Sheds to its line with no bonus: the fight always moves on
     (recommended; 1.1 % of phases measured)
   - The boss rages (+1 danger) until the phase is cleared
   - No phase clocks: the cap only
5. **What GAME SPEED slows**
   - The enemy world, as CADET does: the ship keeps full speed
     (recommended; reuses `Pace::rate`, and the bots can probe it)
   - The whole game clock, ship and music included
6. **Assisted runs' records**
   - Their own best, marked `ASSIST`, no medals or ladder lights
     (recommended)
   - The same records as NORMAL, only marked
   - Nothing saved, as SEEDED

### Decided (2026-12-09)

1. Fracture set: CROWDED, HEAVY SKY, SECOND WIND and THIN HULL, the
   first three ranked to III (recommended).
2. No clean dive from gate 4: to DIVE is to take one of the two cards;
   BANK is the way out (recommended).
3. Fracture pay: x1.5 a fracture rank, compounding, on top of the gated
   +0.25 a zone (recommended).
4. A phase that times out: the user chose "the boss leaves, no
   reward". An earlier phase that times out sheds to the next phase
   with no NO-HIT bonus; if the last phase times out the boss escapes:
   no pod, no kill points, the leg still ends. Probe how often bosses
   escape (target: rare for a healthy build, under 5 % of zone bosses).
5. GAME SPEED slows the enemy world only, as CADET does (recommended).
6. Assisted runs: their own best, marked `ASSIST`, no medals or ladder
   lights (recommended).

### Decided (2026-12-09, phase 3)

7. Scores move to 64-bit in phase 3: the score, bests, splits, the
   tally, the bank bonus, the save keys and the save text, old saves
   migrating as they load. The saturation worries `u64` makes moot go;
   saturating adds stay where they are still cheap.
8. CADET boss fights last about 60 % as long: the cap's least fight
   steps scale by 3/5 in CADET (30 s to 18 s, the early 24 s to 14.4 s,
   a warden's 10 s to 6 s), so they still run through their phases.
