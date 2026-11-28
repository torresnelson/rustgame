Review the code since the analysis and fix what it finds

- Fix the private `gpu` link in `sandbox_ui::display`'s docs, which made
  `cargo doc -D warnings` fail, and add a Docs step to CI
- Arm the pinball ball save only for a next ball, so the game over
  screen no longer shows SAVE; test it
- Bring the pinball crate descriptions, `main.rs` doc and the README's
  CI steps up to date
- Record the review, its scope and what was left as is in
  `plans/claude/consolidate-review.md`

## Stats

- 1 commit
- 361 tests passing, 0 failed
- `cargo fmt --check`, `clippy -D warnings` (native and `wasm32`),
  `cargo doc -D warnings` clean

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
