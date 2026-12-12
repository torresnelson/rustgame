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
use sfx::music::compose::{
    Band, CueSongs, Part, bars, cat, cue_sheet, jingle, line, loop_song, n, rows,
};
use sfx::music::{Instrument, Row, Song, Vibrato};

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

// ---------------------------------------------------------------------
// The steam band: the kit's four voices with brass, tuba, music box,
// chord stabs, clock ticks and steam added.

const SQ12: Wave = Wave::Square { duty: 0.125 };
const SQ25: Wave = Wave::Square { duty: 0.25 };
const SQ50: Wave = Wave::Square { duty: 0.5 };

/// Pitch offsets that rise into the note over the first `depth` frames
/// and then hold it (an arpeggio long enough never to cycle within a
/// note): a brass player's scoop.
const fn scoop<const N: usize>(depth: i8) -> [i8; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < depth as usize {
        out[i] = -(depth - i as i8);
        i += 1;
    }
    out
}

/// Pitch offsets with the first frame an octave up: a struck tine.
const fn strike<const N: usize>() -> [i8; N] {
    let mut out = [0; N];
    out[0] = 12;
    out
}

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

/// A swell over the first `rise` frames to `top`, then a fade to 0.
const fn swell<const N: usize>(rise: usize, top: f32) -> [f32; N] {
    let mut out = [0.0; N];
    let mut i = 0;
    while i < N {
        out[i] = if i < rise {
            top * (i + 1) as f32 / rise as f32
        } else {
            top * (N - 1 - i) as f32 / (N - rise) as f32
        };
        i += 1;
    }
    out
}

static SCOOP: [i8; 240] = scoop(2);
static STRIKE: [i8; 240] = strike();
static BRASS_ENV: [f32; 10] = [0.55, 0.8, 0.95, 0.9, 0.85, 0.81, 0.78, 0.76, 0.74, 0.72];
static BRASS_FADE_ENV: [f32; 40] = fade(0.85, 0.0);
static WHISTLE_ENV: [f32; 12] = [
    0.2, 0.4, 0.6, 0.75, 0.85, 0.85, 0.8, 0.78, 0.76, 0.74, 0.72, 0.7,
];
static BOX_ENV: [f32; 18] = fade(0.9, 0.0);
static STAB_ENV: [f32; 9] = [0.75, 0.7, 0.62, 0.52, 0.4, 0.28, 0.16, 0.06, 0.0];
static TUBA_ENV: [f32; 8] = [0.9, 1.0, 0.92, 0.85, 0.78, 0.72, 0.68, 0.65];
static TICK_ENV: [f32; 3] = [0.7, 0.25, 0.0];
static HISS_ENV: [f32; 24] = swell(4, 0.6);

/// The horn lead: a narrow 12.5 % pulse scooping up into the note, settling,
/// with a light vibrato on long notes.
const BRASS: Instrument = Instrument {
    envelope: &BRASS_ENV,
    arpeggio: &SCOOP,
    vibrato: Vibrato {
        delay: 16,
        depth: 0.12,
        period: 8,
    },
    ..Instrument::new(SQ12)
};

/// A brass note fading away (the end of a jingle).
const BRASS_FADE: Instrument = Instrument {
    envelope: &BRASS_FADE_ENV,
    arpeggio: &SCOOP,
    vibrato: Vibrato {
        delay: 10,
        depth: 0.18,
        period: 9,
    },
    ..Instrument::new(SQ12)
};

/// A steam whistle: a rounded 50 % pulse sliding up a fourth from the
/// written note, with a fast warble.
const WHISTLE: Instrument = Instrument {
    envelope: &WHISTLE_ENV,
    slide: 0.5,
    slide_floor: Some(5),
    soft: 3.0,
    vibrato: Vibrato {
        delay: 12,
        depth: 0.2,
        period: 5,
    },
    ..Instrument::new(SQ50)
};

/// A music-box tine: a triangle struck an octave up, ringing away.
const BOX: Instrument = Instrument {
    envelope: &BOX_ENV,
    arpeggio: &STRIKE,
    ..Instrument::new(Wave::Triangle)
};

/// A short chord stab on a hollow pulse, the "pah" of the oom-pah.
const fn stab(chord: &'static [i8]) -> Instrument {
    Instrument {
        envelope: &STAB_ENV,
        arpeggio: chord,
        ..Instrument::new(SQ50)
    }
}

/// The tuba: a 25 % pulse rounded by a low-pass, punchy then held.
const TUBA: Instrument = Instrument {
    envelope: &TUBA_ENV,
    soft: 5.0,
    ..Instrument::new(SQ25)
};

/// A clock tick: a two-frame square click.
const TICK: Instrument = Instrument {
    envelope: &TICK_ENV,
    ..Instrument::new(SQ12)
};

/// A puff of steam: high noise swelling and fading.
const HISS: Instrument = Instrument {
    envelope: &HISS_ENV,
    ..Instrument::new(Wave::Noise)
};

/// Lead `:0` brass, `:1` pluck, `:2` brass fading, `:3` whistle.
const LEADS: [Instrument; 4] = [BRASS, Band::PLUCK, BRASS_FADE, WHISTLE];

/// Echo `:0` to `:4` the kit's, `:5` music box, `:6` major stab, `:7`
/// minor stab, `:8` dominant-seventh stab, `:9` whistle.
const ECHOS: [Instrument; 10] = [
    Band::ECHO,
    Band::ECHO_PLUCK,
    Band::ECHO_FADE,
    Band::MINOR,
    Band::MAJOR,
    BOX,
    stab(&[0, 4, 7]),
    stab(&[0, 3, 7]),
    stab(&[0, 4, 7, 10]),
    WHISTLE,
];

/// Bass `:0` to `:2` the kit's, `:3` tuba.
const BASSES: [Instrument; 4] = [Band::BASS, Band::BASS_FADE, Band::BASS_PULSE, TUBA];

fn lead(rows: Vec<Row>) -> Part {
    Part::new(&LEADS, rows, Band::LEAD_GAIN)
}

fn echo(rows: Vec<Row>) -> Part {
    Part::new(&ECHOS, rows, Band::ECHO_GAIN)
}

fn bass(rows: Vec<Row>) -> Part {
    Part::new(&BASSES, rows, Band::BASS_GAIN)
}

/// The drums: the kit (`k s h o c`) with `t` a tick, `w` a lower tock
/// and `x` a puff of steam.
fn drums(rows: Vec<Row>) -> Part {
    let mut kit = Band::kit();
    kit.extend([TICK, HISS]);
    Part::new(&kit, rows, Band::KIT_GAIN)
}

/// The clock letters of [`drums`] written as notes.
fn clock(text: &str) -> String {
    text.split_whitespace()
        .map(|token| match token {
            "t" => "E7:5",
            "w" => "A6:5",
            "x" => "C8:6",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Drum rows from bars with the clock letters.
fn clock_rows(text: &[String]) -> Vec<Row> {
    rows(&text.iter().map(|bar| clock(bar)).collect::<Vec<_>>())
}

/// Oom on beat one, the fifth on beat three, on the tuba.
fn oom(root: &str, fifth: &str) -> String {
    format!("{root}:3 . . - - - - - {fifth}:3 . . - - - - -")
}

/// [`oom`] with a two-note walk to the next bar's root.
fn walk(root: &str, fifth: &str, a: &str, b: &str) -> String {
    format!("{root}:3 . . - - - - - {fifth}:3 . - {a}:3 . - {b}:3 -")
}

/// Pah: the chord stabbed on beats two and four.
fn pah(chord: &str) -> String {
    format!("- - - - {chord} . - - - - - - {chord} . - -")
}

/// A music-box bar: the chord's notes in eighths, low, top, middle,
/// top.
fn tines(low: &str, mid: &str, top: &str) -> String {
    format!("{low}:5 . {top}:5 . {mid}:5 . {top}:5 . {low}:5 . {top}:5 . {mid}:5 . {top}:5 .")
}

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
        "A5:2 . . . . . . . . . . E5:3 . . . -",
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
    let kit = clock_rows(&cat(vec![
        n(7, "k . . . t . . . s . . . w . . ."),
        bars(&["k . . . t . . . s . . . x . . ."]),
    ]));
    loop_song(
        TITLE_TEMPO,
        vec![lead(tune), echo(music_box), bass(tuba), drums(kit)],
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
        "C#5 . . . . . A4 . . . E4 . . . A4:3 .",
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
    let kit = clock_rows(&cat(vec![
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
        vec![lead(tune), echo(chords), bass(tuba), drums(kit)],
    )
}

/// A jingle line with the clock letters.
fn clock_line(text: &str) -> Vec<Row> {
    line(&clock(text))
}

/// The jingles under the kit's default names, plus `best`.
fn jingles() -> Vec<(&'static str, Song)> {
    vec![
        (
            "start",
            jingle(
                24,
                vec![
                    lead(line(
                        "D4:1 - F#4:1 - A4:1 - D5 . . . . . E5 . F#5:2 . . . . . .",
                    )),
                    echo(line("- - - - - - - - - - A4:9 . . . -")),
                    bass(line(
                        "D3:3 . - - A3:3 . - - D3:3 . - - A3:3 . D3:1 . . . . . .",
                    )),
                    drums(clock_line("k . h . k . h . k . h . s s c . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                20,
                vec![
                    lead(line(
                        "D5 . . D5:1 F#5 . . F#5:1 A5 . . . G5:1 - E5:1 - C#5 . . . . . D5:2 . . . . . . .",
                    )),
                    echo(line(
                        "- - - - D4:6 . - - - - - - - - - - A4:8 . - - - - D4:6 . . . . . . .",
                    )),
                    bass(line(
                        "D3:3 . . - A3:3 . . - D3:3 . . - A3:3 . . - E3:3 . . - A3:3 . D3:1 . . . . . . .",
                    )),
                    drums(clock_line(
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
                    lead(line("A4 . . G4 . . F#4 . . . E4 . . . D4:2 . . . . . .")),
                    bass(line("D3 . . . . . C3 . . . G3 . . . D3:1 . . . . . .")),
                    drums(clock_line("- - - - - - - - - - - - - - x . . . . . .")),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    lead(line("A4:1 A4:1 A4:1 D5 . F#5:1 A5:1 D6:2 . . . . .")),
                    bass(line("D3:3 . . . A3:3 . . . D3:1 . . . .")),
                    drums(clock_line("k . . . k . . . c . . . .")),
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
