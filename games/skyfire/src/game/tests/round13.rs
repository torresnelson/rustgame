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
    // ...a two-line one (a sector's title) needs its longer read.
    let title = playing().sector_name();
    let mut game = fresh_banner(&title);
    let read = watched(&mut game, GROW + READ_STEPS).unwrap();
    assert_eq!(read.lines, 2);
    assert!(read.unread());
    let mut game = fresh_banner(&title);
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

// D1 A: the second tap of a pair never acts on the screen the first
// opened.

/// `game` lost its last ship, its game over taking taps.
fn over_from(mut game: Game) -> Game {
    key(&mut game, Key::Start);
    game.field.leg = Leg::Boss;
    game.field.lives = 1;
    // (A help shield, round sixteen, would take the shot.)
    game.field.ship.shield = false;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    game.steps += RESTART_STEPS;
    game.take_sounds();
    game
}

/// A finger's tap: down and up at `pos`.
fn tap(game: &mut Game, layout: &Layout, pos: (i32, i32)) {
    press(game, layout, FINGER, pos);
    game.handle(Event::Release { id: FINGER }, layout);
}

/// A tap at `pos`, `gap` steps, a tap at `pos` again, a step.
fn tapped_twice(mut game: Game, layout: &Layout, pos: (i32, i32), gap: u64) -> Game {
    tap(&mut game, layout, pos);
    for _ in 0..gap {
        game.step(NOTHING);
    }
    game.take_sounds();
    tap(&mut game, layout, pos);
    game.step(NOTHING);
    game
}

/// A screen change made by a tap, for the echo tests: a name, a maker
/// of the game before, where the tap lands.
type Pair = (&'static str, Box<dyn Fn() -> Game>, (i32, i32));

/// The game over with something lit the hangar has not shown.
fn news() -> Game {
    let mut game = over_from(super::hub::early());
    game.progress.sector = 5;
    game.progress.normal = 5;
    assert!(game.new_inside());
    game
}

/// The game over with nothing new.
fn plain() -> Game {
    use crate::game::hangar as rules;
    let mut game = over_from(super::hub::early());
    rules::see(&mut game.progress, &rules::Part::LADDER);
    game
}

fn tap_pairs(layout: &Layout) -> Vec<Pair> {
    use super::hub::{early, opened, veteran_pilot};
    use crate::game::hangar::Station;
    let (hangar, again) = news().over_plates(layout).unwrap();
    let launch = layout.hangar.launch;
    let lay = layout.clone();
    let paused = move || {
        let mut game = playing();
        tap(&mut game, &lay, button(&lay, "pause"));
        game.steps += ECHO_STEPS;
        game
    };
    vec![
        ("hangar, news", Box::new(news), center(hangar)),
        ("hangar", Box::new(plain), center(hangar)),
        ("fly again", Box::new(plain), center(again)),
        (
            "launch",
            Box::new(early),
            (launch.x + launch.w - 30, launch.y + launch.h / 2),
        ),
        (
            "first launch",
            Box::new(|| Game::new(false, 1, 0)),
            center(again),
        ),
        (
            "back",
            Box::new(|| opened(early(), Station::Medals)),
            center(layout.hangar.panel.back),
        ),
        (
            "fly today",
            Box::new(|| opened(veteran_pilot(), Station::Daily)),
            center(layout.hangar.panel.action),
        ),
        ("pause", Box::new(playing), button(layout, "pause")),
        (
            "end run",
            Box::new(paused),
            center(Game::end_chip(layout.field_rect())),
        ),
    ]
}

#[test]
fn a_double_tap_never_acts_on_the_next_screen() {
    for layout in [landscape(), portrait()] {
        for gap in [2, 15, ECHO_STEPS - 2] {
            for (name, make, pos) in tap_pairs(&layout) {
                let mut once = make();
                tap(&mut once, &layout, pos);
                once.step(NOTHING);
                let bombs = once.field.bombs;
                let twice = tapped_twice(make(), &layout, pos, gap);
                let at = format!("{name}, gap {gap}, {:?}", layout.size);
                assert_eq!(twice.phase, once.phase, "{at}");
                assert_eq!(
                    twice.hub.open.map(|o| o.station),
                    once.hub.open.map(|o| o.station),
                    "{at}"
                );
                assert_eq!(twice.field.bombs, bombs, "{at}: no bomb");
                assert_eq!(twice.end_armed(), once.end_armed(), "{at}");
                assert!(twice.sounds.is_empty(), "{at}: {:?}", twice.sounds);
                if name == "hangar, news" {
                    assert!(twice.lighting().is_some(), "{at}: the light-up plays on");
                }
            }
        }
    }
}

#[test]
fn a_tap_after_the_echo_or_elsewhere_acts() {
    for layout in [landscape(), portrait()] {
        // After `ECHO_STEPS`, the same spot acts as it always has.
        for (name, make, pos) in tap_pairs(&layout) {
            let twice = tapped_twice(make(), &layout, pos, ECHO_STEPS);
            let at = format!("{name}, {:?}", layout.size);
            match name {
                "fly again" => assert_eq!(twice.field.bombs, START_BOMBS - 1, "{at}"),
                // Upright, DAILY's action no longer sits over BOMB since
                // round sixteen's DEPTH strip moved the buttons down: the
                // second tap bombs only where it lands on BOMB.
                "fly today" => {
                    let bomb = layout.buttons.iter().find(|b| b.action == "bomb");
                    let on_bomb = bomb.is_some_and(|b| full_hit(b.rect, pos));
                    let bombs = START_BOMBS - u32::from(on_bomb);
                    assert_eq!(twice.field.bombs, bombs, "{at}")
                }
                "pause" => assert_eq!(twice.phase, Phase::Playing, "{at}"),
                "end run" => assert_eq!(twice.phase, Phase::Over, "{at}"),
                _ => {}
            }
        }
        // Inside the window, a tap away from the first acts at once: a
        // bay after HANGAR opens.
        let (_, make, pos) = tap_pairs(&layout).swap_remove(1);
        let mut game = make();
        tap(&mut game, &layout, pos);
        game.step(NOTHING);
        let medals = layout.hangar.bays[0];
        tap(&mut game, &layout, center(medals));
        assert!(game.hub.open.is_some(), "{:?}", layout.size);
        // In play an echo still flies the ship: a drag starts.
        let (_, make, pos) = tap_pairs(&layout).swap_remove(2);
        let mut game = make();
        tap(&mut game, &layout, pos);
        game.step(NOTHING);
        press(&mut game, &layout, FINGER, pos);
        assert_eq!(game.drags.len(), 1, "{:?}", layout.size);
        assert_eq!(game.field.bombs, START_BOMBS);
        // Keys are never echoes: Fire on the wall right after HANGAR
        // launches.
        let (_, make, pos) = tap_pairs(&layout).swap_remove(1);
        let mut game = make();
        tap(&mut game, &layout, pos);
        key(&mut game, Key::Fire);
        assert_eq!(game.phase, Phase::Playing);
    }
}

// D2 B: an item's news on its gear first, then one line; what it does
// at the calm and in the pause; records wait for the calm.

/// The first passive item (kept in the item row, not the ACTIVE slot).
fn passive() -> Item {
    use skyfire_core::items::Slot;
    Item::ALL
        .into_iter()
        .find(|i| i.info().slot == Slot::Passive)
        .unwrap()
}

/// A game on leg `leg` that has just taken `item`, its news asked.
fn taken(leg: Leg, item: Item) -> Game {
    let mut game = playing();
    game.banners.clear();
    game.field.leg = leg;
    game.field.take_item(item);
    game.item_news(item);
    game
}

#[test]
fn an_item_in_a_fight_shows_its_name_on_one_line() {
    let item = passive();
    let name = item.info().name;
    let mut game = taken(Leg::Waves, item);
    game.steps += crate::game::banners::GROW;
    let live = game.banners.live.as_ref().expect("its plate");
    assert_eq!((live.message.text.as_str(), live.message.lines), (name, 1));
    assert_eq!(game.second_line(name, None), None);
    for layout in [landscape(), portrait()] {
        let log = super::round11::logged(&game, &layout);
        assert!(log.said.iter().any(|s| s.text == name));
        assert!(!log.said.iter().any(|s| s.text == item.info().flavour));
    }
    // Off a fight, both lines as before.
    let game = taken(Leg::Salvage, item);
    let live = game.banners.live.as_ref().unwrap();
    assert_eq!(live.message.lines, 2);
    assert_eq!(game.second_line(name, None), Some(item.info().flavour));
}

#[test]
fn an_item_held_at_the_calm_tells_what_it_does() {
    let item = passive();
    let name = item.info().name;
    let mut game = taken(Leg::Waves, item);
    // Still fighting: nothing more yet.
    game.banners.live = None;
    game.tell_owed_lines();
    assert!(game.banners.live.is_none());
    // At the calm, its plate again, with what it does.
    game.field.leg = Leg::Salvage;
    game.tell_owed_lines();
    let live = game.banners.live.as_ref().expect("told at the calm");
    assert_eq!((live.message.text.as_str(), live.message.lines), (name, 2));
    assert_eq!(game.second_line(name, None), Some(item.info().flavour));
    // Once only.
    game.banners.clear();
    game.tell_owed_lines();
    assert!(game.banners.live.is_none());
    // An item no longer held by the calm is not told.
    let mut game = taken(Leg::Waves, item);
    game.banners.clear();
    game.field.items.clear();
    game.field.leg = Leg::Salvage;
    game.tell_owed_lines();
    assert!(game.banners.live.is_none());
    // A service (used up as taken) owes no line.
    let service = Item::SERVICES[0];
    let mut game = taken(Leg::Waves, service);
    game.banners.clear();
    game.field.leg = Leg::Salvage;
    game.tell_owed_lines();
    assert!(game.banners.live.is_none());
}

#[test]
fn a_record_in_a_fight_waits_for_the_calm() {
    let mut game = playing();
    game.banners.clear();
    game.field.leg = Leg::Waves;
    game.show("NEW BEST");
    assert!(game.banners.live.is_none());
    assert_eq!(game.waiting(), ["NEW BEST"]);
    // An extra ship is not a record: it shows at once.
    game.show("EXTRA SHIP");
    assert_eq!(game.banner(), Some("EXTRA SHIP"));
    game.banners.clear();
    game.show("NEW BEST");
    game.field.leg = Leg::Salvage;
    let now = banner_now(&game.field, game.steps, (false, false));
    game.banners.step(&now);
    assert_eq!(game.banner(), Some("NEW BEST"));
}

/// Whether the rim of the item icon at `at` (its top left) is gold.
fn rimmed(canvas: &Canvas, (x, y): (i32, i32)) -> bool {
    use sandbox_ui::pixel::palette::GOLD as RIM;
    (x - 1..x + 13).all(|px| canvas.get(px, y - 1) == Some(RIM))
}

#[test]
fn the_item_taken_pulses_in_its_row() {
    let item = passive();
    for layout in [landscape(), portrait()] {
        let mut game = taken(Leg::Waves, item);
        game.banners.clear();
        let area = layout.field_rect();
        let at = match layout.cargo {
            Some(cargo) => (cargo.x + 8, cargo.y + 12),
            None => (area.x + 92, draw::item_strip_y(area)),
        };
        let start = game.steps;
        let mut on = Vec::new();
        for age in 0..ITEM_PULSE_STEPS + 30 {
            game.steps = start + age;
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            on.push(rimmed(&canvas, at));
        }
        let size = layout.size;
        assert!(on[0], "{size:?}: lit as taken");
        assert!(!on[ITEM_PULSE_BEAT as usize], "{size:?}: its beat");
        assert!(on[2 * ITEM_PULSE_BEAT as usize], "{size:?}");
        assert!(
            on[ITEM_PULSE_STEPS as usize..].iter().all(|&o| !o),
            "{size:?}"
        );
        // At most 3 flashes a second.
        let flashes = on.windows(2).filter(|w| !w[0] && w[1]).count() + 1;
        let seconds = on.len() as f32 / 60.0;
        assert!(flashes as f32 / seconds <= 3.0, "{flashes} in {seconds} s");
    }
}

#[test]
fn the_pause_list_tells_what_each_item_does() {
    for (layout, rows) in [(landscape(), 3), (portrait(), 2)] {
        assert_eq!(draw::build_rows(&layout), rows);
        let mut game = playing();
        let items: Vec<Item> = Item::ALL
            .into_iter()
            .filter(|i| !i.is_service() && i.info().slot != skyfire_core::items::Slot::Curse)
            .filter(|i| matches!(i.info().slot, skyfire_core::items::Slot::Passive))
            .take(5)
            .collect();
        for &item in &items {
            game.field.take_item(item);
        }
        key(&mut game, Key::Pause);
        let log = super::round11::logged(&game, &layout);
        let area = layout.field_rect();
        let list = Game::build_rect(area, rows);
        for &item in items.iter().rev().take(rows) {
            let info = item.info();
            let name = log.said.iter().find(|s| s.text == info.name).unwrap();
            let line = log.said.iter().find(|s| s.text == info.flavour);
            let line = line.unwrap_or_else(|| panic!("{} told", info.flavour));
            assert!(line.rect.y > name.rect.y, "under its name");
            let inside = |r: Rect| {
                r.x >= list.x && r.x + r.w <= list.x + list.w && r.y + r.h <= list.y + list.h
            };
            assert!(inside(line.rect), "{:?} in {list:?}", line.rect);
        }
        // The list still ends on the field.
        assert!(list.y + list.h <= area.y + area.h, "{:?}", layout.size);
    }
}

// F2 and D3 C: the hot core keyed, 4 x 4, and cold inside the
// point-blank zone.

/// One `kind` flier at rest at (120, 100) on lap `lap` (spite or not),
/// the ship `away` px below it, drawn at `steps`: the canvas and the
/// flier's centre on it.
fn core_frame(lap: u32, spite: bool, kind: Kind, away: f32, steps: u64) -> (Canvas, (i32, i32)) {
    let layout = landscape();
    let mut game = playing();
    game.banners.live = None;
    game.field.spawn(Wave::Column { x: 120.0, count: 1 }, None);
    game.field.step(NOTHING);
    game.field.set_zone(2 * lap - 1);
    let enemy = &mut game.field.enemies[0];
    enemy.spite = spite;
    enemy.kind = kind;
    enemy.x = 120.0;
    enemy.y = 100.0;
    game.field.ship.x = 120.0;
    game.field.ship.y = 100.0 + away;
    game.field.ship.invulnerable = 0;
    game.steps = steps;
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    (canvas, layout.to_canvas((120.0, 100.0)))
}

/// The core's colours: its middle (one colour, or `None`) and whether
/// the 1 px keyline round it is all BLACK.
fn core_colours(canvas: &Canvas, (cx, cy): (i32, i32)) -> (Option<sandbox_ui::Rgb>, bool) {
    use sandbox_ui::pixel::palette::BLACK;
    let half = draw::SPITE_CORE / 2;
    let inner =
        |x: i32, y: i32| (cx - half..cx + half).contains(&x) && (cy - half..cy + half).contains(&y);
    let first = canvas.get(cx - half, cy - half);
    let core =
        (cx - half..cx + half).all(|x| (cy - half..cy + half).all(|y| canvas.get(x, y) == first));
    let ring = (cx - half - 1..=cx + half).all(|x| {
        (cy - half - 1..=cy + half).all(|y| inner(x, y) || canvas.get(x, y) == Some(BLACK))
    });
    (if core { first } else { None }, ring)
}

#[test]
fn the_hot_core_reads_on_both_beats() {
    use sandbox_ui::pixel::palette::{BLACK, GOLD, SCARLET, contrast};
    assert_eq!(draw::SPITE_CORE, 4);
    // Each flier's beat starts at its x (120): gold at step 8, scarlet
    // at 16.
    let fliers = [
        Kind::Dart,
        Kind::Sweeper,
        Kind::Gunship,
        Kind::Layer,
        Kind::Hunter,
    ];
    for kind in fliers {
        let (w, h) = kind.size();
        // The keyed core fits inside the flier.
        let footprint = (draw::SPITE_CORE + 2) as f32;
        assert!(w >= footprint && h >= footprint, "{kind:?}");
        for (lap, spite) in [(1, true), (2, false)] {
            for (steps, hot) in [(8, GOLD), (16, SCARLET)] {
                let (canvas, at) = core_frame(lap, spite, kind, 120.0, steps);
                let (core, keyed) = core_colours(&canvas, at);
                assert_eq!(core, Some(hot), "{kind:?} lap {lap} step {steps}");
                assert!(keyed, "{kind:?} lap {lap}: its keyline");
                assert!(contrast(hot, BLACK) >= 3.0);
            }
        }
        // Lap 1 without spite: no core.
        let (canvas, at) = core_frame(1, false, kind, 120.0, 8);
        assert!(!core_colours(&canvas, at).1, "{kind:?}");
    }
}

#[test]
fn the_core_goes_cold_inside_the_point_blank_zone() {
    use sandbox_ui::pixel::palette::SILVER;
    for lap in [1, 2, 4] {
        let spite = lap == 1;
        // Dark from `DEFUSE_MARGIN` inside the revenge distance, as
        // `Field::fires_back_now` rules.
        let zone = skyfire_core::revenge_distance(2 * lap - 1) - skyfire_core::DEFUSE_MARGIN;
        // Outside: hot. Inside: silver on both beats, still keyed.
        let (canvas, at) = core_frame(lap, spite, Kind::Dart, zone + 4.0, 8);
        let (core, keyed) = core_colours(&canvas, at);
        assert!(keyed && core.is_some() && core != Some(SILVER), "lap {lap}");
        for steps in [8, 16] {
            let (canvas, at) = core_frame(lap, spite, Kind::Dart, zone - 4.0, steps);
            assert_eq!(core_colours(&canvas, at), (Some(SILVER), true), "lap {lap}");
        }
    }
}

// Decision 2 C (`plans/claude/skyfire-round13.md`, 3.2): the graduation
// as a promotion, the first bare launch, the bare best on the game over.

/// A new pilot (no NORMAL run past sector 1) on the hangar.
fn rookie() -> Game {
    let mut game = Game::new(false, 1, 0);
    game.progress.runs = 1;
    game.progress.normal = 1;
    game.progress.rules = RULES;
    // Round sixteen: its last level of help, so one run reaching leg D
    // (`LAUNCH_SHIELD_SECTOR`) earns the wings.
    game.progress.help = 1;
    game
}

/// Fly the run under way on to sector `stage` with `score`, then end it
/// (END RUN), its game over taking taps.
pub(super) fn end_at(game: &mut Game, stage: u32, score: u64) {
    game.field.score = score;
    while game.field.stage < stage {
        game.field.leg = Leg::Clear(1);
        game.stop = 0;
        game.step(NOTHING);
    }
    key(game, Key::Pause);
    key(game, Key::End);
    key(game, Key::End);
    assert_eq!(game.phase, Phase::Over);
    game.steps += RESTART_STEPS;
}

/// Page 0 of the game over, its texts.
fn page0(game: &Game) -> Vec<String> {
    game.summary_page(0).into_iter().map(|l| l.0).collect()
}

#[test]
fn the_first_bare_launch_says_rookie_shield_off() {
    for layout in [landscape(), portrait()] {
        let says = |game: &Game, text: &str| {
            let log = super::round11::logged(game, &layout);
            log.said.iter().any(|s| s.text == text)
        };
        // A rookie: shield on, not off.
        let mut game = rookie();
        assert!(!says(&game, ROOKIE_OFF_LINE));
        // The graduating run, then the hangar: OFF, over any goal.
        key(&mut game, Key::Start);
        end_at(&mut game, LAUNCH_SHIELD_SECTOR, 9_000);
        key(&mut game, Key::Hangar);
        assert_eq!(game.phase, Phase::Ready);
        game.hub.skipped = true;
        assert!(game.first_bare_launch());
        assert!(says(&game, ROOKIE_OFF_LINE), "{:?}", layout.size);
        assert!(!says(&game, ROOKIE_LINE));
        // CADET picked: not this mode's news.
        key(&mut game, Key::Left);
        assert!(!says(&game, ROOKIE_OFF_LINE));
        key(&mut game, Key::Right);
        // Once the bare run has started, never again.
        key(&mut game, Key::Start);
        end_at(&mut game, 1, 100);
        key(&mut game, Key::Hangar);
        game.hub.skipped = true;
        assert!(!says(&game, ROOKIE_OFF_LINE));
        // A veteran never sees it.
        assert!(!says(&super::hub::early(), ROOKIE_OFF_LINE));
    }
}

#[test]
fn the_graduation_is_a_promotion() {
    use sandbox_ui::widgets::GREEN;
    // Its goal names what it earns.
    let game = rookie();
    let goal = game.pinned_goal().unwrap();
    // It follows the help level: a run to sector 4 per level left.
    let leg = skyfire_core::HELP_TAPER_LEG;
    assert_eq!(goal[0], "WINGS IN 1 RUN");
    assert_eq!(goal[1], format!("REACH SECTOR {leg}"));
    let mut fresh = rookie();
    fresh.progress.help = skyfire_core::HELP_MAX;
    let goal = fresh.pinned_goal().unwrap();
    assert_eq!(goal[0], format!("WINGS IN {} RUNS", skyfire_core::HELP_MAX));
    assert_eq!(goal[1], format!("EACH TO SECTOR {leg}"));
    // A pilot weaned off help has no wings left to chase, whatever
    // sector it has reached.
    let mut weaned = rookie();
    weaned.progress.help = 0;
    assert!(!weaned.pinned_goal().unwrap()[0].starts_with("WINGS"));
    // The run that earns it: a green headline in place of the best
    // pair, the tip says what changes, the medal chime.
    let mut game = rookie();
    game.best = 50_000;
    game.old_best = 50_000;
    key(&mut game, Key::Start);
    game.take_sounds();
    end_at(&mut game, LAUNCH_SHIELD_SECTOR, 9_000);
    assert!(game.rookie_days_over());
    let page = game.summary_page(0);
    assert_eq!(page[0], (WINGS_LINE.to_string(), GREEN));
    assert_eq!(page[1].0, "BEST 50000");
    assert!(!page0(&game).iter().any(|l| l.starts_with("MISSED")));
    assert_eq!(game.summary_tip(), ROOKIE_DONE_TIP);
    assert!(game.take_sounds().contains(&"medal"));
    // A new best on that run says so on the second line.
    let mut game = rookie();
    key(&mut game, Key::Start);
    end_at(&mut game, LAUNCH_SHIELD_SECTOR, 9_000);
    assert_eq!(page0(&game)[..2], [WINGS_LINE, "NEW BEST!"]);
    for text in [WINGS_LINE, ROOKIE_DONE_TIP, ROOKIE_OFF_LINE] {
        assert!(text.len() <= draw::SUMMARY_CHARS, "{text}");
    }
}

/// A veteran with NORMAL best 5000 and bare best `bare`, flying a run to
/// `score`: its game over.
fn bare_over(bare: Option<u64>, score: u64) -> Game {
    let mut game = veteran(Game::new(false, 1, 5_000));
    game.progress.bare = bare;
    key(&mut game, Key::Start);
    end_at(&mut game, 1, score);
    game
}

#[test]
fn the_game_over_judges_against_the_yardstick() {
    use sandbox_ui::widgets::{GOLD, GREEN};
    // The first bare run sets the bare best.
    let game = bare_over(None, 700);
    assert_eq!(game.yardstick().mark, Mark::BareSet);
    assert_eq!(game.summary_page(0)[0], (BARE_SET_LINE.to_string(), GREEN));
    assert_eq!(page0(&game)[1], "BEST 5000");
    // Under the bare best: missed by, against it.
    let game = bare_over(Some(1_000), 700);
    assert_eq!(game.yardstick().mark, Mark::Bare);
    let page = game.summary_page(0);
    assert_eq!(page[0].0, "BARE BEST 1000");
    assert_eq!(page[1], ("MISSED BY 300".to_string(), GOLD));
    // Over it: a new bare best, no best jingle.
    let mut game = bare_over(Some(1_000), 1_800);
    let page = game.summary_page(0);
    assert_eq!(page[0], (NEW_BARE_LINE.to_string(), GREEN));
    assert_eq!(page[1], ("BEATEN BY 800".to_string(), GREEN));
    assert!(!game.take_jingles().contains(&JINGLE_BEST));
    // A new NORMAL best is the best, as ever.
    let game = bare_over(Some(1_000), 6_000);
    assert_eq!(page0(&game)[..2], ["NEW BEST!", "BEATEN BY 1000"]);
    // The bare best caught up with the best: today's lines.
    let game = bare_over(Some(5_000), 700);
    assert_eq!(page0(&game)[..2], ["BEST 5000", "MISSED BY 4300"]);
    for text in [BARE_SET_LINE, NEW_BARE_LINE, "BARE BEST 9999999"] {
        assert!(text.len() <= draw::SUMMARY_CHARS, "{text}");
    }
}

#[test]
fn the_pinned_goal_beats_the_bare_best_while_it_trails() {
    let mut game = super::hub::early();
    // Every earlier goal met: the last one.
    game.progress.medals = 0xFF;
    game.progress.sector = 16;
    game.progress.normal = 16;
    game.progress.heat = skyfire_core::HEAT_LEVELS;
    game.progress.runs = 60;
    game.progress.bare = Some(game.best);
    assert_eq!(game.pinned_goal().unwrap()[0], "BEAT YOUR BEST");
    game.progress.bare = Some(game.best - 1);
    assert_eq!(game.pinned_goal().unwrap()[0], BARE_GOAL);
    for layout in [landscape(), portrait()] {
        let log = super::round11::logged(&game, &layout);
        let line = log.said.iter().find(|s| s.text == BARE_GOAL).unwrap();
        assert!(line.rect.x >= 0 && line.rect.x + line.rect.w <= layout.size.0);
    }
}

#[test]
fn an_item_into_the_active_slot_pulses_there_too() {
    use skyfire_core::items::Slot;
    let item = Item::ALL
        .into_iter()
        .find(|i| matches!(i.info().slot, Slot::Active { .. }))
        .unwrap();
    for layout in [landscape(), portrait()] {
        let mut game = taken(Leg::Waves, item);
        game.banners.clear();
        game.field.charge = 0;
        let button = layout
            .buttons
            .iter()
            .find(|b| b.action == "active")
            .unwrap();
        let gold = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            let r = button.rect;
            (r.x + 4..r.x + r.w - 4)
                .flat_map(|x| (r.y + 4..r.y + r.h - 4).map(move |y| (x, y)))
                .filter(|&(x, y)| canvas.get(x, y) == Some(sandbox_ui::pixel::palette::GOLD))
                .count()
        };
        let lit = gold(&game);
        game.steps += ITEM_PULSE_STEPS;
        let after = gold(&game);
        // The rim: 14 + 14 + 12 + 12 px of gold more than the pips.
        assert_eq!(lit, after + 52, "{:?}", layout.size);
    }
}

/// Round thirteen's screens for `screenshots`: the pause list with what
/// each item does, lap 2's cores with the ship close to the vee (silver
/// near, hot far), an item's pulse, and the graduation: the wings goal,
/// the game over that earns them, `ROOKIE SHIELD OFF` on the hangar and
/// the bare best's three game overs.
pub(super) fn round13_shots(shot: &dyn Fn(&Game, &str)) {
    let mut paused = playing();
    for item in Item::ALL.into_iter().take(5) {
        paused.field.take_item(item);
    }
    key(&mut paused, Key::Pause);
    shot(&paused, "pause-cargo-lines");
    let mut near = super::over_hull(1);
    near.field.set_zone(3);
    near.banners.live = None;
    near.field.bullets.clear();
    near.flown = true;
    let left = near
        .field
        .enemies
        .iter()
        .map(|e| (e.x, e.y))
        .fold((f32::MAX, 0.0), |a, b| if b.0 < a.0 { b } else { a });
    near.field.ship.x = left.0 + 10.0;
    near.field.ship.y = left.1 + 40.0;
    near.field.ship.invulnerable = 0;
    near.steps = 1_000;
    shot(&near, "lap2-cores-near");
    let mut pulse = taken(Leg::Waves, passive());
    pulse.steps += crate::game::banners::GROW + 2;
    shot(&pulse, "item-pulse");
    let mut rookie = rookie();
    rookie.hub.skipped = true;
    shot(&rookie, "hangar-wings-goal");
    key(&mut rookie, Key::Start);
    end_at(&mut rookie, LAUNCH_SHIELD_SECTOR, 9_000);
    shot(&rookie, "over-wings-earned");
    key(&mut rookie, Key::Hangar);
    rookie.hub.skipped = true;
    shot(&rookie, "hangar-rookie-off");
    shot(&bare_over(None, 700), "over-bare-set");
    shot(&bare_over(Some(1_000), 700), "over-bare-missed");
    shot(&bare_over(Some(1_000), 1_800), "over-new-bare-best");
}

#[test]
fn round13_screens_draw_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        round13_shots(&|game: &Game, _: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
        });
    }
}
