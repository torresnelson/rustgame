//! Hi-bit marks for round sixteen's HUD and cards: fracture and
//! synergy sigils, the beacon icon, the assist tag
//! (`plans/claude/skyfire-round16.md`, 5.2).
//!
//! Phase 1 draws the fracture sigils; the synergy sigil (phase 5), the
//! beacon icon (phase 4) and the assist tag (phase 3) come with their
//! phases.
//!
//! A fracture sigil is the trait sigil's size, 12 x 12 art px (24 x 24
//! fine): a chamfered dark plate (boss-hull PLATE, its rim lit top and
//! left) with the fracture's glyph glowing in FAULT
//! (`palette::mark_ramps`), and under it a row of rank pips. Each pip is
//! 3 x 2 art px, in fixed slots: rank I one in the middle, II one at
//! each side, III all three, so the rank reads by count and place,
//! never by colour. The glyphs differ by shape too: three diving darts
//! (CROWDED), a weight bearing down (HEAVY SKY), an elite bursting into
//! a ring (SECOND WIND), a split shield (THIN HULL). Every pixel is a
//! ramp step placed by hand, lit from the top left; nothing is shaded
//! at run time. The plate's lit rim carries the sigil off a dark panel,
//! so it draws without a keyline.

use crate::palette::mark_ramps;
use pixelfont::Rect;
use sandbox_ui::Canvas;
use sandbox_ui::pixel::Look;
use sandbox_ui::pixel::fine::{Art, RampSprite};
use sandbox_ui::pixel::ramp::Inks;
use skyfire_core::Fracture;

/// A sigil's size in fine pixels (12 x 12 art px at render scale 2).
#[allow(dead_code, reason = "track B lays out its cards and HUD by it")]
pub const SIGIL_FINE: (i32, i32) = (24, 24);
/// The pip row's top, in fine pixels from the sigil's top (a 1 art px
/// gap under the plate).
pub const PIP_ROW: i32 = 20;
/// The pip slots' left edges (fine): left, middle, right.
pub const PIP_SLOTS: [i32; 3] = [0, 9, 18];

/// The slots lit at each rank (0 to III): the count is the rank, and
/// each rank has its own layout (one centred, a pair apart, a full row).
pub const RANK_SLOTS: [&[usize]; 4] = [&[], &[1], &[0, 2], &[0, 1, 2]];

/// CROWDED: three darts diving in a vee, more foes a wave.
#[rustfmt::skip]
pub const CROWDED: [&str; 18] = [
    "..66666666666666666666..",
    ".6666666666666666666644.",
    "661hg1111gd11hg1111gd144",
    "661hgg11ggd11hgg11ggd144",
    "6611hggggd1111hggggd1144",
    "6611hgggdd1111hgggdd1144",
    "66111hgdd111111hgdd11144",
    "661111hd11111111hd111144",
    "661111111111111111111144",
    "661111111111111111111144",
    "66111111hg1111gd11111144",
    "66111111hgg11ggd11111144",
    "661111111hggggd111111144",
    "661111111hgggdd111111144",
    "6611111111hgdd1111111144",
    "66111111111hd11111111144",
    ".6644444444444444444444.",
    "..44444444444444444444..",
];

/// HEAVY SKY: a weight bearing down from a bar, a slower ship.
#[rustfmt::skip]
pub const HEAVY_SKY: [&str; 18] = [
    "..66666666666666666666..",
    ".6666666666666666666644.",
    "661hhhhhhhhhhhhhhhhhg144",
    "661dddddddddddddddddd144",
    "661111111111111111111144",
    "661111111hggggd111111144",
    "661111111hggggd111111144",
    "661111111hggggd111111144",
    "661hhhhhhhgggghhhhhhd144",
    "6611hggggggggggggggd1144",
    "66111hggggggggggggd11144",
    "661111hggggggggggd111144",
    "6611111hggggggggd1111144",
    "66111111hggggggd11111144",
    "661111111hggggd111111144",
    "6611111111hgdd1111111144",
    ".6644444444444444444444.",
    "..44444444444444444444..",
];

/// SECOND WIND: an elite bursting, its ring of shots flying out.
#[rustfmt::skip]
pub const SECOND_WIND: [&str; 18] = [
    "..66666666666666666666..",
    ".6666666666666666666644.",
    "661111111111111111111144",
    "6611hgg1111111111ggd1144",
    "66111hgg11111111ggd11144",
    "661111hgg11hd11ggd111144",
    "6611111111hggd1111111144",
    "661111111hggggd111111144",
    "661hhhh1hggggggd1hhhd144",
    "661gggg1gggggggd1gggd144",
    "661111111gggggdd11111144",
    "6611111111ggdd1111111144",
    "661111hgd11dd11hgd111144",
    "66111hgd11111111hgd11144",
    "6611hgd1111111111hgd1144",
    "661111111111111111111144",
    ".6644444444444444444444.",
    "..44444444444444444444..",
];

/// THIN HULL: the ship's shield split down a jagged crack, no shields.
#[rustfmt::skip]
pub const THIN_HULL: [&str; 18] = [
    "..66666666666666666666..",
    ".6666666666666666666644.",
    "66111hhhhhh11hhhhhh11144",
    "66111hggggd11hggggd11144",
    "66111hgggggd11hgggd11144",
    "66111hggggggd11hggd11144",
    "66111hgggggd11hgggd11144",
    "66111hggggd11hggggd11144",
    "66111hgggd11hgggggd11144",
    "66111hggggd11hggggd11144",
    "661111hggggd11hggd111144",
    "6611111hggd11hggd1111144",
    "66111111hggd11hd11111144",
    "661111111hd11hd111111144",
    "6611111111h11h1111111144",
    "66111111111hd11111111144",
    ".6644444444444444444444.",
    "..44444444444444444444..",
];

/// A rank pip, 3 x 2 art px: lit top and left, shaded bottom and right.
#[rustfmt::skip]
pub const PIP: [&str; 4] = [
    "hhhhhg",
    "hggggd",
    "hggggd",
    "gddddd",
];

/// A fracture's sigil at a rank: its plate, its pips and their inks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sigil {
    /// The plate with its glyph (24 x 18 fine).
    pub plate: RampSprite<'static>,
    /// The rank shown: 0 (none, a bare plate) to the fracture's top.
    pub rank: u8,
    pub inks: Inks,
}

/// `fracture`'s sigil at `rank` (clamped to its top rank; 0 draws the
/// plate with no pips, for a fracture not yet taken).
#[allow(dead_code, reason = "track B's gate cards and depth HUD draw it")]
pub fn fracture_sigil(fracture: Fracture, rank: u8) -> Sigil {
    let rows: &'static [&'static str] = match fracture {
        Fracture::Crowded => &CROWDED,
        Fracture::HeavySky => &HEAVY_SKY,
        Fracture::SecondWind => &SECOND_WIND,
        Fracture::ThinHull => &THIN_HULL,
    };
    Sigil {
        plate: RampSprite::new(rows),
        rank: rank.min(fracture.max_rank()),
        inks: mark_ramps::FRACTURE,
    }
}

#[allow(dead_code, reason = "track B's gate cards and depth HUD draw it")]
impl Sigil {
    /// The pips' top-left corners, fine, from the sigil's top-left.
    pub fn pips(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        RANK_SLOTS[usize::from(self.rank.min(3))]
            .iter()
            .map(|&slot| (PIP_SLOTS[slot], PIP_ROW))
    }

    /// Draw with the top-left at `at` (fine pixels), each art pixel
    /// `scale` times, clipped to `area` (logical).
    pub fn draw_fine(&self, canvas: &mut Canvas, (x, y): (i32, i32), scale: i32, area: Rect) {
        let look = Look::scaled(scale);
        let s = scale.max(1);
        self.plate.draw(canvas, (x, y), &self.inks, look, area);
        let pip = RampSprite::new(&PIP);
        for (px, py) in self.pips() {
            pip.draw(canvas, (x + px * s, y + py * s), &self.inks, look, area);
        }
    }

    /// Draw with the top-left at `at` (logical pixels): 12 x 12 logical
    /// px at render scale 2 and `scale` 1.
    pub fn draw(&self, canvas: &mut Canvas, (x, y): (i32, i32), scale: i32, area: Rect) {
        let k = canvas.scale();
        self.draw_fine(canvas, (x * k, y * k), scale, area);
    }

    /// The symbol at fine `(x, y)` of the sigil (`.` clear), pips over
    /// the plate.
    pub fn symbol(&self, x: i32, y: i32) -> u8 {
        for (px, py) in self.pips() {
            let (c, r) = (x - px, y - py);
            if (0..6).contains(&c) && (0..4).contains(&r) {
                return PIP[r as usize].as_bytes()[c as usize];
            }
        }
        let (w, h) = self.plate.size();
        if (0..w).contains(&x) && (0..h).contains(&y) {
            self.plate.row(y as usize)[x as usize]
        } else {
            b'.'
        }
    }
}
