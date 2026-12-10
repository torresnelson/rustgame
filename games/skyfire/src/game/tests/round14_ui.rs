//! Round fourteen's interface (`plans/claude/ui/skyfire-round14.md`):
//! SETUP's seed entry (typed, turned by taps and drags, refused with a
//! reason), the seeded run that keeps nothing, the run's code on the
//! pause and game over boxes and the DAILY card.

use super::hub::{early, opened};
use super::round13::end_at;
use super::*;

use crate::game::draw::wall::{CODE_OK, CODE_REFUSED, ENTRY_UNUSED, FLY_CODE};
use crate::game::entry::{self, CODE_LEN, Status};
use crate::game::hangar::Station;
use crate::game::hub::Control;
use skyfire_core::{Award, SeedCode};

/// A code that reads, as typed, and the code.
fn good() -> (String, SeedCode) {
    let code = SeedCode::from_seed(0x0005_D15C_A7ED);
    (code.text(), code)
}

/// `good`'s code with its last (check) symbol turned one on: refused.
fn bad() -> String {
    let (code, _) = good();
    let last = code.as_bytes()[CODE_LEN - 1];
    let at = entry::ALPHABET.iter().position(|&s| s == last).unwrap();
    let wrong = entry::ALPHABET[(at + 1) % entry::ALPHABET.len()];
    format!("{}{}", &code[..CODE_LEN - 1], char::from(wrong))
}

/// A few runs in, SETUP open on its rows.
fn setup() -> Game {
    opened(early(), Station::Setup)
}

/// SETUP's seed entry open (by key, from the SEED row).
fn entering() -> Game {
    let mut game = setup();
    let rows = game.setup_rows();
    let seed = rows.iter().position(|&c| c == Control::Seed).unwrap();
    for _ in 0..seed {
        key(&mut game, Key::Down);
    }
    key(&mut game, Key::Fire);
    assert!(game.typing(), "the entry opens");
    game.take_sounds();
    game
}

fn type_code(game: &mut Game, code: &str) {
    for c in code.chars() {
        key(game, Key::Type(c));
    }
}

/// What `game` draws on `layout`.
fn drawn(game: &Game, layout: &Layout) -> draw::log::Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw::log::record(|| game.draw(&mut canvas, layout))
}

fn says(log: &draw::log::Log, text: &str) -> bool {
    log.said.iter().any(|said| said.text == text)
}

fn inside(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.w <= outer.x + outer.w
        && inner.y + inner.h <= outer.y + outer.h
}

fn status(game: &Game) -> Status {
    game.entry_status().expect("the entry is open")
}

fn lines(game: &Game) -> Vec<String> {
    let entry = game.hub.entry.as_ref().expect("the entry is open");
    game.entry_lines(entry).into_iter().map(|l| l.0).collect()
}

/// A seeded run flown from the entry.
fn seeded() -> Game {
    let mut game = entering();
    type_code(&mut game, &good().0);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game
}

#[test]
fn a_typed_code_flies_a_seeded_run_at_the_mode_picked() {
    let mut game = entering();
    let (text, code) = good();
    type_code(&mut game, &text);
    assert_eq!(status(&game), Status::Ready(code));
    assert_eq!(lines(&game)[0], CODE_OK);
    assert!(lines(&game).iter().any(|l| l == "FLIES AT NORMAL"));
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.seeded, Some(code));
    assert_eq!(game.run_code(), code);
    assert!(game.seeded_run() && game.field.is_seeded());
    assert_eq!(game.typed_code, Some(code));
    assert!(!game.typing());
    assert!(game.hub.open.is_none());
}

#[test]
fn a_refused_code_says_so_and_does_not_fly() {
    let mut game = entering();
    type_code(&mut game, &bad());
    game.take_sounds();
    assert_eq!(status(&game), Status::Refused);
    let said = lines(&game);
    assert_eq!(said[0], CODE_REFUSED);
    assert_eq!(said[1], "A SYMBOL IS WRONG");
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Ready);
    assert_eq!(game.take_sounds(), ["nudge"]);
    // Short of eight: FLY only lights the count.
    key(&mut game, Key::Back);
    assert_eq!(status(&game), Status::Short(7));
    key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Ready);
    assert_eq!(lines(&game)[0], "7 OF 8 SET");
    // A left-out symbol is refused by name, and sets nothing.
    key(&mut game, Key::Type('O'));
    assert_eq!(lines(&game)[0], ENTRY_UNUSED);
    assert_eq!(status(&game), Status::Short(7));
}

#[test]
fn wheels_turn_by_taps_and_drags_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let mut game = entering();
        let wheel = Game::wheel_rect(&layout, 2);
        let (x, _) = center(wheel);
        let lower = (x, wheel.y + wheel.h - 10);
        let upper = (x, wheel.y + 10);
        // Taps a second apart, so no echo.
        game.steps += 60;
        press(&mut game, &layout, FINGER, lower);
        game.handle(Event::Release { id: FINGER }, &layout);
        assert_eq!(game.hub.entry.as_ref().unwrap().text(), "--2- ----");
        game.steps += 60;
        press(&mut game, &layout, FINGER, upper);
        game.handle(Event::Release { id: FINGER }, &layout);
        assert_eq!(game.hub.entry.as_ref().unwrap().text(), "--Z- ----");
        // A drag up turns on, a symbol every `DRAG_PITCH` px.
        game.steps += 60;
        press(&mut game, &layout, FINGER, lower);
        drag_to(
            &mut game,
            &layout,
            FINGER,
            (x, lower.1 - 3 * entry::DRAG_PITCH),
        );
        game.handle(Event::Release { id: FINGER }, &layout);
        assert_eq!(game.hub.entry.as_ref().unwrap().text(), "--5- ----");
        assert_eq!(game.hub.entry.as_ref().unwrap().cursor, 2);
        assert!(game.take_sounds().contains(&"tick"));
    }
}

#[test]
fn keys_pick_and_turn_wheels_and_esc_goes_back_to_setup() {
    let mut game = entering();
    key(&mut game, Key::Right);
    key(&mut game, Key::Down);
    key(&mut game, Key::Down);
    key(&mut game, Key::Up);
    assert_eq!(game.hub.entry.as_ref().unwrap().text(), "-2-- ----");
    key(&mut game, Key::Escape);
    assert!(game.hub.entry.is_none());
    assert_eq!(game.hub.open.map(|o| o.station), Some(Station::Setup));
    key(&mut game, Key::Escape);
    assert!(game.hub.open.is_none());
}

#[test]
fn the_last_code_flown_is_remembered() {
    let game = seeded();
    let saves = game.saves();
    let (text, code) = good();
    assert!(saves.contains(&(SEED_KEY.to_string(), text.clone())));
    // The SEED row shows it, and the entry opens on it.
    let mut back = setup();
    back.typed_code = Some(code);
    assert!(says(
        &drawn(&back, &portrait()),
        &format!("{} >", code.spaced())
    ));
    let row = back.setup_rows().len() - 1;
    for _ in 0..row {
        key(&mut back, Key::Down);
    }
    key(&mut back, Key::Fire);
    assert_eq!(back.hub.entry.as_ref().unwrap().code(), Some(text));
}

#[test]
fn a_seeded_run_keeps_no_best_medal_bare_best_or_ladder_step() {
    let mut game = seeded();
    let before = game.progress;
    // The core's launch puts the progress aside as the run starts: the
    // progress as it launched is what the store keeps.
    let launched = game
        .saves()
        .into_iter()
        .find(|(k, _)| k == PROGRESS_KEY)
        .unwrap()
        .1;
    game.field.score = 999_999;
    game.field.chain.best = 99;
    game.facts.best_chain = 99;
    end_at(&mut game, 4, 999_999);
    assert!(!game.new_best);
    assert_eq!(game.run_medals, 0);
    let kept = game.saves().into_iter().find(|(k, _)| k == PROGRESS_KEY);
    assert_eq!(kept.unwrap().1, launched, "the ladder and medals stay");
    let keys: Vec<String> = game.saves().into_iter().map(|(k, _)| k).collect();
    assert!(
        !keys
            .iter()
            .any(|k| k.starts_with(STORAGE_KEY) || k.starts_with(SPLITS_KEY))
    );
    let said: Vec<String> = game.summary_lines().into_iter().map(|l| l.0).collect();
    assert_eq!(said[0], SEEDED_LINE);
    assert_eq!(said[1], SEEDED_OVER_LINE);
    assert!(said.contains(&SEEDED_NO_MEDALS.to_string()));
    assert_eq!(game.summary_tip(), SEEDED_TIP);
    assert!(!game.heat_offered(), "no chip: FLY AGAIN flies the code");
    // FLY AGAIN flies the same code; HANGAR brings the mode's best back.
    let seed = game.seeded;
    key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.seeded, seed);
    end_at(&mut game, 2, 10);
    key(&mut game, Key::Hangar);
    assert_eq!(game.seeded, None);
    // The mode's best (`early`'s NORMAL 12 300) is back, unbeaten.
    assert_eq!(game.best, 12_300);
    assert_eq!(game.progress.medals, before.medals);
    assert_eq!(game.progress.sector, before.sector);
}

#[test]
fn the_code_shows_on_pause_and_game_over_and_the_daily_card() {
    let mut game = seeded();
    let code = good().1.spaced();
    assert_eq!(game.run_code().spaced(), code);
    assert_eq!(game.code_lintel(), format!("CODE {code}"));
    key(&mut game, Key::Pause);
    for layout in [portrait(), landscape()] {
        let log = drawn(&game, &layout);
        assert!(says(&log, &format!("CODE {code}")), "pause");
    }
    let mut over = over_with(3, 1_000, 2_000);
    let code = over.run_code().spaced();
    assert_eq!(over.code_lintel(), format!("CODE {code}"));
    over.steps += RESTART_STEPS;
    for layout in [portrait(), landscape()] {
        assert!(says(&drawn(&over, &layout), &format!("CODE {code}")));
    }
    // The longest lintel keeps clear of both boxes' corners.
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        let longest = format!("CODE {code}");
        for rect in [Game::pause_rect(area), over.summary_rect(area)] {
            let plate = draw::lintel_plate(rect, &longest);
            assert!(plate.x >= rect.x + 4 && plate.x + plate.w <= rect.x + rect.w - 4);
        }
    }
    // The run flies the code it shows.
    assert_eq!(SeedCode::parse(&code), Ok(over.run_code()));
    // DAILY: its card and its run carry the day's code.
    let mut daily = super::hub::veteran_pilot();
    let day_code = SeedCode::from_seed(crate::game::hangar::daily_seed(daily.today())).spaced();
    let card = opened(super::hub::veteran_pilot(), Station::Daily);
    assert!(says(&drawn(&card, &portrait()), &day_code));
    daily.fly_daily();
    assert_eq!(daily.code_lintel(), format!("DAILY {day_code}"));
}

#[test]
fn the_hud_says_seeded_where_the_best_would_be() {
    let game = seeded();
    // Sideways the BEST box (titled SEEDED) shows the code; upright,
    // with no BEST box, the SCORE box is titled SEEDED.
    assert_eq!(Game::seeded_box(&landscape()), "BEST");
    assert_eq!(Game::seeded_box(&portrait()), "SCORE");
    let wide = drawn(&game, &landscape());
    assert!(says(&wide, &game.run_code().spaced()));
    assert!(!says(&wide, &game.best.to_string()) || game.best == game.field.score);
}

#[test]
fn wheels_and_plates_are_big_and_apart_on_a_phone() {
    // CSS px per canvas px: 390 / 256 upright, 390 / 336 sideways.
    for (layout, css) in [(portrait(), 390.0 / 256.0), (landscape(), 390.0 / 336.0)] {
        let content = layout.hangar.panel.content;
        let panel = &layout.hangar.panel;
        let wheels: Vec<Rect> = (0..CODE_LEN)
            .map(|i| Game::wheel_rect(&layout, i))
            .collect();
        for (i, wheel) in wheels.iter().enumerate() {
            // Each half is a target.
            let (w, h) = (wheel.w as f32 * css, wheel.h as f32 / 2.0 * css);
            assert!(w >= 48.0 && h >= 48.0, "wheel {i}: {w} x {h} CSS px");
            assert!(inside(content, *wheel), "wheel {i} in the panel");
            for other in &wheels[i + 1..] {
                assert!(!overlaps(*wheel, *other));
                // 8 px apart at least (Material's gap).
                let gap = (other.x - (wheel.x + wheel.w)).max(other.y - (wheel.y + wheel.h));
                assert!(gap as f32 * css >= 8.0, "wheels {i} gap {gap}");
            }
            assert!(!overlaps(*wheel, panel.back) && !overlaps(*wheel, panel.action));
        }
        let (_, y) = Game::entry_status_at(&layout);
        assert!(y + 3 * 18 <= panel.back.y.min(content.y + content.h) + 8);
    }
}

#[test]
fn a_double_tap_on_seed_turns_no_wheel() {
    for layout in [portrait(), landscape()] {
        let mut game = setup();
        let row = game.setup_rows().len() - 1;
        let rect = Game::setup_row_rect(&layout, row, game.setup_rows().len());
        let at = center(rect);
        game.steps += 60;
        press(&mut game, &layout, FINGER, at);
        game.handle(Event::Release { id: FINGER }, &layout);
        assert!(game.typing());
        let entry = game.hub.entry.clone();
        game.steps += 5;
        press(&mut game, &layout, FINGER, at);
        assert_eq!(game.hub.entry, entry, "the echo turns nothing");
    }
}

#[test]
fn every_entry_text_fits_and_can_be_drawn() {
    for text in [
        FLY_CODE,
        CODE_OK,
        CODE_REFUSED,
        ENTRY_UNUSED,
        SEEDED_OVER_LINE,
        SEEDED_NO_MEDALS,
        SEEDED_TIP,
    ] {
        assert!(sandbox_ui::pixel::text::drawable(text), "{text}");
        assert!(text.len() <= draw::SUMMARY_CHARS, "{text}");
    }
}

/// A veteran's LOG with the rules round 10 bests kept apart (round
/// sixteen moved the LOG from `R8` to `R9`, round seventeen to `R10`):
/// NORMAL has a new best too, HEAT 1 only an old one.
fn log_r10() -> Game {
    let mut game = super::hub::veteran_pilot();
    game.pick_heat(0);
    game.best = 12_300;
    game.r10_bests[0] = 48_200;
    game.r10_bests[1] = 9_150;
    game.records[1] = (0, Vec::new());
    opened(game, Station::Log)
}

#[test]
fn the_log_marks_round_ten_bests_r10_and_new_ones_plain() {
    let game = log_r10();
    let rows = game.log_rows();
    assert_eq!(
        (rows[1].name.as_str(), rows[1].best, rows[1].old),
        ("NORMAL", 12_300, 48_200)
    );
    for layout in [portrait(), landscape()] {
        let log = drawn(&game, &layout);
        assert!(says(&log, "R10 48200"), "{layout:?}");
        assert!(says(&log, "R10 9150"));
        // The new best is unmarked.
        assert!(log.said.iter().any(|l| l.text.starts_with("12300")));
        assert!(!log.said.iter().any(|l| l.text.starts_with("R10 12300")));
    }
}

/// A fight just after a formation was wiped out for `award`, `age`
/// steps ago, its last enemy at the field's middle.
fn wiped(award: Award, age: u64) -> Game {
    let mut game = playing();
    game.steps = 1_000;
    game.field.scrap = 14;
    game.wipe = Some(Wipe {
        award,
        x: FIELD_W / 2.0,
        y: 120.0,
        step: game.steps - age,
    });
    game
}

#[test]
fn a_wipe_says_wipe_where_it_happened_and_charge_pulses_active() {
    for layout in [portrait(), landscape()] {
        let scrap = drawn(&wiped(Award::Scrap(4), 2), &layout);
        // WIPE on the field, small and outlined (juice, like QUICK); the
        // drops it brought say the rest.
        let word = scrap.said.iter().find(|l| l.text == WIPE_WORD).unwrap();
        assert!(word.outlined);
        assert!(inside(layout.field_rect(), word.rect));
        let late = drawn(&wiped(Award::Scrap(4), WIPE_POP_STEPS), &layout);
        assert!(!says(&late, WIPE_WORD));
        assert!(says(&drawn(&wiped(Award::Nothing, 2), &layout), WIPE_WORD));
    }
    // A charge goes in at once: the ACTIVE plate's rim beats like an
    // item's (2 a second), then stops; no other award pulses it.
    let pulsing = |award, age| wiped(award, age).wipe_pulse();
    let charge = Award::Charge(2);
    assert!(pulsing(charge, 0) && !pulsing(charge, ITEM_PULSE_BEAT));
    assert!(pulsing(charge, 2 * ITEM_PULSE_BEAT) && !pulsing(charge, WIPE_PULSE_STEPS));
    assert!(!pulsing(Award::Scrap(4), 0) && !pulsing(Award::Bomb, 0));
}

#[test]
fn a_formation_shot_down_whole_is_heard_and_shown() {
    // A first sector flown under fire, the ship untouchable: some wave
    // is wiped out, and each wipe comes with WIPE and its sound.
    let mut game = playing();
    game.field.leg = Leg::Waves;
    game.field.ship.invulnerable = u32::MAX;
    let mut seen = 0;
    for _ in 0..3_000 {
        let enemy = game.field.enemies.first().map(|e| e.x);
        let held = Held {
            fire: true,
            left: enemy.is_some_and(|x| x < game.field.ship.x - 4.0),
            right: enemy.is_some_and(|x| x > game.field.ship.x + 4.0),
            ..NOTHING
        };
        game.step(held);
        if game
            .wipe
            .is_some_and(|w| w.step == game.steps - 1 || w.step == game.steps)
        {
            seen += 1;
            assert!(game.take_sounds().contains(&WIPE_SOUND));
        }
        game.field.ship.invulnerable = u32::MAX;
        if game.field.wipe_count > 0 && seen > 0 {
            break;
        }
    }
    assert!(
        seen > 0,
        "waves {} wiped {}",
        game.field.waves,
        game.field.wipe_count
    );
}

#[test]
fn salvage_shows_in_the_scrap_box_and_the_cargo_title() {
    let mut game = playing();
    game.banners.live = None;
    assert_eq!(game.cargo_title(3), "CARGO");
    game.field.take_item(Item::SalvageRig);
    game.field.take_item(Item::WreckScanner);
    assert_eq!(game.field.stats.salvage, 2);
    assert_eq!(game.cargo_title(3), "CARGO  SALVAGE 2");
    let lit = |layout: &Layout| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, layout));
        let scrap = layout
            .stat_boxes
            .iter()
            .find(|(n, _)| *n == "SCRAP")
            .map(|&(_, r)| r)
            .unwrap();
        log.cells
            .iter()
            .filter(|(cell, on)| *on && inside(scrap, *cell))
            .count()
    };
    assert_eq!(lit(&landscape()), 2);
}

/// Round fourteen's screens with text, for `text`'s checks (fits its
/// box, readable size and contrast).
pub(super) fn screens() -> Vec<(String, Game)> {
    let mut all = Vec::new();
    let mut add = |name: &str, game: Game| all.push((name.to_string(), game));
    add("setup-seed-row", setup());
    add("seed-entry", entering());
    let mut ok = entering();
    type_code(&mut ok, &good().0);
    add("seed-entry-ok", ok);
    let mut refused = entering();
    type_code(&mut refused, &bad());
    add("seed-entry-refused", refused);
    let mut paused = seeded();
    key(&mut paused, Key::Pause);
    add("seeded-paused", paused);
    let mut over = seeded();
    end_at(&mut over, 3, 4_200);
    add("seeded-over", over);
    add("log-r10", log_r10());
    add("wipe-scrap", wiped(Award::Scrap(4), 2));
    let mut salvage = playing();
    salvage.field.take_item(Item::SalvageRig);
    key(&mut salvage, Key::Pause);
    add("salvage-paused", salvage);
    all
}

/// Round fourteen's screens for `screenshots`.
pub(super) fn round14_shots(shot: &dyn Fn(&Game, &str)) {
    let mut setup = setup();
    setup.typed_code = Some(good().1);
    shot(&setup, "setup-seed-row");
    let mut fresh = entering();
    fresh.hub.entry = Some(Default::default());
    shot(&fresh, "seed-entry-blank");
    let mut ok = entering();
    type_code(&mut ok, &good().0);
    shot(&ok, "seed-entry-ok");
    let mut refused = entering();
    type_code(&mut refused, &bad());
    shot(&refused, "seed-entry-refused");
    let mut run = seeded();
    run.banners.live = None;
    for _ in 0..120 {
        run.step(NOTHING);
    }
    shot(&run, "seeded-playing");
    key(&mut run, Key::Pause);
    shot(&run, "seeded-paused");
    let mut over = seeded();
    end_at(&mut over, 3, 4_200);
    shot(&over, "seeded-over");
    let mut daily = opened(super::hub::veteran_pilot(), Station::Daily);
    daily.hub.skipped = true;
    shot(&daily, "daily-code");
    shot(&log_r10(), "log-r10");
    shot(&wiped(Award::Scrap(4), 2), "wipe-scrap");
    let mut salvage = playing();
    salvage.banners.live = None;
    for item in [Item::SalvageRig, Item::WreckScanner, Item::BlackMarket] {
        salvage.field.take_item(item);
    }
    shot(&salvage, "salvage-hud");
    key(&mut salvage, Key::Pause);
    shot(&salvage, "salvage-paused");
    let mut charge = wiped(Award::Charge(2), 2);
    charge.field.take_item(Item::PulseWave);
    shot(&charge, "wipe-charge");
    let mut normal = over_with(3, 1_000, 2_000);
    normal.steps += RESTART_STEPS;
    shot(&normal, "over-code");
}

#[test]
fn round14_screens_draw_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        round14_shots(&|game: &Game, _: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
        });
    }
}
