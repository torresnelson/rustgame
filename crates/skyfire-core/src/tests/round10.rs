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

/// The first shot of `family` at level 0, fired from the `QUICK_LINE`.
fn shot_of(family: Family) -> Shot {
    let mut field = empty();
    field.ship.family = family;
    field.ship.y = QUICK_LINE;
    field.step(FIRE);
    *field.shots.iter().find(|s| s.from == Some(family)).unwrap()
}

/// Shoot down a young gunship, made `quirk`, with `shot`, the ship's
/// centre at `y`: whether the kill was quick, and the score it paid.
fn kill(shot: &Shot, y: f32, quirk: fn(&mut Enemy)) -> (bool, u32) {
    let mut field = empty();
    field.ship.y = y;
    let mut young = parked(Kind::Gunship, 60.0, 40.0);
    young.age = QUICK_AGE - 1;
    quirk(&mut young);
    field.enemies.push(young);
    assert!(field.damage_by(0, u32::MAX, 0, Some(shot)));
    (field.pops.last().unwrap().quick, field.score)
}

#[test]
fn a_hound_kill_at_the_quick_line_is_quick() {
    let quick = (true, QUICK_MUL * Kind::Gunship.points());
    for family in Family::ALL {
        let shot = shot_of(family);
        assert_eq!(kill(&shot, QUICK_LINE, |_| {}), quick, "{family:?}");
    }
    // A dart whose seek ran out as well: the rule is every gun's.
    let mut spent = shot_of(Family::Hound);
    spent.seek = 0;
    assert_eq!(kill(&spent, QUICK_LINE, |_| {}), quick);
    // A follower and a minion are never quick, whatever the gun.
    let dart = shot_of(Family::Hound);
    assert!(!kill(&dart, QUICK_LINE, |e| e.follower = true).0);
    assert!(!kill(&dart, QUICK_LINE, |e| e.minion = true).0);
}

#[test]
fn a_hound_kill_below_the_line_is_not_quick() {
    let plain = (false, Kind::Gunship.points());
    for family in Family::ALL {
        let shot = shot_of(family);
        assert_eq!(kill(&shot, QUICK_LINE + 1.0, |_| {}), plain, "{family:?}");
    }
}
