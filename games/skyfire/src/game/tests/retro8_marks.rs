//! Tests of the marks and icons in the retro 8-bit look: item and HUD
//! icons, nodes, hangar icons, sigils, the lamp, crown, pips and the
//! SURGE band.
//!
//! Owner: F6, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (sigil budget, readable at scale 1) go here; the registry
//! rules every family shares are in `retro8.rs`.

use super::retro8::family_draws;
use crate::game::draw::RENDER_SCALE;
use crate::palette::retro8::marks as pal;
use crate::sprites::hibit_marks::{PIP_ROW, PIP_SLOTS, SIGIL_FINE};
use crate::sprites::retro8::marks::{self as art, ALL, DRAFTS};
use crate::sprites::retro8::{Class, Entry, find};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::{self as master, BLACK, contrast};
use sandbox_ui::pixel::{Layers, Palette, SpriteLayer};
use skyfire_core::{Item, Node, Tint};

/// The four colours only enemy bullets wear (rule B4).
const BULLET_HUES: [Rgb; 4] = [
    master::MAGENTA,
    master::ORCHID,
    master::LAVENDER,
    master::INDIGO,
];

const FRACTURES: [&str; 4] = ["CROWDED", "HEAVY_SKY", "SECOND_WIND", "THIN_HULL"];
const SYNERGIES: [&str; 6] = [
    "SKEWER",
    "PACK",
    "HALO",
    "FORK_STORM",
    "WILDFIRE",
    "BACKLASH",
];

fn entry(name: &str) -> &'static Entry {
    find(name).unwrap_or_else(|| panic!("{name} is not registered"))
}

/// The px a frame inks (any layer), as a set of `(x, y)`.
fn mask(frame: &[SpriteLayer]) -> Vec<(i32, i32)> {
    let mut px = Vec::new();
    for layer in frame {
        for (y, row) in layer.sprite.rows.iter().enumerate() {
            for (x, b) in row.bytes().enumerate() {
                let p = (x as i32 + layer.at.0, y as i32 + layer.at.1);
                if b != b'.' && !px.contains(&p) {
                    px.push(p);
                }
            }
        }
    }
    px.sort_unstable();
    px
}

/// The px in one mask and not the other, both ways.
fn differ(a: &[(i32, i32)], b: &[(i32, i32)]) -> usize {
    a.iter().filter(|p| !b.contains(p)).count() + b.iter().filter(|p| !a.contains(p)).count()
}

/// The inked box of a mask: its width and height.
fn extent(px: &[(i32, i32)]) -> (i32, i32) {
    let xs = px.iter().map(|p| p.0);
    let ys = px.iter().map(|p| p.1);
    let w = xs.clone().max().unwrap_or(0) - xs.min().unwrap_or(0) + 1;
    let h = ys.clone().max().unwrap_or(0) - ys.min().unwrap_or(0) + 1;
    (w, h)
}

/// WCAG relative luminance (via `contrast` against black).
fn lum(c: Rgb) -> f32 {
    contrast(c, BLACK) * 0.05 - 0.05
}

#[test]
fn marks_entries_draw_in_their_boxes() {
    family_draws(ALL);
}

#[test]
fn every_draft_is_hand_finished() {
    assert_eq!(DRAFTS, &[] as &[&str]);
}

#[test]
fn no_mark_wears_a_bullet_hue() {
    for e in ALL {
        for frame in e.frames {
            for color in Layers::new(frame).colors() {
                assert!(!BULLET_HUES.contains(&color), "{} wears {color:?}", e.name);
            }
        }
    }
    let mut palettes: Vec<Palette> = Item::ALL.iter().map(|&i| pal::icon(i)).collect();
    palettes.extend(
        [
            Node::Normal,
            Node::Hard,
            Node::Nest,
            Node::Treasure,
            Node::Shop,
            Node::Derelict,
            Node::Repair,
            Node::Beacon,
            Node::Boss,
        ]
        .map(pal::node),
    );
    palettes.extend([None, Some(Tint::Ember), Some(Tint::Quick), Some(Tint::Gilt)].map(pal::crown));
    for p in palettes {
        for c in p {
            assert!(!BULLET_HUES.contains(&c), "{p:?}");
        }
    }
}

#[test]
fn every_palette_rises_dark_to_light() {
    // `[dark, mid, light]`: the light from the top left is the light
    // step, the shade the dark one, in every sub-palette the marks use.
    for e in ALL {
        for frame in e.frames {
            for layer in frame.iter() {
                let [a, b, c] = layer.palette.map(lum);
                assert!(a < b && b < c, "{}: {:?}", e.name, layer.palette);
            }
        }
    }
    for tint in [None, Some(Tint::Ember), Some(Tint::Quick), Some(Tint::Gilt)] {
        let [a, b, c] = pal::crown(tint).map(lum);
        assert!(a < b && b < c, "{tint:?}");
    }
}

#[test]
fn every_mark_reads_on_a_black_panel() {
    // Its lightest step is at least 3:1 on black (WCAG non-text
    // contrast): the lit edge carries every icon, plate and slot off a
    // HUD panel, even an empty or dead one.
    for e in ALL {
        for (f, frame) in e.frames.iter().enumerate() {
            let best = Layers::new(frame)
                .colors()
                .into_iter()
                .map(|c| contrast(c, BLACK))
                .fold(0.0, f32::max);
            assert!(best >= 3.0, "{} frame {f}: {best:.2}", e.name);
        }
    }
}

#[test]
fn every_icon_fills_its_box_and_reads_at_scale_one() {
    // At least 3 px across where it is read, and item and node icons
    // use their box (a phone shows every placed px): the long side of
    // the ink spans the box but for a margin, the short side half.
    for e in ALL {
        for frame in e.frames {
            let (w, h) = extent(&mask(frame));
            assert!(w >= 3 && h >= 2, "{} inks {w} x {h}", e.name);
        }
        let (w, h) = e.size();
        let margin = match e.name.get(..5).unwrap_or("") {
            "ICON_" => 2,
            "NODE_" => 4,
            _ => continue,
        };
        let (iw, ih) = extent(&mask(e.frames[0]));
        assert!(
            iw.max(ih) >= w.max(h) - margin && iw.min(ih) >= w.min(h) / 2,
            "{} inks {iw} x {ih}",
            e.name
        );
    }
}

#[test]
fn every_mark_has_its_hi_bit_box() {
    // The layouts were built for the hi-bit art: every mark is its
    // twin's size at one art px a field px, so nothing moves or
    // overlaps. The crown is the exception: one px smaller each way so
    // that, keyed, it fits its 12 x 8 plate.
    for e in ALL {
        let twin = e.twin[0];
        let fine = (twin[0].len() as i32, twin.len() as i32);
        let size = e.size();
        if e.name == "CHAMPION_CROWN" {
            let plate = crate::game::draw::plate::MARK_SIZE;
            assert_eq!((size.0 + 2, size.1 + 2), plate, "{}", e.name);
        } else {
            assert_eq!(
                size,
                (fine.0 / RENDER_SCALE, fine.1 / RENDER_SCALE),
                "{}",
                e.name
            );
        }
    }
}

#[test]
fn sigils_are_a_plate_and_a_glyph() {
    // One glyph layer on one plate, a square plate for a fracture and a
    // hexagon for a synergy, so the kind reads by shape before colour.
    for (names, plate) in [
        (&FRACTURES[..], &art::FRACTURE_PLATE[..]),
        (&SYNERGIES[..], &art::HEX_PLATE[..]),
    ] {
        for name in names {
            let e = entry(name);
            assert_eq!(e.class, Class::Mark);
            assert_eq!(e.frames.len(), 1, "{name}");
            let frame = e.frames[0];
            assert_eq!(frame.len(), 2, "{name}: a plate and a glyph");
            assert_eq!(frame[0].sprite.rows, plate, "{name}'s plate");
            let colors: Vec<Rgb> = Layers::new(frame)
                .colors()
                .into_iter()
                .filter(|&c| c != BLACK)
                .collect();
            assert!(colors.len() <= 5, "{name}: {} colours", colors.len());
        }
    }
    // A glyph's body stands at least 3:1 off its well, in any sight.
    for (glyph, well) in [
        (pal::FAULT[1], pal::FRACTURE_PLATE[0]),
        (pal::LINK[1], pal::SYNERGY_PLATE[0]),
    ] {
        assert!(contrast(glyph, well) >= 3.0, "{glyph:?} on {well:?}");
    }
    // The fracture's pips sit under its plate, apart, inside the
    // sigil's 12 x 12 box.
    let (pw, ph) = entry("RANK_PIP").size();
    let row = PIP_ROW / RENDER_SCALE;
    assert!(row >= art::FRACTURE_PLATE.len() as i32 + 1);
    assert!(row + ph <= SIGIL_FINE.1 / RENDER_SCALE);
    let slots: Vec<i32> = PIP_SLOTS.iter().map(|s| s / RENDER_SCALE).collect();
    for pair in slots.windows(2) {
        assert!(pair[0] + pw < pair[1], "pips touch: {slots:?}");
    }
    assert!(slots[2] + pw <= SIGIL_FINE.0 / RENDER_SCALE);
}

#[test]
fn glyphs_sit_in_their_wells() {
    // A glyph never paints over its plate's rim, so every sigil keeps
    // its outline whole.
    for name in FRACTURES.iter().chain(SYNERGIES.iter()) {
        let frame = entry(name).frames[0];
        let (plate, glyph) = (&frame[0].sprite.rows, &frame[1].sprite.rows);
        for (y, row) in glyph.iter().enumerate() {
            for (x, b) in row.bytes().enumerate() {
                let under = plate[y].as_bytes()[x];
                assert!(b == b'.' || under == b'a', "{name} at ({x}, {y})");
            }
        }
    }
}

#[test]
fn sigils_differ_by_shape() {
    // Each glyph at least 6 px across, and any two of a kind at least
    // 12 px apart, so they tell apart in greyscale at scale 1.
    for names in [&FRACTURES[..], &SYNERGIES[..]] {
        let glyphs: Vec<Vec<(i32, i32)>> = names
            .iter()
            .map(|n| mask(&entry(n).frames[0][1..]))
            .collect();
        for (i, g) in glyphs.iter().enumerate() {
            let (w, h) = extent(g);
            assert!(w >= 6 && h >= 6, "{} glyph {w} x {h}", names[i]);
            for (j, other) in glyphs.iter().enumerate().skip(i + 1) {
                let d = differ(g, other);
                assert!(d >= 12, "{} and {}: {d} px apart", names[i], names[j]);
            }
        }
    }
}

#[test]
fn icons_of_a_set_differ_by_shape() {
    // Colour is never the only cue: any two item icons, or two route
    // icons, differ in at least 16 px of silhouette.
    for prefix in ["ICON_", "NODE_"] {
        let set: Vec<&Entry> = ALL.iter().filter(|e| e.name.starts_with(prefix)).collect();
        for (i, a) in set.iter().enumerate() {
            for b in &set[i + 1..] {
                let d = differ(&mask(a.frames[0]), &mask(b.frames[0]));
                assert!(d >= 16, "{} and {}: {d} px apart", a.name, b.name);
            }
        }
    }
    assert_eq!(
        ALL.iter().filter(|e| e.name.starts_with("ICON_")).count(),
        31
    );
    assert_eq!(
        ALL.iter().filter(|e| e.name.starts_with("NODE_")).count(),
        8
    );
}

#[test]
fn states_differ_by_shape_not_colour_alone() {
    // A held shield is filled and an empty slot hollow; the lamp lit
    // throws rays, the lamp out does not.
    for name in ["SHIELD_ICON", "SHIELD_PIP"] {
        let e = entry(name);
        let (full, empty) = (mask(e.frames[0]), mask(e.frames[1]));
        let hole = full.iter().filter(|p| !empty.contains(p)).count();
        assert!(
            hole >= 5,
            "{name}: the empty slot is not hollow ({hole} px)"
        );
    }
    let (lit, out) = (
        mask(entry("LAMP_LIT").frames[0]),
        mask(entry("LAMP_OUT").frames[0]),
    );
    assert!(differ(&lit, &out) >= 8);
    let (lw, _) = extent(&lit);
    let (ow, _) = extent(&out);
    assert!(lw > ow, "the lit lamp's rays reach past the dead lens");
}

#[test]
fn surge_band_marches_evenly() {
    // Every frame lights as many px (the band never pulses), and each
    // frame's chevron is the last one a px lower: a march down.
    let frames = art::SURGE_BAND;
    let lit = |f: &[&str]| f.iter().map(|r| r.matches('c').count()).sum::<usize>();
    for f in &frames {
        assert_eq!(lit(f), lit(&frames[0]));
        assert_eq!(f[0], "cccccccccccc", "the lit top rail");
        assert_eq!(f[f.len() - 1], "bbbbbbbbbbbb", "the shaded foot");
    }
    for pair in frames.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        for y in 2..a.len() - 1 {
            assert_eq!(a[y - 1], b[y], "row {y}");
        }
    }
    // Lightest step darker than a pellet's body and never a bullet hue.
    for c in pal::SURGE {
        assert!(!BULLET_HUES.contains(&c));
        assert!(lum(c) < lum(master::ORCHID));
    }
}

#[test]
fn crown_tints_stand_apart_by_value() {
    // One art in three tints (a palette swap); their bodies tell apart
    // in greyscale: EMBER darkest, then QUICK, then GILT, each step at
    // least 1.5:1.
    let body = |t| lum(pal::crown(Some(t))[1]);
    let (ember, quick, gilt) = (body(Tint::Ember), body(Tint::Quick), body(Tint::Gilt));
    let ratio = |a: f32, b: f32| (b + 0.05) / (a + 0.05);
    assert!(ratio(ember, quick) >= 1.5, "{ember} {quick}");
    assert!(ratio(quick, gilt) >= 1.5, "{quick} {gilt}");
    // Three points, apart above the band and each at least 3 tall.
    let crown = art::CHAMPION_CROWN;
    let points = crown[2].split('.').filter(|r| !r.is_empty()).count();
    assert_eq!(points, 3, "{}", crown[2]);
    for x in [0, crown[0].len() / 2, crown[0].len() - 1] {
        let tall = crown[..crown.len() - 2]
            .iter()
            .filter(|r| r.as_bytes()[x] != b'.')
            .count();
        assert!(tall >= 3, "point at {x}: {tall} tall");
    }
}
