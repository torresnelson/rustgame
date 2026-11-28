//! Rules, computer and record tests.

use super::computer::{Difficulty, choose, evaluate, search};
use super::*;

/// A board after dropping into `columns` in turn, player one first.
fn played(columns: &[usize]) -> Board {
    let mut board = Board::new(Player::One);
    for &column in columns {
        board.drop(column).expect("a legal drop");
    }
    board
}

#[test]
fn a_disc_falls_to_the_lowest_free_cell() {
    let mut board = Board::new(Player::One);
    assert_eq!(board.drop(2), Ok((2, 0)));
    assert_eq!(board.turn(), Player::Two);
    assert_eq!(board.drop(2), Ok((2, 1)));
    assert_eq!(board.drop(5), Ok((5, 0)));
    assert_eq!(board.get((2, 0)), Some(Player::One));
    assert_eq!(board.get((2, 1)), Some(Player::Two));
    assert_eq!(board.get((5, 0)), Some(Player::One));
    assert_eq!(board.get((2, 2)), None);
    assert_eq!(board.grid().height(2), 2);
    assert_eq!(board.moves(), &[2, 2, 5]);
}

#[test]
fn a_full_column_or_no_column_refuses_a_disc() {
    let mut board = played(&[0; ROWS]);
    assert!(!board.can_drop(0));
    assert_eq!(board.drop(0), Err(DropError::Full));
    assert_eq!(board.drop(COLUMNS), Err(DropError::NoColumn));
    assert_eq!(board.status(), Status::Playing);
    assert_eq!(board.turn(), Player::One, "a refused drop keeps the turn");
    assert!(board.can_drop(1));
}

/// Moves that make `player`'s four along `cells` (bottom-up legal), with
/// the other player's discs dropped where they cannot complete a line.
fn assert_wins(columns: &[usize], winner: Player, line: &[Cell]) {
    let board = played(columns);
    assert_eq!(board.status(), Status::Won(winner), "{columns:?}");
    let mut winning = board.winning().to_vec();
    winning.sort_unstable();
    let mut expected = line.to_vec();
    expected.sort_unstable();
    assert_eq!(winning, expected, "{columns:?}");
}

#[test]
fn four_across_wins_at_both_edges() {
    // Player one along the bottom row, player two stacking on top.
    assert_wins(
        &[0, 0, 1, 1, 2, 2, 3],
        Player::One,
        &[(0, 0), (1, 0), (2, 0), (3, 0)],
    );
    assert_wins(
        &[6, 6, 5, 5, 4, 4, 3],
        Player::One,
        &[(3, 0), (4, 0), (5, 0), (6, 0)],
    );
    // Filling the gap in the middle of a line counts too.
    assert_wins(
        &[0, 0, 1, 1, 3, 3, 2],
        Player::One,
        &[(0, 0), (1, 0), (2, 0), (3, 0)],
    );
}

#[test]
fn four_up_wins_up_to_the_top_row() {
    assert_wins(
        &[0, 1, 0, 1, 0, 1, 0],
        Player::One,
        &[(0, 0), (0, 1), (0, 2), (0, 3)],
    );
    // Two of player one's discs at the bottom, then four of two's on top.
    assert_wins(
        &[6, 0, 6, 6, 0, 6, 1, 6, 1, 6],
        Player::Two,
        &[(6, 2), (6, 3), (6, 4), (6, 5)],
    );
}

#[test]
fn four_on_a_rising_diagonal_wins() {
    // One: (0,0) (1,1) (2,2) (3,3).
    let columns = [0, 1, 1, 2, 2, 3, 2, 3, 3, 6, 3];
    assert_wins(&columns, Player::One, &[(0, 0), (1, 1), (2, 2), (3, 3)]);
}

#[test]
fn four_on_a_falling_diagonal_wins_from_the_corner() {
    // One: (3,3) (4,2) (5,1), then the last disc in the bottom-right corner.
    let columns = [4, 5, 5, 4, 4, 3, 3, 3, 3, 0, 6];
    let board = played(&columns[..columns.len() - 1]);
    assert_eq!(board.status(), Status::Playing);
    assert_wins(&columns, Player::One, &[(3, 3), (4, 2), (5, 1), (6, 0)]);
}

/// A board with `stacks` of discs (bottom-up, "1" for player one) placed
/// directly, `next` to move.
fn stacked(next: Player, stacks: &[(usize, &str)]) -> Board {
    let mut board = Board::new(next);
    for &(column, discs) in stacks {
        for disc in discs.split(' ') {
            let player = if disc == "1" {
                Player::One
            } else {
                Player::Two
            };
            board.grid.place(column, player);
        }
    }
    board
}

#[test]
fn a_diagonal_into_the_top_right_corner_wins() {
    // Two: (3,2) (4,3) (5,4), then (6,5) in the top-right corner.
    let mut board = stacked(
        Player::Two,
        &[
            (3, "1 1 2"),
            (4, "2 1 1 2"),
            (5, "1 2 1 1 2"),
            (6, "1 2 1 2 2"),
        ],
    );
    assert_eq!(board.drop(6), Ok((6, 5)));
    assert_eq!(board.status(), Status::Won(Player::Two));
    let mut winning = board.winning().to_vec();
    winning.sort_unstable();
    assert_eq!(winning, vec![(3, 2), (4, 3), (5, 4), (6, 5)]);
}

#[test]
fn three_in_a_row_or_a_broken_line_does_not_win() {
    let board = played(&[0, 6, 1, 6, 2, 5, 4]);
    assert_eq!(board.status(), Status::Playing);
    assert!(board.winning().is_empty());
}

#[test]
fn one_disc_can_finish_two_lines_at_once() {
    // One has (0,1) (1,1) (2,1) on row 1 and (4,2) (5,3) (6,4) on a
    // diagonal; (3,1) finishes both.
    let mut board = stacked(
        Player::One,
        &[
            (0, "2 1"),
            (1, "1 1"),
            (2, "2 1"),
            (3, "2"),
            (4, "1 2 1"),
            (5, "2 1 2 1"),
            (6, "1 2 2 1 1"),
        ],
    );
    assert_eq!(board.status(), Status::Playing);
    assert_eq!(board.drop(3), Ok((3, 1)));
    assert_eq!(board.status(), Status::Won(Player::One));
    let mut winning = board.winning().to_vec();
    winning.sort_unstable();
    let expected = [(0, 1), (1, 1), (2, 1), (3, 1), (4, 2), (5, 3), (6, 4)];
    assert_eq!(winning, expected);
}

/// Moves that fill the board with no four anywhere: columns 0 to 5 end up
/// in pairs (1 1 2 2 1 1 bottom-up, the next column the other way round)
/// and column 6 alternates.
const DRAWN: [usize; COLUMNS * ROWS] = [
    0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 2, 3, 2, 3, 3, 2, 3, 2, 2, 3, 2, 3, 4, 5, 4, 5, 5, 4, 5, 4,
    4, 5, 4, 5, 6, 6, 6, 6, 6, 6,
];

#[test]
fn a_full_board_without_four_is_a_draw() {
    let mut board = Board::new(Player::One);
    for (i, &column) in DRAWN.iter().enumerate() {
        assert_eq!(board.status(), Status::Playing, "before move {i}");
        board.drop(column).unwrap();
    }
    assert!(board.grid().is_full());
    assert_eq!(board.status(), Status::Draw);
    assert_eq!(board.drop(3), Err(DropError::Over));
}

#[test]
fn undo_takes_back_the_last_disc_and_the_win() {
    let mut board = played(&[0, 0, 1, 1, 2, 2, 3]);
    assert_eq!(board.status(), Status::Won(Player::One));
    assert_eq!(board.drop(4), Err(DropError::Over));
    assert_eq!(board.undo(), Some((3, 0)));
    assert_eq!(board.status(), Status::Playing);
    assert!(board.winning().is_empty());
    assert_eq!(board.turn(), Player::One);
    assert_eq!(board.get((3, 0)), None);
    assert_eq!(board.drop(4), Ok((4, 0)));
    let mut empty = Board::new(Player::Two);
    assert_eq!(empty.undo(), None);
    assert_eq!(empty.turn(), Player::Two);
}

/// Every difficulty with several seeds.
fn every_choice(grid: &Grid, player: Player, difficulties: &[Difficulty]) -> Vec<usize> {
    let mut picks = Vec::new();
    for &difficulty in difficulties {
        for seed in 0..20 {
            let mut rng = fastrand::Rng::with_seed(seed);
            picks.push(choose(grid, player, difficulty, &mut rng).unwrap());
        }
    }
    picks
}

const SURE: [Difficulty; 2] = [Difficulty::Medium, Difficulty::Hard];

#[test]
fn the_computer_takes_a_winning_drop_before_blocking() {
    // One threatens (3,0) on the bottom row; Two can win at (6,3) first.
    let board = played(&[0, 6, 2, 6, 4, 6, 1]);
    assert_eq!(board.turn(), Player::Two);
    let picks = every_choice(board.grid(), Player::Two, &SURE);
    assert!(picks.iter().all(|&c| c == 6), "{picks:?}");
    // The same from the other side: One wins at 3 rather than block 6.
    let board = played(&[0, 6, 1, 6, 2, 6]);
    let picks = every_choice(board.grid(), Player::One, &SURE);
    assert!(picks.iter().all(|&c| c == 3), "{picks:?}");
}

#[test]
fn the_computer_blocks_an_immediate_loss() {
    // One has (0,0) (1,0) (2,0): only (3,0) completes it.
    let board = played(&[0, 6, 1, 6, 2]);
    assert_eq!(board.turn(), Player::Two);
    let picks = every_choice(board.grid(), Player::Two, &SURE);
    assert!(picks.iter().all(|&c| c == 3), "{picks:?}");
    // A vertical threat too.
    let board = played(&[4, 0, 4, 6, 4]);
    let picks = every_choice(board.grid(), Player::Two, &SURE);
    assert!(picks.iter().all(|&c| c == 4), "{picks:?}");
}

#[test]
fn the_search_sees_a_win_two_drops_away() {
    // One has (2,0) (3,0) with both sides open: dropping at 1 or 4 makes an
    // open three that cannot be stopped.
    let board = played(&[2, 2, 3, 3]);
    let found = search(board.grid(), Player::One, 4);
    let best = found.best();
    assert!(
        best.iter().all(|c| [1, 4].contains(c)),
        "{best:?} {found:?}"
    );
    assert!(found.scores[best[0]].unwrap() > 90_000, "{found:?}");
}

#[test]
fn easy_sometimes_plays_at_random_and_harder_levels_do_not() {
    let board = Board::new(Player::One);
    let easy = every_choice(board.grid(), Player::One, &[Difficulty::Easy]);
    assert!(easy.iter().any(|&c| c != 3), "{easy:?}");
    let hard = every_choice(board.grid(), Player::One, &[Difficulty::Hard]);
    assert!(hard.iter().all(|&c| c == 3), "{hard:?}");
}

#[test]
fn deeper_levels_look_further() {
    let depths: Vec<u32> = Difficulty::ALL.iter().map(|d| d.depth()).collect();
    assert!(depths.windows(2).all(|w| w[0] < w[1]), "{depths:?}");
}

/// The most positions the hardest search may look at for one move. It
/// looks at about 8 600 at worst (about 11 ms natively in release), so this
/// leaves room and still keeps a move well under 0.1 s in the browser.
const MAX_NODES: u64 = 20_000;

#[test]
fn the_hardest_search_stays_small_on_open_boards() {
    let empty = Board::new(Player::One);
    let mut worst = search(empty.grid(), Player::One, Difficulty::Hard.depth()).nodes;
    // A few early positions, where the tree is widest.
    for opening in [&[3][..], &[3, 3], &[0, 6, 1], &[2, 4, 3, 3]] {
        let board = played(opening);
        let nodes = search(board.grid(), board.turn(), Difficulty::Hard.depth()).nodes;
        worst = worst.max(nodes);
    }
    assert!(worst < MAX_NODES, "{worst} nodes");
    assert!(worst > 1_000, "{worst} nodes: is it searching at all?");
}

#[test]
fn the_evaluation_is_symmetric_and_likes_the_centre() {
    let board = played(&[3]);
    let one = evaluate(board.grid(), Player::One);
    assert!(one > 0);
    assert_eq!(evaluate(board.grid(), Player::Two), -one);
    let side = played(&[0]);
    assert!(evaluate(side.grid(), Player::One) < one);
}

#[test]
fn a_full_board_leaves_the_computer_no_move() {
    let mut board = Board::new(Player::One);
    for &column in &DRAWN {
        board.drop(column).unwrap();
    }
    let mut rng = fastrand::Rng::with_seed(1);
    assert_eq!(
        choose(board.grid(), Player::One, Difficulty::Hard, &mut rng),
        None
    );
}

#[test]
fn records_count_results_and_round_trip_as_text() {
    let mut records = [Record::default(); 3];
    records[0].add(Status::Won(Player::One), Player::One);
    records[0].add(Status::Won(Player::Two), Player::One);
    records[0].add(Status::Won(Player::Two), Player::One);
    records[2].add(Status::Draw, Player::One);
    records[2].add(Status::Playing, Player::One);
    assert_eq!(
        records[0],
        Record {
            wins: 1,
            losses: 2,
            draws: 0
        }
    );
    let text = record_text(&records);
    assert_eq!(text, "1 2 0\n0 0 0\n0 0 1\n");
    assert_eq!(parse_records::<3>(Some(&text)), records);
}

#[test]
fn parse_records_survives_bad_text() {
    let none = [Record::default(); 3];
    assert_eq!(parse_records::<3>(None), none);
    assert_eq!(parse_records::<3>(Some("")), none);
    let records = parse_records::<3>(Some("4 x\n\n1 2 3 4\n9 9 9\n"));
    assert_eq!(
        records[0],
        Record {
            wins: 4,
            losses: 0,
            draws: 0
        }
    );
    assert_eq!(records[1], Record::default());
    assert_eq!(
        records[2],
        Record {
            wins: 1,
            losses: 2,
            draws: 3
        }
    );
}
