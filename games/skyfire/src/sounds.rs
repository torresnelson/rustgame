//! The Skyfire sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    // Equal notes, one after another, at one volume, the last fading out.
    let tune = |wave: Wave, notes: &[f32], seconds: f32, volume: f32| {
        let last = notes.len() - 1;
        let notes: Vec<Note> = notes
            .iter()
            .enumerate()
            .map(|(i, &hz)| {
                let end = if i == last { 0.0 } else { volume };
                note(wave, (hz, hz), seconds, (volume, end))
            })
            .collect();
        render(&notes)
    };
    vec![
        // A soft, quick tick for every volley: it plays ten times a second.
        (
            "shot",
            render(&[note(THIN, (1800.0, 900.0), 0.035, (0.12, 0.0))]),
        ),
        // A tinny knock on armour that holds.
        (
            "hit",
            render(&[
                note(Wave::Noise, (3000.0, 1800.0), 0.03, (0.2, 0.1)),
                note(PULSE, (700.0, 500.0), 0.03, (0.15, 0.0)),
            ]),
        ),
        // A short burst of noise falling away.
        (
            "explosion",
            render(&[note(Wave::Noise, (1800.0, 250.0), 0.18, (0.35, 0.0))]),
        ),
        // An elite goes down: a heavier burst than an explosion, then a
        // low square falling away under it.
        (
            "elitedown",
            render(&[
                note(Wave::Noise, (2200.0, 150.0), 0.12, (0.4, 0.25)),
                note(SQUARE, (320.0, 70.0), 0.12, (0.25, 0.0)),
            ]),
        ),
        // A quick run up for an item.
        (
            "powerup",
            tune(PULSE, &[523.0, 659.0, 784.0, 1047.0, 1319.0], 0.04, 0.3),
        ),
        // An item for the run: a slow, bright climb on a soft bell, apart
        // from the quick pulse run of a pickup.
        (
            "item",
            render(&[
                note(Wave::Triangle, (392.0, 392.0), 0.08, (0.4, 0.4)),
                note(Wave::Triangle, (587.0, 587.0), 0.08, (0.4, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.08, (0.4, 0.4)),
                note(THIN, (1175.0, 1175.0), 0.06, (0.2, 0.2)),
                note(Wave::Triangle, (1568.0, 1568.0), 0.3, (0.45, 0.0)),
            ]),
        ),
        // The active goes off: a square sweep up into a bright ring.
        (
            "active",
            render(&[
                note(SQUARE, (300.0, 1200.0), 0.12, (0.35, 0.35)),
                note(Wave::Triangle, (1200.0, 1200.0), 0.08, (0.35, 0.0)),
            ]),
        ),
        // The active is charged: two thin blips going up.
        ("charged", tune(THIN, &[1319.0, 1760.0], 0.05, 0.25)),
        // Scrap picked up: one quiet, thin tick (it comes often).
        (
            "scrap",
            render(&[note(THIN, (2093.0, 2093.0), 0.03, (0.15, 0.0))]),
        ),
        // A ringing clang as the shield gives way.
        (
            "shield",
            render(&[
                note(SQUARE, (990.0, 660.0), 0.06, (0.3, 0.2)),
                note(Wave::Triangle, (660.0, 330.0), 0.14, (0.4, 0.0)),
            ]),
        ),
        // A deep, long blast with a low growl under it.
        (
            "bomb",
            render(&[
                note(Wave::Noise, (900.0, 120.0), 0.12, (0.45, 0.4)),
                note(Wave::Noise, (300.0, 50.0), 0.45, (0.4, 0.0)),
            ]),
        ),
        // A siren going up and down three times before a boss.
        (
            "warning",
            tune(
                SQUARE,
                &[660.0, 880.0, 660.0, 880.0, 660.0, 880.0],
                0.11,
                0.22,
            ),
        ),
        // The boss goes up in a long rumble, then a bright fanfare.
        (
            "bossdown",
            render(&[
                note(Wave::Noise, (1500.0, 100.0), 0.4, (0.45, 0.1)),
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.08, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.2, (0.3, 0.0)),
            ]),
        ),
        // The jet goes down: a crash and a falling whine.
        (
            "playerhit",
            render(&[
                note(Wave::Noise, (2000.0, 300.0), 0.15, (0.45, 0.3)),
                note(SQUARE, (400.0, 60.0), 0.3, (0.25, 0.0)),
            ]),
        ),
        // Bright chimes climbing to the octave.
        (
            "life",
            tune(Wave::Triangle, &[784.0, 988.0, 1175.0, 1568.0], 0.08, 0.45),
        ),
        // A slow walk down.
        (
            "over",
            render(&[
                note(SQUARE, (392.0, 392.0), 0.15, (0.3, 0.3)),
                note(SQUARE, (330.0, 330.0), 0.15, (0.3, 0.3)),
                note(SQUARE, (262.0, 262.0), 0.15, (0.3, 0.3)),
                note(SQUARE, (196.0, 110.0), 0.4, (0.3, 0.0)),
            ]),
        ),
        // Take-off: a quick climb (also the chime when sound comes back on).
        (
            "start",
            tune(PULSE, &[392.0, 523.0, 659.0, 784.0], 0.06, 0.3),
        ),
        // The route cards open: a soft chime of two triangle notes.
        (
            "route",
            render(&[
                note(Wave::Triangle, (659.0, 659.0), 0.08, (0.35, 0.35)),
                note(Wave::Triangle, (988.0, 988.0), 0.18, (0.35, 0.0)),
            ]),
        ),
        // A card is taken: one thin blip sliding up.
        (
            "pick",
            render(&[note(THIN, (880.0, 1760.0), 0.07, (0.25, 0.0))]),
        ),
        // The run is won: a long pulse fanfare, held at the top.
        (
            "victory",
            render(&[
                note(PULSE, (523.0, 523.0), 0.1, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.1, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.1, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.15, (0.32, 0.32)),
                note(PULSE, (784.0, 784.0), 0.08, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.35, (0.35, 0.0)),
            ]),
        ),
        // The chain reaches x2, x3, x4: three quick blips going up, each
        // tier higher than the last.
        ("chain2", tune(PULSE, &[660.0, 831.0, 988.0], 0.03, 0.25)),
        ("chain3", tune(PULSE, &[880.0, 1109.0, 1319.0], 0.03, 0.25)),
        ("chain4", tune(PULSE, &[1175.0, 1480.0, 1760.0], 0.03, 0.27)),
        // A long chain breaks: a soft, thin slide down, to inform without
        // nagging.
        (
            "chainbreak",
            render(&[note(THIN, (880.0, 220.0), 0.15, (0.15, 0.0))]),
        ),
        // The chain drops a tier: two soft falling notes, quieter than a
        // break, so a drop is heard but never nags.
        (
            "chaindrop",
            render(&[
                note(THIN, (660.0, 660.0), 0.05, (0.15, 0.12)),
                note(THIN, (494.0, 440.0), 0.05, (0.12, 0.0)),
            ]),
        ),
        // The boss gets away: the warning siren falling.
        (
            "escaped",
            tune(SQUARE, &[880.0, 660.0, 784.0, 587.0, 523.0], 0.09, 0.22),
        ),
        // A new best in the run: a bright triangle arpeggio going up.
        (
            "best",
            render(&[
                note(Wave::Triangle, (523.0, 523.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (659.0, 659.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1047.0, 1047.0), 0.2, (0.42, 0.0)),
            ]),
        ),
        // The next lap: the victory's last bar, an octave up.
        (
            "lap",
            render(&[
                note(PULSE, (1568.0, 1568.0), 0.08, (0.28, 0.28)),
                note(PULSE, (2093.0, 2093.0), 0.35, (0.3, 0.0)),
            ]),
        ),
        // A medal: three soft triangle notes going up.
        (
            "medal",
            tune(Wave::Triangle, &[784.0, 988.0, 1319.0], 0.1, 0.4),
        ),
        // A tally line counts up: one soft, short triangle tick.
        (
            "tally",
            render(&[note(Wave::Triangle, (1047.0, 1319.0), 0.03, (0.25, 0.0))]),
        ),
        // The danger rises: two low, quiet square notes going up a
        // fourth.
        ("dangerup", tune(SQUARE, &[196.0, 262.0], 0.1, 0.18)),
        // Two blips down to pause, two up to go on.
        ("pause", tune(THIN, &[880.0, 587.0], 0.06, 0.25)),
        ("resume", tune(THIN, &[587.0, 880.0], 0.06, 0.25)),
    ]
}
