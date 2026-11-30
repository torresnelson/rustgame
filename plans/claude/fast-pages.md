# Faster Pages site build

## Problem

The Pages `Build the site` step took 21 minutes for 22 games. The log shows
each game built by its own `cargo build -p <game>` in turn: about 50 s of
single-threaded fat LTO link (`lto = true`, `codegen-units = 1`) plus about
12 s of `wasm-opt -Oz`, one game after another on a 4-core runner. Every new
game adds about a minute.

## Plan

- `cargo xtask build-web` builds every selected game in one
  `cargo build -p a -p b ...`; cargo links the games in parallel, one per
  core. All games share the same bevy features, so feature unification does
  not change any game's wasm.
- `wasm-bindgen`, `wasm-opt` and the game page then run per game on scoped
  threads (`std::thread::scope`), at most one per core; the first error in
  game order fails the build. No new dependencies.
- Tests: the build command holds a `-p` for every game; the parallel helper
  visits every game for any worker count and reports an error.
- Check with a real `build-web` of two games before merging; confirm the
  Pages time on the next deploy.
