# Skyfire round twelve: the newcomer's real cliff is the pilot's, not the sector's

**Status (2026-12-07):** built as decision 1 A and 3 A (part P and part
D; section 10, "As built"). The numbers of sections 1 to 9 come from
throwaway probes on a scratch copy of the core at 84ef4ab (master
99d5dd7 plus the round eleven critique; section 8); section 10 has the
real code's.

The game-critic's round eleven critique
(`reviews/skyfire-critique-round11.md`, branch
`skyfire-critique-round11`, PR #121, verdict **Recommended**) ranks four
problems and two small ones. This plan takes problem 1; the ui-expert
plans problems 2 to 4 and the small ones (Space after a mouse click on
a bay, lap news crossed by the first wave, the silent tap during a
light-up, `WIN AT NORMAL` twice, the call outline on the last row)
separately in `plans/claude/ui/`.

1. **The newcomer still dies at the same door, and practice does not
   move it.** The rookie-shield bot at lapse 0.6 ends 45 of the 79 runs
   that reach sector 4 there (57 %); 22 of those 45 had already earned
   the extra ship. At lapse 0.4 sector 4 is still the commonest end.
   The critic infers the cause: act two opens just as the rookie
   shields stop, so each ship goes from two hits to one; and the
   newcomer's median run (46 050) never reaches the 60 000 ship.

**Fixed by the user, not reopened:** the gun cap (`MAX_LEVEL` 1); three
families; `PLATE_FROM` 3; round nine's gear grace; round ten's HOUND
and act-two easing; `EXTRA_SHIP_FIRST` 60 000 (round eleven); the
route; the game stays clearly harder than round seven; no new
meta-progression. **Binding:** round eight's decision 7 (no newcomer
aid), reaffirmed as round eleven's decision 3 A. Section 3's options
say which respect it; one option reopens it and is marked so.

**Four results to read first.**

- **The critic's inference holds for a third of the jump, not all of
  it.** Holding the rookie shields through sector 4 (a probe, not a
  proposal) cuts the rookie 0.6 bot's sector 4 ends from 57 % to 37 %
  of arrivals, and its ships lost in act two's opening from 1.65 to
  1.40 a fight. But sector 2 costs it 0.98, so of the rise from act one
  to act two (+0.67 ships a fight) the shields' stop is about +0.25 and
  harder fights are +0.42. With the shields held, runs end one fight
  later, in sectors 5 and 6, and lap 1 clears move 4 -> 5. With no
  respawn shields at all, sector 4 still ends 65 % of the (fewer) runs
  that reach it. Sector 4 is the first fight every path must take in
  act two. It is where the stock runs out, cliff or no cliff (2.1).
- **The bot the critic measured is not the newcomer the game makes.**
  The probes give every run rookie shields. The game gives them only
  until a NORMAL run first reaches sector 3 (`Game::launch_shielded`,
  `progress.normal < LAUNCH_SHIELD_SECTOR`), and that run says `ROOKIE
  DAYS OVER`. In a career of 8 runs at lapse 0.6, 101 of 200 pilots
  lose the shields after run 1, and only 29 still have them at run 4.
  Their next runs end in sectors 1 and 2 (run 6: 110 and 64 of 200),
  and the median run scores 43 050, then 26 950, 21 050, 14 750. The
  pilot's real cliff is the one-run graduation, and it hits before
  act two (2.2).
- **Practice is measured against that cliff.** A pilot who learns
  (lapse 0.6 falling to 0.3 over 8 runs) scores a median 43 050 on run
  1, then 29 900, 25 650 and 21 400 on runs 2 to 4. It takes until run
  8 (36 750) to come back near run 1. So "practice does not move it" is
  true in the game too, but the door is sectors 1 and 2 without
  shields, not sector 4 (1 030 of the career's 1 510 failed runs end
  there, 190 in sector 4).
- **No rule that respects decision 7 meets the target.** Universal
  rules (a shield for everyone at act two's opening, longer blinking
  after a loss, and round eleven's top-ups, last-ship shields and
  earlier ships) either leave the newcomer where it is or give the
  practised bots 8 to 20 more wins, past the "within 6" band (2.3).
  Only a change to how the rookie shields end moves the newcomer
  without moving the practised bots' rows. That reopens decision 7,
  and section 3, option C, says so.

Sources for every number:

- `crates/skyfire-core/src/lib.rs`: `LAUNCH_SHIELD_UNTIL`,
  `Field::launch_shield`, `Field::tick` (respawn shields: `rookie`,
  `shielded`), `INVULNERABLE_STEPS`, `SHIELD_GRACE`,
  `Field::start_stage`, `act_two_fights`, `ACT_TWO_EASE`,
  `EXTRA_SHIP_FIRST`, `check_extra_life`.
- `games/skyfire/src/game.rs`: `LAUNCH_SHIELD_SECTOR`,
  `Game::launch_shielded`, `Game::rookie_days_over`, `ROOKIE_LINE`,
  `ROOKIE_DONE_TIP`, the run start (`rookie_run`);
  `games/skyfire/src/game/progress.rs` (`Progress::normal`, `heat`);
  `games/skyfire/src/game/hangar.rs` (`DAILY_FROM_NORMAL`, the pinned
  `REACH SECTOR 3` goal in `goals`).
- `crates/skyfire-core/src/tests.rs` (`probe_metrics`,
  `probe_careers`) and `tests/bots.rs` (`bot_run_field`, the lapse).
- The probes of section 8.

## 1. Targets

**Bots.** As in round eleven: greedy (lapse 0.2), safe, aiming, and
the rookie rows (the greedy bot at lapse 0.6, 0.4 or 0.2 with rookie
shields on every run, lap 1 only; `probe_metrics` with
`SKYFIRE_PROBE_LAUNCH_SHIELD=1`). Seeds 1 to 200. New this round, the
**career** (section 8's `probe_r12_careers`): 200 pilots, 8 lap 1 runs
each on seeds `1000 + 37c + i` (`probe_careers`' seeds). Each run is a
rookie run while the game's rule says so. The lapse is fixed (0.6, 0.4
or 0.2), or falls evenly over the 8 runs ("learning", 0.6 to 0.3). The
career is the newcomer the game makes, so it is the main measure; the
rookie rows stay as the critic's measure.

| # | Measure | Round 7 | Now (round 11) | Target |
|---|---|---|---|---|
| N1 | Learning career: median score of runs 2, 3, 4 against run 1 | | 29 900, 25 650, 21 400 against 43 050 (69, 60, 50 %) | each at least 75 % of run 1 |
| N2 | Learning career: lap 1 clears over 1 600 runs; failed runs ending in sectors 1 and 2 | | 90; 1 030 of 1 510 | report (higher; lower) |
| N3 | Rookie 0.6, every run (the critic's row): sector 4 ends / reach | 22 / 88 (25 %) | 45 / 79 (57 %) | under sector 2's 45 % |
| N4 | Rookie 0.6 and 0.4, every run: act two's opening ends / reach; clears | ; 33 and 76 | 57 / 102 (56 %), 72 / 156 (46 %); 4 and 31 | lower; clears stay far under round 7's |
| P1 | Lap 1 wins, greedy / safe / aiming (no rookie shields) | 77 / 98 / | 62 / 54 / 57 | within 6 of now |
| P2 | Practised career (lapse 0.2): clears over 1 600 runs; rookie runs | | 514; 213 | clears within +10 %; rookie runs under 2 a pilot (400) |
| F1 | Losses while the bot looked; bullets under 20 steps old | | at most 4 per bot and sector; 0 | unchanged (no rule touches threats) |

N1 is the newcomer's "one more go" as the game really deals it. N3 is
the critic's row. P1 and P2 are the user's "clearly harder than round
seven" and "not easier for the practised".

## 2. Diagnosis (probes)

### 2.1 The shield cliff, tested directly

The rookie rows (shields on every run), 200 seeds; only
`LAUNCH_SHIELD_UNTIL` changes. "Ships a fight" is ships lost over runs
reaching that fight (sector 2; act two's opening).

| Rookie respawn shields | r0.6 s4 ends / reach | r0.6 opening | r0.6 ships a fight s2; opening | r0.6 clears; failed runs ending s5+ | r0.4 s4; clears | r0.2 s4; clears |
|---|---|---|---|---|---|---|
| none (first ship only) | 31 / 48 (65 %) | 31 / 55 (56 %) | 1.22; 1.71 | 2; 15 / 198 | 31 / 83 (37 %); 24 | 32 / 148 (22 %); 81 |
| **sectors 1-2 (now)** | **45 / 79 (57 %)** | **57 / 102 (56 %)** | **0.98; 1.65** | **4; 30 / 196** | 56 / 124 (45 %); 31 | 33 / 170 (19 %); 96 |
| sectors 1-3 | 46 / 84 (55 %) | 52 / 102 (51 %) | 0.98; 1.57 | 5; 33 / 195 | 53 / 132 (40 %); 34 | 32 / 178 (18 %); 103 |
| sectors 1-4 | 31 / 84 (37 %) | 40 / 102 (39 %) | 0.98; 1.40 | 5; 48 / 195 | 39 / 132 (30 %); 35 | 22 / 178 (12 %); 111 |
| all of lap 1 | 31 / 84 (37 %) | 40 / 102 (39 %) | 0.98; 1.40 | 11; 42 / 189 | 39 / 132 (30 %); 50 | 22 / 178 (12 %); 124 |

Rookie 0.6 hits a minute by sector (now): 3.52, 2.89, 3.08, 3.60,
3.47, 3.32. Danger at the start: 0, 1, 4, 5, 7, 8.

**Finding.** The critic is right that the shields' stop feeds the
pile: held through sector 4, sector 4's share falls 20 points. Two
things limit it, though:

- Shields to sector 3 change nothing at sector 4 (55 %), because half
  the runs dock in sector 3 and open act two in sector 4.
- The shields do not halve the losses. A shield protects only a
  respawned ship, for one hit, and the ship it saves still meets the
  rest of the fight. Held shields take act two's opening from 1.65 to
  1.40 ships a fight, while sector 2 costs 0.98. The rest of the rise
  is the fights: danger 1 to 2 against 4 to 5, and 25 % more hits a
  minute.

Held shields send the pile one fight on (failed runs ending past
sector 4: 30 -> 48) and lift clears by one. With none, sector 4's share
of arrivals rises (65 %): sector 4 is the attrition point whatever the
shields do.

### 2.2 The cliff the game actually deals: one run of shields

`Game::launch_shielded` gives rookie shields while `progress.normal`
(the furthest NORMAL sector) is under 3. The run that first reaches
sector 3 shows `ROOKIE DAYS OVER`, and every later run starts with
three bare ships. The hangar even pins `REACH SECTOR 3` as the
newcomer's goal. Careers (200 pilots, 8 runs, the game's rule):

| Run | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Lapse 0.6: still rookie | 200 | 101 | 52 | 29 | 18 | 8 | 6 | 6 |
| Lapse 0.6: ends in s1; s2; s4 | 12; 89; 36 | 66; 72; 31 | 82; 70; 21 | 101; 63; 16 | 113; 47; 16 | 110; 64; 9 | 103; 66; 16 | 109; 61; 13 |
| Lapse 0.6: median score (thousands) | 43 | 27 | 21 | 15 | 9 | 10 | 12 | 11 |
| Learning 0.6 -> 0.3: still rookie | 200 | 101 | 46 | 17 | 8 | 3 | 1 | 0 |
| Learning: ends in s1; s2; s4; clears | 12; 89; 36; 3 | 54; 74; 31; 3 | 72; 68; 27; 3 | 73; 69; 16; 8 | 68; 75; 16; 9 | 49; 96; 22; 14 | 39; 84; 21; 20 | 36; 72; 21; 30 |
| Learning: median score (thousands) | 43 | 30 | 26 | 21 | 25 | 27 | 28 | 37 |
| Lapse 0.2: median score (thousands) | 252 | 70 | 74 | 52 | 57 | 50 | 60 | 71 |

**Finding.** After run 1 the newcomer gets worse, not better, for
three to seven runs, and the deaths move from act two to sectors 1 and
2. In the learning career, sector 4 ends only 190 of 1 510 failed runs
(13 %), against 1 030 in sectors 1 and 2. The critic's human check 1
("five NORMAL runs with rookie shields") cannot happen for half of new
players: their shields end after one run. The extra ship does not reach
these runs either, since runs 2 to 7 score a median 21 000 to 30 000
against a 60 000 mark. The 22 of 45 sector 4 deaths that had earned it
are rookie-row runs (run 1's kind).

The practised pilot shows the same step (252 000 -> 70 000 from run 1
to run 2 at lapse 0.2). For it that is the intended rule: the shields
are training wheels it no longer needs.

### 2.3 Rules that respect decision 7 (universal), probed

200 seeds. Wins without rookie shields; rookie rows with them on every
run.

| Rule (every pilot) | Wins G / S / A | Greedy opening ends | Rookie 0.6 s4; clears | Plain lapse 0.6 run ends s1 |
|---|---|---|---|---|
| none (now) | 62 / 54 / 57 | 42 / 136 (31 %) | 45 / 79 (57 %); 4 | 100 of 200 |
| a shield at act two's opening | 77 / 66 / 65 | 30 / 136 (22 %) | 44 / 81 (54 %); 6 | 100 |
| a shield at every act two fight | 82 / 90 / 76 | 30 / 136 (22 %) | n/p | 100 |
| 2 s more blinking after a loss (`INVULNERABLE_STEPS` + 120) | 63 / 62 / 65 | 43 / 141 (30 %) | 48 / 82 (59 %); 5 | 91 |
| round eleven: shield on the last ship at act two fights | 69 / 53 / 58 | 40 / 136 | 44 / 77 (57 %); 3 | |
| round eleven: top-up to 3 ships at sector 3 | 76 / 57 / 73 | 26 / 136 | 41 / 83 (49 %); 5 | |
| round eleven: first ship at 50 000 / 40 000 | 65 / 58 / 62; 71 / 65 / 61 | 38; 36 / 136 | 54 %; 54 % | |

(n/p: not probed.)

**Finding.** None meets N3. Every rule that moves the rookie row a few
points moves the practised bots 8 to 20 wins (P1 allows 6). The only
one inside P1 (longer blinking) moves nothing that matters. A rule for
everyone helps whoever is still alive at act two, and that is the
practised pilot. Nothing here touches N1 either: its losses are in
sectors 1 and 2, after the shields are gone.

### 2.4 Rules that change how the rookie shields end, probed

Two levers, each probed alone and combined:

- **When the pilot graduates** (tied to the pilot): now the first
  NORMAL run reaching sector 3. Probed: reaching sector 5 (past act
  two's opening), reaching sector 6, the first lap 1 clear at NORMAL,
  and a flat 5 runs.
- **How the shields end inside a rookie run** (tied to the sector):
  now a cliff at sector 3. Probed: held through sector 4; a fade in
  sectors 3 and 4 that shields only the last ship (`lives == 1` at
  respawn); a fade shielding every other respawn; a fade giving one
  shield at each fight's start; a 10 s shield.

The career table: learning pilot (0.6 -> 0.3) and practised pilot
(0.2), 200 pilots x 8 runs. "s4" is sector 4 ends over arrivals over
all 1 600 runs.

| Graduation; in-run end | Learning: medians runs 1-4 (k) | Learning: clears; s1+s2 ends; s4 | Learning: still rookie at run 8 | 0.6 fixed: clears; still rookie at run 8 | 0.2: clears; rookie runs |
|---|---|---|---|---|---|
| **sector 3; cliff at 3 (now)** | 43, 30, 26, 21 | 90; 1 030; 190 / 436 (44 %) | 0 | 14; 6 | 514; 213 |
| sector 5; cliff at 3 | 43, 36, 40, 35 | 114; 862; 257 / 570 (45 %) | 28 | 18; 79 | 527; 301 |
| sector 6; cliff at 3 | 43, 36, 47, 39 | 117; 823; 278 / 602 (46 %) | 39 | 21; 96 | 530; 310 |
| sector 5; fade, last ship in s3-4 | 43, 33, 32, 28 | 113; 919; 208 / 540 (39 %) | 16 | 21; 61 | 535; 271 |
| sector 5; held through s4 | 43, 33, 31, 27 | 110; 934; 190 / 535 (36 %) | 8 | 23; 50 | 539; 268 |
| sector 5; a shield at each fight start in s3-4 | 44, 36, 37, 29 | 128; 903; 216 / 553 (39 %) | 12 | 29; 58 | 529; 282 |
| **first clear; cliff at 3** | 43, 46, 55, 52 | 143; 660; 333 / 730 (46 %) | 103 | 28; 175 | 553; 386 |
| **first clear; fade, last ship in s3-4** | 43, 45, 55, 49 | 160; 675; 275 / 753 (37 %) | 90 | 36; 168 | 561; 353 |
| first clear; held through s4 | 43, 45, 55, 50 | 161; 689; 231 / 748 (31 %) | 90 | 39; 163 | 564; 338 |
| the first 5 runs; cliff at 3 | 43, 46, 57, 53 (then 26 at run 6) | 117; 801; 283 / 603 (47 %) | 0 | 22; 0 | 677; 1 000 |

The rookie rows (every run rookie, 200 seeds) for the in-run ends:

| In-run end | r0.6 s4; opening; clears | r0.4 s4; opening; clears | r0.2 s4; clears |
|---|---|---|---|
| cliff at 3 (now) | 45 / 79 (57 %); 56 %; 4 | 56 / 124 (45 %); 46 %; 31 | 33 / 170 (19 %); 96 |
| **fade: last ship shielded in s3-4** | 35 / 83 (42 %); 42 %; 4 | 42 / 127 (33 %); 38 %; 34 | 24 / 175 (14 %); 102 |
| fade: every other respawn in s3-4 | 37 / 82 (45 %); 46 %; 5 | 39 / 131 (30 %); 35 %; 36 | 23 / 176 (13 %); 108 |
| fade: a shield at each fight start in s3-4 | 42 / 81 (52 %); 51 %; 6 | 40 / 126 (32 %); 38 %; 40 | 27 / 175 (15 %); 107 |
| fade: a 10 s shield on each respawn in s3-4 | 42 / 81 (52 %); 49 %; 4 | 51 / 130 (39 %); 38 %; 31 | 28 / 173 (16 %); 98 |
| held through s4 | 31 / 84 (37 %); 39 %; 5 | 39 / 132 (30 %); 33 %; 35 | 22 / 178 (12 %); 111 |

**Findings.**

- **Graduation is the lever for N1.** Graduating at the first clear
  keeps runs 2 to 4 at or above run 1 (46, 55, 52 thousand against
  43). It cuts sector 1 and 2 ends by a third (1 030 -> 660), and it
  lifts clears 90 -> 143. Graduating at sector 5 or 6 reaches N1 (36,
  40, 35, all over 75 % of 43), but only with the in-run cliff kept.
  Paired with a fade or held shields, more runs reach sector 5, the
  pilot graduates sooner, and runs 3 and 4 fall back under 75 %. A flat
  5 runs only moves the cliff to run 6.
- **The in-run end is the lever for N3.** Only the last-ship fade, the
  every-other fade and held shields take the critic's row under 45 %.
  The last-ship fade is the gentlest (42 %): only a pilot down to its
  last ship gets a second hit, so the fade is visible only when the
  pilot is about to lose, and the step from two hits to one comes ship
  by ship rather than all at once.
- **Practised pilots.** `probe_metrics`' greedy, safe and aiming rows
  are unchanged by construction: every option is gated on the rookie
  flag, and those bots never have it (P1 met). A practised pilot
  starting fresh is a rookie for a run or two. Graduating at the first
  clear with the last-ship fade raises its clears over 8 runs 514 ->
  561 (+9 %), almost all in runs 1 to 4 (run 1: 101 -> 111; run 2: 69
  -> 88; runs 3 and 4: 55 -> 63, 63 -> 70). Rookie runs rise 213 ->
  353, 1.8 a pilot (P2 met). Runs 6 to 8 are within 1, because by then
  it has won.
- **Still clearly harder than round seven.** With rookie shields on
  every run and the last-ship fade, the 0.6 bot clears 4 (round seven:
  33) and the 0.4 bot clears 34 (76).

## 3. Design

### 3.1 Options that respect decision 7

- **A. Keep the rules; measure the newcomer the game makes.** No rule
  changes. `probe_careers` learns section 8's career (full lap 1 runs,
  the game's graduation rule, a learning lapse), so the critic and QA
  read N1 and N2 rather than the every-run rookie row. The
  `ROOKIE DAYS OVER` finding goes to the human check (section 7). Cost:
  about 60 lines of probe. Meets none of N1 to N4: the wall stays, and
  the plan says so.
- **B. A shield for every pilot at act two's opening.** Universal, so
  no newcomer aid. Greedy wins 62 -> 77, safe 54 -> 66 (P1 fails),
  rookie 0.6's sector 4 row 57 -> 54 % (N3 fails), N1 unchanged.
  Listed only to show that the rule-respecting route has been tried.

### 3.2 The option that reopens decision 7 (the user's rule)

**C. Rookie shields last until the pilot's first NORMAL lap 1 clear,
and fade in act two's first sectors.** This is an aid, and it reopens
round eight's decision 7. It adds no new shield type, no new screen and
no meta-progression. It changes only how the existing rookie shields
end:

1. **Tied to the pilot.** A NORMAL run (heat 0) comes with rookie
   shields until the pilot has won NORMAL once (`progress.heat >= 1`,
   which the game already records). Today it is until a NORMAL run has
   reached sector 3. `ROOKIE DAYS OVER` moves to the game over of that
   first win. DAILY, the heats and CADET are unchanged: DAILY never has
   rookie shields, and its gate stays `DAILY_FROM_NORMAL` 4.
2. **A fade, not a cliff, inside the run.** In lap 1 sectors 1 and 2
   every new ship comes shielded, as now. In sectors 3 and 4, only the
   last ship comes shielded. From sector 5 there are none. New
   constant `ROOKIE_LAST_SHIP_UNTIL: u32 = 5` beside
   `LAUNCH_SHIELD_UNTIL` 3, applied in `Field::tick` where a ship
   respawns.

Numbers (section 2.4): N1 45, 55, 49 against 43 (met); N3 42 % (met);
N4 rookie 0.6 opening 56 -> 42 %, rookie 0.4 46 -> 38 %, clears 4 and
34; P1 unchanged (met); P2 514 -> 561 clears, 1.8 rookie runs a pilot
(met). Learning-career clears 90 -> 160; sector 1 and 2 ends 1 030 ->
675.

**What it costs.** A weak pilot keeps the shields for a long time: at
a fixed lapse 0.6, 168 of 200 still have them at run 8 (now 6). That
is the point of tying them to the pilot, but it means many players
never meet NORMAL's bare ships in act one. Saves need care: a veteran
who reached sector 3 long ago but never won NORMAL would become a
rookie again. A save that is already past the rookie days stays past
them (section 3.4).

**Variants** (decision 2): graduation at the first clear with the
cliff kept (N1 met, N3 not: 57 %), or with shields held through sector
4 (N3 37 %, the most aid). Graduation at sector 5 with the cliff kept
is the smallest reopening that still meets N1 (36, 40, 35). It leaves
N3 at 57 %.

### 3.3 Banners, tips and sounds (with C)

- `ROOKIE_LINE` (`ROOKIE SHIELD ON`) shows on the title for longer
  (until the first win).
- `ROOKIE_DONE_TIP` (`ROOKIE DAYS OVER`) moves from the run first
  reaching sector 3 to the first NORMAL win.
- The hangar's pinned newcomer goal `REACH SECTOR 3` (`hangar::goals`,
  rule 1) is a goal whose reward is losing the shields. It becomes the
  existing `WIN AT NORMAL` goal. This text is the ui-expert's, because
  their problem 5 (`WIN AT NORMAL` twice) touches the same lines.
- **The fade's moment** (the critic's question "how should the player
  learn that the rule has changed?"): in a rookie run, the first time
  in sectors 3 or 4 that the last ship comes in shielded, a one-time
  hint `LAST SHIP SHIELDED` through the existing `hint_once`, with the
  existing shield sound. The ui-expert owns the wording and placement.
  The core reports the moment (3.4).

### 3.4 Constants and code (with C)

| Constant or code | Old | New | Why |
|---|---|---|---|
| `LAUNCH_SHIELD_UNTIL` | 3 | 3 (unchanged) | every new ship shielded in sectors 1 and 2 |
| `ROOKIE_LAST_SHIP_UNTIL` (new, core) | | 5 | the fade: in lap 1 sectors 3 and 4 a rookie's last ship comes shielded |
| `Field::tick`, the respawn | `shielded = cadet or rookie` | `or (rookie fade and lives == 1)` | 3.2 item 2 |
| `Field::rookie_last_ship()` (new, pub) | | true on the step a faded shield is given | for the hint (3.3) |
| `Game::launch_shielded` | `!cadet && progress.normal < LAUNCH_SHIELD_SECTOR` | `!cadet && heat 0 picked && progress.heat == 0 && !progress.rookie_over` | 3.2 item 1 |
| `Progress::rookie_over` (new save field) | | set by `Game::load` for a save whose `normal >= 3` from before round twelve's `RULES`, and at the first NORMAL win | a veteran is never made a rookie again |
| `Game::rookie_days_over` | first run reaching sector 3 | the rookie run that wins | the tip |
| `LAUNCH_SHIELD_SECTOR` | the graduation sector | kept only where it means "sectors with shields" (docs, tests) | |

## 4. Work split

Every cargo, checks.sh, probe or screenshot run is wrapped in
`flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`.
Each worktree has its own `target/`. Waits are on a file or a PID,
never `pgrep -f` or `pkill -f`. Only part D edits this plan, the README
and `plans/claude/skyfire.md`.

If decision 1 is A, only part P and part D run.

| Part | Agent | Owns (only these files) | Items | Lines |
|---|---|---|---|---|
| P, probe | `game-rust-dev` | `crates/skyfire-core/src/tests.rs` (`probe_careers` only), `tests/bots.rs` (`RunStats` fields only) | `probe_careers` plays full lap 1 runs under the game's graduation rule (a parameter: sector 3 now; the first clear with C), with a learning lapse (`SKYFIRE_PROBE_LAPSE_TO`), printing section 2.2's rows: still rookie, ends by sector, clears, median score per run; `RunStats` gains the first ship's sector | about 80 |
| A, core | `game-rust-dev` | `crates/skyfire-core/**` except P's lines | with C: `ROOKIE_LAST_SHIP_UNTIL` and the fade in `Field::tick`; `Field::rookie_last_ship`; `launch_shield`'s doc; tests (3.4 and section 5's list) | about 25, plus about 60 of tests |
| G, game rule | A's agent | `games/skyfire/src/game.rs` (`launch_shielded`, `rookie_days_over`, the run start), `games/skyfire/src/game/progress.rs`, `games/skyfire/src/game/tests/cadet.rs`, `games/skyfire/src/main.rs` (module doc) | with C: the graduation at the first NORMAL win, `Progress::rookie_over` and its load rule, the tests | about 30, plus about 50 of tests |
| U, interface | `ui-expert` | `games/skyfire/src/game/hangar.rs`, `game/draw.rs`, the hint strings in `game.rs` | with C: the pinned goal `REACH SECTOR 3` -> `WIN AT NORMAL` (with their problem 5), the `LAST SHIP SHIELDED` hint, screenshots | their spec |
| D, docs | A's agent, after A and G | `README.md`, `plans/claude/skyfire.md`, this plan, `plans/claude/skyfire-round12.summary.md` | the rookie rule in the rules section; round twelve's section; "As built" | about 25 |
| T, QA | `game-tester` | tests only, for bugs found | after D: a veteran save is never made a rookie; a new pilot keeps the shields after reaching sector 5 and loses them after a NORMAL win; the faded shield comes only on the last ship in sectors 3 and 4 of a rookie run, never in DAILY, a heat or lap 2; a soak | report |
| C, critic | `game-critic` | `plans/claude/reviews/` | re-critique with section 1's rows, including the career | review |

### Interfaces

- `skyfire_core::ROOKIE_LAST_SHIP_UNTIL` (`pub const u32`) and
  `Field::rookie_last_ship(&self) -> bool` (A to U, through G's hint
  call).
- `Game::launch_shielded(&self) -> bool` keeps its signature (G to U;
  the hangar reads it for the pinned goal).

### Branch and merge

`skyfire-round12` (this plan) from master after PR #121. One PR for
P, A, G and D; U on the ui-expert's branch, merged second, since G's
`game.rs` lines and U's hint string touch one file (U adds a constant
next to `ROOKIE_DONE_TIP`; G edits functions further down). Merge only
when the user asks (`rustgame-ship`).

### Cut lines

If scope must shrink: keep P (it is the measure) and C's item 1, the
graduation, which carries N1. Drop the fade and its hint (N3 then
stays at 57 %, as with decision 2 A).

## 5. Verification

1. **Checks.** `rustgame-checks` in full on the branch, quoted in the
   PR.
2. **Probes.** A re-runs section 2.4's chosen rows on the real code:
   `probe_careers` (learning, 0.6 and 0.2) and `probe_metrics` (rookie
   0.6, 0.4, 0.2; and plain, for P1), at `SKYFIRE_PROBE_SEEDS=200`.
   Rows must match within 6 runs or wins. If not, A says why before D.
3. **Tests that fail today** (with C and decision 2 B):
   - core `a_rookies_last_ship_comes_shielded_in_sectors_3_and_4`
     (and its other ships do not; none from sector 5; none without
     `launch_shield`; none in lap 2);
   - core `the_rookie_fade_ends_at_sector_5`;
   - game `rookie_shields_last_until_the_first_normal_win` (a pilot
     whose NORMAL run reached sector 5 still launches shielded; after a
     NORMAL win, not);
   - game `a_veterans_save_is_never_made_a_rookie` (`normal` 4, `heat`
     0, a save from round eleven's `RULES`);
   - game `rookie_days_over_shows_on_the_first_win`.
   Kept green: `rookie_ships_come_shielded_until_sector_3` (its
   cliff assertion is the fade's: non-last ships unshielded in sector
   3), `the_launch_shield_stops_at_sector_three` in `tests/cadet.rs`
   (rewritten for the new graduation; say so in the PR), the soaks in
   `tests/qa.rs`.
4. **Screenshots.** U's: the hangar's pinned goal for a rookie in both
   layouts, and the `LAST SHIP SHIELDED` hint over a sector 3 fight.
5. **T's QA pass** and **C's re-critique** on `skyfire-round12`.

## 6. Open decisions for the user

**Taken (2026-12-07, the user):** decision 1 A (keep the newcomer's
rule; decision 7 stands, no rookie shield change), decision 3 A (the
career probe under the game's real rule is the main measure; the
every-run row is still reported). Decision 2 does not apply under 1 A
(the user's lean, if 1 is ever reopened: B, last ship shielded in
sectors 3-4). Round twelve's gameplay build is part P only, plus docs.

**Decision 1: the newcomer's rule**

| Option | Rule | N1 runs 2-4 vs run 1 (43 k) | N3 rookie 0.6 s4 | P1 wins G / S / A | P2 0.2 career clears |
|---|---|---|---|---|---|
| A. Keep (respects decision 7) | none; the career probe becomes the measure | 30, 26, 21 (fails) | 57 % (fails) | 62 / 54 / 57 | 514 |
| B. A shield for everyone at act two's opening (respects decision 7) | 2.3 | unchanged (fails) | 54 % (fails) | 77 / 66 / 65 (fails) | not probed (higher) |
| **C. Rookie shields until the first NORMAL win, fading in sectors 3-4 (REOPENS decision 7)** | 3.2 | 45, 55, 49 (met) | 42 % (met) | unchanged | 561 (+9 %) |
| D. Rookie shields until a NORMAL run reaches sector 5, cliff kept (REOPENS decision 7, least) | 2.4 | 36, 40, 35 (met) | 57 % (fails) | unchanged | 527 (+3 %) |

**No option that respects decision 7 meets the targets.** A is honest
and free. B buys nothing for the newcomer at a large cost to P1.

**Recommendation: C, if the user is willing to reopen decision 7;
otherwise A.** The probes show that the newcomer's real cliff is the
one-run graduation: after one run that touches sector 3, half of the
new pilots fly bare ships and score less for the next five runs. C is
not a new aid. It stops withdrawing the existing one after a single
lucky run, and it softens its end inside the run. It does not touch the
practised bots' rows at all, and a fresh practised pilot gets 9 % more
clears over 8 runs, almost all in its first four. D is the cautious
reopening: it fixes the "worse after run 1" curve but leaves the
critic's sector 4 row.

**Decision 2 (only with C or D): how the shields end inside a rookie
run**

| Option | Rule | N3 r0.6 s4; opening | Learning clears (with first-clear graduation) | 0.2 career clears |
|---|---|---|---|---|
| A. Cliff at sector 3 (now) | | 57 %; 56 % | 143 | 553 |
| **B. Fade: only the last ship shielded in sectors 3-4** | `ROOKIE_LAST_SHIP_UNTIL` 5 | 42 %; 42 % | 160 | 561 |
| C. Fade: every other respawn shielded in sectors 3-4 | | 45 %; 46 % | not probed with first clear (113 with sector 5) | not probed |
| D. Held through sector 4 | `LAUNCH_SHIELD_UNTIL` 5 | 37 %; 39 % | 161 | 564 |

**Recommendation: B.** It is the fade the critique asks about: the
step from two hits to one happens ship by ship, and the extra hit
appears only when the pilot is about to lose. It takes the critic's
row under sector 2's 45 % for 8 more practised clears in 1 600 runs. D
helps the newcomer only a little more and is a plain extension of the
cliff. C reaches only the line (45 %), and a pilot cannot tell which
ship is shielded.

**Decision 3: how the newcomer is judged from here**

| Option | What changes |
|---|---|
| **A. The career (N1, N2) is the main measure; the every-run rookie row (N3) is reported** | `probe_careers` as part P; the critic's human check plays the game's real sequence (rookie shields only while the game gives them) |
| B. Keep the every-run rookie row as the measure | no probe change; N3 stays the target |

**Recommendation: A.** The every-run row measures a pilot the game
has not made since round six: a newcomer keeps rookie shields only
until a run reaches sector 3. Judging the game by that row led two
rounds to tune act two for a bot that, in the game, would already be
flying bare ships and dying in sector 1.

## 7. Human checks

| Check | Bears on | If yes | If no |
|---|---|---|---|
| 1. A newcomer, a fresh save, five NORMAL runs (no CADET first). Note where each run ends, and when `ROOKIE DAYS OVER` appears. With A: do runs 2 to 5 end earlier than run 1, and does the player stop? | decision 1 | with A, the runs go deeper or the player keeps going: A stands | the player stops after the shields end: C or D |
| 2. With C: the same newcomer. Does `LAST SHIP SHIELDED` read as a last chance, and do runs go deeper with practice? | decision 2 | done | B -> D, or a clearer hint (ui-expert) |
| 3. With C: an experienced player on a fresh save. Is the first NORMAL win with rookie shields still earned? | P2 | yes: done | graduation at sector 5 (D) |

## 8. Probe evidence

**The probe.** A copy of `crates/skyfire-core` at 84ef4ab as a
standalone crate in the session scratchpad (`r12/core`, its own
`Cargo.toml` and target directory; nothing committed). Knobs are read
from the environment once (`knobs()` in `lib.rs`), and all of them are
gated on the rookie flag except the universal ones:

- `K_UNTIL`: a field's rookie shield sector (`LAUNCH_SHIELD_UNTIL`).
- `K_FADE_TO` and `K_FADE_MODE` (1 every other respawn, 2 the last
  ship, 3 one shield at each fight start, 4 a shield of `K_FADE_STEPS`
  steps on each respawn), from `K_UNTIL` up to `K_FADE_TO`.
- Universal: `K_ACT2_SHIELD` (1 a shield at act two's opening, 2 at
  each act two fight) and `K_RESPAWN_EXTRA` (more blinking steps).
- `RunStats` gains each sector's arrival ships and the sector of the
  first ship earned.
- `probe_metrics` gains `SKYFIRE_PROBE_ONLY` and the per-sector
  ends / reach and sector 4 arrival lines.
- A new `probe_r12_careers` (seeds `1000 + 37c + i`, full lap 1 runs,
  rookie while the furthest sector is under `K_NEW_UNTIL`, at most
  `K_NEW_RUNS` rookie runs, lapse `K_LAPSE_FROM` to `K_LAPSE_TO`).

Every run used `SKYFIRE_PROBE_SEEDS=200`. With every knob at its
default, the copy reproduces round eleven's as-built rows exactly:
greedy, safe and aiming 62 / 54 / 57 wins; rookie 0.6 ends 16, 82, 23,
45, 10, 15, 0, 5 and 4 clears; rookie 0.4 31 clears; act two's opening
57 / 102; the critic's 22 of 45 sector 4 deaths after the extra ship;
median run 46 050. Logs are in `r12/logs/`, the runners in
`r12/batch1.sh` to `batch3.sh`, and the tables come from `r12/tab.py`
and `r12/ctab.py`.

**Arrival at sector 4** (rookie 0.6, every run): runs arriving with 1,
2, 3, 4 ships, and those ending there. Now: 26 (19), 22 (11), 22 (12),
9 (3). Shields held through sector 4: 29 (17), 22 (5), 24 (8), 9 (1).
The held shields save mostly the pilots who arrive with two or three
ships. The pilot on its last ship still ends there two times in three.

## 9. Not now

- **A continue** (keep flying after the last ship, score reset): the
  classic arcade answer to a newcomer wall, but it is a new screen and
  a bigger aid than C; only if human check 1 fails under C.
- **Content changes in sector 4**: round eleven's table 2 showed none
  moves the newcomer; unchanged.
- **Graduation after a number of runs** (the first 5 runs): moves the
  cliff to run 6 (median score 57 000 at run 3, 26 000 at run 6), and
  a practised pilot keeps the shields for 5 runs (0.2 career clears
  514 -> 677).
- **Score levers for the 60 000 ship**: round eleven's 50 000 and
  40 000 probes moved the practised bots past P1, and the newcomer's
  real runs 2 to 7 score 21 000 to 30 000, too far for any mark inside
  the band.

## 10. As built

Branch `skyfire-round12-core` (to merge into `skyfire-round12`), on
the plan's commit e88e572. Decision 1 A and 3 A: parts P and D only.
No game rule or constant changed, and nothing in `games/skyfire`.

- `probe_careers` (`crates/skyfire-core/src/tests.rs`) plays 8 full
  lap 1 runs per pilot on seeds `1000 + 37c + i` (CADET's gate lines
  on `2000 + 37c + i`, as before). Each NORMAL run is a rookie run
  (`Field::launch_shield`) until a run of the pilot's reaches sector
  `SKYFIRE_PROBE_GRADUATE`: `LAUNCH_SHIELD_UNTIL` (3, the game's
  `LAUNCH_SHIELD_SECTOR`) by default, 9 for the first clear. The lapse
  is `SKYFIRE_PROBE_LAPSE` (0.6 and 0.4 when unset), falling evenly
  over the runs to `SKYFIRE_PROBE_LAPSE_TO` when set; the pilots are
  `SKYFIRE_PROBE_SEEDS` (30 when unset). Round seven's shortcut (each
  run stopped as sector 3 started) is gone.
- Per run it prints the pilots still rookie, the ends in sectors 1 to
  8, clears, runs that earned a ship and the median lap 1 score; then
  all runs' ends, the failed runs ending in sectors 1 and 2, and
  sector 4's ends over arrivals.
- `RunStats::first_ship` (`tests/bots.rs`): the run sector in which
  the score gave the first ship.

**Probe rows on the real code** (`SKYFIRE_PROBE_SEEDS=200`), against
section 2.2: equal, row for row.

| Run | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Lapse 0.6: still rookie | 200 | 101 | 52 | 29 | 18 | 8 | 6 | 6 |
| Lapse 0.6: ends in s1; s2; s4 | 12; 89; 36 | 66; 72; 31 | 82; 70; 21 | 101; 63; 16 | 113; 47; 16 | 110; 64; 9 | 103; 66; 16 | 109; 61; 13 |
| Lapse 0.6: median score | 43 050 | 26 950 | 21 050 | 14 750 | 9 300 | 10 100 | 11 800 | 11 150 |
| Learning 0.6 -> 0.3: still rookie | 200 | 101 | 46 | 17 | 8 | 3 | 1 | 0 |
| Learning: ends in s1; s2; s4; clears | 12; 89; 36; 3 | 54; 74; 31; 3 | 72; 68; 27; 3 | 73; 69; 16; 8 | 68; 75; 16; 9 | 49; 96; 22; 14 | 39; 84; 21; 20 | 36; 72; 21; 30 |
| Learning: median score | 43 050 | 29 900 | 25 650 | 21 400 | 25 100 | 26 650 | 27 900 | 36 750 |
| Lapse 0.2: still rookie | 200 | 13 | 0 | 0 | 0 | 0 | 0 | 0 |
| Lapse 0.2: clears | 101 | 69 | 55 | 63 | 54 | 57 | 52 | 63 |
| Lapse 0.2: median score | 252 050 | 70 100 | 73 600 | 52 100 | 57 050 | 49 950 | 59 950 | 70 700 |

Totals: learning 90 clears, 1 030 of 1 510 failed runs in sectors 1
and 2, sector 4 190 / 436 (N1 69, 60, 50 % of run 1; N2 as the "now"
column); lapse 0.6 14 clears; lapse 0.2 514 clears and 213 rookie runs
(P2's "now"). With `SKYFIRE_PROBE_GRADUATE=9` the learning career gives
section 2.4's "first clear; cliff at 3" row: medians 43 050, 46 800,
55 600, 52 250; 143 clears; 660 sector 1 and 2 ends; sector 4 333 /
730; 103 still rookie at run 8.

**Targets.** As section 3.1 said of option A, N1 to N4 are not met;
P1, P2 and F1 are untouched (no rule changed). Human check 1 now plays
the game's real sequence, and decides whether decision 1 is reopened.
