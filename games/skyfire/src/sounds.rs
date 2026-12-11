//! The Skyfire sound effects, synthesised at start-up (see the `sfx` crate),
//! and the name each field [`Sound`] plays ([`sound_name`], or
//! [`field_sound`] for the gate's rising stinger).

use sfx::{Note, Wave, render};
use skyfire_core::{Field, Sound};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// The gate stinger's names, one a rung: gate 1 plays `gate`, each
/// later gate a semitone higher, up to an octave at gate 13 and after
/// ([`gate_sound`]; round sixteen's pitch ladder).
pub const GATE_SOUNDS: [&str; 13] = [
    "gate", "gate2", "gate3", "gate4", "gate5", "gate6", "gate7", "gate8", "gate9", "gate10",
    "gate11", "gate12", "gate13",
];

/// The gate stinger at gate `number` (1 first): a semitone higher each
/// gate, capped at an octave.
pub fn gate_sound(number: u32) -> &'static str {
    let rung = number.saturating_sub(1) as usize;
    GATE_SOUNDS[rung.min(GATE_SOUNDS.len() - 1)]
}

/// `notes` rendered with each pulse's DC taken out: a pulse narrower
/// than half sits mostly on one side of zero (a 25 % pulse averages
/// half its volume), a thump a phone speaker cannot play that eats
/// headroom. Its envelope (the same note at duty 1, a steady level) is
/// scaled by the pulse's mean and taken away, which leaves the same
/// tone centred on zero (its peak 1.5 times the volume for a 25 %
/// pulse). Round sixteen's sounds use it, made for a
/// phone (G17: under 5 % of their energy below 120 Hz).
fn centred(notes: &[Note]) -> Vec<f32> {
    let level: Vec<Note> = notes
        .iter()
        .map(|n| match n.wave {
            Wave::Square { duty } => {
                let mean = 2.0 * duty - 1.0;
                Note::new(
                    Wave::Square { duty: 1.0 },
                    n.hz,
                    n.seconds,
                    (n.volume.0 * mean, n.volume.1 * mean),
                )
            }
            _ => Note::rest(n.seconds),
        })
        .collect();
    render(notes)
        .into_iter()
        .zip(render(&level))
        .map(|(x, dc)| x - dc)
        .collect()
}

/// Several voices of [`centred`] notes played together, summed.
fn chord(parts: &[&[Note]]) -> Vec<f32> {
    let parts: Vec<Vec<f32>> = parts.iter().map(|notes| centred(notes)).collect();
    let len = parts.iter().map(Vec::len).max().unwrap_or(0);
    (0..len)
        .map(|i| parts.iter().filter_map(|p| p.get(i)).sum::<f32>())
        .collect()
}

/// A note `semitones` above `hz`.
fn up(hz: f32, semitones: u32) -> f32 {
    hz * 2f32.powf(semitones as f32 / 12.0)
}

/// The gate stinger `semitones` over gate 1's: three rising notes, a
/// fifth then a fourth (E5 B5 E6 at gate 1), the top one ringing with
/// a quiet pulse an octave over it, 0.45 s.
fn gate_stinger(semitones: u32) -> Vec<f32> {
    let note = Note::new;
    let [low, mid, top] = [659.3, 987.8, 1318.5].map(|hz| up(hz, semitones));
    chord(&[
        &[
            note(SQUARE, (low, low), 0.08, (0.3, 0.3)),
            note(SQUARE, (mid, mid), 0.08, (0.3, 0.3)),
            note(SQUARE, (top, top), 0.29, (0.32, 0.0)),
        ],
        &[
            Note::rest(0.16),
            note(PULSE, (2.0 * top, 2.0 * top), 0.2, (0.08, 0.0)),
        ],
    ])
}

/// Seconds `nohitlost` waits before its notes: the head of the hit
/// that put the lamp out is past by then (the `playerhit` crash: its
/// noise and the head of its whine; the shield's clang is over), so
/// the lamp is heard going out. A bomb is louder for longer: losing
/// NO-HIT to a bomb is the pilot's own doing.
pub const NO_HIT_LOST_DELAY: f32 = 0.2;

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
        // A two-tone siren before a boss, four times high and low (B5
        // and F#5, the fifth and the second of the game's E), hollow and
        // even, made for a phone (round sixteen; 660 and 880 Hz three
        // times before).
        (
            "warning",
            centred(
                &[987.8, 740.0]
                    .repeat(4)
                    .iter()
                    .enumerate()
                    .map(|(i, &hz)| {
                        let end = if i == 7 { 0.0 } else { 0.27 };
                        note(SQUARE, (hz, hz), 0.1, (0.27, end))
                    })
                    .collect::<Vec<_>>(),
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
        // Round sixteen's key moments, made for a phone speaker: every
        // note at 500 Hz or over, pulses centred on zero (`centred`),
        // nothing deep (G17).
        //
        // BANK: the run is cashed in. A quick E major run up on a pulse
        // (E5 G#5 B5), then a bell on E6 with a soft fifth over it that
        // rings on: a till, apart from the extra ship's triangle climb.
        (
            "bank",
            chord(&[
                &[
                    note(PULSE, (659.3, 659.3), 0.07, (0.28, 0.28)),
                    note(PULSE, (830.6, 830.6), 0.07, (0.28, 0.28)),
                    note(PULSE, (987.8, 987.8), 0.07, (0.28, 0.28)),
                    note(Wave::Triangle, (1318.5, 1318.5), 0.39, (0.32, 0.0)),
                ],
                &[
                    Note::rest(0.21),
                    note(SQUARE, (1975.5, 1975.5), 0.3, (0.12, 0.0)),
                ],
            ]),
        ),
        // DIVE: down into the next zone. A pulse sweeping from 1 400 to
        // 500 Hz with a soft hollow square a fifth over it, then a hiss
        // of high noise as the jump takes, 0.35 s: a plunge, apart from
        // the card pick's thin blip up.
        (
            "dive",
            chord(&[
                &[
                    note(PULSE, (1400.0, 500.0), 0.25, (0.25, 0.22)),
                    note(Wave::Noise, (9000.0, 5000.0), 0.1, (0.26, 0.0)),
                ],
                &[note(SQUARE, (2100.0, 750.0), 0.25, (0.06, 0.0))],
            ]),
        ),
        // A fracture is taken: something breaks. A crack of high noise,
        // then a hollow fall of a minor second (A5 to G#5), the second
        // note thinning away, 0.3 s.
        (
            "fracture",
            centred(&[
                note(Wave::Noise, (9000.0, 5000.0), 0.05, (0.4, 0.3)),
                note(SQUARE, (880.0, 880.0), 0.1, (0.32, 0.3)),
                note(PULSE, (830.6, 830.6), 0.15, (0.28, 0.0)),
            ]),
        ),
        // Round sixteen's long boss (phase 2), made the same way.
        //
        // PHASE: a boss line is crossed and its fire stops. A hollow
        // slide up an octave (E5 to E6), then E6 held a breath with a
        // soft pulse a fifth over it, 0.2 s: a door kicked in, rising
        // where the escape's siren falls.
        (
            "phase",
            chord(&[
                &[
                    note(SQUARE, (659.3, 1318.5), 0.06, (0.3, 0.3)),
                    note(SQUARE, (1318.5, 1318.5), 0.14, (0.3, 0.0)),
                ],
                &[
                    Note::rest(0.06),
                    note(PULSE, (1975.5, 1975.5), 0.12, (0.08, 0.0)),
                ],
            ]),
        ),
        // NO-HIT: a phase cleared clean. A bright E major arpeggio of
        // four quick hollow notes up two octaves' top (E6 G#6 B6 E7),
        // the last ringing, 0.3 s: higher and rounder than the item
        // pickup's pulse run, and in the game's E.
        (
            "nohit",
            centred(&[
                note(SQUARE, (1318.5, 1318.5), 0.055, (0.27, 0.27)),
                note(SQUARE, (1661.2, 1661.2), 0.055, (0.27, 0.27)),
                note(SQUARE, (1975.5, 1975.5), 0.055, (0.27, 0.27)),
                note(SQUARE, (2637.0, 2637.0), 0.135, (0.27, 0.0)),
            ]),
        ),
        // ARMOUR: the damage cap took part of a hit. It can come on
        // every volley (ten a second), so it is the game's quietest
        // effect on purpose (peak 0.12, about -23 dBFS RMS, under
        // G17's -16): a hollow tick of 0.03 s, sliding down a tone
        // from D#5 and gone well before the next volley, so held fire
        // patters and never drones. Lower and duller than the plate's
        // clink (3 200 Hz) and with no noise, unlike the hit's knock.
        (
            "armour",
            centred(&[note(SQUARE, (622.3, 554.4), 0.03, (0.14, 0.0))]),
        ),
        // WARDEN: a small boss is coming. Half the boss siren: the same
        // two tones (B5 and F#5), twice, 0.4 s, so a pilot who knows
        // the siren hears "a smaller one".
        (
            "warden",
            centred(
                &[987.8, 740.0]
                    .repeat(2)
                    .iter()
                    .enumerate()
                    .map(|(i, &hz)| {
                        let end = if i == 3 { 0.0 } else { 0.27 };
                        note(SQUARE, (hz, hz), 0.1, (0.27, end))
                    })
                    .collect::<Vec<_>>(),
            ),
        ),
        // TELL: a bay or the core opens. Two hollow chirps up a
        // tritone (B flat 5 to E6, the boss loop's key against the
        // game's), each sliding up a semitone as it sounds, with a
        // quiet pulse an octave over the second, 0.15 s: sharp, square
        // and above the gun ticks' fall, so it cuts through the fire.
        (
            "tell",
            chord(&[
                &[
                    note(SQUARE, (932.3, 987.8), 0.06, (0.3, 0.3)),
                    note(SQUARE, (1318.5, 1396.9), 0.09, (0.3, 0.0)),
                ],
                &[
                    Note::rest(0.06),
                    note(PULSE, (2637.0, 2793.8), 0.09, (0.07, 0.0)),
                ],
            ]),
        ),
        // Round sixteen's late variety (phase 5), made the same way.
        //
        // SYNERGY: two held pieces lock together. Two hollow chimes a
        // fifth apart (A5, then E6 0.1 s later), each struck with a
        // short slide up from a semitone under and a thin glint two
        // octaves over, the first ringing on under the second so they
        // end as one open fifth, 0.35 s: two equal strikes that meet,
        // apart from the item's slow climb, the pick's blip, BANK's run
        // and NO-HIT's four-note arpeggio.
        (
            "synergy",
            chord(&[
                &[
                    note(SQUARE, (830.6, 880.0), 0.02, (0.2, 0.2)),
                    note(SQUARE, (880.0, 880.0), 0.1, (0.2, 0.18)),
                    note(SQUARE, (880.0, 880.0), 0.23, (0.18, 0.0)),
                ],
                &[
                    Note::rest(0.1),
                    note(SQUARE, (1244.5, 1318.5), 0.02, (0.2, 0.2)),
                    note(SQUARE, (1318.5, 1318.5), 0.08, (0.2, 0.18)),
                    note(SQUARE, (1318.5, 1318.5), 0.15, (0.18, 0.0)),
                ],
                &[
                    note(THIN, (3520.0, 3520.0), 0.03, (0.03, 0.0)),
                    Note::rest(0.07),
                    note(THIN, (5274.0, 5274.0), 0.03, (0.03, 0.0)),
                ],
            ]),
        ),
        // Round seventeen's boss sounds (phase 1), for a phone too.
        //
        // NO-HIT LOST: the plate's lamp goes out at the first hit or
        // bomb of a zone boss fight. Two quiet hollow notes falling a
        // fourth (E6 to B5), each sagging a little as it sounds, the
        // second dying away, 0.12 s at 0.15: a lamp going out, not an
        // alarm, NO-HIT's top note turned down. It waits
        // `NO_HIT_LOST_DELAY` so it lands after the crash or clang of
        // the hit that put it out instead of under it.
        (
            "nohitlost",
            centred(&[
                Note::rest(NO_HIT_LOST_DELAY),
                note(SQUARE, (1318.5, 1244.5), 0.05, (0.15, 0.15)),
                note(SQUARE, (987.8, 880.0), 0.07, (0.15, 0.0)),
            ]),
        ),
        // TIME BONUS: the tally counts the time a fast kill saved
        // (once, `cues::tally_sound`). A quick triangle
        // run up the G major scale from D6 to D7, six steps and the
        // top ringing, 0.3 s: the clock running up, over the clear
        // jingle's G major (its held D6 an octave under the top), and
        // apart from the medal's and the extra ship's slower arpeggios.
        // SURGE (round seventeen): the warning before the surge. A
        // two-tone siren that climbs: five quick pairs a minor third
        // apart on a pulse, each pair a whole tone over the last (C#6
        // and E6 up to A6 and C7), each note bending up a semitone,
        // 0.5 s. The boss's `warning` holds its two tones on a hollow
        // square at half the pace: this one rises, quicker and thinner.
        (
            "surge",
            centred(
                &[1108.7, 1244.5, 1396.9, 1568.0, 1760.0]
                    .iter()
                    .enumerate()
                    .flat_map(|(i, &low)| {
                        let high = up(low, 3);
                        let end = if i == 4 { 0.0 } else { 0.26 };
                        [
                            note(PULSE, (low, up(low, 1)), 0.05, (0.26, 0.26)),
                            note(PULSE, (high, up(high, 1)), 0.05, (0.26, end)),
                        ]
                    })
                    .collect::<Vec<_>>(),
            ),
        ),
        // The surge's pot paid: `bank`'s run up, E5 G#5 B5, the last
        // ringing out, 0.25 s: the same till, without its bell.
        (
            "surgeend",
            centred(&[
                note(PULSE, (659.3, 659.3), 0.07, (0.28, 0.28)),
                note(PULSE, (830.6, 830.6), 0.07, (0.28, 0.28)),
                note(PULSE, (987.8, 987.8), 0.11, (0.28, 0.0)),
            ]),
        ),
        (
            "timebonus",
            render(
                &[1174.7, 1318.5, 1480.0, 1568.0, 1760.0, 1975.5]
                    .iter()
                    .map(|&hz| note(Wave::Triangle, (hz, hz), 0.035, (0.3, 0.3)))
                    .chain([note(Wave::Triangle, (2349.3, 2349.3), 0.09, (0.3, 0.0))])
                    .collect::<Vec<_>>(),
            ),
        ),
    ]
    .into_iter()
    .chain(
        (0u32..)
            .zip(GATE_SOUNDS)
            .map(|(semitones, name)| (name, gate_stinger(semitones))),
    )
    .collect()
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
        // Gate 1's stinger; the field's gate picks its rung
        // ([`field_sound`]).
        Sound::Gate => "gate",
        Sound::Boon => "item",
        Sound::Bank => "bank",
        Sound::Dive => "dive",
        Sound::Fracture => "fracture",
        Sound::PhaseBreak => "phase",
        Sound::NoHit => "nohit",
        Sound::Armour => "armour",
        Sound::WardenWarning => "warden",
        Sound::Tell => "tell",
        Sound::Synergy => "synergy",
        Sound::ChainUp(2) => "chain2",
        Sound::ChainUp(3) => "chain3",
        Sound::ChainUp(_) => "chain4",
        Sound::ChainBreak => "chainbreak",
        Sound::ChainDrop(_) => "chaindrop",
        Sound::DangerUp => "dangerup",
        Sound::BossEscaped => "escaped",
        Sound::NoHitLost => "nohitlost",
        Sound::TimeBonus => "timebonus",
        Sound::Surge => "surge",
        Sound::SurgeEnd => "surgeend",
    })
}

/// The sound for `sound` on `field`: [`sound_name`], but the gate's
/// stinger a semitone higher each gate ([`gate_sound`] of the gate
/// `field` is at).
pub fn field_sound(sound: Sound, field: &Field) -> Option<&'static str> {
    match (sound, &field.gate) {
        (Sound::Gate, Some(gate)) => Some(gate_sound(gate.number)),
        _ => sound_name(sound),
    }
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

    /// FNV-1a over bytes, continuing from `hash` (start at
    /// `0xcbf2_9ce4_8422_2325`).
    fn fnv(hash: u64, bytes: &[u8]) -> u64 {
        bytes.iter().fold(hash, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
    }

    /// Every effect's samples, bit for bit: the baseline the collection
    /// kit's move of `centred`, `chord` and `up` into `sfx::fx` must keep
    /// (`plans/claude/collection-kit.md`, phase 0). A change to a sound
    /// changes this number on purpose: pin the new one in the same commit.
    #[test]
    fn sounds_checksum() {
        let mut hash = 0xcbf2_9ce4_8422_2325;
        let sounds = super::sounds();
        for (name, samples) in &sounds {
            hash = fnv(hash, name.as_bytes());
            hash = fnv(hash, &(samples.len() as u64).to_le_bytes());
            for s in samples {
                hash = fnv(hash, &s.to_bits().to_le_bytes());
            }
        }
        assert_eq!((sounds.len(), hash), (63, 17_776_087_223_255_649_721));
    }
}
