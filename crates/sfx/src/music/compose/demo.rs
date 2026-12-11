//! A small, original demo cue sheet written with the kit, the size the
//! plan gives an action game: an 8-bar title, a 16-bar stage, a hurry
//! and four jingles (`start`, `clear`, `over`, `best`). The kit's own
//! tests run on it (here and in `sandbox_ui::music::kit`), and it shows a
//! game's composer the shape of a sheet; no game plays it.

use super::{Band, CueSongs, bars, cat, cue_sheet, delayed, jingle, line, loop_song, n, rows};
use crate::music::{Row, Song};

/// A bar of driving eighths between two octaves of a root.
fn drive(low: &str, high: &str) -> String {
    format!("{low} . {high} . {low} . {high} . {low} . {high} . {low} . {high} .")
}

/// The title: C major, I vi IV V twice at 120 BPM, the lead echoed by
/// held chords.
pub fn title() -> Song {
    let lead = rows(&bars(&[
        "G4 . C5 . E5 . . . D5 . C5 . G4 . . .",
        "A4 . C5 . E5 . . . G5 . . . E5 . . .",
        "F5 . E5 . D5 . C5 . A4 . . . C5 . . .",
        "D5 . . . . . . . B4 . . . - - - -",
        "G4 . C5 . E5 . . . G5 . E5 . C6 . . .",
        "B5 . A5 . E5 . . . C5 . . . A4 . . .",
        "F5 . . . A5 . . . G5 . F5 . E5 . D5 .",
        "D5:2 . . . . . . . . . . . - - - -",
    ]));
    let chord = |c: &str| format!("{c} . . . . . . . {c} . . . . . . .");
    let chords: Vec<String> = ["C5:4", "A4:3", "F4:4", "G4:4"]
        .iter()
        .map(|c| chord(c))
        .collect();
    let root = |a: &str, b: &str| format!("{a} . . . . . . . {b} . . . . . . .");
    let roots = vec![
        root("C3", "G3"),
        root("A2", "E3"),
        root("F3", "C3"),
        root("G2", "D3"),
    ];
    let kit = cat(vec![
        n(7, "k . . . h . . . k . . . h . . ."),
        bars(&["k . . . h . . . k . h . s . s ."]),
    ]);
    loop_song(
        30,
        vec![
            Band::lead(lead),
            Band::echo(rows(&cat(vec![chords.clone(), chords]))),
            Band::bass(rows(&cat(vec![roots.clone(), roots]))),
            Band::drums(rows(&kit)),
        ],
    )
}

/// The stage: A dorian at 150 BPM, A A' B A', the lead echoed three
/// rows late.
pub fn stage_lead() -> Vec<Row> {
    let a = [
        "A4 . C5 . D5 . E5 . - . E5 . D5 . C5 .",
        "D5 . . . B4 . . . G4 . A4 . B4 . . .",
    ];
    let d = "F#5 . A5 . G5 . F#5 . E5 . D5 . B4 . . .";
    rows(&cat(vec![
        bars(&a),
        bars(&[
            "F#5 . . . E5 . D5 . A4 . . . D5 . E5 .",
            "E5 . . . . . . . - - A4:1 - C5:1 - E5:1 -",
        ]),
        bars(&a),
        bars(&[d, "A4 . . . . . . . . . . . - . . ."]),
        bars(&[
            "G5 . . . E5 . . . C5 . D5 . E5 . G5 .",
            "B5 . . . A5 . G5 . D5 . . . - . . .",
            "A5 . . . F#5 . . . D5 . E5 . F#5 . A5 .",
            "G5 . . . . . F#5 . E5 . . . B4 . . .",
        ]),
        bars(&a),
        bars(&[d, "A4 . . . . . E5 . D5 . C5 . B4 . - ."]),
    ]))
}

pub fn stage() -> Song {
    let lead = stage_lead();
    let turn = [drive("A2", "A3"), drive("G2", "G3"), drive("D3", "D4")];
    let a_bars = cat(vec![turn.to_vec(), vec![drive("A2", "A3")]]);
    let bass = cat(vec![
        a_bars.clone(),
        a_bars.clone(),
        vec![
            drive("C3", "C4"),
            drive("G2", "G3"),
            drive("D3", "D4"),
            drive("E3", "E4"),
        ],
        a_bars,
    ]);
    let beat = "k . h . s . h . k . k . s . h .";
    let fill = "k . h . s . h . s . s . s s s s";
    let kit = cat(vec![
        n(7, beat),
        vec![fill.to_owned()],
        bars(&["c . h . s . h . k . k . s . h ."]),
        n(6, beat),
        vec![fill.to_owned()],
    ]);
    loop_song(
        24,
        vec![
            Band::echo(delayed(&lead, 3)),
            Band::lead(lead),
            Band::bass(rows(&bass)),
            Band::drums(rows(&kit)),
        ],
    )
}

pub fn jingles() -> Vec<(&'static str, Song)> {
    vec![
        (
            "start",
            jingle(
                24,
                vec![
                    Band::lead(line("E5:1 - A5:1 - C#6 . . . E6:2 . . . . . . .")),
                    Band::echo(line("- - - - - - - - A4:4 . . . . . . .")),
                    Band::bass(line("A2 . . . E3 . . . A3:1 . . . . . . .")),
                    Band::drums(line("k . s . k . s . c . . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                24,
                vec![
                    Band::lead(line(
                        "C5:1 E5:1 G5 . D5:1 F#5:1 A5 . E5:1 G#5:1 B5 . A5:2 . . . . . . . . . . .",
                    )),
                    Band::echo(line("- - - - - - - - - - - - A4:4 . . . . . . . . . . .")),
                    Band::bass(line(
                        "C3 . . . D3 . . . E3 . . . A2:1 . . . . . . . . . . .",
                    )),
                    Band::drums(line("k . . . k . . . k . s s c . . . . . . . . . . .")),
                ],
            ),
        ),
        (
            "over",
            jingle(
                32,
                vec![
                    Band::lead(line("E5 . . D5 . . C5 . . B4 . . A4:2 . . . . .")),
                    Band::bass(line("A2 . . G2 . . F2 . . E2 . . A2:1 . . . . .")),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    Band::lead(line("C5:1 E5:1 G5:1 C6:1 E6:1 G6:2 . . . . . .")),
                    Band::bass(line("C3 . . G3 . . C4:1 . . . . .")),
                ],
            ),
        ),
    ]
}

pub fn sheet() -> CueSongs {
    cue_sheet(title(), stage(), 20, jingles())
}
