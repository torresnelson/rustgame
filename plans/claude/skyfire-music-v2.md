# Skyfire music v2: minimal, deep, tempo rising with danger

## Request

The user: "i want the music to be more minimal and suspense, lots of
bass and deep sound, and the tempo will increase as the difficulty
increases too, use all agents available to draft a comprehensive plan
and execute it with all might". The standing goals for Skyfire still
hold: addictive "one more go" play, and difficulty that rises per sector
and over the run.

This is the plan only. It settles the three studies done for it:

- `research/skyfire-suspense-music.md` (game-researcher: technique,
  precedents, phone speakers, voice roles, five tempo steps),
- `research/skyfire-tempo-playback.md` (frontend: pre-rendered tempos
  switched on a bar line, web and desktop mechanics, memory),
- `research/skyfire-music-engine-v2.md` (game-music: groove, envelopes
  in frames, MEASURED bass spectra, `band_rms`, one arrangement per
  tempo step, cue sheet sketch),

and reads today's code: `games/skyfire/src/music.rs`,
`games/skyfire/src/game/cues.rs`, `games/skyfire/src/sounds.rs`,
`crates/sfx/src/music.rs`, `crates/sandbox-ui/src/music.rs`,
`plans/claude/music-engine.md`, `plans/claude/skyfire-listening.md`,
and the danger in `crates/skyfire-core/src/lib.rs`.

## Where the studies differ, and what wins

| Question | Researcher | Frontend | Game-music | Decision and why |
|---|---|---|---|---|
| Phone presence of the bass | 25 % pulse an octave up | soft saturation (tanh) | MEASURED: tanh lowers energy above 300 Hz (-39.8 to -61.8 dBFS); a pitch-tracking one-pole low-pass on a 50 % square gives -24.4 (15 dB over the triangle); octave pulse -27.4 | **Both measured winners, no saturation**: the sub is a low-passed square (`Instrument::soft`), doubled by a quiet 25 % pulse an octave up. Measured data beats the claim. |
| Tempo grid | 10 to 6 frames per row, 180 on rage | only 8, 7, 6, 5 without a groove; with a groove 6 or 7 steps | groove of row lengths, any frames per beat 20 to 40 | **Groove** (`Song::at_tempo(frames_per_beat)`): it costs about 60 lines and frees the table from the integer grid. |
| How many steps, which BPM | 90, 100, 112.5, 128.6, 150, rage 180 | 112.5 to 180 | 90 to 150, boss 150 to 180 | **Four stage steps tied to the sky's four moods** (100, 112.5, 128.6, 150), one overdrive step from lap 3 (163.6), boss 150, 163.6 and 180. See "Tempo rule". |
| Peak or live danger | live danger with a hold before stepping down | hysteresis, two points down | `danger_peak` (never falls in a sector) | **Live danger** (`Field::difficulty`, what the meter and the sky show), rises at once, falls after a 1.5 s hold. A lost ship is heard as the band drops back. |
| Stems x tempos or arrangement per step | 2 stems x 5 tempos | 2 to 3 stems x 4 tempos | one arrangement per step, one stem | **One arrangement per step, one stem.** The minimal music is mostly bass, so a whole-mix duck is a bass duck; per-stem ducking is deferred. Memory falls to 15.6 MiB. |
| Switch mechanics | on the bar, same bar | bar line, keep bar and beat; zero bar lines as a tested rule; web on the AudioContext clock with a per-node fade gain; desktop inside the decoder; separate `set_tempo` | bar line; new player id with a 25 ms fade | **Frontend's design**: same player, variant switched inside the desktop decoder and scheduled on the web clock, plus a 5 ms safety cross-fade, a separate `set_tempo`. Zero bar lines are a composition rule tested on the data and the samples. |
| Lowest bass note | E1 (41 Hz) to E2 | A1 (55 Hz) or above | E1 to B1 | **E1 to B1 for the sub**, because "deep" is the request and headphones play it; phones and laptops hear the low-passed square's harmonics and the octave layer, held to measured targets. |
| Duck which sounds | bomb, playerhit, bossdown, never shot | unchanged | 0.7 suggested | **Unchanged**: `DUCK_UNDER` (playerhit, bossdown, bomb, elitedown), `DUCK_SECONDS` 0.4, `DUCK_GAIN` 0.5, never `shot`. Revisit only after the ear test. |

## 1. Goals and how they are measured

Every goal has a number a test or a printed table checks. "Variant" is
one tempo step of a song (one rendered buffer). Targets are checked for
every variant of `stage`, `stage2`, `boss` and for `title`.

### Minimal

- Voices sounding at once: at most 4 everywhere (existing rule). At
  step 0 at most 2 voices sound in any row; the title at most 3.
- Pitch classes per variant: at most 3 at step 0 and in the title, at
  most 5 elsewhere (counted from `Row::On` notes, noise excluded).
- Notes per second (every `Row::On` of every voice, divided by the loop
  length): step 0 at most 2.0, step 1 at most 4.5, step 2 at most 9,
  step 3 at most 15, step 4 at most 17, title at most 1.5, boss fight at
  most 16, boss final at most 20. Each stage step has more notes per
  second than the one below. Today's stage level 3 is printed beside
  them as the baseline (M measures it before changing anything); step 3
  must be at most three quarters of it.

### Suspense (techniques per band; all generic)

| Band | Pedal | Heartbeat kick | Half step (flat second) | Tritone | Chromatic climb | Space (rests) | Rumble swell |
|---|---|---|---|---|---|---|---|
| step 0 | yes | lub-dub, beat 1 | one note per 2 bars | bar 6 | | most of the bar | |
| step 1 | yes | beats 1 and 3 | every bar | answers it | | half the bar | |
| step 2 | ostinato on the root | beats 1 and 3 | in the ostinato | | by bar, reset every 4 | | |
| step 3 and 4 | ostinato | every beat | in the ostinato | stabs | | | into the seam |
| boss fight | ostinato | every beat | stabs | the key itself | | | |
| boss final | ostinato | every beat | | | by bar | | bar 8 |
| title | yes | bars 7 and 8, far off | yes | | | most of it | bar 8 |

A test checks the marks it can read from data: a held or re-struck root
in the lowest voice in every bar (pedal), the flat second present, the
tritone present where marked.

### Bass and depth (`sfx::band_rms`, new)

`band_rms(x, hz)` is the RMS above `hz` through a 24 dB per octave
Butterworth high-pass (two RBJ biquads). Sub energy is
`sub = sqrt(rms(x)^2 - band_rms(x, 120)^2)` (energy below 120 Hz).

- Lots of bass: `sub >= rms(x) - 3 dB` (at least half the energy below
  120 Hz) in every variant and the title.
- Deep: the lowest voice reaches E1 (41.2 Hz) in every stage variant,
  F sharp 1 (46.2 Hz) in stage B, B flat 1 (58.3 Hz) in the boss.
- Phone band: `band_rms(x, 300) >= rms(x) - 15 dB` in every variant;
  the phone band rises by at least 0.5 dB from each stage step to the
  next; the top stage step's phone band is at least today's stage
  level 1 phone band (printed baseline); step 0's is at least -40 dBFS.
- The bass itself: the sub and presence voices rendered alone give at
  least 12 dB more `band_rms(_, 300)` than the same rows on today's
  triangle at the same gain (measured margin: 15 dB).

### Tempo rising with danger

The table, hysteresis, laps, boss, title, docks and quiet stretches are
in "Tempo rule" below. Measured by R's tests (the table, the hold, the
floors) and by a bot probe: in a lap 1 run that reaches sector 6 every
stage step 0 to 3 is heard; tempo changes per minute of waves at most 4;
the tempo never falls except after a lost ship or a gear loss.

### Loudness steady across bands

- RMS rises 0.5 to 2.5 dB from each stage step to the next; the whole
  climb from step 0 to step 4 is at most 6 dB. Step 0 RMS at least 0.05
  (today's stage level 1 is 0.063).
- Within each loop, `sfx::loudness_range` (new: max minus min of 400 ms
  windowed RMS, in dB) is at most 12 dB: space, no holes.
- Around every switch bar, the RMS of the bar before and after differs
  by at most 2.5 dB.

### Headroom, memory, render

- Every variant peaks at most `PEAK` 0.35; voice gains of each song sum
  to at most 0.35.
- Memory: at most 24 MiB of `f32` (existing test). Planned: 4 082 190
  samples, 16.3 MB, 15.6 MiB (table in section 2); the test is
  tightened to 4 500 000 samples so growth is a decision.
- Render: native release at most 100 ms for every track (printed by
  `write_the_music`); wasm at most 300 ms, measured once in a browser by
  F with a temporary timing log, reported in the PR, not committed.
  Expected about 60 to 90 ms (today 67 to 74 ms for 4.9 M samples).

### Click-free switches

- Composition rule: in every voice of every variant, row 0 of every bar
  is a note on or an off, never a hold, so every note ends with its 2 ms
  fade at the bar line and the next starts from 0. Tested on the data.
- Samples: at every bar line of every variant `|x| < 1e-3`.
- A montage that switches through every step has no sample step at a
  switch larger than the largest step inside the loops.
- Engine: a 5 ms cross-fade (`TEMPO_FADE_SECONDS`) covers a bar line
  that is not at zero (other games, or a rule broken later).

### Originality

All loops are new material written for v2: new figures, new bass lines,
new keys for the boss and stage B. Only generic techniques are used
(pedal, ostinato, half steps, tritone, chromatic climb, heartbeat kick,
rests, a groove of row lengths). No melody, bass line or rhythm from any
film, game or record named in the research. The jingles are kept and
carry Skyfire's own motif.

## 2. The cue sheet

### Tempo steps (labels shared by the music and the cues)

BPM = 3600 / frames per beat. A bar is 1 470 x frames per beat samples,
always whole, so every bar and loop is exact. An 8-bar loop is
11 760 x frames per beat samples.

| Step | Frames per beat | Groove (frames per row) | BPM | Bar | 8-bar loop | Samples |
|---|---|---|---|---|---|---|
| 0 | 36 | 9 9 9 9 | 100.0 | 2.40 s | 19.2 s | 423 360 |
| 1 | 32 | 8 8 8 8 | 112.5 | 2.13 s | 17.1 s | 376 320 |
| 2 | 28 | 7 7 7 7 | 128.6 | 1.87 s | 14.9 s | 329 280 |
| 3 | 24 | 6 6 6 6 | 150.0 | 1.60 s | 12.8 s | 282 240 |
| 4 | 22 | 5 6 5 6 | 163.6 | 1.47 s | 11.7 s | 258 720 |
| 5 | 20 | 5 5 5 5 | 180.0 | 1.33 s | 10.7 s | 235 200 |
| title | 48 | 12 12 12 12 | 75.0 | 3.20 s | 25.6 s | 564 480 |

Each step is 9 to 17 percent faster than the one below: enough to feel,
small enough to keep the groove. Envelopes, arpeggios and slides count
60 Hz frames, so decays are written for step 4 (22 frames a beat, 5.5
frames a row) and drones are held rows.

### Songs

| Song | Key, mode | Variants (step: arrangement) | Loop | Voices (gain) and registers |
|---|---|---|---|---|
| `title` | E phrygian | one, 75 BPM | 8 bars, 25.6 s | sub 0.18 (E1 41.2 Hz, B1 61.7); presence 0.03 (E2 82.4); ping 0.08 (B3 246.9 to F4 349.2); noise 0.03 (rumble, far heartbeat) |
| `stage` (A) | E phrygian, F the flat second, B flat the tritone | 0: pulse; 1: stalk; 2: hunt; 3: run; 4: run at 163.6 | 8 bars each | sub 0.16 (E1 41.2 to B1 61.7, kick from E3 164.8 down to E1); presence 0.04 (E2 82.4 to B2 123.5); tension 0.07 (B flat 3 233.1 to D5 587.3); noise 0.06 (hats C9, snare E7, rumble C3) |
| `stage2` (B) | F sharp phrygian, G the flat second, C the tritone | 2: hunt B; 3: run B; 4: run B at 163.6 | 8 bars each | sub 0.16 (F sharp 1 46.2 to C sharp 2 69.3); presence 0.04 (F sharp 2 92.5); tension 0.07 (A3 220 to F sharp 5 740 at most once a bar, mostly under 600); noise 0.06 |
| `boss` | B flat phrygian (a tritone from the stage's E) | 3: fight; 4: fight at 163.6; 5: final | 8 bars each | sub 0.15 (B flat 1 58.3 to F2 87.3); presence 0.05 (B flat 2 116.5); stab 0.08 (B flat 3 233.1, C flat 4 246.9, E4 329.6 the tritone); noise 0.06 |
| `clear`, `over`, `best`, `victory` | unchanged | one | jingles | unchanged |

Instruments (new, in `games/skyfire/src/music.rs`):

- `SUB`: 50 % square, `soft: 4.0` (low-pass at 4 x the pitch), a short
  swell then held. The deep floor; its harmonics carry it on laptops.
- `HEART`: the same square with `slide: -2.0` and `slide_floor:
  Some(-24)`: starts on E3, falls two octaves in 12 frames and holds on
  E1 at 0.8, so the kick turns into the pedal (lub-dub then drone).
- `PRESENCE`: 25 % pulse, soft envelope: the bass an octave up, what a
  phone plays.
- `PING` and `STAB`: 12.5 % pulse with a falling envelope (8 to 10
  frames to 0.3), under the `shot` tick (900 Hz and up).
- Kit: today's hats and snare; `RUMBLE`: noise clocked at C3, a 2-bar
  swell, a low random square phones hear.

Gains: stage 0.16 + 0.04 + 0.07 + 0.06 = 0.33; boss 0.34; title 0.32;
all under `PEAK` 0.35.

### Arrangement per band

Every bar: each voice re-strikes or rests on row 0 (switch rule). Bars
are written as 2-bar cells, A A' B A'' over 8 bars, so a loop is not
one bar repeated.

- **Stage A step 0, pulse (DANGER 0 to 2, 100 BPM).** Sub: `HEART`
  lub-dub on rows 0 and 3, the E1 pedal held to the bar's end. Tension:
  one long note every two bars (F4, E4, F4, B flat 3), rests elsewhere.
  Presence and noise silent. About 1.5 notes per second.
- **Step 1, stalk (DANGER 3 to 5, 112.5).** Heartbeat on beats 1 and 3;
  presence doubles the pedal an octave up, struck each half bar; tension
  plays the half-step pair E4 F4 every bar, the second cell answered by
  B flat 3; a soft closed hat on beat 4.
- **Step 2, hunt (DANGER 6 to 8, 128.6).** Sub and presence play an
  eighth-note ostinato on the root and the flat second (E E F E, E E F
  G), the kick on beats 1 and 3 on the sub voice; tension climbs by half
  steps, one per bar (E4, F4, F sharp 4, G4) and resets every 4 bars;
  off-beat hats, snare on beat 4.
- **Step 3, run (DANGER 9 to 10, 150).** Kick on every beat, the
  ostinato in eighths between; presence in eighths; tension in
  tritone stabs (E4, B flat 3) on a 3+3+2 accent of eighths; off-beat
  hats, snare on 2 and 4; a rumble swell into bar 8 that ends before
  the seam.
- **Step 4, run at 163.6 (lap 3 and later at DANGER 10).** Step 3's
  rows rendered at 22 frames a beat (`Song::at_tempo`).
- **Stage B (lap 2; odd and even sectors alternate from lap 3, as
  today).** F sharp phrygian, the ostinato grouped 3+3+2 instead of
  2+2, so lap 2 sounds like the screw turned, not a replay. Steps 2
  and 3 written; step 4 is step 3 at 22 frames. Lap 2 never goes under
  step 2 (its base danger is 6).
- **Boss fight (150, or 163.6 at DANGER 9 to 10).** Kick every beat on
  B flat 1, sixteenth-note presence pulse, stabs on B flat 3, C flat 4
  and E4 (the tritone) in 3+3+2; hats in eighths, snare on 4.
- **Boss final (180).** Rage, the short fuse's last 10 s
  (`FUSE_ALARM_STEPS`), or a final's overload. The same floor; the stab
  climbs one half step per bar from B flat 3 to E4 in bar 7 and falls
  back in bar 8; sixteenth hats; a snare roll and rumble in bar 8.
- **Title (ready screen, docks, after the game over jingle).** The E1
  pedal re-struck each bar, a ping every two bars (B3, E4, F4, E4), the
  presence only in bars 5 to 8, a far heartbeat (sub kick at 0.5) in
  bars 7 and 8 leading back in, a rumble swell in bar 8. Calm, alive,
  dark.

### Jingles

Kept unchanged: they play over silence (the loop fades under them) and
are short releases after the suspense, which suits tension and release.
`over` ends on E, the home key. `best` (G major) can play mid-stage; if
the ear test finds it jarring over the new loops, re-voice it an octave
lower (deferred).

### Memory

| Track | Variants (frames per beat) | Samples |
|---|---|---|
| `stage` | 36, 32, 28, 24, 22 | 1 669 920 |
| `stage2` | 28, 24, 22 | 870 240 |
| `boss` | 24, 22, 20 | 776 160 |
| `title` | 48 | 564 480 |
| jingles | unchanged | 201 390 |
| total | | 4 082 190 (16.3 MB, 15.6 MiB; today 4 905 390, 18.7 MiB) |

No i16 storage and no lazy render are needed. The samples are already
handed to the platform once (`Music::take_samples`) and dropped.

### Stems or arrangements: decided

One stem per variant, one arrangement per tempo step. `Track::levels`
stays in the engine; every Skyfire track uses `vec![0b1]`.

## Tempo rule (danger to tempo)

Inputs, all public in `skyfire-core` today, so no core change:
`Field::difficulty()` (the live danger the meter and sky show, with the
ease after a lost ship), `Field::lap`, `Field::boss` (`raging()`),
`Field::boss_steps_left()`, `Field::overloaded()`, and
`palette::mood(d)` in the game crate.

Stage tempo by the sky's mood, so the sky and the music change together
(one band table, one rule for the eye and the ear):

| DANGER | Sky mood (`palette::mood`) | Step | BPM |
|---|---|---|---|
| 0 to 2 | 0 | 0 | 100 |
| 3 to 5 | 1 | 1 | 112.5 |
| 6 to 8 | 2 | 2 | 128.6 |
| 9 to 10 | 3 | 3 | 150 |
| 10 on lap 3 and later | 3 | 4 (overdrive) | 163.6 |

- **Floors by lap**: lap 1 step 0, lap 2 step 2, lap 3 on step 3
  (`TEMPO_LAP_MIN`; the base danger already implies them, the floor
  guards the cue).
- **Boss**: step 3 (150) while the danger's mood is under 3, step 4
  (163.6) at mood 3; step 5 (180, the final arrangement) once the boss
  rages, the fuse alarm sounds or a final overloads (today's
  `boss_level` conditions).
- **Rises** are sent at once; the engine lands them on the next bar line
  (at most 2.4 s, usually 1.5 to 2 s). A rise usually follows the
  `dangerup` effect, which telegraphs it.
- **Falls** wait until the lower step has been wanted for
  `TEMPO_HOLD_STEPS` = 90 steps (1.5 s), then land on the next bar line.
  Falls only come from a lost ship (`EASE_AMOUNT` 1 for `EASE_STEPS`
  360) or lost gear, so the band dropping back says "breathe"; it comes
  back when the ease ends. The hold stops flapping when gear changes
  quickly.
- **New loops** (a sector's waves after the silent breather, the boss
  after the warning) start at bar 0 on the current target, with no hold
  carried over: each sector restarts at its own tempo.
- **Title, docks, game over after its jingle**: the title, 75 BPM, one
  variant. **Silent stretches** stay silent (warning, salvage, route,
  clear, victory): the silence before the boss is the suspense beat.
- **Pause** holds the loop and any pending step; **mute** and the hidden
  tab behave as today.

Expected course (heat 0, plain nodes; checked by the bot probe):
lap 1 sectors 1 to 3 at step 0, sectors 3 to 6 at step 1, sectors 6 to
8 at step 2 (step 3 with full gear late), bosses at 150; lap 2 steps 2
and 3 on stage B; lap 3 overdrive at 163.6, bosses at 163.6, finals and
rages at 180.

## 3. Workstreams

Three agents work in parallel on disjoint files. M lands a small engine
PR first, because it changes `Song`; everyone else codes against the
interfaces below from day one.

### M, `game-music`: engine helpers, then the songs

Files: `crates/sfx/src/music.rs`, `crates/sfx/src/lib.rs`,
`crates/sfx/src/music/tests.rs`, `crates/sfx/src/tests.rs`;
`games/skyfire/src/music.rs`, `games/skyfire/src/music/tests.rs`;
`plans/claude/skyfire-listening.md`, the `## Music` section of
`plans/claude/skyfire.md`, `plans/claude/music-engine.md`; the module
doc line about music in `games/skyfire/src/main.rs` (M is the only
agent touching `main.rs`, doc only). M1 also changes the one `Song`
literal in `crates/sandbox-ui/src/music/tests.rs` (line 259) mechanically.

**M1, engine (PR 1, about 350 lines, merges first):**

```rust
// crates/sfx/src/music.rs
pub struct Song {
    /// Frames per row, cycled: [6] is 150 BPM at 4 rows a beat,
    /// [6, 5] 163.6. Replaces `frames_per_row`.
    pub groove: Vec<u32>,
    pub rows_per_beat: u32,
    pub rows: usize,
    pub voices: Vec<Voice>,
    pub seed: u16,
}
impl Song {
    /// The same rows at `frames_per_beat`, spread over the beat's rows
    /// (row i lasts floor((i + 1) f / r) - floor(i f / r) frames).
    pub fn at_tempo(&self, frames_per_beat: u32) -> Song;
    pub fn frames_per_beat(&self) -> u32;
    pub fn row_start(&self, row: usize) -> usize; // cumulative groove
    pub fn bar(&self) -> usize;                    // exact
    pub fn bpm(&self) -> f32;
}
pub struct Instrument {
    // existing fields, plus:
    /// One-pole low-pass at `soft` times the note's pitch (0: off).
    pub soft: f32,
    /// The slide stops this many semitones from the note (None: never).
    pub slide_floor: Option<i8>,
}
// crates/sfx/src/lib.rs
pub fn band_rms(samples: &[f32], hz: f32) -> f32; // 24 dB/oct Butterworth high-pass
pub fn loudness_range(samples: &[f32]) -> f32;   // dB, 400 ms windows
```

Tests (written failing first): row starts for every frames per beat
20 to 48 sum to the groove; `bar() == 1470 * frames_per_beat`; a song
and its `at_tempo` copy have the same notes at the same rows; the first
frames of an enveloped note are identical at two tempos; today's
Skyfire songs render bit-identical with a uniform groove (checksum
before and after); `soft` 0 renders as before, `soft` 4 on a 50 %
square at E1 has crest under 1.5 dB and at least 12 dB more
`band_rms(_, 300)` than a triangle; `slide_floor` holds the pitch
(crossings per second) at the floor; `band_rms` of a 50 Hz sine at
300 Hz under -60 dB relative, of a 1 kHz sine within 0.5 dB of `rms`;
`loudness_range` of a steady tone under 0.5 dB and of a tone with a 1 s
hole over 40 dB.

**M2, the songs (PR 4, about 1 800 lines with tests, merges last):**
`title()`, `stage(step)`, `stage_b(step)`, `boss(step)` per the cue
sheet; `pub const TEMPO_FRAMES: [u32; 6] = [36, 32, 28, 24, 22, 20]`
and `TITLE_FRAMES: u32 = 48`; the old stage, stage B, boss and title
songs and their gains are removed;

```rust
pub fn tracks() -> Vec<Track> {
    vec![
        Track::new("title", &title(), vec![0b1], true),
        Track::tempos("stage", &[(0, stage(0)), (1, stage(1)), (2, stage(2)),
                                 (3, stage(3)), (4, stage(3).at_tempo(22))], vec![0b1], true),
        Track::tempos("stage2", &[(2, stage_b(2)), (3, stage_b(3)),
                                  (4, stage_b(3).at_tempo(22))], vec![0b1], true),
        Track::tempos("boss", &[(3, fight()), (4, fight().at_tempo(22)), (5, final_())],
                      vec![0b1], true),
        // jingles unchanged
    ]
}
```

M2 tests: every target in section 1 (minimal, suspense marks, bass and
depth, loudness, headroom, memory, click-free switches) for every
variant; the switch rule on the data; seams; `print_the_mix` extended
with notes per second, pitch classes, `band_rms(_, 300)`, sub share and
loudness range, with today's tracks as a printed baseline row; and a
cross-check that each family's labels cover every step the cues can ask
for that song (`stage` 0 to 4, `stage2` 2 to 4, `boss` 3 to 5, read from
R's constants). `write_the_music` writes every variant, `-twice` files
and montages (section 4). The listening sheet is rewritten for v2.

Until F merges, M2 builds songs and measures them with `sfx` only; the
`tracks()` change is written against `Track::tempos` and compiled after
rebasing on F.

### F, `frontend`: tempo families in playback

Files: `crates/sandbox-ui/src/music.rs`,
`crates/sandbox-ui/src/music/tests.rs`, `crates/sandbox-ui/src/audio.rs`
(re-exports only), `crates/sandbox-ui/Cargo.toml` (web-sys features
only if needed), `web/game.html` (expected unchanged).

Interface (names fixed by this plan; R and M code against them):

```rust
pub struct Variant {
    /// The game's label for this tempo (Skyfire: its step).
    pub tempo: u8,
    pub stems: Vec<Vec<f32>>,
    pub bar: usize,
}
pub struct Track {
    pub name: &'static str,
    /// Ascending by `tempo`; every variant has the same number of bars
    /// and of stems (asserted).
    pub variants: Vec<Variant>,
    pub levels: Vec<u8>,
    pub looping: bool,
}
impl Track {
    /// One variant, tempo 0 (every existing call site keeps working).
    pub fn new(name: &'static str, song: &Song, levels: Vec<u8>, looping: bool) -> Self;
    /// One variant per (tempo, song), each rendered.
    pub fn tempos(name: &'static str, songs: &[(u8, Song)], levels: Vec<u8>, looping: bool) -> Self;
}
impl Music {
    /// The tempo wanted for the loop: a variant is picked as the highest
    /// label at most `tempo`, else the lowest. A playing loop takes it
    /// on its next bar line at the same bar index; a new loop starts on
    /// it; a one-variant track ignores it. Call every frame, before
    /// `want`.
    pub fn set_tempo(&mut self, tempo: u8);
    /// The label of the variant the loop plays now.
    pub fn tempo(&self) -> Option<u8>;
    // want, jingle, duck, set_paused, playing, muted, volume: unchanged
}
pub const TEMPO_FADE_SECONDS: f32 = 0.005;
```

Pure state: `Player` gains `variant` and `pending_variant`; at a bar
line crossing in `advance`, position maps from bar `b` of the old
variant to `b * bar_new` plus the overshoot scaled by
`bar_new / bar_old`. Level and tempo changes due on the same bar land
together. A jingle, pause or mute keeps the pending step; it lands on
the first bar line after the loop runs again. `take_samples` returns
tracks, variants, stems.

Desktop: `MusicSource` holds every variant's stems (`Arc`) and bars;
`Control` gains `tempo: AtomicU8` (the wanted variant, written every
frame) and `playing: AtomicU8` (read back). `MusicDecoder::next`, when
its position is on a bar line of its variant and the wanted variant
differs, jumps to `b * bar_new` of the new one and cross-fades over
`TEMPO_FADE_SECONDS` (110 samples) by reading both. Sample-exact,
independent of frame timing. The loop wrap is bar 0.

Web: per source a fade `GainNode` between the source and the stem's
gain node (source, fade, gain, destination). When the next bar line
time `T = now + (bar_position - position) / 22050` is within
`SWITCH_LOOKAHEAD` (0.2 s) and more than `SWITCH_MARGIN` (0.02 s) away,
start the new variant's sources at `T` with the grain offset of
`b * bar_new`, ramp the old fade gains to 0 from `T` to
`T + TEMPO_FADE_SECONDS` and stop the old sources there. When the state
commits the switch, the new nodes become the player's. If the state
committed and nothing was scheduled (a frame stalled past the
lookahead), restart in the new variant at the state's position at once
(the existing start path). On pause, jingle or mute before `T`, stop
the scheduled nodes (a stop before the start never sounds) and keep the
pending step. The scheduling arithmetic is a pure function tested
natively.

F tests (failing first, with dummy tracks of known ramps or
`sfx` songs at two tempos, rebased onto M1 for `at_tempo`):
`set_tempo` lands on the next bar line and keeps the bar index; the
selection rule (exact, between labels, under the lowest); a new loop
starts on the wanted variant; a one-variant track ignores it; pause, a
jingle and mute keep the pending step; level and tempo on the same bar;
`tempo()` reports the variant; `Track::tempos` asserts equal bars and
stems; the "never stuck" fuzz test drives `set_tempo` too; desktop
decoder: the switch happens exactly at the bar sample, enters
`b * bar_new`, the cross-fade is 110 samples, a zero bar line gives no
sample step over 1e-3, the read-back atomic matches; web scheduling
math: `T`, the offset, the lookahead and margin cases. Size about 800
lines (state 200, desktop 120, web 180, tests 300).

### R, `game-rust-dev`: the cue and the follower

Files: `games/skyfire/src/game/cues.rs`, `games/skyfire/src/game.rs`
(imports, a field, one call in `step`, `Game::new`),
`games/skyfire/src/game/tests.rs`, `games/skyfire/src/game/tests/qa.rs`,
`games/skyfire/src/sounds.rs` (no change planned; R owns it if the ear
test asks for one). No core change: every input is public.

```rust
// cues.rs
/// Stage tempo by sky mood (`palette::mood`): 100, 112.5, 128.6, 150 BPM.
pub const STAGE_TEMPOS: [u8; 4] = [0, 1, 2, 3];
/// Lap 3 and later at DANGER_MAX: 163.6 BPM.
pub const TEMPO_OVERDRIVE: u8 = 4;
pub const OVERDRIVE_LAP: u32 = 3;
/// The lowest stage step by lap (1, 2, 3 and later).
pub const TEMPO_LAP_MIN: [u8; 3] = [0, 2, 3];
/// The boss: 150, 163.6 at mood 3, 180 in the final layer.
pub const TEMPO_BOSS: u8 = 3;
pub const TEMPO_BOSS_TOP: u8 = 4;
pub const TEMPO_FINAL: u8 = 5;
/// A lower step must be wanted this long before the music falls (1.5 s).
pub const TEMPO_HOLD_STEPS: u64 = 90;

pub fn stage_tempo(danger: u32, lap: u32) -> u8;
pub fn boss_tempo(field: &Field) -> u8;
/// Rises at once, falls after the hold; reset when a new loop starts.
pub struct TempoFollow { step: u8, lower_since: Option<u64> }
impl TempoFollow {
    pub fn follow(&mut self, target: u8, now: u64) -> u8;
    pub fn reset(&mut self, target: u8);
}
pub struct MusicCue { pub song: Option<&'static str>, pub tempo: u8, pub paused: bool }
```

`MUSIC_LEVELS`, `LAP_LEVEL_MIN`, `BOSS_LEVEL_FINAL`, `stage_level` and
`boss_level` go (the final-layer conditions move into `boss_tempo`);
`MusicCue::level` is replaced by `tempo`. `Game` keeps a `TempoFollow`
updated once per 1/60 s step while playing (deterministic, paused
holds), reset when the cue's song changes; `Game::music()` stays pure
and reads it. `cue_music` calls `music.set_tempo(cue.tempo)` and then
`music.want(cue.song, 1)`. Until F merges, R writes everything except
that one call, which is added after the rebase.

R tests (failing first): the table for DANGER 0 to 10 equals
`STAGE_TEMPOS[palette::mood(d)]`; floors by lap; overdrive only from lap
3 at DANGER 10; boss steps for each final condition, never falling in a
fight; a lost ship (ease) at a band edge drops the step only after 90
steps and it comes back after `EASE_STEPS`; a one-step gear blip
shorter than the hold changes nothing; a new sector starts at its
target with no hold; title, docks, silence and pause cues; `cue_music`
leaves the `Music` state on the right song and `tempo()`; `shot` never
ducks, the four `DUCK_UNDER` effects do. The QA soak (`qa.rs`) replaces
"the level never drops" with "the tempo falls only after the hold and
only with a lost ship or gear", counts time per step, and checks at most
4 changes per minute of waves. A throwaway bot probe prints the step
timeline of lap 1 to 3 runs for the plan (then deleted). Size about 400
lines (cues 120, game 20, tests 260).

### Merge order and stubs

1. **M1** (sfx engine): small, no audible change, unblocks everyone.
2. **F** (playback): rebased on M1.
3. **R** (cues): rebased on F, adds the `set_tempo` call.
4. **M2** (songs): rebased on R; the cross-check test reads R's
   constants. Merge M2 right after R: between them Pages would deploy
   the old songs at level 1 only.

All three start at once: M1 and M2's song writing need nothing from
others; F codes against its own interface with dummy tracks (rebasing
its one test song helper onto M1's `Song`); R codes against the names
above and adds the wiring call last.

## 4. Verification

- Each PR: tests failing first, then `rustgame-checks` in full (fmt,
  clippy native and wasm32, tests, rustdoc, wasm build), reported with
  its output.
- M2 numbers: `print_the_mix` table in the PR and in the listening sheet:
  per variant RMS, peak, notes per second, pitch classes, sub share,
  `band_rms(_, 300)`, loudness range, against today's baseline row.
- WAVs (`SKYFIRE_MUSIC_WAVS=dir cargo test -p skyfire --release
  write_the_music -- --ignored --nocapture`): every variant alone and
  `-twice`; `stage-climb.wav` (2 bars at each step 0 to 4, switched on
  bar lines with the engine's mapping), `stage-loss.wav` (step 2, a
  drop to 1, back to 2), `stage2-climb.wav`, `boss-rage.wav` (fight to
  final), `title.wav`, the jingles.
- F: a desktop run (`cargo run -p skyfire`) and a browser build
  (`cargo xtask build-web skyfire`) stepping through tempos with a
  debug key or a forced danger in a local, uncommitted build; the wasm
  render time; clicks listened for on headphones at each switch.
- `game-tester`: real play on desktop and in the browser on a phone:
  tempo follows the meter, drops only after a loss, never mid-bar,
  pause, mute, jingles, hidden tab and resume during a pending switch,
  soak for stuck or silent music.
- `game-reviewer`: a review of the new soundtrack in play (mood,
  minimalism, fatigue, how the tempo reads as difficulty).
- The user's ear test, on a phone speaker and on headphones, with the
  v2 listening sheet: is the bass deep on headphones and present on the
  phone, is each step a push rather than a jolt, is any loop tiring.

## 5. Order, risks, cut lines, deferred

Order: M1 (about 350 lines), F (about 800), R (about 400), M2 (about
1 800); each PR stays under 2 500 lines. Then tester, reviewer, ear
test, one tuning PR from their notes.

| Risk | Mitigation | Fallback |
|---|---|---|
| Bass inaudible on phones | low-passed square plus octave presence, measured phone-band targets, the ear test on a phone | raise `PRESENCE` gain 0.04 to 0.06 from the sub; move the ostinato up an octave and keep only the pedal at E1 |
| Fatigue (8-bar loops heard more often when fast) | A A' B A'' cells, a new arrangement per step, silent breathers reset each sector, stage B from lap 2 | 16-bar loops for steps 3 and 4 (+541 k samples, still under 24 MiB) |
| Tempo jumps feel abrupt | bar-line switches, same key and grid, one element added per step, `dangerup` telegraphs, falls held 1.5 s | longer hold; drop arrangement changes to every other step |
| Memory | 15.6 MiB planned, test at 4.5 M samples | drop `stage2` step 4 or the title to 4 bars |
| Clicks on switch | zero bar lines tested in data and samples, 5 ms cross-fade, decoder-exact desktop switch | 20 ms cross-fade |
| Web frame stalls | 0.2 s lookahead on the AudioContext clock, restart fallback | switch on the next frame after the state commits (up to 17 ms late) |
| Ease too short to hear the drop | hold 90 plus a bar is under the 360-step ease | ignore the ease (follow the danger without it) |

Cut lines, in order, if a PR grows past about 2 500 lines or slips:
stage B family (lap 2 uses stage A); the title rewrite (keep today's
title); the web lookahead scheduling (use the restart fallback); the
overdrive step.

Deferred: per-stem ducking with a bed and top split; continuous tempo
by rendering per bar; a key rise by `playbackRate` for the boss's last
stretch; band-limited (PolyBLEP) leads; a drone under the boss warning;
lazy rendering or i16 storage; re-voicing `best`; music for other games
through the same families.
