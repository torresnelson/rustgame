# Four in a Row

## Request

Add the traditional drop-discs, line-up-four board game as a new game,
in this repo's chunky 8-bit look and with no trademarked product name:
crates `four-core` (rules, computer) and `four-in-a-row` (bevy app), site
path `fourinarow`, title "Four in a Row". One player against the computer
(easy, medium, hard) and two players on one device; a record per
difficulty; desktop and phone controls, both orientations; 8-bit sounds.

## Rules (`crates/four-core`)

- 7 columns x 6 rows (`COLUMNS`, `ROWS`); a cell is `(column, row)` with
  row 0 at the bottom.
- `Board::drop(column)` puts the current player's disc on the lowest free
  cell and passes the turn; errors for no such column, a full column, or a
  finished game (the turn is kept).
- A line of `LINE = 4` across, up or on either diagonal through the new
  disc wins. `Board::winning()` lists every disc in a winning line (one
  disc can finish two lines; all of them light up).
- A full board with no line is a draw.
- `Board::undo()` takes back the last disc whatever the result.
- `Grid` is the plain disc array the computer searches (`Copy`, no
  allocation); `Board` wraps it with the turn, moves and status.

## Computer (`four_core::computer`)

- Negamax with alpha-beta, columns tried centre first (3 2 4 1 5 0 6).
- Every node first checks for a winning drop of the side to move (a one
  ply look further than the depth, cheap and it stops blunders at the
  horizon). Wins score `WIN - plies`, so it takes the quickest win and
  delays a loss.
- Leaf score for the side to move: +3 per own disc in the centre column,
  +5 per line of four cells with three own discs and a gap (open three),
  +2 with two own discs and two gaps, minus the same for the other side.
- The root searches each column with a window just under the best so far,
  so ties keep exact scores and the computer picks at random among them.

| Difficulty | Depth | Extra |
| --- | --- | --- |
| EASY | 2 | 30 % of moves random (`EASY_RANDOM`); no forced win/block check |
| MEDIUM | 4 | takes an immediate win, else blocks an immediate loss |
| HARD | 7 | same checks |

Depth 7 is bounded for the browser: the node count test keeps the
hardest search under `MAX_NODES = 20_000` on the empty board and a few
early positions (the widest trees). Measured: 8 564 nodes at worst, 11 ms
for the empty board natively in release (24 ms in the test profile).

## Game (`games/four-in-a-row`)

- Screens: menu (EASY, MEDIUM, HARD with the record under each, TWO
  PLAYERS) and the board.
- Red (player one, the human against the computer) and yellow. The human
  starts the first game after the menu; then the first player alternates
  with every new game.
- A dropped disc falls from the cursor row with `DROP_START_SPEED = 0.15`
  rows per step and `DROP_GRAVITY = 0.05` rows per step squared: 13 steps
  (about 0.22 s) to the bottom row. The board state changes at once; only
  the drawing waits, and no drop is taken while a disc falls.
- The computer waits `THINK_STEPS = 24` steps (0.4 s) after the board
  settles, then searches and drops.
- The winning discs flash with a white rim every `FLASH_STEPS = 15` steps.
- Fixed 1/60 s steps via `sandbox_ui::clock::steps_due`.
- Record: `[Record; 3]` (wins, losses, draws) saved under
  `fourinarow.record` as one "w l d" line per difficulty with
  `sandbox_ui::storage::save_text`; counted when the deciding disc is
  dropped. Two-player games are not recorded.

### Layouts

- Landscape 480 x 360: title over the board, cell 44 (board 308 x 264,
  cursor row above); side column with TURN/RESULT and record boxes, NEW,
  UNDO, MENU, SOUND buttons and three lines of key help (desktop only).
- Portrait 360 x 640: title, the two boxes side by side, cell 48 (board
  336 x 288), then big 2 x 2 buttons (168 x 72) under the board.
- UNDO is shown and active in two-player games only.

### Controls

- Menu: up/down (or w) + enter/space, 1-4, hover and click or tap.
- Board: left/right or a/d move the cursor, the mouse moves it too; enter,
  space or down drops; a click or tap anywhere in a column (cursor row
  included) drops there; once a game is over the same starts the next one.
- u undo (two players), n new game, m menu, s sound off/on, esc quits on
  the desktop and goes to the menu in the browser.

### Sounds (`sounds.rs`, `crates/sfx`)

- `drop`: noise clack and a low knock, when a disc lands.
- `win`: major arpeggio up to the octave (a human win, or any two-player
  win).
- `lose`: slow triangle walk down (the computer won).
- `draw`: two even pulse notes.
- `select`: thin blip for menu choices, new game, undo and sound on.

## Registration

Root `Cargo.toml` workspace dependency, xtask `GAMES` (every game, Rocks included) and its
module doc, the `pages.yml` comment, README (game list, new-games
paragraph, controls, layout block, run list).
