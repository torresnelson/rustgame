//! Swarm's music ("Brass and gears"): a garden machine of brass pipes
//! and clockwork marching out against mechanical bugs, a cue sheet in G
//! major (with a mixolydian F natural in the middle section) written
//! with the collection kit (`sfx::music::compose`) and played through
//! `sandbox_ui::music::cues` under the kit's default names.
//!
//! | Cue | Kind | Tempo | Bars | Mood |
//! | --- | --- | --- | --- | --- |
//! | `title` | loop | 120 BPM (30 frames a beat), swung | 8 | a workshop at dawn: a music box, a lilting horn |
//! | `stage` | loop | 133 BPM (27) | 16 | a cheerful oompah march, clockwork ticking |
//! | `stage` hurry | loop | 171 BPM (21) | 16 | the stage, faster: the machine at full steam |
//! | `start` | jingle | 150 BPM | 2.3 s | a steam whistle and a horn call up to G |
//! | `clear` | jingle | 171 BPM | 2.7 s | three brass climbs, a whistle, lands on G |
//! | `over` | jingle | 138 BPM | 2.5 s | a gentle fall through C minor home to G, a sigh of steam |
//! | `best` | jingle | 200 BPM | 1.4 s | a bright G major run and a whistle |
//!
//! The motif is a horn call that climbs: a pickup up a fourth, a dotted
//! step onto the third and a hop to the fifth, as a brass band strikes
//! up. The lead is a valve horn ([`BRASS`]: a 25 % pulse that scoops up
//! from a tone below, its low-pass opening like a bell, with a little
//! vibrato, and [`SLUR`] for valve slides). The bass plays oom on beats
//! one and three and the echo the pah, a major chord on two and four;
//! the drums tick and tock like a clock ([`TICK`], [`TOCK`]) between kick
//! and snare. In the middle section the echo turns into gears
//! ([`GEAR`]: a three-row figure turning against the four-row beat) and
//! the clock ticks every row; phrases end with a steam hiss ([`HISS`])
//! and a pulse whistle sliding up a fourth ([`WHISTLE`]). The title
//! swings, with a music box ([`BOX`]) turning over the horn. The bugs
//! still buzz ([`BUZZ`]) as the swarm arrives. The lead keeps to D4 to
//! E5 in play (290 to 660 Hz, an F5 once), under most of the shot's
//! falling zap (1400 to 500 Hz), and the bass to octave 3 (nothing under
//! 130 Hz), so a phone speaker plays all of it. Every line is original.

use sfx::Wave;
use sfx::music::compose::{
    Band, CueSongs, Part, bars, cat, cue_sheet, jingle, line, loop_song, n, rows,
};
use sfx::music::{Filter, Instrument, Pass, Row, Song, Vibrato};

/// The stage's frames a beat: 133 BPM, a march.
pub const STAGE_TEMPO: u32 = 27;

/// The hurry's frames a beat: 171 BPM, for the last of a wave.
pub const HURRY_TEMPO: u32 = 21;

/// The title's frames a beat: 120 BPM.
pub const TITLE_TEMPO: u32 = 30;

/// The title's swing: each pair of rows long then short (2 to 1), the
/// beat still [`TITLE_TEMPO`] frames.
const TITLE_SWING: [u32; 4] = [10, 10, 5, 5];

/// `N` volumes moving evenly from `from` to `to`, one per frame.
const fn fade<const N: usize>(from: f32, to: f32) -> [f32; N] {
    let mut out = [0.0; N];
    let mut i = 0;
    while i < N {
        out[i] = from + (to - from) * i as f32 / (N - 1) as f32;
        i += 1;
    }
    out
}

/// A brass player's scoop: two frames a whole tone and a semitone
/// under the note, then on it (long enough that no note wraps round).
const fn scoop<const N: usize>() -> [i8; N] {
    let mut out = [0; N];
    out[0] = -2;
    out[1] = -1;
    out
}

static SCOOP: [i8; 240] = scoop();
static BRASS_ENV: [f32; 10] = [0.7, 0.88, 0.95, 0.9, 0.86, 0.83, 0.8, 0.78, 0.76, 0.75];
static STAB_ENV: [f32; 12] = [
    1.0, 0.85, 0.68, 0.52, 0.4, 0.3, 0.22, 0.15, 0.1, 0.06, 0.03, 0.0,
];
static BRASS_FADE_ENV: [f32; 40] = fade(0.85, 0.0);
/// The bell opening: cutoffs from middle C, moving with the pitch.
static BELL_CUTOFF: [f32; 6] = [500.0, 800.0, 1200.0, 1700.0, 2300.0, 2800.0];
static BUZZ_ENV: [f32; 10] = [0.3, 0.38, 0.46, 0.54, 0.6, 0.66, 0.7, 0.72, 0.72, 0.7];
static BOX_ENV: [f32; 24] = fade(1.0, 0.0);
static WHISTLE_ENV: [f32; 8] = [0.3, 0.5, 0.65, 0.75, 0.8, 0.8, 0.78, 0.75];
static GEAR_ENV: [f32; 6] = [0.9, 0.55, 0.3, 0.15, 0.05, 0.0];
static CLICK_ENV: [f32; 3] = [0.6, 0.2, 0.0];
static HISS_ENV: [f32; 18] = [
    0.2, 0.45, 0.6, 0.55, 0.5, 0.45, 0.4, 0.35, 0.3, 0.26, 0.22, 0.18, 0.14, 0.1, 0.07, 0.04, 0.02,
    0.0,
];

const SQ12: Wave = Wave::Square { duty: 0.125 };
const SQ25: Wave = Wave::Square { duty: 0.25 };

/// The horn's bell: a low-pass that opens over six frames, following
/// the pitch, a little resonant.
const BELL: Filter = Filter {
    pass: Pass::Low,
    cutoff: &BELL_CUTOFF,
    track: 1.0,
    resonance: 0.3,
};

/// The valve horn, the lead's `:0`: a 25 % pulse that scoops up from a
/// tone below, swells as its bell opens and takes a light vibrato.
pub const BRASS: Instrument = Instrument {
    envelope: &BRASS_ENV,
    arpeggio: &SCOOP,
    vibrato: Vibrato {
        delay: 14,
        depth: 0.12,
        period: 8,
    },
    filter: Some(BELL),
    ..Instrument::new(SQ25)
};

/// A tongued horn note, short (`:1`).
pub const STAB: Instrument = Instrument {
    envelope: &STAB_ENV,
    vibrato: Vibrato {
        delay: 0,
        depth: 0.0,
        period: 1,
    },
    ..BRASS
};

/// A horn note dying away (`:2`), the end of a jingle.
pub const BRASS_FADE: Instrument = Instrument {
    envelope: &BRASS_FADE_ENV,
    vibrato: Vibrato {
        delay: 10,
        depth: 0.18,
        period: 9,
    },
    ..BRASS
};

/// A valve slide (`:3`): from a sounding note it glides over four frames
/// instead of tonguing again.
pub const SLUR: Instrument = Instrument {
    arpeggio: &[],
    glide: 4,
    ..BRASS
};

/// Mechanical wings, the echo's `:5`: a thin pulse trilling a semitone
/// every frame, swelling in.
pub const BUZZ: Instrument = Instrument {
    envelope: &BUZZ_ENV,
    arpeggio: &[0, 1],
    ..Band::ECHO
};

/// A music box tine, the echo's `:6`: a triangle struck and fading.
pub const BOX: Instrument = Instrument {
    envelope: &BOX_ENV,
    ..Instrument::new(Wave::Triangle)
};

/// A steam whistle, the echo's `:7`: a thin pulse sliding up a fourth,
/// then warbling.
pub const WHISTLE: Instrument = Instrument {
    envelope: &WHISTLE_ENV,
    slide: 0.6,
    slide_floor: Some(5),
    vibrato: Vibrato {
        delay: 12,
        depth: 0.15,
        period: 5,
    },
    ..Instrument::new(SQ12)
};

/// A gear tooth, the echo's `:8`: a short thin pluck.
pub const GEAR: Instrument = Instrument {
    envelope: &GEAR_ENV,
    ..Instrument::new(SQ12)
};

/// The clock's tick, the drums' `:5` (`t`): a two-frame click high up.
pub const TICK: Instrument = Instrument {
    envelope: &CLICK_ENV,
    ..Instrument::new(SQ12)
};

/// The clock's tock, the drums' `:6` (`w`): a rounder click, lower.
pub const TOCK: Instrument = Instrument {
    envelope: &CLICK_ENV,
    ..Instrument::new(SQ25)
};

/// A steam hiss, the drums' `:7` (`x`): noise swelling and dying over
/// 18 frames.
pub const HISS: Instrument = Instrument {
    envelope: &HISS_ENV,
    ..Instrument::new(Wave::Noise)
};

/// Swarm's whole cue sheet.
pub fn songs() -> CueSongs {
    cue_sheet(title(), stage(), HURRY_TEMPO, jingles())
}

/// The lead voice as a valve horn: `:0` [`BRASS`], `:1` [`STAB`], `:2`
/// [`BRASS_FADE`], `:3` [`SLUR`], at the lead's gain.
fn horn(rows: Vec<Row>) -> Part {
    Part::new(&[BRASS, STAB, BRASS_FADE, SLUR], rows, Band::LEAD_GAIN)
}

/// The echo voice with the machine's sounds after the band's five:
/// `:5` [`BUZZ`], `:6` [`BOX`], `:7` [`WHISTLE`], `:8` [`GEAR`].
fn works(rows: Vec<Row>) -> Part {
    let mut instruments = Band::ECHOS.to_vec();
    instruments.extend([BUZZ, BOX, WHISTLE, GEAR]);
    Part::new(&instruments, rows, Band::ECHO_GAIN)
}

/// The drum voice with the clock and the steam after the kit's five.
fn clock(rows: Vec<Row>) -> Part {
    let mut instruments = Band::kit();
    instruments.extend([TICK, TOCK, HISS]);
    Part::new(&instruments, rows, Band::KIT_GAIN)
}

/// Drum text with the clock's letters: `t` tick, `w` tock, `x` hiss.
fn steam(text: &str) -> String {
    text.split_whitespace()
        .map(|token| match token {
            "t" => "C8:5",
            "w" => "F7:6",
            "x" => "C9:7",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Drum rows from bars written with [`steam`]'s letters.
fn steam_rows(bars: &[String]) -> Vec<Row> {
    let bars: Vec<String> = bars.iter().map(|b| steam(b)).collect();
    rows(&bars)
}

/// The oom: the bass on beats one and three, root then fifth.
fn oom(root: &str, fifth: &str) -> String {
    format!("{root}:2 . . - - - - - {fifth}:2 . . - - - - -")
}

/// The oom walking into the next bar on its last beat.
fn oom_walk(root: &str, fifth: &str, a: &str, b: &str) -> String {
    format!("{root}:2 . . - - - - - {fifth}:2 . . - {a}:2 . {b}:2 .")
}

/// The pah: a chord on beats two and four.
fn pah(chord: &str) -> String {
    format!("- - - - {chord} . - - - - - - {chord} . - -")
}

/// A music box turning over a chord in eighths.
fn music_box(a: &str, b: &str, c: &str, d: &str) -> String {
    format!("{a}:6 - {b}:6 - {c}:6 - {b}:6 - {d}:6 - {c}:6 - {b}:6 - {c}:6 -")
}

/// Gears: a three-row figure (`a` or `b`, a gap, `c`) turning against
/// the four-row beat, so the teeth meet the beat in a new place each
/// time round the bar.
fn gears(a: &str, b: &str, c: &str) -> String {
    (0..16)
        .map(|i| match i % 3 {
            0 if (i / 3) % 2 == 0 => format!("{a}:8"),
            0 => format!("{b}:8"),
            1 => "-".to_owned(),
            _ => format!("{c}:8"),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The title: eight swung bars of a workshop at dawn in G major, the
/// horn's call answered by a music box, the oom alone in the bass and a
/// clock ticking, a hiss of steam halfway and a whistle at the end.
fn title() -> Song {
    let lead = rows(&bars(&[
        "D4 . G4 . B4 . . . A4 . G4 . B4 . D5 .",
        "E5 . . . . . D5 . C5 . . . - - - -",
        "C5 . E5 . D5 . C5 . B4 . A4 . . . G4 .",
        "A4 . . . . . . . - - - - - - - -",
        "D4 . G4 . B4 . . . D5 . G5 . . . F#5 .",
        "E5 . . . C5 . . . E5 . G5 . . . E5 .",
        "A4 . . . B4 . C5 . D5 . . . E5 . F#5 .",
        "G5:2 . . . . . . . - - - - - - - -",
    ]));
    let tines = rows(&[
        music_box("D5", "G5", "B5", "D6"),
        music_box("C5", "E5", "G5", "C6"),
        music_box("C5", "E5", "A5", "C6"),
        music_box("D5", "F#5", "A5", "D6"),
        music_box("D5", "G5", "B5", "D6"),
        music_box("C5", "E5", "G5", "C6"),
        music_box("D5", "F#5", "A5", "D6"),
        "G5:6 - B5:6 - D6:6 - G6:6 - - - D5:7 . . . - -".to_owned(),
    ]);
    let bass = rows(&[
        oom("G3", "D3"),
        oom("C3", "G3"),
        oom("A3", "E3"),
        oom_walk("D3", "A3", "E3", "F#3"),
        oom("G3", "D3"),
        oom("C3", "G3"),
        oom("D3", "A3"),
        oom_walk("G3", "D3", "E3", "F#3"),
    ]);
    let tick = "k . t . w . t . k . t . w . t .";
    let kit = steam_rows(&cat(vec![
        n(3, tick),
        bars(&["k . t . w . t . k . . . x . . ."]),
        n(3, tick),
        bars(&["k . t . w . t . s . s s x . . ."]),
    ]));
    let song = loop_song(
        TITLE_TEMPO,
        vec![horn(lead), works(tines), Band::bass(bass), clock(kit)],
    );
    Song {
        groove: TITLE_SWING.to_vec(),
        ..song
    }
}

/// The stage: A (G, C, D, G) A' (to D) B (the gears over C, G, F and D,
/// the clock on every row, the horn sliding) and A'' back to G, each
/// half ending in steam.
fn stage() -> Song {
    let a1 = "D4:1 - G4:1 - B4 . . A4 B4 . D5 . . . - -";
    let a2 = "E5 . . D5 C5 . . . E4:1 - G4:1 - C5 . . .";
    let a3 = "A4 . . B4 C5 . . A4 F#4 . . . D4:1 - F#4:1 -";
    let lead = rows(&bars(&[
        a1,
        a2,
        a3,
        "F#4:1 - G4:1 - A4:1 - B4 . G4:2 . . . . . - -",
        a1,
        "E5 . . D5 C5 . . . G4:1 - C5:1 - E5 . . .",
        "D5 . . C5 B4 . . . A4 . . G4 F#4 . A4 .",
        "D5 . . . . . . . - - F#4:1 - A4:1 - B4:1 -",
        "G4 . . . C5:3 . . . E5:3 . . . D5 . C5 .",
        "B4 . . . . . G4:1 - B4:1 - D5 . . . . .",
        "A4 . . . C5:3 . . . F5:3 . . . E5 . C5 .",
        "D5 . . . . . . . A4:1 - B4:1 - C5:1 - A4:1 -",
        a1,
        a2,
        a3,
        "B4:1 - D5:1 - G5 . . . . . . . - - - -",
    ]));
    let bass = rows(&[
        oom("G3", "D3"),
        oom("C3", "G3"),
        oom("D3", "A3"),
        oom_walk("G3", "D3", "E3", "F#3"),
        oom("G3", "D3"),
        oom("C3", "G3"),
        oom("A3", "E3"),
        oom_walk("D3", "A3", "A3", "B3"),
        oom("C4", "G3"),
        oom("G3", "D3"),
        oom("F3", "C4"),
        oom_walk("D3", "A3", "E3", "F#3"),
        oom("G3", "D3"),
        oom("C3", "G3"),
        oom("D3", "A3"),
        oom_walk("G3", "D3", "E3", "F#3"),
    ]);
    let works_rows = rows(&cat(vec![
        ["G3:4", "C4:4", "D4:4", "G3:4", "G3:4", "C4:4", "A3:3"]
            .iter()
            .map(|c| pah(c))
            .collect(),
        bars(&["- - - - D4:4 . - - A4:7 . . . . . - -"]),
        vec![
            gears("E5", "G5", "C6"),
            gears("D5", "G5", "B5"),
            gears("C5", "F5", "A5"),
            "D5:5 . . - - - F#5:5 . . - - - A5:5 . - -".to_owned(),
        ],
        ["G3:4", "C4:4", "D4:4"].iter().map(|c| pah(c)).collect(),
        bars(&["- - - - G3:4 . - - D5:7 . . . . . - -"]),
    ]));
    let march = "k . t . s . w . k . t . s . w .";
    let geared = "k t w t s t w t k t w t s t w t";
    let kit = steam_rows(&cat(vec![
        n(3, march),
        bars(&["k . t . s . w . k . s s x . . ."]),
        n(3, march),
        bars(&["k . t . s . w . s . s s x . . ."]),
        bars(&["c t w t s t w t k t w t s t w t"]),
        n(2, geared),
        bars(&["k t w t s t w t k . s s s s s s"]),
        n(3, march),
        bars(&["k . t . s . w . k . s s x . . ."]),
    ]));
    loop_song(
        STAGE_TEMPO,
        vec![horn(lead), works(works_rows), Band::bass(bass), clock(kit)],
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
                    horn(line(
                        "D4:1 - G4:1 - B4:1 - D5 . . . B4:1 - D5 . G5:2 . . . . . .",
                    )),
                    works(line("G4:7 . . . . . - - - - - - - - G4:4 . . . . . .")),
                    Band::bass(line(
                        "G3:2 . - - D3:2 . - - G3:2 . - - D3:2 . G3:1 . . . . . .",
                    )),
                    clock(line(&steam("x . . . k . s s k . s s k t c . . . . . ."))),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                21,
                vec![
                    horn(line(
                        "G4:1 B4:1 D5:1 - A4:1 C5:1 E5:1 - B4:1 D5:1 F#5:1 - G5 . . . . . E5:1 F#5:1 G5:2 . . . . . . .",
                    )),
                    works(line(
                        "- - - - - - - - - - - - D5:7 . . . . . - - G4:4 . . . . . . .",
                    )),
                    Band::bass(line(
                        "G3:2 . . . C3:2 . . . D3:2 . . . G3:2 . . . . . D3:2 . G3:1 . . . . . . .",
                    )),
                    clock(line(&steam(
                        "k . t . k . t . k . t . c . . . x . s s c . . . . . . .",
                    ))),
                ],
            ),
        ),
        (
            "over",
            jingle(
                26,
                vec![
                    horn(line("B4 . . A4 . . G4 . . . Eb4 . . D4 . G4:2 . . . . .")),
                    works(line(
                        "G3:4 . . . . . C4:4 . . . C4:3 . . . . B3:2 . . . . .",
                    )),
                    Band::bass(line("G3:2 . . . . . C3:2 . . . . . . . . G3:1 . . . . .")),
                    clock(line(&steam("- - - - - - - - - - - - - - - x . . . . ."))),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    horn(line("G4:1 B4:1 D5:1 - B4:1 D5:1 G5:2 . . . . . . . .")),
                    works(line("- - - - - - D5:7 . . . . . . - -")),
                    Band::bass(line("G3:2 . . D3:2 . . G3:1 . . . . . . . .")),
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
