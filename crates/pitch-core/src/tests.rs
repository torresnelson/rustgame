//! Rules tests: the count, walks, sides, contact and flight, home runs,
//! fielding, turf, the teams, the season and whole computer games; then
//! ratings, fatigue, substitutions, errors, wild pitches, foul flies,
//! the retreat, the economy, custom clubs and the league.

use super::field::{
    Ball, Control, FENCE, Field, Flight, Holding, PITCHER, Runner, base_pos, base_toward,
};
use super::pitch::{
    BAT_HOME, CONTACT_WINDOW, PitchKind, SWING_TO_CONTACT, ZONE_HALF_W, contact, in_zone,
};
use super::roster::Club;
use super::season::{SERIES_WINS, Season, Stage, TEAM_COUNT};
use super::teams::TEAMS;
use super::*;

mod ratings;

const IDLE: Input = Input {
    stick: V2::ZERO,
    a: false,
    b: false,
    kind: None,
};

/// A game between two average clubs where the human bats first (and so
/// the away side waits for the human's pitches only in the bottom half),
/// with no errors or wild pitches to blur the rule under test.
fn batting_game() -> Ballgame {
    let mut game = Ballgame::with_clubs(
        [Club::average(), Club::average()],
        [true, false],
        INNINGS,
        7,
    );
    game.wild_odds = 0.0;
    game.field.error_odds = 0.0;
    game
}

/// A field with no errors.
fn sure_field() -> Field {
    let mut field = Field::new(false);
    field.error_odds = 0.0;
    field
}

/// Throw `kind` at `target` and play the pitch out; with `swing`, the
/// human presses swing on that pitch step. Returns the events.
fn pitch_to(game: &mut Ballgame, kind: PitchKind, target: V2, swing: Option<u32>) -> Vec<Event> {
    assert_eq!(game.phase, Phase::Windup);
    game.release(kind, target);
    let mut events = Vec::new();
    while game.phase == Phase::Flight {
        let next = game.pitch.map_or(0, |p| p.steps + 1);
        let input = Input {
            a: swing == Some(next),
            ..IDLE
        };
        events.push(game.step(input));
    }
    events
}

/// Step with no input until the phase is `Windup` again (or the game
/// or half ends); returns the events.
fn play_out(game: &mut Ballgame) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..5_000 {
        if game.phase == Phase::Windup || game.phase == Phase::Over {
            break;
        }
        events.push(game.step(IDLE));
    }
    events
}

/// The press step that meets a `kind` pitch perfectly on time.
fn on_time(kind: PitchKind) -> u32 {
    kind.steps() + 1 - SWING_TO_CONTACT as u32
}

const OUTSIDE: V2 = V2::new(1.8, 2.6);

#[test]
fn three_strikes_is_an_out() {
    let mut game = batting_game();
    for strike in 1..=3 {
        let events = pitch_to(&mut game, PitchKind::Fast, BAT_HOME, None);
        let call = if strike < 3 {
            Call::Strike
        } else {
            Call::StrikeOut
        };
        assert!(events.contains(&Event::Call(call)), "{events:?}");
        play_out(&mut game);
    }
    assert_eq!(game.outs, 1);
    assert_eq!((game.balls, game.strikes), (0, 0), "a new batter");
    assert_eq!(game.order[0], 1);
}

#[test]
fn a_swing_and_a_miss_is_a_strike_even_off_the_plate() {
    let mut game = batting_game();
    // Swinging far too late at a ball well outside.
    pitch_to(
        &mut game,
        PitchKind::Fast,
        OUTSIDE,
        Some(PitchKind::Fast.steps()),
    );
    assert_eq!(game.strikes, 1);
    play_out(&mut game);
    pitch_to(&mut game, PitchKind::Fast, OUTSIDE, None);
    assert_eq!(game.balls, 1);
}

#[test]
fn four_balls_walk_the_batter_and_force_the_runners() {
    let mut game = batting_game();
    game.field.runners = vec![Runner::on(1), Runner::on(2)];
    for ball in 1..=4 {
        let events = pitch_to(&mut game, PitchKind::Fast, OUTSIDE, None);
        let call = if ball < 4 { Call::Ball } else { Call::Walk };
        assert!(events.contains(&Event::Call(call)), "{events:?}");
        play_out(&mut game);
    }
    assert!((1..=3).all(|b| game.field.standing(b)), "bases loaded");
    assert_eq!(game.score(0), 0);
    // With the bases loaded a walk forces a run in.
    for _ in 0..4 {
        pitch_to(&mut game, PitchKind::Fast, OUTSIDE, None);
        play_out(&mut game);
    }
    assert_eq!(game.score(0), 1);
    assert!((1..=3).all(|b| game.field.standing(b)));
    assert_eq!(game.field.runners.len(), 3);
}

#[test]
fn a_walk_moves_only_forced_runners() {
    let mut game = batting_game();
    game.field.runners = vec![Runner::on(3)];
    game.walk();
    assert!(game.field.standing(1) && game.field.standing(3));
    assert!(!game.field.standing(2));
    assert_eq!(game.score(0), 0);
}

#[test]
fn three_outs_switch_sides() {
    let mut game = batting_game();
    game.outs = 2;
    game.field.runners = vec![Runner::on(2)];
    game.strikes = 2;
    pitch_to(&mut game, PitchKind::Fast, BAT_HOME, None);
    let events = play_out(&mut game);
    assert!(events.contains(&Event::HalfInning), "{events:?}");
    assert_eq!((game.inning, game.half, game.outs), (1, 1, 0));
    assert!(game.field.runners.is_empty(), "the bases are cleared");
    assert_eq!(game.runs, [vec![0], vec![0]]);
    // Three more outs: the second inning's top.
    game.outs = 2;
    game.strikes = 2;
    // The human pitches now: a strike down the middle.
    let mut swung = false;
    for _ in 0..2_000 {
        if game.half == 0 {
            break;
        }
        if game.phase == Phase::Windup {
            game.release(PitchKind::Fast, BAT_HOME);
        }
        swung |= game.batter.swing.is_some();
        game.step(IDLE);
    }
    assert_eq!((game.inning, game.half), (2, 0), "swung: {swung}");
}

#[test]
fn a_pitch_crosses_where_it_was_aimed_and_aftertouch_moves_it() {
    for kind in PitchKind::ALL {
        let target = V2::new(0.4, 2.2);
        let mut pitch = Pitch::thrown(kind, target);
        assert!((pitch.crossing() - target).length() < 1e-3, "{kind:?}");
        let mut steps = 0;
        while !pitch.step(V2::new(1.0, 0.0)) {
            steps += 1;
        }
        assert_eq!(steps + 1, kind.steps());
        assert!(pitch.pos.x > target.x + 0.3, "{kind:?}: {:?}", pitch.pos);
    }
    // The curve bends: halfway it is off the straight line to the target.
    let target = V2::new(0.0, 2.6);
    let mut curve = Pitch::thrown(PitchKind::Curve, target);
    for _ in 0..PitchKind::Curve.steps() / 2 {
        curve.step(V2::ZERO);
    }
    let straight = pitch::RELEASE.lerp(target, 0.5);
    assert!((curve.pos - straight).length() > 0.25, "{:?}", curve.pos);
    assert!(in_zone(target) && !in_zone(V2::new(ZONE_HALF_W + 0.1, 2.6)));
}

#[test]
fn timing_steers_the_ball_and_the_window_is_narrow() {
    let early = contact(3, BAT_HOME, BAT_HOME).unwrap();
    let late = contact(-3, BAT_HOME, BAT_HOME).unwrap();
    assert!(
        early.spray > 0.3 && late.spray < -0.3,
        "early pulls, late pushes"
    );
    assert!(!early.foul && !late.foul);
    assert!(contact(CONTACT_WINDOW, BAT_HOME, BAT_HOME).unwrap().foul);
    assert_eq!(contact(CONTACT_WINDOW + 1, BAT_HOME, BAT_HOME), None);
    assert_eq!(contact(0, BAT_HOME + V2::new(1.0, 0.0), BAT_HOME), None);
    // Over the ball beats it into the ground; under it lifts it.
    let low = contact(0, BAT_HOME + V2::new(0.0, -0.8), BAT_HOME).unwrap();
    let high = contact(0, BAT_HOME + V2::new(0.0, 0.8), BAT_HOME).unwrap();
    assert!(low.launch < 0.05 && high.launch > 0.8);
}

/// Fly a ball until it stops, leaves the park or `steps` pass:
/// whether it went out, and where it first came down.
fn fly(mut ball: Ball, turf: bool, steps: u32) -> (bool, Option<V2>) {
    let mut landed = None;
    for _ in 0..steps {
        match ball.fly(turf) {
            Flight::Gone => return (true, landed),
            Flight::Ground if landed.is_none() => landed = Some(ball.pos),
            _ => {}
        }
    }
    (false, landed)
}

#[test]
fn a_perfectly_timed_swing_on_a_centred_pitch_goes_far() {
    let hit = contact(0, BAT_HOME, BAT_HOME).unwrap();
    assert!((hit.power - 1.0).abs() < 1e-6);
    assert!(hit.spray.abs() < 1e-6 && !hit.foul);
    let (gone, _) = fly(Ball::hit(hit.speed, hit.launch, hit.spray), false, 600);
    assert!(gone, "over the fence");
    // A weak, late swing does not.
    let weak = contact(-4, BAT_HOME + V2::new(0.6, 0.0), BAT_HOME).unwrap();
    let (gone, landed) = fly(Ball::hit(weak.speed, weak.launch, weak.spray), false, 600);
    assert!(!gone && landed.unwrap().length() < FENCE * 0.8);
}

#[test]
fn a_ball_over_the_fence_is_a_home_run_that_scores_all_runners() {
    let mut game = batting_game();
    game.field.runners = vec![Runner::on(1), Runner::on(2), Runner::on(3)];
    let kind = PitchKind::Fast;
    pitch_to(&mut game, kind, BAT_HOME, Some(on_time(kind)));
    assert_eq!(game.phase, Phase::Play);
    let events = play_out(&mut game);
    assert!(events.contains(&Event::Call(Call::GrandSlam)), "{events:?}");
    assert_eq!(game.score(0), 4);
    assert_eq!(game.hits[0], 1);
    assert!(game.field.runners.is_empty());
    assert_eq!(game.outs, 0);
    // With nobody on, a plain home run.
    let mut game = batting_game();
    pitch_to(&mut game, kind, BAT_HOME, Some(on_time(kind)));
    let events = play_out(&mut game);
    assert!(events.contains(&Event::Call(Call::HomeRun)));
    assert_eq!(game.score(0), 1);
}

#[test]
fn a_routine_grounder_to_the_left_side_is_an_out_at_first() {
    let mut field = sure_field();
    // Hard on the ground towards the shortstop.
    field.start_play(Ball::hit(2.6, -0.05, 0.2), false);
    let mut outs = Vec::new();
    for _ in 0..600 {
        let control = Control {
            cpu_fields: true,
            ..Control::default()
        };
        outs.extend(
            field
                .step(control)
                .into_iter()
                .filter(|e| matches!(e, FieldEvent::Out { .. })),
        );
        if field.done() {
            break;
        }
    }
    assert_eq!(
        outs,
        [FieldEvent::Out {
            batter: true,
            forced: true
        }]
    );
    assert!(field.runners.is_empty());
}

#[test]
fn a_fly_caught_is_an_out_and_the_runners_go_back() {
    let mut field = sure_field();
    field.runners = vec![Runner::on(1)];
    // A high fly straight at the centre fielder.
    field.start_play(Ball::hit(2.8, 0.9, 0.0), true);
    let mut caught = None;
    for _ in 0..600 {
        let control = Control {
            cpu_fields: true,
            go: true,
            ..Control::default()
        };
        for event in field.step(control) {
            if let FieldEvent::Caught { fly: true } = event {
                caught = Some(field.active());
            }
        }
        if field.done() {
            break;
        }
    }
    assert!(caught.is_some(), "caught on the fly");
    assert!(!field.runners.iter().any(|r| r.batter), "the batter is out");
    assert!(field.runners.iter().all(|r| r.start == 1));
}

#[test]
fn a_fielder_on_a_base_with_the_ball_forces_the_runner() {
    let mut field = sure_field();
    field.runners = vec![Runner::on(1)];
    field.start_play(Ball::hit(2.0, -0.1, 0.0), false);
    // The second baseman already has the ball on the bag.
    field.fielders[3] = base_pos(2);
    field.holding = Holding::Held(3);
    let events = field.step(Control {
        cpu_fields: true,
        ..Control::default()
    });
    assert!(events.contains(&FieldEvent::Out {
        batter: false,
        forced: true
    }));
}

#[test]
fn the_stick_picks_the_base_to_throw_to() {
    assert_eq!(base_toward(V2::new(1.0, 0.2)), Some(1));
    assert_eq!(base_toward(V2::new(0.1, 1.0)), Some(2));
    assert_eq!(base_toward(V2::new(-1.0, 0.0)), Some(3));
    assert_eq!(base_toward(V2::new(0.0, -1.0)), Some(0));
    assert_eq!(base_toward(V2::ZERO), None);
}

#[test]
fn grounders_run_faster_and_further_on_turf() {
    let grounder = Ball::hit(2.4, -0.05, 0.1);
    let mut grass = grounder;
    let mut turf = grounder;
    for _ in 0..90 {
        grass.fly(false);
        turf.fly(true);
    }
    assert!(turf.vel.length() > grass.vel.length() + 0.4);
    assert!(turf.pos.length() > grass.pos.length() + 20.0);
    // The teams' parks: some turf, mostly grass.
    let turf_parks = TEAMS.iter().filter(|t| t.turf).count();
    assert!((2..=5).contains(&turf_parks));
    let game = Ballgame::new(0, 3, Some(0), 1);
    assert!(game.field.turf, "the home team's park");
}

#[test]
fn a_team_name_list_has_15_unique_original_names() {
    const CITIES: [&str; 15] = [
        "BALTIMORE",
        "BOSTON",
        "NEW YORK",
        "TAMPA BAY",
        "TORONTO",
        "CHICAGO",
        "CLEVELAND",
        "DETROIT",
        "KANSAS CITY",
        "MINNESOTA",
        "HOUSTON",
        "LOS ANGELES",
        "SACRAMENTO",
        "SEATTLE",
        "TEXAS",
    ];
    // Nicknames of real major league clubs, past and present, and a few
    // well-known minor league ones; none may be used.
    const TAKEN: [&str; 40] = [
        "ORIOLES",
        "RED SOX",
        "YANKEES",
        "RAYS",
        "DEVIL RAYS",
        "BLUE JAYS",
        "WHITE SOX",
        "GUARDIANS",
        "INDIANS",
        "TIGERS",
        "ROYALS",
        "TWINS",
        "ASTROS",
        "ANGELS",
        "ATHLETICS",
        "MARINERS",
        "RANGERS",
        "METS",
        "CUBS",
        "DODGERS",
        "GIANTS",
        "PADRES",
        "BRAVES",
        "MARLINS",
        "PHILLIES",
        "NATIONALS",
        "PIRATES",
        "REDS",
        "BREWERS",
        "CARDINALS",
        "ROCKIES",
        "DIAMONDBACKS",
        "SENATORS",
        "PILOTS",
        "COLT .45S",
        "RIVER CATS",
        "MUD HENS",
        "BULLS",
        "SOLONS",
        "SOUNDS",
    ];
    assert_eq!(TEAMS.len(), 15);
    for (i, team) in TEAMS.iter().enumerate() {
        assert_eq!(team.city, CITIES[i]);
        assert!(!TAKEN.contains(&team.name), "{}", team.name);
        assert_eq!(team.code.len(), 3);
        for other in &TEAMS[i + 1..] {
            assert_ne!(team.name, other.name);
            assert_ne!(team.code, other.code);
            assert_ne!(team.full_name(), other.full_name());
        }
        let ascii = |s: &str| s.chars().all(|c| c.is_ascii_uppercase() || c == ' ');
        assert!(ascii(team.city) && ascii(team.name) && ascii(team.code));
    }
}

#[test]
fn computer_games_always_finish() {
    for seed in 0..6 {
        let mut game = Ballgame::new(seed as usize, 14 - seed as usize, None, seed);
        let mut steps = 0;
        while game.phase != Phase::Over {
            game.step(IDLE);
            steps += 1;
            assert!(steps < 200_000, "seed {seed} stalls in {:?}", game.phase);
        }
        assert!(game.inning >= INNINGS);
        assert_eq!(game.runs[0].len() as u32, game.inning);
        if game.winner().is_some() {
            assert_ne!(game.score(0), game.score(1));
        } else {
            assert_eq!(game.inning, MAX_INNINGS);
        }
        let hits: u32 = game.hits.iter().sum();
        assert!(hits > 0, "seed {seed}: someone hits");
    }
}

#[test]
fn the_home_team_skips_its_last_turn_with_the_lead_and_walks_off() {
    let mut game = batting_game();
    game.inning = INNINGS;
    game.runs = [vec![0, 0, 0], vec![1, 0]];
    game.outs = 2;
    game.strikes = 2;
    pitch_to(&mut game, PitchKind::Fast, BAT_HOME, None);
    let events = play_out(&mut game);
    assert!(events.contains(&Event::Over));
    assert_eq!(game.winner(), Some(1));
    // A walk-off: the home team takes the lead in the last inning.
    let mut game = Ballgame::new(0, 1, Some(1), 7);
    game.wild_odds = 0.0;
    game.inning = INNINGS;
    game.half = 1;
    game.runs = [vec![0, 0, 0], vec![0, 0, 0]];
    game.field.runners = vec![Runner::on(1), Runner::on(2), Runner::on(3)];
    game.begin_pitch();
    game.balls = 3;
    game.cpu.pitch = None;
    game.release(PitchKind::Fast, OUTSIDE);
    let events = play_out(&mut game);
    assert!(events.contains(&Event::Over), "{events:?}");
    assert_eq!(game.winner(), Some(1), "a run walked in wins it");
    assert_eq!(game.score(1), 1);
}

#[test]
fn the_human_picks_the_pitch_and_aims_it() {
    let mut game = Ballgame::new(0, 1, Some(1), 3);
    assert!(game.human_fields());
    game.step(Input {
        kind: Some(PitchKind::Change),
        ..IDLE
    });
    assert_eq!(game.kind, PitchKind::Change);
    game.step(Input { b: true, ..IDLE });
    assert_eq!(game.kind, PitchKind::Fast, "B cycles the pitches");
    for _ in 0..10 {
        game.step(Input {
            stick: V2::new(1.0, 0.0),
            ..IDLE
        });
    }
    assert!(game.aim.x > 0.5);
    game.step(Input { a: true, ..IDLE });
    assert_eq!(game.phase, Phase::Flight);
    assert_eq!(game.take_sounds(), [Sound::Pitch]);
}

#[test]
fn a_runner_sent_to_steal_runs_with_the_pitch() {
    let mut game = batting_game();
    game.field.runners = vec![Runner::on(1)];
    game.step(Input { b: true, ..IDLE });
    assert!(game.steal);
    pitch_to(&mut game, PitchKind::Change, OUTSIDE, None);
    assert_eq!(game.phase, Phase::Play, "the catcher has a throw to make");
    play_out(&mut game);
    let out = game.outs == 1;
    let stole = game.field.standing(2);
    assert!(out != stole, "out or safe at second");
    assert_eq!(game.balls, 1, "the pitch still counts");
}

#[test]
fn the_season_schedule_standings_and_playoffs() {
    let season = Season::new(4, 9);
    assert_eq!(season.schedule.len(), TEAM_COUNT - 1);
    assert!(!season.schedule.contains(&4));
    let mut sorted = season.schedule.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), TEAM_COUNT - 1, "each rival once");
    // Winning every game: first place and a semifinal against fourth.
    let mut champ = season.clone();
    for _ in 0..TEAM_COUNT - 1 {
        assert_eq!(champ.stage, Stage::Regular);
        champ.record(true);
    }
    assert_eq!(champ.wins[4], 14);
    assert_eq!(champ.place(), 1);
    let fourth = champ.standings()[3];
    assert_eq!(champ.stage, Stage::Semi { rival: fourth });
    let played: u32 = champ.wins.iter().sum();
    assert_eq!(
        played,
        champ.losses.iter().sum::<u32>(),
        "every game has a loser"
    );
    // Saved and loaded, it is the same season.
    assert_eq!(Season::load(&champ.save()), Some(champ.clone()));
    assert_eq!(Season::load("not a season"), None);
    // Losing every game: out of the playoffs.
    let mut last = season.clone();
    for _ in 0..TEAM_COUNT - 1 {
        last.record(false);
    }
    assert_eq!(last.stage, Stage::Out);
    assert!(last.finished());
    assert_eq!(last.rival(), None);
}

#[test]
fn the_final_series_goes_to_the_first_to_two_wins() {
    let mut season = Season::new(0, 3);
    for _ in 0..TEAM_COUNT - 1 {
        season.record(true);
    }
    season.record(true);
    let Stage::Final { rival, .. } = season.stage else {
        panic!("{:?}", season.stage);
    };
    assert_ne!(rival, 0);
    assert!(season.standings()[..4].contains(&rival));
    assert_eq!(SERIES_WINS, 2);
    let mut won = season.clone();
    won.record(true);
    won.record(false);
    assert!(matches!(
        won.stage,
        Stage::Final {
            won: 1,
            lost: 1,
            ..
        }
    ));
    won.record(true);
    assert_eq!(won.stage, Stage::Champion);
    let mut lost = season.clone();
    lost.record(false);
    lost.record(false);
    assert_eq!(lost.stage, Stage::Out);
    // A semifinal lost ends the season too.
    let mut semi = Season::new(0, 3);
    for _ in 0..TEAM_COUNT - 1 {
        semi.record(true);
    }
    semi.record(false);
    assert_eq!(semi.stage, Stage::Out);
}

#[test]
fn the_pitcher_holds_the_ball_between_pitches() {
    let game = batting_game();
    assert_eq!(game.field.holding, Holding::Held(PITCHER));
    assert!(!game.in_field);
}
