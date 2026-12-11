//! A small cue sheet that passes every check, for the cue and kit tests:
//! the title, a stage at two tempos in two layers and three jingles,
//! written with `Track::new` and `Track::tempos` (no composer helpers).

use sfx::Wave;
use sfx::music::{Instrument, Song, Voice, parse};

use crate::music::Track;
use crate::music::cues::layers;

/// Frames a row of the fixture songs: 150 BPM at 4 rows a beat.
pub const FRAMES: u32 = 6;

/// The stage's hurry tempo in frames a beat: 180 BPM.
pub const HURRY_FRAMES: u32 = 20;

/// A song at [`FRAMES`] a row of the `(wave, rows, gain)` voices, one
/// stem each.
pub fn song(voices: &[(Wave, &str, f32)]) -> Song {
    let voices: Vec<Voice> = (voices.iter().enumerate())
        .map(|(stem, &(wave, text, gain))| Voice {
            instruments: vec![Instrument::new(wave)],
            rows: parse(text),
            gain,
            stem,
        })
        .collect();
    let rows = voices.iter().map(|v| v.rows.len()).max().unwrap_or(0);
    Song {
        groove: vec![FRAMES],
        rows_per_beat: 4,
        rows,
        voices,
        seed: 1,
    }
}

const LEAD: Wave = Wave::Square { duty: 0.25 };

/// Two bars: a triangle bass and a pulse lead, both stopping on the last
/// row so the seam is quiet, and sounding in the last beat.
pub fn stage_song() -> Song {
    song(&[
        (
            Wave::Triangle,
            "E2 . . . . . . . B2 . . . . . . . | A2 . . . . . . . B2 . . . . . . -",
            0.2,
        ),
        (
            LEAD,
            "E4 . G4 . B4 . . . A4 . G4 . E4 . . . | D4 . E4 . G4 . . . F#4 . . . E4 . . -",
            0.1,
        ),
    ])
}

/// One bar, calmer.
pub fn title_song() -> Song {
    song(&[(Wave::Triangle, "C3 . . . G3 . . . A3 . . . G3 . . -", 0.25)])
}

/// A jingle of `text` on the lead.
pub fn jingle_song(text: &str) -> Song {
    song(&[(LEAD, text, 0.15)])
}

/// 1.2 s, rising.
pub const START: &str = "C5 E5 G5 C6 . . . - . . . .";
/// 2.4 s, rising to the tonic.
pub const CLEAR: &str = "G4 . C5 . E5 . G5 . C6 . . . . . . . - . . . . . . .";
/// 2.4 s, falling.
pub const OVER: &str = "G4 . . . E4 . . . C4 . . . . . . . - . . . . . . .";

/// The fixture's tracks, named as [`CueNames::default`](crate::music::cues::CueNames).
pub fn tracks() -> Vec<Track> {
    let stage = stage_song();
    vec![
        Track::new("title", &title_song(), layers(1), true),
        Track::tempos(
            "stage",
            &[(0, stage.clone()), (1, stage.at_tempo(HURRY_FRAMES))],
            layers(2),
            true,
        ),
        Track::new("start", &jingle_song(START), layers(1), false),
        Track::new("clear", &jingle_song(CLEAR), layers(1), false),
        Track::new("over", &jingle_song(OVER), layers(1), false),
    ]
}

/// A noise hit as an effect: loud, bright, short.
pub fn hit() -> Vec<f32> {
    sfx::render(&[sfx::Note::new(
        Wave::Noise,
        (2_000.0, 600.0),
        0.15,
        (0.45, 0.0),
    )])
}

/// A soft low blip: under the music.
pub fn soft() -> Vec<f32> {
    sfx::render(&[sfx::Note::new(
        Wave::Triangle,
        (100.0, 100.0),
        0.1,
        (0.02, 0.0),
    )])
}
