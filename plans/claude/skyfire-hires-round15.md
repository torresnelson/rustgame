# Skyfire round 15: render scale and the hi-bit toolkit

Request: build the engine and art toolkit for Skyfire's hi-bit look,
art bar B (`plans/claude/ui/skyfire-hibit-look.md`, Decisions): 2x art
density over the same 240 x 320 field, Skyfire only, scanlines a setting
off by default, art as hand-placed ramp digits in `const` grids. No new
art this round; the restyle comes later. Phases 1 and 2 of
`plans/claude/research/skyfire-hires-tech.md`, phase 1 "Toolkit" of the
look spec.

## Design

### Render scale K on `Canvas` (`crates/sandbox-ui/src/canvas.rs`)

- `Canvas` keeps its logical size (`size`, `width`, `height`, `get`,
  `fill_rect`, `text`, everything the widgets and the 8-bit toolkit
  call) and gains `scale` (K, 1 to `MAX_SCALE` 4). Its buffer holds
  K x K fine pixels per logical pixel; each logical fill covers a whole
  block, so old art looks the same at any K.
- New: `with_scale`, `set_scale` (clears on a change, no-op otherwise),
  `fine_size`, `to_fine` (logical f32 to the nearest fine pixel: half
  pixels at K = 2), `get_fine`, `fill_fine`, `blend_fine` (counts
  blended pixels: `blended`, `reset_blended`).
- `get` reads the top-left fine pixel of the block.
- K = 1 is byte for byte the old canvas (`fill_rect` multiplies by 1).
  `PartialEq` ignores the blend count.
- `SandboxPlugin` is unchanged (30 games build it with a struct literal;
  a new field would touch every game). A game opts in by setting the
  scale on the canvas it draws: Skyfire's `Game::draw` calls
  `canvas.set_scale(RENDER_SCALE)`, so every test canvas draws at K = 2
  too, with no test edits.

### Display

- Desktop (`display::gpu`): texture of `fine_size`; the frame is copied
  into the texture's own bytes when the size holds (no new `Vec` a
  frame). Scanlines stay one line per logical row.
- Browser (`web_display`): the frame's `ImageData` is a view on the
  canvas's pixels in wasm memory (`wasm_bindgen::memory()`,
  `Uint8ClampedArray::new_with_byte_offset_and_length`, no `unsafe`),
  made once and again only when the buffer moves or the memory grows.
  The page canvas is cleared only when the letterbox box changes
  (`display::shown_box`, whole device pixels); each frame then draws
  over the same box.
- Finding while measuring: the old path did not copy the pixels into a
  fresh JS array as the research brief assumed. wasm-bindgen passes
  `Clamped<&[u8]>` as a `subarray` view on wasm memory, so the old
  per-frame garbage was two small objects (a view and an `ImageData`),
  not 0.75 to 3 MB. The real per-frame waste was the full page clear.
- Pointers: unchanged; they map to the canvas's logical size.

### Toolkit (`crates/sandbox-ui/src/pixel`)

- `ramp`: `Ramp = [Rgb; 8]`, 23 named ramps (STEEL, GLASS, GOLD, ROSE,
  VIOLET, CRIMSON, TOXIC, TEAL, COPPER, PLATE, BRONZE, ORGAN, EMBER,
  GILT, CHROME, THORN, QUICK, SMOKE, SKY, DECK, NEBULA, MIST, FIRE),
  `RAMPS`, `Inks = [Ramp; 3]`, 15-bit `WHITE`, `q5`, `q15`,
  `is_15_bit`, `is_ramp_step`, `named`. Values generated once by the
  spec's rule (hue toward 250 when dark, toward 55 when light, capped at
  20 degrees; saturation peaking mid-ramp; even lightness; quantised to
  15 bits) from the mock-up's parameters, then kept as constants.
  `palette::is_master` also accepts ramp steps.
- `canvas::Blend` (`Add`, `Mix`) and `Level` (quarter to full): integer
  maths, `Add` saturating, `Mix` rounded, every result `q5`-quantised.
- `fine`: the `Art` trait (draw, draw_blend, keyline, draw_keyed,
  centred_at, check, symbols, runs) for `RampSprite` (const rows) and
  `Frame` (owned, generated). Symbols `.`, `0`-`7`, `a`-`h`, `p`-`w`,
  `W`; at most 15 colours. Positions fine, clip areas logical.
- `paint::add`, `paint::mix` (fine rects), `paint::row_gradient` (one
  colour a fine row over a logical rect).
- `rotate`: Scale2x three times, nearest-neighbour turn in 16.16 fixed
  point (64-step sine table), sampled back; quarter turns sample the
  art exactly. `Rotations::new(art, count)`, `frame`, `toward`. About
  100 lines instead of the `rotsprite` crate (no new dependency, integer
  maths for native and wasm agreement).
- `shots::ppm` writes the fine size.

### Skyfire (kept minimal: other agents work in `games/skyfire`)

- `game/draw.rs`: `RENDER_SCALE = 2`, set at the top of `Game::draw`.
- `game.rs`: `pub scanlines: bool` (false), re-export `RENDER_SCALE`.
- `main.rs`: `pixel.scanlines = game.scanlines` each frame, plugin
  scanlines off, desktop window `SCALE` (3, 2) -> (2, 1) so one window
  pixel shows one fine pixel. Two tests.
- Not done here (UI work): a pause or hangar toggle and saving the
  setting.

## Constants

| Name | Old | New | Why |
| --- | --- | --- | --- |
| Skyfire render scale | 1 | 2 | art bar B |
| Skyfire `SCALE` (desktop window) | 3/2 | 2/1 | one window pixel per fine pixel |
| Skyfire scanlines | on | off (setting) | Decision 3 |
| `MAX_SCALE` | - | 4 | 3 already falls off a cache cliff |
| `rotate::TURN` | - | 64 | finest cache step |
| `fine::MAX_COLORS` | - | 15 | 15 plus clear |
