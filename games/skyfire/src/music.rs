//! The Skyfire soundtrack, written for this game and rendered at start-up
//! by `sfx::music` (no audio files): minimal, deep and in suspense, and
//! faster as the danger rises. The loops are mostly bass: a sub (a 50
//! percent square through a low-pass that tracks its pitch, so it is deep
//! on headphones and still heard on a phone) that is also the heartbeat
//! kick (a note that falls two octaves and holds as the pedal), the same
//! line an octave up on a 25 percent pulse (what a phone plays), a thin
//! tension voice under the `shot` tick, and sparse noise. They use only
//! generic suspense devices: a pedal on the root, the flat second, the
//! tritone, a chromatic climb, a heartbeat kick and rests.
//!
//! The stage (E phrygian) and stage B (F sharp phrygian) come in one
//! arrangement per tempo step ([`TEMPO_FRAMES`]): each step is faster and
//! adds a little (pulse, stalk, hunt, run, overdrive). The boss sits a
//! tritone away, in B flat phrygian: the fight at steps 3 and 4 and the
//! final (rage, the fuse's last seconds, an overload) at step 5. The
//! title is the stage's pedal at 75 BPM with a ping every two bars. Every
//! loop is 8 bars, and in every voice row 0 of every bar strikes a note
//! or rests, so every bar line is silence for a few samples and the
//! engine can switch tempo there without a click. The jingles (a rising
//! fifth, a step down, a climb by step to the octave: E, B, A, B, D, E)
//! are kept from round three. The cue sheet is in `plans/claude/skyfire.md`
//! under `## Music`; the targets and their measurements in
//! `plans/claude/skyfire-music-v2.md` and the tests.
//!
//! Four voices at most sound at once, two at the calmest step. The music
//! peaks at `PEAK`, under the effects (0.1 to 0.45).

use sandbox_ui::audio::Track;
use sfx::Wave;
use sfx::music::{Instrument, Row, Song, Vibrato, Voice, parse};

/// The loudest the music gets in any variant, before ducking (the tests
/// hold every variant to it).
#[cfg(test)]
pub const PEAK: f32 = 0.35;
/// Effects loud enough to duck the music under them.
pub const DUCK_UNDER: [&str; 4] = ["playerhit", "bossdown", "bomb", "elitedown"];
/// Seconds the music stays ducked after one of them.
pub const DUCK_SECONDS: f32 = 0.4;

/// Frames (1/60 s) per beat at each tempo step, the labels the cues and
/// the engine share: 100, 112.5, 128.6, 150, 163.6 and 180 BPM. A bar is
/// 1 470 samples per frame a beat, so every bar and loop is exact.
pub const TEMPO_FRAMES: [u32; 6] = [36, 32, 28, 24, 22, 20];
/// The title's frames per beat: 75 BPM.
pub const TITLE_FRAMES: u32 = 48;
/// The steps each loop is rendered at: the stage from the calmest to the
/// overdrive, stage B from lap 2's floor, the boss's fight (150 and
/// 163.6 BPM) and final (180).
pub const STAGE_STEPS: [u8; 5] = [0, 1, 2, 3, 4];
pub const STAGE_B_STEPS: [u8; 3] = [2, 3, 4];
pub const BOSS_STEPS: [u8; 3] = [3, 4, 5];

/// Rows per bar: four beats of four rows.
const BAR: usize = 16;
/// Bars in every loop.
const LOOP_BARS: usize = 8;
/// The noise seed of every song.
const SEED: u16 = 0x5EED;

// The jingles' harmony gain (unchanged from round three).
const HARMONY_GAIN: f32 = 0.08;

// ---------------------------------------------------------------------
// Instruments of the loops.

/// The sub's low-pass, in multiples of the pitch, by stage step: the
/// bass opens up a little as the danger rises (4 is round and deep,
/// higher is brighter and carries further on small speakers).
const SUB_SOFT: [f32; 5] = [8.0, 8.0, 8.0, 9.0, 12.0];
/// The boss's sub: brighter, a fifth higher than the stage's.
const BOSS_SOFT: f32 = 16.0;
/// The title's sub: bright enough for a phone, since only the pings
/// sound above it.
const TITLE_SOFT: f32 = 14.0;

const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// The sub: a held, deep note that swells in over a few frames.
fn sub(soft: f32) -> Instrument {
    Instrument {
        soft,
        envelope: &[0.55, 0.7, 0.82, 0.9, 0.95, 0.92, 0.9],
        ..Instrument::new(SQUARE)
    }
}

/// The heartbeat: the sub struck two octaves up, falling two semitones a
/// frame and holding on the root (12 frames), so the kick becomes the
/// pedal. Write it on the note two octaves above the pedal (`E3` for an
/// E1 pedal).
fn heart(soft: f32) -> Instrument {
    Instrument {
        soft,
        slide: -2.0,
        slide_floor: Some(-24),
        envelope: &[
            1.0, 1.0, 1.0, 1.0, 0.98, 0.96, 0.94, 0.92, 0.9, 0.88, 0.86, 0.85,
        ],
        ..Instrument::new(SQUARE)
    }
}

/// The boss's kick: the heartbeat falling faster (three semitones a
/// frame, 8 frames), so at 150 to 180 BPM most of each beat is the
/// pedal, not the fall.
fn kick(soft: f32) -> Instrument {
    Instrument {
        slide: -3.0,
        ..heart(soft)
    }
}

/// The far heartbeat of the title: the same fall, half as loud.
fn far_heart(soft: f32) -> Instrument {
    Instrument {
        envelope: &[0.5, 0.5, 0.5, 0.5, 0.49, 0.48, 0.47, 0.46, 0.45],
        ..heart(soft)
    }
}

/// A plucked sub note for the ostinato: it sets off and settles.
fn pluck(soft: f32) -> Instrument {
    Instrument {
        soft,
        envelope: &[0.95, 0.92, 0.88, 0.85, 0.82, 0.8, 0.78],
        ..Instrument::new(SQUARE)
    }
}

/// The presence: the bass an octave up on a 25 percent pulse, whose
/// harmonics carry the line on a phone speaker.
const PRESENCE: Instrument = Instrument {
    envelope: &[0.6, 0.8, 1.0, 0.95, 0.9, 0.86, 0.82, 0.8],
    ..Instrument::new(Wave::Square { duty: 0.25 })
};

/// A long tension note: a 25 percent pulse that settles, with a slow,
/// shallow vibrato once it has rung a while.
const TOLL: Instrument = Instrument {
    envelope: &[
        0.9, 0.85, 0.8, 0.76, 0.72, 0.69, 0.66, 0.64, 0.62, 0.6, 0.58, 0.56,
    ],
    vibrato: Vibrato {
        delay: 30,
        depth: 0.12,
        period: 14,
    },
    ..Instrument::new(Wave::Square { duty: 0.25 })
};

/// A ping: a thin 12.5 percent pulse that falls to 0.3 in 9 frames and
/// rings there.
const PING: Instrument = Instrument {
    envelope: &[1.0, 0.85, 0.72, 0.6, 0.5, 0.42, 0.36, 0.32, 0.3],
    ..Instrument::new(Wave::Square { duty: 0.125 })
};

/// A stab: the ping, shorter.
const STAB: Instrument = Instrument {
    envelope: &[1.0, 0.8, 0.62, 0.48, 0.38, 0.32, 0.3],
    ..Instrument::new(Wave::Square { duty: 0.125 })
};

/// `N` volumes rising evenly from `from` to `to`, one per frame.
const fn swell<const N: usize>(from: f32, to: f32) -> [f32; N] {
    let mut out = [0.0; N];
    let mut i = 0;
    while i < N {
        out[i] = from + (to - from) * i as f32 / (N - 1) as f32;
        i += 1;
    }
    out
}

/// The rumble's swell: 60 frames from far to near.
const RUMBLE_SWELL: [f32; 60] = swell(0.1, 1.0);

// ---------------------------------------------------------------------
// Instruments of the jingles (round three).

/// The lead: a 25 percent pulse that settles from its attack and takes a
/// light vibrato on long notes.
const LEAD: Instrument = Instrument {
    envelope: &[1.0, 0.95, 0.9, 0.86, 0.82, 0.79, 0.76, 0.74, 0.72, 0.7],
    vibrato: Vibrato {
        delay: 16,
        depth: 0.18,
        period: 10,
    },
    ..Instrument::new(Wave::Square { duty: 0.25 })
};
/// A long note that fades away (the end of the game over).
const LEAD_FADE: Instrument = Instrument {
    envelope: &[
        0.9, 0.85, 0.8, 0.76, 0.72, 0.68, 0.64, 0.6, 0.56, 0.52, 0.48, 0.44, 0.4, 0.36, 0.32, 0.28,
        0.24, 0.2, 0.16, 0.12, 0.08, 0.04, 0.0,
    ],
    vibrato: Vibrato {
        delay: 10,
        depth: 0.25,
        period: 12,
    },
    ..Instrument::new(Wave::Square { duty: 0.25 })
};
/// The sparkle on a new best: a thin pulse trilling up an octave.
const SPARKLE: Instrument = Instrument {
    arpeggio: &[0, 7, 12],
    envelope: &[0.8, 0.7, 0.6, 0.55, 0.5],
    ..Instrument::new(Wave::Square { duty: 0.125 })
};
/// Plucked arpeggio chords on a 50 percent pulse, one note per frame.
const fn chord(arpeggio: &'static [i8]) -> Instrument {
    Instrument {
        arpeggio,
        envelope: &[0.7, 0.62, 0.55, 0.5, 0.46, 0.43, 0.4],
        ..Instrument::new(Wave::Square { duty: 0.5 })
    }
}
/// The jingles' harmony: `E4:0` is an E minor chord, `G4:1` a G major
/// one.
const HARMONY: [Instrument; 2] = [chord(&[0, 3, 7]), chord(&[0, 4, 7])];
/// The jingles' bass: a triangle, on or off like the chip's.
const BASS: Instrument = Instrument::new(Wave::Triangle);
/// A triangle note fading out (the end of a jingle).
const BASS_FADE: Instrument = Instrument {
    envelope: &[
        1.0, 0.95, 0.9, 0.85, 0.8, 0.75, 0.7, 0.65, 0.6, 0.55, 0.5, 0.45, 0.4, 0.35, 0.3, 0.25,
        0.2, 0.15, 0.1, 0.05, 0.0,
    ],
    ..Instrument::new(Wave::Triangle)
};

/// Noise drums: (token, note clocking the noise, instrument).
const KIT: [(&str, &str, Instrument); 4] = [
    // A closed hi-hat: short and high.
    (
        "h",
        "C9",
        Instrument {
            envelope: &[0.6, 0.3, 0.1, 0.0],
            ..Instrument::new(Wave::Noise)
        },
    ),
    // A snare: lower and longer.
    (
        "s",
        "E7",
        Instrument {
            envelope: &[1.0, 0.85, 0.7, 0.55, 0.42, 0.3, 0.2, 0.12, 0.05, 0.0],
            ..Instrument::new(Wave::Noise)
        },
    ),
    // A rumble: noise clocked low (each value held about 170 samples, a
    // random low square that phones still hear), swelling in.
    (
        "r",
        "C3",
        Instrument {
            envelope: &RUMBLE_SWELL,
            ..Instrument::new(Wave::Noise)
        },
    ),
    // A crash: long and bright (the victory's top).
    (
        "c",
        "G8",
        Instrument {
            envelope: &[
                1.0, 0.92, 0.85, 0.78, 0.72, 0.66, 0.6, 0.55, 0.5, 0.45, 0.41, 0.37, 0.33, 0.3,
                0.27, 0.24, 0.21, 0.18, 0.16, 0.14, 0.12, 0.1, 0.08, 0.06, 0.05, 0.04, 0.03, 0.02,
                0.01, 0.0,
            ],
            ..Instrument::new(Wave::Noise)
        },
    ),
];

// ---------------------------------------------------------------------
// Helpers.

/// Rows of text, checked to be `bars` bars long.
fn bars(bars: usize, text: &str) -> Vec<Row> {
    let rows = parse(text);
    assert_eq!(rows.len(), bars * BAR, "{text}");
    rows
}

/// Drum rows: `h`, `s`, `r`, `c` from [`KIT`], `.` and `-`.
fn drums(text: &str) -> Vec<Row> {
    let notes: Vec<String> = text
        .split_whitespace()
        .filter(|token| *token != "|")
        .map(
            |token| match KIT.iter().position(|(name, ..)| *name == token) {
                Some(index) => format!("{}:{index}", KIT[index].1),
                None => token.to_owned(),
            },
        )
        .collect();
    parse(&notes.join(" "))
}

/// The kit's instruments, in [`KIT`] order.
fn kit() -> Vec<Instrument> {
    KIT.iter().map(|(.., instrument)| *instrument).collect()
}

fn voice(instruments: &[Instrument], rows: Vec<Row>, gain: f32) -> Voice {
    Voice {
        instruments: instruments.to_vec(),
        rows,
        gain,
        stem: 0,
    }
}

/// A jingle at `frames_per_row` (a uniform groove).
fn song(frames_per_row: u32, rows: usize, voices: Vec<Voice>) -> Song {
    for (i, voice) in voices.iter().enumerate() {
        assert_eq!(voice.rows.len(), rows, "voice {i} fills the song");
    }
    Song {
        groove: vec![frames_per_row],
        rows_per_beat: 4,
        rows,
        voices,
        seed: SEED,
    }
}

/// An 8-bar loop of `voices` (each given as 8 bars of text) at
/// `frames_per_beat`.
fn looped(frames_per_beat: u32, voices: Vec<Voice>) -> Song {
    song(1, LOOP_BARS * BAR, voices).at_tempo(frames_per_beat)
}

/// The same bar of text, `n` times.
fn times(n: usize, bar: &str) -> String {
    format!("{bar} ").repeat(n)
}

// ---------------------------------------------------------------------
// The loops.

/// A stage step's voice gains: (sub, presence, tension, noise).
const STAGE_GAINS: [(f32, f32, f32, f32); 5] = [
    (0.125, 0.0, 0.07, 0.0),
    (0.135, 0.04, 0.07, 0.04),
    (0.148, 0.04, 0.07, 0.06),
    (0.16, 0.04, 0.07, 0.06),
    (0.17, 0.05, 0.07, 0.06),
];

/// The stage (A): E phrygian over an E1 pedal, F the flat second, B flat
/// the tritone, one arrangement per step at [`TEMPO_FRAMES`]`[step]`:
///
/// - 0, pulse (100 BPM): a lub-dub heartbeat that becomes the pedal, and
///   one long note every two bars (F, E, the tritone B flat, F). Two
///   voices, rests most of the bar.
/// - 1, stalk (112.5): the heartbeat on beats 1 and 3, the pedal doubled
///   an octave up, the half step E F every bar answered by B flat, a hat
///   on beat 4.
/// - 2, hunt (128.6): an ostinato on the root and the flat second (E, F,
///   E; E, F, G) with the kick on 1 and 3, a tension note climbing by
///   half steps bar by bar (E, F, F sharp, G) and starting again, hats
///   off the beat, a snare on 4.
/// - 3, run (150): the kick on every beat with the ostinato between,
///   tritone stabs on a 3+3+2 accent, hats off the beat, snares on 2 and
///   4, a rumble swelling through bar 8 that stops a beat before the
///   seam.
/// - 4, overdrive (163.6): the run, louder and brighter, the presence in
///   steady eighths.
///
/// # Panics
///
/// For a step over 4.
pub fn stage(step: u8) -> Song {
    let (sub_gain, presence_gain, tension_gain, noise_gain) = STAGE_GAINS[usize::from(step)];
    let soft = SUB_SOFT[usize::from(step)];
    let frames = TEMPO_FRAMES[usize::from(step)];
    let floor = [heart(soft), pluck(soft)];
    match step {
        0 => {
            let sub = format!(
                "{}{}",
                times(7, "E3 . . E3 . . . . . . . . . . . ."),
                "E3 . . E3 . . . . . . . . E3 . . ."
            );
            let tension = "- . . . . . . . . . . . . . . . | - . . . F4 . . . . . . . . . . .
                 - . . . . . . . . . . . . . . . | - . . . . . . . E4 . . . . . . .
                 - . . . . . . . . . . . . . . . | - . . . Bb3 . . . . . . . . . . .
                 - . . . . . . . . . . . . . . . | - . . . . . . . F4 . . . . . . .";
            looped(
                frames,
                vec![
                    voice(&floor, bars(8, &sub), sub_gain),
                    voice(&[TOLL], bars(8, tension), tension_gain),
                ],
            )
        }
        1 => {
            let sub = times(8, "E3 . . . . . . . E3 . . . . . . .");
            let presence = times(8, "E2 . . . . . . . E2 . . . . . . .");
            let tension = "- . . . . . E4 . F4 . . . . . . . | - . . . . . E4 . F4 . . . . . - .
                 - . . . . . E4 . F4 . . . . . . . | - . . . . . F4 . E4 . . . . . - .
                 - . . . . . E4 . F4 . . . . . . . | - . . . . . F4 . Bb3 . . . . . . .
                 - . . . . . E4 . F4 . . . . . . . | - . . . . . Bb3 . . . . . . . - .";
            let noise = format!(
                "{}{}",
                times(7, "- . . . . . . . . . . . h - . ."),
                "- . . . . . . . . . . . h - h -"
            );
            looped(
                frames,
                vec![
                    voice(&floor, bars(8, &sub), sub_gain),
                    voice(&[PRESENCE], bars(8, &presence), presence_gain),
                    voice(&[TOLL], bars(8, tension), tension_gain),
                    voice(&kit(), drums(&noise), noise_gain),
                ],
            )
        }
        2 => {
            let cell = "E3 . . . F1:1 . E1:1 . E3 . . . F1:1 . G1:1 .";
            let turn = "E3 . . . F1:1 . E1:1 . E3 . . . G1:1 . F1:1 .";
            let sub = format!("{}{turn} {}{turn}", times(3, cell), times(3, cell));
            let up = "E2 . . . F2 . . . E2 . . . . . G2 .";
            let down = "E2 . . . F2 . . . E2 . . . . . F2 .";
            let presence = format!("{}{down} {}{down}", times(3, up), times(3, up));
            let climb = "- . . . E4 . . . . . . . . . . . | - . . . F4 . . . . . . . . . . .
                 - . . . F#4 . . . . . . . . . . . | - . . . G4 . . . . . . . . . . .";
            let tension = format!("{climb} {climb}");
            let groove = "- . h - . . h - . . h - s . . -";
            let noise = format!("{}{}", times(7, groove), "- . h - . . h - s . h - s . s -");
            looped(
                frames,
                vec![
                    voice(&floor, bars(8, &sub), sub_gain),
                    voice(&[PRESENCE], bars(8, &presence), presence_gain),
                    voice(&[TOLL], bars(8, &tension), tension_gain),
                    voice(&kit(), drums(&noise), noise_gain),
                ],
            )
        }
        3 | 4 => {
            let cell = "E3 . F1:1 . E3 . E1:1 . E3 . F1:1 . E3 . G1:1 .";
            let turn = "E3 . F1:1 . E3 . E1:1 . E3 . G1:1 . E3 . F1:1 .";
            let sub = format!("{}{turn} {}{turn}", times(3, cell), times(3, cell));
            let presence = if step == 3 {
                times(8, "E2 . . E2 . . E2 . . . F2 . . . G2 .")
            } else {
                times(8, "E2 . E2 . E2 . F2 . E2 . E2 . F2 . G2 .")
            };
            let stabs = "E4 . . . . . Bb3 . . . . . E4 . . . | Bb3 . . . . . E4 . . . . . Bb3 . . .
                 E4 . . . . . Bb3 . . . . . E4 . . . | E4 . . . . . Bb3 . . . . . Bb3 . E4 .";
            let tension = format!("{stabs} {stabs}");
            let noise = format!(
                "{}{}",
                times(7, "- . h - s - h - - . h - s - h -"),
                "r . . . . . . . . . . . - . . ."
            );
            looped(
                frames,
                vec![
                    voice(&floor, bars(8, &sub), sub_gain),
                    voice(&[PRESENCE], bars(8, &presence), presence_gain),
                    voice(&[STAB], bars(8, &tension), tension_gain),
                    voice(&kit(), drums(&noise), noise_gain),
                ],
            )
        }
        _ => panic!("no stage step {step}"),
    }
}

/// Stage B's voice gains at steps 2, 3 and 4: (sub, presence, tension,
/// noise).
const STAGE_B_GAINS: [(f32, f32, f32, f32); 3] = [
    (0.148, 0.04, 0.07, 0.06),
    (0.16, 0.04, 0.07, 0.06),
    (0.17, 0.05, 0.07, 0.06),
];

/// Stage B (lap 2, then every other sector): F sharp phrygian over an
/// F sharp 1 pedal, G the flat second, C the tritone, the ostinato
/// grouped 3+3+2 instead of 2+2, so the second lap sounds like the screw
/// turned rather than a replay. Steps 2 (hunt), 3 (run) and 4 (the run
/// at 163.6, louder, the presence busier).
///
/// # Panics
///
/// For a step under 2 or over 4.
pub fn stage_b(step: u8) -> Song {
    assert!((2..=4).contains(&step), "no stage B step {step}");
    let (sub_gain, presence_gain, tension_gain, noise_gain) = STAGE_B_GAINS[usize::from(step - 2)];
    let soft = SUB_SOFT[usize::from(step)];
    let frames = TEMPO_FRAMES[usize::from(step)];
    let floor = [heart(soft), pluck(soft)];
    if step == 2 {
        let cell = "F#3 . . . F#1:1 . G1:1 . . . F#1:1 . F#3 . . .";
        let turn = "F#3 . . . F#1:1 . G1:1 . . . A1:1 . F#3 . . .";
        let sub = format!("{}{turn} {}{turn}", times(3, cell), times(3, cell));
        let presence = times(8, "F#2 . . . . . G2 . . . . . F#2 . . .");
        let tension = "- . . . . . C#4 . . . . . . . . . | - . . . . . . . . . . . . . . .
             - . . . . . C4 . . . . . . . . . | - . . . . . . . A3 . . . . . . .
             - . . . . . C#4 . . . . . . . . . | - . . . . . . . . . . . . . . .
             - . . . . . C4 . . . . . . . . . | - . . . . . . . C#4 . . . . . . .";
        let noise = format!(
            "{}{}",
            times(7, "- . . h - . . . . h - . s - . ."),
            "- . . h - . . . . h - . s - s -"
        );
        return looped(
            frames,
            vec![
                voice(&floor, bars(8, &sub), sub_gain),
                voice(&[PRESENCE], bars(8, &presence), presence_gain),
                voice(&[TOLL], bars(8, tension), tension_gain),
                voice(&kit(), drums(&noise), noise_gain),
            ],
        );
    }
    let cell = "F#3 . . F#1:1 . . F#3 . . A1:1 . . F#3 . G1:1 .";
    let turn = "F#3 . . F#1:1 . . F#3 . . G1:1 . . F#3 . A1:1 .";
    let sub = format!("{}{turn} {}{turn}", times(3, cell), times(3, cell));
    let presence = if step == 3 {
        times(8, "F#2 . . F#2 . . G2 . . F#2 . . F#2 . . .")
    } else {
        times(8, "F#2 . F#2 F#2 . . G2 . F#2 F#2 . . F#2 . A2 .")
    };
    let tension = "F#4 . . C4 . . . . . . F#4 . . . . . | - . . C4 . . . . . . A3 . . . . .
         F#4 . . C4 . . . . . . F#4 . . . . . | - . . C4 . . . . . . F#5 . . . . .
         F#4 . . C4 . . . . . . F#4 . . . . . | - . . C4 . . . . . . A3 . . . . .
         F#4 . . C4 . . . . . . A3 . . . . . | - . . C4 . . . . . . C#4 . . . - .";
    let noise = format!(
        "{}{}",
        times(7, "- . . h s . . h - . h - s . h -"),
        "r . . . . . . . . . . . - . . ."
    );
    looped(
        frames,
        vec![
            voice(&floor, bars(8, &sub), sub_gain),
            voice(&[PRESENCE], bars(8, &presence), presence_gain),
            voice(&[STAB], bars(8, tension), tension_gain),
            voice(&kit(), drums(&noise), noise_gain),
        ],
    )
}

/// The boss's voice gains: (sub, presence, stab, noise).
const BOSS_GAINS: (f32, f32, f32, f32) = (0.15, 0.05, 0.08, 0.06);
/// The final's: the sub up, the busier hats down.
const FINAL_GAINS: (f32, f32, f32, f32) = (0.17, 0.05, 0.065, 0.045);

/// The boss fight: B flat phrygian, a tritone from the stage's E, over a
/// B flat 1 kick on every beat; a presence pulse in sixteenths grouped
/// in threes, stabs on B flat, C flat and E (the tritone) on a 3+3+2
/// accent, hats in eighths, a snare on 4. At 150 BPM; the cues also ask
/// for it at 163.6 (`fight().at_tempo(TEMPO_FRAMES[4])`).
pub fn fight() -> Song {
    let (sub_gain, presence_gain, stab_gain, noise_gain) = BOSS_GAINS;
    let floor = [kick(BOSS_SOFT), pluck(BOSS_SOFT)];
    let cell = "Bb3 . . . Bb3 . B1:1 . Bb3 . . . Bb3 . F2:1 .";
    let turn = "Bb3 . . . Bb3 . B1:1 . Bb3 . F2:1 . Bb3 . B1:1 .";
    let sub = format!("{}{turn} {}{turn}", times(3, cell), times(3, cell));
    let presence = times(8, "Bb2 . . Bb2 . . Bb2 . . Bb2 . . Bb2 . B2 .");
    let stabs = "Bb3 . . . . . B3 . . . . . E4 . . . | Bb3 . . . . . E4 . . . . . B3 . . .
         Bb3 . . . . . B3 . . . . . E4 . . . | E4 . . . . . B3 . . . . . Bb3 . . .";
    let tension = format!("{stabs} {stabs}");
    let noise = times(8, "- . h - h - h - h - h - s - h -");
    looped(
        TEMPO_FRAMES[3],
        vec![
            voice(&floor, bars(8, &sub), sub_gain),
            voice(&[PRESENCE], bars(8, &presence), presence_gain),
            voice(&[STAB], bars(8, &tension), stab_gain),
            voice(&kit(), drums(&noise), noise_gain),
        ],
    )
}

/// The boss's final (the rage, the short fuse's last seconds, a final's
/// overload) at 180 BPM: the same floor, pushed; a held stab that climbs
/// a half step a bar (B flat, C flat, C, C sharp) twice, the second time
/// landing on the tritone E; hats in sixteenths with gaps; a snare roll
/// and a rumble in bar 8.
pub fn final_() -> Song {
    let (sub_gain, presence_gain, stab_gain, noise_gain) = FINAL_GAINS;
    let floor = [kick(BOSS_SOFT), pluck(BOSS_SOFT)];
    let sub = times(8, "Bb3 . B1:1 . Bb3 . . . Bb3 . B1:1 . Bb3 . Bb1:1 .");
    let presence = times(8, "Bb2 . Bb2 . B2 . . . Bb2 . Bb2 . B2 . . .");
    let tension = "Bb3 . . . . . . . . . Bb3 . . . . . | B3 . . . . . . . . . B3 . . . . .
         C4 . . . . . . . . . C4 . . . . . | C#4 . . . . . . . . . C#4 . . . . .
         Bb3 . . . . . . . . . Bb3 . . . . . | B3 . . . . . . . . . B3 . . . . .
         C4 . . . . . . . . . C4 . . . . . | E4 . . . . . . . . . E4 . . . - .";
    let hats = "h h - h s - h h h - h h s - h -";
    let noise = format!("{}{}", times(7, hats), "s . s . s s s s r . . . . . . .");
    looped(
        TEMPO_FRAMES[5],
        vec![
            voice(&floor, bars(8, &sub), sub_gain),
            voice(&[PRESENCE], bars(8, &presence), presence_gain),
            voice(&[TOLL], bars(8, tension), stab_gain),
            voice(&kit(), drums(&noise), noise_gain),
        ],
    )
}

/// The boss at a step: the fight at 3 and 4 (150 and 163.6 BPM), the
/// final at 5 (180).
///
/// # Panics
///
/// For a step under 3 or over 5.
pub fn boss(step: u8) -> Song {
    match step {
        3 => fight(),
        4 => fight().at_tempo(TEMPO_FRAMES[4]),
        5 => final_(),
        _ => panic!("no boss step {step}"),
    }
}

/// The title's voice gains: (sub, presence, ping, noise).
const TITLE_GAINS: (f32, f32, f32, f32) = (0.15, 0.04, 0.09, 0.03);

/// The title (ready screen, docks, after the game over): E phrygian at
/// 75 BPM, calm, alive and dark. The E1 pedal struck each bar (B1 for
/// half of bar 6), a ping every two bars (B, E, F, E), the presence only
/// in bars 5 to 8, a far heartbeat in bars 7 and 8 leading back in, a
/// rumble swelling in bar 8. Three voices at most at once.
pub fn title() -> Song {
    let (sub_gain, presence_gain, ping_gain, noise_gain) = TITLE_GAINS;
    let floor = [sub(TITLE_SOFT), far_heart(TITLE_SOFT)];
    let sub = format!(
        "{}{}{}",
        times(5, "E1 . . . . . . . . . . . . . . ."),
        "E1 . . . . . . . B1 . . . . . . . ",
        times(2, "E3:1 . . E3:1 . . . . . . . . . . . .")
    );
    let presence = format!(
        "{}{}",
        times(4, "- . . . . . . . . . . . . . . ."),
        times(4, "E2 . . . . . . . . . . . . . . .")
    );
    let ping = "- . . . . . . . B3 . . . . . . . | - . . . . . . . . . . . . . . .
         - . . . E4 . . . . . . . . . . . | - . . . . . . . . . . . . . . .
         - . . . . . . . F4 . . . . . . . | - . . . . . . . . . . . . . . .
         - . . . E4 . . . . . . . . - . . | - . . . . . . . . . . . . . . .";
    let noise = format!(
        "{}{}",
        times(7, "- . . . . . . . . . . . . . . ."),
        "r . . . . . . . . . . . - . . ."
    );
    looped(
        TITLE_FRAMES,
        vec![
            voice(&floor, bars(8, &sub), sub_gain),
            voice(&[PRESENCE], bars(8, &presence), presence_gain),
            voice(&[PING], bars(8, ping), ping_gain),
            voice(&kit(), drums(&noise), noise_gain),
        ],
    )
}

/// Each loop's variants by tempo step, the label the cues ask for: what
/// `Track::tempos` renders.
pub fn stage_tempos() -> Vec<(u8, Song)> {
    STAGE_STEPS.iter().map(|&s| (s, stage(s))).collect()
}

pub fn stage_b_tempos() -> Vec<(u8, Song)> {
    STAGE_B_STEPS.iter().map(|&s| (s, stage_b(s))).collect()
}

pub fn boss_tempos() -> Vec<(u8, Song)> {
    BOSS_STEPS.iter().map(|&s| (s, boss(s))).collect()
}

// ---------------------------------------------------------------------
// The jingles (round three, unchanged).

/// A boss falls: a rising G major arpeggio landing on the tonic, 2.0 s.
pub fn clear() -> Song {
    let lead = parse("D5 G5 B5 . D5 G5 B5 . D6 . . . G5 . . . . . . -");
    let harmony = parse("- - - - - - - - - - - - G4:1 . . . . . . -");
    let bass = parse("G2 . . . . . . . D3 . . . G2:1 . . . . . . -");
    song(
        6,
        20,
        vec![
            voice(&[LEAD], lead, 0.12),
            voice(&HARMONY, harmony, HARMONY_GAIN),
            voice(&[BASS, BASS_FADE], bass, 0.12),
        ],
    )
}

/// The last ship is lost: the motif falling slowly in E minor down to a
/// low E that fades away, 2.9 s (under the game's 3 s for it).
pub fn over() -> Song {
    let lead = parse("E5 . . . B4 . . . C5 . B4 . A4 . G4 . F#4 . E4:1 . . -");
    let bass = parse("E3 . . . . . . . C3 . . . . . B2 . . . E2:1 . . -");
    song(
        8,
        22,
        vec![
            voice(&[LEAD, LEAD_FADE], lead, 0.12),
            voice(&[BASS, BASS_FADE], bass, 0.12),
        ],
    )
}

/// A new best: a bright two-octave G major arpeggio up with a thin
/// sparkle on top, 1.2 s.
pub fn best() -> Song {
    let lead = parse("G4 B4 D5 G5 B5 D6 G6 . . . . -");
    let sparkle = parse("- - - - - - G5 . . . . -");
    let bass = parse("G2 . . . D3 . . . G3:1 . . -");
    song(
        6,
        12,
        vec![
            voice(&[LEAD], lead, 0.11),
            voice(&[SPARKLE], sparkle, 0.06),
            voice(&[BASS, BASS_FADE], bass, 0.12),
        ],
    )
}

/// A final falls: the motif turned major as a fanfare in E, the triangle
/// walking up under it, one crash at the top, 3.0 s.
pub fn victory() -> Song {
    let lead = parse("E4 . B4 . . . A4 . B4 . D#5 . E5 . . . G#5 . F#5 . G#5 . B5 . E6 . . . . -");
    let harmony = parse("- - - - - - - - - - - - - - - - - - - - - - - - E4:1 . . . . -");
    let bass = parse("E2 . . . F#2 . . . G#2 . . . A2 . . . B2 . . . C#3 . . . D#3 . E3:1 . . -");
    let crash = drums("- - - - - - - - - - - - - - - - - - - - - - - - c . . . . -");
    song(
        6,
        30,
        vec![
            voice(&[LEAD], lead, 0.11),
            voice(&HARMONY, harmony, HARMONY_GAIN),
            voice(&[BASS, BASS_FADE], bass, 0.11),
            voice(&kit(), crash, 0.06),
        ],
    )
}

/// The lowest variant of a tempo family.
fn lowest(family: Vec<(u8, Song)>) -> Song {
    family.into_iter().next().expect("a variant").1
}

/// Every song and jingle, rendered.
///
/// STUB until `sandbox_ui::music` has tempo families (`Track::tempos`
/// and `Music::set_tempo`, workstream F of
/// `plans/claude/skyfire-music-v2.md`): each loop plays its lowest
/// variant only (stage step 0, stage B step 2, the boss's fight). Then
/// the three loops become `Track::tempos(name, &stage_tempos(),
/// vec![0b1], true)` and the same for `stage_b_tempos` and
/// `boss_tempos`.
pub fn tracks() -> Vec<Track> {
    vec![
        Track::new("title", &title(), vec![0b1], true),
        Track::new("stage", &lowest(stage_tempos()), vec![0b1], true),
        Track::new("stage2", &lowest(stage_b_tempos()), vec![0b1], true),
        Track::new("boss", &lowest(boss_tempos()), vec![0b1], true),
        Track::new("clear", &clear(), vec![0b1], false),
        Track::new("over", &over(), vec![0b1], false),
        Track::new("best", &best(), vec![0b1], false),
        Track::new("victory", &victory(), vec![0b1], false),
    ]
}

#[cfg(test)]
mod tests;
