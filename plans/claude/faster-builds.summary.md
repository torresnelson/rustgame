Build only the bevy parts the games use

- Replace bevy's `2d`, `bevy_state` and `audio` features in
  `crates/sandbox-ui/Cargo.toml` with `bevy_sprite_render`, `bevy_audio`,
  `wav` and `multi_threaded`; this drops text, UI, gizmos, scenes, picking,
  gilrs, clipboard, PNG and Vorbis
- Drop the 1265 lines of no longer used packages from `Cargo.lock`
- Emit line tables only for workspace crates and no debug info for
  dependencies in `[profile.dev]`
- Save the CI rust cache on master pushes only (`save-if`)

## Deferred

- Tuning `web-release` LTO or codegen units: it trades the browser download
  size for build time, and the Pages build already runs in parallel

## Stats

- 1 commit, 6 files changed
- Native crates for `sandbox-ui`: 507 -> 399
- Clean `cargo test --workspace --no-run`: 876.8 s -> 307.9 s
- `target/` after that build: 42 GB -> 3.5 GB
- checks.sh: all 6 steps passed, 1466 tests passed, 0 failed
- Pong smoke run on the desktop: Vulkan renderer, no errors

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
