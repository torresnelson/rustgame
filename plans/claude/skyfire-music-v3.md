# Skyfire music v3: Acid Drive

## Request

The user asked to "make the soundtrack more techno-space futuristic
style", asked to hear samples first, listened to three audition demos
and chose direction A, "Acid Drive". Earlier wishes still hold: deep
bass, and a tempo that rises with the difficulty. The standing game
goals hold too: addictive "one more go" play, and difficulty that rises
per sector and over the run.

This is the plan only. It builds on:

- the demo branch `techno-demo` (worktree
  `.claude/worktrees/agent-a5711fcb779dfa51a`): `d9d7a01` (the sfx techno
  desk: `Wave::Saw`, `Instrument::pwm`, a resonant `Filter` with a
  cutoff per frame, key tracking and a soft clip, `Instrument::glide`,
  `Mix` and `render_mix` with a wrapped `Echo`, a `Pump` keyed by the
  kick and a cutoff `sweep` per voice; 13 tests; every old song bit
  for bit) and `dff83d0` (`crates/sfx/examples/skyfire_techno.rs`, the
  demos; demo A is `acid_drive`, `acid_line`, `acid_stabs`,
  `kick_bass`, `kit_bars`, `claps_and_rises`, `stage_sweep`);
- the demo listening note and its per-loop measurements;
- `research/skyfire-techno-space.md` (genre devices, phrasing, phones,
  originality) and `research/skyfire-techno-engine.md` (engine features,
  voice budget, memory, render time);
- v2: `skyfire-music-v2.md`, its summary, `games/skyfire/src/music.rs`,
  `games/skyfire/src/game/cues.rs`, `crates/sandbox-ui/src/music.rs`;
- the v2 QA report (`skyfire-music-v2-test-report.md`, D1: the tempo
  is flat from lap 3) and the critic's review
  (`reviews/skyfire-music.md`: step 0 near silent on a phone, no tune,
  short loops, flat dynamics, a boss brighter rather than heavier).

Nobody on the team can hear. Every judgement of sound below is inferred
from note data and measurements; the user's ear decides, in the game.

## Decisions at a glance

| Question | Decision | Why |
|---|---|---|
| Style | Demo A, Acid Drive: kick and bass in one square voice, a saw acid line through a resonant low-pass with accents and glides, stabs on the E, B, D cell with a dotted-eighth echo, the filter opening as danger climbs | The user's pick |
| Tempo steps | 120, 128.6, 138.5, 150, 163.6, 180 BPM (30, 28, 26, 24, 22, 20 frames a beat) | The demo's climb; 7 to 10 percent a step reads as a gear change; 120 is a floor a beginner hears as a groove |
| Loop length | 16 bars everywhere, title 8 | Halves repetition (critic), leaves room for breakdown, build and drop |
| Voices | Five in loops, at most four in jingles (unchanged) | Demo A's five; the research's honest techno minimum |
| Tune | The jingles' motif (E B A B D E) answers the cell in every stage loop, slow in the breakdown and the title, inverted in the boss | The critic's "no tune"; the game's own material |
| Stage B | Dropped | 16-bar loops at five steps cost what v2's two families did; memory leaves no room (see Budgets) |
| D1 (flat from lap 3) | A "sector arc" from lap 2: each sector opens on the lap's floor step and lifts one step after 15 s of combat; a lost ship eases one step | Tension and release per sector; the late laps move again |
| Boss | B flat, the tritone in the kick, at least 1.5 dB heavier than the stage at the same step, deeper, never slower than the stage it interrupts | The critic's "brighter, not heavier" |
| Jingles | Kept bit for bit | They are the motif's source and nothing in the loops clashes with them |
| Headroom | Measured peaks per variant and per switch montage; the engine's gain-times-echo sum stays as a safety net | Echo and resonance make the gain sum a loose bound |
| Render | Title and jingles at start-up; everything else rendered progressively, a slice per frame, if the wasm measurement says so (expected) | 5.0 M samples through filters and echoes is about 150 ms native and 2 to 4 times that in a browser |

## 1. The cue sheet

### Tempo steps and the danger

The step labels stay what v2's cues send (0 to 5), so `Music::set_tempo`
and `TempoFollow` do not change; only the frames behind them do.

| Label | Name | Frames a beat | BPM | 16-bar loop | Where |
|---|---|---|---|---|---|
| 0 | cruise | 30 | 120.0 | 32.0 s | Lap 1 at DANGER 0 to 2 |
| 1 | lock-on | 28 | 128.6 | 29.9 s | Lap 1 at DANGER 3 to 5; lap 2 eased at its floor |
| 2 | pursuit | 26 | 138.5 | 27.7 s | Lap 1 at DANGER 6 to 8; lap 2 floor; lap 3+ eased at its floor |
| 3 | burn | 24 | 150.0 | 25.6 s | Lap 1 at DANGER 9 to 10; lap 2 lifted; lap 3+ floor; boss fight |
| 4 | overdrive | 22 | 163.6 | 23.5 s | Lap 3+ lifted; boss at the sky's top mood |
| 5 | final | 20 | 180.0 | 21.3 s | Boss only: rage, the fuse alarm, an overload |
| title | | 30 | 120.0 | 16.0 s (8 bars) | Ready, docks, after the game over jingle |

`TEMPO_FRAMES` becomes `[30, 28, 26, 24, 22, 20]` (v2: `[36, 32, 28,
24, 22, 20]`) and `TITLE_FRAMES` 30 (v2: 48). A bar stays 1 470 samples
per frame a beat (`Song::bar`), so every loop is exact.

#### The rule (`games/skyfire/src/game/cues.rs`)

| Lap | Wanted stage step |
|---|---|
| 1 | The sky's mood, as v2: `STAGE_TEMPOS[palette::mood(field.difficulty())]` (a lost ship's ease already lowers the live danger by 1) |
| 2 | Floor 2 at the sector's start; 3 once `field.sector_combat >= ARC_STEPS` (900, 15 s) |
| 3 and later | Floor 3 at the sector's start; 4 (the overdrive) once `sector_combat >= ARC_STEPS` |
| 2 and later, `field.ease > 0` | One step under what the arc wants now (lap 2: 1 or 2; lap 3+: 2 or 3) |
| Boss | `boss_tempo` as v2 (3, 4 at the top mood, 5 on rage, alarm or overload), and never under the stage step the sector's waves last asked for |

Falls still wait `TEMPO_HOLD_STEPS` (90, 1.5 s); rises land on the next
bar line; a new sector is a new loop and starts on its own step (the
floor, on bar 1, the drop). `EASE_STEPS` (360) is longer than the hold,
so a lost ship is heard as the band easing for about 4.5 s and coming
back.

Why the arc: from lap 2 the live danger sits at 9 to 10 almost all the
time (`LAP_BASE` 6 and 9, gear up to 3 levels, and `difficulty()` never
under the base), so mood-following is flat: the QA probe heard lap 2 at
150 BPM 98 percent of the time and laps 3 to 9 at 163.6 for 100 percent
(D1). The in-sector surge (`SURGE_STEPS`, 60 s) and the ease are the
parts of the danger that still move late; the arc listens to them.
Waves last about 28 to 33 s a sector in the probe (52.0 wave minutes
over 12 seeds and 8 sectors on lap 1, 45.4 on lap 2, 51.1 on lap 3), so
15 s splits a sector into a floor half and a lifted half: one rise per
sector, about 1.8 tempo changes a wave minute, under v2's QA limit of 4.

Lap 1 keeps the mood rule: there the danger itself climbs per sector
(base 0 to 6 plus the run's rise), and the sky and the music move
together, the best decision of v2 by the critic's account.

#### The danger on the desk, per step

Each step is its own render, so the danger also sets the desk. Values
come from demo A (`acid_drive`: sweep bases 0.65, 0.85, 1.1, 1.5;
feedback 0.35 to 0.55; resonance 0.85 throughout), extended to step 4,
with resonance now rising too.

| Step | Sweep base (x cutoff) | Acid resonance | Acid pump | Hook echo (beats, feedback, mix) | Hook pump | What else the step adds |
|---|---|---|---|---|---|---|
| 0 | 0.65 | 0.80 | 0.20 | 0.75, 0.35, 0.35 | 0.35 | Kick four on the floor, off-beat bass, acid at half density, open hat off the beat |
| 1 | 0.85 | 0.83 | 0.25 | 0.75, 0.40, 0.40 | 0.40 | Bass drives (two a beat), clap on 2 and 4, closed hats skipping the kick |
| 2 | 1.10 | 0.85 | 0.30 | 0.75, 0.50, 0.40 | 0.40 | 16th hats, a crash on the drop, groove B at full density |
| 3 | 1.50 | 0.87 | 0.35 | 0.75, 0.55, 0.45 | 0.45 | More accents and glides in groove B |
| 4 | 1.90 | 0.90 | 0.40 | 0.75, 0.60, 0.45 | 0.50 | Groove B's acid an octave up, clap on every beat in the build |
| boss 3 | 2.4 | 0.88 | 0.25 | 0.75, 0.55, 0.50 | 0.50 | See Boss |
| boss 4 | 2.8 | 0.90 | 0.25 | 0.75, 0.55, 0.50 | 0.50 | 16th hats throughout |
| boss 5 | 3.4 to 5.0 | 0.92 | 0.25 | 0.75, 0.55, 0.50 | 0.50 | No break, clap on every beat |
| title | 0.35 to 1.3 | 0.80 | 0 | 0.75, 0.45, 0.45 | 0 | See Title |

Within a loop the sweep keeps demo A's shape (`stage_sweep`): steady
through groove A (bars 1 to 8), rising to 1.8 times through groove B
(9 to 12), shut to 0.45 in the breakdown (13), 0.7 at the build's start
(15), flung to 3.2 at the build's end, snapping back on the drop. Pump
frames: 14 (12 for the final). The echo is a dotted eighth everywhere
(0.75 beats: 22.5, 21, 19.5, 18, 16.5 and 15 frames).

The engine must clamp the swept cutoff under Nyquist: the accent's top
cutoff times 3.2 times 1.9 passes 11 kHz at step 4 (W1 task and test).

### Voices and registers (five)

| Voice | Role | Instruments | Register | Gain before level (demo A) |
|---|---|---|---|---|
| V1 | Kick and bass, one square voice (the natural pump) | `KICK` (50 percent, struck on E4, falling 6 semitones a frame onto E1, `soft` 5), `BASS` and `BASS_ACC` (25 percent, `soft` 10 and 14), `PEDAL` (breakdown swell) | Kick click 330 Hz falling to 41 Hz; bass E1 to E2 (41 to 82 Hz), harmonics to about 1 kHz | 0.34 |
| V2 | Acid line | `acid_kit(res)`: saw through a resonant low-pass, cutoff 1 500 falling to 440 Hz (accent higher and longer), key tracking 0.5; normal, accent, glide (3 frames), glide accent | E2 to E4 (82 to 330 Hz); the resonant peak and the saturation sit in the phone band | 0.22 |
| V3 | Hook: stabs and the motif | `STAB` (25 percent, the cell as a one-frame arpeggio 0, 7, 10) and `LEAD` (25 percent, delayed vibrato) | E4 to E5 (330 to 660 Hz), never over 800 Hz fundamentals | 0.07, with echo |
| V4 | Kit | Noise: hat (C9), open hat (C9), clap (A7), snare roll (E7) | Phone band | 0.12 |
| V5 | Effects | Noise: crash (G8), riser (C4 rising), wind (band-pass, title and boss) | Phone band | 0.10 |

The gains are scaled per variant by a level constant so that each
variant's measured peak lands under `PEAK` (0.35); see Budgets.

### The stage loop (16 bars, every step)

| Bars | Section | V1 kick and bass | V2 acid | V3 hook | V4 kit | V5 effects |
|---|---|---|---|---|---|---|
| 1 to 4 | Groove A; bar 1 is the drop | Four on the floor, bass off-beat (drive from step 1), the turn in bar 4 (B1, D2) | Demo A's `a` pattern (half density at step 0); sweep at base | Rests | By step (table above); crash on bar 1 from step 2 | Crash on bar 1 from step 2 |
| 5 to 8 | Groove A' and the hook | As A | As A | Bars 5 and 6: the cell barked 3 + 3 + 2 (E5, B4, D5) with the echo; bars 7 and 8: the motif answers on `LEAD`, E5 B4 A4 B4 D5 E5 | Clap enters at step 0 too (on 2 and 4) | Rests |
| 9 to 12 | Groove B, the filter rising | As A, accents on the 3 + 3 + 2 | Demo A's `b` and `b2`: 16ths, accents, glides; octave up at step 4 | Off-beat cell stabs, the echo turning them into a 16th run | Busiest | Rests |
| 13 and 14 | Breakdown | Out; a low E1 pedal swells (`PEDAL`) | Long glides E2, B2, D3 with the filter shut | The motif at half speed over the pedal (the phone hears the tune here) | Out | Riser through bar 14 |
| 15 and 16 | Build | Kicks on the beat, then eighths (16ths at step 4), half a beat of air | 16ths on E2, then octave jumps up into B3, D4, E4 | Rests | Snare roll in eighths, then 16ths | Riser holds, cut with the air |

At step 0 the hook enters in bar 5 like every other step: a beginner
hears the tune within 10 s of the first wave (bar 5 starts at 8.0 s).

Switching at the same bar index keeps the form: a rise heard in bar 14
lands in the new step's bar 14, still the breakdown. A rise always
lands on the next bar line, not the next phrase (phrase-aware switching
is deferred).

### Boss (B flat, 16 bars, steps 3, 4 and 5)

Material: the cell transposed a tritone up to B flat, and the motif
inverted (E B A B D E rises 7, falls 2, rises 2, 3, 2; inverted from
B flat: Bb, Eb, F, Eb, C, Bb). The kick is struck on B flat 3 and falls
onto E1 (demo C's `BOSS_KICK`, floor -30), so the tritone is in the kick
itself; the bass alternates E1 and B flat 1.

| Bars | Fight (3, 150) and top (4, 163.6) | Final (5, 180) |
|---|---|---|
| 1 | The drop straight after the warning's silence: crash, full kick, acid open | Same |
| 1 to 4 | Drive A: acid on the inverted cell (Bb2, Eb2, C2) in 16ths | Acid an octave up |
| 5 to 8 | The inverted motif on V3 with the echo | The inverted motif an octave up |
| 9 to 12 | Drive B: acid wide open, claps 2 and 4 (every beat at step 4) | Claps on every beat |
| 13 | One-bar break: kick out, a Bb1 pedal gliding onto E1, the stab barking the tritone | No break: kick stays, a riser |
| 14 | Build: roll in eighths then 16ths | Roll |
| 15 and 16 | Drive with the motif inverted an octave up, into the drop | Riser every four bars (5, 9, 13) |

Heavier and deeper, as numbers (tests): the boss's whole-loop RMS at
least 1.5 dB over the stage's at the same step (boss 3 against stage 3,
boss 4 against stage 4) at the same `PEAK`; the final at least 0.5 dB
over boss 3; the share under 120 Hz at least 0.5 dB over the stage's
at the same step. Ways to get there: a longer kick body
(`BOSS_KICK_ENV`, 16 frames), the bass on both off-16ths, one break bar
instead of two, a denser kit (a lower crest factor buys RMS under the
same peak). Demo C's boss fight drop measured -17.6 dBFS against demo
A's 150 loop at -19.1 (+1.5 dB), so the target is reachable.

### Title (8 bars, 120 BPM, Acid Drive)

Demo C's title was hybrid (a pad, plucks, a lead); this one uses the
Acid Drive voices only and is audible from its first beat.

| Bars | V1 | V2 acid | V3 hook | V4 kit | V5 |
|---|---|---|---|---|---|
| 1 and 2 | Rests | A sparse cell line (E2, D3, B2) through a nearly shut filter (sweep 0.35) | The cell barked 3 + 3 + 2 with a long echo | Rests | Wind (band-pass climbing) |
| 3 to 6 | Rests | Same line, the filter creeping open | The motif whole at half speed (E5 B4 A4 B4 D5 E5) | Open hat off the beat from bar 3 | Rests |
| 7 | A far kick on 1 and 3 (`KICK_LIGHT`) | Line busier, sweep 1.0 | Stabs again | Closed 16ths | Rests |
| 8 | Bass pulse on E1 off-beats, kicks on four | 16ths on E2 into the loop, sweep 1.3 | Rests | Snare pickup in the last beat | Riser |

The loop seam (bar 8 into bar 1) is a lift into the stab, not a drop:
the title stays calmer than any stage step.

### Jingles

Kept bit for bit (`clear`, `over`, `best`, `victory`; test
`the_jingles_are_round_threes_bit_for_bit` stays). They are four voices
of square, triangle and noise, the motif's source, and the loop fades
under a jingle (`Music::jingle`), so they never sound over the acid.
The critic's worry about `best` (G major over E phrygian) is lighter
here: G major is E minor's relative and the loop is not under it.
Re-voicing them with saw and echo is deferred.

## 2. Fixes carried from the reviews

### Audible on a phone from step 0

All numbers at the game's level (each variant as rendered, peak at most
`PEAK` 0.35), phone band = `sfx::band_rms(x, 300.0)`, share = phone
band over the whole RMS.

| Measure | Target | v2 | Demo A |
|---|---|---|---|
| Phone band, stage step 0 | at least -28.0 dBFS | -33.5 | -28.1 |
| Phone band, stage step 3 | at least -27.0 dBFS | -28.8 | -26.6 |
| Phone band, title | at least -28.0 dBFS | -33.2 | (demo C title -28.9) |
| Phone band, boss 3 | at least -27.0 dBFS | -27.1 | (demo C -27.5) |
| Phone share, every stage variant and the title | at least -9.0 dB | -10.9 to -14.8 | -7.5 to -7.8 |
| Phone share, boss | at least -10.0 dB (deeper by design) | -9.2 to -9.5 | (demo C -9.1 to -9.9) |
| Quietest 400 ms window's phone band (the breakdown) | at least -40 dBFS | n/a | to measure |
| Kick click: a kick's first 30 ms in the phone band | within 8 dB of the kick's RMS | n/a | to measure |

Demo A misses step 0 by 0.1 dB; the hook in bars 5 to 8 and 13 to 14
(absent from demo A, whose stabs start at bar 5 only) is expected to
close it. If not, raise V3 or the open hat at step 0 only.

### The game's own motif

- Every stage variant and the title play the motif E B A B D E in order
  on V3 (pitch classes 4, 11, 9, 11, 2, 4); the boss plays its
  inversion Bb Eb F Eb C Bb (10, 3, 5, 3, 0, 10). A test reads the
  notes.
- The cell E, B, D is the acid line's and the stabs' material; passing
  notes F, G, A only on V2 and V3.
- No E-F seesaw anywhere in V1 (the critic's film-cue drift): V1 plays
  only E, B, D (and B flat in the boss). A test reads V1's notes.

### Dynamics

| Measure | Target | v2 | Demo A |
|---|---|---|---|
| Loudness range, stage (`sfx::loudness_range`, 400 ms windows) | 6 to 12 dB | 0.5 to 1.4 | 8.8 to 11.1 |
| Loudness range, boss | 2 to 8 dB | 0.5 to 0.6 | n/a |
| Loudness range, title | 5 to 10 dB | 5.9 | (C 8.4) |
| Breakdown bars (13, 14) under the groove bars' mean RMS | at least 6 dB | n/a | to measure |
| Whole-loop RMS by step | each step at least 0.2 dB over the one before; step 4 over step 0 by 1.5 to 4 dB | +3.1 over 4 steps | +1.2 over 3 steps |

Demo A's climb (+1.2 dB from 120 to 150) is gentle; the level constants
and the added density at steps 1, 2 and 4 are there to reach the 1.5 dB.

### D1: laps 3 and later

Decided: the late laps move, by the sector arc above, and the lap 2
floor joins it (lap 2 was 98 percent at one step too). Targets, from
the QA laps probe (12 seeds, ships kept, as the v2 report):

| Lap | Changes a wave minute | Time at floor | Time lifted | Time eased |
|---|---|---|---|---|
| 1 | as v2 (2.4) | | | |
| 2 | 1.0 to 4.0 | 35 to 65 percent (step 2) | 30 to 60 percent (step 3) | at most 15 percent |
| 3 to 9 | 1.0 to 4.0 (v2: 0.00) | 35 to 65 percent (step 3) | 30 to 60 percent (step 4) | at most 15 percent |

If the probe shows waves shorter than about 25 s a sector, `ARC_STEPS`
moves to 600; if it shows more than 4 changes a minute, to 1 200. One
constant, one doc comment, one test.

## 3. Budgets

### Memory (at most 24 MiB: 6 291 456 f32 samples)

Samples per 16 bars = 23 520 times frames a beat.

| Family | Variants | Samples |
|---|---|---|
| Stage, 16 bars | 0 (705 600), 1 (658 560), 2 (611 520), 3 (564 480), 4 (517 440) | 3 057 600 |
| Boss, 16 bars | 3 (564 480), 4 (517 440), 5 (470 400) | 1 552 320 |
| Title, 8 bars at 30 frames | one | 352 800 |
| Jingles | `clear`, `over`, `best`, `victory` (unchanged) | 201 390 |
| **Total** | | **5 164 110 (19.70 MiB)** |

v2 is 4 082 190 (15.6 MiB). Headroom left: 1 127 346 samples (4.3 MiB).

Stage B does not survive: at its v2 steps (2, 3, 4) and 16 bars it adds
1 693 440 (total 6 857 550, over); at steps 3 and 4 only it adds
1 081 920 (total 6 246 030, 23.83 MiB, 45 000 samples under, too tight
for any later change); at 8 bars it brings back the short loop the
critic faulted. Lap variety now comes from the 16-bar form, the arc
(two steps a sector in late laps) and the per-step arrangements.
A stage B swapped in lazily on lap 2 (replacing stage A's variants in
memory) is deferred.

On the web the samples are copied into `AudioBuffer`s and the Rust
copies dropped (`take_samples` in `sandbox_ui::music::web`); during a
progressive render both exist for one variant at a time, at most
705 600 samples (2.7 MiB) extra.

### Render time (at most 300 ms before the music is needed)

Demo measurement: 67 to 86 ms native release for demo A's four loops
(2 540 160 samples, 26 to 34 ns a sample with five voices, the filter,
the echo and the pump). v3's loops are 4 962 720 samples (1.95 times):
131 to 168 ms native. The browser is unmeasured; the research expects 2
to 3 times native on a desktop, more on a phone: 260 to 500 ms or more.

Plan:

1. **M0, measure first** (frontend, before W2's second part): a
   throwaway wasm build that renders demo A's four loops at start-up
   and logs the time; desktop Chrome and Firefox and one phone. Project
   v3 as 1.95 times that.
2. If the projection is at most 300 ms on the phone: render everything
   at start-up, as v2 does (`Track::later` renders at once).
3. Otherwise (expected): **progressive rendering**. At start-up only
   the title and the jingles (554 190 samples, about 15 ms native; the
   jingles render dry). Then the stage (0, 1, 2, 3, 4) and the boss
   (3, 4, 5) in slices, a time budget each frame, in track order.
   - Builders: game-music (W1) makes the render resumable
     (`MixRender`); frontend (W2) drives it from the plugin and hands
     finished variants to the desktop source and the web buffers.
   - Budget: `RENDER_SECONDS_PER_FRAME` 0.004 (a quarter of a 60 fps
     frame), the slice size adapting to the measured time.
   - Expected: about 25 M voice-samples of work at about 6 ns each,
     about 40 frames native, 2 to 4 s on a phone; step 0 first (about
     0.5 s on a phone), the boss long before the first one (a sector's
     waves are about 30 s).
   - A loop asked before any variant is ready waits silent; a tempo
     asked before its variant is ready plays the highest ready step
     under it.

### Headroom

- Every variant's measured peak is at most `PEAK` (0.35) and at least
  0.28 (no wasted level); every montage across switches (the 5 ms
  cross-fade sums two variants) stays at most `PEAK`.
- `render_mix` keeps its assert (each voice's gain times its echo's
  `Echo::headroom` summing to at most 1) as an engine safety net; the
  filter's soft clip keeps every resonant voice under 1. Neither is the
  game's level rule any more: demo A's raw peaks were 0.39 to 0.63 for
  gains summing to about 0.95, so the sum overstates the peak by 1.5 to
  2.4 times.
- Per-variant level constants (`STAGE_LEVEL`, `BOSS_LEVEL`,
  `TITLE_LEVEL`) scale all gains of a variant; the tests above fix them.
- Music at `PEAK` plus the loudest effect (0.45) stays under 1, as v2.

## 4. Workstreams

Four workstreams, each owning its files. Branches stack where an API is
needed, as v2 did; each interface below is fixed by this plan so the
work runs in parallel.

### W1, game-music: the sfx desk, shipped (branch `music-v3-sfx`)

Files: `crates/sfx/src/lib.rs`, `crates/sfx/src/music.rs`,
`crates/sfx/src/music/tests.rs`, `crates/sfx/src/tests.rs`. Nothing
else.

1. Cherry-pick `d9d7a01` from `techno-demo` and clean it up: docs on
   every public item, units in names or docs (sweep points in rows,
   cutoffs in Hz per frame), the cutoff clamped under 0.45 times the
   sample rate after tracking and sweep (new test), `Mix`, `VoiceMix`,
   `Echo`, `Pump`, `Filter`, `Pass` all `Clone + Debug + PartialEq`,
   `Song` and `Mix` `Send + Sync`. Do not ship `dff83d0`'s example:
   the songs move into the game, and the WAV writer exists in the
   game's tests.
2. First commit pushed early (W2 and W4 stack on it). Public API, as
   on `techno-demo`:
   - `Wave::Saw`;
   - `Instrument { pwm: Vibrato, filter: Option<Filter>, glide: u32, .. }`;
   - `Filter { pass: Pass, cutoff: &'static [f32], track: f32, resonance: f32 }`,
     `Filter::low`, `Pass::{Low, Band, High}`;
   - `Echo { beats, feedback, mix }`, `Echo::headroom`;
   - `Pump { voice, instrument, frames }`;
   - `VoiceMix { echo, pump, sweep: Vec<(usize, f32)> }`;
   - `Mix { voices: Vec<VoiceMix>, pump: Option<Pump> }`;
   - `render_mix(&Song, &Mix) -> Vec<Vec<f32>>`, `render_mixed`.
3. Second commit, the resumable render (only if M0 says progressive):

   ```rust
   pub struct MixRender { .. }
   impl MixRender {
       pub fn new(song: Song, mix: Mix) -> Self;
       /// Does about `samples` samples of work (a voice in row-aligned
       /// chunks, then its echo and pump passes); true once finished.
       pub fn work(&mut self, samples: usize) -> bool;
       pub fn done(&self) -> bool;
       /// Work left, in samples, for progress and budgeting.
       pub fn left(&self) -> usize;
       /// The stems, exactly as `render_mix` gives them.
       pub fn finish(self) -> Vec<Vec<f32>>;
   }
   ```

   `render_mix` becomes `MixRender::new(..)` worked to the end. Test:
   bit-identical stems for slices of 1 row, 10 000 samples and
   `usize::MAX`, on a song with glides, a filter, an echo and the pump.
4. An ignored test printing ns a sample per feature (native release),
   for the record.

Tests: the 13 of `d9d7a01`, the clamp, `MixRender` identity; the pinned
checksums of every existing song unchanged. Size: about 1 100 lines
(800 from `d9d7a01`, 300 new). S to M.

### W2, frontend: Mix-rendered tracks and progressive render (branch `music-v3-play`, on W1's first commit)

Files: `crates/sandbox-ui/src/music.rs`,
`crates/sandbox-ui/src/music/desktop.rs`,
`crates/sandbox-ui/src/music/web.rs`,
`crates/sandbox-ui/src/music/tests.rs`, `crates/sandbox-ui/src/audio.rs`
only if the plugin wiring lives there.

1. M0 (above): measure and record the numbers in this plan's
   `## Measurements` when done.
2. First commit, pushed early (W4 stacks on it):

   ```rust
   impl Track {
       /// Renders each (tempo, song, desk) now, with the checks of
       /// `Track::tempos` (rising tempos, equal stems, equal whole bars).
       pub fn mixed(name: &'static str, songs: &[(u8, Song, Mix)],
                    levels: Vec<u8>, looping: bool) -> Self;
       /// The same, rendered at once or progressively (M0's decision);
       /// the shape (`Song::len`, `Song::bar`) is known before the
       /// samples, so the checks run at once.
       pub fn later(name: &'static str, songs: Vec<(u8, Song, Mix)>,
                    levels: Vec<u8>, looping: bool) -> Self;
   }
   ```

   `Track::tempos` stays (`mixed` with `Mix::default()`, bit for bit).
3. Second commit (progressive, if M0 says so):
   - `Music::render(&mut self, samples: usize) -> bool` (true when
     nothing is pending), `Music::ready(&self, name, tempo) -> bool`,
     `Music::pending(&self) -> usize`;
   - the plugin calls `render` each frame within
     `RENDER_SECONDS_PER_FRAME` (0.004), timing with the platform clock
     and adapting the slice size;
   - `set_tempo` lands on the highest ready step at or under the
     request (else the lowest ready); `want` of a loop with nothing
     ready plays nothing until one is ready, then starts on the wanted
     step;
   - a finished variant reaches the desktop source (shared variant
     list) and becomes `AudioBuffer`s on the web, its Rust samples
     dropped as today.
4. Tests: `mixed` equals `render_mix` stems; `later` (progressive)
   gives the same `Track` once rendered; a tempo asked before its
   variant is ready falls back and switches up on a bar line once ready;
   a pending loop starts silent then plays; the clocked switch tests
   still pass with a progressive track.

Size: about 900 lines. M to L.

### W3, game-rust-dev: v3 cues and the late laps (branch `music-v3-cues`, from `master`)

Files: `games/skyfire/src/game/cues.rs`, `games/skyfire/src/game.rs`
(re-exports, `follow_tempo` call), `games/skyfire/src/game/tests.rs`,
`games/skyfire/src/game/tests/qa.rs`. Not `music.rs` nor
`music/tests.rs` (W4's).

API (kept so `music/tests.rs` compiles unchanged until W4 rewrites it):

- `stage_tempo(danger: u32, lap: u32) -> u8` keeps its signature and
  now means the step at a sector's start with no ease: lap 1 the mood
  (as now), lap 2 and later the arc's floor `TEMPO_LAP_MIN[lap]` (2,
  3). It no longer returns the overdrive; the arc does.
- New `pub const ARC_STEPS: u32 = 900;` (15 s of combat in a sector).
- New `pub fn stage_step(field: &Field) -> u8`: the live wanted step
  (lap 1 mood; lap 2+ floor, plus one from `ARC_STEPS`, minus one while
  `field.ease > 0`). `music_wanted` uses it.
- `boss_tempo(field)` unchanged in shape; `music_wanted` takes the
  larger of it and the stage step the sector last asked for (kept on
  `Game` next to `tempo`).
- `stage_song(lap, stage)` stays and returns `SONG_STAGE` for every lap
  and sector; `SONG_STAGE_B` and its `MUSIC_NAMES` entry go
  (`MUSIC_NAMES: [&str; 7]`). Between W3's and W4's merges the old
  `stage2` track is rendered and never played; harmless.
- `TEMPO_OVERDRIVE`, `OVERDRIVE_LAP`, `TEMPO_LAP_MIN`, `STAGE_TEMPOS`,
  the boss labels, `TEMPO_HOLD_STEPS` keep their values; their docs
  change to the v3 BPMs.

Tests that change:

- `each_lap_has_its_tempo_floor`: the floors stay, the overdrive part
  moves to the arc tests;
- `lap_one_plays_stage_a_and_lap_two_stage_b` becomes
  `every_lap_plays_the_one_stage_track`;
- `lap_three_alternates_the_stage_by_sector`: deleted;
- `qa.rs` (`qa_music_hunt` and the laps probe): the stage B counters
  go; per-lap changes a minute and time per step are printed and held
  to the D1 targets above.

New tests:

- `late_laps_climb_within_each_sector`: lap 2 and lap 3 open on the
  floor and lift at `ARC_STEPS`;
- `a_lost_ship_eases_late_laps_one_step`: with the hold, and back on
  the ease's end;
- `the_boss_is_never_slower_than_the_stage`: every lap, at the warning;
- `the_arc_fits_the_hold`: `EASE_STEPS > TEMPO_HOLD_STEPS` and
  `ARC_STEPS > TEMPO_HOLD_STEPS`;
- a clocked bot session on lap 3 that hears steps 3 and 4 and switches
  on bar lines.

Size: about 500 lines. S to M. Independent of the sound: it can merge
first and is heard with v2's loops at once (they have labels 0 to 4).

### W4, game-music: the songs (branches `music-v3-stage` then `music-v3-boss`, on W1 and W2's first commits and after W3)

Files: `games/skyfire/src/music.rs`, `games/skyfire/src/music/tests.rs`,
then the docs: `plans/claude/skyfire.md` (`## Music`),
`plans/claude/skyfire-listening.md`, the README's Skyfire entry, and at
the end `plans/claude/skyfire-music-v3.summary.md`. `main.rs` is
untouched (`Music::new(music::tracks())` keeps its shape).

API:

- `TEMPO_FRAMES = [30, 28, 26, 24, 22, 20]`, `TITLE_FRAMES = 30`,
  `STAGE_STEPS = [0, 1, 2, 3, 4]`, `BOSS_STEPS = [3, 4, 5]`;
  `STAGE_B_STEPS`, `stage_b`, `stage_b_tempos` and the `stage2` track
  go;
- `pub fn stage(step: u8) -> (Song, Mix)`, `pub fn boss(step: u8) ->
  (Song, Mix)`, `pub fn title() -> (Song, Mix)`;
- `tracks()`: title and jingles with `Track::mixed` and `Track::new`;
  stage and boss with `Track::later`.

W4a, `music-v3-stage` (about 1 500 lines added, 1 000 removed): the
Acid Drive instruments, the writing helpers, the stage at five steps,
the desk table, the stage tests and the memory test. v2's `boss` and
`title` stay (their frames are `TEMPO_FRAMES[3..]` and their own
`TITLE_FRAMES` constant, renamed `TITLE_FRAMES_V2` until W4b).

W4b, `music-v3-boss` (about 1 200 lines): the boss family, the title,
the montages, the docs, the listening sheet and the summary.

Tests in `music/tests.rs` that change:

| v2 test | v3 |
|---|---|
| `every_song_and_jingle_the_game_asks_for_exists` | Loops `title`, `stage`, `boss` |
| `the_families_cover_every_step_the_cues_ask_for` | No stage B; steps from `STAGE_TEMPOS`, `TEMPO_LAP_MIN`, `TEMPO_OVERDRIVE` and the arc (floor plus one, floor minus one) |
| `every_track_plays_its_family` | Three families |
| `every_tempo_the_cues_ask_for_is_a_variant_of_its_track` | Adds the arc's and the ease's steps per lap |
| `the_loops_are_minimal` | Becomes `the_loops_use_five_voices_at_most` (four in jingles) and the notes-a-second ranges below |
| `the_suspense_devices_are_in_the_data` | Becomes `the_motif_is_in_every_loop` (in order; inverted in the boss) and `the_bass_never_seesaws` |
| `the_bass_is_deep` | Share under 120 Hz at least -4 dB (stage), stage plus 0.5 dB (boss) |
| `the_bass_reaches_a_phone_speaker` | The phone targets above, and the kick click |
| `the_soft_square_and_presence_beat_a_triangle_bass_on_a_phone` | Deleted (no presence voice) |
| `the_loudness_steps_up_evenly` | The RMS climb and the boss heaviness targets |
| `every_variant_stays_under_its_peak` | Kept: measured peak 0.28 to 0.35 |
| `every_bar_line_is_a_clean_switch_point` | Replaced: V1 at zero on 15 of 16 bar lines (not into bar 14, the pedal) |
| `switching_steps_on_bar_lines_adds_no_step` | Rewritten with the 110-sample cross-fade (targets below) |
| `every_loop_seam_is_continuous` | Kept (the wrapped echo makes it hold) |
| `stage_b_is_not_stage_a` | Deleted |
| `the_tension_sits_under_the_shot` | Becomes `the_hook_sits_under_800_hz` |
| `the_music_fits_in_memory` | 5 164 110 exactly, cap 6 291 456 |
| `jingles_end_in_silence`, `the_jingles_are_round_threes_bit_for_bit`, `the_music_renders_the_same_every_time_and_finite`, `the_over_jingle_fits_before_the_title_comes_back` | Kept |
| `print_the_mix`, `write_the_music` (ignored) | New columns (loudness range, breakdown depth, kick click); new montages |

The variants are rendered once per test run (the `variants()`
`OnceLock`), so the debug test time grows with render cost: keep the
music tests under 15 s in debug.

### Merge order

1. W1 (`music-v3-sfx`): pure engine addition, old songs bit for bit.
2. W3 (`music-v3-cues`): any time; it needs nothing from the others.
3. W2 (`music-v3-play`), rebased on merged W1.
4. W4a (`music-v3-stage`), rebased on W1, W2 and W3.
5. W4b (`music-v3-boss`), with the summary.

Each PR at most about 2 500 changed lines, `checks.sh` green, merged
only when the user says so.

## 5. Targets per variant, verification, risks

### Measurable targets (game level)

| Measure | Stage 0 | Stage 1 to 3 | Stage 4 | Boss 3 and 4 | Boss 5 | Title |
|---|---|---|---|---|---|---|
| Peak | 0.28 to 0.35 | 0.28 to 0.35 | 0.28 to 0.35 | 0.28 to 0.35 | 0.28 to 0.35 | 0.20 to 0.35 |
| Phone band (dBFS) | at least -28 | at least -27.5 (1), -27 (2, 3) | at least -27 | at least -27 | at least -26.5 | at least -28 |
| Phone share (dB) | at least -9 | at least -9 | at least -9 | at least -10 | at least -10 | at least -6 |
| Share under 120 Hz (dB) | at least -4 | at least -4 | at least -4 | stage's same step plus 0.5 | boss 3's | at least -10 |
| Loudness range (dB) | 6 to 12 | 6 to 12 | 6 to 12 | 2 to 8 | 1 to 6 | 5 to 10 |
| Whole-loop RMS | the floor | each step 0.2 dB over the last | 1.5 to 4 dB over step 0 | 1.5 dB over the stage's same step | 0.5 dB over boss 3 | under stage 0 |
| Notes a second (all voices) | 8 to 16 | rising, at most 34 | at most 38 | at most 38 | at most 42 | 3 to 10 |
| Voices at once | 5 at most | 5 | 5 | 5 | 5 | 5 |

Switches and seams:

- **Switch-bar silence**: V1 (kick and bass) is at zero at 15 of 16 bar
  lines in every loop; the mix need not be (echo tails, glides).
- **Switches**: in a montage of every adjacent pair of steps, at every
  bar index, with the 110-sample cross-fade, the largest sample step
  within 5 ms of the switch is at most the largest step in the 0.5 s
  before it (demo: 0.20 to 0.87 of it), and the montage's peak at most
  `PEAK`.
- **Seams**: the step from the last sample to the first at most the
  largest step between neighbouring samples within 10 ms either side
  (demo: 0.0000 to 0.0111 against 0.06 to 0.23).
- **Render**: native release, all music at most 220 ms; start-up part
  at most 50 ms native; on the M0 phone, start-up at most 300 ms, no
  title frame over 33 ms while rendering, everything ready within 5 s.
- **Memory**: 5 164 110 samples exactly.

### Verification

1. `checks.sh` on every branch (fmt, clippy native and wasm32, tests,
   docs, the wasm32 build); report exact counts.
2. Ignored runs in release: `print_the_mix` (the table above, recorded
   in the summary), `write_the_music` (every variant, `-twice` files for
   the seams, montages: `stage-climb` lap 1 steps 0 to 3; `stage-arc`
   lap 3 floor, lift, ease and back; `stage-loss`; `boss-after-stage`
   stage 3 then boss 3; `boss-rage` 3 to 5; `title-twice`), the QA laps
   probe for D1.
3. WAVs and montages written to the scratchpad and listed in the
   listening sheet, with times of every switch.
4. `game-tester`: clocked bot sessions on desktop (switches on bar
   lines, the arc on laps 2 and 3, the ease), the browser build (render
   time, progressive order, no missing variant when wanted, a hidden
   tab, mute, pause through a switch), a phone if one is available.
5. `game-reviewer`: a re-review of the music against the v2 review's
   five points (phone, tune, length, dynamics, boss), on the data.
6. The user's ear test in game: headphones then a phone speaker; the
   questions from the demo note (squelch: techno or buzzy; is the line
   catchy; does each switch feel like danger rising) plus: is the hook
   heard and remembered; does the boss land heavier; do late laps feel
   alive; is the acid tiring after ten minutes.

### Risks

| Risk | Mitigation |
|---|---|
| The acid tires over a 20-minute run | Resonance capped at 0.90 for the stage; the breakdown every 16 bars; the arc alternates two steps; ask in the ear test; cut line: lower resonance a notch |
| The music now owns the phone band and masks the effects (shot tick) | Ducking list unchanged; check the shot and the player hit over stage 3 in the WAVs and in play; cut line: V2 level down at the top steps |
| Wasm render too slow on phones | M0 first; progressive render; stage 4 last (lap 3 only) |
| A rise lands in the breakdown and feels like a fall | Same bar index keeps the form; phrase-aware switching deferred, decided after the ear test |
| The arc feels busy or random in late laps | One constant (`ARC_STEPS`); probe targets; cut line: arc on lap 3 and later only |
| 120 BPM at step 0 loses v2's suspense | The user chose A, "already driving"; the breakdown and the title keep the space |
| Boss heaviness target not reached at the same peak | Denser kit and kick body; one break bar; if still short, `PEAK` for the boss at 0.38 (music plus effects still under 1) |
| Filter cutoff over Nyquist at step 4 | Clamp in W1 with a test |
| Debug test time grows | Render once per run; heavy probes ignored and run in release |
| W4 too large for one PR | Split W4a and W4b as planned; v2 boss and title keep working between them |

### Cut lines

- Must ship: W1 first commit, W2 `Track::mixed` and `Track::later`, W3
  (arc, boss floor, stage B gone), W4a, W4b.
- Can cut without loss of the core: progressive render if M0 passes;
  the step 4 octave-up acid; the title's wind; the boss final's riser
  every four bars.
- Never cut: the phone targets at step 0, the motif in every loop, the
  peak tests, the bar-line switch tests.

### Deferred

- Stage B as a lazily swapped track on lap 2 (needs a replace-variant
  API in `sandbox_ui::music`).
- Phrase-aware switching and a one-bar "lift" into a rise (the critic's
  "mark each rise").
- Detune, the NES short-mode noise for metallic hats.
- Jingles re-voiced with saw and echo; `best` re-voiced.
- i16 storage; per-stem ducking.
- The desk for other games' music.
- A key rise on lap 5 and later.

## Measurements

To be filled by the workstreams: M0's wasm times, `print_the_mix`, the
QA laps probe, render times native and wasm.

Recorded in `skyfire-music-v3.summary.md`: `print_the_mix`, native
render times, the wasm size, the QA probes and the progressive render
in clocked bot sessions at simulated paces. M0 (a real browser and
phone) is still to measure.
