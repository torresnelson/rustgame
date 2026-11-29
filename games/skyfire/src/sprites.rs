//! The Skyfire sprites, drawn for this game: one string per row, `#` in
//! the body colour, `o` in the accent colour, `.` clear, each cell `PX`
//! field pixels square.

/// The player's jet, nose up: swept wings and twin tail fins.
pub const SHIP: [&str; 8] = [
    "...oo...", "...##...", "..#oo#..", ".######.", "########", "##.##.##", "...##...", "..#..#..",
];

/// A dart: a small fighter diving nose down.
pub const DART: [&str; 6] = [
    "#.....#", "##.#.##", ".#####.", "..#o#..", "..###..", "...#...",
];

/// A sweeper: a round-winged fighter crossing sideways.
pub const SWEEPER: [&str; 6] = [
    "..###..", ".#o#o#.", "#######", "#.#.#.#", ".#...#.", "#.....#",
];

/// A gunship: a heavy plane with two engine pods, nose down.
pub const GUNSHIP: [&str; 10] = [
    "....######....",
    "..##########..",
    "##############",
    "#.##.####.##.#",
    "##############",
    "..##o####o##..",
    "...########...",
    "....#.##.#....",
    "....#....#....",
    ".....#..#.....",
];

/// A turret's dome; its barrel is drawn towards the ship.
pub const TURRET: [&str; 8] = [
    "..####..", ".#....#.", "#..##..#", "#.#oo#.#", "#.#oo#.#", "#..##..#", ".#....#.", "..####..",
];

/// The left half of a boss, a flying fortress; the right half mirrors it.
pub const BOSS_HALF: [&str; 16] = [
    "..............##",
    "............####",
    "...##......#####",
    "..####....######",
    ".######..#######",
    "################",
    "#o#o#o##########",
    "################",
    "..##############",
    "...######oo#####",
    "....############",
    ".....##########.",
    "......#.##.###..",
    "......#.##..#...",
    ".......####.....",
    "........##......",
];

/// A burst where something blew up.
pub const BURST: [&str; 8] = [
    "o..#...o", ".#.o.#..", "..#o#..#", "#oo#oo#.", ".#o#o#..", "#..o..#.", ".#..#.#.", "o..#...o",
];

/// A bomb, for the BOMB button and the ready screen.
pub const BOMB_ICON: [&str; 5] = [".##.", "####", "#oo#", "####", ".##."];
