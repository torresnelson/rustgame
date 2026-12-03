//! The Skyfire soundtrack, written for this game and rendered at start-up
//! by `sfx::music` (no audio files): a title theme, a stage loop in three
//! danger levels, a boss theme and four jingles. One motif runs through
//! them all: a rising fifth, a step back down and a climb by step to the
//! octave (E, B, A, B, D, E). The title states it slowly in E dorian, the
//! stage drives it in eighth notes in E minor, the boss bends its top onto
//! the flat second (F) in E phrygian, the victory turns it major and the
//! game over lets it fall. The cue sheet is in `plans/claude/skyfire.md`
//! under `## Music`.
//!
//! Four voices at most sound at once, as on the classic chips: a pulse
//! lead, a pulse harmony (arpeggio chords or an echo), a triangle bass and
//! noise drums. The music peaks at `PEAK`, under the effects (0.1 to
//! 0.45), and the lead stays mostly below 600 Hz, under the frequent
//! `shot` tick.

use sandbox_ui::audio::Track;
use sfx::Wave;
use sfx::music::{Instrument, Row, Song, Vibrato, Voice, parse};

/// The loudest the music gets at any level, before ducking (the tests
/// hold every level to it).
#[cfg(test)]
pub const PEAK: f32 = 0.35;
/// Effects loud enough to duck the music under them.
pub const DUCK_UNDER: [&str; 4] = ["playerhit", "bossdown", "bomb", "elitedown"];
/// Seconds the music stays ducked after one of them.
pub const DUCK_SECONDS: f32 = 0.4;

/// Rows per bar: four beats of four rows.
const BAR: usize = 16;
/// The noise seed of every song.
const SEED: u16 = 0x5EED;

// Voice gains. A level's voices sum to at most `PEAK`.
const LEAD_GAIN: f32 = 0.1;
const HARMONY_GAIN: f32 = 0.08;
const BASS_GAIN: f32 = 0.11;
const DRUM_GAIN: f32 = 0.06;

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
/// The boss lead: a thin 12.5 percent pulse in short stabs.
const STAB: Instrument = Instrument {
    envelope: &[1.0, 0.9, 0.75, 0.62, 0.52, 0.45, 0.4],
    ..Instrument::new(Wave::Square { duty: 0.125 })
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
const MINOR: Instrument = chord(&[0, 3, 7]);
const MAJOR: Instrument = chord(&[0, 4, 7]);
/// The lead's echo on the harmony voice, softer.
const ECHO: Instrument = Instrument {
    envelope: &[0.5, 0.47, 0.44, 0.41, 0.38, 0.36],
    ..Instrument::new(Wave::Square { duty: 0.5 })
};
/// Harmony instruments by index: `E4:0` is an E minor chord, `C4:1` a C
/// major one, `B4:2` the echo.
const HARMONY: [Instrument; 3] = [MINOR, MAJOR, ECHO];

/// The bass: a triangle, on or off like the chip's.
const BASS: Instrument = Instrument::new(Wave::Triangle);
/// A triangle note falling fast: the kick drum on the bass voice.
const KICK_DROP: Instrument = Instrument {
    slide: -2.0,
    envelope: &[1.0, 1.0, 1.0, 0.8, 0.5, 0.2, 0.0],
    ..Instrument::new(Wave::Triangle)
};
/// A triangle note fading out (the end of a jingle).
const BASS_FADE: Instrument = Instrument {
    envelope: &[
        1.0, 0.95, 0.9, 0.85, 0.8, 0.75, 0.7, 0.65, 0.6, 0.55, 0.5, 0.45, 0.4, 0.35, 0.3, 0.25,
        0.2, 0.15, 0.1, 0.05, 0.0,
    ],
    ..Instrument::new(Wave::Triangle)
};

/// Noise drums: (token, note clocking the noise, instrument).
const KIT: [(&str, &str, Instrument); 5] = [
    // A closed hi-hat: short and high.
    (
        "h",
        "C9",
        Instrument {
            envelope: &[0.6, 0.3, 0.1, 0.0],
            ..Instrument::new(Wave::Noise)
        },
    ),
    // An open hi-hat: high and longer.
    (
        "o",
        "C9",
        Instrument {
            envelope: &[0.6, 0.5, 0.42, 0.34, 0.26, 0.18, 0.1, 0.0],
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
    // A kick: low noise falling away.
    (
        "k",
        "C6",
        Instrument {
            envelope: &[1.0, 0.75, 0.45, 0.2, 0.0],
            slide: -3.0,
            ..Instrument::new(Wave::Noise)
        },
    ),
    // A crash: long and bright.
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

/// Rows of text, checked to be `bars` bars long.
fn bars(bars: usize, text: &str) -> Vec<Row> {
    let rows = parse(text);
    assert_eq!(rows.len(), bars * BAR, "{text}");
    rows
}

/// Drum rows: `h`, `o`, `s`, `k`, `c` from [`KIT`], `.` and `-`.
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

/// Chord strikes: one chord token (`E4:0`) per bar, struck where the
/// pattern (16 rows) has `x`, held on `.`, stopped on `-`.
fn chords(per_bar: &[&str], pattern: &str) -> Vec<Row> {
    let pattern: Vec<&str> = pattern.split_whitespace().collect();
    assert_eq!(pattern.len(), BAR);
    let text: Vec<&str> = per_bar
        .iter()
        .flat_map(|chord| {
            pattern
                .iter()
                .map(move |&step| if step == "x" { *chord } else { step })
        })
        .collect();
    parse(&text.join(" "))
}

fn voice(instruments: &[Instrument], rows: Vec<Row>, gain: f32, stem: usize) -> Voice {
    Voice {
        instruments: instruments.to_vec(),
        rows,
        gain,
        stem,
    }
}

fn song(frames_per_row: u32, rows: usize, voices: Vec<Voice>) -> Song {
    for (i, voice) in voices.iter().enumerate() {
        assert_eq!(voice.rows.len(), rows, "voice {i} fills the song");
    }
    Song {
        frames_per_row,
        rows_per_beat: 4,
        rows,
        voices,
        seed: SEED,
    }
}

/// The title: the motif slow and in full, E dorian, 112.5 BPM, 8 bars.
/// Lead and soft chords over long roots and fifths; hats only in the last
/// two bars, leading back in.
pub fn title() -> Song {
    let lead = bars(
        8,
        "E4 . . . B4 . . . . . . . A4 . . . | B4 . . . D5 . . . E5 . . . . . . .
         G5 . . . F#5 . . . E5 . . . D5 . . . | C#5 . . . . . . . A4 . . . . . - .
         B4 . . . D5 . . . G5 . . . . . F#5 . | E5 . . . D5 . . . A4 . . . . . . .
         C#5 . . . E5 . . . A5 . . . G5 . F#5 . | E5 . . . . . . . D5 . B4 . A4 . F#4 .",
    );
    let harmony = chords(
        &[
            "E3:0", "A3:1", "E3:0", "A3:1", "G3:1", "D3:1", "A3:1", "D3:1",
        ],
        "x . . . x . . . x . . . x . . -",
    );
    let bass = bars(
        8,
        "E2 . . . . . . . B2 . . . . . . . | A2 . . . . . . . E3 . . . . . . .
         E2 . . . . . . . B2 . . . . . . . | A2 . . . . . . . E3 . . . . . . .
         G2 . . . . . . . D3 . . . . . . . | D2 . . . . . . . A2 . . . . . . .
         A2 . . . . . . . E3 . . . . . . . | D2 . . . . . . . A2 . . . F#2 . . -",
    );
    let mut hats = vec![Row::Off; 6 * BAR];
    hats.extend(drums(
        "h - - - h - - - h - - - h - h - | h - - - h - h - h - h - o . . -",
    ));
    song(
        8,
        8 * BAR,
        vec![
            voice(&[LEAD], lead, LEAD_GAIN, 0),
            voice(&HARMONY, harmony, HARMONY_GAIN, 0),
            voice(&[BASS], bass, BASS_GAIN, 0),
            voice(&kit(), hats, DRUM_GAIN * 0.6, 0),
        ],
    )
}

/// The stage lead: A A' B A'' (16 bars), the motif in eighth notes.
fn stage_lead() -> Vec<Row> {
    bars(
        16,
        // A: Em Em C D
        "E4 . B4 . . . A4 . B4 . D5 . E5 . . . | D5 . B4 . G4 . A4 . . . B4 . . . - .
         E4 . C5 . . . B4 . C5 . E5 . G5 . . . | F#5 . E5 . D5 . . . A4 . . . F#4 . A4 .
         E4 . B4 . . . A4 . B4 . D5 . E5 . . . | D5 . E5 . G5 . F#5 . E5 . . . D5 . B4 .
         C5 . . . B4 . C5 . E5 . . . D5 . C5 . | B4 . . . . . D#5 . F#5 . . . . . - .
         G4 . D5 . . . C5 . D5 . G5 . . . . . | F#5 . E5 . D5 . A4 . . . . . F#4 . A4 .
         G4 . E5 . . . D5 . C5 . B4 . C5 . D5 . | D5 . . . E5 . F#5 . A5 . . . . . - .
         E4 . B4 . . . A4 . B4 . D5 . E5 . . . | D5 . E5 . G5 . F#5 . E5 . . . D5 . B4 .
         E5 . . . C5 . . . D5 . E5 . G5 . . . | F#5 . . . D#5 . . . B4 . . . A4 . F#4 .",
    )
}

/// The stage's chords, one per bar.
const STAGE_CHORDS: [&str; 16] = [
    "E4:0", "E4:0", "C4:1", "D4:1", // A
    "E4:0", "E4:0", "C4:1", "B3:1", // A'
    "G3:1", "D4:1", "C4:1", "D4:1", // B (G major)
    "E4:0", "E4:0", "C4:1", "B3:1", // A''
];

/// The stage: E minor lifting to G major in the B part, 150 BPM, 16 bars,
/// in three stems. Stem 0, the calm core: the lead, roots and fifths,
/// eighth hats. Stem 1, the harmony: off-beat arpeggio chords, and in the
/// B part the lead's echo three rows late. Stem 2, the hot core: the same
/// lead over octave bass on the off-beats, a full kit and a fill.
pub fn stage() -> Song {
    let lead = stage_lead();
    // Calm bass: root and fifth per bar.
    let roots = [
        ("E2", "B2"),
        ("E2", "B2"),
        ("C3", "G2"),
        ("D3", "A2"),
        ("E2", "B2"),
        ("E2", "B2"),
        ("C3", "G2"),
        ("B2", "F#2"),
        ("G2", "D3"),
        ("D3", "A2"),
        ("C3", "G2"),
        ("D3", "A2"),
        ("E2", "B2"),
        ("E2", "B2"),
        ("C3", "G2"),
        ("B2", "F#2"),
    ];
    let calm_bass: String = roots
        .iter()
        .map(|(root, fifth)| format!("{root} . . . . . . - {fifth} . . . . . . - "))
        .collect();
    // Hot bass: eighths, the octave up on the off-beats.
    let hot_bass: String = roots
        .iter()
        .map(|(root, _)| {
            let high = octave_up(root);
            format!("{root} . {high} . {root} . {high} . {root} . {high} . {root} . {high} . ")
        })
        .collect();
    let calm_drums = "h - h - h - h - h - h - o . . - ".repeat(16);
    let groove = "k h h h s h k h k h h h s h h h ";
    let hot_drums = format!(
        "{}{}{}",
        groove.repeat(7),
        "k h h h s h k h k h h h s h s s ",
        groove.repeat(7)
    ) + "k h s h k h s h s s s s s . s s";
    // Harmony: off-beat chords, the echo in the B part (bars 9 to 12).
    let mut harmony = chords(&STAGE_CHORDS, "- - x . - - x . - - x . - - x .");
    let echo_start = 8 * BAR;
    for row in echo_start..12 * BAR {
        harmony[row] = match lead[row - 3] {
            Row::On { note, .. } => Row::On {
                note,
                instrument: 2,
            },
            other => other,
        };
    }
    if harmony[echo_start] == Row::Hold {
        harmony[echo_start] = Row::Off;
    }
    song(
        6,
        16 * BAR,
        vec![
            voice(&[LEAD], lead.clone(), LEAD_GAIN, 0),
            voice(&[BASS], parse(&calm_bass), BASS_GAIN, 0),
            voice(&kit(), drums(&calm_drums), DRUM_GAIN, 0),
            voice(&HARMONY, harmony, HARMONY_GAIN, 1),
            voice(&[LEAD], lead, LEAD_GAIN, 2),
            voice(&[BASS], parse(&hot_bass), BASS_GAIN, 2),
            voice(&kit(), drums(&hot_drums), DRUM_GAIN, 2),
        ],
    )
}

/// `note` an octave up: `E2` -> `E3`.
fn octave_up(note: &str) -> String {
    let split = note.len() - 1;
    let octave: u8 = note[split..].parse().expect("an octave");
    format!("{}{}", &note[..split], octave + 1)
}

/// The boss: E phrygian, 180 BPM, 8 bars. Thin stabs that bend the motif
/// onto the flat second, fast minor arpeggios, driving octave bass with a
/// falling triangle kick, and the full kit.
pub fn boss() -> Song {
    let lead = bars(
        8,
        "E4 - B4 . - - A4 - B4 - D5 - F5 . . - | E5 . . - F5 - E5 - C5 . . - A4 - C5 -
         B4 - - B4 - - B4 - C5 . . - B4 - A4 - | D5 - - D5 - - D5 - F5 . . - E5 - D5 -
         E5 - - E5 - - G5 - F5 . . . E5 . . - | C5 - - C5 - - A4 - F4 . . . G4 . A4 -
         B4 . . . . . . - E5 - B4 - G4 - E4 - | F4 - - F4 - - F4 - E4 - F4 - G4 . A4 -",
    );
    let harmony = chords(
        &[
            "E4:0", "F4:1", "E4:0", "D4:0", "C4:1", "F4:1", "E4:0", "F4:1",
        ],
        "x . x . x . x . x . x . x . x .",
    );
    let roots = ["E2", "F2", "E2", "D2", "C2", "F2", "E2", "F2"];
    let bass: String = roots
        .iter()
        .map(|root| {
            let high = octave_up(root);
            format!("E3:1 . {high} . {root} . {high} . E3:1 . {high} . {root} . {high} . ")
        })
        .collect();
    let groove = "h h h h s h h h h h h h s h h h ";
    let hot = format!(
        "{}{}{}",
        "c . h h s h h h h h h h s h h h ",
        groove.repeat(6),
        "h h h h s h h h s . s s s s s s"
    );
    song(
        5,
        8 * BAR,
        vec![
            voice(&[STAB], lead, LEAD_GAIN, 0),
            voice(&HARMONY, harmony, HARMONY_GAIN, 0),
            voice(&[BASS, KICK_DROP], parse(&bass), BASS_GAIN, 0),
            voice(&kit(), drums(&hot), DRUM_GAIN, 0),
        ],
    )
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
            voice(&[LEAD], lead, 0.12, 0),
            voice(&HARMONY, harmony, HARMONY_GAIN, 0),
            voice(&[BASS, BASS_FADE], bass, 0.12, 0),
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
            voice(&[LEAD, LEAD_FADE], lead, 0.12, 0),
            voice(&[BASS, BASS_FADE], bass, 0.12, 0),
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
            voice(&[LEAD], lead, 0.11, 0),
            voice(&[SPARKLE], sparkle, 0.06, 0),
            voice(&[BASS, BASS_FADE], bass, 0.12, 0),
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
            voice(&[LEAD], lead, 0.11, 0),
            voice(&HARMONY, harmony, HARMONY_GAIN, 0),
            voice(&[BASS, BASS_FADE], bass, 0.11, 0),
            voice(&kit(), crash, DRUM_GAIN, 0),
        ],
    )
}

/// Every song and jingle, rendered.
pub fn tracks() -> Vec<Track> {
    vec![
        Track::new("title", &title(), vec![0b1], true),
        Track::new("stage", &stage(), vec![0b001, 0b011, 0b110], true),
        Track::new("boss", &boss(), vec![0b1], true),
        Track::new("clear", &clear(), vec![0b1], false),
        Track::new("over", &over(), vec![0b1], false),
        Track::new("best", &best(), vec![0b1], false),
        Track::new("victory", &victory(), vec![0b1], false),
    ]
}

#[cfg(test)]
mod tests;
