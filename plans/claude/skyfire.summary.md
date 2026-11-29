Add Skyfire, a vertical scrolling shooter

- Add `crates/skyfire-core`: a jet over scrolling ground (islands,
  farmland, a fortress) that moves in `SUBSTEPS` (4) parts per step,
  auto-fires every `FIRE_COOLDOWN` (6) steps with `1 + 2 * level` shots,
  and meets three scripted stages of darts in columns and V shapes, side
  sweeps, hovering gunships and ground turrets with aimed bullets
- Drop items from marked (gold) enemies: spread (levels 1 to 3, one lost
  with each ship), a shield that takes one hit, and bombs that clear the
  bullets and hurt everything on screen
- End each stage with a WARNING and a boss with a health bar that sways
  and alternates a fan (odd count, even gaps, turned half a gap every
  other volley) and aimed streams; loop the stages with bullet speed
  (1.6 to 2.8), fire gap (100 to 50 steps), enemy speed (x1.0 to x1.3),
  wave size (+0 to +2), boss hit points (80 to 200) and fan size (5 to 7)
  rising to their caps at stage 7
- Keep it fair: nothing fires within `SAFE_FIRE_DISTANCE` (64 px) of the
  ship or at a missing ship, a lost ship clears the bullets, a new ship
  blinks `INVULNERABLE_STEPS`
- Prove it in tests: offset sweeps show a shot cannot pass the fastest
  dart and the fastest bullet cannot pass a ship dragged into it; an
  autopilot that never fires and only holds one of nine directions plays
  every stage script and both boss attacks at stages 1 to 3 and 7 to 9
  without a hit, while a ship that never moves is hit; also spread levels
  and their loss, shield, bombs, items, extra ships, stage flow and caps
- Add `games/skyfire`: ready, playing, paused and over screens; keys,
  relative drag flying with auto-fire, a BOMB button; landscape and
  portrait layouts; everything on the field clipped to it
- Draw an original 8-bit look: tiled scrolling ground with glints,
  crops and rivets, a white jet with a flickering flame and a shield
  ring, darts, sweepers, gunships, turrets aiming their barrels, a
  mirrored fortress boss, gold marked enemies, lettered items, bursts and
  a bomb ring
- Add sounds made with `crates/sfx`: shot, hit, explosion, power-up,
  shield, bomb, warning, boss down, player hit, extra life, game over,
  start, pause and resume; m mutes and shows "SOUND OFF"
- Keep the best under `skyfire.best`, saved when a game beats it or on
  Esc on the desktop
- Register the game in the root `Cargo.toml`, the `xtask` `GAMES` table
  (Arcade, after Swarm) and site tree, the `pages.yml` comment and the
  `widgets` module doc; update the README game list, controls, layout,
  run list and the paragraph on games new to this repository

## Deferred

- No touch button for the sound
- No music, and no continue after the last ship
- Not played by a person: no display was available, so the screens are
  covered by the draw tests and the browser build only

## Stats

- 1 commit
- 941 tests passing (37 in `skyfire-core`, 23 in `skyfire`), 0 failed
- `checks.sh`: fmt, clippy (native and `wasm32`), tests, docs and the
  `wasm32` build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
