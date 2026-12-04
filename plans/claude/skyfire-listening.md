# Skyfire music: listening sheet (v2, minimal and deep)

Nobody has heard this music yet. The composer cannot listen: every claim
below comes from the song data, the tests and the measurements
(`print_the_mix`, `sfx::band_rms`, `sfx::loudness_range`), not from
ears. This sheet says what to listen for in each file and which named
constant to change for each likely complaint. The plan and its targets:
`plans/claude/skyfire-music-v2.md`; the cue sheet: `plans/claude/skyfire.md`
under `## Music`.

## The files

Written by the ignored test `write_the_music` into the session
scratchpad:

    /tmp/claude-1001/-home-nelson-repos-personal-rustgame/8c77066b-9d96-4ec5-9f7e-dc64adeac082/scratchpad/wavs/

That folder may be cleared; to write them again anywhere:

    SKYFIRE_MUSIC_WAVS=/some/dir nix-shell --run "cargo test -p skyfire --release write_the_music -- --ignored --nocapture"

16-bit mono WAV at 22 050 Hz. Every loop variant comes alone and as
`-twice` (played back to back, to hear the seam). Listen on headphones
for the depth and on a phone speaker for the presence: the sub sits at
41 to 62 Hz (E1 to B1), which a phone cannot play; the phone should
still hear the line through the sub's upper harmonics and the presence
an octave up.

## What to listen for

| File | Listen for |
|---|---|
| `stage-step0.wav` | Pulse, 100 BPM: a slow lub-dub that turns into a low drone, and a lone note every other bar (F, E, B flat, F). Suspense or just empty? On a phone, is anything heard between the notes? |
| `stage-step1.wav` | Stalk, 112.5: the heartbeat twice a bar, the drone doubled an octave up, the E-F rub every bar. Does the half step feel like a threat rather than a mistake? |
| `stage-step2.wav` | Hunt, 128.6: the first moving bass (E, F, E; E, F, G), a high note creeping up a half step a bar. Is the climb heard as rising? |
| `stage-step3.wav` | Run, 150: a kick on every beat, tritone stabs, snare on 2 and 4, a rumble through the last bar that stops one beat before the loop. Driving, or does the bass blur into one boom? |
| `stage-step4.wav` | Overdrive, 163.6: the run faster, louder and brighter. A push, not a jolt? |
| `stage-climb.wav` | Two bars at each step 0 to 4, switched on bar lines as the engine does: does each step read as "more danger" (faster and a little fuller), and is any switch a click, a bump or a stumble in the beat? |
| `stage-loss.wav` | Four bars of hunt, four of stalk (a lost ship), four of hunt: is the drop heard as "breathe", and the return as the threat coming back? |
| `stage2-step2.wav` to `-step4.wav`, `stage2-climb.wav` | Stage B, F sharp phrygian, the ostinato grouped 3+3+2: does lap 2 sound like the screw turned, not a replay of stage A? |
| `boss-step3.wav`, `boss-step4.wav` | The fight, a tritone away in B flat: a kick on every beat, a sixteenth presence pulse, stabs ending on the tritone E. Heavier than the stage's run? |
| `boss-step5.wav`, `boss-rage.wav` | The final at 180: a held note climbing a half step a bar, sixteenth hats, a snare roll. Is the rage switch (four bars at 150, four at 163.6, eight at 180) exciting? |
| `title.wav` | 75 BPM, calm and dark: the pedal, a ping every two bars, a far heartbeat and a rumble leading back in. Alive enough for a menu? |
| every `-twice.wav` | The seam in the middle: no click, gap or hiccup in the beat (the tests find silence at every bar line, which is necessary but not proof). |
| `clear.wav`, `over.wav`, `best.wav`, `victory.wav` | Unchanged from round three. Does `best` (G major, bright) jar when it plays over a dark loop mid-stage? |

## The numbers (`print_the_mix`)

| Variant | BPM | RMS | Peak | Notes/s | Under 120 Hz dB | Phone dBFS | Phone vs RMS dB | Range dB |
|---|---|---|---|---|---|---|---|---|
| `stage@0` | 100.0 | 0.105 | 0.172 | 1.09 | -0.8 | -33.5 | -13.8 | 0.6 |
| `stage@1` | 112.5 | 0.115 | 0.231 | 3.28 | -0.9 | -31.5 | -12.8 | 0.7 |
| `stage@2` | 128.6 | 0.124 | 0.271 | 8.17 | -1.0 | -30.0 | -11.9 | 1.1 |
| `stage@3` | 150.0 | 0.138 | 0.309 | 13.52 | -1.5 | -28.8 | -11.5 | 0.8 |
| `stage@4` | 163.6 | 0.149 | 0.324 | 16.79 | -1.6 | -27.5 | -10.9 | 0.7 |
| `stage2@2` | 128.6 | 0.122 | 0.271 | 6.36 | -1.2 | -30.6 | -12.4 | 1.4 |
| `stage2@3` | 150.0 | 0.136 | 0.274 | 11.80 | -1.5 | -28.8 | -11.5 | 1.4 |
| `stage2@4` | 163.6 | 0.146 | 0.294 | 14.91 | -1.7 | -27.6 | -10.9 | 1.0 |
| `boss@3` | 150.0 | 0.132 | 0.315 | 13.91 | -2.0 | -27.1 | -9.5 | 0.5 |
| `boss@4` | 163.6 | 0.134 | 0.317 | 15.17 | -2.2 | -26.9 | -9.4 | 0.6 |
| `boss@5` | 180.0 | 0.152 | 0.304 | 19.12 | -2.3 | -25.6 | -9.2 | 0.5 |
| `title` | 75.0 | 0.120 | 0.255 | 0.78 | -0.6 | -33.2 | -14.8 | 5.9 |

Round three's stage for comparison: level 1 RMS 0.063 and phone band
-28.0 dBFS, with only -4.5 dB of its energy under 120 Hz; level 3 RMS
0.097 and 21.2 notes a second. So v2's steps measure 4.4 to 7.5 dB over
round three's level 1 (almost all of it under 120 Hz, which a phone
does not play and headphones do: check it is not too heavy against the
effects there); its calmest step reaches a phone 5.5 dB less than round
three's calmest level, its top step as much; the run plays 36 percent
fewer notes than round three's top level.

## Likely complaints and the knob for each

All constants are in `games/skyfire/src/music.rs` unless named
otherwise. The tests hold every target of the plan (each step louder by
0.5 to 2.5 dB, the phone band rising, at least half the energy under
120 Hz, the phone band within 15 dB of the whole, peaks under `PEAK`
0.35, gains summing under it) and will say which a change breaks.

| Complaint | Change |
|---|---|
| Bass too boomy on headphones or a laptop | the sub gain (first of each tuple in `STAGE_GAINS`, `STAGE_B_GAINS`, `BOSS_GAINS`, `FINAL_GAINS`, `TITLE_GAINS`); lower all steps by the same factor to keep the climb |
| Bass inaudible on a phone | `SUB_SOFT` (8 to 12 by step; higher is brighter), `BOSS_SOFT` (16), `TITLE_SOFT` (14); or the presence gain (second of each tuple, 0.04 to 0.05; the plan's fallback is 0.06) |
| Bass too buzzy (sounds like a square, not a sub) | the same `*_SOFT` constants, down (4 is the roundest) |
| Heartbeat kick too clicky or too soft | `heart`'s envelope and slide (-2 semitones a frame, 12 frames); the boss's `kick` falls faster (-3, 8 frames) |
| Step 0 too empty or too quiet | `STAGE_GAINS[0]`; the tension's `TOLL` envelope (settles at 0.56) |
| A step change too abrupt or too small | the gains of that row of `STAGE_GAINS`; the tempo itself is `TEMPO_FRAMES` (shared with the cues, change both) |
| Tension voice too shrill | the third gain of each tuple (0.07 to 0.09); `PING` and `STAB` envelopes |
| Hats or snare too loud | the fourth gain of each tuple (0.04 to 0.06) |
| A loop too short (fatigue at the fast steps) | the plan's fallback: 16-bar loops for steps 3 and 4 (about +541 000 samples) |
| Music too loud against the effects overall | every gain by the same factor, or the master `Music::volume` |
| Ducking too deep or too shallow | `DUCK_GAIN` (0.5) in `crates/sandbox-ui/src/music.rs`; how long: `DUCK_SECONDS` (0.4); which effects: `DUCK_UNDER` |

## Still open (the user's ear test)

- Depth on headphones and presence on a phone speaker, at every step.
- Whether each step is a push rather than a jolt, in play, with the
  tempo following the danger (needs workstreams F and R merged).
- Clicks at tempo switches (the bar lines measure silent; the engine's
  5 ms cross-fade covers the rest).
- Fatigue: an 8-bar loop at 163.6 BPM comes round every 11.7 s.
- Whether the material sounds original and fits the game.
