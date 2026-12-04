//! The jingles, kept bit for bit from round three: four voices at most
//! of square, triangle and noise, and the source of the loops' motif
//! (E B A B D E). Each plays once, the loop fading under it.

use sfx::Wave;
use sfx::music::{Instrument, Row, Song, Vibrato, Voice, parse};

/// The noise seed of every jingle.
const SEED: u16 = 0x5EED;
/// The harmony's gain.
const HARMONY_GAIN: f32 = 0.08;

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
