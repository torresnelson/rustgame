//! Skyfire's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): sprites take three of them each
//! ([`Palette`]: dark, mid, light, plus clear), and each kind of station
//! has a tile palette of two such sub-palettes ([`Tiles`]). Everything is
//! lit from the top left.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::*;
use sandbox_ui::pixel::{Dither, Logo, ramp};
use skyfire_core::{BossKind, Elite, Family, Node, SECOND_FORM_ZONE, Theme};

pub use sandbox_ui::pixel::Palette;
pub use sandbox_ui::pixel::palette::flash;

/// The thin dark outline round every threat, pickup and the ship, so
/// they read over any station plate: no hull tone sits where both a
/// sprite's body and this line fall under 3:1 against it.
pub const KEYLINE: Rgb = BLACK;

pub const SHIP: Palette = [BLUE, SILVER, WHITE];
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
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
/// A plated hit's sparks: white, then STEEL's light steps as they fade.
pub const SPARK: Palette = [
    sandbox_ui::pixel::ramp::STEEL[4],
    sandbox_ui::pixel::ramp::STEEL[6],
    sandbox_ui::pixel::ramp::WHITE,
];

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

pub const PULSE: Palette = [BLUE, SKY, ICE];
/// The lance's icon and its beam.
pub const LANCE: Palette = [NAVY, SKY, WHITE];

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

/// The SKYFIRE logo (hi-bit, spec section 7): chunky letters graded
/// through the gold ramp's steps 7 to 3 from the top, a dark gold
/// keyline and a black drop shadow; `game::draw` sweeps a sheen over it.
pub const LOGO: Logo = Logo {
    rows: [
        ramp::GOLD[7],
        ramp::GOLD[6],
        ramp::GOLD[6],
        ramp::GOLD[5],
        ramp::GOLD[4],
        ramp::GOLD[4],
        ramp::GOLD[3],
    ],
    outline: ramp::GOLD[0],
    shadow: BLACK,
};

/// The sky's mood, which warms with the live danger: its line colours
/// top to bottom (the whole field's gradient, `scene_ramps`), the
/// nebula's core and edge, the far stars, and a dithered haze on the
    pub rows: [Rgb; 5],
/// field's sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub core: Rgb,
    pub edge: Rgb,
    pub far: Rgb,
    pub haze: Option<(Rgb, Dither)>,
}

/// Calm (danger 0 to 2), tense (3 to 5), hot (6 to 8) and fury (9 and
        rows: scene_ramps::SKY_CALM,
/// 10): deep blue, violet, wine, ember.
pub const SKIES: [Sky; 4] = [
    Sky {
        core: MIDNIGHT,
        edge: DUSK,
        far: STAR_FAR,
        rows: scene_ramps::SKY_TENSE,
        haze: None,
    },
    Sky {
        core: DEEP_VIOLET,
        edge: DUSK,
        far: STAR_FAR,
        rows: scene_ramps::SKY_HOT,
        haze: Some((DUSK, Dither::Quarter)),
    },
    Sky {
        core: WINE,
        edge: DEEP_VIOLET,
        far: DIM,
        rows: scene_ramps::SKY_FURY,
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
pub mod scene_ramps;

pub mod cast_ramps;
pub mod field_ramps;

#[cfg(test)]
mod tests;
