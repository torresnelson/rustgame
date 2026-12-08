# Skyfire: round thirteen interface (spec)

Status: built (section 8, As built). Author: `ui-expert`. Base: `0bc3326` (master
`dff8574` plus the round twelve critique, PR #123). Input:
`plans/claude/reviews/skyfire-critique-round12.md`, problems 2, 3 and 4,
and its note on the banner probe. Problem 1 (the newcomer's fall after
the rookie shields) is `game-designer`'s and is not touched here. No
rule, number or balance changes in this spec.

Kept from the user's earlier picks:
- hangar 1 C: one tap on the first launch, then the rail or a key only;
- round eleven D1 to D4;
- round twelve D1 A (a tap never moves the keyboard focus), D2 A (a
  rail tap during a light-up launches, elsewhere it only skips, with
  the chime) and D3 B (from lap 2 every flier that fires back carries
  the hot core).

Every fix for problem 2 keeps D2 A for a tap that began on the hangar
itself: the guard only catches the second half of a tap pair that
started on the screen before.

Three decisions are left for the user (section 4). Two fixes need none
(section 3).

## 0. How this was measured

- Screenshots: the crate's `screenshots` test on `0bc3326`, both
  layouts (portrait canvas 256 x 460, landscape 560 x 336).
- A scratch copy (`git archive`, session scratchpad `ui13/rg`, own
  target dir, not committed) with three scratch tests:
  - `ui13_double_taps` (debug): on every screen change made by a tap,
    a second tap at the same canvas point 2, 4, 8, 12, 18, 24, 30, 45,
    60, 90 and 120 steps later, then one step. It prints the phase, the
    panel, the light-up, the bombs and the sounds.
  - `ui13_dt_frames` and `ui13_core_mocks` (debug): the frames behind
    the PNGs, the second with a scratch switch in `draw_enemy` for the
    core styles of D3 (about 30 lines, a prototype with no tests).
  - `ui13_banner_split` (release, ignored): the banner probe's pilot
    (`qa_banner_timing`'s ace, lapse 60 in 1000, 30 seeds). For every
    fight banner it counts, from the step its words show, the steps an
    enemy, an enemy bullet, or the ship alone is on the words, and the
    longest clear run under three rules. It also measures, for item and
    record plates, the steps to the next calm leg.
- `qa_banner_timing` itself, re-run as the baseline: `READS
  fight_banners=1133 crossed_any=151`, `CROSSERS by_enemy=151
  by_fire_only=199 no_clear_read=474` (the same as round twelve).
- Colour-blind views: the deuteranopia and protanopia matrices through
  ImageMagick on the core mock-ups.
- Phone size, from the web shell's fit:

  | View (CSS px) | Canvas | CSS px per canvas px | 2 px core | 4 px core |
  |---|---|---|---|---|
  | 390 x 844 upright | 256 x 460 | 1.523 | 3.0 | 6.1 |
  | 844 x 390 sideways | 560 x 336 | 1.161 | 2.3 | 4.6 |

Every item is **observed** (screenshot, run, measurement) unless tagged
**inferred**.

## 1. Evidence

### 1.1 A second tap lands on the next screen (critique 2 and its class)

Each row is one screen change made by a tap, then a second tap at the
same point. "Every gap" means 2 to 120 steps (0.03 to 2 s), all eleven
gaps the same.

| First tap | Upright: the second tap | Sideways: the second tap |
|---|---|---|
| game over HANGAR, `NEW INSIDE` | **starts a run** (`start`), every gap | skips the light-up (`lit`) up to gap 60; from gap 90 **opens SETUP** |
| game over HANGAR, nothing new | **starts a run**, every gap | **opens SETUP**, every gap |
| game over HANGAR, a three-bay light-up | **starts a run**, every gap | skips the light-up, then opens SETUP |
| game over FLY AGAIN | **drops a bomb** (3 -> 2), every gap | **drops a bomb**, every gap |
| LAUNCH, right of its middle | **drops a bomb**, every gap | **drops a bomb**, every gap |
| LAUNCH, its middle | nothing (the 8 px gap between ACTIVE and BOMB) | **drops a bomb**, every gap |
| LAUNCH, left of its middle | ACTIVE, held empty at the start: nothing | nothing |
| first launch (any tap), right half | **drops a bomb** | **drops a bomb** |
| DAILY's FLY TODAY | **drops a bomb**, every gap | **drops a bomb**, every gap |
| a panel's BACK (MEDALS) | **starts a run**, every gap | a `nudge` (the chip's moat) |
| a bay (MEDALS, LOG, ARMORY) | nothing (panel content) | nothing |
| the pause button | resumes (a toggle, as designed) | resumes |
| END RUN, armed | **ends the run** up to gap 90 (the arm lasts `END_RUN_STEPS` 120) | the same |
| a tap on the field that resumes | a drag (harmless) | a drag |

Why, in the layouts:
- Upright, the game over's HANGAR plate (8, 392, 116 x 60) and a
  panel's BACK (8, 404, 116 x 48) lie inside the wall's rail band
  (0, 338, 256 x 122), and LAUNCH (40, 402, 176 x 35) sits over the
  play buttons: 84 of its 176 columns over ACTIVE, 84 over BOMB.
- Sideways, HANGAR (412, 120, 144 x 100) lies over the SETUP bay, and
  LAUNCH (384, 250, 160 x 48) is 132 of 160 columns over BOMB (412,
  228, 144 x 100).
- FLY AGAIN is, by design, where BOMB is in play (both layouts).

So the critique's defect is one case of a wider class: a tap pair whose
second half acts on the screen the first half opened. The costliest
cases:
- the reported one: the player who came for `NEW INSIDE` is flying
  before the light-up has shown what opened (`evidence-hangar-double-tap-upright@2x.png`:
  game over, the wall 8 steps in with CHART and DAILY still shut,
  then sector 1);
- a bomb gone at the start of a run, on an empty sky, from a double
  tap on FLY AGAIN, LAUNCH or FLY TODAY: 1 of the 3 a run starts with
  (`evidence-carry-bomb-upright@2x.png`, `evidence-carry-bomb-sideways@2x.png`:
  the screen flashes and the bomb row drops from three to two);
- sideways, the light-up skipped or SETUP opened instead
  (`evidence-hangar-double-tap-sideways@2x.png`). The critique's
  "sideways it does nothing" holds for the first second of a news
  visit only.

How often people double tap a button is **inferred**: platform double
tap windows are about 0.3 s (Android's default) to 0.5 s (the Windows
default double click), from memory, for `game-researcher` to confirm.
An impatient tap pair is likely inside 0.5 s, and a second tap later
than that is more likely meant for the new screen.

Keys have no such carry-over that acts wrongly. Esc on the game over
goes to the wall, a second Esc there quits on the desktop, which is the
key's meaning on LAUNCH. A held Space is a fire key in play.

### 1.2 Item and record plates in a fight (critique 3)

`ui13_banner_split`, 30 seeds, 889 fight banners. "No read" means the
words were never clear of enemies and enemy bullets for one read in a
row: 60 steps for one line, 90 for two (`READ_STEPS`,
`READ_STEPS_TWO`), counted once the words show.

| Plate | n | an enemy on the words | an enemy bullet | no read |
|---|---|---|---|---|
| items (name / what it does) | 146 | 45 | 104 | **102 (70 %)** |
| records (`EXTRA SHIP`, `NEW BEST`, medals, `HEAT 1 OPEN`) | 127 | 45 | 83 | **38 (30 %)** |
| gun hints (`HOMES ON SMALL`, `RAY CUTS ARMOUR`, ...) | 56 | 9 | 36 | 13 |
| lap titles | 112 | 12 | 45 | 11 |
| sector titles | 164 | 16 | 15 | 2 |
| `SHIP DOWN` | 30 | 15 | 9 | 2 |
| `WARNING` | 254 | 0 | 6 | 2 |

- The plates that fail are the items, and records to a lesser degree.
  The fight's own news reads.
- Items fail mostly to **bullets** (104 of 146 crossed), which the
  banner's clock does not wait for; it waits only for enemies. Counting
  enemies alone, 39 items have no read.
- The worst items: `PULSE WAVE` 14 of 15 no read, `DECOY` 12 of 15,
  `OVERCLOCK` 7 of 7, `MISSILE RACK` 8 of 13.
- Records against the one-line rule fail 38 of 127, not the 58 of 101
  the critique counted against the two-line rule.
- The next calm (route, clear, dock, salvage) is far: **median 24 s**
  (1 459 steps) after an item plate, **44 s** (2 615) after a record
  plate; p90 43 s and 54 s.
- Where the news already lives off the plate
  (`evidence-where-news-lives@2x.png`): the field's foot row holds an
  icon a held item; the pause screen lists the cargo by name (`CARGO 3
  OF 7`); the sector's tally lists medals won as rows (`CHAIN 25
  MEDAL`); the LIVES box shows an extra ship. Nothing says what an item
  does once its plate is gone.

The bullet-on-a-word measure is a proxy: a 6 px bullet over a 14 px
letter hides part of one word for a few steps. Whether that stops a
read is **inferred** and is human check 3.

### 1.3 The probe's overcount (critique note)

The critique put `no_clear_read=474` down mostly to the ship flying over
`SECTOR CLEAR`. The scratch probe says otherwise:
- the ship alone is on a fight banner's words in **0** of 889 banners;
- with the leg read **before** the step, as `qa_banner_timing` does, 244
  `SECTOR CLEAR` plates count as fight banners. They show on the step
  the boss falls, so the probe sees the leg as `Boss` for that one step,
  while the plate is still opening (words up: 0 steps). A banner with
  one step in a fight can never have a clear read;
- one-line banners are held to the two-line read (90 steps): records 78
  "no read" at 90, 38 at 60; gun hints 32 against 13.

Read with the leg after the step and the read per line count, the probe
gives **170** banners with no read, not 474.

### 1.4 The hot core at phone size (critique 4)

`d3-core-styles-upright-phone.png` (phone size, 2 device px a CSS px)
and `d3-core-styles-cvd@3x.png` (top normal, middle deuteranopia, bottom
protanopia). Lap 2's first vee of seven darts, the ship under its left
arm, five darts inside the point-blank zone (`revenge_distance(2)` = 64
px).

- Today the core is 2 x 2 canvas px: **3.0 CSS px upright, 2.3
  sideways**, under the 8 to 10 px aimed at for anything read in play.
- It is gold, then scarlet, on the dart's 8-step beat. On the dart's
  RED body, gold is 2.67:1 and scarlet **1.25:1**: under the 3:1 for an
  object that carries meaning on both beats, and gone half the time.
- Under deuteranopia and protanopia the gold core on the olive dart is
  barely there (column 1 of the middle and bottom rows).
- Every flier carries it from lap 2, so the wave looks uniform. The one
  choice the rule leaves (a kill inside `revenge_distance` draws no
  revenge, `Field::revenge`) is not drawn anywhere.

## 2. Problems, ranked (player terms)

| # | Problem | Cost | Tag |
|---|---|---|---|
| P1 | A double tap on a screen change acts on the next screen: upright HANGAR and BACK start a run; FLY AGAIN, LAUNCH and FLY TODAY drop a bomb; sideways HANGAR skips the light-up or opens SETUP; a double tap confirms END RUN | wrong action (a run, a lost bomb, a skipped light-up); a newcomer who came for `NEW INSIDE` never sees it | defect; observed as input, frequency inferred |
| P2 | Item plates go unread in a fight (70 %), records 30 % | missed information: what an item does is never seen again | craft; observed (bots), inferred (people) |
| P3 | The hot core is 3 CSS px, under 3:1 on its own sprite, gone on its scarlet beat and under red-green deficiency; from lap 2 it marks every flier | a cue nobody sees, and when seen, no choice | craft; observed (size, contrast), inferred (what players take from it) |
| P4 | The banner probe counts 474 unread where 170 are | the team chases the wrong number | defect in a test; observed |

## 3. Fixes that need no decision

Each is a commit in the game crate, test first.

### F1. The banner probe counts what the player sees (P4)

In `games/skyfire/src/game/tests/qa.rs`:
- `qa_banner_timing` reads the leg **after** `game.step`, so a banner is
  a fight banner only for the steps it shows in a fight;
- a banner's read counts from the step its words show (age `GROW`), and
  "no clear read" is a clear run under `READ_STEPS` for one line,
  `READ_STEPS_TWO` for two (or merged records);
- `crossers` returns three: an enemy, an enemy bullet, the ship alone,
  and `CROSSERS` prints all three plus `no_read` per class (item,
  record, gun hint, lap title, sector, alert);
- a new unit test, `the_probe_counts_a_banner_only_while_its_words_show`:
  a banner that opens on the step the boss falls has no fight read;
  a one-line banner clear for 60 steps reads, a two-line one does not.

Expected after: about 889 fight banners, 170 without a read (section
1.2). These become the baseline for D2.

### F2. The hot core keeps 3:1 on both beats (P3, any D3 option)

The core gets a 1 px `BLACK` keyline (a 4 x 4 footprint today):
- BLACK on the dart's RED is 4.44:1, gold on BLACK 11:1, scarlet on
  BLACK 6:1, so the core reads on both beats, and the keyline reads
  under deuteranopia and protanopia (`d3-core-styles-cvd@3x.png`,
  column 3);
- it is the repo's own rule for small things on a busy ground
  (`rustgame-pixel-art`, keyed outlines);
- silhouette and hit box unchanged, all inside the sprite on every
  flier that can fire back (darts 14 x 12 and up).

Test: `the_hot_core_reads_on_both_beats`: on lap 1 (spite) and lap 2,
at the gold and the scarlet beat, the core's ring of pixels is BLACK
and the contrast of core against ring is at least 3:1, for every kind
that `avenges`. The existing `every_flier_that_fires_back_shows_its_core`
stays.

If D3 picks a size, F2 is built in the same commit.

## 4. Decisions for the user

**Taken (2026-12-07, the user):** D1 A (the echo guard), D2 B (show
it on the gear; records wait for the tally or the next calm; the user
accepts D2's marked rules), D3 C (4 x 4 keyed core, hot only while a
kill from the ship's place draws revenge, silver up close; the meaning
is the game-designer's decision 3 B, through `Field::fires_back_now`).

### D1. The second tap of a pair (P1)

Every option keeps D2 A: a tap that began on the wall still launches
during a light-up.

- **A. An echo guard, by time and place (recommended).** When a press
  changes the screen (HANGAR, FLY AGAIN, a tap that flies again, LAUNCH
  or the rail, the first launch, FLY TODAY, a panel's BACK, END RUN's
  arming), the game keeps `echo: Some((pos, step))`. For `ECHO_STEPS`
  (30 steps, 0.5 s) a press within `ECHO_REACH` (32 canvas px each way:
  49 CSS px upright, 37 sideways, about a finger pad) of `pos` is an
  echo:
  - on the wall or a panel it does nothing: no launch, no skip, no bay,
    no sound, so a light-up plays on;
  - in play it presses no button (BOMB, ACTIVE, pause), but still
    starts a drag, so a player who presses to fly flies;
  - END RUN's confirm does not count inside the window, so its two taps
    are two choices.

  A tap elsewhere, or after 0.5 s, acts as today. Keys are never
  echoes.

      game over         wall (0 to 0.5 s)       wall (after)
      +--------+        +--------------+        +--------------+
      |  OVER  |        | light-up on  |        |              |
      |        |  tap1  |  (o) echo:   |  tap   |   LAUNCH     |
      |[HANGAR]| -----> |  nothing     | -----> |  launches    |
      +--------+        +--------------+        +--------------+

  Cost: about 25 lines in `game.rs` and `hub.rs` (one field, one check
  in `handle` before `hangar_event` and `over_event`, one in the button
  match). Tests: `a_double_tap_never_acts_on_the_next_screen` walks the
  table of 1.1 in both layouts at gaps 2 to 29 (nothing acts) and 30
  (acts as today); `a_rail_tap_in_a_light_up_launches` still passes
  (its taps begin on the wall); `the_light_up_plays_once_in_order_and_is_skippable`
  is unchanged. `game-tester` adds the case to its stray-tap pass.
- **B. A hold by time only.** For 0.5 s after a tap changes the screen,
  no tap acts on the new screen's buttons, wherever it lands (as the
  game over already waits `RESTART_STEPS` before its plates take taps).
  Simpler to state and test, about 15 lines. Cost: a quick deliberate
  tap on another target inside 0.5 s is dropped silently (a bay right
  after BACK, BOMB at once after FLY AGAIN; rare, **inferred**).
- **C. Fix only the reported case.** The wall ignores the rail for 0.5
  s after HANGAR. About 6 lines. The lost bomb (FLY AGAIN, LAUNCH, FLY
  TODAY), BACK upright and SETUP sideways stay.

Recommendation: **A**. It fixes the whole class, it drops only taps
that land where the last one did, and it leaves the light-up, the rail
and drags as they are.

### D2. Item and record news in a fight (P2)

This touches what a pickup moment is for, so `game-designer` confirms
the rules marked **rule** before it is built. All options are in the
game crate (`banners.rs`, `draw.rs`); none changes a rule of play.

    in a fight, an item taken:

    today              A: wait for bullets    B: show on HUD, then tell
    |PULSE WAVE   |    |PULSE WAVE   |        foot row:  [*] pulses 1 s
    |A RING EVERY.|    |A RING EVERY.|        |PULSE WAVE |  (one line)
     o  o  (bullets)    held while bullets    "what it does": pause list,
                        cross, up to 1 s       and at the next calm

- **A. The clock also waits for bullets; records wait for the calm.**
  - An item plate's clock waits while an enemy bullet is on its words,
    as it now waits for an enemy, up to the same `CROSSED_MAX` (60
    steps). **Rule:** a fight banner may last up to 3 s.
  - A record asked in a fight waits for the sector's tally or the next
    calm leg, where it shows as a tally row or its own plate.
    **Rule:** a medal, `NEW BEST` or `HEAT 1 OPEN` may arrive up to a
    minute late (median 44 s); `EXTRA SHIP` stays at once (the LIVES box
    shows the ship as it is told).
  - Cost: about 20 lines. Expected: item no-read falls toward the 39
    of enemies alone; records toward 0 (inferred, to measure with F1).
- **B. Show on the ship's gear, then tell in one line (recommended).**
  - On a pickup in a fight, the item's icon in the foot row pulses (a
    1 px GOLD rim, on 15 steps, off 15, for 60 steps: 2 flashes a
    second, under the limit of 3)
    and the plate shows the **name only**, one line, read in 1 s.
  - The second line (what it does) is told where the player can read
    it: under the item's name in the pause screen's cargo list, and as
    the plate at the next calm leg if the item is still held (`Expiry::
    Held` already drops it otherwise).
  - Records as in A.
  - **Rules:** an item's effect is learnt from its name and the HUD,
    and its line can wait for a calm (median 24 s); the pause screen
    may grow a line an item.
  - Cost: about 40 lines (the rim, a one-line form of the item plate in
    a fight, the pause list's lines, the calm repeat). Tests:
    `an_item_in_a_fight_shows_its_name_on_one_line`,
    `an_item_held_at_the_calm_tells_what_it_does`,
    `a_record_in_a_fight_waits_for_the_tally`, and
    `pause_texts_fit` for the longer cargo list (seven items, both
    layouts).
- **C. A news line outside the field.** Sideways, the CARGO box (left
  column) shows the last item's two lines for 4 s; nothing crosses it.
  Upright there is no free row (the field runs to 384, the buttons
  start at 392), so upright keeps today's plate. Cost: about 25 lines,
  and the two layouts tell it differently.
- **D. Leave items; records wait (A's second half only).** About 8
  lines. Items stay at 70 % unread.

Recommendation: **B**. It puts the change on the gear first (show, then
tell), it asks the fight for one line read in a second, and it gives
the longer line a place where it can be read. Records wait as in A in
every option but C.

### D3. How the hot core is drawn (P3)

What the core means from lap 2 is `game-designer`'s choice
(`plans/claude/skyfire-round13.md`). Each drawing below says which
meanings it can carry. All include F2's keyline. Mock-ups, left to
right: 0 today, 1 4 x 4 bare, 2 4 x 4 keyed, 3 keyed and dark inside
the zone, 4 no cores and a ring of the zone round the ship, 5 keyed and
silver inside the zone (`d3-core-styles-upright-phone.png`,
`d3-core-styles-sideways-phone.png`, `d3-core-styles-cvd@3x.png`).

- **A. Today's size, keyed (F2 alone).** 2 x 2 core in a 4 x 4 key:
  3.0 CSS px of colour (6.1 with the key) upright, 2.3 (4.6) sideways.
  Carries "fires back" (today's meaning). Cost: F2.
- **B. A bigger keyed core (mock 2).** 4 x 4 core in a 6 x 6 key: 6.1
  CSS px of colour upright (9.1 with the key), 4.6 (7.0) sideways,
  inside every flier's sprite. Carries "fires back"; on lap 1 it singles
  out the spite fliers plainly. Cost: about 4 lines and F2's test at
  the new size.
- **C. A live core: lit while a kill would draw revenge (mocks 3 and
  5).** B's core, drawn hot only while the flier is farther from the
  ship than `revenge_distance(lap)`; inside the zone it shows as an
  empty socket (3: the key with a BLACK centre) or cold (5: SILVER).
  Carries "a kill from here fires back", which is the choice the rule
  leaves. It reads `skyfire_core::revenge_distance`, already public: no
  core change. It does not show the in-flight cap (`REVENGE_MAX`),
  which is of the moment. Cost: about 8 lines; test
  `the_core_goes_cold_inside_the_point_blank_zone`. Mock 5 keeps a mark
  on every flier (silver against gold also differs in brightness under
  red-green deficiency); mock 3 says "safe" by an absence.
- **D. A ring of the zone on the ship (mock 4).** No cores from lap 2;
  a dotted SCARLET ring of radius `revenge_distance` round the ship.
  Carries "kill inside the ring". Cost: about 12 lines. In the mock it
  is faint and clutters the space round the ship, the ship's own path
  (principle 3), and fades under red-green deficiency.

Recommendation, for the meaning the designer picks:
- if the core keeps "fires back": **B**;
- if it should show the choice: **C with mock 5** (cold silver), since
  it keeps a mark on every flier and turns the rule's exception into a
  thing seen on the flier itself.

The gold and scarlet beat stays as it is (3.75 Hz
colour swap of a few pixels, not a flash of any size the 3-a-second
rule covers, inferred as in round twelve).

## 5. Build split and order

| Order | Who | Scope | Work |
|---|---|---|---|
| 1 | `ui-expert` | `game/tests/qa.rs` | F1; re-run the probe at 30 seeds and record the baseline here |
| 2 | `ui-expert` | `game.rs`, `game/hub.rs`, tests | D1 as picked |
| 3 | `game-designer` | read | confirm the rules marked in D2; pick the core's meaning (D3) |
| 4 | `ui-expert` | `game/banners.rs`, `game/draw.rs`, tests | D2 as picked; F2 with D3 as picked |
| 5 | `game-tester` | read and test | double taps on every screen change in a phone-size browser, both layouts; a light-up visit from the game over |
| 6 | `game-researcher` | read | the platform double tap windows (Android, iOS, Windows) behind `ECHO_STEPS` |
| 7 | `game-critic` | read | the game over to hangar with `NEW INSIDE`; lap 2's first wave |

No core, shared crate or `web/` change. `every_screen_draws_in_both_layouts`
and `screenshots` gain `pause-cargo-lines` (if D2 B) and `lap2-cores-near`
(if D3 C).

## 6. Human checks (after the build)

1. Phone upright, game over with `NEW INSIDE`: double-tap HANGAR as an
   impatient player would. Does the light-up play, and does the next
   tap on LAUNCH start at once? (D1)
2. Phone, both layouts: double-tap FLY AGAIN, then look at the bomb
   row. Still three? Then press and fly at once: does the drag answer
   in the first half second? (D1 A)
3. Phone upright, a fight with bullets: take an item. Can you say what
   you took, and later what it does? (D2)
4. Phone upright, lap 2's first wave: without being told, what does the
   core say, and does it change as you close in? (D3)
5. A player with red-green colour deficiency, lap 2: are the cores
   visible on both beats? (F2)

## 7. Mock-up and evidence index (`plans/claude/ui/skyfire-round13/`)

| File | Shows |
|---|---|
| `evidence-hangar-double-tap-upright@2x.png` | game over with the tap on HANGAR; the wall 8 steps on, light-up pending, the second tap on LAUNCH; sector 1 twelve steps later |
| `evidence-hangar-double-tap-sideways@2x.png` | the same sideways: the second tap lands on SETUP and skips the light-up |
| `evidence-carry-bomb-upright@2x.png` | FLY AGAIN tapped, then the bomb flash and two bombs left; LAUNCH tapped right of its middle, then the same |
| `evidence-carry-bomb-sideways@2x.png` | the same sideways (LAUNCH sits over BOMB) |
| `evidence-where-news-lives@2x.png` | upright: the foot row's item icons, an item plate crossed by bullets, the pause cargo list, the tally's medal rows |
| `d3-core-styles-upright-phone.png` | core styles 0 to 5 at phone size upright (2 device px a CSS px) |
| `d3-core-styles-sideways-phone.png` | the same sideways |
| `d3-core-styles-cvd@3x.png` | styles 0 to 5 at 3x: normal, deuteranopia, protanopia |

## 8. As built

The user took D1 A, D2 B and D3 C (`0112c3b`). With them, part U of
`plans/claude/skyfire-round13.md` (decision 2 C's wording and
drawing, decision 3 B's lit and silver core) is built on the core
branch's `60889be`, merged as `272667a`. Everything is in the game
crate (`games/skyfire/src`); no core, shared crate or `web/` change.
Each item's test was written first and seen to fail.

| Commit | Item | What |
|---|---|---|
| `e500fe1` | F1 | `qa_banner_timing` reads the leg after the step, counts a read from the words showing, one line or two; `Cover` (enemy, bullet, ship); `CROSSERS` and `BY_CLASS` lines |
| `f4f3e7f` | D1 A | the echo guard: `ECHO_STEPS` 30, `ECHO_REACH` 32, `Game::handle` wraps `handle_now` |
| `1c2cd34` | D2 B | `ITEM_PULSE_STEPS` 60 / `ITEM_PULSE_BEAT` 15 rim in the item row; one-line item plate in a fight, its line owed to the calm (`item_news`, `tell_owed_lines`); records wait out a fight; pause list lines (`Small::ItemLine`) |
| `d35cd54` | F2, D3 C | `SPITE_CORE` 4 in a 1 px BLACK key; hot while `draw::core_hot`, silver otherwise |
| `ac3a8cf` | plan U | `hangar::goals` reads `ROOKIE_GRADUATE` |
| `9d1a8b1` | plan U, 3 B | `core_hot` calls `Field::fires_back_now` (silver from `DEFUSE_MARGIN` 12 px inside the revenge distance) |
| `472df57` | plan U, 2 C | the wings goal, the wings game over, `ROOKIE SHIELD OFF`, the yardstick's lines, `BEAT YOUR BARE BEST`; the ACTIVE slot's pulse; `#[allow(dead_code)]` gone |
| `7070eb2` | shots | `round13_shots` in `screenshots`, `round13_screens_draw_in_both_layouts` |

### 8.1 Where it differs from the spec

- **D1 A.** "Changes the screen" is the phase, a panel open or shut,
  or END RUN armed. So the pause button's echo keeps the pause, and a
  bay's echo lands on its panel and does nothing.
- **D2 B.** The rim pulses on every pickup, in a fight or not, so every
  new item is signalled the same way. A service (used up as taken) keeps
  its two-line plate in a fight and owes nothing. An item into the
  ACTIVE slot pulses the same rim on the ACTIVE button. The pause list
  shows 3 items sideways and 2 upright, each with its line in SILVER at
  scale 1 (10.7 CSS px upright, 8.1 sideways), read while paused.
- **Decision 2 C wording.** The plan's examples were too long for the
  game over box (`SUMMARY_CHARS` 18):
  - pinned goal: `WINGS AT SECTOR 3 / YOU n OF 3`;
  - the graduation's game over: green `WINGS EARNED`, then `NEW BEST!`
    or `BEST n`, the sector, and the tip `ROOKIE SHIELD OFF`
    (`ROOKIE_DONE_TIP`), with the medal chime;
  - the hangar: `ROOKIE SHIELD OFF` in the tagline's place **over any
    goal**, since a graduate always has a pinned goal and the tagline
    slot would never show;
  - the yardstick: `BARE BEST SET` / `BEST n`; `BARE BEST n` /
    `MISSED BY m`; green `NEW BARE BEST!` / `BEATEN BY m`; a new
    NORMAL best as ever; `BEAT YOUR BARE BEST` (19 characters, fits
    upright with 2 px to spare) as the last pinned goal while the bare
    best trails.
- **Test fixtures.** `veteran()` and the hub's graduate pilots carry a
  bare best of `u32::MAX`, one with any best a test sets later (the
  load rule reads a veteran's bare best as its best). `cadet::new_pilot`
  (game-rust-dev's file, one line) clears it.

### 8.2 Measured after the build

- Double taps (`a_double_tap_never_acts_on_the_next_screen`, both
  layouts, gaps 2, 15 and 28): HANGAR, FLY AGAIN, LAUNCH, the first
  launch, BACK, FLY TODAY, pause and END RUN all keep the screen the
  first tap opened, with no sound and no bomb; at gap 30 each acts as
  before.
- Banner probe (`qa_banner_timing`, release, 30 seeds):

  | | before (F1 baseline) | after D2 B |
  |---|---|---|
  | fight banners | 888 | 850 |
  | no read (enemy or bullet on the words for every read window) | 169 | 136 |
  | item plates in a fight | 145, 101 unread | 188 (143 one-line, 59 unread) |
  | record plates in a fight | 127, 38 unread | 46, 14 unread |

  Items count more plates because a plate retold at the calm can still
  be up when the next fight starts. Records still in a fight are the
  ones shown at a calm that ran into the next sector.
- The core: 4 x 4 px, 6.1 CSS px upright, 4.6 sideways; gold on BLACK
  11.8:1, scarlet 5.5:1, silver 11.1:1 (computed); the keyline reads under deuteranopia
  and protanopia (section 1.4).

### 8.3 Screenshots

`screenshots` gains, in both layouts: `pause-cargo-lines`,
`lap2-cores-near`, `item-pulse`, `hangar-wings-goal`,
`over-wings-earned`, `hangar-rookie-off`, `over-bare-set`,
`over-bare-missed`, `over-new-bare-best`. Built renders:

| File | Shows |
|---|---|
| `built-graduation-upright@2x.png` | the wings goal, the wings game over, `ROOKIE SHIELD OFF` on the hangar |
| `built-bare-best-upright@2x.png` | `BARE BEST SET`, `BARE BEST 1000 / MISSED BY 300`, `NEW BARE BEST! / BEATEN BY 800` |
| `built-cores-pulse-pause-upright@2x.png` | lap 2's vee with silver cores near the ship and gold far; an item's rim in the foot row; the pause list with lines |
| `built-sideways@2x.png` | the wings game over and the cores, sideways |
| `built-pause-sideways@2x.png` | the pause list and `ROOKIE SHIELD OFF`, sideways |

### 8.4 Checks

`checks.sh` (full, under the shared lock, after `7070eb2`): all 6 steps
passed (fmt, clippy, test, docs, clippy-wasm32, build-wasm32), 2421
tests passed, 0 failed. The skyfire crate alone: 383 passed, 9
ignored (probes).

### 8.5 Still open

- The human checks of section 6, and the plan's check 1 (a newcomer's
  five runs).
- `game-tester`: double taps in a phone-size browser; a silver core
  never fires (the core's sweep covers the rule; the drawing reads the
  same function).
- The `over-rookie-days-over` screenshot name (game-rust-dev's
  `cadet.rs`) now shows the wings game over.
