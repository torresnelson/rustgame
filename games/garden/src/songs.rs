//! Garden's music: a busy steam greenhouse's cue sheet in F major (with
//! the flat seventh of F mixolydian, E flat, for a brass-band lift in
//! the middle), in the house steampunk style, written with the
//! collection kit (`sfx::music::compose`) and played through
//! `sandbox_ui::music::cues` under the kit's default names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 120 BPM (30 frames a beat) | 8 | the greenhouse at night: a music box and a valve horn over ticking gears |
//! | `stage` | loop | 150 BPM (24) | 16 | the workshop busy: oom-pah, clicking gears, sprinkler hiss |
//! | `stage` hurry | loop | 180 BPM (20) | 16 | the stage, faster: the last links of a wave |
//! | `start` | jingle | 150 BPM | 2.0 s | a horn hop up the F chord and a whistle |
//! | `clear` | jingle | 150 BPM | 2.5 s | three rising steps, F G A, and a turn home to F |
//! | `over` | jingle | 150 BPM | 2.3 s | a walk down through B flat minor, landing softly on F |
//! | `best` | jingle | 200 BPM | 1.1 s | a sprinkle up the F chord to a high F |
//!
//! The steampunk is in the band: a valve horn lead (`steam::BRASSES`, a
//! rounded pulse with a bell, scooping up into each note), the oom-pah
//! tuba under chord stabs on two and four, a music box turning the
//! chords in the title and the stage's middle, clockwork ticks and tocks
//! clicking in sixteenths like a workshop's gears, a gear figure turning
//! against the beat, and the sprinkler: a noise hiss at the end of each
//! section and a whistle sliding up a fourth to close a phrase.
//!
//! The motif is the sprinkler's head: a quick tongued turn round one
//! note (C D C), a drop and a spring up to the tonic, then a stroll back
//! down, as the jet ticks across the pots. The lead keeps between A4 and
//! A5 (at most 880 Hz), under the shot's rising pip (900 to 1500 Hz),
//! and the bass in octave 3 (nothing under 130 Hz), so a phone speaker
//! plays all of it. Every line is original.

use sfx::music::Song;
use sfx::music::compose::steam::{self, Steam, gears, oom, pah, tines, walk};
use sfx::music::compose::{Band, CueSongs, bars, cat, cue_sheet, jingle, line, loop_song, n, rows};

/// The stage's frames a beat: 150 BPM, a busy workshop.
pub const STAGE_TEMPO: u32 = 24;

/// The hurry's frames a beat: 180 BPM.
pub const HURRY_TEMPO: u32 = 20;

/// The title's frames a beat: 120 BPM.
pub const TITLE_TEMPO: u32 = 30;

/// Garden's whole cue sheet: title, stage (with its hurry tempo) and the
/// jingles, `best` among them.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

// ---------------------------------------------------------------------
// The cues.

/// The title: eight bars of the motif on the valve horn over the music
/// box and a slow oom, the gears ticking, a whistle up to F to close.
fn title() -> Song {
    let tune = rows(&bars(&[
        "C5:1 D5:1 C5 . A4 . . . F5 . . . E5 . C5 .",
        "D5 . . . Bb4 . . . D5 . F5 . G5 . . .",
        "E5:1 F5:1 E5 . C5 . . . G4 . A4 . Bb4 . C5 .",
        "A4 . . . F5 . . . C5 . . . - - - -",
        "D5:1 E5:1 D5 . A4 . . . F5 . . . E5 . D5 .",
        "D5 . . . F5 . . . A5 . G5 . F5 . . .",
        "E5 . . G5 . . Bb4 . C5 . D5 . E5 . . .",
        "F5:2 . . . . . . . . . . . - - - -",
    ]));
    let music_box = rows(&[
        tines("F5", "A5", "C6"),
        tines("F5", "Bb5", "D6"),
        tines("E5", "G5", "C6"),
        tines("F5", "A5", "C6"),
        tines("D5", "F5", "A5"),
        tines("F5", "Bb5", "D6"),
        tines("E5", "G5", "Bb5"),
        "F5:5 . C6:5 . A5:5 . C6:5 . - - - - C5:9 . . -".to_owned(),
    ]);
    let tuba = rows(&[
        oom("F3", "C3"),
        oom("Bb3", "F3"),
        oom("C3", "G3"),
        oom("F3", "C3"),
        oom("D3", "A3"),
        oom("Bb3", "F3"),
        oom("C3", "G3"),
        oom("F3", "C3"),
    ]);
    let kit = rows(&cat(vec![
        n(7, "k . t t w . t . k . t t w . t ."),
        bars(&["k . t t w . t . k . x . . . . ."]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Steam::lead(steam::BRASSES, tune),
            Steam::works(music_box),
            Steam::tuba(tuba),
            Band::drums(kit),
        ],
    )
}

/// The stage: A (F B flat C F), A' (to C7 and home), B (D minor, B flat,
/// the mixolydian E flat, C7: the music box and the gears with the snare
/// out, a whistle home) and A'' back to F, all over the oom-pah.
fn stage() -> Song {
    let a1 = "C5:1 D5:1 C5 . A4 . F5 . . . E5 . C5 . A4 .";
    let a2 = "Bb4 . D5 . F5 . . . G5 . F5 . D5 . . .";
    let a3 = "E5:1 F5:1 E5 . C5 . G5 . . . F5 . E5 . D5 .";
    let a7 = "E5:1 F5:1 G5 . E5 . C5 . Bb4 . C5 . E5 . G5 .";
    let tune = rows(&bars(&[
        a1,
        a2,
        a3,
        "C5 . . A4 F5 . . . - - - - C5:1 - C5:1 -",
        a1,
        a2,
        a7,
        "F5:2 . . . . . . . - - - - - - - -",
        "A4 . . . D5 . . . F5 . . . E5 . D5 .",
        "D5 . . . . . C5 . Bb4 . . . F5 . . .",
        "G5 . . . . . Eb5 . G5 . . . Bb4 . . .",
        "G5 . . E5 C5 . D5 . E5 . . . C5:4 . . .",
        a1,
        a2,
        a7,
        "F5 . . C5 A4 . C5 . F5 . . . - - - -",
    ]));
    let f = || oom("F3", "C3");
    let bb = || oom("Bb3", "F3");
    let c = || oom("C3", "G3");
    let tuba = rows(&[
        f(),
        bb(),
        c(),
        walk("F3", "C3", "D3", "E3"),
        f(),
        bb(),
        c(),
        walk("F3", "C3", "F3", "E3"),
        oom("D3", "A3"),
        bb(),
        oom("Eb3", "Bb3"),
        walk("C3", "G3", "D3", "E3"),
        f(),
        bb(),
        c(),
        walk("F3", "C3", "D3", "E3"),
    ]);
    let (fs, bbs, cs, c7) = (pah("F4:6"), pah("Bb4:6"), pah("C5:6"), pah("C5:8"));
    let chords = rows(&[
        fs.clone(),
        bbs.clone(),
        cs,
        fs.clone(),
        fs.clone(),
        bbs.clone(),
        c7.clone(),
        fs.clone(),
        tines("D5", "F5", "A5"),
        tines("D5", "F5", "Bb5"),
        tines("Eb5", "G5", "Bb5"),
        gears("G5", "E5", "C5"),
        fs.clone(),
        bbs,
        c7,
        fs,
    ]);
    let works = "k . t . s . t w k . t . s . t w";
    let clocks = "k . t t w . t . k . t t w . t .";
    let kit = rows(&cat(vec![
        n(3, works),
        bars(&["k . t . s . t w k . s . x . . ."]),
        n(3, works),
        bars(&["k . t . s . t w k . s s x . . ."]),
        n(3, clocks),
        bars(&["k . t t w . t . s . s . x . . ."]),
        n(3, works),
        bars(&["k . t . s . t w k k s . s s x ."]),
    ]));
    loop_song(
        STAGE_TEMPO,
        vec![
            Steam::lead(steam::BRASSES, tune),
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
                        steam::BRASSES,
                        line("C5:1 - F5:1 - A5 . . . G5:1 - A5:1 - F5:2 . . . . . ."),
                    ),
                    Steam::works(line("- - - - - - - - F4:6 . - - C5:9 . . . -")),
                    Steam::tuba(line("F3:3 . - - C3:3 . - - F3:3 . - - C3:3 . F3:1 . . . .")),
                    Band::drums(line("k . t w k . t w s . t . s s x . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                24,
                vec![
                    Steam::lead(
                        steam::BRASSES,
                        line(
                            "A4:1 C5:1 F5 . . . Bb4:1 D5:1 G5 . . . C5:1 E5:1 A5 . . . G5:1 E5:1 F5:2 . . .",
                        ),
                    ),
                    Steam::works(line(
                        "- - F4:6 . - - - - Bb4:6 . - - - - A4:7 . - - C5:8 . F4:6 . . .",
                    )),
                    Steam::tuba(line(
                        "F3:3 . . - - - Bb3:3 . . - - - A3:3 . . - - - C3:3 . F3:1 . . .",
                    )),
                    Band::drums(line("k . t w s . k . t w s . k . t w s . k s x . . .")),
                ],
            ),
        ),
        (
            "over",
            jingle(
                24,
                vec![
                    Steam::lead(
                        steam::BRASSES,
                        line("A5 . . F5 . . D5 . . Bb4 . . Db5 . . . C5:2 . . . . ."),
                    ),
                    Steam::works(line("- - - - - - - - - - - - - - - - F5:5 . . . . .")),
                    Steam::tuba(line("F3 . . . . . Bb3 . . . . . . . . . F3:1 . . . . .")),
                    Band::drums(line("- - - - - - - - - - - - - - - - x . . . . .")),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    Steam::lead(
                        steam::BRASSES,
                        line("C5:1 F5:1 A5:1 C6:1 - A5:1 C6:1 - F6:2 . . . ."),
                    ),
                    Steam::works(line("- - - - - - - - F5:5 . A5:5 . C6:5")),
                    Steam::tuba(line("F3:3 . . . C3:3 . . . F3:1 . . . .")),
                    Band::drums(line("k . t . k . t . c . . . .")),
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
        // none of it, so these loops keep well under that.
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
    fn the_crash_and_the_jet_sit_over_every_loop() {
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
