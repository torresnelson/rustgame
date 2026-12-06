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

// The holding gauge (finding 1a): calm while a CADET lull holds it.

/// A game in a lull of sector 1's waves (CADET if `cadet`): engaged by
/// a dart, which is then gone, with a chain of 12, a full gauge and the
/// ship on the QUICK line.
fn in_lull(cadet: bool) -> Game {
    let mut game = game_on_ready();
    if cadet {
        key(&mut game, Key::Left);
    }
    key(&mut game, Key::Start);
    game.banner = None;
    game.field.script.clear();
    game.field.leg = Leg::Waves;
    incoming(&mut game, 120.0, None);
    for _ in 0..300 {
        if game.field.chain_draining() {
            break;
        }
        game.step(NOTHING);
    }
    assert!(game.field.chain_draining(), "engaged");
    game.field.enemies.clear();
    game.field.bullets.clear();
    game.field.chain.links = 12;
    game.field.chain.gauge = skyfire_core::CHAIN_STEPS;
    game.field.ship.y = skyfire_core::QUICK_LINE;
    game
}

/// Pixels of `color` on the field's gauge (its foot row) and in the
/// CHAIN box, drawn in `layout`.
fn gauge_pixels(game: &Game, layout: &Layout, color: Rgb) -> (usize, usize) {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, layout);
    let area = layout.field_rect();
    let foot = (area.x..area.x + area.w)
        .filter(|&x| canvas.get(x, area.y + area.h - 1) == Some(color))
        .count();
    let (_, chain) = *layout.stat_boxes.iter().find(|b| b.0 == "CHAIN").unwrap();
    let boxed = (chain.y..chain.y + chain.h)
        .flat_map(|y| (chain.x..chain.x + chain.w).map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.get(x, y) == Some(color))
        .count();
    (foot, boxed)
}

#[test]
fn a_holding_gauge_looks_calm() {
    for layout in [landscape(), portrait()] {
        let mut game = in_lull(true);
        assert!(game.field.gauge_holding());
        let (foot, boxed) = gauge_pixels(&game, &layout, draw::GAUGE_HOLD);
        assert!(foot > 100 && boxed > 10, "held: {foot} {boxed}");
        // Below the line it burns as ever: no calm colour.
        game.field.ship.y = skyfire_core::QUICK_LINE + 1.0;
        assert!(!game.field.gauge_holding());
        assert_eq!(gauge_pixels(&game, &layout, draw::GAUGE_HOLD), (0, 0));
        // The same lull at the normal pace never holds.
        let normal = in_lull(false);
        assert!(!normal.field.gauge_holding());
        assert_eq!(gauge_pixels(&normal, &layout, draw::GAUGE_HOLD), (0, 0));
    }
}
