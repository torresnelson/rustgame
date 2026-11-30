//! Ratings, fatigue, substitutions, errors, wild pitches, foul flies,
//! the retreat, the economy, custom clubs and the league.

use super::*;
use crate::field::{Control, error_chance};
use crate::league::{League, MAX_CLUBS, MAX_MEETINGS, MIN_CLUBS, Pick, schedule};
use crate::pitch::{Arm, Bat, Pitch, contact_by, fatigue};
use crate::roster::{
    CUSTOM_CLUBS, LETTERS, LEVEL_AVG, LEVEL_MAX, LEVEL_MIN, NAME_LEN, ROSTER, Role, STARTER,
    UpgradeError, load_customs, save_customs, upgrade_cost,
};

/// Fly a hit until it lands: how far from home it came down (or 999
/// for over the fence).
fn carry(speed: f32, launch: f32) -> f32 {
    let mut ball = Ball::hit(speed, launch, 0.0);
    for _ in 0..2_000 {
        match ball.fly(false) {
            Flight::Gone => return 999.0,
            Flight::Ground => return ball.pos.length(),
            _ => {}
        }
    }
    ball.pos.length()
}

#[test]
fn a_higher_contact_rating_widens_the_hit_window() {
    let (low, mid, high) = (Bat::of(1, 5), Bat::of(5, 5), Bat::of(9, 5));
    assert!(low.window < mid.window && mid.window < high.window);
    assert_eq!(mid.window, CONTACT_WINDOW, "average is the old window");
    let late = -(CONTACT_WINDOW + 1);
    assert_eq!(contact_by(late, BAT_HOME, BAT_HOME, mid), None);
    assert!(contact_by(late, BAT_HOME, BAT_HOME, high).is_some());
    assert_eq!(contact_by(-high.window, BAT_HOME, BAT_HOME, low), None);
}

#[test]
fn more_power_sends_the_ball_further() {
    let weak = contact_by(1, BAT_HOME, BAT_HOME, Bat::of(5, 1)).unwrap();
    let strong = contact_by(1, BAT_HOME, BAT_HOME, Bat::of(5, 9)).unwrap();
    assert!(strong.speed > weak.speed + 0.3);
    let half = contact_by(3, BAT_HOME, BAT_HOME, Bat::of(5, 1)).unwrap();
    let half_strong = contact_by(3, BAT_HOME, BAT_HOME, Bat::of(5, 9)).unwrap();
    assert!(carry(half_strong.speed, half_strong.launch) > carry(half.speed, half.launch) + 15.0);
}

#[test]
fn velocity_and_break_shape_the_pitch_and_a_tired_pitcher_loses_them() {
    let fast = Arm::of([9, 5, 5, 5], 0.0);
    let slow = Arm::of([1, 5, 5, 5], 0.0);
    for kind in PitchKind::ALL {
        assert!(fast.steps(kind) < Arm::AVERAGE.steps(kind));
        assert!(slow.steps(kind) > Arm::AVERAGE.steps(kind));
        assert_eq!(Arm::AVERAGE.steps(kind), kind.steps());
        // Still crossing where it was aimed.
        let pitch = Pitch::thrown_by(kind, BAT_HOME, fast);
        assert!((pitch.crossing() - BAT_HOME).length() < 1e-3);
    }
    // More break bends the curve further off the straight line.
    let bend = |level: u8| {
        let mut p = Pitch::thrown_by(PitchKind::Curve, BAT_HOME, Arm::of([5, level, 5, 5], 0.0));
        for _ in 0..p.total / 2 {
            p.step(V2::ZERO);
        }
        (p.pos - pitch::RELEASE.lerp(BAT_HOME, 0.5)).length()
    };
    assert!(bend(9) > bend(5) && bend(5) > bend(1));
    // Fatigue: fresh for a while, then velocity, break and control go.
    assert_eq!(fatigue(5, 0), 0.0);
    assert_eq!(fatigue(5, 40), 0.0);
    assert!(fatigue(5, 55) > 0.4 && fatigue(5, 55) < 0.6);
    assert_eq!(fatigue(5, 500), 1.0);
    assert!(fatigue(9, 60) < fatigue(1, 60), "stamina keeps him fresh");
    let fresh = Arm::of([7, 7, 7, 5], 0.0);
    let tired = Arm::of([7, 7, 7, 5], 1.0);
    assert!(tired.velocity < fresh.velocity && tired.bend < fresh.bend);
    assert!(tired.control < fresh.control);
    assert!(tired.steps(PitchKind::Fast) > fresh.steps(PitchKind::Fast));
    assert!(tired.scatter() > fresh.scatter());
    // In a game the pitch count wears the pitcher down.
    let mut game = batting_game();
    let before = game.arm();
    for _ in 0..3 {
        pitch_to(&mut game, PitchKind::Fast, BAT_HOME, None);
        play_out(&mut game);
    }
    assert_eq!(game.pitches[1], 3);
    game.pitches[1] = 90;
    assert!(game.arm().velocity < before.velocity);
    game.release(PitchKind::Fast, BAT_HOME);
    assert!(game.pitch.unwrap().total > PitchKind::Fast.steps());
}

#[test]
fn speed_and_fielding_ratings_change_the_running_and_the_range() {
    assert!(runner_speed(9) > runner_speed(5) && runner_speed(5) > runner_speed(1));
    assert_eq!(runner_speed(LEVEL_AVG), field::RUN_SPEED);
    let mut field = sure_field();
    field.batter_speed = runner_speed(9);
    field.start_play(Ball::hit(2.0, -0.1, 0.0), false);
    assert_eq!(field.runners[0].speed, runner_speed(9));
    let mut glove = sure_field();
    glove.set_skills([9; 9]);
    let mut stone = sure_field();
    stone.set_skills([1; 9]);
    assert!(glove.range[SHORT_STOP] > stone.range[SHORT_STOP]);
    assert!(glove.arm[SHORT_STOP] > stone.arm[SHORT_STOP]);
    let path = Field::new(false).path();
    let far = V2::new(-30.0, 134.0);
    let quick = Field::intercept_at(&path, far, glove.range[SHORT_STOP]);
    let slow = Field::intercept_at(&path, far, stone.range[SHORT_STOP]);
    assert!(quick.1 <= slow.1);
    assert!(error_chance(1, false) > error_chance(5, false));
    assert!(error_chance(5, false) > error_chance(9, false));
    assert!(error_chance(9, true) > 0.0);
}

const SHORT_STOP: usize = field::SHORT;

#[test]
fn upgrade_cost_rises_and_caps() {
    let mut last = 0;
    for level in LEVEL_MIN..LEVEL_MAX {
        let cost = upgrade_cost(level).unwrap();
        assert!(cost > last, "level {level}");
        last = cost;
    }
    assert_eq!(upgrade_cost(LEVEL_MAX), None);
    let mut club = Club::custom(0);
    club.money = 1_000;
    let level = club.players[2].levels[1];
    let cost = upgrade_cost(level).unwrap();
    assert_eq!(club.upgrade(2, 1), Ok(cost));
    assert_eq!(club.players[2].levels[1], level + 1);
    assert_eq!(club.money, 1_000 - cost);
    club.players[2].levels[1] = LEVEL_MAX;
    assert_eq!(club.upgrade(2, 1), Err(UpgradeError::Top));
    club.money = 0;
    assert_eq!(club.upgrade(3, 0), Err(UpgradeError::Money));
    assert_eq!(club.upgrade(ROSTER, 0), Err(UpgradeError::Missing));
    // Pay: a win is worth more than a loss, good plays add to it.
    let plain = Stats::default();
    let busy = Stats {
        runs: 4,
        home_runs: 1,
        strikeouts: 5,
        double_plays: 1,
        ..Stats::default()
    };
    assert!(roster::pay(Some(true), &plain) > roster::pay(None, &plain));
    assert!(roster::pay(None, &plain) > roster::pay(Some(false), &plain));
    assert!(roster::pay(Some(false), &busy) > roster::pay(Some(false), &plain));
    club.earn(u32::MAX / 2);
    assert_eq!(club.money, roster::MONEY_MAX);
}

#[test]
fn the_built_in_teams_have_varied_characterful_ratings() {
    let clubs: Vec<Club> = (0..TEAMS.len()).map(Club::builtin).collect();
    let strength = |c: &Club, pitchers: bool| -> u32 {
        c.players
            .iter()
            .filter(|p| p.pitcher() == pitchers)
            .flat_map(|p| p.levels)
            .map(u32::from)
            .sum()
    };
    for (i, club) in clubs.iter().enumerate() {
        assert_eq!(club.players.len(), ROSTER);
        assert_eq!(club.code, TEAMS[i].code);
        for (slot, p) in club.players.iter().enumerate() {
            assert_eq!(p.pitcher(), slot >= STARTER, "{} {slot}", club.code);
            assert!(p.levels.iter().all(|l| (LEVEL_MIN..=LEVEL_MAX).contains(l)));
            assert!(p.name.len() <= NAME_LEN && p.name.chars().all(|c| LETTERS.contains(c)));
            for other in &club.players[slot + 1..] {
                assert_ne!(p.name, other.name, "{}", club.code);
            }
        }
        for role in Role::ALL {
            assert!(club.players.iter().any(|p| p.role == role), "{role:?}");
        }
        // Sluggers out-hit contact men in power; speedsters outrun them.
        let best = |role: Role, rating: usize| {
            club.players
                .iter()
                .filter(|p| p.role == role)
                .map(|p| p.levels[rating])
                .max()
                .unwrap()
        };
        assert!(
            best(Role::Slugger, 1) > best(Role::Contact, 1),
            "{}",
            club.code
        );
        assert!(
            best(Role::Speedster, 2) > best(Role::Slugger, 2),
            "{}",
            club.code
        );
        assert!(
            best(Role::Starter, 3) > best(Role::Reliever, 3),
            "{}",
            club.code
        );
    }
    // Not all alike: batting and pitching strengths spread out.
    let bats: Vec<u32> = clubs.iter().map(|c| strength(c, false)).collect();
    let arms: Vec<u32> = clubs.iter().map(|c| strength(c, true)).collect();
    assert!(
        bats.iter().max().unwrap() - bats.iter().min().unwrap() >= 8,
        "{bats:?}"
    );
    assert!(
        arms.iter().max().unwrap() - arms.iter().min().unwrap() >= 4,
        "{arms:?}"
    );
    // The sluggers' teams hit harder than the contact team.
    let power = |t: usize| -> u32 {
        clubs[t].players[..9]
            .iter()
            .map(|p| u32::from(p.power()))
            .sum()
    };
    assert!(power(14) > power(4) + 9, "Texas against Toronto");
}

#[test]
fn custom_club_save_and_load_round_trip() {
    let mut club = Club::custom(2);
    club.city = "LAKE TOWN".to_string();
    club.name = "OTTERS".to_string();
    club.code = roster::code_for("OTTERS");
    club.kit = [3, 30];
    club.turf = true;
    club.money = 777;
    club.players[0].name = "ACE-1".to_string();
    club.players[0].levels = [9, 1, 9, 2];
    club.swap(12, 11);
    let text = club.save();
    assert_eq!(Club::load(&text), Some(club.clone()));
    assert_eq!(club.code, "OTT");
    // Four custom slots, saved as lines and loaded back.
    let mut customs = load_customs(None);
    assert_eq!(customs.len(), CUSTOM_CLUBS);
    assert!(customs.len() >= 4);
    customs[1] = club.clone();
    let loaded = load_customs(Some(&save_customs(&customs)));
    assert_eq!(loaded, customs);
    // Swaps keep batters with batters and pitchers with pitchers.
    assert!(!club.swap(0, STARTER));
    assert!(club.swap(8, 9), "the DH and the bench");
}

#[test]
fn old_or_damaged_saves_load_or_reset_cleanly() {
    // Damaged custom clubs reset to fresh ones, good lines still load.
    let good = Club::custom(1).save();
    let text = format!("pitch v0 junk\n{good}\nC1|X|Y|1|2|0|5|too few");
    let customs = load_customs(Some(&text));
    assert_eq!(customs[0], Club::custom(0));
    assert_eq!(customs[1], Club::custom(1));
    assert_eq!(customs[2], Club::custom(2));
    for bad in [
        "",
        "C2|A|B|1|2|0|0",
        &good.replace("|0|", "|7|"),
        &good.replacen("HOMETOWN", "home town", 1),
        &good.replacen("/S/", "/P/", 1),
        &good.replacen("|200|", "|lots|", 1),
    ] {
        assert_eq!(Club::load(bad), None, "{bad}");
    }
    assert_eq!(League::load("L0|1|3|5|B1.1,B2.0|"), None);
    assert_eq!(League::load("not a league"), None);
    assert_eq!(League::load("L1|2|3|5|B1.1,B1.0|"), None, "a club twice");
    // The season's save format is unchanged: an old line still loads.
    let season = Season::new(2, 4);
    assert_eq!(Season::load(&season.save()), Some(season));
}

#[test]
fn a_tired_computer_pitcher_is_relieved_between_batters() {
    let mut game = Ballgame::new(0, 1, None, 3);
    assert_eq!(game.pitcher, [STARTER; 2]);
    game.pitches[1] = 200;
    let order = game.order[0];
    for _ in 0..20_000 {
        if game.order[0] != order {
            break;
        }
        game.step(Input::default());
    }
    assert_ne!(game.pitcher[1], STARTER, "a reliever is in");
    assert!(game.pitches[1] < 20);
    assert!(game.take_sounds().contains(&Sound::Change));
    assert!(!game.relievers(1).contains(&game.pitcher[1]));
}

#[test]
fn the_human_changes_pitchers_and_sends_up_a_pinch_hitter() {
    let mut game = Ballgame::new(3, 4, Some(1), 5);
    assert!(game.can_substitute());
    assert_eq!(game.relievers(1), [STARTER + 1, STARTER + 2]);
    assert!(!game.bring_in(1, STARTER), "the starter is already in");
    game.pitches[1] = 30;
    assert!(game.bring_in(1, STARTER + 2));
    assert_eq!((game.pitcher[1], game.pitches[1]), (STARTER + 2, 0));
    assert_eq!(game.relievers(1), [STARTER + 1]);
    assert!(!game.bring_in(1, STARTER + 2), "no coming back");
    // A pinch hitter for the away side's batter due.
    let mut game = Ballgame::new(3, 4, Some(0), 5);
    let place = game.order[0] as usize;
    assert_eq!(game.bench(0), [9, 10]);
    assert!(game.pinch_hit(10));
    assert_eq!(game.lineup[0][place], 10);
    assert_eq!(game.at_bat().name, game.clubs[0].players[10].name);
    assert_eq!(game.bench(0), [9]);
    assert!(!game.pinch_hit(10));
    // Not once the count has started.
    game.release(PitchKind::Fast, V2::new(1.8, 2.6));
    assert!(!game.can_substitute());
}

#[test]
fn an_error_lets_the_runner_reach() {
    // The routine grounder to short, booted: the batter is safe.
    let mut field = Field::new(false);
    field.error_odds = 1_000.0;
    field.start_play(Ball::hit(2.6, -0.05, 0.2), false);
    let mut events = Vec::new();
    for _ in 0..900 {
        events.extend(field.step(Control {
            cpu_fields: true,
            ..Control::default()
        }));
        if field.done() {
            break;
        }
    }
    assert!(events.contains(&FieldEvent::Error), "{events:?}");
    assert_eq!(field.errors, 1, "one error a play at most");
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, FieldEvent::Out { batter: true, .. })),
        "{events:?}"
    );
    assert!(field.runners.iter().any(|r| r.batter && r.from >= 1));
    // In a game it is called an error, not a hit.
    let mut game = batting_game();
    game.field.error_odds = 1_000.0;
    let kind = PitchKind::Fast;
    // A late swing on a low pitch: a grounder to the right side.
    let low = BAT_HOME + V2::new(0.0, -0.6);
    let mut calls = Vec::new();
    for _ in 0..12 {
        if game.phase != Phase::Windup {
            break;
        }
        let events = pitch_to(&mut game, kind, low, Some(on_time(kind) + 2));
        calls.extend(events);
        calls.extend(play_out(&mut game));
        if calls.contains(&Event::Call(Call::Error)) {
            break;
        }
    }
    assert!(calls.contains(&Event::Call(Call::Error)), "{calls:?}");
    assert_eq!(game.hits[0], 0, "no hit for an error");
    assert!(game.stats(1).errors >= 1);
}

#[test]
fn a_wild_pitch_advances_runners() {
    let mut game = batting_game();
    game.wild_odds = 1_000.0;
    game.field.runners = vec![Runner::on(1), Runner::on(3)];
    let events = pitch_to(&mut game, PitchKind::Fast, OUTSIDE, None);
    assert!(
        events.contains(&Event::Call(Call::WildPitch))
            || events.contains(&Event::Call(Call::PassedBall)),
        "{events:?}"
    );
    assert_eq!(game.score(0), 1, "the runner on third scores");
    assert!(game.field.standing(2) && !game.field.standing(1));
    assert_eq!(game.balls, 1, "the pitch still counts");
    assert!(game.take_sounds().contains(&Sound::Wild));
    // Wilder from a worse or tired arm, more passed balls by a worse catcher.
    let wild = |control: f32, catcher: u8| {
        (0..1_000)
            .filter(|&k| loose_pitch(control, catcher, k as f32 / 1_000.0).is_some())
            .count()
    };
    assert!(wild(1.0, 5) > wild(5.0, 5) && wild(5.0, 5) > wild(9.0, 5));
    assert!(wild(5.0, 1) > wild(5.0, 9));
    assert_eq!(loose_pitch(9.0, 9, 0.5), None);
    // No wild pitch with the bases empty.
    let mut empty = batting_game();
    empty.wild_odds = 1_000.0;
    let events = pitch_to(&mut empty, PitchKind::Fast, OUTSIDE, None);
    assert!(events.contains(&Event::Call(Call::Ball)), "{events:?}");
}

#[test]
fn a_caught_foul_fly_is_an_out() {
    // A pop-up just foul on the first base side.
    let mut field = sure_field();
    field.runners = vec![Runner::on(2)];
    field.start_foul(Ball::hit(1.6, 1.2, -0.9));
    let mut events = Vec::new();
    for _ in 0..900 {
        events.extend(field.step(Control {
            cpu_fields: true,
            ..Control::default()
        }));
        if field.done() || !field.live {
            break;
        }
    }
    assert!(
        events.contains(&FieldEvent::Caught { fly: true }),
        "{events:?}"
    );
    assert!(events.contains(&FieldEvent::Out {
        batter: true,
        forced: false
    }));
    assert!(!events.contains(&FieldEvent::FoulDrop));
    assert!(field.standing(2), "the runner stays");
    // Out of everyone's reach it is only a foul ball.
    let mut field = sure_field();
    field.range = [0.01; 9];
    field.start_foul(Ball::hit(1.6, 1.2, -0.9));
    let mut dropped = false;
    for _ in 0..900 {
        dropped |= field
            .step(Control::default())
            .contains(&FieldEvent::FoulDrop);
        if !field.live {
            break;
        }
    }
    assert!(dropped);
    // In a game: a swing at the very front of the window pulls a foul
    // fly; caught, the batter is out and it is not a strike.
    let mut outs_seen = false;
    let mut fouls_seen = false;
    for seed in 0..12 {
        let mut game = Ballgame::with_clubs(
            [Club::average(), Club::average()],
            [true, false],
            INNINGS,
            seed,
        );
        game.wild_odds = 0.0;
        game.field.error_odds = 0.0;
        let kind = PitchKind::Fast;
        let press = on_time(kind) - CONTACT_WINDOW as u32;
        let spot = BAT_HOME + V2::new(0.0, 0.1 * (seed % 4) as f32);
        let mut events = pitch_to(&mut game, kind, spot, Some(press));
        events.extend(play_out(&mut game));
        if events.contains(&Event::Call(Call::FoulOut)) {
            outs_seen = true;
            assert_eq!((game.outs, game.strikes), (1, 0));
            assert_eq!(game.order[0], 1, "the next batter is up");
        } else if events.contains(&Event::Call(Call::Foul)) {
            fouls_seen = true;
            assert_eq!((game.outs, game.strikes), (0, 1));
        }
    }
    assert!(outs_seen, "some foul flies are caught");
    let _ = fouls_seen;
}

#[test]
fn the_retreat_button_calls_the_runners_back() {
    let mut field = sure_field();
    field.runners = vec![Runner::on(2)];
    // A grounder to the left side: the runner on second is not forced.
    field.start_play(Ball::hit(2.2, -0.05, 0.25), false);
    let go = Control {
        cpu_fields: true,
        go: true,
        ..Control::default()
    };
    for _ in 0..10 {
        field.step(go);
    }
    let lead = field.runners.iter().find(|r| !r.batter).copied().unwrap();
    assert_eq!((lead.from, lead.to), (2, 3), "sent on");
    field.step(Control {
        cpu_fields: true,
        back: true,
        ..Control::default()
    });
    let lead = field.runners.iter().find(|r| !r.batter).copied().unwrap();
    assert_eq!(lead.to, 2, "heading back");
    let batter = field.runners.iter().find(|r| r.batter).copied().unwrap();
    assert_eq!(batter.to, 1, "the batter is forced and runs on");
    for _ in 0..60 {
        field.step(Control {
            cpu_fields: true,
            ..Control::default()
        });
    }
    assert!(
        field
            .runners
            .iter()
            .any(|r| !r.batter && r.from == 2 && !r.running())
    );
}

#[test]
fn the_league_schedule_gives_each_pair_n_games() {
    for clubs in MIN_CLUBS..=MAX_CLUBS {
        for meetings in 1..=MAX_MEETINGS {
            let games = schedule(clubs, meetings, clubs as u64 * 7 + u64::from(meetings));
            assert_eq!(games.len(), clubs * (clubs - 1) / 2 * meetings as usize);
            for a in 0..clubs {
                for b in a + 1..clubs {
                    let home_b = games.iter().filter(|&&g| g == (a, b)).count() as i64;
                    let home_a = games.iter().filter(|&&g| g == (b, a)).count() as i64;
                    assert_eq!(home_a + home_b, i64::from(meetings), "{a} {b}");
                    assert!((home_a - home_b).abs() <= 1, "home and away in turn");
                }
            }
            assert!(games.iter().all(|&(a, h)| a != h && a < clubs && h < clubs));
        }
    }
}

#[test]
fn standings_sort_correctly() {
    let picks: Vec<(Pick, bool)> = (0..4).map(|t| (Pick::Builtin(t), t == 0)).collect();
    let mut league = League::new(&picks, 1, 3, 1).unwrap();
    // Before any game: entry order.
    assert_eq!(league.standings(), [0, 1, 2, 3]);
    // Club 2 wins big, 0 and 3 split, 1 loses everything.
    for &(a, h) in &league.schedule.clone() {
        let score = |t: usize| -> u32 {
            match t {
                2 => 9,
                1 => 0,
                0 => 4,
                _ => 3,
            }
        };
        league.record([score(a), score(h)]);
    }
    let table = league.standings();
    assert_eq!(table[0], 2);
    assert_eq!(table[3], 1);
    assert_eq!(table[1], 0, "beat 3 head to head: more wins");
    assert!(league.finished());
    assert_eq!(league.champion(), Some(2));
    // A tie is half a win; run difference breaks equal shares.
    let mut tied = League::new(&picks, 1, 3, 2).unwrap();
    tied.entries[0].wins = 1;
    tied.entries[0].runs_for = 2;
    tied.entries[1].ties = 2;
    tied.entries[1].runs_for = 10;
    tied.entries[1].runs_against = 2;
    tied.entries[2].wins = 1;
    tied.entries[2].losses = 1;
    tied.entries[3].losses = 1;
    assert_eq!(tied.standings(), [0, 1, 2, 3]);
    tied.entries[0].runs_against = 0;
    tied.entries[2].ties = 0;
    assert_eq!(tied.standings()[0], 0);
}

#[test]
fn a_cpu_against_cpu_sim_always_finishes() {
    for (k, innings) in INNING_CHOICES.into_iter().enumerate() {
        for seed in 0..3u64 {
            let away = Club::builtin((seed as usize * 4 + k) % TEAMS.len());
            let home = Club::builtin((seed as usize * 7 + 3) % TEAMS.len());
            let mut game = Ballgame::with_clubs([away, home], [false; 2], innings, seed);
            game.play_out();
            assert_eq!(game.phase, Phase::Over);
            assert!(
                game.inning >= innings,
                "{innings}: ended in {}",
                game.inning
            );
            assert!(game.inning <= max_innings(innings));
            assert_eq!(game.runs[0].len() as u32, game.inning);
        }
    }
    // A whole league of computer clubs plays itself out; custom clubs
    // in it earn money.
    let picks = [
        (Pick::Builtin(1), false),
        (Pick::Custom(0), false),
        (Pick::Builtin(9), false),
    ];
    let mut league = League::new(&picks, 2, 3, 11).unwrap();
    let mut customs = load_customs(None);
    let before = customs[0].money;
    let played = league.simulate_computer_games(&mut customs);
    assert_eq!(played, 6);
    assert!(league.finished());
    assert!(customs[0].money > before);
    let games: u32 = league.entries.iter().map(|e| e.games()).sum();
    assert_eq!(games, 12, "each game counts for both clubs");
    assert!(league.champion().is_some());
}

#[test]
fn a_league_stops_for_human_games_and_saves() {
    let picks = [
        (Pick::Builtin(2), true),
        (Pick::Builtin(5), false),
        (Pick::Custom(3), false),
        (Pick::Builtin(7), true),
    ];
    let mut league = League::new(&picks, 1, 5, 42).unwrap();
    let mut customs = load_customs(None);
    league.simulate_computer_games(&mut customs);
    assert!(league.next_has_human() || league.finished());
    assert!(league.next().is_some());
    // The human's game, played with the clubs the league names.
    let clubs = league.next_clubs(&customs).unwrap();
    let mut game = Ballgame::with_clubs(clubs, [false; 2], league.innings, 1);
    game.play_out();
    let played = league.played();
    league.record_game(&game, &mut customs);
    assert_eq!(league.played(), played + 1);
    let text = league.save();
    assert_eq!(League::load(&text), Some(league.clone()));
    assert!(League::new(&picks[..1], 1, 3, 1).is_none(), "too few clubs");
    assert!(League::new(&picks, 0, 3, 1).is_none(), "no games");
    // Two humans meeting: each bats for his side, the computer pitches.
    let mut hot = Ballgame::with_clubs(
        [Club::builtin(0), Club::builtin(1)],
        [true, true],
        INNINGS,
        3,
    );
    assert!(hot.human_bats() && !hot.human_fields());
    hot.half = 1;
    assert!(hot.human_bats() && !hot.human_fields());
    // Picks cycle through the built-in and the custom clubs.
    assert_eq!(Pick::nth(TEAMS.len()), Pick::Custom(0));
    assert_eq!(Pick::Builtin(0).shifted(-1), Pick::Custom(CUSTOM_CLUBS - 1));
}

#[test]
fn longer_games_play_their_innings() {
    let mut game = Ballgame::with_clubs([Club::builtin(4), Club::builtin(6)], [false; 2], 9, 8);
    assert_eq!(game.innings, 9);
    game.play_out();
    assert!(game.inning >= 9);
    // The money for a game: the winner earns more.
    if let Some(w) = game.winner() {
        assert!(game.earnings(w) > game.earnings(1 - w));
    }
    let stats = game.stats(0);
    assert_eq!(stats.runs, game.score(0));
}
