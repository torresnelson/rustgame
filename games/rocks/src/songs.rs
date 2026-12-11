//! Rocks' music: a tense, drifting space cue sheet in D minor (with the
//! flat second, E flat, of the phrygian mode for menace), written with
//! the collection kit (`sfx::music::compose`) and played through
//! `sandbox_ui::music::cues` under the kit's default names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 106 BPM (34 frames a beat) | 8 | eerie, slow, droning chords |
//! | `stage` | loop | 129 BPM (28) | 16 | a 3-3-2 bass pulse, a slow lead echoed |
//! | `stage` hurry | loop | 164 BPM (22) | 16 | the stage, faster |
//! | `start` | jingle | 150 BPM | 1.8 s | a launch up the D minor chord |
//! | `clear` | jingle | 150 BPM | 2.6 s | up into D major, lands on D |
//! | `over` | jingle | 120 BPM | 2.8 s | a slow fall onto D, fading |
//! | `best` | jingle | 200 BPM | 0.8 s | a bright D major run |
//!
//! The motif is a drift: a long note, a slow rise of a fifth, a short
//! lean on the note above, as a rock turns past. The bass pulses in
//! 3 + 3 + 2 under it, the drums only tick, and the lead is echoed six
//! rows late on the thin pulse, like a signal coming back. The lead
//! keeps to octave 4 in play (under 600 Hz), below the shot's falling
//! zap (1800 to 600 Hz), and the bass to octave 3 (nothing under
//! 130 Hz), so a phone speaker plays all of it. Every line is original.

use sfx::music::Song;
use sfx::music::compose::{
    Band, CueSongs, bars, cat, cue_sheet, delayed, jingle, line, loop_song, n, rows,
};

/// The stage's frames a beat: 129 BPM.
pub const STAGE_TEMPO: u32 = 28;

/// The hurry's frames a beat: 164 BPM.
pub const HURRY_TEMPO: u32 = 22;

/// The title's frames a beat: 106 BPM.
pub const TITLE_TEMPO: u32 = 34;

/// Rocks' whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

/// A bar of the bass pulse in 3 + 3 + 2: the root twice, then the
/// note above, twice over.
fn drive(root: &str, high: &str) -> String {
    format!("{root}:2 . . {root}:2 . . {high}:2 . {root}:2 . . {root}:2 . . {high}:2 .")
}

/// A bar of one chord, held as a fast arpeggio and stopped on the last
/// row so the next one strikes again.
fn drone(chord: &str) -> String {
    format!("{chord} . . . . . . . . . . . . . . -")
}

/// The title: eight slow bars, a vibrato lead over droning chord
/// arpeggios, long bass notes and a sparse tick.
fn title() -> Song {
    let lead = rows(&bars(&[
        "A4 . . . . . . . . . . . D5 . . .",
        "C5 . . . . . . . Bb4 . . . . . . .",
        "G4 . . . . . . . . . . . Bb4 . A4 .",
        "A4 . . . . . . . C#5 . . . E5 . . .",
        "F5 . . . . . . . E5 . . . D5 . . .",
        "Eb5 . . . . . . . . . . . Bb4 . . .",
        "D5 . . . . . . . Bb4 . . . G4 . . .",
        "A4:2 . . . . . . . . . . . - - - -",
    ]));
    let chords: Vec<String> = [
        "D4:3", "Bb3:4", "G3:3", "A3:4", "D4:3", "Eb4:4", "G3:3", "A3:4",
    ]
    .iter()
    .map(|c| drone(c))
    .collect();
    let held = |a: &str, b: &str| format!("{a}:2 . . . . . . . {b}:2 . . . . . . .");
    let bass = rows(&[
        held("D3", "A3"),
        held("Bb3", "F3"),
        held("G3", "D3"),
        held("E3", "A3"),
        held("D3", "A3"),
        held("Eb3", "Bb3"),
        held("G3", "D3"),
        held("A3", "E3"),
    ]);
    let tick = "k . . . . . . . h . . . . . h .";
    let turn = "k . . . . . o . h . . . . . h .";
    let kit = rows(&cat(vec![
        n(3, tick),
        vec![turn.to_owned()],
        n(3, tick),
        vec![turn.to_owned()],
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Band::lead(lead),
            Band::echo(rows(&chords)),
            Band::bass(bass),
            Band::drums(kit),
        ],
    )
}

/// The stage: A (D minor, E flat) A' (to the A major turn) B (G minor
/// and E flat, the lead plucking higher, the snare on beat three) and
/// A'' back to D.
fn stage() -> Song {
    let a1 = "D4 . . . . . A4 . . . . . . . Bb4 .";
    let lead = rows(&bars(&[
        a1,
        "A4 . . . . . . . - - - - - - - -",
        "G4 . . . . . Bb4 . . . . . . . C5 .",
        "A4 . . . . . . . F4 . . . E4 . . .",
        "F4 . . . . . D4 . . . . . F4 . G4 .",
        "E4 . . . . . . . G4 . . . C5 . . .",
        "D5 . . . . . . . . . . . A4 . . .",
        "C#5 . . . . . . . E4 . . . - - - -",
        "G4:1 - - G4:1 - - Bb4:1 - D5 . . . . . . .",
        "C5 . . . Bb4 . . . A4 . . . . . . .",
        "G4:1 - - G4:1 - - Bb4:1 - Eb5 . . . . . . .",
        "D5 . . . C5 . . . Bb4 . . . G4 . . .",
        a1,
        "G4 . . . . . . . Bb4 . . . . . . .",
        "A4 . . . . . F4 . . . . . D4 . . .",
        "C#4 . . . . . . . E4 . . . - - - -",
    ]));
    let dm = drive("D3", "A3");
    let eb = drive("Eb3", "Bb3");
    let bb = drive("F3", "Bb3");
    let c = drive("C3", "G3");
    let a = drive("E3", "A3");
    let gm = drive("G3", "D4");
    let bass = rows(&[
        &dm, &dm, &eb, &dm, &bb, &c, &dm, &a, &gm, &gm, &eb, &eb, &dm, &eb, &dm, &a,
    ]);
    let tick = "k . . h . . h . k . . h . . h .";
    let tick_s = "k . . h . . h . k . . h s . s .";
    let half = "k . . h . . h . s . . h . . h .";
    let kit = rows(&cat(vec![
        n(3, tick),
        bars(&[tick_s]),
        n(3, tick),
        bars(&[tick_s]),
        bars(&["c . . h . . h . s . . h . . h ."]),
        n(2, half),
        bars(&["k . . h . . h . s . s . s s s s"]),
        n(3, tick),
        bars(&["k . . s . . s . k . s . s . s s"]),
    ]));
    loop_song(
        STAGE_TEMPO,
        vec![
            Band::echo(delayed(&lead, 6)),
            Band::lead(lead),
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
                    Band::lead(line("D4:1 - A4:1 - D5:1 - E5 . F5 . . . D5:2 . . .")),
                    Band::echo(line("- - - - - - - - - - D4:3 . . . . .")),
                    Band::bass(line("D3:2 . - - A3:2 . - - D3:1 . . . . . . .")),
                    Band::drums(line("k . . h k . . h c . . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                24,
                vec![
                    Band::lead(line(
                        "A4:1 D5:1 F#5 . . . G4:1 C5:1 E5 . . . A4:1 C#5:1 E5:1 C#5:1 D5:2 . . . . . . .",
                    )),
                    Band::echo(line("- - - - - - - - - - - - - - - - D4:4 . . . . . . .")),
                    Band::bass(line(
                        "D3:2 . . . . . C3:2 . . . . . A3:2 . . . D3:1 . . . . . . .",
                    )),
                    Band::drums(line("k . . s . . k . . s . . k . k . c . . . . . . .")),
                ],
            ),
        ),
        (
            "over",
            jingle(
                30,
                vec![
                    Band::lead(line("F4 . . E4 . . . D4 . . C#4 . . . D4:2 . . . . .")),
                    Band::bass(line("D3:2 . . . . . . E3:2 . . . . . . D3:1 . . . . .")),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    Band::lead(line("A4:1 D5:1 F#5:1 A5:1 D6:2 . . . . . . .")),
                    Band::bass(line("D3:2 . . A3:2 . . D3:1 . . . . .")),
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
