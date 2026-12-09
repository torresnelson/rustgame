//! Skyfire's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): sprites take three of them each
//! ([`Palette`]: dark, mid, light, plus clear), and each kind of station
//! has a tile palette of two such sub-palettes ([`Tiles`]). Everything is
//! lit from the top left.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::*;
use sandbox_ui::pixel::{Dither, Logo};
use skyfire_core::{BossKind, Elite, Family, Node, SECOND_FORM_ZONE, Theme};

pub use sandbox_ui::pixel::Palette;
pub use sandbox_ui::pixel::palette::flash;

/// The thin dark outline round every threat, pickup and the ship, so
/// they read over any station plate: no hull tone sits where both a
/// sprite's body and this line fall under 3:1 against it.
pub const KEYLINE: Rgb = BLACK;

pub const SHIP: Palette = [BLUE, SILVER, WHITE];
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
/// The flame above the QUICK line: all gold and white.
pub const FLAME_QUICK: Palette = [GOLD, CREAM, WHITE];
pub const DART: Palette = [MAROON, RED, SALMON];
pub const SWEEPER: Palette = [FOREST, LEAF, LIME];
pub const GUNSHIP: Palette = [SLATE, TEAL, MINT];
pub const TURRET: Palette = [BLACK, SCARLET, CREAM];
/// A mine layer: copper, so its body stands off its black keyline.
pub const LAYER: Palette = [RUST, COPPER, SAND];
pub const HUNTER: Palette = [BLACK, MAGENTA, ORCHID];
/// A mine: a copper spiked ball round a white core (rim, body, core of
/// its ramp art, `sprites::hibit_field::MINE`).
#[cfg(test)]
pub const MINE: Palette = [
    sandbox_ui::pixel::ramp::COPPER[2],
    sandbox_ui::pixel::ramp::COPPER[5],
    sandbox_ui::pixel::ramp::WHITE,
];
/// An elite's outline is the mid colour.
pub const ELITE: Palette = [INDIGO, LAVENDER, WHITE];
/// Marked enemies, which drop an item.
pub const MARKED: Palette = [BROWN, GOLD, CREAM];
/// The gun pods by family: the FAN gold, the RAY blue, the HOUND silver,
/// the colours of their shots. (The FAN's keeps the spread pod's name,
/// whose place it takes; its rim is umber, not the QUICK line's brown.)
/// The RAY's body is the bolt's deep blue, not the S pod's sky, and the
/// B pod is bronze, not the F pod's gold: no two pods share a body.
pub const ITEM_SPREAD: Palette = [UMBER, GOLD, CREAM];
pub const GUN_RAY: Palette = [NAVY, BLUE, SKY];
pub const GUN_HOUND: Palette = [SLATE, SILVER, WHITE];
pub const ITEM_SHIELD: Palette = [NAVY, SKY, WHITE];
/// The B pod and the bomb icons: bronze, apart from the FAN pod's gold.
pub const ITEM_BOMB: Palette = [UMBER, BRONZE, SAND];
/// An enemy pellet: a ROSE rim and body round a white core (rim, body,
/// core of its ramp art, `sprites::hibit_field::PELLET`). Pink, which
/// no other sprite wears (rule B4); shape, core, keyline and blink carry
/// it where colour cannot (B5).
#[cfg(test)]
pub const PELLET: Palette = [
    sandbox_ui::pixel::ramp::ROSE[3],
    sandbox_ui::pixel::ramp::ROSE[5],
    sandbox_ui::pixel::ramp::WHITE,
];
/// The ship's shots: twin bolts, gold edges round a white core. The
/// FAN's, and every shot no gun family fired (wing pods, drones,
/// shards).
pub const BOLT: Palette = [SAND, GOLD, WHITE];
/// The RAY's long bolts: a blue tail, a sky body, a white tip (the
/// lance's beam colours: cool reads "passes through").
pub const RAY: Palette = [BLUE, SKY, WHITE];
/// The HOUND's darts: neutral silver, so the three guns read gold, blue
/// and grey, apart under colour blindness and from the green sweepers.
pub const HOUND: Palette = [GREY, SILVER, WHITE];
/// A plated heavy's rim along its underside: a cool metal line that
/// leaves the threat's own warm colours as they are.
pub const PLATE_RIM: Rgb = SILVER;
/// A plated hit's sparks: white, then silver and grey as they fade.
pub const SPARK: Palette = [GREY, SILVER, WHITE];

/// A gun pod's colours by its family.
pub fn gun_pod(family: Family) -> Palette {
    match family {
        Family::Fan => ITEM_SPREAD,
        Family::Ray => GUN_RAY,
        Family::Hound => GUN_HOUND,
    }
}

/// A gun's name in text (the swap callout, the pause box): its shots'
/// mid colour, light enough to read on black (the RAY pod's blue is
/// not).
pub fn gun_text(family: Family) -> Rgb {
    shot(Some(family))[1]
}

/// The colours of a shot fired by `family` (`None`: not the gun's).
pub fn shot(family: Option<Family>) -> Palette {
    match family {
        Some(Family::Ray) => RAY,
        Some(Family::Hound) => HOUND,
        Some(Family::Fan) | None => BOLT,
    }
}
pub const PORT: Palette = [MAROON, SCARLET, CREAM];
pub const FIRE: Palette = [BLACK, SCARLET, GOLD];
pub const SHIELD: Palette = [BLUE, SKY, WHITE];
/// The shield's slot at the field's foot with none held, on a late lap.
pub const SHIELD_EMPTY: Palette = [MIDNIGHT, DUSK, DUSK];
pub const BOMB_ICON: Palette = ITEM_BOMB;

/// The item icons: each item keeps its own colours everywhere.
pub const FUSION: Palette = [UMBER, GOLD, CREAM];
pub const COOLANT: Palette = [NAVY, AZURE, ICE];
pub const HEAVY: Palette = [SLATE, GREY, SILVER];
pub const NEEDLE: Palette = [FOREST, LEAF, LIME];
pub const SHATTER: Palette = [MAROON, SCARLET, SALMON];
pub const SEEKER: Palette = [PURPLE, MAGENTA, ORCHID];
pub const PULSE: Palette = [BLUE, SKY, ICE];
pub const DILATOR: Palette = [INDIGO, LAVENDER, WHITE];
/// The lance's icon and its beam.
pub const LANCE: Palette = [NAVY, SKY, WHITE];
/// The decoy's icon and the decoy itself.
pub const DECOY: Palette = [BROWN, GOLD, WHITE];
pub const MISSILE: Palette = [RUST, RED, WHITE];
pub const RAIL: Palette = [SLATE, TEAL, MINT];
pub const DEFLECTOR: Palette = [BLUE, AZURE, ICE];
pub const WING: Palette = [GREY, SILVER, WHITE];
pub const DRONE_ICON: Palette = [FOREST, GREEN, MINT];
pub const AFTERBURNER: Palette = [RUST, COPPER, GOLD];
pub const MICRO: Palette = [DEEP_VIOLET, INDIGO, LAVENDER];
pub const ARC: Palette = [NAVY, AZURE, WHITE];
pub const THERMITE: Palette = [RUST, SCARLET, GOLD];
pub const PLATING: Palette = [UMBER, BROWN, SAND];
pub const OVERCLOCK: Palette = [MAROON, MAGENTA, ORCHID];
pub const PHASE: Palette = [PURPLE, ORCHID, WHITE];
pub const SALVAGE: Palette = [UMBER, COPPER, SAND];
pub const SCANNER: Palette = [FOREST, TEAL, LIME];
pub const SPARE: Palette = [SLATE, GREY, GOLD];
pub const MAGNET: Palette = [MAROON, RED, SILVER];

/// The cargo freighter, scrap, and the escort drones (the fighter's
/// colours).
pub const FREIGHTER: Palette = [UMBER, COPPER, CREAM];
pub const SCRAP: Palette = [RUST, SAND, WHITE];
pub const DRONE: Palette = SHIP;

/// The curses' icons: sickly violets and greens, so they read as cursed.
pub const GLASS: Palette = [DEEP_VIOLET, LAVENDER, WHITE];
pub const HOT_CORE: Palette = [MAROON, MAGENTA, LIME];
pub const MARKET: Palette = [DEEP_VIOLET, PURPLE, LIME];

/// The services' icons.
pub const REFIT: Palette = [TEAL, MINT, WHITE];
pub const REFILL: Palette = [RUST, GOLD, CREAM];

/// A route card's icon by its node: fights warm, docks cool or gold.
pub fn node(node: Node) -> Palette {
    match node {
        Node::Normal => [MAROON, RED, SALMON],
        Node::Hard => [RUST, SCARLET, GOLD],
        Node::Nest => [FOREST, LEAF, LIME],
        Node::Treasure => [UMBER, GOLD, CREAM],
        Node::Shop => [SLATE, TEAL, MINT],
        Node::Derelict => [SLATE, GREY, SILVER],
        Node::Repair => [NAVY, AZURE, SKY],
        Node::Boss => [PURPLE, MAGENTA, ORCHID],
    }
}

/// A dock's exit beacon: a green landing ring.
pub const BEACON: Palette = [FOREST, GREEN, LIME];

/// An item pod by its item's quality (1 to 3): grey hull, its lights
/// blue, gold or red.
pub fn pod(quality: u8) -> Palette {
    let light = match quality {
        0 | 1 => SKY,
        2 => GOLD,
        _ => SALMON,
    };
    [SLATE, GREY, light]
}

/// The band behind an item's name when it is taken: framed in the
/// pods' gold (round ten), not the fortress deck's lavender seams.
pub const ITEM_BANNER: Palette = [MIDNIGHT, BROWN, GOLD];

/// The WARNING plate over a `theme`'s deck: maroon with the hull's
/// mid tone, a red rim.
pub fn warning_plate(theme: Theme) -> Palette {
    [MAROON, tiles(theme).hull[1], RED]
}

/// A station's tile palette: the hull's colours and its lights (the
/// glow: the hull's dark and mid tones, the light itself), each a
/// sub-palette of three. Only a light's own pixels are bright: square,
/// at most 2 x 2 and steady (rule B7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tiles {
    pub hull: Palette,
    pub glow: Palette,
}

/// The tile palette of each kind of station. A station is scenery far
/// below: quiet mid-tone decks, never in the brightness band where
/// neither a threat's body nor its [`KEYLINE`] stands 3:1 off the plate
/// (about 0.024 to 0.10 WCAG luminance: `SLATE`, `RUST`, `UMBER`,
/// `INDIGO`, `NAVY`), and never as bright as the threats themselves.
pub fn tiles(theme: Theme) -> Tiles {
    match theme {
        // Gunmetal plates, dark seams, cyan windows.
        Theme::Outpost => Tiles {
            hull: [MIDNIGHT, GUNMETAL, GREY],
            glow: [MIDNIGHT, GUNMETAL, SKY],
        },
        // Bronze plates, amber lights.
        Theme::Refinery => Tiles {
            hull: [WINE, BRONZE, COPPER],
            glow: [WINE, BRONZE, GOLD],
        },
        // Dark violet armour, lavender rims, cold cyan core light.
        Theme::Fortress => Tiles {
            hull: [BLACK, DEEP_VIOLET, LAVENDER],
            glow: [BLACK, DEEP_VIOLET, ICE],
        },
    }
}

/// An elite's pip: grey for armour, blue for a ward, red for a gunner.
pub fn elite(elite: Elite) -> Palette {
    match elite {
        Elite::Armoured => [SLATE, SILVER, WHITE],
        Elite::Shielded => [NAVY, SKY, WHITE],
        Elite::Gunner => [MAROON, RED, SALMON],
    }
}

/// A boss's armour by its kind, a colour apart from its station's hull.
pub fn boss(kind: BossKind, theme: Theme) -> Palette {
    match (kind, theme) {
        (BossKind::Core, Theme::Outpost) => [BLACK, MAROON, SALMON],
        (BossKind::Core, Theme::Refinery) => [BLACK, BLUE, ICE],
        (BossKind::Core, Theme::Fortress) => [BLACK, PURPLE, ORCHID],
        (BossKind::Carrier, Theme::Outpost) => [BLACK, TEAL, MINT],
        (BossKind::Carrier, Theme::Refinery) => [BLACK, FOREST, LIME],
        (BossKind::Carrier, Theme::Fortress) => [BLACK, RUST, SAND],
        (BossKind::Lancer, Theme::Outpost) => [BLACK, PURPLE, LAVENDER],
        (BossKind::Lancer, Theme::Refinery) => [BLACK, MAROON, SALMON],
        (BossKind::Lancer, Theme::Fortress) => [BLACK, TEAL, MINT],
    }
}

/// A boss's second form (lap 2 on): angry warm armour by its kind,
/// whatever the station.
pub fn boss_mk2(kind: BossKind) -> Palette {
    match kind {
        BossKind::Core => [RUST, SCARLET, SALMON],
        BossKind::Carrier => [MAROON, RED, SALMON],
        BossKind::Lancer => [UMBER, COPPER, SAND],
    }
}

/// The armour of a boss of `kind` met over `theme` on lap `lap`.
pub fn boss_armour(kind: BossKind, theme: Theme, lap: u32) -> Palette {
    if lap >= SECOND_FORM_ZONE {
        boss_mk2(kind)
    } else {
        boss(kind, theme)
    }
}

/// A distant planet's colours (dark, mid, lit) over each station: dim
/// ramp steps under the backdrop's ceiling (DECK step 4), so nothing
/// far away outshines what flies.
pub fn planet(theme: Theme) -> Palette {
    use sandbox_ui::pixel::ramp::{BRONZE as BRONZE_RAMP, MIST, NEBULA};
    match theme {
        Theme::Outpost => [NEBULA[1], NEBULA[3], NEBULA[5]],
        Theme::Refinery => [BRONZE_RAMP[0], BRONZE_RAMP[1], BRONZE_RAMP[2]],
        Theme::Fortress => [MIST[1], MIST[2], MIST[3]],
    }
}

/// The SKYFIRE logo: chunky letters graded cream to copper from the
/// top, a maroon outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, GOLD, GOLD, SAND, COPPER, COPPER],
    outline: MAROON,
    shadow: BLACK,
};

/// The sky's mood, which warms with the live danger: the nebula's core
/// and edge, the far stars, and a dithered haze on the field's sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub core: Rgb,
    pub edge: Rgb,
    pub far: Rgb,
    pub haze: Option<(Rgb, Dither)>,
}

/// Calm (danger 0 to 2), tense (3 to 5), hot (6 to 8) and fury (9 and
/// 10): deep blue, violet, wine, ember.
pub const SKIES: [Sky; 4] = [
    Sky {
        core: MIDNIGHT,
        edge: DUSK,
        far: STAR_FAR,
        haze: None,
    },
    Sky {
        core: DEEP_VIOLET,
        edge: DUSK,
        far: STAR_FAR,
        haze: Some((DUSK, Dither::Quarter)),
    },
    Sky {
        core: WINE,
        edge: DEEP_VIOLET,
        far: DIM,
        haze: Some((DEEP_VIOLET, Dither::Quarter)),
    },
    Sky {
        core: EMBER,
        edge: WINE,
        far: DIM,
        haze: Some((WINE, Dither::Half)),
    },
];

/// The sky's mood (an index into [`SKIES`]) at danger `d`.
pub fn mood(d: u32) -> usize {
    match d {
        0..=2 => 0,
        3..=5 => 1,
        6..=8 => 2,
        _ => 3,
    }
}

// The hangar (`game::draw::hangar`).

/// A lit bay's sign plate and a panel's head: cool light, "yours".
pub const SIGN_LIT: Palette = [NAVY, BLUE, SKY];
/// The bay with the keyboard's focus.
pub const SIGN_FOCUS: Palette = [BLUE, SKY, WHITE];
/// A shut bay's sign: dark, its name dim.
pub const SIGN_SHUT: Palette = [BLACK, DUSK, NIGHT];
/// CHART's and DAILY's icons, LOG's bars.
pub const ICON_COOL: Palette = [GREY, SKY, WHITE];
/// MEDALS' icon (until the rack is full) and SETUP's speaker.
pub const ICON_METAL: Palette = [GREY, SILVER, WHITE];
/// An earned medal, the full rack, the pinned goal's flag.
pub const MEDAL_GOLD: Palette = [BROWN, GOLD, CREAM];
/// A heat's beacon over the launch door, lit (lamp, glint) or not.
pub const BEACON_ON: [Rgb; 2] = [SCARLET, SALMON];
pub const BEACON_OFF: [Rgb; 2] = [NIGHT, DIM];
/// LOG's bars.
pub const ICON_BARS: Palette = [NAVY, SKY, WHITE];
/// The win marks on the launch deck.
pub const WIN_MARK: Palette = [NAVY, SKY, WHITE];

pub mod field_ramps;

#[cfg(test)]
mod tests;
