//! Build tasks, run with `cargo xtask <task>`.
//!
//! `cargo xtask build-web [game...] [--site DIR]` builds the browser version
//! of each game (size-optimised `web-release` profile for
//! `wasm32-unknown-unknown`, all games in one cargo build so their links run
//! in parallel, then `wasm-bindgen` and `wasm-opt` when it is installed, a
//! game per core) and stages a static site:
//!
//! ```text
//! site/index.html          landing page, a card per game by genre
//! site/pinball/            Pinball           (arcade)
//! site/rocks/              Rocks
//! site/arena/              Arena
//! site/blast/              Blast
//! site/burrow/             Burrow
//! site/tanks/              Tanks
//! site/kick/               Kick
//! site/hoops/              Hoops
//! site/pitch/              Pitch
//! site/runner/             Runner
//! site/rally/              Rally
//! site/flap/               Flap
//! site/swarm/              Swarm
//! site/garden/             Garden
//! site/defend/             Defend
//! site/dive/               Dive
//! site/skyfire/            Skyfire
//! site/hopper/             Hopper
//! site/bricks/             Bricks
//! site/lander/             Lander
//! site/snake/              Snake
//! site/trails/             Trails
//! site/pong/               Pong
//! site/tetris/             Tetris            (puzzle)
//! site/merge/              Merge
//! site/crates/             Crates
//! site/minesweeper/        Minesweeper
//! site/lights/             Lights
//! site/fourinarow/         Four in a Row     (board)
//! site/sandsimulator/      Sand Simulator    (toy)
//! site/gameoflife/         Game of Life
//! ```
//!
//! The landing page cards (picture, blurb, genre and tags) come from the
//! `GAMES` table, so a new game is registered in one place.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const TARGET: &str = "wasm32-unknown-unknown";
const PROFILE: &str = "web-release";
/// Name of the wasm-bindgen output in each game folder (`game.js`, `game_bg.wasm`).
const OUTPUT_NAME: &str = "game";
/// The WebAssembly features Rust enables by default for `wasm32-unknown-unknown`.
const WASM_FEATURES: [&str; 6] = [
    "bulk-memory",
    "nontrapping-float-to-int",
    "sign-ext",
    "mutable-globals",
    "reference-types",
    "multivalue",
];

/// A landing page section; the page shows them in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Genre {
    Arcade,
    Puzzle,
    Board,
    Toy,
}

impl Genre {
    const ALL: [Genre; 4] = [Genre::Arcade, Genre::Puzzle, Genre::Board, Genre::Toy];

    fn name(self) -> &'static str {
        match self {
            Genre::Arcade => "Arcade",
            Genre::Puzzle => "Puzzle",
            Genre::Board => "Board",
            Genre::Toy => "Toy",
        }
    }

    /// The section's HTML id and the filter's URL fragment.
    fn id(self) -> String {
        self.name().to_lowercase()
    }
}

/// Who a game is played by, shown as a tag on its card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Play {
    /// One player.
    Solo,
    /// One player against the computer.
    Computer,
    /// Two players on one device.
    Duo,
}

impl Play {
    fn tag(self) -> &'static str {
        match self {
            Play::Solo => "1P",
            Play::Computer => "VS CPU",
            Play::Duo => "2P",
        }
    }
}

/// Size of a card picture in pixels.
const PICTURE_W: usize = 16;
const PICTURE_H: usize = 12;
/// Card picture background (`sandbox_ui::pixel::palette::SPACE`).
const PICTURE_BACKGROUND: &str = "#080818";
/// The letters a card picture is drawn with: colours of the games' master
/// palette (`sandbox_ui::pixel::palette`, which xtask cannot depend on
/// without building bevy; a test keeps the two in step). A `.` is the
/// background.
const PALETTE: [(char, &str); 12] = [
    ('w', "#fcfcfc"), // white
    ('k', "#7c7c7c"), // grey
    ('d', "#2c2c58"), // dim (empty cells)
    ('b', "#0058f8"), // blue
    ('c', "#3cbcfc"), // sky
    ('y', "#f8b800"), // gold
    ('r', "#e40058"), // red
    ('g', "#00b800"), // green
    ('o', "#f87858"), // orange
    ('p', "#d800cc"), // purple
    ('s', "#fca044"), // sand
    ('n', "#ac7c00"), // brown
];

#[derive(Debug, PartialEq, Eq)]
struct Game {
    /// Folder in the site (and its URL path).
    path: &'static str,
    /// Workspace crate under `games/`.
    crate_name: &'static str,
    title: &'static str,
    /// One line on the landing page card: what you do, no other game's name.
    blurb: &'static str,
    genre: Genre,
    players: &'static [Play],
    /// Plays with plain taps, holds and swipes (no on-screen pad to aim at).
    touch: bool,
    /// The card picture, one string per row of [`PALETTE`] letters.
    picture: [&'static str; PICTURE_H],
}

/// Every game, in landing page order: grouped by [`Genre`] (in
/// `Genre::ALL` order), the strongest first within each group.
const GAMES: [Game; 31] = [
    Game {
        path: "pinball",
        crate_name: "pinball",
        title: "Pinball",
        blurb: "Flip a heavy ball into bumpers, drop targets and bonus lanes.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "..kkkkkkkkkkkk..",
            ".k..y...y...y..k",
            "k..............k",
            "k..yby....yby..k",
            "k..bcb....bcb..k",
            "k..yby.pp.yby..k",
            "k......yby.....k",
            "k..g...bcb...r.k",
            "k.r....yby..r..k",
            "k...pp.pp.pp...k",
            "kdd.ww..c.ww.ddk",
            "kdddd......ddddk",
        ],
    },
    Game {
        path: "rocks",
        crate_name: "rocks",
        title: "Rocks",
        blurb: "Steer a drifting ship and shoot the rocks before they hit you.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: false,
        picture: [
            "..d......w....d.",
            ".nnn........dd..",
            "nssnn......dpdd.",
            "snnnnn......dd..",
            ".nnnnn..........",
            "..nnn.....w.....",
            "..........c.....",
            ".........cwc....",
            "....w...cbcbc...",
            "........b.y.b...",
            "...kk.....o..ss.",
            "..kwkk.......so.",
        ],
    },
    Game {
        path: "arena",
        crate_name: "arena",
        title: "Arena",
        blurb: "Move and aim apart to blast waves of slimes, drones and brutes.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "oooooooyyooooooo",
            "oddddddddddddddo",
            "odggddddddddpddo",
            "odggddddddddppdo",
            "oddddddddddddddo",
            "rddddddwcydydyd.",
            "rdddssdwddssddd.",
            "odddnnddddnndddo",
            "odddddddddddkkdo",
            "odooddddddddkrdo",
            "oddddddddddddddo",
            "oooooooyyooooooo",
        ],
    },
    Game {
        path: "blast",
        crate_name: "blast",
        title: "Blast",
        blurb: "Drop lantern-bombs, burst blocks, burn foes, outlast a friend.",
        genre: Genre::Arcade,
        players: &[Play::Solo, Play::Duo],
        touch: true,
        picture: [
            "kkkkkkkkkkkkkkkk",
            "kyy..sn...o....k",
            "kbbk.k.k.kok.k.k",
            "k......oywyo.ggk",
            "k.k.k.k.kok.kggk",
            "k.sn.....o.....k",
            "k.k.k.k.k.k.k.sk",
            "k..k...sn....snk",
            "k.krrk.k.k.k.k.k",
            "k..rr.....g....k",
            "k.k.k.k.k.ggk.sk",
            "kkkkkkkkkkkkkkkk",
        ],
    },
    Game {
        path: "burrow",
        crate_name: "burrow",
        title: "Burrow",
        blurb: "Dig for crystals, drop boulders on beetles, dodge the diggers.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "gggggggggggggggg",
            "n...nnnnnnnnkknn",
            "n.rr.nnnnnnkwkkn",
            "nn..nnnnnnnnnnnn",
            "ooo.ooooocoooooo",
            "ooo.oooocccooooo",
            "ooo.ooooocoooooo",
            "ooo.....ooooooco",
            "ddddddd.dddddccd",
            "ddd...yy.dddddcd",
            "ddd..ppps.dddddd",
            "dddddddddddddddd",
        ],
    },
    Game {
        path: "tanks",
        crate_name: "tanks",
        title: "Tanks",
        blurb: "Duel tank to tank in a maze with shells that bounce off walls.",
        genre: Genre::Arcade,
        players: &[Play::Computer, Play::Duo],
        touch: true,
        picture: [
            "nnnnnnnnnnnnnnnn",
            "nggggggngggggggn",
            "ngbbbggngggrrrgn",
            "ngbcbkgnggkrorgn",
            "ngbbbggngggrrrgn",
            "nggggggnnnnngggn",
            "nggwgggggggngggn",
            "nnnnngggggggnggn",
            "nggggggwgggggggn",
            "nggnnnnnngggwggn",
            "nggggggggggggggn",
            "nnnnnnnnnnnnnnnn",
        ],
    },
    Game {
        path: "kick",
        crate_name: "kick",
        title: "Kick",
        blurb: "Play 5-a-side soccer: dribble, pass, curl shots past keepers.",
        genre: Genre::Arcade,
        players: &[Play::Computer],
        touch: false,
        picture: [
            "bbbbbbbbbbbbbbbb",
            "bwwwwwwwwwwwwwwb",
            "bwgggggwgggggrwb",
            "bwggggwwwggggggk",
            "bwgbggwgwgggrgpk",
            "bwgbwgwgwggggggk",
            "bwggggwwwgggggwk",
            "bwgbgggwgggrggwb",
            "bwgggggwgggggggb",
            "bwwwwwwwwwwwwwwb",
            "bbbbbbbbbbbbbbbb",
            "................",
        ],
    },
    Game {
        path: "hoops",
        crate_name: "hoops",
        title: "Hoops",
        blurb: "Play fast 2-on-2 basketball: dunk, steal, block and catch fire.",
        genre: Genre::Arcade,
        players: &[Play::Computer],
        touch: false,
        picture: [
            "................",
            "...........wwww.",
            "....oo.....wrrw.",
            "...oooo....wwwwk",
            "....oo...rrrr..k",
            "..........www..k",
            "..s........w...k",
            ".sbs...........k",
            "..bb.....r.....k",
            "..b.b...rrs....k",
            "ssssssssssssssss",
            "nnnnnnnnnnnnnnnn",
        ],
    },
    Game {
        path: "pitch",
        crate_name: "pitch",
        title: "Pitch",
        blurb: "Pitch with aftertouch, time your swing, win a short season.",
        genre: Genre::Arcade,
        players: &[Play::Computer],
        touch: false,
        picture: [
            "dodydodyodydodyd",
            "ydodyodydoydodyo",
            "bbbbbbbbbbbbbbbb",
            "gggggggggggggggg",
            "gggggggwgggggggg",
            "gggggggsssgggggg",
            "ggggggsswssggggg",
            "gggggssgggssgggg",
            "ggggwsggrggswggg",
            "gggggssgbgssgggg",
            "ggggggssbssggggg",
            "gggggggswsgggggg",
        ],
    },
    Game {
        path: "runner",
        crate_name: "runner",
        title: "Runner",
        blurb: "Run without end: jump the gaps, duck the flyers, grab gems.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "cccccccccccccccc",
            "ccwwwcccccccpccp",
            "cwwwwwcccccccppc",
            "cccccccwcccccccc",
            "ccccccbwbcccyccc",
            "cccccbbbbbcyyycc",
            "ckkkbbbbbbbcyccc",
            "ckbkbbbbbbbbbccc",
            "gkkkgggggbggkkgg",
            "gkgkgggggggkkkgg",
            "gggggggg..gggggg",
            "nnnnnnnn..nnnnnn",
        ],
    },
    Game {
        path: "rally",
        crate_name: "rally",
        title: "Rally",
        blurb: "Race up a winding road past traffic, and never run out of fuel.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "ggrkkkkkkkkbkrgg",
            "g.wkkkkwkkbbkwgg",
            "ggrkkkkwkkbbkr.g",
            "ggwkkkkkkkkkkwgg",
            "g.rkknkkkkkkkrgg",
            "ggwknnkwkkykkwgg",
            "ggrknnkwkkkkkr.g",
            "ggwknnkkkkkkkwgg",
            "g.rkkkkkkkkkkrgg",
            "ggwkkkkwkrrkkwgg",
            "ggrkkkkwkrrkkr.g",
            "ggwkkkkkkrrkkwgg",
        ],
    },
    Game {
        path: "flap",
        crate_name: "flap",
        title: "Flap",
        blurb: "One button: flap a bat through the gaps between stone columns.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "nnnnnnnnnnnnnnnn",
            "..ss........ss..",
            "..sn....w...sn..",
            "..sn........sn..",
            ".ssss.......sn..",
            ".......w.p.p....",
            "...........ppp..",
            "pp....ss........",
            "ppp...sn.....ppp",
            "pppppssssppppppp",
            "gggggggggggggggg",
            "nnnnnnnnnnnnnnnn",
        ],
    },
    Game {
        path: "swarm",
        crate_name: "swarm",
        title: "Swarm",
        blurb: "Shoot down a marching swarm from behind crumbling shelters.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: false,
        picture: [
            "..yyy.......w...",
            "................",
            ".p.p.p.p.p.p.p..",
            ".ppp.ppp.ppp.ppp",
            "................",
            ".g.g..g.g..g.g..",
            "..r....r....r...",
            ".rrr..rrr..rrr..",
            ".......w........",
            ".oso.......oso..",
            ".o.o..dccd.o.o..",
            "gggggggggggggggg",
        ],
    },
    Game {
        path: "garden",
        crate_name: "garden",
        title: "Garden",
        blurb: "Shoot a vine worm winding down through toadstools to the patch.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "................",
            "..r.....ygggggg.",
            ".rrr............",
            "..s......r......",
            ".....r..rrr.....",
            "....rrr..s...r..",
            ".....s..y...rrr.",
            ".............s..",
            "...gggy.........",
            "nnnnnnnnnnnnnnnn",
            "........b.......",
            ".......bcb......",
        ],
    },
    Game {
        path: "defend",
        crate_name: "defend",
        title: "Defend",
        blurb: "Fire interceptors to shield a moon colony from falling meteors.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            ".........r......",
            "...o......r..dd.",
            "....o......rdddd",
            ".....y.....dddd.",
            "..........p.dd..",
            ".........ppp....",
            "................",
            "...........w....",
            "dddddddddddddddd",
            "k.ccc.k.ccc.k.cc",
            "wwwwwwwwwwwwwwww",
            "kkdkkkkkkkdkkkkk",
        ],
    },
    Game {
        path: "dive",
        crate_name: "dive",
        title: "Dive",
        blurb: "Shoot down enemies that fly in, form up and dive at your ship.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "....gg....gg....",
            "...gggg..gggg...",
            "..y..y.yy.y..y..",
            ".yyy.......yyy..",
            "..c.c..c.c...c.c",
            "................",
            ".........c......",
            "..........c.....",
            ".....w...o......",
            "................",
            ".......w........",
            "......wbw.......",
        ],
    },
    Game {
        path: "skyfire",
        crate_name: "skyfire",
        title: "Skyfire",
        blurb: "Fly a fighter over space stations; blast the waves and bosses.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            ".w.....d.....w..",
            "...d.......d....",
            "d..........w..d.",
            ".......w.....d..",
            "..d...www.......",
            "kkk..wwbww....kk",
            "kdkkwwwwwwwkkkdk",
            "kkkkk.y.y.kkkkkk",
            "kcckcckcckcckcck",
            "kdkkkdkkkdkkkdkk",
            "kkkkkkkkkkkkkkkk",
            "dddddddddddddddd",
        ],
    },
    Game {
        path: "hopper",
        crate_name: "hopper",
        title: "Hopper",
        blurb: "Hop across a busy road and a river of logs to the goal slots.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "ggbggbggbggbggbg",
            "bbbnnnnnbbbbbnnn",
            "nnnbbbbbgbgbbbbb",
            "bbbbnnnnnbbbbnnn",
            "ssssssssssssssss",
            "kkkkkkkkkkkkkkkk",
            "drrddddddyyyyddd",
            "dwdwdwdwdwdwdwdw",
            "ddddddcccddddrrd",
            "kkkkkkkkkkkkkkkk",
            "ssssssgsssssssss",
            "sssssgggssssssss",
        ],
    },
    Game {
        path: "bricks",
        crate_name: "bricks",
        title: "Bricks",
        blurb: "Bounce a ball off your paddle to clear four levels of bricks.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "................",
            "rrr.rrr.rrr.rrr.",
            "ooo.ooo.ooo.ooo.",
            "yyy.yyy.yyy.yyy.",
            "ggg.kkk.ggg.ggg.",
            "bbb.bbb.....bbb.",
            "ppp.........ppp.",
            ".......c........",
            "......cwc.......",
            ".......c........",
            "....bkkkkkkb....",
            "................",
        ],
    },
    Game {
        path: "lander",
        crate_name: "lander",
        title: "Lander",
        blurb: "Fire the engine to set a craft down on a pad, slow and upright.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: false,
        picture: [
            "...w........bcc.",
            "...........bcgcc",
            ".w.....w....cbb.",
            "......kwk.......",
            "w.....wcw.......",
            "......yyy.....w.",
            ".....k.y.k......",
            ".......r........",
            "dd...d.......dd.",
            "kkdddkkd.r.wwwwr",
            "kkkkkkkkkkkkkkkk",
            "kkkkkkkkkkkkkkkk",
        ],
    },
    Game {
        path: "snake",
        crate_name: "snake",
        title: "Snake",
        blurb: "Eat, grow and speed up on a walled grid; never bite yourself.",
        genre: Genre::Arcade,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "kkkkkkkkkkkkkkkk",
            "k..............k",
            "k.gggggggg.....k",
            "k.g......g..g..k",
            "k.g......g.rr..k",
            "k.g......g.rrr.k",
            "k.g......g..r..k",
            "k.ggg....gw....k",
            "k...g..........k",
            "k...g...d...d..k",
            "k......d...d...k",
            "kkkkkkkkkkkkkkkk",
        ],
    },
    Game {
        path: "trails",
        crate_name: "trails",
        title: "Trails",
        blurb: "Ride a light bike and box your rival in with your glowing trail.",
        genre: Genre::Arcade,
        players: &[Play::Computer, Play::Duo],
        touch: true,
        picture: [
            "kkkkkkkkkkkkkkkk",
            "k..............k",
            "k.ccccccc..o...k",
            "k.c.....c..o...k",
            "k.c..d..c..o.d.k",
            "k.c..wccc..o...k",
            "k.c........o...k",
            "k.c.d...yoooo..k",
            "k.c............k",
            "k.c....d.....d.k",
            "k.b............k",
            "kkkkkkkkkkkkkkkk",
        ],
    },
    Game {
        path: "pong",
        crate_name: "pong",
        title: "Pong",
        blurb: "Paddle tennis against the computer or a friend on one device.",
        genre: Genre::Arcade,
        players: &[Play::Computer, Play::Duo],
        touch: true,
        picture: [
            "................",
            ".......c........",
            "b......c........",
            "b......c........",
            "b......c.....oy.",
            "b......c...oo...",
            ".......c........",
            ".......c.......r",
            ".......c.......r",
            ".......c.......r",
            ".......c.......r",
            "................",
        ],
    },
    Game {
        path: "tetris",
        crate_name: "tetris",
        title: "Tetris",
        blurb: "Turn and drop the falling blocks to clear full lines.",
        genre: Genre::Puzzle,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "..k....pp...k...",
            "..k.....pp..k...",
            "..k.........k...",
            "..k.........k...",
            "..k.........k...",
            "..k.........k...",
            "..k.........k...",
            "..k.......cck...",
            "..kgg.....cck...",
            "..kggss.bbbbk...",
            "..kwwwwwwwwwk...",
            "..kkkkkkkkkkk...",
        ],
    },
    Game {
        path: "merge",
        crate_name: "merge",
        title: "Merge",
        blurb: "Slide number tiles on a 4x4 board; equal tiles merge.",
        genre: Genre::Puzzle,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "................",
            ".sss.ooo.rrr.ppp",
            ".sss.ooo.rrr.ppp",
            ".nnn.ooo.rrr.ppp",
            "................",
            ".bbb.ccc.ggg.ddd",
            ".bbb.ccc.ggg.ddd",
            ".bbb.ccc.ggg.ddd",
            "................",
            ".ddd.ddd.yyy.ddd",
            ".ddd.ddd.ywy.ddd",
            ".ddd.ddd.yyy.ddd",
        ],
    },
    Game {
        path: "crates",
        crate_name: "crates",
        title: "Crates",
        blurb: "Push every crate onto a goal in 15 levels, with undo.",
        genre: Genre::Puzzle,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "oooooooooooooooo",
            "o..............o",
            "o.ssss....yyyy.o",
            "o.snnn....ysss.o",
            "o.snnn....cccc.o",
            "o.snnn....ysss.o",
            "o..............o",
            "o...bbb....cc..o",
            "o...sss...c..c.o",
            "o..bbbbb..c..c.o",
            "o...b.b....cc..o",
            "oooooooooooooooo",
        ],
    },
    Game {
        path: "minesweeper",
        crate_name: "minesweeper",
        title: "Minesweeper",
        blurb: "Open the board without digging up a mine; numbers are clues.",
        genre: Genre::Puzzle,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "................",
            ".ccb.crr.ddd.ddd",
            ".cbb.cwr.dcd.dgd",
            ".bbb.bwb.ddd.ddd",
            "................",
            ".ddd.oyo.dkd.ddd",
            ".drd.ywy.kkk.dcd",
            ".ddd.oyo.dkd.ddd",
            "................",
            ".ccb.ccb.ddd.crr",
            ".cbb.cbb.dgd.cwr",
            ".bbb.bbb.ddd.bwb",
        ],
    },
    Game {
        path: "lights",
        crate_name: "lights",
        title: "Lights",
        blurb: "Each press flips a cross of lights; turn them all off.",
        genre: Genre::Puzzle,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "kkkkkkkkkkkkkkkk",
            "kwykddkyykddkddk",
            "kyykddkyykddkddk",
            "kkkkkkkkkkkkkkkk",
            "kddkyykwykyykddk",
            "kddkyykyykyykddk",
            "kkkkkkkkkkkkkkkk",
            "kyykddkyykddkwyk",
            "kyykddkyykddkyyk",
            "kkkkkkkkkkkkkkkk",
            "kddkddkyykddkddk",
            "kddkddkyykddkddk",
        ],
    },
    Game {
        path: "fourinarow",
        crate_name: "four-in-a-row",
        title: "Four in a Row",
        blurb: "Drop discs to line up four, against the computer or a friend.",
        genre: Genre::Board,
        players: &[Play::Computer, Play::Duo],
        touch: true,
        picture: [
            "........rr......",
            ".cccccccrrccccc.",
            ".bddbddbddbddbd.",
            ".bddbddbddbyybd.",
            ".bbbbbbbbbbbbbbk",
            ".bddbddbyybrwbdk",
            ".bddbddbyywrrbdk",
            ".bbbbbbbbwbbbbbk",
            ".bddbrrbwybrrbdk",
            ".bddbrwbyybyybdk",
            ".bbbbbbbbbbbbbbk",
            "nnnnnnnnnnnnnnnn",
        ],
    },
    Game {
        path: "sandsimulator",
        crate_name: "sand-simulator",
        title: "Sand Simulator",
        blurb: "Pour sand and water, build stone walls and watch it all flow.",
        genre: Genre::Toy,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "kkkkkkkkkkkkkkkk",
            "k.....s.......bk",
            "k....s.s.....b.k",
            "k.....s......b.k",
            "k.....s........k",
            "k....sws.......k",
            "k...ssnss......k",
            "k..snssssnwccbck",
            "k.ssssnssskcbcck",
            "kssnsssssnkkkkkk",
            "kkkkkkkkkkkkkkkk",
            "nnnnnnnnnnnnnnnn",
        ],
    },
    Game {
        path: "gameoflife",
        crate_name: "game-of-life",
        title: "Game of Life",
        blurb: "Draw or pick a pattern and watch the cells live and die.",
        genre: Genre::Toy,
        players: &[Play::Solo],
        touch: true,
        picture: [
            "kkkkkkkkkkkkkkkk",
            "k..............k",
            "k...w.......w..k",
            "k....g.....cgc.k",
            "k..ggg......w..k",
            "k......d.......k",
            "k..............k",
            "k.gg....d...c..k",
            "k.gg.......w.g.k",
            "k..........gg..k",
            "k..............k",
            "kkkkkkkkkkkkkkkk",
        ],
    },
];

/// The workspace root (this crate lives in `xtask/`).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is in the workspace")
        .to_path_buf()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn game_page(template: &str, game: &Game) -> String {
    template
        .replace("{{TITLE}}", &escape(game.title))
        .replace("{{NAME}}", OUTPUT_NAME)
}

/// A game's card picture as inline SVG: one path per colour, made of the
/// horizontal runs of that colour's letter.
fn picture_svg(game: &Game) -> String {
    let mut runs: Vec<String> = vec![String::new(); PALETTE.len()];
    for (y, row) in game.picture.iter().enumerate() {
        let cells: Vec<char> = row.chars().collect();
        let mut x = 0;
        for run in cells.chunk_by(|a, b| a == b) {
            if let Some(color) = PALETTE.iter().position(|(letter, _)| *letter == run[0]) {
                let width = run.len();
                runs[color].push_str(&format!("M{x} {y}h{width}v1h-{width}z"));
            }
            x += run.len();
        }
    }
    let paths: String = PALETTE
        .iter()
        .zip(&runs)
        .filter(|(_, path)| !path.is_empty())
        .map(|((_, color), path)| format!("<path fill=\"{color}\" d=\"{path}\"/>"))
        .collect();
    format!(
        "<svg viewBox=\"0 0 {PICTURE_W} {PICTURE_H}\" role=\"img\" \
         aria-label=\"{} picture\" shape-rendering=\"crispEdges\">\
         <rect width=\"{PICTURE_W}\" height=\"{PICTURE_H}\" fill=\"{PICTURE_BACKGROUND}\"/>\
         {paths}</svg>",
        escape(game.title)
    )
}

/// The tags on a card: genre, who plays, and touch.
fn tags(game: &Game) -> Vec<&'static str> {
    let mut tags = vec![game.genre.name()];
    tags.extend(game.players.iter().map(|play| play.tag()));
    if game.touch {
        tags.push("Touch");
    }
    tags
}

/// One game's card: a link holding its picture, name, blurb and tags.
fn card(game: &Game) -> String {
    let tags: String = tags(game)
        .iter()
        .map(|tag| format!("<li>{tag}</li>"))
        .collect();
    format!(
        "<li class=\"card\"><a href=\"{}/\">{}<strong>{}</strong><span>{}</span>\
         <ul class=\"tags\">{tags}</ul></a></li>",
        game.path,
        picture_svg(game),
        escape(game.title),
        escape(game.blurb),
    )
}

/// The landing page: filter chips and a section of cards for each genre
/// that has games, in `Genre::ALL` order.
fn landing_page(template: &str, games: &[&Game]) -> String {
    let genres: Vec<Genre> = Genre::ALL
        .into_iter()
        .filter(|genre| games.iter().any(|game| game.genre == *genre))
        .collect();
    let mut filters = vec!["<li><a href=\"#games\" data-genre=\"all\">All</a></li>".to_owned()];
    filters.extend(genres.iter().map(|genre| {
        format!(
            "<li><a href=\"#{0}\" data-genre=\"{0}\">{1}</a></li>",
            genre.id(),
            genre.name()
        )
    }));
    let sections: Vec<String> = genres
        .iter()
        .map(|genre| {
            let cards: Vec<String> = games
                .iter()
                .filter(|game| game.genre == *genre)
                .map(|game| card(game))
                .collect();
            format!(
                "<section class=\"genre\" id=\"{0}\" aria-labelledby=\"{0}-title\">\n\
                 <h2 id=\"{0}-title\">{1}</h2>\n<ul class=\"cards\">\n{2}\n</ul>\n</section>",
                genre.id(),
                genre.name(),
                cards.join("\n")
            )
        })
        .collect();
    template
        .replace("{{FILTERS}}", &filters.join("\n"))
        .replace("{{SECTIONS}}", &sections.join("\n"))
}

/// One cargo build for every game: cargo then runs the slow single-threaded
/// LTO link of each game in parallel instead of one game after another.
fn build_command(games: &[&Game]) -> Vec<String> {
    let mut command: Vec<String> = ["cargo", "build", "--profile", PROFILE, "--target", TARGET]
        .map(String::from)
        .to_vec();
    for game in games {
        command.extend(["-p".to_owned(), game.crate_name.to_owned()]);
    }
    command
}

/// Where cargo puts its output: `CARGO_TARGET_DIR` when set (relative to the
/// workspace root, where the build runs), else `target/` in the root.
fn target_dir(root: &Path, cargo_target_dir: Option<OsString>) -> PathBuf {
    cargo_target_dir.map_or_else(|| root.join("target"), |dir| root.join(dir))
}

fn wasm_path(target: &Path, game: &Game) -> PathBuf {
    target
        .join(TARGET)
        .join(PROFILE)
        .join(format!("{}.wasm", game.crate_name))
}

fn bindgen_command(target: &Path, game: &Game, out_dir: &Path) -> Vec<String> {
    let mut command: Vec<String> = [
        "wasm-bindgen",
        "--target",
        "web",
        "--no-typescript",
        "--out-dir",
    ]
    .map(String::from)
    .to_vec();
    command.push(out_dir.display().to_string());
    command.extend(["--out-name".to_owned(), OUTPUT_NAME.to_owned()]);
    command.push(wasm_path(target, game).display().to_string());
    command
}

fn optimise_command(wasm: &Path) -> Vec<String> {
    let mut command = vec!["wasm-opt".to_owned(), "-Oz".to_owned()];
    command.extend(
        WASM_FEATURES
            .iter()
            .map(|feature| format!("--enable-{feature}")),
    );
    command.extend(["--strip-debug", "--strip-producers", "-o"].map(String::from));
    command.extend([wasm.display().to_string(), wasm.display().to_string()]);
    command
}

fn run(command: &[String], cwd: &Path) -> Result<(), String> {
    println!("$ {}", command.join(" "));
    let status = Command::new(&command[0])
        .args(&command[1..])
        .current_dir(cwd)
        .status()
        .map_err(|error| format!("{}: {error}", command[0]))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("{} failed: {status}", command[0]))
}

/// Bind, shrink and stage one game already built by [`build_command`].
fn package_game(
    root: &Path,
    target: &Path,
    game: &Game,
    site: &Path,
    template: &str,
) -> Result<(), String> {
    let out_dir = site.join(game.path);
    run(&bindgen_command(target, game, &out_dir), root)?;
    // Optional size pass: an old or missing wasm-opt only costs download size.
    let wasm = out_dir.join(format!("{OUTPUT_NAME}_bg.wasm"));
    if let Err(error) = run(&optimise_command(&wasm), root) {
        println!("skipping the wasm-opt size pass ({error})");
    }
    fs::write(out_dir.join("index.html"), game_page(template, game)).map_err(|e| e.to_string())?;
    let size = fs::metadata(&wasm)
        .map_err(|error| error.to_string())?
        .len();
    println!("{}: {:.1} MB wasm", game.path, size as f64 / 1e6);
    Ok(())
}

/// Run `task` on every game with at most `workers` at a time; the first
/// error (in game order) wins.
fn for_each_parallel<F>(games: &[&'static Game], workers: usize, task: F) -> Result<(), String>
where
    F: Fn(&'static Game) -> Result<(), String> + Sync,
{
    let chunk = games.len().div_ceil(workers.max(1)).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = games
            .chunks(chunk)
            .map(|part| scope.spawn(|| part.iter().try_for_each(|game| task(game))))
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|_| Err("a build thread panicked".to_owned()))
            })
            .collect::<Result<Vec<()>, String>>()
            .map(|_| ())
    })
}

/// The site folder and the games to build, from `build-web`'s arguments.
///
/// A relative `--site` is taken from `cwd`, where the command was run, and
/// made absolute: the build tools run from the workspace root.
fn parse_args(
    args: &[String],
    root: &Path,
    cwd: &Path,
) -> Result<(PathBuf, Vec<&'static Game>), String> {
    let mut site = root.join("site");
    let mut names = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg == "--site" {
            site = cwd.join(args.next().ok_or("--site needs a folder")?);
        } else {
            names.push(arg.as_str());
        }
    }
    let games = if names.is_empty() {
        GAMES.iter().collect()
    } else {
        names
            .iter()
            .map(|name| {
                GAMES.iter().find(|game| game.path == *name).ok_or_else(|| {
                    let known: Vec<&str> = GAMES.iter().map(|game| game.path).collect();
                    format!("unknown game {name}; choose from {}", known.join(", "))
                })
            })
            .collect::<Result<_, _>>()?
    };
    Ok((site, games))
}

/// The version of package `name` in a `Cargo.lock`.
fn locked_version(lock: &str, name: &str) -> Option<String> {
    let header = format!("name = \"{name}\"");
    let mut lines = lock.lines();
    lines.find(|line| *line == header)?;
    let version = lines.next()?.strip_prefix("version = \"")?;
    Some(version.strip_suffix('"')?.to_owned())
}

/// `Ok` when `installed` (`wasm-bindgen --version` output, if it ran) is
/// the locked version; otherwise how to install the right one.
fn check_bindgen(installed: Option<&str>, locked: &str) -> Result<(), String> {
    let install = format!("cargo install wasm-bindgen-cli --version {locked} --locked");
    match installed.and_then(|output| output.split_whitespace().nth(1)) {
        Some(version) if version == locked => Ok(()),
        Some(version) => Err(format!(
            "wasm-bindgen {version} is installed but Cargo.lock has {locked}; run: {install}"
        )),
        None => Err(format!("wasm-bindgen is not installed; run: {install}")),
    }
}

/// Fail before the long build if wasm-bindgen would reject its output.
fn ensure_bindgen(root: &Path) -> Result<(), String> {
    let lock = fs::read_to_string(root.join("Cargo.lock")).map_err(|error| error.to_string())?;
    let locked = locked_version(&lock, "wasm-bindgen").ok_or("no wasm-bindgen in Cargo.lock")?;
    let output = Command::new("wasm-bindgen").arg("--version").output().ok();
    let installed = output.map(|output| String::from_utf8_lossy(&output.stdout).into_owned());
    check_bindgen(installed.as_deref(), &locked)
}

fn build_web(args: &[String]) -> Result<(), String> {
    let root = root();
    let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
    let (site, games) = parse_args(args, &root, &cwd)?;
    ensure_bindgen(&root)?;
    let read =
        |name: &str| fs::read_to_string(root.join("web").join(name)).map_err(|e| e.to_string());
    let (game_template, landing_template) = (read("game.html")?, read("landing.html")?);
    for game in &games {
        let out_dir = site.join(game.path);
        if out_dir.exists() {
            fs::remove_dir_all(&out_dir).map_err(|error| error.to_string())?;
        }
        fs::create_dir_all(&out_dir).map_err(|error| error.to_string())?;
    }
    if !games.is_empty() {
        run(&build_command(&games), &root)?;
    }
    let target = target_dir(&root, std::env::var_os("CARGO_TARGET_DIR"));
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    for_each_parallel(&games, workers, |game| {
        package_game(&root, &target, game, &site, &game_template)
    })?;
    let landed: Vec<&Game> = GAMES
        .iter()
        .filter(|game| site.join(game.path).is_dir())
        .collect();
    fs::write(
        site.join("index.html"),
        landing_page(&landing_template, &landed),
    )
    .map_err(|error| error.to_string())?;
    println!("site ready in {}", site.display());
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("build-web") => build_web(&args[1..]),
        _ => Err("usage: cargo xtask build-web [game...] [--site DIR]".to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
