Add Swarm, a fixed shooter

- Add `crates/swarm-core`: a 320 x 400 field with a 5 x 9 formation of
  three original creature kinds (10, 20, 30 points) that marches 4 px a
  beat, steps down 10 px and turns at the margins, and beats faster as it
  thins out (28 steps a beat full, 2 for the last one); a cannon at
  2.5 px/step with up to two shots, bombs from the lowest creatures whose
  speed, rate and count rise with the wave, four pixel shelters that
  crumble from both sides and are eaten by the formation, a bonus flyer
  worth 50 to 300, three cannons plus one at 1500 points, and waves that
  start lower and faster (`Field::step(Held) -> Event`)
- Move shots and bombs in substeps of at most 1 px so nothing tunnels
  through a creature, a shelter pixel or the cannon, and test it at every
  quarter-pixel offset
- Test the rules without an engine: march, step down, speed-up, waves,
  hits and scoring, shelters crumbling, bombs and their rate, shot against
  bomb, respawn, extra life, game over by hits and by landing, the flyer,
  determinism by seed
- Add `games/swarm`: ready, playing, paused and over screens; landscape
  (move buttons left of the field, FIRE right) and portrait (all three
  under the field) layouts; multi-touch roles so moving and firing work
  together; keys; sprites drawn for this game; best score under
  `swarm.best`, saved only when beaten
- Add 8-bit sounds made with `sfx`: a four-note march that speeds up with
  the beat, shot, hit, cannon blast, flyer warble and points, extra life,
  wave call, game over and a sound-on chime; `s` mutes
- Register the game in the workspace, `xtask` `GAMES` (landing page and
  `/swarm/`), the README and the `pages.yml` comment

## Deferred

- Played through the tests and the web build only, not on a phone

## Stats

- 1 commit, 2 new crates (`swarm-core`, `swarm`)
- 530 tests passing (28 in `swarm-core`, 19 in `swarm`), 0 failed
- `checks.sh`: fmt, clippy (native and `wasm32`), tests, docs and the
  `wasm32` build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
