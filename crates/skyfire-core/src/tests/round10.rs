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

/// A lap 1 field at `pace` taken through `nodes` from sector 2 on
/// (sector 1 is a patrol), standing at the start of the last, its ship
/// at gun level 1 with two items (power 3) and a minute of combat
/// flown.
fn through(pace: Pace, nodes: &[Node]) -> Field {
    let mut field = Field::new(4);
    field.set_pace(pace);
    field.ship.level = MAX_LEVEL;
    field.take_item(Item::FusionCell);
    field.take_item(Item::CoolantLoop);
    field.combat = 3_600;
    for (i, &node) in nodes.iter().enumerate() {
        field.next_node = Some(node);
        field.start_stage(i as u32 + 2);
    }
    field
}

/// The danger before rounding with no act two ease: the base, the ramp
/// and the gear (no ship lost).
fn plain(field: &Field) -> f32 {
    field.base() as f32 + ramp(field.combat, field.sector_combat) + field.gear()
}

/// Whether `field` is eased, checked against its danger: eased by
/// exactly `ACT_TWO_EASE` levels, or not at all.
fn eased(field: &Field) -> bool {
    let opening = field.act_two_opening();
    let ease = if opening { ACT_TWO_EASE } else { 0.0 };
    assert!((field.danger_raw() - (plain(field) - ease)).abs() < 1e-4);
    opening
}

#[test]
fn act_two_opens_a_level_low_in_sector_3() {
    let field = through(Pace::Full, &[Node::Normal]);
    assert!(!eased(&field), "sector 2 is act one");
    let field = through(Pace::Full, &[Node::Normal, Node::Normal]);
    assert!(eased(&field));
    let whole = plain(&field).floor() as u32;
    assert!(whole > field.base(), "the test needs room over the base");
    assert_eq!(field.difficulty(), whole - 1);
    assert_eq!(field.danger_peak(), whole - 1, "the meter opens eased");
    // A hard fight or a nest opens act two as well.
    for node in [Node::Hard, Node::Nest] {
        assert!(eased(&through(Pace::Full, &[Node::Normal, node])));
    }
}

#[test]
fn act_two_opens_a_level_low_in_sector_4_after_a_dock() {
    for dock in [Node::Treasure, Node::Shop, Node::Derelict, Node::Repair] {
        let field = through(Pace::Full, &[Node::Normal, dock]);
        assert!(!eased(&field), "{dock:?}");
        let field = through(Pace::Full, &[Node::Normal, dock, Node::Normal]);
        assert!(eased(&field), "after {dock:?}");
    }
}

#[test]
fn the_second_fight_of_act_two_has_no_ease() {
    let nodes = [Node::Normal, Node::Normal, Node::Hard];
    assert!(!eased(&through(Pace::Full, &nodes)));
    let nodes = [Node::Normal, Node::Treasure, Node::Normal, Node::Shop];
    assert!(!eased(&through(Pace::Full, &nodes)));
    let nodes = [
        Node::Normal,
        Node::Treasure,
        Node::Normal,
        Node::Shop,
        Node::Hard,
    ];
    assert!(!eased(&through(Pace::Full, &nodes)));
}

#[test]
fn cadet_and_lap_2_have_no_act_two_ease() {
    let field = through(Pace::Cadet, &[Node::Normal, Node::Normal]);
    assert!(!eased(&field));
    let field = through(Pace::Cadet, &[Node::Normal, Node::Treasure, Node::Normal]);
    assert!(!eased(&field));
    // Lap 2's sectors 3 and 4, after a lap 1 that docked in sector 3
    // and never fought in act two.
    let mut field = through(Pace::Full, &[Node::Normal, Node::Treasure]);
    field.lap = 2;
    for (stage, node) in [(1, Node::Normal), (2, Node::Normal), (3, Node::Normal)] {
        field.next_node = Some(node);
        field.start_stage(stage);
        assert!(!eased(&field), "lap 2 sector {stage}");
    }
    field.next_node = Some(Node::Normal);
    field.start_stage(4);
    assert!(!eased(&field), "lap 2 sector 4");
}

#[test]
fn the_eased_danger_never_drops_under_the_base() {
    let mut field = through(Pace::Full, &[Node::Normal, Node::Normal]);
    // No gear, no ramp and a lost ship's easing on top.
    field.items.clear();
    field.ship.level = 0;
    field.combat = 0;
    field.ease = EASE_STEPS;
    assert!(field.act_two_opening());
    assert!(field.danger_raw() < field.base() as f32 - ACT_TWO_EASE);
    assert_eq!(field.difficulty(), field.base());
    assert_eq!(field.danger_fraction(), 0.0);
}

#[test]
fn act_two_ease_leaves_the_script_and_the_card_alone() {
    for nodes in [
        &[Node::Normal, Node::Normal][..],
        &[Node::Normal, Node::Treasure, Node::Hard][..],
    ] {
        let field = through(Pace::Full, nodes);
        assert!(field.act_two_opening());
        // The same sector with the opening fight already behind.
        let mut later = field.clone();
        later.act_two_fights = 2;
        assert!(!later.act_two_opening());
        assert_eq!(field.plan_script(), later.plan_script());
        assert_eq!(field.script, later.script);
        assert_eq!(field.base(), later.base());
        for stage in 3..=5 {
            for node in [Node::Normal, Node::Hard, Node::Nest] {
                let card = field.shown_base_for(stage, node);
                assert_eq!(card, later.shown_base_for(stage, node));
            }
        }
    }
}

#[test]
fn a_hound_kill_below_the_line_is_not_quick() {
    let plain = (false, Kind::Gunship.points());
    for family in Family::ALL {
        let shot = shot_of(family);
        assert_eq!(kill(&shot, QUICK_LINE + 1.0, |_| {}), plain, "{family:?}");
    }
}
