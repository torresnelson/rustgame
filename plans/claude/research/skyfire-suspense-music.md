# Skyfire suspense music: minimal, bass-heavy, tempo that follows DANGER

Researched 2026-12-04 for a redesign of Skyfire's soundtrack. Interpretation:
the stage loops (and the boss) become sparse, low and tense, and their
tempo rises in steps with the DANGER meter (0 to 10), inside the current
engine's limits (square, triangle, noise; four voices; 22 050 Hz; songs
rendered once). Techniques are described generically; no existing melody.

**Answer**: Suspense with few notes comes from repetition and expectation:
a low ostinato or pedal, half-step and tritone motion, slow harmony, space,
and a steady pulse that speeds up; tension tracks loudness, onset rate,
tempo, pitch height and harmony. Classic games raised tempo in discrete
steps without changing pitch (Super Mario Bros.: one step of x1.25 to x1.5
by shorter note lengths; Space Invaders: 16 steps of the note interval).
Phone speakers barely reproduce anything below a few hundred hertz, so
"deep" must be two things at once: a low triangle fundamental for
headphones and a pulse-wave doubling whose harmonics carry the bass on
phones. In Skyfire a tempo change needs one engine addition: switching
between pre-rendered tempo variants on a bar line at the same bar.

## Findings

### 1. Tension with few notes

- Musical tension, measured continuously, follows loudness, tempo, onset
  frequency (notes per second), harmonic tension and melodic pitch height;
  Farbood's model weights trends over a moving window [1]. Confirmed
  (peer-reviewed). Design reading: raise tension by adding onsets and
  height before adding notes or voices.
- Halloween (1978) analysis: an asymmetric 5/4 pulse (accents 3+3+2+2), a
  held low tonic "to give us an impending doom", a melody that drops a half
  step, tritones and minor sixths for dissonance, a steady synth pulse, and
  silence at the peak [2]. Likely (Berklee Online, 2021).
- Jaws: a low two-note half-step ostinato standing for the unseen threat,
  sped up and slowed down with it [3]. Confirmed as to the idea (OUPblog
  2025; Williams' own words not found).
- Dunkirk: Nolan gave Zimmer a ticking pocket watch as the template pulse
  and built the score on a Shepard tone, "a continuing ascension of tone";
  Nolan asked for no emotional music, "all about suspense and tension" [4].
  Likely (CBC and secondary reports of the NYT interview). Chip analogue:
  a constant tick plus a slow chromatic climb over a held pedal.
- Asteroids (1979): the "boom-boom" background was meant as a heartbeat so
  the player's pulse would rise with it; it quickens as play goes on [5].
  Likely (designer quoted in secondary sources).
- Metroid (NES): Hip Tanaka wrote cues "that have a melody but don't sound
  like it" and kept a strong melody for the very end; the rest "so dark"
  [6]. Confirmed (lecture transcript). An 8-bit precedent for melody-less
  suspense.
- Alien: Isolation drove its music from threat, stealth and the alien's
  obstructed distance, so suspense rises as it nears [7]. Likely (article
  summary; full text 403).
- Low intervals: tones closer than a critical bandwidth sound rough; least
  consonance near a quarter of it; the bandwidth is nearly constant (about
  100 Hz) below 500 Hz [8][9]. Confirmed. So thirds and even fifths in the
  bass register are muddy: keep the low register to single notes or
  octaves; put the minor second up in the 200 to 600 Hz band, where it
  rubs on purpose.

### 2. Tempo that follows danger

- **Super Mario Bros. (1985), primary**: the hurry-up sets
  `NoteLengthTblAdder` to 8, which moves every song to the next row of
  `MusicLengthLookupTbl`; the adder persists when the area music reloads
  [10]. Ground and underground note lengths go 54/36/18/9 to 36/24/12/6
  frames (x1.5 tempo), water x4/3, castle x5/4. One step, integer frame
  counts, pitch unchanged, the seam hidden by a fanfare. Confirmed (read in
  the disassembly).
- **Space Invaders (1978), primary**: a 16-entry table maps aliens left
  (50, 43, 36 ... 1) to the delay between bass notes, 52 down to 5
  interrupts; the first value "is almost in sync" with the 55 aliens moving
  one per interrupt [11]. Confirmed. If that interrupt runs once per frame
  (likely), the march goes from about 69 to 720 notes a minute, a 10x
  range, changing per note, not per bar. It was a sound effect, not a
  groove; a groove cannot stretch that far.
- NES Tetris: speed changes restart the music [12] (confirmed); the stack
  height that triggers it is community lore only (unverified).
- Mario Kart World's final lap is reported faster and a semitone higher
  [13]: tempo with pitch change. Unverified (fan wiki).
- Adaptive scoring practice: vertical layering adds intensity without
  cutting the piece; horizontal resequencing switches segments at musical
  boundaries [14]. Likely (GDC 2021 talk summaries).
- Pitfalls, from the above: (a) changing tempo mid-bar breaks the groove
  (SMB hides it under a fanfare, Tetris restarts); (b) varispeed playback
  shifts pitch: +12.5 % is +2.0 semitones, so each step would retune the
  song; (c) fatigue: a loop played faster is heard more often per minute;
  Tanaka alternated melody with drums-and-bass-only parts to avoid it [6].

### 3. Deep bass within chip limits

- Real 8-bit output was not deep: the NES has a first-order 90 Hz
  high-pass after its DACs (Famicom 37 Hz) [15]. Confirmed. By the filter
  formula a 41 Hz note loses about 7.7 dB, an 82 Hz one about 3.4 dB.
  Deeper than the NES is a choice, not authenticity.
- Spectra (Fourier, exact): a pulse of duty d has harmonic n at
  |sin(pi n d)|/n. 50 % duty: odd harmonics only. 25 %: harmonics 2, 3, 5,
  6, 7 at -3, -9.5, -14, -12.6, -17 dB against its own fundamental,
  every 4th missing. The triangle has odd harmonics at 1/n^2:
  the 3rd at -19 dB, the 5th at -28 dB, so a low triangle is almost a sine.
- Plausible timbres: the Game Boy wave channel plays 32 user 4-bit
  samples, so a stepped near-sine is period-correct; the C64 SID had a
  low-pass filter, so a filtered pulse bass is too [16]. Confirmed.
- Phone speakers: microspeaker free-air resonance is typically 500 to
  700 Hz, a cellphone example 1000 Hz [17]; a tablet design work extended
  response "from 630 to 300 Hz" [18]. Confirmed (trade article; journal).
  Below resonance output falls steeply (rate not given there). Anything
  under about 150 Hz is effectively gone; 200 to 300 Hz is weak.
- Missing fundamental: harmonics of a low tone make the brain hear its
  pitch; virtual-bass processors generate them with a nonlinear stage
  [19][20]. Confirmed. Sound On Sound (July 2026): add harmonics with
  distortion, lean on the kick's click, beware that low energy "eat[s] up
  the headroom", check in mono [21]. Likely.

### 4. Mixing under effects

- Ducking is side-chained volume; Baldur's Gate 3 replaced broad volume
  ducking (too "EDM-like") with frequency-based side-chaining [22].
  Likely (search summary; page 403).
- Contra kept the triangle bass under effects and let effects take pulse
  and noise [23]. Confirmed (from the earlier brief).
- Skyfire's effects (`games/skyfire/src/sounds.rs:28-128`): `shot` sweeps
  1800 to 900 Hz; `bomb`, `bossdown` and `playerhit` are noise sweeps
  falling to 50 to 300 Hz plus a square falling 400 to 60 Hz. So the
  frequent effect sits above 900 Hz, the rare big ones in the bass.

## For Skyfire

Repo facts: tempos today are title 8 frames per row (112.5 BPM), stage A
and B 6 (150), boss 5 (180) (`games/skyfire/src/music.rs:319,418,517,621`);
`MUSIC_LEVELS` maps peak danger 0, 4, 7 to levels 1 to 3
(`games/skyfire/src/game/cues.rs:42`). `Music::want` changes level on a bar
line, but a different song cross-fades at once and starts from its top
(`crates/sandbox-ui/src/music.rs:227-275`). Budget: 24 x 2^20 bytes =
6 291 456 samples; today 4 905 390, of which stage A and B are 3 386 880
(`games/skyfire/src/music/tests.rs:395`).

**Engine (needed for tempo)**: a tempo family: tracks `stage@10` ...
`stage@6` of equal bar count; a switch inside the family waits for the
bar line and enters the new track at the same bar index. Pitch is
untouched and the groove holds. Rejected: varispeed via
`PlaybackSettings::speed` (bevy_audio 0.20.1 has it) or `playbackRate`:
it retunes by 2 semitones per step. A live sequencer would give
continuous tempo but needs streaming audio on both platforms.

**Tempo (4 rows per beat, BPM = 900 / frames per row)**: five steps,
each 11 to 17 %, enough to notice, small enough to keep the groove.

| DANGER | Frames per row | BPM | Bar |
|---|---|---|---|
| 0 to 1 | 10 | 90 | 2.67 s |
| 2 to 3 | 9 | 100 | 2.40 s |
| 4 to 5 | 8 | 112.5 | 2.13 s |
| 6 to 7 | 7 | 128.6 | 1.87 s |
| 8 to 10 | 6 | 150 | 1.60 s |
| boss, rage | 6 then 5 | 150 then 180 | |

Use the current danger (not only the peak) with a hold of a few bars
before stepping down, so the easing after a lost ship is heard. From lap
2 start at 8 (112.5). Overall range x1.67, between SMB's single x1.5 and
Space Invaders' 10x.

**Memory**: an 8-bar loop is 47 040 x frames-per-row samples per stem;
five tempos make 1 881 600 per stem. Replacing stage A and B frees room
for two stems at five tempos (3 763 200, total 5 281 710, under budget)
or three stems at four tempos (10, 8, 7, 6). Three stems at five tempos
do not fit.

**Voice roles and register**:
- Triangle: the floor. Pedal on the root, E1 (41 Hz) to E2 (82 Hz), long
  notes, plus the heartbeat kick (`KICK_DROP`, pitch-dropped triangle).
  Felt on headphones and desktop, silent on phones.
- Pulse 2 at 25 % (or 12.5 %) duty: the same bass line an octave up, E2 to
  E3 (82 to 165 Hz), at about half the triangle's gain. Its harmonics at
  165 to 1300 Hz are the bass a phone plays. The chip form of
  "saturation".
- Pulse 1: the tension voice, 200 to 600 Hz: a half-step pair, a tritone,
  a slow chromatic climb over the pedal; often silent. Stays under
  `shot` (900 Hz and up).
- Noise: sparse: the kick's click, a closed hat only from the middle band.
- Mode: E phrygian (the flat second) and the tritone; harmony changes
  every 2 to 4 bars at most.

**Arrangement per band** (each adds onsets, not chords):
- 0 to 1: pedal, a two-beat heartbeat (two kicks close together) once per
  bar, one tension note every two bars; rests most of the time.
- 2 to 3: heartbeat every two beats; the octave pulse doubles the pedal.
- 4 to 5: bass ostinato root and flat second in eighths; off-beat hats.
- 6 to 7: the tension voice climbs by half steps over the held pedal,
  resetting every 4 bars; snare on beat 4.
- 8 to 10: sixteenth pulse bass, tritone on top, kick every beat.
- Boss: the 8 to 10 band in a new key centre; rage jumps to 180 BPM on the
  bar.

**Mix**: keep `PEAK` 0.35; the triangle's peak is its level, so the
weight costs headroom: drop the old held chords to pay for it. Duck the
bass stem (not only the whole mix) under `bomb`, `playerhit`, `bossdown`,
which live in its band; never duck for `shot`. Listen on a phone in mono
at each band.

## Gaps

- No measured phone frequency curves with numbers (Audiokinetic and
  GSMArena pages 403 or empty): the 150 to 300 Hz "effectively gone"
  line is inferred from resonance data. Settle by playing a 40 to 400 Hz
  sweep on two phones.
- The Space Invaders interrupt rate (60 vs 120 Hz) not checked.
- Tempo-change perceptibility thresholds and fatigue limits: no source.
- Equal-loudness (ISO 226) effect on bass levels: from memory, not
  fetched.
- Williams' and Zimmer's own words come through press reports.

## Sources

1. Farbood, "A Parametric, Temporal Model of Musical Tension", Music Perception 2012: https://bpb-us-e1.wpmucdn.com/wp.nyu.edu/dist/f/11865/files/2020/08/Farbood_2012_Musical_Tension.pdf ; Farbood and Upham 2013: https://www.frontiersin.org/journals/psychology/articles/10.3389/fpsyg.2013.00998/full
2. M. Darling, Berklee Online, "Halloween Theme: What Makes the Music so Scary?", 2021-10-30: https://online.berklee.edu/takenote/the-halloween-theme-what-makes-the-music-so-scary/
3. T. Greiving, OUPblog, 2025-08-26: https://blog.oup.com/2025/08/john-williams-and-the-two-notes-that-changed-cinema/
4. CBC q, Zimmer on Dunkirk: https://www.cbc.ca/radio/q/blog/hans-zimmer-explains-the-audio-trickery-that-made-dunkirk-audiences-nauseous-1.4311684 ; Business Insider, Nolan: https://www.businessinsider.in/christopher-nolan-explains-the-audio-illusion-that-created-the-unique-music-in-dunkirk/amp_articleshow/59742153.cms
5. Wikipedia, Asteroids: https://en.wikipedia.org/wiki/Asteroids_(video_game) ; Giant Bomb: https://www.giantbomb.com/games/3030-1034/
6. Red Bull Music Academy, Hip Tanaka lecture, 2014: https://www.redbullmusicacademy.com/lectures/hip-tanaka
7. AudioTechnology, "Listen or Die": https://audiotechnology.audiotechnology.com/features/listen-or-die
8. Plomp and Levelt, "Tonal consonance and critical bandwidth", JASA 38, 1965: https://www.mpi.nl/publications/item66382/tonal-consonance-and-critical-bandwidth
9. SFU Handbook for Acoustic Ecology, Consonance: https://www.sfu.ca/sonic-studio-webdav/handbook/Consonance.html ; Plomp 1962: https://pure.mpg.de/pubman/item/item_66223_4/component/file_102829/Plomp_Musical_1962.pdf
10. Super Mario Bros. disassembly (doppelganger): https://gist.github.com/1wErt3r/4048722 (lines 15629-15634, 15921, 16002-16014, 16316-16322)
11. Computer Archeology, Space Invaders code ($1775, $1A11, $1A21): https://www.computerarcheology.com/Arcade/SpaceInvaders/Code.html
12. NES Tetris mechanics explained: https://negative-seven.github.io/tetris_explained
13. Super Mario Wiki, Mario Kart World soundtrack: https://www.mariowiki.com/PipeProject:Music/Mario_Kart_World_soundtrack
14. W. Phillips, GDC 2021 summaries: https://www.gamedeveloper.com/game-platforms/pure-vertical-layering-for-game-music-composers-from-spyder-to-sackboy-gdc-2021-
15. NESdev wiki, APU Mixer: https://www.nesdev.org/wiki/APU_Mixer
16. Pan Docs, Audio Registers: https://gbdev.io/pandocs/Audio_Registers.html ; C64-Wiki, SID: https://www.c64-wiki.com/wiki/SID
17. Tatarunis and Klasco, "Microspeakers Anatomy", audioXpress 2019 (Voice Coil 2010): https://www.audioxpress.com/article/microspeakers-anatomy-how-to-design-audio-systems-with-very-small-drivers
18. Chang and Wang, "Bass extension of microspeaker system on mobile device", Journal of Mechanics 35(4), 2019: https://www.cambridge.org/core/journals/journal-of-mechanics/article/bass-extension-of-microspeaker-system-on-mobile-device/2F765A1986D3D93F3D8A365ACC4C8A7A
19. NTU Virtual Bass System: https://www3.ntu.edu.sg/home/ewsgan/VBS.html
20. Wikipedia, Missing fundamental: https://en.wikipedia.org/wiki/Missing_fundamental
21. J. Sheriff, "Mixing For Mobile", Sound On Sound, July 2026: https://www.soundonsound.com/techniques/mixing-mobile
22. Audiokinetic, "Baldur's Gate 3: Rolling for Audio Alchemy": https://www.audiokinetic.com/en/blog/baldurs-gate-3-rolling-for-audio-alchemy
23. `plans/claude/research/chiptune-composition.md` (Contra sound documentation)
