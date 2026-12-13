//! Bricks' sound effects, synthesised at start-up in the house style
//! (`sfx::fx`: square notes with their DC taken out, so a phone's small
//! speaker gets the energy). The wall tick and the sled's bounce come
//! most often, so they are the shortest; a tile breaking is a bright
//! crack of glaze, a tough tile a dull clink, the iron a low clank; the
//! lost ball and the cleared wall lead.

use sfx::Note;
use sfx::Wave::{Noise, Square, Triangle};
use sfx::fx::{centred, chord, semitones};

const THIN: sfx::Wave = Square { duty: 0.125 };
const PULSE: sfx::Wave = Square { duty: 0.25 };
const HALF: sfx::Wave = Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    let rest = Note::rest;
    let held = |wave, hz: f32, secs, level| note(wave, (hz, hz), secs, (level, level));
    let end = |wave, hz: f32, secs, level| note(wave, (hz, hz), secs, (level, 0.0));
    let g5 = 784.0;
    vec![
        // Off a wall: one dry tick, under 30 ms.
        (
            "wall",
            centred(&[note(THIN, (1_320.0, 1_180.0), 0.028, (0.2, 0.0))]),
        ),
        // Off the sled: a round boop sliding up a fourth.
        (
            "paddle",
            centred(&[note(HALF, (392.0, semitones(392.0, 5)), 0.06, (0.3, 0.0))]),
        ),
        // A tough tile takes a hit: a dull clink and a crack of noise.
        (
            "brick",
            chord(&[
                &[note(Noise, (3_200.0, 1_600.0), 0.03, (0.12, 0.0))],
                &[note(PULSE, (660.0, 620.0), 0.07, (0.2, 0.0))],
            ]),
        ),
        // A tile breaks: glaze cracking, then a bright chip falling.
        (
            "break",
            chord(&[
                &[note(Noise, (5_200.0, 2_000.0), 0.07, (0.16, 0.0))],
                &[rest(0.01), note(PULSE, (g5 * 2.0, g5), 0.07, (0.19, 0.0))],
            ]),
        ),
        // Off the iron that never breaks: a low clank.
        (
            "iron",
            chord(&[
                &[note(HALF, (220.0, 200.0), 0.08, (0.26, 0.0))],
                &[note(Noise, (900.0, 500.0), 0.04, (0.14, 0.0))],
            ]),
        ),
        // The ball leaves the sled.
        (
            "launch",
            centred(&[note(PULSE, (523.3, 1_046.5), 0.09, (0.26, 0.0))]),
        ),
        // The ball lost: a fall of an octave and a half and a hiss.
        (
            "lose",
            chord(&[
                &[note(HALF, (440.0, 147.0), 0.34, (0.26, 0.0))],
                &[rest(0.06), note(Noise, (900.0, 200.0), 0.2, (0.12, 0.0))],
            ]),
        ),
        // A wall cleared: an arpeggio up.
        (
            "clear",
            centred(&[
                held(PULSE, 523.3, 0.06, 0.28),
                held(PULSE, 659.3, 0.06, 0.28),
                held(PULSE, 784.0, 0.06, 0.28),
                end(PULSE, 1_046.5, 0.16, 0.28),
            ]),
        ),
        // A new best during a game: a quick run up with a trill.
        (
            "best",
            centred(&[
                held(PULSE, 784.0, 0.06, 0.28),
                held(PULSE, 988.0, 0.06, 0.28),
                held(PULSE, 1_175.0, 0.06, 0.28),
                held(PULSE, 1_568.0, 0.05, 0.28),
                held(PULSE, 1_319.0, 0.05, 0.28),
                end(PULSE, 1_568.0, 0.14, 0.28),
            ]),
        ),
        // Two notes up a fourth: a game begins.
        (
            "start",
            centred(&[
                held(PULSE, 587.3, 0.08, 0.28),
                end(PULSE, 784.0, 0.14, 0.28),
            ]),
        ),
        // Two thin blips stepping down.
        (
            "pause",
            centred(&[held(THIN, 988.0, 0.05, 0.24), end(THIN, 659.3, 0.08, 0.24)]),
        ),
        // The same blips stepping up.
        (
            "resume",
            centred(&[held(THIN, 659.3, 0.05, 0.24), end(THIN, 988.0, 0.08, 0.24)]),
        ),
        // A slow walk down.
        (
            "over",
            centred(&[
                note(Triangle, (440.0, 440.0), 0.14, (0.42, 0.38)),
                held(Triangle, 392.0, 0.14, 0.38),
                held(Triangle, 329.6, 0.14, 0.38),
                end(Triangle, 261.6, 0.32, 0.38),
            ]),
        ),
    ]
}
