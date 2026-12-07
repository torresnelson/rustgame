//! Round ten (`plans/claude/skyfire-round10.md`): a HOUND dart's seek
//! set by the ship's height when it fires, HOUND kills that can be
//! quick, and act two's first fight a level easier.

use super::*;

/// The HOUND darts one volley at `level` puts on an empty field, with
/// the ship's centre at `y`. (The step that fired them spent one step
/// of their seek.)
fn darts_from(y: f32, level: u32) -> Vec<Shot> {
    let mut field = empty();
    field.ship.family = Family::Hound;
    field.ship.level = level;
    field.ship.y = y;
    field.step(FIRE);
    field
        .shots
        .iter()
        .filter(|s| s.from == Some(Family::Hound))
        .copied()
        .collect()
}

#[test]
fn a_hound_dart_fired_below_the_quick_line_seeks_22_steps() {
    for level in 0..=MAX_LEVEL {
        for y in [QUICK_LINE + 1.0, SHIP_START.1, SHIP_BOTTOM] {
            let darts = darts_from(y, level);
            assert!(!darts.is_empty());
            for dart in darts {
                assert_eq!(dart.seek, HOUND_SEEK_LOW - 1, "level {level}, y {y}");
            }
        }
    }
    // 132 px at the dart's speed: from the floor it stops short of the
    // zone's top.
    let reach = HOUND_SEEK_LOW as f32 * SHOT_SPEED * HOUND_SPEED;
    assert_eq!(reach, 132.0);
    assert!(SHIP_BOTTOM - reach > PLAYER_TOP);
}

#[test]
fn a_hound_dart_fired_at_the_line_seeks_25_steps() {
    for level in 0..=MAX_LEVEL {
        for y in [QUICK_LINE, PLAYER_TOP + SHIP_H] {
            let darts = darts_from(y, level);
            assert!(!darts.is_empty());
            for dart in darts {
                assert_eq!(dart.seek, HOUND_SEEK_STEPS - 1, "level {level}, y {y}");
            }
        }
    }
}
