# Skyfire as techno-space: building blocks, precedents, adaptive layering, phones, originality

Researched 2026-12-04 for the next Skyfire soundtrack. Interpretation: keep
v2's skeleton (deep bass, one tempo step per sky mood, switches on bar
lines, at most four voices of square, triangle and noise at 22 050 Hz,
rendered once), and turn its style from minimalist suspense into chip
techno with a space colour. This also answers the critic's points
(`plans/claude/reviews/skyfire-music.md`): no tune, a near-silent step 0 on
phones, a too-familiar E-F seesaw, 12 s loops, flat dynamics, a light boss.
Genre devices only; no track's melody or riff.

**Answer**: Techno is a looped 4/4 groove at 120 to 150 BPM: a kick on
every beat, an open hat on the off-beat, a clap on 2 and 4, a 16th bass or
acid line with accents and slides, and layers added or taken away in 8 and
16-bar phrases, with breakdowns (kick out), builds (risers, rolls, a filter
opening) and drops (the kick back on the downbeat). All of it fits four
chip voices if the kick and bass share one channel and take turns (that
also gives the pump that sidechaining gives), arpeggios stand in for pads,
a copy three rows late stands in for the delay, and noise does the hats,
claps and risers. Composers did this on the C64 and the Mega Drive. For
Skyfire: steps of 120, 128.6, 138.5, 150 and 163.6 BPM, 16-bar loops with
a two-bar breakdown and a two-bar build, and a three-note Skyfire cell
that runs as a 3-against-4 arpeggio.

## Findings

### 1. Techno building blocks

- Tempo: produced "for use in a continuous DJ set, with tempos being in
  the range from 120 to 150 beats per minute"; a "repetitive four on the
  floor beat"; an open hat "every second eighth note"; TR-808 and TR-909
  drums, the TB-303 bass; the work method is to "overdub successive layers
  of material while continuously looping a single measure" [1]. Confirmed
  (Wikipedia, consistent with [2]). Sub-style figures vary by source:
  minimal about 120 to 128, acid 125 to 140, trance 125 to 150, hard
  techno 140 to 160, hardcore 160 and up [2][3]. Likely (DJ and genre
  guides; no primary source).
- Detroit's first-wave producers were "inspired by science fiction and
  futurology", with Kraftwerk as a shared reference [1]. Likely. The
  space colour is part of techno's history, not a costume added to it.
- Hats and bass: closed hats on 16ths that skip the kick's step; a 16th
  bass that "leave[s] the first note of every beat as a rest to prevent
  it from clashing with the kick"; square or saw with a fast filter
  envelope [4][5]. Likely (Native Instruments and Attack Magazine guides).
- Acid: the 303 is one oscillator (saw or square) through a "24 dB/octave
  low-pass filter, which is manipulated by an envelope generator" [6].
  Roland: slides "tie two notes together seamlessly, altering the entire
  shape of the sequence"; an accent "can add a rhythmic pulse that pushes
  your bassline forward" [7]. An emulator's manual: an accent is "played
  louder with filter boost" [8]. Confirmed for the filter, likely for the
  rest. MusicRadar advises "a simple, repetitive pattern livened up with
  one or two flourishes" [9]. Likely.
- Sidechain pumping: "that pumping sound when the kick drum hits and
  everything else makes way" (Ableton, 2018) [10]. Confirmed (definition).
- Dotted-eighth delay: three 16ths (45 000 / BPM ms). Its repeats fall
  between eighth notes and turn them into a run of 16ths [11]. Likely
  (tutorials).
- Polymeter: a 3-step cell over a 16-step bar slips one step at a time
  ("quantized phasing") [12]. Likely. It realigns every 48 16ths, three
  bars (arithmetic).
- Phrasing: dance music is built "using phrases of 16 and 32 counts", and
  audible changes "typically occur every 32 counts" (8 bars) [13]; DJs
  align tracks on 16-bar phrases [14]. Likely.
- Builds, breakdowns, drops (Smith, MTO 2021) [15], confirmed (a
  peer-reviewed analysis):
  - Breakdowns have "low sonic energy and a thin musical texture", and
    "some or all drum parts are absent".
  - Removing the kick leaves "a noticeable feeling of absence".
  - A build's rise "usually lasts for about seven measures". It uses
    filter sweeps, "ascending pitch slides or noise sweeps", and snare
    rolls whose note values "become twice as fast in each new stage".
  - The drop is "the instantaneous moment when the beat comes back".
  - Example: a 16-bar breakdown split 8 + 8.

### 2. Chip and game precedents

- C64: Hubbard (E&MM, April 1986): "I never need more than three notes on
  any given beat". He switched patches on the fly, wrote vibrato in
  software, and started notes on white noise before switching waveform:
  a click attack [16]. Confirmed (primary interview).
- Arpeggios are the SID's "most evocative and enduring sonic
  fingerprint"; Galway is cited for pulse-width modulation; SID sounds now
  sit in sample libraries beside the 303, 808 and 909 [17]. Likely (The
  Conversation, 2017).
- Streets of Rage (Mega Drive, FM, 1991 to 1994): Koshiro brought the house
  and techno he heard in clubs into game music [18]. He sampled 909 and
  808 sounds, "made a lot of different percussion sounds with FM", and
  wanted the 303 squelch "with FM synthesis" (RBMA, 2014). Confirmed
  (primary). FM, not four simple voices: a model for intent, not for
  means.
- Wipeout (1995) put rave and techno on a futuristic racer: mostly CoLD
  SToRAGE, with licensed tracks in some regions [19]. Likely (BFI and
  Mixmag; regional details conflict).
- Rez (2001): "shooting gives you sounds; it's like a call and response",
  and "The magic that happened is quantization" (Mizuguchi, GDC 2016)
  [20]. Each kill adds to the track, and raising a layer level changes
  the music [21]. Confirmed (talk report) and likely (Wikipedia).
- Game Boy chip techno: nanoloop's step sequencer "relates to classic
  techno/house machines like 303 and 808" [22]. Likely.
- Chip tricks already in the repo's brief (`chiptune-composition.md`):
  echo by copying a line to another channel a few rows later and quieter;
  kicks as a fast falling pitch; hats as short high noise; snares as
  longer, lower noise; arpeggios as chords. Confirmed there.

### 3. Adaptive techno

- Vertical layering adds intensity without cutting the piece; horizontal
  resequencing switches at musical boundaries (Phillips, GDC 2021) [23].
  Likely.
- Eon Altar's design sped up the track at low health and low-passed the
  effects "letting the music punch through"; it was cut for engine
  limits [24]. Likely. A precedent for tempo as danger, nothing more.
- Tempo steps that keep the groove: the DJ's beatmatching range is the
  Technics pitch fader's ±8 percent [25], confirmed. Inference (no
  perception study found): steps of 7 to 8 percent read as a gear change,
  not a new song, and staying inside 120 to 165 BPM keeps the genre
  techno; below about 115 it drifts to electro or downtempo (unverified).

### 4. Phone speakers

- Sound On Sound (July 2026) [26], likely:
  - "Small speakers can't reproduce true sub-bass".
  - Lean "on the beater click of a kick drum".
  - "Saturation plug-ins can be an effective way to make bass instruments
    heard on mobile devices".
  - 500 Hz to 4 kHz "dominates our perception".
- Earlier brief (`skyfire-suspense-music.md`): microspeakers resonate at
  about 500 to 1 000 Hz, so a phone hears little under about 150 to 300 Hz.
  On a pulse, the duty sets the harmonics: 25 percent duty keeps the 2nd
  harmonic at -3 dB, while 50 percent has odd harmonics only.
- Chip mapping: the kick's first 1 or 2 frames high (above 300 Hz), or one
  frame of noise, as the click. The bass is a 25 percent pulse with a
  bright `soft` (its harmonics are the saturation). The acid line and the
  hats carry the phone band.

### 5. Originality

- A selection and arrangement of common elements can be protected; the
  elements alone (scales, arpeggios, short note groups, genre beats)
  cannot. Unconscious copying of a melody still counts. (Earlier brief,
  section 4; not legal advice.)
- Practice: fix the genre (beat, tempo, timbres, form) and own the
  pitch content. The pitches come from the game's jingle motif (E, B, A,
  B, D, E; `games/skyfire/src/music.rs:20`), and the rhythm from a 3-step
  polymeter, not from any remembered riff. Avoid low semitone seesaws
  (the review's film-cue drift) and avoid octave-bouncing basslines
  copied from a known record.

## For Skyfire

Repo constraints: `Instrument` has a fixed duty, `soft` (a one-pole
low-pass per note at a multiple of the pitch, no resonance), arpeggio,
vibrato, slide and `slide_floor` (`crates/sfx/src/music.rs:60-79`). Noise
is the long LFSR only (`crates/sfx/src/lib.rs:56`); its pitch sets its
brightness, so a noise note with a positive slide is a riser. Rows follow
`at_tempo`, so 30 frames a beat is `[7, 8, 7, 8]`: a faint 16th shuffle.
Stems with levels exist (`crates/sandbox-ui/src/music.rs:99`), but
Skyfire uses one.

**Tempo map** (BPM = 3600 / frames a beat; even 7 to 8 percent steps):

| Step | DANGER | Frames | BPM | 16-bar loop |
|---|---|---|---|---|
| 0 drift | 0 to 2 | 30 | 120 | 32.0 s |
| 1 lock-on | 3 to 5 | 28 | 128.6 | 29.9 s |
| 2 pursuit | 6 to 8 | 26 | 138.5 | 27.7 s |
| 3 burn | 9 to 10 | 24 | 150 | 25.6 s |
| 4 overdrive | 10, lap 3+ | 22 | 163.6 | 23.5 s |
| boss / top / final | | 24 / 22 / 20 | 150 / 163.6 / 180 | final 8 bars |
| title | | 30 | 120 | 8 bars |

The 120 BPM floor fixes the "silent" step 0: a beginner hears a groove.
The test report's D1 (the tempo is frozen from lap 3) needs
*game-designer*: let the cue ease by the ease itself, not by the clamped
danger. The breakdowns below give late laps motion even at one tempo.

**Voices and registers** (four at most):
- V1 kick + bass, one square channel (25 percent duty, `soft` 10 to 16).
  - Kick on every beat: struck near E4 (330 Hz) and falling about 6
    semitones a frame onto E1 (41 Hz) within 6 frames. The start is the
    click.
  - Bass on the off-16ths of each beat, E1 to E2 (41 to 82 Hz). The bass
    never overlaps the kick, so the mix pumps without a compressor.
  - Accents: a louder envelope plus a higher `soft`.
- V2 acid/arp, 12.5 or 25 percent pulse, E3 to E5 (165 to 660 Hz), 16ths.
  - Slides: a per-note `slide` with a `slide_floor` of +5, +7 or +12.
  - Filter: a stepped "sweep" via instruments with `soft` 3, 4, 6, 9, 14,
    then off, one per bar or per danger band.
- V3 space voice, triangle or 50 percent square, two roles.
  - Low danger: a pad, a 1-frame minor arpeggio (0, 3, 7, or 0, 7, 10)
    with slow vibrato, whole bars, 330 to 990 Hz.
  - Higher danger: the echo, V2 three rows late (a dotted eighth) at
    about 0.5 of its gain.
  - Sci-fi blips in breakdowns: 1 to 3-frame high notes (1 to 2 kHz)
    with fast slides.
- V4 noise.
  - Hats: an off-beat open hat (bright, 6 to 10 frames).
  - Clap on 2 and 4: darker, 4 to 6 frames, from step 1.
  - Kick click: one frame on the beat, free because the hats are
    off-beat.
  - Risers: 1 to 2 bars, the pitch sliding up.
  - Rolls: 8ths, then 16ths.

**Per band**:
- 0 drift: kick on 1 and 3, off-beat hat, a pad, and the motif once per
  2 bars on V2 (soft 3). The phone band comes from the hat, the pad and
  the click.
- 1 lock-on: four on the floor, off-beat bass, clap on 2 and 4; V2 runs
  the motif cell on 8ths.
- 2 pursuit: 16th acid line (the motif cell polymetric over 4/4), accents
  on the 3+3+2, the filter steps open across the 16 bars; V3 echoes.
- 3 burn: as 2 with the filter open, octave jumps, slides, 16th hats in
  the second half.
- 4 overdrive: the acid line an octave up, the clap on every beat in the
  build, longer risers.

**Loop and phrasing** (16 bars; row 0 of every bar strikes or rests in
every voice, so the bar lines stay silent and switches stay clean):
- bars 1 to 8: groove A;
- bars 9 to 12: groove B, with the motif varied and the filter stepping up;
- bars 13 and 14: breakdown, kick and bass out, pad and blips, a noise
  riser;
- bars 15 and 16: build, a snare roll from 8ths to 16ths and the filter
  open;
- bar 1 again is the drop.

Target a loudness range of 3 to 6 dB (v2 measured 0.5 to 1.4). A rise
that lands in bars 13 to 16 can wait for bar 1 of the next loop:
*game-rust-dev* to weigh a phrase-line switch against a bar-line one.

**Boss**: a tritone away (B flat), one step above the stage's current
step (at least 150 BPM). It opens on a two-bar breakdown (pedal, riser)
and then drops: the kick and bass at full weight, the bass floor at E1 under
a B flat kick, +1.5 dB over the stage's run. The final: 180 BPM, 16th
claps, the motif inverted on V2, a riser every 4 bars.

**Title**: 120 BPM, no kick. The pad, the motif stated whole and slowly
on V2, a hat from bar 5, and a riser into a one-bar kick tease in bar 8.

**Motif**: Skyfire's three-note cell from the jingle, root, fifth and
minor seventh (E, B, D), played as 16ths in a 3-step cycle against 4/4.
Its accents fall on new steps each bar and it restarts every 4 bars.
The boss plays it inverted; the title, whole and slow.

**Memory** (16 bars, f32): stage 3 057 600 samples, stage B 1 693 440,
boss 1 317 120, title 352 800, jingles 201 390: 6 622 350 in all. That is
over the 24 MiB budget (6 291 456) and the 4.5 M test cap. Options:
- stage B at 8 bars (5 775 630 in all, under the budget);
- i16 storage (halves it);
- lazy rendering.
*game-rust-dev* to decide.

**Engine features that matter most**, in order:
1. A duty or `soft` envelope per frame. PWM and a filter sweep within a
   note are the acid and space sound.
2. A glide to the next note (a true 303 slide).
3. The NES short-mode (metallic) noise for hats and blips.
4. Phrase-aligned switching.
5. Resonance (a peak at the cutoff); optional.

## Gaps

- No primary perception data on how big a tempo step listeners hear as a
  gear change; ±8 percent is a DJ hardware convention, not a threshold.
- Sub-style BPM figures come from DJ guides and disagree at the edges.
- The original TB-303 manual PDF could not be read (binary); slide and
  accent come from Roland's article and an emulator manual.
- No chip-era space shooter's composer interview found that describes a
  techno method in four voices; the C64 and FM sources are the nearest.
- Nothing here has been heard; settle the registers, the click and the
  phone band by ear and with `band_rms`.

## Sources

1. Wikipedia, Techno (read 2026-12-04): https://en.wikipedia.org/wiki/Techno
2. ZIPDJ, Techno BPM guide: https://zipdj.com/?p=35416 ; Berklee, Electronic music genres: https://www.berklee.edu/berklee-now/news/electronic-music-genres-a-guide-to-the-most-influential-styles
3. Red Bull, Electronic music genres explained: https://redbull.com/us-en/electronic-music-genres-explained
4. Native Instruments, How to make techno: https://blog.native-instruments.com/how-to-make-techno/
5. Attack Magazine, Beat dissected: progressive techno: https://www.attackmagazine.com/technique/beat-dissected/progressive-techno/
6. Wikipedia, Roland TB-303: https://en.wikipedia.org/wiki/Roland_TB-303
7. Roland Articles, Beyond Acid: https://articles.roland.com/beyond-acid-pushing-the-tb-303-into-new-sonic-territory/
8. Audiotool, Bassline manual: https://www.audiotool.com/help/manuals/plugins/synthesizer/bassline.html
9. MusicRadar, Producer's guide to the TB-303: https://www.musicradar.com/news/producers-guide-to-the-roland-tb-303-and-clones
10. D. Abravanel, Ableton, Sidechain Compression Part 1, 2018-03-27: https://www.ableton.com/en/blog/sidechain-compression-part-1/
11. cmuse, Dotted 8th delay calculator: https://www.cmuse.org/?p=71661
12. Polymeter docs, Concepts: https://polymeter.sourceforge.io/Help/Concepts/Polymeter.htm
13. R. Dejaegher, DJ TechTools, Why you must understand phrasing, 2014-11-16: https://djtechtools.com/2014/11/16/how-to-dj-101-why-you-must-understand-phrasing/
14. Wikipedia, Phrasing (DJ): https://en.wikipedia.org/wiki/Phrasing_(DJ)
15. J. W. Smith, "The Functions of Continuous Processes in Contemporary EDM", Music Theory Online 27.2, 2021: https://mtosmt.org/issues/mto.21.27.2/mto.21.27.2.smith.php
16. M. Vosburgh, "TechTalk: Living Off Video" (Rob Hubbard), Electronics & Music Maker, April 1986: https://www.muzines.co.uk/articles/techtalk-living-off-video/9284
17. J. Newman, "The sound of SID", The Conversation, 2017-03-24: https://theconversation.com/the-sound-of-sid-35-years-of-chiptunes-influence-on-electronic-music-74935
18. N. Dwyer, RBMA Daily, Yuzo Koshiro interview, 2014-09-25: https://daily.redbullmusicacademy.com/2014/09/yuzo-koshiro-interview ; Wikipedia, Music of the Streets of Rage series: https://en.wikipedia.org/wiki/Music_of_the_Streets_of_Rage_series
19. BFI, 30 years of Wipeout: https://www.bfi.org.uk/features/30-years-wipeout-futuristic-racing-game-that-caught-rave-musics-slipstream ; Mixmag: https://mixmag.net/feature/wipeout-first-rave-inspired-video-game-dance-music-soundtrack-designers-republic-psygnosis
20. S. Parkin, Game Developer, Oral history of Rez (GDC 2016), 2016-03-17: https://gamedeveloper.com/audio/oral-history-of-i-rez-i-recounts-a-marriage-of-game-and-music
21. Wikipedia, Rez: https://en.wikipedia.org/wiki/Rez_(video_game)
22. Synthtopia, nanoloop 2: https://synthtopia.com/?p=80571 ; nanoloop about: https://nanoloop.com/about.html
23. Game Developer, Phillips, Pure vertical layering (GDC 2021): https://www.gamedeveloper.com/blogs/pure-vertical-layering-for-game-music-composers-from-spyder-to-sackboy-gdc-2021-
24. M. Hollier, Game Developer, Eon Altar music system, 2015-12-29: https://www.gamedeveloper.com/audio/video-game-audio-under-the-hood-eon-altar-music-system-
25. Technics, SL-1200 heritage: https://www.technics.com/global/sl1200/heritage/
26. J. Sheriff, "Mixing For Mobile", Sound On Sound, July 2026: https://www.soundonsound.com/techniques/mixing-mobile
27. Repo: `plans/claude/research/chiptune-composition.md`, `plans/claude/research/skyfire-suspense-music.md`, `plans/claude/reviews/skyfire-music.md`, `plans/claude/skyfire-music-v2-test-report.md`, `crates/sfx/src/music.rs`, `games/skyfire/src/music.rs`
