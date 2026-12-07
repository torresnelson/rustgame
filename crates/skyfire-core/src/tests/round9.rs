//! Round nine (`plans/claude/skyfire-round9.md`): the gear's grace in
//! lap 1 sectors 1 and 2, a HOUND dart's seek that runs out and takes
//! small fliers first, and CADET's kept gun.

use super::*;

/// The shots one volley of `family` at `level` puts on an empty field,
/// with `items` held.
fn volley(family: Family, level: u32, items: &[Item]) -> Vec<Shot> {
    let mut field = empty();
    for &item in items {
        field.take_item(item);
    }
    field.ship.family = family;
    field.ship.level = level;
    field.step(FIRE);
    field.shots.clone()
}

#[test]
fn only_a_hound_dart_carries_a_seek() {
    for level in 0..=MAX_LEVEL {
        for dart in volley(Family::Hound, level, &[]) {
            assert_eq!(dart.seek, HOUND_SEEK_STEPS, "level {level}");
            assert!(dart.seeking());
        }
        for family in [Family::Fan, Family::Ray] {
            let shots = volley(family, level, &[Item::SeekerChip, Item::WingPods]);
            assert!(shots.iter().all(|s| s.seek == 0 && !s.seeking()));
        }
    }
    // Wing shots beside HOUND darts are not darts.
    let wings = volley(Family::Hound, 1, &[Item::WingPods]);
    assert!(
        wings
            .iter()
            .filter(|s| s.from.is_none())
            .all(|s| !s.seeking())
    );
}
