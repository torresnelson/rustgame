---
name: rustgame-checks
description: Run and interpret the rustgame repository's checks (cargo fmt, clippy native and wasm32, tests, rustdoc, wasm build) the way CI does, through nix-shell. Use whenever you change Rust code in rustgame, before saying work is done, before committing or opening a PR, when CI fails, or when the user asks to test, lint, verify, or "check" anything in this repo - even a one-line change.
---

# rustgame checks

CI (`.github/workflows/ci.yml`) fails a pull request on any of: format,
clippy with `-D warnings`, tests, rustdoc with `-D warnings` (broken doc
links), or the `wasm32-unknown-unknown` build. Running the same steps
locally first saves a CI round trip, and the user wants every claim of
"it passes" backed by an actual run.

## Run them

Use the bundled script; it runs the CI steps in order, keeps going after a
failure so you see everything at once, and prints one line per step:

    .claude/skills/rustgame-checks/scripts/checks.sh

While iterating, check only what you touched (fmt still covers the whole
workspace, which is cheap):

    .claude/skills/rustgame-checks/scripts/checks.sh -p pinball-core -p pinball

Run the full set once before you report the work as done. Use a long
timeout (10 minutes): a cold build compiles bevy. A fresh git worktree
starts with an empty `target/`, so its first build can take over 10
minutes; run it in the background and keep working.

Never point two worktrees at one `CARGO_TARGET_DIR` (for example the main
checkout's `target/` to skip that cold build). Cargo gives a workspace
crate the same artifact names in every worktree, so one worktree's build
overwrites another's test binaries and rustdoc metadata: tests that do not
exist in your code run and fail, or your own failures are hidden. This
happens even when the builds do not overlap in time. If a test you never
wrote shows up, or a result makes no sense for your diff, suspect this
first.

The script enters `nix-shell` itself when it is not already inside one,
because bevy needs native libraries (alsa, udev, wayland, xkbcommon) that
`shell.nix` provides. Do not try to install them another way.

Output ends with `ALL CHECKS PASSED` or `N CHECK(S) FAILED`, plus test
totals. Each failing step prints its last 30 lines and the path of its full
log.

## Fixing failures

- **fmt**: run `cargo fmt --all` (inside `nix-shell --run`), never hand-format.
- **clippy**: fix the code, not the lint. `#[allow]` only with a comment
  saying why, and only when the lint is wrong for this case. Common ones
  here: `manual_is_multiple_of` (use `.is_multiple_of(n)`), needless
  borrows, `too_many_arguments` on bevy systems (group params into a
  `SystemParam` or a resource rather than allowing it).
- **clippy-wasm32 / build-wasm32 only**: code that compiles natively but
  not for the browser. Usually a native-only API (`std::time::SystemTime`,
  `std::fs`, threads) used outside `#[cfg(not(target_arch = "wasm32"))]`.
  Use `sandbox_ui::clock` and `sandbox_ui::storage`, which work on both.
- **docs**: an intra-doc link to a private item from a public one, or to
  something that does not exist. Link to a public item or use plain
  backticks.
- **test**: read the assertion message, reproduce with
  `cargo test -p <crate> <test_name> -- --nocapture`, fix the cause. Never
  weaken or delete a test to make it pass unless the behaviour it pins was
  deliberately changed, and say so if you do.

## Reporting

Report exactly what ran and what it said, e.g. "checks.sh: all 6 steps
passed, 361 tests passed, 0 failed". If you ran only a subset, say which.
If something fails that you did not cause (it fails on `master` too), say
that and show the output instead of silently skipping it.
