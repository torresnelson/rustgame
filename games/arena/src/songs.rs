//! Arena's music: a driving gladiator cue sheet in C minor (with the
//! harmonic minor's B natural on the dominant, G, for the pull back
//! home), written with the collection kit (`sfx::music::compose`) and
//! played through `sandbox_ui::music::cues` under the kit's default
//! names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 129 BPM (28 frames a beat) | 8 | the gates before the fight, heavy and proud |
//! | `stage` | loop | 150 BPM (24) | 16 | a rock drive, a syncopated call, chord stabs |
//! | `stage` hurry | loop | 189 BPM (19) | 16 | the stage, faster |
//! | `start` | jingle | 150 BPM | 2.0 s | a drum roll as the gates open, up to G |
//! | `clear` | jingle | 150 BPM | 2.7 s | four climbs, lands on C with a major third |
//! | `over` | jingle | 120 BPM | 2.8 s | a slow fall onto C, fading |
//! | `best` | jingle | 200 BPM | 1.1 s | a bright C major seventh run |
//!
//! The motif is a call to the fight: a note, a fourth up, a third up
//! again, pushed off the beat in 3 + 3 + 4 rows and settling down by
//! steps, like a herald before the gates. The bass drives in eighths
//! between root and fifth; the echo strikes short chords off the beat,
//! then 3 + 3 + 2 in the middle section, where the lead turns to
//! plucked arpeggios. The loops play at [`LOOP_LEVEL`], about 3 dB under
//! the house band, so the robot's soft shot still leads them. The lead stays between G4 and G5 in play (under
//! 800 Hz), below the robot's shot (1400 to 900 Hz, up to 15 a second),
//! and the bass in octave 3 (nothing under 130 Hz), so a phone speaker
//! plays all of it. Every line is original.

use sfx::music::Song;
use sfx::music::compose::{
    Band, CueSongs, Part, bars, cat, cue_sheet, jingle, line, loop_song, n, rows,
};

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

/// A loop at [`LOOP_LEVEL`]: every part's gain scaled down.
fn quiet(frames_per_beat: u32, parts: Vec<Part>) -> Song {
    let parts = parts
        .into_iter()
        .map(|part| Part {
            gain: part.gain * LOOP_LEVEL,
            ..part
        })
        .collect();
    loop_song(frames_per_beat, parts)
}

/// A bar of the bass drive in eighths: root, root, fifth, root, then
/// root, fifth, root, fifth.
fn drive(root: &str, fifth: &str) -> String {
    format!(
        "{root}:2 . {root}:2 . {fifth}:2 . {root}:2 . {root}:2 . {fifth}:2 . {root}:2 . {fifth}:2 ."
    )
}

/// A bar of chord stabs in 3 + 3 + 2, twice.
fn stabs(chord: &str) -> String {
    format!("{chord} - - {chord} - - {chord} - {chord} - - {chord} - - {chord} -")
}

/// A bar of two short chords on beats one and three, struck and let go.
fn halves(a: &str, b: &str) -> String {
    format!("{a} . - - - - - - {b} . - - - - - -")
}

/// Off-beat chord stabs on the "and" of every beat, one row each.
fn offbeats(chord: &str) -> String {
    format!("- - {chord} - - - {chord} - - - {chord} - - - {chord} -")
}

/// The title: eight heavy bars, a proud lead over half-note chords and
/// bass, the kick and snare stamping before the gates.
fn title() -> Song {
    let lead = rows(&bars(&[
        "C5 . . . . . . . G4 . . . C5 . D5 .",
        "Eb5 . . . . . . . C5 . . . Ab4 . . .",
        "D5 . . . . . F5 . . . . . D5 . Bb4 .",
        "B4 . . . . . . . . . . . - - G4:1 -",
        "C5 . . . . . Eb5 . . . G5 . . . F5 .",
        "Eb5 . . . C5 . . . Ab4 . . . C5 . . .",
        "F5 . . . Eb5 . . . D5 . . . B4 . . .",
        "C5:2 . . . . . . . . . . . - - - -",
    ]));
    let chords = rows(&[
        halves("C4:3", "C4:3"),
        halves("Ab3:4", "Ab3:4"),
        halves("Bb3:4", "Bb3:4"),
        halves("G3:4", "G3:4"),
        halves("C4:3", "C4:3"),
        halves("Ab3:4", "Ab3:4"),
        halves("F3:3", "G3:4"),
        halves("C4:3", "C4:3"),
    ]);
    let held = |a: &str, b: &str| format!("{a}:2 . . . . . . . {b}:2 . . . . . . .");
    let bass = rows(&[
        held("C3", "G3"),
        held("Ab3", "Eb3"),
        held("Bb3", "F3"),
        held("G3", "D3"),
        held("C3", "G3"),
        held("Ab3", "C3"),
        held("F3", "G3"),
        held("C3", "G3"),
    ]);
    let stamp = "k . . . s . . k . . k . s . . .";
    let kit = rows(&cat(vec![
        bars(&["c . . . s . . k . . k . s . . ."]),
        n(6, stamp),
        bars(&["k . . . s . . k . . k . s s s s"]),
    ]));
    quiet(
        TITLE_TEMPO,
        vec![
            Band::lead(lead),
            Band::echo(chords),
            Band::bass(bass),
            Band::drums(kit),
        ],
    )
}

/// The stage: A (C minor, A flat, B flat, G) A' A again with a higher
/// turn, B (E flat, B flat, A flat, G: plucked arpeggios over stabs)
/// and A'' back to C.
fn stage() -> Song {
    let a1 = "G4 . . C5 . . Eb5 . . . D5 . C5 . G4 .";
    let a2 = "Ab4 . . . . . C5:1 - Eb5:1 - F5 . Eb5 . C5 .";
    let a3 = "Bb4 . . D5 . . F5 . . . Eb5 . D5 . Bb4 .";
    let lead = rows(&bars(&[
        a1,
        a2,
        a3,
        "B4 . . . . . . . D5:1 - B4:1 - G4 . . .",
        a1,
        a2,
        "Bb4 . . D5 . . F5 . . . G5 . F5 . D5 .",
        "Eb5 . . . D5 . . . B4 . . . . . . .",
        "Eb4:1 - G4:1 - Bb4:1 - Eb5 . . . Bb4 . . . G4 .",
        "F4:1 - Bb4:1 - D5:1 - F5 . . . D5 . . . Bb4 .",
        "C4:1 - Eb4:1 - Ab4:1 - C5 . . . Eb5 . . . C5 .",
        "D5 . . . B4 . . . G4 . . . F4 . D4 .",
        a1,
        a2,
        a3,
        "B4 . . . D5 . . . F5 . . . D5 . B4 .",
    ]));
    // The echo: off-beat chord stabs, 3 + 3 + 2 under the middle
    // section's arpeggios.
    let a = ["C4:3", "Ab3:4", "Bb3:4", "G3:4"];
    let echo = rows(&cat(vec![
        a.iter().map(|c| offbeats(c)).collect(),
        a.iter().map(|c| offbeats(c)).collect(),
        ["Eb4:4", "Bb3:4", "Ab3:4", "G3:4"]
            .iter()
            .map(|c| stabs(c))
            .collect(),
        a.iter().map(|c| offbeats(c)).collect(),
    ]));
    let cm = drive("C3", "G3");
    let ab = drive("Ab3", "Eb3");
    let bb = drive("Bb3", "F3");
    let g = drive("G3", "D3");
    let bass = rows(&[
        &cm,
        &ab,
        &bb,
        &g,
        &cm,
        &ab,
        &bb,
        &g,
        &drive("Eb3", "Bb3"),
        &bb,
        &ab,
        &g,
        &cm,
        &ab,
        &bb,
        &g,
    ]);
    let beat = "k . h . s . h . k . k . s . h .";
    let fill = "k . s . k . s . s s s . s s s s";
    let lift = "k . h h s . h h k . h h s . h h";
    let kit = rows(&cat(vec![
        bars(&["c . h . s . h . k . k . s . h ."]),
        n(6, beat),
        bars(&[fill]),
        bars(&["c . h h s . h h k . h h s . h h"]),
        n(2, lift),
        bars(&["k . h h s . h h k . s s s s s s"]),
        n(3, beat),
        bars(&[fill]),
    ]));
    quiet(
        STAGE_TEMPO,
        vec![
            Band::lead(lead),
            Band::echo(echo),
            Band::bass(bass),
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
                    Band::lead(line(
                        "C4:1 - G4:1 - C5:1 - G4:1 - C5 . Eb5 . G5:2 . . . . . .",
                    )),
                    Band::echo(line("- - - - - - - - - - - - C4:3 . . . . - - -")),
                    Band::bass(line("C3:2 . . . G3:2 . . . C3:1 . . . . . . . . .")),
                    Band::drums(line("k . k . k . k . s s s s c . . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                24,
                vec![
                    Band::lead(line(
                        "C4:1 Eb4:1 G4:1 - D4:1 F4:1 Bb4:1 - Eb4:1 G4:1 C5:1 - F4:1 B4:1 D5:1 - E5 . . . C5:2 . . . . . . .",
                    )),
                    Band::echo(line(
                        "- - - - - - - - - - - - - - - - - - - - C4:4 . . . . . . .",
                    )),
                    Band::bass(line(
                        "C3:2 . . . Bb3:2 . . . Ab3:2 . . . G3:2 . . . C3:1 . . . . . . . . . .",
                    )),
                    Band::drums(line(
                        "k . h . k . h . k . h . s s s s c . . . . . . . . . .",
                    )),
                ],
            ),
        ),
        (
            "over",
            jingle(
                30,
                vec![
                    Band::lead(line("G4 . . Eb4 . . . D4 . . C4 . . . B3 . C4:2 . . . . .")),
                    Band::bass(line(
                        "C3:2 . . . . . . Ab3:2 . . . . . . G3:2 . C3:1 . . . . .",
                    )),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    Band::lead(line("C5:1 - C5:1 E5:1 G5:1 - B5:1 C6:2 . . . . . . .")),
                    Band::bass(line("C3:2 . . G3:2 . . C4:1 . . . . . . .")),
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
