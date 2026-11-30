//! The Hoops sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A short low thud: the ball hits the floor in a dribble (often,
        // so tiny and soft).
        (
            "dribble",
            render(&[
                note(Wave::Triangle, (150.0, 90.0), 0.03, (0.3, 0.0)),
                note(Wave::Noise, (300.0, 200.0), 0.012, (0.08, 0.0)),
            ]),
        ),
        // A quick soft rise: a player leaves the floor.
        (
            "jump",
            render(&[note(THIN, (300.0, 600.0), 0.05, (0.12, 0.0))]),
        ),
        // A breathy lift: the ball leaves the hands on a shot.
        (
            "shoot",
            render(&[
                note(Wave::Noise, (2000.0, 3000.0), 0.06, (0.1, 0.0)),
                note(Wave::Triangle, (440.0, 660.0), 0.06, (0.15, 0.0)),
            ]),
        ),
        // A snappy blip: a pass.
        (
            "pass",
            render(&[note(PULSE, (880.0, 660.0), 0.04, (0.18, 0.0))]),
        ),
        // Soft hiss falling away, a bright ping on top: nothing but net.
        (
            "swish",
            render(&[
                note(Wave::Noise, (6000.0, 2500.0), 0.16, (0.22, 0.0)),
                note(Wave::Triangle, (1320.0, 1760.0), 0.1, (0.18, 0.0)),
            ]),
        ),
        // Two clashing squares, a hard clang off the iron.
        (
            "rim",
            render(&[
                note(SQUARE, (1046.0, 990.0), 0.03, (0.25, 0.2)),
                note(PULSE, (740.0, 700.0), 0.09, (0.22, 0.0)),
            ]),
        ),
        // A dull wooden knock: off the backboard.
        (
            "board",
            render(&[
                note(Wave::Noise, (900.0, 400.0), 0.03, (0.3, 0.1)),
                note(Wave::Triangle, (220.0, 180.0), 0.06, (0.25, 0.0)),
            ]),
        ),
        // A crash and a rumble with a rising shout: the slam dunk.
        (
            "dunk",
            render(&[
                note(Wave::Noise, (1800.0, 300.0), 0.12, (0.45, 0.2)),
                note(SQUARE, (110.0, 60.0), 0.14, (0.3, 0.1)),
                note(PULSE, (392.0, 784.0), 0.16, (0.3, 0.0)),
            ]),
        ),
        // A quick climb: the ball is taken.
        (
            "steal",
            render(&[
                note(PULSE, (523.0, 523.0), 0.04, (0.25, 0.25)),
                note(PULSE, (784.0, 1046.0), 0.07, (0.25, 0.0)),
            ]),
        ),
        // A slap and a drop: a shot swatted away.
        (
            "block",
            render(&[
                note(Wave::Noise, (2500.0, 800.0), 0.04, (0.4, 0.1)),
                note(SQUARE, (330.0, 165.0), 0.1, (0.25, 0.0)),
            ]),
        ),
        // A loose ball thumping on the floor.
        (
            "bounce",
            render(&[note(Wave::Triangle, (120.0, 70.0), 0.05, (0.3, 0.0))]),
        ),
        // The long flat horn at the end of a quarter.
        (
            "buzzer",
            render(&[
                note(SQUARE, (196.0, 196.0), 0.5, (0.3, 0.28)),
                note(SQUARE, (196.0, 196.0), 0.08, (0.28, 0.0)),
            ]),
        ),
        // A trilled whistle: the shot clock ran out.
        (
            "whistle",
            render(&[
                note(THIN, (2637.0, 2637.0), 0.06, (0.2, 0.2)),
                note(THIN, (2349.0, 2349.0), 0.06, (0.2, 0.2)),
                note(THIN, (2637.0, 2637.0), 0.12, (0.2, 0.0)),
            ]),
        ),
        // A fast arpeggio up: a player catches fire.
        (
            "hot",
            render(&[
                note(PULSE, (523.0, 523.0), 0.05, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.05, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.05, (0.3, 0.3)),
                note(PULSE, (1046.0, 1046.0), 0.05, (0.3, 0.3)),
                note(Wave::Noise, (3000.0, 1500.0), 0.15, (0.2, 0.0)),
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
        // A short fanfare: the game is won.
        (
            "win",
            render(&[
                note(Wave::Triangle, (523.0, 523.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (659.0, 659.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (1046.0, 1046.0), 0.3, (0.45, 0.0)),
            ]),
        ),
        // Three notes falling: the run is over.
        (
            "lose",
            render(&[
                note(PULSE, (392.0, 392.0), 0.12, (0.3, 0.3)),
                note(PULSE, (330.0, 330.0), 0.12, (0.3, 0.3)),
                note(PULSE, (262.0, 220.0), 0.3, (0.3, 0.0)),
            ]),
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
