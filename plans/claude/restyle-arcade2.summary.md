Restyle Rocks, Swarm, Dive and Defend

- Give each game the Skyfire shape: `palette.rs` (named three-colour
  sub-palettes from the master palette, logo, banner plates, blast
  colours), `sprites.rs` (`.abc` art) and `game/draw.rs` (all drawing,
  moved out of `game.rs`)
- Share one family look: framed field, stat boxes with lives as icons, a
  pixel logo title screen with tagline, blinking start prompt, best score
  and a legend, `banner::opening` + `plate` banners with outlined text,
  boxed pause and game over, outlined SOUND OFF
- Rocks: nebula, dim banded planet and drifting stars; rocks shaded from
  their rules outline with craters that turn with them, a colour per
  size; a 16 x 20 ship turned to its heading with a thrust flame and a
  shield ring; dust and fire blasts from a drawing-only `Boom` list
- Swarm: night sky over dark hills, grass and soil ground; 20 x 16
  two-frame moth, beetle and jelly, a tank cannon, a saucer with running
  lights, glowing bombs; shelters drawn as brick courses that crumble;
  acid splashes and a fire blast for the cannon
- Dive: the `#`/`o` sprites become 16 x 16 three-colour sprites (glowing
  moth, striped wasp, horned beetle with a hurt palette, silver ship with
  an engine flame), round pulsing bullets, a falling starfield with a gas
  giant and shooting stars, fire blasts and a blue-white ship blast
- Defend: moonscape with twinkling stars, a dim planet, a dithered glow
  behind a far ridge, cratered dust; glass domes with lit windows,
  lattice towers with a beacon and an ammo rack, smoking rubble; fiery
  trails and pulsing heads per kind, a drone saucer; blasts filling their
  exact hit circle, toolkit fire for ground impacts
- Add per game `screenshots`, `every_sprite_has_three_colours_and_clear`,
  `every_screen_uses_only_master_colours`, `every_text_has_its_letters_in_the_font`,
  hit box tests and `nothing_on_the_field_draws_outside_it` (Defend keeps
  its own); update the old draw tests to the new colours
- Redraw the four landing card pictures; note the looks in the README

## Deferred

- The Rocks ship is turned by sampling one sprite, so some headings show
  jagged edges; hand-drawn frames for 16 headings would be cleaner.

## Stats

- 4 commits (one per game) plus docs and pictures
- No rules crate, gameplay constant, control or sound changed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
