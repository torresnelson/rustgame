# Faster builds

Goal: shorter compile times locally and in CI by building only the bevy
pieces the games use and less debug info.

## Findings

- The desktop enables bevy's `2d` preset. It pulls in text, UI, gizmos,
  scenes, picking, gamepads (gilrs), clipboard, PNG, Vorbis, animation and
  more. The games only use sprites from a code-built `Image`, a 2D camera,
  the window and WAV sound.
- `bevy_state` is enabled but no game uses `States`.
- Dev builds emit full debug info for all ~500 crates. That accounts for most
  of the 42 GB `target` and much of the link time.
- CI saves the rust cache on every PR run, which takes about 49 s, and a
  branch cache is seldom reused.

## Steps

1. Replace `2d`, `bevy_state` and `audio` in `crates/sandbox-ui/Cargo.toml`
   with `bevy_sprite_render`, `bevy_audio`, `wav` and `multi_threaded`.
2. Set `[profile.dev] debug = "line-tables-only"` and
   `[profile.dev.package."*"] debug = false`.
3. Set rust-cache `save-if` in `ci.yml` to master pushes only.
4. Measure a clean `cargo test --workspace --no-run` before and after.
5. Run the full checks, and launch one game on the desktop.
