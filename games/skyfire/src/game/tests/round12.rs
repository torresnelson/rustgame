//! Round twelve of the interface (`plans/claude/ui/skyfire-round12.md`):
//! a locked heat's condition told once, the call clear of the canvas
//! foot, a heard light-up skip, Space after a click, a rail tap in a
//! light-up and the hot core on every flier that fires back.

use super::hub::early;
use super::round11::{grown, locked, logged, meet};
use super::*;
use crate::game::hub::LOCKED_LINE;

// F1: a locked heat says its condition once.

#[test]
fn a_locked_heat_says_its_condition_once() {
    for layout in [landscape(), portrait()] {
        let game = locked();
        let log = logged(&game, &layout);
        let count = |text: &str| log.said.iter().filter(|s| s.text == text).count();
        assert_eq!(count("WIN AT NORMAL"), 1, "{:?}", layout.size);
        assert_eq!(count(LOCKED_LINE), 1, "{:?}", layout.size);
        let line = log.said.iter().find(|s| s.text == LOCKED_LINE).unwrap();
        assert!(line.rect.x >= 0 && line.rect.x + line.rect.w <= layout.size.0);
        // An open mode keeps its best there.
        let open = logged(&early(), &layout);
        assert!(!open.said.iter().any(|s| s.text == LOCKED_LINE));
    }
}

// F2: the call clears the canvas foot.

#[test]
fn the_call_clears_the_canvas_foot() {
    for layout in [landscape(), portrait()] {
        let first = Game::new(false, 1, 0);
        let later = early();
        let mut nudged = early();
        press(&mut nudged, &layout, FINGER, center(layout.hangar.door));
        for (name, game) in [("first", first), ("later", later), ("nudged", nudged)] {
            let log = logged(&game, &layout);
            let call = log.said.iter().find(|s| s.text.starts_with("TAP "));
            let call = call.unwrap_or_else(|| panic!("{name}: a call"));
            // Its outline, with a free row under it.
            let text = grown(call.rect, 1);
            assert!(
                text.y + text.h < layout.size.1,
                "{name} {:?}: {text:?}",
                layout.size
            );
            assert!(!meet(text, grown(layout.hangar.launch, 4)), "{name}");
        }
    }
}

// F4: the banner probe tells what crosses the words.

#[test]
fn the_probe_tells_an_enemy_from_fire_on_the_words() {
    use super::qa::{Cover, crossers};
    let fight = || {
        let mut game = playing();
        game.field.leg = Leg::Waves;
        game.banners.waiting.clear();
        game.steps += BANNER_STEPS;
        put_banner(&mut game, "DILATOR", BANNER_STEPS / 2);
        game.field.ship.x = 120.0;
        game.field.ship.y = 280.0;
        game
    };
    let [title, _] = fight().banner_words("DILATOR", None);
    let on = (
        (title.x + title.w / 2) as f32,
        (title.y + title.h / 2) as f32,
    );
    assert_eq!(crossers(&fight()), Cover::default(), "a clear plate");
    let mut game = fight();
    game.field.spawn(Wave::Column { x: on.0, count: 1 }, None);
    game.field.enemies[0].x = on.0;
    game.field.enemies[0].y = on.1;
    assert_eq!(
        crossers(&game),
        Cover {
            enemy: true,
            ..Cover::default()
        },
        "an enemy"
    );
    let mut game = fight();
    game.field.bullets.push(Bullet {
        x: on.0,
        y: on.1,
        vx: 0.0,
        vy: 0.0,
        ttl: None,
        revenge: false,
    });
    assert_eq!(
        crossers(&game),
        Cover {
            bullet: true,
            ..Cover::default()
        },
        "a bullet"
    );
    // Off a fight, nothing counts.
    game.field.leg = Leg::Salvage;
    assert_eq!(crossers(&game), Cover::default(), "not a fight");
}

// F3: a skip is heard.

/// A visit lighting three bays, `LIGHT_DELAY + 5` steps in, its sounds
/// taken.
fn mid_light_up() -> Game {
    let mut game = super::hub::three_new();
    for _ in 0..LIGHT_DELAY + 5 {
        game.step(NOTHING);
    }
    assert!(game.lighting().is_some());
    game.take_sounds();
    game
}

#[test]
fn a_skipped_light_up_chimes_once() {
    for layout in [landscape(), portrait()] {
        // A tap that starts nothing: every sign on, one chime.
        let mut game = mid_light_up();
        press(&mut game, &layout, FINGER, center(layout.hangar.door));
        game.handle(Event::Release { id: FINGER }, &layout);
        assert!(game.lighting().is_none());
        assert_eq!(game.take_sounds(), ["lit"], "{:?}", layout.size);
        // A silent key (the focus moves up): the chime.
        let mut game = mid_light_up();
        key(&mut game, Key::Up);
        assert_eq!(game.take_sounds(), ["lit"]);
        // A key that acts with a sound: its sound only.
        let mut game = mid_light_up();
        key(&mut game, Key::Fire);
        assert_eq!(game.phase, Phase::Playing);
        assert!(!game.take_sounds().contains(&"lit"));
        // Nothing more chimes once skipped.
        let mut game = mid_light_up();
        key(&mut game, Key::Up);
        game.take_sounds();
        for _ in 0..LIGHT_MAX_STEPS {
            game.step(NOTHING);
        }
        assert!(!game.take_sounds().contains(&"lit"));
    }
}

// D1 A: a tap never moves the keyboard focus.

/// A mouse click at `pos`, pressed and let go.
fn click(game: &mut Game, layout: &Layout, pos: (i32, i32)) {
    let mouse = PointerId::MouseLeft;
    press(game, layout, mouse, pos);
    game.handle(Event::Release { id: mouse }, layout);
}

#[test]
fn a_click_leaves_space_on_launch() {
    use crate::game::hangar::Station;
    for layout in [landscape(), portrait()] {
        let bays = layout.hangar.bays;
        // A shut bay clicked, its caption read out, then Space.
        let mut game = early();
        click(&mut game, &layout, center(bays[Station::Daily.index()]));
        assert!(game.caption().is_some(), "the click still answers");
        assert_eq!(game.hub.focus, Focus::Launch);
        for _ in 0..CAPTION_STEPS {
            game.step(NOTHING);
        }
        key(&mut game, Key::Fire);
        assert_eq!(game.phase, Phase::Playing, "{:?}", layout.size);
        // A bay opened by a click and closed by BACK, then Space.
        let mut game = early();
        click(&mut game, &layout, center(bays[Station::Medals.index()]));
        assert_eq!(game.hub.open.map(|o| o.station), Some(Station::Medals));
        click(&mut game, &layout, center(layout.hangar.panel.back));
        assert!(game.hub.open.is_none());
        assert_eq!(game.hub.focus, Focus::Launch);
        key(&mut game, Key::Fire);
        assert_eq!(game.phase, Phase::Playing);
        // Closed by Esc instead: the same.
        let mut game = early();
        click(&mut game, &layout, center(bays[Station::Medals.index()]));
        key(&mut game, Key::Escape);
        assert_eq!(game.hub.focus, Focus::Launch);
        // The keyboard's round trip is kept: back on the bay it opened.
        let mut game = early();
        key(&mut game, Key::Up);
        key(&mut game, Key::Up);
        let at = game.hub.focus;
        assert_eq!(at, Focus::Bay(Station::Log.index()));
        assert!(matches!(at, Focus::Bay(_)));
        key(&mut game, Key::Fire);
        assert!(game.hub.open.is_some());
        key(&mut game, Key::Escape);
        assert_eq!(game.hub.focus, at);
        // A keyboard focus on a bay stays there through a click.
        let mut game = early();
        key(&mut game, Key::Up);
        key(&mut game, Key::Up);
        click(&mut game, &layout, center(bays[Station::Daily.index()]));
        assert_eq!(game.hub.focus, at);
    }
}

// D3 B: the hot core on every flier that fires back.

/// Whether `kind`, at rest on lap `lap` (spite or not), shows the hot
/// core's gold at its centre on its gold beat.
fn core_shown(lap: u32, spite: bool, kind: Kind) -> bool {
    use sandbox_ui::pixel::palette::GOLD as HOT;
    let layout = landscape();
    let mut game = playing();
    game.banners.live = None;
    game.field.spawn(Wave::Column { x: 120.0, count: 1 }, None);
    game.field.step(NOTHING);
    game.field.set_zone(2 * lap - 1);
    let enemy = &mut game.field.enemies[0];
    enemy.spite = spite;
    enemy.kind = kind;
    enemy.y = 100.0;
    // Its beat starts at its x (see `draw_enemy`): gold first.
    game.steps = 16 - 120 % 16;
    let enemy = game.field.enemies[0];
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (cx, cy) = layout.to_canvas((enemy.x, enemy.y));
    (cx - 1..cx + 1).all(|x| (cy - 1..cy + 1).all(|y| canvas.get(x, y) == Some(HOT)))
}

#[test]
fn every_flier_that_fires_back_shows_its_core() {
    use skyfire_core::REVENGE_ZONE;
    // Lap 1: the spite fliers only.
    assert!(core_shown(1, true, Kind::Dart));
    assert!(!core_shown(1, false, Kind::Dart));
    // From the revenge lap: every flier, spite or not.
    for lap in [REVENGE_ZONE, REVENGE_ZONE + 1, 5] {
        assert!(core_shown(lap, false, Kind::Dart), "lap {lap}");
        // Never what cannot fire back: a ground gun, a freighter.
        assert!(!core_shown(lap, false, Kind::Turret), "lap {lap}");
        assert!(!core_shown(lap, false, Kind::Freighter), "lap {lap}");
    }
}

// D2 A: a tap on the rail during a light-up launches.

#[test]
fn a_rail_tap_in_a_light_up_launches() {
    for layout in [landscape(), portrait()] {
        let band = layout.hangar.band;
        let corners = [
            center(layout.hangar.launch),
            (band.x + 2, band.y + 2),
            (band.x + band.w - 3, band.y + band.h - 3),
        ];
        for pos in corners {
            let mut game = mid_light_up();
            press(&mut game, &layout, FINGER, pos);
            assert_eq!(game.phase, Phase::Playing, "{pos:?} {:?}", layout.size);
            assert_eq!(game.take_sounds(), ["start"], "{pos:?}");
        }
        // Off the rail it only skips, a bay never opens.
        let mut game = mid_light_up();
        press(&mut game, &layout, FINGER, center(layout.hangar.bays[2]));
        assert_eq!(game.phase, Phase::Ready);
        assert!(game.hub.open.is_none());
        // On a heat not yet open the rail tap skips and nudges, as ever.
        let mut game = mid_light_up();
        game.hub.locked = true;
        press(&mut game, &layout, FINGER, center(layout.hangar.launch));
        assert_eq!(game.phase, Phase::Ready);
        assert!(game.nudged());
    }
}
