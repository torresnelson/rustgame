//! The Pitch sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A short airy whoosh: the ball leaves the hand.
        (
            "pitch",
            render(&[note(Wave::Noise, (3000.0, 1200.0), 0.08, (0.12, 0.0))]),
        ),
        // A sharp crack with a ringing knock under it: the bat meets it.
        (
            "crack",
            render(&[
                note(Wave::Noise, (6000.0, 2500.0), 0.03, (0.45, 0.2)),
                note(SQUARE, (880.0, 440.0), 0.06, (0.3, 0.0)),
            ]),
        ),
        // A thin tick: a foul tip.
        (
            "foul",
            render(&[note(Wave::Noise, (4000.0, 3000.0), 0.03, (0.3, 0.0))]),
        ),
        // A dull pop: the ball into a glove.
        (
            "glove",
            render(&[
                note(Wave::Noise, (900.0, 300.0), 0.04, (0.4, 0.0)),
                note(Wave::Triangle, (180.0, 120.0), 0.04, (0.3, 0.0)),
            ]),
        ),
        // The umpire's strike call: two high blips.
        (
            "strike",
            render(&[
                note(THIN, (1175.0, 1175.0), 0.06, (0.25, 0.25)),
                note(THIN, (1568.0, 1568.0), 0.1, (0.25, 0.0)),
            ]),
        ),
        // A ball: one low blip.
        (
            "ball",
            render(&[note(THIN, (523.0, 523.0), 0.08, (0.22, 0.0))]),
        ),
        // Out: a firm note stepping down.
        (
            "out",
            render(&[
                note(PULSE, (659.0, 659.0), 0.07, (0.3, 0.3)),
                note(PULSE, (440.0, 440.0), 0.12, (0.3, 0.0)),
            ]),
        ),
        // Safe: a quick rising pair.
        (
            "safe",
            render(&[
                note(PULSE, (523.0, 523.0), 0.06, (0.28, 0.28)),
                note(PULSE, (784.0, 784.0), 0.1, (0.28, 0.0)),
            ]),
        ),
        // A soft swish: a throw across the field.
        (
            "throw",
            render(&[note(Wave::Noise, (2000.0, 900.0), 0.06, (0.15, 0.0))]),
        ),
        // A hollow thud: the ball hits the wall.
        (
            "fence",
            render(&[
                note(Wave::Noise, (500.0, 150.0), 0.08, (0.4, 0.0)),
                note(SQUARE, (110.0, 70.0), 0.08, (0.2, 0.0)),
            ]),
        ),
        // A bright three-note chime: a run scores.
        (
            "run",
            render(&[
                note(Wave::Triangle, (784.0, 784.0), 0.06, (0.35, 0.35)),
                note(Wave::Triangle, (988.0, 988.0), 0.06, (0.35, 0.35)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.14, (0.35, 0.0)),
            ]),
        ),
        // The crowd roars (a swelling noise) under a charge-up fanfare: a
        // home run.
        (
            "homerun",
            render(&[
                note(Wave::Noise, (700.0, 1400.0), 0.25, (0.05, 0.35)),
                note(PULSE, (392.0, 392.0), 0.09, (0.3, 0.3)),
                note(PULSE, (523.0, 523.0), 0.09, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.09, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.14, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.07, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.25, (0.3, 0.0)),
            ]),
        ),
        // A short organ-like sting: a strikeout, double or triple play.
        (
            "bigplay",
            render(&[
                note(SQUARE, (523.0, 523.0), 0.07, (0.25, 0.25)),
                note(SQUARE, (659.0, 659.0), 0.07, (0.25, 0.25)),
                note(SQUARE, (784.0, 784.0), 0.07, (0.25, 0.25)),
                note(SQUARE, (1047.0, 1047.0), 0.2, (0.25, 0.0)),
            ]),
        ),
        // A dull clunk and a sagging blip: a fielder boots it.
        (
            "error",
            render(&[
                note(Wave::Noise, (450.0, 200.0), 0.05, (0.35, 0.1)),
                note(PULSE, (233.0, 175.0), 0.14, (0.25, 0.0)),
            ]),
        ),
        // A falling whistle and a thump on the backstop: a wild pitch or
        // a passed ball.
        (
            "wild",
            render(&[
                note(Wave::Triangle, (1400.0, 500.0), 0.16, (0.3, 0.2)),
                note(Wave::Noise, (600.0, 200.0), 0.06, (0.35, 0.0)),
            ]),
        ),
        // A short organ call, three notes up: a new pitcher or a pinch
        // hitter.
        (
            "change",
            render(&[
                note(SQUARE, (392.0, 392.0), 0.07, (0.2, 0.2)),
                note(SQUARE, (494.0, 494.0), 0.07, (0.2, 0.2)),
                note(SQUARE, (587.0, 587.0), 0.16, (0.2, 0.0)),
            ]),
        ),
        // Two notes: a new half inning.
        (
            "half",
            render(&[
                note(Wave::Triangle, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(Wave::Triangle, (392.0, 392.0), 0.12, (0.3, 0.0)),
            ]),
        ),
        // A victory tune.
        (
            "win",
            render(&[
                note(Wave::Triangle, (523.0, 523.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (659.0, 659.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (1047.0, 1047.0), 0.15, (0.45, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.08, (0.4, 0.4)),
                note(Wave::Triangle, (1047.0, 1047.0), 0.3, (0.45, 0.0)),
            ]),
        ),
        // Falling notes: the game is lost.
        (
            "lose",
            render(&[
                note(PULSE, (392.0, 392.0), 0.14, (0.3, 0.3)),
                note(PULSE, (330.0, 330.0), 0.14, (0.3, 0.3)),
                note(PULSE, (262.0, 262.0), 0.3, (0.3, 0.0)),
            ]),
        ),
        // Two notes up: a game begins.
        (
            "start",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.12, (0.3, 0.0)),
            ]),
        ),
        // A bright coin chime, two notes up: a rating bought.
        (
            "cash",
            render(&[
                note(Wave::Triangle, (988.0, 988.0), 0.05, (0.3, 0.3)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.14, (0.3, 0.0)),
            ]),
        ),
        // A low buzz: not enough cash, or the name will not do.
        (
            "nope",
            render(&[note(PULSE, (147.0, 131.0), 0.12, (0.25, 0.0))]),
        ),
        // A menu click.
        (
            "click",
            render(&[note(THIN, (880.0, 880.0), 0.03, (0.2, 0.0))]),
        ),
        // Two thin blips stepping down.
        (
            "pause",
            render(&[
                note(THIN, (988.0, 988.0), 0.05, (0.25, 0.25)),
                note(THIN, (659.0, 659.0), 0.08, (0.25, 0.0)),
            ]),
        ),
        // The same blips stepping up.
        (
            "resume",
            render(&[
                note(THIN, (659.0, 659.0), 0.05, (0.25, 0.25)),
                note(THIN, (988.0, 988.0), 0.08, (0.25, 0.0)),
            ]),
        ),
    ]
}
