use super::*;

/// A game in `mode` on a board of walls and pillars only: no blocks,
/// nothing hidden, no enemies.
fn open(mode: Mode) -> Blast {
    let mut blast = Blast::new(mode, 7);
    blast.board = Board::empty();
    blast.hidden.clear();
    blast.enemies.clear();
    blast.exit_open = true;
    blast
}

fn go(dir: Dir) -> Input {
    Input {
        want: Some(dir),
        ..Input::default()
    }
}

const BOMB: Input = Input {
    want: None,
    also: None,
    bomb: true,
};

fn idle(blast: &mut Blast, steps: u32) {
    for _ in 0..steps {
        blast.step(&[]);
    }
}

fn bomb(blast: &mut Blast, cell: Cell, fuse: u32, range: i32) {
    blast.bombs.push(Bomb {
        cell,
        owner: 0,
        fuse,
        range,
    });
}

fn flame_cells(blast: &Blast) -> Vec<Cell> {
    let mut cells: Vec<Cell> = blast.flames.iter().map(|f| f.cell).collect();
    cells.sort_unstable();
    cells
}

fn part(blast: &Blast, cell: Cell) -> Option<Part> {
    blast.flames.iter().find(|f| f.cell == cell).map(|f| f.part)
}

/// Walk miner `i` `dir` until it stands on the middle of `cell`.
fn walk_to(blast: &mut Blast, i: usize, dir: Dir, cell: Cell) {
    for _ in 0..200 {
        if blast.players[i].pos == centre(cell) {
            return;
        }
        let mut inputs = [Input::default(); 2];
        inputs[i] = go(dir);
        blast.step(&inputs[..blast.players.len()]);
    }
    panic!("miner {i} did not reach {cell:?}: {:?}", blast.players[i]);
}

#[test]
fn the_grid_has_a_wall_round_and_pillars_on_even_cells() {
    let board = Board::empty();
    for (x, y) in cells() {
        let edge = x == 0 || y == 0 || x == COLS - 1 || y == ROWS - 1;
        let expected = if edge {
            Tile::Wall
        } else if x % 2 == 0 && y % 2 == 0 {
            Tile::Pillar
        } else {
            Tile::Floor
        };
        assert_eq!(board.tile((x, y)), expected, "({x}, {y})");
    }
    assert_eq!(board.tile((-1, 3)), Tile::Wall, "outside is wall");
    assert_eq!((WIDTH, HEIGHT), (240, 208));
}

#[test]
fn spawn_corners_are_clear_and_reachable_for_every_seed() {
    for seed in 0..200 {
        for mode in [Mode::Solo, Mode::Versus] {
            let blast = Blast::new(mode, seed);
            for corner in SPAWNS {
                let l = spawn_cells(corner);
                for cell in l {
                    assert_eq!(blast.board.tile(cell), Tile::Floor, "{seed} {cell:?}");
                }
                // The corner reaches both arms of its L.
                for arm in &l[1..] {
                    let (dx, dy) = (arm.0 - corner.0, arm.1 - corner.1);
                    assert_eq!(dx.abs() + dy.abs(), 1, "{arm:?} is beside {corner:?}");
                }
            }
            for (i, player) in blast.players.iter().enumerate() {
                assert_eq!(player.pos, centre(SPAWNS[i]));
            }
            for enemy in &blast.enemies {
                let (x, y) = cell_of(enemy.pos);
                assert!((x - 1).abs() + (y - 1).abs() >= ENEMY_DISTANCE, "{seed}");
                assert_eq!(blast.board.tile((x, y)), Tile::Floor);
            }
        }
    }
}

#[test]
fn the_first_bomb_can_be_escaped_round_the_pillar() {
    // The opening every level and round allows: step beside the corner,
    // drop a bomb, go back and round the corner out of its cross.
    for seed in 0..40 {
        let mut blast = Blast::new(Mode::Solo, seed);
        blast.enemies.clear();
        blast.exit_open = true; // no exit-open event in the way
        walk_to(&mut blast, 0, Dir::Right, (2, 1));
        blast.step(&[BOMB]);
        assert_eq!(blast.bombs.len(), 1);
        walk_to(&mut blast, 0, Dir::Left, (1, 1));
        walk_to(&mut blast, 0, Dir::Down, (1, 2));
        idle(&mut blast, FUSE_STEPS);
        assert!(blast.bombs.is_empty(), "{seed}: it burst");
        assert!(blast.players[0].alive(), "{seed}: {:?}", blast.players[0]);
        assert_eq!(blast.lives, START_LIVES);
    }
}

#[test]
fn a_burst_is_a_cross_as_long_as_the_range() {
    let mut blast = open(Mode::Solo);
    bomb(&mut blast, (5, 5), 1, 2);
    blast.step(&[]);
    let mut cross: Vec<Cell> = (3..=7).map(|x| (x, 5)).collect();
    cross.extend([(5, 3), (5, 4), (5, 6), (5, 7)]);
    cross.sort_unstable();
    assert_eq!(flame_cells(&blast), cross);
    assert_eq!(part(&blast, (5, 5)), Some(Part::Centre));
    assert_eq!(part(&blast, (6, 5)), Some(Part::Arm(true)));
    assert_eq!(part(&blast, (5, 4)), Some(Part::Arm(false)));
    assert_eq!(part(&blast, (7, 5)), Some(Part::End(Dir::Right)));
    assert_eq!(part(&blast, (5, 3)), Some(Part::End(Dir::Up)));
    // Flames burn out.
    idle(&mut blast, FLAME_STEPS);
    assert!(blast.flames.is_empty());
}

#[test]
fn flames_stop_before_pillars_and_walls() {
    let mut blast = open(Mode::Solo);
    // Between two pillars: no flame sideways.
    bomb(&mut blast, (5, 4), 1, 3);
    // In a corner: nothing into the wall.
    bomb(&mut blast, (13, 11), 1, 3);
    blast.step(&[]);
    let cells = flame_cells(&blast);
    for cell in [(4, 4), (6, 4), (14, 11), (13, 12)] {
        assert!(!cells.contains(&cell), "{cell:?}");
    }
    for cell in [(5, 1), (5, 7), (10, 11), (13, 8)] {
        assert!(cells.contains(&cell), "{cell:?}");
    }
    assert!(!cells.contains(&(5, 0)), "walls stop flames");
}

#[test]
fn flames_stop_at_the_first_block_and_break_it() {
    let mut blast = open(Mode::Solo);
    blast.board.set((6, 5), Tile::Block);
    blast.board.set((7, 5), Tile::Block);
    bomb(&mut blast, (5, 5), 1, 3);
    blast.step(&[]);
    assert_eq!(part(&blast, (6, 5)), Some(Part::End(Dir::Right)));
    assert_eq!(part(&blast, (7, 5)), None, "only the first block");
    assert_eq!(blast.crumbling, [((6, 5), 1)]);
    assert_eq!(blast.score, BLOCK_POINTS);
    assert!(blast.take_sounds().contains(&Sound::Break));
    // It still blocks while it crumbles, then it is floor.
    assert_eq!(blast.board.tile((6, 5)), Tile::Block);
    idle(&mut blast, CRUMBLE_STEPS);
    assert_eq!(blast.board.tile((6, 5)), Tile::Floor);
    assert_eq!(blast.board.tile((7, 5)), Tile::Block);
}

#[test]
fn a_bomb_in_the_flames_bursts_at_once_in_a_chain() {
    let mut blast = open(Mode::Solo);
    bomb(&mut blast, (3, 5), 1, 2);
    bomb(&mut blast, (5, 5), 100, 2);
    bomb(&mut blast, (7, 5), 100, 1);
    blast.step(&[]);
    assert!(blast.bombs.is_empty(), "all three burst in one step");
    let cells = flame_cells(&blast);
    // The second bomb's own arms and the third's reach.
    for cell in [(5, 3), (5, 7), (8, 5), (7, 6)] {
        assert!(cells.contains(&cell), "{cell:?}");
    }
    assert_eq!(part(&blast, (5, 5)), Some(Part::Centre));
    let booms = blast.take_sounds();
    assert_eq!(booms.iter().filter(|&&s| s == Sound::Boom).count(), 1);
}

#[test]
fn a_bomb_dropped_into_burning_flames_bursts() {
    let mut blast = open(Mode::Solo);
    bomb(&mut blast, (5, 5), 1, 1);
    blast.step(&[]);
    bomb(&mut blast, (6, 5), FUSE_STEPS, 1);
    blast.step(&[]);
    assert!(blast.bombs.is_empty());
    assert_eq!(part(&blast, (7, 5)), Some(Part::End(Dir::Right)));
}

#[test]
fn the_fuse_fizzes_once_before_the_burst() {
    let mut blast = open(Mode::Solo);
    blast.step(&[]);
    blast.take_sounds();
    bomb(&mut blast, (7, 7), FUSE_STEPS, 1);
    let mut sounds = Vec::new();
    for _ in 0..FUSE_STEPS {
        blast.step(&[]);
        sounds.extend(blast.take_sounds());
    }
    assert_eq!(sounds, [Sound::Fuse, Sound::Boom]);
}

#[test]
fn bombs_block_walking_but_not_the_one_just_dropped() {
    let mut blast = open(Mode::Versus);
    let start = centre((1, 1));
    blast.step(&[BOMB]);
    assert_eq!(blast.players[0].pass, Some((1, 1)));
    // Step half off and back: still allowed while overlapping.
    for _ in 0..8 {
        blast.step(&[go(Dir::Right)]);
    }
    walk_to(&mut blast, 0, Dir::Left, (1, 1));
    // Off it for good.
    walk_to(&mut blast, 0, Dir::Right, (3, 1));
    assert_eq!(blast.players[0].pass, None);
    for _ in 0..30 {
        blast.step(&[go(Dir::Left)]);
    }
    assert_eq!(blast.players[0].pos, centre((2, 1)), "stopped beside it");
    assert!(blast.players[0].pos.0 > start.0 + CELL - 1);
    // The other miner may not walk onto it either.
    blast.players[1].pos = centre((1, 3));
    for _ in 0..30 {
        blast.step(&[Input::default(), go(Dir::Up)]);
    }
    assert_eq!(blast.players[1].pos, centre((1, 2)));
}

#[test]
fn a_miner_has_only_its_capacity_of_bombs_down() {
    let mut blast = open(Mode::Solo);
    blast.step(&[BOMB]);
    walk_to(&mut blast, 0, Dir::Right, (3, 1));
    blast.step(&[BOMB]);
    assert_eq!(blast.bombs.len(), 1, "one at a time");
    blast.players[0].power_up(Power::Bomb);
    blast.step(&[BOMB]);
    assert_eq!(blast.bombs.len(), 2);
    blast.step(&[BOMB]);
    assert_eq!(blast.bombs.len(), 2, "one per cell");
}

#[test]
fn corner_assist_turns_into_a_corridor_a_little_early_or_late() {
    // Row 1 runs right; column 3 runs down past the pillars at 2 and 4.
    let lane = centre((3, 1)).0;
    for off in [-9 * SUB, -5 * SUB, 0, 5 * SUB, 9 * SUB] {
        let mut blast = open(Mode::Solo);
        blast.players[0].pos = (lane + off, centre((3, 1)).1);
        for _ in 0..40 {
            blast.step(&[go(Dir::Down)]);
        }
        let player = blast.players[0];
        assert_eq!(player.pos.0, lane, "eased into the lane from {off}");
        assert!(player.cell().1 >= 2, "and went down from {off}");
    }
    // Too far off, it stays put.
    let mut blast = open(Mode::Solo);
    let from = (lane - 12 * SUB, centre((3, 1)).1);
    blast.players[0].pos = from;
    blast.step(&[go(Dir::Down)]);
    assert_eq!(blast.players[0].pos, from);
}

#[test]
fn a_blocked_way_walks_only_to_the_middle_of_the_cell() {
    let mut blast = open(Mode::Solo);
    blast.step(&[go(Dir::Up)]);
    assert_eq!(blast.players[0].pos, centre((1, 1)));
    // From a little short of the wall, up to the middle.
    blast.players[0].pos = (centre((1, 1)).0 + SUB, centre((1, 1)).1);
    blast.step(&[go(Dir::Left)]);
    assert_eq!(blast.players[0].pos, centre((1, 1)));
    blast.step(&[go(Dir::Left)]);
    assert_eq!(blast.players[0].pos, centre((1, 1)));
    assert_eq!(blast.players[0].facing, Dir::Left, "it still turns");
}

#[test]
fn a_second_way_is_tried_when_the_first_does_not_move() {
    let mut blast = open(Mode::Solo);
    let both = Input {
        want: Some(Dir::Up),
        also: Some(Dir::Right),
        bomb: false,
    };
    blast.step(&[both]);
    assert_eq!(blast.players[0].pos.0, centre((1, 1)).0 + WALK_SPEED);
    assert_eq!(blast.players[0].facing, Dir::Right);
}

#[test]
fn pickups_power_up_within_their_caps() {
    let mut blast = open(Mode::Solo);
    let cell = (1, 1);
    for _ in 0..10 {
        for power in Power::ALL {
            blast.pickups.push(Pickup { cell, power });
            blast.step(&[]);
        }
    }
    let player = blast.players[0];
    assert_eq!(player.capacity, MAX_BOMBS);
    assert_eq!(player.range, MAX_RANGE);
    assert_eq!(player.speed_ups, MAX_SPEED_UPS);
    assert_eq!(player.speed(), 28);
    assert_eq!(blast.score, 30 * PICKUP_POINTS);
    assert!(blast.take_sounds().contains(&Sound::Pickup));
    // The speed cap stays well under half a cell a step.
    assert!(player.speed() < CELL / 4);
}

#[test]
fn a_faster_miner_walks_a_cell_in_fewer_steps() {
    let steps = |ups: u32| {
        let mut blast = open(Mode::Solo);
        blast.players[0].speed_ups = ups;
        let mut n = 0;
        while blast.players[0].pos.0 < centre((3, 1)).0 {
            blast.step(&[go(Dir::Right)]);
            n += 1;
        }
        n
    };
    assert_eq!(steps(0), 32, "two cells at 1 px a step");
    assert!(steps(MAX_SPEED_UPS) <= 19);
}

#[test]
fn flames_burn_pickups_in_the_open() {
    let mut blast = open(Mode::Solo);
    blast.pickups.push(Pickup {
        cell: (6, 5),
        power: Power::Range,
    });
    bomb(&mut blast, (5, 5), 1, 3);
    blast.step(&[]);
    assert!(blast.pickups.is_empty());
    assert_eq!(part(&blast, (6, 5)), Some(Part::End(Dir::Right)));
    assert_eq!(part(&blast, (7, 5)), None, "the pickup stopped the flame");
}

#[test]
fn a_broken_block_shows_its_pickup_after_the_flames() {
    let mut blast = open(Mode::Solo);
    blast.board.set((6, 5), Tile::Block);
    blast.hidden.push(((6, 5), Hidden::Power(Power::Speed)));
    bomb(&mut blast, (5, 5), 1, 2);
    blast.step(&[]);
    idle(&mut blast, CRUMBLE_STEPS - 2);
    assert!(blast.pickups.is_empty(), "still crumbling");
    blast.step(&[]);
    assert_eq!(
        blast.pickups,
        [Pickup {
            cell: (6, 5),
            power: Power::Speed
        }]
    );
    assert!(blast.flames.is_empty(), "its own flames do not burn it");
}

fn slime(cell: Cell) -> Enemy {
    Enemy::new(Kind::Slime, cell, Dir::Left)
}

#[test]
fn enemies_never_walk_into_blocks_pillars_or_walls() {
    for seed in 0..10 {
        let mut blast = Blast::new(Mode::Solo, seed);
        blast.level = 6;
        blast.lay_out();
        blast.players[0].safe = u32::MAX;
        let mut wisp_in_block = false;
        for _ in 0..1_500 {
            blast.step(&[]);
            for enemy in &blast.enemies {
                for cell in [cell_of(enemy.pos), enemy.to] {
                    let tile = blast.board.tile(cell);
                    assert!(!tile.solid(), "{seed} {enemy:?}");
                    if tile == Tile::Block {
                        assert_eq!(enemy.kind, Kind::Wisp, "{seed} {enemy:?}");
                        wisp_in_block = true;
                    }
                }
                // Always on a lane: one axis at a cell centre.
                let mid = centre(cell_of(enemy.pos));
                assert!(enemy.pos.0 == mid.0 || enemy.pos.1 == mid.1, "{enemy:?}");
            }
        }
        assert!(wisp_in_block, "{seed}: wisps drift through blocks");
    }
}

#[test]
fn every_enemy_kind_moves_at_its_own_pace() {
    let mut blast = open(Mode::Solo);
    blast.players[0].safe = u32::MAX;
    blast.enemies = Kind::ALL
        .into_iter()
        .enumerate()
        .map(|(i, kind)| Enemy::new(kind, (13, 1 + 2 * i as i32), Dir::Left))
        .collect();
    blast.step(&[]);
    let moved: Vec<i32> = blast
        .enemies
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let from = centre((13, 1 + 2 * i as i32));
            (e.pos.0 - from.0).abs() + (e.pos.1 - from.1).abs()
        })
        .collect();
    assert_eq!(moved, [8, 12, 6]);
    assert!(Kind::ALL.iter().all(|k| k.speed() < WALK_SPEED));
}

#[test]
fn a_bat_turns_towards_a_miner_it_sees_in_a_clear_line() {
    let mut blast = open(Mode::Solo);
    blast.players[0].pos = centre((3, 1));
    blast.enemies = vec![Enemy::new(Kind::Bat, (7, 1), Dir::Down)];
    assert_eq!(blast.sighted((7, 1)), Some(Dir::Left));
    blast.step(&[]);
    assert_eq!(blast.enemies[0].dir, Dir::Left);
    assert_eq!(blast.enemies[0].to, (6, 1));
    // A block between hides the miner.
    blast.board.set((5, 1), Tile::Block);
    assert_eq!(blast.sighted((7, 1)), None);
    // So does distance.
    let mut blast = open(Mode::Solo);
    blast.players[0].pos = centre((1, 9));
    assert_eq!(blast.sighted((13, 9)), None);
    assert_eq!(blast.sighted((7, 9)), Some(Dir::Left));
}

#[test]
fn an_enemy_turns_back_when_a_bomb_drops_ahead() {
    let mut blast = open(Mode::Solo);
    blast.players[0].safe = u32::MAX;
    let mut enemy = slime((5, 1));
    enemy.dir = Dir::Right;
    enemy.to = (6, 1);
    enemy.pos.0 += 3 * SUB;
    blast.enemies = vec![enemy];
    bomb(&mut blast, (6, 1), FUSE_STEPS, 1);
    blast.step(&[]);
    let enemy = blast.enemies[0];
    assert_eq!((enemy.dir, enemy.to), (Dir::Left, (5, 1)));
    assert!(enemy.pos.0 < centre((5, 1)).0 + 3 * SUB);
}

#[test]
fn an_enemy_catches_a_miner_it_touches_unless_it_is_safe() {
    let mut blast = open(Mode::Solo);
    blast.enemies = vec![slime((1, 1))];
    blast.players[0].safe = 5;
    blast.step(&[]);
    assert!(blast.players[0].alive(), "safe after a respawn");
    idle(&mut blast, 5);
    assert!(!blast.players[0].alive());
    assert_eq!(blast.lives, START_LIVES - 1);
    assert!(blast.take_sounds().contains(&Sound::PlayerDown));
}

#[test]
fn flames_defeat_enemies_for_points() {
    let mut blast = open(Mode::Solo);
    blast.players[0].pos = centre((13, 11));
    blast.enemies = vec![
        Enemy::new(Kind::Bat, (5, 3), Dir::Up),
        Enemy::new(Kind::Wisp, (7, 5), Dir::Up),
    ];
    blast.enemies[0].pos = centre((5, 3));
    bomb(&mut blast, (5, 5), 1, 2);
    blast.step(&[]);
    assert!(blast.enemies.iter().all(|e| !e.alive()));
    assert_eq!(blast.score, Kind::Bat.points() + Kind::Wisp.points());
    assert!(blast.take_sounds().contains(&Sound::EnemyDown));
    idle(&mut blast, ENEMY_DYING_STEPS);
    assert!(blast.enemies.is_empty(), "they vanish");
}

#[test]
fn every_solo_level_hides_one_exit_under_a_block() {
    for seed in 0..50 {
        let blast = Blast::new(Mode::Solo, seed);
        let exits: Vec<Cell> = blast
            .hidden
            .iter()
            .filter(|(_, h)| *h == Hidden::Exit)
            .map(|&(c, _)| c)
            .collect();
        assert_eq!(exits.len(), 1, "{seed}");
        assert_eq!(blast.board.tile(exits[0]), Tile::Block);
        assert_eq!(blast.hidden.len(), 6, "{seed}: the exit and five pickups");
        assert!(
            blast
                .hidden
                .iter()
                .all(|&(c, _)| blast.board.tile(c) == Tile::Block)
        );
        let versus = Blast::new(Mode::Versus, seed);
        assert!(versus.hidden.iter().all(|(_, h)| *h != Hidden::Exit));
        assert!(versus.enemies.is_empty());
    }
}

#[test]
fn the_exit_opens_only_when_every_enemy_is_gone() {
    let mut blast = open(Mode::Solo);
    // A slime shut in far away, the exit already uncovered.
    blast.exit_open = false;
    blast.enemies = vec![slime((13, 11))];
    blast.bombs.push(Bomb {
        cell: (13, 10),
        owner: 1,
        fuse: u32::MAX,
        range: 0,
    });
    blast.bombs.push(Bomb {
        cell: (12, 11),
        owner: 1,
        fuse: u32::MAX,
        range: 0,
    });
    blast.exit = Some((3, 1));
    walk_to(&mut blast, 0, Dir::Right, (3, 1));
    idle(&mut blast, 10);
    assert!(!blast.exit_open);
    assert_eq!(
        blast.stage,
        Stage::Play,
        "an enemy is left: nothing happens"
    );
    blast.enemies[0].dying = Some(0);
    blast.take_sounds();
    assert_eq!(blast.step(&[]), Event::ExitOpen);
    assert!(blast.exit_open);
    assert!(blast.take_sounds().contains(&Sound::ExitOpen));
    // Standing on it now clears the level, scoring the time left.
    let left = blast.time_left - 1;
    let score = blast.score;
    assert_eq!(blast.step(&[]), Event::LevelClear);
    assert_eq!(blast.bonus, TIME_POINTS * (left / 60));
    assert_eq!(blast.score, score + blast.bonus);
    assert!(blast.take_sounds().contains(&Sound::LevelClear));
    // The next level comes with the pickups kept.
    blast.players[0].range = 5;
    idle(&mut blast, CLEAR_STEPS - 1);
    assert_eq!(blast.level, 1);
    assert_eq!(blast.step(&[]), Event::NextLevel);
    assert_eq!(blast.level, 2);
    assert_eq!(blast.players[0].range, 5);
    assert_eq!(blast.players[0].pos, centre(SPAWNS[0]));
    assert_eq!(blast.time_left, LEVEL_STEPS);
    assert_eq!(blast.enemies.len(), 4, "3 slimes and a bat");
}

#[test]
fn an_exit_still_under_its_block_does_nothing() {
    let mut blast = open(Mode::Solo);
    blast.hidden.push(((3, 1), Hidden::Exit));
    blast.step(&[]);
    assert_eq!(blast.exit, None);
    walk_to(&mut blast, 0, Dir::Right, (3, 1));
    assert_eq!(blast.stage, Stage::Play);
}

#[test]
fn levels_grow_harder_within_caps() {
    assert_eq!(level_enemies(1), [3, 0, 0]);
    assert_eq!(level_enemies(2), [3, 1, 0]);
    assert_eq!(level_enemies(4), [2, 3, 1]);
    assert_eq!(level_enemies(50), [2, 3, 3]);
    assert!(level_density(1) < level_density(5));
    assert_eq!(level_density(100), 0.65);
}

#[test]
fn time_up_costs_a_life_and_the_last_life_ends_the_game() {
    let mut blast = open(Mode::Solo);
    blast.time_left = HURRY_STEPS + 1;
    assert_eq!(blast.step(&[]), Event::Hurry);
    assert!(blast.take_sounds().contains(&Sound::Hurry));
    blast.time_left = 1;
    assert_eq!(blast.step(&[]), Event::LifeLost);
    assert_eq!(blast.lives, START_LIVES - 1);
    idle(&mut blast, DYING_STEPS);
    let player = blast.players[0];
    assert!(player.alive(), "back at the start");
    assert_eq!(player.pos, centre(SPAWNS[0]));
    assert_eq!(player.safe, SAFE_STEPS - 1, "safe for 2 s, one step gone");
    assert_eq!(blast.time_left, LEVEL_STEPS - 1, "the clock starts again");
    // The last life.
    blast.lives = 1;
    blast.time_left = 1;
    blast.step(&[]);
    let mut last = Event::Nothing;
    for _ in 0..DYING_STEPS {
        last = last.max(blast.step(&[]));
    }
    assert_eq!(last, Event::GameOver);
    assert_eq!(blast.stage, Stage::GameOver);
    assert!(blast.take_sounds().contains(&Sound::GameOver));
    assert_eq!(blast.step(&[go(Dir::Right)]), Event::Nothing, "over");
}

/// Two miners side by side in row 1 with a bomb between them.
fn duel(winner_steps_aside: bool) -> Blast {
    let mut blast = open(Mode::Versus);
    blast.players[0].pos = centre((3, 1));
    blast.players[1].pos = centre((5, 1));
    if winner_steps_aside {
        blast.players[0].pos = centre((1, 3));
    }
    bomb(&mut blast, (4, 1), 1, 2);
    blast
}

#[test]
fn both_caught_by_the_same_flames_is_a_draw() {
    let mut blast = duel(false);
    blast.step(&[]);
    assert!(blast.players.iter().all(|p| !p.alive()));
    let mut last = Event::Nothing;
    for _ in 0..SETTLE_STEPS {
        last = last.max(blast.step(&[]));
    }
    assert_eq!(last, Event::RoundOver(None));
    assert_eq!(blast.wins, [0, 0]);
    assert!(blast.take_sounds().contains(&Sound::Draw));
}

#[test]
fn the_last_miner_standing_wins_the_round() {
    let mut blast = duel(true);
    blast.step(&[]);
    assert!(matches!(blast.stage, Stage::Settling { .. }));
    let mut last = Event::Nothing;
    for _ in 0..SETTLE_STEPS {
        last = last.max(blast.step(&[]));
    }
    assert_eq!(last, Event::RoundOver(Some(0)));
    assert_eq!(blast.wins, [1, 0]);
    assert!(blast.take_sounds().contains(&Sound::RoundWin));
    // The next round starts fresh.
    blast.players[0].range = 6;
    let next = (0..ROUND_OVER_STEPS).find(|_| blast.step(&[]) == Event::NextRound);
    assert!(next.is_some(), "the next round comes");
    assert_eq!(blast.level, 2);
    assert_eq!(blast.stage, Stage::Play);
    assert_eq!(
        blast.players,
        [Player::new(SPAWNS[0]), Player::new(SPAWNS[1])]
    );
    assert_eq!(blast.time_left, ROUND_STEPS);
}

#[test]
fn walking_into_lingering_flames_within_the_settle_is_still_a_draw() {
    let mut blast = duel(true);
    blast.players[0].pos = centre((3, 3));
    blast.step(&[]);
    // Player 1 walks up into the flames still burning on (3, 1).
    for _ in 0..20 {
        blast.step(&[go(Dir::Up)]);
    }
    assert!(!blast.players[0].alive());
    idle(&mut blast, SETTLE_STEPS);
    assert!(matches!(blast.stage, Stage::RoundOver { winner: None, .. }));
}

#[test]
fn first_to_three_round_wins_takes_the_match() {
    let mut blast = duel(true);
    blast.wins = [WINS_NEEDED - 1, 1];
    let mut events = Vec::new();
    for _ in 0..SETTLE_STEPS + ROUND_OVER_STEPS + 2 {
        events.push(blast.step(&[]));
    }
    assert!(events.contains(&Event::RoundOver(Some(0))));
    assert!(events.contains(&Event::MatchOver(0)));
    assert!(!events.contains(&Event::NextRound));
    assert_eq!(blast.stage, Stage::MatchOver { winner: 0 });
    assert!(blast.take_sounds().contains(&Sound::MatchWin));
}

#[test]
fn time_up_in_versus_with_both_standing_is_a_draw() {
    let mut blast = open(Mode::Versus);
    blast.stones = usize::MAX; // no squeeze in the way
    blast.time_left = 1;
    assert_eq!(blast.step(&[]), Event::RoundOver(None));
}

#[test]
fn the_squeeze_drops_stones_in_a_spiral_and_crushes_a_miner() {
    let order = squeeze_order();
    assert_eq!(order.len(), 44 + 18, "two rings, pillars left out");
    for (i, &cell) in order.iter().enumerate() {
        assert_eq!(fixed_tile(cell), Tile::Floor);
        assert!(!order[i + 1..].contains(&cell), "{cell:?} twice");
    }
    assert_eq!(&order[..3], [(1, 1), (2, 1), (3, 1)]);
    assert_eq!(order[44], (3, 2), "the second ring after the first");
    // The squeeze takes 31 s, done before time runs out.
    assert!(order.len() as u32 * SQUEEZE_EVERY < SQUEEZE_STEPS);

    let mut blast = open(Mode::Versus);
    blast.time_left = SQUEEZE_STEPS + 1;
    assert_eq!(blast.step(&[]), Event::Squeeze);
    assert_eq!(blast.next_stone(), Some(((1, 1), SQUEEZE_EVERY)));
    idle(&mut blast, SQUEEZE_EVERY - 1);
    assert_eq!(blast.next_stone(), Some(((1, 1), 1)));
    blast.step(&[]);
    assert_eq!(blast.board.tile((1, 1)), Tile::Stone);
    assert!(!blast.players[0].alive(), "crushed");
    assert!(blast.players[1].alive());
    assert_eq!(blast.next_stone(), Some(((2, 1), SQUEEZE_EVERY)));
    // Stones stop flames and walkers.
    bomb(&mut blast, (3, 1), 1, 3);
    blast.step(&[]);
    assert_eq!(part(&blast, (2, 1)), Some(Part::Arm(true)));
    assert_eq!(part(&blast, (1, 1)), None);
}

#[test]
fn the_same_seed_and_inputs_replay_the_same_game() {
    let script = |step: u32, who: u32| {
        let dir = Dir::ALL[((step / 23 + who * 2) % 4) as usize];
        Input {
            want: Some(dir),
            also: Some(Dir::ALL[((step / 37 + who) % 4) as usize]),
            bomb: (step + who * 11).is_multiple_of(97),
        }
    };
    for mode in [Mode::Solo, Mode::Versus] {
        let mut a = Blast::new(mode, 42);
        let mut b = Blast::new(mode, 42);
        for step in 0..4_000 {
            let inputs = [script(step, 0), script(step, 1)];
            assert_eq!(a.step(&inputs), b.step(&inputs));
            assert_eq!(a.take_sounds(), b.take_sounds());
        }
        assert_eq!(a, b);
        assert!(a.steps == 4_000);
        assert_ne!(Blast::new(mode, 42).board, Blast::new(mode, 43).board);
    }
}

#[test]
fn a_stick_gives_four_ways_with_a_dead_zone_and_diagonals() {
    let o = (100, 100);
    assert_eq!(stick(o, (103, 98)), (None, None), "dead zone");
    assert_eq!(stick(o, (130, 104)), (Some(Dir::Right), None));
    assert_eq!(stick(o, (70, 100)), (Some(Dir::Left), None));
    assert_eq!(stick(o, (100, 60)), (Some(Dir::Up), None));
    assert_eq!(stick(o, (98, 120)), (Some(Dir::Down), None));
    // Pushed between two ways: the bigger first, the other as well.
    assert_eq!(stick(o, (120, 110)), (Some(Dir::Right), Some(Dir::Down)));
    assert_eq!(stick(o, (90, 80)), (Some(Dir::Up), Some(Dir::Left)));
}
