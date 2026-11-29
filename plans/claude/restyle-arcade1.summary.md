Restyle Pinball, Bricks, Pong and Snake

- Give each game a `palette.rs` (master colours only, a title `Logo`),
  a `sprites.rs` (rows of `.abc`, lit from the top left) and a
  `game/draw.rs` with all its drawing, built on `sandbox_ui::pixel`
- Snake: a flagstone garden, a scaled banded snake whose head faces its
  way, blinks and flicks its tongue, a bobbing fruit, an eaten sparkle
- Bricks: a chrome frame, tiled backdrops per level, bevelled bricks
  with shadows, tough and steel bricks, a silver paddle with lamps, a
  glowing ball, shards and sparks, plate banners
- Pong: a striped court, a glowing net, bats with lamps, a ball with a
  fiery trail, sparks and goal blasts, a big scoreboard with match pips,
  a match banner, a title over a rally that plays itself
- Pinball: a printed playfield with lit inserts (lanes, multiplier,
  targets, ball save), plastics, chrome rails, glowing bumpers, flashing
  slings, a chrome plunger, ball and flippers, plate banners
- Each has a title screen (logo, tagline, blinking prompt, best score,
  legend) and boxed pause and game over screens
- Keep rules crates, constants, hit boxes, controls, sounds and layouts
  as they were; effects are noted in the game crates by comparing state
  before and after a step
- Add per-game tests: sprites well formed, master palette, sprite sizes
  equal the pinned hit boxes, nothing drawn outside the field, effects
  and inserts, font characters, and a `screenshots` test
- Redraw the four landing card pictures; note the restyle in the README

## Deferred

- Pong's portrait layout still turns the whole field, text included, as
  it did before the restyle.

## Stats

- 5 commits: one per game, and the Bricks card fitted to its xtask test
- `checks.sh`: fmt, clippy, docs, clippy-wasm32 and build-wasm32 pass;
  1009 tests pass (the one failure of the first run, the Bricks card
  picture against `picture_svg_draws_runs_of_each_colour`, is fixed)

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
