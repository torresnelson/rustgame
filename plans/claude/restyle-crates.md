# Restyle Crates

## Request

Improve the graphics of every game with the 8-bit home console era as
the reference for quality and style; this pass is Crates. One strong
pass, then ship. Follow the `rustgame-pixel-art` skill; Skyfire, Snake,
Bricks and Pinball are the bar.

## Design

- Split like Snake: `games/crates/src/palette.rs` (sub-palettes, logo),
  `sprites.rs` (art as letter rows), `game/draw.rs` (all drawing).
  `game.rs` keeps input and screens only.
- Warehouse floor: 8 x 8 tiles drawn at scale 2 (16 px) and anchored to
  the board's top-left, so they run on across cells of any size (32 to
  40 px); a few tiles scuffed or cracked, picked with `paint::hash` so
  the same ones show every frame. `FLOOR = [SPACE, DUSK, MIDNIGHT]`.
- Brick walls: two offset courses (16 x 8 art, 32 x 16 px), lit top and
  left edges and dark bottom and right edges where the wall ends; walls
  above and left of a floor cell cast a half-dithered black shadow
  6 px deep (light from the top left). `WALL = [UMBER, RUST, COPPER]`.
- Goal pads: a 16 x 16 ring with corner marks in teal, pulsing between
  `PAD = [SLATE, TEAL, MINT]` and `PAD_GLOW = [TEAL, MINT, WHITE]`
  every 30 ticks.
- Crates: 16 x 16 at scale 2 (32 px, the smallest cell): lit frame,
  corner nails, boards with seams and a diagonal brace, a black drop
  shadow. On a pad the wood lights up (`WOOD_LIT`, gold) and a lamp
  stripe in the pad's glow runs across the middle board.
- Worker: body (`[NAVY, AZURE, SKY]`) plus skin (`[RUST, SALMON,
  CREAM]`) sprites, facing down, up and right (flipped for left), facing
  his last move; after a push he leans 2 px into it, and sideways uses
  an arms-out push frame.
- HUD: the `CRATES` logo (`text::logo`, lit wood colours) for the title;
  stat boxes and buttons stay `draw_box` / `draw_button`.
- Title card: new, over the board at launch until the first key or tap
  (which only closes it, so the first move is never made blind): logo,
  tagline, blinking prompt, levels solved, a four-line legend with
  sprites. Esc still quits on the desktop; `m` still toggles sound.
- Solved banner: `banner::opening` over 8 ticks from the solve, then a
  teal `plate` with the heading flanked by lit crates, moves, record and
  the next-step hint (same texts as before).
- Level select: the dim floor behind, the logo, padlocks on locked
  levels and a lit crate on solved ones.
- Crates has no pause (it is turn based); none is added.

## Unchanged

Rules, levels, keys, touch areas, button and d-pad rects, layouts,
sounds. The only new state is `intro` (title card shown) and
`solved_ms` (when the banner started), both drawing-only.

## Tests

- `screenshots` (all screens, both layouts).
- `every_sprite_has_three_colours_and_clear`,
  `every_colour_is_in_the_master_palette`, `sprites_fit_their_cells`,
  `nothing_on_the_board_draws_outside_it`, `every_text_is_in_the_font`,
  `the_title_card_waits_for_a_key_or_tap`.
- The landing card picture is redrawn in the crates colours (xtask
  picture tests).
