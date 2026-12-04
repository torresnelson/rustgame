# Skyfire: music tempo that follows danger (feasibility)

Request: a more minimal, suspenseful Skyfire score with deep bass, its
tempo rising with DANGER (0 to `DANGER_MAX` 10). Read-only study of
`crates/sandbox-ui/src/{music,audio}.rs`, `crates/sfx/src/music.rs`,
`games/skyfire/src/{music.rs,game/cues.rs}`, `web/game.html`,
`plans/claude/music-engine.md`, `research/music-tech.md`, and the rodio
0.22.2, bevy_audio 0.20.1 and web-sys 0.3.107 sources in
`~/.cargo/registry`. Nothing was built or listened to.

## Constraint found first: the tempo grid

`sfx::music` counts time in 60 Hz frames: a row is `frames_per_row`
whole frames, row `k` starts at `floor(k * 22050 * fpr / 60)`. At 4 rows
a beat the only tempos are 8 -> 112.5, 7 -> 128.6, 6 -> 150, 5 -> 180,
4 -> 225 BPM. Four steps exist today (8, 7, 6, 5). Finer steps need the
old drivers' "groove": alternating row lengths (6, 5 = 5.5 frames,
163.6 BPM). That is a small change to `Song::row_start` (sum a cycled
`groove` instead of `k * fpr`) and gives 6 or 7 steps between 112.5 and
180. Envelopes, arpeggios and vibrato stay per frame, as on the chips.

## 1. The options compared

| | (a) N renders, switch on bar | (b) playbackRate / step | (c) time-stretch | (d) bars scheduled ahead | (e) render per bar |
|---|---|---|---|---|---|
| Seam | sample-exact on desktop, sample-frame exact on web | smooth (k-rate ramp) | artefacts on square waves | exact if `when` comes from sample counts | exact, same as (d) |
| Pitch | unchanged | rises: +8.1 semitones at 112.5 -> 180 | unchanged | unchanged | unchanged |
| Memory | N x the loop (table in 3) | none extra | none (web) / a crate | unique bars x N, small | one or two bars |
| CPU | render N x at start-up | none | heavy, per sample | small | ~0.5 ms per bar per voice in wasm (estimate from 70 ms / 4.9 M samples) |
| Complexity | moderate: variant table, one switch | low | high | high: queue, cancel, refill on two platforms | highest: incremental renderer with carried voice state |
| iOS / low-end Android | safe: loop runs on the audio thread, a late frame only delays the switch | safe | no native API for buffers | a stalled main thread past the lookahead leaves a gap | same as (d), plus per-bar GC churn |
| Mute, pause, duck, jingles, hidden tab | unchanged (gains layer untouched; pause restarts the right variant at its position; suspend stops the clock and the scheduled switch waits) | unchanged; state position must scale by rate | n/a | must cancel queued nodes on pause, jingle, mute; refill after resume | as (d) |

Notes behind the table:

- (b) Web: `AudioBufferSourceNode.playbackRate` is a k-rate `AudioParam`
  (Web Audio spec, AudioBufferSourceNode attributes,
  https://www.w3.org/TR/webaudio/#AudioBufferSourceNode); setting the
  same value at the same time on every stem keeps them locked. Desktop:
  rodio's `Speed` "increases the current sample rate by the given factor"
  (`rodio-0.22.2/src/source/speed.rs:1-10`), but our `MusicDecoder`
  reports `current_span_len() == None`, and `UniformSourceIterator` reads
  the rate when it bootstraps a span (`source/uniform.rs:52-58`), so a
  mid-stream rate change is not reliable; do it inside the decoder
  (fractional step, linear interpolation). As an effect it is musical
  only in semitone steps (ratio 2^(1/12) = 5.9 % tempo per step): a
  "key rises with danger" hurry-up. It works against "deep bass": five
  steps lift E1 to A1.
- (c) Web Audio has no pitch-preserving stretch for buffers;
  `HTMLMediaElement.preservesPitch` exists only on media elements (MDN),
  which cannot be sample-locked across stems. Desktop would need a new
  crate. Rejected.
- (d)/(e) Web needs the lookahead pattern (web.dev "Scheduling web audio
  with precision": ~100 ms lookahead, 25 ms timer) driven from bevy's
  frame loop; renders cannot overlap a held drone across bars without
  carrying oscillator phase and the note-end fade look-ahead
  (`render_voice` scans ahead for `Row::Hold`), which is exactly what
  suspense music is made of.

## 2. Switching on a bar line without clicks

Property that makes it cheap: `render_voice` fades every note 2 ms at its
start and at the end of its held run. If, at an allowed switch bar,
every voice either starts a note or rests, every stem of every variant is
at zero on that bar line, and a hard cut is click-free. Make this a
composition rule and a test (all stems `abs < 1e-3` at each switch bar,
for each variant). A drone tied over the bar line, or a noise tail,
needs a crossfade instead.

Musical position: all variants share the row structure, so bar `b` is at
`row_start_v(16 b)` in variant `v`. Switching keeps the bar and beat.

**Web.** The state's position is already integrated from
`AudioContext.currentTime` deltas, so the next bar line time is
`T = now + (bar_sample - position) / 22050`. When `T - now` drops under a
lookahead (0.25 s; a bar is 1.3 to 2.1 s, so any frame catches it) and
is above a margin (0.03 s), per stem: `old.stop_with_when(T + x)`,
`new.start_with_when_and_grain_offset(T, offset_new)`, and, for the
crossfade `x`, a ramp on a per-node fade gain (`setValueAtTime` /
`linearRampToValueAtTime`, both already behind the enabled `AudioParam`
feature). `start` and `stop` times on one clock are sample-accurate
(spec, `AudioScheduledSourceNode.start`; MDN). Use a separate fade
`GainNode` per source rather than the stem gain, which receives
`setTargetAtTime` every frame. Crossfade: 0 (hard cut) on zero bar
lines; otherwise 10 to 20 ms. A 41 Hz drone has a 24 ms period, so two
out-of-phase copies dip audibly over a short fade; keep drones
re-struck at switch bars. Pause and jingles: the platform already stops
nodes and restarts at the state position; restart in the state's
current variant and drop any switch not yet reached (`stop` before
`start` never sounds).

**Desktop.** The state position comes from `Time<Real>` and is only an
estimate (it already decides level changes, smoothed 5 ms). The tempo
switch belongs in `MusicDecoder::next`: it holds every variant's stems,
reads a target variant from an `AtomicU8`, and when `position` equals
the next bar start of its variant and the target differs, it jumps to
`bar_start[target][b]`. Zero latency, sample-exact; an optional 64-sample
overlap reads both variants. The decoder writes its variant and bar back
through atomics so `Music::playing` and the tests stay truthful.
rodio then resamples 22 050 Hz to the device rate by linear
interpolation (`conversions/sample_rate.rs:40-42`), as today.

## 3. Memory and start-up for (a)

Today: 4 905 390 samples, 19.6 MB of f32, 67 to 74 ms render in wasm,
plan limit 24 MiB (`music-engine.md`). Scaling at ~14 ns a sample, with
title, boss (2 stems, 16 bars) and jingles kept (1.52 M samples):

| Stage A and B arrangement | Steps (fpr) | Samples | f32 | Render (wasm, est.) |
|---|---|---|---|---|
| today, 16 bars, 3 stems | 8 7 6 5 | 16.2 M | 64.8 MB | 230 ms |
| today | 8 7 6.5 6 5.5 5 | 23.0 M | 91.9 MB | 330 ms |
| minimal, 8 bars, 3 stems | 8 7 6 5 | 8.9 M | 35.4 MB | 125 ms |
| minimal, 8 bars, 2 stems | 8 7 6 5 | 6.4 M | 25.6 MB | 90 ms |
| minimal, 4 bars, 3 stems | 6 steps | 6.9 M | 27.5 MB | 100 ms |
| one stage song, 8 bars, 3 stems | 8 7 6 5 | 5.2 M | 20.7 MB | 75 ms |

So yes: a minimal arrangement (8-bar loops, 2 to 3 stems) pays for 4
tempo steps and stays near today's budget; the full current arrangement
at 4 or 6 steps does not. Two cheap savings regardless: on the web,
`new AudioBuffer({ length, sampleRate })` needs no context (web-sys
`AudioBuffer::new`, feature `AudioBufferOptions`), so each track can be
moved out of wasm memory as it is rendered; wasm memory never shrinks,
and today every render sits in the heap until the first tap, so the peak
is the sum, then duplicated in AudioBuffers. On desktop, i16 storage
would halve it.

## 4. Deep bass on phone speakers

- 22 050 Hz limits only the top (Nyquist 11 025 Hz); browsers and rodio
  resample for the output rate. Nothing in the pipeline limits lows; the
  squares are already DC-free.
- The limit is the speaker: phone micro-speakers give little below a few
  hundred hertz (typical, not measured here). An E1 (41 Hz) or E2
  (82 Hz) fundamental is not reproduced; the ear infers it from the
  harmonics (missing fundamental).
- So the waveform decides: a triangle's harmonics fall as 1/n^2 (7th at
  -34 dB), a 50 % square's as 1/n (7th at -17 dB). A triangle bass in
  octave 1 or 2 is nearly silent on a phone; a pulse bass is heard.
- A one-pole low-pass (`y += a * (x - y)`) on the bass would make it
  rounder on headphones but quieter on phones: it removes what phones
  play. Soft saturation (`x * (27 + x^2) / (27 + 9 x^2)`, a tanh
  approximation, bounded so the gain-sum headroom rule still holds) adds
  harmonics and loudness: the right tool. Cost: a few flops per bass
  sample, about 1 to 3 ms more render; per-voice `drive` on `Instrument`
  keeps it data.
- Practical recipe: a sub (triangle, octave 1 to 2) for desktop and
  headphones doubled by a quiet 25 to 50 % pulse or a driven triangle an
  octave up, as one stem; keep bass notes at A1 (55 Hz) or above.

## 5. What changes, what stays

Stays: `web/game.html` entirely (unlock, `interrupted` wake, visibility
suspend: the context clock is the music's clock, so a scheduled switch
just waits); `Music::want`, `jingle`, `duck`, `set_paused`, `muted`; the
gains layer; one source per player on desktop.

Changes: `sfx::music` (groove, render at a given tempo, optional
drive); `Track` gains tempo variants and per-variant bar starts;
`Player` a variant and a pending variant; the desktop decoder the switch
and a position read-back; the web platform per-node fade gains,
`when`/offset bookkeeping and the lookahead switch; optionally the
`AudioBufferOptions` web-sys feature. Skyfire: a danger -> step table
in `cues.rs` beside `MUSIC_LEVELS`, with hysteresis (one step per bar,
no drop until danger falls two points): a design call for the
game-designer.

## Recommendation (ranked)

1. **(a)** with a minimal score: 8-bar loops, 2 to 3 stems, 4 steps
   (fpr 8, 7, 6, 5; 112.5 to 180 BPM), zero-amplitude switch bars as a
   tested composition rule. ~21 to 35 MB, under 130 ms. Robust on iOS
   and low-end Android because the loop never depends on the main thread.
2. **(b) as a seasoning**, in semitone steps, for the boss's last
   stretch only (key and tempo up together); near-zero cost, combinable
   with (a).
3. **(e)** later, only if continuous tempo is wanted: most flexible and
   smallest, but a renderer rewrite and a main-thread dependency on web.
4. (d) is (e)'s cost without its flexibility; (c) rejected.

Interface: keep `want` and add a separate call, since tempo and level
change independently and both land on the next bar line:

```rust
Track::with_tempos(name, &song, levels, &[8, 7, 6, 5], looping);
music.want(cue.song, cue.level);
music.set_tempo(cue.tempo); // step index, clamped per track; one-variant tracks ignore it
music.playing() -> Option<(&str, u8 /* level */, u8 /* tempo */)>
```

with `MusicCue { song, level, tempo, paused }` in `cues.rs` and
`stage_tempo(danger) -> u8`.
