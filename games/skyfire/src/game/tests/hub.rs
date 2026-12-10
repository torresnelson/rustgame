//! The hangar hub (`plans/claude/skyfire-hangar.md`,
//! `plans/claude/ui/skyfire-hangar.md`): the save's new fields, the
//! unlock ladder and goals, DAILY, the wall's layout, taps and keys,
//! the light-up, the panels and the game over plates.

use super::*;

use crate::game::hangar::{self as rules, Station};

/// A pilot back in the hangar after `runs` runs, the furthest (all at
/// NORMAL) to `sector`, the hangar having shown `seen`; the light-up
/// played out.
pub(super) fn pilot(runs: u32, sector: u32, seen: u32) -> Game {
    let mut game = Game::new(false, 1, 0);
    game.progress.runs = runs;
    game.progress.sector = sector;
    game.progress.normal = sector;
    game.progress.seen = Some(seen);
    game.progress.rules = RULES;
    if sector >= progress::VETERAN_SECTOR {
        // A graduate's bare best is its best (see `veteran`), and it
        // flies with no help, as its save would load.
        game.progress.bare = Some(u64::MAX);
        game.progress.help = 0;
    }
    game.enter_hangar();
    game.hub.skipped = true;
    game.take_sounds();
    game
}

/// The mock-up's "a few runs in": MEDALS, LOG lit; ARMORY and CHART
/// new; DAILY shut at 3 of 4; a medal pinned; a NORMAL best.
pub(super) fn early() -> Game {
    let seen = [Station::Medals, Station::Log, Station::Armory]
        .iter()
        .fold(0, |m, &s| m | rules::Part::Station(s).bit());
    let mut game = pilot(4, 3, seen);
    game.progress.medals = 0b0010_0001;
    game.progress.near = 2;
    game.progress.mark = 41;
    game.best = 12_300;
    game.best_splits = vec![900, 2_300, 4_000, 6_600, 9_500, 12_300];
    game
}

/// A veteran: every bay lit (DAILY new), three heats, twelve wins,
/// every medal, HEAT 3 picked.
pub(super) fn veteran_pilot() -> Game {
    let mut game = pilot(212, 16, 0);
    game.progress.heat = 3;
    game.progress.wins = 12;
    game.progress.medals = 0xFF;
    let lit = rules::lit_mask(&game.progress);
    game.progress.seen = Some(lit & !rules::Part::Station(Station::Daily).bit());
    game.pick_heat(3);
    game.best = 91_400;
    game.daily = rules::Daily {
        day: game.today(),
        best: 48_210,
        tries: 3,
    };
    game
}

/// A few runs in, the shut DAILY bay just asked (by key): its caption.
fn shut_tapped() -> Game {
    let mut game = early();
    game.hub.focus = Focus::Bay(Station::Daily.index());
    key(&mut game, Key::Fire);
    assert!(game.caption().is_some());
    game
}

/// A few runs in, the shut DAILY bay clicked with the mouse and its
/// caption gone: the focus still on LAUNCH (round twelve, D1 A).
fn clicked_bay() -> Game {
    let mut game = early();
    let layout = portrait();
    let daily = center(layout.hangar.bays[Station::Daily.index()]);
    let mouse = PointerId::MouseLeft;
    game.handle(
        Event::Press {
            id: mouse,
            pos: daily,
        },
        &layout,
    );
    game.handle(Event::Release { id: mouse }, &layout);
    for _ in 0..CAPTION_STEPS {
        game.step(NOTHING);
    }
    assert_eq!(game.hub.focus, Focus::Launch);
    game
}

/// Open bay `station` on `game`.
pub(super) fn opened(mut game: Game, station: Station) -> Game {
    game.hub.focus = Focus::Bay(station.index());
    key(&mut game, Key::Fire);
    assert!(game.hub.open.is_some(), "{station:?} opens");
    game
}

/// The hangar's screens for `screenshots`.
pub(super) fn hangar_shots(shot: &dyn Fn(&Game, &str)) {
    let mut first = Game::new(false, 1, 0);
    first.fullscreen = true;
    shot(&first, "hangar-first");
    let mut wall = early();
    wall.fullscreen = true;
    shot(&wall, "hangar-early");
    shot(&veteran_pilot(), "hangar-full");
    let mut nudged = early();
    nudged.hub.focus = Focus::Bay(2);
    press(&mut nudged, &portrait(), FINGER, (128, 100));
    shot(&nudged, "hangar-focus-nudged");
    let mut locked = early();
    key(&mut locked, Key::Left);
    key(&mut locked, Key::Left);
    shot(&locked, "hangar-locked-heat");
    shot(&shut_tapped(), "hangar-shut-tapped");
    shot(&clicked_bay(), "hangar-clicked-bay");
    // Round eleven, D4 B: the rail falling away as the run starts.
    for age in [0u64, 6, 12] {
        let mut launch = early();
        key(&mut launch, Key::Fire);
        for _ in 0..age {
            launch.field.ship.invulnerable = u32::MAX;
            launch.step(NOTHING);
        }
        shot(&launch, &format!("launch-rail-{age:02}"));
    }
    // CHART lighting up after a run that reached sector 2.
    for age in [0, 10, 15, 19, 26] {
        let seen = [Station::Medals, Station::Armory, Station::Log]
            .iter()
            .fold(0, |m, &s| m | rules::Part::Station(s).bit());
        let mut lighting = Game::new(false, 1, 0);
        lighting.progress.runs = 3;
        lighting.progress.rules = RULES;
        lighting.progress.sector = 2;
        lighting.progress.normal = 2;
        lighting.progress.seen = Some(seen);
        lighting.enter_hangar();
        for _ in 0..LIGHT_DELAY + age {
            lighting.step(NOTHING);
        }
        shot(&lighting, &format!("hangar-light-{age:02}"));
    }
    for station in Station::ALL {
        let base = match station {
            Station::Daily => veteran_pilot(),
            _ => early(),
        };
        let name = station.sign().to_lowercase();
        shot(&opened(base, station), &format!("panel-{name}"));
    }
    let mut splits = opened(early(), Station::Log);
    key(&mut splits, Key::Fire);
    shot(&splits, "panel-log-splits");
    let mut chain = opened(early(), Station::Armory);
    key(&mut chain, Key::Right);
    shot(&chain, "panel-armory-chain");
    shot(
        &opened(pilot(2, 2, 0), Station::Armory),
        "panel-armory-locked",
    );
    shot(
        &opened(veteran_pilot(), Station::Medals),
        "panel-medals-full",
    );
    let mut over = over_from(early());
    shot(&over, "over-hangar");
    over.progress.sector = 4;
    over.progress.normal = 4;
    shot(&over, "over-hangar-new");
}

/// The hangar's screens for the text checks (`text::screens`): the
/// wall a few runs in, a veteran's, a locked heat, every panel (two
/// states of some) and the game over with NEW INSIDE.
pub(super) fn hangar_screens() -> Vec<(String, Game)> {
    let mut all = Vec::new();
    let mut first = Game::new(false, 1, 0);
    first.fullscreen = true;
    all.push(("hangar-first".to_string(), first));
    let mut wall = early();
    wall.fullscreen = true;
    all.push(("hangar-early".to_string(), wall));
    all.push(("hangar-full".to_string(), veteran_pilot()));
    let mut locked = early();
    key(&mut locked, Key::Left);
    key(&mut locked, Key::Left);
    all.push(("hangar-locked".to_string(), locked));
    all.push(("hangar-shut-tapped".to_string(), shut_tapped()));
    all.push(("hangar-clicked-bay".to_string(), clicked_bay()));
    for station in Station::ALL {
        let name = station.sign().to_lowercase();
        if station != Station::Daily {
            all.push((format!("panel-{name}"), opened(early(), station)));
        }
        all.push((
            format!("panel-{name}-full"),
            opened(veteran_pilot(), station),
        ));
    }
    let mut splits = opened(veteran_pilot(), Station::Log);
    key(&mut splits, Key::Fire);
    all.push(("panel-log-splits".to_string(), splits));
    let mut chain = opened(early(), Station::Armory);
    key(&mut chain, Key::Right);
    all.push(("panel-armory-chain".to_string(), chain));
    let mut setup = early();
    setup.fullscreen = true;
    all.push((
        "panel-setup-full-screen".to_string(),
        opened(setup, Station::Setup),
    ));
    all.push((
        "panel-armory-locked".to_string(),
        opened(pilot(2, 2, 0), Station::Armory),
    ));
    let mut over = over_from(early());
    over.progress.sector = 4;
    over.progress.normal = 4;
    all.push(("over-hangar-new".to_string(), over));
    all
}

/// A run flown from `game` and lost, its game over taking taps.
fn over_from(mut game: Game) -> Game {
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game.field.leg = Leg::Boss;
    game.field.lives = 1;
    // (A help shield, round sixteen, would take the shot.)
    game.field.ship.shield = false;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    game.steps += RESTART_STEPS;
    game
}

// The save (design: rules touched).

#[test]
fn a_save_keeps_what_the_hangar_has_shown_and_the_nearest_medal() {
    let progress = Progress {
        runs: 4,
        seen: Some(0b1011),
        near: 2,
        mark: 41,
        ..Progress::default()
    };
    let text = progress.to_text();
    assert!(text.ends_with(";seen=11;near=2;mark=41"), "{text}");
    assert_eq!(Progress::parse(&text), progress);
    // A save from before the hangar has no `seen`: it reads `None`, so
    // the hangar can tell a veteran from a pilot who has seen nothing.
    let old = Progress::parse("runs=12;wins=1;sector=9;heat=1;medals=37");
    assert_eq!((old.seen, old.near, old.mark), (None, 0, 0));
    assert_eq!(Progress::parse("seen=0").seen, Some(0));
    assert_eq!(Progress::parse("seen=x").seen, None);
}

#[test]
fn an_old_save_loads_unchanged_with_its_earned_bays_seen() {
    let text = "runs=12;wins=1;sector=9;heat=1;medals=37;pick=1;cadet=0;normal=9;rules=8";
    let mut game = Game::new(false, 1, 0);
    game.load(|key| (key == PROGRESS_KEY).then(|| text.to_string()));
    let old = Progress::parse(text);
    // Every field as it was; only `seen` and `lit` are filled in, and
    // `bare` (round thirteen: a veteran's bare best is its best, 0 here).
    assert_eq!(game.progress.lit, game.progress.seen);
    assert_eq!(game.progress.bare, Some(0));
    assert_eq!(
        Progress {
            seen: None,
            lit: None,
            bare: None,
            ..game.progress
        },
        old
    );
    assert!(crate::game::hangar::unseen(&game.progress).is_empty());
    // A new pilot's save starts with nothing seen.
    let mut new = Game::new(false, 1, 0);
    new.load(|_| None);
    assert_eq!(new.progress.seen, Some(0));
}

#[test]
fn a_game_over_keeps_the_medal_the_run_came_nearest_to() {
    let mut game = playing();
    game.field.chain.best = 41;
    game.progress.medals = medal("CHAIN 25");
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    let index = MEDALS.iter().position(|m| m.name == "CHAIN 60").unwrap();
    assert_eq!(
        (game.progress.near, game.progress.mark),
        (index as u32 + 1, 41)
    );
    // Every medal earned: none to pin.
    let mut game = playing();
    game.progress.medals = (1 << MEDALS.len()) - 1;
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!((game.progress.near, game.progress.mark), (0, 0));
}

// The wall's layout (spec sections 3, 4, 11).

/// The phone views each layout is seen in (CSS px), and the CSS px per
/// canvas px there (the web shell's fit: the smaller ratio).
fn views(layout: &Layout) -> Vec<((i32, i32), f64)> {
    let (w, h) = (layout.size.0 as f64, layout.size.1 as f64);
    let views: &[(i32, i32)] = if layout.hangar.portrait {
        &[(390, 844)]
    } else {
        &[(844, 390), (844, 340)]
    };
    views
        .iter()
        .map(|&(vw, vh)| ((vw, vh), (vw as f64 / w).min(vh as f64 / h)))
        .collect()
}

/// Every target on the hangar, its panels and the game over plates.
fn targets(layout: &Layout) -> Vec<(String, Rect)> {
    let wall = &layout.hangar;
    let mut all: Vec<(String, Rect)> = wall
        .bays
        .iter()
        .enumerate()
        .map(|(i, &r)| (Station::ALL[i].sign().to_string(), r))
        .collect();
    all.push(("chip".to_string(), chip_target(wall.chip)));
    all.push(("rail".to_string(), wall.band));
    all.push(("launch".to_string(), wall.launch));
    all.push(("sound".to_string(), wall.sound));
    all.push(("full".to_string(), wall.full));
    all.push(("back".to_string(), wall.panel.back));
    all.push(("action".to_string(), wall.panel.action));
    for i in 0..6 {
        all.push((format!("log row {i}"), Game::log_row_rect(layout, i)));
    }
    for i in 0..5 {
        all.push((format!("setup row {i}"), Game::setup_row_rect(layout, i, 5)));
    }
    let over = over_from(early());
    let (hangar, again) = over.over_plates(layout).expect("plates");
    all.push(("HANGAR".to_string(), hangar));
    all.push(("FLY AGAIN".to_string(), again));
    all
}

#[test]
fn hangar_rects_fit_and_do_not_overlap() {
    for layout in [landscape(), portrait()] {
        let wall = &layout.hangar;
        let canvas = Rect::new(0, 0, layout.size.0, layout.size.1);
        for (name, rect) in targets(&layout) {
            assert!(inside_rect(canvas, rect), "{name} {rect:?}");
        }
        // The wall's targets, pairwise at least 6 px apart.
        let mut wall_targets: Vec<Rect> = wall.bays.to_vec();
        wall_targets.extend([chip_target(wall.chip), wall.band, wall.sound, wall.full]);
        for (i, a) in wall_targets.iter().enumerate() {
            for b in &wall_targets[i + 1..] {
                let grown = Rect::new(a.x - 6, a.y - 6, a.w + 12, a.h + 12);
                assert!(!overlaps(grown, *b), "{a:?} {b:?}");
            }
        }
        // The LAUNCH plate lies on the rail; the board where the bays go.
        assert!(inside_rect(wall.band, wall.launch));
        for bay in wall.bays {
            assert!(inside_rect(wall.board, bay), "{bay:?}");
        }
        // Panel rows sit in the content, clear of BACK and the action.
        let panel = &wall.panel;
        for i in 0..6 {
            let row = Game::log_row_rect(&layout, i);
            assert!(inside_rect(panel.content, row), "log {i} {row:?}");
        }
        for i in 0..5 {
            let row = Game::setup_row_rect(&layout, i, 5);
            assert!(inside_rect(panel.content, row), "setup {i} {row:?}");
        }
        assert!(!overlaps(panel.content, panel.back));
    }
}

#[test]
fn hangar_targets_are_44_css_px() {
    for layout in [landscape(), portrait()] {
        for (view, factor) in views(&layout) {
            for (name, rect) in targets(&layout) {
                let short = rect.w.min(rect.h) as f64 * factor;
                assert!(short >= 44.0, "{name} at {view:?}: {short:.1} CSS px");
            }
        }
    }
}

#[test]
fn hangar_colours_meet_contrast() {
    use sandbox_ui::pixel::palette::{
        BLACK, BLUE, DIM, DUSK, GREEN, GUNMETAL, NAVY, NIGHT, SILVER, SKY, SPACE, WHITE, contrast,
    };
    let text = 4.5;
    let object = 3.0;
    for (pair, a, b, need) in [
        ("lit sign", WHITE, NAVY, text),
        ("focused sign", WHITE, BLUE, text),
        ("shut sign", DIM, BLACK, text),
        ("shut condition", SILVER, BLACK, text),
        ("progress pips", SKY, BLACK, object),
        ("empty pip rim", DIM, BLACK, object),
        ("NEW", BLACK, GOLD, text),
        ("NEW tag on the wall", GOLD, DUSK, object),
        ("goal", GOLD, BLACK, text),
        ("goal second line", WHITE, BLACK, text),
        ("BEST outlined", SILVER, BLACK, text),
        ("focus ring", WHITE, SPACE, object),
        ("bay rim", GUNMETAL, DUSK, object),
        ("earned", GREEN, BLACK, text),
        ("status", SKY, BLACK, text),
        ("shutter slats", DUSK, NIGHT, 1.0),
    ] {
        let read = contrast(a, b);
        assert!(read >= need, "{pair}: {read:.2} under {need}");
    }
    // The hi-bit signs: their words read 4.5:1 on every colour of
    // their bodies (WHITE lit, DIM shut), their rims stand off black.
    use crate::palette::scene_ramps::{SIGN_FOCUS, SIGN_LIT, SIGN_SHUT};
    for (sign, words) in [(SIGN_LIT, WHITE), (SIGN_FOCUS, WHITE), (SIGN_SHUT, DIM)] {
        for body in sign.body {
            assert!(contrast(words, body) >= text, "{words:?} on {body:?}");
        }
        assert!(contrast(sign.rim, BLACK) >= object, "{:?}", sign.rim);
        assert!(
            sign.body
                .iter()
                .chain([&sign.rim, &sign.mid])
                .all(|&c| is_master(c))
        );
    }
    for lamp in [palette::BEACON_ON, palette::BEACON_OFF] {
        assert!(lamp.iter().all(|&c| is_master(c)));
    }
}

// Taps and keys on the wall (spec section 5; decision 1 C).

/// What a tap at `pos` did to `game`: started a run, opened a panel,
/// stepped the mode, nudged, or something else.
#[derive(Debug, PartialEq, Eq)]
enum Did {
    Start,
    Open,
    Mode,
    Nudge,
    Other,
}

fn tap_did(mut game: Game, layout: &Layout, pos: (i32, i32)) -> Did {
    game.take_sounds();
    let mode = game.mode_label();
    press(&mut game, layout, FINGER, pos);
    game.handle(Event::Release { id: FINGER }, layout);
    let sounds = game.take_sounds();
    match () {
        _ if game.phase == Phase::Playing => Did::Start,
        _ if game.hub.open.is_some() => Did::Open,
        _ if game.mode_label() != mode => Did::Mode,
        _ if sounds == ["nudge"] => Did::Nudge,
        _ => Did::Other,
    }
}

/// Every 8 px over the canvas.
fn grid(layout: &Layout) -> impl Iterator<Item = (i32, i32)> + '_ {
    (2..layout.size.1)
        .step_by(8)
        .flat_map(move |y| (2..layout.size.0).step_by(8).map(move |x| (x, y)))
}

#[test]
fn a_first_launch_starts_with_one_tap_anywhere() {
    for layout in [landscape(), portrait()] {
        let wall = &layout.hangar;
        let new = || {
            let mut game = Game::new(false, 1, 0);
            game.fullscreen = true;
            game
        };
        let mut starts = 0;
        for pos in grid(&layout) {
            let did = tap_did(new(), &layout, pos);
            let corner = contains(wall.sound, pos) || contains(wall.full, pos);
            let chip = contains(chip_target(wall.chip), pos);
            let moat = contains(new().heat_moat_at(&layout), pos);
            match did {
                Did::Start => starts += 1,
                Did::Mode => assert!(chip, "{pos:?}"),
                Did::Nudge => assert!(moat && !chip, "{pos:?}"),
                Did::Other => assert!(corner, "{pos:?}"),
                Did::Open => panic!("{pos:?}: a panel on a first launch"),
            }
            if !corner && !moat {
                assert_eq!(did, Did::Start, "{pos:?}");
            }
        }
        assert!(starts > 1_500, "{starts}");
        // One key: space or J (fire), enter, P.
        for start in [Key::Fire, Key::Start, Key::Pause] {
            let mut game = new();
            key(&mut game, start);
            assert_eq!(game.phase, Phase::Playing, "{start:?}");
        }
    }
}

#[test]
fn later_only_the_rail_or_a_key_starts() {
    for layout in [landscape(), portrait()] {
        let wall = &layout.hangar;
        let lit = early();
        for pos in grid(&layout) {
            let did = tap_did(early(), &layout, pos);
            let bay = wall.bays.iter().position(|&r| contains(r, pos));
            match did {
                Did::Start => assert!(contains(wall.band, pos), "{pos:?}"),
                Did::Open => {
                    let station = Station::ALL[bay.expect("a bay")];
                    assert!(!matches!(
                        rules::bay(&lit.progress, station),
                        rules::Light::Shut { .. }
                    ));
                }
                Did::Mode => assert!(contains(chip_target(wall.chip), pos), "{pos:?}"),
                Did::Nudge | Did::Other => {
                    assert!(!contains(wall.band, pos), "{pos:?}: the rail starts");
                }
            }
            if contains(wall.band, pos) {
                assert_eq!(did, Did::Start, "{pos:?}");
            }
        }
        // A shut bay (DAILY, 3 of 4) rattles; never starts (round
        // eleven: LAUNCH is no longer lit by it).
        let daily = wall.bays[Station::Daily.index()];
        let mut game = early();
        press(&mut game, &layout, FINGER, center(daily));
        assert_eq!(game.phase, Phase::Ready);
        assert!(game.hub.open.is_none() && !game.nudged());
        assert_eq!(game.hub.rattle.map(|r| r.0), Some(Station::Daily.index()));
        // One key still starts from the hangar's default focus.
        for start in [Key::Fire, Key::Start, Key::Pause] {
            let mut game = early();
            assert_eq!(game.hub.focus, Focus::Launch);
            key(&mut game, start);
            assert_eq!(game.phase, Phase::Playing, "{start:?}");
        }
    }
}

#[test]
fn focus_walks_the_grid_in_both_layouts() {
    let mut game = early();
    assert_eq!(game.hub.focus, Focus::Launch);
    // Left and right on LAUNCH step the mode.
    key(&mut game, Key::Left);
    assert_eq!(game.mode_label(), "< CADET >");
    key(&mut game, Key::Right);
    assert_eq!(game.mode_label(), "< NORMAL >");
    // Up goes to DAILY's column, then the upper row.
    key(&mut game, Key::Up);
    assert_eq!(game.hub.focus, Focus::Bay(4));
    key(&mut game, Key::Up);
    assert_eq!(game.hub.focus, Focus::Bay(1));
    key(&mut game, Key::Up);
    assert_eq!(game.hub.focus, Focus::Bay(1), "row 1 is the top");
    key(&mut game, Key::Left);
    key(&mut game, Key::Left);
    assert_eq!(game.hub.focus, Focus::Bay(0), "no wrap");
    let mut seen = std::collections::HashSet::new();
    for step in [Key::Right, Key::Right, Key::Down, Key::Left, Key::Left] {
        seen.insert(game.hub.focus);
        key(&mut game, step);
    }
    seen.insert(game.hub.focus);
    assert_eq!(seen.len(), 6, "every bay: {seen:?}");
    // Fire opens (MEDALS here), Esc closes and the focus is back on it.
    assert_eq!(game.hub.focus, Focus::Bay(3));
    key(&mut game, Key::Up);
    key(&mut game, Key::Fire);
    assert_eq!(game.hub.open.map(|o| o.station), Some(Station::Medals));
    assert_eq!(game.take_sounds().last(), Some(&"open"));
    key(&mut game, Key::Escape);
    assert!(game.hub.open.is_none());
    assert_eq!(game.hub.focus, Focus::Bay(0));
    assert_eq!(game.take_sounds().last(), Some(&"close"));
    // Down twice from the top row back to LAUNCH; Up returns to that
    // column.
    key(&mut game, Key::Down);
    key(&mut game, Key::Down);
    assert_eq!(game.hub.focus, Focus::Launch);
    key(&mut game, Key::Up);
    assert_eq!(game.hub.focus, Focus::Bay(3));
    // P launches from any focus; a bay's Esc goes back to LAUNCH.
    key(&mut game, Key::Escape);
    assert_eq!(game.hub.focus, Focus::Launch);
    assert_eq!(game.phase, Phase::Ready, "Esc on a bay never quits");
    key(&mut game, Key::Up);
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Playing);
    // The same grid in both layouts: the bays are in the same order,
    // row by row.
    for layout in [landscape(), portrait()] {
        let bays = layout.hangar.bays;
        for i in 0..3 {
            assert_eq!(bays[i].y, bays[0].y);
            assert!(bays[i + 3].y > bays[i].y && bays[i + 3].x == bays[i].x);
            if i > 0 {
                assert!(bays[i].x > bays[i - 1].x);
            }
        }
    }
}

#[test]
fn panels_never_launch_and_back_is_always_in_one_place() {
    for layout in [landscape(), portrait()] {
        for station in Station::ALL {
            let base = || match station {
                Station::Daily => veteran_pilot(),
                _ => early(),
            };
            let game = opened(base(), station);
            let back = game
                .panel_targets(&layout)
                .into_iter()
                .find(|&(t, _)| t == Target::Back)
                .map(|(_, r)| r);
            assert_eq!(back, Some(layout.hangar.panel.back), "{station:?}");
            for pos in grid(&layout) {
                let mut game = opened(base(), station);
                press(&mut game, &layout, FINGER, pos);
                let fly = station == Station::Daily && contains(layout.hangar.panel.action, pos);
                assert_eq!(game.phase == Phase::Playing, fly, "{station:?} {pos:?}");
                if fly {
                    assert!(game.daily_run);
                }
            }
            // P and space in a panel never start a run.
            let mut game = opened(base(), station);
            key(&mut game, Key::Pause);
            assert_eq!(game.phase, Phase::Ready, "{station:?}");
        }
    }
}

// The light-up (spec section 7; design decision 4 A).

/// A pilot whose last run lit three bays at once (ARMORY, CHART, LOG
/// after MEDALS was seen), and two parts more (the shop, the racks).
pub(super) fn three_new() -> Game {
    let mut game = Game::new(false, 1, 0);
    game.progress.runs = 2;
    game.progress.sector = 3;
    game.progress.normal = 3;
    game.progress.rules = RULES;
    game.progress.seen = Some(rules::Part::Station(Station::Medals).bit());
    game.enter_hangar();
    game.take_sounds();
    game
}

#[test]
fn the_light_up_plays_once_in_order_and_is_skippable() {
    let mut game = three_new();
    assert_eq!(
        game.hub.queue,
        [Lamp::Bay(2), Lamp::Bay(3), Lamp::Bay(1)],
        "ARMORY, CHART, LOG in ladder order"
    );
    assert!(LIGHT_MAX_STEPS <= 90 && game.hub.queue.len() as u64 * LIGHT_STEPS <= LIGHT_MAX_STEPS);
    // Over by step 100, a `lit` chime per bay.
    let mut chimes = 0;
    let mut last = 0;
    for step in 1..=120 {
        game.step(NOTHING);
        chimes += game.take_sounds().iter().filter(|&&s| s == "lit").count();
        if game.lighting().is_some() {
            last = step;
        }
    }
    assert!(last <= LIGHT_DELAY + LIGHT_MAX_STEPS, "lit until {last}");
    assert_eq!(chimes, 3);
    // The sign's flashes: on, off, on within 8 steps, so at most 2 in
    // any second (3 a second is the limit).
    let layout = portrait();
    let mut game = three_new();
    let sign = layout.hangar.bays[2];
    let probe = (sign.x + 2, sign.y + 10);
    let mut edges = Vec::new();
    let mut was = None;
    for step in 0..120u64 {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let now = canvas.get(probe.0, probe.1);
        if was.is_some() && now != was {
            edges.push(step);
        }
        was = now;
        game.step(NOTHING);
    }
    let flashes = |from: u64| {
        edges
            .iter()
            .filter(|&&e| e >= from && e < from + 60)
            .count()
    };
    assert!(!edges.is_empty());
    assert!((0..120).all(|from| flashes(from) <= 2 * 3), "{edges:?}");
    // A key mid-way skips to the end and still acts.
    let mut game = three_new();
    for _ in 0..LIGHT_DELAY + 5 {
        game.step(NOTHING);
    }
    assert!(game.lighting().is_some());
    key(&mut game, Key::Left);
    assert!(game.lighting().is_none(), "skipped");
    assert_eq!(game.mode_label(), "< CADET >", "and the key acted");
    // A tap off the rail only skips (round eleven, D1 A): the next one
    // launches. On the rail it launches at once (round twelve, D2 A).
    let mut game = three_new();
    game.step(NOTHING);
    press(&mut game, &layout, FINGER, center(layout.hangar.door));
    assert!(game.lighting().is_none());
    assert_eq!(game.phase, Phase::Ready);
    press(&mut game, &layout, FINGER, center(layout.hangar.launch));
    assert_eq!(game.phase, Phase::Playing);
    // Once ever: entering again lights nothing, the tags stay.
    let mut game = three_new();
    game.enter_hangar();
    assert!(game.hub.queue.is_empty());
    assert_eq!(
        rules::bay(&game.progress, Station::Armory),
        rules::Light::New
    );
    // Opening the panel takes its tag, for good.
    game.hub.skipped = true;
    game.hub.focus = Focus::Bay(Station::Armory.index());
    assert_eq!(key(&mut game, Key::Fire), Outcome::Save, "seen is kept");
    key(&mut game, Key::Escape);
    assert_eq!(
        rules::bay(&game.progress, Station::Armory),
        rules::Light::Lit
    );
    let saved = game.progress.to_text();
    let mut back = Game::new(false, 1, 0);
    back.load(|k| (k == PROGRESS_KEY).then(|| saved.clone()));
    assert_eq!(
        rules::bay(&back.progress, Station::Armory),
        rules::Light::Lit
    );
    assert!(!back.hub.queue.contains(&Lamp::Bay(2)));
    // An old save (no `seen`) lights nothing up.
    let mut old = Game::new(false, 1, 0);
    old.load(|k| (k == PROGRESS_KEY).then(|| "runs=30;sector=9;normal=9;heat=2".to_string()));
    assert!(old.hub.queue.is_empty() && old.lighting().is_none());
    for station in Station::ALL {
        assert_eq!(
            rules::bay(&old.progress, station),
            rules::Light::Lit,
            "{station:?}"
        );
    }
}

/// What `game` would save, read back by a fresh game (a reload).
fn reloaded(game: &Game) -> Game {
    let saves = game.saves();
    let mut back = Game::new(false, 1, 0);
    back.load(|k| {
        saves
            .iter()
            .find(|(key, _)| key == k)
            .map(|(_, t)| t.clone())
    });
    back
}

#[test]
fn a_reload_after_the_light_up_does_not_replay_it_but_keeps_new() {
    // Played out, or skipped: either way it is recorded as lit at once,
    // and the next step asks for a save.
    for skip in [false, true] {
        let mut game = three_new();
        assert_eq!(game.hub.queue.len(), 3);
        let outcome = if skip {
            key(&mut game, Key::Left)
        } else {
            game.step(NOTHING)
        };
        assert_eq!(outcome, Outcome::Save, "skip {skip}: the light-up is kept");
        let back = reloaded(&game);
        assert!(back.hub.queue.is_empty(), "skip {skip}: no replay");
        assert!(back.lighting().is_none());
        // NEW stays, saved, until the bay's panel opens.
        for station in [Station::Armory, Station::Chart, Station::Log] {
            assert_eq!(
                rules::bay(&back.progress, station),
                rules::Light::New,
                "skip {skip}: {station:?}"
            );
        }
        let mut back = back;
        back.hub.focus = Focus::Bay(Station::Armory.index());
        key(&mut back, Key::Fire);
        key(&mut back, Key::Escape);
        let again = reloaded(&back);
        assert_eq!(
            rules::bay(&again.progress, Station::Armory),
            rules::Light::Lit
        );
        assert_eq!(
            rules::bay(&again.progress, Station::Chart),
            rules::Light::New
        );
        assert!(again.hub.queue.is_empty());
    }
    // A save from before this field (but with `seen`) counts what it has
    // seen as lit; one from before the hangar, everything it earned.
    let mut old = Game::new(false, 1, 0);
    old.load(|k| (k == PROGRESS_KEY).then(|| "runs=2;sector=3;normal=3;seen=1".to_string()));
    assert_eq!(old.hub.queue.len(), 3, "seen only MEDALS: three to light");
    let mut veteran = Game::new(false, 1, 0);
    veteran.load(|k| (k == PROGRESS_KEY).then(|| "runs=2;sector=3;normal=3".to_string()));
    assert!(veteran.hub.queue.is_empty());
}

#[test]
fn a_new_heat_lights_its_beacon_and_tags_the_chip_until_picked() {
    let mut game = Game::new(false, 1, 0);
    game.progress = Progress {
        runs: 20,
        sector: 9,
        normal: 9,
        heat: 1,
        rules: RULES,
        ..Progress::default()
    };
    game.progress.seen = Some(rules::lit_mask(&game.progress) & !rules::Part::Heat(1).bit());
    game.enter_hangar();
    assert_eq!(game.hub.queue, [Lamp::Beacon(1)]);
    assert_eq!(
        rules::light(&game.progress, rules::Part::Heat(1)),
        rules::Light::New
    );
    key(&mut game, Key::Right);
    assert_eq!(game.mode_label(), "< HEAT 1 >");
    assert_eq!(
        rules::light(&game.progress, rules::Part::Heat(1)),
        rules::Light::Lit
    );
}

// The chip's locked heat (design rule 3).

#[test]
fn a_locked_heat_shows_its_condition_and_never_flies() {
    for layout in [landscape(), portrait()] {
        let mut game = early();
        // NORMAL, then back past CADET round to the locked HEAT 1.
        key(&mut game, Key::Left);
        key(&mut game, Key::Left);
        assert!(game.hub.locked);
        assert_eq!(game.mode_label(), "< HEAT 1 >");
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        assert!(log.said.iter().any(|s| s.text == "WIN AT NORMAL"));
        game.take_sounds();
        key(&mut game, Key::Fire);
        assert_eq!(game.phase, Phase::Ready, "never a run at a mode not open");
        assert_eq!(game.take_sounds(), ["nudge"]);
        press(&mut game, &layout, FINGER, center(layout.hangar.band));
        assert_eq!(game.phase, Phase::Ready);
        // Round again to CADET, which flies.
        key(&mut game, Key::Right);
        assert!(!game.hub.locked && game.cadet);
        key(&mut game, Key::Fire);
        assert_eq!(game.phase, Phase::Playing);
    }
    // Before the second run the chip shows only CADET and NORMAL.
    let mut new = pilot(1, 1, 0);
    key(&mut new, Key::Left);
    key(&mut new, Key::Left);
    assert!(!new.hub.locked);
    assert_eq!(new.mode_label(), "< NORMAL >");
}

// The game over's plates (spec section 9).

#[test]
fn the_game_over_plates_go_to_the_hangar_or_fly_again() {
    for layout in [landscape(), portrait()] {
        let over = || over_from(early());
        let (hangar, again) = over().over_plates(&layout).unwrap();
        for way in ["tap", "H", "Esc"] {
            let mut game = over();
            match way {
                "tap" => press(&mut game, &layout, FINGER, center(hangar)),
                "H" => {
                    key(&mut game, Key::Hangar);
                }
                _ => {
                    key(&mut game, Key::Escape);
                }
            }
            assert_eq!(game.phase, Phase::Ready, "{way}");
            assert_eq!(game.hub.focus, Focus::Launch, "{way}");
            assert_eq!(game.best, 12_300, "{way}: the mode's best back");
        }
        let mut game = over();
        press(&mut game, &layout, FINGER, center(again));
        assert_eq!(game.phase, Phase::Playing);
        // Elsewhere on the field a tap still flies again.
        let mut game = over();
        press(
            &mut game,
            &layout,
            FINGER,
            (layout.field.0 + 20, layout.field.1 + 20),
        );
        assert_eq!(game.phase, Phase::Playing);
        // Beside HANGAR (its moat, off FLY AGAIN): only a nudge.
        let mut game = over();
        game.take_sounds();
        let beside = if layout.hangar.portrait {
            (hangar.x + hangar.w / 2, hangar.y - 4)
        } else {
            (hangar.x - 4, hangar.y + hangar.h / 2)
        };
        assert!(!contains(again, beside));
        press(&mut game, &layout, FINGER, beside);
        assert_eq!(game.phase, Phase::Over);
        assert_eq!(game.take_sounds(), ["nudge"]);
        // Before the game over takes taps, no plates.
        let mut early_over = over();
        early_over.steps -= RESTART_STEPS;
        assert!(early_over.over_plates(&layout).is_none());
        key(&mut early_over, Key::Hangar);
        assert_eq!(early_over.phase, Phase::Over);
        // NEW INSIDE exactly when something lit is unseen.
        let said_new = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let log = draw::log::record(|| game.draw(&mut canvas, &layout));
            log.said.iter().any(|s| s.text == "NEW INSIDE")
        };
        let mut game = over();
        rules::see(&mut game.progress, &rules::Part::LADDER);
        assert!(!game.new_inside() && !said_new(&game));
        game.progress.sector = 5;
        game.progress.normal = 5;
        assert!(game.new_inside() && said_new(&game));
    }
}

// DAILY (design decision 3 B).

#[test]
fn daily_flies_the_days_route_and_keeps_its_own_best() {
    let layout = portrait();
    let mut game = veteran_pilot();
    game.clock_ms = 20_794 * rules::DAY_MS + 3_600_000;
    let normal_best = {
        game.pick_heat(0);
        game.best
    };
    game.daily = rules::Daily::default();
    let game_day = game.today();
    let mut game = opened(game, Station::Daily);
    // Focus starts on FLY TODAY: Enter flies.
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.daily_run && !game.rookie_run);
    assert_eq!(game.field.heat, 0);
    assert_eq!(
        game.field.map,
        rules::daily_route(game_day, game.field.unlocks)
    );
    assert_eq!(game.daily.tries, 1);
    let runs = game.progress.runs;
    // Score, then lose: the day's best only.
    game.field.score = 5_000;
    game.field.leg = Leg::Boss;
    game.field.lives = 1;
    // (A help shield, round sixteen, would take the shot.)
    game.field.ship.shield = false;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    assert!(!game.heat_offered(), "no chip after a DAILY run");
    let saves = game.saves();
    let get = |k: &str| {
        saves
            .iter()
            .find(|(key, _)| key == k)
            .map(|(_, t)| t.clone())
    };
    assert_eq!(get(rules::DAILY_KEY), Some(format!("{game_day},5000,1")));
    assert_eq!(get(STORAGE_KEY), None, "NORMAL's best untouched");
    assert_eq!(game.progress.runs, runs, "counted as a run");
    // FLY AGAIN flies the same day.
    game.steps += RESTART_STEPS;
    let (_, again) = game.over_plates(&layout).unwrap();
    press(&mut game, &layout, FINGER, center(again));
    assert!(game.daily_run);
    assert_eq!(
        game.field.map,
        rules::daily_route(game_day, game.field.unlocks)
    );
    assert_eq!((game.daily.tries, game.best), (2, 5_000));
    game.field.leg = Leg::Boss;
    game.field.lives = 1;
    shoot_ship(&mut game);
    game.steps += RESTART_STEPS;
    key(&mut game, Key::Hangar);
    assert!(!game.daily_run);
    assert_eq!(game.best, normal_best, "NORMAL's best back");
    assert_eq!(game.daily_today().best, 5_000);
    // Saved and read back on the same day; dropped the next.
    let saves = game.saves();
    let text = saves
        .iter()
        .find(|(k, _)| k == rules::DAILY_KEY)
        .unwrap()
        .1
        .clone();
    let mut back = Game::new(false, 1, 0);
    back.clock_ms = game.clock_ms;
    back.load(|k| (k == rules::DAILY_KEY).then(|| text.clone()));
    assert_eq!(back.daily_today().best, 5_000);
    back.clock_ms += rules::DAY_MS;
    assert_eq!(back.daily_today().best, 0);
}

#[test]
fn a_shut_chart_stop_says_its_condition_inside_its_cell() {
    // Round sixteen's `REACH 2-A` is a letter longer than `REACH S5`:
    // upright it would run past the DERELICT cell, so it says the place
    // alone there.
    for layout in [landscape(), portrait()] {
        let game = opened(early(), Station::Chart);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        let at = |text: &str| log.said.iter().find(|l| l.text == text).unwrap().rect;
        // The cells' stride, from two neighbours' names.
        let stride = at("HARD").x - at("PATROL").x;
        let why: Vec<_> = log.said.iter().filter(|l| l.text.contains("2-A")).collect();
        assert!(!why.is_empty(), "{:?}", log.said);
        for line in why {
            // Lines start 6 px into a cell that ends 6 px before the next.
            let right = line.rect.x - 6 + stride - 6;
            assert!(line.rect.x + line.rect.w <= right, "{line:?}");
        }
    }
}
