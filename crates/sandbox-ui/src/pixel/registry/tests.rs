use super::*;
use crate::pixel::palette::{
    BLUE, GOLD, MAGENTA, MAROON, NAVY, ORCHID, RED, SKY, WHITE, is_master,
};
use crate::pixel::ramp::STEEL;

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

/// The reserved hues of the fixtures: an enemy bullet's.
const DANGER: [Rgb; 2] = [MAGENTA, ORCHID];
const BULLET: Palette = [MAROON, MAGENTA, ORCHID];
const DOT: [&str; 2] = ["bc", "cb"];
const WIDE: [&str; 2] = ["abcc", "bcc."];
const HULL_LAMP: [SpriteLayer; 2] = [
    SpriteLayer::new(&UP, HULL, (0, 0)),
    SpriteLayer::new(&LAMP, [MAROON, RED, GOLD], (2, 1)),
];
const HULL_DIM: [SpriteLayer; 2] = [
    SpriteLayer::new(&DOWN, HULL, (0, 0)),
    SpriteLayer::new(&LAMP, [MAROON, RED, MAROON], (2, 1)),
];

/// A well-made registry: a two-layer ship in two poses, a plain bat and
/// a bullet in the reserved hues.
fn good() -> Vec<Art<'static>> {
    vec![
        Art::new("SHIP", Budget::LARGE, &[&HULL_LAMP, &HULL_DIM]),
        Art::plain("BAT", &[&UP, &DOWN], HULL),
        Art::plain("BULLET", &[&DOT], BULLET),
    ]
}

/// Every check over `art`, with the bullet allowed the reserved hues and
/// hit boxes equal to the art's (margin 0).
fn all_checks(art: &[Art]) -> Vec<String> {
    let boxes = |name: &str| match name {
        "SHIP" | "BAT" => Some((3, 2)),
        _ => None,
    };
    let mut misses = check_layers(art);
    misses.extend(check_budgets(art));
    misses.extend(check_frames(art));
    misses.extend(check_master(art));
    misses.extend(check_sizes(art, boxes, 0));
    misses.extend(check_draws_inside(art));
    misses.extend(check_reserved(art, &DANGER, |a| a.name == "BULLET"));
    misses
}

/// The good registry with `bad` added: the misses every check finds,
/// each of which must name `bad`.
fn planted(bad: Art<'static>) -> Vec<String> {
    let name = bad.name;
    let mut art = good();
    art.push(bad);
    let misses = all_checks(&art);
    assert!(!misses.is_empty(), "{name} passed");
    for miss in &misses {
        assert!(miss.starts_with(name), "{miss} does not name {name}");
    }
    misses
}

#[test]
fn a_good_registry_passes_every_check() {
    let misses = all_checks(&good());
    assert!(misses.is_empty(), "{misses:#?}");
    assert!(check_colors(&[("sky", SKY), ("hull", NAVY)]).is_empty());
}

#[test]
fn a_fourth_letter_is_named() {
    const FOUR: [&str; 1] = ["abcd"];
    let misses = planted(Art::plain("FOUR", &[&FOUR], HULL));
    assert!(misses[0].contains("'d'"), "{misses:?}");
    assert!(misses.contains(&"FOUR frame 0 layer 0: 4 letters".to_owned()));
}

#[test]
fn an_empty_entry_and_a_twin_name_are_named() {
    let misses = planted(Art::new("EMPTY", Budget::FLAT, &[]));
    assert_eq!(misses, ["EMPTY: no frames"]);
    let misses = planted(Art::plain("BAT", &[&UP], HULL));
    assert_eq!(misses, ["BAT: two entries share the name"]);
}

#[test]
fn three_layers_in_a_flat_budget_are_named() {
    const STACK: [SpriteLayer; 3] = [
        SpriteLayer::new(&UP, HULL, (0, 0)),
        SpriteLayer::new(&LAMP, HULL, (0, 0)),
        SpriteLayer::new(&LAMP, HULL, (1, 1)),
    ];
    let misses = planted(Art::new("STACK", Budget::FLAT, &[&STACK]));
    assert_eq!(misses, ["STACK frame 0: 3 layers, budget 1"]);
}

#[test]
fn colours_over_budget_are_named_and_black_is_free() {
    const SIX: [SpriteLayer; 2] = [
        SpriteLayer::new(&UP, HULL, (0, 0)),
        SpriteLayer::new(&UP, [MAROON, RED, GOLD], (0, 0)),
    ];
    let misses = planted(Art::new("SIX", Budget::SMALL, &[&SIX]));
    assert_eq!(misses, ["SIX frame 0: 6 colours, budget 5"]);
    // Five colours and BLACK keep a five-colour budget.
    const KEYED: [SpriteLayer; 2] = [
        SpriteLayer::new(&UP, HULL, (0, 0)),
        SpriteLayer::new(&UP, [BLACK, RED, GOLD], (0, 0)),
    ];
    let art = [Art::new("KEYED", Budget::SMALL, &[&KEYED])];
    assert_eq!(art[0].layers(0).colors().len(), 6);
    assert!(check_budgets(&art).is_empty());
}

#[test]
fn two_frame_sizes_are_named() {
    let misses = planted(Art::plain("GROWS", &[&UP, &WIDE], HULL));
    assert_eq!(misses[0], "GROWS frame 1: (4, 2), frame 0 is (3, 2)");
}

#[test]
fn a_ramp_step_is_not_master() {
    let steel = [STEEL[0], STEEL[3], STEEL[6]];
    assert!(steel.iter().all(|&c| is_master(c)), "is_master takes ramps");
    let misses = planted(Art::plain("STEEL", &[&UP], steel));
    assert_eq!(misses.len(), 3, "{misses:?}");
    let misses = check_colors(&[("rim", STEEL[2]), ("rim", STEEL[2]), ("ok", WHITE)]);
    assert_eq!(misses, [format!("rim: {:?} is not master", STEEL[2])]);
}

#[test]
fn a_hit_box_off_by_one_is_named() {
    let ship = [Art::plain("SHIP", &[&UP], HULL)];
    assert!(check_sizes(&ship, |_| Some((3, 2)), 0).is_empty());
    let misses = check_sizes(&ship, |_| Some((3, 3)), 0);
    assert_eq!(misses.len(), 1);
    assert!(
        misses[0].starts_with("SHIP: art 3 x 2 on a 3 x 3"),
        "{misses:?}"
    );
    assert_eq!(check_sizes(&ship, |_| Some((2, 2)), 0).len(), 1);
    assert!(
        check_sizes(&ship, |_| None, 0).is_empty(),
        "no box, no rule"
    );
}

#[test]
fn art_may_reach_its_margin_past_the_hit_box_centred() {
    const SIXTEEN: [&str; 1] = ["abcabcabcabcabca"];
    let bat = [Art::plain("BAT", &[&SIXTEEN], HULL)];
    let on = |w: i32| check_sizes(&bat, |_| Some((w, 1)), ART_MARGIN).is_empty();
    // 16 px over a box of 16, 12 or 8: equal, 2 a side, 4 a side.
    assert!(on(16) && on(12) && on(8));
    // Too far past it, smaller than it, or not centred.
    assert!(!on(6) && !on(18) && !on(11));
}

#[test]
fn a_frame_drawing_outside_its_box_is_named() {
    const OUT: [SpriteLayer; 1] = [SpriteLayer::new(&LAMP, HULL, (-1, 0))];
    let misses = check_draws_inside(&[Art::new("OUT", Budget::FLAT, &[&OUT])]);
    assert_eq!(misses, ["OUT frame 0: draws outside its box at (-1, 0)"]);
}

#[test]
fn a_reserved_hue_is_named() {
    let misses = planted(Art::plain("MOTH", &[&UP, &DOWN], BULLET));
    assert_eq!(misses.len(), 2, "{misses:?}");
    assert!(misses[1].starts_with("MOTH frame 1: wears reserved"));
    // An unused palette colour is not worn: the dot uses only b and c.
    let lamp = [Art::plain("LAMP", &[&DOT], [MAGENTA, RED, GOLD])];
    assert!(check_reserved(&lamp, &DANGER, |_| false).is_empty());
}
