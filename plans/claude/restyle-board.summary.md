Restyle Four in a Row and Sand Simulator

- Four in a Row: a wooden table; a bevelled blue board with a shadow,
  the discs drawn behind its face so a falling disc shows only through
  the holes; discs from an 18 x 18 sprite at scale 2 that spring up as
  they land; flashing winning discs joined by a glowing bar; a result
  banner opening in the cursor row; a title menu with a graded logo,
  tagline, disc stacks, a disc marker and a blinking prompt
- Sand Simulator: speckled three-tone sand, water with moving dithered
  ripples and a lit, glinting surface, stone blocks with lit and
  shadowed edges and cracks, a dark back wall with seams, a framed
  sandbox, a tool palette with 8 x 8 icons, a styled title with a tool
  legend and dunes, a PAUSED box
- Sand cells are drawn as runs of one colour per row with the wall in
  the same runs: about the cost of the old one rect per cell
- Both games get `palette.rs` (master colours only), `sprites.rs` and
  `game/draw.rs`; gameplay, rules, controls, sounds and hit areas are
  unchanged
- Tests: `screenshots`, every sprite three colours and clear, master
  palette, font characters, every screen in both layouts, nothing drawn
  outside the board or sandbox
- Landing card pictures redrawn for both games

## Deferred

- Game of Life moved to its own branch and agent.

## Stats

- 2 commits
- Scoped checks (`checks.sh --no-wasm -p four-in-a-row -p sand-simulator
  -p xtask`): fmt, clippy, test passed, 65 tests; rustdoc clean for both
  games. CI runs the full suite with wasm32.

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
