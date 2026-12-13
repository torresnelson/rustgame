//! Hopper's music: a clockwork frog's night out in a steam railway yard
//! by the canal, a cue sheet in E flat major (with the flat seventh of
//! E flat mixolydian, D flat, for a brass-band lift in the middle), in
//! the house steampunk style, written with the collection kit
//! (`sfx::music::compose`) and played through `sandbox_ui::music::cues`
//! under the kit's default names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 120 BPM (30 frames a beat), a lilt | 8 | a music box and a valve horn by the canal at night |
//! | `stage` | loop | 133 BPM (27) | 16 | a shunting-yard march over a chuffing engine |
//! | `stage` hurry | loop | 171 BPM (21) | 16 | the stage, faster: the mainspring running down |
//! | `start` | jingle | 150 BPM | 2.3 s | two hops, a leap and a steam whistle home |
//! | `clear` | jingle | 150 BPM | 2.7 s | a hop up the chord, a step down home to E flat |
//! | `over` | jingle | 150 BPM | 2.5 s | a slow fall through A flat minor to E flat |
//! | `best` | jingle | 200 BPM | 1.2 s | three hops up to a high E flat |
//!
//! The motif is the frog's hop: two short tongued notes up the chord, a
//! held landing and a little paddle back down, in the valve horn (the
//! rounder `BRASSES`, a night sound). Under it the tuba plays oom on one
//! and three, chord stabs answer on two and four, and the drums are a
//! shunting engine: a kick and snare with a piston's chuff on every
//! off-beat. The B section turns to D flat and A flat, the gears turning
//! against the beat over a clock's tick-tock, and a steam whistle ends
//! the phrases.
//!
//! The music keeps clear of the game's effects: the hop chirp is short,
//! the hurry's whistle (A5 to D6) sits over the lead, which stays between
//! G4 and B flat 5, and the bass keeps to octave 3 (nothing under
//! 130 Hz), so a phone speaker plays all of it. The stage is one stem:
//! four layers of a 16-bar stage and its hurry would not fit the 8 MiB
//! budget, so every level hears the whole band. Every line is original.

use sfx::music::Song;
use sfx::music::compose::steam::{self, Steam, gears, oom, pah, tines, walk};
use sfx::music::compose::{Band, CueSongs, bars, cat, cue_sheet, jingle, line, loop_song, n, rows};

/// The stage's frames a beat: 133 BPM, a shunting march.
pub const STAGE_TEMPO: u32 = 27;

/// The hurry's frames a beat: 171 BPM.
pub const HURRY_TEMPO: u32 = 21;

/// The title's frames a beat: 120 BPM.
pub const TITLE_TEMPO: u32 = 30;

/// The title's lilt: the first eighth of each beat a little long.
const TITLE_SWING: f32 = 0.6;

/// Hopper's whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

// ---------------------------------------------------------------------
// The cues.

/// The title: eight bars of the hop motif on the valve horn over a music
/// box, a slow oom and a tick-tock, lilting; Eb Ab Bb Eb, then Cm, the
/// borrowed Db, Bb and home, with a whistle at the half.
fn title() -> Song {
    let tune = rows(&bars(&[
        "G4:1 - Eb5 . . . D5 . Eb5 . . . Bb4 . . .",
        "C5:1 - Ab5 . . . G5 . F5 . . . Eb5 . . .",
        "D5:1 - Bb5 . . . Ab5 . G5 . F5 . D5 . . .",
        "Eb5 . . . . . . . - - - - Bb4:4 . . -",
        "G4:1 - Eb5 . . . D5 . C5 . . . G4 . . .",
        "Ab4:1 - F5 . . . Eb5 . Db5 . . . Ab4 . . .",
        "Bb4 . . D5 F5 . . . Ab5 . G5 . F5 . D5 .",
        "Eb5:2 . . . . . . . . . . . - - - -",
    ]));
    let music_box = rows(&[
        tines("Eb5", "G5", "Bb5"),
        tines("Eb5", "Ab5", "C6"),
        tines("D5", "F5", "Bb5"),
        tines("Eb5", "G5", "Bb5"),
        tines("Eb5", "G5", "C6"),
        tines("Db5", "F5", "Ab5"),
        tines("D5", "F5", "Ab5"),
        "Eb5:5 . Bb5:5 . G5:5 . Bb5:5 . Eb6:5 . . . - - - -".to_owned(),
    ]);
    let tuba = rows(&[
        oom("Eb3", "Bb3"),
        oom("Ab3", "Eb3"),
        oom("Bb3", "F3"),
        walk("Eb3", "Bb3", "D3", "C3"),
        oom("C3", "G3"),
        oom("Db3", "Ab3"),
        walk("Bb3", "F3", "Ab3", "D3"),
        oom("Eb3", "Bb3"),
    ]);
    let kit = rows(&cat(vec![
        n(3, "k . t . w . t . k . t . w . t ."),
        bars(&["k . t . w . t . k . t . x . . ."]),
        n(3, "k . t . w . t . k . t . w . t ."),
        bars(&["k . t . w . t . k . . . x . . ."]),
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
    .swung(TITLE_SWING)
}

/// The stage: A (Eb Bb Cm Ab-Bb), A' (to Ab and a whistle home), B (Db
/// Ab Db Bb, the gears over a tick-tock with the snare out) and A'' back
/// to Eb, over the oom-pah and the chuffing engine.
fn stage() -> Song {
    let a1 = "Bb4:1 - Eb5:1 - G5 . . . F5 . . Eb5 F5 . . .";
    let a2 = "D5 . . Bb4 F5 . . . Eb5 . D5 . C5 . D5 .";
    let a7 = "C5:1 - Eb5:1 - Ab5 . . . G5 . F5 . Eb5 . D5 .";
    let tune = rows(&bars(&[
        a1,
        a2,
        "C5:1 - Eb5:1 - G5 . . . F5 . . Eb5 D5 . C5 .",
        "Ab4 . . C5 Eb5 . . . D5 . . . - - - -",
        a1,
        a2,
        a7,
        "Eb5:2 . . . . . . . - - - - Bb4:4 . . -",
        "Ab4 . . . . . Db5 . F5 . . . . . . .",
        "Eb5 . . . . . C5 . Ab4 . . . C5 . . .",
        "Db5 . . . . . F5 . Ab5 . . . F5 . . .",
        "D5 . . F5 Bb5 . . . Ab5 . F5 . D5:4 . . -",
        a1,
        a2,
        a7,
        "Eb5 . . Bb4 G4 . Bb4 . Eb5 . . . - - - -",
    ]));
    let eb = || oom("Eb3", "Bb3");
    let bb = || oom("Bb3", "F3");
    let ab = || oom("Ab3", "Eb3");
    let db = || oom("Db3", "Ab3");
    let tuba = rows(&[
        eb(),
        bb(),
        oom("C3", "G3"),
        walk("Ab3", "Eb3", "Bb3", "D3"),
        eb(),
        bb(),
        ab(),
        walk("Eb3", "Bb3", "C3", "C#3"),
        db(),
        ab(),
        db(),
        walk("Bb3", "F3", "Ab3", "D3"),
        eb(),
        bb(),
        ab(),
        walk("Eb3", "Bb3", "C3", "D3"),
    ]);
    let (ebs, bbs, abs) = (pah("Eb4:6"), pah("Bb3:6"), pah("Ab3:6"));
    let chords = rows(&[
        ebs.clone(),
        bbs.clone(),
        pah("C4:7"),
        abs.clone(),
        ebs.clone(),
        bbs.clone(),
        abs.clone(),
        ebs.clone(),
        gears("Db5", "F5", "Ab5"),
        gears("C5", "Eb5", "Ab5"),
        gears("Db5", "F5", "Ab5"),
        pah("Bb3:8"),
        ebs.clone(),
        bbs,
        abs,
        ebs,
    ]);
    let engine = "k . p . s . p . k . p . s . p .";
    let clock = "k . t . w . t . k . t . w . t .";
    let kit = rows(&cat(vec![
        n(3, engine),
        bars(&["k . p . s . p . k . p . x . . ."]),
        n(3, engine),
        bars(&["k . p . s . p . k . s . x . . ."]),
        n(3, clock),
        bars(&["k . t . w . t . s . s . x . . ."]),
        n(3, engine),
        bars(&["k . p . s . p . k k s . s s s s"]),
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
                        line("Bb4:1 - Bb4:1 - Eb5 . . . F5:1 - G5 . . . Eb5:2 . . . . . ."),
                    ),
                    Steam::works(line("- - - - Eb4:6 . - - - - - - Bb4:9 . . . -")),
                    Steam::tuba(line(
                        "Eb3:3 . - - Bb3:3 . - - Bb3:3 . - - Eb3:1 . . . . . .",
                    )),
                    Band::drums(line("k . p . k . p . s . p . c . . . . . .")),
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
                            "Bb4:1 Eb5:1 G5 . . Bb4:1 F5 . Ab5 . . . G5:1 F5:1 Eb5 . D5 . Eb5:2 . . . . . .",
                        ),
                    ),
                    Steam::works(line(
                        "- - Eb4:6 . - - Bb3:6 . - - Ab3:6 . - - Bb3:8 . - - Eb4:6 . . . . .",
                    )),
                    Steam::tuba(line(
                        "Eb3:3 . . - - - Bb3:3 . Ab3:3 . . - Bb3:3 . . - Eb3:1 . . . . . .",
                    )),
                    Band::drums(line("k . t . s . k . t . s . k . s . s s c . . . . .")),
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
                        line("Bb5 . . . G5 . Eb5 . . . C5 . . . B4 . Bb4:2 . . . . . ."),
                    ),
                    Steam::tuba(line(
                        "Eb3 . . . . . . . Ab3 . . . . . . . Eb3:1 . . . . . .",
                    )),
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
                        steam::BRASSES,
                        line("Bb4:1 Eb5:1 - G5:1 Bb5:1 - Bb5:1 Eb6:2 . . . . ."),
                    ),
                    Steam::tuba(line("Eb3:3 . . Bb3:3 . . Eb3:1 . . . . . .")),
                    Band::drums(line("k . . k . . c . . . . . .")),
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
        crate::game::cue_names(&songs())
    }

    #[test]
    fn the_sheet_is_whole() {
        assert_eq!(names().best, Some("best"));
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
    fn the_clang_and_the_hop_sit_over_every_loop() {
        let misses = kit::check_mix(
            &cues::tracks(&songs()),
            &crate::sounds::sounds(),
            &[("clang", 1.0), ("hop", 0.0)],
            &[("clang", 1.0), ("hop", 0.0)],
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
