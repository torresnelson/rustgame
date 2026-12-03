//! QA soak and sweep runs: scripted players fly whole runs into late
//! laps through `Field::step`, and every step is checked against the
//! rules' invariants (no NaN, the ship in its zone, the score never
//! falls, the danger in range, the chain consistent with its multiplier,
//! legal legs, bounded lists, no stall). The committed runs are short;
//! set `SKYFIRE_QA_SEEDS` and `SKYFIRE_QA_STEPS` and run the ignored
//! `qa_soak_hunt` in release to hunt with more.

use super::*;

/// How a soak player flies a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Sits under the lowest enemy (or the boss), high, fire held; bombs
    /// now and then, fires the active once charged.
    Hunter,
    /// A random key set every step (the cat on the keyboard), bombs and
    /// actives at random.
    Masher,
    /// Holds nothing at all in fights (the idle player).
    Idle,
}

/// What a soak run saw.
#[derive(Clone, Debug, Default)]
pub struct Soak {
    pub steps: u32,
    pub laps: u32,
    pub run_sector: u32,
    pub score: u32,
    pub best_chain: u32,
    pub escapes: u32,
    pub clears: u32,
    pub victories: u32,
    pub losses: u32,
    pub max_danger: u32,
    pub max_bullets: usize,
    pub max_enemies: usize,
    pub longest_leg: (u32, String),
    pub danger_ups: u32,
    /// Bosses that fell on a step that reported another event (the
    /// game never sees the clear).
    pub hidden_clears: u32,
}

/// Whether a leg may follow another in one step.
fn legal(from: Leg, to: Leg, event: Event) -> bool {
    use Leg::*;
    if std::mem::discriminant(&from) == std::mem::discriminant(&to) {
        return true;
    }
    match (from, to) {
        (Waves, Warning(_)) => true,
        (Warning(_), Boss) => true,
        // The boss falls or escapes: salvage, or the route or the jump
        // when no pod is left (the final goes to its jump).
        (Boss, Salvage | Route(_) | Clear(_)) => true,
        (Salvage, Route(_) | Clear(_)) => true,
        (Route(_), Clear(_)) => true,
        (Clear(_), Waves | Dock(_) | Victory(_)) => true,
        (Dock(_), Route(_) | Clear(_)) => true,
        (Victory(_), Waves) => event == Event::LapStart,
        _ => false,
    }
}

/// The longest a leg may last before the run counts as stalled (the
/// salvage and the route wait for the player, whom these bots never
/// keep waiting long).
fn leg_limit(field: &Field) -> u32 {
    match field.leg {
        Leg::Waves => STAGE_STEPS + LINGER_STEPS + 2,
        Leg::Warning(_) => WARNING_STEPS + 2,
        // Escape after the timeout (twice as long while dilated), then
        // the climb out; the final overloads instead and must fall.
        Leg::Boss if field.is_final() => 40_000,
        Leg::Boss => 2 * BOSS_TIMEOUT + 2_000,
        Leg::Salvage => 3_000,
        Leg::Route(_) => ROUTE_WAIT + 600,
        Leg::Clear(_) => CLEAR_STEPS + 2,
        Leg::Dock(_) => DOCK_STEPS + 2,
        Leg::Victory(_) => VICTORY_STEPS + 2,
    }
}

fn finite(x: f32, y: f32) -> bool {
    x.is_finite() && y.is_finite()
}

/// Check every invariant of `field` after a step from `before` that
/// brought `event`; `None` if all hold, else what broke.
pub fn broken(before: &Field, field: &Field, event: Event) -> Option<String> {
    let ship = field.ship;
    if !finite(ship.x, ship.y) {
        return Some(format!("ship not finite {ship:?}"));
    }
    if ship.in_play()
        && !((SHIP_LEFT..=SHIP_RIGHT).contains(&ship.x)
            && (PLAYER_TOP..=SHIP_BOTTOM).contains(&ship.y))
    {
        return Some(format!("ship out of its zone {:?}", ship.pos()));
    }
    for s in &field.shots {
        if !finite(s.x, s.y) || !finite(s.vx, s.vy) {
            return Some(format!("shot not finite {s:?}"));
        }
    }
    for b in &field.bullets {
        if !finite(b.x, b.y) || !finite(b.vx, b.vy) {
            return Some(format!("bullet not finite {b:?}"));
        }
    }
    for e in &field.enemies {
        if !finite(e.x, e.y) || !e.time.is_finite() {
            return Some(format!("enemy not finite {e:?}"));
        }
    }
    if let Some(boss) = field.boss
        && (!finite(boss.x, boss.y) || boss.hp > boss.max_hp)
    {
        return Some(format!("boss broken {boss:?}"));
    }
    if field.score < before.score {
        return Some(format!("score fell {} -> {}", before.score, field.score));
    }
    let (base, d) = (field.base(), field.difficulty());
    if !(base <= d && d <= DANGER_MAX) {
        return Some(format!("danger {d} outside base {base}..={DANGER_MAX}"));
    }
    let fraction = field.danger_fraction();
    if !(0.0..=1.0).contains(&fraction) || !field.danger_raw().is_finite() {
        return Some(format!(
            "danger fraction {fraction} raw {}",
            field.danger_raw()
        ));
    }
    // Within a sector, with no easing on either side, the danger never
    // falls.
    let same_sector =
        before.stage == field.stage && before.lap == field.lap && before.node == field.node;
    if same_sector && before.ease == 0 && field.ease == 0 && d < before.difficulty() {
        return Some(format!("danger fell {} -> {d}", before.difficulty()));
    }
    if field.combat < before.combat || field.combat > before.combat + 1 {
        return Some(format!("combat time {} -> {}", before.combat, field.combat));
    }
    let chain = field.chain;
    let tiers = CHAIN_TIERS.iter().filter(|&&t| chain.links >= t).count() as u32;
    if chain.mul() != (1 + tiers).min(CHAIN_MAX_MUL) || chain.mul() > CHAIN_MAX_MUL {
        return Some(format!("chain multiplier {chain:?}"));
    }
    if chain.gauge > CHAIN_STEPS || chain.best < chain.links || chain.best < before.chain.best {
        return Some(format!("chain {chain:?} after {:?}", before.chain));
    }
    // A chain only shrinks by a hit, a bomb or an empty gauge (kills
    // later in the same step add to what is left), and only a lost ship
    // takes it below the floor of the tier below.
    let lost = field.lives < before.lives || field.ship.respawn > before.ship.respawn;
    let dropped = field.hits > before.hits
        || field.bombs < before.bombs
        || field.sector_bombs > before.sector_bombs
        || before.chain.gauge <= 1;
    if chain.links < before.chain.links && !(dropped || lost) {
        return Some(format!("chain shrank {:?} -> {chain:?}", before.chain));
    }
    if chain.links < before.chain.floor_below() && !lost {
        return Some(format!(
            "chain fell past a tier {:?} -> {chain:?}",
            before.chain
        ));
    }
    if field.lives > MAX_LIVES
        || field.bombs > field.stats.bombs_max.max(MAX_BOMBS)
        || field.scrap > SCRAP_MAX
    {
        return Some(format!(
            "counts lives {} bombs {} scrap {}",
            field.lives, field.bombs, field.scrap
        ));
    }
    if !(1..=RUN_STAGES).contains(&field.stage) || field.lap < before.lap {
        return Some(format!("stage {} lap {}", field.stage, field.lap));
    }
    if field.lap != before.lap && (field.lap != before.lap + 1 || event != Event::LapStart) {
        return Some(format!("lap {} -> {} on {event:?}", before.lap, field.lap));
    }
    if field.run_sector() < before.run_sector() {
        return Some("run sector fell".to_string());
    }
    if !legal(before.leg, field.leg, event) {
        return Some(format!(
            "leg {:?} -> {:?} on {event:?}",
            before.leg, field.leg
        ));
    }
    if field.shots.len() > MAX_SHOTS
        || field.bullets.len() > 400
        || field.enemies.len() > 100
        || field.pops.len() > 300
        || field.drops.len() > 200
        || field.pedestals.len() > 8
    {
        return Some(format!(
            "lists shots {} bullets {} enemies {} pops {} drops {} pods {}",
            field.shots.len(),
            field.bullets.len(),
            field.enemies.len(),
            field.pops.len(),
            field.drops.len(),
            field.pedestals.len()
        ));
    }
    match event {
        Event::StageClear => {
            let Some(tally) = field.tally else {
                return Some("a clear with no tally".to_string());
            };
            if field.score - before.score < tally.boss + tally.bonus() {
                return Some(format!("tally {tally:?} not paid"));
            }
            if tally.sector != field.run_sector() {
                return Some(format!(
                    "tally sector {} vs {}",
                    tally.sector,
                    field.run_sector()
                ));
            }
        }
        Event::Victory => {
            let pay = (VICTORY_POINTS + VICTORY_LIFE_POINTS * before.lives) * field.lap;
            if field.score - before.score < pay {
                return Some(format!(
                    "victory paid {} < {pay}",
                    field.score - before.score
                ));
            }
        }
        Event::BossEscaped if field.tally.is_some() => {
            return Some("an escape left a tally".to_string());
        }
        _ => {}
    }
    None
}

/// The fight keys of a soak player.
fn fight_keys(field: &mut Field, style: Style, rng: &mut fastrand::Rng) -> Held {
    match style {
        Style::Idle => NOTHING,
        Style::Masher => {
            if rng.u32(..200) == 0 {
                field.bomb();
            }
            if rng.u32(..100) == 0 {
                field.use_active();
            }
            Held {
                left: rng.bool(),
                right: rng.bool(),
                up: rng.bool(),
                down: rng.bool(),
                fire: rng.u32(..4) != 0,
                target: None,
            }
        }
        Style::Hunter => {
            if rng.u32(..900) == 0 {
                field.bomb();
            }
            if field.full_charge().is_some_and(|f| field.charge >= f) {
                field.use_active();
            }
            let ship = field.ship.pos();
            let x = field
                .enemies
                .iter()
                .filter(|e| e.on_screen() && e.y < ship.1)
                .max_by(|a, b| a.y.total_cmp(&b.y))
                .map(|e| e.x)
                .or(field.boss.map(|b| b.x))
                .unwrap_or(WIDTH / 2.0);
            let y = PLAYER_TOP + 40.0;
            Held {
                left: x < ship.0 - 2.0,
                right: x > ship.0 + 2.0,
                up: y < ship.1 - 2.0,
                down: y > ship.1 + 2.0,
                fire: true,
                target: None,
            }
        }
    }
}

/// The keys of a soak player for the step to come: errands out of a
/// fight (a random route card, the nearest pod it can pay for, the
/// dock's exit), its style in one.
pub fn soak_keys(field: &mut Field, style: Style, rng: &mut fastrand::Rng) -> Held {
    match field.leg {
        Leg::Route(shown) => {
            if shown >= ROUTE_WAIT {
                field.choose(rng.usize(..2));
            }
            NOTHING
        }
        Leg::Salvage | Leg::Dock(_) => {
            let scrap = field.scrap;
            let ship = field.ship.pos();
            let pod = field
                .pedestals
                .iter()
                .filter(|p| p.stopped() && p.armed && p.price <= scrap)
                .min_by(|a, b| distance((a.x, a.y), ship).total_cmp(&distance((b.x, b.y), ship)))
                .map(|p| (p.x, p.y));
            let dock = matches!(field.leg, Leg::Dock(_));
            // Pods are left alone half the time at docks: the exit too.
            let target = if dock && rng.u32(..2) == 0 {
                Some(EXIT)
            } else {
                pod.or(dock.then_some(EXIT))
            };
            Held {
                fire: true,
                target,
                ..NOTHING
            }
        }
        _ => fight_keys(field, style, rng),
    }
}

/// Fly `seed` with `style` for `steps` steps (lives topped up at
/// `keep_lives` when it is not 0, so the run goes into late laps),
/// checking every invariant every step. Panics with the seed, step and
/// what broke.
pub fn soak(seed: u64, style: Style, steps: u32, keep_lives: u32) -> Soak {
    let mut field = Field::new(seed);
    let mut rng = fastrand::Rng::with_seed(seed ^ 0x50AC_5EED);
    let mut out = Soak::default();
    let mut leg_steps = 0;
    for step in 0..steps {
        if keep_lives > 0 && field.lives < keep_lives {
            field.lives = keep_lives;
        }
        // The errands and bombs act between steps: check from before them.
        let before = field.clone();
        let held = soak_keys(&mut field, style, &mut rng);
        let event = field.step(held);
        let sounds = field.take_sounds();
        if let Some(what) = broken(&before, &field, event) {
            panic!("seed {seed} {style:?} step {step}: {what}");
        }
        let ups = sounds.iter().filter(|&&s| s == Sound::DangerUp).count() as u32;
        assert!(ups <= 1, "seed {seed} step {step}: {ups} danger-up sounds");
        // (A ship lost later in the same step may ease it back at once.)
        if ups == 1 {
            assert!(
                field.danger_peak > before.danger_peak.max(before.difficulty())
                    && (field.difficulty() == field.danger_peak || field.ease == EASE_STEPS),
                "seed {seed} step {step}: danger up with no rise: peak {} -> {}, d {} -> {}, ease {} -> {}, leg {:?} -> {:?}, stage {} -> {}, node {:?} -> {:?}, combat {} sector {} -> {}",
                before.danger_peak,
                field.danger_peak,
                before.difficulty(),
                field.difficulty(),
                before.ease,
                field.ease,
                before.leg,
                field.leg,
                before.stage,
                field.stage,
                before.node,
                field.node,
                field.combat,
                before.sector_combat,
                field.sector_combat
            );
        }
        out.danger_ups += ups;
        if std::mem::discriminant(&before.leg) == std::mem::discriminant(&field.leg) {
            leg_steps += 1;
        } else {
            leg_steps = 0;
        }
        if leg_steps > out.longest_leg.0 {
            out.longest_leg = (leg_steps, format!("{:?}", field.leg));
        }
        // An idle player never shoots the final down, and the final never
        // escapes (by the rules): only its lives end that run.
        if style == Style::Idle && field.is_final() && field.leg == Leg::Boss && leg_steps > 10_000
        {
            out.longest_leg = (leg_steps, "final, idle".to_string());
            break;
        }
        assert!(
            leg_steps <= leg_limit(&field),
            "seed {seed} {style:?} step {step}: stalled {leg_steps} steps in {:?} (lap {} stage {} node {:?})",
            field.leg,
            field.lap,
            field.stage,
            field.node
        );
        out.max_danger = out.max_danger.max(field.difficulty());
        out.max_bullets = out.max_bullets.max(field.bullets.len());
        out.max_enemies = out.max_enemies.max(field.enemies.len());
        let fell = before.boss.is_some_and(|b| !b.leaving) && field.boss.is_none();
        if fell && event != Event::StageClear {
            out.hidden_clears += 1;
            if std::env::var("SKYFIRE_QA_TRACE").is_ok() {
                println!(
                    "seed {seed} step {step}: boss fell on {event:?}, leg {:?} -> {:?}, final {}, lives {} -> {}",
                    before.leg,
                    field.leg,
                    before.is_final(),
                    before.lives,
                    field.lives
                );
            }
        }
        match event {
            Event::StageClear => out.clears += 1,
            Event::BossEscaped => out.escapes += 1,
            Event::Victory => out.victories += 1,
            Event::ShipLost => out.losses += 1,
            _ => {}
        }
        out.steps = step + 1;
        if event == Event::GameOver {
            out.losses += 1;
            break;
        }
    }
    out.laps = field.lap;
    out.run_sector = field.run_sector();
    out.score = field.score;
    out.best_chain = field.chain.best;
    out
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

#[test]
fn every_step_of_a_soak_keeps_the_invariants() {
    // A few seconds in a debug build: each style over a handful of
    // seeds, a hunter into lap 2.
    for seed in 1..=5 {
        soak(seed, Style::Masher, 6_000, 0);
        soak(seed, Style::Idle, 6_000, 0);
    }
    // Into lap 3, with ships topped up, a masher too.
    for seed in [11, 12] {
        let run = soak(seed, Style::Hunter, 80_000, 3);
        assert!(run.laps >= 3, "{run:?}");
    }
    soak(13, Style::Masher, 30_000, 3);
}

/// The hunt: many seeds into late laps, in release:
/// `SKYFIRE_QA_SEEDS=200 SKYFIRE_QA_STEPS=200000 cargo test -p
/// skyfire-core --release qa_soak_hunt -- --ignored --nocapture`.
#[test]
#[ignore = "a long soak for hunting, run by hand in release"]
fn qa_soak_hunt() {
    let seeds = env("SKYFIRE_QA_SEEDS", 20);
    let steps = env("SKYFIRE_QA_STEPS", 100_000) as u32;
    println!(
        "style,seed,steps,laps,run_sector,score,best_chain,clears,escapes,victories,losses,max_danger,max_bullets,max_enemies,longest_leg,danger_ups,hidden_clears"
    );
    for style in [Style::Hunter, Style::Masher, Style::Idle] {
        for seed in 1..=seeds {
            let keep = env("SKYFIRE_QA_KEEP", 3) as u32;
            let r = soak(seed, style, steps, keep);
            println!(
                "{style:?},{seed},{},{},{},{},{},{},{},{},{},{},{},{},{:?},{},{}",
                r.steps,
                r.laps,
                r.run_sector,
                r.score,
                r.best_chain,
                r.clears,
                r.escapes,
                r.victories,
                r.losses,
                r.max_danger,
                r.max_bullets,
                r.max_enemies,
                r.longest_leg,
                r.danger_ups,
                r.hidden_clears
            );
        }
    }
}

#[test]
fn picking_a_route_card_does_not_move_the_danger_before_the_jump() {
    // Sector 6 was a nest (base 6); the pilot picks the plain fight on
    // the left or the hard one on the right for sector 7.
    for index in [0, 1] {
        let mut field = Field::new(3);
        field.stage = 6;
        field.node = Node::Nest;
        field.leg = Leg::Route(ROUTE_WAIT);
        let before = (field.base(), field.difficulty());
        assert!(field.choose(index));
        assert_eq!(
            (field.base(), field.difficulty()),
            before,
            "card {index}: {:?}",
            field.node
        );
    }
}

#[test]
fn dying_over_and_over_never_takes_the_danger_below_the_base() {
    // Lap 2 at heat 1, sector 4: a pilot who loses a ship whenever one
    // can be hit (ships topped up) never sees the danger under the
    // sector's base, and the run's ramp still climbs between losses.
    let mut field = Field::with(
        9,
        Setup {
            heat: 1,
            ..Setup::default()
        },
    );
    field.lap = 2;
    field.stage = 4;
    field.script.clear();
    let base = field.base();
    assert_eq!(base, 3 + LAP_STEP + HEAT_STEP);
    let mut losses = 0;
    for _ in 0..7_200 {
        field.clock = 0;
        field.lives = 3;
        if field.vulnerable() {
            field.bullets.push(bullet_at(field.ship.x, field.ship.y));
        }
        if field.step(NOTHING) == Event::ShipLost {
            losses += 1;
        }
        assert!(field.difficulty() >= base);
        assert!(field.difficulty() <= DANGER_MAX);
    }
    assert!(losses >= 30, "{losses}");
    // Every loss cost only its respawn (the new ship's first step
    // counts): the rest of the time counted.
    assert_eq!(field.combat, 7_200 - losses * (RESPAWN_STEPS - 1));
    // Once the losses stop, the ease wears off and the ramp shows.
    field.ship.invulnerable = u32::MAX;
    hold(&mut field, EASE_STEPS);
    let want = (base as f32 + ramp(field.combat, field.sector_combat)).floor() as u32;
    assert_eq!(field.difficulty(), want.min(DANGER_MAX));
}
