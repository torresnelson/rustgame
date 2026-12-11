//! Swarm's music ("Hive and hedges"): an insect swarm marching down on
//! a garden, a cue sheet in E minor (the garden's title in its relative
//! G major) written with the collection kit (`sfx::music::compose`) and
//! played through `sandbox_ui::music::cues` under the kit's default
//! names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 120 BPM (30 frames a beat) | 8 | a summer garden, bees humming past |
//! | `stage` | loop | 133 BPM (27) | 16 | a small insect march, buzzing swarms |
//! | `stage` hurry | loop | 171 BPM (21) | 16 | the stage, faster |
//! | `start` | jingle | 150 BPM | 1.9 s | a tramp, tramp and a call up to E |
//! | `clear` | jingle | 150 BPM | 2.7 s | three climbs in G, lands on G |
//! | `over` | jingle | 129 BPM | 2.9 s | a slow walk onto E, fading |
//! | `best` | jingle | 200 BPM | 1.1 s | a bright G major run |
//!
//! The motif is a tramp: two plucked steps on one note, a hop up a
//! third, a short pause and a hop up again, as small legs march. The
//! bass marches root and fifth (never a falling four-note figure), the
//! snare drags like a toy drum corps, and the echo voice has a sixth
//! instrument, [`BUZZ`]: a thin pulse trilling a semitone every frame,
//! the hum of wings. It hums past in the title and swarms in bursts in
//! the stage's middle section. The lead keeps to E4 to E5 in play (330
//! to 660 Hz), under most of the shot's falling zap (1400 to 500 Hz),
//! and the bass to octave 3 (nothing under 130 Hz), so a phone speaker
//! plays all of it. Every line is original.

use sfx::music::compose::{
    Band, CueSongs, Part, bars, cat, cue_sheet, jingle, line, loop_song, n, rows,
};
use sfx::music::{Instrument, Song};

/// The stage's frames a beat: 133 BPM, a march.
pub const STAGE_TEMPO: u32 = 27;

/// The hurry's frames a beat: 171 BPM, for the last of a wave.
pub const HURRY_TEMPO: u32 = 21;

/// The title's frames a beat: 120 BPM.
pub const TITLE_TEMPO: u32 = 30;

/// The buzz's swell: wings coming closer.
static BUZZ_ENV: [f32; 10] = [0.3, 0.38, 0.46, 0.54, 0.6, 0.66, 0.7, 0.72, 0.72, 0.7];

/// Wings: the echo's thin pulse trilling a semitone up and back every
/// frame (a 30 Hz flutter), swelling in. `:5` on the hive voice.
pub const BUZZ: Instrument = Instrument {
    envelope: &BUZZ_ENV,
    arpeggio: &[0, 1],
    ..Band::ECHO
};

/// Swarm's whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

/// The echo voice with [`BUZZ`] as its sixth instrument (`:5`), at the
/// echo's gain, so the band still sums to the music's peak.
fn hive(rows: Vec<sfx::music::Row>) -> Part {
    let mut instruments = Band::ECHOS.to_vec();
    instruments.push(BUZZ);
    Part::new(&instruments, rows, Band::ECHO_GAIN)
}

/// A marching bar: root on beats one and three, fifth on two and four.
fn march(root: &str, fifth: &str) -> String {
    format!("{root}:2 . - - {fifth}:2 . - - {root}:2 . - - {fifth}:2 . - -")
}

/// A marching bar that climbs into the next with two quick steps.
fn march_up(root: &str, fifth: &str, a: &str, b: &str) -> String {
    format!("{root}:2 . - - {fifth}:2 . - - {root}:2 . - - {a}:2 . {b}:2 .")
}

/// Off-beat chord stabs on beats two and four, one row each.
fn stabs(chord: &str) -> String {
    format!("- - - - {chord} - - - - - - - {chord} - - -")
}

/// A swarm going by: two buzzing bursts and a third, short one.
fn swarm(a: &str, b: &str) -> String {
    format!("{a}:5 . . - - - {b}:5 . . - - - {a}:5 . - -")
}

/// The title: eight bars of a garden in G major, a bee humming past
/// every bar, long bass notes and a light tick.
fn title() -> Song {
    let lead = rows(&bars(&[
        "B4 . . . D5 . G5 . . . F#5 . E5 . D5 .",
        "E5 . . . . . C5 . . . A4 . B4 . . .",
        "A4 . . . C5 . E5 . . . D5 . C5 . A4 .",
        "D5 . . . . . . . - - B4:1 - C5:1 - D5 .",
        "G5 . . . E5 . . . D5 . B4 . C5 . D5 .",
        "E5 . . . . . A4:1 - C5:1 - E5 . . . . .",
        "D5 . . . C5 . B4 . A4 . . . F#4 . A4 .",
        "G4:2 . . . . . . . . . . . - - - -",
    ]));
    let early = |a: &str| format!("{a}:5 . . . . . . . - - - - - - - -");
    let late = |b: &str| format!("- - - - - - - - {b}:5 . . . . . - -");
    let hum = rows(&[
        early("D4"),
        late("E4"),
        early("C4"),
        late("F#4"),
        early("B3"),
        late("E4"),
        early("A3"),
        late("D4"),
    ]);
    let held = |a: &str, b: &str| format!("{a}:2 . . . . . . . {b}:2 . . . . . . .");
    let bass = rows(&[
        held("G3", "D3"),
        held("C3", "G3"),
        held("A3", "E3"),
        held("D3", "A3"),
        held("G3", "E3"),
        held("A3", "C4"),
        held("D3", "F#3"),
        held("G3", "D3"),
    ]);
    let tick = "k . h . . . h . k . h . . . h h";
    let kit = rows(&cat(vec![
        n(7, tick),
        bars(&["k . h . . . h . s . s s s . . ."]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Band::lead(lead),
            hive(hum),
            Band::bass(bass),
            Band::drums(kit),
        ],
    )
}

/// The stage: A (E minor, C, D) A' (to B major) B (the swarm rises over
/// C, G, A minor and B, the kick out, the wings in) and A'' back to E.
fn stage() -> Song {
    let a1 = "E4:1 - E4:1 - G4 . . B4:1 - - A4:1 - B4 . . .";
    let a2 = "C5 . . . G4:1 - A4:1 - B4 . . . G4 . E4 .";
    let a3 = "F#4:1 - F#4:1 - A4 . . D5:1 - - C5:1 - A4 . . .";
    let lead = rows(&bars(&[
        a1,
        a2,
        a3,
        "B4 . . . G4:1 - F#4:1 - E4 . . . - - - -",
        a1,
        a2,
        "A4:1 - A4:1 - C5 . . D5:1 - - C5:1 - A4 . . .",
        "B4 . . . . . D#4:1 - F#4:1 - B4 . . . . .",
        "- - G4:1 - - - C5:1 - - - E5 . . . D5 .",
        "D5 . . . . . B4:1 - - - G4:1 - B4 . . .",
        "- - A4:1 - - - C5:1 - - - E5 . . . C5 .",
        "D#5 . . . . . . . B4 . . . - - - -",
        a1,
        a2,
        a3,
        "B4 . . . A4:1 - F#4:1 - D#4 . . . - - - -",
    ]));
    let em = march("E3", "B3");
    let c = march("C3", "G3");
    let d = march("D3", "A3");
    let b = march("B3", "F#3");
    let bass = rows(&[
        em.clone(),
        c.clone(),
        d.clone(),
        march_up("E3", "B3", "F#3", "G3"),
        em.clone(),
        c.clone(),
        d.clone(),
        b.clone(),
        c.clone(),
        march("G3", "D3"),
        march("A3", "E3"),
        b.clone(),
        em,
        c,
        d,
        b,
    ]);
    let echo = rows(&cat(vec![
        [
            "E4:3", "C4:4", "D4:4", "E4:3", "E4:3", "C4:4", "D4:4", "B3:4",
        ]
        .iter()
        .map(|c| stabs(c))
        .collect(),
        vec![
            swarm("E4", "G4"),
            swarm("D4", "B3"),
            swarm("E4", "C4"),
            swarm("D#4", "F#4"),
        ],
        ["E4:3", "C4:4", "D4:4", "B3:4"]
            .iter()
            .map(|c| stabs(c))
            .collect(),
    ]));
    let beat = "k . h . s . h . k . h . s s h .";
    let drag = "k . h . s . h . k . h . s s s s";
    let wings = "h . h h o . h . h . h h o . h .";
    let kit = rows(&cat(vec![
        n(3, beat),
        bars(&[drag]),
        n(3, beat),
        bars(&["k . s . k . s . s s s s s . s s"]),
        bars(&["c . h h o . h . h . h h o . h ."]),
        n(2, wings),
        bars(&["h . h h o . h . k . s s s s s s"]),
        n(3, beat),
        bars(&["k . s . k . s . s s s s s . s s"]),
    ]));
    loop_song(
        STAGE_TEMPO,
        vec![
            Band::lead(lead),
            hive(echo),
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
                        "E4:1 - E4:1 - G4:1 - B4:1 - E5 . . . B4:1 - E5:2 . . . . . .",
                    )),
                    hive(line("- - - - - - - - E4:5 . . . - - - - - - - - - - -")),
                    Band::bass(line("E3:2 . - - B3:2 . - - E3:1 . . . . . . . . . . . .")),
                    Band::drums(line("k . s s k . s s c . . . . . . . . . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                24,
                vec![
                    Band::lead(line(
                        "G4:1 B4:1 D5:1 - A4:1 C5:1 E5:1 - B4:1 D5:1 F#5:1 - G5 . . . D5:1 - G5:2 . . . . . . .",
                    )),
                    Band::echo(line(
                        "- - - - - - - - - - - - - - - - - - G4:4 . . . . . . .",
                    )),
                    Band::bass(line(
                        "G3:2 . . . A3:2 . . . B3:2 . . . C4:2 . D4:2 . G3:1 . . . . . . .",
                    )),
                    Band::drums(line("k . h . k . h . k . h . s s s s c . . . . . . .")),
                ],
            ),
        ),
        (
            "over",
            jingle(
                28,
                vec![
                    Band::lead(line(
                        "G4 . . B4 . . A4 . . F#4 . . G4 . . D#4 . E4:2 . . . . .",
                    )),
                    Band::bass(line(
                        "E3:2 . . . . . C3:2 . . . . . B3:2 . . . . E3:1 . . . . .",
                    )),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    Band::lead(line("G4:1 B4:1 D5:1 G5:1 - D5:1 G5:1 B5:2 . . . . . . .")),
                    Band::bass(line("G3:2 . . D4:2 . . G3:1 . . . . . . . .")),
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
    fn the_hit_and_the_shot_sit_over_every_loop() {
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
