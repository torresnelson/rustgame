//! Rules, physics and computer tests for Kick.

use super::*;
use crate::ai::{Act, MAX_LEVEL};

const IDLE: Controls = Controls {
    stick: Vec2::ZERO,
    pass: false,
    shoot: false,
};

/// A match in open play at `level`, just after the kick-off whistle.
fn open_play(level: u32) -> Match {
    let mut m = Match::new(level);
    m.phase = Phase::Play;
    m
}

/// Lay everyone but `keep` on the grass along the far board, out of play.
fn bench(m: &mut Match, keep: &[usize]) {
    for i in 0..PLAYERS {
        if !keep.contains(&i) {
            let p = &mut m.players[i];
            p.pos = Vec2::new(30.0 + i as f32 * 50.0, WIDTH - PLAYER_RADIUS);
            p.vel = Vec2::ZERO;
            p.action = Action::Down { left: 1_000_000 };
        }
    }
}

/// Give player `i` the ball at `pos`, facing `facing`.
fn give(m: &mut Match, i: usize, pos: Vec2, facing: Vec2) {
    m.players[i] = Player::new(pos, facing.normalized());
    m.owner = Some(i);
    m.held = PROTECT_STEPS;
    m.ball = Ball {
        pos: m.players[i].foot(),
        ..Ball::default()
    };
    if team_of(i) == 0 && !is_keeper(i) {
        m.controlled = i;
    }
}

/// A loose ball at `pos` moving at `vel`.
fn loose(m: &mut Match, pos: Vec2, vel: Vec2) {
    m.owner = None;
    m.pass_target = None;
    m.ball = Ball {
        pos,
        vel,
        ..Ball::default()
    };
}

/// Steps until `done` or `limit` steps; returns the events seen.
fn run_until(
    m: &mut Match,
    limit: u32,
    controls: Controls,
    done: impl Fn(&Match) -> bool,
) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..limit {
        let event = m.step(controls);
        if event != Event::Nothing {
            events.push(event);
        }
        if done(m) {
            break;
        }
    }
    events
}

/// Hold shoot for `charge` steps with the ball, then let go.
fn shoot(m: &mut Match, charge: u32) {
    for _ in 0..charge {
        m.step(Controls {
            shoot: true,
            ..IDLE
        });
    }
    m.step(IDLE);
}

#[test]
fn a_ball_hit_at_pass_speed_rolls_about_that_far() {
    for distance in [40.0, 100.0, 150.0, 190.0] {
        let mut m = open_play(1);
        bench(&mut m, &[]);
        let start = Vec2::new(60.0, 40.0);
        loose(&mut m, start, Vec2::new(pass_speed(distance), 0.0));
        let mut arrived = None;
        for _ in 0..600 {
            m.roll();
            if arrived.is_none() && m.ball.pos.x - start.x >= distance {
                arrived = Some(m.ball.speed());
            }
        }
        let speed = arrived.unwrap_or_else(|| panic!("{distance} px: stopped short"));
        assert!(
            speed > 0.5 && speed < 2.0,
            "{distance} px: arrives at {speed}"
        );
        assert_eq!(m.ball.vel, Vec2::ZERO, "it comes to rest");
    }
    assert_eq!(pass_speed(1.0), PASS_MIN);
    assert_eq!(pass_speed(1_000.0), PASS_MAX);
}

#[test]
fn a_pass_reaches_the_teammate_it_is_meant_for() {
    for (to, at) in [
        (2, Vec2::new(300.0, 80.0)),
        (3, Vec2::new(250.0, 260.0)),
        (1, Vec2::new(120.0, 170.0)),
    ] {
        let mut m = open_play(1);
        bench(&mut m, &[4, to]);
        give(
            &mut m,
            4,
            Vec2::new(200.0, 170.0),
            at - Vec2::new(200.0, 170.0),
        );
        m.players[to] = Player::new(at, Vec2::new(-1.0, 0.0));
        m.step(Controls { pass: true, ..IDLE });
        assert_eq!(m.owner, None, "the ball is away");
        assert_eq!(m.pass_target, Some(to));
        assert_eq!(m.controlled, to, "control goes with the pass");
        assert!(m.take_sounds().contains(&Sound::Kick));
        run_until(&mut m, 200, IDLE, |m| m.owner.is_some());
        assert_eq!(m.owner, Some(to), "pass to {to} at {at:?}");
    }
}

#[test]
fn a_pass_picks_the_teammate_most_nearly_ahead() {
    let mut m = open_play(1);
    m.players[1].pos = Vec2::new(100.0, 170.0);
    m.players[2].pos = Vec2::new(300.0, 100.0);
    m.players[3].pos = Vec2::new(300.0, 240.0);
    give(&mut m, 4, Vec2::new(200.0, 170.0), Vec2::new(1.0, -0.6));
    assert_eq!(m.receiver(4), Some(2));
    m.players[4].facing = Vec2::new(1.0, 0.6).normalized();
    assert_eq!(m.receiver(4), Some(3));
    m.players[4].facing = Vec2::new(-1.0, 0.0);
    assert_eq!(m.receiver(4), Some(1));
    // Nobody that way: the pass goes into space.
    m.players[4].facing = Vec2::new(0.0, 1.0);
    m.players[3].pos = Vec2::new(500.0, 300.0);
    assert_eq!(m.receiver(4), None);
}

#[test]
fn a_goal_counts_only_between_the_posts_and_under_the_bar() {
    let line = |m: &Match| m.goal_line(0);
    // Straight in.
    let mut m = open_play(1);
    bench(&mut m, &[]);
    loose(
        &mut m,
        Vec2::new(LENGTH - 40.0, WIDTH / 2.0),
        Vec2::new(5.0, 0.0),
    );
    let events = run_until(&mut m, 60, IDLE, |m| m.in_net.is_some());
    assert_eq!(events, [Event::Goal(0)]);
    assert_eq!(m.score, [1, 0]);
    assert_eq!(m.in_net, Some(line(&m)));
    assert!(m.take_sounds().contains(&Sound::Goal));
    // Just inside a post, still in.
    let mut m = open_play(1);
    bench(&mut m, &[]);
    let y = GOAL_TOP + POST_RADIUS + BALL_RADIUS + 0.5;
    loose(&mut m, Vec2::new(LENGTH - 30.0, y), Vec2::new(4.0, 0.0));
    assert_eq!(
        run_until(&mut m, 60, IDLE, |m| m.in_net.is_some()),
        [Event::Goal(0)]
    );
    // Wide of the post: off the boards and back.
    for y in [GOAL_TOP - 8.0, GOAL_BOTTOM + 8.0, 40.0] {
        let mut m = open_play(1);
        bench(&mut m, &[]);
        loose(&mut m, Vec2::new(LENGTH - 30.0, y), Vec2::new(5.0, 0.0));
        let events = run_until(&mut m, 60, IDLE, |_| false);
        assert!(events.is_empty(), "wide at {y}: {events:?}");
        assert!(m.ball.vel.x < 0.0, "it comes back");
        assert!(m.ball.pos.x <= LENGTH - BALL_RADIUS);
        assert_eq!(m.score, [0, 0]);
    }
    // Over the bar: off the wall above the goal.
    let mut m = open_play(1);
    bench(&mut m, &[]);
    loose(
        &mut m,
        Vec2::new(LENGTH - 20.0, WIDTH / 2.0),
        Vec2::new(5.0, 0.0),
    );
    m.ball.z = CROSSBAR + 8.0;
    m.ball.vz = 1.0;
    let events = run_until(&mut m, 8, IDLE, |_| false);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(m.in_net, None);
    // Into the other net: the computer's goal.
    let mut m = open_play(1);
    bench(&mut m, &[]);
    loose(&mut m, Vec2::new(30.0, WIDTH / 2.0), Vec2::new(-5.0, 0.0));
    assert_eq!(
        run_until(&mut m, 60, IDLE, |m| m.in_net.is_some()),
        [Event::Goal(1)]
    );
}

#[test]
fn the_ball_rings_off_a_post() {
    let mut m = open_play(1);
    bench(&mut m, &[]);
    loose(
        &mut m,
        Vec2::new(LENGTH - 30.0, GOAL_TOP),
        Vec2::new(5.0, 0.0),
    );
    run_until(&mut m, 20, IDLE, |_| false);
    assert!(m.take_sounds().contains(&Sound::Post));
    assert!(m.ball.vel.x < 0.0, "back off the post");
    assert_eq!(m.score, [0, 0]);
}

#[test]
fn the_ball_never_leaves_the_pitch_or_the_net() {
    // Kicks in every direction at every speed from all over the pitch.
    for k in 0..400u64 {
        let mut m = open_play(1);
        bench(&mut m, &[]);
        let angle = k as f32 * 0.37;
        let speed = 1.0 + (k % 9) as f32;
        let pos = Vec2::new(
            10.0 + noise(k, 1) * (LENGTH - 20.0),
            10.0 + noise(k, 2) * (WIDTH - 20.0),
        );
        loose(&mut m, pos, Vec2::new(angle.cos(), angle.sin()) * speed);
        m.ball.vz = (k % 3) as f32;
        for _ in 0..300 {
            m.roll();
            let b = m.ball.pos;
            let on_pitch = (0.0..=LENGTH).contains(&b.x) && (0.0..=WIDTH).contains(&b.y);
            let in_net = m.in_net.is_some()
                && (GOAL_TOP..=GOAL_BOTTOM).contains(&b.y)
                && (-GOAL_DEPTH..=LENGTH + GOAL_DEPTH).contains(&b.x);
            assert!(on_pitch || in_net, "kick {k}: ball at {b:?}");
            assert!(m.ball.z >= 0.0);
        }
    }
}

#[test]
fn the_keeper_catches_a_weak_central_shot() {
    for level in [1, MAX_LEVEL] {
        let mut m = open_play(level);
        bench(&mut m, &[4, 5]);
        give(
            &mut m,
            4,
            Vec2::new(LENGTH - 130.0, WIDTH / 2.0),
            Vec2::new(1.0, 0.0),
        );
        m.players[5] = Player::new(
            Vec2::new(LENGTH - KEEPER_LINE, WIDTH / 2.0),
            Vec2::new(-1.0, 0.0),
        );
        shoot(&mut m, 1);
        assert!(m.take_sounds().contains(&Sound::Shot));
        run_until(&mut m, 120, IDLE, |m| {
            m.owner.is_some() || m.in_net.is_some()
        });
        assert_eq!(m.owner, Some(5), "level {level}: the keeper has it");
        assert_eq!(m.score, [0, 0]);
        assert!(m.take_sounds().contains(&Sound::Save));
        // Then rolls it out to a teammate.
        let mut m2 = m.clone();
        for p in &mut m2.players[6..] {
            p.action = Action::Run;
        }
        run_until(&mut m2, KEEPER_HOLD + 30, IDLE, |m| m.owner != Some(5));
        assert_ne!(m2.owner, Some(5), "level {level}: the keeper lets it go");
    }
}

#[test]
fn the_keeper_dives_at_a_hard_shot_for_the_corner() {
    let mut m = open_play(MAX_LEVEL);
    bench(&mut m, &[4, 5]);
    give(
        &mut m,
        4,
        Vec2::new(LENGTH - 120.0, WIDTH / 2.0),
        Vec2::ZERO,
    );
    m.players[5] = Player::new(
        Vec2::new(LENGTH - KEEPER_LINE, WIDTH / 2.0),
        Vec2::new(-1.0, 0.0),
    );
    let corner = Vec2::new(LENGTH, GOAL_BOTTOM - 6.0) - m.ball.pos;
    m.players[4].facing = corner.normalized();
    shoot(&mut m, CHARGE_STEPS);
    let mut dived = false;
    for _ in 0..60 {
        m.step(IDLE);
        dived |= matches!(m.players[5].action, Action::Dive { vel, .. } if vel.y > 0.0);
    }
    assert!(dived, "the keeper dives the right way");
}

#[test]
fn a_hard_shot_into_the_corner_beats_a_slow_keeper() {
    let mut m = open_play(1);
    bench(&mut m, &[4, 5]);
    give(
        &mut m,
        4,
        Vec2::new(LENGTH - 100.0, WIDTH / 2.0),
        Vec2::ZERO,
    );
    m.players[5] = Player::new(
        Vec2::new(LENGTH - KEEPER_LINE, WIDTH / 2.0),
        Vec2::new(-1.0, 0.0),
    );
    let corner = Vec2::new(LENGTH, GOAL_TOP + 6.0) - m.ball.pos;
    m.players[4].facing = corner.normalized();
    shoot(&mut m, CHARGE_STEPS);
    let events = run_until(&mut m, 60, IDLE, |m| m.in_net.is_some());
    assert_eq!(events, [Event::Goal(0)]);
}

#[test]
fn holding_shoot_hits_harder_and_the_stick_bends_the_shot() {
    let speed_after = |charge: u32| {
        let mut m = open_play(1);
        bench(&mut m, &[4]);
        give(&mut m, 4, Vec2::new(200.0, 170.0), Vec2::new(1.0, 0.0));
        shoot(&mut m, charge);
        assert_eq!(m.owner, None);
        m.ball.speed()
    };
    let tap = speed_after(1);
    let full = speed_after(CHARGE_STEPS);
    assert!(tap < SHOT_MIN + 0.5, "{tap}");
    assert!(full > SHOT_MAX - 0.5, "{full}");
    assert_eq!(
        full,
        speed_after(CHARGE_STEPS * 3),
        "the charge stops at full"
    );
    // Holding the stick down (across a shot to the right) curls it down;
    // up curls it up; nothing keeps it straight.
    let bend = |stick: Vec2| {
        let mut m = open_play(1);
        bench(&mut m, &[4]);
        give(&mut m, 4, Vec2::new(150.0, 170.0), Vec2::new(1.0, 0.0));
        shoot(&mut m, 20);
        // The shot's own step counts.
        assert_eq!(m.aftertouch, AFTERTOUCH_STEPS - 1);
        for _ in 0..AFTERTOUCH_STEPS {
            m.step(Controls { stick, ..IDLE });
        }
        m.ball.pos.y - 170.0
    };
    let straight = bend(Vec2::ZERO);
    assert!(straight.abs() < 1.0, "{straight}");
    assert!(bend(Vec2::new(0.0, 1.0)) > 20.0);
    assert!(bend(Vec2::new(0.0, -1.0)) < -20.0);
    // Pulling back lifts it.
    let mut m = open_play(1);
    bench(&mut m, &[4]);
    give(&mut m, 4, Vec2::new(150.0, 170.0), Vec2::new(1.0, 0.0));
    shoot(&mut m, CHARGE_STEPS);
    let mut top: f32 = 0.0;
    for _ in 0..AFTERTOUCH_STEPS {
        m.step(Controls {
            stick: Vec2::new(-1.0, 0.0),
            ..IDLE
        });
        top = top.max(m.ball.z);
    }
    assert!(top > CROSSBAR, "lofted to {top}");
}

#[test]
fn the_dribbler_keeps_the_ball_at_their_feet_as_they_turn() {
    let mut m = open_play(1);
    bench(&mut m, &[4]);
    give(&mut m, 4, Vec2::new(200.0, 170.0), Vec2::new(1.0, 0.0));
    for (k, stick) in [
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 1.0),
        Vec2::new(-1.0, 0.0),
        Vec2::new(0.6, -0.8),
    ]
    .into_iter()
    .enumerate()
    {
        for _ in 0..20 {
            m.step(Controls { stick, ..IDLE });
            assert_eq!(m.owner, Some(4), "turn {k}");
            let p = m.players[4];
            assert!((m.ball.pos.distance(p.pos) - FOOT).abs() < 0.01);
        }
        assert!(m.players[4].facing.dot(stick) > 0.99, "turns at once");
        assert!(m.players[4].vel.length() > DRIBBLE_SPEED * 0.9);
    }
}

#[test]
fn a_slow_ball_is_trapped_and_a_fast_one_glances_off() {
    let mut m = open_play(1);
    bench(&mut m, &[2]);
    m.players[2] = Player::new(Vec2::new(300.0, 100.0), Vec2::new(-1.0, 0.0));
    loose(&mut m, Vec2::new(270.0, 100.0), Vec2::new(3.0, 0.0));
    run_until(&mut m, 30, IDLE, |m| m.owner.is_some());
    assert_eq!(m.owner, Some(2));
    let mut m = open_play(1);
    bench(&mut m, &[7]);
    m.players[7] = Player::new(Vec2::new(300.0, 100.0), Vec2::new(-1.0, 0.0));
    m.players[7].action = Action::Down { left: 0 };
    m.players[7].action = Action::Run;
    loose(&mut m, Vec2::new(270.0, 100.0), Vec2::new(7.5, 0.0));
    let mut bounced = false;
    for _ in 0..10 {
        m.step(IDLE);
        bounced |= m.ball.vel.x < 0.0;
    }
    assert!(bounced, "it comes off the body");
    // A lofted ball flies over heads.
    let mut m = open_play(1);
    bench(&mut m, &[2]);
    m.players[2] = Player::new(Vec2::new(300.0, 100.0), Vec2::new(-1.0, 0.0));
    loose(&mut m, Vec2::new(280.0, 100.0), Vec2::new(3.0, 0.0));
    m.ball.z = PLAYER_HEIGHT + 6.0;
    m.step(IDLE);
    m.step(IDLE);
    assert_eq!(m.owner, None);
}

#[test]
fn a_slide_tackle_pokes_the_ball_away_and_floors_the_dribbler() {
    let mut m = open_play(1);
    bench(&mut m, &[3, 6]);
    give(&mut m, 6, Vec2::new(300.0, 200.0), Vec2::new(-1.0, 0.0));
    m.players[3] = Player::new(Vec2::new(270.0, 200.0), Vec2::new(1.0, 0.0));
    m.controlled = 3;
    m.step(Controls {
        stick: Vec2::new(1.0, 0.0),
        pass: true,
        shoot: false,
    });
    assert!(matches!(m.players[3].action, Action::Slide { .. }));
    run_until(&mut m, SLIDE_STEPS, IDLE, |m| m.owner != Some(6));
    assert_ne!(m.owner, Some(6), "the ball is won");
    assert!(m.take_sounds().contains(&Sound::Tackle));
    assert!(m.ball.vel.x > 1.0, "poked on the way of the slide");
    assert!(
        m.players[6].lock > 0,
        "the dribbler cannot take it straight back"
    );
    // The slider gets up only after the slide and a moment on the grass.
    let mut steps = 0;
    while !m.players[3].up() {
        m.step(IDLE);
        steps += 1;
    }
    assert!(steps + 2 >= GETUP_STEPS, "{steps}");
    // Slid into, a player goes down.
    let mut m = open_play(1);
    bench(&mut m, &[3, 7]);
    m.players[7] = Player::new(Vec2::new(300.0, 100.0), Vec2::new(-1.0, 0.0));
    m.players[3] = Player::new(Vec2::new(280.0, 100.0), Vec2::new(1.0, 0.0));
    loose(&mut m, Vec2::new(100.0, 300.0), Vec2::ZERO);
    m.controlled = 3;
    m.step(Controls { pass: true, ..IDLE });
    run_until(&mut m, SLIDE_STEPS, IDLE, |m| !m.players[7].up());
    assert!(matches!(m.players[7].action, Action::Down { .. }));
}

#[test]
fn a_ball_just_won_cannot_be_taken_straight_back() {
    let mut m = open_play(MAX_LEVEL);
    bench(&mut m, &[4, 9]);
    give(&mut m, 4, Vec2::new(200.0, 170.0), Vec2::new(1.0, 0.0));
    m.held = 0;
    m.players[9] = Player::new(m.ball.pos + Vec2::new(6.0, 0.0), Vec2::new(-1.0, 0.0));
    for _ in 0..PROTECT_STEPS - 2 {
        m.step(IDLE);
        assert_eq!(m.owner, Some(4));
    }
    // Stood on the ball for long enough, the defender wins it.
    run_until(&mut m, 300, IDLE, |m| m.owner != Some(4));
    assert_eq!(m.owner, Some(9));
}

#[test]
fn control_switches_to_the_teammate_nearest_the_ball() {
    let mut m = open_play(1);
    bench(&mut m, &[1, 2, 3, 4]);
    m.players[1].pos = Vec2::new(100.0, 170.0);
    m.players[2].pos = Vec2::new(300.0, 60.0);
    m.players[3].pos = Vec2::new(300.0, 280.0);
    m.players[4].pos = Vec2::new(400.0, 170.0);
    loose(&mut m, Vec2::new(120.0, 170.0), Vec2::ZERO);
    m.controlled = 4;
    m.step(IDLE);
    assert_eq!(m.controlled, 1);
    // Not for a hair: a teammate only a little nearer does not take over.
    let mut m = open_play(1);
    bench(&mut m, &[1, 2]);
    m.players[1].pos = Vec2::new(200.0, 100.0);
    m.players[2].pos = Vec2::new(200.0, 140.0);
    loose(&mut m, Vec2::new(200.0, 121.0), Vec2::ZERO);
    m.controlled = 1;
    m.step(IDLE);
    assert_eq!(m.controlled, 1);
    // The keeper is never the human's.
    let mut m = open_play(1);
    loose(&mut m, Vec2::new(14.0, 170.0), Vec2::ZERO);
    m.step(IDLE);
    assert_ne!(m.controlled, 0);
}

#[test]
fn kick_off_waits_then_whistles() {
    let mut m = Match::new(3);
    assert_eq!(
        m.phase,
        Phase::KickOff {
            left: KICKOFF_STEPS,
            team: 0
        }
    );
    assert_eq!(m.owner, Some(TEAM_SIZE - 1));
    assert_eq!(m.controlled, TEAM_SIZE - 1);
    let lined_up = m.players;
    for _ in 0..KICKOFF_STEPS - 1 {
        assert_eq!(
            m.step(Controls {
                stick: Vec2::new(1.0, 0.0),
                ..IDLE
            }),
            Event::Nothing
        );
    }
    assert_eq!(m.players, lined_up, "nobody moves before the whistle");
    assert_eq!(m.step(IDLE), Event::KickOff);
    assert_eq!(m.phase, Phase::Play);
    assert_eq!(m.take_sounds(), [Sound::Whistle]);
    // Everyone starts in their own half, the other side out of the circle.
    let middle = Vec2::new(LENGTH / 2.0, WIDTH / 2.0);
    for (i, p) in lined_up.iter().enumerate() {
        let own_half = (p.pos.x - LENGTH / 2.0) * m.attack[team_of(i)] <= 0.0;
        assert!(own_half, "{i}");
        if team_of(i) == 1 {
            assert!(p.pos.distance(middle) > CENTER_RADIUS, "{i}");
        }
    }
}

#[test]
fn a_goal_is_celebrated_then_the_other_side_kicks_off() {
    let mut m = open_play(1);
    bench(&mut m, &[]);
    loose(
        &mut m,
        Vec2::new(LENGTH - 20.0, WIDTH / 2.0),
        Vec2::new(5.0, 0.0),
    );
    run_until(&mut m, 20, IDLE, |m| m.in_net.is_some());
    assert_eq!(
        m.phase,
        Phase::Goal {
            left: GOAL_STEPS,
            team: 0
        }
    );
    let clock = m.clock;
    for _ in 0..GOAL_STEPS {
        m.step(IDLE);
    }
    assert_eq!(m.clock, clock, "the clock stops for the goal");
    assert!(matches!(m.phase, Phase::KickOff { team: 1, .. }));
    assert_eq!(m.owner, Some(2 * TEAM_SIZE - 1));
    assert_eq!(m.in_net, None);
    assert_eq!(m.score, [1, 0]);
}

#[test]
fn a_half_ends_on_time_and_the_ends_change() {
    let mut m = open_play(2);
    // The computer may score meanwhile (the clock stops for goals); time
    // still runs out after 60 s of play.
    let mut events = Vec::new();
    let mut played = 0;
    for _ in 0..3 * HALF_STEPS {
        played += u32::from(m.phase == Phase::Play);
        let e = m.step(IDLE);
        if e != Event::Nothing {
            events.push(e);
        }
        if e == Event::HalfTime {
            break;
        }
    }
    assert_eq!(played, HALF_STEPS);
    assert_eq!(events.last(), Some(&Event::HalfTime));
    assert!(
        events[..events.len() - 1]
            .iter()
            .all(|e| matches!(e, Event::Goal(_) | Event::KickOff))
    );
    assert_eq!(m.phase, Phase::HalfTime { left: BREAK_STEPS });
    assert!(m.take_sounds().contains(&Sound::LongWhistle));
    for _ in 0..BREAK_STEPS {
        m.step(IDLE);
    }
    assert_eq!(m.half, 2);
    assert_eq!(m.clock, 0);
    assert_eq!(m.attack, [-1.0, 1.0]);
    assert!(matches!(m.phase, Phase::KickOff { team: 1, .. }));
    assert_eq!(m.goal_line(0), 0.0, "now the human attacks the left goal");
    m.phase = Phase::Play;
    m.clock = HALF_STEPS - 1;
    assert_eq!(m.step(IDLE), Event::FullTime);
    assert_eq!(m.phase, Phase::FullTime);
    assert_eq!(m.step(IDLE), Event::Nothing);
}

#[test]
fn the_time_left_counts_down_only_in_play() {
    let mut m = Match::new(1);
    for _ in 0..KICKOFF_STEPS {
        m.step(IDLE);
    }
    assert_eq!(m.time_left(), HALF_STEPS);
    for _ in 0..60 {
        m.step(IDLE);
    }
    assert_eq!(m.time_left(), HALF_STEPS - 60);
}

#[test]
fn the_computer_gets_better_with_each_level() {
    for level in 1..MAX_LEVEL {
        let (a, b) = (skill(level), skill(level + 1));
        assert!(b.speed > a.speed && b.think <= a.think && b.aim < a.aim);
        assert!(b.keeper > a.keeper && b.keeper_delay <= a.keeper_delay);
        assert!(b.slide > a.slide && b.steal > a.steal);
    }
    assert!(
        skill(MAX_LEVEL).speed * RUN_SPEED > RUN_SPEED,
        "the top level outruns you"
    );
    assert_eq!(skill(0), skill(1));
    assert_eq!(skill(99), skill(MAX_LEVEL));
}

#[test]
fn the_computer_presses_the_ball_and_slides_in() {
    let mut m = open_play(MAX_LEVEL);
    give(&mut m, 4, Vec2::new(300.0, 170.0), Vec2::new(1.0, 0.0));
    let nearest = (6..10)
        .min_by(|&a, &b| {
            let d = |i: usize| m.players[i].pos.distance(m.ball.pos);
            d(a).total_cmp(&d(b))
        })
        .unwrap();
    let before = m.players[nearest].pos.distance(m.ball.pos);
    let mut closest = before;
    let mut slid = false;
    for _ in 0..40 {
        m.step(IDLE);
        closest = closest.min(m.players[nearest].pos.distance(m.ball.pos));
        slid |= (5..10).any(|i| matches!(m.players[i].action, Action::Slide { .. }));
    }
    assert!(closest < before - 10.0, "it closes in");
    assert!(slid, "and slides in");
    assert_ne!(
        m.owner,
        Some(4),
        "standing still with the ball, the human loses it"
    );
}

#[test]
fn the_computer_dribbles_at_goal_and_shoots_in_range() {
    let mut m = open_play(MAX_LEVEL);
    bench(&mut m, &[0, 9]);
    give(&mut m, 9, Vec2::new(300.0, 170.0), Vec2::new(-1.0, 0.0));
    let events = run_until(&mut m, 400, IDLE, |m| m.owner != Some(9));
    assert!(events.is_empty());
    assert!(m.take_sounds().contains(&Sound::Shot), "it shoots");
    assert!(m.ball.vel.x < -SHOT_MIN * 0.8, "at the human's goal");
}

#[test]
fn the_computer_passes_when_pressed() {
    let mut m = open_play(MAX_LEVEL);
    bench(&mut m, &[2, 7, 8]);
    give(&mut m, 7, Vec2::new(400.0, 100.0), Vec2::new(-1.0, 0.0));
    m.players[8] = Player::new(Vec2::new(380.0, 240.0), Vec2::new(-1.0, 0.0));
    m.players[2] = Player::new(Vec2::new(380.0, 100.0), Vec2::new(1.0, 0.0));
    m.players[2].action = Action::Down { left: 1_000 };
    assert_eq!(ai::best_pass(&m, 7), Some(8));
    let mut passed = false;
    for _ in 0..30 {
        m.step(IDLE);
        passed |= m.pass_target == Some(8);
    }
    assert!(passed);
}

#[test]
fn a_whole_match_runs_to_full_time_with_the_ball_in_play() {
    for level in [1, 4, MAX_LEVEL] {
        let mut m = Match::new(level);
        let mut goals = 0;
        let mut kicks = 0;
        for step in 0..3 * HALF_STEPS {
            // The human runs at the ball and shoots now and then.
            let ctrl = m.players[m.controlled];
            let controls = Controls {
                stick: (m.ball.pos - ctrl.pos).normalized(),
                pass: step % 97 == 0,
                shoot: step % 50 < 10,
            };
            match m.step(controls) {
                Event::Goal(_) => goals += 1,
                Event::FullTime => break,
                _ => {}
            }
            kicks += m
                .take_sounds()
                .iter()
                .filter(|s| matches!(s, Sound::Kick | Sound::Shot))
                .count();
            let b = m.ball.pos;
            assert!((-GOAL_DEPTH..=LENGTH + GOAL_DEPTH).contains(&b.x), "{b:?}");
            assert!((0.0..=WIDTH).contains(&b.y), "{b:?}");
            for p in &m.players {
                assert!((0.0..=LENGTH).contains(&p.pos.x) && (0.0..=WIDTH).contains(&p.pos.y));
            }
            assert!(!is_keeper(m.controlled));
        }
        assert_eq!(m.phase, Phase::FullTime, "level {level}");
        assert_eq!(goals, m.score[0] + m.score[1]);
        assert!(
            kicks > 30,
            "level {level}: the ball moves about ({kicks} kicks)"
        );
    }
}

#[test]
fn the_top_level_scores_against_a_side_that_stands_still() {
    let mut m = Match::new(MAX_LEVEL);
    for _ in 0..2 * HALF_STEPS + 1_000 {
        if m.step(IDLE) == Event::FullTime {
            break;
        }
    }
    assert!(m.score[1] > m.score[0], "{:?}", m.score);
}

#[test]
fn a_stick_needs_a_push_past_the_dead_zone() {
    let start = Vec2::new(100.0, 100.0);
    assert_eq!(stick_tilt(start, start + Vec2::new(3.0, 0.0)), Vec2::ZERO);
    assert_eq!(
        stick_tilt(start, start + Vec2::new(15.0, 0.0)),
        Vec2::new(0.5, 0.0)
    );
    let far = stick_tilt(start, start + Vec2::new(0.0, -200.0));
    assert!((far.length() - 1.0).abs() < 1e-5 && far.y < 0.0);
}

#[test]
fn the_ai_acts_only_with_the_ball_it_has() {
    // A pass or shot asked for without the ball does nothing.
    let mut m = open_play(1);
    bench(&mut m, &[2]);
    loose(&mut m, Vec2::new(100.0, 100.0), Vec2::ZERO);
    let before = m.ball;
    m.act(
        2,
        Intent {
            act: Act::Shoot {
                dir: Vec2::new(1.0, 0.0),
                power: 1.0,
            },
            ..Intent::default()
        },
    );
    m.act(
        2,
        Intent {
            act: Act::Pass(None),
            ..Intent::default()
        },
    );
    assert_eq!(m.ball, before);
}
