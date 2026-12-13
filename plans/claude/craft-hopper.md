# Hopper craft pass (wave A3): the steam yard

Keep the game's difficulty, timer, lives and scoring in spirit; give
Hopper its own world and screen plan (the user's decision), and raise
its art, juice, HUD, text, touch, music wiring and evidence to the
collection kit (`plans/claude/collection-kit.md`, table 3.3). Fix the
audit's defects (`plans/claude/collection-audit.md`, Hopper).

## Originality change (decided by the user)

Hopper copied one classic's screen plan: a road below, a river of logs
and lily pads above, five fixed homes in a hedge across the top. Its
own world now is a **steam railway yard at night**:

- The player is a **clockwork frog**: a tin shell (teal, leaf, lime)
  with a brass winding key on its back. Its crossing timer is its
  **mainspring**, which runs down.
- Road traffic becomes **rail traffic**: ore carts (one cell) and
  little engines (two cells, puffing steam) on rail beds with sleepers
  and two rails. They knock the frog flat (`CLANG!`).
- The river becomes a **canal** between stone copings: **barges**
  (three to five cells, a stern with a tiller, hatches, a bow that
  points the way it goes) and rafts of **floating crates** (two or three
  bobbing crates). The water sinks the frog (`SPLOSH!`); a barge
  carrying it off the field sweeps it away.
- The five fixed homes become **nests on cargo lifts** that slide along
  a girder on the warehouse wall at the top; each lift carries a nest
  and a lamp that blinks while the nest is empty.
- The rows **interleave** instead of road-then-river, with the safe
  platform lower and one canal lane down among the tracks:

  | Row | Before | Now |
  | --- | --- | --- |
  | 0 | five homes in a hedge | the lift girder (4 sliding nests) |
  | 1 | log 80 x3, +0.5 | crates 60 x3, -0.5 |
  | 2 | pads 40 x3, -0.6 | barge 100 x2, +0.6 |
  | 3 | log 100 x2, +0.7 | cart 20 x3, -0.7 |
  | 4 | log 60 x3, +0.4 | engine 40 x2, +0.4 |
  | 5 | pads 60 x3, -0.5 | barge 80 x3, +0.5 |
  | 6 | safe bank | crates 40 x3, -0.6 |
  | 7 | car 20 x2, -1.1 | **signal platform (safe)** |
  | 8 | truck 40 x2, +0.4 | cart 20 x2, -1.1 |
  | 9 | car 20 x4, -0.8 | cart 20 x4, +0.8 |
  | 10 | car 20 x3, +0.6 | barge 60 x3, -0.4 |
  | 11 | car 20 x3, -0.5 | cart 20 x3, +0.5 |
  | 12 | start bank | start dock (safe) |

  (length px x count, speed px per step on level 1.) The same ten
  lanes in kind and pace: five that carry the frog, five that knock it
  over, the fastest lane still 1.1 px a step.
- Names that echoed the old roster changed in code and text: `Kind::{Car,
  Truck, Log, Pads}` -> `Kind::{Cart, Train, Barge, Crates}` (and
  `Kind::Lift`), `Ground::{Goal, River, Bank, Road}` ->
  `Ground::{Lifts, Canal, Platform, Rail}`, `Cause::{Drowned, Blocked,
  TimeUp}` -> `Cause::{Sank, Missed, WoundDown}`, `Sound::{Squash,
  Goal}` -> `Sound::{Clang, Nest}`, `GOAL_ROW`, `SAFE_ROW`, `GOALS`,
  `GOAL_COLUMNS`, `goal_x`, `GOAL_REACH`, `GOAL_POINTS`, `slots` ->
  `LIFT_ROW`, `PLATFORM_ROW`, `NESTS`, `LIFTS`, `Field::lift_x`,
  `NEST_REACH`, `NEST_POINTS`, `nests`; `Event::Goal` ->
  `Event::Nested`; banners `HOME +n`, `SQUASHED`, `SPLASH!`, `BONK!`,
  `TIME UP` -> pop-ups and `CLANG!`, `SPLOSH!`, `MISSED!`,
  `WOUND DOWN`; sounds `squash`, `goal`, `level` -> `clang`, `nest`.

### The rule change, with its numbers

| Rule | Before | Now | Why |
| --- | --- | --- | --- |
| Goals | 5 fixed slots at columns 2, 4, 6, 8, 10 | 4 nests on lifts, `NESTS` 4 | a moving goal is harder to land than a fixed one; one fewer keeps a level's length |
| Goal motion | none | the lifts slide `LIFT_SPEED` 0.3 px a step x the level's speed factor (0.6 at the cap), rightward at each level's start, spaced 75 px apart on a 300 px loop (at least 3 always wholly on the field) | the timing of the last hop becomes the decision |
| Filling a nest | slot filled, hopper respawns | nest filled, the frog respawns, and **the lift chain turns round** (its speed changes sign) | every fill changes the next approach; readable (the lifts visibly reverse) |
| Landing window | centre within 8 px of a slot's middle | centre within `NEST_REACH` 8 px of an empty nest's middle | unchanged in size |
| A miss | the hedge or a filled slot: a life | between lifts or a filled nest: a frog (`Missed`) | unchanged in cost |
| Level clear | all 5 slots, +1000 | all 4 nests, `LEVEL_POINTS` +1000 | unchanged |
| Points | 10 a new row, 50 a slot, 10 a whole second left | 10 a new row, `NEST_POINTS` 50 a nest, 10 a whole second left | unchanged |
| Timer, lives, speed | 1800 steps (30 s), 3 lives, +20 % a level to 2x at level 6 | the same: `CROSSING_STEPS`, `START_LIVES`, `SPEEDUP`, `MAX_SPEED_FACTOR`; the lifts speed up with the lanes | the curve keeps its spirit |

### Fair and winnable: the proof

- `hopper_core::autopilot` (new, public) looks two moves ahead on
  copies of the field (it is deterministic) and, on the top canal row,
  values the wait until an empty nest passes over it while the ride
  keeps it on the field, and minds a ride nearing the edge (from 200
  steps out). It drives the title's attract demo.
- `every_level_up_to_the_speed_cap_can_be_cleared`: on 40 seeds the
  autopilot fills every nest of levels 1 to 6 (960 crossings), losing
  no frog to the mainspring and at most 4 at all (it loses 2). Its first
  version lost 18 on row 5 (swept off a barge); the edge term fixed it.
- The probe `probe_autopilot` (`--ignored`) prints each seed: 40 seeds, 960 crossings, 2 frogs lost (both to an engine on row 4), none to the mainspring or the water; the longest crossing used 939 of 1800 steps.
- `the_lifts_slide_along_the_top_and_always_show_three`: lifts never
  overlap, at least three are wholly on the field at every step, and
  every column of the top row meets a nest within one turn of the loop.
- The rule tests (21 before) all moved to the new yard and still pass,
  plus nest, miss, reversal and level-clear tests.

## Gaps found (before)

- observed (audit): the classic's screen plan and roster, as above.
- observed: landscape drew a 260 x 260 field on a 640 x 360 canvas, with
  the HUD and a column of help text around it; on a landscape phone the
  field came out about 260 CSS px tall.
- observed: no hurry: the timer bar turned red under a quarter but
  nothing was heard, and there was no music at all.
- observed: a filled home showed a banner (`HOME +340`) over the middle
  bank, no pop-up where it was earned.
- observed: one-layer sprites, cars and logs flat, the hopper 12 px;
  no juice past a splash; no attract demo, tap guard, reduced motion
  or kit tests; the before evidence measured the pictures only.

## What changed

- Rules (`hopper-core`): the yard, the lifts and their reversal, the
  renames and the autopilot, as above. 23 rule tests.
- Layout: landscape is now 480 x 280 (the field runs the full height,
  an upright mainspring gauge beside it, `<` `>` under the scores on
  the left, sound, pause, UP and DOWN on the right); portrait is
  284 x 560 (scores on top, the field, a gauge across, a cross of hop
  buttons). On the 390 x 844 phone both show at a whole 4 device px a
  canvas px (1.33 CSS px), so the field is 347 CSS px either way (was
  260 in both). Help text moved into the title card's legend and the
  input's prompts.
- Art (`sprites.rs`, `sprites/cast.rs`, `palette.rs`): every actor two
  `.abc` layers keyed in black by the blitter, lit from the top left:
  the frog (16 x 16 round its 12 px box: up, down and left poses, sat
  and mid-hop, right flips left; a wreck, a silver wound-down swap, a
  nestled head and a life icon), carts (20 x 20, wheels turning),
  engines (40 x 20, rods turning, steam puffs), barges (stern, middles,
  bow, pointing the way they go), crates (bobbing out of step), lifts
  (trolley, cable, basket, nest, lamp), splash and puff frames, pad
  arrows. 14 art entries, 31 frames. The yard: brick wall and girder,
  canal with drifting troughs and glints and stone copings, rail beds
  with sleepers and rails, paved platforms.
- Value order (greyscale sheet): frog brightest, hazards red and mid,
  rideables wood and mid, the yard dark. Carts share the engines'
  danger red; what the frog rides is wood and gold.
- Juice (all behind `Motion`): a cart hit freezes the yard 6 steps,
  shakes the field 2 px for 10 steps and flashes it once (gated);
  sparks off the wreck; a nest holds a beat, throws gold sparks and
  pops its points (`+n`, white, scale 2) where it was earned; banners
  open on the half of the yard away from the frog.
- Hurry: under `HURRY_STEPS` 600 (10 s) left the music cue goes to
  `Cue::Hurry`, a steam whistle (`hurry`) blows once a crossing, and
  the gauge blinks (`blink_on`).
- Screens: `title_card` with a four-line legend, `game_over`, `Prompt`
  words per input, HUD values at scale 2 (`stat_box`, `life_box`), a
  pause box with the reduced-motion switch (R on keys) and END GAME,
  `TapGuard` on its own clock, and an attract demo through
  `hopper_core::autopilot`.
- Sound and music: `clang`, `nest`, `hurry`, `chime` added, `squash`,
  `goal`, `level` gone (the clear jingle marks a level); `GameMusic`
  with title, stage (a layer every two levels), hurry and the start,
  clear, over and best jingles; `songs.rs` is the placeholder
  (`sfx::music::compose::demo::sheet()`).
- Kit opt-in: `game/tests/kit.rs` (budgets, sizes, master, one grid,
  hard pixels, field colour budget, stand-out, colour-blind and grey
  pairs, phone text and prompts, targets, `check_still`, flash strip,
  effects, music, evidence).

## Evidence before and after

`evidence.sh hopper` on the base (`craft-hopper/before`) and on this
branch (`craft-hopper/after`), both in the session scratchpad.

| Measure | Before | After |
| --- | --- | --- |
| FAIL lines | 0 (pictures only) | 0, everything measured |
| Screens | 18 | 48 (keys and touch, both layouts) |
| Field colours, worst screen | 31 (whole screen) | 27 (field only) |
| Off master / blended / scale / one grid | 0 / 0 / 1 / not measured | 0 / 0 / 1 / pass |
| Smallest capital, CSS px | not measured | 9.33 |
| Worst text contrast | not measured | 7.86 |
| Smallest target, CSS px | not measured | 48.0 landscape, 45.3 portrait |
| Hit strip, worst second | not measured | 3 (limit 3) |
| Effects | 9 (probe) | 10, peaks 0.23 to 0.45, all pass |
| Music | none | 6 tracks (placeholder), sheet, loops, memory pass |
| Grey pairs | not measured | 24, lowest 2.02 (frog against crate); frog against cart 2.56 |
| Hue notes | none | 0 after the nest's ramp moved to `[UMBER, BRONZE, GOLD]` and the splash to `[AZURE, ICE, WHITE]` |

Side-by-side PNGs (before left, after right, 2x): `craft-hopper/side/`
(`landscape-` and `portrait-` `ready`, `playing`, `busy`, `over`).

Fresh eyes (an agent that had not seen the game, on the contact sheets,
the busiest screen and a 5x crop): its findings that held up and were
fixed: hazards and rideables in one warm family (carts now red), the
pop-up gold on gold crates (now white), a noisy rail bed (speckle
removed), platforms as dark as the rails (lighter), the gauge the
brightest thing on screen (teal now), the wound-down frog grey on grey
(silver), stripes behind banner text (plain plates), the scale-1 legend
line (shortened to fit at 2). Kept: the kit's DEMO plate, text at more
than one whole scale (text is exempt), the pause button's `>` (the
kit's `draw_button`).

Reserved hues: Hopper has no projectiles, so it names no reserved set
and makes no `check_reserved` call.

## Kit gaps

- `check_still` passes a shake only if every animated thing keys off
  the step; a test has to draw the still screen at the shaken step
  itself. A helper that draws both from one game state would say so.
- `measure::check_stand_out` takes one ground list for every threat;
  Hopper's hazards meet only the rail bed, so it calls it twice.
- `attract::overlay`'s DEMO plate is a saturated blue that a muted
  palette does not share; a palette argument would help.
- The pause button's `>` glyph is much lighter than `II`.

## For the integrator

- README games list: "**Hopper**: a clockwork frog hops across a steam
  railway yard at night: ore carts and little engines on the tracks
  knock it flat, barges and floating crates carry it over the canal
  lanes between them, and the nests ride cargo lifts that slide along
  the top and turn round each time one is filled. Its mainspring runs
  down on every crossing; fill all four nests to clear a level, and
  the next is faster."
- README controls: "r in the pause box turns reduced motion on or off;
  the pause box has END GAME; left alone, the title plays a demo".
- README crates list: `hopper-core   steam yard rules: rails, canal,
  sliding nests, mainspring, autopilot`.
- `xtask/src/main.rs` GAMES `about` for hopper: "A clockwork frog
  crosses a steam railway yard and a canal to the nests on sliding
  cargo lifts. Each filled nest turns the lifts round."
- The canvases changed size (landscape 480 x 280, portrait 284 x 560):
  regenerate `web/shots/` for hopper; `web/shots.sh` names now carry
  the input: `hopper hopper landscape-touch-busy portrait-touch-playing
  landscape-touch-ready`.
- Music: take the game-music agent's `games/hopper/src/songs.rs`; the
  cues used are title, stage (levels 1 to 8 as 4 layers), hurry and
  the start, clear, over and best jingles (`game::cue_names`).

## Human checks (at most 3)

1. On a phone at arm's length: does the frog read at once against the
   carts, barges and crates, and does a moving nest feel fair to hop
   into (timing the lifts against the crates under you)?
2. Do the lifts turning round after each nest read as a rule and not a
   glitch, without the legend?
3. Does the hurry (whistle, blinking gauge, faster music) start early
   enough to matter and not nag?

## Pixel principles checked

1. One grid: `check_one_grid` on all 48 screens; art at scale 1, text
   at 1 and 2.
2. Crisp scaling: canvases chosen so the phone shows them at a whole
   4 device px; motion in whole px (fixed steps).
3. One palette, value first: master only; `check_grey_pairs` 24 pairs,
   lowest 2.02; hue notes 0; ramps lean cool to warm where the master
   allows.
4. One light, clusters: top-left light on the 6x draft sheets and the
   4x evidence sheet; keyline from the blitter; dither only for the
   frog's shadow, anchored to the field (`dither_at`).
5. Depth: the yard is dark and calm, hazards stand 3:1 off the rail
   bed (`check_stand_out`), banners avoid the frog, `check_still` proves
   the HUD holds still under a shake.
6. Motion: held frames (wheels, bobbing crates out of step, a mid-hop
   pose with a lift and shadow), particles step palette tones.
7. Drafted art: a script turned the up poses into down and side
   drafts and drafted the arrows; all corrected on the sheet.
8. Numbers then look: before and after evidence, 1x and 5x crops, a
   fresh-eyes review, a polish round.

## Checks

`checks.sh`: fmt, clippy, test, docs, clippy-wasm32 and build-wasm32
pass; 3509 tests passed, 0 failed (hopper-core 23, hopper 35).
