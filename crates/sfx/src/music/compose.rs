//! Composing a game's cue sheet in the house style
//! (`plans/claude/collection-kit.md`, section 2.5): Skyfire's text-row
//! helpers ([`bars`], [`n`], [`cat`], [`up`], [`rows`]), a standard
//! [`Band`] of four voices (pulse lead, quieter pulse echo, triangle
//! bass, noise kit), [`loop_song`] and [`jingle`], and [`cue_sheet`],
//! which gathers a title, a stage, a hurry tempo and the jingles into the
//! [`CueSongs`] a game plays (`sandbox_ui::music::cues` turns them into
//! tracks).
//!
//! A bar is [`BAR`] rows of text (`parse`'s format: `E5`, `F#4:1` for
//! instrument 1, `.` hold, `-` stop), at 4 rows a beat. In a drum voice
//! the letters of [`Band::KIT`] stand for its hits: `k` kick, `s` snare,
//! `h` hat, `o` open hat, `c` crash, and the steam percussion of
//! [`steam`]: `t` tick, `w` tock, `x` hiss, `p` a piston's chuff. The
//! steam band ([`steam`]) is the house style: uplifting steampunk.
//!
//! ```
//! use sfx::music::compose::{Band, bars, cue_sheet, jingle, line, loop_song, n, rows};
//!
//! let bass = rows(&n(2, "A2 . . . E3 . . . A2 . . . E3 . - ."));
//! let kit = rows(&n(2, "k . h . s . h . k . h . s . h ."));
//! let lead = rows(&bars(&[
//!     "A4 . C5 . E5 . . . D5 . C5 . B4 . . .",
//!     "C5 . . . A4 . . . - . . . - . . .",
//! ]));
//! let stage = loop_song(24, vec![
//!     Band::lead(lead.clone()),
//!     Band::echo(sfx::music::compose::delayed(&lead, 3)),
//!     Band::bass(bass.clone()),
//!     Band::drums(kit.clone()),
//! ]);
//! let title = loop_song(30, vec![Band::bass(bass), Band::drums(kit)]);
//! let over = jingle(32, vec![Band::lead(line("E5 . D5 . C5 . A4:2 . . . -"))]);
//! let sheet = cue_sheet(title, stage, 20, vec![("over", over)]);
//! assert_eq!(sheet.stage_tempos().len(), 2);
//! assert!(sheet.samples() < 2 * 1024 * 1024);
//! ```

use super::{FRAME_RATE, Instrument, Row, Song, Vibrato, Voice, parse};
use crate::Wave;

/// Rows in a bar: four beats of four rows (a row is a 16th note).
pub const BAR: usize = 16;

/// Rows in a beat.
pub const ROWS_PER_BEAT: u32 = 4;

/// The loudest a [`Band`] song can peak: the gains of its four voices
/// sum to this, and every instrument's wave and envelope stay within 1,
/// so no mix of them reaches more. The same number as
/// `sandbox_ui::music::kit::MUSIC_PEAK` (Skyfire's `PEAK`): music about
/// half as loud as the loudest effects (`measure::PEAK_MAX`).
pub const PEAK: f32 = 0.35;

/// The noise seed of every song made here, so renders repeat.
pub const SEED: u16 = 0xC0DE;

/// The silence a [`jingle`] ends with, in seconds (twice the 50 ms the
/// music kit checks), so it ends quiet before the loop returns.
pub const JINGLE_TAIL_SECONDS: f32 = 0.1;

/// The tempo label of the stage loop in [`CueSongs::stage_tempos`].
pub const STAGE_TEMPO: u8 = 0;

/// The tempo label of the hurry loop in [`CueSongs::stage_tempos`]
/// (`Music::set_tempo` switches to it on a bar line).
pub const HURRY_TEMPO: u8 = 1;

// ---------------------------------------------------------------------
// Text rows (Skyfire's helpers).

/// Rows from bars of text, each checked to be [`BAR`] rows (a `|` is
/// skipped), with the drum letters of [`Band::KIT`] turned into its
/// hits.
///
/// # Panics
///
/// On a bar of another length, or a token that is not a row.
pub fn rows(bars: &[impl AsRef<str>]) -> Vec<Row> {
    for bar in bars {
        let bar = bar.as_ref();
        let count = bar.split_whitespace().filter(|t| *t != "|").count();
        assert_eq!(count, BAR, "not a bar ({count} rows): {bar}");
    }
    let text: Vec<&str> = bars.iter().map(AsRef::as_ref).collect();
    line(&text.join(" "))
}

/// Rows from text of any length (a jingle's), with the drum letters of
/// [`Band::KIT`] turned into its hits.
///
/// # Panics
///
/// On a token that is not a row.
pub fn line(text: &str) -> Vec<Row> {
    let tokens: Vec<String> = text
        .split_whitespace()
        .map(
            |token| match Band::KIT.iter().position(|(letter, ..)| *letter == token) {
                Some(i) => format!("{}:{i}", Band::KIT[i].1),
                None => token.to_owned(),
            },
        )
        .collect();
    parse(&tokens.join(" "))
}

/// `bar`, `n` times.
pub fn n(n: usize, bar: &str) -> Vec<String> {
    vec![bar.to_owned(); n]
}

/// Bars one after another.
pub fn cat(parts: Vec<Vec<String>>) -> Vec<String> {
    parts.concat()
}

/// Bars from string slices.
pub fn bars(text: &[&str]) -> Vec<String> {
    text.iter().map(|&b| b.to_owned()).collect()
}

/// A bar of rests.
pub fn rest() -> String {
    n(BAR, "-").join(" ")
}

/// A bar moved `octaves` up (or down): every note's octave changed,
/// holds, stops and drum letters kept.
///
/// # Panics
///
/// On a note whose octave is not a number.
pub fn up(bar: &str, octaves: i32) -> String {
    bar.split_whitespace()
        .map(|token| {
            let (name, instrument) = match token.split_once(':') {
                Some((name, i)) => (name, format!(":{i}")),
                None => (token, String::new()),
            };
            let digits = name.find(|c: char| c.is_ascii_digit());
            match digits {
                Some(at) if name.starts_with(|c: char| c.is_ascii_uppercase()) => {
                    let octave: i32 = name[at..].parse().expect("an octave");
                    format!("{}{}{instrument}", &name[..at], octave + octaves)
                }
                _ => token.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `rows` played `by` rows later, wrapping round (the last `by` rows
/// open the loop, as an echo of the loop's end would): the classic echo
/// voice, the lead copied a few rows late on a quieter channel
/// ([`Band::echo`]). A held row that wraps to the start holds silence.
pub fn delayed(rows: &[Row], by: usize) -> Vec<Row> {
    if rows.is_empty() {
        return Vec::new();
    }
    let by = by % rows.len();
    let mut out = rows[rows.len() - by..].to_vec();
    out.extend_from_slice(&rows[..rows.len() - by]);
    out
}

// ---------------------------------------------------------------------
// The band.

/// One voice of a song: its instruments (`:n` in the text picks one),
/// its rows, its gain in the mix and its stem.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub instruments: Vec<Instrument>,
    pub rows: Vec<Row>,
    /// The voice's level, 0 to 1 (a song's gains sum to at most 1).
    pub gain: f32,
    /// The stem it renders into (0 unless the game turns layers on and
    /// off with `Music::want(song, level)`).
    pub stem: usize,
}

impl Part {
    /// A part on stem 0.
    pub fn new(instruments: &[Instrument], rows: Vec<Row>, gain: f32) -> Self {
        Self {
            instruments: instruments.to_vec(),
            rows,
            gain,
            stem: 0,
        }
    }

    /// The part with `extra` instruments after its own: a game's own
    /// sound on a kit voice, `:n` from the voice's count on.
    pub fn with(mut self, extra: &[Instrument]) -> Self {
        self.instruments.extend_from_slice(extra);
        self
    }

    /// The part on stem `stem` (a layer).
    pub fn on_stem(self, stem: usize) -> Self {
        Self { stem, ..self }
    }

    fn voice(self) -> Voice {
        Voice {
            instruments: self.instruments,
            rows: self.rows,
            gain: self.gain,
            stem: self.stem,
        }
    }
}

/// `N` volumes moving evenly from `from` to `to`, one per frame: an
/// envelope that fades (`fade(0.85, 0.0)`) or swells
/// (`static SWELL: [f32; 8] = fade(0.2, 0.8)`). `N` is at least 2.
pub const fn fade<const N: usize>(from: f32, to: f32) -> [f32; N] {
    let mut out = [0.0; N];
    let mut i = 0;
    while i < N {
        out[i] = from + (to - from) * i as f32 / (N - 1) as f32;
        i += 1;
    }
    out
}

static LEAD_ENV: [f32; 8] = [0.9, 0.86, 0.82, 0.79, 0.76, 0.74, 0.72, 0.7];
static PLUCK_ENV: [f32; 12] = [
    1.0, 0.8, 0.63, 0.49, 0.38, 0.29, 0.21, 0.15, 0.1, 0.06, 0.03, 0.0,
];
static LEAD_FADE_ENV: [f32; 40] = fade(0.85, 0.0);
static ECHO_ENV: [f32; 6] = [0.8, 0.76, 0.72, 0.68, 0.65, 0.62];
static CHORD_ENV: [f32; 6] = [0.75, 0.66, 0.58, 0.52, 0.48, 0.45];
static BASS_FADE_ENV: [f32; 30] = fade(1.0, 0.0);
static BASS_PULSE_ENV: [f32; 5] = [0.8, 0.76, 0.7, 0.65, 0.6];
static KICK_ENV: [f32; 9] = [1.0, 0.9, 0.75, 0.6, 0.45, 0.32, 0.2, 0.1, 0.0];
static SNARE_ENV: [f32; 8] = [1.0, 0.8, 0.6, 0.42, 0.28, 0.16, 0.08, 0.0];
static HAT_ENV: [f32; 4] = [0.6, 0.28, 0.08, 0.0];
static OPEN_ENV: [f32; 10] = fade(0.6, 0.0);
static CRASH_ENV: [f32; 36] = fade(0.9, 0.0);

const fn noise(envelope: &'static [f32]) -> Instrument {
    Instrument {
        envelope,
        ..Instrument::new(Wave::Noise)
    }
}

const SQ12: Wave = Wave::Square { duty: 0.125 };
const SQ25: Wave = Wave::Square { duty: 0.25 };
const SQ50: Wave = Wave::Square { duty: 0.5 };

/// The house band: four voices in the classic channel roles, each with
/// a few instruments, and gains that sum to [`PEAK`]. Build a song's
/// voices with [`Band::lead`], [`Band::echo`], [`Band::bass`] and
/// [`Band::drums`]; take the instruments for a [`Part`] of your own.
///
/// | Voice | `:0` | `:1` | `:2` | `:3` | `:4` |
/// | --- | --- | --- | --- | --- | --- |
/// | lead | `LEAD` | `PLUCK` | `LEAD_FADE` | | |
/// | echo | `ECHO` | `ECHO_PLUCK` | `ECHO_FADE` | `MINOR` | `MAJOR` |
/// | bass | `BASS` | `BASS_FADE` | `BASS_PULSE` | | |
/// | drums | `k` kick | `s` snare | `h` hat | `o` open hat | `c` crash |
///
/// The drums go on with the steam percussion ([`steam`]): `:5` `t`
/// tick (C8), `:6` `w` tock (F7), `:7` `x` hiss (C9), `:8` `p` chuff
/// (C9).
///
/// The echo's first three match the lead's, so [`delayed`] lead rows
/// play on it as they are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Band;

impl Band {
    /// The melody: a bright 25 % pulse that settles from its attack, with
    /// a light vibrato on long notes.
    pub const LEAD: Instrument = Instrument {
        envelope: &LEAD_ENV,
        vibrato: Vibrato {
            delay: 18,
            depth: 0.14,
            period: 9,
        },
        ..Instrument::new(SQ25)
    };
    /// A short, plucked lead note (staccato runs and arpeggios).
    pub const PLUCK: Instrument = Instrument {
        envelope: &PLUCK_ENV,
        ..Instrument::new(SQ25)
    };
    /// A lead note fading away over 40 frames (the end of a jingle or a
    /// phrase).
    pub const LEAD_FADE: Instrument = Instrument {
        envelope: &LEAD_FADE_ENV,
        vibrato: Vibrato {
            delay: 10,
            depth: 0.2,
            period: 10,
        },
        ..Instrument::new(SQ25)
    };
    /// The echo or counter line: a thin 12.5 % pulse, held.
    pub const ECHO: Instrument = Instrument {
        envelope: &ECHO_ENV,
        ..Instrument::new(SQ12)
    };
    /// A plucked echo note.
    pub const ECHO_PLUCK: Instrument = Instrument {
        envelope: &PLUCK_ENV,
        ..Instrument::new(SQ12)
    };
    /// An echo note fading away.
    pub const ECHO_FADE: Instrument = Instrument {
        envelope: &LEAD_FADE_ENV,
        ..Instrument::new(SQ12)
    };
    /// A minor chord as a one-frame arpeggio (root, +3, +7) on a hollow
    /// 50 % pulse: `A4:3` on the echo voice sounds A minor.
    pub const MINOR: Instrument = Instrument {
        envelope: &CHORD_ENV,
        arpeggio: &[0, 3, 7],
        ..Instrument::new(SQ50)
    };
    /// A major chord (root, +4, +7): `C5:4` on the echo voice sounds C
    /// major.
    pub const MAJOR: Instrument = Instrument {
        envelope: &CHORD_ENV,
        arpeggio: &[0, 4, 7],
        ..Instrument::new(SQ50)
    };
    /// The bass: the triangle, on or off like the chip's. Write it in
    /// octave 3 (C3 is 131 Hz) with octave 2 only for weight: a
    /// triangle has weak harmonics, and a phone plays nothing below
    /// about 120 Hz (`measure::sub_share`).
    pub const BASS: Instrument = Instrument::new(Wave::Triangle);
    /// A triangle note fading away over 30 frames.
    pub const BASS_FADE: Instrument = Instrument {
        envelope: &BASS_FADE_ENV,
        ..Instrument::new(Wave::Triangle)
    };
    /// A bass with more bite for a phone: a 25 % pulse rounded by a
    /// low-pass at 6 times its pitch.
    pub const BASS_PULSE: Instrument = Instrument {
        envelope: &BASS_PULSE_ENV,
        soft: 6.0,
        ..Instrument::new(SQ25)
    };
    /// The drum kit: (letter, note that pitches it, instrument). The kick
    /// is a 50 % pulse struck at E4 and falling an octave onto E3 (the
    /// click a phone hears, then a thump a phone still plays: a floor
    /// under 120 Hz is lost on its speaker); the rest are noise clocked high
    /// (hats) or lower (snare). After them come the steam percussion's
    /// four: the clock's tick and tock, a hiss and a chuff.
    pub const KIT: [(&'static str, &'static str, Instrument); 9] = [
        (
            "k",
            "E4",
            Instrument {
                slide: -4.0,
                slide_floor: Some(-12),
                soft: 4.0,
                envelope: &KICK_ENV,
                ..Instrument::new(SQ50)
            },
        ),
        ("s", "E7", noise(&SNARE_ENV)),
        ("h", "C9", noise(&HAT_ENV)),
        ("o", "C9", noise(&OPEN_ENV)),
        ("c", "G8", noise(&CRASH_ENV)),
        ("t", "C8", steam::TICK),
        ("w", "F7", steam::TOCK),
        ("x", "C9", steam::HISS),
        ("p", "C9", steam::CHUFF),
    ];

    /// The lead's instruments, `:0` to `:2`.
    pub const LEADS: [Instrument; 3] = [Self::LEAD, Self::PLUCK, Self::LEAD_FADE];
    /// The echo's instruments, `:0` to `:4`.
    pub const ECHOS: [Instrument; 5] = [
        Self::ECHO,
        Self::ECHO_PLUCK,
        Self::ECHO_FADE,
        Self::MINOR,
        Self::MAJOR,
    ];
    /// The bass's instruments, `:0` to `:2`.
    pub const BASSES: [Instrument; 3] = [Self::BASS, Self::BASS_FADE, Self::BASS_PULSE];

    /// The lead's gain.
    pub const LEAD_GAIN: f32 = 0.12;
    /// The echo's gain: half the lead's, so it sits behind it.
    pub const ECHO_GAIN: f32 = 0.06;
    /// The bass's gain.
    pub const BASS_GAIN: f32 = 0.1;
    /// The drums' gain.
    pub const KIT_GAIN: f32 = 0.07;

    /// The drum kit's instruments, in [`Band::KIT`] order.
    pub fn kit() -> Vec<Instrument> {
        Self::KIT.iter().map(|(.., i)| *i).collect()
    }

    /// The lead voice playing `rows`.
    pub fn lead(rows: Vec<Row>) -> Part {
        Part::new(&Self::LEADS, rows, Self::LEAD_GAIN)
    }

    /// The echo voice playing `rows` (a counter line, chords, or the
    /// lead [`delayed`]).
    pub fn echo(rows: Vec<Row>) -> Part {
        Part::new(&Self::ECHOS, rows, Self::ECHO_GAIN)
    }

    /// The bass voice playing `rows`.
    pub fn bass(rows: Vec<Row>) -> Part {
        Part::new(&Self::BASSES, rows, Self::BASS_GAIN)
    }

    /// The drum voice playing `rows` (written with the [`Band::KIT`]
    /// letters).
    pub fn drums(rows: Vec<Row>) -> Part {
        Part::new(&Self::kit(), rows, Self::KIT_GAIN)
    }
}

// ---------------------------------------------------------------------
// Songs.

fn song(frames_per_beat: u32, rows: usize, parts: Vec<Part>) -> Song {
    assert!(frames_per_beat > 0, "a tempo of 0 frames a beat");
    let total: f32 = parts.iter().map(|p| p.gain.abs()).sum();
    assert!(total <= 1.0 + 1e-6, "the part gains sum to {total}");
    Song {
        groove: vec![1],
        rows_per_beat: ROWS_PER_BEAT,
        rows,
        voices: parts.into_iter().map(Part::voice).collect(),
        seed: SEED,
    }
    .at_tempo(frames_per_beat)
}

/// A loop of `parts` at `frames_per_beat` (BPM is 3 600 over it: 24 is
/// 150 BPM, 30 is 120). Every part fills the same whole number of bars.
///
/// # Panics
///
/// With no parts, parts of different lengths or not whole bars, gains
/// summing over 1, or a tempo of 0.
pub fn loop_song(frames_per_beat: u32, parts: Vec<Part>) -> Song {
    let len = parts.first().map_or(0, |p| p.rows.len());
    assert!(len > 0, "a loop with no rows");
    for (i, part) in parts.iter().enumerate() {
        assert_eq!(part.rows.len(), len, "part {i} does not fill the loop");
    }
    assert!(
        len.is_multiple_of(BAR),
        "a loop of {len} rows is not whole bars"
    );
    song(frames_per_beat, len, parts)
}

/// A jingle of `parts` at `frames_per_beat`, played once: as long as
/// its longest part, then every voice stops and [`JINGLE_TAIL_SECONDS`]
/// of silence follow, so it ends quiet. A shorter part stops where its
/// rows end. End the last note with a fading instrument
/// ([`Band::LEAD_FADE`], [`Band::BASS_FADE`]) to let it ring out.
///
/// # Panics
///
/// With no parts or no rows, gains summing over 1, or a tempo of 0.
pub fn jingle(frames_per_beat: u32, mut parts: Vec<Part>) -> Song {
    let len = parts.iter().map(|p| p.rows.len()).max().unwrap_or(0);
    assert!(len > 0, "a jingle with no rows");
    let row_seconds = frames_per_beat as f32 / (ROWS_PER_BEAT * FRAME_RATE) as f32;
    // A stop row after the longest part, then the tail.
    let total = len + 1 + ((JINGLE_TAIL_SECONDS / row_seconds).ceil() as usize).max(1);
    for part in &mut parts {
        // Each part stops where its own rows end and holds silence.
        part.rows.push(Row::Off);
        part.rows.resize(total, Row::Hold);
    }
    song(frames_per_beat, total, parts)
}

/// Whether every voice of `song` is silent at its last row (stopped
/// after its last note).
fn ends_stopped(song: &Song) -> bool {
    song.voices.iter().all(|voice| {
        let last_on = voice.rows.iter().rposition(|r| matches!(r, Row::On { .. }));
        match last_on {
            None => true,
            Some(at) => voice.rows[at..].contains(&Row::Off),
        }
    })
}

/// A game's music before rendering: the title loop, the stage loop and
/// the tempo of its hurry, and the jingles by name. The sandbox side
/// (`sandbox_ui::music::cues::tracks`) renders the title and jingles at
/// start-up and the stage and hurry a slice a frame.
#[derive(Clone, Debug, PartialEq)]
pub struct CueSongs {
    /// The title screen's loop (8 bars, calm).
    pub title: Song,
    /// The play loop (16 bars), at [`STAGE_TEMPO`].
    pub stage: Song,
    /// The hurry's frames a beat: the stage, faster, at [`HURRY_TEMPO`].
    pub hurry_tempo: u32,
    /// The jingles: `start`, `clear`, `over`, `best` or the game's own
    /// names.
    pub jingles: Vec<(&'static str, Song)>,
}

impl CueSongs {
    /// The stage at the hurry tempo: the same rows, faster.
    pub fn hurry(&self) -> Song {
        self.stage.at_tempo(self.hurry_tempo)
    }

    /// The stage loop's tempo variants for one track: the stage at
    /// [`STAGE_TEMPO`] and the hurry at [`HURRY_TEMPO`], both the same
    /// bars, switched on a bar line.
    pub fn stage_tempos(&self) -> Vec<(u8, Song)> {
        vec![
            (STAGE_TEMPO, self.stage.clone()),
            (HURRY_TEMPO, self.hurry()),
        ]
    }

    /// The jingle called `name`.
    pub fn jingle(&self, name: &str) -> Option<&Song> {
        self.jingles
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, s)| s)
    }

    /// The samples the whole sheet holds once rendered (every song and
    /// the hurry, one buffer a stem): to hold against the music budget
    /// (`sandbox_ui::music::kit::MUSIC_BUDGET`, 2 Mi samples).
    pub fn samples(&self) -> usize {
        let held = |song: &Song| song.len() * song.stems();
        held(&self.title)
            + held(&self.stage)
            + held(&self.hurry())
            + self.jingles.iter().map(|(_, s)| held(s)).sum::<usize>()
    }
}

/// The cue sheet of a game: `title` and `stage` loops, the stage again
/// at `hurry_tempo` frames a beat (faster than the stage's), and the
/// named `jingles`.
///
/// # Panics
///
/// If the title or stage is not whole bars, the hurry is not faster
/// than the stage, two jingles share a name, or a jingle does not stop
/// at its end (a loop given as a jingle).
pub fn cue_sheet(
    title: Song,
    stage: Song,
    hurry_tempo: u32,
    jingles: Vec<(&'static str, Song)>,
) -> CueSongs {
    for (name, song) in [("title", &title), ("stage", &stage)] {
        assert!(
            !song.is_empty() && song.len().is_multiple_of(song.bar()),
            "the {name} is not whole bars"
        );
    }
    let stage_tempo = stage.frames_per_beat();
    assert!(
        hurry_tempo > 0 && hurry_tempo < stage_tempo,
        "the hurry ({hurry_tempo} frames a beat) is not faster than the stage ({stage_tempo})"
    );
    for (i, (name, song)) in jingles.iter().enumerate() {
        assert!(
            !jingles[..i].iter().any(|(other, _)| other == name),
            "two jingles called {name:?}"
        );
        assert!(ends_stopped(song), "the jingle {name:?} does not stop");
    }
    CueSongs {
        title,
        stage,
        hurry_tempo,
        jingles,
    }
}

pub mod demo;
pub mod steam;

#[cfg(test)]
mod tests;
