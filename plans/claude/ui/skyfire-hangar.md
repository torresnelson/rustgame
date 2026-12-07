# Skyfire: the hangar hub (layout spec)

Status: built (section 17). Author: `ui-expert`. Base: `b75018f` (the
design `plans/claude/skyfire-hangar.md` with the user's picks 1 C, 2 A,
3 B, 4 A; the research brief `plans/claude/research/halls-of-torment-menu.md`).

This spec turns the design into screens: where everything sits in both
layouts, how big every target is on a phone, the seven stations and
their panels, the locked, lighting and NEW states, the game over HANGAR
plate, every key and tap, the art and colours, the tests, and who builds
what. It changes no rule of the run.

Two decisions are left for the user (section 2); everything else is
specified with one recommendation.

## 0. How this was made

- Mock-ups are real renders, not drawings: a scratch crate (session
  scratchpad, `hangar/mock`, not committed) compiles the repo's own
  bevy-free code by path (`sandbox_ui::canvas`, `pixel`, `widgets`, the
  `pixelfont` font, Skyfire's `palette.rs` and `sprites.rs`,
  `skyfire_core::{Family, Node}`) and draws each screen on a `Canvas` of
  the game's real size (portrait 256 x 460, landscape 560 x 336). The
  PNGs are in `plans/claude/ui/skyfire-hangar/` (1x, some 3x; index in
  section 15). New sprites in the mock pass `Sprite::check`.
- Phone sizes are from the web shell's fit (`crates/touch`, `fit_box`):
  the canvas is scaled by min(view w / canvas w, view h / canvas h).

  | View (CSS px) | Canvas | CSS px per canvas px | 44 CSS px is |
  |---|---|---|---|
  | 390 x 844 phone upright | 256 x 460 | 1.523 | 28.9 canvas px |
  | 844 x 390 phone sideways | 560 x 336 | 1.161 | 37.9 |
  | 844 x 340 sideways, browser bars | 560 x 336 | 1.012 | 43.5 (binding case) |

- Text: the font is 5 x 7, so cap height in CSS px = 7 x scale x the
  factor above. Scale 1: 10.7 upright, 8.1 sideways, 7.1 with bars.
  Scale 2: 21.3, 16.3, 14.2. Rule here: anything that names an action or
  a lock is scale 2 sideways; scale 1 is allowed upright (10.7 CSS px)
  for second lines only.
- Contrast is WCAG 2 from the master palette (`palette::contrast`),
  section 11. Colour-blind check: the upright hangar through
  deuteranopia, protanopia and tritanopia matrices
  (`skyfire-hangar/colour-blind-portrait.png`): lit and shut bays, NEW
  tags, the goal and the launch plate stay apart in all three (lit vs
  shut never rests on hue: shut bays have slats, a hazard foot and dim
  signs).

Every item below is **observed** in the mock-ups unless tagged
**inferred** (feel, a real phone, timing in motion).

## 1. What the screen must do (from the design, in UI terms)

Ranked by the principle "survive > act > progress > record", adapted to
a screen with no danger on it:

1. **Act**: start a run in one tap or one key, without hunting
   (LAUNCH, focused on entry, bottom of the screen in the thumb's
   reach).
2. **Choose**: the mode chip (CADET, NORMAL, HEAT n) beside the launch,
   with that mode's best.
3. **Next goal**: the pinned goal, two lines, gold, the only gold text
   on the wall.
4. **What is new**: NEW tags and the light-up, once.
5. **What is there**: six bays, lit or shuttered, each saying in its
   face what it holds or how to open it.
6. **Record**: trophies (heat beacons, win marks, the medal rack lamp),
   pure decoration, never in the way.

## 2. Decisions for the user (two)

**Taken (2026-12-07, the user):** 1 C (wide rows, the same grid as upright), 2 A (a BRIEFING board on the very first launch), both as recommended.

### D1. The sideways hangar (a real layout choice)

The landscape canvas is 560 x 336 with the 240 x 320 field in its
middle; today the title uses only the field, and the side columns show
SCORE 0, BEST and the key help.

- **A. Field only.** The upright picture squeezed into the 240 x 320
  field; the side columns keep today's boxes. Bays come out about
  72 x 50 canvas px (73 x 51 CSS px with bars), signs (70 px) do not fit
  inside a 72 px bay with its rim, shutter texts drop to scale 1 (7.1 CSS
  px, under the 8 px floor). Cheapest; worst to read and to hit.

      +--------+------------------------+--------+
      | SCORE  |  SKYFIRE  [door]       | II  )) |
      | BEST   |  goal goal goal        |        |
      | SECTOR | [MED][LOG][ARM]        | ACTIVE |
      | help   | [CHA][DAY][SET]        |        |
      |        |   < NORMAL >           |  BOMB  |
      |        |   ship / LAUNCH        |        |
      +--------+------------------------+--------+

- **B. Wings.** Three bays down each edge (144 x 98), door, goal, chip
  and rail in the middle column (mock: `landscape-B-wings-targets.png`).
  Big bays, thumbs reach them at the edges; but the bays' order no
  longer matches upright (MEDALS LOG ARMORY run down, not across), so
  the keyboard grid and the player's map change when the phone turns,
  and the middle column is too narrow for an 18-character goal line.
- **C. Wide rows (recommended).** The same three-by-two bays as
  upright, spread across the full width (176 x 66 each), the door and
  goal on top, the rail along the foot with the chip at its left and
  LAUNCH at its right (mock: `landscape-early@3x.png`). Same map and
  same focus grid in both orientations; the biggest targets of the
  three (178 x 67 CSS px with bars); LAUNCH under the right thumb, where
  ACTIVE and BOMB are in play. Costs a second set of rects (one
  `Layout` field) and hides the play chrome on the hangar.

Recommendation: **C**.

### D2. The first-ever launch (`runs == 0`)

Decision 1 C says any tap outside the chip starts the first run. The
design's ladder also lights SETUP at rung 0 and says a tap on a
shuttered bay never starts; on the first launch these collide (five
shutters on screen, each "not a start").

- **A. A briefing board (recommended).** On the first launch the bay
  rows are covered by one BRIEFING box holding today's legend (gold
  ones drop, the F R H pods, S, B; the chain page alternates every 4 s
  as now); no bays are drawn, so nothing on the wall is a target but the
  chip, SOUND and FULL. Any other tap starts, exactly as today. The bays
  appear from the second visit, with MEDALS, LOG and ARMORY lighting up
  (the legend has moved into ARMORY). SETUP's controls are reachable as
  today (SOUND button, FULL button, M, N, F keys). Mock:
  `portrait-first@3x.png`, `landscape-first@3x.png`.
- **B. Shutters from the start.** Draw all six bays, five shut and
  SETUP lit, the legend elsewhere (it does not fit: no room left on the
  upright wall). A tap on a shutter must then either start (breaking
  ladder rule 2) or not (breaking decision 1 C's "any tap").

Recommendation: **A**. The one change to the design: SETUP is not on
the wall on the first launch.

## 3. The upright hangar (256 x 460, the game's portrait canvas)

Mock-ups: `portrait-first@3x.png`, `portrait-early@3x.png` (after a few
runs: CHART and ARMORY new, DAILY shut), `portrait-full@3x.png` (a
veteran: all lit, three heats, 12 wins, all medals),
`portrait-early-targets.png` (targets outlined).

The hangar owns the whole canvas: no SCORE, LIVES, CHAIN, DANGER,
PAUSE, ACTIVE or BOMB on it (they mean nothing before a run).

    y   0 +--------------------------------------+
          |[FULL] ##[  SKYFIRE  * . ]## [SOUND] |  door, logo, beacons
       78 |       > CHAIN 60                     |  goal line 1 (gold)
       96 |         YOU 41 OF 60                 |  goal line 2 (white)
      118 | [MEDALS ] [  LOG  ] [ARMORY ]        |  bays row 1
      190 | [ CHART ] [ DAILY ] [ SETUP ]        |  bays row 2
      272 |        [ <  NORMAL  > ]              |  mode chip
      318 |          BEST 12300                  |  that mode's best
      338 |//////////////////////////////////////|  rail band starts
          |               /^\                    |  fighter on the deck
      402 |        [     LAUNCH     ]            |  launch plate
      451 |     (TAP OR PRESS SPACE)             |  first launch / nudge only
      460 +--------------------------------------+

| Element | Rect (x, y, w, h) canvas px | CSS px at 390 x 844 | Notes |
|---|---|---|---|
| FULL button | 2, 2, 40, 40 | 61 x 61 | only where full screen is offered |
| SOUND button | 214, 2, 40, 40 | 61 x 61 | `draw_sound_button`, as in play |
| Door window | 52, 10, 152, 58 | | stars drift; jambs 8 px hazard each side; lintel with 3 heat beacons |
| Logo | centred x 128, top 25, scale 3 | 32 CSS px tall | `palette::LOGO`, over the stars |
| Goal line 1 | centred, top 78, scale 2 | 21 px caps | gold, flag sprite left of it |
| Goal line 2 | centred, top 96, scale 2 | 21 px caps | white |
| Bays | x 8, 90, 172; y 118, 190; 76 x 66 | 116 x 101 | gaps 6 px = 9.1 CSS px |
| Briefing board (first launch) | 8, 118, 240, 138 | | `draw_box`, title BRIEFING |
| Mode chip | 62, 272, 132, 32 | | target with `CHIP_SLOP`: 58, 264, 140, 48 = 213 x 73 |
| BEST line | centred, top 318, scale 2 | | silver, outlined; absent with no best |
| Rail band (launch target) | 0, 338, 256, 122 | 390 x 186 | hazard edge on its top 4 px |
| Fighter | centre 128, 362, `SHIP` at scale 2 | | flame frames below, deck under the flame |
| Deck | 64, 388, 128, 8 | | gunmetal, win marks on it |
| LAUNCH plate | 40, 402, 176, 40 | 268 x 61 | `draw_box`, LAUNCH at scale 3 |
| Call line | centred, top 444, scale 2 | | first launch: TAP OR PRESS SPACE; nudge: TAP LAUNCH TO FLY |

Gaps between targets: bays to bays 6 px (9 CSS), bays to chip target
8 px (12 CSS), chip target to rail band 26 px (40 CSS).

## 4. The sideways hangar (560 x 336, option C)

Mock-ups: `landscape-first@3x.png`, `landscape-early@3x.png`,
`landscape-full@3x.png`, `landscape-early-targets.png`.

    +----------------------------------------------------------------+
    |[FULL]           ##[  SKYFIRE  ]##                      [SOUND] |
    |                   > CHAIN 60                                   |
    |                    YOU 41 OF 60                                |
    | [   MEDALS   ]  [    LOG     ]  [   ARMORY  NEW]               |
    | [   CHART    ]  [   DAILY    ]  [    SETUP     ]               |
    |                ////////////////////////////////////////////////|
    |  [< NORMAL >]  |          /^\          [    LAUNCH    ]        |
    |   BEST 12300   |       ===deck===                              |
    +----------------------------------------------------------------+

| Element | Rect canvas px | CSS at 844 x 390 | CSS at 844 x 340 |
|---|---|---|---|
| FULL | 4, 4, 44, 44 | 51 x 51 | 44.5 x 44.5 |
| SOUND | 512, 4, 44, 44 | 51 x 51 | 44.5 x 44.5 |
| Door window | 196, 6, 168, 40 | | |
| Goal lines | centred x 280, tops 52 and 70, scale 2 | 16 px caps | 14 px caps |
| Bays | x 8, 192, 376; y 90, 164; 176 x 66 | 204 x 77 | 178 x 67 |
| Bay gaps | 8 px | 9.3 | 8.1 |
| Mode chip | 24, 254, 132, 32; target 20, 246, 140, 48 | 163 x 56 | 142 x 49 |
| BEST line | centred x 90, top 302 | | |
| Rail band (launch target) | 184, 240, 376, 96 | 437 x 111 | 380 x 97 |
| LAUNCH plate | 384, 250, 160, 48 | | 162 x 49 |
| Fighter | centre 280, 264, scale 2; deck 232, 290, 96, 8 | | |
| Call line | centred x 370, top 311 | | |

The chip target ends at x 160 and the band starts at x 184: 24 px
(24 CSS) of wall between "change mode" and "launch".

## 5. Taps, keys, pointer

### 5.1 Tap precedence on the hangar

First launch (`runs == 0`, the briefing board up), exactly today's rule:

1. FULL, SOUND: their action.
2. Chip target: step the mode (left half back, right half on), half
   flashes `CHIP_FLASH` for `CHIP_FLASH_STEPS`.
3. Chip moat (`CHIP_MOAT`, 12 px round the target): nudge (call line
   gold, `nudge` blip).
4. Anywhere else, the board included: **launch**.

From the second visit on (decision 1 C):

1. FULL, SOUND.
2. Chip target: step the mode.
3. A lit bay: open its panel (`open` blip).
4. A shut bay: no start; `nudge` blip, the shutter rattles 1 px left and
   right every 2 steps for 8 steps, its condition lines turn gold for
   `MOAT_NUDGE_STEPS` (20).
5. The rail band: **launch** (on a locked heat: nudge, its condition
   under the chip turns gold; never a run at a mode not open).
6. Anything else (door, goal, the gaps, the chip's surroundings, the
   BEST line): nudge; the LAUNCH plate's frame and word turn gold and
   the call line says TAP LAUNCH TO FLY in gold, for 20 steps
   (`portrait-focus-armory-nudged.png`).

Dead zones (nudge only, never a start, from visit 2): every pixel
outside the bays, the chip target, the corner buttons and the rail
band. In the upright layout that is the top 118 px (bar the buttons),
the 6 to 8 px gaps, the strip y 312 to 338 round the BEST line; in the
sideways one the top 90 px, the gaps, and the wall left of x 184 below
the bays (bar the chip).

A tap during a light-up first skips every light-up to its end (all
lit, tags shown), then acts by the rules above in the same step.

### 5.2 Keys on the hangar

Focus starts on **LAUNCH on every entry** to the hangar (boot, back from
game over, back from a panel returns to the bay it came from).

| Key | Focus on LAUNCH | Focus on a bay |
|---|---|---|
| Space, J (Fire), Enter (Start) | launch | open the bay (a shut bay: nudge, as its tap) |
| P | launch | launch (P always starts, as today) |
| Left, Right (A, D) | step the mode, as today | move along the row, no wrap |
| Up (W, up arrow) | to row 2, the column last used (DAILY at first) | row 2 -> row 1; row 1: nothing |
| Down (S, down arrow) | nothing | row 1 -> row 2 -> LAUNCH |
| Esc | desktop: quit (as today); browser: nothing | back to LAUNCH |
| M, N, F | sound, music, full screen, as today | same |

Focus is a 2 px white ring 2 px outside the bay or plate (19:1 on the
wall), and a focused bay's sign plate turns BLUE with a SKY top line
(white text 5.5:1). Shut bays take focus too (so the keyboard can read
their condition); Fire on them nudges.

`Key` gains `Up` and `Down` (`main.rs`, `key_for`: arrow up and W, arrow
down and S). In play they are held moves as now; only presses outside
`Phase::Playing` reach the hangar.

The mouse: moving the mouse over a bay or the launch plate moves the
focus there (`hover_moved`, only on real motion), so keys and mouse
never disagree; touches do not move focus.

### 5.3 Keys and taps in a panel

- A panel never starts a run (except DAILY's FLY TODAY), on any tap.
- BACK plate, Esc, Backspace: close, focus back on the bay.
- Up and Down walk the panel's rows (LOG modes, SETUP rows), then BACK
  and the action plate; Left and Right flip ARMORY's pages and move
  between BACK and the action at the foot. Fire or Enter acts on the
  focus. Start focus: LOG on the current mode's row, SETUP on SOUND,
  DAILY on FLY TODAY, the others on BACK.
- A tap on anything but BACK, the action and the rows does nothing at
  all (no sound): reading is not an error.

## 6. Bay faces

Every bay: a 1 px black keyline, a GUNMETAL rim lit SILVER on its top
and left edge, a sign plate across its top (20 px), the inside below it
(BLACK). Mock: any hangar shot; the six states in `portrait-early@3x.png`.

| State | Sign plate | Inside |
|---|---|---|
| Lit | `banner::plate` [NAVY, BLUE, SKY], name WHITE scale 2, a quarter dither of NAVY under it (the sign's glow) | icon and status (below) |
| Lit, focused | [BLUE, SKY, WHITE], name WHITE | as lit, plus the focus ring |
| Shut | [BLACK, DUSK, NIGHT], name DIM | the shutter: NIGHT slats with DUSK lines every 4 px, a 5 px foot of UMBER hazard stripes; the condition in two lines (each on a black label, SILVER), and progress pips (SKY lit, NIGHT unlit) when there is a number |
| NEW | as lit | a GOLD tag "NEW" (BLACK letters, CREAM top line, black keyline), blinking 2/3 on, period 40 steps (1.5 Hz): upright in the inside's top right corner (21 x 11), sideways at the sign's right end (40 x 18) |

Upright the inside is 72 x 40: the icon (16 px) centred at its top, a
status under it at scale 1 (10.7 CSS px) or as pips. Sideways it is
172 x 40: the icon at scale 2 (32 px) at the left, the status at scale
2 to its right. Upright content keeps clear of the NEW corner
(ARMORY's pods sit left of it).

| Bay | Icon (new art unless noted) | Status |
|---|---|---|
| MEDALS | `MEDAL_ICON` silver; gold [BROWN, GOLD, CREAM] once all 8 are earned (the rack lamp trophy) | 8 pips, SKY per medal earned; sideways also `5 OF 8` |
| LOG | `LOG_ICON` (bars) | `RUNS 23` |
| ARMORY | the F, R, H pods (existing `GUN_POD`, `POD_LETTERS`), a dark silhouette for a family not yet open | none |
| CHART | `CHART_ICON` (a branching route) | 8 pips lit to the furthest sector; sideways also `S6` or `LAP 2` |
| DAILY | `DAILY_ICON` (a day's page) | `BEST 8400`, or `NOT FLOWN` |
| SETUP | `SETUP_ICON` (speaker) | `SOUND ON` / `SOUND OFF` |

Shut conditions are exactly two lines of at most 11 characters each
(fits 72 px at scale 1 upright and 172 px at scale 2 sideways), from
`hangar.rs` (section 12): e.g. `CLEAR` / `SECTOR 1`, `SECTOR 4` /
`AT NORMAL`, with pips `YOU 3 OF 4` drawn as 4 pips, 3 lit.

## 7. Light-up, NEW, trophies

Entering the hangar with lit-but-unseen parts plays them one after
another, in ladder order, from entry step 10:

| Step of a bay's 30 (`LIGHT_STEPS`) | What shows |
|---|---|
| 0 to 14 | the shutter rises 1/15 of the inside per step, the contents appear from the bottom; sign dark |
| 15 | sign on (lit colours), `lit` sound |
| 19 to 22 | sign off (one blink) |
| 23 | sign on to stay; a 1 px white rim 2 px outside the bay |
| 30 | rim gone, NEW tag shows; the next part starts |

Strip: `light-strip-portrait@3x.png`, `light-strip-landscape@2x.png`
(ages 0, 5, 10, 15, 19, 23, 26, 30).

- At most 3 animated (`LIGHT_MAX_STEPS` 90); any more light at once with
  their tags. Flashes: the sign changes on, off, on within 8 steps, two
  flashes in that second, a 76 x 20 px area: under 3 a second.
- Parts inside a panel (RAY, HOUND, SHOP, DERELICT) light their bay
  (NEW tag on ARMORY or CHART) and carry their own NEW tag inside the
  panel. A new heat lights its beacon on the lintel the same way and
  puts a NEW tag on the chip until that heat is picked or a run starts.
  The full medal rack turns the MEDALS icon gold, with NEW on MEDALS.
- A NEW tag goes when its panel is opened (the `seen` bits are set on
  open; the tags inside still show while that panel is open, so the
  player sees what was new).
- A save with no `seen` field (a veteran) lights nothing and tags
  nothing (design rule 4).
- Trophies: heat beacons (3 lamps on the lintel, SCARLET with a SALMON
  glint when open, NIGHT when not); win marks (a SKY chevron per win on
  the deck, up to 9, then one chevron and `X12` at scale 1); the medal
  icon gold. Decoration only, no target.

## 8. LAUNCH and the panels

### 8.1 LAUNCH (the rail; no panel)

LAUNCH's information lives on the wall and never behind a tap, because
a panel between the player and the run is the one step this hub must
not add: the pinned goal (top), the chip and its best (above or left of
the rail), the fighter, the LAUNCH plate. On a locked heat in the chip
(`< HEAT 1 >` in DIM, design rule 3), the BEST line is replaced by its
condition (`WIN AT NORMAL`, SILVER; GOLD after a launch attempt), mock
`portrait-locked-heat.png`. Pinned goal texts are the designer's
`pinned_goal`, except rule 7: its two lines become `BEAT YOUR BEST` /
`AT HEAT 3` (the number is already under the chip).

### 8.2 The panel frame (all six)

A panel fills the canvas (the wall behind it is not drawn): a
`draw_box` frame, a head plate [NAVY, BLUE, SKY] with the station name
at scale 3 and a right-aligned scale 2 note, the content, and the foot.

| | Upright (256 x 460) | Sideways (560 x 336) |
|---|---|---|
| Head | 10, 10, 236, 30 | 10, 10, 540, 30 |
| Content | 12, 50, 232, 342 | 14, 50, 532, 222 |
| BACK (always here) | 8, 404, 116, 48 = 177 x 73 CSS | 8, 280, 144, 48 = 146 x 49 CSS with bars |
| Action (if any) | 132, 404, 116, 48 | 408, 280, 144, 48 |
| Page pips | y 396 | y 288; `ESC: BACK` in DIM at y 298 |

BACK says `< BACK` at scale 2. Opening plays `open`, closing `close`.
Nothing nests deeper than hangar -> panel -> LOG's splits.

### 8.3 MEDALS

`panel-portrait-medals.png`, `panel-landscape-medals.png`. Head note
`2 OF 8`. Eight rows (upright one column of 37 px rows; sideways two
columns of four, 42 px): the disc (`MEDAL_DISC`, gold keyed when earned,
a DIM outline when not), the name at scale 2 (WHITE earned, SILVER
not), a second line: `EARNED` GREEN, the hint DIM, or for the pinned
one `YOU 41 OF 60` GOLD with a gold frame and flag. Under them `ALSO`
and the next two goals (`also_goals`, SILVER, scale 2). Nothing in it
is a target but BACK.

### 8.4 LOG

`panel-portrait-log.png`, `panel-landscape-log.png`,
`panel-portrait-splits.png`. One row per mode open plus the next
locked heat: mode, best, how far its best run got (`S8`, `LAP 2`), a
`>` for "open". Rows are targets: upright 232 x 38 (353 x 58 CSS),
sideways 532 x 44 (538 x 45 CSS with bars). A locked row is outlined
NIGHT with its condition and is not a target. Under the rows (upright)
or in the head (sideways): RUNS, WINS, FURTHEST. A row opens that
mode's splits: 8 bars (BLUE with SKY tops), sector numbers under them,
an outline for sectors the best run did not fly, and how it ended.
BACK from the splits returns to the table.

### 8.5 ARMORY

`panel-portrait-armory.png` (RAY and HOUND new),
`panel-portrait-armory-locked.png`, `panel-landscape-armory-locked.png`.
Page 1: five cells (F, R, H, S, B; upright one column of 56 px cells,
sideways two columns): the pod at scale 2 (24 px, keyed, its letter),
the name WHITE, the flavour line SKY (`WIDE BUT LIGHT`, `PIERCES
ARMOUR`, `HOMES ON SMALL`, `TAKES A HIT`, `ONE MORE BOMB`). A family not
open: an outlined silhouette, name DIM, `REACH SECTOR 3` SILVER and its
pips. Page 2: today's chain legend (`draw_chain_legend`), unchanged.
The action plate `CHAIN >` / `< PODS` flips; Left and Right flip.

### 8.6 CHART

`panel-portrait-chart.png`, `panel-landscape-chart.png`. A track of 8
sector cells (NAVY with SKY edge to the furthest reached, `LAP 2` mark
past it), then the 8 nodes (upright 2 x 4 cells, sideways 4 x 2): the
existing node icon keyed, its name (`Node::name`) at scale 2, its hint
SKY. SHOP and DERELICT when shut: outlined silhouette, DIM name, the
condition SILVER (`REACH S5` upright, two lines sideways).

### 8.7 SETUP

`panel-portrait-setup.png`, `panel-landscape-setup.png`. Rows as
targets (232 x 44 upright = 67 CSS tall; 532 x 44 sideways = 44.5):
SOUND `ON`/`OFF`, MUSIC `3 2 1 OFF` (`step_music`), FULL SCREEN where
offered (the tap is the user gesture the browser needs); the value in a
NAVY chip at the right. Fire or a tap steps the value. Under them the
key help (`Layout::help`'s lines), DIM label, SILVER lines.

### 8.8 DAILY

`panel-portrait-daily.png`, `panel-landscape-daily.png`. Head note the
UTC date (`clock::today`, `2026-12-07`). `ONE ROUTE A DAY`, `NORMAL
PACE, NO SHIELD`, the day's route as node icons joined by a line (only
what the seed alone fixes; game-rust-dev's probe decides which part),
then BEST TODAY, TRIES and NEW ROUTE IN (hours to UTC midnight, SKY).
The action plate `FLY TODAY` starts the daily run (focus starts on it,
so Enter flies). The DAILY run's game over hides the mode chip, FLY
AGAIN flies the same daily, HANGAR returns. A shut DAILY bay cannot be
opened (its tap nudges).

## 9. Game over: the HANGAR plate

`portrait-over-new.png`, `landscape-over-new.png`. The game over box
is unchanged. When it takes taps (`restart_open`, like the chip), the
ACTIVE and BOMB slots, idle once the run is over, become two plates:

| | Upright | Sideways | CSS px (worst view) |
|---|---|---|---|
| HANGAR | 8, 392, 116, 60 (ACTIVE's) | 412, 120, 144, 100 (ACTIVE's) | 177 x 91 / 146 x 101 |
| FLY AGAIN | 132, 392, 116, 60 (BOMB's) | 412, 228, 144, 100 (BOMB's) | 177 x 91 / 146 x 101 |

- FLY AGAIN sits where the right thumb last bombed: the common action
  stays where the thumb is. Every tap outside the plates, the chip and
  their moats still flies again, as today.
- HANGAR gets the chip's moat (12 px, nudge). Keys: H, and Esc (both
  builds; the desktop's Esc on the hangar still quits).
- After a run that lit something unseen, the HANGAR plate shows a NEW
  tag and `NEW INSIDE` in GOLD under its word (scale 1 upright, 2
  sideways). The design's `NEW IN HANGAR` does not fit 116 px at scale
  2; the plate already says HANGAR.

## 10. Art

All original; nothing of the reference game's look, names or layout
(no camp, no figures, no fog grid, no gothic dress; a riveted carrier
wall, a launch door and a rail are Skyfire's own fiction).

New sprites for `sprites.rs` (`.abc`, lit top left, in the mock's
`art.rs`): `MEDAL_ICON` 16 x 16, `LOG_ICON` 16 x 14, `CHART_ICON`
16 x 15, `DAILY_ICON` 16 x 14, `SETUP_ICON` 16 x 14, `WIN_MARK` 7 x 5,
`GOAL_FLAG` 9 x 12, `MEDAL_DISC` 12 x 12. Reused: `SHIP`, `FLAME`,
`GUN_POD`, `ITEM_POD`, `POD_LETTERS`, `DART`, the node icons, the logo.

New sub-palettes for `palette.rs` (all master colours):

| Name | Colours | Role |
|---|---|---|
| `SIGN_LIT` | NAVY, BLUE, SKY | a lit bay's and a panel's plate |
| `SIGN_FOCUS` | BLUE, SKY, WHITE | the focused bay's plate |
| `SIGN_SHUT` | BLACK, DUSK, NIGHT | a shut bay's plate |
| `ICON_COOL` | GREY, SKY, WHITE | CHART and DAILY icons |
| `ICON_METAL` | GREY, SILVER, WHITE | MEDALS (not full), SETUP |
| `MEDAL_GOLD` | BROWN, GOLD, CREAM | earned medal discs, full rack, goal flag |
| `BEACON_ON` | SCARLET, SALMON (2 colours) | heat lamps |

Wall: SPACE ground, DUSK plates 32 x 24 in brick bond with a MIDNIGHT
top line and NIGHT rivets. Door: GUNMETAL frame, SILVER sill, BROWN on
BLACK hazard jambs (`banner::hazard`), the field's starfield layers.
Rail band: BLACK floor, BROWN hazard top edge (it marks the launch
target), GUNMETAL deck. GOLD on the wall is kept to the goal, the NEW
tags and earned medals.

Font: `pixelfont` only, upper case; every string checked with
`text::drawable`.

## 11. Measured readability

| Pair | Ratio | Need |
|---|---|---|
| Lit sign WHITE / NAVY | 11.9 | 4.5 |
| Focused sign WHITE / BLUE | 5.5 | 4.5 |
| Shut sign DIM / BLACK | 4.9 | 4.5 |
| Shut condition SILVER / BLACK label | 11.1 | 4.5 |
| Progress pips SKY / NIGHT | 6.1 | 3 |
| NEW: BLACK / GOLD; tag GOLD / DUSK wall | 11.8; 10.3 | 4.5; 3 |
| Goal GOLD / BLACK outline; WHITE / BLACK | 11.8; 20.5 | 4.5 |
| BEST SILVER / DUSK wall (outlined) | 9.6 | 4.5 |
| Focus ring WHITE / SPACE | 19.3 | 3 |
| Bay rim GUNMETAL / DUSK wall | 3.4 | 3 |
| EARNED GREEN / BLACK; status SKY / BLACK | 7.9; 9.8 | 4.5 |

Every target in sections 3, 4, 8 and 9 is at least 44 CSS px on its
short side in every view of section 0; the tightest are the sideways
corner buttons and SETUP rows with browser bars (44.5) and LOG rows
(45).

## 12. What game-rust-dev builds (the interface this needs)

In `games/skyfire/src/game/progress.rs` and a new bevy-free
`games/skyfire/src/game/hangar.rs`, as the design's build split says:

```rust
pub enum Station { Medals, Log, Armory, Chart, Daily, Setup }
/// Everything that can light: a station, or a part inside one.
pub enum Part { Station(Station), Ray, Hound, Shop, Derelict, Heat(u32), Rack }
pub enum Light {
    Lit,
    /// Lit, not yet seen: NEW, and the light-up on entry.
    New,
    /// Two lines of at most 11 characters; the pilot's number if any.
    Shut { why: [&'static str; 2], mark: Option<(u32, u32)> },
}
pub fn light(progress: &Progress, part: Part) -> Light;
/// Lit and unseen, in ladder order (the light-up queue).
pub fn unseen(progress: &Progress) -> Vec<Part>;
/// The parts a panel shows; opening it marks them seen.
pub fn parts(station: Station) -> &'static [Part];
/// Two lines of at most 18 characters; None on the first launch.
pub fn pinned_goal(progress: &Progress, records: &[(u32, Vec<u32>)], mode: Mode) -> Option<[String; 2]>;
/// The next two goals after the pinned one (MEDALS' ALSO lines).
pub fn also_goals(progress: &Progress, records: &[(u32, Vec<u32>)], mode: Mode) -> Vec<String>;
```

- `Progress::{seen, near, mark}` with parse and text tests; `see(part)`.
- DAILY: day number, seed, `skyfire.daily.r8` (`day,best,tries`), the
  run's `Setup`, and `daily_route(seed)` returning what the seed alone
  fixes (the determinism probe decides what that is; the panel draws
  only that).
- Rule 7 of `pinned_goal` as in 8.1.

## 13. Tests the UI build adds (games/skyfire, test-first)

1. `hangar_rects_fit_and_do_not_overlap`: both layouts; every rect on
   the canvas; bays, chip target, rail band, corner buttons pairwise
   apart by at least 6 px.
2. `hangar_targets_are_44_css_px`: each target's short side times the
   factor for 390 x 844, 844 x 390 and 844 x 340 is at least 44 (bays,
   chip target, rail band, LAUNCH, FULL, SOUND, BACK, actions, LOG and
   SETUP rows, HANGAR and FLY AGAIN).
3. `hangar_texts_fit`: every sign within its plate at scale 2, every
   `Light::Shut` line at most 11 characters and within the inside in
   both layouts, goal lines at most 18 and on the canvas, every panel
   line inside its content rect; all `text::drawable`.
4. `hangar_colours_meet_contrast`: the table of section 11 against
   `palette::contrast`; every new sub-palette `is_master`.
5. `first_launch_any_tap_starts`: a grid of taps every 8 px over both
   layouts on a new save: each one starts a run, nudges (chip moat) or
   hits the chip, SOUND or FULL; Space and Enter start.
6. `later_only_the_rail_starts`: the same grid on a save with runs 3:
   a run starts only from points in the rail band; each lit bay opens
   its panel; shut bays and dead zones nudge; nothing starts twice.
7. `focus_walks_the_grid`: on entry focus is LAUNCH; Left and Right on
   LAUNCH step the mode; Up, Down, Left, Right reach all six bays and
   back, same order in both layouts; Fire opens, Esc closes and focus
   returns to that bay; P launches from any focus.
8. `panels_never_launch`: every panel, both layouts, a tap grid: no
   run except DAILY's FLY TODAY; BACK has the same rect in all.
9. `light_up_once`: a save with three unseen parts plays them in order,
   ends by step 100, sign flashes at most 3 per second (pixel probe of
   the sign), a key mid-sequence skips to the end and still acts; after
   opening the panel the NEW tag is gone and stays gone on re-entry; a
   save without `seen` lights nothing.
10. `game_over_hangar_plate`: HANGAR, H and Esc open the hangar with
    focus on LAUNCH; FLY AGAIN and taps elsewhere restart; the moat
    nudges; `NEW INSIDE` shows exactly when `unseen` is not empty.
11. `locked_heat_never_flies`: launching on a locked heat nudges.
12. Existing: `every_screen_draws_in_both_layouts` and `screenshots`
    gain the hangar (first, early, full, a light-up frame, each panel,
    game over with the plate); `every_sprite_has_three_colours_and_clear`
    covers the new art.

## 14. Build split and order

| Order | Who | Scope | Work |
|---|---|---|---|
| 1 | `game-rust-dev` | `progress.rs`, new `game/hangar.rs` | section 12 except DAILY; the ladder pace probe |
| 2 | `game-rust-dev` | `hangar.rs`, `skyfire-core` only if needed | DAILY seed, key, route, `Setup`; determinism probe |
| 3 | `ui-expert` | `game.rs` (focus, panel state, `handle`), `main.rs` (`Key::Up`, `Key::Down`), new `game/draw/hangar.rs` or `draw.rs`, `sprites.rs`, `palette.rs`, `sounds.rs` (`lit`, `open`, `close`), tests | sections 3 to 11 and 13, one commit per item: layout rects and tests; wall and bays; taps and keys; light-up and NEW; each panel; the game over plates; screenshots before and after |
| 4 | `game-tester` | read and test | taps and keys in both layouts on a phone-size browser, old and hand-edited saves, DAILY over midnight |
| 5 | `game-critic` | read | the first-launch minute and a return visit |
| - | `frontend` | none expected | FULL from a SETUP tap uses the existing `full_asked` path |

Phase stays `Phase::Ready` (the hangar is the ready screen); `Game`
gains `focus`, `panel: Option<(Station, page)>`, `lighting`.

## 15. Mock-up index (`plans/claude/ui/skyfire-hangar/`)

| File | Shows |
|---|---|
| `portrait-first@3x.png`, `landscape-first@3x.png` | first launch, everything shut: the briefing board (D2 A) |
| `portrait-early@3x.png`, `landscape-early@3x.png` | after a few runs: CHART and ARMORY NEW, DAILY shut with its progress |
| `portrait-full@3x.png`, `landscape-full@3x.png` | fully unlocked: three beacons, 12 wins, gold medal rack, DAILY NEW |
| `*-targets.png` | tap targets: bays and buttons lime, chip pink with its moat gold, rail band sky |
| `landscape-B-wings-targets.png` | option D1 B for comparison |
| `portrait-focus-armory-nudged.png` | keyboard focus on ARMORY; a stray tap's nudge |
| `portrait-locked-heat.png` | the chip on a locked heat |
| `light-strip-portrait@3x.png`, `light-strip-landscape@2x.png` | CHART lighting up, steps 0 to 30 |
| `panel-*.png` | the six panels and LOG's splits, both layouts |
| `portrait-over-new.png`, `landscape-over-new.png` | game over with HANGAR and FLY AGAIN plates |
| `colour-blind-portrait.png` | normal, deuteranopia, protanopia, tritanopia |

## 16. Human checks (after the build)

1. First launch on a phone, upright: a newcomer flies within one tap
   and three seconds.
2. A return visit after three runs: asked "what next?", they name the
   goal line or a NEW bay without help.
3. Sideways with the browser bars showing: hit each bay, the chip's
   halves and LAUNCH with a thumb, no misfires.
4. A light-up of two bays feels like a reward, not a wait (inferred
   until seen in motion).
5. Keyboard only: from boot into every panel, back, and into a run.

## 17. As built

Everything in sections 3 to 13 is built in `games/skyfire`
(`game/hub.rs` state, layout and input; `game/draw/wall.rs` drawing;
`game/hangar.rs` rules; art in `sprites.rs`, colours in `palette.rs`,
sounds in `sounds.rs`). The rects of sections 3, 4, 8 and 9 are the
spec's to the pixel. Screenshots: `screenshots` writes
`{portrait,landscape}-hangar-{first,early,full,focus-nudged,locked-heat,light-00..26}`,
`-panel-{medals,log,log-splits,armory,armory-chain,armory-locked,chart,setup,daily,medals-full}`
and `-over-hangar{,-new}`; compared with the mock-ups side by side,
they match bar the differences below.

Differences from the spec:

- LOG sideways lays its rows in **two columns of three** (532 x 44
  rows in one column do not fit five modes and the locked heat over
  222 px); each row 258 x 44, 44.5 CSS px at 844 x 340. Upright the
  locked row's condition is scale 1 (10.7 CSS px), as in the mock.
- DAILY's route is drawn as eight columns: sector 1's patrol, the six
  pairs of cards stacked, the final (what the seed fixes, section 8.8).
- The game over's HANGAR plate carries its NEW tag inside its top right
  corner (above it sideways sits PAUSE), and sideways says `KEY H`
  under HANGAR when nothing is new, instead of `H: HANGAR` in the left
  column (the CARGO box is there on the game over).
- `ESC: BACK` sideways is DIM at scale 2, centred under the content.
- Unlit pips are `draw_cell`'s hollow cells (a DIM rim, 4.9:1 on
  black) rather than NIGHT blocks, like every other meter's.
- The FULL corner button is four corner brackets (as the mock).
- The F key line moved from the sideways key help (no longer shown on
  the ready screen) to SETUP's key list.
- Mouse hover moving the focus (section 5.2) is **not built**: the
  shared pointer reports no hover; a `frontend` task.
- The light-up plays once ever, saved in `Progress::lit` as it
  starts (see the design's As built).

Measured (tests in `games/skyfire/src/game/tests/hub.rs`):

- every target at least 44 CSS px on its short side at 390 x 844
  (upright), 844 x 390 and 844 x 340 (sideways): bays, chip with its
  slop, rail band, LAUNCH, FULL, SOUND, BACK, the action plate, LOG and
  SETUP rows, HANGAR and FLY AGAIN (`hangar_targets_are_44_css_px`);
- the wall's targets at least 6 px apart, all on the canvas
  (`hangar_rects_fit_and_do_not_overlap`);
- a first launch: a tap every 8 px over both layouts starts a run
  except on SOUND, FULL, the chip (steps the mode) and its moat
  (nudge); space, J, enter and P start
  (`a_first_launch_starts_with_one_tap_anywhere`);
- later: only the rail band starts; lit bays open, shut ones nudge
  and rattle; one key still starts (`later_only_the_rail_or_a_key_starts`);
- the light-up: three bays in ladder order, over by step 100, a `lit`
  each, at most 2 sign flashes in any second, skipped by a key or tap
  that still acts, once ever, NEW gone after the panel opens and
  after a reload; an old save lights nothing
  (`the_light_up_plays_once_in_order_and_is_skippable`); a reload after
  the light-up (played or skipped) does not replay it and keeps NEW
  until the panel opens
  (`a_reload_after_the_light_up_does_not_replay_it_but_keeps_new`);
- panels never start a run except DAILY's FLY TODAY; BACK in one place
  (`panels_never_launch_and_back_is_always_in_one_place`);
- contrast of section 11 and every new sub-palette master
  (`hangar_colours_meet_contrast`); the shared text checks
  (`tests/text.rs`) now read every hangar screen too.

