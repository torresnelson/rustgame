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
  small amplitude). Extend its table when you add a `Sound` variant.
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
