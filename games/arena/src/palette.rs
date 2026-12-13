//! Arena's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite layer takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! A dark slab floor in a ring of warm brick walls; the robot in cool
//! steel and blue; each enemy kind in its own warm or toxic ramp;
//! pickups in a gold frame; the turrets' shots alone in purple and
//! magenta (`DANGER`).

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::BlastTones;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The floor slabs: cracks, slab, worn highlights.
pub const FLOOR: Palette = [BLACK, SPACE, DUSK];
/// Brick faces of the walls and pillars: black mortar, bronze brick,
/// lit edges. No brick tone sits in the dead band where neither a
/// pellet's magenta nor its black keyline reaches 3:1.
pub const BRICK: Palette = [BLACK, BRONZE, COPPER];
/// The tops of walls and pillars, seen from above.
pub const CAP: Palette = [BRONZE, COPPER, SAND];
/// A gate's frame, and its glow while something is coming through.
pub const GATE: Palette = [BLACK, GREY, SILVER];
pub const GLOW: Palette = [MAROON, RED, GOLD];
/// The robot: gunmetal shade, silver plates, white lit plates: the
/// lightest body on the floor, 1.5:1 or more off every enemy and off a
/// pellet's rim and core in plain grey (`grey_pairs`).
pub const ROBOT: Palette = [GUNMETAL, SILVER, WHITE];
/// Its trim: visor, chest lamp, antenna and glints.
pub const TRIM: Palette = [BLUE, SKY, WHITE];
/// Its gun, and the turrets' barrels.
pub const GUN: Palette = [NAVY, GREY, SILVER];
/// The flash at the muzzle, and the robot's bolts.
pub const MUZZLE: Palette = [SCARLET, GOLD, WHITE];
pub const BOLT: Palette = [GOLD, CREAM, WHITE];
/// Slimes: a deep green jelly (darker than the robot's steel, so the
/// two stay apart for colour-blind players).
pub const SLIME: Palette = [SLATE, FOREST, GREEN];
/// A slime's eyes and gloss: pupils, a gloss streak, whites.
pub const GLOSS: Palette = [BLACK, LIME, WHITE];
/// A blob's eyes and gloss.
pub const JELLY_EYES: Palette = [BLACK, ICE, WHITE];
/// Drones: a red hover-eye under a steel rotor.
pub const DRONE: Palette = [MAROON, RED, SALMON];
pub const ROTOR: Palette = [GREY, SILVER, WHITE];
/// Splitting blobs and their bits: a violet jelly.
pub const BLOB: Palette = [INDIGO, LAVENDER, ICE];
/// Turrets: a copper plate and dome, lamps at the corners.
pub const TURRET: Palette = [UMBER, COPPER, CREAM];
pub const LAMP: Palette = [BLACK, RED, CREAM];
/// Brutes: teal armour, steel bolts and black cracks.
pub const BRUTE: Palette = [SLATE, TEAL, MINT];
pub const STEEL: Palette = [BLACK, SILVER, WHITE];
/// The brute's glowing core.
pub const CORE: Palette = [MAROON, RED, SALMON];
/// Turret shots: round, pulsing, white hot in the middle of a magenta
/// rim with a purple edge (darker than the robot's silver, so a pellet
/// over the robot still reads in grey).
pub const PELLET: Palette = [PURPLE, MAGENTA, WHITE];
/// Pickups: a gold frame round an inset of the power's colour with a
/// white sign (a bolt, three shots, a heart).
pub const PICKUP: Palette = [UMBER, GOLD, CREAM];
pub const RAPID: Palette = [BLUE, SKY, WHITE];
pub const TRIPLE: Palette = [SLATE, GREEN, WHITE];
pub const LIFE: Palette = [MAROON, RED, WHITE];
/// Banner plates.
pub const PLATE: Palette = [SLATE, TEAL, MINT];
/// The thumb pads' deck: a dim plate with a grip.
pub const DECK: Palette = [BLACK, SPACE, NIGHT];

/// The danger hues: only turret shots wear them (`check_reserved`).
#[cfg(test)]
pub const DANGER: [Rgb; 2] = [PURPLE, MAGENTA];

/// What things on the floor stand on: the slab tones. (The rules keep
/// enemies off the pillars; only shots fly over their brick, and
/// `SHOT_GROUNDS` holds those too.)
#[cfg(test)]
pub const GROUNDS: [Rgb; 3] = [BLACK, SPACE, DUSK];
/// Everything a turret's shot may fly over: the floor and the pillars.
#[cfg(test)]
pub const SHOT_GROUNDS: [Rgb; 6] = [BLACK, SPACE, DUSK, BRONZE, COPPER, SAND];

/// A pair the player must tell apart in plain grey: names and colours.
#[cfg(test)]
pub type GreyPair = (&'static str, Rgb, &'static str, Rgb);

/// The robot's plates against everything that kills it, for
/// `cvd::check_grey_pairs` (1.5:1 in plain grey). What the player has
/// to tell apart is "which one is me" in a crowd at the gates (the
/// robot's body against each enemy's body) and "is that shot on me"
/// (the body against a pellet's rim and its white core, since a pellet
/// is drawn over the robot). Rotors, bolts and lamps are a few pixels
/// of trim and do not count; the floor slabs are the grounds.
#[cfg(test)]
pub fn grey_pairs() -> Vec<GreyPair> {
    let robot = ROBOT[1];
    let mut pairs = vec![
        ("robot", robot, "slime", SLIME[1]),
        ("robot", robot, "drone", DRONE[1]),
        ("robot", robot, "blob", BLOB[1]),
        ("robot", robot, "turret", TURRET[1]),
        ("robot", robot, "brute", BRUTE[1]),
        ("robot", robot, "pellet edge", PELLET[0]),
        ("robot", robot, "pellet rim", PELLET[1]),
        ("robot", robot, "pellet core", PELLET[2]),
    ];
    pairs.extend(GROUNDS.iter().map(|&g| ("robot", robot, "floor", g)));
    pairs
}

/// The colour of points popping up at a multiplier: white, gold from x2,
/// lime from x4 (the hurry).
pub fn pop(multiplier: u32) -> Rgb {
    match multiplier {
        0 | 1 => WHITE,
        2 | 3 => GOLD,
        _ => LIME,
    }
}

/// A slime bursting: green goo, not fire.
pub const GOO: BlastTones = BlastTones {
    flash: [LIME, MINT, WHITE],
    hot: [GREEN, LIME, MINT],
    cool: [FOREST, GREEN, LIME],
    smoke: [SPACE, FOREST, GREEN],
    debris: [FOREST, GREEN, LIME],
    debris_cool: [SPACE, FOREST, GREEN],
};

/// A blob or bit bursting: violet jelly.
pub const JELLY: BlastTones = BlastTones {
    flash: [LAVENDER, ICE, WHITE],
    hot: [INDIGO, LAVENDER, ICE],
    cool: [DUSK, INDIGO, LAVENDER],
    smoke: [SPACE, DUSK, INDIGO],
    debris: [INDIGO, LAVENDER, ICE],
    debris_cool: [DUSK, INDIGO, LAVENDER],
};

/// The ARENA logo: letters graded cream to red, a deep violet outline
/// and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, SALMON, SALMON, SCARLET, SCARLET, RED, RED],
    outline: DEEP_VIOLET,
    shadow: BLACK,
};

/// Every named colour of every sub-palette, for the master check.
#[cfg(test)]
pub fn named() -> Vec<(&'static str, Rgb)> {
    let palettes: [(&str, Palette); 27] = [
        ("FLOOR", FLOOR),
        ("BRICK", BRICK),
        ("CAP", CAP),
        ("GATE", GATE),
        ("GLOW", GLOW),
        ("ROBOT", ROBOT),
        ("TRIM", TRIM),
        ("GUN", GUN),
        ("MUZZLE", MUZZLE),
        ("BOLT", BOLT),
        ("SLIME", SLIME),
        ("GLOSS", GLOSS),
        ("JELLY_EYES", JELLY_EYES),
        ("DRONE", DRONE),
        ("ROTOR", ROTOR),
        ("BLOB", BLOB),
        ("TURRET", TURRET),
        ("LAMP", LAMP),
        ("BRUTE", BRUTE),
        ("STEEL", STEEL),
        ("CORE", CORE),
        ("PELLET", PELLET),
        ("PICKUP", PICKUP),
        ("RAPID", RAPID),
        ("TRIPLE", TRIPLE),
        ("LIFE", LIFE),
        ("PLATE", PLATE),
    ];
    let mut all: Vec<(&str, Rgb)> = palettes
        .iter()
        .flat_map(|&(name, p)| p.into_iter().map(move |c| (name, c)))
        .collect();
    all.extend(DECK.map(|c| ("DECK", c)));
    for tones in [GOO, JELLY] {
        for p in [
            tones.flash,
            tones.hot,
            tones.cool,
            tones.smoke,
            tones.debris,
            tones.debris_cool,
        ] {
            all.extend(p.map(|c| ("BLAST", c)));
        }
    }
    all.extend(LOGO.rows.map(|c| ("LOGO", c)));
    all.push(("LOGO", LOGO.outline));
    all.push(("LOGO", LOGO.shadow));
    all
}
