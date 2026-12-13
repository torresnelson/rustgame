//! Rocks' music: an airship's cue sheet in D major with the flat
//! seventh of D mixolydian (C natural) for a brass-band lift, grand and
//! adventurous, in a steampunk style, written with the collection kit
//! (`sfx::music::compose`) and played through `sandbox_ui::music::cues`
//! under the kit's default names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 100 BPM (36 frames a beat) | 8 | a broad horn theme over gears and a slow oom |
//! | `stage` | loop | 129 BPM (28) | 16 | the airship under way: engine bass, gear ostinato |
//! | `stage` hurry | loop | 164 BPM (22) | 16 | the stage, faster |
//! | `start` | jingle | 150 BPM | 2.3 s | a lift-off up the D chord and a whistle |
//! | `clear` | jingle | 180 BPM | 2.8 s | a dotted march up to A, C sharp rising home to D |
//! | `over` | jingle | 138 BPM | 2.5 s | a gentle descent past C major, landing on D |
//! | `best` | jingle | 200 BPM | 1.2 s | a bugle call up to a high D |
//!
//! The steampunk is in the band: a horn lead (a narrow 12.5 % pulse
//! that scoops up two semitones into each note, with a little vibrato),
//! a tuba (a rounded pulse) chuffing like an engine, a music box turning
//! a gear ostinato in eighths, chord stabs on beats two and four in the
//! B section, a noise chuff and a clockwork tick-tock in the drums, and
//! steam: a noise hiss and a pulse whistle that slides up a fourth at
//! the ends of phrases.
//!
//! The motif is the airship rising: a long note on the tonic, a climb
//! of a fifth and up to the octave, then a broad step back, as the ship
//! clears a rock. The lead keeps to octave 4 in play (at most D5,
//! 587 Hz), under the shot's falling zap (1800 to 600 Hz), and the bass
//! to octave 3 (nothing under 130 Hz), so a phone speaker plays all of
//! it. Every line is original.

use sfx::Wave;
use sfx::music::compose::steam::{self, Steam, oom, pah, tines, walk};
use sfx::music::compose::{Band, CueSongs, bars, cat, cue_sheet, jingle, line, loop_song, n, rows};
use sfx::music::{Instrument, Song};

/// The stage's frames a beat: 129 BPM.
pub const STAGE_TEMPO: u32 = 28;

/// The hurry's frames a beat: 164 BPM.
pub const HURRY_TEMPO: u32 = 22;

/// The title's frames a beat: 100 BPM.
pub const TITLE_TEMPO: u32 = 36;

/// Rocks' whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

/// The horn: the kit's cornet on a narrow 12.5 % pulse, reedier, so
/// the low tune in octave 4 still reaches a phone.
const HORN: Instrument = Instrument {
    wave: Wave::Square { duty: 0.125 },
    ..steam::CORNET
};

/// The lead's set on [`HORN`] (`steam::horns`).
const HORNS: [Instrument; 5] = steam::horns(HORN, steam::fading(HORN));

// ---------------------------------------------------------------------
// The cues.

/// The engine: the root chuffing on the beat and its off-beats, the
/// fifth answering, on the tuba.
fn engine(root: &str, fifth: &str) -> String {
    format!("{root}:3 . - {root}:3 {fifth}:3 . - - {root}:3 . - {root}:3 {fifth}:3 . - -")
}

/// The title: eight broad bars, the horn theme over a music box and a
/// slow oom, ending on a steam whistle up to A.
fn title() -> Song {
    let tune = rows(&bars(&[
        "A4 . . . . . D5 . . . F#5 . . . . .",
        "G5 . . . . . F#5 . E5 . . . D5 . . .",
        "E5 . . . . . . . C#5 . . . A4 . . .",
        "F#5 . . . . . . . . . . . - - - -",
        "B4 . . . . . D5 . . . G5 . . . . .",
        "A5 . . . . . F#5 . D5 . . . A4 . . .",
        "B4 . . . . . E5 . . . G#5 . . . B5 .",
        "A5:2 . . . . . . . . . . E5:4 . . . -",
    ]));
    let music_box = rows(&[
        tines("D5", "F#5", "A5"),
        tines("D5", "G5", "B5"),
        tines("C#5", "E5", "A5"),
        tines("D5", "F#5", "A5"),
        tines("D5", "G5", "B5"),
        tines("D5", "F#5", "A5"),
        tines("E5", "G#5", "B5"),
        tines("C#5", "E5", "A5"),
    ]);
    let tuba = rows(&[
        oom("D3", "A3"),
        oom("G3", "D3"),
        oom("A3", "E3"),
        oom("D3", "A3"),
        oom("G3", "D3"),
        oom("F#3", "A3"),
        oom("E3", "B3"),
        oom("A3", "E3"),
    ]);
    let kit = rows(&cat(vec![
        n(7, "k . . . t . . . s . . . w . . ."),
        bars(&["k . . . t . . . s . . . x . . ."]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Steam::lead(HORNS, tune),
            Steam::works(music_box),
            Steam::tuba(tuba),
            Band::drums(kit),
        ],
    )
}

/// The stage: A (D G C D, the mixolydian C for lift), A' (D G E A, a
/// bright E major turn), B (G D E A7, the horn plucking up the chords
/// over oom-pah stabs, a hiss and a whistle home) and A'' back to D.
fn stage() -> Song {
    let a1 = "D4 . . . . . A4 . . . D5 . . . . .";
    let a2 = "B4 . . . . . . . G4 . . . A4 . B4 .";
    let a3 = "C5 . . . . . . . G4 . . . E4 . G4 .";
    let tune = rows(&bars(&[
        a1,
        a2,
        a3,
        "A4 . . . . . . . . . . . - - - -",
        "D4 . . . F#4 . A4 . . . D5 . . . C5 .",
        "B4 . . . . . D5 . . . B4 . . . G4 .",
        "G#4 . . . . . B4 . . . E4 . . . G#4 .",
        "A4 . . . . . . . C#5 . . . E4:1 - A4:1 -",
        "B4:1 - D5:1 - B4 . . . G4:1 - B4:1 - D5 . . .",
        "A4:1 - D5:1 - A4 . . . F#4:1 - A4:1 - D5 . . .",
        "G#4:1 - B4:1 - E4 . . . G#4:1 - B4:1 - D5 . . .",
        "C#5 . . . . . A4 . . . E4 . . . A4:4 .",
        a1,
        a2,
        a3,
        "A4 . . . F#4 . A4 . D5 . . . - - - -",
    ]));
    let (d, g, c) = (
        || engine("D3", "A3"),
        || engine("G3", "D3"),
        || engine("C3", "G3"),
    );
    let tuba = rows(&[
        d(),
        g(),
        c(),
        d(),
        d(),
        g(),
        engine("E3", "B3"),
        engine("A3", "E3"),
        oom("G3", "D3"),
        oom("D3", "A3"),
        oom("E3", "B3"),
        walk("A3", "E3", "B3", "C#4"),
        d(),
        g(),
        c(),
        d(),
    ]);
    let gears = || {
        [
            tines("D5", "F#5", "A5"),
            tines("D5", "G5", "B5"),
            tines("C5", "E5", "G5"),
            tines("D5", "F#5", "A5"),
        ]
    };
    let chords = rows(&cat(vec![
        gears().to_vec(),
        vec![
            tines("D5", "F#5", "A5"),
            tines("D5", "G5", "B5"),
            tines("E5", "G#5", "B5"),
            tines("C#5", "E5", "A5"),
            pah("G4:6"),
            pah("D4:6"),
            pah("E4:6"),
            pah("A4:8"),
        ],
        gears().to_vec(),
    ]));
    let chuff = "k . h . s . h h k . h . s . h .";
    let march = "k . t . s . w . k . t . s . w .";
    let kit = rows(&cat(vec![
        n(3, chuff),
        bars(&["k . h . s . h h k . h . x . . ."]),
        n(3, chuff),
        bars(&["k . h . s . h h k . s . x . . ."]),
        n(3, march),
        bars(&["k . t . s . w . s . s s x . . ."]),
        n(3, chuff),
        bars(&["k . h . s . h h k . s . s s s s"]),
    ]));
    loop_song(
        STAGE_TEMPO,
        vec![
            Steam::lead(HORNS, tune),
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
                        HORNS,
                        line("D4:1 - F#4:1 - A4:1 - D5 . . . . . E5 . F#5:2 . . . . . ."),
                    ),
                    Steam::works(line("- - - - - - - - - - A4:9 . . . -")),
                    Steam::tuba(line(
                        "D3:3 . - - A3:3 . - - D3:3 . - - A3:3 . D3:1 . . . . . .",
                    )),
                    Band::drums(line("k . h . k . h . k . h . s s c . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                20,
                vec![
                    Steam::lead(
                        HORNS,
                        line(
                            "D5 . . D5:1 F#5 . . F#5:1 A5 . . . G5:1 - E5:1 - C#5 . . . . . D5:2 . . . . . . .",
                        ),
                    ),
                    Steam::works(line(
                        "- - - - D4:6 . - - - - - - - - - - A4:8 . - - - - D4:6 . . . . . . .",
                    )),
                    Steam::tuba(line(
                        "D3:3 . . - A3:3 . . - D3:3 . . - A3:3 . . - E3:3 . . - A3:3 . D3:1 . . . . . . .",
                    )),
                    Band::drums(line(
                        "k . . k s . . . k . . k s . . . k . s . s s c . . . . . . .",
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
                        HORNS,
                        line("A4 . . G4 . . F#4 . . . E4 . . . D4:2 . . . . . ."),
                    ),
                    Steam::tuba(line("D3 . . . . . C3 . . . G3 . . . D3:1 . . . . . .")),
                    Band::drums(line("- - - - - - - - - - - - - - x . . . . . .")),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    Steam::lead(HORNS, line("A4:1 A4:1 A4:1 D5 . F#5:1 A5:1 D6:2 . . . . .")),
                    Steam::tuba(line("D3:3 . . . A3:3 . . . D3:1 . . . .")),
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
    fn the_blast_and_the_shot_sit_over_every_loop() {
        let misses = kit::check_mix(
            &cues::tracks(&songs()),
            &crate::sounds::sounds(),
            &[("explode", 1.0), ("fire", 0.0)],
            &[("explode", 1.0), ("fire", 0.0)],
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
