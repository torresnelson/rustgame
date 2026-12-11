//! A game's evidence report: its screenshot set, art sheets and flash
//! strips saved as pictures, each with a row of measurements against the
//! collection's thresholds (`plans/claude/collection-kit.md`, section
//! 2.7). A game's `evidence` test drives one [`Evidence`]; it writes
//! nothing unless [`shots::ENV`](super::shots::ENV) names a folder, like
//! [`Shots`].
//!
//! Phase 0 lands the signatures: [`Evidence::screen`] and
//! [`Evidence::strip_canvases`] save their pictures, the rest record
//! nothing yet. Phase 2 (agent E1) adds the measurements, the sheets, the
//! CSV and the summary.

use pixelfont::Rect;

use super::registry::Art;
use super::shots::Shots;
use crate::canvas::{Canvas, Rgb};

/// What a screen holds besides its pixels: the field (where colour
/// budgets and flashes are measured) and the touch targets (sized against
/// `touch::phone`'s floors). Not the hi-bit [`Frame`](super::Frame).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame<'a> {
    pub field: Rect,
    pub buttons: &'a [Rect],
}

/// One game's evidence: where its pictures go, and (from phase 2) the
/// measurement table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    shots: Shots,
}

impl Evidence {
    /// Evidence of `game` into the folder [`shots::ENV`](super::shots::ENV)
    /// names, or `None` in a normal test run.
    pub fn from_env(game: &str) -> Option<Self> {
        Shots::from_env(game).map(Self::new)
    }

    /// Evidence into the pictures' folder of `shots`.
    pub fn new(shots: Shots) -> Self {
        Self { shots }
    }

    /// Where the pictures go.
    pub fn shots(&self) -> &Shots {
        &self.shots
    }

    /// Save screen `name` (for example `"portrait-playing"`) and measure
    /// it. The game turns on `canvas.record_text(true)` before drawing, so
    /// the text it said can be measured too.
    pub fn screen(&mut self, name: &str, canvas: &Canvas, frame: &Frame) {
        let _ = frame;
        self.shots.save(name, canvas);
    }

    /// The preview sheet of one art family on the game's ground tones,
    /// with its colour-blind copies.
    pub fn sheet(&mut self, family: &str, art: &[Art], grounds: &[Rgb]) {
        let _ = (family, art, grounds);
    }

    /// A flash count over a run of mean luminances, one a step.
    pub fn strip(&mut self, name: &str, lums: &[f32]) {
        let _ = (name, lums);
    }

    /// A frame strip of `rect` over `frames`, one a step, with its flash
    /// count. Saves each frame as `<name>-<i>` for now.
    pub fn strip_canvases(&mut self, name: &str, frames: &[Canvas], rect: Rect) {
        let _ = rect;
        for (i, canvas) in frames.iter().enumerate() {
            self.shots.save(&format!("{name}-{i:02}"), canvas);
        }
    }

    /// Write the measurement table and its summary.
    pub fn finish(self) {}
}

#[cfg(test)]
mod tests;
