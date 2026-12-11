//! Retro8 backdrop and deck palettes: the sky's bands by mood, the
//! stars, the planets, and each station's tile palettes.
//!
//! Owner: F5 (backdrop and decks), `plans/claude/skyfire-retro8.md`
//! phase 1.
//!
//! Everything here but the lights stays at or under the backdrop's
//! ceiling (the old DECK step 4 luminance, `backdrop_stays_in_its_set`):
//! the hulls and planets are the master's dark steps, the sky darker
//! still. Everything an enemy flies over is also at or under WINE's
//! luminance, so the dart's RED body keeps 3:1 on it (the dead band
//! between there and the BLACK keyline's 3:1 is left empty: no NIGHT,
//! SLATE, UMBER, RUST or STAR_FAR under the cast). No colour of the enemy bullets (MAGENTA, ORCHID, LAVENDER,
//! INDIGO, nor the pellet's RED and SALMON, nor PURPLE beside them) is
//! used anywhere here. Lights are square, at most 2 x 2, and steady or
//! slow-cycled ([`LIGHT_HOLD`]).

use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::*;
use sandbox_ui::pixel::{Dither, Palette};
use skyfire_core::Theme;

/// A station's tile palettes, three like a cartridge's background:
/// - `hull`: seam and shade, plate, lit lip;
/// - `glow`: seam, plate and the steady light (windows, tank, core);
/// - `lamp`: seam, lit lip and the light (the mast's beacon);
///
/// and `cycle`, the light's three steps, bright first, which beacons,
/// tanks and cores step through every [`LIGHT_HOLD`] steps (windows
/// keep the first).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tiles {
    pub hull: Palette,
    pub glow: Palette,
    pub lamp: Palette,
    pub cycle: [Rgb; 3],
}

impl Tiles {
    const fn new(hull: Palette, cycle: [Rgb; 3]) -> Self {
        Tiles {
            hull,
            glow: [hull[0], hull[1], cycle[0]],
            lamp: [hull[0], hull[2], cycle[0]],
            cycle,
        }
    }

    /// The glow or lamp palette with the light at `step` of its cycle.
    pub fn lit(self, palette: Palette, step: usize) -> Palette {
        [palette[0], palette[1], self.cycle[step % 3]]
    }
}

/// Steps a cycled light holds each of its three colours (2.5 changes a
/// second at 60 steps a second: a slow pulse, never a flash).
pub const LIGHT_HOLD: u64 = 24;

/// The outpost: dark blue steel, cool white-blue lights.
const OUTPOST: Tiles = Tiles::new([SPACE, DUSK, MIDNIGHT], [SKY, AZURE, BLUE]);
/// The refinery: ember plate, wine lips, amber lights.
const REFINERY: Tiles = Tiles::new([SPACE, EMBER, WINE], [GOLD, SAND, BROWN]);
/// The fortress: violet-black, sea-green lights.
const FORTRESS: Tiles = Tiles::new([SPACE, DEEP_VIOLET, WINE], [MINT, ICE, TEAL]);

/// The same stations a step darker: the field under a boss.
const OUTPOST_DIM: Tiles = Tiles::new([BLACK, SPACE, DUSK], OUTPOST.cycle);
const REFINERY_DIM: Tiles = Tiles::new([BLACK, SPACE, EMBER], REFINERY.cycle);
const FORTRESS_DIM: Tiles = Tiles::new([BLACK, DUSK, DEEP_VIOLET], FORTRESS.cycle);

/// The tile palettes of each kind of station.
pub const fn tiles(theme: Theme) -> Tiles {
    match theme {
        Theme::Outpost => OUTPOST,
        Theme::Refinery => REFINERY,
        Theme::Fortress => FORTRESS,
    }
}

/// The tile palettes of each kind of station under a boss (`dim`) or
/// not.
pub const fn tiles_lit(theme: Theme, dim: bool) -> Tiles {
    match (theme, dim) {
        (_, false) => tiles(theme),
        (Theme::Outpost, true) => OUTPOST_DIM,
        (Theme::Refinery, true) => REFINERY_DIM,
        (Theme::Fortress, true) => FORTRESS_DIM,
    }
}

/// A distant planet's colours (shade, body, lit cap) over each station:
/// an ice moon, a red world, a violet giant.
pub const fn planet(theme: Theme) -> Palette {
    match theme {
        Theme::Outpost => [SPACE, DUSK, MIDNIGHT],
        Theme::Refinery => [SPACE, EMBER, WINE],
        Theme::Fortress => [SPACE, DUSK, DEEP_VIOLET],
    }
}

/// The sky's mood:
/// - `bands`: up to four flat bands, top to bottom (decision 4), each
///   seam dithered over `SEAM_ROWS` rows (`game::draw::retro8::backdrop`);
/// - `boss`: the same a step darker, under a boss;
/// - `core` and `edge`: the nebula's;
/// - `far`: the far stars;
/// - `haze`: a dither on the field's sides, at its outer level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub bands: [Rgb; 4],
    pub boss: [Rgb; 4],
    pub core: Rgb,
    pub edge: Rgb,
    pub far: Rgb,
    pub haze: Option<(Rgb, Dither)>,
}

/// Where each band starts, in 20ths of the field's height from the top:
/// thin at the top, wide at the bottom where the fighter flies.
pub const BAND_TOPS: [i32; 4] = [0, 3, 7, 12];

/// Calm (danger 0 to 2), tense (3 to 5), hot (6 to 8) and fury (9 and
/// 10): deep blue, violet, wine, ember, each warmer; fury's glow sits
/// in its second band, a fire under a dark red top.
pub const SKIES: [Sky; 4] = [
    Sky {
        bands: [MIDNIGHT, DUSK, SPACE, SPACE],
        boss: [DUSK, SPACE, SPACE, SPACE],
        core: MIDNIGHT,
        edge: DUSK,
        far: STAR_FAR,
        haze: None,
    },
    Sky {
        bands: [DEEP_VIOLET, DUSK, SPACE, SPACE],
        boss: [DUSK, SPACE, SPACE, SPACE],
        core: MIDNIGHT,
        edge: DEEP_VIOLET,
        far: STAR_FAR,
        haze: Some((DUSK, Dither::Quarter)),
    },
    Sky {
        bands: [WINE, DEEP_VIOLET, DUSK, SPACE],
        boss: [DEEP_VIOLET, DUSK, SPACE, SPACE],
        core: WINE,
        edge: DEEP_VIOLET,
        far: DIM,
        haze: Some((DEEP_VIOLET, Dither::Quarter)),
    },
    Sky {
        bands: [EMBER, WINE, DEEP_VIOLET, DUSK],
        boss: [EMBER, DEEP_VIOLET, DUSK, SPACE],
        core: WINE,
        edge: EMBER,
        far: DIM,
        haze: Some((WINE, Dither::Half)),
    },
];
