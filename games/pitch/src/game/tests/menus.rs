//! The custom teams, the letter picker, the roster card, the bullpen and
//! bench, the innings option, the league and the saves.

use super::*;
use pitch_core::roster::{LETTERS, LEVEL_MAX, START_MONEY, STARTER};

/// The centre of the menu button `action` on the screen shown.
fn spot(game: &Game, layout: &Layout, action: &str) -> (i32, i32) {
    let item = game
        .items(layout.view)
        .into_iter()
        .find(|it| it.action == action)
        .unwrap_or_else(|| panic!("no {action} on {:?}", game.phase));
    center(item.rect)
}

fn tap(game: &mut Game, layout: &Layout, action: &str) -> Outcome {
    let at = spot(game, layout, action);
    press(game, layout, ONE, at)
}

/// Move the keys' pick to letter `c` in the picker and press A.
fn type_letter(game: &mut Game, c: char) {
    let target = LETTERS.find(c).unwrap();
    while game.focus != target {
        let k = if game.focus < target {
            Key::Right
        } else {
            Key::Left
        };
        key(game, k);
    }
    key(game, Key::A);
}

#[test]
fn the_letter_picker_names_a_team_by_keys_and_by_taps() {
    let mut game = game();
    key(&mut game, Key::Teams);
    assert_eq!(game.phase, Phase::Teams);
    key(&mut game, Key::A);
    assert_eq!((game.phase, game.slot), (Phase::Builder, 0));
    // The keys: city is the first line.
    key(&mut game, Key::A);
    assert_eq!(game.phase, Phase::Picker);
    assert_eq!(game.picker.as_ref().unwrap().text, "HOMETOWN");
    for _ in 0..20 {
        key(&mut game, Key::Back);
    }
    assert_eq!(game.picker.as_ref().unwrap().text, "");
    for c in "OAK BAY".chars() {
        type_letter(&mut game, c);
    }
    assert_eq!(key(&mut game, Key::Enter), Outcome::Save);
    assert_eq!(game.phase, Phase::Builder);
    assert_eq!(game.customs[0].city, "OAK BAY");
    // Taps: the nickname, two letters off and an S on, then OK.
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 2, 0, None);
        key(&mut game, Key::Teams);
        tap(&mut game, &layout, "club2");
        tap(&mut game, &layout, "name");
        assert_eq!(game.picker.as_ref().unwrap().text, "DREAMERS");
        tap(&mut game, &layout, "k39");
        tap(&mut game, &layout, "k39");
        tap(&mut game, &layout, "k18");
        assert_eq!(game.picker.as_ref().unwrap().text, "DREAMES");
        assert_eq!(tap(&mut game, &layout, "ok"), Outcome::Save);
        assert_eq!(game.customs[2].name, "DREAMES");
        assert_eq!(game.customs[2].code, "DRE");
        // A blank name will not do; a long one stops at the limit.
        tap(&mut game, &layout, "name");
        for _ in 0..12 {
            tap(&mut game, &layout, "k39");
        }
        tap(&mut game, &layout, "ok");
        assert_eq!(game.customs[2].name, "DREAMES", "kept");
        assert!(game.take_sounds().contains(&"nope"));
        tap(&mut game, &layout, "name");
        for _ in 0..20 {
            tap(&mut game, &layout, "k0");
        }
        assert_eq!(game.picker.as_ref().unwrap().text.len(), roster::TEAM_LEN);
        tap(&mut game, &layout, "cancel");
        assert_eq!(game.phase, Phase::Builder);
        assert_eq!(game.customs[2].name, "DREAMES", "cancel keeps it");
    }
}

#[test]
fn the_builder_dresses_the_team_and_the_roster_buys_ratings() {
    let layout = landscape();
    let mut game = game();
    key(&mut game, Key::Teams);
    tap(&mut game, &layout, "club1");
    let kit = game.customs[1].kit;
    tap(&mut game, &layout, "jersey+");
    assert_ne!(game.customs[1].kit[0], kit[0]);
    for _ in 0..40 {
        tap(&mut game, &layout, "trim-");
        let kit = game.customs[1].kit;
        assert_ne!(kit[0], kit[1], "never one colour");
    }
    let turf = game.customs[1].turf;
    tap(&mut game, &layout, "park");
    assert_ne!(game.customs[1].turf, turf);
    // The roster card: buy a level of power for the first player.
    tap(&mut game, &layout, "roster");
    assert_eq!((game.phase, game.card), (Phase::Roster, 0));
    let before = game.customs[1].players[0].levels[1];
    let money = game.customs[1].money;
    assert_eq!(money, START_MONEY);
    game.take_sounds();
    assert_eq!(tap(&mut game, &layout, "up1"), Outcome::Save);
    assert_eq!(game.customs[1].players[0].levels[1], before + 1);
    assert!(game.customs[1].money < money);
    assert_eq!(game.take_sounds(), ["cash"]);
    // Broke: the buttons go dead.
    game.customs[1].money = 0;
    let items = game.items(layout.view);
    assert!(
        items
            .iter()
            .filter(|i| i.action.starts_with("up"))
            .all(|i| !i.live)
    );
    tap(&mut game, &layout, "up0");
    assert_eq!(game.customs[1].money, 0);
    // At the top: MAX.
    game.customs[1].money = 5_000;
    game.customs[1].players[0].levels[2] = LEVEL_MAX;
    let up2 = game
        .items(layout.view)
        .into_iter()
        .find(|i| i.action == "up2");
    assert_eq!(
        up2.map(|i| (i.text, i.live)),
        Some(("MAX".to_string(), false))
    );
    // Right turns the card; MOVE UP swaps with the player above.
    key(&mut game, Key::Right);
    assert_eq!(game.card, 1);
    let second = game.customs[1].players[1].name.clone();
    assert_eq!(tap(&mut game, &layout, "moveup"), Outcome::Save);
    assert_eq!(game.card, 0);
    assert_eq!(game.customs[1].players[0].name, second);
    // A pitcher's card shows pitching ratings; he cannot bat up.
    game.card = STARTER;
    let items = game.items(layout.view);
    assert!(!items.iter().find(|i| i.action == "moveup").unwrap().live);
    // Rename a player, then back out to the teams.
    tap(&mut game, &layout, "rename");
    assert_eq!(game.phase, Phase::Picker);
    tap(&mut game, &layout, "k25");
    tap(&mut game, &layout, "ok");
    assert_eq!(game.phase, Phase::Roster);
    assert!(game.customs[1].players[STARTER].name.ends_with('Z'));
    assert_eq!(key(&mut game, Key::B), Outcome::Save);
    assert_eq!(game.phase, Phase::Builder);
    key(&mut game, Key::Escape);
    assert_eq!(game.phase, Phase::Teams);
    key(&mut game, Key::Menu);
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn a_custom_team_plays_a_quick_game_and_earns_money() {
    let mut game = game();
    game.customs[0].name = "OTTERS".to_string();
    game.customs[0].code = roster::code_for("OTTERS");
    game.you = Pick::Custom(0);
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.ballgame.clubs[0].name, "OTTERS");
    game.ballgame.runs[0][0] = 6;
    let outcomes = play_to_the_end(&mut game);
    assert!(outcomes.contains(&Outcome::Save), "the money is kept");
    assert!(game.customs[0].money > START_MONEY);
    assert_eq!(game.earned.len(), 1);
    draw_both(&game);
    // Saved and loaded, the team and its money come back.
    let again = Game::new(false, 1, 0, None).with_saves(Some(game.teams_text()), None, None);
    assert_eq!(again.customs, game.customs);
}

#[test]
fn the_bullpen_and_the_bench_between_batters() {
    let layout = portrait();
    // Pitching: L opens the bullpen, A sends in the first reliever.
    let mut game = playing();
    game.ballgame = Ballgame::new(2, 1, Some(1), 5);
    game.side = 1;
    key(&mut game, Key::Lineup);
    assert_eq!(game.phase, Phase::Subs);
    assert_eq!(game.sub_slots(), [STARTER + 1, STARTER + 2]);
    draw_both(&game);
    key(&mut game, Key::A);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.ballgame.pitcher[1], STARTER + 1);
    assert!(game.take_sounds().contains(&"change"));
    // Batting: the SUB button opens the bench; a tap sends a hitter up.
    let mut game = playing();
    press(&mut game, &layout, ONE, center(layout.sub.rect));
    assert_eq!(game.phase, Phase::Subs);
    tap(&mut game, &layout, "sub1");
    let place = game.ballgame.order[0] as usize;
    assert_eq!(game.ballgame.lineup[0][place], 10);
    assert_eq!(game.phase, Phase::Playing);
    // Mid count: nobody can come in; the pause button goes back.
    let mut game = playing();
    game.ballgame.balls = 1;
    key(&mut game, Key::Lineup);
    assert!(game.sub_slots().is_empty());
    let items = game.items(layout.view);
    assert_eq!(items.len(), 1, "only BACK");
    draw_both(&game);
    let steps = game.ballgame.phase_steps;
    game.step(NO_KEYS);
    assert_eq!(game.ballgame.phase_steps, steps, "the game waits");
    press(&mut game, &layout, ONE, center(layout.pause.rect));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn the_innings_option_cycles_and_is_saved() {
    let mut game = game();
    assert_eq!(game.innings, 3);
    assert_eq!(key(&mut game, Key::Innings), Outcome::Save);
    assert_eq!(game.innings, 5);
    let layout = landscape();
    press(&mut game, &layout, ONE, menu_button(&layout, "innings"));
    assert_eq!(game.innings, 9);
    key(&mut game, Key::Enter);
    assert_eq!(game.ballgame.innings, 9);
    let again = Game::new(false, 1, 0, None).with_saves(None, None, Some(game.options_text()));
    assert_eq!(again.innings, 9);
    key(&mut game, Key::Pause);
    key(&mut game, Key::Menu);
    key(&mut game, Key::Innings);
    assert_eq!(game.innings, 3, "round again");
}

#[test]
fn a_league_is_set_up_played_and_saved() {
    let layout = landscape();
    let mut game = game();
    key(&mut game, Key::Three);
    assert_eq!(game.mode, Mode::League);
    draw_both(&game);
    // No league yet: PLAY opens the setup.
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Setup);
    assert_eq!(game.setup.len(), 4);
    for _ in 0..5 {
        tap(&mut game, &layout, "count+");
    }
    assert_eq!(game.setup.len(), 6);
    draw_both(&game);
    for _ in 0..5 {
        tap(&mut game, &layout, "count-");
    }
    assert_eq!(game.setup.len(), 2);
    tap(&mut game, &layout, "count+");
    for _ in 0..30 {
        tap(&mut game, &layout, "pick1+");
        let picks: Vec<Pick> = game.setup.iter().map(|s| s.0).collect();
        assert!(
            picks
                .iter()
                .enumerate()
                .all(|(i, p)| !picks[i + 1..].contains(p))
        );
    }
    tap(&mut game, &layout, "who2");
    assert!(game.setup[2].1, "a second human");
    tap(&mut game, &layout, "who2");
    tap(&mut game, &layout, "meet+");
    assert_eq!(game.meetings, 3);
    assert_eq!(tap(&mut game, &layout, "start"), Outcome::Save);
    assert_eq!(game.phase, Phase::League);
    let league = game.league.clone().unwrap();
    assert_eq!(league.entries.len(), 3);
    assert_eq!(league.schedule.len(), 9);
    assert!(league.next_has_human(), "CPU games are played already");
    draw_both(&game);
    // PLAY: the human's league game; played out, it counts.
    let played = league.played();
    tap(&mut game, &layout, "go");
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.ballgame.humans.contains(&true));
    let outcomes = play_to_the_end(&mut game);
    assert!(outcomes.contains(&Outcome::Save));
    let league = game.league.as_ref().unwrap();
    assert!(league.played() > played);
    for _ in 0..RESTART_STEPS {
        game.step(NO_KEYS);
    }
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::League, "back to the table");
    // Saved and loaded, the same league.
    let text = game.league_text();
    let again = Game::new(false, 3, 0, None).with_saves(None, Some(text), None);
    assert_eq!(again.league, game.league);
    assert_eq!(again.mode, Mode::League);
}

#[test]
fn two_humans_share_a_league_game_by_halves() {
    let mut game = game();
    game.setup = vec![(Pick::Builtin(0), true), (Pick::Builtin(1), true)];
    game.mode = Mode::League;
    game.phase = Phase::Setup;
    let layout = landscape();
    tap(&mut game, &layout, "start");
    tap(&mut game, &layout, "go");
    assert_eq!(game.ballgame.humans, [true, true]);
    assert!(game.ballgame.human_bats() && !game.ballgame.human_fields());
    draw_both(&game);
    // Three quick outs: the banner hands the device over.
    game.ballgame.outs = 2;
    game.ballgame.strikes = 2;
    game.ballgame.release(PitchKind::Fast, BAT_HOME);
    for _ in 0..400 {
        game.step(NO_KEYS);
        if game.ballgame.half == 1 {
            break;
        }
    }
    let banner = game.banner.as_ref().unwrap().0.clone();
    assert!(banner.ends_with("BATS"), "{banner}");
    assert!(drawable(&banner));
}

#[test]
fn old_or_damaged_saves_reset_cleanly() {
    let game = Game::new(false, 1, 0, Some("old season".to_string())).with_saves(
        Some("pitch teams v0\n???".to_string()),
        Some("L9|nonsense".to_string()),
        Some("innings 7".to_string()),
    );
    assert_eq!(game.customs, roster::load_customs(None));
    assert_eq!(game.league, None);
    assert_eq!(game.season, None);
    assert_eq!(game.innings, 3);
    assert_eq!(game.mode, Mode::Quick);
}
