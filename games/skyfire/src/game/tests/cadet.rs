//! Round six's wiring: the CADET clear's gate (NOW TRY NORMAL only
//! after a lap with no ship lost), the holding chain gauge, and the
//! launch shield for new NORMAL pilots.

use super::*;

// The gate on NOW TRY NORMAL (decision 1 A).

/// A CADET run that lost `lost` ships, then cleared its lap.
fn cadet_cleared_losing(lost: u32) -> Game {
    let mut game = game_on_ready();
    key(&mut game, Key::Left);
    key(&mut game, Key::Start);
    assert_eq!(game.field.pace(), skyfire_core::Pace::Cadet);
    game.banner = None;
    game.field.leg = Leg::Boss;
    for _ in 0..lost {
        while !game.field.ship.in_play() || game.field.ship.invulnerable > 0 {
            game.step(NOTHING);
        }
        game.field.ship.shield = false;
        shoot_ship(&mut game);
    }
    assert_eq!(game.field.ships_lost(), lost);
    assert_eq!(game.phase, Phase::Playing);
    game.field.stage = RUN_STAGES;
    game.field.node = Node::Final;
    game.field.leg = Leg::Clear(1);
    for _ in 0..VICTORY_STEPS as usize + 10 {
        if game.phase == Phase::Over {
            break;
        }
        game.step(NOTHING);
    }
    assert_eq!(game.phase, Phase::Over);
    assert!(game.field.cadet_clear());
    game
}

#[test]
fn a_flawless_cadet_clear_says_try_normal() {
    let game = cadet_cleared_losing(0);
    assert_eq!(game.summary_tip(), "NOW TRY NORMAL");
    assert_eq!(
        (game.cadet, game.mode_label().as_str()),
        (false, "< NORMAL >")
    );
}

#[test]
fn a_cadet_clear_with_losses_asks_for_no_ship_lost() {
    for lost in [1, 2] {
        let mut game = cadet_cleared_losing(lost);
        let tip = game.summary_tip();
        assert_eq!(tip, CADET_NEXT_TIP, "{lost} lost");
        assert!(tip.len() <= draw::SUMMARY_CHARS);
        assert!(sandbox_ui::pixel::text::drawable(&tip));
        // Still a clear, and still CADET on the chip: its right half
        // reaches NORMAL.
        assert_eq!(game.summary_big()[0].0, "CADET CLEAR!");
        assert_eq!(
            (game.cadet, game.mode_label().as_str()),
            (true, "< CADET >")
        );
        for _ in 0..RESTART_STEPS {
            game.step(NOTHING);
        }
        let layout = landscape();
        let chip = game.heat_chip_at(&layout);
        let at = (chip.x + chip.w - 4, chip.y + chip.h / 2);
        press(&mut game, &layout, FINGER, at);
        assert_eq!(game.mode_label(), "< NORMAL >");
    }
}
