//! Flap's music: a light, bouncy cue sheet in F major written with the
//! collection kit (`sfx::music::compose`), played through
//! `sandbox_ui::music::cues` under the kit's default names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 120 BPM (30 frames a beat) | 8 | dusk, gentle, echoed |
//! | `stage` | loop | 138 BPM (26) | 16 | hopping plucks, oom-pah bass |
//! | `stage` hurry | loop | 171 BPM (21) | 16 | the stage, faster |
//! | `start` | jingle | 150 BPM | 1.8 s | a hop up to the tonic |
//! | `clear` | jingle | 150 BPM | 2.6 s | three hops up, lands on F |
//! | `over` | jingle | 138 BPM | 2.8 s | a slow tumble down |
//! | `best` | jingle | 200 BPM | 1.0 s | a bright arpeggio up |
//!
//! The motif is a wing beat: a plucked note, a gap, a short held note,
//! like a flap and a glide. The lead stays between F4 and G5, mostly
//! plucked, so the wing-beat chirp (520 to 880 Hz, 70 ms) cuts through
//! short notes; the bass keeps to octave 3 (nothing under 130 Hz), so a
//! phone speaker plays all of it. Every line is original.

use sfx::music::Song;
use sfx::music::compose::{
    Band, CueSongs, bars, cat, cue_sheet, delayed, jingle, line, loop_song, n, rows,
};

/// The stage's frames a beat: 138 BPM, about a column every two beats
/// at the starting speed.
pub const STAGE_TEMPO: u32 = 26;

/// The hurry's frames a beat: 171 BPM.
pub const HURRY_TEMPO: u32 = 21;

/// The title's frames a beat: 120 BPM.
pub const TITLE_TEMPO: u32 = 30;

/// Flap's whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

/// An oom-pah bar: root on the beat, fifth on the third, a skip back to
/// the root and a pickup.
fn bounce(root: &str, fifth: &str) -> String {
    format!("{root}:2 . - - {fifth}:2 . - - {root}:2 . - {root}:2 {fifth}:2 . - -")
}

/// Off-beat chord stabs, one row each: the "pah" of the oom-pah.
fn stabs(chord: &str) -> String {
    format!("- - {chord} - - - {chord} - - - {chord} - - - {chord} -")
}

/// The title: eight bars at dusk, the lead echoed three rows late,
/// long bass notes and a soft tick.
fn title() -> Song {
    let lead = rows(&bars(&[
        "C5 . . . F5 . . . E5 . C5 . A4 . . .",
        "C5 . . . . . A4:1 - E4:1 - A4:1 - C5 . . .",
        "D5 . . . F5 . . . D5 . Bb4 . F4 . . .",
        "G4 . . . . . . . C5:1 - E5:1 - G5 . . .",
        "A5 . . . G5 . F5 . C5 . . . A4 . C5 .",
        "E5 . . . . . . . C5:1 - A4:1 - E4 . . .",
        "F4 . G4 . Bb4 . D5 . E5 . . . G5 . . .",
        "F5:2 . . . . . . . . . . . - - - -",
    ]));
    let held = |a: &str, b: &str| format!("{a}:2 . . . . . . . {b}:2 . . . . . . .");
    let bass = rows(&[
        held("F3", "C3"),
        held("A3", "E3"),
        held("Bb3", "F3"),
        held("C3", "G3"),
        held("F3", "C4"),
        held("A3", "E3"),
        held("Bb3", "C3"),
        held("F3", "C3"),
    ]);
    let kit = rows(&cat(vec![
        n(7, "k . . . h . h . k . . . h . . ."),
        bars(&["k . . . h . h . s . . s . s s ."]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Band::echo(delayed(&lead, 3)),
            Band::lead(lead),
            Band::bass(bass),
            Band::drums(kit),
        ],
    )
}

/// The stage: A A' B A'' over F Bb C F, the B section on D minor with
/// the kick and snare out (hats only) for a lift.
fn stage() -> Song {
    let a1 = "F4:1 - A4:1 - C5 . . A4:1 Bb4:1 - A4:1 - G4 . F4 .";
    let a2 = "D5 . . Bb4:1 - - Bb4:1 - C5:1 - D5:1 - F5 . . .";
    let a3 = "E5 . . C5:1 - - G4:1 - C5:1 - Bb4:1 - A4 . G4 .";
    let lead = rows(&bars(&[
        a1,
        a2,
        a3,
        "A4 . . . F4:1 - - - - - - - - - - -",
        a1,
        a2,
        "G5 . . E5:1 - - C5:1 - D5:1 - E5:1 - G5 . E5 .",
        "F5 . . . C5:1 - A4:1 - F4:1 - - - - - - -",
        "- - D5:1 - - - A4:1 - - - D5:1 - E5 . F5 .",
        "D5 . . . . . Bb4:1 - - - F4:1 - Bb4 . C5 .",
        "D5:1 - - Bb4:1 - - G4:1 - - - D5:1 - C5 . Bb4 .",
        "C5 . . . . . . . E4:1 - G4:1 - Bb4:1 - C5:1 -",
        a1,
        a2,
        a3,
        "F4 . . . A4:1 - C5:1 - - - - - - - - -",
    ]));
    let f = || [bounce("F3", "C3"), bounce("Bb3", "F3"), bounce("C3", "G3")];
    let a_bass = |last: &str| {
        let mut v = f().to_vec();
        v.push(last.to_owned());
        v
    };
    let bass = rows(&cat(vec![
        a_bass(&bounce("F3", "C3")),
        a_bass(&bounce("F3", "C4")),
        vec![
            bounce("D3", "A3"),
            bounce("Bb3", "F3"),
            bounce("G3", "D3"),
            bounce("C3", "G3"),
        ],
        a_bass(&bounce("F3", "C3")),
    ]));
    let chords = |list: &[&str]| list.iter().map(|c| stabs(c)).collect::<Vec<_>>();
    let echo = rows(&cat(vec![
        chords(&["F4:4", "Bb4:4", "C5:4", "F4:4"]),
        chords(&["F4:4", "Bb4:4", "C5:4", "F4:4"]),
        chords(&["D4:3", "Bb4:4", "G4:3", "C5:4"]),
        chords(&["F4:4", "Bb4:4", "C5:4", "F4:4"]),
    ]));
    let beat = "k . h . s . h h k . h . s . h .";
    let lift = "h . h . o . h . h . h . o . h .";
    let fill = "k . s . k . s . k k s . s . s s";
    let kit = rows(&cat(vec![
        n(7, beat),
        bars(&["k . h . s . h h k . h . s s s ."]),
        n(3, lift),
        bars(&["h . h . o . h . k . s . s s s s"]),
        n(3, beat),
        bars(&[fill]),
    ]));
    loop_song(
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
                    Band::lead(line("F4:1 - A4:1 - C5:1 - F5 . . . A5:2 . . . . . .")),
                    Band::echo(line("- - - - - - - - - - F4:4 . . . . .")),
                    Band::bass(line("F3:2 . - - C3:2 . - - F3:1 . . . . . . .")),
                    Band::drums(line("k . h . k . h . c . . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                24,
                vec![
                    Band::lead(line(
                        "A4:1 C5:1 F5 . Bb4:1 D5:1 G5 . C5:1 E5:1 A5 . G5:1 - F5:2 . . . . . . . . .",
                    )),
                    Band::echo(line("- - - - - - - - - - - - - - F4:4 . . . . . . . . .")),
                    Band::bass(line(
                        "F3:2 . - - Bb3:2 . - - C4:2 . - - C3:2 . F3:1 . . . . . . . . .",
                    )),
                    Band::drums(line("k . h . k . h . k . s . s s c . . . . . . . . .")),
                ],
            ),
        ),
        (
            "over",
            jingle(
                26,
                vec![
                    Band::lead(line(
                        "C5 . . Bb4 . . A4 . . F4 . . G4 . . . E4 . F4:2 . . . . .",
                    )),
                    Band::bass(line(
                        "F3:2 . . . . . D3:2 . . . . . C3:2 . . . . . F3:1 . . . . .",
                    )),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    Band::lead(line("C5:1 F5:1 A5:1 C6:1 A5:1 C6:1 F6:2 . . . . .")),
                    Band::bass(line("F3:2 . . C4:2 . . F3:1 . . . . .")),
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
