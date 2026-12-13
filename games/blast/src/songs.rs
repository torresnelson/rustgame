//! Blast's music: a night quarry's cue sheet in B flat major (with the
//! flat seventh of B flat mixolydian, A flat, for a brass-band lift in
//! the middle), a plucky miners' march in the house steampunk style,
//! written with the collection kit (`sfx::music::compose`) and played
//! through `sandbox_ui::music::cues` under the kit's default names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 100 BPM (36 frames a beat), swung | 8 | the night shift walking in: a cornet stroll by lantern light |
//! | `stage` | loop | 138 BPM (26) | 16 | a plucky march: tuba oom-pah, picks and anvils |
//! | `stage` hurry | loop | 180 BPM (20) | 16 | the stage, faster: the clock short or the squeeze on |
//! | `start` | jingle | 150 BPM | 1.9 s | three pick strikes and a call up to B flat |
//! | `clear` | jingle | 150 BPM | 2.5 s | F G A rising to the high B flat |
//! | `over` | jingle | 150 BPM | 2.3 s | a fall through E flat minor, a last clink and the lantern's hiss |
//! | `best` | jingle | 200 BPM | 1.1 s | three quick strikes and a lift to a high D |
//!
//! The steampunk is in the band: a cornet lead (`steam::CORNETS`, a
//! plain pulse scooping up into each note), the oom-pah tuba under chord
//! stabs on two and four, and the miners' tools as percussion: the
//! clock's tick played as a pick, and Blast's own [`ANVIL`], a thin
//! ringing clink. In the middle section the works drop the stabs and
//! answer the cornet three rows late, an echo off the quarry walls; a
//! noise hiss (the lantern's steam) closes each section and a whistle
//! slides up a fourth into the last phrase.
//!
//! The motif is a miner's swing: two quick pick strikes and a held
//! third, then a climb up the chord to the tonic and a step back down,
//! in a straight march (the title swings it as a walk). The lead keeps
//! between A4 and C6, over the lantern's low clunk and the noise of the
//! blasts, and the bass in octave 3 (nothing under 130 Hz), so a phone
//! speaker plays all of it. Every line is original; nothing here echoes
//! the bomb-maze games Blast's genre comes from.

use sfx::Wave;
use sfx::music::compose::steam::{self, Steam, oom, pah, walk};
use sfx::music::compose::{
    Band, CueSongs, Part, bars, cat, cue_sheet, jingle, line, loop_song, n, rows,
};
use sfx::music::{Instrument, Row, Song};

/// The stage's frames a beat: 138 BPM, a quick march.
pub const STAGE_TEMPO: u32 = 26;

/// The hurry's frames a beat: 180 BPM.
pub const HURRY_TEMPO: u32 = 20;

/// The title's frames a beat: 100 BPM (swung).
pub const TITLE_TEMPO: u32 = 36;

/// The anvil's ring: struck hard, ringing away over 14 frames.
static ANVIL_ENV: [f32; 14] = [
    0.9, 0.62, 0.48, 0.4, 0.33, 0.27, 0.22, 0.17, 0.13, 0.09, 0.06, 0.04, 0.02, 0.0,
];

/// A pick on an anvil, the drums' `:9`: a thin pulse flipping a tritone
/// every frame, an inharmonic clink, ringing briefly. Write it at
/// [`CLINK`].
pub const ANVIL: Instrument = Instrument {
    envelope: &ANVIL_ENV,
    arpeggio: &[0, 6],
    ..Instrument::new(Wave::Square { duty: 0.125 })
};

/// The anvil's note in a drum bar (`a` in the bar texts).
const CLINK: &str = "D7:9";

/// Blast's whole cue sheet: title, stage (with its hurry tempo) and the
/// jingles, `best` among them.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

/// The drums with the [`ANVIL`] after the kit's hits; `a` in `text`
/// is a clink.
fn tools(text: &[String]) -> Part {
    let bars: Vec<String> = text.iter().map(|bar| clinks(bar)).collect();
    Band::drums(rows(&bars)).with(&[ANVIL])
}

/// A jingle's drum line with its clinks, as [`tools`].
fn tools_line(text: &str) -> Part {
    Band::drums(line(&clinks(text))).with(&[ANVIL])
}

/// `text` with each `a` row turned into the [`CLINK`].
fn clinks(text: &str) -> String {
    text.split_whitespace()
        .map(|token| if token == "a" { CLINK } else { token })
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------------------------------------------------------------------
// The cues.

/// The title: eight bars of the motif strolling over a slow oom and soft
/// stabs, the picks walking, the lantern hissing at the end and a
/// whistle back up to B flat.
fn title() -> Song {
    let tune = rows(&bars(&[
        "D5:1 - D5:1 - F5 . . . Bb5 . . . A5 . F5 .",
        "G5 . . . Eb5 . . . G5 . . . . . . .",
        "C5:1 - C5:1 - Eb5 . . . A5 . . . G5 . Eb5 .",
        "D5 . . . . . . . Bb4 . . . - - - -",
        "D5:1 - D5:1 - G5 . . . Bb5 . . . A5 . G5 .",
        "G5 . . . Bb4 . . . Eb5 . . . G5 . . .",
        "F5 . . . A4 . C5 . Eb5 . . . D5 . C5 .",
        "Bb4:2 . . . . . . . . . . . - - - -",
    ]));
    let stabs = rows(&[
        pah("Bb4:6"),
        pah("Eb5:6"),
        pah("F4:8"),
        pah("Bb4:6"),
        pah("G4:7"),
        pah("Eb5:6"),
        pah("F4:8"),
        "Bb4:6 . - - - - - - - - - - F4:9 . . -".to_owned(),
    ]);
    let tuba = rows(&[
        oom("Bb3", "F3"),
        oom("Eb3", "Bb3"),
        oom("F3", "C3"),
        oom("Bb3", "F3"),
        oom("G3", "D3"),
        oom("Eb3", "Bb3"),
        oom("F3", "C3"),
        oom("Bb3", "F3"),
    ]);
    let kit = tools(&cat(vec![
        n(7, "k . t . a . t . k . t . a . t ."),
        bars(&["k . t . a . t . k . x . . . . ."]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![
            Steam::lead(steam::CORNETS, tune),
            Steam::works(stabs),
            Steam::tuba(tuba),
            kit,
        ],
    )
    .swung(2.0 / 3.0)
}

/// The stage: A (B flat, E flat, F7, B flat), A' (up to a high C and
/// home), B (G minor, E flat, the mixolydian A flat, F7: the works echo
/// the cornet three rows late, the snare out, a whistle home) and A''
/// back to B flat, all over the oom-pah.
fn stage() -> Song {
    let a1 = "D5:1 - D5:1 - D5 . F5 . Bb5 . . . A5 . F5 .";
    let a2 = "G5 . . . Eb5 . . G5 Bb5 . . . G5 . . .";
    let a3 = "C5:1 - C5:1 - C5 . Eb5 . A5 . . . G5 . F5 .";
    let a7 = "C5 . Eb5 . A5 . C6 . Bb5 . A5 . G5 . A5 .";
    let tune = rows(&bars(&[
        a1,
        a2,
        a3,
        "D5 . . . Bb4 . . . - - - - F5:1 - F5:1 -",
        a1,
        a2,
        a7,
        "Bb5:2 . . . . . . . - - - - - - - -",
        "Bb4 . . . D5 . . . G5 . . . F5 . D5 .",
        "Eb5 . . . G5 . . . Bb5 . . . G5 . . .",
        "C5 . . . Eb5 . . . Ab5 . . . G5 . Eb5 .",
        "F5 . . . Eb5 . C5 . A4 . . . F4:4 . . .",
        a1,
        a2,
        a7,
        "Bb5 . . F5 D5 . F5 . Bb5 . . . - - - -",
    ]));
    let bb = || oom("Bb3", "F3");
    let eb = || oom("Eb3", "Bb3");
    let f = || oom("F3", "C3");
    let tuba = rows(&[
        bb(),
        eb(),
        f(),
        walk("Bb3", "F3", "G3", "A3"),
        bb(),
        eb(),
        f(),
        walk("Bb3", "F3", "F3", "F#3"),
        oom("G3", "D3"),
        eb(),
        oom("Ab3", "Eb3"),
        walk("F3", "C3", "G3", "A3"),
        bb(),
        eb(),
        f(),
        walk("Bb3", "F3", "G3", "A3"),
    ]);
    let (bbs, ebs, f7) = (pah("Bb4:6"), pah("Eb5:6"), pah("F4:8"));
    // The quarry's echo: the B section's cornet three rows late.
    let echo = [
        "- - - Bb4 . . . D5 . . . G5 . . . F5",
        ". D5 . Eb5 . . . G5 . . . Bb5 . . . G5",
        ". . . C5 . . . Eb5 . . . Ab5 . . . G5",
        ". Eb5 . F5 . . . Eb5 . C5 . A4 . . . -",
    ];
    let works: Vec<Row> = rows(&[
        bbs.clone(),
        ebs.clone(),
        f7.clone(),
        bbs.clone(),
        bbs.clone(),
        ebs.clone(),
        f7.clone(),
        bbs.clone(),
        echo[0].to_owned(),
        echo[1].to_owned(),
        echo[2].to_owned(),
        echo[3].to_owned(),
        bbs.clone(),
        ebs,
        f7,
        bbs,
    ]);
    let march = "k . t . s . t a k . t . s . a .";
    let walls = "k . a . t . t . k . a . t . t a";
    let kit = tools(&cat(vec![
        n(3, march),
        bars(&["k . t . s . t a k . s . x . . ."]),
        n(3, march),
        bars(&["k . t . s . t a k . s a x . . ."]),
        n(3, walls),
        bars(&["k . a . t . t . s . s . x . . ."]),
        n(3, march),
        bars(&["k . t . s . t a k a s a s s x ."]),
    ]));
    loop_song(
        STAGE_TEMPO,
        vec![
            Steam::lead(steam::CORNETS, tune),
            Steam::works(works),
            Steam::tuba(tuba),
            kit,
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
                        line("F5:1 - F5:1 - F5:1 - Bb5 . . . A5:1 - Bb5:2 . . . . ."),
                    ),
                    Steam::works(line("- - - - - - Bb4:6 . - - - - F5:9 . . . -")),
                    Steam::tuba(line(
                        "Bb3:3 . - - F3:3 . - - Bb3:3 . - - F3:3 . Bb3:1 . . .",
                    )),
                    tools_line("k . a . k . a . s . a . s s c . . ."),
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
                            "Bb4:1 D5:1 F5 . . . C5:1 Eb5:1 G5 . . . D5:1 F5:1 A5 . . . Bb5:2 . . . . .",
                        ),
                    ),
                    Steam::works(line(
                        "- - Bb4:6 . - - - - Eb5:6 . - - - - F4:8 . - - Bb4:6 . . . . .",
                    )),
                    Steam::tuba(line(
                        "Bb3:3 . . - - - Eb3:3 . . - - - F3:3 . . - - - Bb3:1 . . . . .",
                    )),
                    tools_line("k . a . s . k . a . s . k . a . s s c . . . . . . ."),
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
                        line("Bb5 . . G5 . . Eb5 . . C5 . . Gb5 . . . F5:2 . . . . ."),
                    ),
                    Steam::tuba(line("Eb3 . . . . . F3 . . . . . Eb3 . . . Bb3:1 . . . . .")),
                    tools_line("- - - - - - - - - - - - a . . . x . . . . ."),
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
                        line("F5:1 F5:1 F5:1 Bb5 . D6:1 C6:1 Bb5:1 D6:2 . . . ."),
                    ),
                    Steam::tuba(line("Bb3:3 . . . F3:3 . . . Bb3:1 . . . .")),
                    tools_line("a . a . a . . . c . . . ."),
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
        // none of it, so these loops keep well under that.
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
    fn the_blast_and_the_miner_sit_over_every_loop() {
        let misses = kit::check_mix(
            &cues::tracks(&songs()),
            &crate::sounds::sounds(),
            &[("boom", 1.0), ("down", 1.0), ("drop", 0.0)],
            &[("boom", 0.0), ("down", 1.0), ("drop", 0.0)],
        );
        assert!(misses.is_empty(), "{misses:#?}");
    }

    /// The anvil is only struck where a bar says `a`.
    #[test]
    fn a_clink_is_the_anvil() {
        assert_eq!(clinks("k a . a"), format!("k {CLINK} . {CLINK}"));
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
