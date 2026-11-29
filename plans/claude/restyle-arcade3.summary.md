Restyle Lander, Runner, Hopper, Flap and Arena

- Give each game Skyfire's shape: `palette.rs` (named sub-palettes of
  master colours and a graded `Logo`), `sprites.rs` (art as rows of
  `.abc` letters) and `game/draw.rs` (all drawing, clipped to the field);
  `game.rs` keeps layouts, input and rules glue
- Lander: a twinkling starfield, a lit planet with land and clouds, far
  mountains fading into haze, lunar ground shaded by slope and dithered
  darker with depth, craters and pebbles; pads as metal plates with
  beacon lamps (green over the pad below, fast on a landing); the craft
  in layers (cabin, window, gold stage, legs green when a touch would
  land) on the hull's 13 x 13 box, turned by nearest-neighbour sampling;
  a three-frame flame, engine dust near the ground, a fireball and hull
  pieces on a crash; a fuel gauge, craft icons, banners per event
- Runner: a morning sky gradient, drifting clouds, snowy mountains and
  green hills in parallax, grass-edged soil tiles, gaps with lit and
  shaded walls, stone brick blocks with drop shadows; the robot with a
  four-frame run, jump and fall frames, a duck pose and a blinking eye;
  bat-winged flyers with two wing frames; gold gems that bob and sparkle;
  sparks on a hit
- Hopper: a hedge with five pond homes (a lily pad to aim for, the
  hopper once filled), animated water tiles drifting with each row, logs
  from end and bark tiles, rocking lily pads with flowers, sandy banks
  with a wet edge, asphalt with kerbs and lane dashes; cars in four
  colours and trucks with windows, tyres and headlights, facing the way
  they drive; the hopper sitting and hopping in four directions with a
  shadow in the air; splash and splat sprites; a lit timer bar
- Flap: a dusk sky gradient with stars, a moon and two hill layers in
  parallax, sandstone columns of staggered courses with lit and shaded
  faces and slabs at each gap, a rock roof and grassy ground tiles; the
  bat with three wing frames, a stunned frame and a puff on a hit
  (`Game::hit_step`, drawing only)
- Arena: slab floor tiles with worn spots and the top wall's shadow,
  brick walls in 3/4 view (a brick face on top, capped walls round the
  rest), gates in steel frames that glow red and gold while something
  comes, pillars with a capped top and brick front; the robot from the
  front, back and side, stepping, with a gun and a muzzle flash; a sprite
  for every enemy kind at its hit circle's size (slime, drone, blob, bit,
  turret with a barrel, armoured brute with a pulsing core); boxed
  pickups that bob; bolts and pulsing turret shots
- All five: a title screen (logo, tagline, blinking prompt, best, legend
  of sprites), banners opening on plates, pause and game over boxes,
  `SOUND OFF` outlined on the field, the logo in the side panel
- Add tests per game: `screenshots`, every sprite passes `Sprite::check`
  with same-size frames, every sub-palette is master colours, sprites
  match the unchanged hit boxes, nothing on the field draws outside it,
  every text is in the font; Lander also checks the craft turns with its
  angle, Hopper that the hopper faces its hops
- Redraw the five landing card pictures in `xtask`

## Stats

- 6 commits: one per game, then the landing cards and these records
- Gameplay, rules, tuning, controls, sounds and hit boxes unchanged; no
  core crate touched
- Before and after shots of every screen in both layouts kept outside
  the repository

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
