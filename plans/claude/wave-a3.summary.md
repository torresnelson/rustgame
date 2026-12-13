Finish wave A3: Tanks, Hopper, Runner and Bricks

- Brings the third four games of the collection craft pass
  (`plans/claude/collection-kit.md`, phase 3) onto the kit in one
  branch: each game's craft pass, the music agent's steam soundtracks
  (`songs-a3-hr` for Hopper and Runner, `songs-a3-bt` for Bricks and
  Tanks), and the integrator's edits to `README.md`, `xtask`,
  `web/shots.sh`, `web/shots/`, two core crate descriptions, the
  `rustgame-critique-evidence` skill and the kit plan. Both song
  branches merged onto master (7bfba9a) without a conflict.
- Tanks (`plans/claude/craft-tanks.md`): hand-drawn tanks in eight
  headings, two layers each (player one a round turret and one long
  gun, player two a square turret and two short guns, so they differ
  by shape before colour), two tread frames; shells with a white-hot
  core in a reserved magenta rim and a short trail; a muzzle flash,
  smoke off a wreck, gold medals per round; a lawn of hashed grass
  tiles and sand-brick walls drawn as one lit piece with a dithered
  shadow that moves with the shake. A hit throws a large sized blast,
  stops the field 6 steps, shakes it and flashes it (gated); shells
  turning off a wall throw brick chips. Stat boxes with `hud_label`,
  44 px mode and START buttons, a pause box with MOTION (R) and MENU
  (Q), an attract demo of the computer against itself. `tanks-core`
  is untouched.
- Hopper (`plans/claude/craft-hopper.md`): re-themed as a steam
  railway yard at night with a clockwork frog, ore carts and little
  engines on the tracks, barges and floating crates on the canal. A
  rule change in `hopper-core`: `NESTS` 4 nests (was 5 fixed slots)
  ride cargo lifts that slide `LIFT_SPEED` 0.3 px a step times the
  level's speed factor and turn round on each fill; a miss between
  lifts or a filled nest costs a frog (`Missed`), as the hedge or a
  filled slot did. Points, level clear and the landing window are
  unchanged. The public `hopper_core::autopilot` makes 960 crossings
  in its test and loses 2 frogs. New canvases (landscape 480 x 280,
  portrait 284 x 560), both a whole 4 device px a canvas px on a
  390 x 844 phone; a hurry under 600 steps (whistle, blinking gauge,
  faster music); hit-stop, shake, a gated flash, nest sparks and
  pop-ups; END GAME and reduced motion in the pause box; a demo.
- Runner (`plans/claude/craft-runner.md`): landscape is now 512 x 288
  round the same 360 x 200 field (70 % of the width, was 56 %); a
  two-layer robot with a six-frame run, breath, rise, fall, landing
  and duck poses; orchid flyers, turning ruby gems, landing dust;
  five parallax layers that each slide in whole pixels as one piece.
  A crash stops, shakes and flashes the field (gated) with a medium
  sized blast; gems throw sparks and pop-ups. `title_card` with a
  legend, `game_over`, MOTION (R), a demo through the now public
  `runner_core::autopilot`. No rule or constant changed.
- Bricks (`plans/claude/craft-bricks.md`): glazed tiles that crack as
  they wear down, iron straps that count a tough tile's hits, a
  cast-iron block with rivets, a brass sled with copper bumpers and a
  firebox, a white-hot 8 x 8 ball keyed in black (the old screen-fixed
  dithered glow is gone); enamel ramps that shift hue replace three
  flat ones. Shards, pop-ups, sparks; a lost ball fizzles, freezes and
  shakes; a cleared wall freezes under a gated flash. Its first sound
  effects (13, mute on M and a speaker button) and music; a demo
  through the new `bricks_core::autopilot`; `title_card`,
  `game_over`, MOTION (R) and END GAME in the pause box. No rule
  changed. The old steel brick's glint and the capsule paddle, close
  to one famous brick-breaker's look, are gone.
- Behaviour changes: Tanks plays the match again on a tap, enter or
  space after a match (Q goes to the menu), and its hit-stop adds 6
  steps to each round's end; Hopper's nests move (above); Runner's
  landscape canvas grows; Bricks makes sound.
- Integrator edits: README entries for all four, their controls
  (Tanks' rematch, Q menu and R; Bricks' M and R; Runner's R; Hopper's
  R, END GAME and demo), the `hopper-core`, `runner-core` and
  `bricks-core` crate lines (autopilots); `bricks-core` and
  `runner-core` descriptions name their autopilot; xtask Bricks keys
  (M, R), Runner keys (R), Tanks keys (Q, R), Hopper blurb ("Hop a
  clockwork frog over rails and a canal to sliding nests.") and about;
  `web/shots.sh` lines for the four (Tanks `landscape-touch-busy
  portrait-touch-duo portrait-touch-ready`, Hopper `landscape-busy
  portrait-playing landscape-ready`, Runner `landscape-scene
  portrait-ready landscape-hit`, Bricks `landscape-busy
  portrait-cracked landscape-ready`; Hopper's, Runner's and Bricks'
  screenshot tests name no input) and their 12 site pictures
  regenerated, none removed; the critique-evidence skill no longer
  lists Bricks as silent and names the new autopilots; the kit plan
  gets "Wave A3 kit gaps".

## Evidence, before and after

`evidence.sh <game>`, before each craft pass (from its plan) and on
this branch (`wave-a3/<game>/` in the session's scratch folder):

| Game | Before | After |
|---|---|---|
| Tanks | 18 FAIL (off master); 18 screens, pictures only | 0 FAIL; 36 screens; field colours 9 to 21; smallest capital 8.12 CSS px (landscape); contrast 4.93; target 44.0 CSS px; hits strip worst second 3; 10 effects (peaks 0.21 to 0.45); 6 tracks; 12 grey pairs, lowest 1.60 (player two against a grass blade); 2 flat-ramp NOTEs (shell, medal) |
| Hopper | 0 FAIL; 18 screens, pictures only | 0 FAIL; 48 screens; field colours 23 to 27; smallest capital 9.33 CSS px; contrast 7.86; target 45.3 CSS px; hit strip worst second 3; 10 effects (0.23 to 0.45); 6 tracks; 24 grey pairs, lowest 2.02 |
| Runner | 0 FAIL; 20 screens, pictures only | 0 FAIL; 56 screens; field colours 12 to 28; smallest capital 9.33 CSS px; contrast 4.93; target 44.0 CSS px; knock strip worst second 3; 12 effects (0.13 to 0.45); 6 tracks; 16 grey pairs, lowest 1.70 |
| Bricks | 0 FAIL; 14 screens, pictures only; silent | 0 FAIL; 40 screens; field colours 17 to 28; smallest capital 10.92 CSS px; contrast 4.93; target 44.0 CSS px; loss strip worst second 3; 13 effects (0.28 to 0.42); 6 tracks; 23 grey pairs, lowest 1.73 |

"After" measures everything: 0 off master, 0 blends and one grid on
every screen, grey pairs included.

## Music

- Four steam-band soundtracks (`compose::steam`), six tracks each (a
  title loop, a stage loop whose hurry plays faster, and start, clear,
  game over and best jingles), replacing the craft branches'
  placeholders; music peaks 0.27 to 0.30 (limit 0.35).
- Tanks: D major, 129 / 150 / 189 BPM (title, stage, hurry at match
  point); the stage has two layers (the band, then the engine's drums
  from round three; level three plays the same two), since the tuba
  and kick alone are too deep for a phone and a third would break the
  8 MiB budget (sheet 2,018,309 samples, 3.8 % under). Ducks under the
  explosion.
- Hopper: E flat major, 120 / 133 / 171 BPM. One stage stem: four
  layers were over `MUSIC_BUDGET`, so `Cue::Stage(1..4)` clamps to it.
- Runner: A major, 129 / 150 / 189 BPM; the hurry at 75 % up the speed
  ramp; the clear jingle comes every 500 m, so it is short (1.1 s) and
  quiet.
- Bricks: F major, 129 / 138 / 171 BPM; the hurry with 4 tiles left.
- Each passes the kit's `check_sheet`, `check_loops`, `check_repeat`,
  `check_memory` and `check_mix` against the game's real `sounds()`.

## Kit gaps found

Recorded in `plans/claude/collection-kit.md`, "Wave A3 kit gaps"; none
fixed on this branch.

- `juice::check_still` needs a helper drawing one state with and
  without a shake, at the same step, and wants a whole named HUD rect
  still (text over the field needs a plate).
- `measure::check_stand_out` takes threats only and one ground list
  for every threat.
- `evidence.sh` needs a git repository (`git rev-parse`).
- `widgets::title_card` silently drops a legend line when cramped.
- The attract overlay's DEMO plate is a saturated blue.
- The pause button's `>` glyph is lighter than its `II`.
- `widgets::draw_box` titles are scale-1 text not marked as labels.
- `cvd::check_pairs` cannot record an accepted near miss (Tanks'
  tritan 1.43:1, player two's salmon against the shell's rim).

## Deferred

- The kit gaps above.
- Hopper's landing-page shelf icon (`picture` in xtask) still shows
  the old road and river; the yard's pictures in `web/shots/` are new.
- No stage layers in Hopper's soundtrack and only two in Tanks', for
  the music budget.
- `web/shots/` for the games outside waves A1 to A3 still predate the
  kit (a full `web/shots.sh` run changes them; this branch keeps only
  its four games' pictures).

## Human checks (ranked)

1. Hopper on a phone at arm's length: does the frog read at once
   against the carts, barges and crates, does a moving nest feel fair
   to hop into, and do the lifts turning round after each nest read as
   a rule and not a glitch, without the legend?
2. Tanks upright with two players: do the two tanks read apart by
   turret and guns before colour, and can you tell where each gun
   points at every heading, diagonals included?
3. Bricks on a phone: do a strapped tile (two hits) and a
   cross-strapped tile (three) read as one tile each, do the cracks
   read as damage, and does the 8 px ball stay easy to follow at top
   speed over the gold and green rows in daylight?
4. Runner on a phone on its side: does the robot read at a glance,
   does the run feel bigger than before, and does the parallax read as
   depth without any layer stuttering or shimmering?
5. Tanks, a rally of bank shots: do the shells stay visible against
   grass, walls and the blast, and do the brick chips read as a bounce
   rather than a pickup?
6. A loss in each game (tank hit, frog knocked, robot crash, ball
   lost): do the stop, shake and flash feel earned and like one beat,
   and is the field calm with MOTION: LESS?
7. Hopper's hurry (whistle, blinking gauge, faster music): does it
   start early enough to matter and not nag?
8. The four steam soundtracks on a phone speaker over five minutes: do
   the loops wear, and does Runner's clear jingle every 500 m stay out
   of the way?

## Stats

- 23 commits over master (7bfba9a) with this record, 17 of them not
  merges; before the integrator's edits, 51 files changed, 12 925
  insertions, 4 068 deletions.
- Per game (game and core crates, songs apart): Tanks +2752 -684,
  Hopper +3537 -1832, Runner +2420 -885, Bricks +2123 -667; songs 323
  to 349 lines each.
- Full checks (`checks.sh`): fmt, clippy, test, docs, clippy-wasm32
  and build-wasm32 pass; 3589 tests passed, 0 failed. This is
  Runner's first full run after its last fmt fix.

(this summary was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
