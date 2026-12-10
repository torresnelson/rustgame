//! Hi-bit art for round seventeen (`plans/claude/skyfire-round17.md`,
//! 5.2): the boss plate's NO-HIT lamp and armour pip, and the SURGE
//! warning's hazard band.
//!
//! **The NO-HIT lamp** (phase 1) is 10 x 10 art px (20 x 20 fine), in
//! [`NO_HIT_LAMP`](crate::palette::mark_ramps::NO_HIT_LAMP): a diamond
//! lens in a boss-hull PLATE bezel, lit from the top left (the upper
//! left rim light, the lower right dark). Lit, the lens glows GOLD with
//! a white glint, the NO-HIT word's colour, and four short rays stand
//! off its corners. Out, the lens is dead dark glass with a crack from
//! its upper right to its lower left, and the rays are gone. So the two
//! differ by value (a light lens against a near-black one) and by shape
//! (an eight-pointed spark against a bare diamond with a crack), never by
//! colour alone. A diamond, not a disc: round and small means an enemy
//! bullet (rule B3).
//!
//! **The armour pip** (phase 1) is 5 x 7 art px (10 x 14 fine), the
//! height of a scale-1 capital, in
//! [`ARMOUR_PIP`](crate::palette::mark_ramps::ARMOUR_PIP): three lames of
//! boss plate stacked down, each in front of the one above it, so each
//! catches the light on its top edge and the one behind darkens. Nearer
//! is lighter. Not the shield's crest (the ship's), not a die or a face.
//!
//! Both draw keyed (`Art::draw_keyed`, the game's `KEYLINE`): their
//! bezel and plate steps sit on the sky's dark tones and the keyline
//! carries them off a lit deck. Keyed at one fine px, the lamp covers 22
//! x 22 fine and the pip 12 x 16.
//!
//! The surge band is still a placeholder (phase 2).

// `surge_band` waits for round seventeen's phase 2 to wire it into the
// surge warning; drop this then.
#![allow(dead_code)]

use sandbox_ui::pixel::fine::RampSprite;

/// A placeholder: a square of the first ramp's middle step.
#[rustfmt::skip]
const PLACEHOLDER: [&str; 4] = [
    "4444",
    "4444",
    "4444",
    "4444",
];

/// The NO-HIT lamp, lit: digits the PLATE bezel (6 lit, 4 mid, 2
/// shade), `d`/`f` the GOLD lens and its rays, `W` the glint.
#[rustfmt::skip]
pub const LAMP_LIT: [&str; 20] = [
    "ff................ff",
    ".ff..............ff.",
    "..ff.....64.....ff..",
    "...ff...6644...ff...",
    ".......66ff44.......",
    "......66WWff44......",
    ".....66WWffff44.....",
    "....66ffffffff44....",
    "...66ffffffffff44...",
    "..66fffffffffffd44..",
    "..44ffffffffffdd22..",
    "...44ffffffffdd22...",
    "....44ffffffdd22....",
    ".....44ffffdd22.....",
    "......44ffdd22......",
    ".......44dd22.......",
    "...ff...4422...ff...",
    "..ff.....42.....ff..",
    ".ff..............ff.",
    "ff................ff",
];

/// The NO-HIT lamp, out: the same bezel round dead glass (1, its shade
/// 0, a dull glint 4), cracked (3), no rays.
#[rustfmt::skip]
pub const LAMP_OUT: [&str; 20] = [
    "....................",
    "....................",
    ".........64.........",
    "........6644........",
    ".......661144.......",
    "......66441344......",
    ".....6644113144.....",
    "....661111131144....",
    "...66111113111144...",
    "..6611111311111044..",
    "..4411113111110022..",
    "...44111311110022...",
    "....441131110022....",
    ".....4413110022.....",
    "......44110022......",
    ".......440022.......",
    "........4422........",
    ".........42.........",
    "....................",
    "....................",
];

/// The armour pip: three PLATE lames, back (5 top, 3 face) to front (7
/// top and left, 5 face, 3 shade), each one's foot shaded (1) under the
/// next.
#[rustfmt::skip]
pub const PIP: [&str; 14] = [
    ".55555555.",
    "5333333331",
    "5333333331",
    "1111111111",
    "6666666661",
    "6444444441",
    "6444444441",
    "6444444441",
    "1111111111",
    "7777777773",
    "7555555553",
    "7555555553",
    "7555555553",
    ".33333333.",
];

/// The NO-HIT lamp on the boss plate, lit or out (20 x 20 fine; inks
/// `mark_ramps::NO_HIT_LAMP`).
pub fn no_hit_lamp(lit: bool) -> RampSprite<'static> {
    RampSprite::new(if lit { &LAMP_LIT } else { &LAMP_OUT })
}

/// The armour mark before the plate's `ARMOUR 14S` (10 x 14 fine; inks
/// `mark_ramps::ARMOUR_PIP`).
pub fn armour_pips() -> RampSprite<'static> {
    RampSprite::new(&PIP)
}

/// A tile of the SURGE warning's hazard band at the top edge.
pub fn surge_band() -> RampSprite<'static> {
    RampSprite::new(&PLACEHOLDER)
}
