//! Snake's sound effects, synthesised at start-up in the house style
//! (`sfx::fx`: square notes with their DC taken out, so a phone's small
//! speaker gets the energy). The turn tick is the most frequent, so it
//! is the shortest and softest; the crash and the meal lead.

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
    let c5 = 523.3;
    vec![
        // A turn: one dry tick of a thin pulse, under 40 ms.
        (
            "turn",
            centred(&[note(THIN, (1_760.0, 1_480.0), 0.035, (0.22, 0.0))]),
        ),
        // A meal: a crunch of noise over a gulp sliding up a fifth.
        (
            "eat",
            chord(&[
                &[note(Noise, (2_400.0, 900.0), 0.06, (0.22, 0.0))],
                &[
                    rest(0.02),
                    note(PULSE, (c5, semitones(c5, 7)), 0.09, (0.2, 0.0)),
                ],
            ]),
        ),
        // Into a wall or the body: a thump of noise and a square falling
        // an octave and a half.
        (
            "crash",
            chord(&[
                &[note(Noise, (1_400.0, 160.0), 0.18, (0.24, 0.0))],
                &[note(HALF, (330.0, 110.0), 0.24, (0.18, 0.0))],
            ]),
        ),
        // A new best during a game: a quick arpeggio up with a trill.
        (
            "best",
            centred(&[
                note(PULSE, (784.0, 784.0), 0.06, (0.28, 0.28)),
                note(PULSE, (988.0, 988.0), 0.06, (0.28, 0.28)),
                note(PULSE, (1_175.0, 1_175.0), 0.06, (0.28, 0.28)),
                note(PULSE, (1_568.0, 1_568.0), 0.05, (0.28, 0.28)),
                note(PULSE, (1_319.0, 1_319.0), 0.05, (0.28, 0.28)),
                note(PULSE, (1_568.0, 1_568.0), 0.14, (0.28, 0.0)),
            ]),
        ),
        // Two notes up a fourth: a game begins.
        (
            "start",
            centred(&[
                note(PULSE, (587.3, 587.3), 0.08, (0.28, 0.28)),
                note(PULSE, (784.0, 784.0), 0.14, (0.28, 0.0)),
            ]),
        ),
        // Two thin blips stepping down.
        (
            "pause",
            centred(&[
                note(THIN, (988.0, 988.0), 0.05, (0.24, 0.24)),
                note(THIN, (659.3, 659.3), 0.08, (0.24, 0.0)),
            ]),
        ),
        // The same blips stepping up.
        (
            "resume",
            centred(&[
                note(THIN, (659.3, 659.3), 0.05, (0.24, 0.24)),
                note(THIN, (988.0, 988.0), 0.08, (0.24, 0.0)),
            ]),
        ),
        // A slow walk down.
        (
            "over",
            centred(&[
                note(Triangle, (440.0, 440.0), 0.14, (0.42, 0.38)),
                note(Triangle, (392.0, 392.0), 0.14, (0.38, 0.38)),
                note(Triangle, (329.6, 329.6), 0.14, (0.38, 0.38)),
                note(Triangle, (261.6, 261.6), 0.32, (0.38, 0.0)),
            ]),
        ),
    ]
}
