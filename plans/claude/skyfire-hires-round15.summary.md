Add render scale and the hi-bit toolkit

- Give `Canvas` a render scale K (1 to `MAX_SCALE` 4): logical size,
  `get`, `fill_rect` and `text` unchanged, K x K fine pixels per logical
  pixel; `with_scale`, `set_scale`, `fine_size`, `to_fine`, `get_fine`,
  `fill_fine`, `blend_fine` and a blended-pixel count. K = 1 is byte
  for byte the old canvas (36 bricks and blast screenshots `cmp` equal)
- Show the fine pixels on the desktop and in the browser; pointers stay
  logical; scanlines stay one line per logical row
- Present the browser frame from an `ImageData` view on wasm memory,
  made once (no `unsafe`), and clear the page only when the letterbox
  box (`display::shown_box`, whole device pixels) changes; the desktop
  copies into the texture's own bytes instead of a new `Vec` a frame
- Add `pixel::ramp`: 23 named 15-bit ramps of 8 steps with roles,
  `Inks`, `q5`, `q15`, `is_ramp_step`; `is_master` accepts ramp steps
- Add `Blend` (`Add`, `Mix`) at four `Level`s, integer and quantised to
  15 bits; `paint::add`, `paint::mix`, `paint::row_gradient`
- Add `pixel::fine`: the `Art` trait for `RampSprite` (const rows of
  `.`, `0`-`7`, `a`-`h`, `p`-`w`, `W`, at most 15 colours) and `Frame`,
  with keylines, blended draws and half-logical-pixel placement
- Add `pixel::rotate`: RotSprite-style `Rotations` (Scale2x three times,
  fixed-point turn, exact quarter turns), no new dependency
- Opt Skyfire in at `RENDER_SCALE` 2 with no art change; scanlines become
  `Game::scanlines`, off by default; the desktop window opens at one
  window pixel per fine pixel
- Write the hi-bit rules into the `rustgame-pixel-art` skill, including
  the budget test that sits beside the three-colour test

## Deferred

- A scanline toggle on a Skyfire screen and saving it (ui-expert).
- The art itself: ramp sprites, bullets, backdrop (later rounds).
- A real phone measurement of draw and present at K = 2.

## Stats

- Draw, release, laptop (us a frame, K = 1 / K = 2): landscape busy
  253 / 548, boss 179 / 411, title 290 / 622; portrait busy 186 / 316,
  boss 115 / 216, title 260 / 422.
- Browser present, headless Firefox, 390 x 844 CSS px at DPR 3
  (backing 1170 x 2532), Skyfire title, 12 s: before 1 `ImageData` a
  frame (a view; no pixel copy), a full-page `fillRect` of 2.96 M px
  (5.6 ms), 2 `drawImage` (14.2 ms, frame and scanlines), frame interval
  p50 33.2 ms, p99 50.7 ms; after 0 objects, no `fillRect`, 1 `drawImage`
  (3.7 ms), p50 16.6 ms, p99 17.4 ms.
- Wasm (`site/skyfire/game_bg.wasm`): 5,416,489 -> 5,417,746 bytes
  (+1,257); gzip -9 1,646,662 -> 1,647,050 (+388).
- Skyfire: 409 tests pass at K = 2 (407 before plus 2 new), 9.5 s.

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
