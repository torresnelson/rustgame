# Display: whole-number scale with a sharp fallback

## Request

Finding 1 of `plans/claude/pixel-principles.md` (principle 2, crisp
scaling): both displays fitted the canvas with the largest factor that
fits (`touch::fit_box`), nearest-neighbour. On real screens that factor
is fractional (4.57x for a 256 px canvas on a 390 x 844 phone at DPR 3,
3.21x for 560 x 336 on 1920 x 1080), so an art pixel came out 4 or 5
device px wide and keylines thickened and thinned as sprites moved.

Target: scale by whole numbers of **device** pixels; when the whole box
leaves too much of the screen unused, fill the fitted box by sharp
bilinear (nearest up to k + 1, smoothed down: only a 1 px seam per art
pixel blends); a documented threshold between the two; the desktop
snapped to whole physical pixels with the same rule; pointer and touch
mapping exact through the shown box; both layouts kept; phone cost
argued.

## Design

One pure rule, `display::shown(page_w, page_h, width, height) -> Shown`,
in device pixels, used by the browser display, the desktop display and
(through `display::shown_logical`, the same box over the pixel ratio)
the pointer mapping:

- `fit` = the largest factor that fits, `k` = its whole part.
- `Scaling::Whole(k)` when `k >= 1` and `(k / fit)^2 >= WHOLE_SHARE`:
  the box is exactly `k * width` x `k * height`, centred, its corner
  floored to a whole pixel.
- `Scaling::Sharp(k + 1)` otherwise: the box is the old fitted box
  rounded to whole pixels (`shown_box` before), and the frame is drawn
  into it from a `k + 1` nearest enlargement with bilinear smoothing.
  A screen smaller than the frame gets `Sharp(1)` (plain smoothing).

**Browser** (`web_display.rs`): whole is one `drawImage` with smoothing
off, as before. Sharp is two: the frame (off-page, fine size) nearest
onto a second off-page canvas at `k + 1` times, then that canvas onto the
page with smoothing on (the default `imageSmoothingQuality` "low" is
bilinear). The second canvas is freed (sized 0) when the mode is whole.
Scanlines are always drawn with smoothing off. No new `web-sys`
feature.

**Desktop** (`display.rs`, `gpu`): the box comes from the window's
physical size; the sprites' size and centre are the box over the scale
factor (`placement`), so the frame lands on whole physical pixels even
on an odd-sized window. Whole: the texture is the frame, sampled
nearest. Sharp: the texture is the frame enlarged `k + 1` on the CPU
(`enlarge`: runs and whole rows copied into the texture's own buffer),
sampled `ImageSampler::linear()`; bilinear minification by under 2x
reads only the 2 x 2 texels round each pixel, so only the seams blend.
The texture is rebuilt when the factor or size changes.

**Pointers** (`pointer.rs`): `window_to_canvas(pos, window, ratio,
fine, canvas)` maps through `shown_logical` of the fine frame, then to
logical canvas pixels; the browser passes `devicePixelRatio`
(`web::pixel_ratio`), the desktop the window's scale factor.

## The threshold: `WHOLE_SHARE` = 0.83

Measured with `threshold.py` (session scratchpad) over all 57 game
canvases (every game's two layouts) on 13 viewports (phones 390 x 844,
360 x 800, 412 x 915, 375 x 667 and 430 x 932 at DPR 2 to 3, upright
and sideways; desktops 1280 x 720, 1366 x 768, 1920 x 1080,
2560 x 1440, 1440 x 900 at DPR 2), 371 pairs, the share of the fitted
area the whole box keeps:

| Share band | Pairs |
| --- | --- |
| 0.85 and up | 213 |
| 0.81 to 0.85 | 0 |
| 0.75 to 0.81 | 40 |
| under 0.75 | 118 |

The shares fall in two groups with nothing between 0.810 and 0.852. A
cut at 0.83 sits in the middle of that empty band, so a pixel of
rounding (a toolbar, a different phone) does not flip a listed screen
between modes (`the_cut_sits_in_the_empty_band_of_real_screens`). The
brief's starting rule, 0.85, sits 0.002 under the large group at 0.852
(every 360 x 640 grid game on a 390 x 844 phone, every 640 x 360 game
sideways): it would pick the same modes today but flip on rounding.

What the cut means: whole is chosen when the box is at least 91 % of
the fit's width (sqrt 0.83); below that the bars would eat a fifth of
the screen or more and text and touch targets would shrink by more
than 9 %, which costs more than a soft 1 px seam.

## Before and after

`widths_after.py` (session scratchpad; the same nearest mapping as
`widths.py`, plus the sharp path's seams):

| Game, canvas | Screen | Before | After | One art pixel after |
| --- | --- | --- | --- | --- |
| skyfire 256 x 504 | 390 x 844 @3 | x4.57: 4 px 43 %, 5 px 57 % | sharp x5 -> x4.57 (whole would keep 77 %) | 1170 columns: 234 seam (20 %), rest solid |
| skyfire 256 x 504 | 390 x 844 @2 | x3.05: 3 px 95 %, 4 px 5 % | whole x3 (97 % of fit) | 3 px 100 % |
| skyfire 560 x 336 | 844 x 390 @3 | x3.48: 3 px 52 %, 4 px 48 % | sharp x4 -> x3.48 (whole would keep 74 %) | 1950 columns: 490 seam (25 %), rest solid |
| skyfire 560 x 336 | 1280 x 720 @1 | x2.14: 2 px 86 %, 3 px 14 % | whole x2 (87 % of fit) | 2 px 100 % |
| skyfire 560 x 336 | 1366 x 768 @1 | x2.29: 2 px 71 %, 3 px 29 % | sharp x3 -> x2.29 (whole would keep 77 %) | 1280 columns: 480 seam (38 %), rest solid |
| skyfire 560 x 336 | 1920 x 1080 @1 | x3.21: 3 px 79 %, 4 px 21 % | whole x3 (87 % of fit) | 3 px 100 % |
| skyfire 560 x 336 | 2560 x 1440 @1 | x4.29: 4 px 71 %, 5 px 29 % | whole x4 (87 % of fit) | 4 px 100 % |
| swarm 336 x 600 | 390 x 844 @3 | x3.48: 3 px 52 %, 4 px 48 % | sharp x4 -> x3.48 (whole would keep 74 %) | 1170 columns: 294 seam (25 %), rest solid |
| swarm 336 x 600 | 390 x 844 @2 | x2.32: 2 px 68 %, 3 px 32 % | sharp x3 -> x2.32 (whole would keep 74 %) | 780 columns: 252 seam (32 %), rest solid |
| swarm 720 x 430 | 1280 x 720 @1 | x1.67: 1 px 32 %, 2 px 68 % | sharp x2 -> x1.67 (whole would keep 36 %) | 1206 columns: 594 seam (49 %), rest solid |
| swarm 720 x 430 | 1920 x 1080 @1 | x2.51: 2 px 49 %, 3 px 51 % | sharp x3 -> x2.51 (whole would keep 63 %) | 1808 columns: 608 seam (34 %), rest solid |
| swarm 720 x 430 | 2560 x 1440 @1 | x3.35: 3 px 65 %, 4 px 35 % | sharp x4 -> x3.35 (whole would keep 80 %) | 2411 columns: 603 seam (25 %), rest solid |
| flap 256 x 400 | 390 x 844 @3 | x4.57: 4 px 43 %, 5 px 57 % | sharp x5 -> x4.57 (whole would keep 77 %) | 1170 columns: 234 seam (20 %), rest solid |
| flap 256 x 400 | 390 x 844 @2 | x3.05: 3 px 95 %, 4 px 5 % | whole x3 (97 % of fit) | 3 px 100 % |
| flap 640 x 360 | 844 x 390 @3 | x3.25: 3 px 75 %, 4 px 25 % | whole x3 (85 % of fit) | 3 px 100 % |
| flap 640 x 360 | 1280 x 720 @1 | x2.00: 2 px 100 % | whole x2 (100 % of fit) | 2 px 100 % |
| flap 640 x 360 | 1920 x 1080 @1 | x3.00: 3 px 100 % | whole x3 (100 % of fit) | 3 px 100 % |
| snake 360 x 640 | 390 x 844 @3 | x3.25: 3 px 75 %, 4 px 25 % | whole x3 (85 % of fit) | 3 px 100 % |

In whole mode every art pixel is one width. In sharp mode no column is
a doubled or dropped art pixel; at most one column per art pixel is a
bilinear mix of two neighbours
(`the_sharp_path_blends_only_one_seam_column_per_art_pixel`), so a
moving keyline keeps its weight and softens by one blended column
instead of jumping between 4 and 5 px.

## Performance

Measured once in headless Firefox (software rendering, SWGL, no GPU)
on this machine, Skyfire's `web-release` build (5.8 MB wasm after
`wasm-opt -Oz`; no web-sys feature added). Headless Firefox would not
shrink below 500 x 759 CSS px, so the page was 1500 x 2277 device px
at `layout.css.devPixelsPerPx` 3. That is still the sharp path for
Skyfire upright (a whole 4x would keep 0.78 of the fit): Sharp(5).
Script: `phone_shot.py` in the session scratchpad's `display-scale/`.

| Measure | Value |
| --- | --- |
| Frame interval over 180 frames, p50 / p95 / max | 16.6 / 33.3 / 34.2 ms |
| One nearest draw of a 256 x 504 frame to 1170 x 2304 (the whole path) | 2.6 ms |
| The sharp path's two draws (nearest to 1280 x 2520, then smoothed to 1170 x 2304) | 11.4 ms |

So in software rendering the sharp path costs about 8.8 ms a frame
more than one draw, and p95 frames already miss 60 Hz on this setup.
There is no baseline run of the old display, so the frame times show
the cost but not the change. A phone with a GPU-backed 2D canvas
should be much cheaper, but that is not measured: it is the first
human check below. If it shows dropped frames, the cheap fallback is
to skip the second draw when the frame did not change, or to accept
whole mode on more screens by lowering `WHOLE_SHARE`.

The capture itself (one row through the `TOUCH AND DRAG` text) shows
white runs of 8 and 9 px for 2-pixel text (2 x 4.52) and every
blended run 1 px wide: at most one seam column per edge, as
`the_sharp_path_blends_only_one_seam_column_per_art_pixel` models.

## Phone size checks

`touch::phone::css_per_px` (text floor 8 CSS px, targets 24 and 44 CSS
px) modelled the fitted scale on a 390 x 844 phone. On that phone at
DPR 3 the upright canvases that go whole are the 376 x 640 ones
(3.11 -> 3, 96 % of the fit's width) and the 360 x 640 grid games
(3.25 -> 3, 92 %); the others take the sharp path and keep the fit.
So the checks overstated a whole-mode canvas's text and targets by up
to 9 % (the threshold's bound).

Fixed here: the pure rule (`WHOLE_SHARE`, `Scaling`, `Shown`,
`shown`, `shown_logical`) moved from `sandbox_ui::display` to
`touch::shown` (sandbox-ui depends on touch, not the other way;
`display` re-exports it, so nothing else changed). `css_per_px` now
asks `shown_logical` for the box on the phone held the layout's way
at `PHONE_RATIO` 3 (390 x 844 phones are 3x screens) and divides the
smaller of its sides by the canvas's. Sharp-path canvases keep their
old numbers (Skyfire 256 x 504: 1.523); 376 x 640 goes 1.037 -> 1.0
and 360 x 640 1.083 -> 1.0. Tests: `a_wide_portrait_canvas_needs_scale_two`
updated (capitals 7.0 and 14.0 CSS px), new
`sizes_follow_the_shown_scale_not_the_fit`. Every game's kit tests ran
against the new scale (see the summary for the result).

## Tests

- `display`: `real_screens_get_their_scaling_on_whole_device_pixels`
  (23 screens: phones at DPR 2, 2.625 and 3 both ways up, desktops
  1280 x 720, 1366 x 768, 1920 x 1080, 2560 x 1440, and hi-bit's fine
  frame), `the_sharp_path_blends_only_one_seam_column_per_art_pixel`,
  `the_cut_sits_in_the_empty_band_of_real_screens`,
  `exact_multiples_and_tiny_windows_still_show`,
  `the_logical_box_is_the_device_box_over_the_ratio`,
  `the_desktop_sprite_sits_on_the_box`,
  `the_sharp_texture_is_each_pixel_made_a_block`.
- `pointer`: `every_canvas_pixel_round_trips_through_the_shown_box`
  (10 screens), `a_fine_canvas_maps_to_logical_pixels`, the letterbox
  test on the new box.
- `touch::phone`: `sizes_follow_the_shown_scale_not_the_fit` (new);
  `a_wide_portrait_canvas_needs_scale_two` and `widgets::checks`'
  `check_text_holds_the_phone_floor_and_the_font` now expect 7.0 CSS
  px capitals on 376 x 640, not 7.26 (a deliberate change of the
  behaviour they pin).

## Human checks

- On a real phone (DPR 3, for example a 390 x 844 one): Skyfire and
  Flap upright take the sharp path. Look at a keyline moving slowly
  across the screen (a pickup drifting, the ship sliding): it must
  keep its weight, with no 4 and 5 px beat, and the seams must not
  read as blur at arm's length. Turn the phone: the box and the touch
  controls must follow.
- On a 2x phone or a 1920 x 1080 desktop window: Skyfire is whole
  (3x); pixels must look identical in size, the bars a little wider.
- Resize a desktop window slowly across a threshold: the mode switch
  must be clean (no stale texture, no offset sprite).

(this plan was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
