# Skyfire: round twelve interface (spec)

Status: built (section 9, As built). Author: `ui-expert`. Base: `84ef4ab` (master
`99d5dd7` plus the round eleven critique, PR #121). Input:
`plans/claude/reviews/skyfire-critique-round11.md`, problems 2 to 5.
Problem 1 (the newcomer's wall at sector 4) is `game-designer`'s and is
not touched here: no rule, number or balance changes in this spec.

Kept from the user's earlier picks:
- hangar 1 C: one tap on the first launch, then the rail or a key only;
- round eleven D1 A: `TAP LAUNCH OR SPACE` always under LAUNCH, and a
  tap during a light-up only skips it (D2 below asks to change the
  second half, for the rail only);
- round eleven D2 A: each lap twist rides on the plate where it bites;
- round eleven D3 A: a tap on a shut bay shows its condition big;
- round eleven D4 B: the rail falls away under the ship.

Three decisions are left for the user (section 4); four fixes need none
(section 3).

## 0. How this was measured

- Screenshots: the crate's `screenshots` test on `84ef4ab`, both
  layouts (portrait canvas 256 x 460, landscape 560 x 336).
- A scratch copy (`git archive`, session scratchpad `ui12/rg`, own
  target dir, not committed) with two scratch tests:
  - `ui12_hangar` (debug): a mouse click on shut DAILY, 125 steps, then
    Space; a click on MEDALS, a click on BACK, then Space; a tap on
    LAUNCH 5 steps into a light-up; the light-up's length; a locked
    heat. It prints the phase, focus and sounds after each and saves
    shots.
  - `ui12_banner_cross` (release, ignored): the banner probe's pilot
    (`qa_banner_timing`'s ace, lapse 60 in 1000, 30 seeds, picks at
    once). For every fight banner, from the step its band is open, it
    counts the steps its word lines are crossed, by an enemy and by
    bullets or the ship apart. It also finds the longest uncrossed run
    and does the same count with the plate moved to other heights.
- Mock-ups are real renders: the recommended options patched into the
  scratch copy (about 60 lines, a prototype with no tests), drawn by the
  crate's own `screenshots` test. With them, the whole skyfire suite
  still passes except the two tests that pin a tap in a light-up as
  "skip only" (`a_tap_in_a_light_up_only_skips`,
  `the_light_up_plays_once_in_order_and_is_skippable`), which D2 A
  changes on purpose.
- Phone size, from the web shell's fit (as in round eleven):

  | View (CSS px) | Canvas | CSS px per canvas px | Scale 2 caps |
  |---|---|---|---|
  | 390 x 844 upright | 256 x 460 | 1.523 | 21.3 |
  | 844 x 390 sideways | 560 x 336 | 1.161 | 16.3 |

Every item is **observed** (screenshot, run, measurement) unless tagged
**inferred**.

## 1. Evidence

### 1.1 Space after a mouse click on a bay (critique 2)

`evidence-space-after-click@2x.png` (upright; sideways prints the same):

| Step | What the player sees | Space then does |
|---|---|---|
| Click shut DAILY (mouse), wait 125 steps | caption gone; **focus ring on DAILY**; `TAP LAUNCH OR SPACE` under LAUNCH, which has no ring | `nudge`; DAILY rattles again and its caption comes back (`phase=Ready focus=Bay(4) sounds=["nudge"]`) |
| Click MEDALS (opens), click BACK | wall again; **focus ring on MEDALS** | `open`; MEDALS opens again (`open=Some(Medals)`) |

Both layouts give the same result. The cause is in `hub.rs`. A tap on a
bay sets `hub.focus = Focus::Bay(i)` before `open_bay`, and
`close_panel` puts the focus back on the panel's bay. So mouse input
moves the keyboard focus, and the call under LAUNCH says the opposite.
Pure keyboard play is right: you arrow to a bay and Fire opens it. Pure
touch play is right too, since there is no Space. Only a mix of mouse
and keys breaks. On the web that is every desktop visitor who clicks
first, because a click is how a page gets keyboard focus
(**inferred**).

### 1.2 A tap in a light-up (critique 4)

- A visit that lights three bays (`three_new`: MEDALS seen, LOG,
  ARMORY and CHART new) plays for **100 steps (1.67 s)**, 10 steps of
  delay and then 30 per bay. The wall shows the three bays shut while
  they wait (`evidence-lightup-and-locked@2x.png`, left).
- A tap on LAUNCH 5 steps into it: `phase=Ready sounds=[]`. The
  light-up ends at once, every sign is simply on, nothing is heard and
  no run starts. The next tap launches.
- Fire or Enter at the same moment launches at once with `start`.
- So the only tap that the round eleven rule protects against (a tap
  meant for LAUNCH that would open a bay still lighting) is a tap
  **off** the rail. A tap **on** the rail band (the launch target,
  canvas 0, 338, 256 x 122 upright, 390 x 186 CSS px) is never near a
  bay, yet it is swallowed too.

### 1.3 Words crossed on the fight plates (critique 3)

The plate is drawn under everything that flies (banners spec 1 A: it
never hides a threat). In a fight the banner's clock already waits while
an enemy covers its words, up to `CROSSED_MAX` (60 steps).

`evidence-lap-news-plates.png`, upright: lap 2's first title with a
dart through `SECTOR`; `WARNING / BOSSES MK II` with darts on `WARNING`;
`SHIELDS SCARCE` with a blast on the second S.

Probe, 30 seeds, 887 fight banners (band open, in a fight):

| Crossed by | Banners | Share of banner-up steps |
|---|---|---|
| an enemy (any step) | 142 (16 %) | 5.7 % |
| bullets or the ship only | 200 (23 %) | 7.6 % |
| anything | 342 (39 %) | 13.3 % |

The critic's 151 of 1 133 (13 %) counts enemies only, with a slow pilot
as well. It agrees with the 142 of 887 here.

By message (crossed by anything; "no 1.5 s window" means the banner was
never uncrossed for 90 steps in a row):

| Message | n | crossed | second line crossed | no 1.5 s window |
|---|---|---|---|---|
| `LAP 2 SECTOR 1 / REVENGE FIRE` | 26 | 10 | 8 | **3** |
| `WARNING / BOSSES MK II` | 26 | 3 | 3 | 2 |
| `LAP 3 SECTOR 1 / ELITE TIDE` | 2 | 1 | 1 | 0 |
| other sector titles (all laps) | 248 | 61 | 33 | 10 |
| `WARNING` alone | 228 | 3 | | 2 |
| item plates (name / what it does) | 145 | 112 | 110 | 100 |
| records and others (`EXTRA SHIP`, medals, `HEAT 1 OPEN`, `NEW BEST`, `SHIP DOWN`, gun lines) | 212 | 152 | 0 | 120 |

What this means:
- The lap news reads in most runs: `REVENGE FIRE` has a clear 1.5 s
  window in 23 of 26, and `BOSSES MK II` in 24 of 26. The first wave
  does cross it, but briefly.
- The plates that really cannot be read in a fight are the items and
  records that come mid-wave. They are outside this round's scope and
  are noted for the critic and `game-designer` (section 6).
- Moving the plate does not help. With the band's top at 8, 40, 60,
  96 (today), 130 or 200, the crossed share stays 10.8 to 13.9 % of
  banner steps. At 160 it is 82.9 %, because that is the pilot's own
  lane. Waves come from the top and cross every height on their way
  down.
- Show-then-tell is missing for revenge fire. Lap 1 marks the fliers
  that fire back with a hot core (2 x 2 px, gold and scarlet on the
  enemy's 8-step beat). From lap 2 **every** flier fires back, but
  none has the core (`spite` is a lap 1 flag). So the one cue a pilot
  has learnt says "these do not fire back" at the very moment they all
  start to.

### 1.4 Smaller notes (critique 5)

- **A locked heat says the same thing twice**: `WIN AT NORMAL` as the
  pinned goal (gold, with `YOU 3 OF 8` under it), and again under the
  chip in silver (`evidence-lightup-and-locked@2x.png`, right).
- **Upright, the call touches the canvas foot**: `TAP LAUNCH OR SPACE`
  has its text on rows 445 to 458 and its black outline on row 459,
  the canvas's last row. On the black band the outline cannot be seen.
  But the canvas edge is where the page's letterbox starts, and the
  text checks treat the call as touching the edge (scan of
  `b-caption-gone`, white pixels by row).

## 2. Problems, ranked (player terms)

| # | Problem | Cost | Tag |
|---|---|---|---|
| P1 | After a mouse click on a bay, Space rattles or reopens that bay, while the screen says `TAP LAUNCH OR SPACE` | wrong action, and the instruction on screen is wrong (desktop, both layouts) | defect; observed |
| P2 | Lap 2's first wave crosses `REVENGE FIRE`, and no flier shows that it fires back | missed information while in danger (3 of 26 runs without a 1.5 s read; every run without the cue on the fliers) | craft; observed (bots), inferred (people) |
| P3 | A tap on LAUNCH during a light-up is silent and does nothing but skip | a dropped input, 1 extra tap, on the visits of an improving pilot | craft; observed |
| P4 | A locked heat says `WIN AT NORMAL` twice | clutter | craft; observed |
| P5 | Upright, the call's outline is on the canvas's last row | untidy edge, a failed margin | defect (minor); observed |

## 3. Fixes that need no decision

Each one is a commit in the game crate, test first, with before and
after screenshots in both layouts.

### F1. A locked heat says its condition once (P4)

- Under the chip on a locked heat: `NOT OPEN YET` (12 characters,
  scale 2, 144 px wide), SILVER and gold after a nudge as today. The
  pinned goal keeps `WIN AT NORMAL` / `YOU 3 OF 8`: the condition is
  told where goals are told, as a shut bay's caption is (round eleven
  D3 A).
- Mock: `f-locked-before-after@2x.png`.
- Test `a_locked_heat_says_its_condition_once`: in both layouts, a
  locked heat's logged texts hold the condition (`WIN AT ...`) exactly
  once and `NOT OPEN YET` once. `hangar_texts_fit` covers the new line.

### F2. The call clears the canvas foot (P5)

- Upright `HangarLayout::launch` becomes 40, 402, 176, **35** (was 36),
  so the plate takes rows 402 to 436 and the focus ring rows 398 to 440.
  `call` becomes (128, **451**) (was 452), so the text takes rows 444
  to 457 and the outline rows 443 to 458.
- Rows 441 and 442 stay clear between ring and outline, and row 459 is
  free. LAUNCH (scale 3, 21 px) keeps 5 px above and below inside the
  blue line.
- Measured on the prototype (`d1a-click-before-after@2x.png`, right).
  Sideways is unchanged.
- Test: `the_call_clears_launch_and_its_ring` also asserts that the
  call's rect, grown by 1 for the outline, ends at least 1 row above
  the canvas foot, in both layouts.

### F3. A skip is heard (P3, whatever D2 picks)

- When a light-up is skipped and no run starts, every sign still
  waiting comes on at once with one `lit` chime. Today the signs pop on
  in silence.
- A key that skips and then acts plays only its own sound: `start`,
  `open`, or the chip's.
- Test `a_skipped_light_up_chimes_once`: a tap off the rail mid
  light-up gives exactly one `lit`. A key gives no `lit` and its own
  sound.

### F4. The banner probe counts what crosses the words

- `qa_banner_timing` prints `READS` split into crossings by an enemy
  and by bullets or the ship, plus the banners with no clear read
  window, from the scratch probe of 1.3. The probe stays `#[ignore]`.
  The numbers become the baseline the critic compares against, so the
  next round does not re-derive them.

## 4. Decisions for the user

**Taken (2026-12-07, the user):** D1 A (a tap never moves the
keyboard focus; BACK returns focus where it was), D2 A (a tap on the
rail during a light-up skips it and launches; elsewhere it only skips,
with the chime), D3 B (from lap 2 every flier that fires back carries
lap 1's hot core).

### D1. What Space acts on after a mouse click (P1)

Your 1 C stands in every option.

- **A. A tap never moves the keyboard focus (recommended).** A tap or
  click on a bay opens it (or rattles a shut one) and leaves
  `hub.focus` where it was. A panel remembers the focus it was opened
  from (`Open::back_to`), and BACK or Esc returns there. Opened by a
  key, that is its bay, as today. Opened by a tap, it is LAUNCH. The
  ring stays on LAUNCH after any mouse use, so the call is true and
  Space launches (prototype: `phase=Playing sounds=["start"]` in both
  cases of 1.1, both layouts). This is how pages already behave:
  browsers draw a focus ring for keys, not for clicks.

  Mock: `d1a-click-before-after@2x.png` (left today, ring on DAILY;
  right A, ring on LAUNCH).

  Cost: about 10 lines in `hub.rs`, with no test changed. New test
  `a_click_leaves_space_on_launch`: click shut DAILY then Space; click
  MEDALS, BACK, then Space; both launch, in both layouts.
  `focus_walks_the_grid_in_both_layouts` still passes, because the
  keyboard round trip is unchanged.
- **B. Space always launches from the wall; Enter acts on the focus.**
  Simple to say, and it matches the call word for word. But it breaks
  keyboard play: a player who arrows to MEDALS and presses Space starts
  a run instead of opening it (a wrong action, and a costly one), and
  the SETUP key list must change (`SPACE, J: FIRE` would mean "launch"
  on the wall). Cost: about 5 lines and the key help.
- **C. The call follows the focus.** With a bay focused, the line
  reads `SPACE: OPEN DAILY` (17 characters). With LAUNCH focused it
  reads `TAP LAUNCH OR SPACE`. This is honest, but a clicking player
  must press Down before Space launches, and the call's job (how to
  start) is lost exactly when they want to start. Cost: about 15 lines
  and a second call text.

Recommendation: **A**. It is the smallest change, and it makes the
screen's instruction true without touching keyboard-only or touch-only
play.

### D2. A tap on the rail during a light-up (P3)

This changes half of round eleven's D1 A ("a tap during a light-up
only skips it"). Its reason (no bay opens under a skip) is kept in both
options.

- **A. The rail launches; elsewhere a tap skips, with the chime
  (recommended).** Mid light-up, a tap on the rail band skips and
  launches at once (`start`), the same as Fire. A tap anywhere else
  skips only, with F3's chime, so no bay opens and no run starts.
  Prototype: `phase=Playing sounds=["start"]` for a LAUNCH tap, both
  layouts. Taps to start on a light-up visit: 1, the same as a key.

  Cost: about 6 lines. `a_tap_in_a_light_up_only_skips` and one
  assertion in `the_light_up_plays_once_in_order_and_is_skippable`
  change on purpose. New test `a_rail_tap_in_a_light_up_launches`.
- **B. Keep "a tap only skips", and make the skip answer.** F3's chime
  plays, and LAUNCH and the call turn gold for `MOAT_NUDGE_STEPS` (20)
  as after a stray tap, to say "now tap here". Taps to start: 2. The
  input is no longer silent, but it is still not obeyed. Cost: about 3
  lines on top of F3.

Recommendation: **A**. The rail is the one place a tap can only mean
"launch". B keeps a rule the player cannot see, and asks a second tap
of the pilots who are coming back because they are improving.

### D3. The first wave crosses the lap's news (P2)

Your round eleven D2 A (each twist on its plate) stands in every
option.

    today            A: words over      B: core on fliers    C: A + B
    |LAP 2 S>ECTOR|  |LAP 2 SECTOR|     |LAP 2 S>ECTOR|      |LAP 2 SECTOR|
    |REVENGE FIRE |  |REVENGE FIRE|     |REVENGE FIRE |      |REVENGE FIRE|
       >  (a dart)     (dart under S)      >* (core lit)       >* under S

- **A. Words over the fliers.** The plate stays under everything, but
  its two lines of words (outlined in BLACK) draw after the enemies and
  the boss. Player shots, enemy bullets and the ship still draw after
  the words, so a bullet is never hidden. This helps every fight banner
  (142 of 887 had an enemy on their words).

  The cost is a threat partly hidden. While an enemy is under a word
  line (5.7 % of banner steps, 63 % of its box under the line's rect on
  average), letters cover part of its body. In the mock the dart under
  `SECTOR` is almost gone. This reverses a standing rule (banners spec
  1 A: the banner never hides a threat). Blasts and sparks still draw
  over the words (the `SHIELDS` blast stays).

  Mock: `d3-words-over-before-after@2x.png` (right side shows C, A and
  B together), `d3-core-and-words@4x.png`. Cost: about 15 lines (a
  words-only pass of `draw_banner`).
- **B. Show it on the fliers (recommended).** From `REVENGE_LAP`,
  every enemy that `avenges()` carries the hot core lap 1 taught: the
  same 2 x 2 px, gold and scarlet on its beat, with silhouette and hit
  box unchanged. The plate stays under. Lap 2's title still says
  `REVENGE FIRE`. But the rule is now shown on every flier from the
  first wave on, crossing or not, and it reads in a glance mid-dodge,
  where the words do not.

  This needs no core change: `Enemy::avenges` and `REVENGE_LAP` are
  public, and the draw reads `spite || (lap >= REVENGE_LAP &&
  avenges())`. The pulse is a colour swap of a 4 px spot at 3.75 Hz,
  not a luminance flash of any size the 3-a-second rule covers
  (inferred).

  `game-designer` signs off the meaning: "the core means it fires
  back", on every lap. Mock: the right side of
  `d3-core-and-words@4x.png` (the darts above the plate). Cost: about 5
  lines; tests `every_flier_that_fires_back_shows_its_core` (lap 1
  spite only; lap 2 every avenging flier; never a ground gun, freighter
  or minion) and the existing `a_spite_enemy_pulses_a_hot_core_inside_its_sprite`.
- **C. A and B.** Both the cue and clear words, with A's hidden-threat
  cost. Cost: about 20 lines.
- **D. Leave it.** The lap news already has a clear 1.5 s window in 23
  and 24 of 26 runs. The clock waits up to 1 s for crossed words. The
  plates that really fail in fights are item and record plates, which
  are out of this round's scope.

Recommendation: **B**. It is show-then-tell for the twist that bites
first, it keeps "the banner never hides a threat", and it costs a few
lines. Choose C only if, after B, a person on a phone still cannot read
`REVENGE FIRE` in the first wave (human check 3).

## 5. Build split and order

| Order | Who | Scope | Work |
|---|---|---|---|
| 1 | `ui-expert` | `game/hub.rs`, `game/draw/wall.rs`, tests | F1, F2, F3 |
| 2 | `ui-expert` | as picked | D1, D2, D3, one commit each |
| 3 | `ui-expert` | `game/tests/qa.rs` | F4; re-run the banner probe at 30 seeds and record the after numbers here |
| 4 | `game-designer` | read | sign off D3 B's meaning of the core; problem 1 in parallel, no overlap |
| 5 | `game-tester` | read and test | mouse then keys on the wall in both layouts (click a bay, BACK, Space, Enter, Esc); taps on and off the rail mid light-up; a locked heat |
| 6 | `game-critic` | read | the return visit with a light-up; lap 2's first wave |

There is no core change and no shared crate or `web/` change. The tests
named in sections 3 and 4 come first in each commit.
`every_screen_draws_in_both_layouts` and `screenshots` gain
`hangar-clicked-bay` (after a click and the caption's end) and, if B or
C is picked, `lap2-cores`.

## 6. Noted, out of scope

- Item and record plates in a fight are the plates that cannot be read.
  100 of 145 item plates and 120 of 212 record and other plates never
  had 1.5 s uncrossed. That is a banner-timing question (when a
  pickup's plate opens) for a later round, with `game-designer`, since
  it touches what the pickup moment is for.

## 7. Human checks (after the build)

1. Desktop browser: click shut DAILY, read the caption, press Space.
   Does it launch, and did you expect it to? (D1)
2. Desktop: arrow to MEDALS, Space, Esc, Space. Does the keyboard
   round trip still feel right? (D1 A must not change it.)
3. Phone upright, lap 2's start: before the first revenge bullet, can
   you tell that the darts will fire back, from the darts or from the
   plate? (D3)
4. Phone upright, a return visit with a light-up: tap LAUNCH at once.
   Does the run start on the first tap, and does a tap off the rail feel
   answered? (D2, F3)
5. Phone upright, a locked heat: is it clear in one glance why LAUNCH
   is dim and what opens it? (F1)

## 8. Mock-up and evidence index (`plans/claude/ui/skyfire-round12/`)

| File | Shows |
|---|---|
| `evidence-space-after-click@2x.png` | upright: after a click on shut DAILY (ring on DAILY), after Space (DAILY rattled, caption back), after MEDALS and BACK (ring on MEDALS) |
| `evidence-lightup-and-locked@2x.png` | upright: a light-up 5 steps in; a locked heat with `WIN AT NORMAL` twice |
| `evidence-lap-news-plates.png` | upright: lap 2's title, `WARNING / BOSSES MK II`, `SHIELDS SCARCE`, each crossed |
| `d1a-click-before-after@2x.png` | D1 A after a click on DAILY: today (ring on DAILY), A (ring on LAUNCH); also F2's raised call |
| `d3-words-over-before-after@2x.png` | lap 2's title and `SHIELDS SCARCE`: today, and C (A's words over plus B's cores) |
| `d3-core-and-words@4x.png` | zoom on the lap 2 darts: today (no core, dart over `SECTOR`), then C (cores lit, dart under the words) |
| `f-locked-before-after@2x.png` | F1: `WIN AT NORMAL` under the chip, then `NOT OPEN YET` |

## 9. As built

The user took D1 A, D2 A and D3 B. Everything is in the game crate
(`games/skyfire/src`) and the README. There is no change to the core,
the shared crates or `web/`, and the pinned goal and the hints are
untouched. Each item was built as its own commit, with its test written
first and seen to fail (F4's helper and its test went in together):

| Commit | Item | What |
|---|---|---|
| `653b226` | F1 | `LOCKED_LINE` (`NOT OPEN YET`) under a locked chip; `a_locked_heat_says_its_condition_once` |
| `4b0f52d` | F2 | upright `launch` 40, 402, 176, 35, `call` (128, 451); `the_call_clears_the_canvas_foot` |
| `9fc87ce` | F3 | a skip that starts nothing and plays nothing pushes one `lit`; `hangar_act` split out of `hangar_event`; `a_skipped_light_up_chimes_once` |
| `87588e2` | F4 | `qa::crossers` and a `Read` per banner; `qa_banner_timing` prints `CROSSERS`; `the_probe_tells_an_enemy_from_fire_on_the_words` |
| `3d50958` | D1 A | a tap on a bay leaves `hub.focus` alone; `Open::back_to`; `a_click_leaves_space_on_launch` |
| `5a5cbe5` | D2 A | mid light-up, a tap on the rail band (off the chip) launches; `a_rail_tap_in_a_light_up_launches`; two light-up tests changed on purpose (their skip-only taps are now off the rail) |
| `8f239b4` | D3 B | `draw::fires_back`; `every_flier_that_fires_back_shows_its_core`; README |
| `bc49962` | shots | `hangar-clicked-bay` in `screenshots` and the text screens |
| `0b4a16d` | clippy | `LOCKED_LINE` imported from `hub` in the tests, not re-exported; an identity op in `core_shown` |

### 9.1 D3 B: what the hot core means (checked in the code)

`game-designer` was not on call, so I checked the meaning in the code.
In `crates/skyfire-core/src/lib.rs`, `Enemy::spite` is written in one
place only: `enemy.spite = enemy.avenges() && spite_roll(..) <
spite_share()`, and `spite_share` is 0 from `REVENGE_LAP`. It is read
in one place only: the gate of `Field::revenge`, `if !(self.lap >=
REVENGE_LAP || enemy.spite) || !enemy.avenges() || ..`. Nothing in
scoring, drops, health or movement reads it. In the game crate it is
read only by `draw_enemy`, for the core. So on lap 1 the core marks
exactly the fliers that pass the "may fire revenge" half of that gate,
and means "fires back when shot", nothing else.

`fires_back(lap, enemy)` is that same half of the gate:
`spite || (lap >= REVENGE_LAP && avenges())`. The other limits of
`revenge` (at most `REVENGE_MAX` in flight, `may_fire`, no revenge
from closer than `revenge_distance`) depend on the moment, not on the
enemy, and they applied to lap 1's spite fliers already. The core keeps
its one meaning on every lap.

### 9.2 Measured after the build

- Hangar (`ui12_hangar` re-run on the prototype, then pinned by
  `a_click_leaves_space_on_launch` and
  `a_rail_tap_in_a_light_up_launches`, both layouts):
  - Space after a click on shut DAILY: `start`, the run begins (was
    `nudge` and DAILY again).
  - Space after MEDALS and BACK: `start` (was MEDALS reopened).
  - A tap on LAUNCH 5 steps into a light-up: `start` (was silent).
  - A tap off the rail: one `lit` (was silent).
- Upright foot: the call's text is on rows 444 to 457 and its outline
  on 443 to 458. The ring ends on row 440 and row 459 is free.
- `qa_banner_timing` (release, 30 seeds, `SKYFIRE_BANNER_SLOW=0`)
  passes:
  - `READS fight_banners=1133 crossed_any=151`, the same as the critic
    found;
  - `CROSSERS by_enemy=151 by_fire_only=199 no_clear_read=474` (a
    clear two-line read counted from the step the banner shows,
    opening included);
  - fight time with a banner up 13.0 %.

  D3 B does not move the words, so these numbers are the baseline for
  the item and record plates of section 6.
- Lap 2's darts show the gold and scarlet core (`built-lap2-cores.png`).

### 9.3 Screenshots

`screenshots` (both layouts) gains `hangar-clicked-bay`.
`plate-lap2-sector1`, `late-lap3` and `late-lap5` now show the core
on their fliers. Built renders, upright:

| File | Shows |
|---|---|
| `built-wall.png` | a locked heat before (`WIN AT NORMAL` twice) and after (`NOT OPEN YET`), and the wall after a click on DAILY (ring on LAUNCH, the call clear of the foot) |
| `built-lap2-cores.png` | lap 2's title, before and after: the darts carry the core |

### 9.4 Still open

- The human checks of section 7.
- `game-tester`: mouse then keys on the wall, and taps on and off the
  rail mid light-up, in a phone-size browser.
- `game-designer`: a look at D3 B's reading of the core when back on
  call (section 9.1 stands in for the sign-off).

### 9.5 Checks

`checks.sh` (full, after the last code commit, under the shared lock):
all 6 steps passed (fmt, clippy, test, docs, clippy-wasm32,
build-wasm32), 2395 tests passed, 0 failed. The first full run failed
clippy on an unused re-export of `LOCKED_LINE` and an identity `% 16`
in a test; `0b4a16d` fixes both.
