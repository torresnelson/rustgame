//! Garden's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): every sprite layer takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left;
//! an actor stacks up to two layers (the collection kit's budgets). The
//! sprinkler bot is cool silver and sky blue, the brightest thing but its
//! own water; the clockwork pests are warm brass, copper, red, teal and
//! violet; the pots are calmer glazes that change every wave, and a
//! blighted pot takes the smogcrab's violet with wilted gold leaves. The
//! greenhouse behind is dark glass in deep frames: every tone a pest
//! crosses keeps it 3:1 by its body or its black keyline (`GROUNDS`).

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::BlastTones;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The sprinkler bot's chassis, and its water dome and eyes.
pub const CHASSIS: Palette = [GUNMETAL, SILVER, WHITE];
pub const TANK: Palette = [BLUE, SKY, ICE];
/// Its water jets: a white head on a sky stream.
pub const JET: Palette = [BLUE, SKY, WHITE];

/// The cogchain: brass links, a copper head with a porthole lamp; the
/// head's shade is the links' umber, so the chain is one casting.
pub const COG: Palette = [UMBER, BROWN, GOLD];
pub const HEAD: Palette = [UMBER, COPPER, SAND];
pub const LAMP: Palette = [BROWN, GOLD, WHITE];
/// The springer's teal shell; its spring, legs and the sower's rotor
/// are spring steel.
pub const SPRINGER: Palette = [SLATE, TEAL, MINT];
pub const STEEL: Palette = [GUNMETAL, SILVER, WHITE];
/// The sower's red seed pod.
pub const SOWER: Palette = [MAROON, RED, SALMON];
/// The smogcrab's violet shell (the blight's colour), shaded in the
/// glass's own deep violet so it costs the field no colour, and brass
/// limbs.
pub const CRAB: Palette = [DEEP_VIOLET, MAGENTA, ORCHID];
pub const BRASS: Palette = [UMBER, BROWN, GOLD];

/// Pot glazes, one a wave, round and round: terracotta, verdigris, ash
/// and rose.
pub const GLAZES: [Palette; 4] = [
    [UMBER, BRONZE, SAND],
    [SLATE, TEAL, MINT],
    [NIGHT, GUNMETAL, SILVER],
    [WINE, MAROON, SALMON],
];
/// A seedling's leaves.
pub const SPROUT: Palette = [FOREST, GREEN, LEAF];
/// A blighted pot: the smogcrab's violet and pink, a sickly cream sheen
/// (light enough to stand apart from every glaze in a colour-blind
/// view), and its wilted gold leaves.
pub const BLIGHT: Palette = [MAGENTA, ORCHID, CREAM];
pub const WILT: Palette = [UMBER, BROWN, GOLD];

/// The glaze of a wave (0 is the first).
pub fn glaze(wave: u32) -> Palette {
    GLAZES[wave as usize % GLAZES.len()]
}

/// The night through the glass, darkest at the top.
pub const GLASS: [Rgb; 3] = [SPACE, DUSK, MIDNIGHT];
/// The glass's faint reflections.
pub const GLINT: Rgb = DEEP_VIOLET;
/// The greenhouse frame: deep aged brass, its shade, and the vents'
/// black mouths.
pub const FRAME: [Rgb; 2] = [WINE, EMBER];
/// The potting floor: bricks, their lit edge, the mortar.
pub const BRICKS: [Rgb; 3] = [EMBER, WINE, BLACK];
/// Steam drifting from the vents: two dim puffs.
pub const STEAM: [Rgb; 2] = [DUSK, MIDNIGHT];

/// The tones pests cross: black, the glass, its glints, the frame and
/// the floor.
#[cfg(test)]
pub const GROUNDS: [Rgb; 7] = [BLACK, SPACE, DUSK, MIDNIGHT, DEEP_VIOLET, WINE, EMBER];

/// A cog link or pest knocked apart: a gold flash, brass, smoke.
pub const COGS: BlastTones = BlastTones {
    flash: [GOLD, CREAM, WHITE],
    hot: [BROWN, GOLD, CREAM],
    cool: [UMBER, BROWN, GOLD],
    smoke: [DUSK, MIDNIGHT, NIGHT],
    debris: [UMBER, BROWN, GOLD],
    debris_cool: [UMBER, UMBER, BROWN],
};

/// A pot broken up: clay shards and dust.
pub const CLAY: BlastTones = BlastTones {
    flash: [SAND, CREAM, WHITE],
    hot: [BRONZE, SAND, CREAM],
    cool: [UMBER, BRONZE, SAND],
    smoke: [DUSK, MIDNIGHT, NIGHT],
    debris: [UMBER, BRONZE, SAND],
    debris_cool: [EMBER, UMBER, BRONZE],
};

/// The bot bursting: a white splash, sky water, its metal flying.
pub const SPLASH: BlastTones = BlastTones {
    flash: [SKY, ICE, WHITE],
    hot: [AZURE, SKY, ICE],
    cool: [BLUE, AZURE, SKY],
    smoke: [NIGHT, GUNMETAL, GREY],
    debris: [GUNMETAL, SILVER, WHITE],
    debris_cool: [NIGHT, GUNMETAL, SILVER],
};

/// The GARDEN logo: cream to leaf green from the top like a sprout in
/// the light (no lime: the field keeps to its 32 colours), a forest
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, CREAM, LEAF, LEAF, GREEN, GREEN],
    outline: FOREST,
    shadow: BLACK,
};

/// The points a pest pops up in.
pub const POINTS: Rgb = GOLD;

/// Banner plates: a new wave in leaf green, an extra bot in sky blue, a
/// bot down in red with stripes.
pub const PLATE_WAVE: Palette = [FOREST, GREEN, LEAF];
pub const PLATE_LIFE: Palette = [NAVY, AZURE, SKY];
pub const PLATE_HIT: Palette = [MAROON, RED, SALMON];

/// Every colour the game draws with outside its registered art, by name
/// (for the master-colour check).
#[cfg(test)]
pub fn named() -> Vec<(&'static str, Rgb)> {
    let mut colors = Vec::new();
    let mut add = |name: &'static str, palette: &[Rgb]| {
        colors.extend(palette.iter().map(|&c| (name, c)));
    };
    for glaze in &GLAZES {
        add("GLAZES", glaze);
    }
    add("GLASS", &GLASS);
    add("GLINT", &[GLINT]);
    add("FRAME", &FRAME);
    add("BRICKS", &BRICKS);
    add("STEAM", &STEAM);
    add("GROUNDS", &GROUNDS);
    add("LOGO", &LOGO.rows);
    add("POINTS", &[POINTS]);
    add("PLATE_WAVE", &PLATE_WAVE);
    add("PLATE_LIFE", &PLATE_LIFE);
    add("PLATE_HIT", &PLATE_HIT);
    for tones in [COGS, CLAY, SPLASH] {
        for p in [
            tones.flash,
            tones.hot,
            tones.cool,
            tones.smoke,
            tones.debris,
            tones.debris_cool,
        ] {
            add("BLAST", &p);
        }
    }
    colors
}

/// A pair the player must tell apart in plain grey: names and colours.
#[cfg(test)]
pub type GreyPair = (&'static str, Rgb, &'static str, Rgb);

/// The bot against every pest and every tone of the greenhouse, for
/// `cvd::check_grey_pairs` (1.5:1 in plain grey): hue alone does not
/// part friend from foe on a greyscale screen, a dim phone or to a
/// player who reads by value. Both of the bot's wide tones count (the
/// tank's sky and the chassis's silver), against each pest's body (the
/// cogchain's links and head, the springer, the sower, the smogcrab)
/// and every ground tone a pest crosses.
#[cfg(test)]
pub fn grey_pairs() -> Vec<GreyPair> {
    let pests = [
        ("cog", COG[1]),
        ("head", HEAD[1]),
        ("springer", SPRINGER[1]),
        ("sower", SOWER[1]),
        ("smogcrab", CRAB[1]),
    ];
    let mut pairs = Vec::new();
    for (name, colour) in [("tank", TANK[1]), ("chassis", CHASSIS[1])] {
        pairs.extend(pests.iter().map(|&(p, c)| (name, colour, p, c)));
        pairs.extend(GROUNDS.iter().map(|&g| (name, colour, "ground", g)));
    }
    pairs
}
