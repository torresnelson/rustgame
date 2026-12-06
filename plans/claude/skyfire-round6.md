# Skyfire round six: a CADET that teaches the chain, a step up to NORMAL, a safe pause

**Status (2026-12-05):** built. P merged (#105), B1 merged (#106), A
and B2 on `skyfire-round6-cadet`; F, T and the re-critique to come.
Results in `skyfire-round6.summary.md`. B1 placed TAP TO GO ON between
the pause box's chips (END RUN kept off the field's middle) and cut the
pause CARGO list to 4 rows; the Q key landed in B2 (`main.rs`).

The game-critic's round five critique (`reviews/skyfire-critique-round5.md`,
on master 84bfa41, verdict **Recommended**; branch
`skyfire-critique-round5`, PR #104) finds CADET now carries a struggling
pilot through a lap, the bomb the loudest effect and the controls
instant, and names six things in the way:

1. CADET trains surviving, not the chain (18 % of the greedy bot's kill
   points at x2 or better against 59 % at normal pace; CHAIN 25 in 2 of
   20 runs against 10), and NORMAL is a cliff after it (the lapsing
   pilot clears 13 of 20 CADET laps, 1 of 20 at NORMAL), so
   `NOW TRY NORMAL` sends graduates into a wall.
2. A near miss on the game over chip starts a run, and the pause box
   (GO ON, MUSIC) cannot end one. The chip's target is 44.5 CSS px at
   844 x 340 and under 44 on sideways viewports below 336 CSS px tall.
3. Risk pays per sector (greedy 1.76 times safe at lap 2's start) but
   safe wins per run (median 551 550 against 223 700; 14 laps won
   against 8).
4. Drag still beats keys, about two to one in the bots.
5. A broken CADET shield is easy to miss.
6. In a deuteranopia simulation the enemy pellets and the escort drones
   both turn pale grey-blue.

It asks five questions and sets five human checks (section 6).

What this round decides itself: everything inside CADET's chain
(finding 1, first half), the pause and the chip (finding 2), the shield
break's feedback (finding 5). What it puts to the user (section 5):
anything that changes normal-pace scoring or difficulty (the step up to
NORMAL, risk per run, the drag cap) and the pellet colour (a signature
look against colour-blind reading).

Sources for every number: `crates/skyfire-core/src/lib.rs`
(`CHAIN_STEPS`, `CHAIN_TIERS`, `CHAIN_LOW_DRAIN`, `QUICK_LINE`,
`drain_chain`, `chain_draining`, `CADET_RATE`, `CADET_BUDGET`,
`set_pace`, `tick`, `shield_on`, `EXTRA_SHIP_FIRST`, `DRAG_SPEED`),
`crates/skyfire-core/src/items.rs` (`DRAG_MAX`),
`crates/skyfire-core/src/tests/bots.rs` (`LAPSE`, `LAPSING`, `HUNT_Y`),
`crates/skyfire-core/src/tests.rs` (`probe_metrics`),
`games/skyfire/src/game.rs` (`CHIP_SLOP`, `HEAT_CHIP`, `MUSIC_CHIP`,
the press handler, `go`, `begin`), `games/skyfire/src/game/draw.rs`
(the tip at `NOW TRY NORMAL`, `draw_paused`),
`games/skyfire/src/game/progress.rs` (`Progress::sector`),
`games/skyfire/src/palette.rs` (`PELLET`, `DRONE`), and the probes of
section 7, run on a scratch copy of the core crate at 84bfa41.

## 1. Targets

Bot figures are over seeds 1 to 20 unless a row says 40 or 100 (the
probes of section 7). The **lapsing pilot** is the greedy bot at
`LAPSE` 0.6; the **ladder** is the same bot at lapses 0.2 (the greedy
bot) to 0.6, a proxy for five levels of skill. CSS px are on a phone
held sideways: the landscape canvas is 560 x 336, so a canvas px is
H / 336 CSS px on a viewport H CSS px tall (1.012 at 844 x 340).

| # | Finding | Measure | Today | Target | Probed |
|---|---|---|---|---|---|
| S1 | 1 | CADET, greedy: kill points at x2 or better | 0.18 (normal 0.59) | at least 0.50 and within 0.10 of normal | 0.64 (40 seeds 0.64, normal 0.59) |
| S2 | 1 | CADET, greedy: runs reaching CHAIN 25 | 2 of 20 (normal 10) | at least 8 of 20 | 17 of 20 |
| S3 | 1 | CADET, lapsing pilot: x2 share; CHAIN 25 | 0.17; 1 of 20 (normal 0.48; 4) | at least 0.40; at least 5 of 20 | 0.54; 13 |
| S4 | 1 | CADET, safe bot (hangs back): x2 share | 0.14 | at most 0.20: flying low still burns the chain | 0.14 |
| S5 | 1 | CADET survival (round five's R1 to R6) | random first loss 65.7 s, run 139.0 s, 2 sector-1 ends; lapsing 0 sector-1 ends, 13 clears; greedy 18 clears | identical | identical (the change is to the chain only) |
| S6 | 1 | Normal pace with every CADET-only change | | `full_pace_is_unchanged` hash and every normal probe row identical | identical |
| S7 | 1 | CADET clears that say `NOW TRY NORMAL`, by lapse 0.2 / 0.3 / 0.4 / 0.5 / 0.6 (40 seeds) | all 36 / 30 / 24 / 25 / 23 | only clears with no ship lost: about 22 / 11 / 8 / 5 / 3 (decision 1) | 22 / 11 / 8 / 5 / 3 |
| S8 | 1 | NORMAL, lapsing pilot (0.6 / 0.4): runs ending in sector 1, 100 seeds | 51 / 31 | the user's choice in decision 1; recommended option: about 25 / 8 | 25 / 8 (launch shield) |
| S9 | 2 | A tap near the game over or title chip | starts a run 1 px outside the 6 px slop | changes the mode on the chip and its slop; does nothing in a 12 canvas px moat round that; starts only beyond | |
| S10 | 2 | Chip target height (chip plus slop), sideways | 44 canvas px: 44.5 CSS at 844 x 340, under 44 below 336 CSS tall | 48 canvas px (slop 8 above and below), at least 44 CSS down to 308 CSS tall, if the slop covers no button; else 6 and the moat alone | arithmetic |
| S11 | 2 | Ending a run from the pause box | impossible (GO ON, MUSIC) | END RUN, two taps (or Q twice) within 2 s: the game over page with the score | |
| S12 | 3 | Risk pays, as the player keeps it: the best of 3 runs (normal, 100 seeds, 34 blocks of 3) | greedy higher in 25 of 34 (74 %); best of 10: 9 of 10 | at least 60 % of blocks: a probe row, kept from now on | 25 of 34 |
| S13 | 3 | Risk per run, paired seeds (normal, 100 seeds) | greedy beats safe on 53 of 100; geometric means 216 154 / 192 671 (1.12) | the user's choice in decision 2 | see decision 2 |
| S14 | 4 | Drag against keys (normal, 100 seeds, greedy steered by drag) | drag 5: 54 wins, geomean 372 521; keys 39, 216 154 | the user's choice in decision 3 | see decision 3 |
| S15 | 5 | What a broken shield shows | ring gone, blink, `shield` sound | a ring shatter (8 shards, 12 steps) on every shield break; in CADET also `SHIELD GONE` over the field for 90 steps | |
| S16 | 6 | The pellet's lit colour in deuteranopia and protanopia simulations (Machado 2009) | ORCHID: CIELAB b* -37 and -51 (blue side, like the drones' BLUE) | warm side, b* at least +20 in both, and at least dE 35 from every drone colour (decision 4) | SALMON: b* +45 and +32; dE 45 and 36 from SILVER, 135 and 112 from BLUE |
| S17 | all | Death to the next run; one tap starts from the title | 31 steps; any tap off the chip | unchanged, except the moat of S9 | |

S10 arithmetic: the chip is 32 canvas px tall (title `HEAT_CHIP`, game
over `SUMMARY_CHIP`); with `CHIP_SLOP` (4, 8) the target is 48 canvas
px, which is 44 CSS px when 48 x H / 336 = 44, so H = 308. The moat of
S9 adds 12 more above and below: 72 canvas px in which a tap never
starts a run, 73 CSS px at 844 x 340.

## 2. Decisions, finding by finding

### Finding 1a: CADET teaches surviving, not the chain

**Critic's question: is the chain part of what CADET trains?** Yes.
The chain and the QUICK line are the game's score verbs; NORMAL
assumes them. A training lap that never lets a chain live trains the
wrong habit: kill when convenient.

**Why it dies today.** The chain gauge (`CHAIN_STEPS` 75) drains at
full speed in CADET (the timers keep full speed, `Pace` doc), while
CADET's waves come at half the budget and three quarters speed: the
lulls between waves are about twice normal's and longer than any
gauge. Probes (section 7, table 1) tried, one at a time:

- the gauge on the slow world's clock (drain x0.75): x2 share 0.18 ->
  0.20; at half rate 0.24; at 0.375 0.30. A slower gauge barely helps,
  because the lulls are much longer than the gauge.
- no drain in a lull (no enemy on screen): 0.95, best chain 139. The
  chain never breaks; CADET would teach that it is free.
- a slow drain in a lull, but only with the ship at or above
  `QUICK_LINE` (low, the gauge burns as today): 1/4 -> 0.48, **1/5 ->
  0.64**, 1/6.7 -> 0.81. The safe bot, which hangs back, stays at 0.14:
  the lesson is "wait high and the chain waits for you".

**For the player**: in CADET, between waves, while you fly at or above
the QUICK line the chain gauge drains five times slower, and the
gauge shows it is holding. Drop below the line and it burns as in
NORMAL. In waves and boss fights nothing changes.

| Constant or API | Value | Why |
|---|---|---|
| `CADET_LULL_DRAIN` | (1, 5): in CADET, in a wave leg with no enemy on screen and the ship at or above `QUICK_LINE`, the gauge loses one step in five (`chain_drain` as today on those steps) | matches normal's chain on the bots: x2 0.64 against 0.59, x3 0.28 against 0.28 (40 seeds). The response is steep (1/4 gives 0.48, 1/6.7 gives 0.81), so a test pins the band |
| `Field::gauge_holding()` | true while that slow drain applies and a chain is on | the HUD draws the gauge in a calm colour while it holds (B2), as it already shows burning (`gauge_burning`) |

Normal pace is untouched (S6). CADET's own best will be easier to beat
once (the greedy bot's CADET median 237 100 -> 310 800); CADET earns no
medals or heats, so nothing else moves.

**Tests** (A, failing first): `cadet_holds_the_chain_between_waves_up_high`
(CADET, lull, ship at `QUICK_LINE`: 5 steps cost one gauge step; ship
at `QUICK_LINE + 1`: 2 a step; in a wave with an enemy on screen, 1 a
step; the same field at full pace: 1 a step), `cadet_teaches_the_chain`
(greedy bot, CADET, seeds 1 to 20: x2 share 0.50 to 0.75, CHAIN 25 in
at least 8 runs; safe bot x2 at most 0.20), `full_pace_is_unchanged`
stays green.

### Finding 1b: NORMAL is a cliff after CADET

**Critic's question: what should a CADET clear have taught the player
before NORMAL?** To hold a chain while flying high (1a), and to come
through a lap without spending ships. The ladder probe (section 7,
table 2) shows why `NOW TRY NORMAL` misleads: CADET's clear rate barely
tells pilots apart (lapse 0.4, 0.5, 0.6 clear 24, 25 and 23 of 40),
while NORMAL's first sector splits them hard (1, 4, 13, 18, 20 of 40
runs end there for lapses 0.2 to 0.6). A clear **with no ship lost**
does tell them apart: 22, 11, 8, 5, 3 of 40.

**CADET side (no normal-pace change, in decision 1 because it changes
round five's approved flow)**: a CADET clear with no ship lost says
`NOW TRY NORMAL` and turns the chip to NORMAL (as today). A clear with
ships lost says `NEXT: NO SHIP LOST` and leaves the chip on CADET (one
tap on its right half reaches NORMAL). Among the ladder's graduates,
the share who then end NORMAL in sector 1 falls from about 25 % (all
clears) to 16 % (no-loss clears), weighted by the rates above.

**NORMAL side (the user's call, decision 1)**: the strongest single
lever is a shield on the first ship (one hit, then gone). For everyone
it changes the game (greedy wins 39 -> 57 of 100, geometric mean x2.8),
so the recommended form is a **launch shield for new pilots**: the
first ship of a NORMAL run comes shielded until the player's NORMAL
runs have reached sector 3 once. Probed as a first-ship shield on the
two newcomer proxies (100 seeds): lapse 0.6 sector-1 ends 51 -> 25,
first loss 7.0 -> 21.5 s; lapse 0.4 31 -> 8, lap 1 clears 15 -> 31.
Experienced players never see it. `Progress::sector` counts CADET runs
too, so B2 keeps a NORMAL-only furthest sector (`normal_sector`,
saved with the progress).

**Tests** (B2): `a_flawless_cadet_clear_says_try_normal`,
`a_cadet_clear_with_losses_asks_for_no_ship_lost` (tip and chip);
with decision 1's option B: `a_new_pilot_launches_shielded`,
`the_launch_shield_stops_at_sector_three` (a NORMAL run reaching
sector 3 turns it off for good; CADET runs do not). A:
`ships_lost_counts_each_lost_ship`, and with option B
`launch_shield_shields_the_first_ship_only`.

### Finding 2: a missed tap costs a run, and the pause cannot end one

**Critic's question: after a mistaken start, what should a player be
able to do?** End it, at once, from the pause, at the price of the
score so far (it is a game over like any other). And a near miss on the
chip should cost nothing.

**Chip (B1)**: `CHIP_SLOP` (4, 6) -> (4, 8) if the slop still covers no
button (the existing `the_chip_slop_covers_no_button`); and a moat
(`CHIP_MOAT` 12 canvas px round the target, clipped to the field) where
a tap does nothing at all: it neither steps the mode nor starts. Outside
the moat any tap starts, as the family expects. The moat is the real
fix: a thumb that misses by up to 12 px more re-taps instead of losing
a run, on any viewport.

**Pause (B1)**: a second chip under MUSIC, `END RUN`. The first tap arms
it (it reads `SURE?` in RED for 120 steps); a second tap within that
time ends the run; anything else disarms it. Keys: Q arms, Q again
ends. The run ends like a lost last ship: the game over page with the
score, the best and splits saved if beaten, no medals withheld that
were earned, the over jingle. An ended run does not count towards the
`TRY CADET` tip's first-sector losses. The pause box grows by the chip
(40 px) in both layouts; the cargo list below it moves down.

**Tests** (B1): `a_tap_in_the_chip_moat_does_nothing` (title and game
over, both layouts), `a_tap_beyond_the_moat_starts`,
`the_mode_chips_are_thumb_targets_sideways` raised to 308 CSS tall if
the slop grows, `end_run_takes_two_taps`, `q_twice_ends_the_run`,
`an_ended_run_keeps_its_best`, `an_ended_run_is_no_cadet_tip_loss`,
`the_pause_box_fits_both_layouts`.

### Finding 3: risk pays per sector, survival per run

**Critic's question: which should the best score reward most,
survival or flying high?** Survival first and flying high on top, as
`CHAIN_MULS`' doc already says; and the number the player keeps is the
**best**, not the median run.

The probes reframe the finding. Normal runs are bimodal (a hunter often
dies early and sometimes lives an hour), so 20-seed medians swing: on
seeds 1 to 20 safe's median is 551 550 against 223 700, on 1 to 40
222 400 against 144 250. Over 100 seeds, same seed against same seed,
greedy beats safe on 53 of 100, the geometric means favour greedy 1.12
times, greedy has more runs over a million (33 against 20) and more
busts under 50 000 (38 against 19). Risk is a gamble with a fair or
better expectation, which is what it should be. And the best of a few
runs, which is what the title and `MISSED BY` show, rewards it: the
greedy bot's best of 3 runs beats the safe bot's in 25 of 34 blocks,
its best of 10 in 9 of 10.

So no rule change is needed for the player's number. A keeps the
reading honest: `probe_metrics` gains the paired row and the best-of-3
row (S12, S13), and 100 seeds becomes the default for run-level
comparisons. Whether risk should also win the typical run is decision
2.

### Finding 4: drag against keys

**Critic's question: should keys and touch fly the same ship?** Round
five's answer stands (keys set a speed, a finger a place; touch is
brought towards keys). The new probe (100 seeds, section 7 table 4) does
not show a clean speed effect: the drag-steered greedy bot wins 54 of
100 at drag 5, 36 at 4 (worse than keys' 39), 45 at 3 and 43 at 2.5
(keys' speed). The gap at 5 looks like the bot's steering meeting the
cap, not a hand's. Decision 3 keeps 5 until a hand says otherwise
(round five's human check 2, still open).

### Finding 5: a broken CADET shield is easy to miss

**For the player**: when a shield breaks, its ring shatters: 8 shards
in the shield's colours fly out 12 px over 12 steps (drawn only, the
game crate detects the shield going from on to off with the ship in
play). In CADET a callout `SHIELD GONE` (scale 2, GOLD on its plate)
stands over the field for 90 steps, because there the next hit costs a
ship. The `shield` sound stays.

**Tests** (B1): `a_shield_break_shatters` (frames after a shield hit
differ from a plain ship's in the ring's box for 12 steps, then match),
`cadet_says_shield_gone` (CADET only, 90 steps), screenshots
`shield-shatter` and `cadet-shield-gone`.

### Finding 6: pellets and drones in deuteranopia

The pellet's lit colour ORCHID simulates to a pale blue (b* -37) next
to the drones' BLUE and SILVER. `PELLET` [RED, ORCHID, WHITE] ->
[RED, SALMON, WHITE] keeps the pellet warm in every simulation (S16)
and keeps its round, pulsing, white-cored shape. SALMON is the darts'
light colour; a dart is an enemy too, and its shape differs. The
change is a look the game has had since round one, so it is decision 4.

**Tests** (P): `pellets_stay_warm_for_colour_blind_eyes` in
`palette.rs` (Machado matrices for deuteranopia and protanopia, CIE76
in CIELAB; about 40 lines: the pellet's lit colour has b* at least +20
in both and is at least dE 35 from every `DRONE` colour), and the
existing `threats_stand_out_on_every_hull` and
`every_sub_palette_is_master` stay green.

## 3. Work split

Four build parts with disjoint files, plus checks. Every part runs
`rustgame-checks` (scoped while working, full before its PR), keeps
one item a commit with its failing-first test first, and writes its
figures in its PR body. Every cargo, xtask, checks.sh or probe run is
wrapped in `flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`,
each worktree has its own `target/` (never a shared `CARGO_TARGET_DIR`,
see `rustgame-checks`), and no two parts build bevy at once on this
machine. Nobody but B2 edits this plan, `plans/claude/skyfire.md` or the
README.

| Part | Agent | Owns (only these files) | Items | Lines |
|---|---|---|---|---|
| A, core | `game-rust-dev` | `crates/skyfire-core/**` | `CADET_LULL_DRAIN`, `gauge_holding`, `ships_lost`; decision 1's `launch_shield`, decision 2's `EXTRA_SHIP_FIRST`, decision 3's `DRAG_SPEED` if chosen; probe rows (paired seeds, best of 3, ships lost per run, `SKYFIRE_PROBE_LAPSE` for the ladder); tests | about 250 |
| P, palette | `game-rust-dev` | `games/skyfire/src/palette.rs` | decision 4 and its test | about 60 |
| B1, screens | `game-rust-dev` | `games/skyfire/src/game.rs`, `game/draw.rs`, `game/tests.rs`, `game/tests/**` | chip slop and moat, END RUN, shield shatter and `SHIELD GONE` | about 400 |
| B2, wiring | the same `game-rust-dev` as B1, after B1 and A | B1's files plus `game/progress.rs`, `README.md`, `plans/claude/skyfire.md`, this plan, the summary | the CADET clear tip and chip (decision 1), the holding gauge's look, the launch shield and `normal_sector` (if chosen), screenshots, docs | about 250 |
| F, browser | `frontend` | none (reports; `web/` or `crates/sandbox-ui/src/pointer.rs` only for a defect, said before editing) | headless mobile browser at 844 x 390, 844 x 340 and 667 x 300 (bars showing): chip target and moat in CSS px on title and game over, a tap 1 px beyond the moat starts; END RUN two taps; the CADET CLEAR page (not reached last round) | report |
| T, QA | `game-tester` | tests only, for bugs found | after A + B2: CADET runs with the lull hold (no farming: a chain cannot grow without kills), the gate's two pages, END RUN at every phase (route, dock, boss, banner, salvage), the moat at every edge in both layouts, the launch shield on and off | report |

### Interfaces (fixed now; any change goes through this plan)

**A provides** (no new `Event` or `Sound` variant, so master's game
crate compiles at every A commit):

```rust
// crates/skyfire-core/src/lib.rs
/// In CADET, in a lull with the ship at or above `QUICK_LINE`, the chain
/// gauge drains on this share of steps (numerator, denominator).
pub const CADET_LULL_DRAIN: (u32, u32) = (1, 5);
impl Field {
    /// The chain is on and its gauge is held by `CADET_LULL_DRAIN`.
    pub fn gauge_holding(&self) -> bool;
    /// Ships lost so far this run.
    pub fn ships_lost(&self) -> u32;
    /// Decision 1, option B only: call before the first step at full
    /// pace; the first ship comes shielded (later ships do not).
    pub fn launch_shield(&mut self);
}
```

**P provides**: `palette::PELLET` recoloured; no name added or removed.

**B1 uses**: nothing new. **B2 uses**: `gauge_holding`, `ships_lost`,
`cadet_clear`, `launch_shield`.

### Branches and merge order

All parts start from master (84bfa41, plus #104 if merged). Branches
`skyfire-round6-core` (A), `skyfire-round6-palette` (P),
`skyfire-round6-screens` (B1), `skyfire-round6-cadet` (B2, from B1
merged with A). Every merge deploys, so each is a coherent game:

1. **P** alone: the pellets read warm.
2. **B1** alone: the moat, END RUN, the shatter.
3. **A + B2** stacked: CADET's chain, the gate, the launch shield and
   any normal-pace numbers the user chose. A alone would change CADET
   with no gauge look and no gate text, so it never reaches master
   without B2.

A and P build only small crates and may run while nothing else builds;
B1 and B2 build the game. Merges only when the user asks
(`rustgame-ship`).

### Cut lines

If time runs short, cut in this order: the holding gauge's colour (B2),
`SHIELD GONE` (keep the shatter), the slop growth (keep the moat).
Never cut the moat or END RUN without the other: together they answer
the critic's cost of a miss.

## 4. Verification

1. **Checks**: `rustgame-checks` full on each PR branch, quoted in each
   PR.
2. **Probe**: A runs `probe_metrics` at 20 and 100 seeds, both paces,
   with the ladder (`SKYFIRE_PROBE_LAPSE` 0.2 to 0.6) before and after;
   normal rows identical unless decision 1, 2 or 3 changed a number,
   in which case the before and after are reported.
3. **Screenshots** (`rustgame-pixel-art`, both layouts, looked at by
   B2 and the designer): pause with END RUN armed and not, the chip
   moat drawn in a debug shot, the shatter strip, `SHIELD GONE`, the
   holding gauge, both CADET clear pages, a busy boss frame with the
   new pellets (normal and simulated deuteranopia).
4. **F's browser check** (section 3), on B2's branch.
5. **T's QA pass** on the A + B2 branch.
6. **game-critic re-critique** against 84bfa41, same seeds and
   measures, plus the 100-seed paired rows.

## 5. Open decisions for the user

**Taken (2026-12-05, the user):** decision 1 A + B (gate the tip and
the launch shield for new pilots); decision 2 A (no rule change);
decision 3 A (drag cap stays 5); decision 4 A (PELLET light ORCHID ->
SALMON). Decision 5 was not put to the user; it takes the
recommendation, A (an ended run is a normal game over).

### Decision 1: the step from CADET to NORMAL

| Option | What changes | Probed effect | Cost |
|---|---|---|---|
| A. Gate the tip (CADET only) | `NOW TRY NORMAL` and the chip on NORMAL only after a clear with no ship lost; otherwise `NEXT: NO SHIP LOST`, chip on CADET | no-loss clears by lapse 0.2 to 0.6: 22, 11, 8, 5, 3 of 40; graduates ending NORMAL in sector 1: about 16 % against 25 % | a 7-minute lap may be repeated; reverses round five's "chip to NORMAL after any clear" |
| B. Launch shield for new pilots (normal pace) | the first ship of a NORMAL run is shielded until a NORMAL run reaches sector 3 | lapse 0.6: sector-1 ends 51 -> 25 of 100, first loss 7.0 -> 21.5 s; lapse 0.4: 31 -> 8, lap 1 clears 15 -> 31 | a new pilot's NORMAL best is a little easier; experienced players never see it |
| C. Launch shield for everyone | every NORMAL run's first ship shielded | greedy wins 39 -> 57 of 100, geomean 216 154 -> 610 608; safe 45 -> 59 | every saved best becomes easy to beat; the run economy shifts |
| D. Lighter NORMAL sector 1 | sector 1 at 75 % of its waves | lapse 0.6: 51 -> 37 of 100; lapse 0.4: 31 -> 15 | a weaker opening for everyone, a smaller effect than B |
| E. CADET ramps to NORMAL density | CADET's budget share rises from 1/2 at sector 1 to 1 at sector 8 | lapsing CADET clears 23 -> 15 of 40, greedy 36 -> 32 | CADET harder; bots cannot show whether it prepares anyone |
| F. Wait | nothing until human check 1 | | the critic's item stays |

**Recommendation: A and B together.** A makes the advice true without
touching NORMAL; B removes the first-sector wall for exactly the
players the wall stops, and switches itself off. If the user wants no
normal-pace change at all, A alone.

### Decision 2: risk per run

| Option | What changes | Probed effect (normal, 100 seeds) | Cost |
|---|---|---|---|
| A. No rule change | the probe gains the paired and best-of-3 rows | greedy beats safe on 53 of 100 seeds, geomeans 1.12; best of 3 greedy higher in 25 of 34; medians greedy 67 750, safe 136 550 | the typical risky run still ends lower than the typical safe one |
| B. First extra ship at 40 000 (`EXTRA_SHIP_FIRST` 80 000 -> 40 000, gaps still doubling: 40, 120, 280, 600 thousand...) | risk's score buys ships sooner | greedy wins 39 -> 46, safe 45 -> 49; medians greedy 226 100, safe 189 200; geomean ratio 1.34; best of 3: 26 of 34 | easier for everyone; bests inflate |
| C. First extra ship at 50 000 | the same, smaller | greedy wins 43, safe 46; medians 127 000 and 142 250; geomean ratio 1.20 | as B, smaller |

**Recommendation: A.** The best, which is what the player keeps,
already rewards flying high three times in four; risk as a gamble
with a fair expectation is the genre's shape. Human check 3 can move
this to B.

### Decision 3: the drag cap

| Option | Probed effect (greedy steered by drag, normal, 100 seeds) | Cost |
|---|---|---|
| A. Keep `DRAG_SPEED` 5 (`DRAG_MAX` 6) | 54 wins, geomean 372 521 (keys 39 and 216 154) | the bot gap stays |
| B. 4 (`DRAG_MAX` 5) | 36 wins, geomean 145 319: worse than keys | round three's trailing finger returns (40 px in 10 steps) |
| C. 3 | 45 wins, 219 904 | slower than a thumb's flick by far |

**Recommendation: A.** The bot response is not monotonic (4 is worse
than keys, 3 and 2.5 match them), so it measures the bot's steering,
not a hand's. Round five's human check 2 (touch upright, sector 2
boss, quick flicks) decides.

### Decision 4: the pellet colour

| Option | Effect | Cost |
|---|---|---|
| A. `PELLET` light ORCHID -> SALMON | warm in deuteranopia and protanopia (b* +45 and +32 against -37 and -51) | the pink pellets are a look since round one; SALMON is also the darts' light colour |
| B. Keep pink; draw the drones with a dark keyline | the drones' outline differs; hue still the same | shape only, as today, which the critic flagged |
| C. Keep as is | | item 6 stays |

**Recommendation: A.**

### Decision 5: what END RUN keeps

| Option | Effect |
|---|---|
| A. An ended run is a game over: best and splits saved if beaten, earned medals kept, not a TRY CADET loss | honest: the score was flown |
| B. An ended run saves nothing | a mistaken run leaves no trace, but a player could fly well, end and lose the record by habit |

**Recommendation: A.**

## 6. Human checks: what each decides

The critic's five checks, on a phone. Checks 1, 2 and 4 test this
round's build; check 3 can run on the live site now and is the only one
that can change decision 2.

| Check | Bears on | If yes | If no |
|---|---|---|---|
| 1. A newcomer: two CADET runs, then two NORMAL; time the first NORMAL loss | decision 1 | reaches sector 3 at NORMAL: done | dies in sector 1 after a clear: decision 1's option D next, or a lower `CADET_LULL_DRAIN` if the chain was never felt |
| 2. Smallest phone at hand, sideways in a browser with bars: switch modes on game over ten times | S9, S10 | no run started by mistake: done | a defect for `game-tester`; widen the moat |
| 3. Experienced player, NORMAL, one run on the QUICK line, one low | decision 2 | flying high feels worth it: A holds | the low run scores more and feels better: B |
| 4. CADET, one hit on purpose with no chain: did you notice the shield had gone? | finding 5 | done | `SHIELD GONE` to scale 3 or a field tint, a follow-up |
| 5. Phone speaker, MUSIC 3, a bomb in the boss's rage: biggest sound, harsh? | none this round (round five's bomb) | done | the bomb's crack is softened in a follow-up (`game-music`) |

## 7. Probe evidence

Scratch copy of `crates/skyfire-core` at 84bfa41 (renamed
`skyfire-probe`, its own target dir) with knobs read from the
environment: CADET gauge rate, CADET lull drain (always, or only with
the ship at or above `QUICK_LINE`, and its rate), CADET budget ramp,
NORMAL sector 1 and 2 budget shares, a first-ship or every-ship shield
at normal pace, `QUICK_LINE`, `EXTRA_SHIP_FIRST`, `DRAG_SPEED`, the
greedy bot's `HUNT_Y`, the lapsing pilot's lapse, and a per-run ships
lost row. With every knob at its default the probe reproduced master's
rows exactly (greedy 8 wins, 223 700; safe 14, 551 550; random 14.2 s
first loss; CADET lapsing 13 clears). Kept in the session scratchpad,
not the repo.

**Table 1, CADET chain** (seeds 1 to 20; greedy / lapsing / safe):

| CADET variant | x2 share | x3 share (greedy) | CHAIN 25 runs | best chain | greedy CADET score |
|---|---|---|---|---|---|
| today | 0.18 / 0.17 / 0.14 | 0.01 | 2 / 1 / 0 | 23 / 21 / 18 | 236 750 |
| gauge at x0.75 | 0.20 / 0.19 / 0.15 | 0.01 | 2 / 1 / 0 | 23 | 238 000 |
| gauge at x0.5 | 0.24 / 0.23 / 0.16 | 0.01 | 3 / 1 / 1 | 23 | 239 950 |
| gauge at x0.375 | 0.30 / 0.29 / 0.17 | 0.04 | 10 / 7 / 1 | 25 | 262 500 |
| no drain in a lull | 0.95 / 0.93 / 0.67 | 0.89 | 18 / 15 / 16 | 139 | 743 150 |
| lull drain 1/4 (any height) | 0.48 / 0.40 / 0.16 | 0.12 | 14 / 10 / 1 | 28 | 273 050 |
| lull drain 1/2 (any height) | 0.23 / 0.22 / 0.14 | 0.01 | 3 / 1 / 0 | 23 | 239 650 |
| lull hold up high only | 0.95 / 0.93 / 0.14 | 0.89 | 18 / 15 / 0 | 139 | 743 150 |
| lull drain 1/3 up high | 0.30 / 0.29 / 0.14 | 0.04 | 10 / 7 / 0 | 25 | 260 600 |
| lull drain 1/4 up high | 0.48 / 0.40 / 0.14 | 0.12 | 14 / 10 / 0 | 28 | 273 050 |
| **lull drain 1/5 up high** | **0.64 / 0.54 / 0.14** | **0.27** | **17 / 13 / 0** | **34** | **310 800** |
| lull drain 1/6.7 up high | 0.81 / 0.74 / 0.14 | 0.54 | 18 / 14 / 0 | 43 | 341 950 |
| normal pace, for reference | 0.59 / 0.48 / 0.27 | 0.28 | 10 / 4 / 8 | 32 | |

40 seeds, lull drain 1/5 up high: greedy x2 0.64, x3 0.28, CHAIN 25 in
33 of 40 (normal 0.59, 0.28, 20 of 40); lapsing 0.55, 23 of 40; safe
0.14. Survival rows identical to today's CADET in every variant.

**Table 2, the ladder** (40 seeds; CADET with the lull drain 1/5):

| Lapse | CADET clears | no ship lost | at most 1 lost | NORMAL clears | NORMAL sector-1 ends |
|---|---|---|---|---|---|
| 0.2 (greedy) | 36 | 22 | 32 | 16 | 1 |
| 0.3 | 30 | 11 | 22 | 16 | 4 |
| 0.4 | 24 | 8 | 18 | 8 | 13 |
| 0.5 | 25 | 5 | 17 | 7 | 18 |
| 0.6 (lapsing) | 23 | 3 | 11 | 4 | 20 |

Ships lost by CADET's winners (0, 1, 2, 3): lapse 0.2: 22, 10, 3, 1;
0.6: 3, 8, 11, 1.

**Table 3, the step to NORMAL** (lapsing pilot 0.6 / 0.4, normal pace):

| Variant | 40 seeds: sector-1 ends, clears | 100 seeds: sector-1 ends, first loss | greedy wins, safe wins (100 seeds) |
|---|---|---|---|
| today | 20, 4 / 13, 8 | 51, 7.0 s / 31, 12.1 s | 39, 45 |
| first ship shielded | 13, 4 / 1, 14 | 25, 21.5 s / 8, 61.8 s (clears 15 -> 31) | 57, 59 |
| every ship shielded | 4, 15 / 0, 21 | | |
| sector 1 at 75 % | 14, 1 / 9, 6 | 37, 9.7 s / 15, 12.5 s | 43, 48 |
| sectors 1 and 2 at 75 % | 14, 1 / 9, 9 | | |
| first ship shielded + sector 1 at 75 % | 8, 3 / 0, 14 | | |
| CADET ramp to 3/4 / to full (CADET clears) | lapsing 17 / 15 of 40 (today 23); greedy 35 / 32 (36) | | |

**Table 4, risk and drag** (normal pace):

| Variant | Seeds | Greedy wins, median, geomean | Safe wins, median, geomean | Paired: greedy higher | Best of 3 / of 10 |
|---|---|---|---|---|---|
| today | 20 | 8, 223 700 | 14, 551 550 | | |
| today | 40 | 16, 144 250 | 22, 222 400 | | |
| today | 100 | 39, 67 750, 216 154 | 45, 136 550, 192 671 | 53 of 100 | 25 of 34 / 9 of 10 |
| greedy hunts at y 195 (bot) | 40 | 16, 52 650 | | | |
| greedy hunts at y 165 (bot) | 40 | 18, 91 800 | | | |
| `QUICK_LINE` 220, hunt at 215 | 40 | 14, 53 950 | 22, 222 400 | | |
| extra ship at 50 000 | 100 | 43, 127 000, 249 098 | 46, 142 250, 207 152 | 53 | 26 of 34 / 10 of 10 |
| extra ship at 40 000 | 100 | 46, 226 100, 290 253 | 49, 189 200, 216 183 | 53 | 26 of 34 / 10 of 10 |
| drag 5, greedy by drag | 100 | 54, 793 750, 372 521 | | | |
| drag 4 | 100 | 36, 67 400, 145 319 | | | |
| drag 3 | 100 | 45, 117 650, 219 904 | | | |
| drag 2.5 (keys' speed) | 100 | 43, 69 100, 241 323 | | | |

Hunting lower or higher does not save the greedy bot: its early losses
come from sitting under the wave, not from its height. Runs over a
million (100 seeds): greedy 33, safe 20; under 50 000: greedy 38, safe
19.

**Colour** (Machado 2009 matrices on linear RGB, CIE76 in CIELAB):
ORCHID simulates to b* -37 (deuteranopia) and -51 (protanopia), dE 38
and 53 from SILVER; SALMON to b* +45 and +32, dE 45 and 36 from SILVER,
135 and 112 from BLUE.

## 8. Not now

- **No drain at all in a CADET lull**: the chain never breaks (best 139
  links); it would teach that the chain is free.
- **Halved chain tiers in CADET**: changes what x2 means between modes;
  the lull drain reaches normal's shares with normal's tiers.
- **A middle mode between CADET and NORMAL** (normal waves, every ship
  shielded): the smoothest ladder in the probe (lapse 0.6: 4 of 40
  sector-1 ends, 15 clears) but a new chip entry, best slot and page;
  revisit if decision 1's B is declined and check 1 fails.
- **Raising `QUICK_LINE`**: the bot gained nothing and earned less
  (14 wins, 53 950).
- **Tap-anywhere replaced by a PLAY button on game over**: breaks the
  family's one-tap start; the moat does the job.
- **A key-specific best table**: still splits a small table (round
  five).

## Measurements

Gathered from the parts in `skyfire-round6.summary.md`.
