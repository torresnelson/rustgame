---
name: rustgame-music-engine
description: Build, extend and debug the music system of rustgame - a bevy-free song sequencer and multi-voice chip synthesiser that renders songs to sample buffers (phase-continuous voices, a sample-exact row grid, mixing headroom), and looping music playback in sandbox_ui::audio on the desktop (bevy PlaybackSettings::LOOP and AudioSink) and in the browser (AudioBufferSourceNode loop, GainNode, suspend on hidden tab), with music volume, ducking under effects, cue switching and mute - proved with deterministic tests. Use whenever music must be added to the engine or a game, music does not loop, clicks, drifts, is too loud, keeps playing when muted or hidden, or a game needs to switch songs in rustgame.
---

# The rustgame music engine

Music is rendered once per song into a mono buffer at
`sfx::SAMPLE_RATE` (22 050 Hz) and looped by each platform's own
looping, so playback is sample-exact and costs almost no CPU. This is
"option A" in `plans/claude/research/music-tech.md`, which has the
sources, alternatives and costs.

## Current state

Check before building; this may have changed:

- `crates/sfx/src/lib.rs`: `render(&[Note]) -> Vec<f32>` plays notes
  one after another (one voice), restarts phase on every note and fades
  every note in and out over `FADE_SECONDS` (4 ms). Fine for effects;
  for music it dips between joined notes.
- `crates/sandbox-ui/src/audio.rs`: `Audio { sounds, queue, muted }`
  plays one-shot buffers queued per frame; no loop, stop, volume or
  song switching. Desktop spawns `AudioPlayer` with
  `PlaybackSettings::DESPAWN`; the browser keeps one `AudioBuffer` per
  sound in a thread-local and connects each source straight to the
  output.
- `web/game.html` unlocks `window.gameAudio` on the first tap or key;
  nothing suspends it when the tab is hidden.

If no music module exists yet, build it in the order below, in its own
branch, with a plan in `plans/claude/music-engine.md`.

## 1. Song data and renderer (bevy-free)

Put it in `sfx` as a `music` module (or a new `crates/chiptune` that
depends only on `sfx` if it grows large). No new dependencies.

- `Song { rows_per_beat, frames_per_row, voices, intro_rows, ... }`
  with a list of voices; each voice is a list of rows: note on, note
  off, hold, or rest, plus per-note instrument settings (wave and duty,
  volume envelope, arpeggio offsets, vibrato, slide).
- **Sample-exact grid**: samples per row is an integer computed once
  from frames per row at 60 Hz (`SAMPLE_RATE * frames / 60` rounded),
  so the song length is exactly rows x samples per row and loops never
  drift.
- **Phase-continuous voices**: each voice keeps its oscillator phase
  across rows; a held note never restarts. Fade only at note on and
  note off (a few ms), never between held rows.
- **Mixing**: sum voices with fixed gains whose total is at most 1, so
  no clipping; keep a master music gain below effects (about 0.5).
- **Arpeggio and vibrato** advance once per 60 Hz frame, like the
  classic engines; envelopes too.
- **Noise drums** reuse the `Lfsr`; seed it per song so renders are
  deterministic.
- **Loop seam**: the first and last samples are near zero and the wrap
  is continuous; end held notes before the seam unless they are meant
  to continue.
- **Speed**: skip `powf` when a note has no slide; render in tens of
  milliseconds natively. Measure the wasm render time and report it.
- **Variants**: a hurry-up is the same song rendered with fewer frames
  per row; layers are renders with some voices muted.

### Tests (in `crates/sfx/src/tests.rs` or the new crate's)

- Length equals rows x samples per row, exactly.
- The same song renders the same samples every time.
- Every sample lies within the gain headroom (no clipping).
- The loop seam is continuous (last and first samples close, no step).
- A held note has no dip (minimum envelope across a row boundary).
- Pitch: count zero crossings of a single held note and compare with
  the expected frequency.
- A jingle ends in silence; a loop has no trailing silence.

## 2. Playback (`sandbox_ui::audio`)

Add a `Music` resource next to `Audio`, with a small pure API that tests
can drive: `songs: Vec<(&'static str, Vec<f32>)>`, `play(name)`,
`stop()`, `volume`, `muted`, `duck(seconds)`. A system applies changes:

- **Desktop**: spawn the song with `AudioPlayer` and
  `PlaybackSettings::LOOP` plus a `MusicTrack` marker; control it
  through its `AudioSink` (volume, pause, stop). Despawn to switch
  songs. Check by ear that the loop is gapless (unconfirmed in the
  research); if not, render two loops into the buffer or append to one
  sink.
- **Browser**: in the existing thread-local, keep one
  `AudioBufferSourceNode` with `set_loop(true)` and `loop_start` and
  `loop_end` for an intro, connected through a `GainNode` for volume,
  ducking and fades (`gain.set_target_at_time`). A node starts only
  once: make a new one for every play. Needs the `GainNode` and
  `AudioParam` web-sys features in `crates/sandbox-ui/Cargo.toml`
  (justify them in the PR).
- **Hidden tab**: in `web/game.html`, suspend `window.gameAudio` on
  `visibilitychange` when hidden and resume when visible. Desktop
  pauses music when the game pauses.
- **Mute**: one switch silences music and effects; keep the existing
  per-game `sound_on` behaviour and add music to it.
- **Ducking**: lower music for the length of loud effects, keep it
  audible; never cut the bass.
- **Memory**: about 2.6 MB of f32 per 30 s of music, more on the
  desktop (WAV copy and loop buffer). Keep loops at or under 60 s, drop
  the f32 `Vec` once handed to the platform, render songs at load and
  not during play.

Test the pure state (`play`, `stop`, switching, mute, duck timers) like
the existing `audio.rs` tests.

## 3. Wiring a game

- Songs live in the game crate's `sounds.rs` (or `music.rs`), next to
  its effects, as song data that renders at start-up.
- The core crate reports state changes (title, playing, danger, wave
  clear, game over) as it already reports sounds; the game crate maps
  them to `music.play(...)`. Switch on bar lines where it matters.
- Follow `rustgame-sound` for effect names and the browser audio
  unlock.

## 4. Verify

- `cargo test -p sfx -p sandbox-ui` and the game's tests.
- Write a song to WAV with `sfx::wav_bytes` into the session scratchpad
  and listen to it on the desktop; check the loop by playing it twice
  back to back.
- In the browser (`cargo xtask build-web <game>`): music starts after
  the first tap, loops, ducks, mutes, and stops when the tab is hidden.
  Say plainly if you could not test in a browser.
- Report wasm size before and after and render time.
- Run `rustgame-checks`.
