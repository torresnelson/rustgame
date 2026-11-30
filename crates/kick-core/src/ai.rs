//! The computer's players, for both sides (all but the one the human
//! works). Each step every player gets an [`Intent`]: a velocity, a way
//! to face and maybe a kick, slide or dive.
//!
//! - **Keepers** stand on the line from the middle of their goal to the
//!   ball, coming out to narrow the angle when it is near; they move
//!   across to a shot they can reach and dive at one they cannot, rush a
//!   slow loose ball in their area, and roll the ball out to an open
//!   teammate after [`KEEPER_HOLD`] steps.
//! - **Out of possession** the nearest player presses the ball (leading
//!   it, and sliding in at a dribbler now and then), the second covers
//!   between the ball and goal, the rest hold a formation that shifts
//!   with the ball.
//! - **In possession** the dribbler runs at goal, sidesteps the nearest
//!   defender in front, shoots once in range (aiming away from the
//!   keeper, with an error that shrinks with the level) and passes to an
//!   open teammate when pressed; the others push up into support.
//!
//! Decisions to kick or slide come every [`Skill::think`] steps (staggered
//! by player), so slower levels react later. The level also sets speed,
//! aim, the keepers' reach and timing, and how often they win the ball.

use crate::*;

/// The levels of the computer side, 1 to this.
pub const MAX_LEVEL: u32 = 8;
/// The human's teammates play at this level (at full speed).
pub const TEAMMATE_LEVEL: u32 = 4;
/// The presser slides in from this far from the ball.
pub const SLIDE_RANGE: f32 = 24.0;
/// A dribbler with a defender this close in front looks for a pass.
pub const PRESSURE: f32 = 30.0;
/// A dribbler sidesteps a defender this close in front.
pub const DODGE: f32 = 50.0;
/// A dribbler gives the ball up to a teammate after this long.
pub const HOLD_MAX: u32 = 180;
/// A pass lane is blocked by an opponent this close to it.
pub const LANE: f32 = 10.0;
/// A keeper sees a ball this many steps from goal as a shot and stands
/// set for it.
pub const SHOT_SEEN: f32 = 45.0;

/// Kick-off spots as parts of (length, width) for a side attacking to the
/// right, by slot: keeper, back, two wings, forward.
pub const KICKOFF: [(f32, f32); TEAM_SIZE] = [
    (KEEPER_LINE / LENGTH, 0.5),
    (0.18, 0.5),
    (0.36, 0.25),
    (0.36, 0.75),
    (0.40, 0.5),
];
/// Formation spots in open play, before the shift with the ball.
pub const HOME: [(f32, f32); TEAM_SIZE] = [
    (KEEPER_LINE / LENGTH, 0.5),
    (0.22, 0.5),
    (0.45, 0.2),
    (0.45, 0.8),
    (0.66, 0.5),
];

/// How well a side plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skill {
    /// Running speed, times [`RUN_SPEED`].
    pub speed: f32,
    /// Steps between decisions to kick or slide.
    pub think: u64,
    /// The most a shot strays from its aim, radians.
    pub aim: f32,
    /// The keeper's reach, times [`KEEPER_REACH`] and [`DIVE_REACH`].
    pub keeper: f32,
    /// Steps after a kick before the keeper moves to it: low levels
    /// react late.
    pub keeper_delay: u64,
    /// Chance the presser slides in when it thinks and is close.
    pub slide: f32,
    /// Chance a step that a player at the dribbler's ball takes it.
    pub steal: f32,
    /// Shots are taken from this close to goal.
    pub shoot_range: f32,
}

/// The skill of a computer side at `level` (1 to [`MAX_LEVEL`]): from
/// slow, late and wild at 1 to quick, sharp and sure at the top.
pub fn skill(level: u32) -> Skill {
    let t = (level.clamp(1, MAX_LEVEL) - 1) as f32 / (MAX_LEVEL - 1) as f32;
    let lerp = |a: f32, b: f32| a + (b - a) * t;
    Skill {
        speed: lerp(0.8, 1.04),
        think: lerp(24.0, 6.0).round() as u64,
        aim: lerp(0.3, 0.05),
        keeper: lerp(0.6, 1.0),
        keeper_delay: lerp(9.0, 2.0).round() as u64,
        slide: lerp(0.05, 0.4),
        steal: lerp(0.02, 0.07),
        shoot_range: lerp(120.0, 190.0),
    }
}

/// What a player means to do with the ball.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Act {
    #[default]
    None,
    /// Pass to that teammate, or (`None`) the one the player faces.
    Pass(Option<usize>),
    /// Shoot along `dir`, `power` 0 to 1.
    Shoot { dir: Vec2, power: f32 },
    /// Slide tackle along the direction.
    Slide(Vec2),
    /// A keeper's dive at that velocity.
    Dive(Vec2),
}

/// What a player means to do this step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Intent {
    /// The velocity wanted.
    pub vel: Vec2,
    /// The way to face, else the way they run.
    pub face: Option<Vec2>,
    pub act: Act,
}

/// The computer's intent for player `i`.
pub fn plan(m: &Match, i: usize) -> Intent {
    if is_keeper(i) {
        keeper(m, i)
    } else {
        outfield(m, i)
    }
}

/// Whether player `i` makes a decision this step.
fn thinks(m: &Match, i: usize, skill: &Skill) -> bool {
    (m.steps + i as u64 * 5).is_multiple_of(skill.think.max(1))
}

/// A velocity from `from` to `to` at `speed`, easing off in the last
/// 10 px so players settle instead of overshooting.
fn toward(from: Vec2, to: Vec2, speed: f32) -> Vec2 {
    let d = to - from;
    let distance = d.length();
    if distance < 1.5 {
        Vec2::ZERO
    } else {
        d.normalized() * (speed * (distance / 10.0).min(1.0))
    }
}

/// The distance from `p` to the segment `a`-`b`.
fn to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = if ab.dot(ab) > 0.0 {
        ((p - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    p.distance(a + ab * t)
}

/// The players of `team`.
fn side(team: usize) -> std::ops::Range<usize> {
    team * TEAM_SIZE..(team + 1) * TEAM_SIZE
}

fn keeper(m: &Match, i: usize) -> Intent {
    let p = m.players[i];
    let team = team_of(i);
    let skill = m.skill(team);
    let goal = m.own_goal(team);
    let out = m.attack[team];
    let speed = RUN_SPEED * skill.speed;
    let ball = m.ball;
    let look = (ball.pos - p.pos).normalized();
    let face = (look != Vec2::ZERO).then_some(look);
    if m.owner == Some(i) {
        let act = if m.held >= KEEPER_HOLD {
            Act::Pass(best_pass(m, i))
        } else {
            Act::None
        };
        return Intent {
            vel: Vec2::ZERO,
            face: Some(Vec2::new(out, 0.0)),
            act,
        };
    }
    if !p.up() {
        return Intent::default();
    }
    // A shot coming: stand set for the keeper's reaction time after the
    // kick, then move across to it, or dive to meet its line as it
    // arrives if it is out of reach. A long shot gives more time.
    if m.owner.is_none() && ball.vel.x * out < -1.0 {
        let t = (p.pos.x - ball.pos.x) / ball.vel.x;
        let y_at = ball.pos.y + ball.vel.y * t.max(0.0);
        let on_target = (GOAL_TOP - 12.0..=GOAL_BOTTOM + 12.0).contains(&y_at);
        if on_target && (0.0..SHOT_SEEN).contains(&t) {
            if m.steps.saturating_sub(m.kicked) < skill.keeper_delay {
                return Intent {
                    vel: Vec2::ZERO,
                    face,
                    act: Act::None,
                };
            }
            let gap = y_at - p.pos.y;
            let reach = KEEPER_REACH * skill.keeper;
            if gap.abs() > reach && t <= DIVE_STEPS as f32 {
                let speed = (gap.abs() - reach * 0.5) / t.max(1.0);
                return Intent {
                    vel: Vec2::ZERO,
                    face,
                    act: Act::Dive(Vec2::new(0.0, gap.signum() * speed)),
                };
            }
            let spot = Vec2::new(p.pos.x, y_at.clamp(GOAL_TOP - 6.0, GOAL_BOTTOM + 6.0));
            return Intent {
                vel: toward(p.pos, spot, speed),
                face,
                act: Act::None,
            };
        }
    }
    let to_ball = ball.pos.distance(goal);
    // A slow loose ball in the area: go and get it.
    if m.owner.is_none() && to_ball < AREA_RADIUS - 6.0 && ball.speed() < 3.5 {
        return Intent {
            vel: toward(p.pos, ball.pos, speed),
            face,
            act: Act::None,
        };
    }
    // Guard the line from goal to ball, further out as the ball nears.
    let off = if to_ball < AREA_RADIUS * 1.6 {
        (to_ball * 0.25).clamp(KEEPER_LINE, 20.0)
    } else {
        KEEPER_LINE
    };
    let mut guard = goal + (ball.pos - goal).normalized() * off;
    guard.y = guard.y.clamp(GOAL_TOP + 4.0, GOAL_BOTTOM - 4.0);
    if (guard.x - goal.x) * out < KEEPER_LINE * 0.5 {
        guard.x = goal.x + out * KEEPER_LINE * 0.5;
    }
    Intent {
        vel: toward(p.pos, guard, speed),
        face,
        act: Act::None,
    }
}

/// How many outfield teammates of `i`, on their feet, are nearer where
/// the ball is going: 0 for the one who presses, 1 for the cover.
fn chase_rank(m: &Match, i: usize) -> usize {
    let ahead = m.ball.pos + m.ball.vel * 4.0;
    let mine = m.players[i].pos.distance(ahead);
    side(team_of(i))
        .filter(|&j| j != i && !is_keeper(j) && m.players[j].up())
        .filter(|&j| {
            let theirs = m.players[j].pos.distance(ahead);
            theirs < mine || (theirs == mine && j < i)
        })
        .count()
}

/// Player `i`'s place in the formation, shifted towards the ball and
/// pushed up when their side has it.
pub fn home(m: &Match, i: usize, attacking: bool) -> Vec2 {
    let team = team_of(i);
    let slot = i % TEAM_SIZE;
    let (fx, fy) = HOME[slot];
    let (bx, by) = if m.attack[team] > 0.0 {
        (m.ball.pos.x / LENGTH, m.ball.pos.y / WIDTH)
    } else {
        (1.0 - m.ball.pos.x / LENGTH, 1.0 - m.ball.pos.y / WIDTH)
    };
    let mut fx = fx + (bx - 0.5) * 0.45;
    if attacking {
        fx += if slot == TEAM_SIZE - 1 { 0.14 } else { 0.06 };
    } else {
        fx -= 0.04;
    }
    let fy = fy + (by - 0.5) * 0.3;
    m.spot(team, (fx.clamp(0.08, 0.92), fy.clamp(0.08, 0.92)))
}

fn outfield(m: &Match, i: usize) -> Intent {
    let p = m.players[i];
    let team = team_of(i);
    let skill = m.skill(team);
    let speed = RUN_SPEED * skill.speed;
    if !p.up() {
        return Intent::default();
    }
    let ball = m.ball;
    if m.owner == Some(i) {
        return dribble(m, i, &skill);
    }
    let run = |target: Vec2, speed: f32| Intent {
        vel: toward(p.pos, target, speed),
        face: None,
        act: Act::None,
    };
    if m.pass_target == Some(i) && m.owner.is_none() {
        return run(ball.pos + ball.vel * 4.0, speed);
    }
    let has = m.possession();
    let keeper_has = m.owner.is_some_and(is_keeper);
    if has != Some(team) && !keeper_has {
        match chase_rank(m, i) {
            0 => {
                let lead = (p.pos.distance(ball.pos) / (2.0 * speed)).min(20.0);
                let mut intent = run(ball.pos + ball.vel * lead, speed);
                let to = ball.pos - p.pos;
                if m.owner.is_some()
                    && to.length() < SLIDE_RANGE
                    && to.length() > CONTROL_RADIUS - 2.0
                    && thinks(m, i, &skill)
                    && noise(m.steps, i + PLAYERS) < skill.slide
                {
                    intent.act = Act::Slide(to.normalized());
                }
                return intent;
            }
            1 => {
                let goal = m.own_goal(team);
                return run(goal + (ball.pos - goal) * 0.55, speed);
            }
            _ => {}
        }
    }
    run(home(m, i, has == Some(team)), speed * 0.85)
}

/// The computer's dribbler: at goal, round the nearest defender in
/// front, shooting in range and passing when pressed.
fn dribble(m: &Match, i: usize, skill: &Skill) -> Intent {
    let p = m.players[i];
    let team = team_of(i);
    let goal_x = m.goal_line(team);
    let keeper = m.players[(1 - team) * TEAM_SIZE];
    let aim_y = if keeper.pos.y < WIDTH / 2.0 {
        GOAL_BOTTOM - 12.0
    } else {
        GOAL_TOP + 12.0
    };
    let to_goal = Vec2::new(goal_x, aim_y) - p.pos;
    let distance = to_goal.length();
    let mut dir = (Vec2::new(goal_x, WIDTH / 2.0) - p.pos).normalized();
    let threat = side(1 - team)
        .map(|j| m.players[j].pos)
        .filter(|o| (*o - p.pos).dot(dir) > 0.0)
        .map(|o| (o, o.distance(p.pos)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((o, d)) = threat.filter(|(_, d)| *d < DODGE) {
        let away = if (o - p.pos).dot(dir.perp()) > 0.0 {
            -1.0
        } else {
            1.0
        };
        dir = (dir + dir.perp() * (away * 0.9 * (1.0 - d / DODGE + 0.3))).normalized();
    }
    // Keep off the boards.
    if p.pos.y < 20.0 && dir.y < 0.0 || p.pos.y > WIDTH - 20.0 && dir.y > 0.0 {
        dir = Vec2::new(dir.x.signum(), 0.0);
    }
    let mut act = Act::None;
    if thinks(m, i, skill) && m.held as u64 > skill.think / 2 {
        let pressed = threat.is_some_and(|(_, d)| d < PRESSURE);
        if distance < skill.shoot_range && (p.pos.x - goal_x).abs() > 16.0 {
            let error = (noise(m.steps, i) - 0.5) * 2.0 * skill.aim;
            act = Act::Shoot {
                dir: to_goal.normalized().rotated(error),
                power: (0.55 + distance / 320.0).min(1.0),
            };
        } else if (pressed || m.held > HOLD_MAX)
            && let Some(j) = best_pass(m, i)
        {
            act = Act::Pass(Some(j));
        }
    }
    Intent {
        vel: dir * (DRIBBLE_SPEED * skill.speed),
        face: Some(dir),
        act,
    }
}

/// The best teammate for `i` to pass to: open, forward and not too far,
/// with no opponent across the lane.
pub fn best_pass(m: &Match, i: usize) -> Option<usize> {
    let team = team_of(i);
    let from = m.players[i].pos;
    let mut best: Option<(f32, usize)> = None;
    for j in side(team) {
        if j == i || is_keeper(j) {
            continue;
        }
        let to = m.players[j].pos;
        let distance = from.distance(to);
        if !(30.0..=PASS_RANGE).contains(&distance) {
            continue;
        }
        let opponents = side(1 - team).map(|o| m.players[o].pos);
        if opponents
            .clone()
            .any(|o| to_segment(o, from, to) < LANE && o.distance(from) > CONTROL_RADIUS)
        {
            continue;
        }
        let open = opponents.map(|o| o.distance(to)).fold(60.0, f32::min);
        let forward = (to.x - from.x) * m.attack[team];
        let score = open + forward * 0.25 - distance * 0.05;
        if best.is_none_or(|(s, _)| score > s) {
            best = Some((score, j));
        }
    }
    best.map(|(_, j)| j)
}
