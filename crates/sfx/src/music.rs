//! Chip music: a [`Song`] is a few [`Voice`]s of rows on a tracker grid,
//! rendered once into mono samples at [`SAMPLE_RATE`] and looped by the
//! platform, so playback costs nothing and never drifts.
//!
//! Time is counted as the classic sound drivers did, in 60 Hz frames: a
//! row lasts a whole number of frames, taken in turn from the song's
//! [`Song::groove`] (`[6]` is 150 BPM at 4 rows a beat, `[5, 6]` 163.6),
//! and arpeggios, vibrato, slides and volume envelopes move once per
//! frame. A row that starts on frame `f` starts at sample
//! `floor(f * SAMPLE_RATE / 60)`, so a row of 5 frames (1 837.5 samples)
//! still gives every row boundary; a bar is 4 beats of an even number of
//! frames, exactly 1 470 samples per frame a beat, so bars and loops have
//! exact whole lengths. [`Song::at_tempo`] gives the same rows at another
//! tempo: held notes stretch, envelopes and effects (counted in frames)
//! do not.
//!
//! A voice keeps its oscillator running across rows: a held note never
//! restarts, and it fades (2 ms) only where it starts and ends, so held
//! notes have no dip and every voice starts and ends at zero, which keeps
//! loop seams click-free. Each voice belongs to a stem; [`render_stems`]
//! gives one buffer per stem so a player can turn layers on and off, and
//! [`render`] the sum. The voice gains sum to at most 1, so no mix of
//! stems can clip.
//!
//! For techno and the C64 sound, an instrument can also be a [`Wave::Saw`],
//! move its duty ([`Instrument::pwm`]), run through a resonant
//! [`Filter`] whose cutoff moves frame by frame, and glide from the note
//! before ([`Instrument::glide`]). A [`Mix`] adds what acts on a whole
//! voice: an [`Echo`] that wraps round the loop, the [`Pump`] that ducks
//! voices under the kick, and a filter sweep over the song;
//! [`render_mix`] renders through it, and a voice with nothing on the
//! desk renders bit for bit as [`render_stems`] does. The no-clip rule
//! holds: a filter's output stays under 1 and an echo counts its
//! [`Echo::headroom`] in the gain sum. A [`MixRender`] does the same
//! render in slices, bit for bit, for a game that renders its music a
//! little every frame instead of all at start-up.

use crate::{Lfsr, SAMPLE_RATE, Wave};

/// The classic sound drivers' tick: music moves once per video frame.
pub const FRAME_RATE: u32 = 60;
/// Rows per bar, in beats (4/4 time).
pub const BEATS_PER_BAR: u32 = 4;
/// The highest cutoff a [`Filter`] reaches, in Hz (0.45 times
/// [`SAMPLE_RATE`], under Nyquist): an envelope, key tracking and a
/// [`VoiceMix::sweep`] can multiply to any value, and the filter is
/// tuned at most here (and at least at 20 Hz).
pub const MAX_CUTOFF_HZ: f32 = 0.45 * SAMPLE_RATE as f32;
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
    /// The oscillator: a square's duty is its base, moved by `pwm`.
    pub wave: Wave,
    /// Volume per frame, 0 to 1; the last value holds (empty: 1).
    pub envelope: &'static [f32],
    /// Semitones added per frame, cycled (empty: none): `[0, 3, 7]` is a
    /// minor chord, `[0, 4, 7]` a major one.
    pub arpeggio: &'static [i8],
    /// Semitones added per frame from the note on, the last value held
    /// (empty: none), not cycled: a pitch envelope. `[-2.0, -1.0, 0.0]`
    /// is a brass player's scoop up from a tone below, `[12.0, 0.0]` a
    /// struck tine's first frame an octave up.
    pub bend: &'static [f32],
    pub vibrato: Vibrato,
    /// Semitones per frame added from the note on (a falling kick drum
    /// is a fast negative slide).
    pub slide: f32,
    /// Where the slide stops, in semitones from the note (`None`: it
    /// never stops). `slide: -2.0, slide_floor: Some(-24)` is a kick that
    /// falls two octaves in 12 frames and holds there as a drone.
    pub slide_floor: Option<i8>,
    /// A one-pole low-pass at `soft` times the note's pitch (0: off). On
    /// a square it gives a round, deep bass that keeps enough upper
    /// harmonics for small speakers: 4 is round, higher is brighter.
    pub soft: f32,
    /// Pulse-width modulation on a square: the duty wobbles by `depth`
    /// (in duty, 0.3 sweeps 0.5 between 0.2 and 0.8) every `period`
    /// frames, after `delay` frames. The duty stays within 0.05 to 0.95.
    /// The C64's moving, chorus-like pad.
    pub pwm: Vibrato,
    /// A resonant filter after `soft`, its cutoff moving frame by frame
    /// (`None`: no filter).
    pub filter: Option<Filter>,
    /// Frames to glide from the note before (0: none). A note on this
    /// instrument that follows a sounding note (no `Off` between) does not
    /// restart: its pitch slides from the old note to the new over
    /// `glide` frames, and its envelope and filter carry on, as a TB-303
    /// slide ties two notes.
    pub glide: u32,
    /// Takes out what sounds under the note: a one-pole high-pass at
    /// half its pitch, after the filter. A narrow pulse has no DC, but
    /// it is lopsided (a 25 % pulse peaks at 1 and dips to -1/3), so a
    /// [`Filter`]'s soft clip squeezes one side only and leaves an
    /// offset, -18 dB of the voice, that each note's envelope turns into
    /// a thump under 120 Hz that a phone cannot play and
    /// `measure::sub_share` counts. Centred, the offset is gone and the
    /// note's own pitch loses about 1 dB. For lead and chord voices, not
    /// a bass.
    pub centred: bool,
}

/// What a [`Filter`] lets through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pass {
    /// Below the cutoff: the acid line's and a bass's darkening.
    Low,
    /// Around the cutoff: a resonant whistle, noise as wind.
    Band,
    /// Above the cutoff: thins a sound out.
    High,
}

/// A resonant state-variable filter (the topology-preserving transform,
/// stable up to Nyquist), as the C64 SID's or a TB-303's. Its output goes
/// through a soft clip above half scale, so a ringing peak saturates (the
/// acid grit, and a harmonic edge small speakers hear) and never passes
/// 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Filter {
    /// Which side of the cutoff passes.
    pub pass: Pass,
    /// The cutoff in Hz, one value per frame from the note on, the last
    /// value held (empty: 1 000 Hz): a falling list is the acid "wow".
    /// Tracking and a sweep multiply it; the result is held within 20 Hz
    /// to [`MAX_CUTOFF_HZ`].
    pub cutoff: &'static [f32],
    /// Key tracking: 0 keeps the cutoff, 1 moves it with the pitch (an
    /// octave up doubles it), measured from middle C (MIDI 60).
    pub track: f32,
    /// 0 is flat (Q 0.5); towards 1 a peak at the cutoff rings (0.9 is Q
    /// 5). Held under 0.98.
    pub resonance: f32,
}

impl Filter {
    /// A low-pass at `cutoff` (Hz per frame), no tracking, no resonance.
    pub const fn low(cutoff: &'static [f32]) -> Self {
        Self {
            pass: Pass::Low,
            cutoff,
            track: 0.0,
            resonance: 0.0,
        }
    }

    fn cutoff(&self, age: usize) -> f32 {
        match self.cutoff {
            [] => 1_000.0,
            cutoff => cutoff[age.min(cutoff.len() - 1)],
        }
    }
}

/// The filter's state and coefficients for one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Svf {
    ic1: f32,
    ic2: f32,
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl Svf {
    /// Sets the coefficients for `hz` and `resonance` (Simper's TPT SVF).
    fn tune(&mut self, hz: f32, resonance: f32) {
        let hz = hz.clamp(20.0, MAX_CUTOFF_HZ);
        let g = (std::f32::consts::PI * hz / SAMPLE_RATE as f32).tan();
        self.k = 2.0 - 2.0 * resonance.clamp(0.0, 0.98);
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }

    fn run(&mut self, x: f32, pass: Pass) -> f32 {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        let y = match pass {
            Pass::Low => v2,
            Pass::Band => v1,
            Pass::High => x - self.k * v1 - v2,
        };
        soft_clip(y)
    }
}

/// Linear up to 0.5, then a smooth knee that approaches but never reaches
/// 1 (slope 1 at the knee, so quiet signals pass untouched).
fn soft_clip(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.5 {
        return x;
    }
    let u = 2.0 * (a - 0.5);
    (0.5 + 0.5 * u / (1.0 + u)).copysign(x)
}

impl Instrument {
    /// A plain instrument: `wave` at full volume, no effects.
    pub const fn new(wave: Wave) -> Self {
        Self {
            wave,
            envelope: &[],
            arpeggio: &[],
            bend: &[],
            vibrato: Vibrato {
                delay: 0,
                depth: 0.0,
                period: 1,
            },
            slide: 0.0,
            slide_floor: None,
            soft: 0.0,
            pwm: Vibrato {
                delay: 0,
                depth: 0.0,
                period: 1,
            },
            filter: None,
            glide: 0,
            centred: false,
        }
    }

    /// The duty of a square `age` frames after the note on.
    fn duty(&self, duty: f32, age: usize) -> f32 {
        let pwm = self.pwm;
        if pwm.depth == 0.0 || (age as u32) < pwm.delay {
            return duty;
        }
        let turn = (age as u32 - pwm.delay) as f32 / pwm.period.max(1) as f32;
        (duty + pwm.depth * (turn * std::f32::consts::TAU).sin()).clamp(0.05, 0.95)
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
        if let Some(floor) = self.slide_floor {
            let floor = f32::from(floor);
            offset = if self.slide < 0.0 {
                offset.max(floor)
            } else {
                offset.min(floor)
            };
        }
        if !self.arpeggio.is_empty() {
            offset += f32::from(self.arpeggio[age % self.arpeggio.len()]);
        }
        if let Some(last) = self.bend.len().checked_sub(1) {
            offset += self.bend[age.min(last)];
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
    /// The voice's level in the mix, 0 to 1 (the gains of a song sum to
    /// at most 1).
    pub gain: f32,
    /// The stem buffer the voice is rendered into (see [`render_stems`]).
    pub stem: usize,
}

/// A song on a tracker grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    /// Frames (1/60 s) per row, taken in turn from row 0: at 4 rows a
    /// beat `[8]` is 112.5 BPM, `[6]` 150, `[5, 6]` 163.6, `[5]` 180. Its
    /// length divides the rows of a bar, so every bar lasts the same.
    pub groove: Vec<u32>,
    /// Rows in a beat (4: a row is a 16th note).
    pub rows_per_beat: u32,
    /// The song's length in rows.
    pub rows: usize,
    pub voices: Vec<Voice>,
    /// Seeds the noise, so every render is the same.
    pub seed: u16,
}

impl Song {
    /// The same rows at `frames_per_beat` frames a beat (BPM is 3 600
    /// over it). A straight song spreads the frames evenly over the
    /// beat's rows: row `i` of a beat of `r` rows lasts
    /// `floor((i + 1) f / r) - floor(i f / r)` frames, so 22 frames over 4
    /// rows is `[5, 6, 5, 6]`. A swung song ([`Song::swung`], or any
    /// groove whose beats are not spread evenly) keeps its feel: every
    /// row boundary moves in proportion (rounded down), so the hurry of a
    /// swung loop still swings. Held notes stretch with the rows;
    /// envelopes and effects, counted in frames, do not.
    ///
    /// # Panics
    ///
    /// If the new tempo is too fast for the groove (a row of 0 frames).
    pub fn at_tempo(&self, frames_per_beat: u32) -> Song {
        let r = self.rows_per_beat;
        let straight =
            |f: u32| -> Vec<u32> { (0..r).map(|i| (i + 1) * f / r - i * f / r).collect() };
        // The groove over a whole number of beats.
        let rows = lcm(self.groove.len(), r as usize);
        let cycle: Vec<u32> = (0..rows)
            .map(|i| self.groove[i % self.groove.len()])
            .collect();
        let even = cycle
            .chunks(r as usize)
            .all(|beat| beat == straight(beat.iter().sum()).as_slice());
        let groove = if even {
            straight(frames_per_beat)
        } else {
            let old: u64 = cycle.iter().map(|&f| u64::from(f)).sum();
            let new = u64::from(frames_per_beat) * (rows as u64 / u64::from(r));
            let mut at = 0u64;
            let mut was = 0u64;
            cycle
                .iter()
                .map(|&f| {
                    at += u64::from(f);
                    let end = at * new / old;
                    let frames = (end - was) as u32;
                    was = end;
                    assert!(
                        frames > 0,
                        "{frames_per_beat} frames a beat is too fast for the groove {:?}",
                        self.groove
                    );
                    frames
                })
                .collect()
        };
        Song {
            groove,
            ..self.clone()
        }
    }

    /// The song swung at its tempo: each beat's first eighth (its first
    /// half of rows) lasts `swing` of the beat, the second the rest, each
    /// spread evenly over its rows. 0.5 is straight, 2/3 the triplet
    /// shuffle (30 frames a beat at 4 rows: `[10, 10, 5, 5]`), 0.6 a
    /// light lilt. [`Song::at_tempo`] keeps it, so a hurry still swings.
    ///
    /// # Panics
    ///
    /// If a beat has an odd number of rows, or `swing` leaves an eighth
    /// shorter than a frame a row.
    pub fn swung(self, swing: f32) -> Song {
        let r = self.rows_per_beat;
        assert!(r.is_multiple_of(2), "a beat of {r} rows has no eighths");
        let f = self.frames_per_beat();
        let half = r / 2;
        let long = (f as f32 * swing).round() as u32;
        assert!(
            long >= half && f - long.min(f) >= half,
            "a swing of {swing} at {f} frames a beat leaves an eighth too short"
        );
        let spread =
            |frames: u32| (0..half).map(move |i| (i + 1) * frames / half - i * frames / half);
        let groove = spread(long).chain(spread(f - long)).collect();
        Song { groove, ..self }
    }

    /// The song with every voice's gain times `level`: the way to set a
    /// song's loudness from its measured [`crate::peak`]. A render is
    /// linear in the gains (every effect and the filters' soft clip act
    /// before a voice's gain), so the rendered peak scales by `level`
    /// too (see [`crate::peak_level`]).
    pub fn scaled(mut self, level: f32) -> Song {
        for voice in &mut self.voices {
            voice.gain *= level;
        }
        self
    }

    /// The frame where row `row` starts.
    fn row_frame(&self, row: usize) -> u64 {
        let cycle: u64 = self.groove.iter().map(|&f| u64::from(f)).sum();
        let (laps, rest) = (row / self.groove.len(), row % self.groove.len());
        let part: u64 = self.groove[..rest].iter().map(|&f| u64::from(f)).sum();
        laps as u64 * cycle + part
    }

    /// The sample where row `row` starts.
    pub fn row_start(&self, row: usize) -> usize {
        frame_start(self.row_frame(row))
    }

    /// Frames (1/60 s) in a beat.
    pub fn frames_per_beat(&self) -> u32 {
        self.row_frame(self.rows_per_beat as usize) as u32
    }

    /// The length in samples.
    pub fn len(&self) -> usize {
        self.row_start(self.rows)
    }

    /// No rows.
    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    /// Samples per bar of four beats. When every beat has the same
    /// frames (any [`Song::at_tempo`]), a bar is an even number of frames,
    /// exactly 1 470 samples per frame a beat, and bar `k` starts at
    /// sample `k * bar`.
    pub fn bar(&self) -> usize {
        self.row_start(self.rows_per_bar())
    }

    fn rows_per_bar(&self) -> usize {
        (self.rows_per_beat * BEATS_PER_BAR) as usize
    }

    /// Beats per minute.
    pub fn bpm(&self) -> f32 {
        (FRAME_RATE * 60) as f32 / self.frames_per_beat() as f32
    }

    /// The number of stems (the highest stem index plus one).
    pub fn stems(&self) -> usize {
        self.voices.iter().map(|v| v.stem + 1).max().unwrap_or(0)
    }
}

/// The least common multiple of `a` and `b`.
fn lcm(a: usize, b: usize) -> usize {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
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

/// An echo on a voice: the voice again `beats` later at `mix` of its
/// level, each repeat `feedback` times the last. It wraps round the song,
/// as the song loops: the tail of the last bar sounds over the first, so
/// the loop seam and the first bar are already "warm".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Echo {
    /// The delay in beats: 0.75 is a dotted eighth, the techno echo.
    pub beats: f32,
    /// 0 to 0.9: how much of each repeat feeds the next.
    pub feedback: f32,
    /// The first repeat's level against the voice.
    pub mix: f32,
}

impl Echo {
    /// How much louder than the dry voice the voice with its echo can get:
    /// the dry peak plus every repeat at full peak.
    pub fn headroom(&self) -> f32 {
        1.0 + self.mix.abs() / (1.0 - self.feedback.abs())
    }
}

/// The techno "pump" (sidechain ducking): voices with a [`VoiceMix::pump`]
/// dip at every note on of `instrument` in `voice` (the kick) and swell
/// back over `frames`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pump {
    /// The key voice's index in [`Song::voices`].
    pub voice: usize,
    /// The key instrument's index in that voice (the kick).
    pub instrument: u8,
    /// Frames (1/60 s) from the dip back to full level.
    pub frames: u32,
}

/// One voice's place on the mixing desk.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoiceMix {
    /// The voice's echo (`None`: dry).
    pub echo: Option<Echo>,
    /// How far the voice dips at the pump's key, 0 (none) to 1 (silence).
    pub pump: f32,
    /// A sweep of the voice's filter cutoffs over the song: (row,
    /// multiplier) points, rows counted from the song's start in rising
    /// order, the multiplier moving geometrically frame by frame between
    /// them and held before the first and after the last (empty: 1).
    pub sweep: Vec<(usize, f32)>,
}

/// Effects on whole voices: [`render_mix`] renders a [`Song`] through
/// them. `Mix::default()` is the plain render.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mix {
    /// By voice index; missing voices are dry.
    pub voices: Vec<VoiceMix>,
    /// The kick that pumps the voices with a [`VoiceMix::pump`].
    pub pump: Option<Pump>,
}

/// A sounding note: where it and its chain of glides started and end.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sounding {
    note: u8,
    /// The index of its instrument in the voice.
    instrument: u8,
    /// The first and end samples of the chain (the fades).
    start: usize,
    end: usize,
    /// The frame where the chain started (the envelope's age).
    first_frame: usize,
    /// A glide: the note it comes from, the frame it starts, its frames.
    glide: Option<(f32, usize, u32)>,
}

/// The multiplier of a [`VoiceMix::sweep`] at `frame`, from its points
/// as (frame, multiplier).
fn sweep_at(points: &[(usize, f32)], frame: usize) -> f32 {
    let after = points.partition_point(|&(f, _)| f <= frame);
    match (after.checked_sub(1).map(|i| points[i]), points.get(after)) {
        (None, None) => 1.0,
        (None, Some(&(_, m))) | (Some((_, m)), None) => m,
        (Some((f0, m0)), Some(&(f1, m1))) => {
            let t = (frame - f0) as f32 / (f1 - f0) as f32;
            m0 * (m1 / m0).powf(t)
        }
    }
}

/// The instrument `instrument` of `voice`, met in row `row`.
fn instrument_of(voice: &Voice, row: usize, instrument: u8) -> &Instrument {
    voice
        .instruments
        .get(usize::from(instrument))
        .unwrap_or_else(|| panic!("no instrument {instrument} in row {row}"))
}

/// The row after the note struck in `row` and its holds, and after any
/// glides tied on.
fn chain_end(song: &Song, voice: &Voice, row: usize) -> usize {
    let mut next = row + 1;
    loop {
        next += voice.rows[next..]
            .iter()
            .take_while(|&&r| r == Row::Hold)
            .count();
        match voice.rows.get(next) {
            Some(&Row::On { instrument, .. })
                if instrument_of(voice, next, instrument).glide > 0 =>
            {
                next += 1;
            }
            _ => break,
        }
    }
    if next == voice.rows.len() {
        song.rows
    } else {
        next
    }
}

/// One voice's render in progress: its oscillator, filters and the note
/// sounding, and the next row to render.
#[derive(Clone, Debug, PartialEq)]
struct VoiceRender {
    row: usize,
    /// The frame where each row starts, and where the last one ends.
    row_frame: Vec<usize>,
    noise: Lfsr,
    phase: f32,
    /// The `soft` low-pass's output, restarted with every note.
    low: f32,
    /// The `centred` high-pass's memory, restarted with every note.
    centre: f32,
    svf: Svf,
    sounding: Option<Sounding>,
}

impl VoiceRender {
    fn new(song: &Song, voice: &Voice) -> Self {
        assert!(
            voice.rows.len() <= song.rows,
            "a voice has {} rows, the song {}",
            voice.rows.len(),
            song.rows
        );
        Self {
            row: 0,
            row_frame: (0..=voice.rows.len())
                .map(|row| song.row_frame(row) as usize)
                .collect(),
            noise: Lfsr((song.seed & 0x7FFF).max(1)),
            phase: 0.0,
            low: 0.0,
            centre: 0.0,
            svf: Svf::default(),
            sounding: None,
        }
    }

    fn finished(&self) -> bool {
        self.row + 1 >= self.row_frame.len()
    }

    /// Renders the next row, adding it times the voice's gain into `out`;
    /// `sweep` as (frame, multiplier) points scales the filter cutoffs.
    /// Returns the samples the row covers.
    fn next_row(
        &mut self,
        song: &Song,
        voice: &Voice,
        sweep: &[(usize, f32)],
        out: &mut [f32],
    ) -> usize {
        let fade = FADE_SECONDS * SAMPLE_RATE as f32;
        let row = self.row;
        self.row += 1;
        let (first, last) = (self.row_frame[row], self.row_frame[row + 1]);
        let covers = frame_start(last as u64) - frame_start(first as u64);
        match voice.rows[row] {
            Row::Hold => {}
            Row::Off => self.sounding = None,
            Row::On { note, instrument } => {
                let glides = instrument_of(voice, row, instrument).glide > 0;
                self.sounding = Some(match self.sounding {
                    Some(from) if glides => Sounding {
                        note,
                        instrument,
                        glide: Some((
                            f32::from(from.note),
                            first,
                            instrument_of(voice, row, instrument).glide,
                        )),
                        ..from
                    },
                    _ => {
                        self.low = 0.0;
                        self.centre = 0.0;
                        self.svf = Svf::default();
                        Sounding {
                            note,
                            instrument,
                            start: song.row_start(row),
                            end: song.row_start(chain_end(song, voice, row)),
                            first_frame: first,
                            glide: None,
                        }
                    }
                });
            }
        }
        let Some(Sounding {
            note,
            instrument,
            start,
            end,
            first_frame,
            glide,
        }) = self.sounding
        else {
            return covers;
        };
        let instrument = &voice.instruments[usize::from(instrument)];
        // The state in locals for the loop (kept in registers), stored
        // back after the row.
        let (mut phase, mut low, mut svf, mut noise) = (self.phase, self.low, self.svf, self.noise);
        let mut centre = self.centre;
        for frame in first..last {
            let age = frame - first_frame;
            let mut pitch = f32::from(note) + instrument.offset(age);
            if let Some((from, at, frames)) = glide {
                let left = 1.0 - (frame - at) as f32 / frames as f32;
                if left > 0.0 {
                    pitch += (from - f32::from(note)) * left;
                }
            }
            let hz = midi_hz(pitch).min(SAMPLE_RATE as f32);
            let step = hz / SAMPLE_RATE as f32;
            // One-pole low-pass coefficient at `soft` times the pitch.
            let smooth = if instrument.soft > 0.0 {
                1.0 - (-std::f32::consts::TAU * instrument.soft * step).exp()
            } else {
                0.0
            };
            // One-pole low-pass coefficient at half the pitch, whose
            // output `centred` takes away.
            let below = if instrument.centred {
                1.0 - (-std::f32::consts::PI * step).exp()
            } else {
                0.0
            };
            let duty = match instrument.wave {
                Wave::Square { duty } => instrument.duty(duty, age),
                _ => 0.5,
            };
            if let Some(filter) = instrument.filter {
                let tracked = (filter.track * (pitch - 60.0) / 12.0).exp2();
                let hz = filter.cutoff(age) * tracked * sweep_at(sweep, frame);
                svf.tune(hz, filter.resonance);
            }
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
                let mut wave = match instrument.wave {
                    Wave::Square { .. } => square(phase, duty),
                    Wave::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
                    Wave::Saw => 2.0 * phase - 1.0,
                    Wave::Noise => {
                        for _ in 0..wraps {
                            noise.step();
                        }
                        noise.output()
                    }
                };
                if instrument.soft > 0.0 {
                    low += smooth * (wave - low);
                    wave = low;
                }
                if let Some(filter) = instrument.filter {
                    wave = svf.run(wave, filter.pass);
                }
                if instrument.centred {
                    centre += below * (wave - centre);
                    wave -= centre;
                }
                let volume = from + (to - from) * (i - s0) as f32 / span;
                let edge = ((i - start) as f32).min((end - 1 - i) as f32);
                let envelope = (edge / fade).min(1.0);
                *sample += wave * volume * envelope * voice.gain;
            }
        }
        (self.phase, self.low, self.svf, self.noise) = (phase, low, svf, noise);
        self.centre = centre;
        covers
    }
}

/// Adds the wrapped echo of `dry` (a whole loop) to it, at once (the
/// tests' reference; a render does the same in spans).
#[cfg(test)]
fn echo(dry: &mut [f32], delay: usize, echo: Echo) {
    let n = dry.len();
    assert!(
        delay > 0 && delay < n,
        "an echo of {delay} samples in a song of {n}"
    );
    // wet[i] = dry[i - delay] + feedback * wet[i - delay], round the loop.
    // Enough laps that what is left from before the first is under 1e-7
    // (feedback^(laps n / delay)): two for any real loop.
    let mut wet = vec![0.0f32; n];
    for _ in 0..echo_laps(n, delay, echo) {
        echo_span(dry, &mut wet, delay, echo.feedback, 0..n);
    }
    for (d, w) in dry.iter_mut().zip(wet) {
        *d += echo.mix * w;
    }
}

/// The laps of the loop an echo runs: enough that what is left from
/// before the first is under 1e-7 (feedback^(laps n / delay)), two for
/// any real loop.
fn echo_laps(n: usize, delay: usize, echo: Echo) -> usize {
    let repeats = (1e-7f32.ln() / echo.feedback.abs().max(1e-3).ln()).ceil();
    2.max((repeats * delay as f32 / n as f32).ceil() as usize + 1)
}

/// One lap of the echo's feedback over the samples `span`.
fn echo_span(
    dry: &[f32],
    wet: &mut [f32],
    delay: usize,
    feedback: f32,
    span: std::ops::Range<usize>,
) {
    let n = dry.len();
    // Before `delay` the source wraps to the end of the loop; in order,
    // as each sample reads one written `delay` before it.
    let split = span.end.min(delay).max(span.start);
    for i in span.start..split {
        wet[i] = dry[i + n - delay] + feedback * wet[i + n - delay];
    }
    for i in split..span.end {
        wet[i] = dry[i - delay] + feedback * wet[i - delay];
    }
}

/// Multiplies the samples of frames `frames` by the pump's `gains`, each
/// moving linearly to the next over its frame.
fn pump_span(samples: &mut [f32], gains: &[f32], frames: std::ops::Range<usize>) {
    for frame in frames {
        let (g0, g1) = (gains[frame], gains[frame + 1]);
        let (s0, s1) = (frame_start(frame as u64), frame_start(frame as u64 + 1));
        let span = (s1 - s0) as f32;
        for (i, sample) in samples.iter_mut().enumerate().take(s1).skip(s0) {
            *sample *= g0 + (g1 - g0) * (i - s0) as f32 / span;
        }
    }
}

/// The pump's gain per frame over the song (wrapping round the loop),
/// 1 between kicks.
fn pump_gains(song: &Song, pump: Pump, depth: f32) -> Vec<f32> {
    let frames = song.row_frame(song.rows) as usize;
    let mut gains = vec![1.0f32; frames + 1];
    let key = &song.voices[pump.voice];
    for (row, &cell) in key.rows.iter().enumerate() {
        if !matches!(cell, Row::On { instrument, .. } if instrument == pump.instrument) {
            continue;
        }
        let at = song.row_frame(row) as usize;
        for age in 0..pump.frames as usize {
            let t = 1.0 - age as f32 / pump.frames as f32;
            let gain = 1.0 - depth * t * t;
            let g = &mut gains[(at + age) % frames];
            *g = g.min(gain);
        }
    }
    gains[frames] = gains[0];
    gains
}

/// One buffer per stem, all [`Song::len`] long, each the sum of its
/// voices times their gains.
///
/// # Panics
///
/// If the voice gains sum to more than 1 (the mix could clip), a voice
/// is longer than the song or names a missing instrument.
pub fn render_stems(song: &Song) -> Vec<Vec<f32>> {
    render_mix(song, &Mix::default())
}

/// [`render_stems`] through `mix`: echoes, the pump and filter sweeps.
/// A voice with nothing on the desk renders exactly as [`render_stems`]
/// renders it. The same as a [`MixRender`] worked to its end.
///
/// # Panics
///
/// As [`render_stems`], counting each voice's gain times its echo's
/// [`Echo::headroom`]; or if an echo is not shorter than the song or its
/// feedback not under 0.95, the pump's voice is missing, or a sweep is
/// not in row order or not positive.
pub fn render_mix(song: &Song, mix: &Mix) -> Vec<Vec<f32>> {
    let mut render = MixRender::new(song.clone(), mix.clone());
    render.work(usize::MAX);
    render.finish()
}

/// Checks `song` and `mix` as [`render_mix`] does, without rendering or
/// allocating anything: for a game that keeps the song to render later
/// and wants a bad one to fail at start-up.
///
/// # Panics
///
/// As [`render_mix`].
pub fn check(song: &Song, mix: &Mix) {
    checked_work(song, mix);
}

/// [`check`], and the samples of work a [`MixRender`] of `song` through
/// `mix` does.
fn checked_work(song: &Song, mix: &Mix) -> usize {
    let fits = !song.groove.is_empty()
        && song.groove.iter().all(|&f| f > 0)
        && song.rows_per_bar().is_multiple_of(song.groove.len());
    assert!(fits, "the groove {:?} does not fit a bar", song.groove);
    let dry = VoiceMix::default();
    let desk = |v: usize| mix.voices.get(v).unwrap_or(&dry);
    let total: f32 = song
        .voices
        .iter()
        .enumerate()
        .map(|(v, voice)| voice.gain.abs() * desk(v).echo.map_or(1.0, |e| e.headroom()))
        .sum();
    assert!(total <= 1.0 + 1e-6, "the voice gains sum to {total}");
    if let Some(pump) = mix.pump {
        assert!(
            pump.voice < song.voices.len(),
            "no pump voice {}",
            pump.voice
        );
    }
    let n = song.len();
    let mut left = 0;
    for (v, voice) in song.voices.iter().enumerate() {
        assert!(
            voice.rows.len() <= song.rows,
            "a voice has {} rows, the song {}",
            voice.rows.len(),
            song.rows
        );
        left += song.row_start(voice.rows.len());
        let desk = desk(v);
        if *desk == dry {
            continue;
        }
        for &(_, m) in &desk.sweep {
            assert!(m > 0.0, "a sweep multiplier of {m}");
        }
        assert!(
            desk.sweep.windows(2).all(|w| w[0].0 < w[1].0),
            "a sweep out of row order"
        );
        if let Some(e) = desk.echo {
            assert!(
                (0.0..0.95).contains(&e.feedback.abs()),
                "echo feedback {}",
                e.feedback
            );
            let delay = echo_delay(song, e);
            assert!(
                delay > 0 && delay < n,
                "an echo of {delay} samples in a song of {n}"
            );
            left += echo_laps(n, delay, e) * n + n;
        }
        if mix.pump.is_some() && desk.pump > 0.0 {
            left += n;
        }
        left += n;
    }
    left
}

/// What a [`MixRender`] does next for its voice.
#[derive(Clone, Debug, PartialEq)]
enum Stage {
    /// Start the voice: check its desk, set up its render.
    Start,
    /// Render its rows, into its stem (a dry voice) or its own buffer,
    /// its sweep as (frame, multiplier) points.
    Rows(Box<VoiceRender>, Vec<(usize, f32)>),
    /// The echo's feedback, `at` samples into its laps of the loop.
    Echo {
        wet: Vec<f32>,
        delay: usize,
        echo: Echo,
        laps: usize,
        at: usize,
    },
    /// The echo added to the voice, up to sample `at`.
    Wet { wet: Vec<f32>, mix: f32, at: usize },
    /// The pump's gains applied up to frame `at`.
    Pump { gains: Vec<f32>, at: usize },
    /// The voice added into its stem up to sample `at`.
    Add { at: usize },
}

/// A [`render_mix`] that can stop and go on, so a game can render its
/// music a slice a frame instead of all at once: [`MixRender::work`]
/// does about as many samples of work as asked, and once it is
/// [`MixRender::done`], [`MixRender::finish`] gives the stems, bit for
/// bit what [`render_mix`] gives, whatever the slices were.
///
/// The work is a voice's rows (row by row, every voice's oscillator,
/// envelope, glide, filter and noise state kept between slices), then
/// for a voice on the desk its echo's laps of the loop (the wrap across
/// the seam included), the echo mixed in, the pump and the add into its
/// stem, each counted in samples and sliced anywhere. A slice stops at
/// the first row end at or past its budget, so it renders at most one
/// row (under 3 000 samples at 120 BPM) more than asked.
#[derive(Clone, Debug, PartialEq)]
pub struct MixRender {
    song: Song,
    mix: Mix,
    stems: Vec<Vec<f32>>,
    /// The voice being rendered (all of them: done).
    voice: usize,
    pass: Stage,
    /// The voice's own buffer, when it has a desk.
    own: Vec<f32>,
    left: usize,
}

impl MixRender {
    /// Checks `song` and `mix` (as [`render_mix`] does, so a bad song
    /// panics here, before any work) and sets up the render.
    ///
    /// # Panics
    ///
    /// As [`render_mix`].
    pub fn new(song: Song, mix: Mix) -> Self {
        let left = checked_work(&song, &mix);
        let n = song.len();
        Self {
            stems: vec![vec![0.0f32; n]; song.stems()],
            song,
            mix,
            voice: 0,
            pass: Stage::Start,
            own: Vec::new(),
            left,
        }
    }

    /// Does about `samples` samples of work (a voice's rows a whole row
    /// at a time, so a little more; at least one row or one sample);
    /// true once the render is done.
    pub fn work(&mut self, samples: usize) -> bool {
        let mut budget = samples.max(1);
        while budget > 0 && !self.done() {
            let used = self.advance(budget);
            self.left -= used;
            budget = budget.saturating_sub(used);
        }
        self.done()
    }

    /// Every voice rendered.
    pub fn done(&self) -> bool {
        self.voice >= self.song.voices.len()
    }

    /// Work left, in samples: for progress and budgeting.
    pub fn left(&self) -> usize {
        self.left
    }

    /// Samples of working buffers it holds now on top of its stems: a
    /// voice on the desk's own buffer, its echo's and its pump's gains
    /// (at most about two song lengths, none between voices).
    pub fn scratch(&self) -> usize {
        let pass = match &self.pass {
            Stage::Echo { wet, .. } | Stage::Wet { wet, .. } => wet.len(),
            Stage::Pump { gains, .. } => gains.len(),
            _ => 0,
        };
        self.own.len() + pass
    }

    /// The stems, exactly as [`render_mix`] gives them (the work left, if
    /// any, is done first).
    pub fn finish(mut self) -> Vec<Vec<f32>> {
        self.work(usize::MAX);
        self.stems
    }

    /// One step of the current pass, at most about `budget` samples;
    /// returns the samples done (0 when moving to the next pass).
    fn advance(&mut self, budget: usize) -> usize {
        let Self {
            song,
            mix,
            stems,
            voice: v,
            pass,
            own,
            ..
        } = self;
        let n = song.len();
        let voice = &song.voices[*v];
        let dry = VoiceMix::default();
        let desk = mix.voices.get(*v).unwrap_or(&dry);
        let plain = *desk == dry;
        let mut used = 0;
        let next = match pass {
            Stage::Start => {
                let sweep = desk
                    .sweep
                    .iter()
                    .map(|&(row, m)| (song.row_frame(row) as usize, m))
                    .collect();
                if !plain {
                    *own = vec![0.0f32; n];
                }
                Stage::Rows(Box::new(VoiceRender::new(song, voice)), sweep)
            }
            Stage::Rows(render, sweep) => {
                let out = if plain { &mut stems[voice.stem] } else { own };
                while used < budget && !render.finished() {
                    used += render.next_row(song, voice, sweep, out);
                }
                if !render.finished() {
                    return used;
                }
                if plain {
                    // Already in its stem.
                    *v += 1;
                    Stage::Start
                } else {
                    after_rows(song, mix.pump, desk)
                }
            }
            Stage::Echo {
                wet,
                delay,
                echo,
                laps,
                at,
            } => {
                let end = (*laps * n).min(at.saturating_add(budget));
                while *at < end {
                    let i = *at % n;
                    let to = n.min(i + (end - *at));
                    echo_span(own, wet, *delay, echo.feedback, i..to);
                    used += to - i;
                    *at += to - i;
                }
                if *at < *laps * n {
                    return used;
                }
                Stage::Wet {
                    wet: std::mem::take(wet),
                    mix: echo.mix,
                    at: 0,
                }
            }
            Stage::Wet { wet, mix: m, at } => {
                let end = n.min(at.saturating_add(budget));
                for (d, w) in own[*at..end].iter_mut().zip(&wet[*at..end]) {
                    *d += *m * w;
                }
                used = end - *at;
                *at = end;
                if *at < n {
                    return used;
                }
                after_echo(song, mix.pump, desk)
            }
            Stage::Pump { gains, at } => {
                let frames = gains.len() - 1;
                let mut end = *at;
                while end < frames && used < budget {
                    used += frame_start(end as u64 + 1) - frame_start(end as u64);
                    end += 1;
                }
                pump_span(own, gains, *at..end);
                *at = end;
                if *at < frames {
                    return used;
                }
                // The last frame ends at the song's end.
                Stage::Add { at: 0 }
            }
            Stage::Add { at } => {
                let end = n.min(at.saturating_add(budget));
                for (sum, sample) in stems[voice.stem][*at..end].iter_mut().zip(&own[*at..end]) {
                    *sum += sample;
                }
                used = end - *at;
                *at = end;
                if *at < n {
                    return used;
                }
                *own = Vec::new();
                *v += 1;
                Stage::Start
            }
        };
        *pass = next;
        used
    }
}

/// What follows the rows of a voice on the desk: its echo, else what
/// follows that.
fn after_rows(song: &Song, pump: Option<Pump>, desk: &VoiceMix) -> Stage {
    match desk.echo {
        Some(e) => {
            let n = song.len();
            let delay = echo_delay(song, e);
            Stage::Echo {
                wet: vec![0.0f32; n],
                delay,
                echo: e,
                laps: echo_laps(n, delay, e),
                at: 0,
            }
        }
        None => after_echo(song, pump, desk),
    }
}

/// What follows a voice's echo: its pump or its add.
fn after_echo(song: &Song, pump: Option<Pump>, desk: &VoiceMix) -> Stage {
    match pump {
        Some(pump) if desk.pump > 0.0 => Stage::Pump {
            gains: pump_gains(song, pump, desk.pump.min(1.0)),
            at: 0,
        },
        _ => Stage::Add { at: 0 },
    }
}

/// An echo's delay in samples in `song`.
fn echo_delay(song: &Song, e: Echo) -> usize {
    let frames = e.beats * song.frames_per_beat() as f32;
    (frames * SAMPLE_RATE as f32 / FRAME_RATE as f32).round() as usize
}

/// The whole song: every stem summed.
pub fn render(song: &Song) -> Vec<f32> {
    sum_stems(render_stems(song), song.len())
}

/// The whole song through `mix`: every stem of [`render_mix`] summed.
pub fn render_mixed(song: &Song, mix: &Mix) -> Vec<f32> {
    sum_stems(render_mix(song, mix), song.len())
}

fn sum_stems(stems: Vec<Vec<f32>>, len: usize) -> Vec<f32> {
    let mut stems = stems.into_iter();
    let mut mix = stems.next().unwrap_or_else(|| vec![0.0; len]);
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

pub mod compose;

#[cfg(test)]
mod tests;
