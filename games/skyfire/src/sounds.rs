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
        // A quick tick for every volley: it plays ten times a second, so
        // it stays short and thin, but 3 dB over every music loop above
        // 300 Hz (round four's mix; 0.12 before).
        (
            "shot",
            render(&[note(THIN, (1800.0, 900.0), 0.035, (0.17, 0.0))]),
        ),
        // A tinny knock on armour that holds, 2 dB up in round four so
        // it sits over the boss's final loop.
        (
            "hit",
            render(&[
                note(Wave::Noise, (3000.0, 1800.0), 0.03, (0.25, 0.126)),
                note(PULSE, (700.0, 500.0), 0.03, (0.19, 0.0)),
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
        // The biggest blast in the game: a bright crack, a pulse falling
        // through the band a phone speaker plays, then the low growl for
        // headphones. Round five: 1.5 dB over every other impact above
        // 300 Hz (-19.8 dB before, mostly under 120 Hz).
        (
            "bomb",
            render(&[
                note(Wave::Noise, (3200.0, 900.0), 0.09, (0.45, 0.43)),
                note(PULSE, (560.0, 120.0), 0.2, (0.43, 0.4)),
                note(Wave::Noise, (300.0, 50.0), 0.27, (0.4, 0.0)),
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
        // The chain reaches x2, x3, x5: three quick blips going up, each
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
        // The last three seconds of the salvage or the dock: one short,
        // thin beep a second, cut off rather than faded, high over the
        // music (B5, the fifth of the game's E) and apart from the scrap
        // tick and the charged blips by its pitch and its blunt end.
        (
            "countdown",
            render(&[note(THIN, (988.0, 988.0), 0.08, (0.3, 0.15))]),
        ),
        // Two blips down to pause, two up to go on.
        ("pause", tune(THIN, &[880.0, 587.0], 0.06, 0.25)),
        ("resume", tune(THIN, &[587.0, 880.0], 0.06, 0.25)),
        // A tap in the moat round the mode chip: a soft, short "not
        // there" blip, quieter and shorter than the pause's.
        (
            "nudge",
            render(&[note(THIN, (440.0, 392.0), 0.04, (0.15, 0.0))]),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use sfx::{SAMPLE_RATE, band_rms, db, peak};

    /// A sound's phone band (RMS above 300 Hz, what a phone speaker
    /// plays), in dBFS.
    fn phone(name: &str) -> f32 {
        let sounds = super::sounds();
        let (_, samples) = sounds.iter().find(|(n, _)| *n == name).unwrap();
        db(band_rms(samples, 300.0))
    }

    #[test]
    fn the_bomb_is_the_loudest_impact_on_a_phone() {
        let bomb = phone("bomb");
        assert!(bomb >= -14.0, "bomb phone band {bomb:.1} dB, under -14.0");
        for other in ["explosion", "elitedown", "playerhit"] {
            let level = phone(other);
            assert!(
                bomb >= level + 1.5,
                "bomb {bomb:.1} dB, not 1.5 dB over {other} {level:.1} dB"
            );
        }
        let sounds = super::sounds();
        let (_, samples) = sounds.iter().find(|(n, _)| *n == "bomb").unwrap();
        assert!(peak(samples) <= 0.45, "bomb peak {}", peak(samples));
        let seconds = samples.len() as f32 / SAMPLE_RATE as f32;
        assert!(seconds <= 0.6, "bomb lasts {seconds} s");
    }

    #[test]
    fn the_nudge_is_softer_and_shorter_than_the_pause() {
        let sounds = super::sounds();
        let get = |name: &str| &sounds.iter().find(|(n, _)| *n == name).unwrap().1;
        let (nudge, pause) = (get("nudge"), get("pause"));
        assert!(nudge.len() < pause.len());
        assert!(peak(nudge) < peak(pause), "{} {}", peak(nudge), peak(pause));
    }
}
