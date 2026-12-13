//! Build tasks, run with `cargo xtask <task>`.
//!
//! `cargo xtask build-web [game...] [--site DIR]` builds the browser version
//! of each game (size-optimised `web-release` profile for
//! `wasm32-unknown-unknown`, all games in one cargo build so their links run
//! in parallel, then `wasm-bindgen` and `wasm-opt` when it is installed, a
//! game per core) and stages a static site:
//!
//! ```text
//! site/index.html          landing page, a library of every game
//! site/shots/              screenshots from web/shots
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
//! The landing page (shelf icon, blurb, about text, controls, genre and
//! tags) comes from the `GAMES` table, so a new game is registered in one
//! place; its screenshots are `web/shots/<path>-<n>.png`.

use std::collections::BTreeMap;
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

/// The screenshots folder: `web/shots` in the repository, `shots/` in
/// the site.
const SHOTS_DIR: &str = "shots";

/// Size of a shelf icon in pixels.
const PICTURE_W: usize = 16;
const PICTURE_H: usize = 12;
/// Shelf icon background (`sandbox_ui::pixel::palette::SPACE`).
const PICTURE_BACKGROUND: &str = "#080818";
/// The letters a shelf icon is drawn with: colours of the games' master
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
    /// One line under the title in the library: what you do, no other
    /// game's name.
    blurb: &'static str,
    /// A few sentences for the game's detail pane.
    about: &'static str,
    /// One line on the main keyboard and touch controls.
    keys: &'static str,
    genre: Genre,
    players: &'static [Play],
    /// Plays with plain taps, holds and swipes (no on-screen pad to aim at).
    touch: bool,
    /// The shelf icon, one string per row of [`PALETTE`] letters.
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
        about: "A heavy ball, two flippers and a plunger on a one-screen table: pop bumpers, slingshots, a shuttling bumper, a bank of drop targets and three rollover lanes that raise the bonus multiplier. Three balls a game, each saved once if it drains in its first ten seconds.",
        keys: "Left/A/Z and right/D/M flip, hold space or down to pull the plunger. On a phone hold either half of the screen to flip.",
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
        about: "Steer a little ship with inertia around a field that wraps at every edge and shoot the drifting rocks. Large rocks split into faster medium ones, those into small ones, and smaller rocks score more. Clear the field for a bigger wave; an extra ship every 10 000 points.",
        keys: "Left/right or A/D turn, up or W thrusts, hold space to fire; P pauses, R reduces motion. On a phone hold the turn, THRUST and FIRE buttons.",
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
        about: "A twin-stick shooter in a walled arena with four pillars. Waves of slimes, drones, splitting blobs, turrets and armoured brutes pour in through gates that flash first. Kills without being hit raise a multiplier up to x8; pickups give rapid fire, triple shot or an extra life.",
        keys: "WASD walk, the arrows aim and fire, or hold the mouse button to fire at the cursor. On a phone two thumbsticks appear where the thumbs land.",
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
        about: "A grid-maze bomb game in a night stone quarry. Drop lantern-bombs that burst in a cross of flames, break sandstone blocks for power-ups and set off other lanterns in a chain. Alone, clear each level's foes and find the hidden exit; with a friend, be the last miner standing, first to three rounds.",
        keys: "Arrows or WASD walk, space or Z drops a lantern; two players split WASD + space and the arrows + enter.",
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
        about: "Dig through layered soil for crystals as a mole in a miner's helmet. Boulders fall once the dirt under them is gone, crushing the beetles below, and break into gold after a long fall. Each level is generated from a seed, denser and faster than the last.",
        keys: "Arrows or WASD move and dig, space or Z fires the lamp once it is charged.",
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
        about: "A top-down tank duel in a walled maze. Shells bounce off the walls and hit any tank, your own too, so a careless bank shot comes home. Every round is a new maze and the first to five round wins takes the match, against the computer at three levels or a friend on one device.",
        keys: "Arrows or WASD turn and drive, space fires; two players split WASD + space and the arrows + enter. Q menu, R reduces motion.",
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
        about: "5-a-side arcade soccer on an indoor pitch with boards round it. Dribble, pass, slide in to win the ball, and hold shoot for power, then steer to curl the shot or pull back to lift it. Win to face a better side across eight levels; the run's goal difference is its score.",
        keys: "Arrows or WASD run, Z or J passes or tackles, hold X or K to shoot.",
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
        about: "Fast 2-on-2 arcade basketball on a side-view court. Dribble, burn turbo, pass, steal and block; let go of shoot at the top of the jump for the best shot, and slam dunks shake the board. Three baskets in a row and the ball catches fire.",
        keys: "Arrows or WASD run, X or K shoots and blocks, Z or J passes or steals, shift is turbo.",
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
        blurb: "Pitch with aftertouch, build your team, run a league.",
        about: "Arcade baseball between 15 original city teams and up to four teams of your own. Pitch with aftertouch, time the swing, field and throw by direction, with player ratings behind every play. Quick games, a season with playoffs, or a league of up to six clubs, all saved as you go.",
        keys: "Arrows or WASD are the stick, Z, J or space is A (pitch, swing, throw), X, K or shift is B.",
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
        about: "An endless side-scroller: a little robot runs right, faster the further it gets. Jump over blocks and across gaps, duck under low flyers and grab gems. The course is made from a seed and is always clearable; one touch or one fall ends the run.",
        keys: "Space, up or W jumps (hold for higher), down or S ducks, R reduces motion. On a phone press anywhere to jump.",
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
        about: "A top-down road racer through countryside, desert and night stages, where only the headlights light the road. Pass trucks and rival racers, keep off the grass and the oil, and grab fuel cans before the tank runs dry. Each stage ends at a checkpoint with a bonus.",
        keys: "Left/right or A/D steer, up, W or space accelerate, down or S brake.",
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
        about: "A one-button game: gravity pulls a small bat down and each press flaps it up. Fly through the gaps between stone columns without touching the stone, the roof or the ground. The gaps narrow and the columns speed up with the score.",
        keys: "Space, up, W, click or tap to flap; P pauses, M mutes, R reduces motion.",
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
        blurb: "Spray a descending swarm from behind living hedges.",
        about: "A fixed shooter: a swarm of garden bugs marches sideways and steps down at the walls, faster as it thins out. Spray it from behind living hedges the bugs chew away, dodge the acid drops and hit the queen moth. Each wave starts lower and faster.",
        keys: "Left/A and right/D move the sprayer, space or up sprays.",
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
        blurb: "Shoot a clockwork cogchain winding down through seedling pots.",
        about: "A fixed shooter in a steam greenhouse. A clockwork cogchain winds down through the seedling pots; a hit link becomes a pot and splits the chain. A springer, a sower and a smogcrab keep changing the pots, and each wave is faster.",
        keys: "Arrows or WASD move the sprinkler bot, space fires water. On a phone drag anywhere.",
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
        about: "Guard the six glowing domes of a moon colony from falling meteors. Pick a point in the sky and an interceptor bursts there, catching meteors in chain reactions. Splitters fork, streaks fall fast and drones drop warheads; each wave is faster and denser.",
        keys: "Tap or click to fire at a point; Q, W and E fire from the left, centre and right tower.",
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
        about: "A diving-formation shooter. Glowing moths, wasps and beetle commanders fly in on curved paths, settle into a swaying formation, then peel off and dive at your ship. Every fourth stage is a bonus stage of enemies flying past.",
        keys: "Left/A and right/D move the ship, space or up fires.",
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
        about: "An endless roguelike vertical shooter in deep space. Dive zone by zone through enemy waves, wardens and three-phase bosses whose pods change your gun for the run. At each gate BANK the score or DIVE deeper; from gate 4 every dive takes a fracture that multiplies the score and hardens the sky.",
        keys: "Arrows or WASD fly, space or J fires, B or K bombs, L or E fires the active item.",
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
        blurb: "Hop a clockwork frog over rails and a canal to sliding nests.",
        about: "A clockwork frog crosses a steam railway yard and a canal to the nests on sliding cargo lifts. Carts and engines knock it flat, barges and crates carry it over the water, and its mainspring runs down on every crossing. Each filled nest turns the lifts round; fill all four for a faster level.",
        keys: "Arrows or WASD hop, one hop per press. On a phone swipe or tap towards the hop.",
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
        about: "Break every brick with a paddle and a bouncing ball. Four levels of bricks, and the ball gets faster every round.",
        keys: "Left/right, A/D or the mouse move the paddle; space, enter or a click launches; M sound, R reduces motion.",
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
        about: "Turn a small craft and fire its engine to set it down on a landing pad, slow and upright, before the fuel runs out. The ground is new every game; narrow pads pay more and fuel left over is a bonus. Each level pulls harder over rougher ground.",
        keys: "Left/A and right/D turn, up, W or space fires the engine.",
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
        about: "Eat, grow and speed up on a walled 20x20 grid. Every bite makes the snake longer and faster. With sound effects, music and a demo on the title.",
        keys: "Arrows or WASD turn, space or p pauses. On a phone swipe to turn, or use the arrow pad held upright.",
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
        about: "A light-trail duel on a walled 40x30 grid. Two light bikes never stop and leave solid trails; turn to box the other rider in, because whoever hits a wall or a trail loses the round. Each rider has a short boost; first to five rounds, against the computer or a friend.",
        keys: "Arrows or WASD turn, space or shift boosts; two players split WASD and the arrows.",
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
        about: "Two paddles and a ball, against a computer that levels up as the game goes on or two players on one keyboard. First to three matches of ten points.",
        keys: "W/S or the arrows move the paddle. On a phone slide a finger to steer.",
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
        about: "Falling blocks: rotate and slide each piece to fill whole rows and clear them before the stack reaches the top. A top-10 table keeps the named high scores.",
        keys: "Arrows move, up rotates, space drops. On a phone tap rotates, drag moves, flick down drops.",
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
        about: "Slide number tiles on a 4x4 board; equal tiles merge into their sum. Plan your slides and build the biggest tile you can.",
        keys: "Arrows or WASD slide, or swipe anywhere.",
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
        about: "Push every crate onto a goal, one push at a time and never pulling, through 15 original levels. Unlimited undo, a level select, and the fewest moves for each level kept.",
        keys: "Arrows or WASD move, u undoes, r restarts. On a phone swipe to walk.",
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
        about: "Clear the board without digging up a mine; each number counts the mines around its cell. Easy, medium and hard boards, the first opening is always safe, and the best time of each is kept.",
        keys: "Click or tap digs, right click or a held finger flags.",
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
        about: "A 5x5 grid of lights; pressing a cell toggles it and its four neighbours. Turn every light off in as few presses as you can: each grid shows its par, found by a solver.",
        keys: "Click or tap a cell; the arrows and space press with the keyboard.",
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
        about: "Drop discs into a 7x6 board and line up four across, up or diagonally. Play the computer at easy, medium or hard, with a record for each, or a friend on the same device.",
        keys: "Left/right pick the column, enter or down drops; a click or tap drops there.",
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
        about: "A falling-sand sandbox: pour sand and water and build stone walls, and watch them settle. Every finger paints on its own, so one can paint while another picks a tool.",
        keys: "Paint with a finger or the left mouse button, erase with the right; 1-4 pick the material.",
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
        about: "Pick one of 13 classic patterns or draw your own, then watch the cells live, die and multiply generation by generation.",
        keys: "Tap a pattern, then START; space runs or pauses, n steps, r resets.",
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

/// A game's page: its title, the wasm-bindgen output name and the built
/// wasm's size in bytes. The loading bar counts the download against that
/// size, because the server's `content-length` is the compressed size.
fn game_page(template: &str, game: &Game, wasm_bytes: u64) -> String {
    template
        .replace("{{TITLE}}", &escape(game.title))
        .replace("{{NAME}}", OUTPUT_NAME)
        .replace("{{WASM_BYTES}}", &wasm_bytes.to_string())
}

/// A game's shelf icon as inline SVG: one path per colour, made of the
/// horizontal runs of that colour's letter. The game's name sits next to
/// it, so screen readers skip it.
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
        "<svg viewBox=\"0 0 {PICTURE_W} {PICTURE_H}\" aria-hidden=\"true\" \
         shape-rendering=\"crispEdges\">\
         <rect width=\"{PICTURE_W}\" height=\"{PICTURE_H}\" fill=\"{PICTURE_BACKGROUND}\"/>\
         {paths}</svg>"
    )
}

/// The tags on a game's page: genre, who plays, and touch.
fn tags(game: &Game) -> Vec<&'static str> {
    let mut tags = vec![game.genre.name()];
    tags.extend(game.players.iter().map(|play| play.tag()));
    if game.touch {
        tags.push("Touch");
    }
    tags
}

/// A screenshot on a game's page: its file in the site's `shots/` folder
/// and its size in pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Shot {
    file: String,
    width: u32,
    height: u32,
}

/// Each game's screenshots, by site path, in the order they show.
type Shots = BTreeMap<String, Vec<Shot>>;

/// Width and height of a PNG image, from its header (the IHDR chunk).
fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 24 || &bytes[..8] != SIGNATURE || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let word =
        |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    Some((word(16), word(20)))
}

/// The screenshots in `dir` (`web/shots`), named `<path>-<n>.png`: each
/// game's in file name order, so `<path>-1.png` is the big one.
fn read_shots(dir: &Path) -> Result<Shots, String> {
    let mut shots = Shots::new();
    let entries = fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut files: Vec<PathBuf> = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()
        .map_err(|error| error.to_string())?;
    files.sort();
    for file in files {
        let Some(name) = file.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some((path, _)) = name
            .strip_suffix(".png")
            .and_then(|stem| stem.rsplit_once('-'))
        else {
            continue;
        };
        let bytes = fs::read(&file).map_err(|error| format!("{}: {error}", file.display()))?;
        let (width, height) =
            png_size(&bytes).ok_or_else(|| format!("{} is not a PNG image", file.display()))?;
        shots.entry(path.to_owned()).or_default().push(Shot {
            file: name.to_owned(),
            width,
            height,
        });
    }
    Ok(shots)
}

/// One game on the shelf: a link to its page with its icon and name. The
/// search box matches the words in `data-search`.
fn shelf_item(game: &Game) -> String {
    let search = format!("{} {} {}", game.title, game.blurb, tags(game).join(" ")).to_lowercase();
    format!(
        "<li><a href=\"#{0}\" data-game=\"{0}\" data-search=\"{1}\">{2}<span>{3}</span></a></li>",
        game.path,
        escape(&search),
        picture_svg(game),
        escape(game.title),
    )
}

/// One game's page: the big screenshot, its name, blurb and PLAY link,
/// tags, the about text and controls, and thumbnails of every screenshot.
/// Only the first page loads its picture straight away.
fn game_page_html(game: &Game, shots: &[Shot], first: bool) -> String {
    let title = escape(game.title);
    let loading = if first { "eager" } else { "lazy" };
    let hero = shots.first().map_or(String::new(), |shot| {
        format!(
            "<figure class=\"hero\"><img src=\"shots/{}\" width=\"{}\" height=\"{}\" \
             alt=\"{title} screenshot\" loading=\"{loading}\"></figure>\n",
            shot.file, shot.width, shot.height
        )
    });
    let thumbs: String = shots
        .iter()
        .enumerate()
        .map(|(i, shot)| {
            format!(
                "<li><a href=\"shots/{0}\" data-w=\"{1}\" data-h=\"{2}\" aria-current=\"{3}\">\
                 <img src=\"shots/{0}\" width=\"{1}\" height=\"{2}\" \
                 alt=\"{title} screenshot {4}\" loading=\"lazy\"></a></li>",
                shot.file,
                shot.width,
                shot.height,
                i == 0,
                i + 1
            )
        })
        .collect();
    let thumbs = if shots.len() > 1 {
        format!("<ul class=\"thumbs\">{thumbs}</ul>")
    } else {
        String::new()
    };
    let tags: String = tags(game)
        .iter()
        .map(|tag| format!("<li>{tag}</li>"))
        .collect();
    format!(
        "<article class=\"game\" id=\"{path}\" aria-labelledby=\"{path}-title\">\n\
         {hero}<div class=\"head\"><div><h2 id=\"{path}-title\">{title}</h2><p>{blurb}</p></div>\
         <a class=\"play\" href=\"{path}/\">Play</a></div>\n\
         <ul class=\"tags\">{tags}</ul>\n\
         <div class=\"body\"><div><h3>About</h3><p>{about}</p><h3>Controls</h3><p>{keys}</p></div>\
         {thumbs}</div>\n</article>",
        path = game.path,
        blurb = escape(game.blurb),
        about = escape(game.about),
        keys = escape(game.keys),
    )
}

/// The landing page: the shelf, a group per genre that has games (in
/// `Genre::ALL` order), and a page per game.
fn landing_page(template: &str, games: &[&Game], shots: &Shots) -> String {
    let shelf: Vec<String> = Genre::ALL
        .into_iter()
        .filter_map(|genre| {
            let items: Vec<String> = games
                .iter()
                .filter(|game| game.genre == genre)
                .map(|game| shelf_item(game))
                .collect();
            (!items.is_empty()).then(|| {
                format!(
                    "<section aria-labelledby=\"shelf-{0}\">\n\
                     <h2 id=\"shelf-{0}\">{1} <span>{2}</span></h2>\n<ul>\n{3}\n</ul>\n</section>",
                    genre.id(),
                    genre.name(),
                    items.len(),
                    items.join("\n")
                )
            })
        })
        .collect();
    let pages: Vec<String> = games
        .iter()
        .enumerate()
        .map(|(i, game)| {
            let game_shots = shots.get(game.path).map_or(&[][..], Vec::as_slice);
            game_page_html(game, game_shots, i == 0)
        })
        .collect();
    template
        .replace("{{COUNT}}", &games.len().to_string())
        .replace("{{SHELF}}", &shelf.join("\n"))
        .replace("{{GAMES}}", &pages.join("\n"))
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
    let size = fs::metadata(&wasm)
        .map_err(|error| error.to_string())?
        .len();
    fs::write(out_dir.join("index.html"), game_page(template, game, size))
        .map_err(|e| e.to_string())?;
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
    let shots_dir = root.join("web").join(SHOTS_DIR);
    let shots = read_shots(&shots_dir)?;
    let site_shots = site.join(SHOTS_DIR);
    fs::create_dir_all(&site_shots).map_err(|error| error.to_string())?;
    for shot in shots.values().flatten() {
        fs::copy(shots_dir.join(&shot.file), site_shots.join(&shot.file))
            .map_err(|error| format!("{}: {error}", shot.file))?;
    }
    fs::write(
        site.join("index.html"),
        landing_page(&landing_template, &landed, &shots),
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
