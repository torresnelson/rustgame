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

The engine exists (built for Skyfire, shared by every game since the
collection kit). Check the code before changing it:

- `crates/sfx/src/music.rs`: the sequencer and synth (`Song`, `Voice`,
  `Row`, `Instrument` with vibrato, PWM, glide and filter, `Mix` with
  `Echo`, `Pump` and sweeps, `render`, `render_stems`, `render_mix`,
  `MixRender` sliced, `check`, `parse` of text rows, `at_tempo`,
  `scaled`, `midi_hz`). `sfx::music::compose` writes a cue sheet in the
  house style (see `rustgame-music-compose`); `compose::demo` is a full
  example sheet.
- `crates/sandbox-ui/src/music.rs` (with `music/desktop.rs` and
  `music/web.rs`): `Music` (`want(song, level)`, `jingle`, `duck`,
  `set_tempo` on bar lines, `set_paused`, `prepare` / `release`,
  `held`, `render` a slice a frame) and `Track::{new, tempos, mixed,
  later, deferred, render_now}`, played by `music_plugin` (a bevy loop
  on the desktop, an `AudioBufferSourceNode` loop with a gain in the
  browser).
- `sandbox_ui::music::cues` and `sandbox_ui::music::kit`: the
  collection kit's game wiring and checks (section 3 below).
- `crates/sfx/src/lib.rs`: `render(&[Note])` for one-voice effects (a
  4 ms fade on every note; not for music).

The sections below say how the engine is built and what its tests
pin; keep them true when you extend it.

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

## 3. Wiring a game (the collection kit)

A game's music is three pieces (`plans/claude/collection-kit.md`,
section 2.5; `sandbox_ui::music::cues`):

- **Tracks**: `games/<name>/src/music.rs` writes the songs with
  `sfx::music::compose` and returns
  `pub fn tracks() -> Vec<Track> { cues::tracks(&cue_sheet(..)) }`:
  the title and jingles render at start-up, the stage and its hurry a
  slice a frame (`Track::later`), every loop in `cues::layers`. A game
  with its own names uses `cues::sheet(title, stage, hurry_frames,
  &jingles, &names)`.
- **`main.rs`**: `.add_plugins(GameMusic::new(music::tracks()))`
  (`GameMusic::new`, not a tuple struct). It inserts `Music`, adds
  `music_plugin` and holds the music while `Focus::hidden` (a hidden
  page or minimised window).
- **Each frame**, after the steps: `cues::apply(&mut music, game.cue(),
  &names, game.sound_on, paused)`. The fifth argument, `paused`, holds
  the music while the game is paused; `sound_on` mutes music and effects
  together (the game's one switch). Then `cues::jingle(&mut music,
  Jingle::Over, &names)` once per event (each call restarts it; call
  `apply` first, a muted jingle is dropped), and `cues::duck_for(&mut
  music, &played, |name| DUCKS.contains(&name))` with the effects played
  this frame (ducks for `DUCK_SECONDS` 0.4).
- **The game's state as a cue**: one `fn cue(&self) -> Cue`
  (`Title`, `Stage(level)`, `Hurry`, `Silent`); where danger moves the
  level or tempo, a `cues::Follow` makes a rise land at once and a fall
  only after `FOLLOW_HOLD_STEPS` (90). `CueNames::default()` is
  `"title"`, `"stage"` with the hurry at tempo label 1, `"start"`,
  `"clear"`, `"over"` and no `"best"`; `over_steps` (`OVER_STEPS` 180)
  is the wait before the title returns.

Checks, in the game's `game/tests/kit.rs` (`sandbox_ui::music::kit`,
each a `Vec<String>` of misses):
- `check_sheet(&tracks, &names)`: every cue exists, loops loop, jingles
  do not, last at most 3 s, end in silence (last 50 ms under 1e-3), and
  the over jingle fits its wait;
- `check_loops(&tracks)`: finite, peak at most `MUSIC_PEAK` 0.35, seams
  no bigger than the steps near them, no trailing silence;
- `check_repeat(music::tracks)`: the same samples every time;
- `check_mix(&tracks, &sounds(), &full, &phone_leads)`: each named
  effect's RMS (`full`) and phone band (`phone_leads`) at least its
  lead in dB over every loop, before ducking;
- `check_memory(&tracks, MUSIC_BUDGET)`: the samples held at once
  (`most_held`: start-up plus the largest render in flight) within 2 Mi
  samples, 8 MiB (decision 3; Skyfire keeps its 25 MiB).

Shares in the mix table and `sfx::measure` are in dB of the whole
(0 dB all of it, -26 dB 5 %). For ears and evidence,
`kit::write_wavs(&tracks, dir)` writes every variant and each loop
twice (`-twice.wav`), and `kit::mix_table(&tracks)` a Markdown table;
the game's `evidence` test passes the tracks to `Evidence::music`, and
`.claude/skills/rustgame-critique-evidence/scripts/evidence.sh <name>`
writes both (`evidence.sh kit` for the demo sheet).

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
