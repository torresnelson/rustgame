# Skyfire music (v2): review

**Verdict**: It does what the brief asks, and it is cleverly built: a
heartbeat that turns into a drone, half steps and tritones over a low
pedal, and a tempo that climbs with the red sky. It is not yet a
soundtrack you would hum. On a phone the first minutes are close to
silent, the loops have no tune of their own, and the fast loops go
round every 12 seconds for the long runs that matter most.
**Score**: 6/10 for the music, provisional (nobody has heard it; see
the last section).

## What it gets right

- **The brief is met, point by point, on the data.** Minimal: two
  voices at step 0, never more than four, 1.1 notes a second at the
  calmest step and 13.5 at the run (round three's top level played
  21.2). Bass: in my spectra of the renders, every stage loop has its
  loudest band under 60 Hz (-1.5 to -3.9 dB of the total). The
  spectral centroid sits at 90 to 150 Hz, so this is genuinely deep
  music. Tempo: 100, 112.5, 128.6, 150 and 163.6 BPM, each step 9 to
  17 percent faster than the last, with the boss at 150 to 180.
- **One rule, seen and heard.** The tempo step is the sky's mood
  (`STAGE_TEMPOS` reads `palette::mood`, DANGER 0 to 2, 3 to 5, 6 to 8,
  9 to 10). When the sky reddens, the band speeds up on the next bar
  line. This is the best decision in the project. The danger meter, the
  sky and the music become one signal that a player feels without
  reading. Rises come at once; a fall waits 1.5 s (`TEMPO_HOLD_STEPS`
  90), so a lost ship is heard as the band easing off. `stage-loss`
  makes that drop audible on paper: the hats and the moving bass
  leave, and the loop loses 0.7 dB and 16 Hz of centroid.
- **Each step changes the arrangement, not just the speed.** Pulse is a
  heartbeat and a lone toll every two bars (F, E, B flat, F: the flat
  second, the root, the tritone). Stalk adds the beat on 1 and 3 and a
  rub every bar. Hunt brings the first moving bass and a tension note
  that climbs a half step a bar. Run puts the kick on every beat and
  tritone stabs on a 3+3+2 accent. That is real orchestration of
  danger. A player hears new parts arrive, not a record played faster.
  The loudness climbs gently (+0.6 to +0.9 dB a step, +3.1 dB in all,
  in my measurement), so each step should read as a push and not a
  jolt.
- **The heartbeat instrument has its own voice.** `heart` strikes E3 and
  falls two octaves in 12 frames onto the pedal, so the kick *becomes*
  the drone. It is a chip-native idea, not a borrowed drum. At the run
  it never reaches the floor before the next pluck (6 frames a row), so
  the bass turns into a stream of falling sweeps and plucks. Because
  it is one voice, it cannot smear into overlapping low notes, which is
  how most "lots of bass" mixes turn to mud.
- **Stage B turns the screw.** F sharp instead of E, and the ostinato
  regrouped 3+3+2 instead of 2+2. Across its 8 bars it barely repeats
  (mean bar-to-bar correlation -0.03 at the run, against 0.61 for stage
  A's run). Lap 2 should sound like the same machine in a higher gear.
- **The switches are clean, on the data.** In every montage the sample
  step at each switch is 0.0000. Every bar line is silent by rule and
  by test, and the clocked bot sessions land every switch on the cued
  step within one bar.
- **The final is a proper panic.** At 180 BPM a held note climbs a half
  step a bar (B flat, C flat, C, C sharp), the hats go to sixteenths, a
  snare roll closes the loop, and the second pass lands on the tritone.
  It is short and loud and it repeats on purpose (bar correlation
  0.87), which suits ten seconds of rage.

## What falls flat

- **Most players will mostly hear step 0, and on a phone step 0 is
  nearly silence.** Sector 1's base danger is 0 and sector 2's is 1
  (`difficulty(stage)`), so a lap 1 run sits on the pulse until the
  ramp reaches DANGER 3. The summary's clocked runs bear this out:
  seeds 1 and 3 (12 000 steps, 3.3 minutes) switch the stage step once
  or never. The previous review found sector 2 ends a quarter of bold
  runs. That pulse is an E1 drone at 41 Hz, which a phone speaker
  cannot play, plus one toll every 4.8 s. Its phone band (above 300
  Hz) is -33.5 dBFS, while the `shot` tick fires ten times a second
  at a 0.12 peak (about -18 dBFS) in the same band. So on the device
  where most people will meet Skyfire, the first two minutes play as
  sound effects plus a lone note now and then. Headphones will tell a
  very different and much better story. The suspense is real but
  invisible to half the audience. The quietest arrangement is also
  the one that plays longest for new players.
- **The bass never rests, so the space is in the wrong place.** The
  heartbeat holds as the pedal through each bar, so the low end is a
  wall. Within every stage loop, bar loudness varies by 0.1 to 0.3 dB,
  and the loudness range is 0.5 to 1.4 dB. Suspense lives on
  contrast, and here the silences are in the tension voice, which is
  the quiet one. On headphones I expect a constant 41 to 60 Hz hum
  under the whole stage: impressive for a minute, wearing after ten.
  The bar 8 "rumble that swells into the seam" does not show in the
  level (bar 8 is within 0.3 dB of the others), because the rumble
  replaces the hats rather than building over them. It is a change of
  colour, not a breath in and out.
- **There is no tune.** The loops are built from devices (pedal, flat
  second, tritone, chromatic climb), and every device is generic, as
  the plan intended. What is missing is something that is Skyfire's
  own. The jingles keep the motif (E, B, A, B, D, E), but the loops
  never quote it. A player will remember the red sky and the
  heartbeat; they will not leave humming anything. Great 8-bit shooters
  of every era left a hook in the head, and a hook does not need many
  notes: three are enough. Minimal should not mean anonymous.
- **The low E-F seesaw drifts toward a famous film cue.** Stalk rubs E4
  against F4 every bar. Hunt and run alternate E and F in the bass
  (`E3 . F1:1 . E3 . E1:1`), and the whole thing speeds up as danger
  nears. Taken together, that is the signature of the best-known
  two-note suspense theme in cinema: the same two pitches, the same
  register, the same idea of acceleration. It is not a copy. The
  rhythm differs, and the G turn and tritone stabs are new. But a
  casual listener may hear "that shark music" before they hear
  Skyfire, and the repo's originality rule is about exactly that kind
  of drift. The fix is cheap, and it is the same fix as the missing
  tune (change 2).
- **The fast loops are short for the players the game most wants to
  keep.** At the run, an 8-bar loop comes round every 12.8 s, and every
  11.7 s at the overdrive. Stage A's run repeats one cell three times
  plus a turn, twice over (mean bar correlation 0.61; 0.76 at the
  overdrive). Lap 2's floor is step 2 and lap 3's is step 3, and the
  long bot runs (seed 4, 33 minutes) spend most of their time at the
  top steps. The alternation of A and B by sector helps. Still, a good
  player on a 20-minute run will hear the same 12 seconds about 50
  times. The game's addictive loop is "one more go", and the music
  that soundtracks the best runs is the most repetitive part of the
  score.
- **The boss is brighter, not heavier.** On paper the boss is the fight
  of the sector. In the renders its run (-17.6 dB RMS) is *quieter*
  than stage A's run (-17.2). Its pedal sits on B flat 1 (58 Hz), above
  the stage's E1, and its share under 60 Hz is -5.8 dB against
  -3.5. What it gains is presence: a 192 Hz centroid, and a phone band
  1.7 dB up. On a phone that is right. On headphones I expect the boss
  to sound lighter than the stage it interrupts, especially from lap 3,
  where the stage is already at 150 BPM and the boss enters at the same
  tempo. On lap 1 the jump from 100 to 150 BPM will carry the drama by
  itself. Later it rests on the key change alone.
- **The title is a hum.** 75 BPM, an E1 pedal for five bars and one
  ping every two bars (about 6.4 s apart). Its phone band is -33.2 dBFS. On a
  phone, the first ten seconds of Skyfire are a single B3 ping at
  1.6 s and nothing else until 7.2 s. Its one real gesture is the far
  heartbeat in bars 7 and 8, the only true dynamic in the soundtrack
  (5.6 dB down). It is atmospheric and tasteful. As a first impression
  for an arcade game, it is too shy, and it is a missed chance to state
  a theme.

## Fit with the danger, the sky and the effects

- **Danger and sky**: excellent by design (see above). The step follows
  the live danger, so it covers both slopes: the per-sector base and
  the in-sector surge. The overdrive at DANGER 10 from lap 3 gives
  the long runs one more gear. I have one doubt. Within a sector, the
  surge adds one level over 60 s, so a step change usually lands
  mid-sector. With no fill, the arrangement just swaps at the bar
  line. The sky change is gradual; the music change is a cut. A
  one-bar lift into a rise would make it an event.
- **Effects**: the split is sound in principle. The music lives below
  300 Hz and the effects above, so on headphones they should never
  fight. On a phone the split works against the music: the effects
  own the only band the speaker plays. Ducking (`DUCK_GAIN` 0.5 on
  player hit, bomb, boss down, elite down) suits a sub-heavy mix,
  since halving the drone opens real space for an explosion.
- **The jingles**: the G major `best` jingle over an E phrygian drone
  is a fair worry. A bright two-octave major arpeggio dropped over a
  flat-second pedal could sound like a wrong channel. I would rather
  hear it clash than not mark the moment, but it needs ears.

## Feel, look and sound

- **Feel (provisional)**: the tempo-to-danger link should make the
  game feel faster than it is, which is the whole point. The kick on
  every beat at the run (2.5 beats a second at 150 BPM) is far slower
  than the shot tick's ten a second, and three octaves or more below it,
  so the two should not blur into one rhythm.
- **Sound (provisional)**: the low-passed square sub (`soft` at 8 to 12
  times the pitch) is a smart middle way between a pure sine, which
  vanishes on small speakers, and a raw square, which buzzes. The 25
  percent presence an octave up is the classic chip trick for making a
  bass line audible. In stage A it is silent at step 0 and sparse at
  step 1, and that is exactly where a phone needs it most.
- **Character**: dark, disciplined and tasteful. It sounds more like a
  modern minimalist score than an 8-bit cartridge. That is a fair
  reading of the brief, but the chip family's charm (a melody that
  carries the game) has been traded away whole rather than reduced.

## Replay value

The music's strongest pull on replay is the climb: a player learns
that the band speeding up means the sky is turning, and starts to
hear their own progress. That is a reason to want "one more go" until
the run hits 150. Against it: the early steps are what a weaker player
hears every time, and on a phone they barely sound. The top steps are
what a strong player hears for twenty minutes, and they are short.
Nothing in the loops gives a player a tune to come back for.

## What would make it great

1. **Make the first two minutes audible on a phone.** Step 0 and the
   title should be minimal, not silent. Give the pulse a phone-band
   heartbeat (the presence voice on the lub-dub, about 0.04), and lift
   the toll a little. Consider bringing stalk in at DANGER 2 rather
   than 3, so a lap 1 player hears a second gear within sector 2.
   Target: step 0's phone band at about -28 dBFS, where round
   three's calmest level sat (it is -33.5 now, and nearly all of that
   is the toll). *game-music* for the voicing; *game-designer* if the mood
   thresholds move, since the sky shares them.
2. **Replace the E-F seesaw with Skyfire's own motif.** Take three or
   four notes of the jingle motif (E, B, A, B, D, E), bent into
   phrygian where needed. Let the toll state it at the pulse, a
   fragment of it climb at the hunt, and the stabs bark it at the run.
   The boss turns it upside down, a tritone away; the title plays it
   slowly and whole. Keep the flat second as a held rub over the pedal
   rather than a low alternating pair. This one change gives the score
   an identity and moves it clear of the film cue. *game-music*.
3. **Let the fast loops breathe and last.** Use 16 bars at steps 2 to 4
   and for the boss fight. The second half should contain a two-bar
   break where the kick drops out and the pedal and a toll hang alone,
   then a re-entry. That gives the suspense the contrast it lacks
   (target: a loudness range of 3 to 6 dB, now 0.5 to 1.4), and halves
   how often a 20-minute run hears the same phrase. The plan already
   costs this at about +541 000 samples. *game-music*; *game-rust-dev*
   to move the memory test's cap.
4. **Mark each rise.** When the cue asks for a higher step, play a
   one-bar lift into the switch: a rumble swell, or the kick doubling,
   or a snare pickup. That way the band speeding up arrives as an
   event, the way the sky's mood should. The simplest version is a
   short rise effect triggered with `set_tempo` on a rise. A better
   one is a "lift" bar rendered per variant and played as the last bar
   before the switch. *game-rust-dev* for the cue and engine;
   *game-music* for the material.
5. **Make the boss the heaviest thing in the game.** Raise it about 1.5
   dB over stage A's run, give its pedal a lower floor (a B flat 1 kick
   falling onto an E1 drone would put the tritone in the bass itself),
   and open with two bars of pedal alone before the kick enters. From
   lap 3, when stage and boss share a tempo, the boss must still land
   like a door slamming. *game-music*.

## What to listen for in the ear test

Use headphones first, then a phone speaker at the volume you would
play at. Have the game's effects running at least once.

- `stage-step0.wav`, on the phone: count what you hear in the first 10
  s. If it is one note, change 1 is needed. On headphones: is the drone
  a pressure you feel, or a hum you want to stop?
- `stage-step1.wav` and `stage-step2.wav`: does the E-F rub, and the
  E-F-E bass, make you think of a film's shark theme? If yes, change 2.
- `stage-climb.wav`: switches at about 4.8 s (to 112.5), 9.1 s (128.6),
  12.8 s (150) and 16.0 s (163.6). At each one, ask: does it feel like
  the danger rising, or like the track skipping to another song? Is
  there any click? Is 150 to 163.6 noticeable at all?
- `stage-loss.wav`: the drop at about 7.5 s and the return at about 16.0
  s. Is the drop a breath, and the return a threat?
- `stage-step3.wav` looped for two minutes (play `-twice` back to back
  a few times): when do you start to tune it out? Does the bass blur
  into one boom or stay a clear line of sweeps and plucks? Do the
  falling kick sweeps sound like a heartbeat or like a laser?
- `stage2-step3.wav` against `stage-step3.wav`: same game, higher gear,
  or just a different song?
- `boss-step3.wav` straight after `stage-step3.wav`: is the boss
  heavier or lighter? On headphones and on the phone.
- `boss-rage.wav`: the switch to the final at about 12.3 s. Does it
  feel like the boss losing control?
- `title.wav`, on the phone, first 10 s: would this screen make you
  tap to play? Then on headphones, bars 7 and 8 (from about 19 s):
  does the far heartbeat pull you back in?
- In play, on a phone: `best` (G major) over a stage loop. Is it a
  celebration or a wrong note? Also: does the shot tick swamp the
  music completely at step 0?

## How this review was made

I read the plan (`plans/claude/skyfire-music-v2.md`), its summary, the
listening sheet, and the suspense, tempo and engine studies in
`plans/claude/research/`. I read every row of the song data in
`games/skyfire/src/music.rs`, the cue rules in
`games/skyfire/src/game/cues.rs`, the danger base and moods
(`crates/skyfire-core/src/lib.rs`, `games/skyfire/src/palette.rs`), the
effects in `games/skyfire/src/sounds.rs`, and the earlier review
`plans/claude/reviews/skyfire.md`. I analysed the WAV renders with a
short numpy/scipy script, kept in my own scratchpad folder (`critic-music/an.py`).
It measured RMS per bar, spectrum shares in six bands, the spectral
centroid, onsets above 150 Hz, the bar-to-bar correlation within each
loop, and the montages segment by segment, including the sample step
at each switch.

I could not hear anything. Every judgement of tone, mood, feel,
fatigue, phone audibility and how close the material sounds to
anything else is provisional, inferred from note data and numbers.
Loudness, spectra, repetition, switch cleanliness and timings are
measured. Phone audibility is estimated from the energy above 300
Hz, not from a device. I did not hear the music in play, against the
effects, through ducking, or through a real switch in the engine.
