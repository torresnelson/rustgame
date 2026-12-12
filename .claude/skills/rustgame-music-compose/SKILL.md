---
name: rustgame-music-compose
description: Compose original 8-bit soundtracks for rustgame games in the style of 1980s and 1990s chip music - a cue sheet per game state (title, stage, boss, hurry-up, wave clear, game over, new best), channel roles (pulse lead, pulse harmony or echo, triangle bass, noise drums), arpeggios, duty changes, vibrato, slides, volume envelopes, echo, noise drums, tempo in 60 Hz frames, seamless loops, adaptive tempo and layers, mood by mode and tempo, mixing under sound effects, and the originality rule - written as song data for the repo's music engine. Use whenever the user wants music, a soundtrack, a theme, a jingle, a fanfare, a loop, background music or a tune for a game, wants music to change with the action, or says the music is boring, too loud, repetitive or does not fit in rustgame.
---

# Composing chip music for rustgame

Every rustgame sound is synthesised in code, so a soundtrack is song
data: notes on a grid for a few voices, rendered by the music engine
(`rustgame-music-engine`). Write music that fits the game the way the
best 1980s and 1990s composers did: short loops that match the rhythm of
play, distinct cues for each state, and clear room for the effects.

**House style: uplifting steampunk.** Every rustgame soundtrack is
played by the steam band (`sfx::music::compose::steam`, section 9): a
brass band in a clockwork workshop, major and mixolydian, bright and
forward-moving, with steam whistles, ticking clocks and turning gears.
Each game keeps its own key, tempo, motif and fiction inside that
style, and every line is original (section 7).

Sources and confidence for the facts below are in
`plans/claude/research/chiptune-composition.md`; hardware details are in
`references/chips.md`.

## 1. Cue sheet first

Before writing notes, list the cues the game needs. Typical set:

| Cue | Kind | Length | Notes |
|---|---|---|---|
| Title | loop | 8 to 16 bars | The game's identity; the main motif in full |
| Stage | loop | 16 to 32 bars | Under play; matches the speed of play; leaves room for effects |
| Danger or boss | loop | 8 to 16 bars | Minor, faster, more drums |
| Hurry-up | loop | same as stage | The stage loop, faster (a second render) |
| Wave clear | jingle | 1 to 3 s | Rising, major, ends on the tonic, no loop |
| Extra life or new best | jingle | about 1 s | Bright arpeggio up |
| Game over | jingle | 2 to 4 s | Falling, minor or plain, ends quietly |

Read the game's design doc and README; play the game in your head (or
watch screenshots) and set the stage tempo to the rhythm of its play.
Fewer cues done well beat many thin ones: a small game may need only a
title loop, a stage loop and two jingles.

## 2. Channel roles

Write for four voices, one note at a time each, like the classic chips:

1. **Lead** (square, duty 25 or 12.5 percent): the melody.
2. **Harmony or echo** (square, duty 50 percent, quieter): a counter
   line, chord arpeggios, or the lead delayed a few rows at lower
   volume.
3. **Bass** (triangle): roots and fifths, octave jumps for drive; a
   fast falling triangle note doubles as the kick.
4. **Drums** (noise): hi-hat short and high, snare longer and lower.

Effects in rustgame play over the music. Leave space: keep the music
around half the loudness of effects, and keep the lead out of the range
of the game's most frequent effect. The engine can duck lead and drums
during an effect and keep the bass, as classic games did when an effect
took a channel.

## 3. Techniques

- **Arpeggio chords**: cycle root, +3 or +4, +7 semitones every frame
  (minor 0-3-7, major 0-4-7) on one voice to imply a chord.
- **Duty for timbre**: 12.5 percent thin and nasal, 25 percent bright,
  50 percent hollow and round; change duty between sections for colour.
- **Vibrato**: a small pitch wobble on long lead notes, starting after
  a short delay.
- **Slides and portamento**: glide into accented notes; slide down for
  falls and game over.
- **Volume envelopes are the instrument**: a fast attack and decay
  reads as plucked, a sustained level as an organ; a first frame an
  octave up adds a click.
- **Echo**: the lead copied to the harmony voice 2 to 3 rows later at
  about half volume.
- **Fatigue control**: alternate sections with melody and sections of
  only drums and bass; vary the last bar before the loop.

## 4. Time, tempo and form

- Time is counted in 60 Hz frames: BPM = 3600 / (frames per row x rows
  per beat). With 4 rows per beat: 6 frames = 150 BPM, 8 = 112.5,
  10 = 90, 5 = 180.
- Use a whole number of samples per row so loops never drift (the
  engine enforces it).
- Bars of 4 beats, 16 rows per bar by default.
- Form: an optional intro, then the loop body (A, A', B, A or similar),
  ending so the last bar leads back into the first. The loop seam must
  not cut a note: end held notes before the seam or make them continue
  across it on purpose.
- Pitch: f = 440 x 2^((n - 69) / 12), with n the MIDI note number.

## 5. Mood

Mode is the strongest cue, then tempo; they add up:

- Major and fast: cheerful, heroic (title, wave clear).
- Minor and fast: tense, urgent (boss, danger, hurry-up).
- Minor and slow: sad, eerie (game over, night levels).
- Major and slow: calm, warm (menus, puzzle games).
- Modes for colour: dorian for adventurous, mixolydian for upbeat rock,
  phrygian for menace.

Match the game's fiction: a night garden, a moon colony and a sports
arena should not share a sound.

## 6. Adaptive music

- **Tempo up with danger**: render the stage loop again faster for a
  hurry-up, or step the tempo with the wave.
- **Layers**: drop or add the drums or harmony voice as intensity
  changes (separate renders per layer set).
- **Event switches**: a jingle interrupts, then the loop restarts.
- Keep adaptive changes on bar lines so they feel musical.

## 7. Originality (hard rule)

The chip style, its techniques and common building blocks (scales,
arpeggios, ordinary chord progressions, standard drum patterns) are
free to use. Specific melodies are not.

- Write every melody from scratch; never transcribe, hum back or
  "adapt" a theme you remember from an existing game or song, even
  partly or in another key.
- If a line sounds familiar, change its rhythm and contour until it
  does not.
- Name songs after our own games, never after existing titles.

## 8. Write it with the kit

Song data goes in `games/<name>/src/music.rs`, written with
`sfx::music::compose` (`plans/claude/collection-kit.md`, section 2.5;
decision 3: title, stage, hurry and three or four jingles for an action
game, within 8 MiB of samples). `compose::demo` is a complete sheet to
copy the shape of (`title`, `stage`, `jingles`, `sheet`).

- **Text bars**: `rows(&bars(&[..]))`, `n(4, bar)` repeats a bar,
  `cat(vec![..])` joins sections, `up(bar, octaves)` transposes,
  `line(text)` for a jingle's free-length line, `rest()` a silent bar,
  `delayed(&rows, 3)` the lead three rows late for the echo. A bar is
  `BAR` (16) rows, four a beat: `E5`, `F#4:1` (instrument 1), `.` hold,
  `-` stop. Drum letters: `k` kick, `s` snare, `h` hat, `o` open hat,
  `c` crash, and the steam percussion `t` tick, `w` tock, `x` hiss,
  `p` a piston's chuff.
- **The band**: `Band::lead(rows)` (25 % pulse with vibrato; `:1`
  pluck, `:2` fading), `Band::echo` (12.5 % pulse, quieter), `Band::bass`
  (triangle), `Band::drums` (noise kit), each a `Part` with the house
  gain; `.on_stem(n)` puts a part on a layer stem. The band's gains sum
  to `compose::PEAK` (0.35), the music's ceiling, leaving the effects
  their headroom (effects peak 0.1 to 0.45).
- **Songs**: `loop_song(frames_per_beat, parts)` (every part the same
  whole number of bars; BPM = 3600 / frames a beat: 24 is 150, 30 is
  120) and `jingle(frames_per_beat, parts)` (stops after its longest
  part and adds `JINGLE_TAIL_SECONDS` of silence; end the last note on
  a fading instrument). `.swung(2.0 / 3.0)` on a song swings its
  eighths (0.5 straight, 0.6 a lilt, 2/3 the triplet shuffle); the
  hurry (`at_tempo`) keeps the swing.
- **The sheet**: `cue_sheet(title, stage, hurry_tempo, jingles)` gives
  `CueSongs`; `hurry_tempo` is frames a beat, faster than the stage's,
  played at tempo label `HURRY_TEMPO` (1). `sheet.samples()` is the
  memory it will hold. The game's `tracks()` is
  `sandbox_ui::music::cues::tracks(&sheet)`; the wiring is in
  `rustgame-music-engine`, section 3.

Then check and listen:
- in `game/tests/kit.rs`: `music::kit::check_sheet` (cues present,
  jingles at most 3 s and ending in silence, the over jingle fitting
  the game's wait), `check_loops` (peak at most 0.35, clean seams),
  `check_repeat`, `check_mix` (the game's hit and main effect over every
  loop) and `check_memory(&tracks, MUSIC_BUDGET)`;
- `flock <main checkout>/target/.round4-build.lock
  .claude/skills/rustgame-critique-evidence/scripts/evidence.sh <name>`
  writes every track as WAV (each loop also twice, for the seam) and
  the mix table in the summary. Shares there are in dB of the whole:
  a phone share near 0 dB is good; an under-120 Hz share above about
  -26 dB (5 %) is bass a phone cannot play. `evidence.sh kit` gives the
  demo sheet's numbers to compare with.

Add a `## Music` section to the game's design doc with the cue sheet,
tempo, key and mode, and the motif described in words. Listen to the
WAVs on the desktop (a human check: you cannot hear them), adjust, and
run `rustgame-checks`.

## 9. The steam band

`sfx::music::compose::steam` holds the house instruments; use them, do
not copy them into a game. A game's own sound (Swarm's buzzing wings)
goes after a kit voice's instruments with `Part::with(&[..])`.

| Voice | Builder | `:0` | `:1` | `:2` | `:3` | `:4` | `:5` | `:6` | `:7` | `:8` | `:9` | `:10` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| lead | `Steam::lead(steam::BRASSES, rows)` | horn | tongued | fading | slurred | whistle | | | | | | |
| echo | `Steam::works(rows)` | (the band's echo five) | | | | | box | major stab | minor stab | seventh stab | whistle | gear |
| bass | `Steam::tuba(rows)` | (the band's bass three) | | | tuba | | | | | | | |
| drums | `Band::drums(rows)` | `k` | `s` | `h` | `o` | `c` | `t` | `w` | `x` | `p` | | |

- **Horns**: `CORNETS` (a plain 25 % pulse, no bell: sits back),
  `BRASSES` (the valve horn: a bell low-pass opening with the pitch,
  rounder) and `TRUMPETS` (a brighter bell and a louder attack: a
  herald). Every horn scoops up from a tone below (`SCOOP`, an
  `Instrument::bend`, a pitch envelope whose last value holds). `:1`
  tongued for repeated notes and runs, `:2` fading for phrase and
  jingle ends, `:3` a valve slide from the note before (glide 4
  frames). `steam::horns(horn, fading(horn))` makes a set for your own
  horn (Rocks: the cornet on a 12.5 % pulse).
- **Steam**: the `WHISTLE` slides up a fourth from the written note:
  write it a fourth under where it lands, at the ends of phrases; `x`
  a hiss at the end of a section, `p` chuffs on off-beats for an engine.
- **Clockwork**: `t` and `w` tick-tock in eighths under a title or a
  quiet section; `tines(low, mid, top)` a music-box bar; `gears(a, b,
  c)` a three-row figure turning against the beat for a middle section.
- **Oom-pah**: `oom(root, fifth)` and `walk(root, fifth, a, b)` on the
  tuba, `pah("G4:6")` stabs on two and four.
- **Swing**: a waltzing or strolling title can swing (`.swung(..)`);
  keep stages straight unless the game's rhythm swings.
- Keep the bass in octave 3 and the lead between about G4 and C6: the
  loops must stay under -14 dB below 120 Hz (the songs test), and the
  lead out of the range of the game's most frequent effect.

