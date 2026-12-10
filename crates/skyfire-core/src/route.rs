//! A zone's lane map. A run is zone after zone ([`ZONE_LEGS`] legs each):
//! leg A is a fight, legs B and C each hold two or three nodes in lanes
//! (left, middle, right), and leg D is the zone boss. Leg A leads to
//! every node of leg B; a node of leg B leads to one or two nodes of leg
//! C in the same or a next lane, and no two links cross, so the lane
//! taken at B decides what C can offer; every node of leg C leads to the
//! boss. A node is a fight (plain, hard or a nest) or a dock with no
//! enemies (treasure, a shop, a derelict, a repair yard). The map is
//! drawn from the seed and the zone alone: stops are placed by priority
//! (treasure early, a shop at least every two zones, repairs late,
//! derelicts from zone 2), fights fill the rest, every path holds a
//! fight at B or C, and from zone 3 a fight of leg C may be the boss
//! challenge beacon ([`Node::Beacon`]); a draw that breaks a rule is redrawn up to
//! [`MAP_TRIES`] times (the least wanted stops giving way after a few),
//! then the map falls back to two straight lanes.

use crate::BossKind;
use fastrand::Rng;

/// Legs in a zone: A (a fight), B and C (picks), D (the zone boss).
pub const ZONE_LEGS: u32 = 4;
/// Legs to the first rung (FIRST LIGHT, gate 2): two zones, the eight
/// sectors of the lap before round fifteen. Records that count the run's
/// sectors (the furthest one, the splits, the hangar's chart) count legs
/// against it.
pub const RUN_STAGES: u32 = 2 * ZONE_LEGS;
/// Lanes on the map: left, middle, right.
pub const LANES: usize = 3;
/// The lane of legs A and D, which hold one node.
pub const MIDDLE: usize = 1;
/// Draws of a zone's map before the fallback.
pub const MAP_TRIES: u32 = 32;
/// Mixed into the run's seed for the map's own generator.
pub const ROUTE_SALT: u64 = 0x7E57_2047_E5A1_C39B;
/// Derelicts turn up from this zone on.
pub const DERELICT_FROM: u32 = 2;
/// The boss challenge beacon (round sixteen, 2.7) turns up from this
/// zone on, in place of a patrol or a hard fight on leg C that every
/// way to it can pass by (it flies at a patrol's danger), in every zone
/// that has one (about three in ten); [`BEACON_SALT`] gives it a
/// generator of its own, so the rest of the map draws as before.
pub const BEACON_FROM: u32 = 3;
pub const BEACON_SALT: u64 = 0xBEAC_0A16_C4A3_9100;

/// What a leg holds.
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
    /// A fight on leg C (at a patrol's danger) whose zone's boss then
    /// comes as a champion (round sixteen, 2.7).
    Beacon,
    /// Leg D: a short fight and the zone boss.
    Boss,
}

impl Node {
    /// Its name on the map: at most `NODE_NAME_MAX` characters.
    pub fn name(self) -> &'static str {
        match self {
            Node::Normal => "PATROL",
            Node::Hard => "HARD",
            Node::Nest => "NEST",
            Node::Treasure => "TREASURE",
            Node::Shop => "SHOP",
            Node::Derelict => "DERELICT",
            Node::Repair => "REPAIR",
            Node::Beacon => "BEACON",
            Node::Boss => "BOSS",
        }
    }

    /// Whether it has waves and a boss (otherwise it is a dock).
    pub fn fights(self) -> bool {
        matches!(
            self,
            Node::Normal | Node::Hard | Node::Nest | Node::Beacon | Node::Boss
        )
    }
}

/// The longest node name.
pub const NODE_NAME_MAX: usize = 8;

/// The docks a pilot has opened by playing: a locked one never shows on
/// the map (a treasure or repair dock stands in for it).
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

/// Nodes of one leg, by lane.
pub type Column = [Option<Node>; LANES];
/// Links from one leg to the next: `[from lane][to lane]`.
pub type Links = [[bool; LANES]; LANES];

/// A zone's map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Map {
    pub zone: u32,
    /// The nodes by leg (index 0 is leg A) and lane: legs A and D hold
    /// one node, in the [`MIDDLE`] lane.
    pub nodes: [Column; ZONE_LEGS as usize],
    /// `links[k]` leads from leg `k + 1` (A is 1) to leg `k + 2`.
    pub links: [Links; ZONE_LEGS as usize - 1],
    /// The zone boss's kind, shown on leg D.
    pub boss: BossKind,
    /// Every draw broke a rule: two straight lanes.
    pub fallback: bool,
}

/// What each stop wants: where it goes and how likely it is.
struct Stops {
    treasure: bool,
    shop: bool,
    repair: bool,
    derelict: bool,
}

/// A shop is placed in one zone of each pair (1 and 2, 3 and 4, ...),
/// drawn from the seed, and in the other with this chance.
const SHOP_CHANCE: f32 = 0.35;
/// A derelict may show in one zone of each pair from [`DERELICT_FROM`],
/// with this chance.
const DERELICT_CHANCE: f32 = 0.6;
/// Chances of a treasure dock at leg B after zone 1, and of a repair
/// yard at leg C.
const TREASURE_CHANCE: f32 = 0.5;
const REPAIR_CHANCE: f32 = 0.5;

impl Stops {
    /// The stops zone `zone` places. The shop and derelict zones of a
    /// pair come from a generator of the pair alone, so a pair holds one
    /// guaranteed shop and at most one derelict whatever the draws.
    fn of(seed: u64, zone: u32, rng: &mut Rng) -> Self {
        let pair = zone.div_ceil(2);
        let mut pair_rng =
            Rng::with_seed(seed ^ ROUTE_SALT ^ u64::from(pair).wrapping_mul(0xA24B_AED4_963E_E407));
        let first = zone % 2 == 1;
        let shop_first = pair_rng.bool();
        let derelict_first = pair_rng.bool();
        let derelict_roll = pair_rng.f32();
        let shop = shop_first == first || rng.f32() < SHOP_CHANCE;
        let derelict =
            zone >= DERELICT_FROM && derelict_first == first && derelict_roll < DERELICT_CHANCE;
        Stops {
            treasure: zone == 1 || rng.f32() < TREASURE_CHANCE,
            shop,
            repair: rng.f32() < REPAIR_CHANCE,
            derelict,
        }
    }
}

/// The lanes a leg of `count` nodes (2 or 3) stands in.
fn lanes(rng: &mut Rng, count: usize) -> Vec<usize> {
    if count >= LANES {
        return (0..LANES).collect();
    }
    match rng.usize(..3) {
        0 => vec![0, 1],
        1 => vec![1, 2],
        _ => vec![0, 2],
    }
}

impl Map {
    /// Zone `zone`'s map for the run seeded `seed`, with every dock open.
    pub fn new(seed: u64, zone: u32) -> Self {
        Self::with(seed, zone, Unlocks::ALL)
    }

    /// Zone `zone`'s map with only `unlocks` open: [`Map::new`]'s, with
    /// each locked dock replaced by a treasure or a repair dock (one its
    /// leg does not hold already), so it draws nothing more.
    pub fn with(seed: u64, zone: u32, unlocks: Unlocks) -> Self {
        let mut map = Self::draw(seed, zone);
        for column in &mut map.nodes {
            for lane in 0..LANES {
                let locked = match column[lane] {
                    Some(Node::Shop) => !unlocks.shop,
                    Some(Node::Derelict) => !unlocks.derelict,
                    _ => false,
                };
                if locked {
                    let treasure = column.contains(&Some(Node::Treasure));
                    column[lane] = Some(if treasure {
                        Node::Repair
                    } else {
                        Node::Treasure
                    });
                }
            }
        }
        map
    }

    /// The draw, before the locks.
    fn draw(seed: u64, zone: u32) -> Self {
        let mut rng =
            Rng::with_seed(seed ^ ROUTE_SALT ^ u64::from(zone).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let boss = BossKind::ALL[rng.usize(..BossKind::ALL.len())];
        let stops = Stops::of(seed, zone, &mut rng);
        let mut stops = stops;
        for tries in 0..MAP_TRIES {
            // Stops that keep breaking the rules give way, the least
            // wanted first: the derelict, the repair yard, then (past
            // zone 1) the treasure. The shop stays.
            match tries {
                8 => stops.derelict = false,
                16 => stops.repair = false,
                24 => stops.treasure &= zone == 1,
                _ => {}
            }
            if let Some(mut map) = Self::attempt(&mut rng, zone, &stops, boss) {
                map.light_beacon(seed);
                return map;
            }
        }
        let mut map = Self::fallback(zone, &stops, boss);
        map.light_beacon(seed);
        map
    }

    /// Place the zone's beacon: from [`BEACON_FROM`], one patrol or hard
    /// fight of leg C becomes the beacon, where every leg B node leading to it leads to another
    /// node too (so it is always a choice, never the only way on).
    fn light_beacon(&mut self, seed: u64) {
        if self.zone < BEACON_FROM {
            return;
        }
        let mut rng = Rng::with_seed(
            seed ^ BEACON_SALT ^ u64::from(self.zone).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        let bc = self.links[1];
        let optional = |to: usize| {
            (0..LANES).all(|from| !bc[from][to] || (0..LANES).any(|c| c != to && bc[from][c]))
        };
        let fights: Vec<usize> = (0..LANES)
            .filter(|&lane| matches!(self.nodes[2][lane], Some(Node::Normal | Node::Hard)))
            .filter(|&lane| optional(lane))
            .collect();
        if fights.is_empty() {
            return;
        }
        self.nodes[2][fights[rng.usize(..fights.len())]] = Some(Node::Beacon);
    }

    /// The beacon's lane on leg C, if the zone offers one.
    pub fn beacon(&self) -> Option<usize> {
        (0..LANES).find(|&lane| self.nodes[2][lane] == Some(Node::Beacon))
    }

    /// One draw: lanes, links, stops by priority, fights; `None` if a
    /// rule breaks.
    fn attempt(rng: &mut Rng, zone: u32, stops: &Stops, boss: BossKind) -> Option<Self> {
        let count = 2 + rng.usize(..2);
        let b = lanes(rng, count);
        let count = 2 + rng.usize(..2);
        let c = lanes(rng, count);
        // Links from B to C: each B node, left to right, takes one or two
        // of the C nodes in its own or a next lane, never left of the
        // rightmost link so far (so none cross).
        let mut bc: Links = [[false; LANES]; LANES];
        let mut right = 0;
        for &from in &b {
            let near: Vec<usize> = c
                .iter()
                .copied()
                .filter(|&to| to.abs_diff(from) <= 1 && to >= right)
                .collect();
            if near.is_empty() {
                return None;
            }
            let two = near.len() >= 2 && rng.bool();
            let first = if two { 0 } else { rng.usize(..near.len()) };
            let taken = if two {
                &near[..2]
            } else {
                &near[first..=first]
            };
            for &to in taken {
                bc[from][to] = true;
                right = right.max(to);
            }
        }
        if !c.iter().all(|&to| b.iter().any(|&from| bc[from][to])) {
            return None;
        }
        // Slots: (leg index, lane), B before C.
        let mut slots: Vec<(usize, usize)> = b.iter().map(|&l| (1, l)).collect();
        slots.extend(c.iter().map(|&l| (2, l)));
        let mut nodes: [Column; ZONE_LEGS as usize] = [[None; LANES]; ZONE_LEGS as usize];
        let place = |node: Node, legs: &[usize], rng: &mut Rng, nodes: &mut [Column; 4]| {
            let free: Vec<(usize, usize)> = legs
                .iter()
                .flat_map(|&leg| slots.iter().filter(move |s| s.0 == leg))
                .filter(|&&(leg, lane)| nodes[leg][lane].is_none())
                .copied()
                .collect();
            // The best free slot: the first leg wanted, a lane by draw.
            let leg = free.first()?.0;
            let lanes: Vec<_> = free.iter().filter(|s| s.0 == leg).collect();
            let &&(leg, lane) = lanes.get(rng.usize(..lanes.len()))?;
            nodes[leg][lane] = Some(node);
            Some(())
        };
        if stops.treasure {
            place(Node::Treasure, &[1], rng, &mut nodes);
        }
        if stops.shop {
            place(Node::Shop, &[2, 1], rng, &mut nodes);
        }
        if stops.repair {
            place(Node::Repair, &[2], rng, &mut nodes);
        }
        if stops.derelict {
            place(Node::Derelict, &[1, 2], rng, &mut nodes);
        }
        // Fights fill the rest: no nest at zone 1's leg B, where the
        // first pick teaches (a patrol is always there).
        let mut patrol = zone != 1;
        for &(leg, lane) in &slots {
            if nodes[leg][lane].is_none() {
                let fights: &[Node] = if zone == 1 && leg == 1 {
                    &[Node::Normal, Node::Hard]
                } else {
                    &[Node::Normal, Node::Hard, Node::Nest]
                };
                let mut fight = fights[rng.usize(..fights.len())];
                if !patrol && leg == 1 {
                    fight = Node::Normal;
                }
                patrol |= leg == 1 && fight == Node::Normal;
                nodes[leg][lane] = Some(fight);
            }
        }
        if !patrol {
            return None;
        }
        // Every path holds a fight at B or C.
        for &from in &b {
            let fights_b = nodes[1][from].is_some_and(Node::fights);
            for &to in &c {
                if bc[from][to] && !fights_b && !nodes[2][to].is_some_and(Node::fights) {
                    return None;
                }
            }
        }
        nodes[0][MIDDLE] = Some(Node::Normal);
        nodes[3][MIDDLE] = Some(Node::Boss);
        Some(Self::linked(zone, nodes, bc, boss, false))
    }

    /// The map with leg A leading to every node of B, and every node of
    /// C leading to the boss.
    fn linked(
        zone: u32,
        nodes: [Column; ZONE_LEGS as usize],
        bc: Links,
        boss: BossKind,
        fallback: bool,
    ) -> Self {
        let mut ab: Links = [[false; LANES]; LANES];
        let mut cd: Links = [[false; LANES]; LANES];
        for lane in 0..LANES {
            ab[MIDDLE][lane] = nodes[1][lane].is_some();
            cd[lane][MIDDLE] = nodes[2][lane].is_some();
        }
        Self {
            zone,
            nodes,
            links: [ab, bc, cd],
            boss,
            fallback,
        }
    }

    /// Two straight lanes: a patrol then a dock on the left, a fight
    /// then a patrol on the right (the dock the first stop wanted).
    fn fallback(zone: u32, stops: &Stops, boss: BossKind) -> Self {
        let dock = if stops.shop {
            Node::Shop
        } else if stops.treasure {
            Node::Treasure
        } else {
            Node::Repair
        };
        let mut nodes: [Column; ZONE_LEGS as usize] = [[None; LANES]; ZONE_LEGS as usize];
        nodes[0][MIDDLE] = Some(Node::Normal);
        nodes[1] = [Some(Node::Normal), None, Some(Node::Hard)];
        nodes[2] = [Some(dock), None, Some(Node::Normal)];
        nodes[3][MIDDLE] = Some(Node::Boss);
        let mut bc: Links = [[false; LANES]; LANES];
        bc[0][0] = true;
        bc[2][2] = true;
        Self::linked(zone, nodes, bc, boss, true)
    }

    /// The node at leg `leg` (1 is A) in `lane`.
    pub fn node(&self, leg: u32, lane: usize) -> Option<Node> {
        let column = self.nodes.get(leg.checked_sub(1)? as usize)?;
        *column.get(lane)?
    }

    /// The lanes of leg `leg + 1` reachable from `lane` of leg `leg`,
    /// left to right, with their nodes; empty past leg D.
    pub fn next(&self, leg: u32, lane: usize) -> Vec<(usize, Node)> {
        let Some(links) = leg.checked_sub(1).and_then(|k| self.links.get(k as usize)) else {
            return Vec::new();
        };
        (0..LANES)
            .filter(|&to| lane < LANES && links[lane][to])
            .filter_map(|to| Some((to, self.node(leg + 1, to)?)))
            .collect()
    }

    /// Every path from leg A to the boss, as the lane taken at B and C.
    pub fn paths(&self) -> Vec<(usize, usize)> {
        self.next(1, MIDDLE)
            .into_iter()
            .flat_map(|(b, _)| self.next(2, b).into_iter().map(move |(c, _)| (b, c)))
            .collect()
    }
}
