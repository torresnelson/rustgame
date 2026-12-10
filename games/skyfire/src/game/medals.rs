//! Medals: eight feats worth trying, earned by play (never by chance)
//! and kept in the progress, a bit each. The rules crate reports the
//! facts (the chain, the tally, the node, the zone); this decides.
//! Only the bit order is stored, so the names can change (round
//! sixteen: CLEAN SECTOR is CLEAN LEG, SECOND LAP is DEEP RUN).

use skyfire_core::{Event as FieldEvent, Field, Node, RUN_STAGES};

/// A medal: its name on the banner and title, and the hint for it on
/// the game over screen.
pub struct Medal {
    pub name: &'static str,
    pub hint: &'static str,
}

/// A chain this long earns the first two medals.
pub const CHAIN_MEDALS: [u32; 2] = [25, 60];
/// A boss down within this many steps (15 s) of arriving is FAST BOSS.
pub const FAST_BOSS_STEPS: u32 = 900;

/// Every medal, in bit order.
pub const MEDALS: [Medal; 8] = [
    Medal {
        name: "CHAIN 25",
        hint: "A CHAIN OF 25",
    },
    Medal {
        name: "CHAIN 60",
        hint: "A CHAIN OF 60",
    },
    Medal {
        name: "CLEAN LEG",
        hint: "NO MISS, NO BOMB",
    },
    Medal {
        name: "FAST BOSS",
        hint: "A BOSS IN 15 S",
    },
    Medal {
        name: "HARD WON",
        hint: "HARD, NO MISS",
    },
    Medal {
        name: "NEST RAIDER",
        hint: "CLEAR A NEST",
    },
    Medal {
        name: "VICTORY",
        hint: "CLEAR ZONE 2",
    },
    Medal {
        name: "DEEP RUN",
        hint: "A LEG IN ZONE 3",
    },
];

/// The medals the field shows earned after a step that brought `event`,
/// a bit each in `MEDALS` order.
pub fn earned(field: &Field, event: FieldEvent) -> u32 {
    let mut bits = 0;
    let mut give = |index: usize, yes: bool| {
        if yes {
            bits |= 1 << index;
        }
    };
    give(0, field.chain.best >= CHAIN_MEDALS[0]);
    give(1, field.chain.best >= CHAIN_MEDALS[1]);
    if event == FieldEvent::StageClear
        && let Some(tally) = field.tally
    {
        let no_miss = tally.no_miss > 0;
        give(2, no_miss && tally.no_bomb > 0);
        give(3, tally.steps <= FAST_BOSS_STEPS);
        give(4, no_miss && field.node == Node::Hard);
        give(5, field.node == Node::Nest);
        give(7, field.lap() >= 2);
    }
    give(
        6,
        event == FieldEvent::GateOpen && field.zone() == skyfire_core::FIRST_LIGHT
            || field.banked.is_some() && field.zone() == skyfire_core::FIRST_LIGHT,
    );
    bits
}

/// What a run did towards the medals, gathered as it goes (by the game,
/// on each clear), for the game over screen's nearest medal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunFacts {
    /// The run's longest chain.
    pub best_chain: u32,
    /// Steps of the fastest boss downed, if any.
    pub fastest_boss: Option<u32>,
    /// The fewest ships lost plus bombs dropped in a cleared leg.
    pub cleanest: Option<u32>,
    /// A hard leg was fought, and the fewest ships lost in one cleared.
    pub hard_fought: bool,
    pub hard_cleanest: Option<u32>,
    /// A nest was fought.
    pub nest_fought: bool,
    /// The run leg (zone 3 leg A is 9) and the rung span
    /// ([`Field::lap`]: zones 3 and 4 are 2).
    pub run_sector: u32,
    pub lap: u32,
    /// A kill was QUICK.
    pub quick: bool,
}

/// The pilot's number for a medal against its target (41 of 60).
pub type Mark = Option<(u32, u32)>;

/// The target the pilot's number for medal `index` is set against
/// (the chain's length, the boss's seconds, the legs to FIRST LIGHT), with
/// its unit, where the medal has one.
pub fn target(index: usize) -> Option<(u32, &'static str)> {
    match index {
        0 | 1 => Some((CHAIN_MEDALS[index], "")),
        3 => Some((FAST_BOSS_STEPS / 60, " S")),
        6 => Some((RUN_STAGES, "")),
        _ => None,
    }
}

/// How close `facts` came to medal `index` (0 to 1), and the pilot's
/// number for it against the target, where it has one.
fn closeness(index: usize, facts: &RunFacts) -> (f32, Mark) {
    let ratio = |a: u32, b: u32| a as f32 / b.max(1) as f32;
    match index {
        0 | 1 => {
            let target = CHAIN_MEDALS[index];
            let chain = facts.best_chain;
            (ratio(chain, target), Some((chain, target)))
        }
        2 => match facts.cleanest {
            Some(slips) => (1.0 / (1.0 + slips as f32), None),
            None => (0.0, None),
        },
        3 => match facts.fastest_boss {
            Some(steps) => {
                let seconds = FAST_BOSS_STEPS / 60;
                (
                    ratio(FAST_BOSS_STEPS, steps),
                    Some((steps.div_ceil(60), seconds)),
                )
            }
            None => (0.0, None),
        },
        4 => match (facts.hard_cleanest, facts.hard_fought) {
            (Some(lost), _) => (0.9 / (1.0 + lost as f32), None),
            (None, true) => (0.3, None),
            (None, false) => (0.0, None),
        },
        5 => (if facts.nest_fought { 0.6 } else { 0.1 }, None),
        6 => {
            let sector = facts.run_sector.min(RUN_STAGES);
            (ratio(sector, RUN_STAGES), Some((sector, RUN_STAGES)))
        }
        _ if facts.lap >= 2 => (0.9, None),
        _ => (ratio(facts.run_sector, 2 * RUN_STAGES), None),
    }
}

/// The medal not in `have` that this run came closest to (ties in list
/// order), with the pilot's number for it against the target, if it has
/// one: the next goal, made personal.
pub fn nearest(facts: &RunFacts, have: u32) -> Option<(&'static Medal, Mark)> {
    let mut best: Option<(f32, usize, Mark)> = None;
    for index in (0..MEDALS.len()).filter(|i| have & (1 << i) == 0) {
        let (close, number) = closeness(index, facts);
        if best.is_none_or(|(top, _, _)| close > top) {
            best = Some((close, index, number));
        }
    }
    best.map(|(_, index, number)| (&MEDALS[index], number))
}
