Add Dive, a diving-formation shooter

- Add `crates/dive-core`: 32 enemies a stage (4 beetle commanders, 8
  wasps, 20 moths) fly in in 4 waves of two mirrored lines of 4, settle
  into a 10 x 4 formation that sways 20 px either way every 4 s, then
  peel off and dive at the ship along swooping curves, firing, and loop
  back to their slot or leave off the bottom and come back from the top
- Walk every path by arc length on a polyline sampled from centripetal
  Catmull-Rom or Bezier curves (`Path`), so flight is even at any speed;
  settle and return curves blend the sway in to land on the moving slot
- Let commanders take two hits and dive with up to two wasp escorts from
  within two columns; score more for divers (moth 50/100, wasp 80/160,
  beetle 150/400)
- Ramp the attack per stage with caps: dive speed 2.2 + 0.15 (max 3.4),
  divers at once 2 + 1 per 2 stages (max 6), dive gap 90 - 8 (min 30),
  bullet speed 2.6 + 0.1 (max 3.6), shots per dive 1 + 1 per 3 (max 3)
- Make every fourth stage a bonus stage: 40 enemies fly past in 5 waves
  without firing or ramming, 100 points each and 5000 more for all
- Give three ships, an extra one at 10 000 points and every 30 000
  after; at most two shots on screen, held fire refires as one lands
- Prove with tests that entry, bonus, dive (over 9000 starts and aims),
  escort and home paths stay on the field and never turn more than
  `MAX_TURN` 0.3 rad a step at the top speed; that whole seeded stages
  fly with no jumps; that shots cannot pass through the fastest diver
  and bullets and divers cannot pass through the ship (constant bounds
  plus quarter-pixel sweeps); and that the ramp is monotonic and capped
- Add `games/dive`: ready (with a points legend), playing, paused and
  over screens; arrows or A/D move, space or up fire, enter starts, p
  pauses and goes on and starts from the ready screen with the start
  sound, s mutes, esc quits on the desktop keeping a new best and pauses
  in the browser
- Steer by touch or mouse: a press low on the field (or on the steering
  pad under it, held upright) flies the ship to the finger's column and
  fires while held; landscape and portrait layouts
- Draw original 8 x 8 sprites with an accent colour: a glowing moth, a
  striped wasp, a horned beetle commander (purple once hit), the ship
  and a burst, over a slow starfield, clipped to the field
- Add 8-bit sounds made with `crates/sfx`: shot, hit, armour clank,
  ship hit, dive whistle, stage fanfare, bonus result, extra life,
  start, game over, pause, resume and the sound-on chime
- Keep the best under `dive.best`, saved when a game beats it or on Esc
- Register the game in the root `Cargo.toml`, the `xtask` `GAMES` table
  (Arcade, after Defend, touch, 1P) and site tree, the `pages.yml`
  comment and the `widgets` module doc; update the README game list,
  controls, layout, run list and the paragraph on games new to this
  repository

## Deferred

- No touch button for the sound
- Not played by a person: no display was available, so the screens are
  covered by the draw tests and the browser build only

## Stats

- 1 commit
- 30 tests in `dive-core`, 20 in `dive`
- 881 tests passing in the workspace, 0 failed
- `checks.sh`: fmt, clippy (native and `wasm32`), tests, docs and the
  `wasm32` build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
