//! Touch steering with no engine code, as pure functions and a small
//! tracker. A swipe turns towards its direction on the screen (the board
//! is turned a quarter turn in portrait, so screen ways map to board
//! ways); a finger held still boosts. With two players each finger
//! belongs to the half of the screen it landed in (left and right in
//! landscape, bottom and top in portrait) for as long as it stays down,
//! so both players steer at once.

use sandbox_ui::PointerId;
use touch::{SWIPE_DISTANCE, Swipe, swipe};
use trails_core::Direction;

/// A finger held this many steps without swiping boosts.
pub const HOLD_STEPS: u64 = 10;

/// The way on the board for a way on the screen. In portrait the board
/// is turned a quarter turn anticlockwise (player one at the bottom), so
/// up on the screen is right on the board.
pub fn board_way(screen: Swipe, portrait: bool) -> Direction {
    match (screen, portrait) {
        (Swipe::Up, false) | (Swipe::Left, true) => Direction::Up,
        (Swipe::Down, false) | (Swipe::Right, true) => Direction::Down,
        (Swipe::Left, false) | (Swipe::Down, true) => Direction::Left,
        (Swipe::Right, false) | (Swipe::Up, true) => Direction::Right,
    }
}

/// The way on the screen of a way on the board (undoes [`board_way`]).
#[cfg(test)]
pub fn screen_way(board: Direction, portrait: bool) -> Swipe {
    [Swipe::Up, Swipe::Down, Swipe::Left, Swipe::Right]
        .into_iter()
        .find(|&screen| board_way(screen, portrait) == board)
        .unwrap_or(Swipe::Up)
}

/// The player a press at `pos` on a screen of `size` steers: player one
/// alone, else the half it landed in (player one on the left in
/// landscape and at the bottom in portrait).
pub fn owner(pos: (i32, i32), size: (i32, i32), portrait: bool, two_players: bool) -> usize {
    match (two_players, portrait) {
        (false, _) => 0,
        (true, false) => usize::from(pos.0 >= size.0 / 2),
        (true, true) => usize::from(pos.1 < size.1 / 2),
    }
}

/// One finger (or mouse button) down: who it steers, where its current
/// swipe started, and since when it has been still.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Finger {
    id: PointerId,
    player: usize,
    anchor: (i32, i32),
    still_since: u64,
}

/// Every finger down, each with the player it landed for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fingers {
    list: Vec<Finger>,
}

impl Fingers {
    /// A finger went down at `pos` for `player` at step `now`.
    pub fn press(&mut self, id: PointerId, pos: (i32, i32), player: usize, now: u64) {
        self.release(id);
        self.list.push(Finger {
            id,
            player,
            anchor: pos,
            still_since: now,
        });
    }

    /// A finger is at `pos`: once it is a swipe's length from where its
    /// swipe started it turns its player, and the next swipe starts
    /// there. Returns the player and the swipe's way on the screen.
    pub fn moved(&mut self, id: PointerId, pos: (i32, i32), now: u64) -> Option<(usize, Swipe)> {
        let finger = self.list.iter_mut().find(|f| f.id == id)?;
        let way = swipe(finger.anchor, pos, SWIPE_DISTANCE)?;
        finger.anchor = pos;
        finger.still_since = now;
        Some((finger.player, way))
    }

    pub fn release(&mut self, id: PointerId) {
        self.list.retain(|f| f.id != id);
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// Whether `player` has a finger held still long enough to boost.
    pub fn boosting(&self, player: usize, now: u64) -> bool {
        self.list
            .iter()
            .any(|f| f.player == player && now >= f.still_since + HOLD_STEPS)
    }
}
