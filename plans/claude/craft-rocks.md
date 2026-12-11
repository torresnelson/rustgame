# Rocks craft pass (wave A1)

Keep the rules; raise art, juice, HUD, text, touch, music wiring and
evidence to the collection kit (`plans/claude/collection-kit.md`,
table 3.3), and fix the audit's defects
(`plans/claude/collection-audit.md`, Rocks).

## Gaps found (before)

- observed: ship and rocks one flat sprite each, no keyline; rocks
  shaded at run time from the rules' outline and the ship turned at run
  time (rotated pixels), against the house rule of pre-drawn frames.
- observed: game over shows score and NEW BEST but no restart line
  (audit defect); "TAP TO PLAY" also showed to keyboard players.
- observed: landscape help at scale 1 with key words on touch screens;
  portrait HUD labels at scale 1 (7.3 CSS px capitals, under the 8 px
  floor); control labels at scale 3 (the kit allows 1 or 2).
- observed: no juice past a blast on a break or a loss; no pop-ups,
  shake, hit-stop or gated flash; no reduced-motion switch.
- observed: no music, no attract demo, no tap guard, no kit tests.
- Evidence before: 0 FAIL lines, but measured from pictures alone (no
  text record, no targets, no sheets, strips, effects or music).

## What changed

- Core: `rocks_core::autopilot(&Field, step) -> Held` (leads the
  nearest rock, fires when lined up, runs from a rock closing in), with
  tests: on seeds 1 to 4 it scores at least 500 and lasts 900 steps;
  pure. No rule or constant changed.
- Art (`sprites/ship.rs`, `sprites/rocks.rs`): the ship in 32 drawn
  headings (20 x 20, hit box 12: margin 4), hull `[AZURE, SKY, ICE]`
  plus trim `[SCARLET, NAVY, WHITE]` (engine glow, canopy, glint); the
  rocks as faceted bodies tumbling through 12 frames each (40, 24, 14
  px on boxes of 36, 22, 12), body plus a crater-and-glint layer, lit
  top left, a dark rim away from the light, a lit rim on the medium and
  small ones. Frames are picked by the rules' angle (`turn_frame`);
  nothing is rotated or scaled at run time. Drafted by a script
  (faceted polyhedra, a ship shape, light from the top left), then
  corrected: stray edge pixels taken off, glints given to frames that
  had none, the lit rim added, the ship's shading thresholds and the
  hull palette changed after the sheets. Flame (2 frames), shot (2-frame
  twinkle) and life icon are FLAT sprites. Every actor is keyed in
  BLACK by the blitter.
- Small rocks moved from copper to `[MAROON, RED, SALMON]` and the ship
  mid from BLUE to SKY: the kit's colour-blind pair check failed for
  ship against every rock under protanopia or deuteranopia before.
- Blasts: `pixel::blast::draw_sized` (S, M, L by rock size, L in
  `RETRO_FIRE` for the ship) with Rocks' own `DUST` tones.
- Juice: hit-stop 6 steps, shake 3 px over 14 steps and a gated screen
  flash on a ship loss only (breaks are routine); pop-ups of the points
  at each break, stacked so they never overlap; all honour `Motion`.
- Screens: `title_screen` on a dark card (stars no longer sit behind
  letters) with a tumbling legend of the three rocks and the extra
  ship; `game_over` with score, best, NEW BEST and the restart line in
  the input's words; pause box with `Prompt::pause` and a MOTION
  switch (tap, or R on keys; saved with `Motion::save`); attract demo
  after 10 s idle (`attract::overlay`, quiet, never touches the best,
  any input swallowed); `TapGuard` on every screen change.
- HUD: `stat_box` (labels scale 2 in portrait), control labels scale
  2, help only for keys at scale 2 in four lines, SOUND OFF at scale 2.
- Music: `songs.rs` placeholder (`compose::demo::sheet`), wired with
  `GameMusic::new(cues::tracks(&songs::songs()))`; `Game::cue()` maps
  title, stage (a layer every two waves), hurry (the last two rocks of
  a wave) and silence on game over; jingles start, clear (wave cleared),
  over, and best in place of over when the sheet has `best`
  (`cue_names`, `jingles_to_play`); music ducks under `explode`. The
  start and over effects are replaced by their jingles (the `over`
  effect is gone; `start` stays as the sound switch's chime).
- Tests: `game/tests/kit.rs` with the kit's art, screen, text, prompt,
  game over, target, mute, stand-out, colour-blind, flash, effects and
  music checks, the juice, demo, pause switch and tap guard, plus the
  `screenshots` and `evidence` writers over one screenshot set (both
  layouts, keys and touch, 7 screens each).

## Evidence

- Before: 0 FAIL, 12 screens measured as pictures only; everything
  else "not measured".
- After: 0 FAIL, nothing unmeasured. 28 screens, field colours 17 to
  28 (budget 32), 0 off master, 0 blends, smallest capital 8.5 CSS px
  (landscape) and 14.5 (portrait), worst text contrast 4.93, smallest
  target 53.6 CSS px (landscape) and 45.6 (portrait); art sheet `cast`
  7 entries, 73 frames, all checks pass; loss storm 5 flashes in 120
  steps, worst second 3 (limit 3); 9 effects in range; music sheet,
  loops and memory pass.

## Kit gaps

- `widgets::draw_button` draws scale 3 labels on buttons 60 px or
  taller, which `check_text` rejects; Rocks draws its own boxed labels
  at scale 2. The kit could cap it at 2.
- `check_decision_text` flags HUD labels (`SCORE`, `BEST` in a stat
  box at scale 1 where `stat_box` itself chose scale 1), so a game
  cannot list them as decision words; the game over panel's lines are
  covered by `check_game_over` instead.
- `title_screen` draws straight over the backdrop; on a starfield a
  star under a letter fails text contrast. Rocks puts it on a
  `panel`; the template could take an optional card.
- `Popups::draw` takes canvas positions; a game with a shaken or moving
  field origin has to copy and shift them. An origin argument would
  help.

## For the integrator

- README (Rocks entry): "Rocks tumble through hand-drawn frames and the
  ship has 32 drawn headings; pop-ups, hit-stop, shake and a gated flash
  on a loss; music with a hurry for the last rocks; an attract demo;
  reduced motion in the pause box (R)."
- `xtask/src/main.rs` GAMES text: unchanged rules; may add "attract
  demo".
- `web/shots.sh` / `web/shots/`: the screenshots test now saves
  `rocks-<layout>-<keys|touch>-<screen>` for ready, demo, playing,
  banner, paused, muted, over (was `rocks-<layout>-<screen>`); pick
  `landscape-touch-playing` and `portrait-touch-ready` for the site.
- `songs.rs` is a placeholder; take the music agent's file. Rocks plays
  `best` when the sheet has it (`game::cue_names`).

## Wave A1 integration (after kit fix 1)

Merged on `wave-a1` with the music agent's `songs.rs` (`songs-a1`)
over the placeholder; its own tests (`check_sheet`, `check_loops`,
`check_memory`, `check_repeat`, deep-bass share and `check_mix` of
`explode` and `fire` against `sounds::sounds()`) pass. Kit fix 1
follow-ups:

- Pop-ups draw with `Popups::draw_offset` at the shaken origin; the
  shifted copy (`draw_popups`) is gone.
- The title is a `widgets::title_card` in the old card's room,
  fitted round the words, instead of a hand-placed `panel`.
- Control buttons draw with `widgets::draw_button` (labels at scale
  2, the same pixels as the boxed labels they replace).
- `SCORE` and `BEST` are decision words again (the HUD's stat box
  labels pass as `hud_label`s).
- `web/shots.sh` takes `touch-playing`, `touch-banner` and
  `touch-ready`, and runs `game::tests::kit::screenshots` too.

`evidence.sh rocks` after: 0 FAIL, nothing unmeasured; 28 screens,
field colours 17 to 28 (budget 32), 0 off master, 0 blends; smallest
capital 8.5 CSS px (landscape) and 14.5 (portrait); worst text
contrast 4.93; smallest target 53.6 CSS px (landscape) and 45.6
(portrait); art `cast` 7 entries, 73 frames, pass; loss strip 5
flashes in 120 steps, worst second 3; 9 effects in range; music 6
tracks (7 with the hurry), peaks 0.18 to 0.30, sheet, loops and
memory pass; contact sheets `rocks-contact-<input>-<layout>.png`.

## Wave A1 final (kit fix 2)

Kit fix 2 follow-ups:

- Blasts draw through `SizedBlast::draw_offset` at the shaken origin
  (`field_px` gives a field position in whole px); the same pixels.
- LIVES is a `widgets::life_box` of small ships; the hand-made
  `draw_lives` is gone. The row sits where a stat box's value goes
  (it sat a few px lower), and a full box reads `X<n>`, not `x<n>`.
  Every HUD screenshot moved by those pixels (`web/shots/rocks-*.png`
  regenerated).
- Its sparks are the core's own points, not the kit's `Sparks`, so they
  keep `view.at`.

`evidence.sh rocks`, final: 0 FAIL, nothing unmeasured; 28 screens,
field colours 17 to 28 (budget 32), 0 off master, 0 blends; smallest
capital 8.5 CSS px (landscape) and 14.5 (portrait); worst text contrast
4.93; smallest target 53.6 CSS px (landscape) and 45.6 (portrait); art
`cast` 7 entries, 73 frames, pass; loss strip 5 flashes in 120 steps,
worst second 3; 9 effects, peaks 0.20 to 0.45; music 6 tracks, peaks
0.18 to 0.30, sheet, loops and memory pass.

## Human checks

1. On a phone at arm's length: do the three rock sizes and the ship's
   heading read at a glance while turning (32 headings, 11.25 degrees a
   step)?
2. Does the tumble (12 frames over a full turn of the rules' spin) look
   like rocks turning rather than flickering, at the slowest and fastest
   spins?
3. Losing a ship: do the hit-stop, 3 px shake and flash feel right, and
   is the field calm with MOTION: LESS?

(this plan was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
