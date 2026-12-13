# Snake craft pass

Keep the rules; raise art, juice, HUD, text, touch, sound, music wiring
and evidence to the collection kit (`plans/claude/collection-kit.md`,
table 3.3). One core addition, no rule change: an autopilot for the
attract demo.

## Gaps found (before)

- observed: the snake was a row of separate green discs, one per cell,
  with gaps between them; no bends, no tail, a head no larger than a
  segment. It read as beads, not as one body.
- observed: the garden's mid tones (NIGHT, SLATE moss) sat close to the
  snake's darker greens; the apple was the one warm thing on screen.
- observed: Snake was silent (no `sounds.rs`), with no music, no
  attract demo, no tap guard and no reduced-motion switch.
- observed: portrait controls were word buttons (`UP`, `<`, `>`,
  `DOWN`, `PAUSE`, `END`) with an END GAME button one tap from the
  pad; landscape help at scale 1.
- observed: a meal and a crash changed nothing but the score and the
  phase: no pop-up, juice, hit-stop, shake or flash.
- observed: no `evidence` test, so the before evidence measured the
  pictures only (below).

## What changed

- Art (`sprites.rs`, `sprites/snake.rs`, palettes in `palette.rs`):
  - The snake is two layers a piece on 14 x 14 boxes centred on the
    16 px cell: scales `[SLATE, GREEN, LEAF]` (the body the player sees
    is LEAF) and a lit band `[GREEN, LIME, CREAM]` along its top; every
    fourth segment is a marking one step darker (`[SLATE, FOREST,
    GREEN]`, `[FOREST, LEAF, LIME]`), so movement reads.
  - Straight and swollen (a meal going down) pieces both ways; each of
    the four bends drawn on its own, lit from the top left, so the light
    crosses where a bend turns away from it; the tail four ways; necks
    between cells so the body is continuous.
  - The head four ways, mouth shut or open (it opens when the fruit is
    one or two cells ahead), with four faces: open, blink, pleased
    (after a meal) and crossed out (after a crash, the head in HURT
    reds). After a crash the body turns to stone (`[DUSK, STAR_FAR,
    GUNMETAL]` and `[STAR_FAR, GREY, SILVER]`) from head to tail.
  - Three fruits in turn, each 12 x 12 in two layers of five colours: an
    apple `[MAROON, SCARLET, SALMON]`, a russet pear `[RUST, COPPER,
    SAND]` and a plum `[PURPLE, MAGENTA, ORCHID]`, each bobbing over a
    black shadow; fruit juice in the fruit's colours.
  - The garden: flagstones in a checkerboard of `[SPACE, DUSK,
    MIDNIGHT]` and `[BLACK, SPACE, DUSK]`, cracked or pebbled by a
    steady hash, dark weeds in the joints; no garden tone above
    MIDNIGHT.
  - A 3-frame bump where the head hit; 4 arrow glyphs for the pad.
  - All registered in `sprites::art()` (26 entries, 90 frames).
- Palette decisions made in the polish round (the first draft failed
  the kit):
  - The garden lost NIGHT and SLATE: the snake, apple and plum were
    under 3:1 on them and under 1.5:1 in greyscale.
  - The snake's body moved up a step (FOREST mid to LEAF) and the pear
    from gold to russet: a gold pear and a green snake were 1.25:1 and
    6 apart in hue under protanopia; LEAF against COPPER is 1.95:1.
  - The apple moved from RED to SCARLET: RED on MIDNIGHT was 1.42:1 in
    greyscale.
- Juice (`game.rs`, `game/draw.rs`), all honouring `Motion`:
  - A meal: the fruit's juice (`Sparks`), a `+1` pop-up, a gulp
    travelling down the body as swollen pieces, a pleased face.
  - A crash: hit-stop 8 steps, a 2 px shake for 12 steps (the board's
    contents only, never the frame, HUD or buttons), a gated flash
    (white, then dithered CREAM and SALMON over the fixed board rect),
    the bump, then the turn to stone over `STONE_STEPS` (36) before the
    game over box.
  - The clock is a fixed 60 Hz step; the rules still step at their own
    interval.
- Screens and HUD: `title_card` with the logo, a tagline, a three-line
  legend and the start prompt; `game_over` with score, best, NEW BEST
  and the restart line; "BOARD FULL!" outlined over a won board; the
  pause box with the MOTION switch (tap, or R) and END GAME (moved out
  of the pad); `Prompt` words per input; `TapGuard` on screen changes;
  the attract demo after `ATTRACT_IDLE` through `snake_core::autopilot`.
  Portrait: score, best, sound and pause on top, four large arrow
  buttons (27 x 24 px arrows on the one grid) under the board. Landscape: help at
  scale 2.
- Core (`crates/snake-core`): `autopilot(&Snake) -> Option<Direction>`,
  the shortest path to the food, avoiding moves that leave it less room
  than its length (flood fill). Tests: a demo-length run over 12 seeds,
  never turning into a wall, heading for the food. No rule changed.
- Sound: `sounds.rs` (`sfx::fx`): turn, eat, crash, best, start,
  pause, resume, over; peaks 0.34 to 0.42.
- Music: `songs.rs` is a placeholder (`compose::demo::sheet`), wired
  with cues title, stage (hurry at top speed), and jingles start, clear
  (every 10th meal), best and over.
- Tests: `game/tests.rs` around one `screenshot_set` (11 screens x 2
  layouts); `game/tests/kit.rs` with the kit's art, screen, text,
  prompt, game over, target, mute, stand-out, colour-blind, greyscale,
  flash, effects and music checks, and the `evidence` writer.

## Coordinator rules

1. Greyscale pairs: `the_snake_reads_in_greyscale` keeps the body and
   its markings 1.5:1 off every garden tone and the board's white and
   blue walls, the lit band and each fruit off the garden (`cvd::grey`).
2. World-locked dither: nothing moving or shaken is dithered; the only
   dither is the crash flash over the fixed board rect.
3. `Burst { scale: 2 }`: not used.
4. Hue-shifted ramps: snake SLATE to LIME, apple MAROON to SALMON,
   pear RUST to SAND, plum PURPLE to ORCHID, stone DUSK to SILVER.

## Evidence

- Before (b4de425): 0 FAIL, 12 screens measured as pictures only
  (field colours 16 to 19, 0 off master); text, targets, sheets, flash
  strips, effects and music "not measured".
- After: 0 FAIL, nothing unmeasured. 44 screens (both layouts, keys and
  touch), field colours 11 to 18 (budget 32), 0 off master, 0 blends;
  smallest capital 15.2 CSS px; worst text contrast 4.93; smallest
  target 47.7 CSS px; art sheet `cast` 26 entries, 90 frames, all
  checks pass; crash strip 5 flashes in 120 steps, worst second 3
  (limit 3); 8 effects, peaks 0.34 to 0.42; music 6 tracks, peaks 0.20
  to 0.31, sheet, loops and memory pass.
- Colour-blind sheets: under deuteranopia the snake turns bright
  yellow and the apple and pear a darker olive; they stay apart by
  luminance (`cvd::check_pairs`) and by shape.


### Final, wave A2

`evidence.sh snake` on `wave-a2` (this game with the other three of
wave A2, their songs, and master at 5c17e16 with the pixel-craft
kit checks: one grid, grey pairs, hue report; CSS sizes now from
the whole-number display scale):

- 0 FAIL, nothing unmeasured; 44 screens, field colours 11 to 18,
  0 off master, 0 blends, one grid on every screen.
- Smallest capital 14.00 CSS px in both layouts; worst text
  contrast 4.93; smallest target 44.00 CSS px.
- Crash strip worst second 3 (limit 3); 8 effects, peaks 0.34 to
  0.42; 6 tracks, sheet, loops, mix and memory pass.
- Grey pairs (`palette::grey_pairs`, `cvd::check_grey_pairs`): 28
  measured, lowest 1.80:1 (snake on the wall's white).
- `check_one_grid` first failed in portrait: the thumb pad's
  arrows were 11 x 10 art drawn at 3x. They are redrawn on the one
  grid as 27 x 24 px art at scale 1 (generated from the same
  shape, lit top left).

## Kit gaps and ideas

- `measure::check_stand_out` takes a palette's mid as the body. The
  snake's scales are mostly their light step, so the kit test passes
  them body first; a body index (or an explicit body colour) in the
  check would say this without reordering.
- The crash flash spends the whole flash budget (worst second 3). A
  crash right after a restart cannot add one (the gate holds), but a
  second big event would need its own gate.

## For the integrator

- README (Snake entry): "A hand-drawn snake with bends, a tail and a
  face that opens for the fruit, blinks and smiles after a meal; apple,
  pear and plum in turn; juice, a gulp down the body, hit-stop, shake
  and a turn to stone on a crash; sound effects and music; an attract
  demo; arrow pad in portrait; reduced motion in the pause box (R)."
- Snake was listed as silent in `rustgame-critique-evidence`; it now
  has effects and music.
- `songs.rs` is a placeholder; take the music agent's file.
- The screenshots test saves `snake-<layout>-<screen>` for ready,
  playing, long, long-down, crash, stone, best, paused, over, won, demo.

## Human checks

1. On a phone at arm's length in portrait: does the snake read as one
   body and does its head and facing read at a glance, at speed?
2. Is the 12 px fruit easy to find on the dark garden in daylight, and
   do apple, pear and plum read as fruit?
3. A crash: do the hit-stop, shake, flash and turn to stone feel like
   one beat, and is MOTION: LESS calm enough?
4. Portrait arrow pad: do the four buttons sit under the thumbs, and
   does a missed tap between them feel bad?

(this plan was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
