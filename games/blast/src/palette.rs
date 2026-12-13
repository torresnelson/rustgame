//! Blast's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each layer's three as `[dark, mid,
//! light]` ([`Palette`]). A night quarry: dark gravel, cool granite in
//! blue shadows, warm sandstone, lantern light; the first miner sky blue
//! and the second sand, the enemies toxic and darker, the flames
//! white-hot to maroon. The ground stays darker and calmer than anything
//! on it.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::BlastTones;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// Quarry gravel: seams, gravel, pebbles.
pub const FLOOR: Palette = [BLACK, SPACE, DUSK];
/// The wall round the grid: dark granite courses.
pub const WALL: Palette = [BLACK, NIGHT, STAR_FAR];
/// The granite pillars: blue shadows, steel-grey light.
pub const PILLAR: Palette = [NIGHT, STAR_FAR, GUNMETAL];
/// Sandstone blocks, and a burst one glowing as it crumbles.
pub const BLOCK: Palette = [WINE, BRONZE, SAND];
pub const HOT_BLOCK: Palette = [RUST, COPPER, GOLD];
/// Squeeze boulders.
pub const STONE: Palette = [NIGHT, GUNMETAL, SILVER];
/// The exit hatch shut, and open (pulsing between two).
pub const EXIT_SHUT: Palette = [BLACK, UMBER, BRONZE];
pub const EXIT_OPEN: Palette = [TEAL, GOLD, WHITE];
pub const EXIT_GLOW: Palette = [MINT, GOLD, WHITE];
/// A lantern-bomb: its iron cage, its flame (hotter as the fuse runs
/// out) and the fizzing wick.
pub const CAGE: Palette = [NIGHT, GUNMETAL, SILVER];
pub const GLOW: Palette = [NIGHT, RED, GOLD];
pub const GLOW_HOT: Palette = [NIGHT, GOLD, WHITE];
pub const SPARK: Palette = [SCARLET, GOLD, WHITE];
/// Flames, from fresh to dying.
pub const FLAME_HOT: Palette = [SCARLET, GOLD, WHITE];
pub const FLAME: Palette = [RUST, SCARLET, GOLD];
pub const FLAME_COOL: Palette = [MAROON, RUST, COPPER];
/// The miners, the lightest things on the grid after the flames, so
/// they part from every foe in grey (`miners_part_from_hazards_in_grey`):
/// player 1's sky-blue overalls and gold lamp helmet, player 2's sand
/// overalls and cream bobble cap. Shadows lean blue or red, lights
/// toward yellow.
pub const P1: Palette = [BLUE, SKY, ICE];
pub const P1_HEAD: Palette = [RUST, SALMON, GOLD];
pub const P2: Palette = [RUST, SAND, CREAM];
pub const P2_HEAD: Palette = [MAROON, SALMON, CREAM];
/// A caught miner, blackened.
pub const SOOT: Palette = [BLACK, NIGHT, GREY];
/// Enemies and their eyes.
pub const SLIME: Palette = [SLATE, FOREST, GREEN];
pub const SLIME_EYES: Palette = [BLACK, SILVER, WHITE];
pub const BAT: Palette = [PURPLE, MAGENTA, ORCHID];
pub const BAT_EYES: Palette = [BLACK, GOLD, WHITE];
pub const WISP: Palette = [SLATE, TEAL, MINT];
pub const WISP_CORE: Palette = [BLACK, TEAL, WHITE];
/// Pickups: a gold tablet with a dark inset, a sign on it.
pub const TABLET: Palette = [UMBER, GOLD, CREAM];
pub const PICK_BOMB: Palette = [UMBER, RED, CREAM];
pub const PICK_RANGE: Palette = [UMBER, SCARLET, GOLD];
pub const PICK_SPEED: Palette = [UMBER, SKY, WHITE];
/// The HUD's small power signs and life helmets.
pub const ICON_BOMB: Palette = [BLACK, GREY, WHITE];
pub const ICON_RANGE: Palette = [MAROON, SCARLET, GOLD];
pub const ICON_SPEED: Palette = [NAVY, AZURE, SKY];
pub const HELMET: Palette = [RUST, SALMON, GOLD];
/// Banner plates: news, and warnings (with hazard stripes).
pub const PLATE: Palette = [UMBER, BROWN, SAND];
pub const WARNING: Palette = [MAROON, RED, GOLD];
/// The touch pads' deck: its fill and rim.
pub const DECK: Palette = [BLACK, SPACE, NIGHT];

/// Pop-ups: points in white, a chain in gold, a long chain in lime.
pub fn pop(chain: usize) -> Rgb {
    match chain {
        0 | 1 => WHITE,
        2 => GOLD,
        _ => LIME,
    }
}

/// A power-up's name rising over the miner.
pub const POWER_POP: Rgb = ICE;

/// Burning foes: a slime bursts in green goo, a bat in violet, a wisp
/// in teal sparks; a caught miner in fire.
pub const GOO: BlastTones = BlastTones {
    flash: [LIME, MINT, WHITE],
    hot: [GREEN, LIME, MINT],
    cool: [FOREST, GREEN, LIME],
    smoke: [SLATE, FOREST, GREEN],
    debris: [FOREST, GREEN, LIME],
    debris_cool: [SLATE, FOREST, GREEN],
};
pub const VIOLET: BlastTones = BlastTones {
    flash: [ORCHID, ICE, WHITE],
    hot: [MAGENTA, ORCHID, ICE],
    cool: [PURPLE, MAGENTA, ORCHID],
    smoke: [DEEP_VIOLET, PURPLE, MAGENTA],
    debris: [PURPLE, MAGENTA, ORCHID],
    debris_cool: [DEEP_VIOLET, PURPLE, MAGENTA],
};
pub const SPIRIT: BlastTones = BlastTones {
    flash: [MINT, ICE, WHITE],
    hot: [TEAL, MINT, ICE],
    cool: [SLATE, TEAL, MINT],
    smoke: [SPACE, SLATE, TEAL],
    debris: [SLATE, TEAL, MINT],
    debris_cool: [SPACE, SLATE, TEAL],
};

/// The hazards' body tones, which the miners must part from in grey:
/// the three foes, a lantern's flame, a burning and a dying flame.
#[cfg(test)]
pub const HAZARDS: [(&str, Rgb); 6] = [
    ("slime", SLIME[1]),
    ("bat", BAT[1]),
    ("wisp", WISP[1]),
    ("lantern", GLOW[1]),
    ("flame", FLAME[1]),
    ("dying flame", FLAME_COOL[1]),
];

/// The gravel's tones, under every foe, lantern and miner.
#[cfg(test)]
pub const FLOOR_GROUNDS: [Rgb; 3] = FLOOR;

/// Every tone a foe may cross: the gravel, and the sandstone wisps
/// drift over.
#[cfg(test)]
pub const GROUNDS: [Rgb; 6] = [BLACK, SPACE, DUSK, WINE, BRONZE, SAND];

/// The BLAST logo: white-hot at the top to scarlet below, a maroon
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, CREAM, GOLD, GOLD, SAND, COPPER, SCARLET],
    outline: MAROON,
    shadow: BLACK,
};

/// Every sub-palette by name, for the kit's colour checks.
#[cfg(test)]
pub fn named() -> Vec<(&'static str, Rgb)> {
    let all: [(&str, Palette); 38] = [
        ("HELMET", HELMET),
        ("FLOOR", FLOOR),
        ("WALL", WALL),
        ("PILLAR", PILLAR),
        ("BLOCK", BLOCK),
        ("HOT_BLOCK", HOT_BLOCK),
        ("STONE", STONE),
        ("EXIT_SHUT", EXIT_SHUT),
        ("EXIT_OPEN", EXIT_OPEN),
        ("EXIT_GLOW", EXIT_GLOW),
        ("CAGE", CAGE),
        ("GLOW", GLOW),
        ("GLOW_HOT", GLOW_HOT),
        ("SPARK", SPARK),
        ("FLAME_HOT", FLAME_HOT),
        ("FLAME", FLAME),
        ("FLAME_COOL", FLAME_COOL),
        ("P1", P1),
        ("P1_HEAD", P1_HEAD),
        ("P2", P2),
        ("P2_HEAD", P2_HEAD),
        ("SOOT", SOOT),
        ("SLIME", SLIME),
        ("SLIME_EYES", SLIME_EYES),
        ("BAT", BAT),
        ("BAT_EYES", BAT_EYES),
        ("WISP", WISP),
        ("WISP_CORE", WISP_CORE),
        ("TABLET", TABLET),
        ("PICK_BOMB", PICK_BOMB),
        ("PICK_RANGE", PICK_RANGE),
        ("PICK_SPEED", PICK_SPEED),
        ("ICON_BOMB", ICON_BOMB),
        ("ICON_RANGE", ICON_RANGE),
        ("ICON_SPEED", ICON_SPEED),
        ("PLATE", PLATE),
        ("WARNING", WARNING),
        ("DECK", DECK),
    ];
    let mut named: Vec<(&str, Rgb)> = all
        .iter()
        .flat_map(|&(name, p)| p.map(|c| (name, c)))
        .collect();
    named.extend(LOGO.rows.map(|c| ("LOGO", c)));
    named.push(("LOGO", LOGO.outline));
    named.push(("LOGO", LOGO.shadow));
    named
}

/// A pair the player must tell apart in plain grey: names and colours.
#[cfg(test)]
pub type GreyPair = (&'static str, Rgb, &'static str, Rgb);

/// Each miner's overalls against every hazard and the gravel, for
/// `cvd::check_grey_pairs` (1.5:1 in plain grey): hue alone does not
/// part a miner from a foe or a flame on a greyscale screen, a dim
/// phone or to a player who reads by value. The hazards are
/// [`HAZARDS`] (the three foes, a lantern's flame, a burning and a
/// dying flame); the grounds the gravel's seams, stones and pebbles.
#[cfg(test)]
pub fn grey_pairs() -> Vec<GreyPair> {
    let grounds = [("seam", BLACK), ("gravel", SPACE), ("pebble", DUSK)];
    let mut pairs = Vec::new();
    for (miner, colour) in [("p1", P1[1]), ("p2", P2[1])] {
        for (name, other) in HAZARDS.into_iter().chain(grounds) {
            pairs.push((miner, colour, name, other));
        }
    }
    pairs
}
