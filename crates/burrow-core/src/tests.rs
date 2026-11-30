//! Rules tests for Burrow.

use super::level::{SPAWN, no_boulder};
use super::thumbs::{STICK_DEAD, Thumbs, stick_dir};
use super::*;

const SOLID: Cell = Cell {
    dirt: true,
    crystal: false,
    gold: false,
};

/// A field of plain dirt, the player dug in at `(10, 5)`, no boulders or
/// enemies, nobody coming yet and one crystal far away so the level stays.
fn blank() -> World {
    let mut world = World::new(1);
    world.cells = vec![SOLID; (COLS * ROWS) as usize];
    world.boulders.clear();
    world.enemies.clear();
    world.cells[index((COLS - 1, ROWS - 1))].crystal = true;
    world.to_come = 5;
    world.spawn_timer = 1_000_000;
    world.player.mover = Mover::at((10, 5));
    dig(&mut world, &[(10, 5)]);
    world
}

fn dig(world: &mut World, cells: &[Pos]) {
    for &pos in cells {
        world.cells[index(pos)].dirt = false;
    }
}

fn row(y: i32, xs: std::ops::RangeInclusive<i32>) -> Vec<Pos> {
    xs.map(|x| (x, y)).collect()
}

fn column(x: i32, ys: std::ops::RangeInclusive<i32>) -> Vec<Pos> {
    ys.map(|y| (x, y)).collect()
}

fn go(dir: Dir) -> Input {
    Input {
        dir: Some(dir),
        fire: false,
    }
}

const STILL: Input = Input {
    dir: None,
    fire: false,
};
const FIRE: Input = Input {
    dir: None,
    fire: true,
};

fn run(world: &mut World, input: Input, steps: u32) -> Vec<Event> {
    (0..steps).map(|_| world.step(input)).collect()
}

fn boulder(world: &mut World, pos: Pos) {
    world.cells[index(pos)].dirt = false;
    world.boulders.push(Boulder {
        mover: Mover::at(pos),
        fall: Fall::Resting,
    });
}

fn enemy(world: &mut World, pos: Pos) -> usize {
    world.cells[index(pos)].dirt = false;
    world.enemies.push(Enemy {
        mover: Mover::at(pos),
        digging: 0,
        until_dig: 1_000_000,
        age: 0,
    });
    world.enemies.len() - 1
}

#[test]
fn moving_into_dirt_digs_it_and_is_slower_than_walking() {
    let mut world = blank();
    assert!(world.dirt((11, 5)));
    world.step(go(Dir::Right));
    assert!(!world.dirt((11, 5)), "dug as the move starts");
    assert_eq!(world.player.mover.total, DIG_STEPS);
    assert!(world.take_sounds().contains(&Sound::Dig));
    run(&mut world, STILL, DIG_STEPS);
    assert_eq!(world.player.mover.cell, (11, 5));
    assert_eq!(world.player.mover.dir, None, "stops on a whole cell");
    // Back through the tunnel just dug: a walk.
    world.step(go(Dir::Left));
    assert_eq!(world.player.mover.total, WALK_STEPS);
    run(&mut world, STILL, WALK_STEPS);
    assert_eq!(world.player.mover.cell, (10, 5));
    const { assert!(WALK_STEPS < DIG_STEPS) };
}

#[test]
fn the_player_moves_smoothly_and_turns_back_at_once() {
    let mut world = blank();
    dig(&mut world, &row(5, 10..=12));
    world.step(go(Dir::Right));
    let mut xs = vec![world.player.mover.center().0];
    for _ in 0..3 {
        world.step(go(Dir::Right));
        xs.push(world.player.mover.center().0);
    }
    assert!(xs.windows(2).all(|w| w[1] > w[0]), "{xs:?}");
    assert!(xs.iter().all(|&x| x < 11 * CELL + CELL / 2));
    let before = world.player.mover.center();
    world.step(go(Dir::Left));
    assert!(world.player.mover.center().0 < before.0, "turned back");
    run(&mut world, go(Dir::Left), WALK_STEPS);
    assert_eq!(world.player.mover.cell, (10, 5));
}

#[test]
fn the_player_cannot_leave_the_field() {
    let mut world = blank();
    world.player.mover = Mover::at((0, 0));
    dig(&mut world, &[(0, 0)]);
    run(&mut world, go(Dir::Up), 30);
    run(&mut world, go(Dir::Left), 30);
    assert_eq!(world.player.mover.cell, (0, 0));
}

#[test]
fn the_dig_sound_is_throttled() {
    let mut world = blank();
    let mut digs = 0;
    for _ in 0..(DIG_STEPS * 8 + 1) {
        world.step(go(Dir::Down));
        digs += world
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Dig)
            .count();
    }
    assert_eq!(world.player.mover.cell.1, 13, "dug to the bottom");
    assert!(digs >= 4, "{digs}");
    assert!(digs as u32 <= (DIG_STEPS * 8 + 1) / DIG_SOUND_GAP + 1);
}

#[test]
fn crystals_score_and_a_quick_run_of_them_is_a_streak() {
    let mut world = blank();
    for x in 11..=14 {
        world.cells[index((x, 5))].crystal = true;
    }
    run(&mut world, go(Dir::Right), DIG_STEPS * 4 + 2);
    assert_eq!(world.player.mover.cell, (14, 5));
    let sounds = world.take_sounds();
    assert_eq!(sounds.iter().filter(|&&s| s == Sound::Crystal).count(), 3);
    assert!(sounds.contains(&Sound::Streak));
    assert_eq!(world.score, 4 * CRYSTAL_POINTS + STREAK_BONUS);

    // Slow ones are no streak.
    let mut world = blank();
    for x in [11, 13, 15, 17] {
        world.cells[index((x, 5))].crystal = true;
    }
    for _ in 0..4 {
        run(&mut world, go(Dir::Right), DIG_STEPS * 2);
        run(&mut world, STILL, STREAK_STEPS + 1);
    }
    assert_eq!(world.score, 4 * CRYSTAL_POINTS);
    assert!(!world.take_sounds().contains(&Sound::Streak));
}

#[test]
fn gold_is_picked_up_for_points() {
    let mut world = blank();
    dig(&mut world, &[(11, 5)]);
    world.cells[index((11, 5))].gold = true;
    run(&mut world, go(Dir::Right), WALK_STEPS);
    assert!(!world.cells[index((11, 5))].gold);
    assert_eq!(world.score, GOLD_POINTS);
    assert!(world.take_sounds().contains(&Sound::Gold));
}

#[test]
fn a_boulder_on_dirt_rests() {
    let mut world = blank();
    boulder(&mut world, (5, 2));
    run(&mut world, STILL, 200);
    assert_eq!(world.boulders[0].fall, Fall::Resting);
    assert_eq!(world.boulders[0].mover.cell, (5, 2));
}

#[test]
fn a_boulder_wobbles_then_falls_then_lands_after_one_cell() {
    let mut world = blank();
    boulder(&mut world, (5, 2));
    // A pocket under it, the floor under that solid.
    dig(&mut world, &[(5, 3)]);
    world.step(STILL);
    assert_eq!(world.boulders[0].fall, Fall::Wobbling(WOBBLE_STEPS));
    assert_eq!(world.take_sounds(), [Sound::Wobble]);
    run(&mut world, STILL, WOBBLE_STEPS - 1);
    assert!(matches!(world.boulders[0].fall, Fall::Wobbling(_)));
    assert_eq!(world.boulders[0].mover.cell, (5, 2), "still up there");
    world.step(STILL);
    assert_eq!(world.boulders[0].fall, Fall::Falling(0));
    assert_eq!(world.take_sounds(), [Sound::Fall]);
    run(&mut world, STILL, FALL_STEPS);
    assert_eq!(world.boulders[0].mover.cell, (5, 3));
    assert_eq!(world.boulders[0].fall, Fall::Resting, "one cell: whole");
    assert_eq!(world.take_sounds(), [Sound::Land]);
    assert!(!world.cells[index((5, 3))].gold);
}

#[test]
fn a_boulder_that_falls_more_than_a_cell_breaks_into_gold() {
    let mut world = blank();
    boulder(&mut world, (5, 2));
    dig(&mut world, &column(5, 3..=6));
    run(&mut world, STILL, 1 + WOBBLE_STEPS + 4 * FALL_STEPS);
    assert!(world.boulders.is_empty(), "broken");
    assert!(world.cells[index((5, 6))].gold);
    assert!(world.puffs.iter().any(|p| p.kind == PuffKind::Rubble));
    assert!(world.take_sounds().contains(&Sound::Land));
}

#[test]
fn a_boulder_falls_to_the_bottom_edge() {
    let mut world = blank();
    boulder(&mut world, (5, ROWS - 3));
    dig(&mut world, &column(5, ROWS - 2..=ROWS - 1));
    run(&mut world, STILL, 1 + WOBBLE_STEPS + 3 * FALL_STEPS);
    assert!(world.cells[index((5, ROWS - 1))].gold);
}

#[test]
fn a_boulder_rests_on_another_boulder_and_on_gold() {
    let mut world = blank();
    boulder(&mut world, (5, 2));
    boulder(&mut world, (5, 3));
    boulder(&mut world, (8, 2));
    dig(&mut world, &[(8, 3)]);
    world.cells[index((8, 3))].gold = true;
    run(&mut world, STILL, 100);
    assert!(world.boulders.iter().all(|b| b.fall == Fall::Resting));
}

#[test]
fn the_player_props_a_boulder_and_can_step_out_from_under_it() {
    let mut world = blank();
    boulder(&mut world, (10, 4));
    dig(&mut world, &[(11, 5)]);
    run(&mut world, STILL, 100);
    assert_eq!(world.boulders[0].fall, Fall::Resting, "propped");
    // Step out sideways: it wobbles, the player is clear before it drops.
    run(&mut world, go(Dir::Right), WALK_STEPS);
    run(&mut world, STILL, WOBBLE_STEPS + 3 * FALL_STEPS);
    assert_eq!(world.state, State::Play);
    assert_eq!(world.lives, LIVES);
    assert_eq!(world.boulders[0].mover.cell, (10, 5));
}

#[test]
fn a_falling_boulder_crushes_the_player() {
    let mut world = blank();
    boulder(&mut world, (10, 2));
    dig(&mut world, &column(10, 3..=4));
    world.boulders[0].fall = Fall::Wobbling(1);
    let events = run(&mut world, STILL, 3 * FALL_STEPS + 2);
    assert!(events.contains(&Event::Died));
    assert_eq!(world.lives, LIVES - 1);
    assert!(world.take_sounds().contains(&Sound::PlayerDown));
}

#[test]
fn walking_back_under_a_wobbling_boulder_is_deadly() {
    let mut world = blank();
    boulder(&mut world, (10, 4));
    dig(&mut world, &[(11, 5)]);
    run(&mut world, go(Dir::Right), WALK_STEPS + 1);
    run(&mut world, go(Dir::Left), WALK_STEPS);
    run(&mut world, STILL, WOBBLE_STEPS + FALL_STEPS);
    assert_eq!(world.lives, LIVES - 1);
}

#[test]
fn a_falling_boulder_crushes_enemies_for_points() {
    let mut world = blank();
    boulder(&mut world, (3, 2));
    dig(&mut world, &column(3, 3..=4));
    enemy(&mut world, (3, 4));
    world.boulders[0].fall = Fall::Wobbling(1);
    run(&mut world, STILL, 3 * FALL_STEPS + 1);
    assert!(world.enemies.is_empty(), "crushed");
    assert_eq!(world.defeated, 1);
    assert_eq!(world.score, CRUSH_POINTS);
    assert!(world.take_sounds().contains(&Sound::EnemyDown));
}

#[test]
fn a_boulder_is_pushed_sideways_into_an_empty_tunnel_only() {
    let mut world = blank();
    boulder(&mut world, (11, 5));
    dig(&mut world, &[(12, 5)]);
    // Something solid under both cells, so it stays put once pushed.
    world.step(go(Dir::Right));
    assert_eq!(world.boulders[0].fall, Fall::Sliding);
    assert_eq!(world.take_sounds(), [Sound::Push]);
    run(&mut world, STILL, WALK_STEPS);
    assert_eq!(world.boulders[0].mover.cell, (12, 5));
    assert_eq!(world.boulders[0].fall, Fall::Resting);
    assert_eq!(world.player.mover.cell, (11, 5));
    // Now dirt beyond it: it will not go, and the player does not move.
    run(&mut world, go(Dir::Right), 20);
    assert_eq!(world.boulders[0].mover.cell, (12, 5));
    assert_eq!(world.player.mover.cell, (11, 5));
    assert!(world.dirt((13, 5)), "pushing never digs");
}

#[test]
fn boulders_are_never_pushed_up_down_or_onto_things() {
    // Up and down.
    let mut world = blank();
    boulder(&mut world, (10, 4));
    dig(&mut world, &[(10, 3)]);
    world.boulders[0].fall = Fall::Resting;
    run(&mut world, go(Dir::Up), 20);
    assert_eq!(world.boulders[0].mover.cell, (10, 4));
    assert_eq!(world.player.mover.cell, (10, 5));
    // Onto a crystal, gold, an enemy or the den.
    for blocker in 0..4 {
        let mut world = blank();
        boulder(&mut world, (11, 5));
        dig(&mut world, &[(12, 5)]);
        match blocker {
            0 => world.cells[index((12, 5))].crystal = true,
            1 => world.cells[index((12, 5))].gold = true,
            2 => {
                enemy(&mut world, (12, 5));
                world.enemies[0].mover.total = 1;
            }
            _ => world.den = (12, 5),
        }
        world.step(go(Dir::Right));
        assert_eq!(world.boulders[0].fall, Fall::Resting, "{blocker}");
        assert_eq!(world.player.mover.dir, None, "{blocker}");
    }
}

#[test]
fn a_falling_boulder_cannot_be_pushed() {
    let mut world = blank();
    boulder(&mut world, (11, 4));
    dig(&mut world, &[(11, 5), (12, 5), (11, 6)]);
    world.boulders[0].fall = Fall::Falling(0);
    world.boulders[0].mover.start(Dir::Down, 1_000);
    world.step(go(Dir::Right));
    assert_eq!(world.boulders[0].mover.dir, Some(Dir::Down));
    assert_eq!(world.player.mover.dir, None);
}

#[test]
fn the_shot_travels_through_open_cells_and_stops_at_dirt() {
    let mut world = blank();
    dig(&mut world, &row(5, 10..=14));
    // One enemy beyond the dirt at 15, one in the tunnel past a gap.
    enemy(&mut world, (16, 5));
    world.player.facing = Dir::Right;
    world.step(FIRE);
    assert!(world.shot.is_some());
    assert_eq!(world.player.charge, 0);
    assert!(world.take_sounds().contains(&Sound::Shot));
    let mut cells = vec![];
    for _ in 0..40 {
        world.step(STILL);
        if let Some(shot) = world.shot {
            cells.push(shot.cell);
            assert!(world.open(shot.cell), "{:?} is not open", shot.cell);
        }
    }
    assert!(world.shot.is_none(), "stopped");
    assert_eq!(cells.last(), Some(&(14, 5)), "last open cell");
    assert_eq!(world.enemies.len(), 1, "the dirt shielded it");
}

#[test]
fn the_shot_kills_the_first_enemy_in_the_tunnel() {
    let mut world = blank();
    dig(&mut world, &row(5, 10..=20));
    enemy(&mut world, (14, 5));
    enemy(&mut world, (17, 5));
    for e in &mut world.enemies {
        e.mover.total = 1;
    }
    world.player.facing = Dir::Right;
    world.step(FIRE);
    run(&mut world, STILL, 20);
    assert_eq!(world.enemies.len(), 1);
    assert!(world.enemies[0].mover.cell.0 >= 15, "only the first");
    assert_eq!(world.defeated, 1);
    assert_eq!(world.score, WALKER_POINTS);
}

#[test]
fn the_shot_recharges_and_does_not_fire_before() {
    let mut world = blank();
    world.player.facing = Dir::Up;
    world.step(FIRE);
    world.take_sounds();
    run(&mut world, STILL, 5);
    assert!(world.shot.is_none(), "dirt right above");
    run(&mut world, FIRE, CHARGE_STEPS - 10);
    assert!(!world.take_sounds().contains(&Sound::Shot));
    run(&mut world, FIRE, 10);
    assert!(world.take_sounds().contains(&Sound::Shot));
}

#[test]
fn the_shot_never_passes_a_boulder() {
    let mut world = blank();
    dig(&mut world, &row(5, 10..=16));
    boulder(&mut world, (13, 5));
    enemy(&mut world, (15, 5));
    world.enemies[0].mover.total = 1;
    world.player.facing = Dir::Right;
    world.step(FIRE);
    run(&mut world, STILL, 20);
    assert_eq!(world.enemies.len(), 1);
}

#[test]
fn walkers_step_along_tunnels_toward_the_player() {
    let mut world = blank();
    // A corridor from the player left, then a fork up and down at 3; the
    // player is reached through the lower branch only.
    dig(&mut world, &row(5, 3..=10));
    dig(&mut world, &column(3, 1..=9));
    let i = enemy(&mut world, (3, 1));
    let mut dist = Vec::new();
    for _ in 0..200 {
        world.step(STILL);
        let Some(e) = world.enemies.get(i) else {
            break;
        };
        let d = world.distances()[index(e.mover.cell)];
        dist.push(d);
    }
    assert!(dist.windows(2).all(|w| w[1] <= w[0]), "{dist:?}");
    assert!(world.lives < LIVES, "it reached the player");
}

#[test]
fn a_walker_takes_the_branch_that_leads_to_the_player() {
    let mut world = blank();
    dig(&mut world, &column(3, 1..=9));
    dig(&mut world, &row(9, 3..=10));
    dig(&mut world, &column(10, 6..=9));
    enemy(&mut world, (3, 5));
    let dist = world.distances();
    let way = world.walker_way((3, 5), None, &dist);
    assert_eq!(way, Some(Dir::Down));
}

#[test]
fn a_cut_off_walker_wanders_without_turning_back() {
    let mut world = blank();
    dig(&mut world, &row(1, 2..=8));
    enemy(&mut world, (5, 1));
    let dist = world.distances();
    assert_eq!(dist[index((5, 1))], u32::MAX);
    for _ in 0..20 {
        assert_eq!(
            world.walker_way((5, 1), Some(Dir::Right), &dist),
            Some(Dir::Right)
        );
    }
    assert_eq!(
        world.walker_way((8, 1), Some(Dir::Right), &dist),
        Some(Dir::Left)
    );
}

#[test]
fn a_walker_cut_off_from_the_player_soon_digs() {
    let mut world = blank();
    dig(&mut world, &row(1, 2..=8));
    let i = enemy(&mut world, (5, 1));
    let steps = CUT_OFF_DIG + 2 * world.rules.walker_steps;
    run(&mut world, STILL, steps);
    assert!(world.enemies[i].digger());
    // One that can reach the player keeps walking.
    let mut world = blank();
    dig(&mut world, &row(5, 2..=9));
    let i = enemy(&mut world, (2, 5));
    run(&mut world, STILL, 40);
    assert!(world.enemies[i].until_dig > CUT_OFF_DIG);
}

#[test]
fn a_digger_tunnels_straight_at_the_player_then_walks_again() {
    let mut world = blank();
    let i = enemy(&mut world, (2, 5));
    world.enemies[i].until_dig = 0;
    world.step(STILL);
    assert!(world.enemies[i].digger());
    assert!(world.take_sounds().contains(&Sound::Digger));
    assert_eq!(world.enemies[i].mover.dir, Some(Dir::Right));
    assert_eq!(world.enemies[i].mover.total, world.rules.digger_steps);
    let steps = world.rules.digger_steps * 3;
    run(&mut world, STILL, steps);
    for x in 2..=5 {
        assert!(!world.dirt((x, 5)), "dug {x}");
    }
    // The digging runs out.
    world.enemies[i].digging = 1;
    world.step(STILL);
    assert!(!world.enemies[i].digger());
    assert!(world.enemies[i].until_dig > 0);
}

#[test]
fn diggers_go_around_boulders() {
    let mut world = blank();
    let i = enemy(&mut world, (2, 3));
    boulder(&mut world, (3, 3));
    assert_eq!(world.digger_way((2, 3)), Some(Dir::Down));
    world.enemies[i].digging = DIGGER_STEPS;
    world.player.mover = Mover::at((5, 3));
    assert_eq!(world.digger_way((2, 3)), None, "nowhere else to go");
}

#[test]
fn diggers_are_capped_and_dig_only_for_a_while() {
    let mut world = blank();
    for k in 0..4 {
        let i = enemy(&mut world, (2 * k, 0));
        world.enemies[i].until_dig = 0;
    }
    world.step(STILL);
    let diggers = world.enemies.iter().filter(|e| e.digger()).count();
    assert_eq!(diggers, world.rules.diggers);
    assert!(world.enemies.iter().all(|e| e.digging <= DIGGER_STEPS));
    run(&mut world, STILL, DIGGER_STEPS + 1);
    for e in &world.enemies {
        assert!(e.digging <= DIGGER_STEPS);
    }
    // No enemy digs for longer than DIGGER_STEPS in one go.
    let mut world = blank();
    let i = enemy(&mut world, (0, 0));
    world.enemies[i].until_dig = 0;
    world.player.mover = Mover::at((22, 13));
    dig(&mut world, &[(22, 13)]);
    let mut longest = 0;
    let mut run_len = 0;
    for _ in 0..2_000 {
        world.step(STILL);
        if world.state != State::Play {
            break;
        }
        if world.enemies[i].digger() {
            run_len += 1;
            longest = longest.max(run_len);
        } else {
            run_len = 0;
        }
    }
    assert!(longest > 0 && longest <= DIGGER_STEPS, "{longest}");
}

#[test]
fn enemies_come_out_of_the_den_up_to_the_caps() {
    let mut world = blank();
    let rules = world.rules;
    let den = world.den;
    world.to_come = rules.enemies;
    world.spawn_timer = FIRST_SPAWN;
    dig(&mut world, &row(0, 0..=8));
    world.step(STILL);
    assert!(world.enemies.is_empty(), "a quiet start");
    let mut most = 0;
    let mut seen = 0;
    for _ in 0..(FIRST_SPAWN + rules.spawn_every * 10) {
        let before = world.enemies.len();
        // The player stays put and cannot be reached: no deaths, no digs.
        for e in &mut world.enemies {
            e.until_dig = 1_000_000;
        }
        world.step(STILL);
        if world.enemies.len() > before {
            seen += 1;
            assert_eq!(world.enemies.last().unwrap().mover.cell, den);
        }
        most = most.max(world.enemies.len());
        if world.state != State::Play {
            break;
        }
    }
    assert!(seen >= 2);
    assert!(most <= rules.alive);
    assert_eq!(
        world.to_come + world.enemies.len() as u32 + world.defeated,
        rules.enemies
    );
}

#[test]
fn an_enemy_touching_the_player_takes_a_life_and_the_rest_go_home() {
    let mut world = blank();
    dig(&mut world, &row(5, 6..=10));
    enemy(&mut world, (9, 5));
    enemy(&mut world, (6, 5));
    let to_come = world.to_come;
    let events = run(&mut world, STILL, 20);
    assert!(events.contains(&Event::Died));
    assert_eq!(world.lives, LIVES - 1);
    assert!(matches!(world.state, State::Dying(_)));
    run(&mut world, STILL, DEATH_STEPS);
    assert_eq!(world.state, State::Play);
    assert!(world.enemies.is_empty());
    assert_eq!(world.to_come, to_come + 2, "back in the den");
    assert_eq!(world.player.mover.cell, world.spawn);
}

#[test]
fn the_last_life_ends_the_game() {
    let mut world = blank();
    world.lives = 1;
    dig(&mut world, &[(9, 5)]);
    enemy(&mut world, (9, 5));
    let mut events = run(&mut world, STILL, 10);
    events.extend(run(&mut world, STILL, DEATH_STEPS));
    assert!(events.contains(&Event::GameOver));
    assert_eq!(world.state, State::Over);
    assert!(world.take_sounds().contains(&Sound::GameOver));
    assert_eq!(run(&mut world, go(Dir::Left), 10), [Event::Nothing; 10]);
}

#[test]
fn a_respawn_never_lands_in_a_boulder() {
    let mut world = blank();
    world.lose_life();
    let spawn = world.spawn;
    boulder(&mut world, spawn);
    run(&mut world, STILL, DEATH_STEPS);
    assert_eq!(world.state, State::Play);
    assert!(world.boulder_at(world.player.mover.cell).is_none());
    assert!(!world.dirt(world.player.mover.cell));
}

#[test]
fn collecting_every_crystal_clears_the_level() {
    let mut world = blank();
    world.cells[index((COLS - 1, ROWS - 1))].crystal = false;
    world.cells[index((11, 5))].crystal = true;
    let events = run(&mut world, go(Dir::Right), DIG_STEPS);
    assert!(events.contains(&Event::Clear));
    assert!(matches!(world.state, State::Clear(_)));
    assert!(world.take_sounds().contains(&Sound::Clear));
    let events = run(&mut world, STILL, CLEAR_STEPS);
    assert!(events.contains(&Event::Level));
    assert_eq!(world.level, 2);
    assert_eq!(world.state, State::Play);
}

#[test]
fn defeating_every_enemy_clears_the_level() {
    let mut world = blank();
    world.to_come = 0;
    dig(&mut world, &row(5, 10..=14));
    enemy(&mut world, (14, 5));
    world.enemies[0].mover.total = 1;
    world.player.facing = Dir::Right;
    let mut events = vec![world.step(FIRE)];
    events.extend(run(&mut world, STILL, 20));
    assert!(events.contains(&Event::Clear));
    assert!(world.crystals_left() > 0);
}

#[test]
fn a_level_is_not_clear_while_enemies_are_still_to_come() {
    let mut world = blank();
    world.to_come = 1;
    let events = run(&mut world, STILL, 50);
    assert!(!events.contains(&Event::Clear));
}

#[test]
fn an_extra_life_comes_every_ten_thousand_points() {
    let mut world = blank();
    world.score = EXTRA_LIFE - 10;
    world.cells[index((11, 5))].gold = true;
    dig(&mut world, &[(11, 5)]);
    let events = run(&mut world, go(Dir::Right), WALK_STEPS);
    assert!(events.contains(&Event::ExtraLife));
    assert_eq!(world.lives, LIVES + 1);
    assert_eq!(world.next_life, 2 * EXTRA_LIFE);
    assert!(world.take_sounds().contains(&Sound::ExtraLife));
}

#[test]
fn later_levels_are_denser_and_faster_up_to_caps() {
    let mut last = level::rules(1);
    for n in 2..=30 {
        let rules = level::rules(n);
        assert!(rules.enemies >= last.enemies);
        assert!(rules.alive >= last.alive);
        assert!(rules.spawn_every <= last.spawn_every);
        assert!(rules.walker_steps <= last.walker_steps);
        assert!(rules.boulders >= last.boulders && rules.clusters >= last.clusters);
        // A walking player always outruns a walker.
        assert!(rules.walker_steps > WALK_STEPS);
        assert!(rules.digger_steps > rules.walker_steps);
        last = rules;
    }
    assert!(level::rules(4).walker_steps < DIG_STEPS, "digging is risky");
    assert_eq!(level::rules(30), level::rules(100), "capped");
}

#[test]
fn levels_are_safe_at_the_spawn() {
    for seed in 0..60 {
        for n in 1..=12 {
            let map = level::generate(n, seed);
            let world_cell = |pos: Pos| map.cells[index(pos)];
            assert_eq!(map.spawn, SPAWN);
            for dx in -1..=1 {
                let pos = (SPAWN.0 + dx, SPAWN.1);
                assert!(!world_cell(pos).dirt, "pocket {seed} {n}");
                assert!(!world_cell(pos).crystal);
            }
            for &pos in &map.boulders {
                assert!(!no_boulder(n, pos), "{pos:?} {seed} {n}");
                assert!(pos.0 != SPAWN.0 || pos.1 > SPAWN.1, "over the spawn");
                let below = (pos.0, pos.1 + 1);
                let held = world_cell(below).dirt || map.boulders.contains(&below);
                assert!(held, "rests on dirt");
                let (dx, dy) = (pos.0 - SPAWN.0, pos.1 - SPAWN.1);
                assert!(dx.abs() + dy.abs() > 1, "next to the spawn");
            }
            assert!(!world_cell(map.den).dirt);
            assert!(map.cells.iter().filter(|c| c.crystal).count() >= 6);
        }
    }
}

#[test]
fn nothing_moves_on_its_own_at_the_start() {
    for seed in 0..30 {
        let mut world = World::new(seed);
        run(&mut world, STILL, FIRST_SPAWN - 1);
        assert!(world.boulders.iter().all(|b| b.fall == Fall::Resting));
        assert_eq!(world.lives, LIVES);
        let start = world.boulders.len();
        // The player can walk out of the pocket both ways.
        world.step(go(Dir::Left));
        assert!(world.player.mover.dir.is_some());
        assert_eq!(world.boulders.len(), start);
    }
}

fn snapshot(world: &World) -> (Vec<Cell>, Vec<Boulder>, Vec<Enemy>, u32, u32, State) {
    (
        world.cells.clone(),
        world.boulders.clone(),
        world.enemies.clone(),
        world.score,
        world.lives,
        world.state,
    )
}

#[test]
fn the_same_seed_and_input_give_the_same_game() {
    let play = |seed| {
        let mut world = World::new(seed);
        for i in 0..1_500u32 {
            let dir = Dir::ALL[(i / 40) as usize % 4];
            world.step(Input {
                dir: Some(dir),
                fire: i % 7 == 0,
            });
        }
        snapshot(&world)
    };
    assert_eq!(play(42), play(42));
    assert_ne!(play(42), play(43));
    assert_eq!(level::generate(3, 9), level::generate(3, 9));
    assert_ne!(level::generate(3, 9), level::generate(3, 10));
    assert_ne!(level::generate(3, 9), level::generate(4, 9));
}

#[test]
fn the_den_alternates_corners() {
    assert_eq!(level::den(1), (0, 0));
    assert_eq!(level::den(2), (COLS - 1, 0));
    assert_eq!(World::new(1).den, (0, 0));
}

#[test]
fn the_stick_points_four_ways_past_a_dead_zone() {
    let o = (100, 100);
    assert_eq!(stick_dir(o, o), None);
    assert_eq!(stick_dir(o, (100 + STICK_DEAD - 1, 100)), None);
    assert_eq!(stick_dir(o, (100 - STICK_DEAD + 1, 104)), None);
    assert_eq!(stick_dir(o, (100 + STICK_DEAD, 100)), Some(Dir::Right));
    assert_eq!(stick_dir(o, (80, 95)), Some(Dir::Left));
    assert_eq!(stick_dir(o, (95, 80)), Some(Dir::Up));
    assert_eq!(stick_dir(o, (105, 130)), Some(Dir::Down));
}

#[test]
fn each_finger_keeps_the_control_it_landed_on() {
    let mut thumbs = Thumbs::default();
    let split = 200;
    thumbs.press(1, (50, 300), split);
    thumbs.press(2, (300, 300), split);
    assert!(thumbs.fire());
    assert_eq!(thumbs.dir(), None, "landing is no tilt");
    thumbs.slide(1, (90, 300));
    assert_eq!(thumbs.dir(), Some(Dir::Right));
    assert!(thumbs.fire(), "both at once");
    // The stick thumb slides over the split: still the stick.
    thumbs.slide(1, (260, 300));
    assert_eq!(thumbs.dir(), Some(Dir::Right));
    // The fire thumb slides left: still fire, and no stick.
    thumbs.slide(2, (20, 20));
    assert!(thumbs.fire());
    assert_eq!(thumbs.stick(), Some(((50, 300), (260, 300))));
    thumbs.release(1);
    assert_eq!(thumbs.dir(), None);
    assert!(thumbs.fire());
    thumbs.release(2);
    assert!(!thumbs.fire());
}

#[test]
fn the_oldest_stick_thumb_steers_and_a_new_press_replaces_its_own() {
    let mut thumbs = Thumbs::default();
    thumbs.press(1, (50, 50), 200);
    thumbs.slide(1, (50, 10));
    thumbs.press(2, (60, 60), 200);
    thumbs.slide(2, (100, 60));
    assert_eq!(thumbs.dir(), Some(Dir::Up));
    thumbs.press(1, (300, 50), 200);
    assert_eq!(thumbs.dir(), Some(Dir::Right), "finger 1 now fires");
    assert!(thumbs.fire());
    thumbs.clear();
    assert_eq!((thumbs.dir(), thumbs.fire()), (None, false));
}
