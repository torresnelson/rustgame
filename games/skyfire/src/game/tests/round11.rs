//! Round eleven of the interface (`plans/claude/ui/skyfire-round11.md`):
//! the call clear of LAUNCH, a shut LAUNCH on a locked heat, big print
//! where it fits, news that waits for a jump, the later wall's call, the
//! lap's news at its moment, a shut bay's caption and the launch.

use super::hub::early;
use super::*;

/// What `game` draws on `layout`, as logged.
pub(super) fn logged(game: &Game, layout: &Layout) -> draw::log::Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw::log::record(|| game.draw(&mut canvas, layout))
}

/// `rect` grown by `by` on every side.
pub(super) fn grown(rect: Rect, by: i32) -> Rect {
    Rect::new(rect.x - by, rect.y - by, rect.w + 2 * by, rect.h + 2 * by)
}

/// Whether two rects share a pixel.
pub(super) fn meet(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

// F1: the call clears LAUNCH and its focus ring.

#[test]
fn the_call_clears_launch_and_its_ring() {
    for layout in [landscape(), portrait()] {
        let first = Game::new(false, 1, 0);
        let mut nudged = early();
        press(&mut nudged, &layout, FINGER, center(layout.hangar.door));
        assert!(nudged.nudged());
        for (name, game) in [("first", first), ("nudged", nudged)] {
            assert_eq!(game.hub.focus, Focus::Launch);
            let log = logged(&game, &layout);
            let call = log
                .said
                .iter()
                .find(|s| s.text.starts_with("TAP "))
                .unwrap_or_else(|| panic!("{name}: a call"));
            let text = grown(call.rect, 1);
            let ring = grown(layout.hangar.launch, 4);
            assert!(
                !meet(text, ring),
                "{name} {:?}: {text:?} meets {ring:?}",
                layout.size
            );
            let canvas = Rect::new(0, 0, layout.size.0, layout.size.1);
            assert!(meet(canvas, text) && text.y + text.h <= canvas.h, "{name}");
        }
    }
}

// F3: a locked heat's LAUNCH is shut.

type Rgb = sandbox_ui::Rgb;

/// The pixels of `rect` on `game` drawn on `layout`.
fn pixels(game: &Game, layout: &Layout, rect: Rect) -> Vec<Rgb> {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, layout);
    (rect.y..rect.y + rect.h)
        .flat_map(|y| (rect.x..rect.x + rect.w).map(move |x| (x, y)))
        .filter_map(|(x, y)| canvas.get(x, y))
        .collect()
}

/// A pilot a few runs in, the chip turned to the locked HEAT 1.
pub(super) fn locked() -> Game {
    let mut game = early();
    key(&mut game, Key::Left);
    key(&mut game, Key::Left);
    assert!(game.hub.locked);
    game
}

#[test]
fn a_locked_heat_draws_launch_shut() {
    use sandbox_ui::pixel::palette as master;
    // The shut word reads as text, its edge as an object (WCAG).
    assert!(master::contrast(master::DIM, master::BLACK) >= 4.5);
    assert!(master::contrast(master::GREY, master::BLACK) >= 3.0);
    for layout in [landscape(), portrait()] {
        let wall = &layout.hangar;
        let open = early();
        let shut = locked();
        let plate = wall.launch;
        let inside = grown(plate, -3);
        let flame = Rect::new(wall.fighter.0 - 16, wall.fighter.1 + 16, 32, 9);
        let lit = |game: &Game, rect: Rect, colours: &[Rgb]| {
            pixels(game, &layout, rect)
                .iter()
                .filter(|c| colours.contains(c))
                .count()
        };
        // The flame is FIRE added as light: warm, bright pixels.
        let burning = |game: &Game| {
            pixels(game, &layout, flame)
                .iter()
                .filter(|&&(r, _, b)| r >= 160 && i32::from(r) > i32::from(b) + 60)
                .count()
        };
        // Open: a white word and a burning flame.
        assert!(lit(&open, inside, &[master::WHITE]) > 50);
        assert!(burning(&open) > 0);
        // Locked: a dim word, a grey edge, the flame out, no call.
        assert_eq!(lit(&shut, inside, &[master::WHITE]), 0, "{:?}", layout.size);
        assert!(lit(&shut, inside, &[master::DIM]) > 50);
        let edge = Rect::new(plate.x, plate.y + plate.h / 2, 1, 1);
        assert_eq!(pixels(&shut, &layout, edge), [master::GREY]);
        assert_eq!(burning(&shut), 0, "flame out");
        let log = logged(&shut, &layout);
        assert!(!log.said.iter().any(|s| s.text.starts_with("TAP ")));
        // A launch on it still nudges.
        let mut tried = locked();
        key(&mut tried, Key::Fire);
        assert_eq!(tried.phase, Phase::Ready);
        assert!(tried.nudged());
    }
}

// F4: big print where it fits (upright; sideways was already big).

/// The size `text` is drawn at on `game`, upright; panics if absent.
fn size_of(game: &Game, text: &str) -> (draw::Size, Rect) {
    let log = logged(game, &portrait());
    let line = log
        .said
        .iter()
        .find(|s| s.text == text)
        .unwrap_or_else(|| panic!("{text:?} not drawn"));
    (line.size, line.rect)
}

#[test]
fn upright_bay_values_and_panel_lines_are_scale_two() {
    use super::hub::{opened, veteran_pilot};
    use crate::game::hangar::Station;
    let layout = portrait();
    let two = draw::Size::Scale(2);
    let inside = |station: Station| {
        let r = layout.hangar.bays[station.index()];
        Rect::new(r.x + 2, r.y + 22, r.w - 4, r.h - 24)
    };
    // Lit bays: the value alone, big, inside the bay.
    let wall = early();
    for (text, station) in [("4", Station::Log), ("ON", Station::Setup)] {
        let (size, rect) = size_of(&wall, text);
        assert_eq!(size, two, "{text}");
        assert!(meet(rect, inside(station)) && grown(inside(station), 0).w >= rect.w);
    }
    let mut vet = veteran_pilot();
    vet.hub.skipped = true;
    let (size, rect) = size_of(&vet, "48210");
    assert_eq!(size, two);
    let daily = inside(Station::Daily);
    assert!(rect.x >= daily.x && rect.x + rect.w <= daily.x + daily.w);
    // A best past five digits is told in thousands; none is NONE.
    vet.daily.best = 123_456;
    size_of(&vet, "123K");
    vet.daily.best = 0;
    size_of(&vet, "NONE");
    // MEDALS: every second line big.
    let medals = opened(early(), Station::Medals);
    for line in ["NO MISS, NO BOMB", "EARNED", "YOU 41 OF 60"] {
        assert_eq!(size_of(&medals, line).0, two, "{line}");
    }
    // SETUP: the keys big, the long line split.
    let setup = opened(early(), Station::Setup);
    for line in [
        "ARROWS, WASD: MOVE",
        "B, K: BOMB",
        "P: PAUSE",
        "M: SOUND  N: MUSIC",
    ] {
        assert_eq!(size_of(&setup, line).0, two, "{line}");
    }
}

// D1 A: the later wall says how to launch; a tap in a light-up only
// skips it; a shut bay's tap leaves LAUNCH alone.

/// The call line on `game`, with its colour, if drawn.
fn call(game: &Game, layout: &Layout) -> Option<(String, Rgb)> {
    logged(game, layout)
        .said
        .into_iter()
        .find(|s| s.text.starts_with("TAP "))
        .map(|s| (s.text, s.color))
}

#[test]
fn the_later_wall_says_how_to_launch() {
    use sandbox_ui::pixel::palette as master;
    let later = "TAP LAUNCH OR SPACE".to_string();
    for layout in [landscape(), portrait()] {
        // Always there from the second visit, blinking white.
        let mut wall = early();
        let mut seen = Vec::new();
        for _ in 0..90 {
            seen.push(call(&wall, &layout));
            wall.step(NOTHING);
        }
        let on = seen.iter().filter(|c| c.is_some()).count();
        assert_eq!(on, 60, "on two thirds of the time");
        assert!(
            seen.iter()
                .flatten()
                .all(|c| *c == (later.clone(), master::WHITE))
        );
        // Gold after a stray tap.
        let mut nudged = early();
        press(&mut nudged, &layout, FINGER, center(layout.hangar.door));
        assert_eq!(call(&nudged, &layout), Some((later.clone(), GOLD)));
        // The first launch keeps its own call.
        let first = Game::new(false, 1, 0);
        assert_eq!(call(&first, &layout).unwrap().0, "TAP OR PRESS SPACE");
    }
}

/// Off the rail (round twelve, D2 A: a tap on the rail launches).
#[test]
fn a_tap_in_a_light_up_only_skips() {
    use super::hub::three_new;
    for layout in [landscape(), portrait()] {
        let wall = &layout.hangar;
        for pos in [center(wall.bays[0]), center(wall.door)] {
            let mut game = three_new();
            for _ in 0..LIGHT_DELAY + 5 {
                game.step(NOTHING);
            }
            assert!(game.lighting().is_some());
            game.take_sounds();
            press(&mut game, &layout, FINGER, pos);
            game.handle(Event::Release { id: FINGER }, &layout);
            assert!(game.lighting().is_none(), "skipped");
            assert_eq!(game.phase, Phase::Ready, "{pos:?}: no launch");
            assert!(game.hub.open.is_none(), "{pos:?}: no panel");
            assert!(!game.nudged(), "{pos:?}: no nudge");
        }
        // The next tap acts.
        let mut game = three_new();
        game.step(NOTHING);
        press(&mut game, &layout, FINGER, center(wall.door));
        game.handle(Event::Release { id: FINGER }, &layout);
        press(&mut game, &layout, FINGER, center(wall.band));
        assert_eq!(game.phase, Phase::Playing);
        // A key still skips and acts at once.
        let mut game = three_new();
        game.step(NOTHING);
        key(&mut game, Key::Fire);
        assert_eq!(game.phase, Phase::Playing);
    }
}

#[test]
fn a_shut_bay_tap_rattles_and_leaves_launch_alone() {
    use crate::game::hangar::Station;
    for layout in [landscape(), portrait()] {
        let mut game = early();
        game.take_sounds();
        let daily = layout.hangar.bays[Station::Daily.index()];
        press(&mut game, &layout, FINGER, center(daily));
        assert_eq!(game.hub.rattle.map(|r| r.0), Some(Station::Daily.index()));
        assert_eq!(game.take_sounds(), ["nudge"]);
        assert!(!game.nudged(), "LAUNCH stays white");
        let (_, colour) = call(&game, &layout).expect("the call");
        assert_ne!(colour, GOLD);
    }
}

// D2 A: each lap twist at its moment (`qa_lap_twists`: the wave twist
// reaches the pilot in seconds, the boss twist at the first WARNING
// some 40 s in, scarce shields with the lap's first free shield).

/// A run that has just won lap `lap - 1` and started lap `lap`.
fn lap_start(lap: u32) -> Game {
    let mut game = playing();
    game.field.stage = skyfire_core::RUN_STAGES * (lap - 2) + RUN_STAGES;
    game.field.node = Node::Boss;
    game.field.leg = Leg::Dock(1);
    game.step(NOTHING);
    game.step(NOTHING);
    for _ in 0..VICTORY_STEPS {
        game.field.ship.invulnerable = u32::MAX;
        super::pass(&mut game);
    }
    assert_eq!((game.field.lap(), game.field.zone_leg()), (lap, 1));
    assert_eq!(game.field.zone(), 2 * lap - 1);
    game
}

/// Whether `text` shows or waits on `game`.
fn asked(game: &Game, text: &str) -> bool {
    game.banner() == Some(text) || game.waiting().contains(&text)
}

#[test]
fn a_lap_names_its_first_twist_with_its_title() {
    let twists = [
        (2, Some("REVENGE FIRE")),
        (3, Some("ELITE TIDE")),
        (4, None),
        (5, None),
    ];
    for (lap, twist) in twists {
        let game = lap_start(lap);
        let title = game.sector_name();
        assert_eq!(game.banner(), Some(title.as_str()), "lap {lap}");
        let second = game.second_line(&title, None);
        match twist {
            Some(twist) => assert_eq!(second, Some(twist), "lap {lap}"),
            None => assert!(second.is_some_and(|s| !LAP_NEWS.contains(&s)), "lap {lap}"),
        }
        // No lap news waits in line behind it.
        for news in LAP_NEWS {
            assert!(!asked(&game, news), "lap {lap}: {news}");
        }
        // The lap's later sectors name their station again.
        let mut later = lap_start(lap);
        later.field.stage = 2;
        let name = later.sector_name();
        let second = later.second_line(&name, None);
        assert!(second.is_some_and(|s| !LAP_NEWS.contains(&s)), "lap {lap}");
    }
    // Lap 1's titles never carry one.
    let game = playing();
    let second = game.second_line(&game.sector_name(), None);
    assert!(second.is_some_and(|s| !LAP_NEWS.contains(&s)));
}

/// `game` stepped into its boss WARNING, the banner up.
fn into_warning(game: &mut Game) {
    game.field.leg = Leg::Waves;
    game.field.script.clear();
    game.field.clock = skyfire_core::STAGE_STEPS;
    game.step(NOTHING);
    assert!(matches!(game.field.leg, Leg::Warning(_)));
    for _ in 0..crate::game::banners::ALERT_AFTER + 1 {
        game.field.ship.invulnerable = u32::MAX;
        game.step(NOTHING);
    }
    assert_eq!(game.banner(), Some("WARNING"));
}

#[test]
fn the_boss_twist_rides_on_the_first_warning() {
    let twists = [
        (2, Some("BOSSES MK II")),
        (3, None),
        // Round fifteen drops the short fuse.
        (4, None),
        (5, None),
    ];
    for (lap, twist) in twists {
        let mut game = lap_start(lap);
        into_warning(&mut game);
        assert_eq!(game.second_line("WARNING", None), twist, "lap {lap}");
        let lines = game.plan("WARNING").map(|p| p.2);
        assert_eq!(
            lines,
            Some(if twist.is_some() { 2 } else { 1 }),
            "lap {lap}"
        );
        // The lap's next WARNING is the plain one.
        game.steps += 1_000;
        into_warning(&mut game);
        assert_eq!(game.second_line("WARNING", None), None, "lap {lap}");
    }
    // Lap 1: plain.
    let mut game = playing();
    into_warning(&mut game);
    assert_eq!(game.second_line("WARNING", None), None);
}

#[test]
fn the_warning_twist_is_drawn_steady_under_the_blinking_word() {
    let layout = portrait();
    let mut game = lap_start(2);
    into_warning(&mut game);
    // Its band open.
    for _ in 0..crate::game::banners::GROW {
        game.field.ship.invulnerable = u32::MAX;
        game.step(NOTHING);
    }
    let mut words = 0;
    let mut twist = 0;
    for _ in 0..20 {
        let log = logged(&game, &layout);
        // (A warden's warning says WARDEN, round sixteen.)
        let word = game.banner_text("WARNING");
        words += usize::from(log.said.iter().any(|s| s.text == word));
        twist += usize::from(log.said.iter().any(|s| s.text == "BOSSES MK II"));
        game.field.ship.invulnerable = u32::MAX;
        game.step(NOTHING);
    }
    assert!(words > 0 && words < 20, "WARNING blinks: {words}");
    assert_eq!(twist, 20, "its twist is steady");
}

#[test]
fn shields_scarce_shows_at_the_first_free_shield() {
    // Zone 7 (`SHIELD_ZONE`): lap 4 in the old count.
    let mut game = lap_start(4);
    for _ in 0..200 {
        game.field.ship.invulnerable = u32::MAX;
        game.step(NOTHING);
    }
    assert!(!asked(&game, "SHIELDS SCARCE"), "not before a shield");
    game.field.free_shields = 1;
    game.step(NOTHING);
    assert!(asked(&game, "SHIELDS SCARCE"), "with the lap's first");
    game.field.free_shields = 2;
    for _ in 0..600 {
        game.field.ship.invulnerable = u32::MAX;
        game.step(NOTHING);
    }
    let times = game
        .banners
        .log
        .iter()
        .filter(|s| s.text == "SHIELDS SCARCE")
        .count();
    assert_eq!(times, 1, "once a lap");
    // Lap 2 has no ration: never.
    let mut game = lap_start(2);
    game.field.free_shields = 1;
    game.step(NOTHING);
    assert!(!asked(&game, "SHIELDS SCARCE"));
}

// D3 A: a shut bay's condition, small on the shutter, big on a tap.

#[test]
fn a_shut_bay_tap_says_how_it_opens() {
    use super::hub::pilot;
    use crate::game::hangar::{self as rules, Light, Station};
    use sandbox_ui::pixel::palette as master;
    let two = draw::Size::Scale(2);
    for layout in [landscape(), portrait()] {
        let mut checked = 0;
        for base in [|| pilot(1, 1, 0), || pilot(2, 0, 0), early] {
            for station in Station::ALL {
                let game = base();
                let Light::Shut { why, .. } = rules::bay(&game.progress, station) else {
                    continue;
                };
                let mut game = base();
                let bay = layout.hangar.bays[station.index()];
                press(&mut game, &layout, FINGER, center(bay));
                game.handle(Event::Release { id: FINGER }, &layout);
                let head = format!("TO OPEN {}:", station.sign());
                let line = format!("{} {}", why[0], why[1]);
                assert!(line.len() <= 18, "{line}");
                let log = logged(&game, &layout);
                let find = |text: &str| log.said.iter().find(|s| s.text == text).cloned();
                let first = find(&head).unwrap_or_else(|| panic!("{head}"));
                let second = find(&line).unwrap_or_else(|| panic!("{line}"));
                assert_eq!((first.size, first.color), (two, GOLD));
                assert_eq!((second.size, second.color), (two, master::WHITE));
                assert!(second.rect.x >= 0 && second.rect.x + second.rect.w <= layout.size.0);
                // Gone after CAPTION_STEPS, or at the next tap.
                let mut later = base();
                press(&mut later, &layout, FINGER, center(bay));
                for _ in 0..CAPTION_STEPS {
                    later.step(NOTHING);
                }
                assert!(!logged(&later, &layout).said.iter().any(|s| s.text == head));
                press(&mut game, &layout, FINGER, center(layout.hangar.door));
                assert!(!logged(&game, &layout).said.iter().any(|s| s.text == head));
                checked += 1;
            }
        }
        assert!(checked >= 3, "{checked}");
    }
}

// D4 B: the rail falls away under the ship as a run starts.

/// Every pixel of `game` drawn on `layout`.
fn frame(game: &Game, layout: &Layout) -> Vec<Option<Rgb>> {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, layout);
    (0..layout.size.1)
        .flat_map(|y| (0..layout.size.0).map(move |x| (x, y)))
        .map(|(x, y)| canvas.get(x, y))
        .collect()
}

#[test]
fn the_rail_falls_away_as_a_run_starts() {
    for layout in [landscape(), portrait()] {
        let mut game = early();
        key(&mut game, Key::Fire);
        assert_eq!(game.phase, Phase::Playing, "the run starts at once");
        assert_eq!(game.launched, Some(game.steps));
        let field = layout.field_rect();
        let outside = |i: usize| {
            let (x, y) = (i as i32 % layout.size.0, i as i32 / layout.size.0);
            !contains(field, (x, y))
        };
        let mut moved = Vec::new();
        for age in 0..=draw::RAIL_STEPS {
            let with = frame(&game, &layout);
            let launched = game.launched.take();
            let without = frame(&game, &layout);
            game.launched = launched;
            let changed: Vec<usize> = (0..with.len()).filter(|&i| with[i] != without[i]).collect();
            assert!(
                changed.iter().all(|&i| !outside(i)),
                "age {age}: off the field"
            );
            if age < draw::RAIL_STEPS {
                assert!(!changed.is_empty(), "age {age}: the rail shows");
                moved.push(changed.iter().min().copied());
            } else {
                assert!(changed.is_empty(), "gone after {} steps", draw::RAIL_STEPS);
            }
            game.field.ship.invulnerable = u32::MAX;
            game.step(NOTHING);
        }
        // It falls: its top goes down the field.
        assert!(moved.windows(2).all(|w| w[0] <= w[1]), "{moved:?}");
        // Control from the first step: right moves the ship at once.
        let mut game = early();
        key(&mut game, Key::Fire);
        let x = game.field.ship.x;
        game.step(Held {
            right: true,
            ..NOTHING
        });
        assert!(game.field.ship.x > x);
    }
}
