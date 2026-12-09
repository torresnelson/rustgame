//! Round six's wiring: the CADET clear's gate (NOW TRY NORMAL only
//! after a lap losing two ships at most, round nine), the holding chain
//! gauge, and the launch shield for new NORMAL pilots; round
//! thirteen's rookie shields in sector 1 only, the graduation still at
//! sector 3, and the bare best a graduate's runs are judged against.

use super::*;

/// Round six's wiring screens for `screenshots`: both CADET clear
/// pages (two lost: NOW TRY NORMAL, chip on NORMAL; three lost: NEXT: 2
/// LOSS MAX, chip on CADET; round nine's gate), the held gauge in a
/// CADET lull, and a new pilot's shielded NORMAL launch.
pub(super) fn round_six_shots(shot: &dyn Fn(&Game, &str)) {
    for (lost, screen) in [(2, "over-cadet-graduated"), (3, "over-cadet-two-loss-max")] {
        let mut clear = cadet_cleared_losing(lost);
        clear.steps += RESTART_STEPS;
        shot(&clear, screen);
    }
    let mut held = in_lull(true);
    held.field.ship.x = 120.0;
    shot(&held, "cadet-gauge-held");
    let mut launch = new_pilot();
    key(&mut launch, Key::Start);
    for _ in 0..30 {
        launch.step(NOTHING);
    }
    shot(&launch, "launch-shield");
}

// The gate on NOW TRY NORMAL (round six decision 1 A, round seven 1 C).

/// A CADET run that lost `lost` ships, then cleared its lap.
fn cadet_cleared_losing(lost: u32) -> Game {
    let mut game = game_on_ready();
    key(&mut game, Key::Left);
    key(&mut game, Key::Start);
    assert_eq!(game.field.pace(), skyfire_core::Pace::Cadet);
    game.banners.live = None;
    game.field.leg = Leg::Boss;
    // (Spare ships from the score, so a clear can lose three.)
    game.field.lives = game.field.lives.max(lost + 1);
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
    game.field.node = Node::Boss;
    game.field.leg = Leg::Dock(1);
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
fn a_cadet_clear_losing_two_ships_says_try_normal() {
    // Round nine, decision 3 D: two ships lost still graduate (round
    // seven allowed one).
    assert_eq!(CADET_GRADUATE_LOSSES, 2);
    for lost in [1, 2] {
        let game = cadet_cleared_losing(lost);
        assert!(game.cadet_graduated(), "{lost} lost");
        assert_eq!(game.summary_tip(), "NOW TRY NORMAL");
        assert_eq!(
            (game.cadet, game.mode_label().as_str()),
            (false, "< NORMAL >")
        );
    }
}

#[test]
fn a_cadet_clear_losing_three_asks_for_two_loss_max() {
    assert_eq!(CADET_NEXT_TIP, "NEXT: 2 LOSS MAX");
    for lost in [3] {
        let mut game = cadet_cleared_losing(lost);
        assert!(!game.cadet_graduated());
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
    in_lull_from(game_on_ready(), cadet)
}

/// `in_lull` for the pilot of `game`, on the ready screen.
fn in_lull_from(mut game: Game, cadet: bool) -> Game {
    if cadet && !game.cadet {
        key(&mut game, Key::Left);
    }
    key(&mut game, Key::Start);
    game.banners.live = None;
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

// The launch shield for new pilots (decision 1 B).

/// Start a run from the ready or game over screen (`cadet` picks
/// CADET first).
fn start(game: &mut Game, cadet: bool) {
    if game.phase == Phase::Over {
        for _ in 0..RESTART_STEPS {
            game.step(NOTHING);
        }
    }
    if game.cadet != cadet {
        key(game, if cadet { Key::Left } else { Key::Right });
    }
    assert_eq!(game.cadet, cadet);
    key(game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
}

/// A first-time pilot on the ready screen: no NORMAL run has got
/// anywhere yet.
fn new_pilot() -> Game {
    let mut game = game_on_ready();
    game.progress.normal = 0;
    // Round sixteen: a new pilot's help, which a run reaching leg D
    // tapers one level (`LAUNCH_SHIELD_SECTOR`); one level here, so one
    // such run earns the wings as before.
    game.progress.help = 1;
    // No bare best yet (`veteran` gives one).
    game.progress.bare = None;
    game
}

/// Make the next launch the last helped one (help 1): a run from it
/// that reaches `LAUNCH_SHIELD_SECTOR` earns the wings.
fn last_help(game: &mut Game) {
    game.progress.help = 1;
}

/// Fly the run on to the start of sector `stage`, then end it.
fn reach_and_end(game: &mut Game, stage: u32) {
    while game.field.stage < stage {
        game.field.leg = Leg::Clear(1);
        game.stop = 0;
        game.step(NOTHING);
    }
    key(game, Key::Pause);
    key(game, Key::End);
    key(game, Key::End);
    assert_eq!(game.phase, Phase::Over);
}

#[test]
fn a_new_pilot_launches_shielded() {
    let mut game = new_pilot();
    game.progress.help = skyfire_core::HELP_START;
    start(&mut game, false);
    assert!(game.field.ship.shield, "the first NORMAL ship");
    // One hit takes it, as any shield; in sector 1 the next ship comes
    // shielded too (round seven's rookie shields).
    game.banners.live = None;
    game.field.leg = Leg::Boss;
    game.field.lives = 3;
    shoot_ship(&mut game);
    assert!(!game.field.ship.shield && game.field.ship.in_play());
    while game.field.ship.invulnerable > 0 {
        game.step(NOTHING);
    }
    shoot_ship(&mut game);
    while !game.field.ship.in_play() {
        game.step(NOTHING);
    }
    assert!(game.field.ship.shield, "a rookie's next ship in sector 1");
    // Sector 2 keeps it for the next run.
    reach_and_end(&mut game, 2);
    assert_eq!(game.progress.normal, 2);
    start(&mut game, false);
    assert!(game.field.ship.shield);
}

#[test]
fn the_launch_shield_stops_at_sector_three() {
    let mut game = new_pilot();
    // A CADET run to sector 3 does not count.
    start(&mut game, true);
    reach_and_end(&mut game, LAUNCH_SHIELD_SECTOR);
    assert_eq!(game.progress.normal, 0);
    assert!(game.progress.sector >= LAUNCH_SHIELD_SECTOR);
    start(&mut game, false);
    assert!(game.field.ship.shield, "still new at NORMAL");
    // A NORMAL run reaching sector 3 turns it off, saved for good.
    reach_and_end(&mut game, LAUNCH_SHIELD_SECTOR);
    assert_eq!(game.progress.normal, LAUNCH_SHIELD_SECTOR);
    let saved = game.progress.to_text();
    start(&mut game, false);
    assert!(!game.field.ship.shield, "no longer new");
    let mut later = Game::new(false, 1, 0);
    later.load(|k| (k == PROGRESS_KEY).then(|| saved.clone()));
    key(&mut later, Key::Start);
    assert!(!later.field.pace().eq(&skyfire_core::Pace::Cadet));
    assert!(!later.field.ship.shield, "after a reload too");
}

/// Round seven's wiring screens for `screenshots`: a new pilot's title
/// (`ROOKIE SHIELD ON`), the game over that ends the rookie days, and
/// both chain hints up in their lulls.
pub(super) fn round_seven_shots(shot: &dyn Fn(&Game, &str)) {
    let mut game = new_pilot();
    shot(&game, "ready-rookie");
    start(&mut game, false);
    reach_and_end(&mut game, LAUNCH_SHIELD_SECTOR);
    game.steps += RESTART_STEPS;
    shot(&game, "over-rookie-days-over");
    let mut cadet = in_lull_from(seasoned(game_on_ready()), true);
    let mut rookie = seasoned(game_on_ready());
    rookie.progress.normal = 0;
    rookie.progress.help = skyfire_core::HELP_START;
    let mut normal = in_lull_from(rookie, false);
    for (game, text, screen) in [
        (&mut cadet, CHAIN_WAITS_HINT, "hint-chain-waits"),
        (
            &mut normal,
            CHAIN_NEVER_WAITS_HINT,
            "hint-chain-never-waits",
        ),
    ] {
        game.field.ship.x = 120.0;
        let up = (0..400).any(|_| banners_of(game, text, 1) > 0);
        assert!(up, "{text}");
        // The band open.
        for _ in 0..12 {
            banners_of(game, text, 1);
        }
        shot(game, screen);
    }
}

// The chain hints (round seven, decision 2 A).

/// How many times `text` was put up as a banner over `steps` steps of
/// `game` (the ship kept on the QUICK line, no enemy coming).
fn banners_of(game: &mut Game, text: &str, steps: usize) -> usize {
    let mut seen = 0;
    let mut up = false;
    for _ in 0..steps {
        game.field.ship.y = skyfire_core::QUICK_LINE;
        game.field.chain.gauge = skyfire_core::CHAIN_STEPS;
        game.step(NOTHING);
        let now = game.banner() == Some(text);
        if now && !up {
            seen += 1;
        }
        up = now;
    }
    seen
}

/// A pilot past the first-time hints (`HINT_RUNS`).
fn seasoned(mut game: Game) -> Game {
    game.progress.runs = 40;
    game
}

#[test]
fn cadet_says_the_chain_waits_once_a_run() {
    for text in [CHAIN_WAITS_HINT, CHAIN_NEVER_WAITS_HINT] {
        assert!(pixelfont::text_size(text, 2).0 <= 232, "{text}");
        assert!(sandbox_ui::pixel::text::drawable(text), "{text}");
    }
    let mut game = in_lull_from(seasoned(game_on_ready()), true);
    assert!(game.field.gauge_holding());
    assert_eq!(banners_of(&mut game, CHAIN_WAITS_HINT, 400), 1);
    // Every CADET run says it once, however many runs the pilot has.
    reach_and_end(&mut game, 1);
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    let mut again = in_lull_from(game, true);
    assert_eq!(banners_of(&mut again, CHAIN_WAITS_HINT, 400), 1);
    assert_eq!(banners_of(&mut again, CHAIN_NEVER_WAITS_HINT, 100), 0);
}

#[test]
fn a_rookie_hears_the_chain_never_waits() {
    let mut rookie = seasoned(game_on_ready());
    rookie.progress.normal = 0;
    rookie.progress.help = skyfire_core::HELP_START;
    let mut game = in_lull_from(rookie, false);
    assert!(game.rookie_run && game.field.in_lull());
    assert_eq!(banners_of(&mut game, CHAIN_NEVER_WAITS_HINT, 400), 1);
    assert_eq!(banners_of(&mut game, CHAIN_WAITS_HINT, 100), 0);
}

#[test]
fn a_veteran_gets_no_chain_hint() {
    let mut game = in_lull_from(seasoned(game_on_ready()), false);
    assert!(!game.rookie_run && game.field.in_lull());
    for text in [CHAIN_WAITS_HINT, CHAIN_NEVER_WAITS_HINT] {
        assert_eq!(banners_of(&mut game, text, 300), 0, "{text}");
    }
    // Nor a rookie whose chain is out: no chain, no hint.
    let mut rookie = seasoned(game_on_ready());
    rookie.progress.normal = 0;
    rookie.progress.help = skyfire_core::HELP_START;
    let mut out = in_lull_from(rookie, false);
    out.field.chain.links = 0;
    out.step(NOTHING);
    let said = |t: &str| t == CHAIN_NEVER_WAITS_HINT;
    assert!(!out.waiting().into_iter().any(said));
    assert!(!out.banner().is_some_and(said));
}

// Naming the rookie shield (round seven, finding 5).

/// Whether `game` says `text` on `layout`.
fn says(game: &Game, layout: &Layout, text: &str) -> bool {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let log = draw::log::record(|| game.draw(&mut canvas, layout));
    log.said.iter().any(|l| l.text == text)
}

#[test]
fn the_title_names_the_rookie_shield() {
    assert_eq!(LAUNCH_SHIELD_SECTOR, skyfire_core::HELP_TAPER_LEG);
    for text in [ROOKIE_LINE, ROOKIE_DONE_TIP] {
        assert!(text.len() <= draw::SUMMARY_CHARS, "{text}");
        assert!(sandbox_ui::pixel::text::drawable(text), "{text}");
    }
    // Round sixteen (2.3): the help level, `SHIELDED START n`, says it
    // where ROOKIE SHIELD ON was.
    for layout in [landscape(), portrait()] {
        let mut game = new_pilot();
        let help = draw::assist::shielded_line(game.help_level());
        assert!(says(&game, &layout, &help), "NORMAL, new pilot");
        assert!(!says(&game, &layout, "DEEP SPACE STRIKE"));
        key(&mut game, Key::Left);
        assert!(says(&game, &layout, CADET_LINE), "CADET says its own");
        assert!(!says(&game, &layout, &help));
        // A veteran's title keeps the tagline.
        let veteran = game_on_ready();
        assert!(says(&veteran, &layout, "DEEP SPACE STRIKE"));
        assert!(!says(&veteran, &layout, &help));
    }
}

#[test]
fn rookie_days_end_with_a_tip() {
    let mut game = new_pilot();
    start(&mut game, false);
    reach_and_end(&mut game, 2);
    assert_ne!(
        game.summary_tip(),
        ROOKIE_DONE_TIP,
        "sector 2: still a rookie"
    );
    last_help(&mut game);
    start(&mut game, false);
    reach_and_end(&mut game, LAUNCH_SHIELD_SECTOR);
    assert_eq!(game.summary_tip(), ROOKIE_DONE_TIP);
    // The next title has no rookie line, and no later run says it.
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    assert!(!says(&game, &landscape(), ROOKIE_LINE));
    start(&mut game, false);
    reach_and_end(&mut game, LAUNCH_SHIELD_SECTOR);
    assert_ne!(game.summary_tip(), ROOKIE_DONE_TIP);
    // A CADET run to sector 3 ends no rookie days.
    let mut cadet = new_pilot();
    start(&mut cadet, true);
    reach_and_end(&mut cadet, LAUNCH_SHIELD_SECTOR);
    assert_ne!(cadet.summary_tip(), ROOKIE_DONE_TIP);
}

// Round thirteen: rookie shields in sector 1 only, the graduation still
// at sector 3 (decision 1 B), and the bare best (decision 2 C).

#[test]
fn rookie_shields_still_end_at_sector_3() {
    // Round sixteen: the help tapers from zone 1's leg D.
    assert_eq!(LAUNCH_SHIELD_SECTOR, skyfire_core::HELP_TAPER_LEG);
    const { assert!(skyfire_core::LAUNCH_SHIELD_UNTIL < LAUNCH_SHIELD_SECTOR) };
    let mut game = new_pilot();
    start(&mut game, false);
    assert!(game.rookie_run && game.field.ship.shield);
    // In sector 2 a rookie's lost ship comes back bare ...
    while game.field.stage < 2 {
        game.field.leg = Leg::Clear(1);
        game.stop = 0;
        game.step(NOTHING);
    }
    game.banners.live = None;
    game.field.leg = Leg::Boss;
    game.field.lives = 3;
    game.field.ship.shield = false;
    game.field.ship.invulnerable = 0;
    shoot_ship(&mut game);
    assert!(!game.field.ship.in_play());
    while !game.field.ship.in_play() {
        game.step(NOTHING);
    }
    assert!(!game.field.ship.shield, "sector 2: no rookie shield");
    reach_and_end(&mut game, 2);
    // ... but the next run is still a rookie's, its first ship shielded.
    assert_eq!(game.progress.normal, 2);
    assert!(!game.rookie_days_over());
    last_help(&mut game);
    start(&mut game, false);
    assert!(game.rookie_run && game.field.ship.shield);
    // A NORMAL run reaching leg D on its last help graduates.
    reach_and_end(&mut game, LAUNCH_SHIELD_SECTOR);
    assert!(game.rookie_days_over());
    start(&mut game, false);
    assert!(!game.rookie_run && !game.field.ship.shield);
}

/// End the run under way where it is (q twice in the pause).
fn end_now(game: &mut Game) {
    reach_and_end(game, 1);
}

/// A pilot whose rookie run just reached sector 3 scoring `best` (a new
/// best): the graduation's game over.
fn graduate(best: u64) -> Game {
    let mut game = new_pilot();
    start(&mut game, false);
    game.field.score = best;
    reach_and_end(&mut game, LAUNCH_SHIELD_SECTOR);
    assert!(game.rookie_days_over());
    assert_eq!(game.best, game.field.score);
    game
}

/// Fly a run to `score` and end it: the game over's yardstick.
fn fly(game: &mut Game, cadet: bool, score: u64) -> Yardstick {
    // A graduate flies bare: the help an early end brings back (round
    // sixteen) is not what these runs are about.
    game.progress.help = 0;
    start(game, cadet);
    game.field.score = score;
    end_now(game);
    game.yardstick()
}

/// Wait out the game over until it takes a new pick.
fn wait_over(game: &mut Game) {
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
}

#[test]
fn a_bare_run_is_judged_against_the_bare_best() {
    let mut game = graduate(40_000);
    let best = game.best;
    // The graduation run is a rookie run: judged as ever.
    let yard = game.yardstick();
    assert_eq!((yard.mark, yard.beaten), (Mark::Best, true));
    assert_eq!(game.progress.bare, None);
    // The first bare run sets the bare best ...
    let set = fly(&mut game, false, 9_000);
    let mark = |mark, value, beaten| Yardstick {
        mark,
        value,
        beaten,
    };
    assert_eq!(set, mark(Mark::BareSet, 9_000, true));
    assert_eq!(game.progress.bare, Some(9_000));
    // ... a worse one misses it, not the shielded best ...
    let missed = fly(&mut game, false, 7_000);
    assert_eq!(missed, mark(Mark::Bare, 9_000, false));
    // ... a better one beats it while the best stands.
    let beaten = fly(&mut game, false, 15_000);
    assert_eq!(beaten, mark(Mark::Bare, 9_000, true));
    assert!(!game.new_best);
    assert_eq!((game.best, game.progress.bare), (best, Some(15_000)));
    // CADET keeps its own best, and the bare best is untouched.
    assert_eq!(fly(&mut game, true, 30_000).mark, Mark::Best);
    assert_eq!(game.progress.bare, Some(15_000));
    // So does a heat.
    game.progress.heat = 1;
    wait_over(&mut game);
    key(&mut game, Key::Right);
    game.pick_heat(1);
    assert_eq!(fly(&mut game, false, 60_000).mark, Mark::Best);
    assert_eq!(game.progress.bare, Some(15_000));
    wait_over(&mut game);
    game.pick_heat(0);
    // A run past the NORMAL best is a new best, and from then on the
    // two are one: the lines are the best's.
    let record = fly(&mut game, false, best + 10_000);
    assert_eq!(record, mark(Mark::Best, best, true));
    assert_eq!(game.progress.bare, Some(best + 10_000));
    let after = fly(&mut game, false, 20_000);
    assert_eq!(after, mark(Mark::Best, best + 10_000, false));
    // The save keeps it.
    let saved = Progress::parse(&game.progress.to_text());
    assert_eq!(saved.bare, Some(best + 10_000));
    assert_eq!(saved, game.progress);
}

#[test]
fn a_daily_run_leaves_the_bare_best_alone() {
    let mut game = graduate(40_000);
    wait_over(&mut game);
    game.fly_daily();
    assert!(game.daily_run && !game.rookie_run);
    game.field.score = 5_000;
    end_now(&mut game);
    assert_eq!(game.yardstick().mark, Mark::Best);
    assert_eq!(game.progress.bare, None);
}

#[test]
fn a_veterans_save_reads_its_best_as_bare() {
    // A save from before round thirteen, past the rookie runs.
    let old =
        "runs=40;wins=2;sector=12;heat=1;medals=37;pick=0;cadet=0;normal=12;rules=8;near=0;mark=0";
    let best_key = slot_key(STORAGE_KEY, 0);
    let load = |progress: &str| {
        let mut game = Game::new(false, 1, 0);
        game.load(|k| match k {
            PROGRESS_KEY => Some(progress.to_string()),
            k if k == best_key => Some("70000".to_string()),
            _ => None,
        });
        game
    };
    let mut veteran = load(old);
    assert_eq!(veteran.progress.bare, Some(70_000));
    assert!(!veteran.first_bare_launch());
    let yard = fly(&mut veteran, false, 30_000);
    assert_eq!(
        (yard.mark, yard.value, yard.beaten),
        (Mark::Best, 70_000, false)
    );
    // A rookie's old save has none yet (its first bare run sets it) ...
    let rookie = load("runs=3;normal=2");
    assert_eq!(rookie.progress.bare, None);
    // ... and a save with one keeps its own.
    let kept = load(&format!("{old};bare=21000"));
    assert_eq!(kept.progress.bare, Some(21_000));
    // A graduate saved before its first bare run writes `bare=-`: still
    // none, so that run sets it.
    let graduate = Progress {
        normal: LAUNCH_SHIELD_SECTOR,
        ..Progress::default()
    };
    let text = graduate.to_text();
    assert!(text.ends_with(";bare=-"), "{text}");
    assert_eq!(load(&text).progress.bare, None);
}

#[test]
fn the_first_bare_launch_is_flagged_until_it_starts() {
    let mut game = new_pilot();
    assert!(!game.first_bare_launch(), "a rookie launches shielded");
    start(&mut game, false);
    reach_and_end(&mut game, 2);
    assert!(!game.first_bare_launch(), "still a rookie");
    last_help(&mut game);
    start(&mut game, false);
    reach_and_end(&mut game, LAUNCH_SHIELD_SECTOR);
    // From the graduation's game over to the next NORMAL launch.
    assert!(game.first_bare_launch());
    let saved = game.progress.to_text();
    wait_over(&mut game);
    key(&mut game, Key::Left);
    assert!(game.cadet && !game.first_bare_launch(), "CADET picked");
    key(&mut game, Key::Right);
    assert!(game.first_bare_launch());
    // A reload before that launch keeps it ...
    let mut later = Game::new(false, 1, 0);
    later.load(|k| (k == PROGRESS_KEY).then(|| saved.clone()));
    assert!(later.first_bare_launch());
    // ... and it goes once that run starts, for good.
    start(&mut game, false);
    assert!(!game.rookie_run && !game.first_bare_launch());
    end_now(&mut game);
    assert!(!game.first_bare_launch());
    let saved = game.progress.to_text();
    let mut later = Game::new(false, 1, 0);
    later.load(|k| (k == PROGRESS_KEY).then(|| saved.clone()));
    assert!(!later.first_bare_launch());
}
