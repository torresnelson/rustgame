//! Dive's music: a heroic airship-dogfight cue sheet in F major (with
//! the mixolydian flat seventh, E flat, for the lift), in the house
//! steampunk brass-band style, written with the collection kit
//! (`sfx::music::compose`) and played through `sandbox_ui::music::cues`
//! under the kit's default names plus `best`.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 138.5 BPM (26 frames a beat) | 8 | the fleet takes off: a trumpet call over oom-pah and engine chuffs |
//! | `stage` | loop | 150 BPM (24) | 16 | the dogfight: a driving tuba in eighths, chuffs on the off-beats |
//! | `stage` hurry | loop | 180 BPM (20) | 16 | the stage, faster, for the last few insects |
//! | `start` | jingle | 150 BPM | 2.3 s | a bugle call up to a high C and a steam whistle |
//! | `clear` | jingle | 150 BPM | 2.6 s | three climbs, F B flat C7, a turn down home to F |
//! | `over` | jingle | 150 BPM | 2.5 s | the airship goes down: a chromatic fall, a hiss, F |
//! | `best` | jingle | 200 BPM | 1.3 s | a trumpet flourish up to a high F |
//!
//! The steampunk is in the band: the trumpet lead (the horn with a
//! brighter bell and a herald's attack, scooping up into each note), a
//! tuba driving in octave 3, chord stabs on two and four, gear teeth in
//! the B section, and steam: piston chuffs on the off-beats for the
//! engines, a hiss at section ends and whistles sliding up a fourth at
//! the ends of phrases, like a ship peeling off into a dive.
//!
//! The motif is a call to the guns: a tongued repeated note, a leap up
//! a fourth held, and a dotted climb to the third. The stage keeps the
//! trumpet mostly between G4 and A5, under the ship's shot (0.9 to
//! 1.7 kHz, the most frequent effect), and the bass in octave 3.
//!
//! The stage is one layer: every stage level plays the full band (two
//! layers would hold the stage and hurry twice, over the 8 MiB budget).
//! Every line is original, and none echoes the tunes of the
//! formation-diving arcade games of the 1980s.

use sfx::music::Song;
use sfx::music::compose::steam::{self, Steam, gears, oom, pah, walk};
use sfx::music::compose::{Band, CueSongs, bars, cat, cue_sheet, jingle, line, loop_song, n, rows};

/// The stage's frames a beat: 150 BPM, a dogfight.
pub const STAGE_TEMPO: u32 = 24;

/// The hurry's frames a beat: 180 BPM.
pub const HURRY_TEMPO: u32 = 20;

/// The title's frames a beat: 138.5 BPM.
pub const TITLE_TEMPO: u32 = 26;

/// Dive's whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

/// A driving tuba bar: eighths on the root with the fifth on the
/// second and fourth beats' off-beats.
fn drive(root: &str, fifth: &str) -> String {
    format!(
        "{root}:3 - {root}:3 - {root}:3 - {fifth}:3 - {root}:3 - {root}:3 - {root}:3 - {fifth}:3 -"
    )
}

// ---------------------------------------------------------------------
// The cues.

/// The title: eight bars of the trumpet call (F B flat E flat F, then
/// D minor B flat C7 F) over the oom-pah and the engines, a whistle at
/// the half.
fn title() -> Song {
    let tune = rows(&bars(&[
        "C5:1 - C5:1 - F5 . . . . . G5 . A5 . . .",
        "D5 . . . F5 . . . Bb4 . . . D5 . C5 .",
        "Eb5 . . . G5 . . . Bb5 . . . G5 . Eb5 .",
        "F5 . . . C5 . . . A4 . . . - - - -",
        "A4:1 - A4:1 - D5 . . . . . E5 . F5 . . .",
        "G5 . . . F5 . . . D5 . . . Bb4 . . .",
        "C5 . . E5 G5 . . . Bb5 . A5 . G5 . E5 .",
        "F5:2 . . . . . . . . . . . - - - -",
    ]));
    let chords = rows(&[
        pah("F4:6"),
        pah("Bb4:6"),
        pah("Eb4:6"),
        "- - - - F4:6 . - - - - - - C5:9 . . -".to_owned(),
        pah("D4:7"),
        pah("Bb4:6"),
        pah("C4:8"),
        "F4:6 . - - - - - - - - - - - - - -".to_owned(),
    ]);
    let tuba = rows(&[
        oom("F3", "C3"),
        oom("Bb3", "F3"),
        oom("Eb3", "Bb3"),
        oom("F3", "C3"),
        oom("D3", "A3"),
        oom("Bb3", "F3"),
        walk("C3", "G3", "D3", "E3"),
        oom("F3", "C3"),
    ]);
    let engine = "k . p . s . p . k . p . s . p .";
    let kit = rows(&cat(vec![
        n(3, engine),
        bars(&["k . p . s . p . k . s . x . . ."]),
        n(3, engine),
        bars(&["k . p . s . p . k . s . x . . ."]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Steam::lead(steam::TRUMPETS, tune),
            Steam::works(chords),
            Steam::tuba(tuba),
            Band::drums(kit),
        ],
    )
}

/// The stage: A (F E flat B flat C), A' (home to F with a whistle), B
/// (D minor B flat C C7: the gears turn, a whistle home) and A''.
fn stage() -> Song {
    let a1 = "C5 . . F5 . . A5 . . . G5 . F5 . . .";
    let a2 = "G5 . . Eb5 . . Bb4 . . . C5 . Eb5 . . .";
    let a3 = "D5 . . F5 . . G5 . . . F5 . D5 . . .";
    let tune = rows(&bars(&[
        a1,
        a2,
        a3,
        "C5 . . . . . G4 . A4 . Bb4 . C5 . . .",
        a1,
        a2,
        a3,
        "F5:2 . . . . . . . . . . . C5:4 . . .",
        "A4:1 - A4:1 - D5 . . . F5 . . . E5 . D5 .",
        "F5 . . . D5 . . . Bb4 . . . - - - -",
        "G4:1 - G4:1 - C5 . . . E5 . . . G5 . . .",
        "A5 . G5 . E5 . C5 . Bb4 . . . G4:4 . . .",
        a1,
        a2,
        a3,
        "C5 . . . E5 . . . F5 . . . - - - -",
    ]));
    let (f, eb, bb, c) = (pah("F4:6"), pah("Eb4:6"), pah("Bb4:6"), pah("C5:6"));
    let chords = rows(&[
        f.clone(),
        eb.clone(),
        bb.clone(),
        c.clone(),
        f.clone(),
        eb.clone(),
        bb.clone(),
        "F4:6 . - - - - - - - - - - - - - -".to_owned(),
        gears("D5", "F5", "A5"),
        gears("D5", "F5", "Bb5"),
        gears("C5", "E5", "G5"),
        "- - - - C4:8 . - - - - - - C5:9 . . -".to_owned(),
        f,
        eb,
        bb,
        c,
    ]);
    let tuba = rows(&[
        drive("F3", "C3"),
        drive("Eb3", "Bb3"),
        drive("Bb3", "F3"),
        drive("C3", "G3"),
        drive("F3", "C3"),
        drive("Eb3", "Bb3"),
        drive("Bb3", "F3"),
        drive("F3", "C3"),
        drive("D3", "A3"),
        drive("Bb3", "F3"),
        drive("C3", "G3"),
        walk("C3", "G3", "D3", "E3"),
        drive("F3", "C3"),
        drive("Eb3", "Bb3"),
        drive("Bb3", "F3"),
        walk("C3", "G3", "D3", "E3"),
    ]);
    let engine = "k . p h s . p h k . p h s . p h";
    let kit = rows(&cat(vec![
        n(3, engine),
        bars(&["k . p h s . p h k . s . x . . ."]),
        n(3, engine),
        bars(&["k . p h s . p h k . s . x . . ."]),
        n(3, "k . p . s . p . k k p . s . p ."),
        bars(&["k . p . s . p . s . s . x . . ."]),
        n(3, engine),
        bars(&["k . p h s . p h k k s . s s s s"]),
    ]));
    loop_song(
        STAGE_TEMPO,
        vec![
            Steam::lead(steam::TRUMPETS, tune),
            Steam::works(chords),
            Steam::tuba(tuba),
            Band::drums(kit),
        ],
    )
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
                        line("C5:1 C5:1 C5:1 - F5 . . . G5:1 - A5:1 - C6:2 . . . . . . ."),
                    ),
                    Steam::works(line("- - - - F4:6 . - - - - - - C5:9 . . . . . - -")),
                    Steam::tuba(line(
                        "F3:3 . - - F3:3 . - - C3:3 . - - C3:3 . F3:1 . . . . . .",
                    )),
                    Band::drums(line("k . p . k . p . s . p . s s c . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                24,
                vec![
                    Steam::lead(
                        steam::TRUMPETS,
                        line(
                            "A4:1 C5:1 F5 . . Bb4:1 D5:1 G5 . . C5:1 E5:1 Bb5 . . C6:1 A5:1 F5:2 . . . . . .",
                        ),
                    ),
                    Steam::works(line(
                        "F4:6 . - - - Bb4:6 . - - - C5:8 . - - - - - F4:6 . . . . . .",
                    )),
                    Steam::tuba(line(
                        "F3:3 . . - - Bb3:3 . . - - C3:3 . . - - C3:3 . F3:1 . . . . . .",
                    )),
                    Band::drums(line("k . p . s k . p . s k . p . s k s c . . . . . .")),
                ],
            ),
        ),
        (
            "over",
            jingle(
                24,
                vec![
                    Steam::lead(
                        steam::TRUMPETS,
                        line("A5 . . G5 . . E5 . . Db5 . . C5 . . . F5:2 . . . . . ."),
                    ),
                    Steam::tuba(line("F3 . . . . . C3 . . . . . Bb3 . . . F3:1 . . . . . .")),
                    Band::drums(line("- - - - - - - - - - - - - - - - x . . . . . .")),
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
                        line("F5:1 A5:1 C6:1 A5:1 Bb5:1 D6:1 C6:1 E6:1 F6:2 . . . . ."),
                    ),
                    Steam::tuba(line("F3:3 . . . C3:3 . . . F3:1 . . . . .")),
                    Band::drums(line("k . . . k . . . c . . . . .")),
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
        // A phone plays nothing under 120 Hz, so the loops keep well
        // under the kit demo's -8.5 dB there.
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
    fn the_hit_and_the_shot_sit_over_every_loop() {
        let misses = kit::check_mix(
            &cues::tracks(&songs()),
            &crate::sounds::sounds(),
            &[("hit", 1.0), ("shot", 0.0)],
            &[("hit", 1.0), ("shot", 0.0)],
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
