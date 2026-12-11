//! The reduced-motion switch (decision 12 (a)): a setting the player
//! turns on in each game's pause box, saved with `storage` (a file on
//! the desktop, local storage in the browser) under [`STORAGE_KEY`], one
//! setting for every game. When on, shake gives no offset, the screen
//! flash goes to a [`BORDER_PX`] border instead of the whole field, and
//! pop-ups do not rise. Every effect in [`juice`](super) reads it,
//! through [`Motion::offset`], [`Motion::rise`] and
//! [`Motion::flash_rects`].

use pixelfont::Rect;

use crate::storage;

/// Where the setting is saved: shared by every game, so turning it on in
/// one turns it on in all.
pub const STORAGE_KEY: &str = "motion.reduced";

/// Width in px of the border a reduced-motion screen flash lights
/// instead of the whole field.
pub const BORDER_PX: i32 = 2;

/// Whether the player asked for reduced motion. Off by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Motion {
    /// True when shake, whole-field flashes and rising pop-ups are off.
    pub reduced: bool,
}

impl Motion {
    /// Reduced motion.
    pub const REDUCED: Self = Self { reduced: true };

    /// The saved setting; full motion when nothing is saved.
    pub fn load() -> Self {
        Self::parse(storage::load_text(STORAGE_KEY).as_deref())
    }

    /// Save the setting for every game; failures are reported, not fatal.
    pub fn save(self) -> Result<(), String> {
        storage::save_text(STORAGE_KEY, self.text())
    }

    /// The setting saved as `text`: `1` is reduced, anything else (or
    /// nothing) full motion.
    pub fn parse(text: Option<&str>) -> Self {
        Self {
            reduced: text.is_some_and(|text| text.trim() == "1"),
        }
    }

    /// The text [`Motion::save`] writes: `1` or `0` and a newline.
    pub fn text(self) -> &'static str {
        if self.reduced { "1\n" } else { "0\n" }
    }

    /// The other setting (the pause box's toggle).
    pub fn toggled(self) -> Self {
        Self {
            reduced: !self.reduced,
        }
    }

    /// The pause box's line for the setting (drawable in the pixel font).
    pub fn label(self) -> &'static str {
        if self.reduced {
            "MOTION: LESS"
        } else {
            "MOTION: FULL"
        }
    }

    /// A shake's `offset` as drawn: (0, 0) under reduced motion.
    pub fn offset(self, offset: (i32, i32)) -> (i32, i32) {
        if self.reduced { (0, 0) } else { offset }
    }

    /// How far a pop-up has risen, `px`, as drawn: 0 under reduced
    /// motion (it stays where it was born).
    pub fn rise(self, px: i32) -> i32 {
        if self.reduced { 0 } else { px }
    }

    /// The rects a screen flash over `area` lights: the whole area, or
    /// under reduced motion its four [`BORDER_PX`] edges only (none of
    /// them inside the field's middle).
    pub fn flash_rects(self, area: Rect) -> Vec<Rect> {
        if !self.reduced {
            return vec![area];
        }
        let b = BORDER_PX.min(area.w / 2).min(area.h / 2);
        let inner_h = area.h - 2 * b;
        vec![
            Rect::new(area.x, area.y, area.w, b),
            Rect::new(area.x, area.y + area.h - b, area.w, b),
            Rect::new(area.x, area.y + b, b, inner_h),
            Rect::new(area.x + area.w - b, area.y + b, b, inner_h),
        ]
    }
}

#[cfg(test)]
mod tests;
