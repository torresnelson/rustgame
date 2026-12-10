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
    pub score: u64,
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
    /// The most links a new ship came in with (kills by shots still in
    /// flight after a loss), and how often it had any.
    pub links_on_return: u32,
    pub returns_with_links: u32,
    /// Tier drops by an empty gauge, and the most in one sector.
    pub gauge_drops: u32,
    /// The longest a boss took to fall or escape (sway steps), and the
    /// escapes from lap 5 on.
    pub late_escapes: u32,
    /// Revenge bullets fired.
    pub revenge_fired: u32,
    /// Round three: ships earned by the score, those paid as FULL, the
    /// biggest chain tally row, boss falls on the step a ship was lost
    /// that still paid a chain, and shields promised (a drop falling, a
    /// carrier flying) as a lap's ration ran out.
    pub ships_earned: u32,
    pub full_paid: u32,
    pub max_chain_bonus: u64,
    pub falls_on_loss_with_chain: u32,
    pub stale_shields: u32,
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
        // The boss falls or escapes: salvage, or the route, the jump or
        // the gate when no pod is left.
        (Boss, Salvage | Route(_) | Clear(_) | Gate) => true,
        (Salvage, Route(_) | Clear(_) | Gate) => true,
        (Route(_), Clear(_)) => true,
        (Clear(_), Waves | Dock(_)) => event != Event::ZoneStart || matches!(to, Waves),
        (Dock(_), Route(_) | Clear(_)) => true,
        // A bot dives between steps: the gate's jump.
        (Gate, Clear(_)) => true,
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
        Leg::Gate => 2,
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
    // (Round two: a route pick waits for the jump, so the node is not
    // needed to tell sectors apart.)
    let same_sector = before.stage == field.stage;
    if same_sector && before.ease == 0 && field.ease == 0 && d < before.difficulty() {
        return Some(format!("danger fell {} -> {d}", before.difficulty()));
    }
    if same_sector && field.danger_peak < before.danger_peak {
        return Some(format!(
            "danger peak fell {} -> {}",
            before.danger_peak, field.danger_peak
        ));
    }
    if field.stage == 2 && field.node == Node::Nest {
        return Some("sector 2 is a nest".to_string());
    }
    if let Some(problem) = round_two(before, field) {
        return Some(problem);
    }
    if let Some(problem) = round_three(before, field, event) {
        return Some(problem);
    }
    if field.combat < before.combat || field.combat > before.combat + 1 {
        return Some(format!("combat time {} -> {}", before.combat, field.combat));
    }
    let chain = field.chain;
    let tiers = CHAIN_TIERS.iter().filter(|&&t| chain.links >= t).count();
    if chain.tier() != tiers || chain.mul() != CHAIN_MULS[tiers] || chain.mul() > CHAIN_MAX_MUL {
        return Some(format!("chain multiplier {chain:?}"));
    }
    if chain.gauge > CHAIN_STEPS || chain.best < chain.links || chain.best < before.chain.best {
        return Some(format!("chain {chain:?} after {:?}", before.chain));
    }
    // A chain only shrinks by a hit, a bomb or an empty gauge (kills
    // later in the same step add to what is left), and only a lost ship
    // takes it below the floor of the tier below.
    let lost = field.lives < before.lives || field.ship.respawn > before.ship.respawn;
    let bombs = if field.stage == before.stage {
        field.sector_bombs.saturating_sub(before.sector_bombs)
    } else {
        u32::from(field.bombs < before.bombs)
    };
    let hits = field.hits - before.hits;
    let drains = chain_drained(before, field);
    // (The drain reads where the ship was as the step began.)
    let rate = before.chain_drain();
    let emptied = u32::from(drains && before.chain.links > 0 && before.chain.gauge <= rate);
    let dropped = hits > 0 || bombs > 0 || emptied > 0;
    if chain.links < before.chain.links && !(dropped || lost) {
        return Some(format!("chain shrank {:?} -> {chain:?}", before.chain));
    }
    // Each drop (an empty gauge, a shield hit, a bomb) costs exactly one
    // tier; only a lost ship takes more.
    let mut floor = before.chain;
    for _ in 0..(bombs + hits + emptied) {
        floor.links = floor.floor_below();
    }
    if chain.links < floor.links && !lost {
        return Some(format!(
            "chain fell past {} tiers {:?} -> {chain:?}",
            bombs + hits + emptied,
            before.chain
        ));
    }
    // A lost ship's chain stays broken until the next ship is in.
    if field.ship.respawn > 0 && chain.links > 0 {
        return Some(format!("links while the ship is out {chain:?}"));
    }
    // The gauge drains one a step (`CHAIN_LOW_DRAIN` below the QUICK
    // line), and only where it may; anything else is a refill (a kill),
    // a drop's second chance or empty.
    let mut gauges = vec![before.chain.gauge, CHAIN_STEPS, CHAIN_DROP_GAUGE, 0];
    if drains {
        // (A kill, a bomb or an active between steps acts before the
        // step's drain.)
        gauges.extend([
            before.chain.gauge.saturating_sub(rate),
            CHAIN_STEPS - rate,
            CHAIN_DROP_GAUGE - rate,
        ]);
    }
    if !gauges.contains(&chain.gauge) {
        return Some(format!(
            "gauge {} -> {} in {:?} (drains {drains})",
            before.chain.gauge, chain.gauge, before.leg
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
    if field.stage == 0 || field.zone() < before.zone() {
        return Some(format!("stage {} zone {}", field.stage, field.zone()));
    }
    if field.zone() != before.zone()
        && (field.zone() != before.zone() + 1 || event != Event::ZoneStart)
    {
        return Some(format!(
            "zone {} -> {} on {event:?}",
            before.zone(),
            field.zone()
        ));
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
            // (Round seventeen: no phase pays before the fall but a
            // warden's, which is its fall.)
            let owed = tally.boss + tally.bonus();
            if field.score - before.score < owed {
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
        Event::GateOpen => {
            // (A bot may dive between the gate's arrival and its news.)
            if field.gate.as_ref().map(|g| g.number) != Some(field.zone()) {
                return Some(format!("gate open at {:?}", field.leg));
            }
        }
        Event::BossEscaped
            if field
                .tally
                .is_none_or(|t| t.escaped.is_none() || t.bonus() > 0) =>
        {
            return Some("an escape with no share tally, or one with bonuses".to_string());
        }
        _ => {}
    }
    None
}

/// Whether the chain's gauge could drain in the step from `before` to
/// `field`: in the waves once the sector has met its first enemy (which
/// may come on screen in this very step), in a boss fight once the boss
/// is down from its entry.
fn chain_drained(before: &Field, field: &Field) -> bool {
    match before.leg {
        Leg::Waves => before.engaged || (field.engaged && field.stage == before.stage),
        Leg::Boss => before.boss.is_some_and(|b| !b.entering()),
        _ => false,
    }
}

/// Round two's rules, checked every step: QUICK only above the line,
/// revenge fire only from its lap and never past its cap, boss hit
/// points within the gear's half again, the boss clock within the fuse.
fn round_two(before: &Field, field: &Field) -> Option<String> {
    let high = before.ship.y.min(field.ship.y) <= QUICK_LINE;
    for pop in field
        .pops
        .iter()
        .filter(|p| p.quick && p.steps == POP_STEPS)
    {
        if !high {
            return Some(format!(
                "a quick kill with the ship at y {} -> {}",
                before.ship.y, field.ship.y
            ));
        }
        if !(before.ship.in_play() || field.ship.in_play()) {
            return Some(format!("a quick kill with no ship {pop:?}"));
        }
    }
    let revenge = field.bullets.iter().filter(|b| b.revenge).count();
    let spiteful = field.zone() < REVENGE_ZONE && field.spite_share() > 0.0;
    if revenge > REVENGE_MAX || (field.zone() < REVENGE_ZONE && !spiteful && revenge > 0) {
        return Some(format!("{revenge} revenge bullets on lap {}", field.zone()));
    }
    // New revenge bullets came from at least the safe distance (less
    // what the bullet and the ship can move in the rest of a step); on
    // lap 1 only as a spite enemy died.
    let was = before.bullets.iter().filter(|b| b.revenge).count();
    let fresh = revenge.saturating_sub(was);
    let spite_died = before
        .enemies
        .iter()
        .any(|e| e.spite && !field.enemies.iter().any(|f| f.id == e.id));
    if fresh > 0 && field.zone() < REVENGE_ZONE && !spite_died {
        return Some(format!("{fresh} revenge bullets with no spite enemy down"));
    }
    if field
        .enemies
        .iter()
        .any(|e| e.spite && (field.zone() >= REVENGE_ZONE || !e.avenges()))
    {
        return Some("a spite enemy past lap 1 or on the ground".to_string());
    }
    // (Round three: the lap's own distance and speed, see
    // `revenge_distance`.)
    let slack = revenge_speed_max(field.zone()) + items::DRAG_MAX + 0.5;
    let near = field
        .bullets
        .iter()
        .filter(|b| b.revenge)
        .rev()
        .take(fresh)
        .map(|b| distance((b.x, b.y), field.ship.pos()))
        .fold(f32::INFINITY, f32::min);
    if field.ship.in_play() && near < revenge_distance(field.zone()) - slack {
        return Some(format!("revenge fired from {near} px"));
    }
    if let (None, Some(boss)) = (before.boss, field.boss) {
        let most = GEAR_HP_OVER_MAX;
        // (Round nine: run legs before `GEAR_EARLY_UNTIL` count
        // `GEAR_FREE_EARLY` free.)
        let free = if field.stage < GEAR_EARLY_UNTIL {
            GEAR_FREE_EARLY
        } else {
            GEAR_FREE
        };
        let over = before.power().saturating_sub(free).min(most);
        // A warden has its share of the leg's (round sixteen).
        let mut hp = boss_hp(field.base()) * WARDEN_HP_SHARE.0 / WARDEN_HP_SHARE.1;
        if field.is_final() {
            hp = zone_boss_hp(field.zone());
        }
        let mut want = hp * (GEAR_HP_DIV + over) / GEAR_HP_DIV;
        let mut ceiling = zone_boss_hp(PLATEAU_ZONE) * 3 / 2;
        // A GILT champion has half again (round sixteen, phase 4).
        if boss.champion == Some(Tint::Gilt) {
            want = want * GILT_HP.0 / GILT_HP.1;
            ceiling = ceiling * GILT_HP.0 / GILT_HP.1;
        }
        if boss.max_hp != want || boss.max_hp > ceiling {
            return Some(format!("boss hit points {} want {want}", boss.max_hp));
        }
    }
    if let Some(boss) = field.boss
        && !field.is_final()
        && boss.sway > field.boss_timeout()
    {
        return Some(format!(
            "boss past its clock {} > {}",
            boss.sway,
            field.boss_timeout()
        ));
    }
    let timeout = field.boss_timeout();
    if timeout != WARDEN_TIMEOUT {
        return Some(format!("boss clock {timeout}"));
    }
    if field.gear() > GEAR_MAX_BY_ZONE[1] || field.gear() < 0.0 {
        return Some(format!("gear {}", field.gear()));
    }
    None
}

/// The score the `n`th ship (0 first) comes at: `EXTRA_SHIP_FIRST`,
/// then gaps doubling (60 000, 180 000, 420 000, ...). Scores are
/// 64-bit (round sixteen, decision 7).
pub fn ship_mark(n: u32) -> u64 {
    let mut mark = EXTRA_SHIP_FIRST;
    for k in 1..=n {
        mark += EXTRA_SHIP_FIRST << k.min(40);
    }
    mark
}

/// The ids of every enemy on the field or waiting to come in.
fn ids(field: &Field) -> Vec<u32> {
    let waiting = field.pending.iter().map(|(_, e)| e);
    field.enemies.iter().chain(waiting).map(|e| e.id).collect()
}

/// Round three's rules, checked every step (skyfire-qa3): the ship
/// schedule and the full stock, the shield ration, the chain tally, and
/// revenge bullets never faster than their lap's top speed.
fn round_three(before: &Field, field: &Field, event: Event) -> Option<String> {
    // Ships: one a step at most, at the doubling marks; a full stock
    // pays FULL_STOCK_POINTS instead.
    let earned = field.ships_earned - before.ships_earned;
    if earned > 1 || field.next_ship_at() != ship_mark(field.ships_earned) {
        return Some(format!(
            "ships earned {} -> {}, next at {} want {}",
            before.ships_earned,
            field.ships_earned,
            field.next_ship_at(),
            ship_mark(field.ships_earned)
        ));
    }
    if earned == 0 && field.score >= field.next_ship_at() {
        return Some(format!(
            "score {} past the next ship {} with none given",
            field.score,
            field.next_ship_at()
        ));
    }
    if earned == 1 {
        if field.score < before.next_ship_at() {
            return Some(format!(
                "a ship at {} before its mark {}",
                field.score,
                before.next_ship_at()
            ));
        }
        let full = field
            .pops
            .iter()
            .any(|p| p.full && p.steps == POP_STEPS * 2);
        if before.lives >= MAX_LIVES {
            if !full || field.score - before.score < FULL_STOCK_POINTS || field.lives > MAX_LIVES {
                return Some(format!("a full stock did not pay: lives {}", field.lives));
            }
        } else if full || !(field.lives == before.lives + 1 || field.lives == before.lives) {
            return Some(format!(
                "a ship earned: lives {} -> {} (full {full})",
                before.lives, field.lives
            ));
        }
    }
    // The shield ration: never past the lap's supply; a shield comes
    // on a rationed lap only from the ration or a pod (a refit, spare
    // parts).
    if let Some(supply) = shield_supply(field.zone())
        && field.free_shields > supply
    {
        return Some(format!(
            "{} free shields of {supply} on lap {}",
            field.free_shields,
            field.zone()
        ));
    }
    let pod_taken = event == Event::ItemTaken
        || field.taken != before.taken
        || field.pedestals.len() < before.pedestals.len()
        || field.items.len() > before.items.len()
        // A gate boon (SHIELD REFIT) taken between steps, then a dive.
        || before.leg == Leg::Gate && field.leg != Leg::Gate;
    if shield_supply(field.zone()).is_some()
        && field.zone() == before.zone()
        && !before.ship.shield
        && field.ship.shield
        && field.free_shields == before.free_shields
        && !pod_taken
    {
        return Some(format!(
            "a shield from nowhere on lap {} ({} free taken)",
            field.zone(),
            field.free_shields
        ));
    }
    // A wave that comes in with no free shield left carries scrap, not
    // a shield (decided as it spawns).
    if field.stage == before.stage && before.free_shields_left() == Some(0) {
        let old = ids(before);
        let waiting = field.pending.iter().map(|(_, e)| e);
        if field
            .enemies
            .iter()
            .chain(waiting)
            .any(|e| !old.contains(&e.id) && e.carries == Some(Pickup::Shield))
        {
            return Some(format!(
                "a shield carrier spawned with none left, lap {}",
                field.zone()
            ));
        }
    }
    // The chain tally: links x 100 x the multiplier at the fall, and
    // nothing from a ship already out.
    if event == Event::StageClear
        && let Some(tally) = field.tally
    {
        let probe = Chain {
            links: tally.chain,
            ..Chain::default()
        };
        if tally.chain_mul != probe.mul()
            || tally.chain_bonus
                != u64::from(tally.chain)
                    * CHAIN_TALLY_POINTS
                    * u64::from(tally.chain_mul)
                    * u64::from(field.multiplier_milli())
                    / 1000
        {
            return Some(format!("chain tally {tally:?}"));
        }
        // (A ship one step from its respawn comes in at the start of
        // this step, before the fall.)
        if before.ship.respawn > 1 && tally.chain > 0 {
            return Some(format!("a chain bonus with the ship out {tally:?}"));
        }
    }
    let top = revenge_speed_max(field.zone()) + 1e-3;
    if let Some(b) = field
        .bullets
        .iter()
        .find(|b| b.revenge && b.vx.hypot(b.vy) > top)
    {
        return Some(format!(
            "revenge bullet at {} on lap {}",
            b.vx.hypot(b.vy),
            field.zone()
        ));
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
                field.choose(rng.usize(..3));
            }
            NOTHING
        }
        Leg::Gate => {
            field.pick_boon(rng.usize(..3));
            if !field.dive() {
                field.dive_with(Some(rng.usize(..2)));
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
    // At a heat if `SKYFIRE_QA_HEAT` says (every base higher).
    let heat = env("SKYFIRE_QA_HEAT", 0).min(u64::from(HEAT_LEVELS)) as u32;
    let mut field = Field::with(
        seed,
        Setup {
            heat,
            ..Setup::default()
        },
    );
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
        // A lap start that brings a new late level sounds it too.
        let late_up = field.late_level() > before.late_level();
        if ups == 1 && !late_up {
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
            field.zone(),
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
        if before.ship.respawn == 1 && field.ship.in_play() && field.chain.links > 0 {
            out.returns_with_links += 1;
            out.links_on_return = out.links_on_return.max(field.chain.links);
        }
        if chain_drained(&before, &field) && before.chain.links > 0 && before.chain.gauge == 1 {
            out.gauge_drops += 1;
        }
        let revenge = |f: &Field| f.bullets.iter().filter(|b| b.revenge).count();
        out.revenge_fired += revenge(&field).saturating_sub(revenge(&before)) as u32;
        if field.ships_earned > before.ships_earned && before.lives >= MAX_LIVES {
            out.full_paid += 1;
        }
        if event == Event::StageClear
            && let Some(tally) = field.tally
        {
            out.max_chain_bonus = out.max_chain_bonus.max(tally.chain_bonus);
            if field.lives < before.lives && tally.chain_bonus > 0 {
                out.falls_on_loss_with_chain += 1;
            }
        }
        if before.free_shields_left() != Some(0) && field.free_shields_left() == Some(0) {
            let falling = field
                .drops
                .iter()
                .filter(|d| d.item == Pickup::Shield)
                .count();
            let waiting = field.pending.iter().map(|(_, e)| e);
            let flying = field
                .enemies
                .iter()
                .chain(waiting)
                .filter(|e| e.carries == Some(Pickup::Shield))
                .count();
            out.stale_shields += (falling + flying) as u32;
            if falling + flying > 0 && std::env::var("SKYFIRE_QA_TRACE").is_ok() {
                println!(
                    "seed {seed} step {step}: lap {} stage {} ration out with {falling} falling, {flying} carried",
                    field.zone(),
                    field.stage
                );
            }
        }
        if event == Event::BossEscaped && field.zone() >= TIDE_ZONE {
            out.late_escapes += 1;
        }
        match event {
            Event::StageClear => out.clears += 1,
            Event::BossEscaped => out.escapes += 1,
            Event::GateOpen => out.victories += 1,
            Event::ShipLost => out.losses += 1,
            _ => {}
        }
        out.steps = step + 1;
        if event == Event::GameOver {
            out.losses += 1;
            break;
        }
    }
    out.ships_earned = field.ships_earned;
    out.laps = field.zone();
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
        "style,seed,steps,laps,run_sector,score,best_chain,clears,escapes,victories,losses,max_danger,max_bullets,max_enemies,longest_leg,danger_ups,hidden_clears,returns_with_links,links_on_return,gauge_drops,late_escapes,revenge_fired,ships_earned,full_paid,max_chain_bonus,falls_on_loss_with_chain,stale_shields"
    );
    for style in [Style::Hunter, Style::Masher, Style::Idle] {
        for seed in 1..=seeds {
            let keep = env("SKYFIRE_QA_KEEP", 3) as u32;
            let r = soak(seed, style, steps, keep);
            println!(
                "{style:?},{seed},{},{},{},{},{},{},{},{},{},{},{},{},{:?},{},{},{},{},{},{},{},{},{},{},{},{}",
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
                r.hidden_clears,
                r.returns_with_links,
                r.links_on_return,
                r.gauge_drops,
                r.late_escapes,
                r.revenge_fired,
                r.ships_earned,
                r.full_paid,
                r.max_chain_bonus,
                r.falls_on_loss_with_chain,
                r.stale_shields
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
    // Lap 2 a level up, sector 2: a pilot who loses a ship whenever one
    // can be hit (ships topped up) never sees the danger under the
    // sector's base, and the run's ramp still climbs between losses.
    let mut field = Field::new(9);
    field.lift = 1;
    field.stage = zone_stage(3, 2);
    field.script.clear();
    let base = field.base();
    assert_eq!(base, zone_danger(3, 2) + 1);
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

// Round two (skyfire-qa2).

#[test]
fn the_danger_up_sounds_when_the_ease_ends_not_on_a_later_pickup() {
    // Sector 2 (base 1) after a boss: a lost ship's ease hid a level of
    // the ramp and wears off in the salvage, out of combat.
    let mut field = Field::new(4);
    field.stage = 2;
    field.leg = Leg::Salvage;
    field.combat = 30_000;
    field.sector_combat = 0;
    field.ease = 1;
    field.danger_peak = field.difficulty();
    let eased = field.difficulty();
    field.take_sounds();
    field.step(NOTHING);
    assert_eq!(field.difficulty(), eased + 1, "the ease wore off");
    // The meter rose now: it sounds now, and the peak follows.
    assert!(
        field.take_sounds().contains(&Sound::DangerUp),
        "no DANGER UP as the meter rose"
    );
    assert_eq!(field.danger_peak(), field.difficulty());
    // A scrap picked up later does not raise the danger, so it is quiet.
    field.drops.push(Drop {
        item: Pickup::Scrap,
        x: field.ship.x,
        y: field.ship.y,
    });
    field.step(NOTHING);
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::Scrap), "{sounds:?}");
    assert!(!sounds.contains(&Sound::DangerUp), "{sounds:?}");
}

#[test]
fn a_new_ship_never_comes_in_with_links_from_the_last() {
    // A lost ship's shots still in flight shoot three darts down while
    // the next ship waits: the chain stays broken, and those kills score
    // without a multiplier.
    let mut field = Field::new(4);
    field.script.clear();
    field.chain.links = CHAIN_TIERS[1] + 5;
    field.chain.gauge = CHAIN_STEPS;
    for x in [60.0, 120.0, 180.0] {
        field.enemies.push(parked(Kind::Dart, x, 60.0));
        field
            .shots
            .push(Shot::fired(&Stats::default(), (x, 120.0), 0.0));
    }
    assert_eq!(shoot_ship(&mut field), Event::ShipLost);
    let mut kills = 0;
    while field.ship.respawn > 0 {
        let before = field.enemies.len();
        field.step(NOTHING);
        kills += before - field.enemies.len();
    }
    assert_eq!(kills, 3, "the shots in flight hit");
    assert!(field.pops.iter().all(|p| p.mul <= 1), "{:?}", field.pops);
    assert_eq!(field.chain.links, 0, "the new ship came in with links");
}

#[test]
fn reactive_plating_on_a_lost_ship_leaves_the_chain_broken() {
    let mut field = Field::new(4);
    field.script.clear();
    field.take_item(Item::ReactivePlating);
    field.chain.links = CHAIN_TIERS[2];
    field.chain.gauge = CHAIN_STEPS;
    let (x, y) = field.ship.pos();
    field.enemies.push(parked(Kind::Dart, x + 30.0, y - 20.0));
    assert_eq!(shoot_ship(&mut field), Event::ShipLost);
    assert!(field.enemies.is_empty(), "the pulse took the dart");
    assert_eq!(field.chain.links, 0, "{:?}", field.chain);
}

/// Steps a ship with a level 0 gun of `family` and the most gear (no
/// item that adds damage) takes to shoot down the boss of `kind` on lap
/// 6 at the top danger, flying under it with keys, fire held; `None` if
/// it escapes.
fn short_fuse_kill(seed: u64, kind: BossKind, family: Family) -> Option<u32> {
    let mut field = Field::new(seed);
    field.ship.family = family;
    field.stage = zone_stage(9, 2);
    field.script.clear();
    for item in [
        Item::DeflectorRim,
        Item::PhaseShunt,
        Item::SalvageRig,
        Item::ScrapMagnet,
        Item::Overclock,
        Item::MicroHull,
        Item::Afterburner,
        Item::Decoy,
    ] {
        field.take_item(item);
    }
    assert!(field.power() >= GEAR_FREE + GEAR_HP_OVER_MAX);
    assert_eq!(field.stats.damage, HP_UNIT);
    field.ship.invulnerable = u32::MAX;
    field.leg = Leg::Boss;
    field.start_boss();
    let zone = field.zone();
    let boss = field.boss.as_mut().unwrap();
    boss.kind = kind;
    boss.attack = kind.attacks(zone)[0];
    let warden = boss_hp(DANGER_MAX) * WARDEN_HP_SHARE.0 / WARDEN_HP_SHARE.1;
    assert_eq!(boss.max_hp, warden * 15 / 10);
    for step in 0..field.boss_timeout() + 400 {
        let Some(boss) = field.boss else {
            return Some(step);
        };
        if boss.leaving {
            return None;
        }
        let x = boss.x;
        let ship = field.ship.pos();
        let held = Held {
            left: x < ship.0 - 1.0,
            right: x > ship.0 + 1.0,
            up: ship.1 > PLAYER_TOP + 30.0,
            fire: true,
            ..NOTHING
        };
        field.step(held);
    }
    None
}

#[test]
fn every_family_downs_the_short_fuse_boss_with_a_fifth_to_spare() {
    // QA D2: under the short fuse a boss counts at most
    // `FUSE_GEAR_HP_OVER_MAX` tenths of gear, so the toughest (288 hits)
    // falls to every family's level 0 gun (entry and sway included) with
    // at least a fifth of the 40 s clock to spare: every boss kind, at
    // the top (round eight: the HOUND's lone dart does full damage).
    for family in Family::ALL {
        for kind in BossKind::ALL {
            for seed in 1..=3 {
                let steps = short_fuse_kill(seed, kind, family);
                let Some(steps) = steps else {
                    panic!("{family:?} {kind:?} seed {seed} escaped");
                };
                // Round sixteen: a warden, on its own shorter clock.
                assert!(
                    steps <= WARDEN_TIMEOUT,
                    "{family:?} {kind:?} seed {seed}: {steps} of {WARDEN_TIMEOUT}"
                );
                if std::env::var("SKYFIRE_QA_TRACE").is_ok() {
                    println!("{family:?} {kind:?} seed {seed}: {steps} of {WARDEN_TIMEOUT}");
                }
            }
        }
    }
}

#[test]
fn a_kill_on_the_step_the_gauge_runs_out_lands_on_the_lower_tier() {
    // The gauge drains at the start of a step and the shots hit after:
    // a kill on the gauge's last step comes one step late to hold x3.
    // The chain drops once, the kill adds to the floor and scores at
    // the lower multiplier, and the gauge is full again.
    let mut field = chained(CHAIN_TIERS[1] + 3);
    engage(&mut field);
    field.chain.gauge = 1;
    field.ship.y = QUICK_LINE + 50.0;
    let mut dart = aged(parked(Kind::Dart, 120.0, 60.0));
    dart.hp = 1;
    field.enemies.push(dart);
    field
        .shots
        .push(Shot::fired(&Stats::default(), (120.0, 66.0), 0.0));
    field.take_sounds();
    let score = field.score;
    field.step(NOTHING);
    assert!(field.enemies.is_empty(), "the dart fell this step");
    assert_eq!(field.chain.links, CHAIN_TIERS[0] + 1);
    assert_eq!(field.chain.gauge, CHAIN_STEPS);
    assert_eq!(field.score - score, Kind::Dart.points() * 2);
    let sounds = field.take_sounds();
    assert_eq!(count(&sounds, Sound::ChainDrop(2)), 1, "{sounds:?}");
}

// Round three (skyfire-qa3).

/// Steps a revenge bullet takes to touch a still ship (its centre within
/// `SHIP_HIT + BULLET_R`) when a dart `gap` px above it dies on lap
/// `lap` at the top danger; `None` if nothing fires.
fn revenge_contact(lap: u32, gap: f32) -> Option<u32> {
    let mut field = Field::new(7);
    field.leg = Leg::Boss;
    field.lift = HEAT_LEVELS;
    field.stage = zone_stage(lap, 2);
    field.sector_combat = SURGE_STEPS as u32;
    field.combat = 1_000_000;
    assert_eq!(field.difficulty(), DANGER_MAX, "lap {lap}");
    field.ship.invulnerable = u32::MAX;
    let (x, y) = field.ship.pos();
    field.enemies.push(Enemy::new(
        Kind::Dart,
        (x, y - gap),
        Path::Line { vx: 0.0, vy: 0.0 },
    ));
    assert!(field.damage(0, u32::MAX, 0));
    field.bullets.iter().find(|b| b.revenge)?;
    for step in 1..=200 {
        field.step(NOTHING);
        let touched = field
            .bullets
            .iter()
            .filter(|b| b.revenge)
            .any(|b| distance((b.x, b.y), field.ship.pos()) <= SHIP_HIT + BULLET_R);
        if touched {
            return Some(step);
        }
    }
    None
}

#[test]
fn a_revenge_bullet_never_touches_a_still_ship_within_a_reaction() {
    // Played out step by step (not the arithmetic): the nearest kill
    // that still fires, on every lap from revenge's to the speed cap and
    // past it, never touches a still ship sooner than `REACTION_STEPS`.
    for lap in REVENGE_ZONE..=10 {
        let near = revenge_distance(lap);
        assert_eq!(revenge_contact(lap, near - 0.5), None, "lap {lap}");
        let steps = revenge_contact(lap, near + 0.5).expect("fires past the distance");
        assert!(steps >= REACTION_STEPS as u32, "lap {lap}: {steps} steps");
        if std::env::var("SKYFIRE_QA_TRACE").is_ok() {
            println!(
                "lap {lap}: speed {:.2} distance {near:.1} contact after {steps} steps",
                revenge_speed_max(lap)
            );
        }
    }
}

#[test]
fn a_revenge_bullet_leaves_a_reaction_and_a_sidestep_before_it_touches() {
    // `REVENGE_WARN_STEPS` promises a 20-step reaction plus 2 steps to
    // sidestep the bullet's width, measured to the ship's centre.
    // Contact comes `(SHIP_HIT + BULLET_R) / speed` steps sooner (21.1
    // steps on lap 2, 21.4 from lap 5), which lands in the 22nd whole
    // step: the promise holds, by a fraction of a step (QA3 D1).
    let sidestep = (SHIP_HIT + BULLET_R) / SHIP_SPEED;
    for lap in REVENGE_ZONE..=10 {
        let steps = revenge_contact(lap, revenge_distance(lap) + 0.5).unwrap();
        assert!(
            steps as f32 >= REACTION_STEPS + sidestep,
            "lap {lap}: contact after {steps} steps"
        );
    }
}

#[test]
fn the_first_ship_comes_at_60_000() {
    // Round eleven: the first ship in reach before act two's opening,
    // then the gaps doubling from it.
    assert_eq!(Field::new(5).next_ship_at(), 60_000);
    assert_eq!(
        (0..=5).map(ship_mark).collect::<Vec<_>>(),
        [60_000, 180_000, 420_000, 900_000, 1_860_000, 3_780_000]
    );
}

#[test]
fn a_run_scoring_60_000_in_sector_2_holds_four_ships() {
    // A lap 1 score reaching the first mark grants exactly one ship,
    // filling the stock, and no second one before 180 000.
    let mut field = Field::new(5);
    field.start_stage(2);
    field.script.clear();
    field.ship.invulnerable = u32::MAX;
    assert_eq!((field.zone(), field.lives), (1, START_LIVES));
    field.score = 59_999;
    assert_eq!(field.step(NOTHING), Event::Nothing);
    field.score = 60_000;
    assert_eq!(field.step(NOTHING), Event::ExtraLife);
    for _ in 0..60 {
        assert_eq!(field.step(NOTHING), Event::Nothing);
    }
    assert_eq!((field.lives, field.ships_earned), (MAX_LIVES, 1));
    assert_eq!(field.next_ship_at(), 180_000);
}

#[test]
fn ships_come_at_doubling_marks_until_the_score_tops_out() {
    // A score raised to each mark in turn earns one ship a step, at
    // 60 000, 180 000, 420 000 and so on; a full stock pays points; the
    // gaps keep doubling (64-bit scores), so a score just under
    // `u32::MAX` has had its 16 ships, and nothing panics.
    let mut field = Field::new(5);
    field.script.clear();
    field.ship.invulnerable = u32::MAX;
    let mut n = 0;
    while field.next_ship_at() < u64::from(u32::MAX) {
        let mark = field.next_ship_at();
        assert_eq!(mark, ship_mark(n));
        let lives = field.lives;
        field.score = mark;
        let event = field.step(NOTHING);
        assert_eq!(event, Event::ExtraLife, "ship {n} at {mark}");
        assert_eq!(field.ships_earned, n + 1);
        assert_eq!(field.lives, (lives + 1).min(MAX_LIVES));
        n += 1;
        assert!(n < 40, "the marks never top out");
    }
    // The 16 ships a score can give, the last at 3 932 100 000.
    assert_eq!(ship_mark(15), 3_932_100_000);
    assert_eq!(n, 16);
    field.score = u64::from(u32::MAX) - 1;
    assert_eq!(field.step(NOTHING), Event::Nothing);
    assert_eq!(field.ships_earned, 16);
}
