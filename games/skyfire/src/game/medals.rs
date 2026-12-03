//! Medals: eight feats worth trying, earned by play (never by chance)
//! and kept in the progress, a bit each. The rules crate reports the
//! facts (the chain, the tally, the node, the lap); this decides.

use skyfire_core::{Event as FieldEvent, Field, Leg, Node};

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
        name: "CLEAN SECTOR",
        hint: "A SECTOR, NO MISS, NO BOMB",
    },
    Medal {
        name: "FAST BOSS",
        hint: "A BOSS DOWN IN 15 S",
    },
    Medal {
        name: "HARD WON",
        hint: "A HARD SECTOR, NO MISS",
    },
    Medal {
        name: "NEST RAIDER",
        hint: "CLEAR A NEST",
    },
    Medal {
        name: "VICTORY",
        hint: "WIN THE FINAL",
    },
    Medal {
        name: "SECOND LAP",
        hint: "CLEAR A LAP 2 SECTOR",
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
        give(7, field.lap >= 2);
    }
    give(
        6,
        event == FieldEvent::Victory && field.lap == 1 && matches!(field.leg, Leg::Victory(_)),
    );
    bits
}

/// The first medal not in `have`, if any: the next goal.
pub fn next(have: u32) -> Option<&'static Medal> {
    MEDALS
        .iter()
        .enumerate()
        .find(|(i, _)| have & (1 << i) == 0)
        .map(|(_, medal)| medal)
}
