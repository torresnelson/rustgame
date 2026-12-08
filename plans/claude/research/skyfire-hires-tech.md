# Skyfire at a higher resolution: the technical side

Research for a possible move of Skyfire (`games/skyfire`) from its 8-bit
look to a 1990s "32-bit era" 2D look (more colours, bigger and more
detailed sprites, scaling, rotation, transparency, additive glow,
parallax). Read-only on the repo: nothing here is committed or changed.
Measurements were taken in a throwaway worktree (since removed) and a
scratch crate outside the repo; the patch and scripts are kept in
`/tmp/claude-1001/-home-nelson-repos-personal-rustgame/21089a3d-7371-4ebb-9510-99ea3fc5668b/scratchpad/hires/`
(`bench-hack.patch`, `fillbench/`, `www/index.html`, `server.py`).

Short answer: stay on the CPU canvas, add a render scale of 2 under the
existing logical layout, and build the 32-bit effects as CPU drawing
primitives at the fine resolution. A 2x canvas costs about 1.7 to 2x
today's draw time (measured), which fits a phone frame comfortably; 3x
does not. Moving parts to bevy sprites or shaders is not worth it on the
web (no renderer there since PR #7, for a reason that still stands).

## 1. How Skyfire renders today

### Resolution per layout

| Layout | Canvas (px) | Field (px) | Where |
| --- | --- | --- | --- |
| Landscape | 560 x 336 | 240 x 320 at (160, 8) | `games/skyfire/src/game.rs:681-711` |
| Portrait | 256 x 460 | 240 x 320 at (8, 64) | `games/skyfire/src/game.rs:715-747` |

- The play field is the core's world, 240 x 320 (`crates/skyfire-core/src/lib.rs:61-62`),
  in `f32` world units; `Layout::to_canvas` rounds a world point to a
  canvas pixel (`game.rs:670`), so 1 world unit = 1 canvas pixel today.
- Every layout rectangle (stat boxes, buttons, hangar) is in canvas
  pixels, and the touch target and phone text size tests are written
  against those pixels (for example `game/tests.rs:5307`, `:5425-5433`,
  `game/tests/hub.rs:312-398`, `game/tests/round14_ui.rs:300-310`).
- The desktop window opens at 1.5x the canvas (`main.rs:105`, `:286`).
- `main.rs:385-387`: each frame, the canvas is resized to the current
  layout if the orientation changed, then `game.draw` repaints it.

### The framebuffer and `sandbox_ui::pixel`

- `sandbox_ui::Canvas` (`crates/sandbox-ui/src/canvas.rs:12-17`) is a CPU
  `Vec<u8>` of opaque RGBA8. Its one primitive is `fill_rect`
  (`canvas.rs:73-89`): clip, then fill each row with a 4-byte pattern
  (`as_chunks_mut::<4>().fill`). `set`, `fill`, `outline` and `text`
  (`canvas.rs:64-127`) are all built on it. Alpha is always 255: there is
  no blending anywhere.
- `pixel::sprite` (`crates/sandbox-ui/src/pixel/sprite.rs:139-181`) draws
  rows of letters `.abc` as horizontal runs of one colour, one `fill_rect`
  per run, with integer `scale` and flips only. Keylines and rims
  (`sprite.rs:187-235`) redraw the silhouette at each offset, so a keyed
  sprite costs 5x a plain one in calls.
- `pixel::paint` gives fills, rings, spheres, ordered 2 x 2 dither and a
  banded gradient that dithers between bands (`paint.rs:181-206`);
  `pixel::stars` the parallax starfield; `pixel::blast` 16 x 16 explosions.
- No sprite batching, no textures, no GPU per sprite: everything is
  rectangles on one buffer.

### Palette

- Direct RGB, not indexed: `Rgb = (u8, u8, u8)` (`canvas.rs:7`). The
  master palette is 43 named NES-like colours plus deep shades
  (`crates/sandbox-ui/src/pixel/palette.rs:24-81`, `MASTER` at `:81`);
  `is_master` (`:156`) is how tests pin "only master colours".
- Skyfire's sub-palettes are `[dark, mid, light]` triples in
  `games/skyfire/src/palette.rs`, checked by `palette/tests.rs`
  (including `threats_stand_out_on_every_hull`, `:42`, a contrast test).
- Because the buffer is already 24-bit RGB, more colours cost nothing in
  the renderer; the limits are conventions and tests, not technology.

### Getting it to the screen

- Desktop (`crates/sandbox-ui/src/display.rs:50-165`, module `gpu`): one
  bevy `Image` (`Rgba8UnormSrgb`, nearest sampler) shown as a sprite sized
  by `touch::fit_box` (`crates/touch/src/lib.rs:174`, fractional, aspect
  kept, letterboxed), plus a 1 x 2h scanline sprite on top. Each changed
  frame copies the pixels (`image.data = Some(...to_vec())`,
  `display.rs:133`) and bevy re-uploads the whole texture.
- Browser (`crates/sandbox-ui/src/web_display.rs`): bevy's renderer is not
  built for wasm at all (`crates/sandbox-ui/Cargo.toml`, wasm section;
  root `Cargo.toml` comments), after WebGL2 sprite draws produced nothing
  on Firefox for Android (`plans/claude/mobile-black-screen.md`). Each
  frame: `ImageData::new_with_u8_clamped_array_and_sh` copies the pixels
  into a new JS array (`web_display.rs:88-91`), `putImageData` to an
  off-page canvas, then the page canvas is cleared in full and the frame
  `drawImage`d scaled with smoothing off (`web_display.rs:125-133`), then
  the scanline image (`:135-148`). CSS keeps `image-rendering: pixelated`
  (`web/game.html:18-19`).
- Skyfire turns scanlines on (`main.rs:290`): one dark line per canvas
  row, so the scanline pitch is tied to the canvas height.
- Skyfire repaints every frame (`game.draw` always writes), so the
  "unchanged canvas is not drawn again" shortcut (`web_display.rs:111`)
  never applies in play.

### Where the cost is per frame (measured, today)

Release build, this laptop (16 cores, one used), average of 300 draws of
the real `Game::draw`, with `fill_rect` calls and pixels written counted:

| Screen | Draw | `fill_rect` calls | Pixels written | Overdraw |
| --- | --- | --- | --- | --- |
| Landscape, busy field | 264 us | 12 239 | 477 597 | 2.5x |
| Landscape, boss | 189 us | 5 834 | 458 096 | 2.4x |
| Landscape, title | 275 us | 6 453 | 761 914 | 4.1x |
| Portrait, busy field | 203 us | 11 197 | 347 564 | 3.0x |
| Portrait, boss | 117 us | 4 719 | 327 907 | 2.8x |
| Portrait, title | 246 us | 6 139 | 508 178 | 4.3x |

So today a frame is about 6 000 to 12 000 small fills and 2.5 to 4 times
the buffer in written pixels; the per-call cost dominates on busy fields
(keylines multiply calls), the per-pixel cost on the title (big panels
and full-field layers). The present step (below) costs more than the draw
on the web.

### How tests depend on the framebuffer

- 407 Skyfire tests (plus 10 ignored). About 112 `Canvas::new` and 60
  `canvas.get` uses in `game/tests.rs` and `game/tests/*.rs`: probes of
  single pixels at canvas coordinates, and comparisons of whole canvases
  (a canvas with and without something, e.g.
  `nothing_on_the_field_draws_outside_it`, `game/tests.rs:1298`).
- The text tests record every line drawn through `draw::log`
  (`game/tests/text.rs:10-14`) and check scale (`Size`/`Small`,
  `game/draw.rs:40-111`), contrast and fit in boxes; the CSS px tests
  convert canvas px to phone CSS px by the layout size.
- `sprites_match_their_hit_boxes` (`game/tests.rs:669`) ties sprite size
  in letters to core hit boxes; `every_sprite_has_three_colours_and_clear`
  (`:788`) pins the `.abc` format.
- `screenshots` (`game/tests.rs:1626`) only writes PPMs when
  `RUSTGAME_SHOTS` is set; there are no golden images in CI, so pixel
  changes do not break CI by themselves, but refactors are checked by
  `cmp` of before and after PPMs (the pixel-art skill's rule).

## 2. What a higher internal resolution costs

### Measured: the real draw at 2x and 3x

In the throwaway worktree, `Canvas` got a hidden factor K: the logical
API (sizes, `get`, every `fill_rect`) stays in today's coordinates and
each logical pixel becomes a K x K block. That is exactly "today's art on
a K-times finer buffer", the floor of any hi-res version.

| Screen | 1x | 2x | 3x |
| --- | --- | --- | --- |
| Landscape busy | 264 us | 467 us (1.8x) | 2 122 us (8.0x) |
| Landscape title | 275 us | 560 us (2.0x) | 3 345 us (12x) |
| Portrait busy | 203 us | 317 us (1.6x) | 862 us (4.2x) |
| Portrait title | 246 us | 398 us (1.6x) | 1 284 us (5.2x) |

- 2x is cheap because the call count does not change and the row fills
  are memory bound with good locality. 3x landscape falls off a cache
  cliff: a 6.8 MB buffer written 2.5 to 4 times per frame no longer fits
  in cache (the run was repeated without other load; same result).
- **All 407 Skyfire tests pass with the canvas at K = 2** (the hack
  samples a block's top-left pixel in `get`). So a render scale under the
  logical API does not disturb the test suite at all.

### Measured: the browser (wasm and present)

A scratch crate with a copy of `fill_rect`, alpha and additive variants
and a rotated blit, built with the `web-release` settings (`opt-level z`,
LTO), run natively and as wasm in headless Firefox 161 on the same laptop
(1 500 fills per frame plus a full clear):

| Buffer | Opaque native / wasm | Alpha (all fills) wasm | Additive wasm | 40 rotated 32 px sprites x K, wasm |
| --- | --- | --- | --- | --- |
| 560 x 336 (1x L) | 91 / 110 us | 133 us | 123 us | 487 us |
| 256 x 460 (1x P) | 78 / 87 us | 100 us | 103 us | 490 us |
| 1120 x 672 (2x L) | 254 / 290 us | 387 us | 363 us | 1 653 us |
| 512 x 920 (2x P) | 184 / 203 us | 290 us | 270 us | 1 623 us |
| 1680 x 1008 (3x L) | 955 / 980 us | 1 243 us | 1 243 us | 3 497 us |
| 768 x 1380 (3x P) | 515 / 467 us | 653 us | 630 us | 3 463 us |
| 360 x 640 | 107 / 120 us | 143 us | 130 us | 463 us |
| 480 x 854 | 160 / 177 us | 197 us | 193 us | 473 us |

- wasm runs this loop at 1.0 to 1.2x native time (rotation 1.4x).
- Present (`putImageData` + scaled `drawImage` onto a 1080 x 2340 phone
  backing store, the way `web_display` does it), headless Firefox:
  2.0 ms at 1x, 2.2 to 2.5 ms at 2x, 2.6 to 3.3 ms at 3x (with a readback
  per frame to force the work). It is dominated by the size of the page
  canvas (it is cleared and drawn in full each frame), not by the game's
  buffer. Headless Firefox may composite in software; a phone browser
  uploads to the GPU, so treat these as order of magnitude.

### Memory and bandwidth (computed)

| Canvas | Buffer | Per frame on the web (copy to JS + putImageData + upload) | At 60 fps |
| --- | --- | --- | --- |
| 560 x 336 (today L) | 0.75 MB | about 2.3 MB moved, 0.75 MB JS garbage | 45 MB/s garbage |
| 256 x 460 (today P) | 0.47 MB | about 1.4 MB | 28 MB/s |
| 1120 x 672 (2x L) | 3.0 MB | about 9 MB, 3 MB garbage | 180 MB/s garbage |
| 512 x 920 (2x P) | 1.9 MB | about 5.7 MB | 113 MB/s |
| 1680 x 1008 (3x L) | 6.8 MB | about 20 MB | 406 MB/s |
| 360 x 640 / 480 x 854 | 0.92 / 1.6 MB | | |

The JS garbage comes from `ImageData::new_with_u8_clamped_array_and_sh`
copying the slice into a fresh array every frame. At 2x that is the one
thing likely to cause GC pauses on a phone; it is fixable (phase 1).
Desktop copies the buffer once into the bevy `Image` and uploads it:
irrelevant at these sizes.

### Mid-range phones (estimated, not measured)

No phone or phone browser was available in this session. Estimate: a
mid-range phone's big core (Cortex-A76/A78 class) runs this kind of
memory-bound loop about 3x slower than this laptop core, a low-end
little core (A55) about 6 to 8x. With wasm at 1.2x native:

| Draw, busy landscape | Laptop native | Mid-range phone (est.) | Low-end (est.) |
| --- | --- | --- | --- |
| 1x | 0.26 ms | about 1 ms | about 2.5 ms |
| 2x, today's art | 0.47 ms | about 1.7 ms | about 4.5 ms |
| 2x, art plus effects budget (below) | about 1.5 ms | about 5 ms | about 13 ms |
| 3x, today's art | 2.1 ms | about 8 ms | about 20 ms |

A 60 Hz frame is 16.7 ms, shared with bevy's schedule, the 60 Hz game
steps, audio and the present. 2x leaves a mid-range phone ample room;
3x eats half the frame before any new effect. "Effects budget" assumes
about 300 alpha or additive particles, two full-field parallax layers and
a few rotated big sprites, from the scratch numbers.

### Resolution targets compared

| Target | vs today | Fits the logical layout? | Phone px per canvas px (1080 wide) |
| --- | --- | --- | --- |
| 2x (1120 x 672, 512 x 920) | 4x pixels | yes, exactly (K = 2) | about 2.1 portrait |
| 360 x 640 / 640 x 360 | 1.4 to 2x pixels | no: every layout redone, field 240 x 320 does not scale by an integer | 3.0 |
| 480 x 854 / 854 x 480 | 2 to 3.5x pixels | no, same problem | 2.25 |
| 3x (1680 x 1008, 768 x 1380) | 9x pixels | yes (K = 3) | about 1.4 |

A non-integer change (360 x 640, 480 x 854) means redrawing every layout,
every touch target and text test, and rescaling the world or the field;
K = 2 keeps them all and lands in the same pixel class as 480 x 854.

## 3. Options for 32-bit era effects

### A. On the CPU framebuffer (fine pixels, K = 2)

| Effect | How | Cost (measured or est.) | Notes |
| --- | --- | --- | --- |
| Alpha blend | `blend_rect` per run; or the era's 50 % trick `(a + b) >> 1` and a few fixed levels | alpha over 1 500 runs at 2x: 290-390 us wasm | Opaque fills stay the fast path; blend only glows, shadows, smoke |
| Additive glow | saturating add per run, glow sprites drawn additive | same as alpha | Best value per cost for the 32-bit look (shots, blasts, engines) |
| Rotation | pre-rotate sprites at start-up into 16 or 32 angle frames (cached `Vec`s), blit like any sprite | blit cost; per-pixel `rotblit` is 1.6 ms per 40 sprites at 2x | Runtime rotation only for one or two big things (a boss). Use integer or table math so native and wasm agree pixel for pixel |
| Scaling | pre-scaled frames, or nearest blit with integer steps | like a blit | A "zoom in" boss entrance or pickups: a handful per frame |
| Gradients, palette ramps | per-row fills from a ramp table (8 to 16 shades per hue) | one fill per row: tens of us | Replaces 2 x 2 dither between bands; keep dither as an option |
| Parallax layers | pre-rendered strips (stars, clouds, hull far layers) copied by row with an offset | about a buffer copy per layer: 2x L about 100 to 200 us each | Two or three layers; already have the starfield model |
| Particles | hundreds of 1 to 4 px fills, additive for sparks | tens of us | Deterministic seeds as `blast` does today |
| Sub-pixel motion | `to_canvas_fine` rounds world positions to half pixels | free | Smoother flight; a genuine 32-bit era feel |

Pros: one code path for desktop and web, pixel-exact and deterministic,
visible to the existing tests and screenshots, no new dependency, no
renderer in the wasm. Cons: everything costs CPU time per pixel; heavy
full-screen effects (blur, bloom, distortion) are expensive; the art
format and palette tests need a new sprite type.

Risk to tests: low if done under the logical API (proven: 407/407 at
K = 2). New fine drawing shows up in canvas comparisons only where it is
drawn, so field tests that compare canvases still work; tests that probe
a pixel must probe where art is, as today.

### B. bevy sprites, meshes or shaders

- Desktop has bevy's sprite renderer; the browser has no renderer at all.
  Using it on the web means turning WebGL2 back on: the black screen on
  Firefox for Android came from bevy's instanced sprite draws
  (`plans/claude/mobile-black-screen.md`) and was never pinned down.
  It also brings wgpu and naga back into the download, which today is
  5.33 MB raw and 1.61 MB gzip (`site/skyfire/game_bg.wasm`); the
  renderer's share was not measured here, but option B of that plan
  expected a large cut from dropping it.
- Sprites as entities move drawing out of `Game::draw` into the ECS:
  the text log, canvas comparisons, CSS px and contrast tests and the
  PPM screenshots stop seeing those layers. Headless tests would need a
  GPU or a second CPU rasteriser.
- WebGL2 limits are not the issue (max texture 16 384 on the owner's
  phone, uniforms ample); driver behaviour is.
- Effort: large (new display architecture, two platforms). Risk: high.

### C. A small hand-written WebGL2 (or Canvas 2D compositing) layer in `web_display`

- Canvas 2D already has `globalCompositeOperation = "lighter"` (additive),
  `globalAlpha`, `setTransform` (rotation, scaling) and gradients, and
  WebGL2 could do them in a shader. But each effect needs a second
  implementation on desktop (a bevy `Material2d`), so the two platforms
  drift, and the browser's scaler and blending are not bit-exact across
  browsers: screenshots stop being deterministic.
- Worth keeping in reserve for one thing only: a presentation-only post
  pass (a soft CRT mask or a cheap bloom) that is optional, off in tests,
  and the same idea on both platforms. Not needed for the look.

## 4. Recommended path

### Phase 0: decide the art bar (no code)

- Researcher and designer pick the target look; a few mock sprites at
  2x detail (32 x 32 fighter, 128 x 64 boss) with 8 to 16 colours each,
  drawn as images, to see whether 2x is enough. It is likely: 2x of a
  240 x 320 field is 480 x 640, the same class as 1990s portrait arcade
  boards.

### Phase 1: render scale, no visible change (sandbox-ui)

- `Canvas` gains a render scale K (default 1): logical size, `get`,
  `fill_rect`, `text` unchanged; `physical_size()` and `pixels()` for the
  display. K = 1 must give byte-identical PPMs for every game.
- `display::gpu` and `web_display` use the physical size for the texture
  and `ImageData`; `pointer` keeps mapping to logical pixels (it already
  uses the canvas size and only the aspect matters).
- Scanlines: keep one line per logical row (same look) or turn them off
  for the 32-bit look; decide in phase 0.
- Fix the per-frame JS garbage in `web_display`: present from a
  `Uint8ClampedArray` view on the wasm memory made in JS (a tiny function
  in `web/game.html` given the pointer and size; no `unsafe` in Rust),
  and clear only the letterbox bars instead of the whole page canvas.
  Measure before and after in a real phone browser.
- `SandboxPlugin` takes the scale; Skyfire opts in with K = 2, other
  games stay at 1. Wasm size unchanged (a few hundred bytes).
- Tests: existing suite at K = 1 and K = 2 (Skyfire already passes at 2);
  new unit tests for the scaled fills and `get`.

### Phase 2: fine drawing primitives (sandbox-ui `pixel`)

- A fine-grid view of the canvas: `fill_fine`, `blend` (a few alpha
  levels), `add` (saturating), row gradients from ramps, row-copy
  parallax strips, particles, sub-pixel `to_canvas_fine`.
- A new sprite type for hi-res art: rows of `.` plus palette indices
  (`0-9a-f`, up to 15 colours plus clear), optional per-sprite blend mode,
  pre-rotated and pre-scaled frame caches built at start-up. Keep art as
  `const` text under `#[rustfmt::skip]` (today's art is 24 KB of letters;
  4x the pixels at more colours is about 100 to 200 KB, small against the
  1.6 MB gzip download) or, if hand-typing 64 x 64 sprites is too slow,
  a build-time PNG to `const` step in `xtask` (no runtime decoder, no new
  runtime dependency; ask first).
- An extended master palette: named ramps (8 to 16 shades per hue) so
  `is_master`-style tests and `contrast` checks keep working.
- Unit tests for each primitive, including native vs wasm identical
  results (fixed-point or table trigonometry for rotation).

### Phase 3: restyle Skyfire in layers, keeping play identical

- Order: backdrop and parallax, then the ship and bullets (readability
  first), enemies, bosses, explosions and glow, then the HUD frames. The
  HUD text can stay the pixel font at logical scale 2 (same CSS px size);
  a finer font is optional later.
- Hit boxes stay in the core; sprite size tests become "fine size =
  K x hit box".
- Screenshots in both layouts after each layer; the pixel-art skill gets a
  32-bit section (or a sibling skill) with the new rules.

### Phase 4 (optional): presentation post pass

- Only if a measured need appears: a CRT or bloom pass, presentation only,
  off in tests, same on both platforms.

### What must stay true

- Portrait and landscape layouts in logical pixels, unchanged; the field
  stays 240 x 320 world units and the core never learns about K.
- Touch targets at least 44 CSS px and phone text sizes as today: the CSS
  px tests keep running against logical pixels.
- Deterministic frames: the same state draws the same pixels on native and
  wasm (integer or fixed-point math in effects; no per-frame randomness).
- Every existing test green at K = 1 and K = 2; `screenshots` still works
  (PPMs at physical size); refactors checked by `cmp` of PPMs at K = 1.
- `checks.sh` green, including clippy and the build for wasm32.
- Wasm size: no renderer in the browser build; download growth only from
  art data, budget under 10 % of today's 1.61 MB gzip.
- Frame budget: Skyfire's draw at 2x under about 2 ms on the laptop
  (native release) on the busiest screen, as a proxy for about 6 ms on a
  mid-range phone; verify on a real phone before calling it done.

## Measurement notes

- Laptop: 16 cores, 38 GB; Firefox 161 headless for the wasm numbers;
  Rust 1.99.1, release profile for the real draw (opt-level 3 workspace
  default for `release`), `opt-level z` + LTO for the scratch crate.
- The 2x and 3x real-draw numbers are "today's art on a finer buffer";
  hi-res art draws more runs per row, so expect up to about 2x more calls
  on top (included in the "art plus effects budget" estimate).
- Phone numbers are estimates from published single-core ratios, not
  measurements. A `?bench` page mode on the real site (timing the draw and
  present for a few seconds and showing the result) would settle them on
  the owner's phone.
