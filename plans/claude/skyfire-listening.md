# Skyfire music: listening sheet (round three)

Nobody has heard this music yet. The composer cannot listen: every claim
below comes from the song data, the tests and the measurements
(`print_the_mix`), not from ears. This sheet says what to listen for in
each file and which named constant to change for each likely complaint.

## The files

Written by the ignored test `write_the_music` into the session
scratchpad:

    /tmp/claude-1001/-home-nelson-repos-personal-rustgame/8c77066b-9d96-4ec5-9f7e-dc64adeac082/scratchpad/wavs/

That folder may be cleared; to write them again anywhere:

    SKYFIRE_MUSIC_WAVS=/some/dir nix-shell --run "cargo test -p skyfire write_the_music -- --ignored --nocapture"

16-bit mono WAV at 22 050 Hz. Every loop comes alone and as `-twice`
(played back to back, to hear the seam). Play them on a phone speaker as
well as headphones: that is where most players will hear them.

## What to listen for

| File | Listen for |
|---|---|
| `stage-level1.wav` | Thin and calm: the lead, the triangle bass and soft hats only. Is it too quiet against the title? |
| `stage-level2.wav` | Held chords under the lead (about 2 dB louder). Do they muddy the lead? |
| `stage-level3.wav` | Heavier, not only busier: octave bass on every beat, kick and snare (about 4 dB over level 1). Does the bass boom on small speakers? |
| `stage-montage-1-2-3.wav` | 8 bars at level 1, 8 at 2, then a whole loop at 3, each change on a bar line with the engine's 50 ms cross-fade. Should sound like the band pushing, not a new song; listen for a bump or click at 0:12.8 and 0:25.6. |
| `stage2-level1.wav` to `-level3.wav` | Stage B: F sharp minor, the motif pushed off the beat. Does it feel like "the game moved up a gear" next to stage A, yet the same game? Is the counter-melody (levels 2 and 3, the A parts) clear of the lead, or does it fight it? |
| `stage2-montage-1-2-3.wav` | As for stage A. |
| `boss-level1.wav` | 16 bars now: the round two loop, then the climb (F, G, A, B diminished, back to E). Is the climb heard as rising tension? Is the thin stab lead still on top of the held chords? |
| `boss-level2.wav` | The final layer: chords an octave up, pumping sixteenth bass, sixteenth hats, a snare roll in the last bar (about 2 dB over level 1). Exciting or shrill? The chords now sit near the `shot` tick's range. |
| `boss-montage-1-2.wav` | A whole loop of the fight, then a whole loop of the final layer: is the swap at 0:21.3 a lift, not a jolt? |
| every `-twice.wav` | The seam in the middle: no click, no gap, no hiccup in the groove (the tests find a step of 0 at every seam, which is necessary but not proof). |
| `title.wav`, `clear.wav`, `over.wav`, `best.wav`, `victory.wav` | Unchanged from round two; included for comparison of level. |

## Likely complaints and the knob for each

All constants are in `games/skyfire/src/music.rs` unless named
otherwise. Every level must stay under `PEAK` (0.35) and keep its order
(each level louder and brighter than the one below): the tests will say
so if a change breaks that.

| Complaint | Change |
|---|---|
| Calm stage too quiet or too thin | `CALM_LEAD_GAIN`, `CALM_BASS_GAIN` (0.09 each), `CALM_HATS_GAIN` (0.03) |
| Level 2 chords too loud or muddy | `STAGE_HARMONY_GAIN` (0.08), or the held chord's level in `held` (envelope settles at 0.7) |
| Level 3 bass too boomy | `HOT_BASS_GAIN` (0.12); drop it and raise `HOT_DRUM_GAIN` (0.07) to keep level 3 3 dB over level 1 |
| Stage B counter-melody too present | `COUNTER`'s envelope (0.55 to 0.66) |
| Boss lead buried | `FIGHT_LEAD_GAIN`, `FINAL_LEAD_GAIN` (0.09); take the same from the harmony gains to stay under the peak |
| Final layer shrill | `FINAL_HARMONY_GAIN` (0.12), or play the final chords at the fight's octave (`transpose(&harmony, 12)` in `boss`) and give the weight to `FINAL_BASS_GAIN` (0.12) |
| Final layer drums too soft | `FINAL_DRUM_GAIN` (0.05) |
| A loop too fast or too slow | the first argument of `song(...)` in `stage`, `stage_b` or `boss`: frames per row (6 is 150 BPM, 5 is 180, 7 is about 129) |
| Music too loud against the effects overall | every gain above by the same factor, or the master `Music::volume` |
| Ducking too deep or too shallow | `DUCK_GAIN` (0.5) in `crates/sandbox-ui/src/music.rs`; how long: `DUCK_SECONDS` (0.4); which effects: `DUCK_UNDER` |

## Still open (the user's ear test)

- Seams, by ear, in every `-twice` file and in the game.
- The bar-line cross-fades between levels in play.
- Ducking under `playerhit`, `bossdown`, `bomb` and `elitedown`.
- The music against the effects on phone speakers, in the browser.
- Whether stage B and the boss's climb sound original and fit the game.
