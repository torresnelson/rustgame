//! Helpers for building effects in the house style, moved bit for bit
//! from Skyfire's `sounds.rs` (`plans/claude/collection-kit.md`, section
//! 2.4): [`centred`] (a square note with its DC taken out, so a phone's
//! small speaker gets the energy), [`chord`] (notes sounding together)
//! and [`semitones`] (a pitch moved by equal-tempered steps).
//!
//! ```
//! use sfx::Note;
//! use sfx::Wave::Square;
//! use sfx::fx::{chord, semitones};
//!
//! // A rising fifth with a quiet octave over its top: 0.3 s.
//! let low = 659.3;
//! let top = semitones(low, 7);
//! let samples = chord(&[
//!     &[
//!         Note::new(Square { duty: 0.5 }, (low, low), 0.1, (0.3, 0.3)),
//!         Note::new(Square { duty: 0.5 }, (top, top), 0.2, (0.3, 0.0)),
//!     ],
//!     &[
//!         Note::rest(0.1),
//!         Note::new(Square { duty: 0.25 }, (2.0 * top, 2.0 * top), 0.2, (0.08, 0.0)),
//!     ],
//! ]);
//! assert!(sfx::peak(&samples) <= 0.45);
//! ```

use crate::{Note, Wave, render};

/// `notes` rendered with each pulse's DC taken out: a pulse narrower
/// than half sits mostly on one side of zero (a 25 % pulse averages
/// half its volume), a thump a phone speaker cannot play that eats
/// headroom. Its envelope (the same note at duty 1, a steady level) is
/// scaled by the pulse's mean and taken away, which leaves the same
/// tone centred on zero (its peak 1.5 times the volume for a 25 %
/// pulse). Triangle, saw and noise notes pass unchanged (they are
/// centred already). Made for a phone: Skyfire's round sixteen sounds
/// keep under 5 % of their energy below 120 Hz with it.
pub fn centred(notes: &[Note]) -> Vec<f32> {
    let level: Vec<Note> = notes
        .iter()
        .map(|n| match n.wave {
            Wave::Square { duty } => {
                let mean = 2.0 * duty - 1.0;
                Note::new(
                    Wave::Square { duty: 1.0 },
                    n.hz,
                    n.seconds,
                    (n.volume.0 * mean, n.volume.1 * mean),
                )
            }
            _ => Note::rest(n.seconds),
        })
        .collect();
    render(notes)
        .into_iter()
        .zip(render(&level))
        .map(|(x, dc)| x - dc)
        .collect()
}

/// Several voices of [`centred`] notes played together, summed; as long
/// as the longest voice. The sum is not clamped: keep the volumes so the
/// peak stays within the house range (`measure::PEAK_MAX`).
pub fn chord(parts: &[&[Note]]) -> Vec<f32> {
    let parts: Vec<Vec<f32>> = parts.iter().map(|notes| centred(notes)).collect();
    let len = parts.iter().map(Vec::len).max().unwrap_or(0);
    (0..len)
        .map(|i| parts.iter().filter_map(|p| p.get(i)).sum::<f32>())
        .collect()
}

/// The pitch `n` equal-tempered semitones above `hz` (below for a
/// negative `n`): `semitones(440.0, 12)` is 880 Hz. Skyfire's `up`, with
/// a signed step.
pub fn semitones(hz: f32, n: i32) -> f32 {
    hz * 2f32.powf(n as f32 / 12.0)
}

#[cfg(test)]
mod tests;
