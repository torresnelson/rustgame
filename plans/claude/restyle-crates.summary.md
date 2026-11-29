Restyle Crates as a lit brick warehouse

- Split the art out like Snake: `games/crates/src/palette.rs` (nine
  master-palette sub-palettes and the `LOGO`), `sprites.rs` (floor,
  bricks, crate, stripe, pad, worker and skin in four poses, lock) and
  `game/draw.rs` (all drawing); `game.rs` keeps input and screens
- Draw the floor as 16 px tiles anchored to the board, some scuffed or
  cracked by `paint::hash`; brick walls with lit top and left edges,
  dark bottom and right edges, and half-dithered shadows on the floor
- Make goal pads a teal ring that pulses (`PAD`, `PAD_GLOW`); crates get
  planks, nails, a brace and a drop shadow, and light up gold with a
  glowing stripe on a pad
- Give the worker facing frames (down, up, right, flipped left) and a
  push pose that leans into the crate
- Add a title card over the board at launch (logo, tagline, blinking
  prompt, levels solved, a small scene, a four-line legend); the first
  key or tap only closes it, Esc still quits on the desktop
- Open the solved banner with `banner::opening` into a teal `plate`;
  logo, dim floor, padlocks and lit crates on the level select
- Redraw the landing card `picture` in the new colours
- Add tests: `screenshots`, `every_sprite_has_three_colours_and_clear`,
  `every_colour_is_in_the_master_palette`, `sprites_fit_their_cells`,
  `nothing_on_the_board_draws_outside_it`, `every_text_is_in_the_font`,
  `the_title_card_waits_for_a_key_or_tap`
- Update the README blurb and controls

## Deferred

- No pause screen: Crates is turn based and has none; adding one would
  change the controls.

## Stats

- 1 commit; scoped checks (`checks.sh --no-wasm -p crates -p
  crates-core -p xtask`) pass; CI runs the full suite

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
