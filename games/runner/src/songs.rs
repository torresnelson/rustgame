//! Runner's music: a clockwork robot running over the mountains, a cue
//! sheet in A major (with the flat seventh of A mixolydian, G natural,
//! for a brass-band lift in the middle), in the house steampunk style,
//! written with the collection kit (`sfx::music::compose`) and played
//! through `sandbox_ui::music::cues` under the kit's default names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 129 BPM (28 frames a beat) | 8 | a valve horn at dawn over the peaks, a music box and tick-tock |
//! | `stage` | loop | 150 BPM (24) | 16 | a striding run on the trumpet over pistons and oom-pah |
//! | `stage` hurry | loop | 189 BPM (19) | 16 | the stage, faster: near top speed |
//! | `start` | jingle | 150 BPM | 2.1 s | the robot winds up and sets off |
//! | `clear` | jingle | 150 BPM | 1.1 s | a light two-note ding a fourth up (every 500 m) |
//! | `over` | jingle | 150 BPM | 2.5 s | a walk down through A minor, home to A |
//! | `best` | jingle | 200 BPM | 1.35 s | a quick arpeggio up to a high E |
//!
//! The motif is the robot's stride: a long step, a short step and a
//! climb up the chord, each bar a little higher like a mountain path,
//! on the bright `TRUMPETS` in the stage and the rounder `BRASSES` on
//! the title. The tuba plays oom on one and three with walks into the
//! next chord, stabs answer on two and four, and the drums are the
//! robot's legs: a kick and snare with a piston's chuff on every
//! off-beat. The B section borrows G major for a lift and the gears
//! turn against the beat; a steam whistle ends the phrases. The clear
//! jingle comes every 500 m, so it is short and quiet, two notes and a
//! music-box chime.
//!
//! The lead stays between A4 and C#6 and the bass in octave 3 (nothing
//! under 130 Hz), so a phone speaker plays all of it. Every line is
//! original.

use sfx::music::Song;
use sfx::music::compose::steam::{self, Steam, gears, oom, pah, tines, walk};
use sfx::music::compose::{Band, CueSongs, bars, cat, cue_sheet, jingle, line, loop_song, n, rows};

/// The stage's frames a beat: 150 BPM, a run.
pub const STAGE_TEMPO: u32 = 24;

/// The hurry's frames a beat: 189 BPM.
pub const HURRY_TEMPO: u32 = 19;

/// The title's frames a beat: 129 BPM.
pub const TITLE_TEMPO: u32 = 28;

/// Runner's whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

// ---------------------------------------------------------------------
// The cues.

/// The title: eight bars of the stride on the valve horn over a music
/// box, a slow oom and a tick-tock; A E F#m D-E, then A, the borrowed G,
/// D-E and home, with a whistle up into the last bar.
fn title() -> Song {
    let tune = rows(&bars(&[
        "A4 . . . . . E5 . A5 . . . G#5 . F#5 .",
        "E5 . . . . . B4 . E5 . . . F#5 . G#5 .",
        "A5 . . . . . F#5 . C#5 . . . E5 . F#5 .",
        "E5 . . . D5 . C#5 . B4 . . . - - - -",
        "A4 . . . . . E5 . A5 . . . B5 . C#6 .",
        "B5 . . . . . G5 . D5 . . . G5 . A5 .",
        "F#5 . . . E5 . D5 . C#5 . . . E5:4 . . -",
        "A5:2 . . . . . . . . . . . - - - -",
    ]));
    let music_box = rows(&[
        tines("E5", "A5", "C#6"),
        tines("E5", "G#5", "B5"),
        tines("F#5", "A5", "C#6"),
        tines("F#5", "A5", "D6"),
        tines("E5", "A5", "C#6"),
        tines("D5", "G5", "B5"),
        tines("D5", "F#5", "A5"),
        "A5:5 . E6:5 . C#6:5 . E6:5 . A5:5 . . . - - - -".to_owned(),
    ]);
    let tuba = rows(&[
        oom("A3", "E3"),
        oom("E3", "B3"),
        oom("F#3", "C#3"),
        walk("D3", "A3", "E3", "G#3"),
        oom("A3", "E3"),
        oom("G3", "D3"),
        walk("D3", "A3", "E3", "G#3"),
        oom("A3", "E3"),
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
}

/// The stage: A (A E F#m D-E), A' (to D-E and a whistle home), B (G D
/// F#m E, the gears over a tick-tock) and A'' back to A, over the
/// oom-pah and the pistons.
fn stage() -> Song {
    let r1 = "E5 . . C#5 A4 . C#5 . E5 . A5 . . . E5 .";
    let r2 = "G#5 . . E5 B4 . E5 . G#5 . B5 . . . G#5 .";
    let r7 = "F#5 . . A5 D5 . F#5 . E5 . . G#5 B4 . E5 .";
    let tune = rows(&bars(&[
        r1,
        r2,
        "A5 . . F#5 C#5 . F#5 . A5 . C#6 . . . A5 .",
        "B5 . . A5 F#5 . D5 . E5 . . . - - - -",
        r1,
        r2,
        r7,
        "A5:2 . . . . . . . - - - - E5:4 . . -",
        "D5 . . . . . G5 . B5 . . . A5 . G5 .",
        "F#5 . . . . . D5 . A4 . . . D5 . F#5 .",
        "E5 . . . . . F#5 . A5 . . . C#6 . . .",
        "B5 . . G#5 E5 . F#5 . G#5 . . . B4:4 . . -",
        r1,
        r2,
        r7,
        "A5 . . E5 C#5 . E5 . A4:1 - - - - - - -",
    ]));
    let a = || oom("A3", "E3");
    let e = || oom("E3", "B3");
    let tuba = rows(&[
        a(),
        e(),
        oom("F#3", "C#3"),
        walk("D3", "A3", "E3", "G#3"),
        a(),
        e(),
        walk("D3", "A3", "E3", "G#3"),
        walk("A3", "E3", "F#3", "F#3"),
        oom("G3", "D3"),
        oom("D3", "A3"),
        oom("F#3", "C#3"),
        walk("E3", "B3", "F#3", "G#3"),
        a(),
        e(),
        walk("D3", "A3", "E3", "G#3"),
        walk("A3", "E3", "F#3", "G#3"),
    ]);
    let (a_stab, e_stab) = (pah("A3:6"), pah("E4:6"));
    let chords = rows(&[
        a_stab.clone(),
        e_stab.clone(),
        pah("F#3:7"),
        pah("D4:6"),
        a_stab.clone(),
        e_stab.clone(),
        pah("D4:6"),
        a_stab.clone(),
        gears("G5", "B5", "D5"),
        gears("F#5", "A5", "D5"),
        gears("F#5", "A5", "C#5"),
        pah("E4:8"),
        a_stab.clone(),
        e_stab,
        pah("D4:6"),
        a_stab,
    ]);
    let legs = "k . p . s . p . k . p k s . p .";
    let clock = "k . t . w . t . k . t . w . t .";
    let kit = rows(&cat(vec![
        n(3, legs),
        bars(&["k . p . s . p . k . p . x . . ."]),
        n(3, legs),
        bars(&["k . p . s . p . k . s . x . . ."]),
        n(3, clock),
        bars(&["k . t . w . t . s . s . x . . ."]),
        n(3, legs),
        bars(&["k . p . s . p . k k s . s s s s"]),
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
                        line("A4:1 - C#5:1 - A4:1 - E5 . . . F#5:1 - A5:2 . . . . . ."),
                    ),
                    Steam::works(line("- - - - - - - - - - - - E5:9 . . -")),
                    Steam::tuba(line("A3:3 . - - E3:3 . - - A3:3 . - - A3:1 . . . . . .")),
                    Band::drums(line("k . p . k . p . s . p . c . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                24,
                vec![
                    Steam::lead(steam::BRASSES, line("E5:1 - A5:2 . . . . . .")),
                    Steam::works(line("- - A5:5 . E6:5 . . . .")),
                    Steam::tuba(line("A3:1 . . . . . . . .")),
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
                        line("A5 . . . E5 . C5 . . . B4 . . . A4:2 . . . . . ."),
                    ),
                    Steam::tuba(line("A3 . . . . . . . F3 . . . . . E3 . A3:1 . . . . . .")),
                    Band::drums(line("- - - - - - - - - - - - - - x . . . . . . . .")),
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
                        line("A4:1 C#5:1 E5:1 - C#5:1 E5:1 A5:1 - E6:2 . . . . . ."),
                    ),
                    Steam::tuba(line("A3:3 . . . E3:3 . . . A3:1 . . . . . .")),
                    Band::drums(line("k . . . k . . . c . . . . . .")),
                ],
            ),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_ui::music::cues;
    use sandbox_ui::music::kit;

    #[test]
    fn the_sheet_is_whole() {
        let names = crate::game::Game::cue_names();
        let misses = kit::check_sheet(&cues::tracks(&songs()), &names);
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
    fn the_hit_and_the_jump_sit_over_every_loop() {
        let misses = kit::check_mix(
            &cues::tracks(&songs()),
            &crate::sounds::sounds(),
            &[("hit", 1.0), ("jump", 0.0)],
            &[("hit", 1.0), ("jump", 0.0)],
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
