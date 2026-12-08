//! Round fifteen's interface (`plans/claude/ui/skyfire-round15.md`):
//! the endless run's lane map, gate and zone HUD, and the critique's
//! small items (WIPE at the wall, one name for the code).

use super::*;

/// What `game` draws on `layout`.
fn drawn(game: &Game, layout: &Layout) -> draw::log::Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw::log::record(|| game.draw(&mut canvas, layout))
}

fn within(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.w <= outer.x + outer.w
        && inner.y + inner.h <= outer.y + outer.h
}

/// A fight `age` steps after a formation was wiped out at field `x`.
fn wiped_at(x: f32, age: u64) -> Game {
    let mut game = playing();
    game.steps = 1_000;
    game.wipe = Some(Wipe {
        award: skyfire_core::Award::Nothing,
        x,
        y: 120.0,
        step: game.steps - age,
    });
    game
}

#[test]
fn wipe_reads_whole_by_either_wall() {
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        for x in [0.0, 2.0, FIELD_W - 2.0, FIELD_W] {
            for age in [0, WIPE_POP_STEPS / 2, WIPE_POP_STEPS - 1] {
                let log = drawn(&wiped_at(x, age), &layout);
                let word = log.said.iter().find(|l| l.text == WIPE_WORD).unwrap();
                // The word and its 1 px outline inside the field.
                let rim = Rect::new(word.rect.x - 1, word.rect.y, word.rect.w + 2, word.rect.h);
                assert!(within(area, rim), "x {x} age {age}: {:?}", word.rect);
            }
        }
    }
}

#[test]
fn the_code_has_one_name() {
    // The words a player meets for the feature: CODE, never SEED or
    // SEEDED or RUN CODE (round fourteen critique).
    for text in [
        SEEDED_LINE,
        SEEDED_NO_MEDALS,
        SEEDED_TIP,
        draw::wall::ENTRY_INTRO,
        draw::wall::FLY_CODE,
    ] {
        assert!(!text.contains("SEED"), "{text}");
    }
}
