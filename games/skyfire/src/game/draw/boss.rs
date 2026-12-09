//! The bosses in the hi-bit look (`plans/claude/ui/skyfire-hibit-look.md`,
//! phase 6): a hull and the parts on its sockets, each a ramp sprite
//! keyed in black, over a translucent shadow; damage shown by shape
//! (cracked plates, black sockets) with smoke and sparks rising from
//! what broke; and the wreck, burnt dark and sinking under its blasts
//! while its plates fly. Positions are fine pixels; every clip `area`
//! is logical (the field).

use super::fx;
use crate::palette::{KEYLINE, boss_ramps, cast_ramps};
use crate::sprites::hibit_bosses::{
    self as art, ACTIVE, BROKEN, Crack, Part, REST, SHARDS, Socket,
};
use pixelfont::Rect;
use sandbox_ui::Canvas;
use sandbox_ui::pixel::fine::{self, Art, RampSprite};
use sandbox_ui::pixel::palette::BLACK;
use sandbox_ui::pixel::ramp::Inks;
use sandbox_ui::pixel::{Blend, Level, Look, add, hash, mix};
use skyfire_core::{Attack, Boss, BossKind, SECOND_FORM_ZONE};
use std::f32::consts::TAU;

/// A boss's shadow falls this far down and right (fine px), a quarter mix
/// toward black on what is below: it flies higher than the ship.
pub const SHADOW: (i32, i32) = (16, 24);
/// A turret's mouths glow white for this many steps of every
/// [`HOT_EVERY`] while the boss fights: 3 a second, under the flash
/// limit; neighbours take turns.
pub const HOT_STEPS: u64 = 4;
pub const HOT_EVERY: u64 = 20;
/// A dart bay opens this many steps before its darts drop, and stays
/// open while they do: a telegraph.
pub const BAY_LEAD: u32 = 30;
/// A wreck's hull shows (burnt, sinking) until its last big blast.
pub const WRECK_HULL_STEPS: u64 = 72;
/// How far a wreck's hull sinks a step (fine px, in eighths).
const SINK_EIGHTHS: u64 = 3;
/// A smoke puff's life (steps): it rises and swells, then starts again.
const PUFF_STEPS: u64 = 36;
/// Puffs in the air at once over a broken socket: a plume, not a ball.
const PUFFS: u64 = 3;
/// Sparks spit from a broken socket for 4 steps in every this many.
const SPARK_EVERY: u64 = 30;

/// A hull's art and layout.
#[derive(Clone, Copy)]
pub struct Hull {
    pub art: RampSprite<'static>,
    pub sockets: &'static [Socket],
    pub cracks: &'static [Crack],
}

/// The hull of a boss of `kind`: today's three kinds are the SLAB, the
/// BARGE and the SPIRE of the endless design.
pub fn hull(kind: BossKind) -> Hull {
    match kind {
        BossKind::Core => Hull {
            art: RampSprite::new(&art::SLAB),
            sockets: &art::SLAB_SOCKETS,
            cracks: &art::SLAB_CRACKS,
        },
        BossKind::Carrier => Hull {
            art: RampSprite::new(&art::BARGE),
            sockets: &art::BARGE_SOCKETS,
            cracks: &art::BARGE_CRACKS,
        },
        BossKind::Lancer => Hull {
            art: RampSprite::new(&art::SPIRE),
            sockets: &art::SPIRE_SOCKETS,
            cracks: &art::SPIRE_CRACKS,
        },
    }
}

/// A part's frame `frame` ([`REST`], [`ACTIVE`], [`BROKEN`]).
pub fn part_art(part: Part, frame: usize) -> RampSprite<'static> {
    RampSprite::new(&part.frames()[frame])
}

/// A second-form part's closed and open frames.
pub type Mk2Frames = [RampSprite<'static>; 2];

/// The second-form part of a boss of `kind`: its closed and open
/// frames and where it goes (fine px from the hull's top-left).
pub fn mk2_frames(kind: BossKind) -> (Mk2Frames, (i32, i32)) {
    match kind {
        BossKind::Core => (
            [
                RampSprite::new(&art::COLLAR[0]),
                RampSprite::new(&art::COLLAR[1]),
            ],
            art::COLLAR_AT,
        ),
        BossKind::Carrier => (
            [
                RampSprite::new(&art::BARRELS[0]),
                RampSprite::new(&art::BARRELS[1]),
            ],
            art::BARRELS_AT,
        ),
        BossKind::Lancer => (
            [
                RampSprite::new(&art::CROWN[0]),
                RampSprite::new(&art::CROWN[1]),
            ],
            art::CROWN_AT,
        ),
    }
}

/// A boss's second-form part in zone `zone` ([`mk2_frames`]); `None`
/// before `SECOND_FORM_ZONE`.
#[cfg(test)]
pub fn mk2_part(kind: BossKind, zone: u32) -> Option<(Mk2Frames, (i32, i32))> {
    (zone >= SECOND_FORM_ZONE).then(|| mk2_frames(kind))
}

/// How damaged a boss at `hp` of `max` looks: 0 whole, 1 under two
/// thirds (its first part broken, its first plates cracked), 2 under
/// one third (all of them).
pub fn damage(hp: u32, max: u32) -> u8 {
    let (hp, max) = (u64::from(hp), u64::from(max.max(1)));
    if 3 * hp < max {
        2
    } else if 3 * hp < 2 * max {
        1
    } else {
        0
    }
}

/// What a boss shows this frame.
#[derive(Clone, Copy)]
pub struct BossLook {
    pub kind: BossKind,
    pub inks: Inks,
    /// Its damage ([`damage`]).
    pub stage: u8,
    /// Its core open (it can be hit), or shut (coming or going).
    pub open: bool,
    /// Fighting: its turrets' mouths glow on their beat.
    pub firing: bool,
    /// Its ring is firing: its vents glow on their beat.
    pub ring: bool,
    /// Its darts are about to drop or dropping: its bays open.
    pub bays: bool,
    /// Its second-form part, open or closed (`None` in its first form).
    pub mk2: Option<bool>,
    /// A wreck: every part broken, every plate cracked.
    pub wreck: bool,
    pub steps: u64,
}

impl BossLook {
    /// How `boss` looks at step `steps` in `inks`, its second-form part
    /// open or not.
    pub fn of(boss: &Boss, inks: Inks, mk2_open: bool, steps: u64) -> Self {
        let fighting = !boss.entering();
        Self {
            kind: boss.kind,
            inks: if boss.flash > 0 {
                cast_ramps::FLASHED
            } else {
                inks
            },
            stage: damage(boss.hp, boss.max_hp),
            open: fighting,
            firing: fighting,
            ring: boss.steps_to(Attack::Ring) == Some(0),
            bays: boss.steps_to(Attack::Spawn).is_some_and(|s| s <= BAY_LEAD),
            mk2: (boss.zone >= SECOND_FORM_ZONE).then_some(mk2_open),
            wreck: false,
            steps,
        }
    }

    /// The frame of the part on `socket` (its `index` on the hull).
    pub fn frame(&self, socket: &Socket, index: usize) -> usize {
        let broken = socket.breaks.is_some_and(|stage| stage <= self.stage);
        if self.wreck || broken {
            return BROKEN;
        }
        let beat = (self.steps + index as u64 * HOT_EVERY / 2) % HOT_EVERY < HOT_STEPS;
        let active = match socket.part {
            Part::Iris => self.open,
            Part::Turret => self.firing && beat,
            Part::Vent => self.ring && beat,
            Part::Bay => self.bays,
        };
        if active { ACTIVE } else { REST }
    }

    /// Whether `crack` shows.
    pub fn cracked(&self, crack: &Crack) -> bool {
        self.wreck || crack.stage <= self.stage
    }
}

/// The centre of the part on `socket`, from the hull's top-left (fine):
/// where its smoke rises from.
fn socket_centre(socket: &Socket) -> (i32, i32) {
    let (x, y) = socket.at;
    match socket.part {
        // Rings centred 12 rows down their box.
        Part::Turret | Part::Vent => (x + 16, y + 12),
        Part::Iris | Part::Bay => (x + 16, y + 16),
    }
}

/// A boss with its hull's top-left at `at` (fine): its shadow, the
/// keyed hull, its cracks, its parts and second-form part, then smoke
/// and sparks over what broke.
pub fn draw(canvas: &mut Canvas, at: (i32, i32), look: &BossLook, area: Rect) {
    let hull = hull(look.kind);
    let clip_to = fine::fine_area(canvas, area);
    let shadow = (at.0 + SHADOW.0, at.1 + SHADOW.1);
    hull.art.runs(shadow, Look::PLAIN, clip_to, |_, rect| {
        mix(canvas, rect, Level::Quarter, BLACK, area);
    });
    // Every piece's keyline first, so the parts that stand off the hull
    // are ringed where they meet the sky.
    let part = |i: usize, socket: &Socket| {
        let (x, y) = socket.at;
        (
            part_art(socket.part, look.frame(socket, i)),
            (at.0 + x, at.1 + y),
        )
    };
    hull.art.keyline(canvas, at, KEYLINE, Look::PLAIN, area);
    for (i, socket) in hull.sockets.iter().enumerate() {
        let (art, p) = part(i, socket);
        art.keyline(canvas, p, KEYLINE, Look::PLAIN, area);
    }
    hull.art.draw(canvas, at, &look.inks, Look::PLAIN, area);
    for crack in hull.cracks.iter().filter(|c| look.cracked(c)) {
        let (x, y) = crack.at;
        let p = (at.0 + x, at.1 + y);
        RampSprite::new(crack.art).draw(canvas, p, &look.inks, Look::PLAIN, area);
    }
    // Each part keyed on the hull too: a dark line where it sits.
    for (i, socket) in hull.sockets.iter().enumerate() {
        let (art, p) = part(i, socket);
        art.draw_keyed(canvas, p, &look.inks, Look::PLAIN, KEYLINE, area);
    }
    if let Some(open) = look.mk2 {
        let open = open && !look.wreck;
        let (frames, (x, y)) = mk2_frames(look.kind);
        if open && look.kind == BossKind::Core {
            let (ex, ey) = art::EMITTER_AT;
            RampSprite::new(&art::EMITTER).draw_blend(
                canvas,
                (at.0 + ex, at.1 + ey),
                &boss_ramps::EMITTER,
                Look::PLAIN,
                Blend::Add(Level::Full),
                area,
            );
        }
        let p = (at.0 + x, at.1 + y);
        frames[usize::from(open)].draw_keyed(canvas, p, &look.inks, Look::PLAIN, KEYLINE, area);
    }
    for (i, socket) in hull.sockets.iter().enumerate() {
        if look.frame(socket, i) == BROKEN {
            let (x, y) = socket_centre(socket);
            smoke(canvas, (at.0 + x, at.1 + y), look.steps, i as i64, area);
        }
    }
}

/// Smoke rising from a broken socket at `centre` (fine): `PUFFS` puffs
/// mixed a quarter over what is below, swelling as they climb and drift
/// right; and every `SPARK_EVERY` steps a spit of sparks, added as
/// light. Steady: the same step draws the same.
pub fn smoke(canvas: &mut Canvas, (cx, cy): (i32, i32), steps: u64, seed: i64, area: Rect) {
    for i in 0..PUFFS {
        let t = ((steps + seed as u64 * 17 + i * PUFF_STEPS / PUFFS) % PUFF_STEPS) as i32;
        let r = 2 + t / 6;
        let sway = (hash(seed, i as i64, 61) * 4.0) as i32;
        let at = (cx + t / 4 + sway - 2, cy - 2 - t * 3 / 5);
        let color = boss_ramps::SMOKE_PUFF[(i % 2) as usize];
        fx::disc(canvas, at, r, Blend::Mix(Level::Quarter), color, area);
    }
    let beat = (steps + seed as u64 * 11) % SPARK_EVERY;
    if beat < 4 {
        let color = boss_ramps::SPARK[usize::from(beat >= 2)];
        for j in 0..3 {
            let angle = TAU * hash(seed, j + 10 * (steps / SPARK_EVERY) as i64, 67);
            let reach = 4.0 + beat as f32 * 3.0;
            let x = cx + (angle.cos() * reach) as i32;
            let y = cy + (angle.sin() * reach) as i32;
            add(
                canvas,
                Rect::new(x - 1, y - 1, 2, 2),
                Level::Full,
                color,
                area,
            );
        }
    }
}

/// A fallen boss of `kind` in its own `inks` (its second form if
/// `second`), centred on `centre` (fine), `age` steps after it fell:
/// its hull, every part broken and every plate cracked, burnt dark and
/// sinking until its last big blast; its plates flung out, tumbling.
/// (The blasts are drawn over it.)
pub fn draw_wreck(
    canvas: &mut Canvas,
    kind: BossKind,
    inks: Inks,
    second: bool,
    centre: (i32, i32),
    age: u64,
    area: Rect,
) {
    let burnt = boss_ramps::wrecked(inks);
    if age < WRECK_HULL_STEPS {
        let hull = hull(kind);
        let (w, h) = hull.art.size();
        let sink = (age * SINK_EIGHTHS / 8) as i32;
        let at = (centre.0 - w / 2, centre.1 - h / 2 + sink);
        let look = BossLook {
            kind,
            inks: burnt,
            stage: 2,
            open: false,
            firing: false,
            ring: false,
            bays: false,
            mk2: second.then_some(false),
            wreck: true,
            steps: age,
        };
        draw(canvas, at, &look, area);
    }
    // Its plates, flung out and tumbling (a flip every 6 steps).
    for k in 0..10i64 {
        let angle = hash(k, 5, 21) * TAU;
        let reach = 12.0 + age as f32 * (1.6 + 2.0 * hash(k, 6, 21));
        let (x, y) = (
            centre.0 + (angle.cos() * reach) as i32,
            centre.1 + (angle.sin() * reach) as i32,
        );
        let shard = RampSprite::new(SHARDS[k as usize % SHARDS.len()]);
        let tumble = (age / 6 + k as u64) % 4;
        let look = Look {
            flip_x: tumble & 1 == 1,
            flip_y: tumble & 2 == 2,
            scale: 1,
        };
        let top_left = shard.centred_at((x, y), look);
        shard.draw_keyed(canvas, top_left, &burnt, look, KEYLINE, area);
    }
}
