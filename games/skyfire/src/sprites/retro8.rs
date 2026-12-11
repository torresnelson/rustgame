//! Skyfire's retro 8-bit art (`plans/claude/skyfire-retro8.md`,
//! decision 1 (a): the layered cartridge). Every sprite is one or two
//! `.abc` layers ([`SpriteLayer`]) of three master colours plus clear,
//! drawn as one actor ([`Layers`]: one keyline round the union, flips
//! and flashes together), one art px a field px at render scale 1.
//! Bosses are built like background tiles: whole 8 x 8 cells, at most
//! two tile sub-palettes.
//!
//! One module per art family, each owned by one phase 1 agent (F1 to
//! F7) so no two agents share a file. Each family exports:
//! - `ALL`: its registry of [`Entry`]s (name, [`Class`], frames of
//!   layers, and the hi-bit art each stands for);
//! - `DRAFTS`: the names of entries still holding a phase 0 script
//!   draft (a downsample of the hi-bit art), to be redrawn by hand.
//!   `game::tests::retro8::no_drafts_left` fails while any is left; it
//!   is `#[ignore]` until phase 2 (integration).
//!
//! The phase 0 base is the 15d6c57 set, the last 8-bit art, restored
//! as it was.

// The registries' budgets, drafts and lookups are read by the tests
// and the preview sheets; the game reads more of them as the phase 1
// families draw from them, and all once phase 2 wires the look in.
#![cfg_attr(not(test), allow(dead_code))]

use sandbox_ui::pixel::{Layers, SpriteLayer};

/// Frames of one layer each: `.abc` rows in one palette, at the
/// actor's top-left.
macro_rules! plain {
    ($palette:expr; $($rows:expr),+ $(,)?) => {
        &[$(&[sandbox_ui::pixel::SpriteLayer::new(&$rows, $palette, (0, 0))]),+]
    };
}

pub mod bosses;
pub mod cast;
pub mod field;
pub mod fx;
pub mod marks;
pub mod scene;
pub mod screens;

/// What an asset is, for its layer and colour budget
/// (`plans/claude/skyfire-retro8.md`, option A).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Enemy bullets and mines: one layer.
    Bullet,
    /// The player's shots: one layer.
    Shot,
    /// Pods and pickups: one layer plus the letter.
    Pickup,
    /// Small enemies and the escort: up to two layers.
    Small,
    /// The fighter: two layers (the flame is its own effect).
    Ship,
    /// Big enemies: up to two layers.
    Big,
    /// A boss hull: whole 8 x 8 tiles in at most two tile sub-palettes.
    Hull,
    /// A boss part on its socket: up to two layers.
    Part,
    /// An icon (items, HUD, nodes, hangar): one layer.
    Icon,
    /// A mark (sigils, tags, lamps, pips, crowns): a plate and a glyph.
    Mark,
    /// A station tile, 8 x 8: one layer in its station's palette.
    Tile,
    /// An effect (flames, blasts, debris, shards).
    Effect,
}

/// The most layers and distinct colours (BLACK not counted) an actor of
/// a class may have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    pub layers: usize,
    pub colors: usize,
}

impl Class {
    pub const fn budget(self) -> Budget {
        let (layers, colors) = match self {
            Class::Bullet | Class::Shot | Class::Icon | Class::Tile => (1, 3),
            Class::Pickup => (2, 5),
            Class::Small => (2, 5),
            Class::Ship | Class::Big | Class::Hull | Class::Part => (2, 6),
            Class::Mark | Class::Effect => (2, 5),
        };
        Budget { layers, colors }
    }
}

/// One frame of an actor: its layers, bottom first.
pub type Actor = &'static [SpriteLayer<'static>];

/// A registered asset.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub name: &'static str,
    pub class: Class,
    /// Its frames (poses, beats, states), each a stack of layers.
    pub frames: &'static [Actor],
    /// The hi-bit art it stands for, frame for frame (frame `i` of the
    /// hi-bit art draws as frame `i` here, wrapping): how the shared
    /// drawing helpers find the retro8 art for hi-bit rows ([`twin`]).
    pub twin: &'static [&'static [&'static str]],
}

impl Entry {
    /// Frame `frame` (wrapping) as one actor.
    pub fn layers(&self, frame: usize) -> Layers<'static> {
        Layers::new(self.frames[frame % self.frames.len().max(1)])
    }

    /// Its size in art px (the first frame's).
    pub fn size(&self) -> (i32, i32) {
        self.layers(0).size()
    }
}

/// Every family's registry, by family module name.
pub fn families() -> [(&'static str, &'static [Entry]); 7] {
    [
        ("field", field::ALL),
        ("cast", cast::ALL),
        ("bosses", bosses::ALL),
        ("fx", fx::ALL),
        ("scene", scene::ALL),
        ("marks", marks::ALL),
        ("screens", screens::ALL),
    ]
}

/// Every entry still holding a script draft, across the families.
pub fn drafts() -> Vec<&'static str> {
    [
        field::DRAFTS,
        cast::DRAFTS,
        bosses::DRAFTS,
        fx::DRAFTS,
        scene::DRAFTS,
        marks::DRAFTS,
        screens::DRAFTS,
    ]
    .concat()
}

/// The retro8 entry and frame that stand for the hi-bit art `rows`, if
/// any family registered one.
pub fn twin(rows: &[&str]) -> Option<(&'static Entry, usize)> {
    families().into_iter().find_map(|(_, all)| {
        all.iter().find_map(|entry| {
            let i = entry
                .twin
                .iter()
                .position(|t| t.len() == rows.len() && t.first() == rows.first() && *t == rows)?;
            Some((entry, i))
        })
    })
}

/// The entry called `name` in any family (sheets and tests).
pub fn find(name: &str) -> Option<&'static Entry> {
    families()
        .into_iter()
        .find_map(|(_, all)| all.iter().find(|e| e.name == name))
}
