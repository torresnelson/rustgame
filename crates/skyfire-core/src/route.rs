//! The run's route: a run is `RUN_STAGES` sectors. Sector 1 is a plain
//! fight; after each of the next sectors the pilot picks one of two
//! nodes for the next ([`Route::choices`]), and the last is always the
//! final fight. A node is a fight (plain, hard or a nest) or a dock with
//! no enemies (treasure, a shop, a derelict, a repair yard). The pairs
//! are drawn from the seed alone, on a pattern by depth that keeps fights
//! in every path, so every path reaches the final, whose boss kind the
//! route also draws.

use crate::BossKind;
use fastrand::Rng;

/// Sectors in a run, the final included.
pub const RUN_STAGES: u32 = 8;
/// Route picks in a run: stages 2 to 7.
pub const PICKS: usize = 6;
/// Mixed into the run's seed for the route's own generator.
pub const ROUTE_SALT: u64 = 0x7E57_2047_E5A1_C39B;

/// What a sector holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    /// A fight as usual.
    Normal,
    /// A fight one step harder, with a third pod after the boss.
    Hard,
    /// A fight one step harder whose boss leaves rare pods.
    Nest,
    /// A dock with a free pair of pods.
    Treasure,
    /// A dock selling items.
    Shop,
    /// A wreck holding cursed items.
    Derelict,
    /// A dock that refits the ship.
    Repair,
    /// The last fight of the run.
    Final,
}

impl Node {
    /// Its name on the route cards: at most `NODE_NAME_MAX` characters.
    pub fn name(self) -> &'static str {
        match self {
            Node::Normal => "PATROL",
            Node::Hard => "HARD",
            Node::Nest => "NEST",
            Node::Treasure => "TREASURE",
            Node::Shop => "SHOP",
            Node::Derelict => "DERELICT",
            Node::Repair => "REPAIR",
            Node::Final => "FINAL",
        }
    }

    /// Whether it has waves and a boss (otherwise it is a dock).
    pub fn fights(self) -> bool {
        matches!(self, Node::Normal | Node::Hard | Node::Nest | Node::Final)
    }
}

/// The longest node name.
pub const NODE_NAME_MAX: usize = 8;

const FIGHTS: [Node; 3] = [Node::Normal, Node::Hard, Node::Nest];
/// The docks offered beside a fight, and the two before the final.
const DOCKS: [Node; 4] = [Node::Treasure, Node::Shop, Node::Repair, Node::Derelict];
const SUPPLIES: [Node; 3] = [Node::Shop, Node::Repair, Node::Treasure];
/// Derelicts turn up from this depth on, at most once a run.
const DERELICT_FROM: usize = 3;

/// The docks a pilot has opened by playing: a locked one never shows on
/// the route (a treasure or repair dock stands in for it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unlocks {
    pub shop: bool,
    pub derelict: bool,
}

impl Unlocks {
    /// Everything open.
    pub const ALL: Unlocks = Unlocks {
        shop: true,
        derelict: true,
    };
}

impl Default for Unlocks {
    fn default() -> Self {
        Unlocks::ALL
    }
}

/// The two nodes on offer before each of stages 2 to 7.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub picks: [[Node; 2]; PICKS],
    /// The final's boss kind, shown on the route cards. Stage 7's boss is
    /// never this kind ([`crate::Field::boss_kind`]).
    pub final_boss: BossKind,
}

/// The first pick of a run teaches before it tests: a patrol and a hard
/// fight, never a nest (the hard one on the side the draw `pair` put
/// its first node).
fn first_fights(pair: [Node; 2]) -> [Node; 2] {
    if pair[0] == Node::Hard {
        [Node::Hard, Node::Normal]
    } else {
        [Node::Normal, Node::Hard]
    }
}

/// Two different nodes from `from`.
fn two(rng: &mut Rng, from: &[Node]) -> [Node; 2] {
    let a = rng.usize(..from.len());
    let b = (a + 1 + rng.usize(..from.len() - 1)) % from.len();
    [from[a], from[b]]
}

impl Route {
    /// The route for a run: by depth, a patrol and a hard fight (depth 0,
    /// sector 2: no nest yet), two different fights (depths 2 and 4), a
    /// fight and a dock (1, 3), or two supply docks before the final (5);
    /// at least one shop; a derelict only from depth 3 and at most
    /// once. Left and right are shuffled. The final's boss kind is drawn
    /// last, so it shifts none of the picks.
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::with_seed(seed ^ ROUTE_SALT);
        let mut picks = [[Node::Normal; 2]; PICKS];
        let mut derelict = false;
        for (depth, pair) in picks.iter_mut().enumerate() {
            *pair = match depth {
                // The same draws as any fight pair, so no later pick moves.
                0 => first_fights(two(&mut rng, &FIGHTS)),
                2 | 4 => two(&mut rng, &FIGHTS),
                5 => two(&mut rng, &SUPPLIES),
                _ => {
                    let fight = FIGHTS[rng.usize(..FIGHTS.len())];
                    let open = if depth >= DERELICT_FROM && !derelict {
                        DOCKS.len()
                    } else {
                        DOCKS.len() - 1
                    };
                    let dock = DOCKS[rng.usize(..open)];
                    derelict |= dock == Node::Derelict;
                    [fight, dock]
                }
            };
        }
        if !picks.iter().flatten().any(|&n| n == Node::Shop) {
            // The dock of depth 1, 3 or 5 becomes a shop.
            let depth = [1, 3, 5][rng.usize(..3)];
            let slot = if depth == 5 { 0 } else { 1 };
            picks[depth][slot] = Node::Shop;
        }
        for pair in &mut picks {
            if rng.bool() {
                pair.swap(0, 1);
            }
        }
        let final_boss = BossKind::ALL[rng.usize(..BossKind::ALL.len())];
        Self { picks, final_boss }
    }

    /// The route for a run with only `unlocks` open: [`Route::new`]'s,
    /// with each locked dock replaced by a treasure or a repair dock (the
    /// one its pair does not hold already), so it draws nothing more.
    pub fn with(seed: u64, unlocks: Unlocks) -> Self {
        let mut route = Route::new(seed);
        for pair in &mut route.picks {
            for i in 0..2 {
                let locked = match pair[i] {
                    Node::Shop => !unlocks.shop,
                    Node::Derelict => !unlocks.derelict,
                    _ => false,
                };
                if locked {
                    pair[i] = if pair[1 - i] == Node::Treasure {
                        Node::Repair
                    } else {
                        Node::Treasure
                    };
                }
            }
        }
        route
    }

    /// The pair to pick from for stage `stage`: `None` for stage 1 and
    /// the final (and past it).
    pub fn choices(&self, stage: u32) -> Option<[Node; 2]> {
        let depth = stage.checked_sub(2)? as usize;
        self.picks.get(depth).copied()
    }
}
