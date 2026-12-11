# Arena craft pass (wave A1)

Keep the rules; raise art, juice, HUD, text, touch, music wiring and
evidence to the collection kit (`plans/claude/collection-kit.md`,
table 3.3), and fix the audit's defects
(`plans/claude/collection-audit.md`, Arena).

## Gaps found (before)

- observed: every actor drawn at its hit circle (robot 10 px, slimes
  12, turrets 12, bits 8) on a 336 x 256 floor: slimes, blobs and
  turrets read as dots; one flat 3-colour sprite each, no keyline.
- observed: the drone was the robot's blue, the blob wore the turret
  shots' orchid, the brute the robot's greys: friend, foe and danger
  shared hues.
- observed: portrait left the lower 40 % of the canvas black but for
  two faint rings; landscape help at scale 1 with key words on touch
  screens; HUD labels at scale 1 in portrait (7.3 CSS px capitals);
  "TAP OR PRESS ENTER", "TAP TO PLAY" on every input.
- observed: a kill drew 8 one-pixel sparks and nothing else: no
  pop-ups, blasts, shake, hit-stop or gated flash; a x4 multiplier or a
  brute down landed silently on screen.
- observed: no music, no tap guard, no reduced-motion switch, no kit
  tests; the game over panel had no best line.

## What changed

- Art (`sprites.rs`, palettes in `palette.rs`): every actor redrawn as
  one or two `.abc` layers over unchanged hit circles, art up to 4 px a
  side larger (`check_sizes`, even margins):
  - robot 16 x 16 (box 10): steel body `[NAVY, GREY, SILVER]` with a
    trim layer `[BLUE, SKY, WHITE]` (visor, chest lamp, antenna and
    glints); front, back and side poses with a 4-frame walk that plays
    only while it moves; its gun pre-drawn east, south-east and south
    (flipped for the other five headings), behind it when aiming up.
  - slime 16 (box 12): green jelly, 4-beat bounce (rest, squash, rest,
    stretch) with eyes and a gloss streak; drone 14 (box 10): red
    hover-eye under a 4-frame steel rotor that bobs; blob 20 (box 16):
    violet jelly with two nuclei (it splits in two), 4-beat wobble; bit
    10 (box 8); turret 16 (box 12): bronze plate and dome with blinking
    corner lamps, its barrel the gun art in 8 headings; brute 26 (box
    22): teal armour with steel bolts, three frames by armour left
    (whole, cracked, broken), its core looking at the robot.
  - pickups 14 (box 12): one gold frame, an inset in the power's colour
    and a white sign (bolt, three shots, heart); bolts a 5 px gold
    diamond; turret shots 6 px round, magenta rim, white core, pulsing.
  - Every actor keyed in black, with a black drop shadow down and right.
  - Drafted by a preview script (scratch only), reviewed and corrected
    by hand on 1x and 4x sheets on every floor tone and in greyscale.
- Danger hues: MAGENTA and ORCHID are the turret shots' alone
  (`palette::DANGER`, `check_reserved`); the blob moved to
  `[INDIGO, LAVENDER, ICE]`, the drone to reds, the brute to teals.
- Juice: blasts sized to what went down (`draw_sized`: S for slimes,
  bits and drones, M for blobs and turrets, L for brutes and a hit on
  the robot) in green goo, violet jelly or fire; the points of each
  kill pop up at the multiplier then in force (white, gold from x2,
  lime from x4), stacked apart; a rising multiplier pops `X3` over the
  robot with a new `multi` chime; sparks off a brute's armour on each
  hit; hit-stop 6, shake 3 px over 14 steps and a gated flash when the
  robot is hit, hit-stop 4 and shake 2 px when a brute goes down. All
  honour `Motion`. Kills are found by comparing the enemies before and
  after each step (`game::gone`), so the rules stay untouched.
- Screens: `title_card` over the empty arena (logo, "MOVE AND FIRE
  APART", a legend of slime, turret and the two power-ups on their
  beats, the start prompt, the best); `game_over` with score, best, NEW
  BEST and the restart line in the input's words; the pause box with
  `Prompt::pause` and a MOTION switch (tap, or R on keys; saved);
  `TapGuard` on every screen change.
- HUD: `stat_box` everywhere; portrait now shows SCORE, WAVE and LIVES
  on top, MULTI and BEST under the arena, and two thumb decks (a dim
  plate, the stick's reach ring, four ticks, MOVE and AIM at scale 2)
  filling the lower part; landscape shows the keys' help at scale 2 for
  keys and mouse, and the thumb decks for touch, in the same space.
  Power-ups show as their pickup art and a bar running down instead of
  scale-1 words.
- Music: `songs.rs` placeholder (`compose::demo::sheet`), wired with
  `GameMusic::new(cues::tracks(&songs::songs()))`; `Game::cue()` maps
  title, stage (a layer every three waves), hurry (multiplier x4 and
  up, or a brute on the floor) and silence on game over; jingles
  start, clear (wave clear), over, and best in its place when the
  sheet has `best`; music ducks under `player_hit`, `death` and
  `split` (never `shot`), as the music agent asked. Each jingle
  replaces its effect: the `over` effect is gone, the `clear` chime
  no longer plays, and `start` only marks the sound switch coming on.
- Tests: `game/tests/kit.rs` with the kit's art, reserved hue, screen,
  text, prompt, game over, target, mute, stand-out, colour-blind, flash,
  effects and music checks, the juice, the pause switch and the tap
  guard, plus the `screenshots` and `evidence` writers over one
  screenshot set (both layouts, keys and touch, 6 screens each).

## Evidence

- Before (c3ef1ab, run on an exported copy): 0 FAIL, 14 screens
  measured as pictures only (field colours 15 to 29); text, targets,
  sheets, flash strips, effects and music "not measured".
- After: 0 FAIL, nothing unmeasured. 24 screens (both layouts, keys and
  touch), field colours 18 to 30 (budget 32), 0 off master, 0 blends,
  smallest capital 8.5 CSS px (landscape) and 14.5 (portrait), worst
  text contrast 4.65, smallest target 53.6 CSS px (landscape) and 45.6
  (portrait); art sheet `cast` 19 entries, 46 frames, all checks pass;
  hit storm 5 flashes in 120 steps, worst second 3 (limit 3); 14
  effects in range (peaks 0.12 to 0.44); music sheet, loops and memory
  pass.
- Colour-blind sheets (`-deutan`, `-protan`): slime, drone and turret
  all fall to olive under deuteranopia; they stay apart by shape (a
  round jelly with eyes, a rotor, a square plate with a barrel), and
  the robot and the turret shots stay apart from all of them by
  luminance (`cvd::check_pairs`).
- To keep threats at 3:1 on the floor and the robot apart from the
  slime for colour-blind players, the floor moved one step darker
  (`[BLACK, SPACE, DUSK]`) and the slime to `[SLATE, FOREST, GREEN]`.

## Kit gaps and ideas

- Attract demo skipped (user decision): Arena has no core autopilot. A
  simple one (walk away from the nearest enemy, aim at it) would let it
  join the others; it belongs in `arena-core` with seed tests.
- The kit has no helper for "what went down this step" when a core
  reports kills only as sounds; Arena matches enemies by kind and
  distance in the game crate (`gone`). A core `Event` list of kills
  with positions would be sturdier, but is a core change.
- `Sparks::PLATED` and `draw_sized` take canvas positions; a shaken
  field passes its moved origin itself (as here); an origin argument
  like `Popups::draw_offset` would match.

## For the integrator

- README (Arena entry): "Hand-drawn robot with front, back and side
  walks and every enemy in its own idle (bouncing slimes, spinning
  drones, wobbling blobs, cracking brutes); sized blasts, score pop-ups
  at the multiplier, hit-stop, shake and a gated flash when hit; music
  with a hurry for a long streak; thumb decks in portrait; reduced
  motion in the pause box (R)."
- `xtask/src/main.rs` GAMES text: unchanged rules.
- `web/shots.sh` / `web/shots/`: the screenshots test now saves
  `arena-<layout>-<keys|touch>-<screen>` for ready, playing, banner,
  paused, muted, over (was `arena-<layout>-<screen>`); pick
  `landscape-touch-playing` and `portrait-touch-playing` for the site.
- `songs.rs` is a placeholder; take the music agent's file. Arena plays
  `best` when the sheet has it (`game::cue_names`).

## Wave A1 final (kit fix 2)

Merged on `wave-a1` with the music agent's `songs.rs` (`songs-a1b`)
over the placeholder; its tests (sheet, loops, memory, repeat, deep
bass, `check_mix` of `kill` and `shot` against `sounds::sounds()`)
pass. Kit fix 2 follow-ups:

- Brute sparks draw with `Sparks::draw_offset(canvas, view.origin,
  floor_px(pos), ..)`: seeded from the floor position, so a jolt of the
  shake no longer changes the pattern (it was seeded from the shaken
  canvas position).
- Blasts draw through `SizedBlast::draw_offset` at the shaken origin.
- LIVES is a `widgets::life_box` of small robots; `draw_lives` is gone
  (the row sits where the value goes, `X<n>` when full).
- `web/shots/arena-1.png` and `-2.png` are `landscape-touch-playing`
  and `portrait-touch-playing`.

`evidence.sh arena`, final (after the music wiring and the follow-ups):
0 FAIL, nothing unmeasured; 24 screens, field colours 18 to 30 (budget
32), 0 off master, 0 blends; smallest capital 8.5 CSS px (landscape)
and 14.5 (portrait); worst text contrast 4.65; smallest target 53.6
CSS px (landscape) and 45.6 (portrait); art `cast` 19 entries, 46
frames, pass; hit strip 5 flashes in 120 steps, worst second 3; 14
effects, peaks 0.12 to 0.44; music 6 tracks (7 with the hurry), peaks
0.20 to 0.27, sheet, loops and memory pass.

## Human checks

1. On a phone at arm's length in portrait: do slimes, blobs, drones,
   turrets and the turret shots read apart at a glance in a busy wave,
   and does the robot's facing read while walking?
2. A x4 streak and a brute going down: do the pop-ups, blasts, chime,
   hit-stop and shake feel earned without hiding the shots, and is the
   floor calm with MOTION: LESS?
3. Portrait thumb decks: do the MOVE and AIM decks invite the thumbs to
   the right places, and does the lower screen still feel empty?

(this plan was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
