Add Arena, a twin-stick arena shooter

- Add `crates/arena-core`: a robot on a 336 x 256 walled floor with four
  pillars that walks by `Input::mv` (clamped to length 1, so diagonals
  are no faster) at `PLAYER_SPEED` 1.5 px/step and fires along a separate
  `Input::aim`, auto-firing every `FIRE_COOLDOWN` 9 steps (4 with rapid
  fire), one bullet or a triple fan of `TRIPLE_SPREAD` 0.2 rad
- Sweep every bullet's whole step against each enemy (relative motion,
  `sweep_hit`) and each pillar (`segment_box`), so nothing is skipped at
  `BULLET_SPEED` 5 px/step; bullets leaving the floor are gone
- Add five wave enemies, all slower than the robot: slimes that chase,
  drones that wander and bounce, blobs that split into two fast bits,
  turrets that keep 70 to 120 px away and fire slow shots, and armoured
  brutes (12 hits, knocked back) every fifth wave; enemies slide round
  pillars (`SLIDE_FOLLOW`) and push apart
- Bring waves in through four gates: each enemy first flashes a gate for
  `WARN_STEPS` 50, chosen at least `SPAWN_CLEARANCE` 64 px from the robot,
  and moves to the farthest gate if the robot walks up; `wave_counts`
  grows every wave within per-kind caps, at most `MAX_ALIVE` 24 at once
- Score kills times a multiplier (`1 + streak / 8`, up to x8) that a hit
  resets; a hit costs a life, clears enemy shots, pushes enemies back and
  blinks the robot for 2 s; pickups give rapid fire or triple shot for
  10 s, or an extra life; a wave clear scores `WAVE_BONUS` per wave
- Map two virtual thumbsticks as pure functions: `sticks` gives each
  finger the half it landed in (newest wins), `Sticks::input` tilts
  `(at - start) / STICK_RADIUS` with a `STICK_DEAD` zone
- Add `games/arena`: WASD walk, arrows aim and fire, the mouse held aims
  at the cursor; enter, space, p or a tap start with the start sound; p
  and the pause button pause and go on with sounds; esc quits on the
  desktop keeping a new best and pauses in the browser; m mutes;
  landscape and portrait layouts with MOVE and AIM thumb areas
- Draw an original 8-bit look: brick walls with gates that flash red and
  gold, stone pillars, a grey robot with a visor and gun, green slimes,
  blue drones, purple blobs, orange turrets, grey brutes with an armour
  bar, boxed pickups, sparks and the thumbsticks where the thumbs land
- Add sounds made with `crates/sfx`: shot, hit, death, split, enemy
  shot, pickup, life, player hit, wave, clear, start, pause, resume and
  game over
- Register the game in the root `Cargo.toml`, the `xtask` `GAMES` table
  (Arcade, 1P, Touch, after Rocks) and site tree, the `pages.yml` comment
  and the `widgets` module doc; update the README game list, controls,
  layout, run list and the paragraph on games new to this repository

## Deferred

- No touch button for the sound
- Not played by a person: no display was available, so the screens are
  covered by the draw tests and the browser build only

## Stats

- 1 commit
- 33 tests in `arena-core` and 21 in `arena`, all passing
- `checks.sh`: fmt, clippy (native and `wasm32`), tests, docs and the
  `wasm32` build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
