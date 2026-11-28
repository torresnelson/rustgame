//! The crates sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A soft footstep: the most frequent sound, so the shortest.
        (
            "step",
            render(&[note(Wave::Triangle, (220.0, 180.0), 0.035, (0.3, 0.0))]),
        ),
        // A wooden scrape: noise over a low pulse.
        (
            "push",
            render(&[
                note(Wave::Noise, (700.0, 400.0), 0.05, (0.2, 0.1)),
                note(PULSE, (130.0, 110.0), 0.04, (0.25, 0.0)),
            ]),
        ),
        // A crate on its goal: two bright rising chimes.
        (
            "goal",
            render(&[
                note(Wave::Triangle, (784.0, 784.0), 0.05, (0.45, 0.35)),
                note(Wave::Triangle, (1175.0, 1175.0), 0.09, (0.4, 0.0)),
            ]),
        ),
        // Into a wall: a dull low thud.
        (
            "bump",
            render(&[note(PULSE, (90.0, 60.0), 0.05, (0.25, 0.0))]),
        ),
        // Taking a move back: a quick falling blip.
        (
            "undo",
            render(&[note(THIN, (660.0, 330.0), 0.06, (0.25, 0.0))]),
        ),
        // Level solved: a major arpeggio up to the octave.
        (
            "solved",
            render(&[
                note(THIN, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(THIN, (659.0, 659.0), 0.08, (0.3, 0.3)),
                note(THIN, (784.0, 784.0), 0.08, (0.3, 0.3)),
                note(THIN, (1047.0, 1047.0), 0.25, (0.3, 0.0)),
            ]),
        ),
    ]
}
