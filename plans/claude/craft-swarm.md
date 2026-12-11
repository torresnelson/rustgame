# Swarm craft pass (wave A1): Hive and hedges

Keep the rules; give Swarm its own fiction and raise its art, juice,
HUD, text, touch, music wiring and evidence to the collection kit
(`plans/claude/collection-kit.md`, table 3.3), and fix the audit's
defects (`plans/claude/collection-audit.md`, Swarm).

## Originality change (decided by the user)

Swarm followed one famous marching-formation cabinet too closely: four
orange bunkers, a mystery flyer, a 30/20/10 points legend. Its own
fiction now is "Hive and hedges": an insect swarm descends on a garden
at night.

- The formation is a swarm of garden bugs: wasps (top row), beetles,
  mites (two bottom rows). Points stay 30, 20 and 10.
- The bunkers are living hedges: topiary arches of leaves, chewed away
  where drops and jets hit them, showing bare twigs at each chewed edge.
  Their footprint (the rules' cells) is unchanged.
- The mystery flyer is a queen moth with long tails, worth the same
  random 50 to 300.
- The cannon is a garden sprayer; its shots are water jets, the bugs'
  bombs acid drops. A hit banner says STUNG!
- The title legend shows the bugs by name (WASP, BEETLE, MITE, QUEEN
  MOTH), not point values. Tagline: SAVE THE GARDEN.
- The march's four descending bass notes (a signature of that cabinet)
  are now a wingbeat buzz rocking between two pitches.
- Names that echoed the cabinet changed in code too, rules unchanged:
  `Shelter` -> `Hedge`, `Flyer` -> `Queen`, `Cannon` -> `Sprayer`,
  `Kind::{Moth, Blob}` -> `Kind::{Wasp, Mite}`, and their constants
  (`SHELTER_*` -> `HEDGE_*`, `FLYER_*` -> `QUEEN_*`, `CANNON_*` ->
  `SPRAYER_*`) and sounds (`flyer` -> `queen`). A mechanical rename:
  every core test still passes unchanged in what it checks.

Design idea, not built (it would be a rule change): hedges that regrow
slowly between waves or over time, rewarding play that keeps the swarm
off them. For `game-designer`.

## Gaps found (before)

- observed (audit): originality as above.
- observed: game over showed only GAME OVER and the score: no best, and
  TAP TO PLAY to keyboard players too.
- observed: formation sprites one layer, 2 frames, no keyline, no hit
  flash; the flyer's points drawn as plain text, no pop-up.
- observed: landscape help at scale 1 (6.3 CSS px capitals on a phone,
  under the 8 px floor), key words on touch screens.
- observed: no juice past a blast; no hit-stop, shake, gated flash,
  reduced motion; no music, no attract demo, no tap guard, no kit
  tests.

## What changed

- Core (`crates/swarm-core`): the rename above, and
  `swarm_core::autopilot(&Field, step) -> Held` for the attract demo
  (steps out from under a drop falling on the sprayer, leads the queen,
  else lines up under the nearest bottom bug and sprays), with tests: on
  seeds 1 to 4 it scores at least 300 and lasts 900 steps; pure; it
  dodges a drop. No rule or constant changed.
- Art (`sprites.rs`, `sprites/cast.rs`): every actor redrawn as a
  two-layer `.abc` stack, keyed in BLACK by the blitter. Bugs 24 x 18 on
  20 x 16 boxes with four frames each (legs in two march steps from the
  rules' `frame`, times a two-pose idle offset by x: a wasp's wingbeat,
  a beetle's jaws, a mite's glance); the queen moth 36 x 20 on 28 x 12
  (wings spread and swept, luna tails, gold eyespots); the sprayer
  24 x 16 on 20 x 12 (tank, nozzle, gauge, wheels that turn as it
  moves); jets 4 x 12, acid drops 6 x 10 (white core, pulsing); an 8 x 8
  leaf tile and a 4 x 4 twig tile for the hedges. Drafted from mirrored
  halves on a preview sheet (scratch script), then corrected by hand
  there: the beetle's head, collar and jaws redrawn after the first
  sheet read as a gourd, the leaf tile darkened after the first
  screenshots read as flat green.
- Colours: player ice blue (`[SKY, ICE, WHITE]` plus silver trim), wasps
  brown and gold, beetles copper, mites red, the queen violet with a
  gold body, drops `[PURPLE, MAGENTA, WHITE]`; PURPLE and MAGENTA are
  reserved for the drops (`check_reserved`). Chosen by the kit's checks:
  the first palette (gold wasps, sky sprayer, orchid drops) failed the
  colour-blind pairs and the 3:1 stand-out on two sky tones.
- Backdrop: a night garden: three sky bands with dithered seams, two
  dim star layers, a grey moon, dark tree crowns, a picket fence, the
  lawn. Every tone behind the swarm is either dark enough for a bug's
  body or light enough for its keyline (`GROUNDS`).
- Hedges: drawn per cell from the leaf tile, sunlit on top and left,
  shaded under and right where they meet the air, and bare twigs on
  every edge where a cell that grew there was chewed away (the whole
  shape from `Hedge::new`).
- Juice: a squashed bug shows as a white silhouette for 3 steps (its
  hit flash), then a small goo burst; drops shot down burst small; the
  queen bursts medium, pops her points (scale 2, rising) and stops the
  field 3 steps; a sting bursts the sprayer in a large splash, stops 6
  steps, shakes 3 px over 14 steps and flashes through the gate. All
  honour `Motion`.
- Screens: `title_card` with the bugs' legend; `game_over` with score,
  best, NEW BEST and the restart line in the input's words; a pause box
  with `Prompt::pause` and a MOTION switch (tap, or R); the attract demo
  after 10 s idle; `TapGuard` on every screen change; banners WAVE n,
  EXTRA LIFE, STUNG!.
- HUD and touch: `stat_box`es, lives as small sprayers, help in
  landscape at scale 2 for keys only, SPRAY in place of FIRE, a thumb
  may slide from `<` to `>` (`Event::Move`).
- Sound and music: `songs.rs` placeholder (`compose::demo::sheet`),
  wired with `GameMusic`, `cues::apply`, the start, clear, over and best
  jingles, a hurry for the last 6 bugs held by `cues::Follow` (120
  steps, reset on a new wave), ducking under `hit` and `boom`. On the
  music agent's advice the march's four per-beat thumps are dropped
  (the stage music carries the march; they were the old cabinet's
  heartbeat and sat under 120 Hz); the `wave` and `over` effects are
  replaced by jingles; `flyer` is now `queen`. `shot` and `hit` keep
  their old levels (the songs' `check_mix` relies on them).
- Tests: `game/tests/kit.rs` with the kit's art, screen, text, prompt,
  game over, target, mute, stand-out, colour-blind, flash, effects and
  music checks, the juice, demo, pause switch, thumb slide and tap
  guard, plus the `screenshots` and `evidence` writers over one set
  (both layouts, keys and touch, 7 screens each).

## Evidence

- Before (base c3ef1ab): 0 FAIL, but 14 screens measured as pictures
  only: no text record, targets, sheets, flash strip, effects or music
  ("Not measured" lists all six).
- After: 0 FAIL, nothing unmeasured. 28 screens, field colours 25 to 32
  (budget 32, none over), 0 off master, 0 blends, smallest capital 12.7
  CSS px, worst text contrast 4.93, smallest target 39.9 CSS px (sound
  and pause, secondary; play controls pass 44); art sheet `cast` 10
  entries, 23 frames, all checks pass; sting storm 5 flashes in 120
  steps, worst second 3 (limit 3); 7 effects in range; music sheet,
  loops and memory pass.
- Side by sides (before left, after right), title, banner, play and
  game over in both layouts: the scratch folder's `sbs/`.

## Kit gaps

- `check_pairs` measures seen luminance only, so a blue player and a
  gold enemy (apart in hue for every dichromat but the rare tritan)
  fail under protanopia; Swarm had to darken its wasps and lighten its
  sprayer to pass. A hue term for deutan and protan, or a documented
  waiver, would leave games more colour.
- `Layers::draw_flashed` keeps the light letters as light shades, so a
  dark sprite's "flash" is barely white; Swarm draws its hit flash with
  `draw_swapped(.., |_, _| solid(WHITE))`. A `draw_white` (a full
  silhouette) would be the common case.
- `stat_box` LIVES: the kit has no icon row; games draw their own.

## For the integrator

- README (Swarm entry and controls): "A swarm of garden bugs (wasps,
  beetles, mites) descends on a garden; spray it down from behind
  living hedges the bugs chew away, and hit the queen moth for bonus
  points." Controls: "space or up sprays"; replace "cannon" with
  "sprayer", "shelters" with "hedges", "flyer" with "queen moth"; add
  "r in the pause box: reduced motion; an attract demo". The crate list
  line: "fixed shooter rules: swarm march, acid drops, hedges, queen
  moth".
- `xtask/src/main.rs` blurb: "Spray a descending swarm from behind
  living hedges." (was "... crumbling shelters").
- `web/shots.sh` / `web/shots/`: the screenshots now save
  `swarm-<layout>-<keys|touch>-<screen>` for ready, demo, playing,
  banner, paused, muted, over (was `swarm-<layout>-<screen>`); pick
  `portrait-touch-playing` and `landscape-touch-ready` for the site.
- `songs.rs` is a placeholder; take the music agent's file (songs-a1b).
  `cue_names` already turns on `best` when the sheet has it.

## Wave A1 final (kit fix 2)

Merged on `wave-a1` with the music agent's `songs.rs` (`songs-a1b`)
over the placeholder; its tests (sheet, loops, memory, repeat, deep
bass, `check_mix` of `hit` and `shot` against `sounds::sounds()`)
pass. Kit fix 2 follow-ups:

- The squash flash is `Layers::draw_white` (it was a `draw_swapped`
  with `solid(WHITE)`).
- LIVES is a `widgets::life_box` of small sprayers; `draw_lives` is
  gone (the row sits where the value goes).
- `cvd::check_pairs` now passes a pair apart in hue and chroma as well
  as luminance, so the darker wasps and lighter sprayer are no longer
  forced by the check; the palette is left as it is (a later pass may
  give the colours back).
- `web/shots/swarm-1.png` and `-2.png` are `portrait-touch-playing` and
  `landscape-touch-ready`; README, xtask blurb ("Spray a descending
  swarm from behind living hedges.") and crate line in the new words.

`evidence.sh swarm`, final: 0 FAIL, nothing unmeasured; 28 screens,
field colours 25 to 32 (budget 32, none over), 0 off master, 0 blends;
smallest capital 8.1 CSS px (portrait, the HUD's scale-1 labels on the
336 px canvas, at the 8 px floor; landscape 12.7); worst text contrast
4.93; smallest target 39.9 CSS px (landscape, the secondary sound and
pause buttons; play controls pass 44) and 51.1 (portrait); art `cast`
10 entries, 23 frames, pass; sting strip 5 flashes in 120 steps, worst
second 3; 7 effects, peaks 0.12 to 0.45; music 6 tracks, peaks 0.19 to
0.31, sheet, loops and memory pass.

## Human checks

1. On a phone at arm's length: do wasp, beetle and mite read apart at a
   glance by shape, and do the drops read as the danger over the hedges
   and the moon?
2. Do the chewed hedges (twigs at each bite) read as hedges being eaten,
   and the sprayer as a garden sprayer rather than a tank?
3. A sting: do the stop, 3 px shake and splash feel right, and is the
   field calm with MOTION: LESS?

(this plan was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
