//! The hi-bit field art (`plans/claude/ui/skyfire-hibit-look.md`): the
//! enemy bullets and the HOUND's darts, as ramp sprites
//! (`sandbox_ui::pixel::fine::RampSprite`): one fine pixel a symbol, so
//! twice the hit box in symbols at render scale 2. `.` clear, `0`-`7`
//! steps of the sprite's first ramp, `a`-`h` its second, `p`-`w` its
//! third, `W` white; the inks are named in `palette::field_ramps`. Every
//! pixel is placed by hand, lit from the top left; the keyline is the
//! blitter's (`draw_keyed`), never in the art.

/// An enemy pellet (hit circle 4, sprite 6 field px): a ROSE rim and
/// body round a white core that grows a step on its second frame (the
/// blink, under 3 a second).
#[rustfmt::skip]
pub const PELLET: [[&str; 12]; 2] = [
    [
        "....3333....",
        "..33555533..",
        ".3555555553.",
        ".3555WW5553.",
        "3555WWWW5553",
        "355WWWWWW553",
        "355WWWWWW553",
        "3555WWWW5553",
        ".3555WW5553.",
        ".3555555553.",
        "..33555533..",
        "....3333....",
    ],
    [
        "....3333....",
        "..33555533..",
        ".355WWWW553.",
        ".35WWWWWW53.",
        "35WWWWWWWW53",
        "35WWWWWWWW53",
        "35WWWWWWWW53",
        "35WWWWWWWW53",
        ".35WWWWWW53.",
        ".355WWWW553.",
        "..33555533..",
        "....3333....",
    ],
];

/// A mine (6 field px): a COPPER ball with eight spikes, its core
/// blinking white and dark (spiked, so never a pellet).
#[rustfmt::skip]
pub const MINE: [[&str; 12]; 2] = [
    [
        "6....66....4",
        ".6...65...4.",
        "..66555544..",
        "..65666543..",
        "..56WWWW43..",
        "6656WWWW4322",
        "6556WWWW4322",
        "..55WWWW33..",
        "..45444333..",
        "..44333332..",
        ".4...33...2.",
        "4....33....2",
    ],
    [
        "6....66....4",
        ".6...65...4.",
        "..66555544..",
        "..65666543..",
        "..56222243..",
        "665622224322",
        "655622224322",
        "..55222233..",
        "..45444333..",
        "..44333332..",
        ".4...33...2.",
        "4....33....2",
    ],
];

/// A HOUND dart flying up (4 x 8 field px): a chevron head on a stem.
/// Flipped top to bottom it flies down.
#[rustfmt::skip]
pub const HOUND_UP: [&str; 16] = [
    "...75...",
    "..7555..",
    "77555533",
    "55333322",
    "55....33",
    "33....22",
    "..5533..",
    "..3322..",
    "..5533..",
    "..3322..",
    "..5533..",
    "..3322..",
    "..5533..",
    "..3322..",
    "..3333..",
    "..2222..",
];

/// A HOUND dart flying up and right (flipped for the other diagonals).
#[rustfmt::skip]
pub const HOUND_SLANT: [&str; 12] = [
    "....77777775",
    "....55555555",
    "......557733",
    "......335522",
    "....5555..33",
    "....3333..22",
    "..555533..33",
    "..333322..22",
    "555533......",
    "333322......",
    "5533........",
    "3322........",
];

/// A HOUND dart flying right (flipped, it flies left).
#[rustfmt::skip]
pub const HOUND_SIDE: [&str; 8] = [
    "..........7775..",
    "..........5555..",
    "5555555555..5577",
    "3333333333..3355",
    "3333333333..5533",
    "2222222222..3322",
    "..........3333..",
    "..........2222..",
];
