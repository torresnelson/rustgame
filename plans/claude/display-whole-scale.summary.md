Show frames at a whole scale or sharp bilinear

- Add `touch::shown`: the display rule. A frame shows at the largest
  whole factor k of device pixels (`Scaling::Whole`, centred on whole
  pixels) when that keeps at least `WHOLE_SHARE` 0.83 of the fitted
  area; otherwise it fills the fit through `Scaling::Sharp(k + 1)`,
  enlarged nearest and smoothed down so only one seam column per art
  pixel blends. `shown_logical` gives the same box in CSS or logical
  pixels; `sandbox_ui::display` re-exports both
- Place the desktop sprite from the window's physical size on whole
  physical pixels (`placement`); sharp mode uploads the frame enlarged
  on the CPU (`enlarge`, copying runs and rows) to a bilinear texture,
  rebuilt only when the factor or size changes
- Draw the browser frame in one nearest `drawImage` in whole mode, or
  through an off-page canvas k times the frame in sharp mode (sized to
  0 while unused); no new `web-sys` feature
- Map pointers through `shown_logical` (`pointer::window_to_canvas`),
  so touch stays exact in both modes; add `web::pixel_ratio`
- Measure phone text and targets on the shown scale:
  `touch::phone::css_per_px` asks `shown_logical` at `PHONE_RATIO` 3,
  so 376 x 640 and 360 x 640 canvases count 1.0 CSS px a pixel, not
  1.037 and 1.083; every game's kit checks pass on the new numbers
- Update the `rustgame-pixel-art` principle 2 and the
  `rustgame-critique-evidence` zoom tip to the new display; mark
  finding 1 of `plans/claude/pixel-principles.md` done

## Deferred

- Not tried on a real phone or GPU: the only browser run was headless
  Firefox in software rendering, where the sharp path's two draws took
  11.4 ms a frame against 2.6 ms for one draw, with no baseline of the
  old display. Frame rate on a phone is the first human check
- No baseline wasm size taken; the change adds no web-sys feature or
  dependency

## Stats

- 1 commit
- `checks.sh` (fmt, clippy native and wasm32, tests, docs, wasm32
  build): all 6 steps pass, 3362 tests passed, 0 failed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
