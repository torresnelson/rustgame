# Restyle Lander, Runner, Hopper, Flap and Arena

## Request

Improve the graphics of five arcade games (Lander, Runner, Hopper, Flap,
Arena) to the 8-bit home console look, following the `rustgame-pixel-art`
skill with the shared toolkit `sandbox_ui::pixel`, Skyfire being the
quality bar. Gameplay, rules, tuning, controls, sounds and hit boxes stay
as they are.

## Shape (each game)

Like Skyfire, the art moves out of `game.rs`:

- `games/<name>/src/palette.rs`: the game's sub-palettes `[dark, mid,
  light]`, all master colours, and its title `Logo`.
- `games/<name>/src/sprites.rs`: the art as `const` rows of `.abc`
  letters under `#[rustfmt::skip]`, frames the same size.
- `games/<name>/src/game/draw.rs`: everything that draws (backdrop,
  field, actors, effects, HUD, title, pause and game over, banners),
  clipped to the field.
- `game.rs` keeps layouts, input and rules glue; the core crates are not
  touched.

Common to all five (the family look):

- HUD boxes stay `widgets::draw_box` with white values at scale 2.
- A graded title `logo` in the side panel (landscape) and a title screen
  on the field: big logo, tagline, blinking "TAP OR PRESS ..." (on two
  thirds of the time), best score, a legend of at most four sprite +
  text lines.
- Banners open from the middle (`banner::opening`) on a `plate` in the
  game's colours, hazard stripes for bad news, text once open.
- Pause and game over: a centred `draw_box` with a GOLD heading.
- Explosions and splats from `blast` where something breaks.

## Per game

- **Lander**: a starfield with a lit, banded Earth on the horizon; a far
  dithered mountain range; the lunar ground shaded by slope (lit rim on
  faces towards the top left), dithered into darker rock with depth,
  craters and pebbles placed by `hash`; pads as metal plates on struts
  with beacon lamps that blink (green over the pad below); the craft a
  13 x 13 sprite (the hull's box) in blue and silver, with legs that turn
  green when a touch would land, rotated by nearest-neighbour sampling;
  an animated engine flame and dust kicked up near the ground; a
  two-scale blast and flying hull pieces on a crash.
- **Runner**: a dusk sky gradient, far mountains and near hills as two
  parallax layers, drifting clouds; the ground as 16 px grass-edged soil
  tiles; gaps with dark crumbling edges; blocks as stone crates; the
  robot with a 4-frame run cycle, jump and fall frames and a duck frame;
  a bat-winged flyer with 2 wing frames; gems that sparkle.
- **Hopper**: the hedge with goal slots, a river with animated water
  tiles, logs and lily pads as sprites, a stone bank, asphalt road tiles
  with lane markings and kerbs; cars (four styles) and trucks with
  lights, facing the way they drive; the hopper with sit and hop frames
  in four directions; a splash and a splat.
- **Flap**: a dusk sky gradient with a moon, stars and two parallax hill
  layers; stone columns of bricks with lit edges and capitals at the
  gap; a rock ceiling and a grassy ground strip of tiles; the bat with
  three wing frames, a hit frame, and a puff of feathers on a hit.
- **Arena**: a tiled stone floor, brick walls drawn in 3/4 view (a lit
  top edge, the face below), gates that glow while an enemy is coming,
  pillars as 3/4 blocks; the robot as an 8-direction sprite with a gun
  and a muzzle flash; every enemy kind its own animated sprite (slime,
  drone, splitter blob, bit, turret, brute) matching its radius; pickups
  as boxed icons that bob; bullets and enemy shots with cores.

## Tests (each game)

- `screenshots` (shots of every screen in both layouts).
- Every sprite passes `Sprite::check`; every sub-palette is master
  colours.
- Sprites match the core hit boxes, which are unchanged.
- Every screen draws in both layouts (existing, kept).
- Nothing on the field draws outside it.
- Every text drawn uses characters the font has.

## Landing page

Each game's `picture` in the xtask `GAMES` table is redrawn to match the
new look.
