use super::*;
use crate::pixel::palette::{BLUE, NAVY, SKY, WHITE};

const HULL: Palette = [NAVY, BLUE, SKY];
const UP: [&str; 2] = ["ab.", "bcc"];
const DOWN: [&str; 2] = ["bcc", "ab."];
const LAMP: [&str; 1] = ["c"];
const WINGS: &[&[SpriteLayer]] = crate::layers!(HULL; UP, DOWN);

#[test]
fn budgets_are_the_collection_rules() {
    let pair = |b: Budget| (b.layers, b.colors);
    assert_eq!(pair(Budget::FLAT), (1, 3));
    assert_eq!(pair(Budget::SMALL), (2, 5));
    assert_eq!(pair(Budget::LARGE), (2, 6));
    assert_eq!(ART_MARGIN, 4);
}

#[test]
fn layers_makes_one_layer_frames_in_a_const() {
    assert_eq!(WINGS.len(), 2);
    for (frame, rows) in WINGS.iter().zip([&UP, &DOWN]) {
        assert_eq!(frame.len(), 1);
        assert_eq!(frame[0].sprite.rows, rows);
        assert_eq!(frame[0].palette, HULL);
        assert_eq!(frame[0].at, (0, 0));
    }
}

#[test]
fn plain_art_is_one_flat_layer_a_frame() {
    let art = Art::plain("bat", &[&UP, &DOWN], HULL);
    assert_eq!(art.budget, Budget::FLAT);
    assert_eq!(art.frames.len(), 2);
    assert_eq!(art.size(), (3, 2));
    assert_eq!(art.layers(3), Layers::new(WINGS[1]), "frames wrap");
    assert_eq!(art.clone().with_budget(Budget::LARGE).budget, Budget::LARGE);
}

#[test]
fn layered_art_keeps_every_layer() {
    let lamp = [WHITE, WHITE, WHITE];
    let frame = [
        SpriteLayer::new(&UP, HULL, (0, 0)),
        SpriteLayer::new(&LAMP, lamp, (2, 1)),
    ];
    let art = Art::new("ship", Budget::LARGE, &[&frame]);
    assert_eq!(art.layers(0).layers.len(), 2);
    assert_eq!(art.size(), (3, 2));
    assert_eq!(Art::new("none", Budget::FLAT, &[]).size(), (0, 0));
}
