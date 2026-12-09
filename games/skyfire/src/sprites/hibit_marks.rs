//! Hi-bit marks for round sixteen's HUD and cards: fracture and
//! synergy sigils, the beacon icon, the assist tag
//! (`plans/claude/skyfire-round16.md`, 5.2).
//!
//! Phase 1 draws the fracture sigils, phase 3 the assist tag, phase 4
//! the beacon icon; the synergy sigil (phase 5) comes with its phase.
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
//!
//! The assist tag is the other way round, so it never passes for a
//! fracture or a boon: a light label, not a dark plate, in the ship's
//! calm STEEL (no FAULT, no boon GOLD), shaped as a tag pointing left
//! with an eyelet in its point and an A engraved on its face. It is
//! 12 x 8 art px (24 x 16 fine), one art px taller than the HUD's
//! capitals, so it sits on one line beside `ASSIST 80%` or a best. Its
//! light face carries it off a dark panel without a keyline.

use crate::palette::{mark_ramps, scene_ramps};
use pixelfont::Rect;
use sandbox_ui::Canvas;
use sandbox_ui::pixel::Look;
use sandbox_ui::pixel::fine::{Art, RampSprite};
use sandbox_ui::pixel::ramp::Inks;
use skyfire_core::Fracture;

/// A sigil's size in fine pixels (12 x 12 art px at render scale 2).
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
    /// the plate (the art tests read the sigil by it).
    #[cfg(test)]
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

/// The assist tag's size in fine pixels (12 x 8 art px at render scale
/// 2).
pub const TAG_FINE: (i32, i32) = (24, 16);

/// The assist tag: a STEEL label pointing left, lit on its top and
/// upper point, shaded on its lower point, bottom and right, an eyelet
/// punched in the point and an A engraved on its face (its shoulders
/// eased by one step).
#[rustfmt::skip]
pub const ASSIST_TAG: [&str; 16] = [
    ".......6666666666666666.",
    "......666666666666666633",
    ".....6655555555555555533",
    "....66555555111111555533",
    "...665555552111111255533",
    "..6655555511555555115533",
    ".66555555511555555115533",
    "665551155511111111115533",
    "335551155511111111115533",
    ".33555555511555555115533",
    "..3355555511555555115533",
    "...335555511555555115533",
    "....33555511555555115533",
    ".....3355555555555555533",
    "......333333333333333333",
    ".......3333333333333333.",
];

/// A mark drawn whole from one sprite: the assist tag, the beacon icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tag {
    /// The art (`TAG_FINE`).
    pub art: RampSprite<'static>,
    pub inks: Inks,
}

/// The tag that marks an assisted run (decision 6): on the HUD, pause,
/// game over and beside an assisted best.
pub fn assist_tag() -> Tag {
    Tag {
        art: RampSprite::new(&ASSIST_TAG),
        inks: mark_ramps::ASSIST,
    }
}

impl Tag {
    /// Draw with the top-left at `at` (fine pixels), each art pixel
    /// `scale` times, clipped to `area` (logical).
    pub fn draw_fine(&self, canvas: &mut Canvas, at: (i32, i32), scale: i32, area: Rect) {
        self.art
            .draw(canvas, at, &self.inks, Look::scaled(scale), area);
    }

    /// Draw with the top-left at `at` (logical pixels): 12 x 8 logical
    /// px at render scale 2 and `scale` 1.
    pub fn draw(&self, canvas: &mut Canvas, (x, y): (i32, i32), scale: i32, area: Rect) {
        let k = canvas.scale();
        self.draw_fine(canvas, (x * k, y * k), scale, area);
    }

    /// The symbol at fine `(x, y)` of the tag (`.` clear).
    #[cfg(test)]
    pub fn symbol(&self, x: i32, y: i32) -> u8 {
        let (w, h) = self.art.size();
        if (0..w).contains(&x) && (0..h).contains(&y) {
            self.art.row(y as usize)[x as usize]
        } else {
            b'.'
        }
    }
}

/// The challenge beacon's map icon's size in fine pixels (16 x 16 art
/// px, a route card's icon).
#[allow(dead_code)] // track B draws it on the route card (phase 4 merge)
pub const BEACON_FINE: (i32, i32) = (32, 32);

/// The challenge beacon (round sixteen, 2.7): a mast on a broad foot,
/// its lamp throwing two wedges of light out to the sides, widening as
/// they go. No other route icon is a mast, and none throws wedges: it
/// reads apart by shape (a dart's vee, a warning triangle, a hive, a
/// chest, a shop's front, a split hull, a cross, a skull).
#[allow(dead_code)] // track B draws it on the route card (phase 4 merge)
#[rustfmt::skip]
pub const BEACON_ICON: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    ".............777773.............",
    "............75555533............",
    ".gd........7555555533........gd.",
    ".geggd.....755wwwt532.....gggdd.",
    ".geeeeggd..755wvvt532..gggeeedd.",
    ".geeeeeffgd755wvvt532ggffeeeedd.",
    ".geeeeefffd755wvvt532gfffeeeedd.",
    ".geeeeeeefd755tttt532gfeeeeeedd.",
    ".geeeeddddd7555555532dddddeeedd.",
    ".gedddddd..2333333332..dddddddd.",
    ".gdddd........7632........ddddd.",
    ".dd...........7632...........dd.",
    ".............766633.............",
    ".............766632.............",
    ".............766632.............",
    ".............766632.............",
    ".............766632.............",
    ".............766632.............",
    ".............766632.............",
    "............76666633............",
    "............75555532............",
    "............23333332............",
    ".......777777777777777773.......",
    "......76666666666666666633......",
    "......75555555555555555532......",
    ".....7333333333333333333333.....",
    "................................",
    "................................",
    "................................",
];

/// The challenge beacon's route card icon, drawn as a [`Tag`]: a
/// chrome mast, gilt light and an ember heart
/// (`scene_ramps::NODE_BEACON`, also `palette::node(Node::Beacon)`).
#[allow(dead_code)] // track B draws it on the route card (phase 4 merge)
pub fn beacon_icon() -> Tag {
    Tag {
        art: RampSprite::new(&BEACON_ICON),
        inks: scene_ramps::NODE_BEACON,
    }
}

/// The beacon icon's rows, the type of the other route icons
/// (`draw::node_icon`), drawn in `palette::node(Node::Beacon)`.
#[allow(dead_code)] // track B swaps it into `node_icon` (phase 4 merge)
pub fn beacon_rows() -> &'static [&'static str] {
    &BEACON_ICON
}
