---
name: rustgame-sound
description: Add, change or debug 8-bit sound effects in a rustgame game - synthesising them in code with the sfx crate, naming them, triggering them from game events, mute, and making them play on both the desktop (bevy audio) and the browser (Web Audio after the first tap). Use whenever the user wants sounds, music stings, a new effect for an event, a sound to be louder, softer or different, or says a game is silent, sounds are missing in the browser, or audio plays at the wrong time.
---

# Sound effects in rustgame

The games ship no audio files. Every effect is a short list of NES-style
notes rendered to samples at start-up, so adding a sound is writing code,
and a test can check it.

## Pieces

- `crates/sfx`: `Note::new(wave, (hz_start, hz_end), seconds, (vol_start, vol_end))`,
  `Note::rest(seconds)`, waves `Square { duty }` (0.125 thin, 0.25 pulse,
  0.5 hollow), `Triangle` (soft, chimes), `Noise` (hits, springs, drains).
  `render(&[Note]) -> Vec<f32>` at `SAMPLE_RATE` (22 050 Hz), with a 4 ms
  fade on every note so nothing clicks.
- `sandbox_ui::audio`: the game inserts `Audio::new(sounds)` (a
  `Vec<(&'static str, Vec<f32>)>`), adds `sandbox_ui::audio::plugin`, and
  calls `audio.play(name)`; queued sounds play at the end of the frame.
  `audio.muted = true` drops them. Unknown names hit a `debug_assert`.
- Desktop: each sound becomes a WAV `AudioSource` for bevy. Browser:
  bevy's audio is left out; `web/game.html` creates `window.gameAudio`
  (an `AudioContext`) on the first tap or key press, as browsers require,
  and the samples play through Web Audio. Sounds before that gesture are
  dropped, not queued (so the game does not blast a backlog).

## Collection kit helpers and checks

From the collection kit (`plans/claude/collection-kit.md`, section 2.4):

- `sfx::fx`: `centred(&[Note])` (a square note with its DC taken out,
  so a phone's small speaker gets the energy: under 5 % below 120 Hz),
  `chord(&[&[Note]])` (parts sounding together, summed), and
  `semitones(hz, n)` (a pitch moved `n` equal-tempered steps). Skyfire's
  `sounds.rs` helpers, bit for bit.
- `sfx::measure`: `check_effects(&sounds(), &long)` returns one miss a
  line, empty when all is well. Every effect needs its own name and
  finite samples, must be `audible` (peak at least `AUDIBLE` 0.02) with
  a **peak from `PEAK_MIN` 0.1 to `PEAK_MAX` 0.45**, start and end
  within `EDGE` 0.01 of zero (no click), and last under `LONG_SECONDS`
  1 s unless `long` names it (a fanfare, a game over). Older games'
  effects may fall outside the peak range: a craft pass fixes the
  volume or names the effect in `long`, never widens the range.
  `check_played(&sounds(), &played)` lists names the game plays that
  `sounds()` lacks.
- Measures: `phone_share` (energy above `PHONE_HZ` 300) and `sub_share`
  (below `SUB_HZ` 120) are **in dB of the whole**: 0 dB is all of it,
  -26 dB is 5 %, minus infinity for silence. `largest_step` finds a
  click, `ends_silent(x, seconds, level)` a clean tail.
- `widgets::check_mute(&buttons, size)`: a game with sound has the
  sound button (`widgets::sound_button`) in each layout, at least 24
  CSS px on the phone.
- Evidence: `Evidence::effects(&sounds(), &long)` (in the game's
  `evidence` test) writes a WAV of every effect and a table of length,
  peak, RMS, phone and deep shares;
  `.claude/skills/rustgame-critique-evidence/scripts/evidence.sh <game>`
  runs it (or `sound_probe.sh` for a game that has not opted in).

## The pattern (pinball is the reference)

1. **Core crate emits events, not names.** `pinball-core` has
   `pub enum Sound { Flipper, Bumper, ... }` and pushes to a `sounds` Vec
   in the step where the thing happens; `take_sounds()` drains it. This
   keeps the rules crate bevy-free and testable ("a flipper sounds once per
   press", "only hard wall hits knock").
2. **Game crate maps to names.** `games/pinball/src/game.rs` has
   `sound_name(Sound) -> &'static str` and adds UI sounds of its own
   (`"start"`, `"over"`), filtering where needed (no drain sound under the
   game-over one).
3. **`games/<name>/src/sounds.rs`** defines `pub fn sounds()` returning
   every name with its rendered notes, each with a one-line comment on what
   it should sound like.
4. **`main.rs`** inserts `Audio::new(sounds::sounds())`, adds the plugin,
   and each frame sets `audio.muted = !game.sound_on` and plays
   `game.take_sounds()`.
5. **A mute key** (pinball: `s`) toggles `sound_on`, with a short chime
   when turning on and a "SOUND OFF" label while off. Document it in the
   module doc and README controls.

## Designing a sound

- Keep effects short: 0.03 to 0.2 s for hits, up to about 0.6 s for
  bonuses and game over. Frequent sounds (flipper, bumper) shortest.
- Volumes 0.1 to 0.45; louder ones mask the rest. Fade the last note to 0.
- Meaning by shape: rising pitch = good (bonus arpeggio, launch), falling
  = bad (drain, game over), noise = physical impact, triangle = gentle
  reward, thin square = UI.
- Distinguish events that can happen together (bumper vs sling vs
  shuttle) by wave and pitch so the player can hear what was hit.
- Throttle sounds that could fire every step: sound on the transition
  (target goes down, lane entered, impact above a speed threshold such as
  `KNOCK_SPEED`), never on "is touching".

## Tests to keep or add

- Core: the event pushes the `Sound` exactly once (and not when it
  should not, e.g. a slow roll does not knock).
- Game: `every_sound_the_game_plays_exists_and_is_audible` (every
  `Sound` maps to a name in `sounds()`, and each sound has samples above a
  small amplitude). Extend its table when you add a `Sound` variant. In
  a game that has opted in to the collection kit, its body is
  `sfx::measure::check_played(&sounds(), &played)` plus
  `check_effects(&sounds(), &long)`, both asserted empty.
- `crates/sfx` has its own tests (length, clamping, WAV header); run them
  if you touch the synthesiser.

## Debugging

- Silent in the browser only: was there a tap or key press first? Is
  `window.gameAudio` created in `web/game.html` (document-level capture
  listener)? Old WebKit-only `webkitAudioContext` is not supported.
- Silent everywhere: is the plugin added and `Audio` inserted? Is
  `muted` stuck on? Does the name match exactly (a typo only asserts in
  debug builds)?
- Desktop builds need ALSA (`libasound2-dev`, provided by `nix-shell`).
