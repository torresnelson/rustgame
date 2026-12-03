# Chiptune composition for rustgame: hardware, techniques, game-music practice, originality

Researched 2026-12-03 for a future `game-music` agent and its skills.
Interpretation: what a composer of synthesised 8-bit game music in code
needs: the limits of the classic chips, the arrangement tricks those
limits produced, how games used music by state, how to stay original, and
the numbers to build it.

**Answer**: The classic sound chips gave 3 to 5 monophonic voices (NES: 2
pulse + triangle + noise + DPCM; Game Boy: 2 pulse + 4-bit wavetable +
noise; SID, AY and SN76489: 3 tone voices + noise), so composers settled
on a fixed role split (pulse lead, pulse harmony or echo, triangle or low
voice bass, noise drums) and faked richness with fast arpeggios, duty
changes, vibrato, pitch slides, short volume envelopes and delayed
copies. Timing was counted in video frames (60 Hz NTSC), so tempo is
frames per row: BPM = 3600 / (frames per row x rows per beat). Game music
was organised as short loops per game state plus one-shot jingles, with
changes driven by events (Super Mario Bros. hurry-up tempo jump, Space
Invaders' accelerating bass). Melodies are copyrightable but common
building blocks (scales, arpeggios, short note groups, stock chord
progressions) are not; write melodies from scratch, never from a
remembered theme.

## Findings

### 1. Hardware and what it implied

- **NES 2A03**: five channels: two pulse, triangle, noise, DMC (delta
  PCM samples). NTSC CPU clock 1.789773 MHz; the frame counter clocks
  envelopes at about 240 Hz and length counters at about 120 Hz [1].
  Confirmed.
  - Pulse: duty 12.5 %, 25 %, 50 %, 75 %; the 75 % duty is "25 %
    negated" (the same timbre inverted); f = fCPU / (16 x (t + 1)),
    11-bit period, t < 8 silences [2]. 4-bit volume with a decaying
    envelope (15 -> 0) and a hardware pitch sweep [1]. Confirmed.
  - Triangle: 32-step 4-bit quantised triangle, f = fCPU / (32 x (t + 1)),
    one octave below a pulse with the same period; "It has no volume
    control; the waveform is only either cycling or suspended" [3].
    Confirmed. So the triangle cannot fade or accent: notes are on or
    off, which suits bass.
  - Noise: 15-bit LFSR, 16 period settings (NTSC 4 to 4068 CPU cycles);
    mode flag gives a 32767-step hiss or a 93- or 31-step metallic buzz
    [4]. Confirmed. (rustgame's `sfx` already models this LFSR,
    `crates/sfx/src/lib.rs:56`.)
- **Game Boy DMG**: four channels: pulse with sweep, pulse, wave, noise
  [5]. Pulse duty 12.5/25/50/75 %, f = 131072 / (2048 - x); wave channel
  plays 32 user 4-bit samples, f = 65536 / (2048 - x), output level mute,
  100 %, 50 %, 25 %; noise LFSR 15 or 7 bits [6]. Envelopes tick at 64 Hz
  on channels 1, 2 and 4; channels panned left/right [5]. Confirmed. The
  wave channel is the Game Boy's bass or custom-timbre voice.
- **C64 SID**: three voices, each with sawtooth, triangle, variable-width
  pulse or noise, its own ADSR envelope, ring modulation and hard sync,
  plus one multimode filter (low/band/high-pass) [7]. Confirmed. The
  per-voice ADSR and pulse-width modulation made SID music more
  synth-like than NES music.
- **AY-3-8910 / YM2149** (ZX Spectrum 128, MSX, Atari ST, Amstrad CPC):
  three tone channels with 12-bit periods, one noise generator mixable
  into any channel, 4-bit volume, one envelope generator shared by all
  three ("many programmers ignored it") [8]. Likely (Wikipedia; the CPC
  wiki returned 403). Square-wave output is not stated on that page:
  unverified there.
- **SN76489** (Master System, Game Gear, also in the Mega Drive): three
  50 % square tone channels, 10-bit periods, 4-bit attenuation in 2 dB
  steps, one noise channel (white or periodic) whose rate can follow
  tone channel 2's frequency; f = 3579545 / (2 x N x 16), N = 0xFE is
  about 440 Hz [9]. Confirmed. No duty control: timbre variety came only
  from volume and the noise.
- **YM2612** (Mega Drive): six 4-operator FM channels, sine LFO, per
  channel stereo, channel 6 switchable to 8-bit PCM (the "DAC" for
  drums) [10]. Likely. Out of 8-bit scope; a reference only.
- **Role allocation (NES practice)**: pulses usually carry melody and
  harmony (or the same line harmonised), the triangle the bass, the noise
  the hi-hat and snare [11]. Confirmed by analysis of Faxanadu [11] and by
  Contra's sound engine, whose music uses pulse 1, pulse 2, triangle and
  noise, and whose percussion table combines noise ticks with DPCM hat
  and snare [12]. Hip Tanaka on NES work: "You were limited to three
  channels, so there was a lot of trial and error" [13].

### 2. Arrangement techniques under the limits

- **Arpeggio**: cycle the pitch every tick (frame) between root, +x and
  +y semitones to imply a chord in one voice; FamiTracker `0xy`: 037
  minor, 047 major [14][15]. Confirmed. Cook lists arpeggiation as the
  NES way to imply harmony or extra voices [11].
- **Timbre by duty**: 12.5 % thin/nasal, 25 % "raspier", 50 % hollow
  and round; FamiTracker `Vxx` changes duty mid-note [11][15]. Confirmed
  (the adjectives beyond "raspier" are common usage, unverified).
- **Vibrato and slides**: FamiTracker `4xy` sine vibrato (speed, depth),
  `1xx`/`2xx` slides, `3xx` portamento, `Qxy`/`Rxy` slide to a note x
  semitones away [15]. A cheap vibrato: loop a small pitch offset at the
  end of the note's pitch envelope [16]. Confirmed.
- **Volume envelopes**: frame-by-frame volume sequences make
  "instruments": sharp attack and fast decay for plucks, sustained for
  leads; a non-looped arpeggio starting at +12 ($C) gives a percussive
  click at note start [17]. Confirmed.
- **Echo**: copy the line to another channel, a few rows later, at lower
  volume; or re-sound the note in the same channel with decay [11][18].
  Cook: "the same idea in two channels, slightly offset, sometimes
  quieter" [11]. Confirmed (technique); the delay amount is taste.
- **Drums**: hi-hat = very short high-period white noise; snare = longer,
  lower noise burst; kick = a triangle (or low noise) note whose pitch
  falls very fast; triangle and noise together give "a good drumbeat and
  bassline" [17][19]. Likely (tutorial-level sources; no single primary
  recipe). DPCM samples gave heavier kicks and snares but interfere with
  the noise timing [19].
- **SFX share channels with music**: in Contra, SFX slots 4 and 5 sit on
  pulse 1 and noise and take precedence over the music slots on the same
  channels; the triangle has no SFX slot, so the bass keeps playing [12].
  Confirmed (decompilation doc). Engines keep advancing the music under
  the SFX and resume it afterwards [20]. Likely.
- **Tempo in frames**: FamiStudio: a frame is 1/60 s (NTSC), "At a BPM
  of 112.5, FamiStudio calculates that we need 8 frames per note", uneven
  grooves such as 7-6-6 give in-between tempos (142 BPM), 4 notes per
  beat and 16 notes per pattern (one 4/4 bar) are the defaults [21].
  FamiTracker: `Fxx` sets speed (ticks per row) below 0x20 and tempo
  (BPM) above; at tempo 150, speed = frames per row [14][15]. Confirmed.
  Derived: BPM = 3600 / (frames per row x 4); speed 6 -> 150 BPM, 8 ->
  112.5, 5 -> 180, 10 -> 90.
- **Data format**: patterns (rows of note, instrument, volume, effect per
  channel), an order list of patterns per song, `Bxx` jump to an order
  entry (the loop point), `Cxx` halt (no loop, for jingles), `Dxx` skip
  to the next order [15]. Confirmed.

### 3. Game music design practice

- **Fit the music to play**: Kondo scrapped his first Super Mario Bros.
  overworld theme because, once he saw the game moving, "the rhythm of
  that song didn't really match" [22]. Likely (secondary report of an
  NHK interview). Tanaka: "you have to play the game for yourself"; "It
  was 'write while we play'" [13]. Confirmed.
- **Fatigue**: Tanaka worked to make music "match the game, so you'd
  never get tired of hearing it over and over" and alternated melody
  sections with drums-and-bass-only sections [13]. Confirmed. Smaller
  loops make contrast harder and boredom likelier [23]. Likely. A
  "5 minutes before looping" rule attributed to Winifred Phillips is
  secondhand [23]: unverified.
- **Loop lengths in practice** (Faxanadu, NES 1987): from a 4-bar
  12-second loop (throne room) through 8-bar sections to 32 to 44 bars
  (42 to 70 seconds) for field music [11]. Confirmed. Collins' loop
  levels: macroloop (whole track), mesoloop (section), microloop (cell)
  [11].
- **Adaptive music**:
  - Super Mario Bros.: at 100 (or 99) seconds left a short fanfare
    interrupts the stage music, which restarts faster [24]. Likely
    (fan wiki, consistent across sources).
  - Space Invaders (1978): four descending bass notes in a loop that
    speed up as invaders are destroyed; accidental, because the sound
    played on each invader move and fewer invaders moved faster [25].
    Confirmed (IEEE Spectrum quoting a Midway designer).
  - Faxanadu's "Boss" uses implied acceleration [11]. Confirmed.
- **Per-state cues** (title, stage, boss, hurry-up, game over, wave
  clear, name entry): standard practice in the era; jingles end with
  `Cxx`/no loop, stage themes loop with `Bxx` [15]. The list of states
  itself is common knowledge, not sourced here: unverified as a "rule".
- **Moods**: mode is the strongest emotional cue, then tempo; major and
  fast reads happy, minor and slow sad, mixed cues give mixed feelings;
  cues combine mostly additively [26][27]. Confirmed (peer-reviewed).

### 4. Originality and copyright

- Common musical elements are not protectable, but an original
  selection and arrangement of them can be (Skidmore v. Led Zeppelin,
  9th Cir. en banc 2020, 952 F.3d 1051; the jury instruction excluding
  descending chromatic scales, arpeggios and short note sequences was
  upheld) [28]. Likely (law-firm summaries; opinion not read in full).
- A chord progression with a syncopated harmonic rhythm is "too common"
  and genre vocabulary (scenes a faire) (Structured Asset Sales v.
  Sheeran, 2d Cir. 2024) [29]. Likely.
- Unconscious copying of a melody one has heard is still infringement
  (Bright Tunes v. Harrisongs, 420 F. Supp. 177, S.D.N.Y. 1976) [30].
  Confirmed (multiple summaries plus the opinion on Justia).
- Implication: style (chip timbres, arpeggios, duty sweeps, I-IV-V or
  i-VI-VII progressions, tempo) is free to use; a specific melody's
  contour and rhythm is not. Not legal advice.

### 5. Numbers

- Equal temperament: f(n) = 440 x 2^((n - 69) / 12) for MIDI note n;
  NESdev's period-table generator uses the 2^(1/12) ratio from A1 = 55 Hz
  [31]. NES pulse periods (NTSC): A4 = 253 ($0FD) -> 440.4 Hz, C4 = 427
  ($1AB) -> 261.4 Hz [31]. Confirmed (Hz values computed from [2]).
- Frame rate: about 60 Hz NTSC, 50 Hz PAL [1][21].
- FamiTracker default tempo 150 [16]; FamiStudio example 112.5 BPM = 8
  frames per note [21].

## For rustgame

- **No music yet.** `crates/sfx` renders one-shot mono note lists
  (square with duty, triangle, LFSR noise, exponential sweeps, linear
  volume ramps) at 22050 Hz (`crates/sfx/src/lib.rs:8`), and
  `sandbox_ui::audio` plays named one-shot buffers queued per frame
  (`crates/sandbox-ui/src/audio.rs:18`). Music needs: several voices
  mixed (sum and scale, as the 2A03 mixes its channels), loop playback,
  and stop/switch on state change.
- **Option A (simplest)**: a `music` module in `sfx` that renders a song
  (voices = `Vec<Vec<Note>>`, mixed) to one buffer, and loop it.
  Desktop: bevy 0.20.1 `PlaybackSettings::LOOP`, with `start_position`
  and `duration` usable for an intro-then-loop [32]. Web: Web Audio
  `AudioBufferSourceNode.loop` with `loopStart`/`loopEnd` (Baseline
  widely available since 2015) [33]. Needs a stop handle in
  `sandbox_ui::audio`. Trade-off: tempo changes need a re-render; fine
  for hurry-up (pre-render a fast version).
- **Option B**: a frame-ticked sequencer (patterns, order list, loop
  point, speed in frames per row) that writes samples live. Matches the
  era and gives adaptive tempo and SFX channel stealing for free, but
  needs a streaming audio path on both platforms: more work.
- **Gotchas in `sfx` for music**: the 4 ms fade on every note
  (`FADE_SECONDS`, `crates/sfx/src/lib.rs:11`) puts small gaps between
  legato notes and at loop seams; music voices want a fade only on note
  on/off, and per-voice phase continuity. Loop length should be a whole
  number of rows so the seam lands on a beat.
- **Song data**: use the tracker vocabulary (rows, speed, patterns,
  order, `loop_to`) and the frames formula above; keep arpeggio at 1
  frame per step (60 Hz) as on the NES.
- **Mixing under SFX**: emulate Contra: duck or mute the music's lead
  pulse and noise while an SFX plays, keep the bass.

## Gaps

- No primary source for exact NES drum recipes (noise period and
  envelope values); tutorials only. Settle by ear in a test harness.
- AY-3-8910 square output and AY envelope shapes not confirmed (CPC wiki
  403); YM2612 algorithm count not on the fetched page.
- Recommended loop length for fatigue: only a secondhand "5 minutes"
  claim; Faxanadu data shows 12 to 70 s loops were normal on NES.
- Typical BPMs per genre/state: no sourced table; the formula is exact,
  the choice is taste.
- Hurry-up exact tempo factor in Super Mario Bros. not found.
- Copyright points come from summaries; read the opinions for exact
  wording. US law only.
- Web Audio loop seam sample accuracy not checked in the spec.

## Sources

1. NESdev wiki, APU: https://www.nesdev.org/wiki/APU
2. NESdev wiki, APU Pulse: https://www.nesdev.org/wiki/APU_Pulse
3. NESdev wiki, APU Triangle: https://www.nesdev.org/wiki/APU_Triangle
4. NESdev wiki, APU Noise: https://www.nesdev.org/wiki/APU_Noise
5. Pan Docs, Audio: https://gbdev.io/pandocs/Audio.html
6. Pan Docs, Audio Registers: https://gbdev.io/pandocs/Audio_Registers.html
7. C64-Wiki, SID: https://www.c64-wiki.com/wiki/SID
8. Wikipedia, General Instrument AY-3-8910: https://en.wikipedia.org/wiki/General_Instrument_AY-3-8910
9. SMS Power, SN76489: https://www.smspower.org/Development/SN76489
10. Wikipedia, Yamaha YM2612: https://en.wikipedia.org/wiki/Yamaha_YM2612
11. K. Cook, "8-Bit Affordances: Jun Chikuma's Soundtrack to Faxanadu", Music Theory Online 29.3 (2023): https://www.mtosmt.org/issues/mto.23.29.3/mto.23.29.3.cook.php
12. nes-contra-us, Sound Documentation: https://raw.githubusercontent.com/vermiceli/nes-contra-us/main/docs/Sound%20Documentation.md
13. Red Bull Music Academy, Hip Tanaka lecture (2014): https://www.redbullmusicacademy.com/lectures/hip-tanaka
14. Battle of the Bits, FamiTracker Effects Commands: https://battleofthebits.com/lyceum/View/FamiTracker+Effects+Commands
15. Dn-FamiTracker help, Effect list: https://dn-programming-core-management.github.io/Dn-help/hlp/effect_list.htm
16. Mega Cat Studios, Creating Music and Sound for NES Games: https://megacatstudios.com/blogs/press/creating-music-and-sound-for-nes-games
17. NESdev, NT2 tips and tricks: https://www.nesdev.org/nt2/tips-tricks.htm
18. Renoise forum, 90s composer tricks (echoes): https://forum.renoise.com/t/90s-composer-tricks-echos-etc/46181
19. hUGETracker Lesson 2, Noise Channel: https://gbstudiocentral.com/?p=4375 (orientation only)
20. Manning, Classic Game Programming on the NES, ch. 14 preview: https://www.manning.com/preview/classic-game-programming-on-the-nes/chapter-14
21. FamiStudio docs, Song: https://famistudio.org/doc/song/
22. Nintendo Everything, Kondo on the ground theme (2023): https://nintendoeverything.com/super-mario-bros-composer-on-making-of-ground-theme/
23. Game Developer, Rethinking the audio loop in games: https://gamedeveloper.com/audio/rethinking-the-audio-loop-in-games ; D. Thome, Reducing music fatigue: https://world.hey.com/thome/game-101-reducing-music-fatigue-d0214e31
24. Super Mario Wiki, Timer Warning: https://www.mariowiki.com/Timer_Warning
25. IEEE Spectrum, The Secrets of Space Invaders: https://spectrum.ieee.org/space-invaders/particle-3
26. Eerola, Friberg, Bresin (2013), Frontiers in Psychology: https://www.ncbi.nlm.nih.gov/pmc/articles/PMC3726864/
27. Hunter et al. (2010): https://sites.utm.utoronto.ca/sites/sites.utm.utoronto.ca.glenn_website/files/download/HunterEtAl2010.pdf
28. Skidmore v. Zeppelin, 9th Cir. 2020: https://law.justia.com/cases/federal/appellate-courts/ca9/16-56057/16-56057-2020-03-09.html
29. Stanford Fair Use, Structured Asset Sales v. Sheeran: https://fairuse.stanford.edu/case/structured-asset-sales-llc-v-sheeran
30. Bright Tunes v. Harrisongs, 420 F. Supp. 177 (1976): https://law.justia.com/cases/federal/district-courts/FSupp/420/177/1738901/
31. NESdev wiki, APU period table: https://www.nesdev.org/wiki/APU_period_table
32. docs.rs, bevy_audio 0.20.1 PlaybackSettings: https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.PlaybackSettings.html
33. MDN, AudioBufferSourceNode.loopStart: https://developer.mozilla.org/en-US/docs/Web/API/AudioBufferSourceNode/loopStart
