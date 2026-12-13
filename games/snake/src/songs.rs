//! Snake's music: a sly clockwork cue sheet in D mixolydian, in the
//! house steampunk brass-band style, written with the collection kit
//! (`sfx::music::compose`) and played through `sandbox_ui::music::cues`
//! under the kit's default names plus `best`.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 112.5 BPM (32 frames a beat), swung | 8 | a night garden: a winding music box and a sly horn over tick-tock |
//! | `stage` | loop | 128.6 BPM (28) | 16 | a bouncing tuba walk, the B section on the music box and gears |
//! | `stage` hurry | loop | 171.4 BPM (21) | 16 | the stage at the snake's top speed |
//! | `start` | jingle | 150 BPM | 2.2 s | a hop up the D chord, a sly half step and a whistle |
//! | `clear` | jingle | 150 BPM | 2.5 s | every tenth meal: three climbs, D E C, then A7 up to D |
//! | `over` | jingle | 150 BPM | 2.5 s | the snake turns to stone: a walk down through D minor and a hiss |
//! | `best` | jingle | 200 BPM | 1.3 s | a zig-zag winding up to a high D |
//!
//! The steampunk is in the band: a valve horn on the title and a cornet
//! on the stage (pulse leads scooping up into each note), a tuba walking
//! in bouncy quarters, chord stabs on two and four, a music box that
//! winds around the chord, the clock's tick-tock and gear teeth, and
//! steam: a whistle sliding up a fourth at phrase ends and a hiss.
//!
//! The motif is a snake's slither: a note, its lower half step and the
//! note again, plucked, then a bounce up the chord, sequenced down a
//! tone (D then C, the mixolydian flat seventh). The walking bass slides
//! into its chords by half steps (G# to A, C# to D) for the sly side.
//! The lead stays between G4 and D6, under the turn tick (1.5 to
//! 1.8 kHz, the most frequent effect), and the bass in octave 3. The
//! hurry plays once the snake is at its fastest. Every line is original.

use sfx::music::Song;
use sfx::music::compose::steam::{self, Steam, pah, tines};
use sfx::music::compose::{Band, CueSongs, bars, cat, cue_sheet, jingle, line, loop_song, n, rows};

/// The stage's frames a beat: 128.6 BPM, a bouncing stroll.
pub const STAGE_TEMPO: u32 = 28;

/// The hurry's frames a beat: 171.4 BPM, for the snake at full speed.
pub const HURRY_TEMPO: u32 = 21;

/// The title's frames a beat: 112.5 BPM, swung.
pub const TITLE_TEMPO: u32 = 32;

/// The title's swing: the first eighth of each beat two thirds of it.
const TITLE_SWING: f32 = 2.0 / 3.0;

/// Snake's whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

/// A walking tuba bar: four plucked quarters.
fn stroll(a: &str, b: &str, c: &str, d: &str) -> String {
    format!("{a}:3 . - - {b}:3 . - - {c}:3 . - - {d}:3 . - -")
}

// ---------------------------------------------------------------------
// The cues.

/// The title: eight swung bars of the slither motif on the valve horn,
/// the music box winding round each chord, a walking tuba and the
/// clock, ending on a whistle up to D.
fn title() -> Song {
    let tune = rows(&bars(&[
        "A4:1 - G#4:1 - A4 . . D5 . . F#5 . E5 . D5 .",
        "C5 . . . G4 . . . E5 . . D5 C5 . . .",
        "A4:1 - G#4:1 - A4 . . F#5 . . A5 . G5 . F#5 .",
        "E5 . . . C#5 . . . A4 . . . - - - -",
        "B4:1 - A#4:1 - B4 . . D5 . . G5 . F#5 . E5 .",
        "E5 . . . C5 . . . G5 . . . E5 . . .",
        "C#5 . . E5 G5 . . . F#5 . E5 . C#5 . . .",
        "D5:2 . . . . . . . . . . . - - - -",
    ]));
    let music_box = rows(&[
        tines("F#5", "A5", "D6"),
        tines("E5", "G5", "C6"),
        tines("F#5", "A5", "D6"),
        tines("E5", "G5", "C#6"),
        tines("D5", "G5", "B5"),
        tines("E5", "G5", "C6"),
        tines("E5", "A5", "C#6"),
        "D5:5 . A5:5 . F#5:5 . D6:5 . - - - - A4:9 . . -".to_owned(),
    ]);
    let tuba = rows(&[
        stroll("D3", "A3", "F#3", "A3"),
        stroll("C3", "E3", "G3", "E3"),
        stroll("D3", "F#3", "A3", "F#3"),
        stroll("A3", "G3", "E3", "C#3"),
        stroll("G3", "D3", "E3", "F#3"),
        stroll("C3", "E3", "G3", "A3"),
        stroll("A3", "E3", "G3", "C#3"),
        "D3:3 . - - A3:3 . - - D3:3 . - - - - - -".to_owned(),
    ]);
    let kit = rows(&cat(vec![
        n(7, "k . t . w . t . k . t . w . t ."),
        bars(&["k . t . w . t . k . t . x . . ."]),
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

/// The stage: A (D C G A7, the slither sequenced down), A' (to a held
/// D), B (G D C A7: the music box winds and the gears turn, the horn
/// answers sparsely and whistles home) and A'' with the tuba sliding
/// back in by a half step.
fn stage() -> Song {
    let a1 = "D5:1 - C#5:1 - D5:1 - F#5 . . . A5 . F#5 . E5 .";
    let a2 = "C5:1 - B4:1 - C5:1 - E5 . . . G5 . E5 . D5 .";
    let a3 = "B4:1 - A#4:1 - B4:1 - D5 . G5 . . . F#5 . E5 .";
    let tune = rows(&bars(&[
        a1,
        a2,
        a3,
        "C#5 . E5 . A5 . . . G5 . E5 . C#5 . . .",
        a1,
        a2,
        "B4:1 - A#4:1 - B4:1 - D5 . . . E5 . G5 . C#5 .",
        "D5:2 . . . . . . . - - - - - - - -",
        "- - - - B4 . . D5 G5 . . . . . . .",
        "F#5 . E5 . D5 . . . A4 . . . . . . .",
        "- - - - C5 . . E5 G5 . . . C6 . . .",
        "B5 . A5 . G5 . E5 . C#5 . . . A4:4 . . .",
        a1,
        a2,
        a3,
        "D5 . . A4 D5 . F#5 . D5 . . . - - - -",
    ]));
    let (d, c, g, a7) = (pah("D4:6"), pah("C4:6"), pah("G4:6"), pah("A4:8"));
    let chords = rows(&[
        d.clone(),
        c.clone(),
        g.clone(),
        a7.clone(),
        d.clone(),
        c.clone(),
        g.clone(),
        d.clone(),
        tines("D5", "G5", "B5"),
        tines("D5", "F#5", "A5"),
        tines("E5", "G5", "C6"),
        tines("E5", "G5", "C#6"),
        d.clone(),
        c,
        g,
        d,
    ]);
    let tuba = rows(&[
        stroll("D3", "F#3", "A3", "F#3"),
        stroll("C3", "E3", "G3", "E3"),
        stroll("G3", "B3", "D3", "G#3"),
        stroll("A3", "E3", "G3", "C#3"),
        stroll("D3", "F#3", "A3", "F#3"),
        stroll("C3", "E3", "G3", "E3"),
        stroll("G3", "B3", "A3", "C#3"),
        stroll("D3", "A3", "E3", "F#3"),
        stroll("G3", "D3", "E3", "F#3"),
        stroll("F#3", "A3", "D3", "A3"),
        stroll("C3", "E3", "G3", "E3"),
        stroll("A3", "G3", "E3", "C#3"),
        stroll("D3", "F#3", "A3", "F#3"),
        stroll("C3", "E3", "G3", "E3"),
        stroll("G3", "B3", "D3", "G#3"),
        stroll("D3", "A3", "D3", "C#3"),
    ]);
    let stroll_kit = "k . w . s . t . k . w . s . t .";
    let gear_kit = "k t . w t . k t . w t . s . w .";
    let kit = rows(&cat(vec![
        n(3, stroll_kit),
        bars(&["k . w . s . t . k . w . x . . ."]),
        n(3, stroll_kit),
        bars(&["k . w . s . t . k . s . x . . ."]),
        n(3, gear_kit),
        bars(&["k t . w t . k t . w s . x . . ."]),
        n(3, stroll_kit),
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
                        steam::BRASSES,
                        line("A4:1 - D5:1 - F#5:1 - A5 . . . G#5:1 - A5:2 . . . . . ."),
                    ),
                    Steam::works(line("- - - - D5:6 . - - - - - - A4:9 . . . . . -")),
                    Steam::tuba(line("D3:3 . - - A3:3 . - - D3:3 . - - A3:3 . D3:1 . . . .")),
                    Band::drums(line("k . t . k . t . s . w . s s c . . . . .")),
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
                            "D5:1 F#5:1 A5 . . E5:1 G5:1 B5 . . C5:1 E5:1 G5 . . A5:1 C#6:1 D6:2 . . . . .",
                        ),
                    ),
                    Steam::works(line(
                        "D5:6 . - - - E5:7 . - - - C5:6 . - - - A4:8 . D5:6 . . . . .",
                    )),
                    Steam::tuba(line(
                        "D3:3 . . - - E3:3 . . - - C3:3 . . - - A3:3 . D3:1 . . . . .",
                    )),
                    Band::drums(line("k . h . s k . h . s k . h . s k s c . . . . .")),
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
                        line("A5 . . G5 . . F5 . . D5 . . C#5 . . . D5:2 . . . . . ."),
                    ),
                    Steam::tuba(line("D3 . . . . . G3 . . . . . A3 . . . D3:1 . . . . . .")),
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
                        line("D5:1 F#5:1 A5:1 F#5:1 B5:1 G5:1 C#6:1 A5:1 D6:2 . . . . ."),
                    ),
                    Steam::tuba(line("D3:3 . . . A3:3 . . . D3:1 . . . . .")),
                    Band::drums(line("k . . . k . . . c . . . . .")),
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
        // A phone plays nothing under 120 Hz, so the loops keep well
        // under the kit demo's -8.5 dB there.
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
    fn the_crash_and_the_meal_sit_over_every_loop() {
        let misses = kit::check_mix(
            &cues::tracks(&songs()),
            &crate::sounds::sounds(),
            &[("crash", 1.0), ("eat", 0.0)],
            &[("crash", 1.0), ("eat", 0.0)],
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
