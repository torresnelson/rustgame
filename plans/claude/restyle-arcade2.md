# Restyle Rocks, Swarm, Dive and Defend

## Request

Improve the graphics of four arcade games (Rocks, Swarm, Dive, Defend)
to the 8-bit home console bar set by Skyfire, with the shared toolkit
`sandbox_ui::pixel` (PR #39) and the `rustgame-pixel-art` style guide.
Original designs only. A visual overhaul: rules, tuning, controls, sounds
and hit boxes stay; the rules crates are not touched.

For each game: a `screenshots` test and before shots of every screen in
both layouts; everything redrawn (playfield and background, every actor
as a three-colour sprite with idle animation where it fits, effects, HUD,
a title screen with a pixel logo, tagline, blinking start prompt, best
score and a short legend, pause and game over, banners); after shots,
looked at and iterated; the landing card picture; the tests the style
guide's checklist asks for.

## Design

Each game gets the Skyfire shape: `palette.rs` (named three-colour
sub-palettes from the master palette, the logo, banner plates, blast
colours), `sprites.rs` (`.abc` art under `#[rustfmt::skip]`) and
`game/draw.rs` (all drawing, moved out of `game.rs`). One family look:
a `draw_box` frame round the field, `draw_box` stat boxes with lives as
icons, the logo over the field on the ready screen, banners as
`banner::opening` + `plate` bands with outlined text, pause and game over
in a centred box with a GOLD heading, "TAP TO PLAY" only once a tap
works, SOUND OFF as outlined text. Each game keeps its own colours.

### Rocks

- Deep space: SPACE ground, a nebula of dithered DUSK and DEEP_VIOLET
  puffs, a banded dim planet, three star layers drifting left
  (0.02, 0.05, 0.1 px per step).
- Rocks keep their outline from the rules (what you see is what you
  hit), shaded in 2 px cells: a dark rim, lit upper left and shadowed
  lower right with dithered edges, and craters (3, 2, 1 by size) placed
  from the rock's seed that turn with it, so the rocks tumble. Each size
  has its own colours: brown, grey stone, rust.
- The ship is a 16 x 20 sprite drawn nose up and turned to any heading
  by sampling (each pixel takes the letter it falls on turned back), with
  a two-frame thrust flame and a shield ring while it cannot be hit.
- Shots are small white and sky stars; sparks fade white, gold, scarlet,
  rust.
- Blasts: the game notes a `Boom` when a rock's seed disappears from the
  field (it broke) or the ship is lost, and draws the toolkit blast
  there (dust colours for rocks, big for large ones; fire for the ship).
  Drawing state only; the rules are unchanged.

### Swarm

- Night sky over two ridges of dark hills, three star layers drifting
  down, a grass ground line over soil with pebbles.
- Creatures 20 x 16 at one pixel per letter (their hit box), two frames
  on the march beat: a purple moth beating its wings, a green horned
  beetle walking, a red one-eyed jelly glancing about with curling
  tentacles. The cannon is a 20 x 12 tank; the bonus flyer a gold saucer
  with running lights; bombs glowing drops with white cores.
- Shelters keep the rules' 2 px cells and draw them as courses of
  bricks (lit top and left edges, dark mortar), with lit or dark edges
  where neighbours have crumbled away.
- Hits: an acid splash (toolkit blast in lime and teal); the cannon goes
  up in a big fire blast.

### Dive

- The two-colour `#`/`o` sprites become 16 x 16 `.abc` sprites with
  three-colour palettes: a glowing teal moth, a gold wasp with umber
  stripes and cream wings, a green horned beetle commander (purple once
  hit), a silver ship with a two-frame engine flame, round pulsing
  bullets with white cores.
- A falling three-layer starfield (0.1, 0.22, 0.4 px per step) with a
  shooting star now and then.
- Each enemy beats its wings on its own beat. Hits go up in the toolkit
  fire blast; the ship's own blast is big and blue-white.

### Defend

- A moonscape: still twinkling stars, a dim planet, a dithered violet
  glow behind a far crater ridge, grey dust lit along its top with
  craters (dark bowls with lit lower lips).
- Domes are 20 x 10 glass sprites with ribs and lit windows that go out
  and on; towers a steel lattice with a blinking beacon and a rack of
  interceptor sprites under them (one per shot left); rubble smokes.
- Threats: fiery trails, light near the head, then mid, then dark and
  dithered out when long, in each kind's colours (meteor fire, splitter
  gold, streak red); pulsing glowing heads; the drone a saucer with
  running lights.
- Blasts fill the circle that destroys things exactly (rings in
  blue-white for the player's bursts, fire for a destroyed threat, with
  a dithered rim and a white heart while growing); a threat hitting the
  ground goes up in the toolkit fire blast.

## Tests (per game)

- `screenshots` (writes PPMs only with `RUSTGAME_SHOTS`).
- `every_sprite_has_three_colours_and_clear`: `Sprite::check`, frames the
  same size, every sub-palette master colours.
- Sprite sizes against the rules' hit boxes (or, for Rocks, the art
  against the hit shapes).
- `every_screen_uses_only_master_colours` over every screen in both
  layouts.
- `nothing_on_the_field_draws_outside_it` with things at every edge.
- `every_text_has_its_letters_in_the_font`.
- Existing draw tests updated to the new colours.

## Constants

No gameplay constant changes. New drawing constants only (star speeds,
blast lengths, banner growth, trail lengths), each documented where it
is defined.
