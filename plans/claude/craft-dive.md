# Dive craft pass (wave A2)

Keep the rules; raise Dive's art, juice, HUD, text, touch, music wiring
and evidence to the collection kit (`plans/claude/collection-kit.md`,
table 3.3), and fix the audit's gaps (`plans/claude/collection-audit.md`,
Dive).

## Originality: a question for the user (not redesigned)

Dive's roster follows one famous formation-diving cabinet closely, in
the rules crate rather than the art:

- three insect kinds by row (bottom two rows, a second row, a top row of
  commanders), the commanders taking two hits and diving with escorts
  from the row under them;
- the points are that cabinet's own table: 50/100, 80/160 and 150/400
  (in formation / diving);
- a bonus stage of fly-pasts every few stages with a perfect bonus;
- before this pass the commander also turned from green to purple on its
  first hit, that cabinet's signature.

This pass changes only what is art: the hit commander now shows a
cracked shell glowing gold (shape and colour, no purple), the title
legend names the kinds instead of printing the point table, and the
three insects are drawn as Dive's own (a glowing teal moth, a gold wasp,
a stag-jawed beetle). The points, the escort rule and the stage rhythm
are rules and stay. **Question:** should `game-designer` give Dive its
own point table and commander behaviour (for example a commander that
splits, shields or calls a wave instead of the escort dive)? A rule
change, so not done here.

Also for the collection: Swarm (wave A1) already uses wasps, beetles and
a moth. Dive's are in space and drawn differently, but two insect casts
in one collection may be worth a decision.

## Gaps found (before)

- audit: ships and divers single one-layer 16 px sprites with two
  frames, no wing beats to speak of; the planet the only scenery.
- audit: game over showed GAME OVER and the score only (no best, TAP TO
  PLAY to keyboard players), the stage banner a plain plate.
- audit: no hit-stop or pop-up for big kills; a hit commander shown by
  colour alone.
- observed: landscape help at scale 1 (6.3 CSS px capitals on a phone),
  "TAP OR PRESS SPACE" on every input; no music, no attract demo, no
  reduced motion, no tap guard, no kit tests.

## What changed

- Core (`crates/dive-core`): `autopilot(&Field, step) -> Held` for the
  attract demo only (weighs each column by the bullets and divers coming
  down on it, keeps to safe ones, lines up under the lowest enemy and
  fires when one is overhead), with tests: seeds 1 to 4 score at least
  1000 and last 1200 steps; pure; flies out from under a bullet. No rule
  or constant changed.
- Art (`sprites.rs`, `sprites/cast.rs`): every actor a two-layer `.abc`
  stack keyed in BLACK by the blitter. Moth, wasp and beetle 20 x 18 on
  16 x 16 boxes; the ship 20 x 20 on its 12 x 12 box in three bank poses
  (the dipping wing lit, the lifting one in shade), over a three-frame
  flame; shots 4 x 12 needles; bullets 6 x 8, round, white core,
  pulsing. Moths beat their wings through four held poses (open, half,
  shut, half), wasps buzz (out, up, back, up) with stepping legs, beetles
  walk with their cases shut and fly with them open; a hit beetle shows
  cracks glowing gold and scorched jaws. Beats are offset by slot and
  twice as fast in flight. Drafted from mirrored halves on a preview
  sheet in the scratch folder (1x on four grounds, 4x, grey), then the
  shade side and details corrected by hand: the first beetle read as a
  flat green blob with a gold stick, redrawn as two domed cases, collar,
  head and a ring of pincers; the moth's body zigzag replaced by
  segment bands.
- Colours: ship steel and blue, moths teal, wasps gold, beetles crimson
  with gold cracks; PURPLE, MAGENTA and ORCHID reserved for enemy
  bullets (`check_reserved`).
- Backdrop: three sky bands with dithered seams, three star layers, gas
  clouds (solid heart, dithered fringe, moved in 2 px steps so the
  checker stays fixed to them), and a planet a stage in turn: a violet
  giant in a ring or a rust world with a moon. The giant's middle tone
  is DEEP_VIOLET, no sky band's (with DUSK it vanished into its band
  and the disc read as two loose pieces). Every backdrop tone is
  one the swarm stands out on 3:1 (`GROUNDS`).
- Juice: an insect shot down shows as a white silhouette 3 steps, then a
  small burst; a beetle's first hit throws gold sparks, its second a
  medium shell burst, a 3-step stop and its points popping up (scale 2,
  rising; every points pop-up the rules ask for); a lost ship stops 6
  steps, shakes 3 px over 14 steps (field only) and flashes through the
  gate. All honour `Motion`.
- Screens: `title_card` with the swarm's legend and a bullet to dodge;
  `game_over` with score, best, NEW BEST and the restart line in the
  input's words; a pause box with `Prompt::pause` and a MOTION switch
  (tap, or R); the attract demo after 10 s idle; `TapGuard` on every
  screen change; stage banners flanked by beetles, the bonus stage by
  moths.
- HUD: `stat_box`es, lives through `life_box`, help at scale 2 (keys or
  touch words by input), the portrait pad at scale 2.
- Sound and music: `songs.rs` placeholder (`compose::demo::sheet`),
  wired with `GameMusic`, `cues::apply`, start, clear, over and best
  jingles; a hurry for the last 4 enemies of a stage, held by `Follow`;
  ducking under `hit` and `boom`. The `start`, `over` and `stage`
  effects are replaced by jingles.
- Tests: `game/tests/kit.rs` with the kit's art, screen, text, prompt,
  game over, target, mute, stand-out, colour-blind, flash, effects and
  music checks, the juice, demo, pause switch, bank and tap guard, and
  the `screenshots` and `evidence` writers (both layouts, keys and
  touch, 7 screens each).

## Evidence

`evidence.sh dive`, before (master) and after (this branch):

- before: 16 screens, keys only, 0 FAIL lines but nearly nothing
  measured: no text record, no touch targets, no art sheets, no flash
  strip, no effects, no music (no `evidence` test).
- after: 28 screens (7 per layout and input), 0 FAIL lines, nothing
  left unmeasured. Field colours 20 to 29 (budget 32), 0 off master,
  0 blends, render scale 1; smallest capitals 8.12 CSS px in portrait
  and 12.70 in landscape (floor 8); worst text contrast 4.93; smallest
  target 39.91 CSS px (pause and mute, secondary, floor 24; the
  portrait pad is 51.07). Art sheet `cast`: 9 entries, 25 frames, art
  checks pass on 4 grounds. Loss flash strip: worst second 3 flashes,
  at the limit of 3 (passes, with no headroom). 10 effects and the
  music measured.
- looked at: every screen in both layouts and both inputs, the cast
  sheet at 4x and grey, and crops of the swarm and the planet at 6x
  to 8x. The last look found the ringed giant split in two (its DUSK
  middle matched the sky band behind it); its middle is now
  DEEP_VIOLET.


### Final, wave A2

`evidence.sh dive` on `wave-a2` (this game with the other three of
wave A2, their songs, and master at 5c17e16 with the pixel-craft
kit checks: one grid, grey pairs, hue report; CSS sizes now from
the whole-number display scale):

- 0 FAIL, nothing unmeasured; 28 screens, field colours 21 to 30,
  0 off master, 0 blends, one grid on every screen.
- Smallest capital 12.70 CSS px landscape, 8.12 portrait; worst
  text contrast 4.93; smallest target 39.91 CSS px (pause and mute,
  secondary; the portrait pad 51.06).
- Loss strip worst second 3 (limit 3, no headroom); 10 effects,
  peaks 0.15 to 0.45; 6 tracks, sheet, loops, mix and memory pass.
- Grey pairs (`palette::grey_pairs`): 11 measured (ship against the
  moth's wings and body, wasp, beetle, bullet, six sky tones),
  lowest 1.96:1.

## Kit gaps

- `Popups` rise in field px, but a game that clips them to the field
  near the top edge loses the top of a scale-2 pop-up; a clamp inside
  the area would help every game with kills near the top.

## Known art debt

- The ringed giant's near ring half is nearly lost where it crosses
  the disc (the ring's tones are the disc's); a lighter front arc would
  need a tone above the backdrop ceiling, so it stays for now.

## For the integrator

- README (Dive entry): mention the attract demo, reduced motion (R in
  the pause box) and the music.

## Human checks

1. On a phone at arm's length: do the moth, wasp and beetle read as
   three different things in the formation, and the cracked beetle as
   hurt?
2. Does the ship's bank read when steering with a finger, without
   flicker?
3. Is the lost-ship stop and shake strong enough without being sickly
   (and gone with reduced motion)?
