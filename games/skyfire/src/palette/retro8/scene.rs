//! Retro8 backdrop and deck palettes: the sky's bands by mood, the
//! stars, the planet, and each station's tile palette.
//!
//! Owner: F5 (backdrop and decks), `plans/claude/skyfire-retro8.md`
//! phase 1.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::*;
use sandbox_ui::pixel::{Dither, Palette};
use skyfire_core::Theme;

/// A station's tile palette: the hull's colours and the glow of its
/// windows and lights, each a sub-palette of three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tiles {
    pub hull: Palette,
    pub glow: Palette,
}

/// The tile palette of each kind of station (15d6c57).
pub fn tiles(theme: Theme) -> Tiles {
    match theme {
        Theme::Outpost => Tiles {
            hull: [MIDNIGHT, GUNMETAL, GREY],
            glow: [MIDNIGHT, AZURE, SKY],
        },
        Theme::Refinery => Tiles {
            hull: [WINE, BRONZE, COPPER],
            glow: [WINE, BROWN, GOLD],
        },
        Theme::Fortress => Tiles {
            hull: [BLACK, DEEP_VIOLET, LAVENDER],
            glow: [MIDNIGHT, SKY, ICE],
        },
    }
}

/// A distant planet's colours (dark, mid, lit) over each station.
pub fn planet(theme: Theme) -> Palette {
    match theme {
        Theme::Outpost => [MIDNIGHT, INDIGO, LAVENDER],
        Theme::Refinery => [UMBER, RUST, SAND],
        Theme::Fortress => [SLATE, TEAL, MINT],
    }
}

/// The sky's mood: up to four flat bands top to bottom (decision 4),
/// the nebula's core and edge, the far stars, and a dithered haze on
/// the field's sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub bands: [Rgb; 4],
    pub core: Rgb,
    pub edge: Rgb,
    pub far: Rgb,
    pub haze: Option<(Rgb, Dither)>,
}

/// Calm (danger 0 to 2), tense (3 to 5), hot (6 to 8) and fury (9 and
/// 10): deep blue, violet, wine, ember (15d6c57's moods, banded).
pub const SKIES: [Sky; 4] = [
    Sky {
        bands: [SPACE, SPACE, DUSK, DUSK],
        core: MIDNIGHT,
        edge: DUSK,
        far: STAR_FAR,
        haze: None,
    },
    Sky {
        bands: [SPACE, DUSK, DUSK, DEEP_VIOLET],
        core: DEEP_VIOLET,
        edge: DUSK,
        far: STAR_FAR,
        haze: Some((DUSK, Dither::Quarter)),
    },
    Sky {
        bands: [SPACE, DUSK, DEEP_VIOLET, WINE],
        core: WINE,
        edge: DEEP_VIOLET,
        far: DIM,
        haze: Some((DEEP_VIOLET, Dither::Quarter)),
    },
    Sky {
        bands: [SPACE, DEEP_VIOLET, WINE, EMBER],
        core: EMBER,
        edge: WINE,
        far: DIM,
        haze: Some((WINE, Dither::Half)),
    },
];
