Add Four in a Row, a drop-discs board game

- Add `crates/four-core`: a 7 x 6 `Board` where discs fall to the lowest
  free cell, lines of four across, up or diagonal win (every disc of a
  double line is listed in `winning()`), a full board draws, `undo()`
  takes a disc back, and a `Record` of wins, losses and draws per
  difficulty saved as text (`record_text`, `parse_records`)
- Add `four_core::computer`: negamax with alpha-beta, centre-first move
  order, a one-ply win check at every node, a score of centre discs and
  open twos and threes; EASY depth 2 with 30 % random moves, MEDIUM depth
  4 and HARD depth 7, both always taking a win and blocking a loss; random
  choice among equal best columns
- Test the rules without an engine: drops, full columns, wins in every
  direction at the edges and corners, a disc finishing two lines, a drawn
  full board, undo, the computer winning before blocking and blocking
  across and up, a two-move forced win, easy's randomness, the depth
  order, the hardest search under 20 000 nodes on open boards, and the
  record text round trip
- Add `games/four-in-a-row`: a mode menu with the record under each
  difficulty, landscape and portrait layouts (portrait: board above big
  NEW, UNDO, MENU, SOUND buttons), a falling disc animation in fixed
  steps, a short computer pause, a flashing winning line, keys, mouse and
  taps, undo for two players only, Esc to the menu in the browser
- Add 8-bit sounds made in code: `drop`, `win`, `lose`, `draw`, `select`,
  and `s` (or SOUND) to mute
- Register the game in the workspace, `xtask` `GAMES` (landing page and
  `/fourinarow/`), the `pages.yml` comment, the `widgets` module doc and
  the README

## Deferred

- Played through the draw and input tests and a desktop/wasm build, not
  on a phone

## Stats

- 1 commit, 2 new crates (`four-core`, `four-in-a-row`)
- 483 tests passing (21 in `four-core`, 16 in `four-in-a-row`), 0 failed
- `checks.sh`: fmt, clippy native and `wasm32`, tests, docs, wasm build
  all pass
- Hardest search: 8 564 nodes at worst, 11 ms natively in release

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
