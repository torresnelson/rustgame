//! Rules tests: the maze, spawns, shells (bounces, sweeps, arming,
//! caps), rounds and the match, the computer and the stick.

use super::cpu::{Cpu, Level, flee, shot_hits, threat, waypoint};
use super::maze::{LOOPS, index};
use super::*;

const IDLE: Controls = Controls {
    turn: 0.0,
    drive: 0.0,
    fire: false,
};
const FIRE: Controls = Controls {
    turn: 0.0,
    drive: 0.0,
    fire: true,
};

fn near(a: Vec2, b: Vec2) -> bool {
    (a - b).length() < 1e-3
}

/// A battle in an open field (no walls but the border), fighting, with
/// the tanks at `a` and `b` facing `angles`.
fn open_battle(a: Vec2, b: Vec2, angles: [f32; 2]) -> Battle {
    let mut battle = Battle::new(1);
    battle.maze = Maze::open();
    battle.tanks = [Tank::new(a, angles[0]), Tank::new(b, angles[1])];
    battle.phase = Phase::Fight;
    battle
}

fn shell(pos: Vec2, vel: Vec2, owner: usize, age: u32) -> Shell {
    Shell {
        pos,
        vel,
        owner,
        age,
        bounces: 0,
    }
}

/// Whether the straight move from `a` to `b` passes through a wall (the
/// wall grown by a little less than a shell's radius), checked by
/// sampling every quarter pixel: independent of the sweep under test.
fn passes_a_wall(maze: &Maze, a: Vec2, b: Vec2) -> bool {
    let samples = ((b - a).length() * 4.0).ceil().max(1.0) as usize;
    (0..=samples).any(|k| {
        let p = a + (b - a) * (k as f32 / samples as f32);
        maze.walls().iter().any(|w| w.holds(p, SHELL_RADIUS - 0.05))
    })
}

#[test]
fn every_maze_is_connected_with_loops() {
    for seed in 0..300 {
        let maze = Maze::generate(&mut fastrand::Rng::with_seed(seed));
        let distance = maze.distances((0, 0));
        assert!(distance.iter().all(Option::is_some), "seed {seed}");
        assert_eq!(maze.openings(), COLS * ROWS - 1 + LOOPS, "seed {seed}");
        // Every cell has a way out: no tank is ever boxed in.
        for r in 0..ROWS {
            for c in 0..COLS {
                assert!(maze.neighbours((c, r)).count() >= 1);
            }
        }
    }
}

#[test]
fn mazes_differ_by_seed_and_repeat_with_one() {
    let maze = |seed| Maze::generate(&mut fastrand::Rng::with_seed(seed));
    assert_eq!(maze(7), maze(7));
    assert_ne!(maze(7), maze(8));
}

#[test]
fn the_walls_are_the_border_and_the_cell_walls() {
    let open = Maze::open();
    assert_eq!(open.walls().len(), 4);
    assert_eq!(open.openings(), (COLS - 1) * ROWS + COLS * (ROWS - 1));
    let maze = Maze::generate(&mut fastrand::Rng::with_seed(3));
    let inner = (COLS - 1) * ROWS + COLS * (ROWS - 1) - maze.openings();
    assert_eq!(maze.walls().len(), 4 + inner);
    for wall in maze.walls() {
        assert!(wall.x >= 0.0 && wall.y >= 0.0);
        assert!(wall.x + wall.w <= WIDTH && wall.y + wall.h <= HEIGHT);
    }
    // Cell centres sit in the middle of the corridors, clear of walls.
    for r in 0..ROWS {
        for c in 0..COLS {
            let middle = cell_center((c, r));
            assert_eq!(cell_of(middle), (c, r));
            for wall in maze.walls() {
                assert!(!wall.holds(middle, TANK_RADIUS + 5.0));
            }
        }
    }
}

#[test]
fn every_wall_is_a_thin_strip_one_cell_long_or_a_border() {
    for seed in 0..100 {
        let maze = Maze::generate(&mut fastrand::Rng::with_seed(seed));
        let (border, inner) = maze.walls().split_at(4);
        for wall in border {
            let sides = [(wall.w, WIDTH), (wall.h, HEIGHT)];
            assert!(
                sides == [(WALL, WIDTH), (HEIGHT, HEIGHT)]
                    || sides == [(WIDTH, WIDTH), (WALL, HEIGHT)],
                "seed {seed}: {wall:?}"
            );
        }
        for wall in inner {
            let (w, h) = (wall.w, wall.h);
            assert!(
                (w, h) == (WALL, CELL + WALL) || (w, h) == (CELL + WALL, WALL),
                "seed {seed}: {wall:?}"
            );
            // On a grid line, from one line crossing to the next.
            assert_eq!(wall.x % CELL, 0.0, "seed {seed}: {wall:?}");
            assert_eq!(wall.y % CELL, 0.0, "seed {seed}: {wall:?}");
        }
    }
}

#[test]
fn the_tanks_start_far_apart_facing_an_open_way() {
    for seed in 0..300 {
        let battle = Battle::new(seed);
        let [a, b] = battle.tanks;
        let (ca, cb) = (cell_of(a.pos), cell_of(b.pos));
        assert!(ca.0 < SPAWN_COLUMNS && cb.0 >= COLS - SPAWN_COLUMNS);
        assert!((a.pos - b.pos).length() >= 7.0 * CELL, "seed {seed}");
        let path = battle.maze.distances(ca)[index(cb)].unwrap();
        assert!(path as usize > COLS - 2 * SPAWN_COLUMNS, "seed {seed}");
        for (tank, cell) in [(a, ca), (b, cb)] {
            let dir = Dir::ALL
                .into_iter()
                .find(|d| (d.angle() - tank.angle).abs() < 1e-6)
                .unwrap();
            assert!(battle.maze.is_open(cell, dir), "seed {seed}");
        }
        assert_eq!(battle.phase, Phase::Ready(READY_STEPS));
    }
}

#[test]
fn a_shell_turns_back_off_a_wall() {
    let mut battle = open_battle(Vec2::new(40.0, 40.0), Vec2::new(40.0, 200.0), [0.0, 0.0]);
    let start = Vec2::new(300.0, 100.0);
    battle.shells.push(shell(start, Vec2::new(3.0, 1.0), 0, 50));
    for _ in 0..30 {
        battle.step([IDLE; 2]);
    }
    let shell = battle.shells[0];
    assert!(near(shell.vel, Vec2::new(-3.0, 1.0)), "{:?}", shell.vel);
    assert_eq!(shell.bounces, 1);
    assert!(shell.pos.x <= WIDTH - WALL - SHELL_RADIUS);
    // Off the floor: y turns back, x does not.
    battle.shells[0] = Shell {
        pos: Vec2::new(200.0, 200.0),
        vel: Vec2::new(-1.0, 3.0),
        ..shell
    };
    for _ in 0..20 {
        battle.step([IDLE; 2]);
    }
    assert!(near(battle.shells[0].vel, Vec2::new(-1.0, -3.0)));
}

#[test]
fn a_shell_into_a_corner_comes_straight_back() {
    let maze = Maze::open();
    let inner = Vec2::new(WIDTH - WALL - SHELL_RADIUS, WALL + SHELL_RADIUS);
    // Aimed exactly at the inner top-right corner, at 45 degrees.
    let vel = Vec2::new(2.0, -2.0);
    let start = inner - vel * 10.0;
    let mut pos = start;
    let mut v = vel;
    let mut bounces = 0;
    for _ in 0..20 {
        let flight = bounce_path(&maze, pos, v, SHELL_BOUNCES);
        pos = *flight.points.last().unwrap();
        v = flight.vel;
        bounces += flight.bounces;
    }
    assert!(near(v, -vel), "{v:?}");
    assert!((1..=2).contains(&bounces), "{bounces}");
    assert!(
        (pos - start).length() < 0.01,
        "back where it came from: {pos:?}"
    );
    // Off a corner's point dead on, it turns back on both axes.
    let post = Block::new(100.0, 100.0, 6.0, 6.0);
    let (_, face) = sweep_box(Vec2::new(90.0, 90.0), Vec2::new(10.0, 10.0), post, 1.5).unwrap();
    assert_eq!(face, Face::Corner);
    let (_, face) = sweep_box(Vec2::new(90.0, 102.0), Vec2::new(10.0, 1.0), post, 1.5).unwrap();
    assert_eq!(face, Face::Side);
    let (_, face) = sweep_box(Vec2::new(102.0, 90.0), Vec2::new(1.0, 10.0), post, 1.5).unwrap();
    assert_eq!(face, Face::End);
}

#[test]
fn shells_never_pass_through_walls_even_far_faster_than_they_fly() {
    let mut rng = fastrand::Rng::with_seed(99);
    for seed in 0..40 {
        let maze = Maze::generate(&mut fastrand::Rng::with_seed(seed));
        for speed in [SHELL_SPEED, 12.0, 40.0] {
            let cell = (rng.usize(0..COLS), rng.usize(0..ROWS));
            let mut pos = cell_center(cell);
            let mut vel = Vec2::from_angle(rng.f32() * TAU) * speed;
            for _ in 0..200 {
                let flight = bounce_path(&maze, pos, vel, u32::MAX);
                for leg in flight.points.windows(2) {
                    assert!(
                        !passes_a_wall(&maze, leg[0], leg[1]),
                        "seed {seed} speed {speed}: {leg:?}"
                    );
                }
                pos = *flight.points.last().unwrap();
                vel = flight.vel;
                assert!((vel.length() - speed).abs() < 1e-3, "speed kept");
            }
        }
    }
}

#[test]
fn shells_never_skip_a_tank_even_far_faster_than_they_fly() {
    for speed in [SHELL_SPEED, 12.0, 40.0] {
        for gap in [12.0f32, 20.0, 31.0, 38.0] {
            let tank = Tank::new(Vec2::new(150.0 + gap, 100.0), 0.0);
            let other = Tank::new(Vec2::new(20.0, 20.0), 0.0);
            let maze = Maze::open();
            let mut shot = shell(Vec2::new(150.0, 100.0), Vec2::new(speed, 0.0), 0, 0);
            let mut hit = None;
            for _ in 0..20 {
                hit = shot.fly(&maze, &[other, tank]).0.or(hit);
                if hit.is_some() {
                    break;
                }
            }
            assert_eq!(hit, Some(1), "speed {speed} gap {gap}");
        }
    }
    // A glancing pass just outside the reach misses.
    let tank = Tank::new(
        Vec2::new(200.0, 100.0 + TANK_RADIUS + SHELL_RADIUS + 0.2),
        0.0,
    );
    let mut shot = shell(Vec2::new(150.0, 100.0), Vec2::new(40.0, 0.0), 0, 0);
    let other = Tank::new(Vec2::new(20.0, 20.0), 0.0);
    for _ in 0..3 {
        assert_eq!(shot.fly(&Maze::open(), &[other, tank]).0, None);
    }
}

#[test]
fn a_shell_cannot_hit_its_own_tank_until_it_is_armed() {
    let maze = Maze::open();
    let tanks = [
        Tank::new(Vec2::new(100.0, 100.0), 0.0),
        Tank::new(Vec2::new(300.0, 100.0), 0.0),
    ];
    let through = Vec2::new(90.0, 100.0);
    let mut unarmed = shell(through, Vec2::new(SHELL_SPEED, 0.0), 0, ARM_STEPS - 1);
    assert_eq!(unarmed.fly(&maze, &tanks).0, None, "flies over its tank");
    let mut armed = shell(through, Vec2::new(SHELL_SPEED, 0.0), 0, ARM_STEPS);
    assert_eq!(armed.fly(&maze, &tanks).0, Some(0), "owner hit once armed");
    let mut enemy = shell(through, Vec2::new(SHELL_SPEED, 0.0), 1, 0);
    assert_eq!(enemy.fly(&maze, &tanks).0, Some(0), "others at once");
}

#[test]
fn a_shot_point_blank_into_a_wall_spares_the_tank_then_kills_it_from_afar() {
    // Facing the right border from 13 px: the shell is back within the
    // arming time and flies over the tank.
    let x = WIDTH - WALL - 13.0;
    let mut battle = open_battle(Vec2::new(x, 100.0), Vec2::new(40.0, 40.0), [0.0, 0.0]);
    battle.step([FIRE, IDLE]);
    for _ in 0..ARM_STEPS {
        assert_eq!(battle.step([IDLE; 2]), Event::Nothing);
    }
    assert!(battle.tanks[0].alive);
    // Fired from far off the wall, the shell comes back armed.
    let mut battle = open_battle(Vec2::new(250.0, 100.0), Vec2::new(40.0, 40.0), [0.0, 0.0]);
    battle.step([FIRE, IDLE]);
    let mut event = Event::Nothing;
    for _ in 0..200 {
        event = battle.step([IDLE; 2]);
        if event != Event::Nothing {
            break;
        }
    }
    assert_eq!(event, Event::Round(Outcome::Win(1)));
    assert!(!battle.tanks[0].alive);
    assert_eq!(battle.wins, [0, 1]);
}

#[test]
fn each_tank_has_five_shells_at_most_and_reloads_between_shots() {
    let mut battle = open_battle(Vec2::new(40.0, 40.0), Vec2::new(40.0, 200.0), [0.0, 0.0]);
    battle.step([FIRE, IDLE]);
    battle.step([FIRE, IDLE]);
    assert_eq!(battle.shells_of(0), 1, "reloading");
    battle.take_sounds();
    for _ in 0..8 {
        for _ in 0..RELOAD {
            battle.step([IDLE; 2]);
        }
        battle.step([FIRE, IDLE]);
    }
    assert_eq!(battle.shells_of(0), MAX_SHELLS);
    let sounds = battle.take_sounds();
    let count = |s: Sound| sounds.iter().filter(|&&x| x == s).count();
    assert_eq!(count(Sound::Fire), MAX_SHELLS - 1);
    assert_eq!(count(Sound::Empty), 4);
    assert_eq!(battle.shells_of(1), 0);
}

#[test]
fn shells_fizzle_after_their_life_or_their_bounces() {
    let mut battle = open_battle(Vec2::new(40.0, 40.0), Vec2::new(60.0, 40.0), [0.0, 0.0]);
    // Up and down a short way between the floor and the roof... far
    // from both tanks.
    battle
        .shells
        .push(shell(Vec2::new(300.0, 120.0), Vec2::new(0.0, 0.01), 0, 0));
    for _ in 0..SHELL_LIFE {
        battle.step([IDLE; 2]);
    }
    assert_eq!(battle.shells.len(), 1);
    battle.step([IDLE; 2]);
    assert!(battle.shells.is_empty(), "too old");

    battle
        .shells
        .push(shell(Vec2::new(300.0, 120.0), Vec2::new(0.0, 40.0), 0, 0));
    let mut steps = 0;
    while !battle.shells.is_empty() {
        let bounces = battle.shells[0].bounces;
        assert!(bounces <= SHELL_BOUNCES);
        battle.step([IDLE; 2]);
        steps += 1;
        assert!(steps < 100);
    }
}

#[test]
fn two_tanks_hit_in_one_step_is_a_draw() {
    let mut battle = open_battle(Vec2::new(100.0, 60.0), Vec2::new(250.0, 160.0), [0.0, 0.0]);
    battle
        .shells
        .push(shell(Vec2::new(100.0, 40.0), Vec2::new(0.0, 3.0), 1, 20));
    battle
        .shells
        .push(shell(Vec2::new(250.0, 140.0), Vec2::new(0.0, 3.0), 0, 20));
    let mut event = Event::Nothing;
    for _ in 0..10 {
        event = battle.step([IDLE; 2]);
        if event != Event::Nothing {
            break;
        }
    }
    assert_eq!(event, Event::Round(Outcome::Draw));
    assert_eq!(battle.wins, [0, 0]);
    assert!(battle.tanks.iter().all(|t| !t.alive));
    assert_eq!(
        battle.phase,
        Phase::End {
            left: END_STEPS,
            outcome: Outcome::Draw
        }
    );
    let mut sounds = battle.take_sounds();
    for _ in 0..END_STEPS {
        battle.step([IDLE; 2]);
        sounds.extend(battle.take_sounds());
    }
    assert!(sounds.contains(&Sound::Explode) && sounds.contains(&Sound::Draw));
}

#[test]
fn rounds_go_on_in_new_mazes_until_five_wins_take_the_match() {
    let mut battle = Battle::new(5);
    assert_eq!(battle.step([FIRE; 2]), Event::Nothing, "waiting");
    for _ in 1..READY_STEPS - 1 {
        battle.step([IDLE; 2]);
    }
    assert_eq!(battle.step([IDLE; 2]), Event::Fight);
    assert!(battle.shells.is_empty(), "no shots while waiting");
    for round in 1..=WINS_TO_MATCH {
        assert_eq!(battle.round, round);
        assert!(battle.fighting());
        let maze = battle.maze.clone();
        // A shell from tank 0 right on tank 1.
        let target = battle.tanks[1].pos;
        battle.shells.push(shell(
            target - Vec2::new(4.0, 0.0),
            Vec2::new(3.0, 0.0),
            0,
            30,
        ));
        assert_eq!(battle.step([IDLE; 2]), Event::Round(Outcome::Win(0)));
        assert_eq!(battle.wins, [round, 0]);
        let mut sounds = battle.take_sounds();
        let mut last = Event::Nothing;
        for _ in 0..END_STEPS {
            last = battle.step([FIRE, IDLE]);
            sounds.extend(battle.take_sounds());
            assert!(battle.shells.iter().all(|s| s.owner != 0 || s.age > 0));
        }
        assert!(sounds.contains(&Sound::Explode));
        if round < WINS_TO_MATCH {
            assert_eq!(last, Event::NewRound);
            assert!(sounds.contains(&Sound::RoundWin));
            assert_ne!(battle.maze, maze, "a new maze");
            assert!(battle.tanks.iter().all(|t| t.alive));
            for _ in 0..READY_STEPS {
                battle.step([IDLE; 2]);
            }
        } else {
            assert_eq!(last, Event::Match(0));
            assert!(sounds.contains(&Sound::MatchWin));
            assert!(!sounds.contains(&Sound::RoundWin));
            assert_eq!(battle.phase, Phase::Over(0));
            assert_eq!(battle.match_winner(), Some(0));
        }
    }
    assert_eq!(battle.step([FIRE; 2]), Event::Nothing, "over");
}

#[test]
fn tanks_turn_drive_and_stay_out_of_walls_and_each_other() {
    let mut rng = fastrand::Rng::with_seed(4);
    for seed in 0..20 {
        let mut battle = Battle::new(seed);
        battle.phase = Phase::Fight;
        // Put them next to each other to make them shove.
        battle.tanks[1].pos = battle.tanks[0].pos + Vec2::new(20.0, 0.0);
        battle.tanks[1].pos = settle(&battle.maze, battle.tanks[1].pos);
        for _ in 0..1500 {
            let random = |rng: &mut fastrand::Rng| Controls {
                turn: rng.f32() * 2.0 - 1.0,
                drive: rng.f32() * 2.4 - 1.2,
                fire: false,
            };
            battle.step([random(&mut rng), random(&mut rng)]);
            for tank in battle.tanks {
                for wall in battle.maze.walls() {
                    let d = (tank.pos - wall.closest(tank.pos)).length();
                    assert!(d >= TANK_RADIUS - 0.01, "seed {seed}");
                }
            }
            let gap = (battle.tanks[0].pos - battle.tanks[1].pos).length();
            assert!(gap >= 2.0 * TANK_RADIUS - 1.0, "seed {seed}: {gap}");
        }
    }
    // Forward is faster than back, and a turn takes 1.75 s.
    let mut battle = open_battle(Vec2::new(100.0, 100.0), Vec2::new(300.0, 200.0), [0.0, 0.0]);
    let ahead = Controls::keys(true, false, false, false);
    battle.step([ahead, IDLE]);
    assert!(near(battle.tanks[0].pos, Vec2::new(101.0, 100.0)));
    battle.step([Controls::keys(false, true, false, false), IDLE]);
    assert!(near(battle.tanks[0].pos, Vec2::new(100.4, 100.0)));
    for _ in 0..(TAU / TURN_SPEED).round() as usize {
        battle.step([Controls::keys(false, false, false, true), IDLE]);
    }
    assert!(angle_diff(battle.tanks[0].angle, 0.0).abs() < 0.05);
}

#[test]
fn the_path_step_always_goes_towards_the_other_tank() {
    let mut rng = fastrand::Rng::with_seed(12);
    for seed in 0..50 {
        let maze = Maze::generate(&mut fastrand::Rng::with_seed(seed));
        for _ in 0..20 {
            let from = (rng.usize(0..COLS), rng.usize(0..ROWS));
            let to = (rng.usize(0..COLS), rng.usize(0..ROWS));
            let distance = maze.distances(to);
            match maze.next_step(from, to) {
                None => assert_eq!(from, to),
                Some(next) => {
                    assert!(maze.neighbours(from).any(|n| n == next));
                    assert_eq!(
                        distance[index(next)].unwrap() + 1,
                        distance[index(from)].unwrap()
                    );
                    // The waypoint from the middle of the cell is the
                    // middle of that next cell.
                    let goal = cell_center(to);
                    assert_eq!(waypoint(&maze, cell_center(from), goal), cell_center(next));
                }
            }
        }
    }
    // Off the line, it first heads back to the middle of its cell.
    let maze = Maze::open();
    let middle = cell_center((2, 2));
    let off = middle + Vec2::new(0.0, 6.0);
    assert_eq!(waypoint(&maze, off, cell_center((6, 2))), middle);
}

#[test]
fn the_computer_hunts_down_a_tank_that_sits_still() {
    for level in Level::ALL {
        for seed in 0..6 {
            let mut battle = Battle::new(seed);
            let mut cpu = Cpu::new(level, seed);
            let mut outcome = None;
            for _ in 0..60 * 60 {
                let controls = cpu.controls(&battle, 1);
                if let Event::Round(o) = battle.step([IDLE, controls]) {
                    outcome = Some(o);
                    break;
                }
            }
            assert_eq!(
                outcome,
                Some(Outcome::Win(1)),
                "{level:?} seed {seed}: {:?}",
                battle.tanks
            );
        }
    }
}

#[test]
fn the_computer_fires_down_a_clear_line_and_holds_fire_without_one() {
    let mut battle = open_battle(Vec2::new(60.0, 115.0), Vec2::new(300.0, 115.0), [0.0, PI]);
    let mut cpu = Cpu::new(Level::Hard, 1);
    assert_eq!(shot_hits(&battle, 1, PI, 0), Some(0));
    assert_eq!(
        shot_hits(&battle, 1, 0.0, 0),
        None,
        "the far wall is too far"
    );
    let mut fired = false;
    for _ in 0..Level::Hard.reaction() + Level::Hard.think() + 3 {
        let controls = cpu.controls(&battle, 1);
        fired |= controls.fire;
        battle.step([IDLE, controls]);
    }
    assert!(fired);
    // Walled into its cell, it never fires.
    let mut battle = Battle::new(1);
    battle.maze = Maze::with_walls(vec![true; COLS * ROWS], vec![true; COLS * ROWS]);
    battle.tanks = [
        Tank::new(cell_center((0, ROWS - 1)), 0.0),
        Tank::new(cell_center((COLS - 1, ROWS - 1)), PI),
    ];
    battle.phase = Phase::Fight;
    let mut cpu = Cpu::new(Level::Hard, 2);
    for _ in 0..40 {
        let controls = cpu.controls(&battle, 1);
        assert!(!controls.fire);
        battle.step([IDLE, controls]);
    }
}

#[test]
fn the_computer_sees_a_shell_coming_and_drives_out_of_its_way() {
    let mut battle = open_battle(
        Vec2::new(60.0, 100.0),
        Vec2::new(200.0, 100.0),
        [0.0, -PI / 2.0],
    );
    battle.shells.push(shell(
        Vec2::new(120.0, 100.0),
        Vec2::new(SHELL_SPEED, 0.0),
        0,
        30,
    ));
    assert!(
        threat(&battle, 1, Level::Easy.look_ahead()).is_none(),
        "easy never looks"
    );
    let away = threat(&battle, 1, Level::Hard.look_ahead()).expect("seen");
    assert!(away.x.abs() < 1e-3, "out to the side: {away:?}");
    let controls = flee(battle.tanks[1].angle, away);
    assert!(controls.drive != 0.0, "facing across the path, it drives");
    let mut cpu = Cpu::new(Level::Hard, 3);
    for _ in 0..60 {
        let controls = cpu.controls(&battle, 1);
        battle.step([IDLE, controls]);
    }
    assert!(battle.tanks[1].alive, "hard dodges a shell it sees coming");
}

#[test]
fn the_same_seed_and_inputs_play_the_same_match() {
    let play = |seed: u64| {
        let mut battle = Battle::new(seed);
        let mut cpu = Cpu::new(Level::Normal, seed);
        for step in 0..3000u32 {
            let player = Controls {
                turn: ((step / 50) % 3) as f32 - 1.0,
                drive: 1.0,
                fire: step % 37 == 0,
            };
            let controls = cpu.controls(&battle, 1);
            battle.step([player, controls]);
        }
        battle
    };
    let a = play(21);
    assert_eq!(a, play(21));
    assert_ne!(a, play(22));
}

#[test]
fn a_stick_turns_the_tank_towards_it_and_drives_once_facing_it() {
    let start = Vec2::new(100.0, 100.0);
    assert_eq!(
        stick_tilt(start, start + Vec2::new(64.0, 0.0)),
        Vec2::new(1.0, 0.0)
    );
    assert_eq!(
        stick_tilt(start, start + Vec2::new(0.0, 16.0)),
        Vec2::new(0.0, 0.5)
    );
    assert_eq!(
        steer(0.0, Vec2::new(0.1, 0.0)),
        Controls::default(),
        "dead zone"
    );
    let ahead = steer(0.0, Vec2::new(1.0, 0.0));
    assert_eq!((ahead.turn, ahead.drive), (0.0, 1.0));
    let behind = steer(0.0, Vec2::new(-1.0, 0.0));
    assert_eq!(behind.drive, 0.0, "turns on the spot first");
    assert_eq!(behind.turn.abs(), 1.0);
    let down = steer(0.0, Vec2::new(0.0, 1.0));
    assert_eq!(
        (down.turn, down.drive),
        (1.0, 0.0),
        "clockwise to face down"
    );
    let slight = steer(0.0, Vec2::new(0.5, 0.01));
    assert!(slight.turn > 0.0 && slight.turn < 1.0 && slight.drive > 0.45);
    // Steering by stick ends up facing it and moving along it.
    let mut battle = open_battle(Vec2::new(100.0, 100.0), Vec2::new(300.0, 200.0), [0.0, 0.0]);
    for _ in 0..120 {
        let controls = steer(battle.tanks[0].angle, Vec2::new(0.0, -1.0));
        battle.step([controls, IDLE]);
    }
    assert!(angle_diff(battle.tanks[0].angle, -PI / 2.0).abs() < 1e-3);
    assert!(battle.tanks[0].pos.y < 50.0);
}

#[test]
fn keys_turn_and_drive() {
    assert_eq!(
        Controls::keys(false, false, false, false),
        Controls::default()
    );
    let c = Controls::keys(true, false, true, false);
    assert_eq!((c.turn, c.drive), (-1.0, 1.0));
    let c = Controls::keys(true, true, true, true);
    assert!(!c.moves(), "opposites cancel");
}
