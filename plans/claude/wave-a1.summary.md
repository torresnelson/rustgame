Finish wave A1: four games on the kit

- Brings the four pilot games of the collection craft pass
  (`plans/claude/collection-kit.md`, phase 3) onto the kit in one
  branch: each game's craft pass, the music agent's cue sheets
  (`songs-a1`, `songs-a1b`) over the placeholders, kit fixes 1 and 2,
  and the integrator's edits to `README.md`, `xtask`, `web/shots.sh`
  and `web/shots/`.
- Flap (`plans/claude/craft-flap.md`): a two-layer bat with four wing
  poses and a dazed pose, tiled stone columns, swaying grass, a darker
  sky band so bat and stone keep 3:1 on every ground; a crash knock
  (hit-stop, 2 px shake, gated flash, medium blast), `+1` pop-ups;
  the kit's title card, game over, prompts and stat boxes; an attract
  demo through `flap_core::autopilot`; music with a hurry; reduced
  motion in the pause box.
- Rocks (`plans/claude/craft-rocks.md`): the ship in 32 drawn headings,
  rocks tumbling through 12 faceted frames per size (nothing rotated
  at run time); pop-ups, hit-stop, shake and a gated flash on a loss;
  a restart line on the game over; scale-2 help and controls; an
  attract demo through `rocks_core::autopilot`; music with a hurry for
  the last rocks; reduced motion.
- Swarm (`plans/claude/craft-swarm.md`): re-themed by the user's
  originality decision as "hive and hedges": wasps, beetles and mites
  march over a garden, a queen moth crosses the top, a garden sprayer
  shoots from behind living hedges the bugs chew away (a mechanical
  rename in `swarm-core`, no rule change); four-frame idles, splashes
  and a white squash flash; an attract demo through
  `swarm_core::autopilot`; music with a hurry for the last 6 bugs; the
  march's sub-bass thumps dropped for the stage loop.
- Arena (`plans/claude/craft-arena.md`): a robot with front, back and
  side walks, every enemy in its own idle (bouncing slimes, spinning
  drones, wobbling blobs, cracking brutes), sized blasts, sparks off
  armour, score pop-ups at the multiplier, hit-stop, shake and a gated
  flash; thumb decks in portrait; a darker floor so threats keep 3:1;
  music with a hurry for a long streak; reduced motion. No attract demo
  (it needs a bot in `arena-core`).
- Kit fix 2 (`collection-kit.md`, "Kit fix 2"): `Sparks::draw_offset`
  and `SizedBlast::draw_offset` for shaken fields (sparks seeded from
  the field position); `cvd::check_pairs` passes a pair apart by 1.5:1
  in luminance **or** by 40 in CIELAB's a*b* plane after Machado's
  simulation (`seen_lab`, `hue_apart`; red and green still miss under
  deuteranopia; `check_pairs_luminance` keeps the old rule);
  `Layers::draw_white`; `widgets::life_box`. Skyfire unchanged:
  `kit-baseline.sh --compare` gives 1778 identical files.
- Follow-ups: Arena's sparks and blasts and Rocks' blasts through the
  offsets (Arena's spark pattern no longer jumps with a jolt), Swarm's
  squash flash through `draw_white`, LIVES in Rocks, Swarm and Arena
  through `life_box` (the row sits where a value goes).
- Integrator edits: README entries, controls and crate lines for Swarm
  and Arena; Swarm's xtask blurb "Spray a descending swarm from behind
  living hedges." with its about and keys lines; `web/shots.sh` takes a
  screen with its layout (`portrait-touch-playing`), and Arena and
  Swarm show one portrait and one landscape picture each; Arena's,
  Swarm's and Rocks' site pictures regenerated.

## Evidence, before and after

`evidence.sh <game>`, before each craft pass and after this branch
(`wave-a1-final/<game>/` in the session's scratch folder):

| Game | Before | After |
|---|---|---|
| Flap | 2 FAIL (off-master banner); 18 screens, pictures only | 0 FAIL; 44 screens; field colours 19 to 27; smallest capital 10.7 CSS px; contrast 4.57; target 47.7 CSS px; crash strip worst second 3; 8 effects; 6 tracks |
| Rocks | 0 FAIL; 12 screens, pictures only | 0 FAIL; 28 screens; field colours 17 to 28; smallest capital 8.5 CSS px; contrast 4.93; target 45.6 CSS px; loss strip worst second 3; 9 effects; 6 tracks |
| Swarm | 0 FAIL; 14 screens, pictures only | 0 FAIL; 28 screens; field colours 25 to 32; smallest capital 8.1 CSS px; contrast 4.93; target 39.9 CSS px (secondary buttons; play controls 44+); sting strip worst second 3; 7 effects; 6 tracks |
| Arena | 0 FAIL; 14 screens, pictures only | 0 FAIL; 24 screens; field colours 18 to 30; smallest capital 8.5 CSS px; contrast 4.65; target 45.6 CSS px; hit strip worst second 3; 14 effects; 6 tracks |

"Before" measured pictures alone: no text record, targets, sheets,
flash strips, effects or music. "After" measures all of them, nothing
unmeasured, 0 off master and 0 blends on every screen, every effect
peak in 0.1 to 0.45, every music peak under 0.35.

## Deferred

- Rocks' portrait controls still take about 35 % of the canvas; a
  smaller deck or overlaid thumb pads would give the field more room.
- Arena has no attract demo: it needs an autopilot in `arena-core`
  (walk away from the nearest enemy, aim at it) with seed tests.
- Swarm's hedges could regrow slowly between waves or over time (a
  rule change in `swarm-core`, so not in a craft pass).
- Swarm's palette was darkened and lightened to pass the old
  luminance-only `check_pairs`; with the hue rule it could take its
  colours back.
- `web/shots/` for the other 22 games predate the kit (no speaker
  button, old title shadows and button labels); running
  `web/shots.sh` refreshes them all, kept out of this branch.
- Arena reports kills as sounds only; a core list of kills with
  positions would replace the game's matching by kind and distance.

## Human checks (ranked)

1. Swarm on a phone at arm's length: do wasp, beetle and mite read
   apart by shape, and the acid drops as the danger over the hedges and
   the moon, and does the garden theme read as its own game?
2. Arena in portrait, a busy wave: do slimes, blobs, drones, turrets
   and turret shots read apart, and does the robot's facing read while
   walking?
3. Rocks while turning: do the 32 headings read at a glance, and does
   the 12-frame tumble look like turning rather than flicker?
4. A loss in each game (crash, loss, sting, hit): do hit-stop, shake,
   flash and blast feel earned, and is the field calm with MOTION:
   LESS?
5. The four soundtracks on a phone speaker over five minutes: do the
   stage loops wear, does the hurry read, do jingles mask effects?
6. A phone from cold: TAP prompts from the first frame, and the tap
   that ends a game does not start the next (`TapGuard`).
7. Rocks in portrait: do the controls' 35 % of the screen feel
   cramped for the field?
8. The landing library: do Arena's and Swarm's portrait pictures sit
   well beside the landscape ones?

## Stats

- 24 commits over `collection-kit` (c3ef1ab) with this record, 17 of
  them not merges; before the record, 78 files changed, 14 258
  insertions, 3 440 deletions.
- Per game (game and core crates, songs apart): Flap +1210 -491, Rocks
  +4896 -662 (mostly drawn frames), Swarm +2759 -1192, Arena
  +2832 -1034; songs 296 to 370 lines each.
- Kit fix 2: 8 new `sandbox-ui` tests, 389 in the crate's checks.
- Full checks (`checks.sh`): fmt, clippy, test, docs, clippy-wasm32
  and build-wasm32 pass; 3353 tests passed, 0 failed; Skyfire's
  `sounds_checksum` and `tracks_checksum` pass and
  `kit-baseline.sh --compare` against the kit's own baseline gives
  1778 identical files on this branch.

(this summary was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
