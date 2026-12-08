//! Round thirteen of the interface (`plans/claude/ui/skyfire-round13.md`):
//! the banner probe counting what the player sees, the echo guard on a
//! tap pair, an item's news shown on its gear first, and the hot core
//! keyed and lit only while a kill would draw revenge.

use super::qa::{Cover, Read, crossers, watch};
use super::*;

// F1: the banner probe counts a banner only while its words show.

/// A game in a fight with `text` just come up on the banner, nothing
/// on the field.
fn fresh_banner(text: &str) -> Game {
    let mut game = playing();
    game.field.leg = Leg::Waves;
    game.banners.waiting.clear();
    game.steps += BANNER_STEPS;
    put_banner(&mut game, text, 0);
    game
}

/// Watch `game` for `steps` steps of the clock (the field held still),
/// then the banner's read.
fn watched(game: &mut Game, steps: u64) -> Option<Read> {
    let mut current = None;
    let mut reads = Vec::new();
    for _ in 0..steps {
        game.steps += 1;
        watch(&mut current, &mut reads, game);
    }
    current.map(|c| c.1).filter(|r| r.up > 0)
}

#[test]
fn the_probe_counts_a_banner_only_while_its_words_show() {
    use crate::game::banners::{GROW, READ_STEPS, READ_STEPS_TWO};
    // A plate that opens as the boss falls (the leg already past the
    // fight) is no fight banner.
    let mut game = fresh_banner("SECTOR CLEAR");
    game.field.leg = Leg::Salvage;
    assert!(watched(&mut game, 30).is_none());
    // Its opening is not counted: the words are not up yet.
    let mut game = fresh_banner("EXTRA SHIP");
    assert!(watched(&mut game, GROW - 1).is_none());
    // A one-line banner clear for a one-line read has been read...
    let mut game = fresh_banner("EXTRA SHIP");
    let read = watched(&mut game, GROW + READ_STEPS).unwrap();
    assert_eq!(read.up, READ_STEPS + 1);
    assert!(!read.unread());
    // ...a two-line one needs its longer read.
    let mut game = fresh_banner("DILATOR");
    let read = watched(&mut game, GROW + READ_STEPS).unwrap();
    assert!(read.unread());
    let mut game = fresh_banner("DILATOR");
    assert!(!watched(&mut game, GROW + READ_STEPS_TWO).unwrap().unread());
    // Each is filed by what it tells.
    assert_eq!(super::qa::banner_class("DILATOR"), "item");
    assert_eq!(super::qa::banner_class("EXTRA SHIP"), "record");
    assert_eq!(super::qa::banner_class("SECTOR CLEAR"), "place");
}

#[test]
fn the_probe_tells_the_ship_from_what_hides_the_words() {
    let mut game = fresh_banner("DILATOR");
    game.steps += crate::game::banners::GROW;
    let [title, _] = game.banner_words("DILATOR", None);
    game.field.ship.x = (title.x + title.w / 2) as f32;
    game.field.ship.y = (title.y + title.h / 2) as f32;
    assert_eq!(
        crossers(&game),
        Cover {
            ship: true,
            ..Cover::default()
        }
    );
    // The pilot's own ship does not stop a read.
    let read = watched(&mut game, 100).unwrap();
    assert!(!read.unread(), "{read:?}");
}
