use super::*;

fn rng() -> fastrand::Rng {
    fastrand::Rng::with_seed(5)
}

/// A board with exactly `cells` lit.
fn lit_at(cells: &[(usize, usize)]) -> Board {
    let mut board = DARK;
    for &(r, c) in cells {
        board[r][c] = true;
    }
    board
}

#[test]
fn a_press_toggles_the_cell_and_its_four_neighbours() {
    let mut board = DARK;
    press(&mut board, 2, 2);
    assert_eq!(board, lit_at(&[(2, 2), (1, 2), (3, 2), (2, 1), (2, 3)]));
    press(&mut board, 2, 2);
    assert_eq!(board, DARK, "pressing twice undoes it");
}

#[test]
fn edges_and_corners_toggle_fewer_cells() {
    let mut corner = DARK;
    press(&mut corner, 0, 0);
    assert_eq!(corner, lit_at(&[(0, 0), (1, 0), (0, 1)]));
    let mut edge = DARK;
    press(&mut edge, 4, 2);
    assert_eq!(edge, lit_at(&[(4, 2), (3, 2), (4, 1), (4, 3)]));
    let mut off = DARK;
    press(&mut off, SIZE, 0);
    assert_eq!(off, DARK, "off the grid does nothing");
}

#[test]
fn neighbouring_presses_cancel_where_they_overlap() {
    let mut board = DARK;
    press(&mut board, 0, 0);
    press(&mut board, 0, 1);
    // (0, 0) and (0, 1) are each toggled twice.
    assert_eq!(board, lit_at(&[(1, 0), (1, 1), (0, 2)]));
    assert_eq!(lit(&board), 3);
}

#[test]
fn solve_finds_the_presses_that_made_a_board() {
    let presses = [(0, 0), (2, 3), (4, 4)];
    let mut board = DARK;
    for (r, c) in presses {
        press(&mut board, r, c);
    }
    assert_eq!(solve(&board), Some(presses.to_vec()));
    assert_eq!(solve(&DARK), Some(Vec::new()));
}

#[test]
fn solve_takes_the_shortest_of_the_equivalent_answers() {
    // On 5x5 pressing columns 0, 2 and 4 of every row but the middle one
    // changes nothing (a quiet pattern), so any answer plus these 12
    // presses is an answer too; the shortest must leave them out.
    let quiet: Vec<(usize, usize)> = [0, 1, 3, 4]
        .into_iter()
        .flat_map(|r| [0, 2, 4].map(|c| (r, c)))
        .collect();
    let mut board = DARK;
    for &(r, c) in &quiet {
        press(&mut board, r, c);
    }
    assert_eq!(board, DARK, "a quiet pattern");
    for &(r, c) in &quiet {
        press(&mut board, r, c);
    }
    press(&mut board, 1, 1);
    assert_eq!(solve(&board), Some(vec![(1, 1)]));
}

#[test]
fn some_boards_cannot_be_solved() {
    // A single lit corner is not reachable on 5x5.
    assert_eq!(solve(&lit_at(&[(0, 0)])), None);
    assert_eq!(Puzzle::with_board(lit_at(&[(0, 0)])), None);
}

#[test]
fn every_solution_really_solves() {
    let mut rng = rng();
    for _ in 0..200 {
        let puzzle = Puzzle::new(&mut rng);
        let mut board = puzzle.board;
        let presses = solve(&board).expect("puzzles are solvable");
        assert_eq!(presses.len() as u32, puzzle.par);
        for (r, c) in presses {
            press(&mut board, r, c);
        }
        assert_eq!(board, DARK);
    }
}

#[test]
fn new_puzzles_are_never_trivial() {
    let mut rng = rng();
    for _ in 0..200 {
        let puzzle = Puzzle::new(&mut rng);
        assert!(puzzle.par >= MIN_PAR, "par {}", puzzle.par);
        assert!(!puzzle.solved());
        assert_eq!(puzzle.moves, 0);
        assert_eq!(puzzle.start, puzzle.board);
    }
}

#[test]
fn puzzles_follow_the_seed() {
    assert_eq!(Puzzle::new(&mut rng()), Puzzle::new(&mut rng()));
    let other = Puzzle::new(&mut fastrand::Rng::with_seed(6));
    assert_ne!(Puzzle::new(&mut rng()).start, other.start);
}

#[test]
fn moves_count_until_solved_then_stop() {
    let mut puzzle = Puzzle::with_board(lit_at(&[(0, 0), (1, 0), (0, 1)])).unwrap();
    assert_eq!(puzzle.par, 1);
    assert!(puzzle.press(3, 3));
    assert!(puzzle.press(3, 3));
    assert_eq!(puzzle.moves, 2);
    assert!(!puzzle.solved());
    assert!(puzzle.press(0, 0));
    assert!(puzzle.solved());
    assert_eq!(puzzle.moves, 3);
    assert!(!puzzle.press(2, 2), "no presses once solved");
    assert_eq!(puzzle.moves, 3);
    assert!(puzzle.solved());
}

#[test]
fn reset_goes_back_to_the_deal() {
    let mut puzzle = Puzzle::new(&mut rng());
    puzzle.press(1, 1);
    puzzle.press(4, 0);
    assert_ne!(puzzle.board, puzzle.start);
    puzzle.reset();
    assert_eq!(puzzle.board, puzzle.start);
    assert_eq!(puzzle.moves, 0);
}
