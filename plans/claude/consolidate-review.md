# Consolidation review at d894a82

Request: consolidate what has been done so far, review the codebase for
errors or bugs, and update the documentation where needed.

## State of the repository

Since `repo-analysis.md` (at 057b538) the repository has:

- all nine findings of that analysis fixed (PRs #12 and #13);
- a ninth game, Pinball (#14), with 8-bit sound effects synthesised in
  code (`crates/sfx`, `sandbox_ui::audio`, #15), and a heavier ball with
  a shuttle bumper, drop targets and a ball save (#16);
- 361 tests, CI green, the site published from `master` after CI.

## Scope

- Read in full: every file added or changed since the analysis that is
  not a test: `pinball-core`, `games/pinball`, `sfx`,
  `sandbox_ui::audio`, the widget and Pong changes, `web/game.html`'s
  audio hook, and the findings fixes (`clock`, `storage`, `web_display`,
  the sand, life and bricks pacing, xtask).
- Whole workspace, by tool: `cargo doc` with warnings as errors (broken
  links), a search for `unwrap`, `expect` and `panic!` outside tests,
  clippy `-D warnings` native and `wasm32`, the test suite.
- Docs: README, crate descriptions, module docs, against the code.

The rest of the code was reviewed in `repo-analysis.md` and has not
changed since, apart from the findings fixes read here.

## Found and fixed

1. **Broken doc link** (`crates/sandbox-ui/src/display.rs`): the public
   module doc linked to the private `gpu` module, so `cargo doc -D
   warnings` failed. Root cause: CI never built the docs. Fixed the link
   and added a Docs step to CI.
2. **SAVE light on the game over screen** (`pinball-core` `drain`): a
   drain re-armed the ball save before checking for the last ball, so the
   finished game showed SAVE. The save is now armed only for a next ball;
   a test checks it.
3. **Stale docs**: the pinball crate descriptions and `main.rs` doc did
   not mention the shuttle, targets or ball save; updated, as is the
   README's list of CI steps.

## Checked, no change needed

- `unwrap` and `expect` outside tests: all in test modules, or on
  invariants (`'?'` glyph, xtask's workspace path, serialising plain
  structs).
- `sfx::render`: no division by zero (`count >= 1` inside the loop, rests
  have nonzero pitch); samples clamped.
- `sandbox_ui::audio`: sounds before the first gesture are dropped and
  the buffers are made once a context exists; muting drops the queue.
- `steps_due`: caps catch-up at 4 steps and drops the rest.
- Pinball: the containment and no-stall sweeps pass with the shuttle and
  targets; the shuttle's gaps to the posts and bumpers are wider than the
  ball.

## Noted, left as is

- A lane bonus and a target bonus in the same substep show one banner
  (points and sounds are both counted).
- `web_display` skips redrawing an unchanged canvas, but every game
  redraws each frame, so the skip never applies. Harmless.
- A WebKit-only `AudioContext` (Safari before 14.1) fails the type check
  and plays no sound.
- Sizes: each game is 5.2 MB of wasm, about 1.5 MB compressed, as the
  README says. The numbers in `repo-analysis.md` are of that snapshot.
