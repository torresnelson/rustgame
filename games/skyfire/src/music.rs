//! The Skyfire soundtrack, written for this game and rendered at start-up
//! by `sfx::music` (no audio files): a title theme, two stage loops (A
//! and B) in three danger levels each, a boss theme in two levels and four
//! jingles. One motif runs through them all: a rising fifth, a step back
//! down and a climb by step to the octave (E, B, A, B, D, E). The title
//! states it slowly in E dorian, stage A drives it in eighth notes in E
//! minor, stage B pushes it off the beat a whole step up in F sharp minor,
//! the boss bends its top onto the flat second (F) in E phrygian and
//! climbs, the victory turns it major and the game over lets it fall. The
//! cue sheet is in `plans/claude/skyfire.md` under `## Music`.
//!
//! Four voices at most sound at once, as on the classic chips: a pulse
//! lead, a pulse harmony (chords, an echo or a counter-melody), a triangle
//! bass and noise drums. The music peaks at `PEAK`, under the effects (0.1
//! to 0.45), and the leads stay mostly below 600 Hz, under the frequent
//! `shot` tick. Each level is louder and brighter than the one below it
//! (the tests measure RMS and zero crossings with `sfx::rms` and
//! `sfx::crossings_per_second`).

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

// Voice gains of the title and the jingles.
const LEAD_GAIN: f32 = 0.1;
const HARMONY_GAIN: f32 = 0.08;
const BASS_GAIN: f32 = 0.11;
const DRUM_GAIN: f32 = 0.06;

// The stage loops' gains (both arrangements), by stem. Level 1 is the
// calm core alone, thin: lead, bass, soft hats. Level 2 adds the
// harmony. Level 3 swaps the calm core for the hot one: the same lead a
// touch louder, the bass in octaves on every beat and the full kit.
// Every level peaks under `PEAK` (the tests measure it).
const CALM_LEAD_GAIN: f32 = 0.09;
const CALM_BASS_GAIN: f32 = 0.09;
const CALM_HATS_GAIN: f32 = 0.03;
const STAGE_HARMONY_GAIN: f32 = 0.08;
const HOT_LEAD_GAIN: f32 = 0.095;
const HOT_BASS_GAIN: f32 = 0.12;
const HOT_DRUM_GAIN: f32 = 0.07;

// The boss's gains, by stem: the fight (level 1) and the final layer
// (level 2), each a whole band of four voices.
const FIGHT_LEAD_GAIN: f32 = 0.09;
const FIGHT_HARMONY_GAIN: f32 = 0.08;
const FIGHT_BASS_GAIN: f32 = 0.12;
const FIGHT_DRUM_GAIN: f32 = 0.065;
const FINAL_LEAD_GAIN: f32 = 0.09;
const FINAL_HARMONY_GAIN: f32 = 0.12;
const FINAL_BASS_GAIN: f32 = 0.12;
const FINAL_DRUM_GAIN: f32 = 0.05;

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
/// The counter-melody of stage B: a round 50 percent pulse that swells a
/// little and sings with a slow vibrato under the lead.
const COUNTER: Instrument = Instrument {
    envelope: &[0.55, 0.6, 0.64, 0.66, 0.65, 0.63, 0.61, 0.6],
    vibrato: Vibrato {
        delay: 20,
        depth: 0.12,
        period: 14,
    },
    ..Instrument::new(Wave::Square { duty: 0.5 })
};
/// Held arpeggio chords on a 50 percent pulse: a small accent, then an
/// organ-like level. Under the loops' busier levels they carry most of
/// the extra weight for little extra peak (a square's peak is its level).
const fn held(arpeggio: &'static [i8]) -> Instrument {
    Instrument {
        arpeggio,
        envelope: &[0.8, 0.76, 0.73, 0.7],
        ..Instrument::new(Wave::Square { duty: 0.5 })
    }
}
const HELD_MINOR: Instrument = held(&[0, 3, 7]);
const HELD_MAJOR: Instrument = held(&[0, 4, 7]);
/// The stage's harmony instruments: held chords and the echo.
const STAGE_HARMONY: [Instrument; 3] = [HELD_MINOR, HELD_MAJOR, ECHO];
/// Stage B's harmony instruments: held chords and, `F#4:2`, the
/// counter-melody.
const STAGE_B_HARMONY: [Instrument; 3] = [HELD_MINOR, HELD_MAJOR, COUNTER];
/// The boss's harmony instruments: held minor and major chords, and
/// `B3:2` a diminished one (the phrygian turn back to E).
const BOSS_HARMONY: [Instrument; 3] = [HELD_MINOR, HELD_MAJOR, held(&[0, 3, 6])];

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
        groove: vec![frames_per_row],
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
/// soft eighth hats. Stem 1, the harmony: arpeggio chords struck off the
/// beat and held under the lead, and in the B part the lead's echo three
/// rows late. Stem 2, the hot core: the same lead over the bass in
/// octaves on every beat, a full kit and a fill.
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
    // Harmony: off-beat chords held to the next, the echo in the B part
    // (bars 9 to 12).
    let mut harmony = chords(&STAGE_CHORDS, "- - x . . . x . . . x . . . x .");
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
            voice(&[LEAD], lead.clone(), CALM_LEAD_GAIN, 0),
            voice(&[BASS], parse(&calm_bass), CALM_BASS_GAIN, 0),
            voice(&kit(), drums(&calm_drums), CALM_HATS_GAIN, 0),
            voice(&STAGE_HARMONY, harmony, STAGE_HARMONY_GAIN, 1),
            voice(&[LEAD], lead, HOT_LEAD_GAIN, 2),
            voice(&[BASS], parse(&hot_bass), HOT_BASS_GAIN, 2),
            voice(&kit(), drums(&hot_drums), HOT_DRUM_GAIN, 2),
        ],
    )
}

/// Stage B's lead: A A' B A'' (16 bars) in F sharp minor, the motif
/// pushed off the beat (three rows, three, two) so it lands between the
/// kicks.
fn stage_b_lead() -> Vec<Row> {
    bars(
        16,
        // A: F#m F#m D E
        "F#4 . . C#5 . . B4 . C#5 . . E5 . . F#5 . | . . . - E5 . C#5 . A4 . B4 . C#5 . - .
         D5 . . A4 . . F#4 . A4 . D5 . C#5 . B4 . | C#5 . . . B4 . . . G#4 . . . E4 . G#4 .
         F#4 . . C#5 . . B4 . C#5 . . E5 . . F#5 . | . . . - E5 . F#5 . E5 . C#5 . B4 . A4 .
         B4 . . D5 . . C#5 . B4 . A4 . F#4 . A4 . | G#4 . . . F4 . . . G#4 . C#5 . . . - .
         A4 . . . C#5 . . . E5 . . . . . D5 . | C#5 . B4 . . . G#4 . . . E4 . . . - .
         F#4 . A4 . D5 . . . C#5 . D5 . E5 . . . | E5 . . . . . . - D5 . C#5 . B4 . G#4 .
         F#4 . . C#5 . . B4 . C#5 . . E5 . . F#5 . | . . . - E5 . C#5 . A4 . B4 . C#5 . - .
         D5 . . . F#5 . . . E5 . . . C#5 . . . | C#5 . . . G#4 . . . F4 . . . C#4 . - .",
    )
}

/// Stage B's harmony: in the A parts a counter-melody of long notes that
/// moves against the lead (down when it climbs), in the B part (A major's
/// colour) chords struck three, three and two rows apart.
fn stage_b_harmony() -> Vec<Row> {
    let counter_a =
        "C#4:2 . . . . . . . B3:2 . . . A3:2 . . . | A3:2 . . . . . . . C#4:2 . . . . . . -
         D4:2 . . . . . . . F#4:2 . . . E4:2 . . . | E4:2 . . . . . . . D4:2 . . . B3:2 . . -
         C#4:2 . . . . . . . B3:2 . . . A3:2 . . . | A3:2 . . . C#4:2 . . . E4:2 . . . . . . -
         F#4:2 . . . . . . . D4:2 . . . B3:2 . . . | F4:2 . . . . . . . C#4:2 . . . . . . -";
    let counter_end =
        "C#4:2 . . . . . . . B3:2 . . . A3:2 . . . | A3:2 . . . . . . . C#4:2 . . . . . . -
         D4:2 . . . . . . . A3:2 . . . F#3:2 . . . | F4:2 . . . . . . . G#3:2 . . . . . . -";
    let mut rows = bars(8, counter_a);
    rows.extend(chords(
        &["A3:1", "E4:1", "D4:1", "E4:1"],
        "x . . x . . x . x . . x . . x -",
    ));
    rows.extend(bars(4, counter_end));
    rows
}

/// Stage B: the same motif a whole step up, F sharp minor turning to A
/// major in the B part, 150 BPM, 16 bars, in the three stems of
/// [`stage`] so the levels mean the same. Stem 0: the lead, a dotted bass
/// (three beats and a half, three, two), soft hats in threes. Stem 1: a
/// counter-melody, chords in the B part. Stem 2: the same lead over a
/// galloping octave bass and a kit that pushes the kick off the beat.
pub fn stage_b() -> Song {
    let lead = stage_b_lead();
    let roots = [
        ("F#2", "C#3"),
        ("F#2", "C#3"),
        ("D2", "A2"),
        ("E2", "B2"),
        ("F#2", "C#3"),
        ("F#2", "C#3"),
        ("B2", "F#2"),
        ("C#3", "G#2"),
        ("A2", "E3"),
        ("E2", "B2"),
        ("D2", "A2"),
        ("E2", "B2"),
        ("F#2", "C#3"),
        ("F#2", "C#3"),
        ("D2", "A2"),
        ("C#3", "G#2"),
    ];
    let calm_bass: String = roots
        .iter()
        .map(|(root, fifth)| format!("{root} . . . . - {fifth} . . . . - {root} . . - "))
        .collect();
    // Hot bass: a gallop, root and octave, the fifth on the last beat.
    let hot_bass: String = roots
        .iter()
        .map(|(root, fifth)| {
            let (high, top) = (octave_up(root), octave_up(fifth));
            format!(
                "{root} . {high} {root} {root} . {high} {root} \
                 {root} . {high} {root} {fifth} . {top} {fifth} "
            )
        })
        .collect();
    let calm_drums = "h - - h - - h - h - - h - - h - ".repeat(16);
    let groove = "k h o . s h h k . k o . s h k h ";
    let fill = "k h o . s h h k s . s s k s s s ";
    let hot_drums = format!("{}{fill}{}{fill}", groove.repeat(7), groove.repeat(7));
    song(
        6,
        16 * BAR,
        vec![
            voice(&[LEAD], lead.clone(), CALM_LEAD_GAIN, 0),
            voice(&[BASS], parse(&calm_bass), CALM_BASS_GAIN, 0),
            voice(&kit(), drums(&calm_drums), CALM_HATS_GAIN, 0),
            voice(&STAGE_B_HARMONY, stage_b_harmony(), STAGE_HARMONY_GAIN, 1),
            voice(&[LEAD], lead, HOT_LEAD_GAIN, 2),
            voice(&[BASS], parse(&hot_bass), HOT_BASS_GAIN, 2),
            voice(&kit(), drums(&hot_drums), HOT_DRUM_GAIN, 2),
        ],
    )
}

/// `rows` moved up by `semitones`.
fn transpose(rows: &[Row], semitones: u8) -> Vec<Row> {
    rows.iter()
        .map(|&row| match row {
            Row::On { note, instrument } => Row::On {
                note: note + semitones,
                instrument,
            },
            other => other,
        })
        .collect()
}

/// `note` an octave up: `E2` -> `E3`.
fn octave_up(note: &str) -> String {
    let split = note.len() - 1;
    let octave: u8 = note[split..].parse().expect("an octave");
    format!("{}{}", &note[..split], octave + 1)
}

/// The boss's lead: the stabbed motif (8 bars, as round two had it), then
/// a B part that climbs: one two-bar cell, a rising arpeggio and a fall
/// back, on F, then G, then A, and a last bar on B diminished that turns
/// back down to E through F.
fn boss_lead() -> Vec<Row> {
    bars(
        16,
        // A: Em F Em Dm C F Em F
        "E4 - B4 . - - A4 - B4 - D5 - F5 . . - | E5 . . - F5 - E5 - C5 . . - A4 - C5 -
         B4 - - B4 - - B4 - C5 . . - B4 - A4 - | D5 - - D5 - - D5 - F5 . . - E5 - D5 -
         E5 - - E5 - - G5 - F5 . . . E5 . . - | C5 - - C5 - - A4 - F4 . . . G4 . A4 -
         B4 . . . . . . - E5 - B4 - G4 - E4 - | F4 - - F4 - - F4 - E4 - F4 - G4 . A4 -
         F4 - - F4 - - A4 - C5 . . - A4 - C5 - | D5 . . - C5 - A4 - F4 . . - G4 - A4 -
         G4 - - G4 - - B4 - D5 . . - B4 - D5 - | E5 . . - D5 - B4 - G4 . . - A4 - B4 -
         A4 - - A4 - - C5 - E5 . . - C5 - E5 - | F5 . . - E5 - C5 - A4 . . - B4 - C5 -
         B4 - - B4 - - D5 - F5 . . - D5 - B4 - | F5 . . - E5 . . - D5 - C5 - B4 . . -",
    )
}

/// The boss's chords, one per bar: the round two progression, then the
/// climb F F G G Am Am, B diminished, F.
const BOSS_CHORDS: [&str; 16] = [
    "E4:0", "F4:1", "E4:0", "D4:0", "C4:1", "F4:1", "E4:0", "F4:1", // A
    "F4:1", "F4:1", "G4:1", "G4:1", "A3:0", "A3:0", "B3:2", "F4:1", // B
];
/// The boss's bass roots, one per bar.
const BOSS_ROOTS: [&str; 16] = [
    "E2", "F2", "E2", "D2", "C2", "F2", "E2", "F2", // A
    "F2", "F2", "G2", "G2", "A2", "A2", "B2", "F2", // B
];

/// The boss: E phrygian, 180 BPM, 16 bars, in two stems, each a whole
/// band. Stem 0, the fight (level 1): thin stabs that bend the motif onto
/// the flat second, fast arpeggio chords in eighths, octave bass in
/// eighths with a falling triangle kick on beats one and three, hats and
/// snares in sixteenths. Stem 1, the final layer (level 2): the same
/// stabs, the chords an octave up, the bass pumping root and octave on
/// every sixteenth, kick, snare and sixteenth hats, and a snare roll in
/// the last bar.
pub fn boss() -> Song {
    let lead = boss_lead();
    let harmony = chords(&BOSS_CHORDS, "x . x . x . x . x . x . x . x .");
    let fight_bass: String = BOSS_ROOTS
        .iter()
        .map(|root| {
            let high = octave_up(root);
            format!("E3:1 . {high} . {root} . {high} . E3:1 . {high} . {root} . {high} . ")
        })
        .collect();
    let final_bass: String = BOSS_ROOTS
        .iter()
        .map(|root| format!("{root} {} ", octave_up(root)).repeat(8))
        .collect();
    let groove = "h h h h s h h h h h h h s h h h ";
    let fill = "h h h h s h h h s . s s s s s s ";
    let fight_drums = format!(
        "{}{}{fill}{}{fill}",
        "c . h h s h h h h h h h s h h h ",
        groove.repeat(6),
        // The B part: the kick joins on beats one and three.
        "k h h h s h h h k h h h s h h h ".repeat(7)
    );
    let push = "k h h k s h k h k h h k s h k h ";
    let final_drums = format!(
        "{}{}{}",
        "c . h k s h k h k h h k s h k h ",
        push.repeat(14),
        "s s s s s s s s s s s s s s s s"
    );
    song(
        5,
        16 * BAR,
        vec![
            voice(&[STAB], lead.clone(), FIGHT_LEAD_GAIN, 0),
            voice(&BOSS_HARMONY, harmony.clone(), FIGHT_HARMONY_GAIN, 0),
            voice(&[BASS, KICK_DROP], parse(&fight_bass), FIGHT_BASS_GAIN, 0),
            voice(&kit(), drums(&fight_drums), FIGHT_DRUM_GAIN, 0),
            voice(&[STAB], lead, FINAL_LEAD_GAIN, 1),
            voice(
                &BOSS_HARMONY,
                transpose(&harmony, 12),
                FINAL_HARMONY_GAIN,
                1,
            ),
            voice(&[BASS], parse(&final_bass), FINAL_BASS_GAIN, 1),
            voice(&kit(), drums(&final_drums), FINAL_DRUM_GAIN, 1),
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
        Track::new("stage2", &stage_b(), vec![0b001, 0b011, 0b110], true),
        Track::new("boss", &boss(), vec![0b01, 0b10], true),
        Track::new("clear", &clear(), vec![0b1], false),
        Track::new("over", &over(), vec![0b1], false),
        Track::new("best", &best(), vec![0b1], false),
        Track::new("victory", &victory(), vec![0b1], false),
    ]
}

#[cfg(test)]
mod tests;
