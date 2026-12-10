//! Round seventeen's rules in the game
//! (`plans/claude/skyfire-round17.md`): the tally's time bonus, NO-HIT
//! and escape lines, the surge's pot, the rules round 11 keys. Track A
//! fills it in.

use super::*;

/// [`playing`] with the leg's boss (zone 1 leg A: a warden) at its
/// height, the ship out of reach of bullets.
fn at_the_boss() -> Game {
    let mut game = playing();
    game.field.ship.invulnerable = u32::MAX;
    game.field.start_boss();
    game.field.boss.as_mut().unwrap().y = skyfire_core::BOSS_Y;
    game
}

#[test]
fn an_escape_shows_its_share_in_the_tally_and_earns_nothing() {
    let mut game = at_the_boss();
    let facts = game.facts;
    let boss = game.field.boss.as_mut().unwrap();
    // The pilot destroyed 6 tenths of it.
    boss.hp = boss.max_hp * 4 / 10;
    boss.sway = skyfire_core::WARDEN_TIMEOUT;
    let score = game.field.score;
    for _ in 0..400 {
        game.step(NOTHING);
        if game.field.boss.is_none() {
            break;
        }
    }
    assert_eq!(game.banner(), Some("ESCAPED"));
    let (tally, _, _) = game.tally.expect("an escape's tally");
    assert_eq!(tally.escaped, Some(6));
    assert_eq!(tally.bonus(), 0);
    assert_eq!(game.field.score, score + tally.boss);
    assert!(tally.boss > 0);
    assert!(game.tally_age().is_some(), "shown in the salvage");
    let ends: Vec<_> = game.boss_ends.iter().map(|(end, _)| *end).collect();
    assert_eq!(ends.len(), 1);
    assert!(ends[0].escaped && ends[0].share_tenths == 6);
    assert_eq!(ends[0].points, tally.boss);
    // No medal and no fastest boss for a boss that got away.
    assert!(game.tally_medals.is_empty());
    assert_eq!(game.facts.fastest_boss, facts.fastest_boss);
}

#[test]
fn a_fall_reports_its_no_hit_and_its_end() {
    let mut game = at_the_boss();
    game.field.boss.as_mut().unwrap().hp = 1;
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    for _ in 0..600 {
        game.step(fire);
        if game.field.boss.is_none() {
            break;
        }
    }
    assert!(game.field.cleared(), "it fell");
    let (tally, _, _) = game.tally.expect("a fall's tally");
    assert_eq!(tally.escaped, None);
    // A warden's NO-HIT (no hit taken) is the tally's `no_hit`, as a
    // zone boss's whole fight is.
    assert!(tally.no_hit >= skyfire_core::WARDEN_NO_HIT);
    let (end, _) = game.boss_ends[0];
    assert!(end.fell && end.no_hit_bonus == tally.no_hit);
}
