Add Rocks as the tenth game

- Add `crates/rocks-core`: a 360 x 288 field that wraps at every edge, a
  ship that turns, thrusts with drag and a speed cap, short-lived shots
  with a cooldown and a limit, rocks that split large -> medium -> small
  (pieces always faster, smaller worth more) with lumpy outlines fixed by
  a seed, waves that grow and speed up and never spawn near the ship,
  three ships, an extra one every 10 000 points, a respawn that waits for
  a clear centre (or a timeout) and a blinking shield
  (`Field::step(Held) -> Event`)
- Sweep every shot against every rock each step (`sweep_hit`), so a shot
  closing at the fastest possible 12.1 px/step cannot skip past a small
  rock's 7 px reach
- Emit `Sound` events from the core: fire, break by size, a throttled
  engine, explode, extra life and wave
- Add `games/rocks`: ready, playing, paused and over screens, landscape
  and portrait layouts with thumb-sized turn, THRUST and FIRE buttons that
  can be held together (multi-touch, thumbs can slide between them),
  chunky filled pixel sprites in the shared palette, banners, best score
  saved under `rocks.best` only when beaten, sounds made with `sfx` and a
  mute key
- Register the game in the workspace, `xtask` `GAMES` (landing page and
  `/rocks/`), the README, the `pages.yml` comment and the widgets doc

## Deferred

- No flying saucer or other enemy, no hyperspace: the first version keeps
  to ship, shots and rocks
- Portrait checked by the layout and draw tests only, not in a phone
  browser

## Stats

- 1 commit, 2 new crates (`rocks-core`, `rocks`)
- 411 tests passing (25 in `rocks-core`, 23 in `rocks`), 0 failed
- `cargo fmt --check`, `clippy -D warnings` (native and `wasm32`),
  rustdoc and the `wasm32` build clean
- `cargo xtask build-web rocks`: 5.1 MB wasm (1.5 MB gzipped)

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
