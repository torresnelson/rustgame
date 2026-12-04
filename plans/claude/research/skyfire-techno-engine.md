# Skyfire techno-space soundtrack: engine feasibility

Request: "make the soundtrack more techno-space futuristic style",
keeping from v2 the deep bass, tempo families that follow the danger
with bar-line switches, at most four voices per song if possible, and
pre-rendered loops. Read-only study of `crates/sfx/src/music.rs`,
`crates/sfx/src/lib.rs`, `crates/sandbox-ui/src/music.rs`,
`games/skyfire/src/music.rs`, `plans/claude/reviews/skyfire-music.md`
and `plans/claude/skyfire-music-v2-test-report.md`. "Measured" numbers
come from a scratch probe linked against the real `sfx` crate (native
release, one machine): a 16-bar, 4-voice loop at 128.6 BPM (658 560
samples, 29.9 s) with prototype effects applied to its stems. Nobody
has listened; the ear test is the user's.

The useful frame: techno-space maps onto the C64 SID more than the NES
(saw, pulse-width modulation, a resonant multimode filter), all
documented in `chiptune-composition.md`. The engine is NES-shaped today.

## 1. Building blocks today

Works now:

- **Four-on-the-floor kick and off-beat open hat in one voice**: an
  instrument's wave is per instrument, so a drums voice alternates a
  falling square (`slide`, `slide_floor`, `soft`) on the beat and noise
  on the "and". Measured: kick plus hat stem has a phone share of
  -4.9 dB against its RMS and range 3.6 dB.
- **Kick with a click**: start high and fall fast. `A5`, slide -8 a
  frame, floor -54 (to D sharp 1): first 30 ms in the phone band
  -11.2 dBFS against -20.3 for v2's heart (+9 dB), but the share under
  120 Hz drops from -4.2 to -8.1 dB. A 12-frame kick with 3 frames of
  fall and 9 of body should get both (to measure).
- **Noise hats, clap** (envelope with a double hit), **arpeggiated
  stabs** (`arpeggio`), **octave and rolling bass**, **risers** (noise
  with positive slide and a long `swell` envelope).

Missing: a saw wave, a resonant filter with its own envelope, any
delay, any ducking inside the render, duty changes within a note,
detune. `soft` is a one-pole low-pass at a multiple of the pitch: no
resonance, no envelope.

## 2. Candidate features (probe numbers)

| Feature | Lines | CPU per sample | Measured | Risk |
|---|---|---|---|---|
| TPT state-variable filter (low, band, high), cutoff per frame from an envelope, key tracking, a voice sweep over the loop | 80 + tests | 5 to 8 ns (coefficients once per frame) | acid bass (250 Hz + 2 500 Hz decaying in 60 ms, resonance 0.85): phone share -10.9 -> -8.3 dB; closed at 300 Hz: -16.1 dB; peak 0.25 -> 0.60 | Low: TPT is stable to Nyquist; resonance raises peaks |
| Echo per voice, wrapped round the loop | 40 + tests | about 4 ns optimised (probe 16 ns with a modulo per sample) | dotted eighth, feedback 0.45, mix 0.5: 2 laps equal 3 laps to 3e-32; a plain delay would cut a tail of -11.6 dB at the seam and start bar 1 cold | Low; breaks the "gains sum to 1, no clip" proof |
| Pump: chosen voices ducked by the kick's notes | 35 | about 1 ns per frame-computed gain | depth 0.7, 12 frames: bass and pad swing -38.9 to -12.8 dB within a beat; the full mix only -14.0 to -10.7 | Low |
| Pulse-width modulation (duty LFO per frame) | 12 | 0 | duty 0.5 +- 0.35 over 2 s: the share above 1.5 kHz moves by 2.7 dB (fixed: 0) | Very low |
| Detune (second oscillator, cents, level) | 20 | +3 ns | 8 cents: 1.0 Hz beating, -22 to -6 dB at equal level; use the second at 0.5 | Low |
| Saw wave | 5 | 0 | not measured; all harmonics against odd only | Very low |
| Noise riser through the band-pass sweep | 0 (comes with the filter) | | | |

Most character per line: the filter first (acid lines, sweeps, the
"opening with danger"), then the wrapped echo (space, and one voice
sounds like two or three), then the pump (the techno breath), then saw
and PWM (tiny). Detune is the least per line and doubles a voice's cost.

## 3. Voice budget

Four works with time-sharing, as the chip composers did:

1. Drums: kick on the beat, open hat off the beat.
2. Bass: rolling or acid, filtered, pumped.
3. Arp or lead: pulse 25 percent with the echo (the hook).
4. Colour, by section: PWM pad (pumped) in breakdowns, clap and 16th
   hats in the drive, the riser in builds.

Five is the honest techno minimum (a clap and hat voice of its own, so
the pad and the backbeat can sound together). Cost: one voice is
5.4 ns a sample (measured, about 2 ms per 30 s), memory nothing (one
mono mix), headroom one more share of the same peak. Six adds nothing a
fifth does not. Recommendation: five in loops, four in jingles.

Headroom: the dry 4-voice mix has a crest of 9.3 dB (peak 0.676, RMS
0.231); with filter, echo and pump 11.8 dB (0.919, 0.236). Under v2's
`PEAK` 0.35 that is RMS 0.090 against 0.124 dry: effects cost about
2.5 dB of loudness. Test the peak of every variant (as v2 does) instead
of the gain sum.

## 4. Longer loops and memory

A bar is 1 470 x frames-per-beat samples; 24 MiB is 6 291 456 f32
samples, 285 s of mono in all. Per 16 bars: 2.69 MiB at 120 BPM, 2.51
at 128.6, 2.33 at 138.5, 2.15 at 150, 1.97 at 163.6; 32 bars double it.
An extra tempo at 16 bars costs as much as lengthening a 16-bar
variant to 32.

| Plan | MiB |
|---|---|
| Stage 5 tempos x 32 bars + boss 3 x 16 + title | 34.7 (no) |
| Stage 5 x 16 + stage B 3 x 16 + boss 3 x 16 + title 8 | 28.0 (no) |
| **I: stage 4 x 24 (120, 128.6, 133.3, 138.5) + boss 3 x 16 (144, 150, 163.6) + title 8 at 112.5 + jingles** | **23.5** (6 162 975 samples) |
| J: stage 3 x 32 (120, 128.6, 138.5) + boss 2 x 16 (150, 163.6) + title 8 + jingles | 21.4 |

Stems per tempo double a family and are not affordable; layers go into
the score (the 24-bar form builds and breaks itself) and the danger into
the filter, echo and pump settings of each tempo's render. One stage
track with A and B sections replaces v2's two families. v2 used 15.6 MiB.

Render time is the real cost: plan I is 6.2 M samples at about 40 ns
(five voices, a filter, an echo, a pump), about 250 ms native release
against v2's 55.5 ms; wasm, unmeasured, could be 2 to 3 times that.
Render the title and step 0 first and the rest one variant per frame on
the title screen.

## 5. Phone audibility

Measured on the probe: the dry mix has a phone share (`band_rms(x,
300)` over RMS) of -7.3 dB and -6.6 with effects, against v2's -9.2 to
-14.8. The deep part stays: -2.3 to -2.6 dB under 120 Hz. Targets per
variant:

- phone share at least -9 dB at every step, step 0 included;
- phone band at step 0 at least -28 dBFS after the peak scaling (v2:
  -33.5);
- share under 120 Hz at least -4 dB (deep);
- kick: first 30 ms in the phone band within 8 dB of the kick's RMS;
- bass stem: phone share at least -12 dB, so a closed filter never sits
  below 400 Hz without resonance.

## 6. Proposed API and cue sketch

```rust
Wave::Saw
Instrument {
    filter: Option<Filter>,  // Filter { pass: Low|Band|High, cutoff: &[f32] Hz per frame, track: f32, resonance: f32 }
    pwm: Vibrato,            // depth in duty, period in frames
    detune: (f32, f32),      // cents, level of the second oscillator
    ..
}
Voice { echo: Option<Echo { beats: f32, feedback: f32, mix: f32 }>, pump: f32, sweep: Vec<(usize, f32)>, .. }
Song { pump: Option<Pump { voice: usize, instrument: u8, frames: u32 }>, .. }
```

All `Copy` or const-friendly; old songs render bit for bit.

Cue sketch (keys and the tritone from v2; the hook is the jingles' own
motif, E B A B D E, quoted by the arp):

- **Title**, 112.5 BPM, 8 bars: PWM pad and echoed arp state the motif;
  the kick enters at bar 5.
- **Stage**, 120 / 128.6 / 133.3 / 138.5 BPM, 24 bars, E phrygian then F
  sharp: bars 1 to 8 groove (kick, off-beat hat, rolling E1 bass,
  filter low), 9 to 16 the hook with echo, 17 to 20 breakdown (kick
  out, pad, riser), 21 to 24 build (16ths, filter opening) into bar 1.
  Per step: cutoff 400, 700, 1 000, 1 500 Hz, resonance and echo
  feedback up, pump deeper, clap from step 1, 16th hats from step 3.
- **Boss**, 144 / 150 / 163.6 BPM, 16 bars, B flat phrygian: the bass
  stays at or below the stage's (fixing "brighter, not heavier"), acid
  wide open, kick louder.
- **Jingles**: kept; later revoiced with saw and echo.

## Ranked engine work

1. Resonant TPT filter with cutoff envelope, key tracking and a voice
   sweep: M, about 80 lines plus 4 tests.
2. Wrapped echo per voice: S, about 40 lines plus 3 tests (seam, laps,
   tail at the start).
3. Pump keyed by the kick's notes: S, about 35 lines plus 2 tests.
4. Saw wave and PWM: XS, about 20 lines plus 2 tests.
5. Progressive rendering (Music takes variants after start; title and
   step 0 first): M, about 120 lines in `sandbox-ui` plus wiring;
   needed if the wasm render goes over 300 ms.
6. Headroom by measured peak plus a memory budget test (6.29 M
   samples): XS, about 20 lines.
7. Detune: S, about 20 lines; last, as it doubles a voice's cost.

Probe and WAVs (unpolished probe material, not a composition):
`/tmp/claude-1001/-home-nelson-repos-personal-rustgame/8c77066b-9d96-4ec5-9f7e-dc64adeac082/scratchpad/techno/`
(`techno-dry.wav`, `techno-fx-twice.wav`, the latter two laps back to
back to hear the seam).
