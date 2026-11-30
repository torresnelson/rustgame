Add Tanks, a top-down tank duel in a maze

- Add `crates/tanks-core`: an 11 x 7 cell maze (32 px cells, 6 px
  walls, 358 x 230 px) carved new each round from the battle's seed, a
  depth-first spanning tree with `LOOPS` 9 more walls knocked out, so
  every cell connects and there is always more than one way round
- Start tank 0 in the first two columns and tank 1 in the cell of the
  last two farthest from it by path, each facing an open way
- Drive tanks tank style: `TURN_SPEED` 0.06 rad, `TANK_SPEED` 1.0 and
  `REVERSE_SPEED` 0.6 px/step, circles of radius 7 pushed out of walls
  and apart from each other
- Fly shells at `SHELL_SPEED` 3 px/step through `bounce_path`: each step
  swept against every wall box, turning back on the face met (both axes
  on a corner), and every leg swept against the tanks, so neither walls
  nor tanks are skipped at any speed (tested up to 40 px/step)
- Cap shells at `MAX_SHELLS` 5 per tank with a `RELOAD` of 10 steps and
  an empty click; shells die after `SHELL_LIFE` 480 steps or
  `SHELL_BOUNCES` 10; a shell skips its own tank for `ARM_STEPS` 8
- End a round on a hit (both in one step is a draw), wait `END_STEPS`,
  then a new maze; `WINS_TO_MATCH` 5 takes the match; sounds for fire,
  bounce, explode, empty, round, draw and match
- Add `tanks_core::cpu`: dodges shells it sees coming, looks for a
  straight or one-bounce shot by flying a pretend shell, fires once
  lined up for its reaction time, and otherwise hunts along a BFS path
  through the cells; Easy, Normal and Hard differ in think time,
  reaction, shot gap, bounce shots, look-ahead and aim error
- Add `steer`: a virtual thumbstick turns the tank towards the push and
  drives once facing within 60 degrees of it
- Add `games/tanks`: one player against the computer or two on one
  device, chosen with the level on the ready screen; WASD/arrows and
  space, F, enter, right ctrl to fire; p pauses and starts, q goes to the
  menu from a pause, m mutes, esc quits on the desktop keeping a new
  best and pauses in the browser
- Map touch as pure functions: `zone_at` gives each finger the stick or
  FIRE pad of the player whose half it landed in (alone: left steers,
  right fires), `sticks` the newest finger per stick; upright, player
  two's side is drawn turned half a turn to face them
- Keep the longest run of rounds won against the computer per level
  (`tanks.easy`, `tanks.normal`, `tanks.hard`)
- Draw an original look with `sandbox_ui::pixel`: forest grass, raised
  sandstone brick walls with shadows, blue and red tracked tanks in
  eight headings with rolling treads, turret, gun at its exact angle and
  muzzle flash, pulsing shells, blasts and wrecks, round-win medals, a
  brass logo, banners
- Register the game in the root `Cargo.toml`, the `xtask` `GAMES` table
  (Arcade, VS CPU and 2P, touch, after Arena) and site tree, the
  `pages.yml` comment and the `widgets` module doc; update the README
  game list, controls, layout, run list and new-games paragraph

## Deferred

- No mid-round pickup (optional in the brief)
- Not played by a person: no display was available, so the screens are
  covered by the draw tests, screenshots and the browser build in CI

## Stats

- 1 commit
- 22 tests in `tanks-core` and 29 in `tanks`, all passing
- `checks.sh --no-wasm` locally: fmt, clippy, tests and docs; the
  `wasm32` steps run in CI

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
