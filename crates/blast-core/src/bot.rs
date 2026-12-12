//! A simple bot for the attract demo and for tests: it reads the quarry
//! the way a careful beginner does and never sees what the rules hide.
//! Each step it flees any cell a flame or a lantern's cross could reach,
//! else drops a lantern beside a block or an enemy when it can still
//! walk clear of the cross, else walks to the open exit, a pickup or the
//! nearest block. Nothing here changes a rule; it only makes an
//! [`Input`].

use crate::{Blast, Cell, Dir, Input, Tile, centre, next};
use std::collections::VecDeque;

/// Cells where a flame burns now or a lantern's cross will reach.
fn danger(blast: &Blast) -> Vec<Cell> {
    let mut cells: Vec<Cell> = blast.flames.iter().map(|f| f.cell).collect();
    for bomb in &blast.bombs {
        cross(blast, bomb.cell, bomb.range, &mut cells);
    }
    for enemy in blast.enemies.iter().filter(|e| e.alive()) {
        let at = crate::cell_of(enemy.pos);
        cells.push(at);
        cells.push(enemy.to);
    }
    cells
}

/// The cells a lantern at `at` with `range` would burn.
fn cross(blast: &Blast, at: Cell, range: i32, out: &mut Vec<Cell>) {
    out.push(at);
    for dir in Dir::ALL {
        let mut cell = at;
        for _ in 0..range {
            cell = next(cell, dir);
            let tile = blast.board.tile(cell);
            if tile.solid() {
                break;
            }
            out.push(cell);
            if tile == Tile::Block {
                break;
            }
        }
    }
}

/// A miner may stand on `cell` (its own cell always counts).
fn walkable(blast: &Blast, cell: Cell, here: Cell) -> bool {
    cell == here || (blast.board.tile(cell) == Tile::Floor && blast.bomb_at(cell).is_none())
}

/// The first way from `from` along the shortest walk to a cell `goal`
/// accepts, through cells `ok` accepts; `None` if there is none (or it
/// is here: then `Some(None)`).
fn route(
    blast: &Blast,
    from: Cell,
    ok: impl Fn(Cell) -> bool,
    goal: impl Fn(Cell) -> bool,
) -> Option<Option<Dir>> {
    if goal(from) {
        return Some(None);
    }
    let mut first: Vec<Option<Dir>> = vec![None; (crate::COLS * crate::ROWS) as usize];
    let index = |(x, y): Cell| (y * crate::COLS + x) as usize;
    let mut seen = vec![false; first.len()];
    seen[index(from)] = true;
    let mut queue = VecDeque::from([from]);
    while let Some(cell) = queue.pop_front() {
        for dir in Dir::ALL {
            let to = next(cell, dir);
            if !(0..crate::COLS).contains(&to.0) || !(0..crate::ROWS).contains(&to.1) {
                continue;
            }
            if seen[index(to)] || !walkable(blast, to, from) || !ok(to) {
                continue;
            }
            seen[index(to)] = true;
            first[index(to)] = first[index(cell)].or(Some(dir));
            if goal(to) {
                return Some(first[index(to)]);
            }
            queue.push_back(to);
        }
    }
    None
}

/// The input for miner `p`: see the module docs.
pub fn autopilot(blast: &Blast, p: usize) -> Input {
    let Some(miner) = blast.players.get(p).filter(|m| m.alive()) else {
        return Input::default();
    };
    let here = miner.cell();
    let hot = danger(blast);
    let flames: Vec<Cell> = blast.flames.iter().map(|f| f.cell).collect();
    let walk = |dir: Option<Dir>| Input {
        want: dir,
        ..Input::default()
    };
    // Flee: to the nearest cell nothing will burn, never through a flame.
    if hot.contains(&here) {
        let way = route(blast, here, |c| !flames.contains(&c), |c| !hot.contains(&c));
        return walk(way.flatten());
    }
    // Drop a lantern where it breaks a block or catches an enemy, if a
    // safe cell is still in reach once it is down.
    let mine = blast.bombs.iter().filter(|b| b.owner == p).count() as u32;
    let centred = miner.pos == centre(here);
    if centred && mine < miner.capacity && blast.bomb_at(here).is_none() {
        let mut burn = Vec::new();
        cross(blast, here, miner.range, &mut burn);
        let block = burn.iter().any(|&c| blast.board.tile(c) == Tile::Block);
        let foe = blast
            .enemies
            .iter()
            .filter(|e| e.alive())
            .any(|e| burn.contains(&crate::cell_of(e.pos)));
        let rival = blast
            .players
            .iter()
            .enumerate()
            .any(|(i, m)| i != p && m.alive() && burn.contains(&m.cell()));
        if block || foe || rival {
            let mut after = hot.clone();
            after.extend(burn);
            let away = route(
                blast,
                here,
                |c| !hot.contains(&c) || c == here,
                |c| !after.contains(&c),
            );
            if let Some(Some(dir)) = away {
                return Input {
                    want: Some(dir),
                    also: None,
                    bomb: true,
                };
            }
        }
    }
    // Go somewhere worth it, through safe cells only.
    let near_block = |c: Cell| {
        Dir::ALL
            .into_iter()
            .any(|d| blast.board.tile(next(c, d)) == Tile::Block)
    };
    let pickup = |c: Cell| blast.pickups.iter().any(|k| k.cell == c);
    let exit = |c: Cell| blast.exit_open && blast.exit == Some(c);
    let safe = |c: Cell| !hot.contains(&c);
    let goals: [&dyn Fn(Cell) -> bool; 4] = [
        &exit,
        &pickup,
        &near_block,
        &|c: Cell| {
            blast
                .enemies
                .iter()
                .filter(|e| e.alive())
                .any(|e| crate::cell_of(e.pos).0 == c.0 || crate::cell_of(e.pos).1 == c.1)
        },
    ];
    for goal in goals {
        if let Some(way) = route(blast, here, safe, goal) {
            // Here already: settle on the cell's middle to drop next step.
            return walk(way.or_else(|| settle(miner.pos, here)));
        }
    }
    walk(settle(miner.pos, here))
}

/// The way back to the middle of `cell` from `pos`, if off it.
fn settle(pos: crate::Pos, cell: Cell) -> Option<Dir> {
    let (cx, cy) = centre(cell);
    if pos.0 < cx {
        Some(Dir::Right)
    } else if pos.0 > cx {
        Some(Dir::Left)
    } else if pos.1 < cy {
        Some(Dir::Down)
    } else if pos.1 > cy {
        Some(Dir::Up)
    } else {
        None
    }
}

/// Every cell of the grid, for tests that look for a free one.
#[cfg(test)]
pub(crate) fn floor_cells(blast: &Blast) -> Vec<Cell> {
    crate::cells()
        .filter(|&c| blast.board.tile(c) == Tile::Floor)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Mode, Stage};

    /// The bot plays a level from each seed: it breaks blocks, catches
    /// enemies and lives a good while.
    #[test]
    fn the_autopilot_breaks_blocks_and_survives_a_while() {
        let mut lived = Vec::new();
        let mut broke = 0;
        for seed in 1..=8 {
            let mut blast = Blast::new(Mode::Solo, seed);
            let blocks = floor_cells(&blast).len();
            let mut steps = 0;
            while steps < 3_600 && blast.lives == crate::START_LIVES {
                let input = autopilot(&blast, 0);
                blast.step(&[input]);
                steps += 1;
                if matches!(blast.stage, Stage::GameOver) {
                    break;
                }
            }
            lived.push(steps);
            if floor_cells(&blast).len() > blocks {
                broke += 1;
            }
        }
        assert_eq!(broke, 8, "every seed breaks a block: {lived:?}");
        lived.sort_unstable();
        assert!(lived[4] >= 900, "median life {lived:?}");
    }

    #[test]
    fn the_autopilot_steps_out_of_a_lanterns_cross() {
        let mut blast = Blast::new(Mode::Solo, 3);
        blast.board = crate::Board::empty();
        blast.enemies.clear();
        let at = (5, 5);
        blast.players[0].pos = centre(at);
        blast.bombs.push(crate::Bomb {
            cell: (5, 3),
            owner: 0,
            fuse: crate::FUSE_STEPS,
            range: 3,
        });
        for _ in 0..40 {
            let input = autopilot(&blast, 0);
            assert!(!input.bomb || blast.bombs.len() < 2);
            blast.step(&[input]);
        }
        let cell = blast.players[0].cell();
        assert!(cell.0 != 5, "out of the lantern's column: {cell:?}");
    }

    #[test]
    fn a_caught_or_missing_miner_does_nothing() {
        let blast = Blast::new(Mode::Solo, 1);
        assert_eq!(autopilot(&blast, 1), Input::default());
    }
}
