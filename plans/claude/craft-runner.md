# Runner craft pass (wave A3)

Keep the rules; raise Runner's art, juice, HUD, text, touch, music
wiring and evidence to the collection kit (`plans/claude/collection-kit.md`,
table 3.3) and the pixel craft principles (`plans/claude/pixel-principles.md`),
and fix the audit's gaps (`plans/claude/collection-audit.md`, Runner).

## Gaps found (before)

- audit: landscape plays in a strip: a 640 x 360 canvas round a
  360 x 200 field (56 % of the width), so on a phone on its side the
  run is small and the 12 x 18 robot tiny.
- audit: the title logo and legend sat straight over the moving field
  and fought it.
- audit: no run-cycle detail (four one-layer frames), no landing dust,
  no pop-up on gems.
- observed: the crash drew the old `Burst` (`FIRE`); the mountains and
  hills were sampled at fractional scroll, so their outlines re-shaped
  as they moved; the silver robot sat within 1.1:1 of the bright sky in
  grey.
- observed: TAP OR PRESS SPACE on every input, help at scale 1, no
  music, no attract demo (the autopilot lived in the core's tests), no
  reduced motion, no tap guard, no kit tests.

## What changed

- Core (`crates/runner-core`): the tests' look-ahead pilot is now the
  public `autopilot(&Run, apex) -> Pilot` (pure; `full_apex_steps`),
  tested to clear 1800 steps of four seeds. No rule or constant
  changed.
- Layout: landscape is now 512 x 288 round the same 360 x 200 field
  (70 % of the width, was 56 %): on a 844 x 390 CSS phone the field
  shows at 480 x 267 CSS px, was 390 x 217, and the whole-number
  display scale is 4 device px per art px on a DPR 3 phone. SCORE,
  BEST and DIST under the field; sound, GEMS, help and DUCK down the
  left; pause, SPEED, help and JUMP down the right (64 x 132 thumbs).
  Portrait unchanged in shape.
- Art (`sprites.rs`, `sprites/cast.rs`, drafted on a preview sheet from
  shared parts, hand-corrected at 1x and 4x): the robot is a two-layer
  actor (a navy, blue and sky shell; a teal, mint and white visor,
  antenna bulb and chest light), 16 x 22 on its 12 x 18 box and
  16 x 12 ducking on 12 x 10: a six-frame run by distance (contact,
  down, passing for each leg, the far leg in shade, the body bobbing a
  pixel), a two-frame breath while it waits, rise and fall poses, a
  landing crouch held 5 steps, a two-step duck. Flyers are orchid
  bat-things with an eye and a fang, 20 x 13 on 16 x 9, beating
  through four held poses, out of step. Gems are rubies, 10 x 10 on
  8 x 8, turning through four frames with a glint. Landing and
  take-off dust (three held frames), shrubs on the hills, stone blocks
  laid from a brick tile anchored to the block with a lit top and left
  and a black keyline.
- Backdrop, by depth: sky blue over a dithered haze band; clouds at
  1/16 of the ground's scroll; a far range at 1/8, a world-locked
  checker of sky and haze with snow near its peaks (paler and lowest in
  contrast); a middle range at 1/4, lavender shade, pale sunlit faces,
  snow down to a ragged line; green hills at 1/2 with a darker checker
  at their feet; the ground at full speed, keyed in black with the
  darkest darks. Each layer's offset is a whole-pixel share of the
  ground's whole-pixel scroll and each skyline is a function of whole
  layer pixels with clean 1:1, 1:2 and 2:1 slopes, so a layer only
  slides as one rigid piece (`the_backdrop_slides_in_whole_pixels_as_one_piece`).
- Juice: a crash into a stone or a flyer stops the field 6 steps,
  shakes it 2 px over 12 (field only), flashes through the gate, throws
  a medium sized blast (`draw_sized`, gold flare, blue shell debris)
  and shows the robot white 4 steps, then blinking; a fall jolts 1 px.
  Gems throw sparks and one pop-up over the robot's head counts a row
  up (+10, +20, +30). All honour `Motion`.
- Screens: `title_card` with a legend (stone, flyer; the gem line
  drops when the card is cramped) and the robot breathing under it; an
  attract demo after 10 s idle, silent, keeping no best; `game_over`
  with score, best, NEW BEST and the restart line in the input's
  words; a pause box with `Prompt::pause` and a MOTION switch (R or a
  tap); `TapGuard` after a demo and a game over; SOUND OFF on a still
  plate.
- Sound and music: `songs.rs` placeholder (`compose::demo::sheet`),
  wired with `GameMusic` and `cues::apply`: title on the ready screen
  and in the demo, the stage while running, the hurry once the run is
  75 % up its speed ramp, start, clear (every 500 m), best and over
  jingles; ducking under `hit` and `fall`.
- Tests: `game/tests/kit.rs` (art, sizes, master colours, stand-out,
  colour-blind and grey pairs, one grid, budgets, text, prompts, game
  over, targets, mute, still HUD under a shake, flash rate, effects,
  music) and the `evidence` writer; game tests for the demo, juice,
  dust and pop-ups, the motion switch, the music cues and the backdrop.

## Evidence

`evidence.sh runner`, before (base 7bfba9a, a snapshot built in the
scratch folder) and after (this branch):

- before: 20 screens, pictures only, 0 FAIL but nearly nothing measured
  (no evidence test: no text record, targets, sheets, strips, effects,
  music or grey pairs).
- after: 56 screens (14 per layout and input), 0 FAIL, 0 NOTE, nothing
  unmeasured. Field colours 12 to 28 (budget 32); 0 off master, 0
  blends, render scale 1, one grid on every screen; smallest capital
  9.33 CSS px (floor 8); worst text contrast 4.93; smallest target 44.0
  CSS px. Knock strip worst second 3 flashes (limit 3); run strip 0.
  Grey pairs: 16 measured, lowest 1.70 (robot against the range's
  lavender shade), then 2.09 (grass, hill foot). Hue report: 0 of 12
  sub-palettes only darken.
- looked at: every screen in both layouts, the cast sheet at 1x, 4x
  and grey, the run strip, and 4x crops of the busiest scene. The first
  look found the far range's body vanishing into the haze band (only
  floating white wedges showed), the knock's blue fireball merging with
  the robot, gold gems too near the pale stone under tritanopia, the
  pop-up drawn over the robot and the SPEED value overflowing its box;
  each is fixed above.

## Kit gaps

- `juice::check_still` demands every pixel of a named HUD rect to hold
  still, so text drawn over the field (SOUND OFF) must sit on its own
  plate to pass; a check by glyph pixels would let outlined text pass.
- `title_card` drops the last legend line when cramped without saying
  so; a game cannot ask it to shrink the tagline first.

## For the integrator

- README (Runner entry): the attract demo, reduced motion (R or the
  pause box), music, and the new landscape layout (512 x 288).
- `web/shots.sh`: the landscape canvas is now 512 x 288; regenerate
  Runner's site pictures (suggested shots `landscape-touch-scene
  portrait-touch-ready landscape-touch-hit`).
- xtask Runner keys/about: add R for reduced motion.

## Human checks

1. On a phone on its side at arm's length: does the robot read at a
   glance, and does the run feel bigger than before?
2. Does the parallax read as depth (far range calm, hills nearer)
   without any layer stuttering or shimmering as it scrolls?
3. Is the crash's stop, shake and flash strong enough without being
   harsh, and gone with reduced motion?
