//! Arena's music ("The steam games"): a heroic fanfare for a contest of
//! steam engines, a cue sheet in C major (with a mixolydian B flat and
//! the A flat, B flat, C of a brass band's big cadence) written with the
//! collection kit (`sfx::music::compose`) and played through
//! `sandbox_ui::music::cues` under the kit's default names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 129 BPM (28 frames a beat) | 8 | the gates open: a fanfare over brass chords and steam |
//! | `stage` | loop | 150 BPM (24) | 16 | a heroic drive, pistons chuffing, gears turning |
//! | `stage` hurry | loop | 189 BPM (19) | 16 | the stage, faster: full steam |
//! | `start` | jingle | 150 BPM | 2.1 s | a snare roll and a whistle, the call up to G |
//! | `clear` | jingle | 171 BPM | 2.7 s | three climbs, a whistle, up to the high C |
//! | `over` | jingle | 138 BPM | 2.5 s | a gentle fall and a turn back up onto C, a sigh of steam |
//! | `best` | jingle | 200 BPM | 1.4 s | a bright C major run and a whistle |
//!
//! The motif is a herald's call: three tongued notes on C, a drop of a
//! fourth to G and a climb by steps to E, answered by a leap up from
//! below. The lead is a trumpet ([`TRUMPET`](steam::TRUMPET): a bright 25 % pulse that
//! scoops up from a tone below, its low-pass opening like a bell, with a
//! little vibrato, and [`steam::slurred`] for valve slides). The bass drives in
//! eighths like pistons and the echo chugs short major chords on every
//! off-beat; the drums are an engine, kick and snare with a steam chuff
//! ([`CHUFF`](steam::CHUFF)) on the off sixteenths. In the middle section, which moves
//! to D major, the echo turns into gears ([`GEAR`](steam::GEAR): a three-row figure
//! turning against the four-row beat) under long slurred trumpet notes;
//! each half ends in a steam hiss ([`HISS`](steam::HISS)), and a pulse whistle
//! ([`WHISTLE`](steam::WHISTLE)) slides up a fourth into the cadences. The loops play at
//! [`LOOP_LEVEL`], about 3 dB under the house band, so the robot's soft
//! shot still leads them. The lead stays between F4 and G5 in play
//! (under 800 Hz), below the robot's shot (1400 to 900 Hz, up to 15 a
//! second), and the bass in octave 3 (nothing under 130 Hz), so a phone
//! speaker plays all of it. Every line is original.

use sfx::music::Song;
use sfx::music::compose::steam::{self, Steam, gears};
use sfx::music::compose::{Band, CueSongs, bars, cat, cue_sheet, jingle, line, loop_song, n, rows};

/// The stage's frames a beat: 150 BPM.
pub const STAGE_TEMPO: u32 = 24;

/// The hurry's frames a beat: 189 BPM.
pub const HURRY_TEMPO: u32 = 19;

/// The title's frames a beat: 129 BPM.
pub const TITLE_TEMPO: u32 = 28;

/// The band's level in Arena's loops: about 3 dB under the house
/// band, because the robot's shot is the softest action effect in the
/// collection (peak 0.14, up to 15 a second) and must still lead the
/// music on a phone.
pub const LOOP_LEVEL: f32 = 0.7;

/// Arena's whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

/// A bar of the bass drive in eighths, like pistons: root, root, fifth,
/// root, then root, fifth, root, fifth.
fn drive(root: &str, fifth: &str) -> String {
    format!(
        "{root}:2 . {root}:2 . {fifth}:2 . {root}:2 . {root}:2 . {fifth}:2 . {root}:2 . {fifth}:2 ."
    )
}

/// A bar of two chords on beats one and three, struck and let go.
fn halves(a: &str, b: &str) -> String {
    format!("{a} . - - - - - - {b} . - - - - - -")
}

/// Off-beat chords on the "and" of every beat, one row each: the chug.
fn offbeats(chord: &str) -> String {
    format!("- - {chord} - - - {chord} - - - {chord} - - - {chord} -")
}

/// The title: eight bars of the gates opening, the herald's call over
/// half-note brass chords and held bass, kick and snare stamping with a
/// chuff, a whistle and a hiss of steam halfway.
fn title() -> Song {
    let lead = rows(&bars(&[
        "C5 . . . G4 . . . C5:1 C5:1 C5:1 - E5 . . .",
        "F5 . . . . . . . E5 . . . C5 . . .",
        "D5 . . . . . . . Bb4:1 - D5:1 - F5 . . .",
        "G5 . . . . . . . . . . . - - - -",
        "C5 . . . G4 . . . C5:1 C5:1 C5:1 - G5 . . .",
        "E5 . . . . . . . C5 . . . A4 . C5 .",
        "F5 . . . . . . . D5 . . . E5 . F5 .",
        "G5:2 . . . . . . . . . . . - - - -",
    ]));
    let chords = rows(&[
        halves("C4:4", "C4:4"),
        halves("F3:4", "F3:4"),
        halves("Bb3:4", "Bb3:4"),
        "G3:4 . - - - - - - - - - - D5:9 . . -".to_owned(),
        halves("C4:4", "C4:4"),
        halves("A3:3", "A3:3"),
        halves("F3:4", "G3:4"),
        halves("C4:4", "C4:4"),
    ]);
    let held = |a: &str, b: &str| format!("{a}:2 . . . . . . . {b}:2 . . . . . . .");
    let bass = rows(&[
        held("C3", "G3"),
        held("F3", "C4"),
        held("Bb3", "F3"),
        held("G3", "B3"),
        held("C3", "G3"),
        held("A3", "E3"),
        held("F3", "G3"),
        held("C3", "G3"),
    ]);
    let stamp = "k . . . s . . k . . k . s . p .";
    let kit = rows(&cat(vec![
        bars(&["c . . . s . . k . . k . s . p ."]),
        n(2, stamp),
        bars(&["k . . . s . . k x . . . . . . ."]),
        n(3, stamp),
        bars(&["k . . . s . . k . . k . s s s s"]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Steam::lead(steam::TRUMPETS, lead),
            Steam::works(chords),
            Band::bass(bass),
            Band::drums(kit),
        ],
    )
    .scaled(LOOP_LEVEL)
}

/// The stage: A (C, F, B flat, G) A' (to G through D minor) B (gears
/// over C, A minor, D and G, the trumpet sliding) and A'' home through
/// A flat and B flat, each half ending in steam.
fn stage() -> Song {
    let a1 = "C5:1 C5:1 C5:1 - G4 . . . C5 . . D5 E5 . . .";
    let a2 = "F5 . . . . . C5:1 - A4:1 - C5 . F5 . . .";
    let lead = rows(&bars(&[
        a1,
        a2,
        "D5 . . . . . Bb4:1 - F4:1 - Bb4 . D5 . . .",
        "D5 . . . B4 . . . G4:1 - B4:1 - D5 . . .",
        a1,
        "F5 . . . . . C5:1 - F5:1 - G5 . . . . .",
        "F5 . . E5 . . D5 . . . C5 . D5 . . .",
        "B4 . . . . . . . - - G4:1 - B4:1 - D5:1 -",
        "E5 . . . . . . . D5:3 . . . E5:3 . . .",
        "C5 . . . . . . . - - A4:1 - C5:1 - E5 .",
        "F#5 . . . . . . . E5:3 . . . D5:3 . . .",
        "D5 . . . . . . . - - G4:1 B4:1 D5:1 - F5:1 -",
        a1,
        a2,
        "Eb5 . . . . . Ab4:1 - C5:1 - Eb5 . . . . .",
        "F5 . . . . . D5:1 - F5:1 - G5 . . . - -",
    ]));
    let echo = rows(&cat(vec![
        ["C4:4", "F3:4", "Bb3:4", "G3:4", "C4:4", "F3:4", "D4:3"]
            .iter()
            .map(|c| offbeats(c))
            .collect(),
        bars(&["D5:9 . . . . . - - - - G3:4 - - - G3:4 -"]),
        vec![
            gears("C4", "E4", "G4"),
            gears("A3", "C4", "E4"),
            gears("D4", "F#4", "A4"),
            gears("D4", "G4", "B4"),
        ],
        ["C4:4", "F3:4", "Ab3:4", "Bb3:4"]
            .iter()
            .map(|c| offbeats(c))
            .collect(),
    ]));
    let bass = rows(&[
        drive("C3", "G3"),
        drive("F3", "C4"),
        drive("Bb3", "F3"),
        drive("G3", "D4"),
        drive("C3", "G3"),
        drive("F3", "C4"),
        drive("D3", "A3"),
        drive("G3", "D4"),
        drive("C3", "G3"),
        drive("A3", "E4"),
        drive("D3", "A3"),
        drive("G3", "D4"),
        drive("C3", "G3"),
        drive("F3", "C4"),
        drive("Ab3", "Eb4"),
        drive("Bb3", "F3"),
    ]);
    let beat = "k . p p s . p p k . p p s . p p";
    let kit = rows(&cat(vec![
        bars(&["c . p p s . p p k . p p s . p p"]),
        n(2, beat),
        bars(&["k . p p s . p p k . s . s s p p"]),
        n(3, beat),
        bars(&["k . p p s . p p s s s s x . . ."]),
        bars(&["c . p p s . p p k . p p s . p p"]),
        n(2, beat),
        bars(&["k . p p s . p p k . s s s s s s"]),
        n(3, beat),
        bars(&["k . p p s . p p s s s s x . . ."]),
    ]));
    loop_song(
        STAGE_TEMPO,
        vec![
            Steam::lead(steam::TRUMPETS, lead),
            Steam::works(echo),
            Band::bass(bass),
            Band::drums(kit),
        ],
    )
    .scaled(LOOP_LEVEL)
}

/// The jingles under the kit's default names, plus `best`.
fn jingles() -> Vec<(&'static str, Song)> {
    vec![
        (
            "start",
            jingle(
                24,
                vec![
                    Steam::lead(
                        steam::TRUMPETS,
                        line("C5:1 C5:1 C5:1 - G4 . . . C5:1 - E5:1 - G5:2 . . . . . ."),
                    ),
                    Steam::works(line("G4:9 . . . . . - - - - - - C4:4 . . . . . .")),
                    Band::bass(line("C3:2 . . . G3:2 . . . C3:2 . G3:2 . C3:1 . . . . . .")),
                    Band::drums(line("s s s s s s s s k . p p c . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                21,
                vec![
                    Steam::lead(
                        steam::TRUMPETS,
                        line(
                            "E4:1 G4:1 C5:1 - F4:1 A4:1 D5:1 - G4:1 B4:1 E5:1 - E5:1 - F5:1 F5:1 G5:3 . . . C6:2 . . . . . .",
                        ),
                    ),
                    Steam::works(line(
                        "- - - - - - - - - - - - - - - - D5:9 . . . C4:4 . . . . . .",
                    )),
                    Band::bass(line(
                        "C3:2 . . . D3:2 . . . E3:2 . . . F3:2 . . . G3:2 . . . C3:1 . . . . . .",
                    )),
                    Band::drums(line(
                        "k . h . k . h . k . h . s s s s c . . . s s s s c . . .",
                    )),
                ],
            ),
        ),
        (
            "over",
            jingle(
                26,
                vec![
                    Steam::lead(
                        steam::TRUMPETS,
                        line("E5 . . D5 . . C5 . . . A4 . . B4 . C5:2 . . . . ."),
                    ),
                    Steam::works(line(
                        "C4:4 . . . . . F3:4 . . . D4:3 . . G3:4 . E4:2 . . . . .",
                    )),
                    Band::bass(line(
                        "C3:2 . . . . . F3:2 . . . D3:2 . . G3:2 . C3:1 . . . . .",
                    )),
                    Band::drums(line("- - - - - - - - - - - - - - - x . . . . .")),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    Steam::lead(
                        steam::TRUMPETS,
                        line("C5:1 E5:1 G5:1 - E5:1 G5:1 C6:2 . . . . . . . ."),
                    ),
                    Steam::works(line("- - - - - - G5:9 . . . . . . - -")),
                    Band::bass(line("C3:2 . . G3:2 . . C4:1 . . . . . . . .")),
                ],
            ),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_ui::music::cues::{self, CueNames};
    use sandbox_ui::music::kit;

    fn names() -> CueNames {
        CueNames {
            best: Some("best"),
            ..CueNames::default()
        }
    }

    #[test]
    fn the_sheet_is_whole() {
        let misses = kit::check_sheet(&cues::tracks(&songs()), &names());
        assert!(misses.is_empty(), "{misses:#?}");
    }

    #[test]
    fn the_loops_are_clean_and_under_the_peak() {
        let misses = kit::check_loops(&cues::tracks(&songs()));
        assert!(misses.is_empty(), "{misses:#?}");
    }

    #[test]
    fn the_music_fits_its_budget() {
        let sheet = songs();
        assert!(sheet.samples() <= kit::MUSIC_BUDGET, "{}", sheet.samples());
        let misses = kit::check_memory(&cues::tracks(&sheet), kit::MUSIC_BUDGET);
        assert!(misses.is_empty(), "{misses:#?}");
    }

    #[test]
    fn the_music_renders_the_same_every_time() {
        let misses = kit::check_repeat(|| cues::tracks(&songs()));
        assert!(misses.is_empty(), "{misses:#?}");
    }

    #[test]
    fn the_loops_keep_out_of_the_deep_bass() {
        // The kit demo's stage is -8.5 dB under 120 Hz; a phone plays
        // none of it, so these loops keep well under that (the pulse
        // bass puts its weight in harmonics a phone plays).
        let sheet = songs();
        for (name, song) in [
            ("title", sheet.title.clone()),
            ("stage", sheet.stage.clone()),
            ("hurry", sheet.hurry()),
        ] {
            let deep = sfx::measure::sub_share(&sfx::music::render(&song));
            assert!(deep < -14.0, "{name}: {deep:.1} dB under 120 Hz");
        }
    }

    #[test]
    fn the_kill_and_the_shot_sit_over_every_loop() {
        let misses = kit::check_mix(
            &cues::tracks(&songs()),
            &crate::sounds::sounds(),
            &[("death", 1.0), ("player_hit", 1.0), ("shot", 0.0)],
            &[("death", 1.0), ("player_hit", 1.0), ("shot", 0.0)],
        );
        assert!(misses.is_empty(), "{misses:#?}");
    }

    /// Writes every track as WAV (each loop also twice, for the seam)
    /// and prints the mix table, when `SONGS_WAV_DIR` names a folder.
    #[test]
    fn write_the_songs_when_asked() {
        let Some(dir) = std::env::var_os("SONGS_WAV_DIR") else {
            return;
        };
        let tracks: Vec<_> = cues::tracks(&songs())
            .into_iter()
            .map(sandbox_ui::music::Track::render_now)
            .collect();
        let written = kit::write_wavs(&tracks, std::path::Path::new(&dir)).expect("wavs");
        println!("{}", kit::mix_table(&tracks));
        println!("{} files, {} samples", written.len(), songs().samples());
    }
}
