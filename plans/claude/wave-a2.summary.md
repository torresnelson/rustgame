Finish wave A2: Snake, Garden, Dive and Blast

- Brings the second four games of the collection craft pass
  (`plans/claude/collection-kit.md`, phase 3) onto the kit in one
  branch: each game's craft pass, the music agent's steam soundtracks
  (`songs-a2-a` for Garden and Blast, `songs-a2-b` for Snake and Dive),
  master at 5c17e16 (pixel-craft: one grid, grey pairs, hue report,
  whole-number display scale), and the integrator's edits to
  `README.md`, `xtask`, `web/shots.sh`, `web/shots/` and the
  `rustgame-critique-evidence` skill. Both song branches and master
  merged without a conflict.
- Snake (`plans/claude/craft-snake.md`): a hand-drawn snake with bends,
  a tail and a face that opens for the fruit, blinks and smiles after a
  meal; apple, pear and plum in turn; a gulp down the body, hit-stop,
  shake, a gated flash and a turn to stone on a crash; its first sound
  effects and music; an attract demo through `snake_core::autopilot`;
  an arrow pad in portrait (redrawn here on the one grid, 27 x 24 px at
  scale 1, after `check_one_grid` caught 11 x 10 art drawn at 3x);
  reduced motion and END GAME in the pause box.
- Garden (`plans/claude/craft-garden.md`): re-themed as a steam
  greenhouse at night. A cogchain of brass links with a copper head
  winds through seedling pots; a sprinkler bot fires water jets; the
  springer, sower and smogcrab replace the cricket, beetle and snail
  (a rename in `garden-core`, no rule change); two-frame idles offset
  by x, sized blasts, pop-ups, hit-stop and field-only shake; an
  attract demo through `garden_core::autopilot`; reduced motion.
- Dive (`plans/claude/craft-dive.md`): the moth, wasp and beetle cast
  redrawn in two layers, the beetle cracked after its first hit, a
  ship that banks with its motion; kills flash white then burst at
  their size; a lost ship stops, shakes and flashes the field (gated);
  stage banners; an attract demo through `dive_core::autopilot`;
  music; reduced motion. Art only: the rules are unchanged.
- Blast (`plans/claude/craft-blast.md`): miners with a lamp helmet and a
  bobble cap (the two players differ by shape), slimes, bats and wisps
  on four-beat idles, lanterns that swell before they burst, flames
  that thin as they burn out; chain pop-ups, hit-stop and a little
  shake; a demo through `blast_core::autopilot`; music with a hurry for
  the clock and the squeeze; same-mode restart after a game over;
  reduced motion. The look is original; the rules are unchanged.
- Grey pairs (coordinator's request after pixel-craft): each game
  declares `palette::grey_pairs()` (the player against each hazard and
  ground, documented), its old hand-rolled greyscale test now calls
  `cvd::check_grey_pairs`, and its `evidence` test reports the pairs.
  None of the four draws the old 2x `Burst` (Garden, Dive and Blast
  use the sized blasts; Snake has none).
- Integrator edits: README entries for all four, Garden's, Dive's and
  Blast's controls (demo, reduced motion, Blast's same-mode restart),
  the `garden-core` crate line; xtask Garden's blurb ("Shoot a
  clockwork cogchain winding down through seedling pots."), about and
  keys, Snake's about and keys; `web/shots.sh` lines for Garden
  (`portrait-touch-playing landscape-touch-banner portrait-touch-ready`),
  Blast (`landscape-touch-busy portrait-touch-versus`, so `blast-3.png`
  goes) and Dive (`landscape-touch-playing landscape-touch-banner
  landscape-touch-ready`, the old `bonus` shot is gone), and the four
  games' site pictures regenerated (Snake keeps `long playing ready`);
  the critique-evidence skill no longer lists Snake as silent.

## Evidence, before and after

`evidence.sh <game>`, before each craft pass (from its plan) and on
this branch (`wave-a2/<game>/` in the session's scratch folder):

| Game | Before | After |
|---|---|---|
| Snake | 0 FAIL; 12 screens, pictures only; silent | 0 FAIL; 44 screens; field colours 11 to 18; smallest capital 14.0 CSS px; contrast 4.93; target 44.0 CSS px; crash strip worst second 3; 8 effects (peaks 0.34 to 0.42); 6 tracks; 28 grey pairs, lowest 1.80 |
| Garden | 0 FAIL; 16 screens, keys only, pictures only | 0 FAIL; 28 screens; field colours 22 to 32; smallest capital 8.98 CSS px (portrait); contrast 4.93; target 44.0 CSS px; loss strip worst second 3; 16 effects (0.15 to 0.45); 6 tracks; 24 grey pairs, lowest 1.68 |
| Dive | 0 FAIL; 16 screens, keys only, pictures only | 0 FAIL; 28 screens; field colours 21 to 30; smallest capital 8.12 CSS px (portrait); contrast 4.93; target 39.9 CSS px (secondary; pad 51.1); loss strip worst second 3; 10 effects (0.15 to 0.45); 6 tracks; 11 grey pairs, lowest 1.96 |
| Blast | 0 FAIL; 22 screens, pictures only | 0 FAIL; 44 screens; field colours 18 to 32; smallest capital 10.7 CSS px (portrait); contrast 4.65; target 60.9 CSS px; catches strip worst second 3; 16 effects (0.12 to 0.45); 6 tracks; 18 grey pairs, lowest 1.76 |

"Before" measured pictures alone. "After" measures everything: 0 off
master, 0 blends and one grid on every screen, grey pairs included.
CSS sizes now come from the whole-number display scale (master's
`touch::shown`), so they sit a little under the craft plans' figures
(Snake's capitals 15.2 -> 14.0, targets 47.7 -> 44.0).

## Music

- Four steam-band soundtracks (`compose::steam`, from PR #136), six
  tracks each (a title loop, a stage loop whose hurry plays faster,
  and start, clear, game over and new best jingles), in each game's
  `songs.rs` (343 to 401 lines), replacing the craft branches'
  placeholders. Peaks 0.19 to 0.32 (limit 0.35).
- Each passes the kit's `check_sheet`, `check_loops`, `check_repeat`,
  `check_memory(.., MUSIC_BUDGET)` and `check_mix` against the game's
  real `sounds()` (its loudest effects sit over every loop), plus the
  deep-share limit under 120 Hz.
- Blast plays `best` when the sheet has it; Dive's and Garden's cue
  names come from `game::cue_names`.

## Kit gaps found

- `measure::check_stand_out` takes a palette's mid step as the body;
  Snake's scales are mostly their light step, so its test passes them
  body first. A body index or an explicit body colour would say so.
- Pairs name one colour a side; a helper giving a layer's most-used
  colour (by pixel count) would keep `check_pairs` and
  `check_grey_pairs` honest when art changes (Garden named `WILT[1]` by
  hand).
- `widgets::title_card` has no slot for a mode choice; Blast draws its
  own title panel from the kit's pieces.
- `Over::size` with the keys' restart line ("SPACE TO PLAY AGAIN") is
  246 px wide, wider than Blast's 240 px grid: the panel overhangs by
  3 px a side in landscape.
- `Popups` at scale 2 clipped to the field lose their top near the
  field's top edge (Dive); a clamp inside the area would help every
  game.
- Solved on master meanwhile: the grey value check (`check_grey_pairs`)
  and a world-anchored dither (`paint::dither_at`); Blast still uses
  its own `View::dither`.

## Deferred

- Design passes on Dive's and Blast's rules: both follow their
  genre's founding games closely in their particulars (Dive's point
  table, commander escort dive and bonus-stage rhythm; Blast's pillar
  grid, exit under a block, the three power-ups and the versus
  squeeze). The user decided (2026-12-13) these happen after the craft
  waves; this branch changes no rule.
- No stage layers in the four soundtracks: within `MUSIC_BUDGET` the
  stage loops carry no extra layer per level or round.
- Dive's lost-ship flash spends the whole budget (worst second exactly
  3); a second big event would need its own gate.
- Blast to move onto `paint::dither_at` from its own `View::dither`.
- `web/shots/` for the games outside waves A1 and A2 still predate the
  kit.

## Human checks (ranked)

1. Garden on a phone at arm's length in daylight: does a blighted pot
   read apart from a healthy one and from the smogcrab mid-wave, and
   does the springer read as one creature?
2. Blast in portrait, a busy level: do miner, slime, bat, wisp, lantern
   and pickups read apart at a glance, and the two miners apart by
   their headgear in versus?
3. Dive on a phone: do moth, wasp and beetle read as three things in
   the formation, the cracked beetle as hurt, and the ship's bank
   without flicker?
4. Snake in portrait at speed: does the body read as one, the head's
   facing at a glance, and do the new 27 x 24 px pad arrows (smaller
   than the old 33 x 30) still read under the thumbs?
5. A loss in each game (crash, bot lost, ship lost, miner caught): do
   hit-stop, shake and flash feel earned, and is the field calm with
   MOTION: LESS?
6. The four steam soundtracks on a phone speaker over five minutes: do
   the loops wear, does the hurry read, do jingles mask the effects?
7. Leave each title for 10 s: does the demo look like someone playing,
   and does the first tap return to the title without starting a game?
8. The landing library: do Garden's two portrait pictures and Blast's
   portrait versus picture sit well beside the landscape ones?

## Stats

- 23 commits over master (5c17e16) with this record, 16 of them not
  merges; before the record, 73 files changed, 15 187 insertions,
  3 891 deletions.
- Per game (game and core crates, songs apart): Snake +3134 -726,
  Garden +2892 -1211, Dive +2480 -724, Blast +4324 -1195; songs 343 to
  401 lines each.
- Full checks (`checks.sh`): fmt, clippy, test, docs, clippy-wasm32
  and build-wasm32 pass; 3498 tests passed, 0 failed; Skyfire's
  `sounds_checksum` and `tracks_checksum` pass.

(this summary was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
