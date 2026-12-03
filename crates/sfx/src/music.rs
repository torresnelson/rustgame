//! Chip music: a [`Song`] is a few [`Voice`]s of rows on a tracker grid,
//! rendered once into mono samples at [`SAMPLE_RATE`] and looped by the
//! platform, so playback costs nothing and never drifts.
//!
//! Time is counted as the classic sound drivers did, in 60 Hz frames: a
//! row lasts `frames_per_row` frames, and arpeggios, vibrato, slides and
//! volume envelopes move once per frame. Row `k` starts at sample
//! `floor(k * SAMPLE_RATE * frames_per_row / 60)`, so a row of 5 frames
//! (1 837.5 samples) still gives every row boundary, and a loop of an
//! even number of such rows, an exact whole length.
//!
//! A voice keeps its oscillator running across rows: a held note never
//! restarts, and it fades (2 ms) only where it starts and ends, so held
//! notes have no dip and every voice starts and ends at zero, which keeps
//! loop seams click-free. Each voice belongs to a stem; [`render_stems`]
//! gives one buffer per stem so a player can turn layers on and off, and
//! [`render`] the sum. The voice gains sum to at most 1, so no mix of
//! stems can clip.

use crate::{Lfsr, SAMPLE_RATE, Wave};

/// The classic sound drivers' tick: music moves once per video frame.
pub const FRAME_RATE: u32 = 60;
/// Rows per bar, in beats (4/4 time).
pub const BEATS_PER_BAR: u32 = 4;
/// A note fades in and out over this long (only where it starts or
/// stops, never between held rows).
const FADE_SECONDS: f32 = 0.002;

/// One row of one voice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// Start a note: a MIDI number (60 is middle C) and the index of the
    /// voice's instrument that plays it.
    On { note: u8, instrument: u8 },
    /// Keep going: a sounding note holds, a silent voice stays silent.
    Hold,
    /// Stop the note (a rest until the next note).
    Off,
}

/// Vibrato: a sine wobble of the pitch that starts after a delay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vibrato {
    /// Frames from note on before it starts.
    pub delay: u32,
    /// Semitones up and down (0 for none).
    pub depth: f32,
    /// Frames per wobble.
    pub period: u32,
}

/// How a voice plays its notes, frame by frame from the note on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instrument {
    pub wave: Wave,
    /// Volume per frame, 0 to 1; the last value holds (empty: 1).
    pub envelope: &'static [f32],
    /// Semitones added per frame, cycled (empty: none): `[0, 3, 7]` is a
    /// minor chord, `[0, 4, 7]` a major one.
    pub arpeggio: &'static [i8],
    pub vibrato: Vibrato,
    /// Semitones per frame added from the note on (a falling kick drum
    /// is a fast negative slide).
    pub slide: f32,
}

impl Instrument {
    /// A plain instrument: `wave` at full volume, no effects.
    pub const fn new(wave: Wave) -> Self {
        Self {
            wave,
            envelope: &[],
            arpeggio: &[],
            vibrato: Vibrato {
                delay: 0,
                depth: 0.0,
                period: 1,
            },
            slide: 0.0,
        }
    }

    fn volume(&self, age: usize) -> f32 {
        match self.envelope {
            [] => 1.0,
            envelope => envelope[age.min(envelope.len() - 1)],
        }
    }

    /// The pitch offset in semitones `age` frames after the note on.
    fn offset(&self, age: usize) -> f32 {
        let mut offset = self.slide * age as f32;
        if !self.arpeggio.is_empty() {
            offset += f32::from(self.arpeggio[age % self.arpeggio.len()]);
        }
        let vibrato = self.vibrato;
        if vibrato.depth != 0.0 && age as u32 >= vibrato.delay {
            let turn = (age as u32 - vibrato.delay) as f32 / vibrato.period.max(1) as f32;
            offset += vibrato.depth * (turn * std::f32::consts::TAU).sin();
        }
        offset
    }
}

/// One channel of a song: its instruments, its rows, its gain in the mix
/// and the stem it is rendered into.
#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
    pub instruments: Vec<Instrument>,
    /// At most the song's rows; missing rows hold.
    pub rows: Vec<Row>,
    pub gain: f32,
    pub stem: usize,
}

/// A song on a tracker grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    /// Frames (1/60 s) per row: 8 is 112.5 BPM at 4 rows a beat, 6 is
    /// 150, 5 is 180.
    pub frames_per_row: u32,
    pub rows_per_beat: u32,
    /// The song's length in rows.
    pub rows: usize,
    pub voices: Vec<Voice>,
    /// Seeds the noise, so every render is the same.
    pub seed: u16,
}

impl Song {
    /// The sample where row `row` starts.
    pub fn row_start(&self, row: usize) -> usize {
        frame_start(row as u64 * u64::from(self.frames_per_row))
    }

    /// The length in samples.
    pub fn len(&self) -> usize {
        self.row_start(self.rows)
    }

    /// No rows.
    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    /// Samples per bar of four beats (rounded down when a bar is not a
    /// whole number of samples).
    pub fn bar(&self) -> usize {
        self.row_start((self.rows_per_beat * BEATS_PER_BAR) as usize)
    }

    /// Beats per minute.
    pub fn bpm(&self) -> f32 {
        (FRAME_RATE * 60) as f32 / (self.frames_per_row * self.rows_per_beat) as f32
    }

    /// The number of stems (the highest stem index plus one).
    pub fn stems(&self) -> usize {
        self.voices.iter().map(|v| v.stem + 1).max().unwrap_or(0)
    }
}

/// The sample where frame `frame` starts.
fn frame_start(frame: u64) -> usize {
    (frame * u64::from(SAMPLE_RATE) / u64::from(FRAME_RATE)) as usize
}

/// The frequency of MIDI note `note` (69 is A 440 Hz), fractions allowed.
pub fn midi_hz(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}

/// A square wave without a DC offset: high for `duty` of the cycle at 1,
/// low below zero so the mean is 0 (as a chip's output after its
/// coupling capacitor). Thin duties are quieter, as on the chips.
fn square(phase: f32, duty: f32) -> f32 {
    if phase < duty {
        1.0
    } else {
        -duty / (1.0 - duty)
    }
}

/// Renders one voice, adding it times its gain into `out`.
fn render_voice(song: &Song, voice: &Voice, out: &mut [f32]) {
    assert!(
        voice.rows.len() <= song.rows,
        "a voice has {} rows, the song {}",
        voice.rows.len(),
        song.rows
    );
    let fade = FADE_SECONDS * SAMPLE_RATE as f32;
    let frames_per_row = song.frames_per_row as usize;
    let mut noise = Lfsr((song.seed & 0x7FFF).max(1));
    let mut phase = 0.0f32;
    // (note, instrument, first sample, end sample, first frame)
    let mut sounding: Option<(u8, &Instrument, usize, usize, usize)> = None;
    for (row, &cell) in voice.rows.iter().enumerate() {
        match cell {
            Row::Hold => {}
            Row::Off => sounding = None,
            Row::On { note, instrument } => {
                let held = voice.rows[row + 1..]
                    .iter()
                    .take_while(|&&r| r == Row::Hold)
                    .count();
                let ends = if row + 1 + held == voice.rows.len() {
                    song.rows
                } else {
                    row + 1 + held
                };
                let instrument = voice
                    .instruments
                    .get(usize::from(instrument))
                    .unwrap_or_else(|| panic!("no instrument {instrument} in row {row}"));
                sounding = Some((
                    note,
                    instrument,
                    song.row_start(row),
                    song.row_start(ends),
                    row * frames_per_row,
                ));
            }
        }
        let Some((note, instrument, start, end, first_frame)) = sounding else {
            continue;
        };
        for frame in row * frames_per_row..(row + 1) * frames_per_row {
            let age = frame - first_frame;
            let hz = midi_hz(f32::from(note) + instrument.offset(age)).min(SAMPLE_RATE as f32);
            let step = hz / SAMPLE_RATE as f32;
            let (from, to) = (instrument.volume(age), instrument.volume(age + 1));
            let (s0, s1) = (frame_start(frame as u64), frame_start(frame as u64 + 1));
            let span = (s1 - s0) as f32;
            for (i, sample) in out.iter_mut().enumerate().take(s1).skip(s0) {
                phase += step;
                let mut wraps = 0;
                while phase >= 1.0 {
                    phase -= 1.0;
                    wraps += 1;
                }
                let wave = match instrument.wave {
                    Wave::Square { duty } => square(phase, duty),
                    Wave::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
                    Wave::Noise => {
                        for _ in 0..wraps {
                            noise.step();
                        }
                        noise.output()
                    }
                };
                let volume = from + (to - from) * (i - s0) as f32 / span;
                let edge = ((i - start) as f32).min((end - 1 - i) as f32);
                let envelope = (edge / fade).min(1.0);
                *sample += wave * volume * envelope * voice.gain;
            }
        }
    }
}

/// One buffer per stem, all [`Song::len`] long, each the sum of its
/// voices times their gains.
///
/// # Panics
///
/// If the voice gains sum to more than 1 (the mix could clip), a voice
/// is longer than the song or names a missing instrument.
pub fn render_stems(song: &Song) -> Vec<Vec<f32>> {
    let total: f32 = song.voices.iter().map(|v| v.gain.abs()).sum();
    assert!(total <= 1.0 + 1e-6, "the voice gains sum to {total}");
    let mut stems = vec![vec![0.0f32; song.len()]; song.stems()];
    for voice in &song.voices {
        render_voice(song, voice, &mut stems[voice.stem]);
    }
    stems
}

/// The whole song: every stem summed.
pub fn render(song: &Song) -> Vec<f32> {
    let mut stems = render_stems(song).into_iter();
    let mut mix = stems.next().unwrap_or_else(|| vec![0.0; song.len()]);
    for stem in stems {
        for (sum, sample) in mix.iter_mut().zip(stem) {
            *sum += sample;
        }
    }
    mix
}

/// Rows from text, one token per row, separated by spaces or new lines:
/// a note name with its octave (`E4`, `F#3`, `Bb5`; `C4` is MIDI 60)
/// optionally followed by `:n` for instrument `n`, `.` to hold, `-` to
/// stop. `|` (a bar line, for the reader) is skipped.
///
/// # Panics
///
/// On a token that is none of these.
pub fn parse(text: &str) -> Vec<Row> {
    text.split_whitespace()
        .filter(|token| *token != "|")
        .map(|token| match token {
            "." => Row::Hold,
            "-" => Row::Off,
            _ => parse_note(token).unwrap_or_else(|| panic!("not a row: {token:?}")),
        })
        .collect()
}

fn parse_note(token: &str) -> Option<Row> {
    let (name, instrument) = match token.split_once(':') {
        Some((name, instrument)) => (name, instrument.parse().ok()?),
        None => (token, 0),
    };
    let mut chars = name.chars();
    let letter = chars.next()?;
    let base: i32 = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    let (accidental, octave) = match rest.chars().next()? {
        '#' => (1, &rest[1..]),
        'b' => (-1, &rest[1..]),
        _ => (0, rest),
    };
    let octave: i32 = octave.parse().ok()?;
    let note = (octave + 1) * 12 + base + accidental;
    Some(Row::On {
        note: u8::try_from(note).ok().filter(|n| *n <= 127)?,
        instrument,
    })
}

#[cfg(test)]
mod tests;
