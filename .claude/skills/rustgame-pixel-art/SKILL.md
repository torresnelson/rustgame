---
name: rustgame-pixel-art
description: Style guide and toolkit for the graphics of the rustgame games - the 8-bit home console look (master palette, sprites of three colours plus clear, tiles, starfields, explosions, banners, title logos, HUD panels, screen effects) drawn with `sandbox_ui::pixel`, and the headless screenshot tool to look at the result. Use whenever you restyle a game, draw or change sprites, art, tiles, backgrounds, effects, a title screen or HUD, pick colours, or the user mentions graphics, look, style, retro, 8-bit, pixel art or screenshots in rustgame.
---

# Pixel art in rustgame

Every game draws each frame on a CPU `Canvas` (see `sandbox_ui::canvas`)
that is shown scaled with hard pixel edges. The target is the look of a
good 8-bit home console cartridge: a small fixed palette, sprites of three
colours plus clear, chunky readable shapes, light from the top left, crisp
HUD boxes. Skyfire (`games/skyfire`) is the worked example and the quality
bar: read its `game/draw.rs`, `sprites.rs`, `palette.rs` and `backdrop.rs`
before restyling anything.

## The toolkit: `sandbox_ui::pixel`

| Module | What it gives you |
| --- | --- |
| `palette` | the master palette (named `Rgb` constants, `MASTER`, `is_master`), `Palette = [Rgb; 3]`, `flash(p)` for hits, `solid(c)` for shadows, `contrast(a, b)` (WCAG ratio) |
| `sprite` | `Sprite::new(&ROWS)`, `.draw`, `.draw_as(.., Look { flip_x, flip_y, scale }, ..)`, `.draw_centered`, `.draw_keyed` (1 px keyline), `.outline` (a rim of any reach), `.size`, `.check`, `.letters`; `frame(steps, hold, count)`; `color_of` |
| `paint` | `fill` and `clip` (always to an area), `ring`, `sphere` (lit ball or planet), `Dither` + `dither`, `gradient`, `hash` (steady placement), `overlaps` |
| `stars` | `Starfield { width, height, layers, drift }` with `Layer`s; `.draw`, `.draw_layer`, `.stars` |
| `blast` | `BLAST` (5 frames, 16 x 16), `Blast` colours (`FIRE`), `Burst { center, age, steps, scale, speed, seed }`, `.draw`, `.debris` |
| `banner` | `opening` (band opening from the middle), `plate` (lit band with shadow, optional hazard stripes), `hazard` |
| `text` | `Logo { rows, outline, shadow }` + `logo`, `outlined`, `drawable` |
| `shots` | `Shots::from_env(game)`, `.save(name, &canvas)`, `ppm`, `write_ppm` |

`sandbox_ui::widgets` stays the place for boxes, buttons and plain text
(`draw_box`, `draw_button`, `label`, `centered`, `title`, `draw_tile`,
`fill_disc`); its colours are master colours. Keep game-specific art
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
  scale 2, labels at scale 1. Keep the HUD outside the field where the
  layout allows; on the field use `outlined` text.
- Title screens: a pixel logo (`logo` with `rows` graded light to dark
  from the top, a dark outline, a `BLACK` drop shadow), a one-line
  tagline, a blinking "TAP OR PRESS SPACE" (on two thirds of the time),
  the best score, and a short legend of what things do (sprite + one line,
  at most 4 lines). Everything fits both layouts.
- Banners: `banner::opening` over about 8 steps, then `plate` in the
  stage's colours (hazard stripes for warnings), text with `widgets::title`
  once open. Keep them short (2 s) and out of the player's way (upper
  middle of the field).
- Pause and game over use a centred `draw_box` with a GOLD heading.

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
tool to look at them. Take shots before you change anything and after:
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
- [ ] No game logic moved into drawing, no gameplay constants changed.
- [ ] README and module docs updated if the look is described there.
- [ ] Full checks pass (`rustgame-checks`).
