//! 8-bit sound effects synthesised in code, so the games ship no audio
//! files. A sound is a list of [`Note`]s played one after another, each a
//! square, triangle, saw or noise wave sweeping between two pitches and two
//! volumes, as on the NES. [`render`] turns them into mono samples and
//! [`wav_bytes`] into a WAV file. [`music`] renders songs: several voices
//! on a tracker grid, mixed into stems. [`fx`] holds helpers for building
//! effects in the house style and [`measure`] the checks on them.

pub mod fx;
pub mod measure;
pub mod music;

/// Samples per second of every rendered sound.
pub const SAMPLE_RATE: u32 = 22_050;
/// Every note fades in and out over this long, so it starts and stops
/// without a click.
const FADE_SECONDS: f32 = 0.004;

/// An oscillator's shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wave {
    /// High for `duty` of each cycle (0.125, 0.25 or 0.5 on the NES).
    Square { duty: f32 },
    /// The NES triangle: soft and round, a bass or a chime.
    Triangle,
    /// NES-style pseudo-random noise, clocked at the note's pitch.
    Noise,
    /// A rising ramp (the C64 SID's saw): every harmonic, the bright,
    /// buzzy base of acid bass lines and leads.
    Saw,
}

/// One sound of an effect: a wave sweeping in pitch and volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// The oscillator.
    pub wave: Wave,
    /// Pitch at the start and the end, in Hz (swept smoothly).
    pub hz: (f32, f32),
    /// How long the note lasts.
    pub seconds: f32,
    /// Volume at the start and the end, 0 to 1.
    pub volume: (f32, f32),
}

impl Note {
    /// A note of `wave` from `hz.0` to `hz.1` over `seconds`, its volume
    /// moving from `volume.0` to `volume.1`.
    pub const fn new(wave: Wave, hz: (f32, f32), seconds: f32, volume: (f32, f32)) -> Self {
        Self {
            wave,
            hz,
            seconds,
            volume,
        }
    }

    /// Silence for `seconds`.
    pub const fn rest(seconds: f32) -> Self {
        Self::new(Wave::Triangle, (1.0, 1.0), seconds, (0.0, 0.0))
    }

    fn samples(&self) -> usize {
        (self.seconds * SAMPLE_RATE as f32).round() as usize
    }
}

/// The NES noise channel's 15-bit shift register.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lfsr(u16);

impl Lfsr {
    fn step(&mut self) {
        let feedback = (self.0 ^ (self.0 >> 1)) & 1;
        self.0 = (self.0 >> 1) | (feedback << 14);
    }

    fn output(&self) -> f32 {
        if self.0 & 1 == 0 { 1.0 } else { -1.0 }
    }
}

/// The notes one after another, as samples from -1 to 1.
pub fn render(notes: &[Note]) -> Vec<f32> {
    let mut samples = Vec::with_capacity(notes.iter().map(Note::samples).sum());
    // A mixed seed: from 1 (the NES power-on value) the register is mostly
    // zeros for a few hundred steps, so the output leans one way: a thump.
    let mut noise = Lfsr(0x5B59);
    let fade = FADE_SECONDS * SAMPLE_RATE as f32;
    for note in notes {
        let count = note.samples();
        let mut phase = 0.0f32;
        for i in 0..count {
            let t = i as f32 / count.max(1) as f32;
            // Exponential sweep: equal steps in musical pitch.
            let hz = note.hz.0 * (note.hz.1 / note.hz.0).powf(t);
            phase += hz / SAMPLE_RATE as f32;
            let wrapped = phase >= 1.0;
            phase = phase.fract();
            let wave = match note.wave {
                Wave::Square { duty } => {
                    if phase < duty {
                        1.0
                    } else {
                        -1.0
                    }
                }
                Wave::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
                Wave::Saw => 2.0 * phase - 1.0,
                Wave::Noise => {
                    if wrapped {
                        noise.step();
                    }
                    noise.output()
                }
            };
            let volume = note.volume.0 + (note.volume.1 - note.volume.0) * t;
            let edge = (i as f32).min((count - 1 - i) as f32);
            let envelope = (edge / fade).min(1.0);
            samples.push((wave * volume * envelope).clamp(-1.0, 1.0));
        }
    }
    samples
}

/// `samples` as a 16-bit mono WAV file at [`SAMPLE_RATE`].
pub fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // bytes per second
    bytes.extend_from_slice(&2u16.to_le_bytes()); // bytes per frame
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for &sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

/// The root mean square of `samples`: the average loudness (0 for none).
pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    (sum / samples.len() as f64).sqrt() as f32
}

/// The root mean square of what is above `hz` in `samples`, through a
/// 24 dB per octave Butterworth high-pass (two biquads): how loud a sound
/// is on a speaker that plays nothing below `hz`. `band_rms(x, 300.0)`
/// stands for a phone speaker; `sqrt(rms^2 - band_rms(x, 120.0)^2)` is
/// the energy below 120 Hz, the deep part.
pub fn band_rms(samples: &[f32], hz: f32) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    // The two sections of a 4th-order Butterworth: Q = 1 / (2 cos(k pi / 8))
    // for k = 1 and 3 (RBJ cookbook high-pass coefficients).
    let w0 = std::f64::consts::TAU * f64::from(hz) / f64::from(SAMPLE_RATE);
    let mut sections = [1.0f64, 3.0].map(|k| {
        let q = 1.0 / (2.0 * (k * std::f64::consts::PI / 8.0).cos());
        let alpha = w0.sin() / (2.0 * q);
        let cos = w0.cos();
        let a0 = 1.0 + alpha;
        let b = [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0].map(|b| b / a0);
        let a = [-2.0 * cos / a0, (1.0 - alpha) / a0];
        // (coefficients, the last two inputs, the last two outputs)
        (b, a, [0.0f64; 2], [0.0f64; 2])
    });
    let mut sum = 0.0f64;
    for &sample in samples {
        let mut x = f64::from(sample);
        for (b, a, xs, ys) in &mut sections {
            let y = b[0] * x + b[1] * xs[0] + b[2] * xs[1] - a[0] * ys[0] - a[1] * ys[1];
            *xs = [x, xs[0]];
            *ys = [y, ys[0]];
            x = y;
        }
        sum += x * x;
    }
    (sum / samples.len() as f64).sqrt() as f32
}

/// The loudness range of `samples` in dB: the loudest 400 ms window's RMS
/// over the quietest's (windows every 100 ms, a silent one counted as
/// -100 dBFS). A loop with space and no holes stays under about 12 dB.
/// 0 when `samples` are shorter than one window.
pub fn loudness_range(samples: &[f32]) -> f32 {
    let window = (0.4 * SAMPLE_RATE as f32) as usize;
    let hop = (0.1 * SAMPLE_RATE as f32) as usize;
    let mut levels = (0..)
        .map(|i| i * hop)
        .take_while(|start| start + window <= samples.len())
        .map(|start| rms(&samples[start..start + window]).max(1e-5));
    let Some(first) = levels.next() else {
        return 0.0;
    };
    let (low, high) = levels.fold((first, first), |(low, high), level| {
        (low.min(level), high.max(level))
    });
    db(high / low)
}

/// The largest absolute sample: how close `samples` come to clipping.
pub fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |m, s| m.max(s.abs()))
}

/// The level to scale `samples` by (as [`music::Song::scaled`] scales a
/// song's gains) so that their [`peak`] lands on `target`: the headroom
/// rule by measurement, for mixes whose echoes and resonance make the
/// sum of gains a loose bound. 1 for silence.
pub fn peak_level(samples: &[f32], target: f32) -> f32 {
    match peak(samples) {
        0.0 => 1.0,
        top => target / top,
    }
}

/// Zero crossings per second at [`SAMPLE_RATE`]: a rough measure of
/// brightness (a pure tone crosses twice per cycle; noise and high notes
/// cross more). Exact zeros (silence) are skipped, so rests and fades do
/// not count as crossings, though they count in the length.
pub fn crossings_per_second(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut crossings = 0usize;
    let mut last = 0.0f32;
    for &sample in samples {
        if sample == 0.0 {
            continue;
        }
        if last != 0.0 && (sample > 0.0) != (last > 0.0) {
            crossings += 1;
        }
        last = sample;
    }
    crossings as f32 * SAMPLE_RATE as f32 / samples.len() as f32
}

/// An amplitude ratio in decibels: `db(2.0)` is about +6, `db(0.5)` about
/// -6 (minus infinity for 0).
pub fn db(ratio: f32) -> f32 {
    20.0 * ratio.log10()
}

#[cfg(test)]
mod tests;
