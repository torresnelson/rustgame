# Skyfire: round eleven interface (spec)

Status: spec, not built. Author: `ui-expert`. Base: `65094b0` (master
`7c5ca2f` plus the round ten critique, PR #119). Input:
`plans/claude/reviews/skyfire-critique-round10.md`, problems 2 to 5 and
its smaller notes. Problem 1 (the newcomer's wall at sector 4) is
`game-designer`'s and is not touched here: no rule, number or balance
changes in this spec.

Kept from the user's earlier picks:
- hangar 1 C: one tap on the first launch, then the rail or a key only;
- hangar 2 A: the BRIEFING board on the first launch;
- banners 1 A: ranked, expiring, a live banner replaced once read,
  alerts interrupt and the cut banner comes back.

Four decisions are left for the user (section 4); six fixes need none
(section 3).

## 0. How this was measured

- Screenshots: `shots.sh skyfire` on `65094b0`, both layouts (portrait
  canvas 256 x 460, landscape 560 x 336). Zoomed crops in
  `plans/claude/ui/skyfire-round11/`.
- Mock-ups are real renders: a scratch copy (`git archive`, session
  scratchpad `ui11/rg`, not committed) with the proposed fixes and the
  recommended options patched into the game crate, rendered by the
  crate's own `screenshots` test. The patch is about 80 lines; it is a
  prototype, not the build (no tests were written for it).
- Phone size, from the web shell's fit:

  | View (CSS px) | Canvas | CSS px per canvas px | Scale 1 caps | Scale 2 caps |
  |---|---|---|---|---|
  | 390 x 844 upright | 256 x 460 | 1.523 | 10.7 | 21.3 |
  | 844 x 390 sideways | 560 x 336 | 1.161 | 8.1 | 16.3 |
  | 844 x 340 sideways, bars | 560 x 336 | 1.012 | 7.1 | 14.2 |

- Banner timing: `qa_banner_timing` (release, 30 seeds,
  `SKYFIRE_BANNER_SLOW=0`) on `65094b0`, log in the scratchpad
  (`banner0.log`).
- First revenge shot of lap 2: a scratch core test
  (`ui_lap_two_revenge_timing`, appended to a copy of
  `crates/skyfire-core/src/tests.rs`): `Field::with(seed, default)`,
  `lap = 2`, `start_stage(1)`, flown by the core's `dodge_firing`, seeds
  1 to 30; it counts steps from the lap's first sector start to the
  first revenge bullet. Another pilot than the banner probe's, so the
  two are compared as distributions, not seed by seed.
- Tap areas: every canvas pixel classified by the hangar's tap rules
  (`hub.rs`, `hangar_press`), script `ui11/areas.py`.
- Contrast: WCAG 2 from the master palette.

Every item is **observed** (screenshot, run, measurement) unless tagged
**inferred**.

## 1. Evidence

### 1.1 LAUNCH's frame on the first call (critique 4)

`call-before-after@4x.png`, top half. Upright, on every hangar entry
the keyboard focus is on LAUNCH, so its focus ring is drawn: a 2 px
white ring 2 px outside the plate (`focus_ring`), canvas rows 444 and
445. The plate itself ends on row 441. The call `TAP OR PRESS SPACE`
is centred on row 451 at scale 2 (rows 444 to 457, its black outline
from row 443). The ring runs through the top two rows of every letter:
on the first screen a newcomer sees, the call to act reads as one line
with an overline. The shared text checks (`tests/text.rs`) log text and
black boxes, not frames or rings, so nothing compares them.

Sideways is clear: the ring ends on row 301, the call starts on row 310.

### 1.2 The tap rule after the first visit (critique 2)

Share of the canvas by what a tap does (`d1-tapmaps-now-vs-B@2x.png`,
left: today):

| Layout, visit | Launch | Bay (opens a panel) | Chip | Nudge only | Buttons |
|---|---|---|---|---|---|
| Upright, first launch | 87.3 % | (board) | 5.7 % | 4.3 % (moat) | 2.7 % |
| Upright, later | **26.5 %** (rail band) | 25.0 % | 5.7 % | **40.0 %** | 2.7 % |
| Sideways, later | 19.2 % | 37.0 % | 3.6 % | 38.1 % | 2.1 % |

- From the second visit the middle third of the upright screen is bays;
  a tap there opens a panel (one more tap on BACK to come out).
- A tap on the wall above the rail, between bays or round BEST only
  nudges: LAUNCH and the call turn gold, `TAP LAUNCH TO FLY`, for 20
  steps (0.33 s), `focus-nudged` shot.
- Nothing on the later wall says how to start until a stray tap: the
  call line is drawn only on the first launch and after a nudge
  (`wall-before-after@2x.png`, left).
- The second visit is also the first light-up (MEDALS, LOG, ARMORY
  open after run 1). A tap during a light-up skips it *and then acts*
  (hangar spec 5.1), so a "tap anywhere" learnt on visit one lands on a
  bay that is still lighting and opens it. **Inferred** (no person
  seen).

### 1.3 Lap 2's news (critique 3)

At a lap start the game asks, in this order: the sector's title (Place,
two lines), then `lap_banners(lap)` (News): lap 2 `BOSSES MK II`,
`REVENGE FIRE`; lap 3 `ELITE TIDE`, `SHIELDS SCARCE`; laps 4 and 5
`SHORT FUSE`. A News banner may not replace a Place banner, and equal
ranks wait for the full 2 s, so the second news comes 4 s in.

| Message (30 seeds, fast pilot) | n | median wait | max wait |
|---|---|---|---|
| `LAP 2 SECTOR 1` | 26 | 8 steps (0.13 s) | 33 (0.55 s) |
| `BOSSES MK II` | 26 | 128 (2.13 s) | 153 (2.55 s) |
| `REVENGE FIRE` | 26 | 248 (4.13 s) | 321 (5.35 s) |
| `ELITE TIDE` | 2 | 120 (2.0 s) | 120 |
| `SHIELDS SCARCE` | 2 | dropped once (lap over), 243 once | |

First revenge bullet of lap 2, sector 1 (scratch core test, 30 seeds):
engaged (first enemy on screen) at step 15 to 17; **first revenge
bullet median 111 steps (1.85 s), min 24 (0.4 s), max 356 (5.9 s)**;
10 of 30 under 1 s. Against that distribution, a `REVENGE FIRE` shown at
4.13 s comes after the first revenge bullet in 26 of 30 runs. The rule
that bites first is told last; the one that waits for the boss (MK II,
some 40 s later) is told first.

Show-then-tell already exists: lap 1 marks spite fliers (a pulsing
gold and scarlet core) from sector 4, so a pilot who reached lap 2 has
seen revenge fire on marked fliers. Lap 2's news is that *every* flier
now fires back.

### 1.4 The failing probe (critique 3, the defect)

`qa_banner_timing` fails on `65094b0`:
`seed 18: LAP 2 SECTOR 4 Some(91) in Waves@12`. The log:

    32523  REACTIVE PLATE asked (route of sector 11); shown 32621
    32531  MISSILE RACK asked; waits behind it (equal rank, 2 s); shown 32741,
           in the Clear leg, 7 steps before the jump
    32748  LAP 2 SECTOR 4 asked; MISSILE RACK is two lines and unread
           (read at 8 + 90 = 98 steps), so the title waits to 32839: 91 steps

Cause: rule 3 of the banners spec forbids replacing a banner before it
is read, and nothing stops a two-line News plate from opening in the
last steps before a jump. The planned worst case (0.78 s) did not cover
two items taken together late in a route. Same kind of risk in
`Leg::Victory` before a lap start.

### 1.5 Upright small print (critique 5)

Scale 1 is 10.7 CSS px upright (Apple's 11 pt floor is just above,
XAG 101's 29 px far above; this repo's in-play floor is 8 to 10). What
is drawn at scale 1 on the upright hangar, and whether scale 2 fits:

| Where | Text | Room (canvas px) | Scale 2 width | Fits |
|---|---|---|---|---|
| Lit bay inside (LOG, DAILY, SETUP) | `RUNS 4`, `BEST 8400`, `NOT FLOWN`, `SOUND ON` | 72 x 40 inside | 70 to 106 | only as a value without its word (`4`, `8400`, `ON`) |
| Shut bay condition | `SECTOR 4` / `AT NORMAL`, `CLEAR` / `SECTOR 1`, `WIN AT` / `HEAT 2` | 72 x 40, minus pips and hazard foot | 94 to 106 a line | no |
| MEDALS hints, pinned mark | `NO MISS, NO BOMB` (16 chars) | 204 x 33 cell | 190 | yes, row 37 px holds 14 + 2 + 14 |
| SETUP key list | 5 lines, longest `B, K: BOMB  P: PAUSE` (20) | 228 wide, 182 tall | 238 for that line | yes if that line splits in two (7 lines x 18 = 126) |
| NEW tag, LOG locked row, CHART notes | `NEW`, conditions | | | kept: tags are read by colour first |

Sideways every one of these is already scale 2 (16.3 CSS px).

### 1.6 Smaller notes

- **A locked heat looks live.** `locked-before-after@2x.png`, left: chip
  `< HEAT 1 >` in DIM, `WIN AT NORMAL` under it, yet LAUNCH stays white
  with its flame idling. A tap there nudges. Also seen: the pinned goal
  and the line under the chip both say `WIN AT NORMAL`
  (noted, not changed).
- **The launch is a cut.** LAUNCH -> the field on the same step; the
  fighter on the rail (canvas 128, 362, scale 2) never moves; in play
  the ship starts at canvas (128, 344) at scale 1. Taste.

## 2. Problems, ranked (player terms)

| # | Problem | Cost | Tag |
|---|---|---|---|
| P1 | Lap 2's rule that bites first (revenge fire) is told 4.1 s in, after the first revenge bullet in 26 of 30 runs; the boss rule is told first | missed information while in danger | craft; observed (bots) |
| P2 | A sector's title can wait 1.5 s behind an item plate that opened just before the jump; the probe fails | the place named late | defect; observed |
| P3 | After the first visit the middle of the screen opens panels and most of the rest only nudges; nothing says how to start until a miss; a tap during the first light-up opens a bay | wrong action, a returning player lost for a tap | craft; observed rule, inferred people |
| P4 | Upright, the LAUNCH focus ring cuts the first call to act | the first screen reads untidy | defect; observed |
| P5 | Upright small print at 10.7 CSS px: lit-bay status, shut conditions, medal hints, key list | slow reading at rest | craft; observed size, inferred legibility |
| P6 | LAUNCH looks live on a locked heat | a wasted tap | craft; observed |
| P7 | The launch is a cut; the fighter never leaves the rail | flat moment | taste |

## 3. Fixes that need no decision

Each is one commit in the game crate, test first, before and after
screenshots in both layouts.

### F1. The call clears LAUNCH (P4)

- Upright `HangarLayout::launch` 40, 402, 176, **36** (was 40): plate
  rows 402 to 437, focus ring rows 398 to 441. `call` (128, **452**)
  (was 451): text rows 445 to 458, outline 444 to 459. Two clear rows
  (442, 443) between ring and outline; the ring's top (398) stays one
  row under the deck's keyline (396).
- LAUNCH at scale 3 (21 px) in a 36 px plate: 5 px above and below
  inside the blue line. The plate is 55 CSS px tall at 390 x 844 (the
  launch target is still the whole rail band).
- Sideways unchanged.
- Mock: `call-before-after@4x.png`, bottom half.
- Test `the_call_clears_launch_and_its_ring`: both layouts, first
  launch and nudged, focus on LAUNCH: the call's rect grown by 1
  (outline) does not meet the plate grown by 4 (ring), and is on the
  canvas.
- Test (shared text checks): `draw::log` also logs frames and rings
  (`draw_box` outlines, `focus_ring`, `canvas.outline` on plates) as
  `log.frames`; new `no_frame_crosses_text`: on every screen of
  `text::screens()`, no frame's 1 px lines meet any text rect grown by
  its outline. This is the check that missed P4.

### F2. A sector's name before late news (P2)

Inside decision 1 A, no new rank: a waiting News or Record message does
not **start** in `Leg::Clear(left)` or `Leg::Victory(left)` when `left`
is less than its read (`GROW` + `READ_STEPS` or `READ_STEPS_TWO`); it
waits, and the title of the next sector shows first. Items keep their
`Held` expiry, so they show after the title (Place beats News, once
the title is read: 1.63 s).

- `Now` gains `jump_in: Option<u64>` (the steps left of a Clear or
  Victory leg), filled in `banner_now`.
- `Banners::next` skips a News or Record message that cannot be read
  before the jump.
- Expected effect on seed 18: `MISSILE RACK` shows after `LAP 2 SECTOR
  4` (about 1.6 s into the sector); the title at once. Inferred until
  the probe re-runs.
- Tests (`tests/banners.rs`, plain values): `news_waits_for_the_jump`
  (a two-line item asked with `jump_in` 40: not started; the title
  asked after the jump shows at once; the item after it reads),
  `news_that_fits_before_the_jump_still_shows` (`jump_in` 120: shown).
  `qa_banner_timing` passes at `SKYFIRE_BANNER_SLOW` 0 and 120.

### F3. A locked heat's LAUNCH is shut (P6)

- On a locked heat: LAUNCH's outer line GREY (5.0:1 on BLACK), its word
  DIM (4.9:1), the flame off (show first: the ship is cold), no call
  line. A tap on the rail still nudges and turns the condition under the
  chip gold, as today.
- Mock: `locked-before-after@2x.png`.
- Test `a_locked_heat_draws_launch_shut`: pixel probe of the plate's
  word colour and the flame area, locked and open, both layouts.

### F4. Big print where it fits (P5, the part that needs no choice)

Upright only (sideways is already scale 2):

- **Lit bays**: icon centred at the inside's y + 10, the value at scale
  2 under it (top y + 27): LOG `4` (the runs), DAILY the day's best
  (`NONE` when not flown; above 99 999 as thousands, `123K`), SETUP
  `ON` / `OFF`. MEDALS and CHART keep their pips. Value caps 21.3 CSS
  px (was 10.7). The word (`RUNS`, `BEST`, `SOUND`) goes: the sign and
  icon name it. Mock: `wall-before-after@2x.png`.
- **MEDALS**: the second line (hint, `EARNED`, the pinned `YOU 41 OF
  60`) at scale 2, at the cell's y + 18 (was 19). Mock:
  `medals-before-after@2x.png`.
- **SETUP keys**: scale 2, 18 px pitch, `B, K: BOMB  P: PAUSE` split
  into `B, K: BOMB` and `P: PAUSE` (upright only); 6 lines, 7 with the
  FULL key. Mock: `setup-before-after@2x.png`.
- Tests: `hangar_texts_fit` extended (each upright bay value and
  MEDALS line inside its rect at scale 2; a 6-digit DAILY best becomes
  `K`); `decision_text_is_scale_two_on_every_screen` drops the `Small`
  reasons these lines used (`Status`, `KeyHelp` on the upright hangar).

### F5. The probe as a regression test (P2)

`qa_banner_timing` stays `#[ignore]` (release). New plain test
`a_sector_title_never_waits_behind_late_news`: a `Banners` fed the
seed 18 sequence (two items in a Clear of 12 and 7 steps left, then the
title): the title shows within 60 steps of its ask.

### F6. The lap news table follows decision 2

Whatever D2 picks, `every_message_has_a_rank` and the rank table in
`Game::plan` gain the changed rows, and `game-designer` signs off which
twist "bites first" per lap (section 4, D2).

## 4. Decisions for the user

**Taken (2026-12-07, the user):** D1 A (keep pick 1 C and say it: a
blinking `TAP LAUNCH OR SPACE` from the second visit; a tap during a
light-up only skips it), D2 A (each twist at its moment), D3 A (a tap
or Fire on a shut bay shows its condition big for 2 s), D4 B (the rail
scrolls away under the ship over 0.3 s, no input delay).

### D1. Starting from the hangar after the first visit (P3)

Your pick 1 C stands in options A and C; B changes it.

- **A. Keep 1 C and say it on the wall (recommended).** From the second
  visit the call line is always drawn under LAUNCH, blinking as the
  first launch's call does (on two thirds of the time): `TAP LAUNCH OR
  SPACE` (19 characters, scale 2, 21 CSS px), white; gold after a stray
  tap. A tap during a light-up only skips it (no bay opens, no launch);
  the next tap acts. A tap on a shut bay rattles it and explains it
  (D3), and no longer turns LAUNCH gold (the answer is on the bay).
  Mock: `wall-before-after@2x.png`, right; `wall-after-landscape@2x.png`.
  Cost: about 20 lines; tests `the_later_wall_says_how_to_launch`,
  `a_tap_in_a_light_up_only_skips`. Taps per start for a returning
  pilot: 1 if they read the call, 2 after one miss (inferred).
- **B. Anything off a bay launches.** From the second visit, every tap
  that is not a bay, the chip, a corner button or a 6 px moat round each
  bay and the chip launches (`d1-tapmaps-now-vs-B@2x.png`, right).
  Launch area upright 26.5 -> 56.5 %, nudge 40.0 -> 10.0 %; sideways
  19.2 -> 46.9 % and 38.1 -> 10.4 %. Closest to "tap anywhere", but a
  thumb that misses a bay by 7 px starts a run instead of opening it
  (wrong action, costly: a run counted, a NEW tag still waiting).
  Changes your 1 C. Cost: about 15 lines; `later_only_the_rail_or_a_key_starts`
  rewritten.
- **C. The rail rule from the very first launch.** The first launch
  also starts only from the rail band or a key; a tap on the BRIEFING
  board nudges. One rule on every visit, but the newcomer's first start
  becomes "find LAUNCH" instead of "tap anywhere" (the first screen's
  call would say `TAP LAUNCH OR SPACE`). Changes 1 C's first half.

Recommendation: **A**. It keeps the rule you picked, removes the silent
middle (the call is always there) and the one surprise that is
inferred to cost most (a bay opening under a light-up skip).

### D2. Lap news at its moment (P1)

Your pick 1 A (replace once read) stands in every option.

    lap 2 starts                      first revenge bullet: median 1.85 s, min 0.4 s
    today  |LAP 2 SECTOR 1 / OUTPOST |BOSSES MK II  |REVENGE FIRE  |   (4.13 s)
    A      |LAP 2 SECTOR 1 / REVENGE FIRE|  ...   boss: |WARNING / BOSSES MK II|
    B      |LAP 2 SECTOR 1 / OUTPOST |REVENGE FIRE / + BOSSES MK II|  (1.9 s)
    C      VICTORY ... |NEXT LAP: REVENGE FIRE, BOSSES MK II| (in the 3 s calm) |LAP 2 SECTOR 1|
    D      |LAP 2 SECTOR 1 / OUTPOST |BOSSES MK II|REVENGE FIRE|     (3.0 s)

| Option | `REVENGE FIRE` words up (median) | Words up before the first revenge bullet (of 30) | Read (words up + 1 s or 1.5 s) before it |
|---|---|---|---|
| today | 4.27 s | 4 | 2 |
| A | 0.27 s | 30 | 17 (read at 1.77 s) |
| B | 1.9 s | 14 | 6 |
| C | in the Victory leg | 30 | 30 |
| D | 3.0 s | 8 | 5 |

(Bullet times from the scratch core pilot; banner times from the probe's
pilot plus the rules; inferred for A to D until built and probed.)

- **A. Each twist at its moment (recommended).** The lap's first
  sector's title carries the twist that bites in the waves as its
  second line, in place of the station's name: lap 2 `REVENGE FIRE`, lap
  3 `ELITE TIDE`. The boss twist rides on that lap's first WARNING as its
  second line: lap 2 `BOSSES MK II`, laps 4 and 5 `SHORT FUSE`
  (WARNING lasts 2.5 s; a two-line read is 1.63 s). `SHIELDS SCARCE`
  is a News banner asked at the lap's first dock or salvage, where
  shields are found, expiring with it. Mock:
  `d2a-lap2-title-portrait@2x.png`, `d2a-lap2-title-landscape@2x.png`.
  Cost: about 60 lines (`second_line`, `plan`, the ask sites in
  `game.rs`, a two-line WARNING), tests
  `a_lap_names_its_first_twist_with_its_title`,
  `the_boss_twist_rides_on_the_first_warning`,
  `shields_scarce_shows_at_the_first_dock`; the probe's lap news rows.
  Lost: the station's name on a lap's first sector (it was seen on lap
  1).
- **B. One merged news plate.** The lap's news share one plate (as
  records do): `REVENGE FIRE` / `+ BOSSES MK II`, act-now twist first,
  after the title is read. Cost: about 25 lines. Still after the first
  bullet in most runs.
- **C. Tell it in the calm.** In the 3 s `Victory` leg before a lap, a
  NEXT LAP box under the VICTORY plate (tally style) lists the coming
  twists; the lap starts with its title only. Everything read before any
  danger, but the Victory moment already holds VICTORY, the tally's
  medal rows, `HEAT n OPEN` and `NEW BEST`: the box competes with the
  reward (inferred). Cost: about 80 lines, a box in both layouts.
- **D. Equal ranks replace once read in a burst.** News replaces News
  once read when more waits. Generic, smallest (about 10 lines), but
  shortens every busy plate and still tells revenge fire third.

Recommendation: **A**. It tells each rule where it bites, adds no
plate (the title and WARNING are up anyway), and its words are on
screen (0.27 s, median) before the earliest revenge bullet seen (0.4 s).
`game-designer` to confirm which twist bites first per lap.

### D3. Shut bays' conditions upright (P5, the part with a choice)

The two condition lines (`SECTOR 4` / `AT NORMAL`) cannot be scale 2 in
a 72 px inside (94 to 106 px a line).

- **A. Small on the wall, big on a tap (recommended).** The shutter
  keeps its scale 1 lines and pips (10.7 CSS px, read at rest). A tap
  or Fire on a shut bay rattles it (as today) and, for 2 s, the goal's
  two lines become `TO OPEN DAILY:` (gold) and `SECTOR 4 AT NORMAL`
  (white), scale 2, 21 CSS px; the bay's lines turn gold. LAUNCH stays
  white (D1 A). Joined conditions are at most 18 characters (`SECTOR 4
  AT NORMAL` 18, `CLEAR SECTOR 1` 14, `WIN AT HEAT 2` 13). Same in
  both layouts (the goal slot is scale 2 there too). Mock:
  `d3a-shut-tapped-portrait@2x.png`, `d3a-shut-tapped-landscape@2x.png`.
  Cost: about 20 lines; test `a_shut_bay_tap_says_how_it_opens`
  (both layouts, each `Light::Shut`, the caption fits 18 characters and
  goes after 120 steps or the next tap).
- **B. Short big tokens on the shutter.** One scale 2 token of at most
  5 characters plus pips (`S4`, `HEAT2`), the words only on a tap.
  Bigger at rest, but `S4` alone does not say "at NORMAL" (inferred
  confusing for a CADET pilot). Cost: a token per condition in
  `hangar.rs`.
- **C. A two-column upright wall.** Bays 120 x 46 in 2 columns and 3
  rows, the chip moved beside LAUNCH. Conditions fit at scale 2 only at 9
  characters a line, and the keyboard grid and the map no longer match
  sideways (your 1 C picked the same grid both ways). Cost: a new upright
  layout, all hangar layout tests.
- **D. Leave them at scale 1.** 10.7 CSS px, above this repo's in-play
  floor; the rest of P5 is fixed by F4.

Recommendation: **A**: the words stay where they are, and the moment a
pilot asks ("why is this shut?") the answer is big, in the goal's
place, where goals are read.

### D4. The launch moment (P7, taste)

- **A. Keep the cut.** 0 steps from LAUNCH to control.
- **B. The rail falls away (recommended).** The run starts on the same
  step (control at once); for the first 18 steps (0.3 s) the field draws
  the rail's deck and hazard edge under the ship's start, scrolling down
  and out at the station's speed, the flame long. The ship leaves the
  rail because the rail leaves. Game crate drawing only, about 40 lines;
  test: input on step 1 moves the ship as today; nothing drawn outside
  the field.

      step 0        step 9        step 18
      |   /^\  |    |   /^\  |    |   /^\  |
      |  =====  |   |        |    |        |
      |/////////|   |  ===== |    |        |
      +---------+   |////////|    +--------+

- **C. A lift-off before play.** The fighter climbs off the rail on the
  hangar for 20 steps (0.33 s), the door opens, then the run; any input
  skips. The nicest moment, but every launch from the hangar waits 0.33
  s (FLY AGAIN skips the hangar, so retries do not).

Recommendation: **B**, if any; the user may well prefer A.

## 5. Build split and order

| Order | Who | Scope | Work |
|---|---|---|---|
| 1 | `ui-expert` | `game/hub.rs`, `game/draw/wall.rs`, `game/draw.rs` (log frames), tests | F1, F3, F4 |
| 2 | `ui-expert` | `game/banners.rs`, `game.rs`, `tests/banners.rs` | F2, F5; `qa_banner_timing` at slow 0 and 120 |
| 3 | `ui-expert` | as picked | D1, D2, D3, D4, one commit each; F6 |
| 4 | `game-designer` | read | sign off D2's "bites first" per lap; problem 1 in parallel, no overlap (no rule or number here) |
| 5 | `game-tester` | read and test | taps on the later wall in both layouts, a light-up skip, a locked heat; the banner probe, both pilots |
| 6 | `game-critic` | read | the return visit and lap 2's start |

No core change, no shared crate or `web/` change. The tests named in
sections 3 and 4 come first in each commit; `every_screen_draws_in_both_layouts`
and `screenshots` gain `hangar-shut-tapped` and `plate-lap2-sector1`.

## 6. Human checks (after the build)

1. Phone upright, fresh save: launch, die, HANGAR, then start again
   without thinking. How many taps? (D1; the critique's check 1.)
2. Lap 2's start: do you read `REVENGE FIRE` before you are first shot
   at, and does `BOSSES MK II` on the WARNING make sense when it shows?
3. Tap the shut DAILY bay upright: can you say how to open it within a
   second?
4. Read the upright MEDALS hints and the bay values at arm's length.
5. Five launches from the hangar: does the rail falling away feel like
   a launch or like a glitch? (D4, only if B is picked.)

## 7. Mock-up index (`plans/claude/ui/skyfire-round11/`)

| File | Shows |
|---|---|
| `call-before-after@4x.png` | upright first launch, the rail's foot: today (ring through the call), F1 |
| `wall-before-after@2x.png` | upright wall a few runs in: today, then F1 + F4 + D1 A (call always on, big bay values) |
| `wall-after-landscape@2x.png` | the same sideways (only the call changes) |
| `locked-before-after@2x.png` | a locked heat: today, F3 |
| `medals-before-after@2x.png`, `setup-before-after@2x.png` | F4 in the panels |
| `d1-tapmaps-now-vs-B@2x.png` | tap map upright, today and D1 B: sky launch, orange nudge, lime bay, pink chip, white buttons |
| `d2a-lap2-title-portrait@2x.png`, `d2a-lap2-title-landscape@2x.png` | D2 A: lap 2's first title with its twist |
| `d3a-shut-tapped-portrait@2x.png`, `d3a-shut-tapped-landscape@2x.png` | D3 A: a tap on shut DAILY (the prototype still turns LAUNCH gold; D1 A drops that) |
