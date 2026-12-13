//! Tanks' music: an iron-clad parade in D major, in the house steampunk
//! brass-band style, written with the collection kit
//! (`sfx::music::compose`) and played through `sandbox_ui::music::cues`
//! under the kit's names with a `best` jingle (`game::cue_names`).
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 129 BPM (28 frames a beat) | 8 | a parade of steam tanks: trumpets, brass stabs and a snare |
//! | `stage` | loop | 150 BPM (24) | 12 | a rolling march in two layers |
//! | `stage` hurry | loop | 189 BPM (19) | 12 | both layers, faster, at match point |
//! | `start` | jingle | 150 BPM | 2.0 s | a bugle call over a snare roll |
//! | `clear` | jingle | 180 BPM | 2.3 s | D, C, A and home to a high D |
//! | `over` | jingle | 150 BPM | 2.5 s | a fall through D minor, home to D |
//! | `best` | jingle | 200 BPM | 1.1 s | a trumpet flourish up to D |
//!
//! The stage builds with the match (`Game::cue` asks for a layer more
//! from round three): layer one is the band, the valve-horn tune over
//! the tuba, brass stabs and gears; layer two starts the engine, a
//! kick and snare with piston chuffs on the off-beats (level three
//! plays the same two). The hurry plays both. Two layers, not three:
//! the tuba and kick alone are -12.5 dB under 120 Hz, too deep for a
//! phone, so the tune stays in the first layer, and two keep the sheet
//! in its 8 MiB.
//!
//! The motif is a turret turning: a dotted climb up the chord (three,
//! three, two rows) that lands on a step down, played first on D and
//! then a step lower on C, the mixolydian flat seven of an iron band.
//! The lead stays between G4 and B5, under the shells' ping off a wall
//! (1.3 to 1.8 kHz), and the tuba in octave 3, so a phone plays all of
//! it. Every line is original.

use sfx::music::Song;
use sfx::music::compose::steam::{self, Steam, gears, oom, pah, walk};
use sfx::music::compose::{Band, CueSongs, bars, cat, cue_sheet, jingle, line, loop_song, n, rows};

/// The stage's frames a beat: 150 BPM, a rolling march.
pub const STAGE_TEMPO: u32 = 24;

/// The hurry's frames a beat: 189 BPM, at match point.
pub const HURRY_TEMPO: u32 = 19;

/// The title's frames a beat: 129 BPM, a parade.
pub const TITLE_TEMPO: u32 = 28;

/// The stage's layers, as stems: the band (tune, works and tuba), then
/// the engine (the drums).
const BAND: usize = 0;
const ENGINE: usize = 1;

/// Tanks' whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

// ---------------------------------------------------------------------
// The cues.

/// The title: eight bars, D G D A, D C (the flat seven) G A, D, the
/// trumpets over brass stabs on two and four, a snare and chuffs,
/// ending on a steam whistle up to D.
fn title() -> Song {
    let tune = rows(&bars(&[
        "D5 . . A4 D5 . F#5 . A5 . . . F#5 . . .",
        "G5 . . . B5 . . . A5 . G5 . D5 . . .",
        "F#5 . . D5 A5 . . . D5:1 - D5:1 - F#5 . E5 .",
        "E5 . . . A4 . . . C#5 . . . - - - -",
        "D5 . . A4 D5 . F#5 . A5 . . . B5 . A5 .",
        "G5 . . . E5 . . . C5 . E5 . G5 . . .",
        "B5 . . G5 D5 . G5 . C#5 . E5 . A5 . G5 .",
        "D5:2 . . . . . . . . . . . - - - -",
    ]));
    let stabs = rows(&[
        pah("D4:6"),
        pah("G4:6"),
        pah("D4:6"),
        pah("A4:6"),
        pah("D4:6"),
        pah("C4:6"),
        "- - - - G4:6 . - - - - - - A4:8 . - -".to_owned(),
        "- - - - D4:6 . - - - - - - A4:9 . . -".to_owned(),
    ]);
    let tuba = rows(&[
        oom("D3", "A3"),
        oom("G3", "D3"),
        oom("D3", "A3"),
        oom("A3", "E3"),
        oom("D3", "A3"),
        oom("C3", "G3"),
        "G3:3 . . - - - - - A3:3 . . - - - - -".to_owned(),
        oom("D3", "A3"),
    ]);
    let kit = rows(&cat(vec![
        n(7, "k . . . s . . p k . . . s . p p"),
        bars(&["k . . . s . . p k . s . x . . ."]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Steam::lead(steam::TRUMPETS, tune),
            Steam::works(stabs),
            Steam::tuba(tuba),
            Band::drums(kit),
        ],
    )
}

/// The stage: A (D C G A), B (G D/F# C A, long notes over the gears, a
/// whistle home) and A' (D C, G A up to the high B, home to D): the
/// band on the first layer, the drums on the second.
fn stage() -> Song {
    let a1 = "A4 . . D5 . . F#5 . E5 . D5 . . . A4 .";
    let tune = rows(&bars(&[
        a1,
        "G4 . . C5 . . E5 . D5 . C5 . . . G4 .",
        "B4 . . D5 . . G5 . . . F#5 . G5 . A5 .",
        "E5 . . . C#5 . . . A4 . . . - - - -",
        "B4 . . . . . D5 . G5 . . . . . . .",
        "A5 . . . . . F#5 . D5 . . . . . . .",
        "E5 . . . . . G5 . C5 . . . E5 . G5 .",
        "A5 . . G5 E5 . C#5 . A4 . . . E5:4 . . .",
        a1,
        "G4 . . C5 . . E5 . G5 . A5 . . . G5 .",
        "B5 . . A5 . . G5 . E5 . . . C#5 . E5 .",
        "D5:2 . . . . . . . - - - - - - - -",
    ]));
    let works = rows(&[
        pah("D5:6"),
        pah("C5:6"),
        pah("G4:6"),
        pah("A4:6"),
        gears("B4", "D5", "G4"),
        gears("A4", "D5", "F#4"),
        gears("C5", "E5", "G4"),
        pah("A4:8"),
        pah("D5:6"),
        pah("C5:6"),
        gears("B4", "D5", "E5"),
        "- - - - D4:6 . - - - - - - A4:9 . . -".to_owned(),
    ]);
    let tuba = rows(&[
        oom("D3", "A3"),
        oom("C3", "G3"),
        oom("G3", "D3"),
        walk("A3", "E3", "F#3", "E3"),
        oom("G3", "D3"),
        oom("F#3", "A3"),
        oom("C3", "G3"),
        walk("A3", "E3", "F#3", "E3"),
        oom("D3", "A3"),
        oom("C3", "G3"),
        walk("G3", "D3", "A3", "E3"),
        walk("D3", "A3", "B3", "C#3"),
    ]);
    let roll = "k . p . s . p . k k p . s . p .";
    let cogs = "k . t w s . t w k . t w s . t w";
    let kit = rows(&cat(vec![
        n(3, roll),
        bars(&["k . p . s . p . k . s . s s s s"]),
        n(3, cogs),
        bars(&["k . t w s . t w s s s s x . . ."]),
        n(3, roll),
        bars(&["k . p . s . p . s s s s x . . ."]),
    ]));
    loop_song(
        STAGE_TEMPO,
        vec![
            Steam::lead(steam::BRASSES, tune).on_stem(BAND),
            Steam::works(works).on_stem(BAND),
            Steam::tuba(tuba).on_stem(BAND),
            Band::drums(kit).on_stem(ENGINE),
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
                        line("A4:1 - D5:1 - F#5:1 - A5 . . . F#5:1 A5:1 D6:2 . . . . ."),
                    ),
                    Steam::tuba(line("D3:3 . - - A3:3 . - - D3:3 . - - D3:1 . . . . .")),
                    Band::drums(line("s . s s s . s s s . s s c . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                20,
                vec![
                    Steam::lead(
                        steam::TRUMPETS,
                        line(
                            "D5:1 F#5:1 A5 . . . C5:1 E5:1 G5 . . . E5:1 A5:1 C#6 . . . D6:2 . . . . .",
                        ),
                    ),
                    Steam::works(line(
                        "- - D5:6 . - - - - C5:6 . - - - - A4:6 . - - D5:6 . . . . .",
                    )),
                    Steam::tuba(line(
                        "D3:3 . . - - - C3:3 . . - - - A3:3 . . - - - D3:1 . . . . .",
                    )),
                    Band::drums(line("k . s . k . k . s . k . k . s . s s c . . . . .")),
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
                        line("A5 . . F5 . . D5 . . C5 . . . A4 . . . D5:2 . . . . ."),
                    ),
                    Steam::tuba(line("D3 . . . . . Bb3 . . . . . . A3 . . . D3:1 . . . . .")),
                    Band::drums(line("- - - - - - - - - - - - - - - - - x . . . . .")),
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
                        line("A5:1 B5:1 A5:1 D6:1 C#6:1 D6:2 . . . . ."),
                    ),
                    Steam::tuba(line("D3:3 . . . A3:3 . D3:1 . . . .")),
                    Band::drums(line("k . . . k . c . . . .")),
                ],
            ),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::cue_names;
    use sandbox_ui::music::cues;
    use sandbox_ui::music::kit;

    #[test]
    fn the_sheet_is_whole() {
        let sheet = songs();
        let misses = kit::check_sheet(&cues::tracks(&sheet), &cue_names(&sheet));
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
        assert_eq!(sheet.stage.stems(), 2, "the stage's two layers");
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
        // A phone plays nothing under 120 Hz: the tuba stays in octave
        // 3, and the first layer alone (the first two rounds) is
        // measured too.
        let sheet = songs();
        let stems = sfx::music::render_stems(&sheet.stage);
        assert_eq!(stems.len(), ENGINE + 1);
        for (name, samples) in [
            ("title", sfx::music::render(&sheet.title)),
            ("stage", sfx::music::render(&sheet.stage)),
            ("hurry", sfx::music::render(&sheet.hurry())),
            ("band", stems[BAND].clone()),
        ] {
            let deep = sfx::measure::sub_share(&samples);
            assert!(deep < -14.0, "{name}: {deep:.1} dB under 120 Hz");
        }
    }

    #[test]
    fn the_blast_and_the_gun_sit_over_every_loop() {
        let leads = [("explode", 0.0), ("fire", 0.0)];
        let misses = kit::check_mix(
            &cues::tracks(&songs()),
            &crate::sounds::sounds(),
            &leads,
            &leads,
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
