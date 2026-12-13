---
name: rustgame-pixel-art
description: Style guide and toolkit for the graphics of the rustgame games - the 8-bit home console look (master palette, sprites of three colours plus clear, tiles, starfields, explosions, banners, title logos, HUD panels, screen effects) drawn with `sandbox_ui::pixel`, Skyfire's elaborated retro 8-bit look (layered three-colour sprites, tile-built bosses, palette swaps and cycles, hand-drawn blast frames, banded skies, no blends) and its older hi-bit look (render scale 2, 15-bit ramps, blends), and the headless screenshot tool to look at the result. Use whenever you restyle a game, draw or change sprites, art, tiles, backgrounds, effects, a title screen or HUD, pick colours, or the user mentions graphics, look, style, retro, 8-bit, pixel art or screenshots in rustgame.
---

# Pixel art in rustgame

Every game draws each frame on a CPU `Canvas` (see `sandbox_ui::canvas`)
that is shown scaled with hard pixel edges. The target is the look of a
good 8-bit home console cartridge: a small fixed palette, sprites of three
colours plus clear, chunky readable shapes, light from the top left, crisp
HUD boxes. Skyfire (`games/skyfire`) is the worked example and the quality
bar: read its `game/draw.rs`, `sprites.rs`, `palette.rs` and `backdrop.rs`
before restyling anything.

Skyfire draws the most elaborate version of these rules: "Skyfire:
retro 8-bit, elaborated" below (render scale 1, master colours only,
sprites stacked from up to two three-colour layers). Its older hi-bit
look ("Hi-bit" below) still draws with `SKYFIRE_LOOK=hibit` until the
user signs the retro look off; then it goes (`plans/claude/skyfire-retro8.md`,
phase 3). Every other game keeps the plain rules of this page.

## Pixel craft principles

The user's rules for every piece of work in this repo (2026-12-12).
Each is checkable; "gap" marks a rule with no automatic check yet. The
audit against them and the ranked gaps are in
`plans/claude/pixel-principles.md`.

1. **One grid.** One art-pixel size on a screen: the canvas pixel
   (render scale 1). Sprites, tiles, blasts, sparks and shadows draw at
   `Look::PLAIN` (scale 1); scale 2 and up is for text, logos and title
   art only, in whole multiples, never 1.5x. Use `blast::draw_sized`
   (S 16, M 24, L 32 px, drawn at scale 1), not `Burst { scale: 2 }`.
   Hi-bit (render scale 2) is the one exception until it is removed.
   Check: `check_hard`, and `measure::check_one_grid(&canvas, 1)` on
   every screen drawn with `canvas.record_text(true)` (the draw record
   keeps each sprite, actor and blast with its art pixel size,
   `Canvas::drawn`; text is exempt at any whole scale; a game drawn at
   one art scale of 2 passes `2`). The old `BLAST` is drawn in 2 x 2
   blocks, so any `Burst` beside scale-1 art fails it.
2. **Crisp scaling, fixed step.** The display (`display::shown`, both
   desktop and browser) enlarges by the largest whole factor k of
   **device** pixels that fits, nearest-neighbour, centred with bars,
   so every art pixel is k device px. When that box would keep less
   than `display::WHOLE_SHARE` (0.83) of the fitted area, it fills the
   fitted box by sharp bilinear instead: nearest up to k + 1, then
   smoothed down, so only a 1 px seam per art pixel blends (Skyfire and
   Flap upright on a DPR 3 phone; most 640 x 360 and 560 x 336 canvases
   on desktops are whole). Pointers map through the same box. Check:
   `display` tests on a table of real phones and desktops
   (`real_screens_get_their_scaling_on_whole_device_pixels`). Judge art
   at 1x and whole zooms (the sheets' 4x). Simulation runs fixed
   steps: `clock::steps_due` (60 a second, the same speed at 60, 120
   and 144 Hz) or the millisecond clock for turn games; never move
   anything by the frame's `delta`.
3. **One palette, hue-shifted ramps, value first.** Master colours only
   (`check_master`, `off_master`, `check_colour_budget`); a computed
   colour snaps with `palette::nearest`. A sub-palette `[dark, mid,
   light]` should shift hue (cooler and toward blue or purple in the
   dark, warmer toward yellow in the light, about 15 to 30 degrees a
   step), not only darken: FOREST GREEN LEAF, PURPLE MAGENTA ORCHID and
   BROWN GOLD CREAM are flat ramps. The player and every hazard are at
   least 1.5:1 apart in plain greyscale: `cvd::check_grey_pairs`
   (`GREY_APART` 1.5, WCAG luminance) on the player against each
   hazard's body and core and each ground, next to `cvd::check_pairs`,
   which alone passes pairs on hue. `evidence.sh` notes each flat ramp
   (`measure::flat_ramps`, every hue step under `HUE_FLAT` 8 degrees)
   as a `- NOTE`, not a FAIL. Variants, flashes and moods are palette swaps (`flash`,
   `Layers::draw_swapped`, `draw_white`) and 3-step palette cycles,
   not new art.
4. **One light, clean clusters, world-locked dither.** Light from the
   top left, flat patches, clusters not lone pixels; no pillow
   shading, banding, uneven jaggies or strays (look at the 4x sheet).
   Keylines are selective: the blitter's BLACK keyline (`draw_keyed`,
   `Layers`) where art meets a busy ground, a lighter rim on the lit
   side in the art. Dither (`paint::Dither`, 2 x 2, two colours) is
   anchored to what it belongs to, so it moves with a scrolling deck,
   a shaken field or a moving shadow and never crawls:
   `paint::dither_at(.., anchor, area)` counts the pattern from an
   anchor that moves with the thing (an actor's top-left, a deck row's
   screen position, the shaken origin); `dither` stays screen-fixed
   (the clip area's corner) for skies and screen flashes. No translucent circle as light:
   blends are off outside hi-bit (`check_hard`).
5. **Depth by layers; UI holds still.** Backdrops darker, calmer and
   lower in contrast than the play layer (`check_stand_out` 3:1 for
   every threat on every ground; Skyfire's decks at or under WINE);
   far layers slower (`Starfield` layers); nothing in front covers a
   threat or the player; `juice::Shake` moves the field only, and HUD,
   gauges, hints and banners draw from the still layout. Check:
   `juice::check_still(&still, &shaken, field, &hud)` on one screen drawn
   without and with a shake (outside the field and every named HUD rect
   on it the same).
6. **Motion in whole pixels, frame by frame.** Positions round to whole
   canvas pixels; animation is held frames (`frame(steps, hold,
   count)`, `beat`), key poses held, hand-drawn blast frames; particles
   step down palette colours, never fade through alpha; no runtime
   rotation or scaling of sprite bodies (flips and 90 degree turns are
   fine; `Rotations` is hi-bit only). Check: `check_frames`,
   `check_hard`, the frame strips from `evidence.sh`.
7. **Drafted art on the grid.** A script may draft (mirror, block in,
   reduce a reference), never finish: one colour per cell (the most
   common, not the average), master colours, hard transparency, then
   hand-correct every sprite on a `sheet` (1x, 4x, every ground).
   Keep one style sentence and the first approved asset as the
   reference for the rest of the set.
8. **Numbers, then look.** Every brief states its rules as numbers
   (sizes, budgets, ratios, steps). Prove each change with
   `evidence.sh <game>` before and after, plus the pixel craft steps of
   `rustgame-critique-evidence`: a greyscale player-versus-hazard check,
   1x and zoomed crops of the busiest area, and a fresh-eyes review by
   an agent that has not seen the game. The first working version is a
   blockout; polish rounds follow.

## The toolkit: `sandbox_ui::pixel`

| Module | What it gives you |
| --- | --- |
| `palette` | the master palette (named `Rgb` constants, `MASTER`, `is_master`), `Palette = [Rgb; 3]`, `flash(p)` for hits, `solid(c)` for shadows, `contrast(a, b)` (WCAG ratio) |
| `sprite` | `Sprite::new(&ROWS)`, `.draw`, `.draw_as(.., Look { flip_x, flip_y, scale }, ..)`, `.draw_centered`, `.draw_keyed` (1 px keyline), `.outline` (a rim of any reach), `.size`, `.check`, `.letters`; `frame(steps, hold, count)`; `color_of`; `Layers` of `SpriteLayer`s (a stack of `.abc` sprites drawn as one actor: one keyline round the union, `.draw_keyed`, `.draw_flashed`, `.draw_white` (a solid white silhouette: the strong hit flash, since `.draw_flashed` barely lifts a dark sprite), `.draw_swapped` per layer, `.colors`, `.check`) |
| `paint` | `fill` and `clip` (always to an area), `ring`, `sphere` (lit ball or planet), `Dither` + `dither` (screen-fixed) and `dither_at` (anchored to the thing, world-locked), `gradient`, `hash` (steady placement), `overlaps` |
| `stars` | `Starfield { width, height, layers, drift }` with `Layer`s; `.draw`, `.draw_layer`, `.stars` |
| `blast` | `BLAST` (5 frames, 16 x 16, drawn in 2 x 2 blocks: `BLAST_BLOCK`), `Blast` colours (`FIRE`), `Burst { center, age, steps, scale, speed, seed }` (title art only; field effects use `draw_sized`), `.draw`, `.debris` |
| `banner` | `opening` (band opening from the middle), `plate` (lit band with shadow, optional hazard stripes), `hazard` |
| `text` | `Logo { rows, outline, shadow }` + `logo`, `outlined`, `drawable` |
| `shots` | `Shots::from_env(game)`, `.save(name, &canvas)`, `ppm`, `write_ppm` (PPMs at the canvas's fine size) |
| `ramp` | hi-bit only: `Ramp` (8 steps, dark to light, 15-bit), named ramps (`STEEL`, `GLASS`, `GOLD`, `ROSE`, `VIOLET`, `CRIMSON`, `TOXIC`, `TEAL`, `COPPER`, `PLATE`, `BRONZE`, `ORGAN`, tints `EMBER` `GILT` `CHROME` `THORN` `QUICK`, `FIRE`, `SMOKE`, `SKY`, `DECK`, `NEBULA`, `MIST`), `RAMPS`, `Inks`, `WHITE`, `q5` / `q15`, `is_ramp_step` |
| `fine` | hi-bit only: `RampSprite::new(&ROWS)` and generated `Frame`s, both `Art`: `.draw`, `.draw_keyed`, `.draw_blend`, `.keyline`, `.centred_at`, `.check`, `.symbols`; `fill` / `blend` on fine rects; `fine_area` |
| `rotate` | hi-bit only: `Rotations::new(&art, 16)` (RotSprite-style, made once at start-up), `.frame(i)`, `.toward((dx, dy))`; `rotate`, `scale2x` |

The collection kit (`plans/claude/collection-kit.md`) adds the checks
and evidence every game shares; see "Collection kit" below:

| Module | What it gives you |
| --- | --- |
| `registry` | `Budget::{FLAT, SMALL, LARGE}`, `Art::new(name, budget, frames)` / `Art::plain(name, &[&ROWS], palette)` / `.with_budget`, the `sandbox_ui::layers!` macro, `ART_MARGIN` (4), `check_layers`, `check_budgets`, `check_frames`, `check_master`, `check_colors`, `check_sizes`, `check_draws_inside`, `check_reserved` |
| `measure` | `colours`, `off_master`, `check_colour_budget` (`FIELD_COLOURS` 32 on `FIELD_SHARE` 0.9, `FIELD_MAX` 40), `check_hard` (scale 1, no blends), `check_one_grid(&canvas, grid)` (one art pixel size, from the draw record), `mean_luminance`, `flashes`, `worst_second` (`FLASH_LIMIT` 3), `stands_out`, `check_stand_out` (`GRAPHICS` 3.0), `TEXT` 4.5, `hue`, `hue_steps`, `flat_ramps` (`HUE_FLAT` 8 degrees: a report) |
| `cvd` | `grey`, `deutan`, `protan`, `tritan`, `preview`, `seen_lum`, `ratio`, `mapped`, `seen_lab`, `hue_apart`, `check_pairs` (apart by `CVD_APART` 1.5 in luminance or `CVD_HUE_APART` 40 in hue and chroma), `check_grey_pairs` (`GREY_APART` 1.5 in plain greyscale, hue not counted), `check_pairs_luminance` (the old luminance-only rule) |
| `sheet` | `sheet(&[Art], grounds)` (1x, 4x, keyed on each ground), `strip(frames, rect, cols)`; `Shots::save_sheet` writes it with `-grey`, `-deutan`, `-protan`, `-tritan` copies |
| `evidence` | `Evidence::{from_env, grid, screen, sheet, strip, strip_canvases, effects, music, check, note, hue_notes, finish}` and `Frame { field, buttons }`: the per-game report `evidence.sh` runs (`screen` adds `check_one_grid`; `sheet` feeds the hue shift notes) |
| `beat` | `frame` offset by the actor's x (formation idles out of step) |

`sandbox_ui::widgets` stays the place for boxes, buttons and plain text
(`draw_box`, `draw_button`, `label`, `centered`, `title`, `draw_tile`,
`fill_disc`); its colours are master colours: `title`'s drop shadow is
the master colour nearest its text's 70 % shade
(`palette::nearest`), and `draw_button` labels are at scale 2 whatever
the button's height. Keep game-specific art
(sprites, tile sets, sub-palettes, layouts) in the game crate: `palette.rs`
for its sub-palettes, `sprites.rs` for its art, `game/draw.rs` for drawing.
Rules crates (`crates/*-core`) never draw.

## Palette

- Use only master palette colours (`sandbox_ui::pixel::palette`). Need a
  new one? Add it there with a name and a role, never inline an `(r, g, b)`
  in a game. The landing page's `PALETTE` in `xtask` must also be master
  colours (an xtask test checks).
- Roles: backgrounds `BLACK`, `SPACE`, `DUSK`, `MIDNIGHT`, `NIGHT`; values
  `WHITE`; headings `GOLD`; help and inactive `DIM`; good news `GREEN`;
  danger `RED`; frames `WHITE` outside, `BLUE` inside (`draw_box`).
- Give the player cool colours (blues, silvers), enemies warm or toxic ones
  (reds, greens, teals), pickups gold with a white glint, so roles read at a
  glance. Each kind of thing keeps one sub-palette across the game.
- Name every sub-palette in the game's `palette.rs` as `[dark, mid, light]`.

## Sprites

- Rows of letters: `.` clear, `a` dark, `b` mid, `c` light. At most three
  colours plus clear per sprite; a part that needs more colours is a second
  sprite drawn on top (Skyfire's engine flame, gun ports, boss holes).
- Keep art in `const` arrays under `#[rustfmt::skip]`, one row per line, so
  the source reads as a picture. Frames of one sprite are the same size.
- Light comes from the top left: `c` on top and left edges, `a` on the
  bottom and right. A drop shadow falls down and right (`solid(BLACK)`,
  offset by a few pixels, drawn first).
- Outline dark (`a`) where the sprite meets a busy background, so it does
  not melt into it.
- Sizes (art pixels; draw `scale` 2 or 3 for chunky games on bigger
  canvases): bullets 2 to 6, pickups 8 to 12, small enemies 12 to 16, the
  player 16, big enemies 20 to 32, bosses 48 to 64. Tiles are 8 x 8 (or
  16 x 16 at scale 2). The sprite's size must match its hit box in the
  core crate; never change a hit box to fit the art.
- Animation: 2-frame idles (wings, lights, flames) held about 8 steps each
  (`frame(steps, 8, 2)`); offset each actor's beat (add its x) so a wave
  does not move in lock step. Explosions 4 to 6 frames (`BLAST` has 5).
- Hit flash: draw with `flash(palette)` for a few steps after a hit.

## Backgrounds, dithering and effects

- Backgrounds stay darker and less saturated than sprites; things you can
  touch are brighter than things you cannot.
- Terrain under the action (station decks, floors) is scenery: draw every
  threat, pickup and the player over it with a 1 px keyline
  (`Sprite::draw_keyed`, `BLACK`), and keep every terrain tone out of the
  dead band where neither the sprite's body nor the keyline reaches 3:1
  against it (`palette::contrast`; plates like `GUNMETAL` and `BRONZE`
  take the keyline, near-black ones take bright bodies). A test checks
  every threat on every terrain tone (Skyfire:
  `threats_stand_out_on_every_hull`).
- Dither only with `Dither` (ordered 2 x 2) anchored to the field, never
  random noise; use it for edges of soft things (nebulae, shadows,
  gradients between two bands, the terminator of a sphere). No more than
  two colours in a dithered area.
- Starfields: 2 or 3 layers, far ones slower, dimmer and more numerous,
  all slower than the playfield (Skyfire: 0.08, 0.18, 0.32 px per step;
  stations scroll at 0.5). Driven by distance (`travel`) or steps, never
  per-frame randomness: the same frame must always draw the same.
- Explosions: `FIRE.draw(canvas, Burst { .. }, area)`; scale 2 for big
  things; seed from the position so each one differs.
- Screen effects: a hit flash on the sprite; a screen flash (whole field
  one light colour for 1 or 2 steps, then fading through 2 steps of a
  mid colour) only for big events (bombs, a boss down); shake only if
  subtle (1 or 2 px, under 10 steps) and never for routine hits.
- Bullets and pickups must read on any background: enemy bullets round,
  pulsing and with a white or light core; the player's shots a different
  shape and colour from enemy bullets; pickups bob or pulse and carry a
  letter or symbol. Check them against the busiest screen shot.

## HUD, panels, titles, banners

- Panels and stat boxes use `widgets::draw_box` (black, white outer line,
  blue inner line, title cut into the top edge), values in `WHITE` at
  scale 2, labels at scale 1. `widgets::stat_box` draws its name with
  `widgets::hud_label`, which marks it as a label in the text record
  (`Said::label`): a label names a value and decides nothing, so
  `check_decision_text` passes it at scale 1 even when its word
  (`SCORE`, `BEST`) is a decision word on the game over panel. A
  game drawing its own stat boxes names them with `hud_label` too.
  Lives go in `widgets::life_box(canvas, rect, "LIVES", lives, icon)`:
  the stat box with a row of `Layers` icons where the value goes
  (`LIFE_GAP` 2 px apart), one icon and `X<n>` at scale 2 when they do
  not fit.
  Keep the HUD outside the field where the
  layout allows; on the field use `outlined` text.
- Title screens: a pixel logo (`logo` with `rows` graded light to dark
  from the top, a dark outline, a `BLACK` drop shadow), a one-line
  tagline, a blinking "TAP OR PRESS SPACE" (on two thirds of the time),
  the best score, and a short legend of what things do (sprite + one line,
  at most 4 lines). Everything fits both layouts. `widgets::title_screen`
  lays it out: the logo shrinks (down to scale 2) before a legend line
  is dropped, and lines go from the end. Over a busy backdrop (stars
  under letters fail text contrast) use `widgets::title_card`: the same
  screen on a `panel` fitted round it.
- Banners: `banner::opening` over about 8 steps, then `plate` in the
  stage's colours (hazard stripes for warnings), text with `widgets::title`
  once open. Keep them short (2 s) and out of the player's way (upper
  middle of the field).
- Pause and game over use a centred `draw_box` with a GOLD heading.

## Collection kit (every game's craft pass)

The user chose Skyfire's layered budgets for every game (2026-12-11,
`plans/claude/collection-kit.md`, Decided). A game opts in with plain
calls in one `games/<name>/src/game/tests/kit.rs` (`mod kit;` in
`game/tests.rs`); each check returns its misses as a `Vec<String>`, so
a test is one `assert!(misses.is_empty(), "{misses:#?}")`.

- **Register the art.** `sprites.rs` gets `pub fn art() -> Vec<Art<'static>>`
  (always name it `pixel::registry::Art`: `pixel::Art` is the hi-bit
  trait). Plain `.abc` sprites: `Art::plain("bat", &[&BAT_UP, &BAT_DOWN],
  palette::BAT)` (budget `FLAT`; `.with_budget(Budget::SMALL)` for more).
  Two-layer actors: a `const` of frames made with `layers!` or
  `SpriteLayer::new`, then `Art::new(name, Budget::LARGE, FRAMES)`.
  Budgets: `FLAT` 1 layer 3 colours (bullets, shots, icons, tiles),
  `SMALL` 2 layers 5 colours (pickups, small enemies, marks, effects),
  `LARGE` 2 layers 6 colours (the player, big enemies, boss parts);
  BLACK is not counted.
- **Art checks**: `check_layers`, `check_budgets`, `check_frames`,
  `check_master` (strictly `MASTER`, not `is_master`), `check_draws_inside`,
  and `check_colors` for every sub-palette colour.
- **Sizes** (decision 11): `check_sizes(&art, |name| hit_box(name),
  ART_MARGIN)`. Art may be up to 4 px larger than the core's hit box
  on each side, but the art's size minus the box's must be **even** on
  each axis (from 0 to 8), so the art sits centred by whole pixels: a
  10 px box takes 10, 12, 14, 16 or 18 px art, never 11 or 15. Hit
  boxes never change for art.
- **Reserved hues** (decision 2): a game with enemy bullets names its
  own set in `palette.rs` and calls `check_reserved(&art, &HUES, |a|
  a.name.starts_with("bullet"))`; there is no collection-wide set.
- **On screen**, over the `screenshot_set` (the screens the
  `screenshots` test saves, drawn once and reused): `check_hard` (render
  scale 1, no blends), `off_master` empty, `check_colour_budget(&fields,
  FIELD_COLOURS, FIELD_SHARE, FIELD_MAX)` (a game may pass its own
  budget), and `check_stand_out(&threats, &palette::GROUNDS, BLACK)`
  for every threat on every ground tone.
- **Colour blindness**: `cvd::check_pairs` on the pairs that must stay
  apart (player and enemy, pickup and hazard). A pair passes a map when
  the dichromat sees it 1.5:1 apart in luminance (`CVD_APART`) or 40
  apart in CIELAB's a*b* plane (`CVD_HUE_APART`, hue and chroma after
  Machado's simulation), so blue against gold passes under protanopia
  and red against green still misses under deuteranopia.
  `check_pairs_luminance` keeps the older luminance-only rule. The
  sheets' `-deutan`, `-protan` and `-tritan` copies are previews to
  look at, not proof.
- **Greyscale value** (required): `cvd::check_grey_pairs` on the
  player's body against each hazard's body and core and each ground it
  crosses, at least `GREY_APART` 1.5:1 in plain WCAG luminance.
  `check_pairs` passes a pair on hue alone; this one does not. Declare
  the set once as `palette::grey_pairs()` (with a doc saying why each
  pair is one the player must tell apart), check it in `kit.rs` and
  pass it to `Evidence::grey_pairs`, which prints each ratio and a
  `- FAIL` line under 1.5; a game that never calls it is listed under
  "Not measured" (Flap, Rocks, Swarm and Arena declare theirs).
- **One grid, world dither, still HUD**: `measure::check_one_grid(&canvas,
  1)` on every screen of the set (drawn with `record_text(true)`, which
  also records art); `paint::dither_at` for dither on anything that
  moves; `juice::check_still(&still, &shaken, field, &hud)` for a screen
  drawn without and with a shake, naming any HUD drawn on the field.
- **Flashes**: draw the biggest event's frames (`juice::FlashGate`
  gates screen flashes at `FLASH_GAP` 20 steps) and check
  `worst_second(&flashes(&lums)) <= FLASH_LIMIT` (3, WCAG 2.3.1).
- **Text and touch** (decisions 5 and 6): turn on
  `canvas.record_text(true)` before drawing a screen, then
  `widgets::check_text(canvas.said(), &canvas, touch::phone::CAP_FLOOR_CSS)`
  (font scale 1 or 2, capitals at least 8 CSS px on a 390 x 844 phone,
  on the canvas, no overlaps, contrast 4.5:1),
  `check_decision_text(said, &words)` (start, restart and choice lines
  at scale 2; HUD labels from `hud_label` pass), `check_prompts(said, input)` (no PRESS, KEY, ENTER,
  CLICK or SPACE on a touch screen; draw prompts with
  `widgets::Prompt::{start, restart, pause}(input)`), `check_game_over`
  on the game over screen (score, best and a restart line; draw it with
  `widgets::game_over`), and `touch::phone::check_targets(&buttons,
  size, TARGET_CSS)` for play controls (44 CSS px) or
  `TARGET_FLOOR_CSS` (24) for secondary ones, `check_mute` for the
  sound button.
- **The shared blink**: every blinking prompt, `NEW BEST` and the demo
  overlay use `widgets::blink_on(step)` (`BLINK_STEPS` 48, on for
  `BLINK_ON` 32: two thirds of the time, under 3 a second). Do not
  write a game's own blink.
- **Juice** (`sandbox_ui::juice`, drawing side, stepped by the game
  crate): `HitStop` (the larger of two, at most 8 steps), `Shake`
  (field only, never the HUD, at most 3 px and 16 steps), `FlashGate`
  and `screen_flash`, `Popups` (`draw_offset` adds the shaken field's
  origin, so pop-ups move with it), `Sparks` (`draw_offset` likewise,
  seeded from the field position so a jolt keeps the pattern), and
  `pixel::blast::draw_sized` (S 16, M 24, L 32 px; `SizedBlast {
  .. }.draw_offset(canvas, origin, area)` for a shaken field). Every effect takes `juice::Motion`, the
  reduced-motion switch saved per player.
- **Sheets and evidence**: an `evidence` test in `kit.rs` feeds the
  same screens, `sprites::art()`, a flash strip, `sounds()` and the
  music to one `pixel::evidence::Evidence` (writes only with
  `RUSTGAME_SHOTS` set). Run it with
  `.claude/skills/rustgame-critique-evidence/scripts/evidence.sh <name>`
  (inside the build lock): PNGs, contact sheets, `-grey`, `-deutan`,
  `-protan`, `-tritan` sheets, `<name>-evidence.csv`, a summary with a
  `- FAIL` line for each value past its threshold, and WAVs. Run it
  before and after a craft pass and attach both summaries.

## Skyfire: retro 8-bit, elaborated

The user's bar since 2026-12-10 (`plans/claude/skyfire-retro8.md`,
Decided; option A, "layered cartridge"). Everything above holds; this
section says where Skyfire goes further and how its art is organised.

- **Switch.** `game::Look` is draw-only (`Retro8`, the default, and
  `HiBit`). `Game::draw` sets the render scale from it, and every hook
  reads the look back with `retro8::on(canvas)` (scale 1). The core
  never learns of it. Tests force a look with `retro8::forced(look, ..)`
  or hold a `retro8::Forced` guard (`hibit_look()` in the hi-bit tests).
- **Families.** Art lives in seven families, each with its own sprite,
  palette, draw and test module: `sprites/retro8/`, `palette/retro8/`,
  `game/draw/retro8/`, `game/tests/retro8_<family>.rs` (field, cast,
  bosses, fx, scene with the backdrop and decks, marks, screens). Each
  exports `ALL: &[Entry]` (`name`, `Class`, frames of `SpriteLayer`
  stacks, and `twin`: the hi-bit rows it stands for) and an empty
  `DRAFTS`. A shared helper that meets hi-bit art finds its retro twin
  by its rows (`retro8::twin_at`), so a new entry with the right twin
  draws without a shared-file edit.
- **Layers and budgets** (`Class::budget`, BLACK not counted): bullets,
  shots, icons and tiles 1 layer of 3 colours; pickups, small enemies,
  marks and effects up to 2 layers, 5 colours; ship, big enemies, boss
  parts and hulls 2 layers, 6 colours. Draw an actor as one
  `pixel::Layers` (one BLACK keyline round the union, flips, `flash`
  and per-layer palette swaps together).
- **Colours.** Master only, checked strictly against `MASTER`
  (`is_master` would also take ramp steps); the master stays at 43
  (`master_stays_small`). MAGENTA, ORCHID, LAVENDER and INDIGO are the
  enemy bullets' alone (rule B4, `bullet_hues_are_reserved`).
- **Bosses** are whole 8 x 8 tiles in at most two tile sub-palettes
  (`bosses_are_tiles`); parts are two-layer sprites with rest, active
  and broken states plus opening frames; second forms, wrecks and
  champion tints are tile and palette swaps, never new hull art.
- **Motion.** Ship 5 bank poses x 2 flames; enemies 4-beat idles offset
  by x; blasts S 16, M 24, L 32 px of 6 to 8 hand-drawn frames with
  debris and sparks; smoke is dithered puffs; palette cycles loop in 3
  steps.
- **No blends** (`canvas.blended() == 0`, `retro8_draws_every_screen`)
  and no flicker. Shadows are a BLACK checker fixed to the field. The
  bomb's flash is white for 2 steps then dithered, and a bomb within
  `BOMB_FLASH_GAP` (20) steps of the last flash does not flash
  (`flashes_stay_under_three_a_second`, both looks).
- **Sky and decks.** Up to 4 flat bands per mood with 2 x 2 dithered
  seams; decks under enemies stay at or under WINE's luminance so
  threats keep 3:1 (`threats_stand_out_on_every_deck_tone`).
- **Text.** The 5 x 7 font at scale 1 or 2 only; the hi-bit 1.5x text
  stands in at scale 2 (`retro8::screens::mid_scale`).
- **Budgets on screen.** `field_colour_budget`: the plan's 32 colours
  on the field hold on at least 90 % of the screenshot set, and no
  screen goes over 40.
- **Sheets and strips.** `RUSTGAME_SHOTS=dir cargo test -p skyfire
  retro8_` writes each family's sheet (1x, 4x, greyscale, deuteranopia)
  and the frame strips; the `screenshots` test writes the retro set and,
  while it exists, the hi-bit one as `hibit-*`.

## Hi-bit (Skyfire's previous look, until it is removed)

Drawn only with `SKYFIRE_LOOK=hibit` now; its tests hold a
`hibit_look()` guard. The user chose this bar for Skyfire in 2026-12-08
(`plans/claude/ui/skyfire-hibit-look.md`, Decisions): twice the art density over the same 240 x 320 field, palette
ramps, hand-placed shading and the era's blend effects. The rest of this
page still holds for Skyfire where this section does not say otherwise
(light from the top left, roles by colour, keylines on threats, steady
seeded effects, originality, screenshots).

### Render scale

- `Canvas::with_scale(w, h, k)` / `set_scale(k)`: the canvas keeps its
  logical size (layouts, hit boxes, touch rects, text sizes, `get`,
  pointers) and holds k x k fine pixels per logical pixel. Skyfire's
  `Game::draw` sets `RENDER_SCALE` (2); other games stay at 1, where the
  buffer is byte for byte what it always was.
- Everything drawn through the logical API (`fill_rect`, `text`,
  `widgets`, `Sprite`, `paint`, `stars`, `blast`, `banner`) covers whole
  k x k blocks, so the old art looks the same, only scaled. New art uses
  the fine API: `canvas.fill_fine`, `blend_fine`, `get_fine`,
  `fine_size`, and `canvas.to_fine(world_pos)` for half-pixel placement.
- In `pixel::fine`, shape positions and sizes are fine pixels; the clip
  `area` is always logical (the field rect from the layout).
- World positions stay `f32` in the core; only drawing rounds them to
  fine pixels. The core never learns about k.

### Ramps and colours

- Colours come from the named ramps in `pixel::ramp` (8 steps, 15-bit,
  luminance rising strictly, hue shifted cool when dark and warm when
  light: `every_ramp_is_15_bit_and_rises`, `every_ramp_keeps_its_hue`).
  `palette::is_master` accepts ramp steps, so sub-palette tests still
  work. Need a ramp? Add it to `ramp.rs` with a role, never inline.
- Roles: STEEL and GLASS the player; GOLD pickups and FAN shots; ROSE
  (pellets) and VIOLET (orbs) **enemy bullets only** (steps 4 to 7 on
  nothing else); CRIMSON darts, TOXIC sweepers, TEAL gunships, COPPER
  layers and mines; PLATE, BRONZE and ORGAN bosses; EMBER, GILT, CHROME,
  THORN, QUICK champion tints (a ramp swap, not new art); FIRE and SMOKE
  explosions; SKY (steps 0 to 3) and DECK (steps 0 to 4) the backdrop;
  NEBULA and MIST translucent clouds only.
- Backdrop ceiling: no backdrop pixel above DECK step 4 or SKY step 3,
  except lights, which are square, at most 2 x 2 logical px, steady and
  never in bullet hues.

### Ramp sprites

- Rows of symbols, one fine pixel each, `const` under
  `#[rustfmt::skip]`: `.` clear, `0`-`7` steps of the first ramp,
  `a`-`h` of the second, `p`-`w` of the third, `W` 15-bit white. The
  sprite's ramps (`Inks`) are named in the game's `palette.rs`, as
  sub-palettes are today.
- Every pixel is a ramp step placed by hand. No shading at run time; a
  shader may help author art, never draw it.
- A fine-pixel sprite is twice its hit box in symbols: a 16 x 16 hit box
  is 32 x 32 symbols at k = 2. Size tests become "fine size = k x hit
  box"; hit boxes never change for art.
- The keyline is drawn by the blitter (`draw_keyed`, 1 art pixel, dark),
  never in the art.
- Colour budgets (clear and keyline not counted; `Art::check` caps all at
  15): ship 12; small enemies 10; big enemies 13; boss hulls 15; boss
  parts 12; trait sigils 6; enemy pellets and orbs 4 (keyline, rim, body,
  white core); player shots 4; pickups 8 plus the letter; tiles 5.
- Rotation only through `Rotations` made at start-up (16 angles is the
  default), and only for turrets, boss parts, homing shots and debris.
  Never rotate the ship or enemy bodies (no mixels).

### Effects

- `paint::add` (additive light) and `paint::mix` (translucency) at four
  levels (`Level::Quarter` to `Full`), integer maths, results quantised
  to 15-bit; `Art::draw_blend` for blended sprites. Opaque fills stay the
  fast path; blend only glows, shadows, smoke, shields and nebulae.
- Budget: about 20,000 blended fine pixels a frame at k = 1 (80,000 at
  k = 2); `canvas.blended()` counts them for a test. Keep glow radii
  small and colours light (a wide dim glow turns brown on a dark sky).
- `paint::row_gradient` (one colour a fine row) for skies and panels;
  `Dither` stays allowed for big soft areas.
- Scanlines are a setting, off by default (`Game::scanlines`, shown
  through `PixelCanvas::scanlines`); one line per logical row.

### Bullets (rules B1 to B8 of the spec)

- Enemy bullets draw last, over everything; each has a dark keyline and
  a white core, the rim colour is identity only. Keyline or core at least
  4.5:1 on every backdrop tone and explosion step.
- Round and small means danger: no player shot, pickup or backdrop light
  is round and small; colour is never the only cue (shape, core, keyline
  and blink carry it under colour blindness).
- Halo: additive, radius at most 2.4 x the bullet's, drawn before the
  body. `BULLETS_READABLE` (48) stays the ceiling.

### The three-colours-per-sprite test

- 8-bit games, and Skyfire's `.abc` sprites until each is redrawn, keep
  `Sprite::check` and `every_sprite_has_three_colours_and_clear`.
- Ramp sprites are walked by a sibling test,
  `every_sprite_keeps_its_budget`: each passes `Art::check` (symbols,
  even rows, at most 15 colours), stays within its class budget above,
  and uses no ROSE or VIOLET step 4 to 7 unless it is an enemy bullet.
- Once a Skyfire sprite is redrawn as a ramp sprite, take it out of the
  three-colour test and put it in the budget test in the same commit.

## Originality

Original designs only. Never copy or trace a specific commercial game's
sprites, characters, logos, level layouts, fonts or overall look, and never
name commercial games in code, docs, commits or PRs. Genre conventions
(a ship, a starfield, a falling-block well) are fine; the specific art is
ours.

## Performance (the browser)

- Draw in runs: `Sprite::draw` and `paint` already fill one rect per
  single-colour run. Never `canvas.set` pixel by pixel over large areas.
- Clip everything to the field (`area` argument); skip whole sprites that
  are off it (the toolkit does).
- Precompute nothing per frame that could be a `const`; avoid allocations
  in the draw loop (no `format!` per sprite; one per text line is fine).
- Keep full-field effects (gradients, dithered bands) to a few per frame.

## Screenshots: look at your work

Every restyled game gets a `screenshots` test in `games/<name>/src/game/tests.rs`:

```rust
/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("<name>") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1, 1_234);
        shot(&game, "ready");
        // ... start, play a little, then "playing", "paused", "over",
        // plus any banner, boss or special screen.
    }
}
```

Then render them (PNG via ImageMagick, PPM kept for byte comparisons):

    .claude/skills/rustgame-pixel-art/scripts/shots.sh <name> [out_dir]
    SHOTS_SCALE=3 .claude/skills/rustgame-pixel-art/scripts/shots.sh <name> /tmp/shots

Default `out_dir` is `target/shots/<name>`. Open the PNGs with the Read
tool to look at them. Shots are written at the canvas's fine size, so
Skyfire's (render scale 2) are twice as wide and tall as its layout
already; a `SHOTS_SCALE` above 1 is rarely needed for them. Take shots before you change anything and after:
for a refactor `cmp` the PPMs (they must be identical); for a restyle
compare by eye, screen by screen, in both layouts.

## Checklist and required tests

Before you call a restyle done:

- [ ] Every sprite passes `Sprite::check` (letters `.abc` only, rows the
      same width, at least one colour); a test walks all of them (Skyfire:
      `every_sprite_has_three_colours_and_clear`).
- [ ] Every sub-palette is three master colours (`palette::is_master`).
- [ ] Sprite sizes equal the core crate's hit boxes, which are unchanged
      (Skyfire: `sprites_match_their_hit_boxes`).
- [ ] `every_screen_draws_in_both_layouts` passes, including new screens.
- [ ] Nothing on the field draws outside it (Skyfire:
      `nothing_on_the_field_draws_outside_it`, comparing a canvas with and
      without things at the edges).
- [ ] A `screenshots` test exists; you looked at every screen in both
      layouts.
- [ ] Text uses only characters the font has (upper case, digits,
      punctuation; `text::drawable`).
- [ ] Collection kit: `game/tests/kit.rs` runs the art checks over
      `sprites::art()` (`check_sizes` with `ART_MARGIN` and even
      margins), `check_hard`, `check_one_grid` and master colours over
      the screenshot set, `cvd::check_grey_pairs` for the player
      against each hazard, `juice::check_still` under a shake, the
      colour budget, `check_stand_out`, `check_text`,
      `check_decision_text`, `check_prompts` for touch and keys,
      `check_game_over`, `check_targets`, and a flash strip.
- [ ] Blinking text uses `widgets::blink_on`, prompts come from
      `widgets::Prompt`.
- [ ] `evidence.sh <name>` ran before and after; its summary's FAIL
      lines are fixed or explained in the plan.
- [ ] No game logic moved into drawing, no gameplay constants changed.
- [ ] README and module docs updated if the look is described there.
- [ ] Full checks pass (`rustgame-checks`).
