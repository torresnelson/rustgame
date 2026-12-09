//! The Skyfire sound effects, synthesised at start-up (see the `sfx` crate),
//! and the name each field [`Sound`] plays ([`sound_name`]).

use sfx::{Note, Wave, render};
use skyfire_core::Sound;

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
    // Notes played together: each list rendered, then summed.
    let layer = |parts: &[&[Note]]| {
        let parts: Vec<Vec<f32>> = parts.iter().map(|notes| render(notes)).collect();
        let len = parts.iter().map(Vec::len).max().unwrap_or(0);
        (0..len)
            .map(|i| parts.iter().filter_map(|p| p.get(i)).sum::<f32>())
            .collect::<Vec<f32>>()
    };
    vec![
        // A quick tick for every volley: it plays ten times a second, so
        // it stays short and thin, but 3 dB over every music loop above
        // 300 Hz (round four's mix; 0.12 before).
        (
            "shot",
            render(&[note(THIN, (1800.0, 900.0), 0.035, (0.17, 0.0))]),
        ),
        // The RAY's two bolts: a thin, high zip falling less than the
        // shot's, over a steady hollow buzz a little under it (the second
        // bolt). Higher and shorter than the shot, a "tsiu" to the FAN's
        // "tick", well over the music's 800 Hz ceiling.
        (
            "ray",
            layer(&[
                &[note(THIN, (2400.0, 1400.0), 0.03, (0.15, 0.0))],
                &[note(SQUARE, (1200.0, 1200.0), 0.03, (0.06, 0.0))],
            ]),
        ),
        // The HOUND's darts: a soft triangle chirp going up, a "seeking"
        // sound, rounder and lower than the shot and the RAY.
        (
            "hound",
            render(&[note(Wave::Triangle, (700.0, 1000.0), 0.045, (0.18, 0.0))]),
        ),
        // A shot the plate ate: a bright, ringing pulse ping over a tick
        // of noise, metal on metal, higher and shorter than the hit's
        // knock. It can come 15 times a second under FAN fire, so it
        // sits 2 dB under the plan's sketch (0.2), still 6 dB over the
        // music on a phone.
        (
            "clink",
            layer(&[
                &[note(PULSE, (3200.0, 2900.0), 0.025, (0.16, 0.0))],
                &[note(Wave::Noise, (6000.0, 4000.0), 0.02, (0.08, 0.0))],
            ]),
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
        // A hangar bay lights up: a short triangle arpeggio climbing an
        // octave (C E G C), soft, over in under 0.3 s.
        (
            "lit",
            tune(Wave::Triangle, &[523.0, 659.0, 784.0, 1047.0], 0.07, 0.28),
        ),
        // A hangar panel opens: one thin blip sliding up a fifth; it
        // closes with the same blip sliding down.
        (
            "open",
            render(&[note(THIN, (660.0, 990.0), 0.05, (0.14, 0.0))]),
        ),
        (
            "close",
            render(&[note(THIN, (990.0, 660.0), 0.05, (0.14, 0.0))]),
        ),
    ]
}

/// The sound (in [`sounds`]) for something on the field, if it
/// has one (the victory has its jingle instead).
pub fn sound_name(sound: Sound) -> Option<&'static str> {
    Some(match sound {
        Sound::Shot => "shot",
        Sound::Ray => "ray",
        Sound::Hound => "hound",
        Sound::Clink => "clink",
        Sound::Hit => "hit",
        Sound::Explosion => "explosion",
        Sound::EliteDown => "elitedown",
        Sound::PowerUp => "powerup",
        Sound::ShieldHit => "shield",
        Sound::Bomb => "bomb",
        Sound::BossWarning => "warning",
        Sound::BossDown => "bossdown",
        Sound::PlayerHit => "playerhit",
        Sound::ExtraLife => "life",
        Sound::Item => "item",
        Sound::Active => "active",
        Sound::Charged => "charged",
        Sound::Scrap => "scrap",
        Sound::Route => "route",
        Sound::Pick => "pick",
        Sound::Gate => return None,
        Sound::Boon => "item",
        Sound::Bank => "life",
        Sound::Dive => "pick",
        // Round sixteen's sounds are named by the sound track (none is
        // made before then).
        Sound::Fracture
        | Sound::PhaseBreak
        | Sound::NoHit
        | Sound::Armour
        | Sound::WardenWarning
        | Sound::Tell
        | Sound::Synergy => return None,
        Sound::ChainUp(2) => "chain2",
        Sound::ChainUp(3) => "chain3",
        Sound::ChainUp(_) => "chain4",
        Sound::ChainBreak => "chainbreak",
        Sound::ChainDrop(_) => "chaindrop",
        Sound::DangerUp => "dangerup",
        Sound::BossEscaped => "escaped",
    })
}

#[cfg(test)]
mod tests {
    use sfx::{SAMPLE_RATE, band_rms, crossings_per_second, db, peak, rms};

    /// A sound's samples by name.
    fn get(name: &str) -> Vec<f32> {
        super::sounds()
            .into_iter()
            .find(|&(n, _)| n == name)
            .map(|(_, samples)| samples)
            .unwrap_or_else(|| panic!("no sound {name}"))
    }

    /// The stage loop at tempo step 3 at its full volume (before any
    /// ducking): the loop the plan measures the new sounds over.
    fn stage3() -> Vec<f32> {
        let (song, mix) = crate::music::stage(3);
        sfx::music::render_mixed(&song, &mix)
    }

    /// Prints each gun sound's length, peak, RMS and phone band against
    /// `shot`, its neighbours and `stage@3`:
    /// `cargo test -p skyfire --release gun_sounds_probe -- --ignored --nocapture`.
    /// With `SKYFIRE_SOUND_WAVS` set to a folder, also writes each gun
    /// firing ten times a second over four seconds of `stage@3` (the
    /// clink 15 times a second over the FAN's shot) to listen to.
    #[test]
    #[ignore = "prints measurements"]
    fn gun_sounds_probe() {
        let music = stage3();
        if let Some(dir) = std::env::var_os("SKYFIRE_SOUND_WAVS") {
            let seconds = 4 * SAMPLE_RATE as usize;
            let over = |hits: &[(&str, usize)]| {
                let mut mix = music[..seconds].to_vec();
                for &(name, every) in hits {
                    let x = get(name);
                    for start in (0..seconds).step_by(every) {
                        for (out, s) in mix[start..].iter_mut().zip(&x) {
                            *out += s;
                        }
                    }
                }
                sfx::wav_bytes(&mix)
            };
            let tenth = SAMPLE_RATE as usize / 10;
            let dir = std::path::Path::new(&dir);
            for name in ["shot", "ray", "hound"] {
                std::fs::write(dir.join(format!("{name}.wav")), over(&[(name, tenth)])).unwrap();
            }
            let clink = over(&[("shot", tenth), ("clink", SAMPLE_RATE as usize / 15)]);
            std::fs::write(dir.join("clink.wav"), clink).unwrap();
        }
        let band = level(&music);
        println!("stage@3 phone band {band:.1} dBFS");
        println!("| Sound | s | peak | RMS dBFS | phone dBFS | over stage@3 | crossings/s |");
        for name in [
            "shot",
            "ray",
            "hound",
            "clink",
            "hit",
            "scrap",
            "explosion",
            "countdown",
        ] {
            let x = get(name);
            println!(
                "| {name} | {:.3} | {:.3} | {:.1} | {:.1} | {:+.1} | {:.0} |",
                x.len() as f32 / SAMPLE_RATE as f32,
                peak(&x),
                db(rms(&x)),
                level(&x),
                level(&x) - band,
                crossings_per_second(&x),
            );
        }
    }

    /// Samples' phone band (RMS above 300 Hz, what a phone speaker
    /// plays), in dBFS.
    fn level(samples: &[f32]) -> f32 {
        db(band_rms(samples, 300.0))
    }

    /// A sound's phone band by name, in dBFS.
    fn phone(name: &str) -> f32 {
        level(&get(name))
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

    /// Pitch movement: zero crossings per second of the second half over
    /// the first's (over 1 rises, under 1 falls).
    fn glide(samples: &[f32]) -> f32 {
        let (first, second) = samples.split_at(samples.len() / 2);
        crossings_per_second(second) / crossings_per_second(first)
    }

    #[test]
    fn the_gun_sounds_are_short_ticks_over_the_music() {
        // The RAY's and HOUND's volleys play up to ten times a second,
        // like the FAN's shot: each is over before the next, as quiet as
        // the shot within 1.5 dB on a phone, at least 3 dB over stage@3
        // there (the shot's lead, round four), and 3 dB under the cues
        // that matter.
        let band = level(&stage3());
        let shot = phone("shot");
        let gap = skyfire_core::FIRE_COOLDOWN as f32 / 60.0;
        for name in ["ray", "hound"] {
            let x = get(name);
            let seconds = x.len() as f32 / SAMPLE_RATE as f32;
            assert!(seconds < gap, "{name} lasts {seconds} s");
            assert!(peak(&x) <= 0.25, "{name} peak {}", peak(&x));
            assert!(x[x.len() - 1].abs() < 1e-3, "{name} ends at rest");
            let own = phone(name);
            assert!(
                (own - shot).abs() <= 1.5,
                "{name} {own:.1} dB against the shot's {shot:.1}"
            );
            assert!(
                own - band >= 3.0,
                "{name} {:+.1} dB over stage@3",
                own - band
            );
            for cue in ["hit", "explosion", "playerhit", "countdown"] {
                let other = phone(cue);
                assert!(
                    other - own >= 3.0,
                    "{name} {own:.1} dB, not 3 dB under {cue} {other:.1}"
                );
            }
        }
    }

    #[test]
    fn the_clink_is_heard_over_the_music_and_under_the_hit() {
        // Plating ate a hit: at most once in 4 steps, so short; 6 dB over
        // stage@3 on a phone, like the gameplay cues, and under the hit,
        // the knock of a shot that does its full damage.
        let x = get("clink");
        let seconds = x.len() as f32 / SAMPLE_RATE as f32;
        assert!(seconds <= 4.0 / 60.0, "clink lasts {seconds} s");
        assert!(peak(&x) <= 0.45, "clink peak {}", peak(&x));
        assert!(x[x.len() - 1].abs() < 1e-3, "clink ends at rest");
        let (own, band, hit) = (phone("clink"), level(&stage3()), phone("hit"));
        assert!(
            own - band >= 6.0,
            "clink {:+.1} dB over stage@3",
            own - band
        );
        assert!(
            hit - own >= 1.0,
            "clink {own:.1} dB against the hit's {hit:.1}"
        );
    }

    #[test]
    fn the_three_guns_sound_apart() {
        // Brightness (zero crossings) climbs HOUND, FAN, RAY, clink by at
        // least a fifth each, and the HOUND's chirp rises where the FAN's
        // and the RAY's zips fall.
        let order = ["hound", "shot", "ray", "clink"];
        let bright = order.map(|name| crossings_per_second(&get(name)));
        for (pair, names) in bright.windows(2).zip(order.windows(2)) {
            assert!(
                pair[1] >= 1.2 * pair[0],
                "{} {:.0} not a fifth brighter than {} {:.0}",
                names[1],
                pair[1],
                names[0],
                pair[0]
            );
        }
        assert!(glide(&get("hound")) > 1.1, "hound {}", glide(&get("hound")));
        for name in ["shot", "ray"] {
            assert!(glide(&get(name)) < 0.95, "{name} {}", glide(&get(name)));
        }
    }

    #[test]
    fn the_hangar_sounds_are_short_soft_and_go_their_way() {
        let seconds = |name: &str| get(name).len() as f32 / SAMPLE_RATE as f32;
        // A bay lights: a short climbing chime; a panel opens and closes
        // with a thin blip up and down. None as loud as take-off, and
        // the blips under the music's own loudest notes' peak.
        assert!(seconds("lit") <= 0.32, "lit lasts {}", seconds("lit"));
        assert!(glide(&get("lit")) > 1.1, "lit rises");
        for name in ["open", "close"] {
            assert!(seconds(name) <= 0.06, "{name} lasts {}", seconds(name));
            assert!(peak(&get(name)) <= 0.16, "{name} peak");
        }
        assert!(glide(&get("open")) > 1.05, "open rises");
        assert!(glide(&get("close")) < 0.95, "close falls");
        let start = peak(&get("start"));
        for name in ["lit", "open", "close"] {
            assert!(peak(&get(name)) < start, "{name} under take-off");
            // Phone band: heard on a phone speaker.
            assert!(phone(name) > -40.0, "{name} {:.1} dB", phone(name));
        }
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
