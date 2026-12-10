//! Hi-bit art for round seventeen (`plans/claude/skyfire-round17.md`,
//! 5.2): the boss plate's NO-HIT lamp and armour pip, the SURGE
//! warning's hazard band and the champion crown.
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
//! **The surge band** (phase 2) is a tile 12 x 10 art px (24 x 20
//! fine), in [`SURGE_BAND`](crate::palette::mark_ramps::SURGE_BAND):
//! the WARNING plate's bronze, a dark strip between a lit top rail and a
//! shaded foot, with one bold chevron pointing down, so a row of them
//! says "something comes down from the top" in shape, not colour. The
//! chevron is lit from the top left: its rising right arm catches the
//! light on its upper edge, its lower edges shade and a one fine px
//! shadow falls under the right arm. Twenty tiles span the field's 240
//! logical px exactly, in both layouts.
//!
//! It has [`SURGE_BAND_FRAMES`] frames: the chevron drops one fine px a
//! frame, then starts again at the top, a march down. Every frame lights
//! as many pixels as the next (the band's light never pulses), and at
//! [`SURGE_BAND_HOLD`] steps a frame a pixel changes at most 2.5 times
//! a second, under the 3 a second flash limit. Its lightest step is the
//! top rail's BRONZE 4, darker than a pellet's body, so the band never
//! outshines a bullet (rule B1's hierarchy), and it is never ROSE or
//! VIOLET (B4), and never round (B3).
//!
//! **The champion crown** (phase 4) is 11 x 7 art px (22 x 14 fine), in
//! [`crown_inks`](crate::palette::mark_ramps::crown_inks): the tint's
//! own ramp, one art for all three tints (a ramp swap, as the champion
//! hulls are). Three points on a band, the middle one tallest, each at
//! least 3 art px across at its foot and 3 tall, so the crown's shape
//! reads at 1x on a phone where the old 8-bit mark's one-px points did
//! not. Lit from the top left, the lamp's and pip's light: each point's
//! left face takes step 5 (its outer or upper-left edge 6), its right
//! face the body's step 3 and its right edge 2; the band a lit rim (6)
//! over the body (3) with three studs under the points, a shaded foot
//! (2) and its dark (1). The body at step 3 is where the tints stand
//! furthest apart by value (EMBER darkest, then QUICK, then GILT) in any
//! sight, so they never need hue to tell apart. It draws keyed (one fine
//! px) on the mark's black plate: keyed, it covers 24 x 16 fine, the
//! plate's 12 x 8 logical px.

use sandbox_ui::pixel::fine::RampSprite;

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

/// How many frames the surge band's march has.
pub const SURGE_BAND_FRAMES: usize = 4;
/// Steps each frame of the band's march holds: a cycle of 24 steps, so
/// a pixel changes at most 2.5 times a second.
pub const SURGE_BAND_HOLD: u64 = 6;

/// The surge band's tile, frame by frame: BRONZE digits, 4 the lit top
/// rail and the chevron's lit upper right edge, 3 its body, 2 its lower
/// edges, the rail under the lit one and the foot's upper row, 1 the
/// chevron's shadow and the foot's lower row, 0 the strip's dark. The
/// chevron drops one fine px a frame.
#[rustfmt::skip]
pub const BAND: [[&str; 20]; SURGE_BAND_FRAMES] = [
    [
            "444444444444444444444444",
            "222222222222222222222222",
            "000030000000000000040000",
            "000033000000000000430000",
            "000033300000000004330000",
            "000033330000000043330000",
            "000033333000000433330000",
            "000023333300004333320000",
            "000002333330043333210000",
            "000000233333433332100000",
            "000000023333333321000000",
            "000000002333333210000000",
            "000000000233332100000000",
            "000000000023321000000000",
            "000000000002210000000000",
            "000000000000000000000000",
            "000000000000000000000000",
            "000000000000000000000000",
            "222222222222222222222222",
            "111111111111111111111111",
    ],
    [
            "444444444444444444444444",
            "222222222222222222222222",
            "000000000000000000000000",
            "000030000000000000040000",
            "000033000000000000430000",
            "000033300000000004330000",
            "000033330000000043330000",
            "000033333000000433330000",
            "000023333300004333320000",
            "000002333330043333210000",
            "000000233333433332100000",
            "000000023333333321000000",
            "000000002333333210000000",
            "000000000233332100000000",
            "000000000023321000000000",
            "000000000002210000000000",
            "000000000000000000000000",
            "000000000000000000000000",
            "222222222222222222222222",
            "111111111111111111111111",
    ],
    [
            "444444444444444444444444",
            "222222222222222222222222",
            "000000000000000000000000",
            "000000000000000000000000",
            "000030000000000000040000",
            "000033000000000000430000",
            "000033300000000004330000",
            "000033330000000043330000",
            "000033333000000433330000",
            "000023333300004333320000",
            "000002333330043333210000",
            "000000233333433332100000",
            "000000023333333321000000",
            "000000002333333210000000",
            "000000000233332100000000",
            "000000000023321000000000",
            "000000000002210000000000",
            "000000000000000000000000",
            "222222222222222222222222",
            "111111111111111111111111",
    ],
    [
            "444444444444444444444444",
            "222222222222222222222222",
            "000000000000000000000000",
            "000000000000000000000000",
            "000000000000000000000000",
            "000030000000000000040000",
            "000033000000000000430000",
            "000033300000000004330000",
            "000033330000000043330000",
            "000033333000000433330000",
            "000023333300004333320000",
            "000002333330043333210000",
            "000000233333433332100000",
            "000000023333333321000000",
            "000000002333333210000000",
            "000000000233332100000000",
            "000000000023321000000000",
            "000000000002210000000000",
            "222222222222222222222222",
            "111111111111111111111111",
    ],
];

/// A tile of the SURGE warning's hazard band at the top edge, standing
/// still (24 x 20 fine; inks `mark_ramps::SURGE_BAND`). Tile it across
/// the field from its left edge: twenty tiles span 240 logical px.
// The game draws the marching `surge_band_at`; the tests read this
// still frame.
#[cfg(test)]
pub fn surge_band() -> RampSprite<'static> {
    RampSprite::new(&BAND[0])
}

/// The band's tile `steps` into its march (frames of
/// [`SURGE_BAND_HOLD`] steps, looping).
pub fn surge_band_at(steps: u64) -> RampSprite<'static> {
    let frame = (steps / SURGE_BAND_HOLD) as usize % SURGE_BAND_FRAMES;
    RampSprite::new(&BAND[frame])
}

/// The champion crown: the tint's ramp (digits), 6 the lit edges and
/// rim, 5 the points' lit faces, 3 the body, 2 the shaded edges and the
/// band's foot, 1 its dark; three studs (6 over 2 and 1) in the band.
#[rustfmt::skip]
pub const CROWN: [&str; 14] = [
    "..........63..........",
    "65........63........52",
    "65.......6532.......52",
    "653......6532......532",
    "653.....655332.....532",
    "6553....655332....5332",
    "6553...65553332...5332",
    "65553..65553332..53332",
    "6555536555533332533332",
    "6666666666666666666665",
    "5362333333623333336232",
    "5321333333213333332132",
    "2222222222222222222221",
    "1111111111111111111111",
];

/// The champion crown (22 x 14 fine; inks `mark_ramps::crown_inks`).
pub fn champion_crown() -> RampSprite<'static> {
    RampSprite::new(&CROWN)
}
