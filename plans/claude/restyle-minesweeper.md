# Restyle Minesweeper

## Request

Improve Minesweeper's graphics to the 8-bit home console look, following
the `rustgame-pixel-art` skill and the shared toolkit `sandbox_ui::pixel`
(Skyfire, Snake, Bricks and Pinball are the bar). One strong pass. Rules,
controls, hit areas and the (absent) sounds stay as they are; no
gameplay is added.

## Shape

Like Snake, the art moves out of `game.rs`:

- `games/minesweeper/src/palette.rs`: sub-palettes `[dark, mid, light]`
  of master colours, the eight number colours and the title `Logo`.
- `games/minesweeper/src/sprites.rs`: the art as `const` rows of `.abc`
  letters under `#[rustfmt::skip]`.
- `games/minesweeper/src/game/draw.rs`: everything that draws, clipped
  to the board for anything on it.
- `game.rs` keeps layouts, input and the rules glue. `mines-core` is not
  touched.

## Design

- Backdrop: a dark plate scored into 16 px squares with a lit stud on
  each, staggered row by row, behind every screen.
- Board: a raised brass frame (lit outer edge, dark inner slope, black
  lines each side, rivets in the corners) round the cells.
- Covered tiles: raised blue slabs, lit top and left, dark bottom and
  right, a glint in the upper-left corner. Opened cells sink in: a
  shadow along the top and left, a dark floor, a light lip bottom and
  right. Bevels are 2 px, 3 px on the big easy cells.
- Numbers 1 to 8: the pixel font, outlined in black, each its own
  colour (sky, leaf, scarlet, lavender, gold, mint, orchid, white);
  scale 2, or 3 on cells of 28 px and more.
- Flags: a pole on a foot and a red cloth with two wave frames, each
  flag on its own beat, with a drop shadow.
- Mines: a spiked shell with a glint, a fuse and a two-frame spark;
  14 x 14 art pixels (scale 1 on 17 and 21 px cells, 2 on 32 px ones).
- A loss: the cell under the mine goes scorched, the shared `FIRE`
  blast bursts there (clipped to the board), and the other mines show
  one ring of cells at a time out from it (45 ms a ring), each flashing
  (`flash`) as it appears. Wrong flags get a gold cross.
- Banners: once lost (after the blast) or won, a band opens across the
  upper board (`banner::opening`) on a plate, red with hazard stripes
  for BOOM!, green for CLEARED!, with a line under it.
- HUD: the MINES and TIME panels stay `draw_box` with a mine and a
  clock icon and three-digit counters; a small MINES logo; the DIG/FLAG
  button shows a waving flag in flag mode; the side message is outlined.
- Title (the difficulty menu): the MINESWEEPER `logo`, a tagline, the
  three board boxes (waving flags beside the selected one, best times
  as before), a three-line legend (number, flag, mine) and the
  blinking prompt.
- Keyboard cursor: four corner brackets blinking gold and white.
- Animation runs off the clock the game already keeps (`now_ms`), so the
  same state always draws the same frame.

The game has no pause and no status face; neither is added.

## Layout

Only drawing fields change: `menu_title_y` is now the logo's top, and
`logo_scale`, `tagline_y` and `legend` are new. Board areas, buttons,
stat boxes and menu boxes (the hit areas) are unchanged.

## Tests

- `screenshots` (menu, playing, flag mode, the blast, lost, won, hard)
- every sprite passes `Sprite::check`, frames the same size
- every sub-palette, number colour and the logo are master colours; the
  numbers differ
- mines, flags, crosses and numbers fit every cell size of every board
  in both layouts
- nothing on the board draws outside its frame (a blast and the cursor
  in a corner)
- every text is in the font

## Landing card

The `GAMES` picture becomes covered blue tiles, a flag, opened cells
with coloured numbers, a mine and a blast.
