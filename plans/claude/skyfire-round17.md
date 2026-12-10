# Skyfire round 17: the build at the boss, a busier middle, a deeper score

A plan, not a build. It answers the round 17 critique
(`plans/claude/reviews/skyfire-critique-round17.md`, verdict
"Recommended", on round 16 at `73e68e7`) with the seven improvements the
user picked from it. Code as of `skyfire-round17` at `84ec626` (round
16's rules plus the critique).

The critique's main finding is that the boss is a fixed clock the build
cannot shorten. The armour cap takes 57 to 72 % of the damage. Kill time
is flat from zone 1 (21 s) to zone 10 (23 s), and NO-HIT pays on 82 to
97 % of bot phases. The picks:

1. Boss rewards the build.
2. Deep-run music.
3. Escapes pay partially.
4. A busier mid-run.
5. Readability.
6. Champions worth the beacon.
7. Screen defects.

**Not picked:** making BANK a real choice for strong pilots. It appears
here only as a watched number (G18) and a risk (section 7).

**How the numbers were made.**
- Every figure marked *measured* comes from a throwaway copy of
  `skyfire-core` in the session scratch folder (`plan-r17/ws`). The copy
  carries env-gated prototypes of the rules below. It runs round 16's
  bots and probes (`probe_wall`, `probe_bosses_r16`) at
  `SKYFIRE_PROBE_SEEDS=200`, plus one extra print-only probe
  (`probe_r17`):
  - zone bosses by zone band and by build rank;
  - NO-HIT per phase, per fight and over the whole of leg D;
  - hits and ships lost per fight;
  - the share of the boss destroyed at an escape;
  - champions by tint.
- Two extra pilots stand in for people at the boss: the greedy bot at
  lapse 0.3 (`Mid3`) and at 0.4 (`Mid4`). The probes' pilots are
  lapse 0.2 (greedy, aiming, safe) and 0.6 (lapsing).
- The repo was not changed. The baseline reproduces the critique to the
  digit: greedy past zone 10 / 14 / cap 19 / 3 / 0; zone bosses 21.0 to
  24.2 s; capped 57.6 to 72.0 %; aiming ships lost a minute 0.88 in zone
  1, 0.15 in zone 4.
- The music figures come from `print_the_mix` in the main checkout at
  `84ec626`.

**The candidate** is the measured set this plan proposes. Section 2
gives each rule.
- The cap's least fight time falls with the build rank, down to a 12 s
  floor.
- Champions keep the zone's full cap.
- NO-HIT is one prize for the whole fight, and a time bonus returns.
- From zone 4, every fight leg brings a SURGE.
- Fractures start at gate 3, not 4.

In the scratch env these are `R17_SYN=2 R17_CAP=6,40,720 R17_CHAMP_FIXED=1
R17_SURGE=3,4,600,900,8` and `FRACTURE_GATE` 3.

## 1. Goals and metrics

Each goal is a number that a probe or a real test checks.
- **Pilots.** "Greedy" is the greedy bot at lapse 0.2, with the beacon
  policy `left` unless the row says `take`.
- **Zone bands.** "Plain" means a zone boss that is not a champion.
  Times are medians of bosses downed.
- **Noise.** Round 14's figure stands: medians move by up to 23 % with a
  loot reshuffle, so targets are bands.
- **Where the probes live.** `crates/skyfire-core/src/tests/round17.rs`
  (section 6).

| # | Goal | Metric | Baseline (`84ec626`) | Candidate (measured) | Target | Check |
|---|---|---|---|---|---|---|
| G1 | The build shortens the boss | plain zone boss time to kill, greedy, zones 1-2 / 3-5 / 6-10 | 21.1 / 23.2 / 22.6 s | 20.0 / 16.9 / 12.3 s (aiming 20.2 / 17.1 / 12.3) | zones 6-10 at most 15 s; zones 3-5 at least 3 s under zones 1-2 | `probe_boss_build` |
| G2 | The floor keeps it readable | p10 time to kill, every bot, zones 1-10; CADET by test | 18.5 s (greedy) | 11.5 to 11.7 s; CADET floor 7.2 s | at least 10 s (CADET at least 6 s) | `probe_boss_build`; real test |
| G3 | The build is felt inside a zone | plain zone bosses, greedy, zones 3-5: p90 over p10 time | 26.4 / 20.3 = 1.30 | 21.3 / 13.0 = 1.64 | at least 1.5 | `probe_boss_build` |
| G4 | The cap stops swallowing the gun | share of damage the cap takes, greedy, zones 3-10 | 70 % | 47 % | at most 50 % | `probe_boss_build` |
| G5 | NO-HIT is a feat | zone bosses downed that pay NO-HIT: lapse 0.3 pilot / greedy / lapse 0.4 | something pays on 97 / 99 / 87 % of fights (81 / 88 / 75 % of phases) | 63 / 80 / 46 % (one prize for the fight) | lapse 0.3 at most 65 %, greedy at most 85 %; human check 1 decides | `probe_boss_build` |
| G6 | A faster kill pays | mean time bonus, greedy, zones 6-10 over zones 1-2 | (no time bonus) | 4 425 / 1 500 = 2.9 (from the medians, before the depth multiplier) | at least 2 | `probe_boss_build` |
| G7 | An escape pays its share | an escaped boss pays score and scrap times the share the pilot destroyed, no pod | 0 | rule pinned by test; safe zone 1-2 escapes 9.2 % (base 8.4 / 10.5 %) | exact by test; safe zone 1-2 escapes under 10 % | real test; `probe_boss_build` |
| G8 | Champions carry risk | EMBER and QUICK over plain zone bosses of zones 3-10, beacon `take`, greedy and aiming: time; hits a fight | time 1.00-1.05x; hits 1.1-1.2x | time 1.73-1.87x; hits 2.1-3.1x | each at least 1.5x | `probe_boss_build` |
| G9 | The middle is no calmer than zone 3 | aiming ships lost a minute, zones 4-6 (zone 3 for reference) | 0.23 (zone 4 0.15; zone 3 0.33) | 0.33 (zone 4 0.33); greedy 0.24 -> 0.39 | at least zone 3's (0.33) | `probe_wall` |
| G10 | Deep runs still end, no new early wall | greedy past zone 10 / 14 / hour cap; reaching zone 2 / 4 | 19 / 3 / 0; 97 / 70 | 13 / 0 / 0; 97 / 67 | at most 30 / 10 / 0; at least 85 / 60 | `probe_wall` |
| G11 | Depth still climbs | ships lost a minute, zones 9-12 over zones 4-6, greedy / aiming | 2.7 / 2.6 | 2.1 / 2.1 | at least 1.5 (was 2.5, retired: pick 4 raises the middle by design) | `probe_wall` |
| G12 | Deep runs hear new music | distinct stage songs a diving run hears by zone 9; the boss's tempo climbs at least one step in every fight it rages | 1 song; 0 steps when the stage is at 180 BPM | (design) | 3 songs; 1 step always | real tests (`round17_sound.rs`) |
| G13 | The shot is heard over the boss | shot full-band RMS over each loop's, every loop; phone band | -2.3 dB at `boss@5` (-1.0 `boss@4`, -0.9 `boss@3`); phone +4.1 | (track C) | at least 0 dB full band; phone at least +3 dB (kept) | `the_effects_sit_over_every_loop` |
| G14 | The music fits a phone | f32 samples held at once, music and jingles | 5 634 510 (21.5 MiB) | 6 340 110 planned (24.2 MiB) | at most 25 MiB (decision 3) | `the_music_fits_in_memory` |
| G15 | Darts read under deuteranopia | share of the dart's CRIMSON pixels at 3:1 or more against SKY 0-3 under the deuteranopia matrix | 154 of 236 = 65 % | (track D) | at least 80 % | real test (`round17_art.rs`) |
| G16 | Phone text | in-play text a choice rests on, in CSS px on a 360-wide phone | champion tag 10.7 | (track B) | at least 14 | real test (`round17_ui.rs`) |
| G17 | Screen defects gone | pods clear of the LEG CLEAR plate; plate inside the tally; the beacon pay line names NO-HIT X2 and fits; map edges clear of boss names; the README's danger range is the HUD's | 5 defects | (track B, lead) | 0 | real tests; README |
| G18 | BANK is not broken (watch; not picked) | greedy, rung policy, banked median over dived on from FIRST LIGHT | 0.96 | 1.26 | 0.7 to 1.3 | `probe_wall`, `SKYFIRE_PROBE_GATE=rung` |
| G19 | A zone stays a session (watch) | greedy zone length median, zones 4-10 | 2.97-2.99 min | 2.77-2.90 min | at least 2.75 (round 16's G9, 3.0, waits on human check 6 of round 16) | `probe_wall` |

- **Bot-blind.** Bots dodge far better than people, so G5 uses the
  lapse 0.3 pilot as a stand-in, and human check 1 sets the final band.
  With the candidate, the lapse 0.2 bots take 0 to 0.12 hits in a zone
  6 or later boss fight.
- **The cap alone breaks G10.** With only the build-scaled cap, greedy
  runs go 26 / 7 / 1 past zone 10 / 14 / the hour cap, because shorter
  bosses mean less exposure. The candidate holds G10 because of pick 4's
  earlier fractures (section 2.4). So the two ship together, and phase 1
  is judged on G10 only after phase 2.
- **NO-HIT gets easier as the cap loosens.** Shorter fights give fewer
  chances to be hit: greedy per-phase NO-HIT goes from 88 to 93 %. So
  the cap and the NO-HIT rule must ship together too.

## 2. The features

Each subsection gives the rule in player words, then its constants (old,
new, why) and what the probes said. Names in `CAPS` are constants in
`skyfire-core` unless stated otherwise.

### 2.1 The boss yields to the build (pick 1)

**Rule, for the player.** A zone boss's armour gives way to your build.
- Every gun level, item and active past the sixth, and every synergy
  counted twice, takes 0.67 s off the armour's least fight time.
- The least fight time falls from 30 s (26 s in zones 1 and 2) to a floor
  of 12 s.
- The boss plate shows the armour as a time (`ARMOUR 14S`, track B) so
  the player sees the build at work.

**Rule, in code.**
- `Field::build_rank() = power() + RANK_SYNERGY x synergies().len()`.
  `power()` is already the gun level, plus the passives held, plus one
  for an active.
- In `start_boss`, a zone boss's `armor_steps` becomes
  `armour_steps_for(base, rank) = max(ARMOR_FLOOR_STEPS, base -
  ARMOR_RANK_STEP x (rank - ARMOR_RANK_FREE))`, where `base` is today's
  `ARMOR_MIN_STEPS` or `ARMOR_MIN_EARLY`.
- CADET scales the floor by `CADET_ARMOR` (3/5), as it does the base.
- Wardens are unchanged (`WARDEN_ARMOR_STEPS`).
- The rank is read once, when the boss arrives. Picking up a pod
  mid-fight does not change it.

**Why the rank and not measured damage.** The rank is visible: the pause
list shows the items and the synergies, and the plate shows the time.
The pilot can plan for it ("two more items and this boss falls in 15
s"), and it cannot be farmed inside a fight.

| Constant | Old | New | Why |
|---|---|---|---|
| `RANK_SYNERGY` | - | 2 | a synergy is a choice; items alone are mostly accumulation |
| `ARMOR_RANK_FREE` | - | 6 | the median zone 1-2 rank is 4 to 7: early bosses stay as tuned in round 16 (G2, round 16's G5) |
| `ARMOR_RANK_STEP` | - | 40 steps (0.67 s) a rank | probed 45 and 60 (below) |
| `ARMOR_FLOOR_STEPS` | - | 720 (12 s) | the user's 10 to 12 s; with the 10 % pass-through and the opening budget, kills land at 11.5 to 13 s |
| `ARMOR_FLOOR` (pass-through) | 1/10 | 1/10 | kept: it is what lets a strong gun beat its own cap a little |

**Measured.** Plain zone bosses, greedy (safe in brackets): median time
to kill (p10 / p90), and the cap's share of the damage.

| Cap rule (`free, step, floor`) | Zones 1-2 | Zones 3-5 | Zones 6-10 | Capped, zones 3-10 | Greedy past zone 10 / 14 / cap |
|---|---|---|---|---|---|
| today (round 16) | 21.1 (18.5 / 23.7) | 23.2 (20.3 / 26.4) | 22.6 (21.3 / 24.9) | 70 % | 19 / 3 / 0 |
| no cap at all | 9.6 | 7.9 | 7.8 | 0 % | - |
| 4, 45, 660 (11 s) | 19.3 | 14.9 | 10.2 [11.2] | 36 % | - |
| 4, 60, 660 | 19.0 | 12.0 | 10.1 [10.6] | 31 % | - |
| **6, 40, 720 (12 s)** | 20.0 (17.3 / 23.7) [24.2] | 16.9 (13.0 / 21.3) [20.4] | 12.3 (11.6 / 13.4) [13.1] | 47 % | 26 / 7 / 1 alone; 13 / 0 / 0 with 2.4 |

- **The build pace.** Uncapped, the bots' builds kill a zone boss in
  about 8 s at every depth. The builds keep pace with the HP curve
  (`ZONE_BOSS_HP` 150 to 450 hits), so the round 16 cap alone set the
  21 to 24 s.
- **Rank by zone.** The median build rank at the zone boss is 4 at
  zone 1, 10 at zone 2, 16 at zone 3, 22 at zone 4, 27 at zone 5 and 30
  to 31 from zone 6 (greedy; safe 1 to 5 lower). So the cap loosens with
  depth for a bot that buys everything, and with the build's quality for
  a person who does not.
- **Why 6, 40, 720.** It is the only probed curve with a felt middle:
  zones 3-5 at 17 s, between the early 20 s and the deep 12 s. It also
  keeps p10 over 11.5 s, and zones 1-2 within a second of round 16's
  tuned 21 s.
- **Known limit.** From zone 6 the bots' rank sits at 30 to 31, so a
  deep boss is a 12 s floor for any full build: the clock returns, now
  at the readable minimum the user set. Champions (2.3) are the deep
  test of dodging.

**The time bonus returns** (the user's "a faster kill pays").
- A zone boss downed pays `BOSS_TIME_POINTS` for every second under its
  par, times the depth multiplier.
- The par is the zone's full cap before the build: 30 s, 26 s in zones
  1 and 2, and GILT's 1.5 times.
- No pay at or over par, and none for an escape.

| Constant | Old | New | Why |
|---|---|---|---|
| `BOSS_TIME_POINTS` | removed in round 16 (5 000 at best) | 250 a second under par | at the floor 18 s under par pays 4 500, under the 10 000 NO-HIT |
| `BOSS_TIME_PAR` | - | the zone's base cap steps (`ARMOR_MIN_STEPS`, `ARMOR_MIN_EARLY`; GILT x1.5) | the build is paid against the same yardstick the cap uses |

From the candidate's medians (before the depth multiplier):
- greedy: zones 1-2, 6 s under par, 1 500; zones 3-5, 3 275; zones
  6-10, 4 425 (G6: 2.9);
- safe: zones 1-2, 450; zones 6-10, 4 225.

**NO-HIT becomes one prize for the fight** (decision 1).
- A zone boss downed with no hit on the ship, shield hits included, and
  no bomb, from its arrival to its fall, pays `NO_HIT_POINTS` times the
  depth multiplier (x2 for a champion).
- The per-phase pay (`PHASE_BONUS` 2 000, 3 000, 5 000) goes, so the
  phases no longer pay out piece by piece.
- A NO-HIT lamp sits on the boss plate. It goes out at the first hit,
  with its own short falling blip (`Sound::NoHitLost`, track C), so the
  feat is visible for the whole fight and its loss is heard once.
- Wardens keep `WARDEN_NO_HIT` (1 000): their one phase is already the
  whole fight.

| Constant | Old | New | Why |
|---|---|---|---|
| `PHASE_BONUS` | 2 000, 3 000, 5 000 a phase | removed | routine pay |
| `NO_HIT_POINTS` | - | 10 000 a zone boss fight | the old clean-fight total, now all or nothing |

NO-HIT measured: the share of zone bosses downed that pay, by the rule
paying.

| Pilot | Today: any phase pays | Today: whole fight | Candidate, whole fight | Candidate, whole leg D (waves and boss) |
|---|---|---|---|---|
| Greedy (lapse 0.2) | 99 % | 66 % | 80 % | 54 % |
| `Mid3` (lapse 0.3) | 97 % | 54 % | 63 % | 42 % |
| `Mid4` (lapse 0.4) | 87 % | 50 % | 46 % | 30 % |
| Lapsing (0.6) | 83 % | 25 % | 25 % | 25 % |

- **Keeping bullets over the phase break does nothing.** Not clearing
  them at the break (`R17_KEEP_BULLETS`) moved greedy whole-fight NO-HIT
  by one point, so the break keeps its breath (round 16's readability).

### 2.2 Escapes pay their share (pick 3)

**Rule.** A boss that escapes on its clock pays the share of it the
pilot destroyed:
- its kill points (`BOSS_POINTS` plus the step);
- its scrap.

The share is rounded down to tenths and multiplied by the depth
multiplier. It counts damage the pilot dealt; hit points a timed-out
phase shed to its line do not count. The tally reads `ESCAPED 70%` and
the pay. An escape pays no pod, no NO-HIT and no time bonus.

- **Why shed HP is left out.** With it counted, safe-pilot escapes leave
  the boss 87 to 94 % destroyed on average (measured), because each
  timed-out phase sheds a third. An escape would then pay nearly a kill.
- **Wardens** (decision 4): a warden's escape keeps the one pod it
  leaves today, and gains the share pay.
  - Measured with the pod removed: safe runs reaching zones 2 / 3 / 4
    go from 167 / 95 / 78 to 163 / 88 / 68. The cautious newcomer is
    the one who meets escapes (round 17 critique, item 2).
  - Lapsing runs do not change (8 reach zone 2 either way).
- **Escapes measured** (candidate): safe zone 1-2 bosses escape 9.2 %
  (24 of 262 ended); zones 3-5, 1.7 %; greedy and aiming none.

| Constant | Old | New | Why |
|---|---|---|---|
| escape pay | 0 | `share x (points + scrap)`, share in tenths of damage dealt | pick 3 |
| `Boss::shed` | - | HP removed by timed-out phases | keeps shed HP out of the share |

### 2.3 Champions worth the beacon (pick 6)

**Rule.** A champion's armour does not yield to the build. It keeps the
zone's full cap (30 s, GILT 45 s) while a plain boss falls toward 12 s.
- The beacon becomes the pilot's choice to fight a long boss for a pod,
  double scrap and a double NO-HIT, instead of a short one.
- The tint rules (EMBER +1 danger, QUICK gaps -20 %, GILT x1.5 HP) are
  unchanged.

Measured, beacon `take`, champions of zones 3-10 against plain zone
bosses of the same zones:

| Pilot | Rule | EMBER: time, hits a fight | QUICK: time, hits | GILT: time, hits | Plain: time, hits |
|---|---|---|---|---|---|
| Greedy | today | 22.9 s, 0.52 | 24.2 s, 0.48 | 36.6 s, 1.38 | 23.0 s, 0.42 |
| Greedy | build cap, champions loosen too | 14.0 s, 0.11 | 13.1 s, 0.28 | 18.7 s, 0.45 | 12.9 s, 0.17 |
| Greedy | **candidate: champions keep the full cap** | 23.7 s, 0.48 | 24.4 s, 0.52 | 36.3 s, 0.94 | 13.7 s, 0.23 |
| Aiming | candidate | 23.9 s, 0.58 | 24.5 s, 0.59 | 33.9 s, 1.05 | 13.1 s, 0.19 |
| Greedy | full cap x4/3 for champions | 29.5 s, 1.09 | 29.9 s, 0.71 | 44.7 s, 1.39 | 13.1 s, 0.17 |

- **G8.** The candidate gives 1.7 to 1.9 times the time and 2.1 to 3.1
  times the hits.
- **The x4/3 row** doubles the risk again but puts GILT's p90 at 47 s,
  near round 16's 50 s ceiling. Kept as a phase 4 fallback if human
  check 2 says champions are still free.
- **Ships lost a champion fight**, greedy: EMBER 0.31, QUICK 0.24 and
  GILT 0.65, against 0.14 for a plain boss.

### 2.4 A busier middle: the SURGE and earlier fractures (pick 4)

**What the probes say.** Zones 4-6 are calm for the bots because their
builds clear waves before the waves can shoot. Shields are not rationed
until zone 7, and the danger table is already at its top by zone 4 (base
plus gear). More fliers do not touch them:

| Lever (on top of the build cap) | Aiming ships lost a minute, zones 4 / 5 / 6 | Zones 4-6 | Greedy past 10 / 14 / cap |
|---|---|---|---|
| build cap only | 0.11 / 0.19 / 0.23 | 0.17 | 26 / 7 / 1 |
| shield rationing from zone 4, 2 a zone | 0.12 / 0.22 / 0.23 | 0.19 | 26 / 7 / 1 |
| shield rationing from zone 4, 1 a zone | 0.17 / 0.27 / 0.26 | 0.23 | 23 / 7 / 2 |
| shield rationing from zone 4, 0 a zone | 0.31 / 0.45 / 0.35 | 0.37 | 21 / 4 / 1 (G11 falls to 1.6) |
| surge: +3 fliers, 15 s a fight leg | 0.17 / 0.27 / 0.26 | 0.23 | 20 / 2 / 0 |
| surge: +6 fliers, 20 s | 0.20 / 0.30 / 0.25 | 0.25 | 28 / 6 / 0 |
| surge: +3 fliers and elite rings of 8, 15 s | 0.16 / 0.25 / 0.25 | 0.22 | 25 / 5 / 0 |
| fractures from gate 3 | 0.27 / 0.32 / 0.31 | 0.30 | 10 / 3 / 0 |
| **candidate: gate 3 and the surge with rings** | 0.33 / 0.38 / 0.27 | 0.33 | 13 / 0 / 0 |

So the plan uses two levers (decision 2):

**SURGE: the event a person sees.**
- **When.** In zones 4 and up, each fight leg (A to C) has one surge.
  It starts `SURGE_START` (10 s) into the leg's combat, after a
  `SURGE_WARN` warning: a hazard band at the top edge, the `SURGE`
  banner and the `surge` siren.
- **What.** For `SURGE_STEPS` (15 s) every wave brings `SURGE_EXTRA`
  more fliers, and every elite shot down sheds a ring of `SURGE_RING`
  bullets. The ring follows SECOND WIND's rules: never within
  `SAFE_FIRE_DISTANCE`, and counted toward `BULLETS_READABLE`.
- **Risk and reward.** Each kill inside the window adds
  `SURGE_POINTS` to a pot, times the depth multiplier, paid as
  `SURGE +N` when the window closes. The pot is lost if a ship is lost
  inside the window.
- **Teach, test, twist.**
  - Zone 4: leg B only, no rings.
  - Zone 5: legs A and C, with rings.
  - Zone 6 on: every fight leg, rings, and the WALLER may fly in it.

  This schedule is probed in phase 2 against the all-legs version
  measured above. Phase 2 keeps whichever meets G9 and G10.

**Fractures from gate 3** (`FRACTURE_GATE` 4 -> 3). The run's risk
engine, the two fracture cards at DIVE, starts one gate sooner, so zone 4
is the first fractured zone, not zone 5. This changes round 16's
decision on the gate. FIRST LIGHT (gate 2) and its bank are untouched.

| Constant | Old | New | Why |
|---|---|---|---|
| `FRACTURE_GATE` | 4 | 3 | the one lever the bots feel (G9 0.17 -> 0.30), and it holds G10 |
| `SURGE_ZONE` | - | 4 | the calm starts here |
| `SURGE_START` | - | 600 (10 s of the leg's combat) | after the leg's opening waves |
| `SURGE_WARN` | - | 45 steps | round 16's warning lengths (`WALL_LEAD` 45) |
| `SURGE_STEPS` | - | 900 (15 s) | about a third of a 40 s leg |
| `SURGE_EXTRA` | - | 3 fliers a wave | `LATE_EXTRA_STEP`'s size, which the dodge oracle cleared |
| `SURGE_RING` | - | 8 | under SECOND WIND's 10, as it is not chosen |
| `SURGE_POINTS` | - | 50 a kill | about a wave's points again |

### 2.5 Deep-run music (pick 2)

Facts (`games/skyfire/src/game/cues.rs`, `music.rs`, `print_the_mix`):
- One stage song, `SONG_STAGE`, 16 bars at six tempo steps.
- Zones 3 and 4 open each sector on 138.5 BPM and lift to 150; from
  zone 5 every sector opens on 150 and lifts to 163.6. A run holding
  `DEEP_RANKS` (3) fracture ranks opens a step higher, so from zone 5 it
  opens on 163.6 and lifts to 180, a 21.3 s loop.
- The boss's tempo is never under the stage's (`stage_floor`), so in
  such a run it opens at 180 and its rage (`TEMPO_FINAL`) has no step
  left.
- At `boss@5` the shot sits 2.3 dB under the loop at full band (phone
  band +4.1 dB, which the tests hold). Full band is not tested, and the
  boss loops are the loudest (-18.9 dBFS at `boss@5`, most of it under
  120 Hz).

**Rule.**
- **A song for each band of zones** (`stage_song(zone)`), original
  chip tracks in the house style (`rustgame-music-compose`). Each band
  is rendered only at the steps it can reach:

  | Song | Zones | Steps | Samples |
  |---|---|---|---|
  | "Acid Drive", today's | 1 and 2 | 0 to 3 | 2 540 160 |
  | B | 3 and 4 | 2 to 4 | 1 693 440 |
  | C | 5 to 8 | 3 to 5 | 1 552 320 |
  | D | 9 on | 3 to 5 | 1 552 320 |

  A diving run hears three songs by zone 9 (G12). What each says is
  track C's to write; the brief is "zone 9 should sound further from
  home than zone 5".
- **The boss always has a step to climb** (decision 3). Until it rages,
  the boss opens one step under its rage step: at most 163.6 BPM when the
  stage was at 180. Rage or a low clock lifts it to 180. The boss song is
  a different key and arrangement, and the warning's silence separates
  the two, so the step down reads as weight. It costs no samples.
- **The shot over the boss.** Track C brings every boss loop under the
  shot at full band: a lower `BOSS_LEVEL`, or less sub under 120 Hz,
  which a phone cannot play anyway. A new assertion in
  `the_effects_sit_over_every_loop` checks it (G13).
- **Memory** (G14, decision 3). All four songs held at once would be
  9 444 750 samples (36 MiB). Instead the next band's song renders while
  the pilot sits at the gate before it, through the existing progressive
  render. The band behind is released. "Acid Drive" stays loaded for the
  next run. Peak held: 6 340 110 samples (24.2 MiB). The
  `the_music_fits_in_memory` budget moves from 24 to 25 MiB.

### 2.6 Readability (pick 5)

- **CRIMSON darts.**
  - 82 of the dart's 236 CRIMSON pixels are steps 1 and 2, under 2.4:1
    against SKY 0-3 under the deuteranopia matrix (step 3 is 3.9:1).
  - Track D reshades the dart: lighter body steps, the dark steps kept
    for the shadow side. The shape (the dart's swept wings) carries the
    identity.
  - Target: 80 % of its CRIMSON pixels at 3:1 or more (G15). The keyline
    and the threat-on-hull test (`threats_stand_out_on_every_hull`)
    stay green.
- **Phone text** (G16). Scale-1 text is 10.7 CSS px on a 360 CSS px
  phone. In-play text that a choice rests on moves to a 1.5x size, drawn
  on the fine grid at 3 fine px a font pixel (16 CSS px):
  - the champion tag, the map's stop names (`Small::MapNode`), the
    beacon pay line and the NO-HIT lamp's word;
  - the scale-1 reasons in `Small` are kept for labels beside a value.
  - Track B owns the 1.5x text (`game/draw/text15.rs`). It uses the
    `pixelfont` glyphs, so no font is added.

### 2.7 Screen defects (pick 7)

| Defect | Where | Fix | Test |
|---|---|---|---|
| Salvage pods draw over the LEG CLEAR plate | `draw.rs`, `draw_tally`, `draw_salvage` | the pods row starts under the plate's rect | pod rects never overlap the plate's, both layouts |
| The plate's second line shows under the tally box | `draw_tally` | the plate lays out inside the tally's rect | every plate pixel within the tally box |
| `BEACON_REWARD` leaves out NO-HIT x2 | `draw/map.rs` | two lines: `+1 POD  X2 SCRAP` / `X2 NO-HIT` | the text names all three; it fits the map's foot in both layouts |
| Map edges cross the boss names | `draw/map.rs` | edges stop at the name plate's rect | no edge pixel inside a name rect, every seed of 50 |
| HUD shows DANGER 12 and 14; README says 0 to 10 | `README.md` (lead) | the README says the truth: 0 to 10 by zone and leg, then up to 16 as late rules join (`DANGER_MAX + LATE_LEVELS`, `shown_danger`) | an xtask-free README line check in `round17_ui.rs` reads `LATE_LEVELS` |

The HUD keeps 16 as its top. The late levels are real danger that the
meter promises, and capping the display at 10 would hide them.

## 3. Records and save format

The rules change what a score is made of:
- NO-HIT becomes one prize;
- the time bonus returns;
- escapes pay;
- surges pay;
- fractures, and so the x1.5 a rank, start a gate sooner.

So this round is **rules round 11**, as round 16 was round 10.

| Key | Status | Content |
|---|---|---|
| `skyfire.best.r11`, `skyfire.splits.r11` (and `.h1` to `.h3`), `.cadet.r11`, `.assist.r11`, `skyfire.daily.r11`, `skyfire.depth.r11` | new | as round 10's keys |
| `skyfire.run.r11` | new | the gate save, `RUN_SAVE_VERSION` 2 |
| `.r10` keys | read only | shown as `R10` in the LOG |
| `skyfire.run.r10` | dropped on load | a save made under gate-4 fractures cannot resume under gate-3 rules; the title shows round 16's one-line notice |
| `skyfire.progress` | `RULES` 10 -> 11 | the title says `NEW RULES` once; `help` and `depth` carry over |

The run save gains no field:
- the build rank is derived from the items and the gun;
- a surge never spans a gate;
- the escape share is paid at once.

## 4. Build order

The cap and the NO-HIT rule ship in one phase, since the cap makes NO-HIT
easier (section 1). G10 is judged after phase 2, when the earlier
fractures land. Each phase ends with:
- its probes at 200 seeds;
- `rustgame-checks`;
- a `game-tester` pass;
- screenshots in both layouts.

The integration branch is `skyfire-round17`. Tracks branch from it and
merge back at each phase's end. Master gets it when the user asks.

| Phase | Slice | Size | Tracks | Playable result | Done when |
|---|---|---|---|---|---|
| 0 | Seams and the contract: the core API of 5.2 as stubs, empty test files, `probe_boss_build` and the round 17 pilots (`Mid3`, `Mid4`), this doc's baseline | S | lead, A | none | stubs compile; baseline reproduced (6.1) |
| 1 | **The build at the boss**: rank-scaled cap and floor, time bonus, whole-fight NO-HIT and its lamp, champions on the full cap, escape share; plate `ARMOUR 14S`, lamp, tally lines `TIME +N`, `NO-HIT +N`, `ESCAPED 70%`; `nohitlost` sound, tally count; lamp and armour art | M | A, B, C, D | the build is felt at the boss | G1-G8 |
| 2 | **The middle and the music**: SURGE, fractures from gate 3, rules round 11 keys; surge banner, warning band and pot pop, gate 3's fracture cards; `surge` siren, stage songs B to D, gate-time render and release, boss step, shot over the boss; surge band art | M | A, B, C, D | zones 4-6 have events; deep runs hear new songs | G9-G14, G18, G19 |
| 3 | **Readability and defects**: CRIMSON dart, 1.5x text, the tally, beacon line, map edges; README's danger range | S | D, B, lead | phone-ready screens | G15-G17 |
| 4 | **Finish**: a tuning pass on every target, README and module docs, screenshots, the summary, a critique | S | lead | release | the goals table met, or each miss explained |

## 5. Work tracks and file ownership

Four agents work at once, each in its own git worktree off
`skyfire-round17`.
- Every cargo, probe or screenshot command runs through the shared lock
  (`flock target/.round4-build.lock ...`).
- No two worktrees share a `CARGO_TARGET_DIR`.
- Each file has one owner. Anyone else asks the owner through the
  interfaces in 5.2.

### 5.0 Phase 0 seams (lead, before the tracks start)

1. **New empty modules,** declared once, so no track edits a `mod`
   list:
   - core: `surge.rs` and `tests/round17.rs` (probes, lead),
     `tests/round17_rules.rs` (A);
   - game: `game/tests/round17_rules.rs`, `round17_ui.rs`,
     `round17_sound.rs`, `round17_art.rs`, `game/draw/text15.rs` (B),
     `music/deep.rs` (C), `sprites/hibit_r17.rs` (D).
2. **The core API of 5.2 as compiling stubs** that keep today's play:
   - `build_rank` returns the rank, but the cap ignores it;
   - `Boss::no_hit_lit` is true until a hit;
   - `surge()` is always `None`;
   - the time bonus and the escape share are 0;
   - the new `Sound`s map to no name.
3. **Round 16's probe helpers** (`probe_runs`, `percentile`, `zone_at`
   and the rest of `tests/round16.rs`) move to `tests/probe_kit.rs`, so
   `round17.rs` reuses them without editing round 16's file. Round 16's
   probes keep their names and output.
4. **`BossFight` in `tests/bots.rs`** gains `rank`, `hits`, `lost`,
   `shed` and `share`, as the scratch probe had them. A owns `bots.rs`;
   phase 0 is the lead's and A's together.

### 5.1 Tracks

Game paths are under `games/skyfire/src/`.

| Track | Agent | Owns (alone) | Reads |
|---|---|---|---|
| A, rules | `game-rust-dev`; numbers reviewed by `game-designer` | `crates/skyfire-core/**` except `tests/round17.rs` and `tests/probe_kit.rs`; `game.rs`, `main.rs`, `game/progress.rs`, `game/medals.rs`, `game/tests/round17_rules.rs` | everything |
| B, screens | `ui-expert` | `game/draw.rs`, `game/draw/map.rs`, `game/draw/plate.rs`, `game/draw/scene.rs`, `game/draw/fx.rs`, `game/draw/deck.rs`, `game/draw/wall.rs`, `game/draw/text15.rs`, `game/lanes.rs`, `game/gate.rs`, `game/hub.rs`, `game/hangar.rs`, `game/banners.rs`, `game/entry.rs`, `game/tests.rs` (layout and screenshot tests), `game/tests/round17_ui.rs` | the core API, art functions |
| C, sound | `game-music` | `sounds.rs` (with `sound_name`), `music.rs`, `music/jingles.rs`, `music/deep.rs`, `game/cues.rs`, `music/tests.rs`, `game/tests/round17_sound.rs`; `crates/sandbox-ui/src/music.rs` and `music/*` for the render-and-release seam (the `frontend` agent reviews the web side) | `Sound` variants |
| D, art | `gfx-agent` | `sprites/hibit_bosses.rs`, `sprites/hibit_cast.rs`, `sprites/hibit_late.rs`, `sprites/hibit_marks.rs`, `sprites/hibit_r17.rs`, `palette.rs`, `palette/*.rs`, `game/draw/boss.rs`, `game/draw/cast.rs`, `game/draw/synergy.rs`, `game/draw/assist.rs`, `game/tests/hibit_bosses.rs`, `game/tests/round17_art.rs` | the core API |
| lead | `game-designer` | `plans/claude/skyfire-round17*.md`, `crates/skyfire-core/src/tests/round17.rs`, `tests/probe_kit.rs`, `README.md` | everything |
| QA | `game-tester` | additions to `game/tests/qa.rs` and `crates/skyfire-core/src/tests/qa.rs`, one failing test a bug | everything |

`sandbox-ui` is shared by every game. Track C's change there runs
`checks.sh` on the whole workspace before it merges, not only on
Skyfire.

### 5.2 Interfaces

All in `skyfire_core` unless named. The phase 0 stubs fix the names;
track A fills them in.

**The build at the boss** (`lib.rs`):
- `Field::build_rank() -> u32`, and the pure
  `armour_steps_for(base: u32, rank: u32) -> u32`.
- Constants: `RANK_SYNERGY`, `ARMOR_RANK_FREE`, `ARMOR_RANK_STEP`,
  `ARMOR_FLOOR_STEPS`.
- `Boss::armour_steps() -> u32` (0 for a plain boss), for the plate's
  `ARMOUR 14S`, and `Boss::par_steps() -> u32`, for the time bonus.
- `Boss::no_hit_lit() -> bool`: no hit and no bomb since it arrived.
- `Boss::shed: u32`: HP removed by timed-out phases.
- `Field::take_boss_ends() -> Vec<BossEnd>`, drained each frame like
  `take_phases`:

  ```
  BossEnd {
      fell: bool, escaped: bool, steps: u32,
      time_bonus: u64, no_hit_bonus: u64, share_tenths: u8,
      points: u64, scrap: u32, x: f32, y: f32,
  }
  ```

- `PhaseEnd` stays (phase breaks, timeouts). `PhaseEnd::bonus` is 0 for
  zone bosses and stays a warden's `WARDEN_NO_HIT`.
- `Tally`: `phases_clean` and `phase_bonus` go; `time_bonus: u64`,
  `no_hit: u64` and `escaped: Option<u8>` (the share in tenths) come.
  Phase 0 adds the new fields alongside, and phase 1 removes the old.
- Sounds: `Sound::NoHitLost` (the lamp goes out) and
  `Sound::TimeBonus` (the tally's count, once).
- Constants: `NO_HIT_POINTS`, `BOSS_TIME_POINTS`.

**Surge** (`surge.rs`, re-exported):
- `struct Surge { warn: u32, left: u32, pot: u64, kills: u32 }` and
  `Field::surge() -> Option<Surge>`.
- `Field::take_surge_ends() -> Vec<SurgeEnd>`, with
  `SurgeEnd { pot: u64, lost: bool }`.
- `Sound::Surge` (the warning) and `Sound::SurgeEnd` (the pot paid).
- Constants: `SURGE_ZONE`, `SURGE_START`, `SURGE_WARN`, `SURGE_STEPS`,
  `SURGE_EXTRA`, `SURGE_RING`, `SURGE_POINTS`, and the pure
  `surge_legs(zone) -> [bool; 3]` (teach, test, twist).
- `FRACTURE_GATE` is 3.

**Game seams** (owned by A, used by B and C):
- `Game::boss_ends`, collected each frame for the tally and the pops.
- `progress::RULES` is 11, with the keys of section 3.

**Music** (owned by C):
- `cues::stage_song(zone: u32) -> &'static str` (was `(lap, stage)`).
- `cues::boss_tempo` opens under `TEMPO_FINAL` until rage.
- `Game::music_prepare() -> Option<&'static str>`: the song to render
  at this gate.
- In `sandbox_ui::music`: `Music::prepare(song)` and
  `Music::release(song)`.

**Art functions** (owned by D, used by B):
- `sprites::hibit_r17`: `no_hit_lamp(lit: bool)`, `armour_pips()`, and
  `surge_band()` (the warning's hazard band).
- `palette::cast_ramps::DART`: reshaded, same name.

**Sound names** (owned by C): every new `Sound` maps to a name in
`sounds()`, and `every_sound_the_game_plays_exists_and_is_audible`
covers them. The new effects keep round 16's phone-band rule: at least
60 % of energy above 500 Hz, at most 5 % under 120 Hz.

| Name | When | Shape |
|---|---|---|
| `nohitlost` | `Sound::NoHitLost` | two falling square notes, 0.12 s, quiet (0.15): a lamp going out, not an alarm |
| `timebonus` | `Sound::TimeBonus` | a rising triangle run, 0.3 s |
| `surge` | `Sound::Surge` | a rising two-tone siren, 0.5 s, distinct from the boss's `warning` |
| `surgeend` | `Sound::SurgeEnd` | the `bank` arpeggio's first three notes, 0.25 s |

### 5.3 Merge rules

- Track A merges first in each phase. B, C and D rebase on the
  integration branch and merge after.
- Nobody edits another track's files. A missing hook is a one-line
  request to its owner.
- Each track runs `checks.sh -p skyfire-core -p skyfire` before it
  merges (track C adds `-p sandbox-ui`, and the full script if it
  touched `sandbox-ui`). The lead runs the full script at each phase's
  end.

## 6. Probes (lead)

The probes live in `crates/skyfire-core/src/tests/round17.rs`, all
`#[ignore]`, run by hand:

    flock target/.round4-build.lock cargo test -p skyfire-core --release <probe> -- --ignored --nocapture

with `SKYFIRE_PROBE_SEEDS=200`.
- **Pilots.** `SKYFIRE_PROBE_PILOT` gains `mid3` and `mid4` (the greedy
  bot at lapse 0.3 and 0.4), the human stand-ins at the boss.
- **`probe_boss_build`.** Plain zone bosses by zone band (1-2, 3-5,
  6-10, 11 on) and by rank band. For each band it prints:
  - time to kill (p10, median, p90) and the cap's share;
  - NO-HIT by phase, by fight and over leg D;
  - hits and ships lost a fight;
  - escapes and their share (shed HP left out);
  - the mean time bonus.

  It also prints champions by tint against plain zones 3-10 (run with
  `SKYFIRE_PROBE_BEACON=take`), and the rank and synergies by zone.
- **`probe_wall`** (round 16's, through `probe_kit`): G9 to G11 and G19,
  plus G18 under `SKYFIRE_PROBE_GATE=rung`.
- **`probe_careers_r16`**: round 16's G12 and G13 as a watch (runs 2-4
  at least 90 % of run 1; under 160 helped at run 8). This round touches
  nothing in zone 1-2 play, so it must not move.
- **Music:** `print_the_mix` (track C) and the tests of G12 to G14.

### 6.1 Phase 0 baseline (measured, scratch copy of `84ec626`)

`probe_bosses_r16`, plain zone bosses, median time to kill:
- greedy: 21.1, 21.0, 23.5, 23.9, 22.2, 23.9, 22.4, 22.5, 23.6 and
  23.1 s, zones 1 to 10;
- safe: 26.1, 24.1, 27.5, 25.3, 25.4, 25.8, 24.5, 24.4, 25.3 and
  24.4 s.

Capped share 57.6 to 72.0 % (greedy). NO-HIT phases 82.0 to 92.1 %
(greedy), 82.9 to 96.6 % (safe). Safe zone bosses escape 28 of 650
(4.3 %); zones 1 and 2 8.4 and 10.5 %.

`probe_r17` (scratch), plain zone bosses:

| Pilot | Zones 1-2 / 3-5 / 6-10 time (p10 / p90 at 3-5) | Capped | NO-HIT phases / fights / any pay | Hits, ships lost a fight |
|---|---|---|---|---|
| Greedy | 21.1 / 23.2 / 22.6 s (20.3 / 26.4) | 61 / 70 / 71 % | 88 / 66 / 99 % | 0.41, 0.24 |
| `Mid3` | 21.0 / 22.9 / 24.3 s | 67 % | 81 / 54 / 97 % | 0.67, 0.47 |
| `Mid4` | 20.9 / 21.0 / - s | 65 % | 75 / 50 / 87 % | 0.90, 0.66 |
| Lapsing | 21.6 / - / - s | 59 % | 67 / 25 / 83 % | 1.39, 1.22 |

Champions, beacon `take`, zones 3-10, greedy:
- EMBER 22.9 s, 0.52 hits;
- QUICK 24.2 s, 0.48;
- GILT 36.6 s, 1.38;
- plain 23.0 s, 0.42.

`probe_wall`, ships lost a minute by zone 1 to 9:

| Pilot | Zones 1-9 | Zones 4-6 | Past 10 / 14 / cap | Reach zones 2 / 4 |
|---|---|---|---|---|
| Greedy | 0.94, 0.39, 0.33, 0.14, 0.26, 0.34, 0.49, 0.46, 0.66 | 0.24 | 19 / 3 / 0 | 97 / 70 |
| Aiming | 0.88, 0.37, 0.31, 0.15, 0.23, 0.31, 0.37, 0.46, 0.56 | 0.23 | 29 / 3 / 0 | 106 / 78 |
| Safe | 0.36, 0.54, 0.47, 0.22, 0.33, 0.52, 0.48, 0.66, 0.61 | 0.34 | 12 / 2 / 0 | 167 / 78 |

- **G18.** Greedy, rung policy: banked over dived on, medians, 0.96.
- **Zone length.** Greedy zones 4-10: 2.97 to 2.99 min.
- **The critique's 0.23 for zone 6** is zone 5's figure; zone 6 is 0.31.
  The goal (G9) uses zones 4-6 together.

`print_the_mix` (main checkout):

| Loop | RMS dBFS | Shot full / phone dB over |
|---|---|---|
| `stage@3` | -22.1 | +0.9 / +4.7 |
| `stage@5` | -21.5 | +0.4 / +3.7 |
| `boss@3` | -20.3 | -0.9 / +4.8 |
| `boss@4` | -20.1 | -1.0 / +4.4 |
| `boss@5` | -18.9 | -2.3 / +4.1 (range 2.4 dB) |

Memory: 5 634 510 samples, against the 6 291 456 budget.

### 6.2 Probes by phase

| Phase | Probe | Goals | Pass |
|---|---|---|---|
| 0 | `probe_bosses_r16`, `probe_wall`, `probe_boss_build` on the stubs | - | reproduce 6.1 to the digit |
| 1 (A) | `probe_boss_build` (beacon `left` and `take`), `probe_careers_r16` | G1-G8; round 16's G12, G13 | G1-G8 met; careers unmoved; G10 printed, not judged |
| 1 (C) | `round17_sound.rs` | the new effects' phone band | at least 60 % over 500 Hz, at most 5 % under 120 Hz |
| 2 (A) | `probe_wall` (dive and rung), `probe_boss_build` | G9-G11, G18, G19; G1-G8 kept | all met; the surge schedule (teach, test, twist) against all legs |
| 2 (C) | `print_the_mix`, music tests | G12-G14 | met by test |
| 3 (B, D) | screenshots in both layouts, the deuteranopia check, the text-size test | G15-G17 | met by test; looked at in screenshots |
| 4 | everything above at 200 seeds; G10 and G18 at 1 000 | all | each met, or the miss explained in 6.3 |

### 6.3 Results by phase

#### Phase 1 (merge `skyfire-r17-p1-merge`, 200 seeds)

The merge moved no rules number: every figure below is track A's.
`probe_boss_build`, plain zone bosses, beacon `left`:

| Pilot | Zones 1-2 / 3-5 / 6-10 time (p10 / p90 at 3-5) | Capped, zones 3-10 | NO-HIT fight prize, all zones | Hits, ships lost a fight (all) | Time bonus mean, zones 1-2 / 6-10 |
|---|---|---|---|---|---|
| Greedy | 20.0 / 16.7 / 12.1 s (13.1 / 20.6) | 46.6 % | 84.3 % | 0.20, 0.12 | 2 140 / 71 408 |
| `Mid3` | 20.2 / 17.1 / 12.3 s | 50.6 % | 68.3 % | 0.42, 0.28 | 2 135 / 62 817 |
| `Mid4` | 20.6 / 16.4 / 11.9 s | 53.7 % | 51.7 % | 0.77, 0.52 | 1 937 / 64 948 |

- **G1** met: zones 6-10 12.1 s (at most 15); zones 3-5 3.3 s under
  zones 1-2.
- **G2** met: the lowest p10 of any band and bot is 11.5 s (`Mid4`
  zones 6-10).
- **G3** met: 20.6 / 13.1 = 1.57.
- **G4** met: 46.6 %.
- **G5** misses the lapse 0.3 band by a hair: `Mid3` 68.3 % (at most
  65), greedy 84.3 % (at most 85). Human check 1 decides.
- **G6** met: 71 408 / 2 140 = 33, with the depth multiplier.
- **G7** by test; greedy escapes no plain zone boss in 200 runs.
- **G8** met, beacon `take`, greedy, zones 3-10: EMBER 23.8 s, QUICK
  24.4 s, plain 12.9 s, so 1.85x and 1.89x; hits 0.49 and 0.38 over
  0.17, so 2.9x and 2.2x. GILT 36.5 s.

`probe_wall` (printed, judged after phase 2):
- **G9** not met yet: ships lost a minute, zones 4-6, greedy 0.18
  (zone 3 0.34), aiming 0.17 (zone 3 0.33). Phase 2's surge is for
  this.
- **G10** greedy past zone 10 / 14 / the hour cap 26 / 6 / 1 (target
  at most 30 / 10 / 0); reaching zones 2 / 4 96 / 64. As 1 predicted,
  the cap alone loosens it; it waits on pick 4.
- **G11** greedy 2.9, aiming 3.6.
- **G19** greedy zones 4-10 2.77 to 2.88 min.

`probe_careers_r16`: level pilots runs 2/3/4 103 / 121 / 109 % of run
1, still helped at run 8 156; rookies 72 / 61 / 51 %.

The game: a real zone boss fall plays `timebonus` once in the tally
and `nohitlost` once on the first bomb; an escape plays no
`timebonus`. The tally shows TIME and NO-HIT rows, and the font's new
`%` says `ESCAPED 70%` and `70% PAID`.

#### Phase 2 (merge `skyfire-r17-p2-merge`, 200 seeds)

The merge moved no rules number: every figure below is track A's and
track C's, to the digit. The surge is on every fight leg from zone 4,
with rings; fractures come from gate 3.

`probe_wall` (beacon `left`; G18 under `SKYFIRE_PROBE_GATE=rung`):

| Pilot | Ships lost a minute, zones 3 / 4 / 5 / 6 | Zones 4-6 | Zones 9-12 over 4-6 | Past 10 / 14 / cap | Reach zones 2 / 4 |
|---|---|---|---|---|---|
| Greedy | 0.34, 0.26, 0.43, 0.49 | 0.39 | 2.0 | 13 / 0 / 0 | 96 / 65 |
| Aiming | 0.33, 0.33, 0.38, 0.29 | 0.33 | 2.0 | 22 / 3 / 0 | 105 / 74 |
| Safe | 0.46, 0.38, 0.44, 0.46 | 0.42 | 1.9 | 8 / 0 / 0 | 167 / 78 |

- **G9** met: aiming zones 4-6 0.33 (zone 3 0.33); greedy 0.39 (zone
  3 0.34).
- **G10** met: greedy 13 / 0 / 0 (at most 30 / 10 / 0); reaching zones
  2 / 4 96 / 65 (at least 85 / 60).
- **G11** met: greedy 2.0, aiming 2.0.
- **G18** met: greedy, rung policy, banked over dived on 1.07 (median).
- **G19** met: greedy zones 4-10 2.77 to 2.90 min.

`probe_boss_build` (kept from phase 1):
- **G1** met: greedy 20.0 / 16.9 / 12.3 s.
- **G5** as phase 1 judged it, waiting on human check 1: fight prize
  `Mid3` 62.3 %, greedy 80.8 %.
- **G8** met, beacon `take`, greedy, zones 3-10: EMBER 23.7 s, QUICK
  24.4 s, plain 13.7 s, so 1.73x and 1.78x (track A's 1.79x from
  unrounded medians).

`probe_careers_r16`: level pilots runs 2/3/4 103 / 121 / 109 % of run
1, still helped at run 8 156; rookies 72 / 61 / 51 %. Unmoved.

Music (`print_the_mix`, the music tests):
- **G12** by test: Crosswind from zone 3, Ion Storm from 5, Far Signal
  from 9; the boss steps up under rage.
- **G13** met: the shot over `boss@3` / `boss@4` / `boss@5` +1.5 /
  +1.4 / +0.3 dB full band; phone +4.8 / +4.5 / +4.1. Every deep loop
  at least +0.9 full and +3.4 phone.
- **G14** met: peak 6 340 110 samples (24.2 MiB), one deep song held
  at a time.

The game: a run on zone 4's leg A flown through `Game::step` shows
SURGE once, lays the band in the warning, plays `surge` once, pops
the pot in words and plays `surgeend` once for a paid pot; a ship
lost in the window pops POT LOST. A hunter bot with ships kept from
zone 3 to zone 10 (6 seeds, about 90 000 steps each) heard no sound
twice in a step, held no banner 10 s, heard Crosswind, Ion Storm and
Far Signal switch at zones 3, 5 and 9 with no silent wave step, and
had a `surgeend` for every paid pot. When the warning comes while
SHIP DOWN shows (2 of about 14 surges a run), SURGE waits behind it
and shows late, and once in 6 runs it expired unseen (phase 3).

#### Phase 3 (merge `skyfire-r17-p3-merge`, 200 seeds)

Tracks B (screens), C (music) and D (art) merged with no conflict, and
`skyfire-core` is untouched: every rules number below matches phase 2
to the digit.

| Goal | Phase 2 | Phase 3 |
|---|---|---|
| G1 greedy plain zone boss, zones 1-2 / 3-5 / 6-10 | 20.0 / 16.9 / 12.3 s | 20.0 / 16.9 / 12.3 s |
| G5 fight prize, `Mid3` / greedy | 62.3 / 80.8 % | 62.3 / 80.8 % |
| G8 greedy, beacon `take`: EMBER / QUICK / plain, zones 3-10 | 23.7 / 24.4 / 13.7 s | 23.7 / 24.4 / 13.7 s |
| G9 ships lost a minute, zones 4-6, greedy / aiming | 0.39 / 0.33 | 0.39 / 0.33 |
| G10 greedy past zone 10 / 14 / cap; reach 2 / 4 | 13 / 0 / 0; 96 / 65 | 13 / 0 / 0; 96 / 65 |
| G11 greedy / aiming | 2.0 / 2.0 | 2.0 / 2.0 |
| G18 greedy, rung, banked over dived on (median) | 1.07 | 1.07 |
| G19 greedy zone length, zones 4-10 | 2.77-2.90 min | 2.77-2.90 min |
| Careers, level pilots runs 2/3/4; helped at run 8 | 103 / 121 / 109 %; 156 | 103 / 121 / 109 %; 156 |

- **G15** met (track D): the reshaded dart has 212 of 236 CRIMSON
  pixels (frame 0, 90 %) and 200 of 224 (frame 1, 89 %) at 3:1 or more
  against SKY 0-3 under deuteranopia (was 65 %). Pinned by
  `the_dart_reads_on_the_sky_as_a_deuteranope_sees_it`.
- **G16** met upright (track B): the champion tag, the beacon pay and
  the plate's armour time draw at 1.5x, 16.0 CSS px on a 390-wide
  phone (was 10.7); sideways the canvas is height-bound, 12.2. Map
  stop names stay at scale 1 (the lead's decision; human check 7).
- **G17** met: pods pass behind the plate and the tally; a two-line
  plate stands whole over the tally box; the beacon line reads
  `+1 POD  X2 SCRAP/NO-HIT` and fits the map's foot; links stop
  `LINK_CLEAR` under the boss name on 50 seeds; the README gives
  DANGER as 0 to 10, then up to 16 at zones 3 to 13, with the meter's
  colours (`the_readme_gives_the_danger_range_the_hud_shows`).
- **The tally and the pods** (glue): the tally now goes once its count
  is done and the salvage's pods rest, at most `TALLY_SHOW`. In a real
  zone 3 fall the pods rest at tally age 156, so the box goes at 156
  in both layouts, where it held to 220 (1.07 s over resting pods).
  The full count shows for 6 steps (0.1 s); the rows are read as they
  climb. `timebonus` still plays once.
- **SURGE after a ship loss** (track B): the warning now cuts a live
  SHIP DOWN once it has opened, so the phase 2 late and lost SURGEs
  are gone (`a_surge_warning_cuts_ship_down_and_never_waits_it_out`).
- **G14** (track C): Acid Drive is deferred like the deep songs, and
  one stage song is held at a time. The true peak, renders in flight
  over two runs to zone 12, is 6 057 870 samples (23.1 MiB, was
  28.9 MiB with the in-flight buffers counted); steady 4 646 670
  (17.7 MiB). Both under 25 MiB.
- **Music** (`print_the_mix`) unmoved: G13's shot over `boss@3` /
  `boss@4` / `boss@5` +1.5 / +1.4 / +0.3 dB full band, phone +4.8 /
  +4.5 / +4.1; every deep loop at least +0.9 full and +3.4 phone.

Left for phase 4: the champion crown (`draw/plate.rs` `MARK`) is still
8-bit art in logical px; whether the tally's 0.1 s of full count reads
(human check 7); G5 still waits on human check 1.

#### Phase 4 (lead, `skyfire-r17-p4-lead`, 200 seeds)

Every probe ran at `SKYFIRE_PROBE_SEEDS=200`, G10 and G18 included:
the user's standing rule is 200 seeds always, so the 1 000 of 6.2 was
not run. No rules number moved, and none needed tuning: every rules
figure matches phase 3 to the digit (`probe_boss_build` greedy, `mid3`,
`mid4`, beacon `left` and `take` with greedy and aiming, and safe and
lapsing for G7; `probe_wall` dive and rung; `probe_careers_r16`;
`print_the_mix`).

**The tally's count time.** Phase 3 left the full count on screen for
6 steps (0.1 s), since the count ran 150 steps and the pods rest at
156. Now the count runs `TALLY_STEPS` 150 -> 105 (1.75 s, ticks every
4 steps as before) and holds its full numbers at least `TALLY_HOLD`
45 steps (0.75 s, new); the box goes on the first step that the hold
is over and the pods rest, at most `TALLY_SHOW` (220, unchanged). A
real fall's pods rest at age 156 in every zone 1 to 12 (measured), so
the box still goes as they land, at 156, and the full count shows 51
steps (0.85 s). `timebonus` still plays once, at age 60, inside the
count. `the_tally_ends_once_counted_and_its_pods_rest` now asserts the
box goes as the pods rest (not after) and that the full count is up at
least 45 steps.

**Final goals.**

| # | Goal | Target | Final (200 seeds) | Verdict |
|---|---|---|---|---|
| G1 | The build shortens the boss | zones 6-10 at most 15 s; zones 3-5 at least 3 s under zones 1-2 | greedy 20.0 / 16.9 / 12.3 s | met |
| G2 | The floor keeps it readable | p10 at least 10 s; CADET at least 6 s | lowest p10 11.5 s (greedy zones 11 on); CADET 7.2 s by test | met |
| G3 | The build is felt inside a zone | p90 over p10, greedy zones 3-5, at least 1.5 | 21.1 / 13.0 = 1.62 | met |
| G4 | The cap stops swallowing the gun | at most 50 % | greedy zones 3-10 47.1 % | met |
| G5 | NO-HIT is a feat | `Mid3` at most 65 %, greedy at most 85 % | fight prize 62.3 / 80.8 % (`Mid4` 45.7 %) | met by bots; human check 1 decides |
| G6 | A faster kill pays | zones 6-10 over 1-2 at least 2 | 93 193 / 2 140 = 43.5 (depth and fractures included) | met |
| G7 | An escape pays its share | exact by test; safe zone 1-2 escapes under 10 % | by test; safe zone 1-2 escapes 24 of 262 ended (9.2 %), mean share 0.85 (0.83 all zones) | met |
| G8 | Champions carry risk | EMBER and QUICK at least 1.5x time and hits | greedy 1.73x / 1.78x time, 2.2x / 2.4x hits; aiming 1.85x / 1.88x, 3.2x / 2.9x | met |
| G9 | The middle is no calmer than zone 3 | aiming zones 4-6 at least zone 3's | aiming 0.33 (zone 3 0.33); greedy 0.39 (0.34) | met |
| G10 | Deep runs still end, no new early wall | at most 30 / 10 / 0; reach at least 85 / 60 | greedy 13 / 0 / 0; reach 96 / 65 | met (200 seeds, not 1 000) |
| G11 | Depth still climbs | at least 1.5 | greedy 2.0, aiming 2.0 | met |
| G12 | Deep runs hear new music | 3 songs by zone 9; a rage step always | by test (`round17_sound.rs`) | met |
| G13 | The shot is heard over the boss | at least 0 dB full; phone at least +3 dB | `boss@3/4/5` +1.5 / +1.4 / +0.3 dB; phone +4.8 / +4.5 / +4.1 | met |
| G14 | The music fits a phone | at most 25 MiB | peak 23.1 MiB in flight, steady 17.7 MiB (phase 3, by test) | met |
| G15 | Darts read under deuteranopia | at least 80 % | 90 / 89 % (frames 0 / 1) | met |
| G16 | Phone text | at least 14 CSS px | 16.0 upright; 12.2 sideways (the canvas is height-bound) | met upright; sideways explained, human check 7 |
| G17 | Screen defects gone | 0 | 0, by test and README | met |
| G18 | BANK is not broken (watch) | 0.7 to 1.3 | greedy, rung, median 1.07 | met (200 seeds, not 1 000) |
| G19 | A zone stays a session (watch) | at least 2.75 min | greedy zones 4-10 2.77 to 2.90 min | met |

- **Careers** (round 16's G12, G13): level pilots runs 2/3/4 103 / 121
  / 109 % of run 1, 156 still helped at run 8; rookies 72 / 61 / 51 %.
  Unmoved.
- **Docs.** The README's Skyfire paragraph is trimmed (the danger
  range, the surge, the boss's armour, time and NO-HIT, the champion's
  cap and the songs each said in fewer words; the test of its danger
  range holds). `skyfire-core`'s module doc names the zone boss's pods
  (3, was "two"), the build-scaled armour, the time bonus, NO-HIT, the
  escape share and the surge; the warden's escape now says it pays its
  share (was "no points"). The game's module doc had surges shedding
  rings "from zone 5" (it is from zone 4) and named only Acid Drive.
- **The champion crown** is the gfx-agent's (`skyfire-r17-p4-d`),
  merged by the lead.
- **Checks** on `skyfire-r17-p4-lead`: `checks.sh` all 6 steps pass,
  2 911 tests passed, 0 failed. Screenshots of every round 17 screen in
  both layouts, with a montage per layout, are in the session scratch
  folder (`skyfire-r17-p4-lead/shots/`).

## 7. Risks

- **Bots are not people.**
  - G5 (NO-HIT) and the surge's effect are measured on bots that dodge
    far better than people. The lapse 0.3 pilot is a stand-in.
  - If people find whole-fight NO-HIT routine, the whole-leg rule (the
    `leg D` column of 2.1) is the measured fallback.
  - If people find the surge unfair, its first fallback is no rings in
    zone 4 and 5.
- **The cap alone makes runs easier** (26 / 7 / 1 past zone 10 / 14 /
  the hour cap). Phase 1's merge will show G10 failing. It is judged
  after phase 2, and if phase 2's levers are cut, `ARMOR_RANK_STEP`
  falls back to 30.
- **The deep boss becomes a 12 s floor for every full build.** It is the
  readable minimum the user set. Champions are where a deep pilot finds
  a long fight.
- **Fractures from gate 3** give a weaker build its first fracture card
  one zone sooner. Greedy reach to zone 4 holds G10 (70 -> 67). The safe pilot's
  reach to zone 5 falls from 69 to 65 (measured with the full candidate).
- **BANK (not picked).**
  - The candidate moves G18 from 0.96 to 1.26, near the top of the band.
    The earlier fractures make diving on riskier, so banking at FIRST
    LIGHT pays relatively more.
  - Whether BANK is a real choice for strong pilots stays deferred, as
    the user decided. Phase 4 watches G18 at 1 000 seeds.
- **Zone length.** The faster deep boss takes about 10 s off a deep
  zone (greedy 2.77 to 2.90 min). Round 16 rejected a longer leg D
  because it thinned reach. G19 watches it, and round 16's human check 6
  still decides.
- **Music memory on phones.** On the web every held sample is twice in
  memory: the f32 buffer and the AudioBuffer. Rendering on demand at the
  gate needs the progressive render to finish while the pilot reads the
  gate. If a song is not ready when its zone starts, the last song plays
  on, never silence (track C test).
- **Records round 11** resets every visible best. The old ones stay in
  the LOG as `R10`.
- **Scope.** Phase 3 is small, and phase 2 is the first to cut:
  - the surge's pot pay;
  - then song D (zones 9 on would replay C).

## 8. Human checks

Ranked by what each could change (phase 4: at most eight, with the
checks the tracks raised folded in). Bots cannot answer any of them.

1. **A strong build at a zone 5 or later boss, on a phone.** Sets G5
   and whether the whole-leg NO-HIT fallback is needed (decision 1).
   - Does it fall clearly faster than the zone 1 boss did, and is a
     12 s fight still readable (three phases, their plates)?
   - The NO-HIT lamp: is it read at a glance as "the prize is still
     alive", and does its going out (with `nohitlost`) sting without
     feeling like a punishment? Bots keep it on 62 % (`Mid3`) to 81 %
     (greedy) of fights: is it a feat for a person?
   - The armour pip and `ARMOUR 14S`: does the plate say "your build
     shortens this", and does the number feel earned as the run grows?
2. **Zones 4 to 6 on a phone, with surges.**
   - Does the middle feel busier, and is the SURGE warning read in
     time: the hazard band at the top and its march, the banner, the
     siren?
   - SURGE right after a ship is lost: the warning now cuts SHIP DOWN.
     Is that read as one event after another, or as a flicker?
   - Does the pot pull the player forward, or do they hide until it
     ends?
3. **A phone speaker, past zone 9 in a fractured run.** With the
   listening guide (`scratchpad/skyfire-r17-p3-c/listening-guide.md`,
   WAVs in `skyfire-r17-p2-c/wavs/`).
   - Do Crosswind (zone 3), Ion Storm (5) and Far Signal (9) each feel
     further from home, and does any line recall a tune you know?
   - The lighter boss bass (110 Hz high-pass, kick on E2): does the
     boss still sound heavy, is the rage heard as a climb, and are the
     player's own shots heard over it?
4. **One EMBER and one QUICK champion in the same run as plain
   bosses.** Do they feel clearly harder and longer, and is the pod
   worth it? The x4/3 fallback of 2.3 waits on this.
5. **A fresh save, five cautious NORMAL runs.** When a zone 1 or 2 boss
   escapes, an escape pays about 75 to 85 % of a kill's points on
   average (the share destroyed).
   - Does `ESCAPED 70%` with its pay read as fair, and as a reason to
     come back stronger, or does it make escapes feel nearly free?
   - At the gate, is the escape line on the panel read before BANK or
     DIVE?
6. **The tally after a zone boss falls.** The count now runs 1.75 s
   and holds its full numbers at least 0.75 s (0.85 s in a zone 3
   fall) before the box goes as the pods land. Are TIME and NO-HIT read
   before it goes, and does the box leave in time to see the pods?
7. **Text at arm's length, on a phone in daylight.** The champion tag,
   the beacon's two pay lines and the plate's armour time (1.5x, 16 CSS
   px upright, 12.2 sideways), and the map's stop names left at scale
   1: are they read, or must they grow too?
8. **A deuteranope player, or a CVD filter on a real phone.** Do the
   reshaded darts read on the sky and stand apart from the sweepers?

Dropped from the ranked list (still a watch, not picked): a skilled
player banking at FIRST LIGHT and gate 3 (G18 met by the bots at 1.07).

## 9. Decisions

1. **What NO-HIT is** (pick 1)
   - One prize for the whole zone boss fight, 10 000 times the depth,
     with a lamp on the plate (recommended; measured 63 % for the lapse
     0.3 pilot, 80 % greedy).
   - One prize for the whole of leg D, the waves and the boss (42 % and
     54 %). A harder feat, but it no longer reads as the boss's.
   - Per phase as today, smaller (2 000 each). Still routine: something
     pays on 97 % of fights.
2. **How the middle gets busier** (pick 4)
   - The SURGE, and fractures from gate 3 (recommended). Measured:
     aiming zones 4-6 0.33 ships a minute, G10 13 / 0 / 0. The surge is
     the event a person sees; the earlier fractures are what the bots
     feel.
   - The SURGE alone. An event, but measured 0.22, and the cap's easier
     runs go unchecked (25 / 5 / 0 past zone 10 / 14 / cap).
   - Fractures from gate 3 alone. Measured 0.30, with no event in the
     middle to see.
3. **The deep boss's climb and the music's memory** (pick 2)
   - The boss opens one step under its rage, new songs render at the
     gate before their zones, 25 MiB budget (recommended; no new boss
     variant, 24.2 MiB at peak).
   - A new 200 BPM rage step for the boss (18 frames a beat, 423 360
     samples). All songs held at once: about 38 MiB, a 40 MiB budget.
   - One new song only (zones 5 on), every boss and stage step held as
     today: 27.4 MiB, a 28 MiB budget; zone 9 sounds like zone 5.
4. **A warden that escapes** (pick 3: "a pod comes only on a kill")
   - It pays its share and keeps today's one pod (recommended; measured
     without it: safe runs reaching zone 4 fall from 78 to 68).
   - It pays its share and leaves no pod, the pick's rule word for word.

Decided by this plan, not open: champions keep the full cap (2.3, the
x4/3 cap a fallback); the README, not the HUD, changes for DANGER
(2.7); rules round 11 (3).

### Decided (2026-12-10)

1. NO-HIT is one prize for the whole zone boss fight, 10 000 times the
   depth, with a lamp on the boss plate; the per-phase pay goes.
2. The middle gets the SURGE on fight legs from zone 4, and fracture
   cards from gate 3.
3. The boss opens one step under its rage; each band's stage song
   renders at the gate before its zones and is released behind; music
   memory budget 25 MiB.
4. An escaped warden pays its share and keeps its one pod.
