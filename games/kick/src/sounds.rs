//! The Kick sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A soft thud: a pass or a touch (often, so short).
        (
            "kick",
            render(&[
                note(Wave::Noise, (900.0, 300.0), 0.03, (0.25, 0.0)),
                note(Wave::Triangle, (220.0, 140.0), 0.03, (0.3, 0.0)),
            ]),
        ),
        // A harder smack with a whoosh after it: a shot.
        (
            "shot",
            render(&[
                note(Wave::Noise, (2400.0, 600.0), 0.04, (0.4, 0.15)),
                note(SQUARE, (330.0, 110.0), 0.05, (0.25, 0.0)),
                note(Wave::Noise, (3000.0, 1200.0), 0.08, (0.1, 0.0)),
            ]),
        ),
        // A scrape of grass: a slide tackle or the ball won.
        (
            "tackle",
            render(&[note(Wave::Noise, (500.0, 1500.0), 0.12, (0.3, 0.0))]),
        ),
        // A dull slap into the gloves.
        (
            "save",
            render(&[
                note(Wave::Noise, (1200.0, 200.0), 0.05, (0.35, 0.0)),
                note(PULSE, (196.0, 147.0), 0.06, (0.2, 0.0)),
            ]),
        ),
        // A bright clang falling away: off the post.
        (
            "post",
            render(&[
                note(Wave::Triangle, (1568.0, 1480.0), 0.12, (0.4, 0.1)),
                note(Wave::Triangle, (1480.0, 1400.0), 0.18, (0.1, 0.0)),
            ]),
        ),
        // A hollow knock: off the boards.
        (
            "board",
            render(&[note(SQUARE, (160.0, 90.0), 0.06, (0.25, 0.0))]),
        ),
        // A short trill high up: the referee's whistle at a kick-off.
        (
            "whistle",
            render(&[
                note(THIN, (2637.0, 2794.0), 0.06, (0.25, 0.25)),
                note(THIN, (2637.0, 2794.0), 0.06, (0.25, 0.25)),
                note(THIN, (2637.0, 2637.0), 0.12, (0.25, 0.0)),
            ]),
        ),
        // Two short blasts and a long one: half time or full time.
        (
            "long whistle",
            render(&[
                note(THIN, (2637.0, 2794.0), 0.1, (0.25, 0.2)),
                Note::rest(0.06),
                note(THIN, (2637.0, 2794.0), 0.1, (0.25, 0.2)),
                Note::rest(0.06),
                note(THIN, (2637.0, 2700.0), 0.45, (0.25, 0.0)),
            ]),
        ),
        // The crowd roars (rising noise) over a fanfare up: we scored.
        (
            "goal",
            render(&[
                note(Wave::Noise, (600.0, 1800.0), 0.12, (0.15, 0.35)),
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.08, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.2, (0.3, 0.0)),
                note(Wave::Noise, (1800.0, 900.0), 0.2, (0.3, 0.0)),
            ]),
        ),
        // A falling groan of noise and two low notes: they scored.
        (
            "against",
            render(&[
                note(Wave::Noise, (1200.0, 300.0), 0.25, (0.3, 0.05)),
                note(PULSE, (330.0, 330.0), 0.12, (0.25, 0.25)),
                note(PULSE, (247.0, 247.0), 0.2, (0.25, 0.0)),
            ]),
        ),
        // Two notes up: a match begins.
        (
            "start",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.12, (0.3, 0.0)),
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
        // A bugle-like fanfare: a match won, on to the next level.
        (
            "win",
            render(&[
                note(Wave::Triangle, (392.0, 392.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (523.0, 523.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (659.0, 659.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.12, (0.45, 0.4)),
                note(Wave::Triangle, (659.0, 659.0), 0.08, (0.4, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.3, (0.45, 0.0)),
            ]),
        ),
        // The same note twice, then lower: a draw.
        (
            "draw",
            render(&[
                note(PULSE, (392.0, 392.0), 0.1, (0.3, 0.3)),
                Note::rest(0.04),
                note(PULSE, (392.0, 392.0), 0.1, (0.3, 0.3)),
                note(PULSE, (330.0, 330.0), 0.2, (0.3, 0.0)),
            ]),
        ),
        // Falling notes: the match is lost and the run with it.
        (
            "lose",
            render(&[
                note(PULSE, (392.0, 392.0), 0.12, (0.3, 0.3)),
                note(PULSE, (330.0, 330.0), 0.12, (0.3, 0.3)),
                note(PULSE, (262.0, 262.0), 0.12, (0.3, 0.3)),
                note(PULSE, (196.0, 180.0), 0.3, (0.3, 0.0)),
            ]),
        ),
    ]
}
