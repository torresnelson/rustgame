# Skyfire music (v3, "Acid Drive"): review

**Verdict**: Skyfire now has a soundtrack with a pulse you can hear on
any speaker and a sound of its own: a four-on-the-floor kick that falls
into the bass, a squelching acid line that opens as the sky reddens,
and a 16-bar form that drops, breathes and builds. It is faithful to
the demo the user picked. The tune it gained is clear on the title and
at the calmest step, then sinks under the acid from the first gear up,
so the players who climb furthest hear it least.
**Score**: 7/10 for the music, provisional (nobody has heard it; see
the last section). Up from 6.

## Since the last review

v2 scored 6/10 and I asked for five things. Where each stands, on the
data:

| v2 ask | v3 | Verdict |
|---|---|---|
| Audible on phones from the first step | Stage step 0 phone band -27.8 dBFS (v2 -33.5), flat at -28.6 from the first second; the title -26.8 (v2 -33.2). The kick is struck on E4 (330 Hz), a click a phone speaker plays | Done |
| A tune of its own instead of the E-F figure | The cell E, B, D and the jingles' motif E B A B D E in every stage loop and the title, inverted in the boss. The kick-and-bass voice plays only E, B and D, so the low E-F seesaw that drifted toward a famous film cue is gone | Written; heard only at step 0 and on the title (see below) |
| Longer loops with dynamics | 16 bars everywhere: 32 s at step 0, 23.5 s at the overdrive (v2: 11.7 to 12.8 s at the top). A two-bar breakdown 6 to 7 dB under the grooves, then a build | Done, though the grooves themselves are flat |
| A lift into each rise | Not done. A rise still cuts on the next bar line, whatever bar that is. The loop has a fine build, but a rise rarely lands on it (phrase-aware switching is deferred in the plan) | Open |
| A heavier boss | +1.7 to 1.8 dB over the stage at the same step, +3.2 dB under 120 Hz, a held square bass, the kick struck on B flat and falling to E1 | Done on headphones; on a phone the boss is no louder than the stage |

Three and a half of five, and the half that is missing matters most for
the long runs. Hence one point, not two.

## What it gets right

- **It kept what made demo A the choice.** The in-game step 3 and demo
  A at the same tempo have nearly the same long-term spectrum: 0.5 dB
  apart, level-normalised, against 1.2 dB for demo C and 4.6 dB for
  demo B. The first four bars after the drop correlate at 0.89 with the
  demo's. Same kick-into-bass voice, same acid patterns, same desk
  (resonance 0.80 to 0.90, the filter's sweep base 0.65 to 1.90 by
  step). The team did not sand off the squelch the user picked. The
  new material (hook, breakdown, build, boss, title) is in the same
  style and does not dilute it.
- **The pump is built from the voice budget.** Kick and bass share one
  square voice (`stage_kick_bass`), so the bass cannot sound under the
  kick; the "sidechain" is just turn-taking. On top, the `Pump` dips
  the acid and the hook at every kick (0.20 to 0.50 by step). It is the
  genre's signature, done the way a five-voice chip would have to do it.
  That is an honest 8-bit idea, not a modern mix faked. It is a better
  "chip" story than v2's minimalism, too: this sounds like a cartridge
  that wanted to be in a club.
- **The kick tells a phone where the beat is.** Struck at E4 and falling
  six semitones a frame onto E1 (`KICK`), its first frames sit in the
  band a phone plays and its tail in the band headphones feel. Step 0's
  phone band holds at -28.6 dBFS every second from the first, where v2
  played a lone toll every 4.8 s. On a phone, a beginner now hears a
  groove from the first wave. This was the biggest flaw of v2 and it is
  fixed at the root, not patched.
- **The 16-bar form gives each loop an arc.** Groove A with the drop
  (a crash from step 2), the cell barked 3 + 3 + 2, the motif
  answering, groove B with the filter climbing to 1.8 times its base,
  then two bars where the kick leaves and a pedal swells under the
  motif at half speed (6.3 to 7.5 dB under the grooves, measured), and
  a build where the snare roll doubles and the filter is flung to twice
  its base, cut by half a beat of air before the drop. That is the
  techno tension-and-release cycle at shooter scale, and it doubles the
  loop length: a 20-minute run at the top steps now hears a phrase
  every 24 s, not every 12.
- **The title finally sells the game.** Phone share -1.6 dB, the
  motif's pitches a third of the phone band (-3.4 dB), the cell barked
  with a long echo over solar wind, then the motif whole and slow, then
  a far kick and a riser back into bar 1. It is the one place in the
  score where the tune is the star, and it is the first thing a player
  hears. The first four seconds are softer (-30.6 dBFS phone) before
  the motif enters at bar 3. That is a fair intro, not v2's silence.
- **The boss changed key and weight, not just speed.** B flat, a tritone
  from the stage. The cell turned upside down (B flat, E flat, C)
  three-against-four in the acid. Tritone stabs at the break. A held
  50 percent square under it. On headphones it should land like a
  heavier machine: +3.2 dB under 120 Hz is a big, clear margin. The
  final at 180 BPM, with claps on every beat, a riser into every fourth
  bar and no break, is the right kind of short panic.
- **Clean, again.** Every seam measures 0.0000, and every switch in the
  montages stays within the nearby sample steps (worst 0.20 against
  0.17 at the rage switch). I expect no clicks.

## What falls flat

- **The tune drowns as soon as the danger rises.** I measured the energy
  at the motif's pitches (E5, B4, D5, A4) in bars 7 and 8, against bars
  1 to 4, where no hook plays. At step 0 the motif stands +4.4 to +9.4
  dB proud: you will hear it. From step 1 up it is +0.0 to +2.6 dB,
  and the stabs in bars 5 and 6 cannot be told from the groove at all
  (within 1 dB). Two causes are in the code. The hook's gain falls from
  0.15 at step 0 to 0.07 from step 1 (`STAGE_GAINS`), while the acid
  rises to 0.22. And the hook is built from the same E, B, D the acid
  plays two and three octaves down, so its notes land on the acid's
  own harmonics, the worst place to be heard. Lap 2 opens on step 2 and
  lap 3 on step 3, so after the first ten minutes the tune is, on the
  data, gone. The "one more go" player loses the very thing v3 added
  for them. (Provisional: ears pick out a new attack better than a
  spectrum does, but +0.5 dB on a 25 percent pulse against a resonant
  saw is not a hook.)
- **A rise can sound like a fall.** The engine switches on the next bar
  line and keeps the bar index, so where a rise lands in the form is
  chance. Two bars in sixteen are the breakdown. The team's own climb
  montage shows it: the rise to 150 BPM at 22.40 s lands in bar 13, and
  the next second is 5 dB quieter and 8 dB quieter on a phone. On
  screen the sky turns red; in the ears the band walks off. The mirror
  happens too: the ease in `stage-arc` (21.6 s) comes out of the
  breakdown into the build, so a lost ship sounds like a lift (+7 dB).
  About one rise in eight will misfire like this, and the sector arc,
  which lifts after a fixed 900 steps (`ARC_STEPS`), has no reason to
  avoid it.
- **Gears 1, 2 and 3 are hard to tell apart except by speed.** Adjacent
  steps differ by +0.3 to +0.4 dB in loudness and 0.6 to 0.7 dB in
  spectrum above 300 Hz, from step 1 to 3. Step 0 to 1 is a real
  change (the bass doubles, the clap arrives: +1.2 dB, 1.5 dB in
  spectrum). Step 4 is a real change too, with groove B's acid an octave
  up. In between, the news is hats from eighths to sixteenths, a crash
  on the drop, more accents and glides, and 7 to 8 percent of tempo.
  That is a nudge. It is felt, maybe, but not announced. These are the
  steps lap 1 climbs through and the lap 2 arc lifts between.
- **One stage song for the whole game.** Stage B is gone (memory: 19.7 of
  24 MiB used). Every sector, every lap, plays the same 16 bars,
  transposed by nothing, varied only by the step. Over a 25-minute run
  at steps 3 and 4 that is about 60 passes of one loop. It is a better
  loop than v2's, and twice as long, but v2 at least alternated two
  families by sector. The game's review praises Skyfire's late laps;
  the music for them is the least varied it has been.
- **The grooves are a wall between the breakdowns.** Within bars 1 to 12
  every stage loop varies by 0.3 to 0.7 dB from bar to bar; the hook's
  entry at bar 5 adds almost nothing at steps 1 to 4. All the dynamics
  live in bars 13 to 16. The boss is flatter still: bars within 0.3 dB
  except a one-bar break, and the final within 1.4 dB with no break at
  all. The boss also starts at full drive on bar 1; the "two bars of
  pedal alone" I asked for, the door slamming, is not there.
- **The boss is heavier only where a phone cannot reach.** Its phone band
  is 0.1 to 0.4 dB *under* the stage at the same step (phone share -9.3
  against -7.4 dB). In `boss-after-stage` the phone band goes from
  -26.2 to -26.9 dBFS as the boss drops. On a phone speaker the boss
  arrives as a change of key and a crash, not a blow.
- **The "space" half of the brief is thin in the stage.** The stage's
  effects voice is only a crash and a riser; the solar wind blows on
  the title and in the boss, never in the waves. The long echo sits on
  a hook mixed at 0.07. The mix is dark: centroid about 250 Hz, the top
  band above 4 kHz 22 dB down. The user picked A over "Deep Space",
  so techno first is right. But "techno-space" asked for some sky
  above the engine room, and on the data there is little.
- **A slow phone may start the first run in silence.** Stage step 0 is
  rendered progressively; at the engine's pessimistic phone pace the
  team measured 1.4 s of silence after the first start and all music
  ready at 9.2 s. The title plays at once, so this costs one second
  once a session. Minor, and the real pace is unmeasured.

## Fit with the danger, the sky and the effects

- **Danger and sky**: still the score's best decision, carried over.
  On lap 1 the step is the sky's mood; from lap 2 the sector arc
  opens each sector on the lap's floor and lifts after 15 s, so the
  late laps move again (v2 was flat from lap 3). The QA probe counts
  about 5 changes a minute in late laps, over the plan's 4. Each one is
  a cut on a bar line, so the music may feel fidgety there; it needs
  ears.
- **Effects**: the split is better than v2's for phones. The music now
  owns some of the band above 300 Hz (kick click, hats, acid
  harmonics), so the shot tick no longer has the phone to itself.
  On headphones, the acid's accents open to about 3 kHz times the
  sweep, into the effects' range; how much the two fight needs ears.
  Ducking (0.5 for 0.4 s on the big four) suits a mix this steady.
- **Jingles**: unchanged. The `best` jingle in G major over an E-based
  loop is now less of a clash risk, because the loops sit on E minor
  colours (E, B, D, with F and G only as passing notes), not v2's
  flat-second pedal.

## Feel, look and sound

- **Feel (provisional)**: four on the floor from 120 BPM is a pulse a
  thumb can ride. The kick at 2 to 2.7 beats a second sits well under
  the shot tick's ten a second, so the two should read as separate
  rhythms. The drop after each build is a natural "go" moment, but it
  is tied to the loop clock, not to waves, so it will land at random
  against the play.
- **Sound (provisional)**: the acid recipe is textbook in the good
  sense. A saw, a resonant low-pass with a falling cutoff per strike,
  accents that open it further, short glides. At step 0 the base cutoff
  is 0.65 times 440 to 1 500 Hz, so expect a muffled burble rather than
  a squelch; it opens step by step to a real squelch at 150 BPM. That
  arc is the danger made audible, and it is lovely on paper. Whether
  resonance 0.90 at the overdrive is exciting or buzzy over a long run
  is the main fatigue question.
- **Character**: confident, propulsive, coherent. It is unmistakably
  acid techno played on a chip. That is a well-worn genre for shooters
  of the 16-bit computer era, so it fits the game more than it surprises.
  The motif and the boss's inversion are what make it Skyfire's, which
  is why burying them hurts.

## Replay value

Better than v2. The groove is fun from the first wave on any speaker;
the filter opening with the sky is a reward a player learns to hear;
the drop is a small thrill every half minute. Against that, a long
run means one loop at two or three near-identical gears, and the tune
that could pull a player back drops out as the run gets good.

## What would make it great

1. **Let the tune ride on top at every gear.** The player should hear
   the motif answer the stabs at 150 BPM as clearly as at 120. Raise
   the hook at steps 1 to 4 (0.07 toward 0.11 to 0.12, levels re-set
   from peaks), and lift the motif an octave or onto a thinner pulse so
   it sits above the acid's harmonics, not on them. Dip the acid's
   sweep in bars 7 and 8. Target: the motif at least +4 dB at its
   pitches over the groove at every step (step 0 is +9.4, step 3 is
   +0.5 to +2.6 now). *game-music*.
2. **Make every rise an event, and never a drop.** A rise should land on
   the build or the drop, never in the breakdown. The cheapest version:
   a rise cued in bars 12 to 14 waits for bar 15. Better: a rise jumps
   the new step to its build (bars 15 and 16), so every gear change
   arrives as a two-bar lift and a drop. An ease can do the reverse,
   landing in the breakdown. This was v2's ask 4 and is still the
   biggest gap between the sky and the music. *game-rust-dev* for the
   engine and cues; *game-music* to check the build bars stand alone.
3. **Give the late laps a second song.** Free the memory (the deferred
   i16 storage halves it) and bring back a stage B for even sectors or
   from lap 2: the same voices, a new acid line and a new key (v2's
   F sharp idea), and the motif kept. A 25-minute run should not be
   one loop 60 times. *game-rust-dev* for storage; *game-music* for the
   song.
4. **Give each middle gear one thing you can name.** Step 2 could bring
   the solar wind into the stage under groove B (the "space" the brief
   asked for, rising with danger), and step 3 a counter-line or the
   stabs' echo in groove A. Then each step from 1 to 3 adds a voice the
   ear can point to, not only speed and hats. *game-music*.
5. **Make the boss slam on a phone too.** Two bars of the B flat pedal
   and tritone stabs alone before the kick, then the drop. Lift the
   boss's phone band about 1.5 dB over the stage's: brighter tritone
   stabs, or the kick's strike a little higher. Add one more short
   break so the fight breathes. *game-music*.

## What to listen for in the game

Headphones first, then a phone at your usual volume, with the effects
on. Files are in the session scratchpad `v3wavs/` folder; the
listening sheet (`plans/claude/skyfire-listening.md`) gives the bar
times.

- **The first wave, on the phone**: do you hear a beat from the first
  second, and does it feel like a groove rather than a drone? (I
  expect yes; this is the v2 fix.)
- **The hook at 120 against 150**: in `stage-step0.wav` and
  `stage-step3.wav`, listen to bars 5 to 8 (from 8.0 s and from 6.4 s).
  Can you sing the motif back from step 3? If only step 0 gives it
  to you, change 1.
- **The acid**: at step 0, burble or squelch? At `stage-step4.wav`, after
  two minutes on loop, exciting or buzzy?
- **`stage-climb.wav` at 22.4 s**: the rise to 150 lands in the
  breakdown. Does it feel like the danger rising, or the music dropping
  out? If the latter, change 2. Then in play, watch for the same thing
  when the sky turns.
- **`stage-step1.wav`, then `-step2`, then `-step3`, back to back**: can
  you tell which is which without counting tempo? If not, change 4.
- **`boss-after-stage.wav` at 12.8 s**, on headphones then on the phone:
  is the boss heavier on both? I expect yes on headphones and "only
  different" on the phone (change 5).
- **`title.wav` on the phone**: would the first 10 seconds make you tap
  to play? Do you remember the motif after?
- **A long run (lap 3 and later)**: when do you stop hearing the music?
  Does the sector arc's lift every 15 s feel like a gear, or like the
  track fidgeting?
- **Demo A against the game**: play `demo-a-acid-drive.wav` from 28.8 s
  and `stage-step3.wav` from the start. They should feel the same; the
  demo is louder (peak 0.89 against 0.34), so match the volume first.

## How this review was made

I read the plan (`plans/claude/skyfire-music-v3.md`) and its summary,
the listening sheet, the two techno studies in `plans/claude/research/`,
the demos' note, every row of the song data in
`games/skyfire/src/music.rs` (kick and bass, acid, hook and motif, kit,
effects, desk and gains for the stage, the boss and the title), the cue
rules in `games/skyfire/src/game/cues.rs`, my v2 review and the game's
review. I analysed the WAV renders and the three audition demos with a
short numpy and scipy script in my own scratchpad folder
(`critic-music-v3/an.py` and `hook.py`). It measured, per loop and
per bar, RMS and the phone band (above 300 Hz); six-band spectrum
shares and the centroid; loudness over 400 ms windows; bar-to-bar
spectrogram correlation; spectral distance between adjacent steps and
between the game and each demo; the energy at the motif's pitches in
the hook bars against the plain groove; the montages second by second
around every switch; and the sample step at each switch.

I could not hear anything. Every judgement of tone, groove, squelch,
fatigue, catchiness and how the phone sounds is provisional, inferred
from note data and numbers. Loudness, spectra, phone-band levels,
repetition, the hook's measured prominence, where switches land and
their cleanliness are measured. Masking of the hook by the acid is
inferred from the spectrum, and a listener may still pick the motif
out by its attack. I did not hear the music in play, against the
effects, through ducking, or through the progressive render on a real
device.
