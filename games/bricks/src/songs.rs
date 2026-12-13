//! Bricks' music: a tile-maker's workshop cue sheet in F major, in the
//! house steampunk brass-band style, written with the collection kit
//! (`sfx::music::compose`) and played through `sandbox_ui::music::cues`
//! under the kit's names with a `best` jingle (`Game::cue_names`).
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 129 BPM (28 frames a beat) | 8 | the workshop turning over: a valve horn over gears and a tick-tock |
//! | `stage` | loop | 138 BPM (26) | 16 | a bouncing oom-pah, the B section glazed with the music box |
//! | `stage` hurry | loop | 171 BPM (21) | 16 | the stage, faster, with four tiles left |
//! | `start` | jingle | 150 BPM | 2.1 s | two hops up to A and a steam whistle |
//! | `clear` | jingle | 180 BPM | 2.7 s | three climbing chords, F Bb C, up to a high F |
//! | `over` | jingle | 150 BPM | 2.4 s | a slow chromatic walk down to F |
//! | `best` | jingle | 200 BPM | 1.2 s | a quick run up the F chord |
//!
//! The motif is the ball: a note, a drop, a lower drop in dotted
//! quarters (three plus three rows), then three eighths bouncing back up
//! the chord to a held top note. The title states it on the valve horn
//! (`BRASSES`, rounder) over the gears and a tick-tock; the stage plays
//! it on the cornet (which sits back under the sled and the tiles) over
//! an oom-pah, with a B section in D minor and E flat (borrowed from F
//! mixolydian) where the music box rings like glaze and a steam whistle
//! leads home. The lead stays between G4 and C6 and the tuba in octave
//! 3, so a phone plays all of it; the cornet keeps under the wall tick
//! (1.3 kHz) and the break's bright chip. Every line is original.

use sfx::music::Song;
use sfx::music::compose::steam::{self, Steam, gears, oom, pah, tines, walk};
use sfx::music::compose::{Band, CueSongs, bars, cat, cue_sheet, jingle, line, loop_song, n, rows};

/// The stage's frames a beat: 138 BPM, the bounce of the ball.
pub const STAGE_TEMPO: u32 = 26;

/// The hurry's frames a beat: 171 BPM, with four tiles left.
pub const HURRY_TEMPO: u32 = 21;

/// The title's frames a beat: 129 BPM.
pub const TITLE_TEMPO: u32 = 28;

/// Bricks' whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

// ---------------------------------------------------------------------
// The cues.

/// The title: eight bars, F Dm Bb C, F Eb (the mixolydian flat seven)
/// Bb C, F: the valve horn over turning gears, a slow oom and a
/// tick-tock, ending on a steam whistle up to F.
fn title() -> Song {
    let tune = rows(&bars(&[
        "A5 . . F5 . . C5 . F5 . A5 . C6 . . .",
        "A5 . . . F5 . D5 . . . F5 . A5 . . .",
        "Bb5 . . . F5 . . . D5 . F5 . G5 . A5 .",
        "G5 . . . E5 . . . C5 . . . - - - -",
        "C6 . . A5 . . F5 . A5 . C6 . A5 . . .",
        "G5 . . Eb5 . . Bb4 . Eb5 . G5 . Bb5 . . .",
        "A5 . . F5 D5 . F5 . G5 . E5 . C5 . E5 .",
        "F5:2 . . . . . . . . . . . - - - -",
    ]));
    let works = rows(&[
        gears("F5", "A5", "C5"),
        gears("D5", "F5", "A4"),
        gears("D5", "F5", "Bb4"),
        gears("E5", "G5", "C5"),
        gears("F5", "A5", "C5"),
        gears("Eb5", "G5", "Bb4"),
        gears("D5", "E5", "C5"),
        "F4:6 . - - - - - - - - - - C5:9 . . -".to_owned(),
    ]);
    let tuba = rows(&[
        oom("F3", "C3"),
        oom("D3", "A3"),
        oom("Bb3", "F3"),
        oom("C3", "G3"),
        oom("F3", "C3"),
        oom("Eb3", "Bb3"),
        "Bb3:3 . . - - - - - C3:3 . . - - - - -".to_owned(),
        oom("F3", "C3"),
    ]);
    let kit = rows(&cat(vec![
        n(7, "k . t . w . t . k . t . w . t ."),
        bars(&["k . t . w . t . k . t . x . . ."]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Steam::lead(steam::BRASSES, tune),
            Steam::works(works),
            Steam::tuba(tuba),
            Band::drums(kit),
        ],
    )
}

/// The stage: A (F Bb C F), A' (to C7 and the held third), B (Dm Bb Eb
/// C, long notes over the music box, a whistle home) and A'' back to F,
/// over the oom-pah.
fn stage() -> Song {
    let a1 = "F5 . . C5 . . A4 . C5 . F5 . A5 . . .";
    let a2 = "G5 . . F5 . . D5 . F5 . Bb5 . A5 . G5 .";
    let a3 = "E5 . . G5 . . C6 . . . Bb5 . G5 . E5 .";
    let a7 = "G5 . . E5 . . C5 . E5 . G5 . Bb5 . . .";
    let tune = rows(&bars(&[
        a1,
        a2,
        a3,
        "F5 . . . C5 . . . A4 . . . - - - -",
        a1,
        a2,
        a7,
        "A5:2 . . . . . . . - - - - - - - -",
        "D5 . . . . . . . A5 . . . F5 . . .",
        "Bb5 . . . . . . . F5 . . . D5 . . .",
        "Eb5 . . . . . G5 . Bb5 . . . G5 . . .",
        "C6 . . Bb5 G5 . E5 . C5 . . . G4:4 . . .",
        a1,
        a2,
        a7,
        "F5 . . C5 . . A4 . C5 . F5 . - - - -",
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
    let (fs, bs) = (pah("F4:6"), pah("Bb4:6"));
    let chords = rows(&[
        fs.clone(),
        bs.clone(),
        pah("C5:6"),
        fs.clone(),
        fs.clone(),
        bs.clone(),
        pah("C4:8"),
        fs.clone(),
        tines("D5", "F5", "A5"),
        tines("D5", "F5", "Bb5"),
        tines("Eb5", "G5", "Bb5"),
        tines("E5", "G5", "C6"),
        fs.clone(),
        bs,
        pah("C4:8"),
        fs,
    ]);
    let march = "k . t t s . t . k . t t s . t .";
    let glaze = "k . . t s . . t k . . t s . t t";
    let kit = rows(&cat(vec![
        n(3, march),
        bars(&["k . t t s . t . k . s . x . . ."]),
        n(3, march),
        bars(&["k . t t s . t . s . s . x . . ."]),
        n(3, glaze),
        bars(&["k . . t s . . t s s s s x . . ."]),
        n(3, march),
        bars(&["k . t t s . t . k . s s s . s s"]),
    ]));
    loop_song(
        STAGE_TEMPO,
        vec![
            Steam::lead(steam::CORNETS, tune),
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
                        steam::CORNETS,
                        line("A4:1 C5:1 F5 . . . E5:1 F5:1 G5 . . . A5:2 . . . . . ."),
                    ),
                    Steam::works(line("- - - - - - - - - - - - C5:9 . . . -")),
                    Steam::tuba(line("F3:3 . - - - - C3:3 . - - - - F3:1 . . . . . .")),
                    Band::drums(line("k . . . s . k . . . s . c . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                20,
                vec![
                    Steam::lead(
                        steam::CORNETS,
                        line(
                            "C5:1 F5:1 A5 . . . D5:1 F5:1 Bb5 . . . E5:1 G5:1 C6 . . . A5:1 C6:1 F6:2 . . . . . .",
                        ),
                    ),
                    Steam::works(line(
                        "- - F4:6 . - - - - Bb4:6 . - - - - C5:6 . - - - - F4:6 . . . . . . .",
                    )),
                    Steam::tuba(line(
                        "F3:3 . . - - - Bb3:3 . . - - - C3:3 . . - - - C3:3 . F3:1 . . . . . .",
                    )),
                    Band::drums(line(
                        "k . t . s . k . t . s . k . t . s . k . s s c . . . . . .",
                    )),
                ],
            ),
        ),
        (
            "over",
            jingle(
                24,
                vec![
                    Steam::lead(
                        steam::CORNETS,
                        line("C5 . . Bb4 . . A4 . . Ab4 . . G4 . . . F4:2 . . . . ."),
                    ),
                    Steam::tuba(line("F3 . . . . . D3 . . Db3 . . C3 . . . F3:1 . . . . .")),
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
                        steam::CORNETS,
                        line("C5:1 F5:1 A5:1 C6:1 Bb5:1 C6:1 F6:2 . . . . ."),
                    ),
                    Steam::tuba(line("F3:3 . . . C3:3 . . . F3:1 . . . .")),
                    Band::drums(line("k . . . k . . . c . . . .")),
                ],
            ),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;
    use sandbox_ui::music::cues;
    use sandbox_ui::music::kit;

    #[test]
    fn the_sheet_is_whole() {
        let misses = kit::check_sheet(&cues::tracks(&songs()), &Game::cue_names());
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
        // A phone plays nothing under 120 Hz: the tuba stays in octave
        // 3 and keeps these loops well under the kit demo's -8.5 dB.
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
    fn the_tiles_and_the_sled_sit_over_every_loop() {
        let leads = [("brick", 0.0), ("break", 0.0), ("paddle", 0.0)];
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
