//! Flap's music: a jaunty clockwork-bird cue sheet in G major, in a
//! steampunk brass-band style, written with the collection kit
//! (`sfx::music::compose`) and played through `sandbox_ui::music::cues`
//! under the kit's default names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 129 BPM (28 frames a beat) | 8 | a music box and a brass tune over tick-tock |
//! | `stage` | loop | 144 BPM (25) | 16 | an oom-pah march, the B section on the music box |
//! | `stage` hurry | loop | 180 BPM (20) | 16 | the stage, faster |
//! | `start` | jingle | 150 BPM | 2.4 s | a bugle hop up to G and a steam whistle |
//! | `clear` | jingle | 150 BPM | 2.7 s | three rising steps, E F# G up to the tonic |
//! | `over` | jingle | 150 BPM | 2.5 s | a walk down through C minor, home to G major |
//! | `best` | jingle | 200 BPM | 1.2 s | a bird's trill up to a high G |
//!
//! The steampunk is in the band: a brass lead (a 25 % pulse that scoops
//! up two semitones into each note, with a little vibrato), an oom-pah
//! tuba (a rounded pulse on beats one and three) under chord stabs on
//! two and four, a clockwork tick-tock of square clicks on every other
//! row, a music box (a triangle that strikes an octave up) for the
//! title and the stage's B section, and steam: a noise hiss and a pulse
//! whistle that slides up a fourth at the ends of phrases. The B section
//! borrows F major from G mixolydian for a brass-band lift.
//!
//! The motif is a clockwork wing beat: two plucked hops up the chord,
//! a held note and a bounce back, in dotted rhythms. The lead stays
//! between G4 and C6 and the bass in octave 3 (nothing under 130 Hz),
//! so a phone speaker plays all of it. Every line is original.

use sfx::music::Song;
use sfx::music::compose::steam::{self, Steam, oom, pah, tines, walk};
use sfx::music::compose::{Band, CueSongs, bars, cat, cue_sheet, jingle, line, loop_song, n, rows};

/// The stage's frames a beat: 144 BPM, a jaunty march.
pub const STAGE_TEMPO: u32 = 25;

/// The hurry's frames a beat: 180 BPM.
pub const HURRY_TEMPO: u32 = 20;

/// The title's frames a beat: 129 BPM.
pub const TITLE_TEMPO: u32 = 28;

/// Flap's whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

// ---------------------------------------------------------------------
// The cues.

/// The title: eight bars of a music box and a brass tune over a slow
/// oom and a tick-tock, ending on a steam whistle up to G.
fn title() -> Song {
    let tune = rows(&bars(&[
        "G4 . . B4 D5 . . . G5 . . . F#5 . E5 .",
        "E5 . . . C5 . . . G4 . A4 . C5 . . .",
        "D5 . . F#5 A5 . . . F#5 . D5 . E5 . F#5 .",
        "G5 . . . D5 . . . B4 . . . - - - -",
        "B4 . . E5 G5 . . . F#5 . E5 . D5 . . .",
        "C5 . . E5 G5 . . . A5 . G5 . E5 . . .",
        "F#5 . . . A5 . . . C6 . B5 . A5 . F#5 .",
        "G5:2 . . . . . . . . . . . - - - -",
    ]));
    let music_box = rows(&[
        tines("G5", "B5", "D6"),
        tines("G5", "C6", "E6"),
        tines("F#5", "A5", "D6"),
        tines("G5", "B5", "D6"),
        tines("G5", "B5", "E6"),
        tines("G5", "C6", "E6"),
        tines("F#5", "A5", "C6"),
        "G5:5 . D6:5 . B5:5 . D6:5 . - - - - D5:9 . . -".to_owned(),
    ]);
    let tuba = rows(&[
        oom("G3", "D3"),
        oom("C3", "G3"),
        oom("D3", "A3"),
        oom("G3", "D3"),
        oom("E3", "B3"),
        oom("C3", "G3"),
        oom("D3", "A3"),
        oom("G3", "D3"),
    ]);
    let kit = rows(&cat(vec![
        n(7, "k . t . w . t . k . t . w . t ."),
        bars(&["k . t . w . t . k . t . x . . ."]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Steam::lead(steam::CORNETS, tune),
            Steam::works(music_box),
            Steam::tuba(tuba),
            Band::drums(kit),
        ],
    )
}

/// The stage: A (G C D G), A' (to D7 and up to a high G), B (C G F D7,
/// the music box and the clockwork ticks with the snare out, a whistle
/// home) and A'' back to G, all over the oom-pah.
fn stage() -> Song {
    let a1 = "G4:1 - B4:1 - D5 . . B4 G5 . . . D5 . . .";
    let a2 = "E5 . . C5 E5 . G5 . . . E5 . C5 . . .";
    let a3 = "F#5 . . D5 A5 . . . F#5 . E5 . D5 . E5 .";
    let a7 = "A5 . . F#5 C6 . . . A5 . F#5 . D5 . E5 .";
    let tune = rows(&bars(&[
        a1,
        a2,
        a3,
        "B4 . . G4 A4 . B4 . D5 . . . - - - -",
        a1,
        a2,
        a7,
        "G5:2 . . . . . . . - - - - - - - -",
        "E5 . . . . . G5 . C6 . . . . . . .",
        "B5 . . . . . A5 . G5 . . . D5 . . .",
        "C5 . . . . . F5 . A5 . . . C6 . . .",
        "A5 . . F#5 D5 . E5 . F#5 . . . D5:4 . . .",
        a1,
        a2,
        a7,
        "G5 . . D5 B4 . D5 . G5 . . . - - - -",
    ]));
    let g = || oom("G3", "D3");
    let c = || oom("C3", "G3");
    let d = || oom("D3", "A3");
    let tuba = rows(&[
        g(),
        c(),
        d(),
        walk("G3", "D3", "E3", "F#3"),
        g(),
        c(),
        d(),
        walk("G3", "D3", "A3", "B3"),
        c(),
        g(),
        oom("F3", "C3"),
        walk("D3", "A3", "E3", "F#3"),
        g(),
        c(),
        d(),
        walk("G3", "D3", "E3", "F#3"),
    ]);
    let (gs, cs, d7) = (pah("G4:6"), pah("C5:6"), pah("D4:8"));
    let chords = rows(&[
        gs.clone(),
        cs.clone(),
        pah("D4:6"),
        gs.clone(),
        gs.clone(),
        cs.clone(),
        d7.clone(),
        gs.clone(),
        tines("G5", "C6", "E6"),
        tines("G5", "B5", "D6"),
        tines("F5", "A5", "C6"),
        tines("F#5", "A5", "C6"),
        gs.clone(),
        cs,
        d7,
        gs,
    ]);
    let march = "k . w . s . t . k . w . s . t .";
    let gears = "k . t w t . t w k . t w t . t w";
    let kit = rows(&cat(vec![
        n(3, march),
        bars(&["k . w . s . t . k . w . x . . ."]),
        n(3, march),
        bars(&["k . w . s . t . k . s . x . . ."]),
        n(3, gears),
        bars(&["k . t w t . t w s . s . x . . ."]),
        n(3, march),
        bars(&["k . w . s . t . k k s . s s s s"]),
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
                        line("G4:1 - B4:1 - D5:1 - G5 . . . D5:1 - G5:2 . . . . . ."),
                    ),
                    Steam::works(line("- - - - - - - - G4:6 . - - D5:9 . . . -")),
                    Steam::tuba(line(
                        "G3:3 . - - D3:3 . - - G3:3 . - - D3:3 . G3:1 . . . . . .",
                    )),
                    Band::drums(line("k . t . k . t . s . t . s s c . . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                24,
                vec![
                    Steam::lead(
                        steam::CORNETS,
                        line(
                            "G4:1 B4:1 D5 . . . A4:1 C5:1 E5 . . . B4:1 D5:1 E5 . F#5 . G5:2 . . . . . .",
                        ),
                    ),
                    Steam::works(line(
                        "- - G4:6 . - - - - A4:7 . - - - B4:7 . - D4:8 . G4:6 . . . . . .",
                    )),
                    Steam::tuba(line(
                        "G3:3 . . - - - A3:3 . . - - - B3:3 . . - D3:3 . G3:1 . . . . . .",
                    )),
                    Band::drums(line("k . t . s . k . t . s . k . t . k k c . . . . . .")),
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
                        line("B4 . . A4 . . G4 . . E4 . . Eb4 . . . G4:2 . . . . . ."),
                    ),
                    Steam::tuba(line("G3 . . . . . C3 . . . . . C3 . . . G3:1 . . . . . .")),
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
                        steam::CORNETS,
                        line("G5:1 A5:1 G5:1 B5:1 A5:1 D6:1 B5:1 G6:2 . . . . ."),
                    ),
                    Steam::tuba(line("G3:3 . . . D3:3 . . . G3:1 . . . .")),
                    Band::drums(line("k . . . k . . . c . . . .")),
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
    fn the_hit_and_the_wing_beat_sit_over_every_loop() {
        let misses = kit::check_mix(
            &cues::tracks(&songs()),
            &crate::sounds::sounds(),
            &[("hit", 1.0), ("flap", 0.0)],
            &[("hit", 1.0), ("flap", 0.0)],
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
