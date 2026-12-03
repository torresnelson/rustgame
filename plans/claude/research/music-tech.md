# How should rustgame add looping 8-bit music on desktop and in the browser?

**Answer**: The repo has no music today. Every sound is a short one-shot,
synthesised in code by `crates/sfx`, played on desktop as a WAV
`AudioSource` that despawns when it ends, and in the browser as a fresh
`AudioBufferSourceNode` connected straight to the destination. There is no
looping, no volume control (only "drop new plays when muted") and no voice
handles. The smallest change that fits the repo is to pre-render a loop
once at start-up. A new bevy-free crate (or an `sfx` module) turns a
pattern/track description into `Vec<f32>` at `sfx::SAMPLE_RATE`. A
`Music` resource in `sandbox_ui::audio` loops that buffer with
`PlaybackSettings::LOOP` on desktop and with `AudioBufferSourceNode.loop`
behind a `GainNode` in the browser. This needs no new crates, only two
more web-sys features (`GainNode`, `AudioParam`). Memory is about 2.6 MB
per 30 s of f32 audio per copy. That is acceptable for one track per game.

## Findings

### Current architecture (repo, confirmed)
- **Synth**: `sfx::render(&[Note]) -> Vec<f32>`, mono, `SAMPLE_RATE = 22_050`
  (`crates/sfx/src/lib.rs:8`). Waves are `Square { duty }`, `Triangle` and
  `Noise`. Noise is a 15-bit NES LFSR seeded `0x5B59` on every `render` call,
  so output is deterministic (`lib.rs:14-22`, `54-73`). Each note has an
  exponential pitch sweep and a linear volume ramp (`lib.rs:80-101`). Every
  note fades in and out over 4 ms (`lib.rs:11`, `102-103`). Phase resets to
  0 at each note (`lib.rs:77`).
  `wav_bytes` writes 16-bit mono PCM (`lib.rs:111-131`).
- **One voice per render**: notes play strictly one after another. There
  is no mixer or polyphony, and no tempo or step concept. Note length is
  `round(seconds * 22050)` per note (`lib.rs:49-51`), so tempos whose step
  is not a whole number of samples drift by rounding.
- **Tests** cover length, volume bounds, pitch by zero crossings, sweep
  direction, click-free edges, noise repeatability and the WAV header
  (`crates/sfx/src/tests.rs:13-83`).
- **Playback layer**: `Audio { sounds: Vec<(&'static str, Vec<f32>)>, queue,
  pub muted }` with `play(name)`. A `Last` system plays the queue
  (`crates/sandbox-ui/src/audio.rs:17-51`). `muted` only drops queued sounds
  (`audio.rs:42-45`). Nothing stops or ducks a sound that is already
  playing.
- **Desktop**: lazily builds one `Handle<AudioSource>` per sound from
  `sfx::wav_bytes` and spawns `AudioPlayer` + `PlaybackSettings::DESPAWN`
  (`audio.rs:60-87`). The bevy features are `bevy_audio` and `wav` only
  (`crates/sandbox-ui/Cargo.toml:19-26`).
- **Browser**: bevy audio is not built. A thread-local holds the
  `AudioContext` and one `AudioBuffer` per sound, created at 22 050 Hz from
  the f32 samples (`audio.rs:100-126`). Each play makes a source node ->
  `destination()` -> `start()` (`audio.rs:128-133`). Sounds before the
  context exists are dropped (`audio.rs:141-147`).
- **Unlock**: `web/game.html:113-126` creates or resumes
  `window.gameAudio` on capture-phase `pointerdown`, `touchend` and
  `keydown`. There is **no `visibilitychange` handling** (grep of
  `web/game.html`).
- **Games**: each has `games/<g>/src/sounds.rs` returning named renders.
  For example, skyfire's `tune` helper chains equal notes
  (`games/skyfire/src/sounds.rs:13-24`). `main.rs` inserts
  `Audio::new(sounds::sounds())` (`games/pinball/src/main.rs:88-89`) and
  each frame sets `audio.muted = !game.sound_on` and plays
  `game.take_sounds()` (`games/pinball/src/main.rs:145-148`; the same in
  all 25+ games). The mute toggle lives in game state (`sound_on`,
  `games/skyfire/src/game.rs:262,429`). The closest thing to music is a
  result jingle (`games/trails/src/game.rs:19-20,283-284`).
- **Rules**: `.claude/skills/rustgame-sound/SKILL.md:8-10` says no audio
  files, sounds are code and testable, and volumes are 0.1-0.45
  (`:53`). Workspace sets `unsafe_code = "forbid"` (`Cargo.toml:73-74`).
  Logic goes in bevy-free crates with tests
  (`.claude/skills/rustgame-design-doc/SKILL.md:68`).

### Desktop: bevy 0.20.1 audio (confirmed, docs.rs and the v0.20.1 tag)
- Versions in use: bevy 0.20.1, bevy_audio 0.20.1, rodio 0.22.2, cpal
  0.17.3 (`Cargo.lock:445,553,4049,1860`). The sources are not in the
  local registry (desktop audio not yet compiled here), so they were read
  on GitHub and docs.rs.
- `PlaybackSettings::LOOP` "Will play the associated audio source in a
  loop". Its fields include `volume: Volume`, `paused`, `muted`, and
  builders `with_volume`, `paused()`, `muted()` [1].
- Loop is implemented as `sink.append(decoder.repeat_infinite())`. For
  Loop and Once, an `AudioSink` component is inserted on the entity. The
  sink volume is `settings.volume * global_volume.volume`, set at creation
  [2].
- rodio `repeat_infinite` "works by storing the data in a buffer, so the
  amount of memory used is proportional to the size of the sound" [3].
- The `AudioSink` (via `AudioSinkPlayback`) offers `set_volume`, `pause`,
  `play`, `mute`, `toggle_mute` and `stop` at runtime [4]. A `Music` marker
  component plus `Query<&mut AudioSink, With<Music>>` gives
  mute/pause/fade.
- Generated audio without WAV: the `Decodable` trait (`type Decoder:
  Source + Iterator<Item = Sample>`, `fn decoder(&self)`) is registered
  with `App::add_audio_source::<T>()`. Bevy's own `Pitch` source
  synthesises a sine wave this way [5][6]. bevy_audio re-exports
  `Source`, `Sample` and `SampleRate` from rodio, so no direct rodio
  dependency is needed [6].

### Browser: Web Audio (confirmed, MDN)
- `AudioBufferSourceNode.loop` defaults to false. When true, playback
  jumps from `loopEnd` back to `loopStart` [7]. Looping inside one buffer
  is sample-accurate on the audio thread, with no JS timing.
- `start()` throws `InvalidStateError` if the node was already started,
  "even if the node is no longer running because of a prior call to
  `stop()`". The `when` argument is absolute `AudioContext.currentTime`
  [8]. Restarting music means a new node over the same `AudioBuffer`.
- `AudioBuffer` is "non-interleaved IEEE754 32-bit linear PCM" and is
  "designed to hold small audio snippets, typically less than 45 s" [9].
  A 30-45 s loop is within that guidance; 60 s is past it, though it is
  guidance, not a limit (likely). Sample rates of 8 000-96 000 Hz must be
  supported [10], so 22 050 Hz is fine, as the effects already prove.
- Volume and fades: `GainNode.gain.setTargetAtTime(target, startTime,
  timeConstant)`. About 95 % of the way there after 3 time constants [11].
- Hidden tab: `visibilitychange` is Baseline widely available (since
  April 2021) [12]. `AudioContext.suspend()` halts the context clock and
  reduces CPU and battery use. `resume()` restarts it [13].
- Real-time streaming on the web would need a lookahead scheduler.
  "A good place to start is probably 100ms of lookahead time, with
  intervals set to 25ms" [14]. Fully real-time synthesis would need an
  AudioWorklet (a separate JS module), which is much heavier for this
  repo (likely).
- web-sys 0.3.107 bindings exist: `set_loop`, `set_loop_start` and
  `set_loop_end` (feature `AudioBufferSourceNode`, already on);
  `create_gain` needs features `BaseAudioContext` + **`GainNode`**;
  `gain()` and `set_target_at_time` need **`AudioParam`**;
  `AudioContext::suspend/resume` are already available (registry
  `web-sys-0.3.107/src/features/gen_AudioBufferSourceNode.rs:72-120`,
  `gen_BaseAudioContext.rs:271-274`, `gen_AudioParam.rs:107`,
  `gen_AudioContext.rs:227,688`). Features enabled today:
  `crates/sandbox-ui/Cargo.toml:34-49`.

### Cost (arithmetic, confirmed; CPU timing unverified)
- Samples: 30 s = 661 500; 60 s = 1 323 000 at 22 050 Hz mono.
- f32: 2.65 MB (30 s) / 5.29 MB (60 s). i16: 1.32 MB / 2.65 MB.
- Desktop copies: `Vec<f32>` in `Audio` + WAV i16 bytes in the
  `AudioSource` + rodio's `repeat_infinite` buffer (decoded samples) =
  about 3 copies. That is 6.6 MB for 30 s, 13 MB for 60 s (likely; rodio's
  in-memory sample type was not checked). Dropping the `Vec<f32>` after
  upload saves one copy.
- Browser copies: `Vec<f32>` in wasm linear memory + the `AudioBuffer`
  (browsers may resample internally to the context rate of 44.1/48 kHz,
  doubling that copy; unverified) = 5.3-8 MB for 30 s. wasm memory grows
  but never shrinks, so drop the Vec after `copy_to_channel`.
- CPU: rendering is a few float ops per sample per voice, plus a `powf`
  per sample (`lib.rs:81`). 4 voices x 60 s is about 5.3 M voice-samples.
  Estimated tens of ms native and a few hundred ms in an `opt-level = "z"`
  wasm (`Cargo.toml:91-94`). **Unverified: measure**. Skipping `powf`
  when `hz.0 == hz.1` is a cheap win.
- wasm size: today each game is about 5.1-5.2 MB wasm and 1.5 MB gzipped
  (`plans/claude/consolidate-review.md:67`,
  `plans/claude/rocks.summary.md:38`). A sequencer plus note tables is
  likely a few KB. The extra web-sys features add only bindings for the
  methods called.

## For rustgame

### Gaps for music
1. No mixer: `render` is monophonic, so channels (pulse 1, pulse 2,
   triangle, noise) must be summed and scaled.
2. No tempo grid: per-note float seconds round independently. A sequencer
   should count in whole samples per step so loop length is exact.
3. Per-note 4 ms fade-out/in at every boundary gives a dip between legato
   notes. That is fine for staccato chiptune, but held notes should be
   rendered as one note. The loop seam itself is click-free because every
   track starts and ends at 0.
4. No playback handle: no stop, volume, pause or crossfade. `muted` does
   not silence already-playing audio (`audio.rs:42-45`).
5. Hidden tab: nothing suspends `gameAudio` (`web/game.html:113-126`), so
   a looping source keeps playing in a background tab (likely; the frame
   loop is throttled there, the audio thread is not).

### Option A (recommended): pre-rendered loop, platform loop playback
- Logic: a new bevy-free crate `crates/chiptune`, depending only on
  `sfx`, or a `sfx::music` module if it stays small. It holds `Song {
  bpm, steps_per_beat, channels: [Pattern; N] }` ->
  `render_song(&Song) -> Vec<f32>`. Each channel is rendered with
  `sfx::render` on an integer sample grid, then mixed with a fixed
  per-channel gain (sum of gains <= 1, so no clipping and the clamp in
  `lib.rs:104` never bites).
- Playback: add `Music { track: Option<Vec<f32>>, playing, volume }` to
  `sandbox_ui::audio`. Desktop: one entity with
  `AudioPlayer(handle) + PlaybackSettings::LOOP.with_volume(..)` and a
  marker. Mute and fade through `AudioSink`. Web: keep `(AudioBuffer,
  AudioBufferSourceNode, GainNode)` in the existing thread-local, with
  `set_loop(true)`. Mute = gain `setTargetAtTime(0, now, 0.02)`. Stop =
  `stop()` and drop the node. Add a `visibilitychange` listener in
  `web/game.html` that calls `gameAudio.suspend()/resume()`.
- Trade-offs: simplest and sample-exact on both platforms. Cost is MBs
  of memory and a one-time render at start-up (or lazily on first play).
  The track is fixed per song (no tempo-up on danger without a second
  render).

### Option B: short pattern buffers scheduled on the clock
- Render each 1-4 bar pattern once (KBs to a few hundred KB each).
  Desktop appends patterns to one sink in order. Web uses a lookahead
  scheduler that calls `start(when)` on consecutive `currentTime`
  boundaries [8][14].
- Trade-offs: low memory, arrangement can change at runtime (intensity
  layers, speed-up). But it adds scheduling code on two platforms. Web
  timing depends on the bevy frame loop running (it stalls in hidden
  tabs, which is acceptable if the context is suspended too). Seams
  between buffers are sample-accurate on the Web Audio clock only if
  `when` is computed from sample counts, not frame time.

### Option C: real-time synthesis
- Desktop: implement `Decodable` with a synth iterator on the audio
  thread [5]. Web: an AudioWorklet or the deprecated ScriptProcessorNode.
- Trade-offs: constant memory and fully dynamic. But the web side needs a
  separate worklet module and wasm loading in the worklet scope, which
  breaks the "one wasm + game.html" shape. It is hard to test end to end.
  Not recommended now.

### Tests (bevy-free crate)
- Exact length: `render_song(&s).len() == bars * steps * samples_per_step`.
- Determinism: two renders are equal (the noise LFSR is per-call seeded,
  `lib.rs:73`).
- Loop seam: `|first| and |last|` below 0.01, and the difference between
  the last and first sample is small (continuity on wrap).
- Headroom: all `|s| <= 1.0` and peak at or below the sum of channel
  gains. Audible: RMS above a floor.
- Pitch: reuse the zero-crossing helper idea from
  `crates/sfx/src/tests.rs:6-11` on a single-channel bar.
- In `sandbox_ui`: `Music` state transitions (play, mute, unmute, stop)
  as pure-state unit tests like `audio.rs:168-187`.
- Design flag: songs must be original compositions. Do not transcribe
  existing game themes.

## Gaps
- bevy_audio and rodio sources were not in `~/.cargo/registry`. Loop
  behaviour comes from the v0.20.1 GitHub tag and docs.rs. Whether rodio's
  WAV `repeat_infinite` is perfectly gapless was not confirmed. Settle it
  by looping a 1 kHz test tone on desktop and listening, or by reading
  `rodio-0.22.2/src/source/repeat.rs`.
- Whether browsers resample a 22 050 Hz `AudioBuffer` at creation (memory)
  or at playback was not confirmed. Check the Web Audio spec or measure in
  devtools.
- Render CPU time in wasm is an estimate. Time `render_song` with
  `js_sys::Date::now()` in a web build.
- Whether bevy's winit loop fully stops in a hidden tab (versus being
  throttled) was not verified for bevy 0.20.

## Sources
1. PlaybackSettings, bevy_audio 0.20.1, https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.PlaybackSettings.html
2. bevy_audio audio_output.rs, v0.20.1, https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_audio/src/audio_output.rs
3. rodio Source::repeat_infinite, 0.22.2, https://docs.rs/rodio/0.22.2/rodio/source/trait.Source.html
4. AudioSinkPlayback, bevy_audio 0.20.1, https://docs.rs/bevy_audio/0.20.1/bevy_audio/trait.AudioSinkPlayback.html
5. Decodable, bevy_audio 0.20.1, https://docs.rs/bevy_audio/0.20.1/bevy_audio/trait.Decodable.html
6. bevy_audio lib.rs, v0.20.1, https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_audio/src/lib.rs
7. MDN AudioBufferSourceNode.loop, https://developer.mozilla.org/en-US/docs/Web/API/AudioBufferSourceNode/loop
8. MDN AudioScheduledSourceNode.start, https://developer.mozilla.org/en-US/docs/Web/API/AudioScheduledSourceNode/start
9. MDN AudioBuffer, https://developer.mozilla.org/en-US/docs/Web/API/AudioBuffer
10. MDN BaseAudioContext.createBuffer, https://developer.mozilla.org/en-US/docs/Web/API/BaseAudioContext/createBuffer
11. MDN AudioParam.setTargetAtTime, https://developer.mozilla.org/en-US/docs/Web/API/AudioParam/setTargetAtTime
12. MDN visibilitychange, https://developer.mozilla.org/en-US/docs/Web/API/Document/visibilitychange_event
13. MDN AudioContext.suspend, https://developer.mozilla.org/en-US/docs/Web/API/AudioContext/suspend
14. Chris Wilson, "Scheduling web audio with precision", web.dev, https://web.dev/articles/audio-scheduling
15. Repo files: crates/sfx/src/lib.rs, crates/sfx/src/tests.rs, crates/sandbox-ui/src/audio.rs, crates/sandbox-ui/Cargo.toml, web/game.html, games/pinball/src/main.rs, games/skyfire/src/sounds.rs, Cargo.lock, Cargo.toml (read 2026-12-03)
