//! Rules tests for Hoops: shot odds and arcs, the rim and board, dunks,
//! steals, blocks, rebounds, passes, turbo, hot streaks, the clocks and
//! the computer players.

use super::*;

/// A game in play at `level`, with the ball nowhere special yet.
fn live(seed: u64, level: u32) -> Match {
    let mut m = Match::new(seed, level);
    m.phase = Phase::Live;
    m.take_sounds();
    m.take_events();
    m
}

/// Player `p` at `pos` with the ball, everyone else far up the other
/// end of the court.
fn alone_with_ball(m: &mut Match, p: usize, pos: Vec3) {
    let far = if pos.x > COURT_W / 2.0 {
        80.0
    } else {
        COURT_W - 80.0
    };
    for (q, player) in m.players.iter_mut().enumerate() {
        let spot = if q == p {
            pos
        } else {
            Vec3::new(far, 30.0 + 70.0 * q as f32, 0.0)
        };
        let (streak, hot) = (player.streak, player.hot);
        *player = Player {
            streak,
            hot,
            ..Player::new(spot, 1.0)
        };
    }
    m.give(p);
    m.place_ball();
}

/// Step with the same person's input `steps` times, gathering events.
fn run(m: &mut Match, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        m.step(Some(input));
        events.extend(m.take_events());
    }
    events
}

/// Step until an event matching `want` comes, at most `steps` steps.
fn until(m: &mut Match, steps: u32, want: impl Fn(&Event) -> bool) -> Option<Event> {
    for _ in 0..steps {
        m.step(Some(Input::default()));
        if let Some(event) = m.take_events().into_iter().find(|e| want(e)) {
            return Some(event);
        }
    }
    None
}

fn is_basket(event: &Event) -> bool {
    matches!(event, Event::Basket { .. })
}

const SHOOT: Input = Input {
    stick: (0.0, 0.0),
    turbo: false,
    pass: false,
    shoot: true,
};

#[test]
fn launch_lands_on_its_target_in_exactly_its_steps() {
    let from = Vec3::new(100.0, 40.0, 35.0);
    let to = hoop_at(0);
    let steps = 37;
    let mut pos = from;
    let mut vel = launch(from, to, steps);
    for _ in 0..steps {
        vel.h -= BALL_GRAVITY;
        pos += vel;
    }
    assert!((pos - to).length() < 1e-3, "{pos:?}");
}

#[test]
fn the_top_of_a_jump_is_the_perfect_release() {
    let mut m = live(1, 1);
    alone_with_ball(&mut m, 0, Vec3::new(300.0, HOOP_Z, 0.0));
    m.step(Some(SHOOT));
    assert!(m.players[0].shooting, "up for a jump shot");
    let mut top = (0.0, 0);
    while m.players[0].air > 0 {
        let player = &m.players[0];
        if player.pos.h > top.0 {
            top = (player.pos.h, player.air);
        }
        // Hold the ball all the way: it goes up on landing.
        m.step(Some(SHOOT));
    }
    assert_eq!(timing_quality(top.1), 1.0, "top at air {}", top.1);
    assert!((30.0..40.0).contains(&top.0), "{}", top.0);
    // Holding through the landing still lets it go, at the worst timing.
    assert!(matches!(m.ball.state, BallState::Shot(_)));
    assert_eq!(timing_quality(2 * PEAK_AIR), 0.0);
    assert!(timing_quality(PEAK_AIR + 5) < timing_quality(PEAK_AIR + 3));
    assert!(timing_quality(PEAK_AIR - 8) < 1.0);
}

#[test]
fn a_perfect_release_from_close_in_scores() {
    for seed in 0..20 {
        let mut m = live(seed, 3);
        let rim = hoop_at(1);
        alone_with_ball(&mut m, 0, Vec3::new(rim.x - 45.0, HOOP_Z + 4.0, 0.0));
        m.step(Some(SHOOT));
        while m.players[0].air < PEAK_AIR {
            m.step(Some(SHOOT));
        }
        m.step(Some(Input::default()));
        let BallState::Shot(shot) = m.ball.state else {
            panic!("no shot: {:?}", m.ball.state);
        };
        assert!(shot.make, "seed {seed}");
        let basket = until(&mut m, 120, is_basket);
        assert_eq!(
            basket,
            Some(Event::Basket {
                player: 0,
                points: 2,
                dunk: false
            })
        );
        assert_eq!(m.score, [2, 0]);
        assert!(m.take_sounds().contains(&Sound::Swish));
    }
}

#[test]
fn a_basket_from_beyond_the_arc_counts_three() {
    let rim = hoop_at(1);
    for (out, points) in [(THREE_RANGE + 10.0, 3), (THREE_RANGE - 10.0, 2), (250.0, 3)] {
        let mut m = live(5, 1);
        alone_with_ball(&mut m, 0, Vec3::new(rim.x - out, HOOP_Z, 0.0));
        m.step(Some(SHOOT));
        m.release_as(0, true);
        let basket = until(&mut m, 200, is_basket);
        assert_eq!(
            basket,
            Some(Event::Basket {
                player: 0,
                points,
                dunk: false
            }),
            "from {out}"
        );
        assert_eq!(m.score[0], points);
    }
    assert_eq!(points_from(THREE_RANGE), 2);
    assert_eq!(points_from(THREE_RANGE + 0.5), 3);
}

#[test]
fn shot_odds_follow_distance_timing_defence_and_heat() {
    assert_eq!(shot_chance(20.0, 1.0, 0.0, false, 0.0), 1.0);
    assert_eq!(shot_chance(CLOSE_RANGE, 1.0, 0.0, false, 0.0), 1.0);
    let at = |d: f32| shot_chance(d, 0.8, 0.0, false, 0.0);
    assert!(at(60.0) > at(100.0));
    assert!(at(100.0) > at(THREE_RANGE + 1.0));
    assert!(at(THREE_RANGE + 1.0) > at(250.0));
    assert!(at(400.0) >= 0.02);
    let open = shot_chance(100.0, 1.0, 0.0, false, 0.0);
    assert!(
        shot_chance(100.0, 0.5, 0.0, false, 0.0) < open,
        "early release"
    );
    assert!(
        shot_chance(100.0, 1.0, 1.0, false, 0.0) < open - 0.2,
        "contested"
    );
    assert!(shot_chance(100.0, 1.0, 0.0, true, 0.0) > open + 0.1, "hot");
    assert!(shot_chance(100.0, 1.0, 0.0, false, -0.1) < open, "poor aim");
    // A perfect release beats a near miss of the top by a clear margin.
    assert!(
        shot_chance(160.0, 1.0, 0.0, false, 0.0) > shot_chance(160.0, 0.7, 0.0, false, 0.0) + 0.1
    );
}

#[test]
fn made_shots_always_drop_through_clean() {
    let rim = hoop_at(1);
    let mut shots = 0;
    for along in (0..=56).map(|k| 40.0 + k as f32 * 10.0) {
        for across in (0..=14).map(|k| k as f32 * 20.0) {
            for feet in [0.0, 12.0, 24.0, 34.0] {
                let from = Vec3::new(rim.x - along, across, feet + HAND_H + 2.0);
                let distance = from.flat_distance(rim);
                if distance <= DUNK_RANGE || from.x < 100.0 {
                    continue;
                }
                let mut pos = from;
                let mut vel = launch(from, rim, flight_steps(distance));
                let mut scored = false;
                for _ in 0..120 {
                    let c = ball::fly(&mut pos, &mut vel, Net::Make(1));
                    assert!(!c.rim && !c.board, "{from:?} touched the rim");
                    if c.scored == Some(1) {
                        scored = true;
                        break;
                    }
                }
                assert!(scored, "{from:?} never went in");
                shots += 1;
            }
        }
    }
    assert!(shots > 2000, "{shots}");
}

#[test]
fn missed_shots_hit_iron_never_score_and_come_down() {
    let rim = hoop_at(1);
    let mut seed = 0;
    for along in (0..=28).map(|k| 40.0 + k as f32 * 20.0) {
        for across in (0..=7).map(|k| k as f32 * 40.0) {
            seed += 1;
            let mut m = live(seed, 1);
            let pos = Vec3::new(rim.x - along, across, 0.0);
            if pos.flat_distance(rim) <= DUNK_RANGE || pos.x < 100.0 {
                continue;
            }
            alone_with_ball(&mut m, 0, pos);
            m.release_as(0, false);
            let mut iron = false;
            let mut down = false;
            for _ in 0..600 {
                m.move_ball();
                iron |= matches!(m.ball.state, BallState::Shot(s) if s.rim);
                if m.ball.state == BallState::Loose {
                    down = true;
                    break;
                }
            }
            assert!(iron, "{pos:?} missed everything");
            assert!(down, "{pos:?} stuck: {:?}", m.ball);
            assert_eq!(m.score, [0, 0], "{pos:?} went in");
            assert!(m.take_events().is_empty());
            assert!(
                m.take_sounds()
                    .iter()
                    .any(|s| matches!(s, Sound::Rim | Sound::Board))
            );
        }
    }
}

#[test]
fn a_ball_dropping_through_on_a_miss_rattles_out() {
    let centre = hoop_at(0);
    let mut pos = centre + Vec3::new(0.5, 0.0, 6.0);
    let mut vel = Vec3::new(0.0, 0.0, -2.0);
    let mut contacts = Vec::new();
    for _ in 0..40 {
        contacts.push(ball::fly(&mut pos, &mut vel, Net::Miss));
    }
    assert!(contacts.iter().any(|c| c.rim));
    assert!(contacts.iter().all(|c| c.scored.is_none()));
    assert!(
        pos.flat_distance(centre) > RIM_R,
        "out of the hoop: {pos:?}"
    );
}

#[test]
fn a_dunk_only_happens_within_range() {
    let rim = hoop_at(1);
    let turbo = Input {
        turbo: true,
        ..SHOOT
    };
    let cases = [
        (DUNK_RANGE - 1.0, SHOOT, TURBO_MAX, true),
        (DUNK_RANGE + 5.0, SHOOT, TURBO_MAX, false),
        (TURBO_DUNK_RANGE - 1.0, turbo, TURBO_MAX, true),
        (TURBO_DUNK_RANGE + 5.0, turbo, TURBO_MAX, false),
        (60.0, turbo, TURBO_DUNK_COST - 1.0, false),
    ];
    for (out, input, meter, dunks) in cases {
        let mut m = live(2, 1);
        alone_with_ball(&mut m, 0, Vec3::new(rim.x - out, HOOP_Z, 0.0));
        m.players[0].turbo = meter;
        m.step(Some(input));
        let player = &m.players[0];
        assert_eq!(player.dunk.is_some(), dunks, "from {out}");
        assert_eq!(player.shooting, !dunks, "from {out}");
        if dunks && out > DUNK_RANGE {
            assert!(
                player.turbo <= TURBO_MAX - TURBO_DUNK_COST,
                "a long dunk costs turbo"
            );
        }
    }
}

#[test]
fn a_dunk_scores_two_and_shakes_the_board_with_a_flash() {
    let rim = hoop_at(1);
    let mut m = live(3, 1);
    alone_with_ball(&mut m, 0, Vec3::new(rim.x - 25.0, HOOP_Z + 10.0, 0.0));
    m.step(Some(SHOOT));
    let mut top: f32 = 0.0;
    let mut basket = None;
    for _ in 0..80 {
        m.step(Some(SHOOT));
        top = top.max(m.players[0].pos.h + HAND_H);
        if let Some(e) = m.take_events().into_iter().find(is_basket) {
            basket = Some(e);
            assert!(m.shake > 0 && m.flash > 0);
            assert!(m.take_sounds().contains(&Sound::Dunk));
            break;
        }
    }
    assert_eq!(
        basket,
        Some(Event::Basket {
            player: 0,
            points: 2,
            dunk: true
        })
    );
    assert_eq!(m.score, [2, 0]);
    assert!(top > RIM_H, "hands over the rim: {top}");
    assert_eq!(m.ball.state, BallState::Through);
    for _ in 0..40 {
        m.step(Some(Input::default()));
    }
    assert_eq!(m.players[0].pos.h, 0.0, "landed");
    assert!(m.players[0].dunk.is_none());
}

#[test]
fn three_baskets_in_a_row_make_a_player_hot_until_the_others_score() {
    let mut m = live(4, 1);
    let rim = hoop_at(1);
    for k in 0..HOT_STREAK {
        alone_with_ball(&mut m, 0, Vec3::new(rim.x - 90.0, HOOP_Z, 0.0));
        m.phase = Phase::Live;
        m.release_as(0, true);
        let events: Vec<Event> = (0..200)
            .flat_map(|_| {
                m.step(Some(Input::default()));
                m.take_events()
            })
            .take_while(|e| !matches!(e, Event::PeriodOver(_)))
            .collect();
        assert!(events.iter().any(is_basket));
        let heated = events.contains(&Event::Hot(0));
        assert_eq!(heated, k + 1 == HOT_STREAK, "basket {}", k + 1);
    }
    assert!(m.players[0].hot);
    assert!(m.take_sounds().contains(&Sound::Hot));
    // The ball burns in a hot player's hands and on their shots.
    alone_with_ball(&mut m, 0, Vec3::new(rim.x - 90.0, HOOP_Z, 0.0));
    m.phase = Phase::Live;
    assert!(m.on_fire());
    m.release_as(0, false);
    assert!(m.on_fire());
    assert_eq!(m.players[0].streak, 0, "a miss ends the run of baskets");
    assert!(m.players[0].hot, "but not the heat");
    // The other team scores: cooled down.
    alone_with_ball(&mut m, 2, Vec3::new(hoop_at(0).x + 90.0, HOOP_Z, 0.0));
    m.phase = Phase::Live;
    m.release_as(2, true);
    assert!(until(&mut m, 200, is_basket).is_some());
    assert!(!m.players[0].hot);
}

#[test]
fn steals_work_some_of_the_time_close_up_and_never_from_afar() {
    let tries = 400;
    let count = |gap: f32, turbo: bool| {
        let mut wins = 0;
        for seed in 0..tries {
            let mut m = live(seed, 1);
            alone_with_ball(&mut m, 2, Vec3::new(300.0, HOOP_Z, 0.0));
            m.players[0].pos = Vec3::new(300.0 + gap, HOOP_Z, 0.0);
            m.steal(0, turbo);
            if m.ball.state == BallState::Loose {
                wins += 1;
                assert_eq!(m.take_events(), [Event::Steal(0)]);
                assert!(m.players[2].fumble > 0);
            }
            assert!(m.players[0].steal_wait > 0 || gap > STEAL_RANGE);
        }
        wins as f32 / tries as f32
    };
    let plain = count(10.0, false);
    assert!((0.12..0.3).contains(&plain), "{plain}");
    assert!(count(10.0, true) > plain + 0.08, "turbo helps");
    assert_eq!(count(STEAL_RANGE + 4.0, false), 0.0);
}

#[test]
fn a_stolen_ball_is_picked_up_and_changes_hands() {
    let mut m = live(9, 1);
    alone_with_ball(&mut m, 2, Vec3::new(300.0, HOOP_Z, 0.0));
    m.shot_clock = 100;
    m.ball.state = BallState::Loose;
    m.ball.vel = Vec3::ZERO;
    m.ball.pos = Vec3::new(330.0, HOOP_Z, BALL_R);
    m.players[1].pos = Vec3::new(334.0, HOOP_Z, 0.0);
    m.catch_ball();
    assert_eq!(m.holder(), Some(1));
    assert_eq!(m.offense, 0);
    assert_eq!(m.shot_clock, SHOT_CLOCK_STEPS, "a new possession");
    assert_eq!(m.human, 1, "the person takes whoever has the ball");
}

#[test]
fn a_rising_shot_in_reach_is_blocked_but_not_by_a_teammate() {
    for blocker in [0, 3] {
        let mut m = live(6, 1);
        alone_with_ball(&mut m, 2, Vec3::new(300.0, HOOP_Z, 0.0));
        m.release_as(2, true);
        m.players[blocker].pos = Vec3::new(297.0, HOOP_Z, 6.0);
        m.players[blocker].air = 8;
        m.blocks();
        if blocker == 0 {
            assert_eq!(m.ball.state, BallState::Loose);
            assert_eq!(m.take_events(), [Event::Block(0)]);
            assert!(m.take_sounds().contains(&Sound::Block));
        } else {
            assert!(matches!(m.ball.state, BallState::Shot(_)));
        }
    }
    // Once it has come off the rim it is a rebound, not a block.
    let mut m = live(6, 1);
    alone_with_ball(&mut m, 2, Vec3::new(300.0, HOOP_Z, 0.0));
    m.release_as(2, true);
    if let BallState::Shot(shot) = &mut m.ball.state {
        shot.rim = true;
    }
    m.players[0].pos = Vec3::new(297.0, HOOP_Z, 6.0);
    m.players[0].air = 8;
    m.blocks();
    assert!(matches!(m.ball.state, BallState::Shot(_)));
}

#[test]
fn a_dunk_can_be_stuffed_on_the_way_up() {
    let rim = hoop_at(0);
    let mut stuffed = 0;
    for seed in 0..60 {
        let mut m = live(seed, 1);
        alone_with_ball(&mut m, 2, Vec3::new(rim.x + 30.0, HOOP_Z, 0.0));
        m.step(None);
        assert!(m.players[2].dunk.is_some(), "the computer dunks from close");
        // A defender meets it in the air.
        let ball = m.ball.pos;
        m.players[0].pos = Vec3::new(ball.x, ball.z, ball.h - HAND_H);
        m.players[0].air = 10;
        m.blocks();
        if m.take_events().contains(&Event::Block(0)) {
            stuffed += 1;
            assert_eq!(m.ball.state, BallState::Loose);
            assert!(m.players[2].dunk.is_none(), "knocked out of it");
        }
    }
    assert!((10..40).contains(&stuffed), "{stuffed}");
}

#[test]
fn a_pass_finds_the_teammate_and_the_person_follows_the_ball() {
    let mut m = live(7, 1);
    alone_with_ball(&mut m, 0, Vec3::new(200.0, 60.0, 0.0));
    m.players[1].pos = Vec3::new(300.0, 200.0, 0.0);
    assert_eq!(m.human, 0);
    m.step(Some(Input {
        pass: true,
        ..Input::default()
    }));
    assert!(matches!(m.ball.state, BallState::Pass { from: 0, to: 1 }));
    assert!(m.take_sounds().contains(&Sound::Pass));
    for _ in 0..60 {
        m.step(Some(Input::default()));
        if m.holder().is_some() {
            break;
        }
    }
    assert_eq!(m.holder(), Some(1));
    assert_eq!(m.human, 1);
    assert!(!m.take_events().iter().any(|e| matches!(e, Event::Steal(_))));
}

#[test]
fn a_defender_on_the_passing_lane_picks_it_off() {
    let mut m = live(8, 1);
    alone_with_ball(&mut m, 0, Vec3::new(200.0, HOOP_Z, 0.0));
    m.players[1].pos = Vec3::new(320.0, HOOP_Z, 0.0);
    m.players[2].pos = Vec3::new(260.0, HOOP_Z, 0.0);
    m.pass(0);
    let mut stolen = false;
    for _ in 0..40 {
        m.move_ball();
        m.catch_ball();
        if m.holder().is_some() {
            stolen = m.take_events().contains(&Event::Steal(2));
            break;
        }
    }
    assert!(stolen, "{:?}", m.ball.state);
    assert_eq!(m.offense, 1);
}

#[test]
fn turbo_runs_faster_drains_the_meter_and_refills() {
    let run_for = |turbo: bool| {
        let mut m = live(10, 1);
        alone_with_ball(&mut m, 0, Vec3::new(100.0, HOOP_Z, 0.0));
        let input = Input {
            stick: (1.0, 0.0),
            turbo,
            ..Input::default()
        };
        run(&mut m, input, 30);
        (m.players[0].pos.x - 100.0, m.players[0].turbo, m)
    };
    let (plain, full, _) = run_for(false);
    let (fast, left, mut m) = run_for(true);
    assert!(
        (fast / plain - TURBO_BOOST).abs() < 0.05,
        "{fast} vs {plain}"
    );
    assert_eq!(full, TURBO_MAX);
    assert!(
        (left - (TURBO_MAX - 30.0 * TURBO_DRAIN)).abs() < 0.01,
        "{left}"
    );
    run(&mut m, Input::default(), 60);
    assert!(m.players[0].turbo > left + 60.0 * TURBO_REGEN - 0.1);
}

#[test]
fn the_shot_clock_forces_a_turnover() {
    let mut m = live(11, 1);
    alone_with_ball(&mut m, 0, Vec3::new(200.0, HOOP_Z, 0.0));
    m.shot_clock = 5;
    let events = run(&mut m, Input::default(), 5);
    assert_eq!(events, [Event::ShotClock(0)]);
    assert!(m.take_sounds().contains(&Sound::Whistle));
    assert_eq!(
        m.phase,
        Phase::Dead {
            left: DEAD_STEPS,
            next: 1
        }
    );
    let clock = m.clock;
    run(&mut m, Input::default(), DEAD_STEPS);
    assert_eq!(
        m.clock, clock,
        "the game clock stops while the ball is dead"
    );
    assert_eq!(m.offense, 1);
    assert_eq!(m.holder(), Some(2));
    assert_eq!(m.shot_clock, SHOT_CLOCK_STEPS);
    assert!(matches!(m.phase, Phase::Inbound { .. }));
}

#[test]
fn the_shot_clock_waits_while_a_shot_is_up() {
    let mut m = live(12, 1);
    alone_with_ball(&mut m, 0, Vec3::new(300.0, HOOP_Z, 0.0));
    m.shot_clock = 3;
    m.release_as(0, false);
    run(&mut m, Input::default(), 10);
    assert_eq!(m.shot_clock, 3);
}

#[test]
fn an_offensive_rebound_off_the_rim_resets_the_shot_clock() {
    let mut m = live(13, 1);
    let rim = hoop_at(1);
    alone_with_ball(&mut m, 0, Vec3::new(rim.x - 80.0, HOOP_Z, 0.0));
    m.release_as(0, false);
    m.shot_clock = 50;
    for _ in 0..200 {
        m.move_ball();
        if m.ball.state == BallState::Loose {
            break;
        }
    }
    let ball = m.ball.pos;
    m.ball.state = BallState::Shot(Shot {
        shooter: 0,
        hoop: 1,
        points: 2,
        make: false,
        rim: true,
        hot: false,
    });
    m.players[1].pos = ball.floor();
    m.catch_ball();
    assert_eq!(m.holder(), Some(1));
    assert_eq!(m.shot_clock, SHOT_CLOCK_STEPS);
}

#[test]
fn quarters_end_on_the_buzzer_and_a_tie_goes_to_overtime() {
    let mut m = live(14, 1);
    m.clock = 1;
    let over = until(&mut m, 600, |e| matches!(e, Event::PeriodOver(_)));
    assert_eq!(over, Some(Event::PeriodOver(1)));
    assert!(m.take_sounds().contains(&Sound::Buzzer));
    assert!(matches!(m.phase, Phase::Break { .. }));
    run(&mut m, Input::default(), BREAK_STEPS);
    assert_eq!((m.period, m.clock, m.offense), (2, QUARTER_STEPS, 1));
    assert_eq!(
        m.holder(),
        Some(2),
        "the other team starts the next quarter"
    );
    // The fourth quarter ends level: overtime.
    m.period = QUARTERS;
    m.score = [10, 10];
    m.phase = Phase::Live;
    m.clock = 1;
    m.ball.state = BallState::Loose;
    m.step(Some(Input::default()));
    let events = m.take_events();
    assert!(events.contains(&Event::Overtime), "{events:?}");
    run(&mut m, Input::default(), BREAK_STEPS);
    assert_eq!((m.period, m.clock), (QUARTERS + 1, OVERTIME_STEPS));
    // Overtime ends with a winner: the game is over.
    m.score = [12, 10];
    m.phase = Phase::Live;
    m.clock = 1;
    m.ball.state = BallState::Loose;
    m.step(Some(Input::default()));
    assert!(m.take_events().contains(&Event::Final));
    assert_eq!(m.phase, Phase::Over);
    assert_eq!(m.winner(), Some(0));
}

#[test]
fn a_shot_in_the_air_at_the_buzzer_still_counts() {
    let mut m = live(15, 1);
    let rim = hoop_at(1);
    alone_with_ball(&mut m, 0, Vec3::new(rim.x - 150.0, HOOP_Z, 0.0));
    m.release_as(0, true);
    m.clock = 2;
    let events = run(&mut m, Input::default(), 120);
    let basket = events.iter().position(is_basket).expect("a basket");
    let buzzer = events
        .iter()
        .position(|e| matches!(e, Event::PeriodOver(_)));
    assert!(buzzer.is_some_and(|b| b > basket), "{events:?}");
    assert_eq!(m.score[0], 3);
}

#[test]
fn the_dribble_thumps_once_a_bounce() {
    let mut m = live(16, 1);
    alone_with_ball(&mut m, 0, Vec3::new(200.0, HOOP_Z, 0.0));
    let mut thumps = 0;
    for _ in 0..DRIBBLE_STEPS * 4 {
        m.step(Some(Input::default()));
        thumps += m
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Dribble)
            .count();
        assert!(m.ball.pos.h >= BALL_R && m.ball.pos.h <= BALL_R + DRIBBLE_TOP);
    }
    assert_eq!(thumps, 4);
}

#[test]
fn levels_make_the_computer_better() {
    let (low, high) = (Skill::level(1), Skill::level(MAX_LEVEL_FOR_TESTS));
    assert!(high.speed > low.speed);
    assert!(high.timing < low.timing);
    assert!(high.aim > low.aim);
    assert!(high.react < low.react);
    assert!(high.steal_try > low.steal_try && high.block_try > low.block_try);
    assert!(!low.double && Skill::level(3).double);
    assert_eq!(Skill::level(99), Skill::level(MAX_LEVEL_FOR_TESTS));
    assert!(high.speed <= 1.05, "never much faster than the person");
}

const MAX_LEVEL_FOR_TESTS: u32 = ai::MAX_LEVEL;

#[test]
fn a_good_computer_team_double_teams_near_its_hoop() {
    let rim = hoop_at(1);
    for (level, doubles) in [(1, false), (5, true)] {
        let mut m = live(17, level);
        alone_with_ball(&mut m, 0, Vec3::new(rim.x - 80.0, HOOP_Z, 0.0));
        m.players[1].pos = Vec3::new(200.0, 20.0, 0.0);
        m.players[2].pos = Vec3::new(420.0, 110.0, 0.0);
        m.players[3].pos = Vec3::new(424.0, 170.0, 0.0);
        let holder = m.players[0].pos;
        let heading = |p: usize| {
            let input = ai::decide(&m, p, &mut Brain::new(1));
            let to = (holder - m.players[p].pos).flat_unit();
            input.stick.0 * to.x + input.stick.1 * to.z
        };
        assert!(
            heading(2) > 0.9 && heading(3) > 0.9 || !doubles,
            "level {level}"
        );
        let both = heading(2) > 0.9 && heading(3) > 0.9;
        assert_eq!(both, doubles, "level {level}");
    }
}

#[test]
fn defenders_stay_between_their_man_and_the_hoop() {
    let mut m = live(18, 4);
    let mut between = 0;
    let mut samples = 0;
    for _ in 0..QUARTER_STEPS / 2 {
        m.step(None);
        let Some(h) = m.holder() else {
            continue;
        };
        if m.phase != Phase::Live
            || m.players[h]
                .pos
                .flat_distance(hoop_at(attack_hoop(team_of(h))))
                > 250.0
        {
            continue;
        }
        let hoop = hoop_at(home_hoop(1 - team_of(h)));
        let other = 1 - team_of(h);
        let guard = (other * 2..other * 2 + 2)
            .min_by(|&a, &b| {
                let da = m.players[a].pos.flat_distance(m.players[h].pos);
                let db = m.players[b].pos.flat_distance(m.players[h].pos);
                da.total_cmp(&db)
            })
            .unwrap();
        samples += 1;
        if m.players[guard].pos.flat_distance(hoop) < m.players[h].pos.flat_distance(hoop) {
            between += 1;
        }
    }
    assert!(samples > 300, "{samples}");
    assert!(between * 10 > samples * 6, "{between} of {samples}");
}

#[test]
fn the_computer_plays_a_lively_quarter_on_both_ends() {
    let mut m = live(19, 4);
    let mut shots = [0; 2];
    let mut dunks = 0;
    let mut steals = 0;
    let mut rebounds = 0;
    let mut last = m.ball.state;
    for _ in 0..QUARTER_STEPS {
        m.step(None);
        if let BallState::Shot(shot) = m.ball.state
            && !matches!(last, BallState::Shot(_))
        {
            shots[team_of(shot.shooter)] += 1;
        }
        if let (BallState::Shot(shot), BallState::Held(_)) = (last, m.ball.state)
            && shot.rim
        {
            rebounds += 1;
        }
        last = m.ball.state;
        for event in m.take_events() {
            match event {
                Event::Basket { dunk: true, .. } => dunks += 1,
                Event::Steal(_) => steals += 1,
                _ => {}
            }
        }
        if !matches!(
            m.phase,
            Phase::Live | Phase::Dead { .. } | Phase::Inbound { .. }
        ) {
            break;
        }
    }
    assert!(m.score[0] >= 8 && m.score[1] >= 8, "{:?}", m.score);
    assert!(m.score[0] < 90 && m.score[1] < 90, "{:?}", m.score);
    assert!(shots[0] >= 3 && shots[1] >= 3, "{shots:?}");
    assert!(
        dunks >= 1 && steals >= 1 && rebounds >= 1,
        "{dunks} {steals} {rebounds}"
    );
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let play = || {
        let mut m = Match::new(42, 3);
        for _ in 0..3_000 {
            m.step(None);
        }
        (m.score, m.players[0].pos, m.ball.pos)
    };
    assert_eq!(play(), play());
}

#[test]
fn every_player_and_the_ball_stay_on_the_court() {
    let mut m = Match::new(77, 6);
    for _ in 0..QUARTER_STEPS {
        m.step(None);
        for player in &m.players {
            assert!((0.0..=COURT_W).contains(&player.pos.x));
            assert!((0.0..=COURT_D).contains(&player.pos.z));
            assert!(player.pos.h >= 0.0 && player.pos.h < 80.0);
        }
        let ball = m.ball.pos;
        assert!((0.0..=COURT_W).contains(&ball.x) && (0.0..=COURT_D).contains(&ball.z));
        assert!(ball.h >= 0.0 && ball.h < 200.0, "{ball:?}");
    }
}

#[test]
fn a_defender_standing_in_the_lane_stops_a_straight_drive() {
    let mut m = live(20, 1);
    alone_with_ball(&mut m, 0, Vec3::new(300.0, HOOP_Z, 0.0));
    m.players[2].pos = Vec3::new(330.0, HOOP_Z, 0.0);
    let right = Input {
        stick: (1.0, 0.0),
        ..Input::default()
    };
    for _ in 0..40 {
        m.players[2].pos = Vec3::new(330.0, HOOP_Z, 0.0);
        m.players[2].vel = Vec3::ZERO;
        m.step(Some(right));
    }
    let gap = m.players[2].pos.flat_distance(m.players[0].pos);
    assert!(gap >= BODY - 1.0, "ran through: {gap}");
    assert!(m.players[0].pos.x < 330.0);
    assert_eq!(m.holder(), Some(0));
}

#[test]
fn a_pass_is_safe_for_its_first_steps_out_of_the_hand() {
    let mut m = live(21, 1);
    alone_with_ball(&mut m, 0, Vec3::new(200.0, HOOP_Z, 0.0));
    m.players[1].pos = Vec3::new(320.0, HOOP_Z, 0.0);
    // A defender right on the passer's hands.
    m.players[2].pos = m.ball.pos.floor() + Vec3::new(4.0, 0.0, 0.0);
    m.pass(0);
    for _ in 1..PASS_SAFE {
        m.move_ball();
        m.catch_ball();
        assert!(
            matches!(m.ball.state, BallState::Pass { .. }),
            "picked off at once"
        );
    }
}
