# Pixel craft principles: audit and gaps

## Request

The user asked (2026-12-12) that eight pixel craft principles guide all
future work in this repo: one grid, crisp scaling and a fixed step, one
hue-shifted palette read by value, one light with clean clusters and
world-locked dither, depth by layers with a still UI, motion in whole
pixels, drafted art put on the grid, and rules as numbers with looking
and measuring. They are now repo rules in the `rustgame-pixel-art`
skill ("Pixel craft principles"), and the critique workflow in
`rustgame-critique-evidence` gains three steps (section 4a: greyscale
player versus hazard, 1x and zoomed crops of the busiest area, a
fresh-eyes review).

This file is the audit of the collection at `b4de425` against them,
and the gaps ranked by what a player sees. No code changed. Each item
is labelled **observed** (measured or seen in a screenshot) or
**inferred** (worked out from code). Owners: **kit**
(`crates/sandbox-ui/src/pixel`, `juice`, the kit checks), **frontend**
(the display, web page and desktop window), **craft pass** (a game's
own art and drawing code, done in its craft pass).

## How it was measured

- Code read: `crates/sandbox-ui/src/{display.rs,web_display.rs,clock.rs,juice.rs}`,
  `pixel/{paint.rs,cvd.rs,blast.rs,blast/sized.rs}`, `crates/touch` (`fit_box`),
  `web/game.html`, every game's `main.rs` (timing), `game/draw*.rs`
  (scales, dither, shake) and `palette*.rs`.
- Scripts in the session scratchpad: the display factor for each game
  canvas on common viewports (`scale_table.py`), the hue shift of all
  505 three-colour sub-palettes built from master names (`ramps.py`),
  the greyscale ratio of each kit game's player-versus-hazard pairs
  (`grey_pairs.py`).
- `evidence.sh` for Skyfire, Swarm and Flap (the pilot wave), with
  greyscale screens, 1x and 4x crops and the fractional phone scale
  made from its PPMs with ImageMagick.

What `evidence.sh` said at `b4de425`:

- **Swarm:** no FAIL line; every screen master only, no blends, scale 1.
- **Skyfire:** no FAIL line on the retro screens (`portrait-boss` 39
  colours, `portrait-playing` 25, none off the master, no blends). All
  836 FAIL lines are the `hibit-*` screens' off-master ramp colours,
  expected while hi-bit exists (finding 8).
- **Flap:** no FAIL line; master only, no blends, scale 1.

A 4x crop of Skyfire's busiest boss screen (96 x 96 px round the
pickups, darts and pellets) shows clean scale-1 sprites with keylines;
the only 2 x 2 blocks on the field are the score pop-up text ("15",
scale 2, allowed for text) and the deck shadow's checker.

A nearest resize to the browser's real factors gives, per art-pixel
column (`widths.py`, the same mapping as `drawImage` with smoothing
off): Swarm 336 -> 1170 device px, 52 % of columns 3 px and 48 % 4 px;
Skyfire and Flap 256 -> 1170, 43 % 4 px and 57 % 5 px; Skyfire 560 ->
1800, 79 % 3 px and 21 % 4 px.

## Findings, ranked by player impact

### 1. Every game is shown at a fractional scale (principle 2)

Observed (code and numbers): both displays fit the canvas with
`touch::fit_box`, the largest factor that fits, nearest-neighbour
(`ImageSampler::nearest` on the desktop; `image-rendering: pixelated`
and `set_image_smoothing_enabled(false)` in the browser). The web path
rounds the box to whole device pixels (`display::shown_box`) but not
the factor; the desktop sprite's `custom_size` is the raw fit. The
factor is fractional on almost every real screen:

| Game, canvas | Viewport | Factor | One art pixel is |
| --- | --- | --- | --- |
| Skyfire 256 x 504 | phone 390 x 844, DPR 3 | 4.57 | 4 or 5 device px |
| Skyfire 256 x 504 | phone 390 x 844, DPR 2 | 3.05 | 3 or 4 device px |
| Skyfire 560 x 336 | desktop 1920 x 1080 | 3.21 | 3 or 4 px |
| Skyfire 560 x 336 | desktop 1280 x 720 | 2.14 | 2 or 3 px |
| Swarm 336 x 600 | phone 390 x 844, DPR 3 | 3.48 | 3 or 4 device px |
| Swarm 720 x 430 | desktop 1920 x 1080 | 2.51 | 2 or 3 px |
| Swarm 720 x 430 | desktop 1280 x 720 | 1.67 | 1 or 2 px |
| Flap 256 x 400 | phone 390 x 844, DPR 3 | 4.57 | 4 or 5 device px |
| Flap 640 x 360 | desktop 1920 x 1080 | 3.00 | 3 px (whole) |

So on a phone 57 % of art-pixel columns are 5 device px and 43 % are 4
(Skyfire, Flap), or 48 % are 4 and 52 % are 3 (Swarm): 1 px lines
read as 4 or 5 px, a keyline thickens and thins as a sprite moves
across the screen, and a dither checker beats into stripes. On a
1280 x 720 desktop Swarm's pixels are 1 or 2 px wide, a 100 % error.
When the window is not a multiple nothing special happens: the factor
is simply fractional, with black bars only on the long side.

- **Fix:** whole-number scale with a sharp finish. Draw the frame at
  the largest whole factor k that fits (nearest), then, when k would
  waste much of the screen (on the phone, x4 uses 70 % of the screen
  for Skyfire against 91 % at 4.57), scale by k + 1 nearest and
  down to the fit box with smoothing on (the sharp-bilinear trick:
  only a 1 px seam per art pixel blends). A setting or a threshold
  picks between "whole with bars" and "sharp" per screen; the touch
  and pointer mapping keeps using the shown box. Desktop: snap the
  sprite's size to k x canvas and its position to whole pixels.
- **Owner:** frontend (`display.rs`, `web_display.rs`; the
  `the_shown_box_is_on_whole_pixels_inside_the_page` test grows a
  whole-factor case).
- **Status:** done (`plans/claude/display-whole-scale.md`). A
  threshold picks the mode: whole k x with bars when that keeps at
  least `WHOLE_SHARE` 0.83 of the fitted area, sharp bilinear at
  k + 1 otherwise, on both displays and in the pointer mapping;
  `touch::phone::css_per_px` measures the same shown scale.

### 2. Player and hazard collide in greyscale in Flap and Arena (principle 3)

Observed (palette, measured): `cvd::check_pairs` passes a pair when it
is 1.5:1 apart in luminance **or** 40 apart in hue, so pairs that only
differ in hue pass the kit. In plain greyscale:

| Game | Player body | Hazard body | Grey ratio |
| --- | --- | --- | --- |
| Flap | bat LAVENDER | stone column BROWN | **1.13:1** |
| Arena | robot SILVER | turret pellet rim ORCHID | **1.22:1** (the pellet's WHITE core still reads) |
| Arena | robot SILVER | blob LAVENDER | 1.73:1 |
| Rocks | ship SKY | large rock BROWN | 1.74:1 |
| Swarm | sprayer ICE | wasp BROWN, beetle COPPER | 2.68:1, 2.58:1 |

Observed in Flap's greyscale playing screen
(`flap-keys-portrait-playing`): the bat is a small mid-grey shape the
same grey as the column bricks, and the moon behind it is the
brightest thing on the field, brighter than the bat (principle 5 too).
Flap's bat is the player and the columns are what kills it, so in a
greyscale screenshot, on a dim phone or for a player who reads by
value, the two are told apart only by their keylines and shapes.
Skyfire's and Swarm's greyscale screens keep the player and the
enemy bullets apart (white cores, BLACK keylines); Swarm's case is in
finding 5b.

- **Fix:** a kit check `cvd::check_grey_pairs` (or `check_pairs_luminance`
  with the player against each hazard's body, required in every kit
  test), and per game a value move: Flap's bat or columns one step
  apart in value (a darker column body or a lighter bat mid), Arena's
  pellet rim off the robot's value.
- **Owner:** kit (the check), craft pass (Flap, Arena).

### 3. Dither is fixed to the screen, so it crawls on moving things (principles 3 and 4)

Inferred (code): `paint::dither` anchors its 2 x 2 pattern to the clip
`area`'s top-left (`Dither::covers(x - area.x, y - area.y)`), never to
the thing being dithered. Wherever a dithered thing moves while the
area stays, the checker's parity flips each pixel it moves, so the
pattern swims over it:

- Skyfire's deck shadows (`retro8/deck.rs`, strips scrolling with the
  deck at 0.5 px a step) and every ship and enemy shadow
  (`retro8/field.rs`, "a BLACK checker fixed to the field"): the
  shadow boils as the actor moves. The sky bands and the bomb flash
  do not move, so they are fine; the shaken field moves its area with
  it, so the shake is fine.
- Flap's hills (`draw_hills`, a dithered rim on hills scrolled by
  `scroll`) crawl as they scroll; its columns already lay their
  courses from the ground so they do not crawl.
- Arena's pillar shadows: dithered against the unshaken floor `area`
  while the shake moves the pillars by `view.origin`, so in a shake
  the shadows flicker against their pillars. Hoops shifts its view a
  pixel each step on a dunk and dithers against the still area too.
  (Rocks' nebula is drawn before the shake and holds still: fine.)
- The kit's screen flash (`juice::screen_flash`) dithers the whole
  area; it covers the screen and does not move, so screen-locked is
  right there.

- **Fix:** `dither_at(canvas, rect, level, colour, anchor, area)` in
  `paint`: the pattern counted from an anchor the caller moves with the
  thing (a deck row's world y, an actor's top-left, the shaken
  origin); `dither` stays for screen-fixed fills. Then each game
  passes its world anchor.
- **Owner:** kit (the tool and a test that a scrolled rect keeps its
  pattern), craft pass (Skyfire decks and shadows, Flap, Arena, Rocks,
  Hoops).

### 4. Old 16 px blasts drawn at scale 2 beside scale 1 art (principle 1)

Observed (code): six games still draw the old `BLAST` through
`Burst { scale: 2, .. }`, so their explosions are made of 2 x 2 blocks
beside 1 px sprites: Defend (impacts), Lander (the wreck), Pong
(goals), Garden (pops), Trails and Tanks. Hoops draws its title
players at `scale: 2` and Blast its title lantern at `Look::scaled(2)`
(title art, alone on the screen: allowed). Crates, Four in a row and
the other grid games draw everything at one `ART` scale of 2, which is
one grid (the text at scale 1 there is finer than the art, allowed for
text). The kit's sized blasts (`draw_sized`, S 16, M 24, L 32) draw at
scale 1 and are used by the pilot games and Skyfire.

- **Fix:** move the six games to `blast::draw_sized` in their craft
  passes; then the old `Burst::scale` can be limited to 1 (or its
  doc says "title art only").
- **Owner:** craft pass (Defend, Lander, Pong, Garden, Trails, Tanks);
  kit for the `Burst` doc or limit.

### 5. Many ramps only darken (principle 3)

Observed (palette, measured): of the 416 coloured sub-palettes in the
games' `palette*.rs`, 121 (29 %) move less than 8 degrees of hue from
dark to light. The master itself has flat families: FOREST, GREEN,
LEAF (118 to 120 degrees), PURPLE, MAGENTA, ORCHID (300 to 306), BROWN,
GOLD, CREAM (40 to 45), and four pure greys; only the blues (NAVY 240
-> ICE 196) and reds (MAROON 349 -> SALMON 12) shift. Every game has
some: Swarm 9 of 19 coloured, Garden 7 of 16, Trails 5 of 5, Tetris 2
of 2; Skyfire 17 of 98.

- **Fix:** no new master colours by default (43 is the cap and the
  checks pin it). A craft pass picks shifted neighbours already in the
  master (FOREST -> GREEN -> LIME for foliage, UMBER -> COPPER -> GOLD
  -> CREAM for gold, INDIGO -> MAGENTA -> ORCHID for magenta). If the
  greens and golds still read muddy, propose one or two master changes
  (a cooler dark green, a warmer light gold) as a user decision. A kit
  report (not a failing check) lists each sub-palette's hue steps.
- **Owner:** kit (the report), craft pass (each game).

### 5b. Swarm's moon is as bright as the swarm (principle 5)

Observed (greyscale screen `swarm-portrait-touch-playing`, palette):
the moon behind the formation (MOON `[GUNMETAL, DIM, GREY]`, body DIM
luminance 0.196, light GREY 0.202) is brighter in greyscale than the
mites (RED 0.172) and about level with the beetles (COPPER 0.242); in
the grey screen it is the second brightest shape on the field after
the hedges. The kit check passes (the bugs' BLACK keyline gives 3:1 on
it), but the backdrop's one big shape competes with the play layer
instead of sitting under it.

- **Fix:** a darker moon ramp (NIGHT, STAR_FAR, DIM) or a smaller
  disc, keeping the keyline rule.
- **Owner:** craft pass (Swarm).

### 6. Skyfire's chain gauge and drag hint shake with the field (principle 5)

Inferred (code): Skyfire's `draw_field` shakes by redrawing the field
with `layout.shifted(dx, dy)`, and draws the chain gauge
(`draw_field_gauge`, a HUD bar along the field's bottom rows) and the
drag hint text with the shaken layout; the live banner already uses
the still one. The kit games (Flap, Swarm, Rocks, Arena) shake only
the field's contents through `View::origin` and keep the HUD still.

- **Fix:** draw the gauge and the hint from the still layout, like the
  banner.
- **Owner:** craft pass (Skyfire).

### 7. Whole-pixel motion steps unevenly at slow speeds and fractional scale (principles 2 and 6)

Inferred (code and numbers): the simulation is fixed at 60 steps a
second (`clock::steps_due`, `MAX_STEPS_PER_FRAME` 4; tested at 60,
120 and 30 Hz in `clock.rs`), and the turn games run on the
millisecond clock, so game speed holds at 60 and 120 Hz. Every game
then draws at whole canvas pixels (one choice: whole-pixel motion, no
sub-pixel glide, which holds principle 6). Two side effects: at
144 Hz the steps land 0, 1, 0, 1, 1 frames apart (judder, no
interpolation), and slow layers (Skyfire's far stars at 0.08 px a
step move a pixel every 12 or 13 steps) step at an uneven beat; on a
fractional display (finding 1) each of those steps is 4 or 5 device
px.

- **Fix:** none for the step; finding 1's whole-number scale removes
  the uneven pixel sizes. Keep slow-layer speeds at simple fractions
  (1/8, 1/4, 1/2 px a step) in craft passes.
- **Owner:** frontend (through finding 1); craft pass (speeds).

### 8. The hi-bit look mixes pixel sizes by design (principle 1)

Inferred (code): with `SKYFIRE_LOOK=hibit` Skyfire draws at render
scale 2, where logical-API art (widgets, old sprites, text) covers
2 x 2 blocks beside fine art, and text at 1.5x. It is off by default
(the retro look draws at scale 1 and stands its 1.5x text in at scale 2,
`retro8::screens::mid_scale`) and is due to be removed
(`plans/claude/skyfire-retro8.md`, phase 3).

- **Fix:** remove hi-bit when the user signs off the retro look.
- **Owner:** craft pass (Skyfire).

### 9. Uniform black keylines, not selective outlines (principle 4)

Inferred (code): every threat on terrain draws with the blitter's
1 px BLACK keyline (`draw_keyed`, `Layers`), a deliberate readability
rule (threats 3:1 on every ground). The principle prefers lighter
outlines on the lit side. The keyline stays where it buys contrast;
a craft pass may add a lit rim inside the art (top and left edge one
step lighter) on large sprites.

- **Owner:** craft pass (large sprites and bosses only).

### 10. Flippers and the bat are rasterised at any angle (principles 4 and 6)

Inferred (code): Pinball's flippers and Pitch's bat are `fill_capsule`
and `fill_disc` drawn at the physics angle each frame (with sub-pixel
offsets like `x - 0.8`), so their edge steps change shape from frame
to frame and nobody chose them. They stay on the grid (no mixels), but
their jaggies are uneven and they shimmer while swinging.

- **Fix:** pre-drawn angle frames (a flipper at, say, 6 angles from
  rest to up; the bat's swing poses) picked by angle, as hand art.
- **Owner:** craft pass (Pinball, Pitch).

### Holds (no gap found)

- **No alpha fades, no runtime rotation (principle 6).** Observed:
  no game outside Skyfire calls a blend (`blend_fine`, `paint::add`,
  `paint::mix`, `draw_blend`); `check_hard` (scale 1, `blended() == 0`)
  passes on the four kit games and Skyfire's retro look. Pop-ups rise
  and vanish, sparks and blasts step through palette tones. No game
  uses `Rotations` (only the hi-bit module defines it). The runtime-
  angled shapes are geometry on the grid, not rotated sprites; they
  are finding 10.
- **Fixed step (principle 2).** Observed in code and its tests, above.
- **Master palette (principle 3).** `check_master` and `off_master`
  on the kit games and Skyfire; the master stays at 43.
- **Backdrops under the play layer (principle 5).** `check_stand_out`
  3:1 for every threat on every ground in the kit games;
  Skyfire's decks at or under WINE.

## New kit checks worth adding

1. **Uniform art-pixel size equal to the scale.** `Canvas` records each
   sprite draw's `Look::scale` (as it records text with
   `record_text`); `check_one_grid(&said_draws, allowed)` fails a field
   draw at a scale other than 1 (text, logos and title art exempt by
   kind). A screenshot measure backs it up: the share of 1 px wide
   colour runs inside 2 x 2 block clusters, reported by `evidence.sh`.
2. **Greyscale separation of hazards.** `cvd::check_grey_pairs(&pairs)`:
   the player's body against each hazard's body and core at least
   1.5:1 in plain luminance, required next to `check_pairs` in every
   `kit.rs`.
3. **World-locked dither.** With `paint::dither_at`, a test helper that
   draws a dithered thing at x and x + 1 (and y + 1) and checks the
   pattern moved with it; a lint-like test that game drawing code
   moving with `scroll` or `origin` calls `dither_at`.
4. **Whole display factor.** A `display` test that the shown box is a
   whole multiple of the canvas (or the sharp path is taken) for a
   table of real viewports, including 390 x 844 at DPR 2 and 3.
5. **Hue-shift report.** `evidence.sh` lists each sub-palette's hue
   steps and marks flat ones (under 8 degrees), as information, not a
   FAIL, until the user decides the master.
6. **Still UI under shake.** A kit test helper: draw a screen with and
   without a shake and check that pixels outside the field (and named
   HUD rects inside it) are identical.

## Order

1. Frontend: whole-number display scale (finding 1), with the display
   test (check 4). Done (`plans/claude/display-whole-scale.md`).
2. Kit: `dither_at`, `check_grey_pairs`, the draw-scale record (checks
   1 to 3, 6) and the hue report.
3. Craft passes, game by game: grey pairs (Flap, Arena first), world
   dither (Skyfire, Flap, Arena, Rocks, Hoops), sized blasts (six
   games), ramps, Skyfire's still gauge.

(this plan was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
