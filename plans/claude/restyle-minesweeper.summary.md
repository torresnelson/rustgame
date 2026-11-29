Restyle Minesweeper with tiles, flags and mines

- Split the art out of `game.rs` like Snake: `palette.rs` (master
  colour sub-palettes, number colours, `LOGO`), `sprites.rs` (mine
  shell, fuse and spark, flag pole and two-frame cloth, cross, clock,
  backdrop stud) and `game/draw.rs`
- Draw a studded backdrop, a brass frame round the board, raised teal
  tiles that sink in when opened, and numbers 1 to 8 outlined in their
  own colours
- Wave each flag on its own beat; give mines a lit fuse; on a loss
  scorch the hit cell, burst the shared `FIRE` blast there and show the
  other mines ring by ring with a flash; cross out wrong flags
- Open a banner over the board for `BOOM!` (hazard stripes) and
  `CLEARED!`; add mine and clock icons and three-digit counters to the
  HUD panels, a flag on the button in flag mode, and blinking corner
  brackets for the keyboard cursor
- Turn the menu into a title screen: `logo`, tagline, flags beside the
  selected board, a three-line legend and a blinking prompt
- Add tests: `screenshots`, every sprite passes `Sprite::check`, every
  colour is a master colour and the numbers differ, sprites and numbers
  fit every cell size, nothing on the board draws outside its frame,
  every text is in the font
- Redraw the landing card picture in the xtask `GAMES` table

## Deferred

- No pause screen and no status face: the game has neither, and adding
  them would be gameplay
- The landing picture draws the tiles in sky and blue: the xtask
  `PALETTE` has no teal letter

## Stats

- 1 commit; rules, controls, hit areas and `mines-core` unchanged
- 21 minesweeper tests pass; scoped checks (`-p minesweeper -p
  mines-core -p xtask`, no wasm) pass
- Before and after shots of every screen in both layouts kept outside
  the repository

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
