//! Rules, parsing, saves, and a search that proves every level solvable in
//! the moves its header says.

use super::*;
use std::collections::{HashMap, VecDeque};

fn level(text: &str) -> Level {
    parse_level(text).unwrap()
}

fn puzzle(text: &str) -> Puzzle {
    Puzzle::new(level(text))
}

/// Play moves written as `u d l r`.
fn play(puzzle: &mut Puzzle, moves: &str) {
    for char in moves.chars() {
        let dir = match char {
            'u' => Dir::Up,
            'd' => Dir::Down,
            'l' => Dir::Left,
            'r' => Dir::Right,
            _ => panic!("bad move {char:?}"),
        };
        puzzle.step(dir);
    }
}

const CORRIDOR: &str = "; CORRIDOR 3\n#######\n#@ $ .#\n#######";

#[test]
fn parsing_reads_the_grid_the_header_and_the_outside() {
    let level = level("; TWO WORDS 9\n  ####\n###+ #\n#  $*#\n#    #\n######");
    assert_eq!(level.name, "TWO WORDS");
    assert_eq!(level.par, 9);
    assert_eq!((level.width, level.height), (6, 5));
    assert_eq!(level.worker, (3, 1));
    assert_eq!(level.crates, [(3, 2), (4, 2)]);
    assert_eq!(level.goals(), [(3, 1), (4, 2)]);
    assert_eq!(level.tile((0, 0)), Tile::Outside, "beyond the walls");
    assert_eq!(level.tile((2, 0)), Tile::Wall);
    assert_eq!(level.tile((1, 2)), Tile::Floor);
    assert_eq!(level.tile((9, 9)), Tile::Outside, "off the grid");
}

#[test]
fn parsing_accepts_dashes_for_floor() {
    let dashes = level("; A 3\n#######\n#@-$-.#\n#######");
    let spaces = level("; A 3\n#######\n#@ $ .#\n#######");
    assert_eq!(dashes, spaces);
}

#[test]
fn broken_levels_are_refused() {
    let broken = [
        ("#####\n#@$.#\n#####", "no header"),
        ("; NAME\n#####\n#@$.#\n#####", "no moves"),
        ("; A 1\n#####\n#@$.#\n#####\n", "fine"),
        ("; A 1\n#####\n#$$.#\n#####", "no worker"),
        ("; A 1\n#####\n#@@.#\n#####", "two workers"),
        ("; A 1\n#####\n#@$ #\n#####", "a crate without a goal"),
        ("; A 1\n#####\n#@ .#\n#####", "no crates"),
        ("; A 1\n#####\n#@$.\n#####", "open side"),
        ("; A 1\n#####\n#@$x#\n#####", "unknown cell"),
        (
            "; A 1\n############\n#@$.       #\n############",
            "too wide",
        ),
    ];
    for (text, why) in broken {
        assert_eq!(parse_level(text).is_ok(), why == "fine", "{why}");
    }
}

#[test]
fn walking_and_pushing_count_moves_and_pushes() {
    let mut puzzle = puzzle(CORRIDOR);
    assert_eq!(
        puzzle.step(Dir::Right),
        Some(Move {
            dir: Dir::Right,
            pushed: false
        })
    );
    assert_eq!(puzzle.take_sounds(), [Sound::Step]);
    assert_eq!(
        puzzle.step(Dir::Right),
        Some(Move {
            dir: Dir::Right,
            pushed: true
        })
    );
    assert_eq!(puzzle.take_sounds(), [Sound::Push]);
    assert_eq!(puzzle.worker, (3, 1));
    assert_eq!(puzzle.crates(), [(4, 1)]);
    assert_eq!((puzzle.moves, puzzle.pushes), (2, 1));
    assert!(!puzzle.solved());
    puzzle.step(Dir::Right);
    assert!(puzzle.solved());
    assert_eq!(puzzle.take_sounds(), [Sound::Solved]);
    assert_eq!(puzzle.step(Dir::Left), None, "no moves once solved");
}

#[test]
fn walls_stop_the_worker_and_crates() {
    let mut puzzle = puzzle("; A 1\n#####\n#@$.#\n#####");
    assert_eq!(puzzle.step(Dir::Up), None);
    assert_eq!(puzzle.step(Dir::Left), None);
    assert_eq!(puzzle.take_sounds(), [Sound::Bump, Sound::Bump]);
    let mut puzzle = self::puzzle("; A 1\n#####\n#.@$#\n#####");
    assert_eq!(puzzle.step(Dir::Right), None, "a crate against a wall");
    assert_eq!(puzzle.crates(), [(3, 1)]);
    assert_eq!(puzzle.moves, 0);
}

#[test]
fn a_crate_cannot_push_another_crate() {
    let mut puzzle = puzzle("; A 1\n#######\n#@$$..#\n#######");
    assert_eq!(puzzle.step(Dir::Right), None);
    assert_eq!(puzzle.crates(), [(2, 1), (3, 1)]);
    assert_eq!(puzzle.worker, (1, 1));
}

#[test]
fn there_is_no_pulling() {
    let mut puzzle = puzzle("; A 1\n######\n# @$.#\n######");
    puzzle.step(Dir::Left);
    assert_eq!(
        puzzle.crates(),
        [(3, 1)],
        "the crate stays when the worker leaves"
    );
}

#[test]
fn a_crate_onto_a_goal_sounds_and_counts_and_can_leave_again() {
    let mut puzzle = puzzle("; A 1\n########\n#@$. .$#\n########");
    puzzle.step(Dir::Right);
    assert_eq!(puzzle.take_sounds(), [Sound::OnGoal]);
    assert_eq!(puzzle.placed(), 1);
    assert!(!puzzle.solved());
    puzzle.step(Dir::Right);
    assert_eq!(puzzle.crates(), [(4, 1), (6, 1)], "pushed off its goal");
    assert_eq!(puzzle.placed(), 0);
    assert_eq!(puzzle.take_sounds(), [Sound::Push]);
}

#[test]
fn undo_restores_every_earlier_state_exactly() {
    let mut puzzle = Puzzle::new(levels()[2].clone());
    let mut states = vec![puzzle.clone()];
    play(&mut puzzle, "rdlurrdluullddrr");
    // Only the moves that happened are in the history.
    let moves = puzzle.history.len();
    let mut replay = Puzzle::new(puzzle.level.clone());
    for step in puzzle.history.clone() {
        replay.step(step.dir);
        states.push(replay.clone());
    }
    assert_eq!(states.len(), moves + 1);
    let comparable = |p: &Puzzle| (p.worker, p.crates(), p.moves, p.pushes, p.history.clone());
    for state in states.iter().rev().skip(1) {
        assert!(puzzle.undo());
        assert_eq!(comparable(&puzzle), comparable(state));
    }
    assert!(!puzzle.undo(), "nothing left to undo");
    assert_eq!(puzzle.take_sounds().last(), Some(&Sound::Undo));
}

#[test]
fn restart_goes_back_to_the_start() {
    let mut puzzle = puzzle(CORRIDOR);
    play(&mut puzzle, "rr");
    puzzle.restart();
    assert_eq!(puzzle.take_sounds(), [Sound::Step, Sound::Push]);
    assert_eq!(puzzle, Puzzle::new(level(CORRIDOR)));
    assert_eq!((puzzle.moves, puzzle.worker), (0, (1, 1)));
}

#[test]
fn bests_save_and_load_and_keep_only_fewer_moves() {
    let mut bests = parse_bests(Some("12 0 40\n"), 4);
    assert_eq!(bests, [12, 0, 40, 0]);
    assert_eq!(best_text(&bests), "12 0 40 0\n");
    assert!(!record(&mut bests, 0, 12), "a tie is not better");
    assert!(!record(&mut bests, 0, 20));
    assert!(record(&mut bests, 0, 11));
    assert!(record(&mut bests, 1, 99), "a first solve always counts");
    assert!(!record(&mut bests, 9, 1), "no such level");
    assert_eq!(bests, [11, 99, 40, 0]);
    assert_eq!(parse_bests(None, 2), [0, 0]);
    assert_eq!(
        parse_bests(Some("x 5 7 8"), 2),
        [0, 5],
        "broken and extra entries"
    );
}

#[test]
fn solving_a_level_unlocks_the_next() {
    let bests = [9, 0, 0, 0];
    let open: Vec<bool> = (0..4).map(|i| unlocked(&bests, i)).collect();
    assert_eq!(open, [true, true, false, false]);
    assert!(unlocked(&[0, 0, 5], 2), "a solved level stays open");
}

#[test]
fn levels_are_many_valid_and_named_once() {
    let levels = levels();
    assert!(levels.len() >= 12, "{} levels", levels.len());
    for (i, level) in levels.iter().enumerate() {
        assert!(!level.name.is_empty());
        assert!(
            levels[i + 1..].iter().all(|other| other.name != level.name),
            "{} twice",
            level.name
        );
        assert!(
            level
                .crates
                .iter()
                .any(|&pos| level.tile(pos) != Tile::Goal),
            "{} starts solved",
            level.name
        );
    }
}

/// Cells from which a crate can still reach some goal (pulled back from the
/// goals); a crate anywhere else is stuck for good.
fn live_cells(level: &Level) -> Vec<bool> {
    let index = |(x, y): Pos| (y * level.width + x) as usize;
    let mut live = vec![false; (level.width * level.height) as usize];
    let mut todo: VecDeque<Pos> = level.goals().into();
    for &goal in &todo {
        live[index(goal)] = true;
    }
    while let Some(pos) = todo.pop_front() {
        for dir in Dir::ALL {
            let from = next(pos, dir);
            let worker = next(from, dir);
            if level.open(from) && level.open(worker) && !live[index(from)] {
                live[index(from)] = true;
                todo.push_back(from);
            }
        }
    }
    live
}

/// The fewest moves that solve `level`, by breadth-first search over
/// (worker, crates), skipping pushes onto dead cells; `None` if it cannot
/// be solved within `limit` states.
fn fewest_moves(level: &Level, limit: usize) -> Option<(u32, usize)> {
    let cells = level.width * level.height;
    assert!(cells <= 128, "the crates fit a u128");
    let bit = |(x, y): Pos| 1u128 << (y * level.width + x);
    let live = live_cells(level);
    let is_live = |(x, y): Pos| live[(y * level.width + x) as usize];
    let goals = level.goals().into_iter().fold(0, |set, pos| set | bit(pos));
    let crates = level.crates.iter().fold(0, |set, &pos| set | bit(pos));
    let start = (level.worker, crates);
    let mut seen = HashMap::from([(start, 0u32)]);
    let mut todo = VecDeque::from([start]);
    while let Some(state) = todo.pop_front() {
        let (worker, crates) = state;
        let moves = seen[&state];
        if crates == goals {
            return Some((moves, seen.len()));
        }
        for dir in Dir::ALL {
            let to = next(worker, dir);
            if !level.open(to) {
                continue;
            }
            let mut after = crates;
            if crates & bit(to) != 0 {
                let beyond = next(to, dir);
                if !level.open(beyond) || crates & bit(beyond) != 0 || !is_live(beyond) {
                    continue;
                }
                after = crates & !bit(to) | bit(beyond);
            }
            let state = (to, after);
            if !seen.contains_key(&state) {
                if seen.len() >= limit {
                    return None;
                }
                seen.insert(state, moves + 1);
                todo.push_back(state);
            }
        }
    }
    None
}

#[test]
fn the_search_finds_the_fewest_moves() {
    assert_eq!(fewest_moves(&level(CORRIDOR), 100), Some((3, 6)));
    // Up, then round and left (4), beats left, then round and up (6).
    let corner = level("; A 1\n#####\n#.  #\n# $ #\n# @ #\n#####");
    assert_eq!(fewest_moves(&corner, 1000).map(|found| found.0), Some(4));
    let impossible = level("; A 1\n#####\n#@ $#\n#.  #\n#####");
    assert_eq!(fewest_moves(&impossible, 1000), None, "a crate in a corner");
}

#[test]
fn every_level_is_solvable_in_its_stated_moves() {
    for level in levels() {
        let found = fewest_moves(&level, 2_000_000);
        let Some((moves, _states)) = found else {
            panic!("{} cannot be solved", level.name);
        };
        assert_eq!(moves, level.par, "{} takes {moves} moves", level.name);
    }
}

#[test]
fn levels_get_harder() {
    let pars: Vec<u32> = levels().iter().map(|level| level.par).collect();
    let crates: Vec<usize> = levels().iter().map(|level| level.crates.len()).collect();
    // Never a big step back: each level takes at least 3/4 of the moves of
    // the one before, and the last ones take many times the first.
    for pair in pars.windows(2) {
        assert!(pair[1] * 4 >= pair[0] * 3, "{pars:?}");
    }
    assert!(pars.last().unwrap() >= &(pars[0] * 10), "{pars:?}");
    assert!(crates[0] == 1 && crates.last().unwrap() >= &4, "{crates:?}");
}
