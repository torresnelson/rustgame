Add Defend, a missile-defence game

- Add `crates/defend-core`: a 320 x 240 moon colony with six domes and
  three launch towers (ten interceptors each a wave), seeded wave plans of
  warheads, splitters that fork mid-flight, fast streaks and a drone that
  drops warheads as it crosses, interceptors that fly to a point and burst
  into a blast that grows, holds and shrinks, chain blasts from every
  destroyed threat (a chain kill scores double), ground bursts that
  destroy domes and towers, a counted wave bonus for unused interceptors
  and standing domes times the wave multiplier, rebuilt towers, a dome
  back every 10 000 points, and game over after the last dome
  (`Field::step() -> Event`, `Field::fire(aim, tower)`)
- Cap the difficulty: threats 8 -> 22 a wave, falling speed 0.4 -> 1.0
  px/step, streaks at most 1.8, arrivals every 70 -> 22 steps, forks 2 ->
  3; splits between heights 80 and 130 so both a splitter and its forks
  can be caught
- Prove every threat catchable: for each threat of every wave plan up to
  wave 14 (and every fork and drone drop), find a tower and point that a
  player reacting in half a second reaches in time, then fire there in a
  real field and check the threat dies; the tightest case still leaves
  22 steps to spare
- Emit `Sound` events from the core: launch, burst, destroyed, chain,
  dome lost, tower lost, wave, bonus count, restore, empty click
- Add `games/defend`: ready, playing, paused and over screens, landscape
  and portrait layouts that keep the field's 4:3 aspect, a tap or click
  firing from the nearest ready tower, a crosshair on the arrows and the
  mouse, Q, W/S and E firing from a chosen tower and space from the
  nearest, P starting from the ready screen, pause and resume sounds,
  esc quitting on the desktop with a new best kept and pausing in the
  browser, glowing domes, ammo pips under each tower, trails, flickering
  blasts, a counted bonus, banners, the best score saved under
  `defend.best`, and sounds made with `sfx` with a mute key
- Register the game in the workspace, `xtask` `GAMES` (an Arcade, 1P,
  touch card after Swarm) and its module doc, the README, the `pages.yml`
  comment and the widgets doc

## Deferred

- WASD does not move the crosshair: W and S fire from the centre tower,
  so the arrows (and the mouse) aim
- No sound for a splitter forking or a drone flying; portrait checked by
  the layout and draw tests only, not in a phone browser

## Stats

- 1 commit, 2 new crates (`defend-core`, `defend`)
- 831 tests passing (22 in `defend-core`, 21 in `defend`), 0 failed
- `checks.sh`: fmt, clippy `-D warnings` (native and `wasm32`), tests,
  rustdoc and the `wasm32` build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
