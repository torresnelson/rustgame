Build all games in one cargo run for Pages

- Build every selected game in one `cargo build -p a -p b ...` in
  `cargo xtask build-web`, so cargo links the games in parallel
- Run `wasm-bindgen`, `wasm-opt` and the game page per game on scoped
  threads through `for_each_parallel`, at most one per core
- Replace `build_game` with `package_game`, which only binds, shrinks and
  stages an already built game
- Extend `commands_build_bind_and_optimise` and add
  `parallel_tasks_visit_every_game_and_report_errors`
- Check with a real `build-web` of `pong` and `lights` (5.1 MB each, landing
  page written)

## Deferred

- Measure the Pages time on the next deploy (was 21 min for 22 games)

## Stats

- 1 commit, 4 files changed
- xtask: fmt, clippy and 24 tests pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
