# Tanks craft pass (wave A3)

Keep the rules; raise art, juice, HUD, text, touch, music wiring and
evidence to the collection kit (`plans/claude/collection-kit.md`,
table 3.3), and fix the audit's gaps (`plans/claude/collection-audit.md`,
Tanks). No core change: the attract demo drives both tanks with the
existing computer opponent (`tanks_core::cpu::Cpu`), one per tank.

## Gaps found (before)

- observed: each tank was a 14 x 14 hull in four lines (opposite
  headings shared one) with a 6 x 6 turret and a gun of 2 x 2 dots
  placed at the exact angle at run time; on a phone the tanks read as
  8 px blobs; the shells were 3 x 3 in the owner's colours, a blue one
  close to player one's tank.
- observed: flat FOREST grass with thin sandstone walls, the brick
  lines barely visible; the walls' bevel broke where two walls met.
- observed: the portrait ready screen had no logo while the play
  screens did; a hit drew one old 2x `Burst` (two art pixel sizes on
  one screen) and nothing else: no stop, no shake, no flash.
- observed (evidence, 7bfba9a): 18 screens, 18 FAIL lines, every one an
  off-master colour (the FIRE pad and stick knob shaded with
  `widgets::shade`); no kit tests, no text record, no grey pairs.
- inferred: the two tanks differed by colour alone (blue and red).

## What changed

- Art (`sprites.rs`, `palette.rs`; drafted by a scratch script from a
  shape model, axis and diagonal headings, the rest exact quarter
  turns, then hand-corrected on 1x and 4x sheets in colour, grey and
  the three colour-blind maps):
  - tanks 18 x 18 round their 14 px hit circle, two layers (hull with
    tracks, turret with gun), drawn for each of eight headings, lit
    from the top left in every one, two tread frames; nothing turned
    or scaled at run time. Player one: slim tracks, a round turret and
    one long gun, `[NAVY, SKY, ICE]` and `[BLUE, ICE, WHITE]`; player
    two (or the computer): wide tracks, a square turret (a gem on the
    diagonals) and two short guns, `[MAROON, SALMON, CREAM]` and
    `[RUST, CREAM, WHITE]`. A test asks 12 px or more apart in
    silhouette at every heading, 10 for the turrets alone;
  - shells 5 x 5 round their 3 px hit circle, keyed in black: a white
    core in a magenta rim, pulsing between a full and a cross core,
    with a short trail (where it was, never through a wall); magenta
    and purple are reserved for shells (`check_reserved`);
  - muzzle flash (two frames), smoke puffs rising off a wreck (three
    frames), the wreck a palette swap of the tank, white for 3 steps
    when hit; a gold medal per round won;
  - the lawn: two grass tiles (sprigs lit at the tip, shaded at the
    root) picked and flipped by a hash; the walls drawn as one piece
    (the union lit top and left, dark bottom and right, so joins stay
    clean), sand bricks in two courses with staggered bronze joints, a
    dithered black shadow 3 px down and right, counted from the
    field's origin so it moves with a shake.
- Juice (`game.rs`, `note_juice`): a hit tank goes up in a large sized
  blast (`draw_sized`'s `SizedBlast`, 48 steps), the field stops 6
  steps, shakes 3 px over 14 and flashes through the flash gate; a
  shell turning off a wall throws brick chips (`Sparks`, 6 steps).
  Only the field shakes; all honour `Motion`. The old 2x `Burst` is
  gone.
- HUD: stat boxes with `hud_label` names at the phone's floor scale
  (`touch::phone::floor_scale`: 1 wide, 2 upright), values at scale
  2; the player boxes show the player's tank and medals; FIRE pads and
  sticks in palette colours (no computed shades), FIRE under the disc
  in white, the shells left as shell icons at scale 1.
- Screens: the ready screen keeps its panel (players, level, START,
  the best streak, the keys on a keyboard) with 44 px mode and START
  buttons; upright, the logo sits over the field and the panel drops
  its own; the match's end shows who won, `SCORE a - b`, the best
  streak, NEW BEST blinking and `Prompt::restart`, and a tap, Enter or
  space plays again (Q the menu); pause with `Prompt::pause`, a MOTION
  switch (R) and MENU (Q); the tap guard on every screen change; the
  attract demo after 10 s idle, both tanks driven by the computer at
  NORMAL, silent, swallowed by the first key or tap.
- Music: `songs.rs` placeholder (`compose::demo::sheet`), wired with
  `GameMusic::new(cues::tracks(&songs()))` and `cues::apply`: title
  (and under the demo), stage one layer up every two rounds, hurry at
  match point, silence after the match; start, clear (a match won, or
  any match with two players), over (lost to the computer) and best
  jingles; the match fanfare effect gives way to the jingle; the music
  ducks under `explode`.

## Evidence

`evidence.sh tanks`, before (7bfba9a, an exported copy) and after.

| | Before | After |
|---|---|---|
| FAIL lines | 18 (off master) | 0 |
| Screens | 18, pictures only | 36 (both layouts, keys and touch) |
| Field colours | 19 to 29 (whole screen) | 9 to 21 (budget 32) |
| Smallest capital | not measured | 8.12 CSS px landscape, 14.0 portrait |
| Worst text contrast | not measured | 4.93 |
| Smallest target | not measured | 51.1 CSS px landscape, 44.0 portrait |
| Flash strip | none | hits: 120 steps, 5 flashes, worst second 3 |
| Effects | unchecked | 10, all pass `check_effects` |
| Music | none | demo sheet, 6 tracks, peaks 0.20 to 0.31 |
| Off master, blends | 2 to 4 a screen, 0 | 0, 0 |
| One grid | 2x `Burst` beside 1x art | every screen one grid |
| Art sheet | none | `cast` 7 entries, pass |
| Grey pairs | not measured | 12, lowest 1.60:1 (p2 against a teal blade) |

Before and after side by side (ready, playing, busy, over, duo, both
layouts) are in the session scratchpad (`craft-tanks/sbs/`), the
sheets with grey and colour-blind copies in `craft-tanks/after/`.

Hue report: two notes (the shell and the medal ramps only darken);
both are small bright icons where hue shift would muddy the read.

## Pixel principles checked

- One grid: every sprite, blast and spark at scale 1
  (`check_one_grid` on all 36 screens); text at 1 or 2.
- Crisp, fixed step: unchanged (60 steps a second, `clock::steps_due`).
- One palette, value first: master colours only; tank bodies (sky,
  salmon) part from the shell's rim and core and every ground in grey
  (`palette::grey_pairs`, `check_grey_pairs`).
- One light, clean clusters, world-locked dither: top-left light in all
  eight headings; the wall shadows dither from the shaken origin.
- Depth: grass darker and calmer than the tanks and shells; threats
  stand out 3:1 on every ground (`check_stand_out`); the HUD holds
  still (`check_still`).
- Whole pixels, held frames: no run-time rotation; treads two frames,
  muzzle two, smoke three, blasts hand-drawn.
- Drafted art finished by hand on sheets; a fresh-eyes agent reviewed
  the busy screen and crops (see below).

## Fresh eyes (a reviewer that had not seen the game)

Acted on: the FIRE disc was the brightest thing on screen (now its
dark step until pressed), the MOVE ring was almost invisible (now DIM),
empty medals were near black (now NIGHT and DIM). Kept, with reasons:
the blast covers the hit tank for its first frames (by design, the
wreck shows as it clears); a diagonal tank at 1x reads as a gem more
than a tank (the gun and tracks carry the heading; a human check);
shells all look alike (every shell kills either tank once armed, so
one danger look is right); the tanks are small upright (the field is
358 px wide at 1x and hit boxes do not change).

## Kit gaps

- `widgets::draw_box` titles are text at scale 1 not marked as labels,
  so a box title fails the phone floor upright; Tanks draws its own
  stat boxes with `hud_label`.
- `cvd::check_pairs` has no way to name a known, accepted near miss;
  Tanks asserts its one tritan miss (player two's salmon against the
  shell's magenta rim, 1.43:1) explicitly.

## For the integrator

- README (Tanks entry): "Hand-drawn tanks in eight headings (a round
  turret and one gun against a square turret and two), shells with a
  white-hot core, a brick maze with real walls and shadows; a hit
  blasts, stops and shakes the field; the computer plays a demo on
  the title; music with a hurry at match point; reduced motion in the
  pause box (R)."
- README controls: after a match enter, space or a tap play it again,
  q goes to the menu; R in the pause box switches reduced motion.
- `xtask/src/main.rs`: rules unchanged; no text change needed.
- `web/shots.sh` / `web/shots/`: the screenshots test now saves
  `tanks-<layout>-<keys|touch>-<screen>` (ready, demo, playing, banner,
  busy, paused, over, duo, match); pick `landscape-touch-busy`,
  `portrait-touch-duo` and `portrait-touch-ready`.
- `songs.rs` is a placeholder; take the music agent's file. Tanks plays
  `best` when the sheet has it (`game::cue_names`).

## Human checks

1. A phone at arm's length, upright, two players: do the two tanks read
   apart by turret and guns before colour, and can you tell where each
   gun points at every heading, diagonals included?
2. A rally of bank shots: do the shells stay visible against grass,
   walls and the blast, and do the brick chips read as a bounce rather
   than a pickup?
3. A hit: do the blast, the stop and the shake feel earned, and with
   MOTION: LESS is the field calm?

(this plan was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
