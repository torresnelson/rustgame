# Bricks craft pass

Keep the rules; raise art, juice, HUD, text, touch, sound, music wiring
and evidence to the collection kit (`plans/claude/collection-kit.md`,
table 3.3). One core addition, no rule change: an autopilot for the
attract demo.

Style sentence (the reference for every asset): a wall of glazed tiles
in a brass workshop at night; rounded tiles in hue-shifted enamels with
a glaze streak and a white spark, iron straps that count a tough tile's
hits and crack as it is hit, square cast-iron blocks with rivets, a
brass sled with copper bumpers and a flickering firebox, and a white-hot
bead of a ball in a black keyline.

## Gaps found (before)

- observed (audit): silent, so no mute button either.
- observed: every brick one flat bevelled tile in a row colour (flat
  ramps: BROWN GOLD CREAM, FOREST GREEN LIME, PURPLE MAGENTA ORCHID),
  two-hit and three-hit bricks one shape (a raised panel, studs for
  three), no crack as they wore down.
- observed: a 64 x 8 paddle and a 6 x 6 ball with a screen-fixed
  dithered glow (dither that crawls as the ball moves); a break was a
  white flash and six flat rectangles, no pop-up.
- observed: the landscape side panel held four stat boxes and six help
  lines at scale 1 (capitals under 8 CSS px on a phone), then 180 px of
  black above the pause button.
- observed: no attract demo, no reduced motion, no tap guard, no
  `evidence` test; prompts said SPACE on touch screens.
- Originality: the old steel brick with a white glint crossing it now
  and then, and a silver capsule paddle with coloured end lamps, are
  both close to one famous brick-breaker's look. Both are gone: the
  unbreakable block is dull cast iron with rivets and a barred plate,
  the paddle a brass sled with copper bumpers, a firebox and exhaust
  jets. The names (tiles, straps, sled) are ours.

## What changed

- Art (`sprites.rs`, palettes in `palette.rs`), every actor in the kit's
  budgets and registered in `sprites::art()` (7 entries, 16 frames):
  - Glazed tiles, 36 x 14 (the hit box), two layers: a body in its
    row's enamel (bevel lit top left, a glaze streak) and a detail
    layer `[BLACK, GUNMETAL, WHITE]`: the glaze's white spark, iron
    straps that count the hits (one strap along it: two hits; strapped
    both ways: three) and black cracks as it is hit (one crack after
    the first hit, a second crack and a chipped corner after the
    second). The tile's full hits come from its level's text, so the
    crack state needs no rule change.
  - Enamel ramps shift hue (shadow cooler, light warmer):
    PURPLE RED SALMON, RUST COPPER GOLD, COPPER GOLD CREAM, TEAL GREEN
    LIME, INDIGO BLUE SKY, INDIGO LAVENDER ORCHID, SLATE TEAL MINT
    (replacing three flat ramps).
  - The cast-iron block that never breaks: square, a recessed barred
    plate and four rivets (no moving glint).
  - The sled, 64 x 12 (the 64 x 8 hit box and an undercarriage under
    it, top aligned so the contact line is true): a brass hull
    `[RUST, GOLD, CREAM]`, copper bumpers, a firebox window whose embers
    and exhaust jets flicker in two held poses, and a dented deck for
    4 steps after each bounce. Keyed in black over a solid black
    drop shadow.
  - The ball: an 8 x 8 white-hot bead round its 6 x 6 box
    `[LAVENDER, ICE, WHITE]`, keyed in black; its trail steps through
    three blues in whole pixels. The old screen-fixed dithered glow is
    gone (principle 4: no dither that crawls).
  - A break: the tile white for 2 steps, its shattered pose (five lit
    pieces) for 4, then 6 shards (three shapes, two tumble poses)
    flying out under gravity and stepping down their enamel; a tough
    tile's hit flashes white for 3 steps and chips 2 shards.
- Juice (all honouring `Motion`): `+10` pop-ups rising from each tile
  hit (`Popups::draw_offset`); brass `Sparks` off the sled; a lost ball
  fizzles (`SizedBlast` small, cold tones), freezes the field 8 steps
  and shakes it 2 px for 12 (the frame, HUD and panel hold still,
  `check_still`); a cleared wall freezes 6 steps under a gated flash
  (white, then cream and gold dithered over the fixed field rect).
- Sound (`sounds.rs`, `sfx::fx`): wall, paddle, brick, break, iron,
  launch, lose, clear, best, start, pause, resume, over; peaks 0.28 to
  0.42, all pass `check_effects`. A mute button in both layouts (M on
  keys), SOUND OFF on the field when muted. The demo is silent.
- Music: `songs.rs` is the placeholder (`compose::demo::sheet()`),
  wired with `GameMusic`: title on the ready screen and in the demo,
  stage while playing, hurry with `HURRY_LEFT` (4) tiles left, silence
  on game over; jingles start, clear, over and best (NEW BEST banner
  the first time a game passes the saved best). Effects named like a
  jingle are replaced by it; break, lose and clear duck the music.
- Screens and HUD: `title_card` (logo, tagline, a four-line legend of
  the tiles, the start prompt, the best); `game_over` (score, best,
  NEW BEST, restart line); the pause box with MOTION (also R) and END
  GAME; `Prompt` words per input, the launch hint too (TAP, CLICK or
  SPACE TO LAUNCH, blinking with `blink_on`); `TapGuard` on screen
  changes; `stat_box` and `life_box` (sled icons). Landscape: a LEFT
  box (tiles still standing), help at scale 2 in the input's words,
  sound and pause buttons 58 px tall (44+ CSS px). Portrait: score,
  level, lives, sound and pause on top.
- Attract demo: after `ATTRACT_IDLE` on the ready screen the sled plays
  through `bricks_core::autopilot`, moved no faster than the keys move
  it, serving after 40 steps; any key or tap ends it and is swallowed.
- Core (`crates/bricks-core`): `autopilot` and `landing_x`, with
  tests; no rule changed.
- Tests: `game/tests.rs` around one `screenshot_set` (10 screens x 2
  layouts: ready, serve, playing, cracked, busy, lost, cleared-banner,
  paused, demo, over); `game/tests/kit.rs` with the art, screen (hard,
  master, one grid, colour budget), text, prompt, game over, target,
  mute, stand-out, colour-blind, grey pair, still-HUD, flash, effect
  and music checks and the `evidence` writer.

## Principles checked

1. One grid: every screen passes `check_one_grid(.., 1)`; no `Burst`,
   the fizzle is `SizedBlast` small, all art at scale 1.
2. Fixed step: unchanged (`clock::steps_due`).
3. Hue-shifted ramps: the hue report lists 0 flat ramps (before: the
   gold, green and violet rows only darkened); grey pairs below.
4. One light: every tile, the sled and the ball lit top left on the 4x
   sheet; no dither on anything that moves (the ball's glow is gone;
   the only dither is the clear flash over the fixed field).
5. UI holds still: `the_hud_holds_still_under_a_shake` in both
   layouts.
6. Motion in whole pixels: shards and trail at whole pixels, palette
   steps instead of fades, held poses (firebox 8 steps, dent 4).
7. Drafted art: bevels, cut lines and trim were drafted by a script
   on the grid, then hand-corrected over three preview rounds (the
   two-strap tough tile read as three small tiles at 1x and became a
   cross; the single strap turned horizontal; straps moved from the
   enamel's dark to gunmetal).
8. Numbers: before and after evidence below.

## Evidence

- Before (7bfba9a, `evidence.sh bricks`): 0 FAIL, but 14 screens
  measured as pictures only (field colours 24 to 26): no text record,
  no buttons, no sheet, strips, effects or music; grey pairs not
  measured; silent.
- After: 0 FAIL, 0 NOTE, nothing unmeasured. 40 screens (keys and
  touch, both layouts), field colours 17 to 28 (budget 32), 0 off
  master, 0 blends, one grid on every screen; smallest capital 10.92
  CSS px (landscape) and 14.00 (portrait); worst text contrast 4.93;
  smallest target 44.00 CSS px (portrait), 45.24 (landscape); art
  sheet `cast` all checks pass; loss strip 4 flashes in 120 steps,
  worst second 3 (limit 3); 13 effects, peaks 0.28 to 0.42; music 6
  tracks (placeholder), sheet, loops and memory pass; 23 grey pairs,
  lowest 1.73:1 (the ball against the gold tile and the sled).
- Side by side (before left, after right) in the session scratch:
  `craft-bricks/side/{landscape,portrait}-{ready,playing,busy,over}.png`.

## Kit gaps

- `juice::check_still` has no game caller before this one; a helper
  that draws a screen with and without a shake at a step whose offset
  is not zero would save each game the same ten lines.
- `measure::check_stand_out` is for threats; a brick-breaker's targets
  (tiles) have no keyline and are not checked against the wall. The
  grey pairs cover the ball against them instead.
- `evidence.sh` finds the repo root with `git rev-parse`, so it cannot
  run on a `git archive` copy of an old commit (the before run here
  needed a patched copy of the script).

## For the integrator

- README (Bricks entry): "Glazed tiles that crack as they wear down,
  iron straps that count their hits, a brass sled and a white-hot
  ball; shards, points and sparks; sound effects and music; an attract
  demo; mute and reduced motion (pause box, R)."
- xtask Bricks keys: add M (sound) and R (reduced motion).
- `rustgame-critique-evidence` lists Bricks as silent; it has effects
  and music now.
- `songs.rs` is a placeholder; take the music agent's file.
- The screenshots test saves `bricks-<layout>-<screen>` for ready,
  serve, playing, cracked, busy, lost, cleared-banner, paused, demo,
  over; `web/shots.sh` could take `landscape-busy portrait-cracked
  landscape-ready`.

## Human checks

1. On a phone at arm's length: do a strapped tile (two hits) and a
   cross-strapped tile (three) read as one tile each, not as two or
   three small ones, and do the cracks read as damage?
2. Does the 8 px ball stay easy to follow at top speed over the gold
   and green rows in daylight?
3. A lost ball: do the fizzle, freeze, shake and BALL LOST banner feel
   like one beat, and is MOTION: LESS calm enough?

(this plan was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
