//! The bosses in the hi-bit look (`plans/claude/ui/skyfire-hibit-look.md`,
//! phase 6): a hull and the parts on its sockets, each a ramp sprite
//! keyed in black, over a translucent shadow; damage shown by shape
//! (cracked plates, black sockets) with smoke and sparks rising from
//! what broke; and the wreck, burnt dark and sinking under its blasts
//! while its plates fly. A hit lights only the part it landed on, or the
//! rim near it, on a beat of at most 3 a second, and a capped hit throws
//! steel sparks instead (round sixteen, 2.2): with fire held the hull
//! keeps its own colours. Positions are fine pixels; every clip `area`
//! is logical (the field).
//!
//! A warden (round sixteen, phase 4) wears a hull of its own, the SKIFF
//! or the PICKET, carrying the one part its attack fires from and a
//! slot visor for a core ([`warden_hull`]); a champion wears its tint's
//! hull ramp and a crest of its tint's shape ([`BossLook::worn`],
//! [`crest`]).

use super::fx;
use crate::game::Wreck;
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
use skyfire_core::{Attack, Boss, BossKind, SECOND_FORM_ZONE, Tint, Warden};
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
/// A hit lights the part it struck (or the hull's rim near it) for this
/// many steps (round sixteen, 2.2) ...
pub const PART_FLASH_STEPS: u64 = 2;
/// ... at most once in every this many, on one beat for the whole boss:
/// 3 a second, under WCAG 2.3.1's three flashes, however fast the shots
/// land. The hull keeps its own colours throughout, so its cracks, bays
/// and core read with fire held.
pub const PART_FLASH_GAP: u64 = 20;
/// A hit lands on a part when it falls within this many fine px of the
/// part's box.
const PART_REACH: i32 = 4;
/// The rim lights this far (logical px) each side of a hit on no part.
pub const RIM_REACH: i32 = 12;
/// A capped hit throws armour sparks for this many steps after it, and
/// nothing flashes: the plate turned it.
pub const ARMOUR_STEPS: u32 = 8;
/// Sparks a capped hit throws.
const ARMOUR_SPARKS: i64 = 5;

/// A hull's art and layout.
#[derive(Clone, Copy)]
pub struct Hull {
    pub art: RampSprite<'static>,
    pub sockets: &'static [Socket],
    pub cracks: &'static [Crack],
    /// A warden's core, its slot visor ([`art::VISOR`]): where it sits
    /// (fine px from the hull's top-left). `None` on a zone boss, whose
    /// core is the iris on one of its sockets.
    pub visor: Option<(i32, i32)>,
    /// Where a champion's crests sit (fine px from the hull's top-left).
    pub crests: &'static [(i32, i32)],
}

/// The hull of a boss of `kind`: today's three kinds are the SLAB, the
/// BARGE and the SPIRE of the endless design.
pub fn hull(kind: BossKind) -> Hull {
    match kind {
        BossKind::Core => Hull {
            art: RampSprite::new(&art::SLAB),
            sockets: &art::SLAB_SOCKETS,
            cracks: &art::SLAB_CRACKS,
            visor: None,
            crests: &art::SLAB_CRESTS,
        },
        BossKind::Carrier => Hull {
            art: RampSprite::new(&art::BARGE),
            sockets: &art::BARGE_SOCKETS,
            cracks: &art::BARGE_CRACKS,
            visor: None,
            crests: &art::BARGE_CRESTS,
        },
        BossKind::Lancer => Hull {
            art: RampSprite::new(&art::SPIRE),
            sockets: &art::SPIRE_SOCKETS,
            cracks: &art::SPIRE_CRACKS,
            visor: None,
            crests: &art::SPIRE_CRESTS,
        },
    }
}

/// The part a warden firing `attack` carries (round sixteen, 2.6): a
/// gun for FAN, STREAM and SWEEP, a ring vent for RING, a dart bay for
/// darts.
pub fn warden_part(attack: Attack) -> Part {
    match attack {
        Attack::Fan | Attack::Stream | Attack::Sweep => Part::Turret,
        Attack::Ring => Part::Vent,
        Attack::Spawn => Part::Bay,
    }
}

/// A warden's own hull carrying `part` on its one socket: the SKIFF
/// (its chin) or the PICKET (its crown), each with its visor. No crests:
/// a champion is a zone boss.
pub fn warden_hull(warden: Warden, part: Part) -> Hull {
    let slot = part.warden_slot();
    match warden {
        Warden::Skiff => Hull {
            art: RampSprite::new(&art::SKIFF),
            sockets: &art::SKIFF_SOCKETS[slot],
            cracks: &art::SKIFF_CRACKS,
            visor: Some(art::SKIFF_VISOR_AT),
            crests: &[],
        },
        Warden::Picket => Hull {
            art: RampSprite::new(&art::PICKET),
            sockets: &art::PICKET_SOCKETS[slot],
            cracks: &art::PICKET_CRACKS,
            visor: Some(art::PICKET_VISOR_AT),
            crests: &[],
        },
    }
}

/// A warden's visor in frame `frame` ([`REST`] shut, [`ACTIVE`] open,
/// [`BROKEN`]).
pub fn visor_art(frame: usize) -> RampSprite<'static> {
    RampSprite::new(&art::VISOR[frame])
}

/// A champion's crest: its tint by shape.
pub fn crest(tint: Tint) -> RampSprite<'static> {
    RampSprite::new(match tint {
        Tint::Ember => &art::EMBER_CREST,
        Tint::Quick => &art::QUICK_CREST,
        Tint::Gilt => &art::GILT_CREST,
    })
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
    /// Hit in the last few steps (`Boss::flash`).
    pub hit: bool,
    /// Where the last hit landed, from the centre (logical px).
    pub struck: Option<(i16, i16)>,
    /// Steps since a hit the damage cap took some of (`u32::MAX`: none).
    pub armoured: u32,
    /// A warden: its own hull ([`warden_hull`]), carrying the part its
    /// attack fires from, with a visor for a core.
    pub warden: Option<Warden>,
    /// Its attack now (a warden's one): which part a warden carries.
    pub attack: Attack,
    /// A champion's tint: its hull ramp swapped
    /// ([`boss_ramps::tinted`]) and a crest each side ([`crest`]).
    pub tint: Option<Tint>,
    /// Its hit box (logical px): the hull is centred on it.
    pub size: (i32, i32),
}

/// What a hit lights ([`BossLook::lit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lit {
    /// The part on the hull's socket of this index.
    Part(usize),
    /// The hull's keyline rim near this point (fine, from the hull's
    /// top-left).
    Rim((i32, i32)),
}

impl BossLook {
    /// How `boss` looks at step `steps` in `inks`, its second-form part
    /// open or not.
    pub fn of(boss: &Boss, inks: Inks, mk2_open: bool, steps: u64) -> Self {
        let fighting = !boss.entering();
        let rect = boss.rect();
        Self {
            kind: boss.kind,
            inks,
            stage: damage(boss.hp, boss.max_hp),
            open: fighting,
            firing: fighting,
            ring: boss.steps_to(Attack::Ring) == Some(0),
            bays: boss.steps_to(Attack::Spawn).is_some_and(|s| s <= BAY_LEAD),
            // A warden carries one part: no second-form part.
            mk2: (boss.zone >= SECOND_FORM_ZONE && boss.warden.is_none()).then_some(mk2_open),
            wreck: false,
            steps,
            hit: boss.flash > 0,
            struck: boss.struck,
            armoured: boss.armoured,
            warden: boss.warden,
            attack: boss.attack,
            tint: boss.champion,
            size: (rect.w.round() as i32, rect.h.round() as i32),
        }
    }

    /// A boss of `kind` in `inks` at rest, unhurt and unhit, at step
    /// `steps`: the start of the wreck's look and the sheets'.
    pub fn plain(kind: BossKind, inks: Inks, steps: u64) -> Self {
        let (w, h) = kind.size();
        Self {
            kind,
            inks,
            stage: 0,
            open: false,
            firing: false,
            ring: false,
            bays: false,
            mk2: None,
            wreck: false,
            steps,
            hit: false,
            struck: None,
            armoured: u32::MAX,
            warden: None,
            attack: kind.attacks(1)[0],
            tint: None,
            size: (w as i32, h as i32),
        }
    }

    /// A warden of `warden`'s hull firing `attack`, in `inks`, at rest,
    /// unhurt and unhit, at step `steps`, its box its own size.
    pub fn warden(warden: Warden, attack: Attack, inks: Inks, steps: u64) -> Self {
        let (w, h) = warden.size();
        Self {
            warden: Some(warden),
            attack,
            size: (w as i32, h as i32),
            ..Self::plain(BossKind::Core, inks, steps)
        }
    }

    /// A fallen boss as it flew, in `inks`: a warden in its own hull
    /// with the part it fired from last, else its kind's hull (with its
    /// second-form part from `SECOND_FORM_ZONE`); a champion in its
    /// tint. [`draw_fallen`] burns it.
    pub fn fallen(wreck: &Wreck, inks: Inks) -> Self {
        let look = match wreck.warden {
            Some(warden) => Self::warden(warden, wreck.attack, inks, 0),
            None => Self {
                mk2: (wreck.lap >= SECOND_FORM_ZONE).then_some(false),
                ..Self::plain(wreck.kind, inks, 0)
            },
        };
        Self {
            tint: wreck.champion,
            ..look
        }
    }

    /// Its hull: its own as a warden ([`warden_hull`]), else its kind's.
    pub fn hull(&self) -> Hull {
        match self.warden {
            Some(warden) => warden_hull(warden, warden_part(self.attack)),
            None => hull(self.kind),
        }
    }

    /// The inks it wears: its own, its hull ramp swapped for a
    /// champion's tint.
    pub fn worn(&self) -> Inks {
        boss_ramps::tinted(self.inks, self.tint)
    }

    /// Its visor's frame (a warden's core): shut, open while it can be
    /// hit, broken on a wreck.
    pub fn visor_frame(&self) -> usize {
        if self.wreck {
            BROKEN
        } else if self.open {
            ACTIVE
        } else {
            REST
        }
    }

    /// The hull's top-left (fine) when the hit box's is at `at`, `k`
    /// fine px a logical one: centred on the box.
    pub fn hull_at(&self, at: (i32, i32), k: i32) -> (i32, i32) {
        let (w, h) = self.hull().art.size();
        (
            at.0 + (self.size.0 * k - w) / 2,
            at.1 + (self.size.1 * k - h) / 2,
        )
    }

    /// Where the last hit landed (fine, from the hull's top-left), `k`
    /// fine px a logical one.
    pub fn struck_at(&self, k: i32) -> Option<(i32, i32)> {
        let (w, h) = self.hull().art.size();
        self.struck
            .map(|(x, y)| (i32::from(x) * k + w / 2, i32::from(y) * k + h / 2))
    }

    /// The plate turned the last hit (the damage cap took some of it):
    /// its sparks fly and nothing flashes.
    pub fn deflected(&self) -> bool {
        self.hit && self.armoured < ARMOUR_STEPS
    }

    /// What the last hit lights this step, `k` fine px a logical one:
    /// the part it landed on (the nearest, if it fell between two), or
    /// else the hull's rim near it. Only on the boss's flash beat
    /// ([`PART_FLASH_STEPS`] in every [`PART_FLASH_GAP`]); never for a
    /// capped hit, a wreck or a broken part.
    pub fn lit(&self, k: i32) -> Option<Lit> {
        let beat = self.steps % PART_FLASH_GAP < PART_FLASH_STEPS;
        if !beat || !self.hit || self.wreck || self.deflected() {
            return None;
        }
        let (px, py) = self.struck_at(k)?;
        let near = self
            .hull()
            .sockets
            .iter()
            .enumerate()
            .filter(|&(i, s)| self.frame(s, i) != BROKEN)
            .filter(|(_, s)| {
                let (x, y) = s.at;
                (x - PART_REACH..x + 32 + PART_REACH).contains(&px)
                    && (y - PART_REACH..y + 32 + PART_REACH).contains(&py)
            })
            .min_by_key(|(_, s)| {
                let (cx, cy) = socket_centre(s);
                (cx - px).pow(2) + (cy - py).pow(2)
            });
        Some(match near {
            Some((i, _)) => Lit::Part(i),
            None => Lit::Rim((px, py)),
        })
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

/// A boss with its hit box's top-left at `at` (fine), its hull centred
/// on the box: its shadow, the keyed hull, a champion's crests, its
/// cracks, a warden's visor, its parts and second-form part, then smoke
/// and sparks over what broke. A champion wears its tint's hull ramp
/// ([`BossLook::worn`]). A hit lights one part or a stretch of the rim
/// ([`BossLook::lit`]), never the plates; a capped hit throws grey
/// sparks off the plate instead ([`armour_sparks`]).
pub fn draw(canvas: &mut Canvas, at: (i32, i32), look: &BossLook, area: Rect) {
    let hull = look.hull();
    let worn = look.worn();
    let k = canvas.scale();
    let at = look.hull_at(at, k);
    let lit = look.lit(k);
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
    let carried = || hull.sockets.iter().enumerate();
    let visor = hull
        .visor
        .map(|(x, y)| (visor_art(look.visor_frame()), (at.0 + x, at.1 + y)));
    if let Some(Lit::Rim((x, y))) = lit {
        // The rim near the hit, in light: a glint one art px outside the
        // black keyline, which stays (so the hull still stands off a
        // light deck), never on the plate inside it.
        let (cx, cy) = ((at.0 + x).div_euclid(k), (at.1 + y).div_euclid(k));
        let reach = 2 * RIM_REACH;
        let near = Rect::new(cx - RIM_REACH, cy - RIM_REACH, reach, reach);
        if let Some(near) = clip_logical(near, area) {
            let rows = fine::fine_area(canvas, near);
            let out = [
                (0, -2),
                (-2, 0),
                (2, 0),
                (0, 2),
                (-1, -1),
                (1, -1),
                (-1, 1),
                (1, 1),
            ];
            for (dx, dy) in out {
                let p = (at.0 + dx * k, at.1 + dy * k);
                hull.art.runs(p, Look::PLAIN, rows, |_, rect| {
                    fine::fill(canvas, rect, near, boss_ramps::RIM_LIT);
                });
            }
        }
    }
    hull.art.keyline(canvas, at, KEYLINE, Look::PLAIN, area);
    for (i, socket) in carried() {
        let (art, p) = part(i, socket);
        art.keyline(canvas, p, KEYLINE, Look::PLAIN, area);
    }
    hull.art.draw(canvas, at, &worn, Look::PLAIN, area);
    // A champion's crests, keyed on the plate so their shape reads in
    // any sight; the cracks run over them.
    if let Some(tint) = look.tint {
        for &(x, y) in hull.crests {
            let p = (at.0 + x, at.1 + y);
            crest(tint).draw_keyed(canvas, p, &worn, Look::PLAIN, KEYLINE, area);
        }
    }
    for crack in hull.cracks.iter().filter(|c| look.cracked(c)) {
        let (x, y) = crack.at;
        let p = (at.0 + x, at.1 + y);
        RampSprite::new(crack.art).draw(canvas, p, &worn, Look::PLAIN, area);
    }
    // A warden's visor, keyed on its brow or prow.
    if let Some((art, p)) = visor {
        art.draw_keyed(canvas, p, &worn, Look::PLAIN, KEYLINE, area);
    }
    // Each part keyed on the hull too: a dark line where it sits; the
    // one a hit lights in the flash inks.
    for (i, socket) in carried() {
        let (art, p) = part(i, socket);
        let inks = if lit == Some(Lit::Part(i)) {
            &cast_ramps::FLASHED
        } else {
            &worn
        };
        art.draw_keyed(canvas, p, inks, Look::PLAIN, KEYLINE, area);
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
        frames[usize::from(open)].draw_keyed(canvas, p, &worn, Look::PLAIN, KEYLINE, area);
    }
    for (i, socket) in carried() {
        if look.frame(socket, i) == BROKEN {
            let (x, y) = socket_centre(socket);
            smoke(canvas, (at.0 + x, at.1 + y), look.steps, i as i64, area);
        }
    }
    if look.deflected()
        && let Some((x, y)) = look.struck_at(k)
    {
        let hit = (at.0 + x, at.1 + y);
        armour_sparks(canvas, hit, look.armoured, look.steps, area);
    }
}

/// The part of `rect` inside `area` (both logical), if any.
fn clip_logical(rect: Rect, area: Rect) -> Option<Rect> {
    let (x0, y0) = (rect.x.max(area.x), rect.y.max(area.y));
    let x1 = (rect.x + rect.w).min(area.x + area.w);
    let y1 = (rect.y + rect.h).min(area.y + area.h);
    (x1 > x0 && y1 > y0).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
}

/// A capped hit at `hit` (fine), `age` steps before step `steps`:
/// [`ARMOUR_SPARKS`] chips of steel glancing back off the plate, down
/// and out the way the shot came, dimming as they fly. Opaque and small
/// (1 art px), no glow and no flash: the plate turned the shot, so the
/// boss shows less than for a hit that told. Steady: seeded by the
/// hit's step and place.
pub fn armour_sparks(canvas: &mut Canvas, hit: (i32, i32), age: u32, steps: u64, area: Rect) {
    let (cx, cy) = hit;
    let seed = steps.wrapping_sub(u64::from(age)) as i64 + i64::from(cx) * 31;
    let fade = (age as usize * 3 / ARMOUR_STEPS as usize).min(2);
    let color = boss_ramps::ARMOUR_SPARK[fade];
    let reach = 3.0 + age as f32 * 2.5;
    for j in 0..ARMOUR_SPARKS {
        // A fan under the hit, from down-right round to down-left.
        let spread = (j as f32 + hash(seed, j, 71)) / ARMOUR_SPARKS as f32;
        let angle = TAU * (0.1 + 0.3 * spread);
        let x = cx + (angle.cos() * reach) as i32;
        let y = cy + (angle.sin() * reach) as i32;
        fine::fill(canvas, Rect::new(x - 1, y - 1, 2, 2), area, color);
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

/// A fallen boss as `look` showed it (its kind or warden hull, its
/// inks and tint, its second-form part: [`BossLook::fallen`]), centred
/// on `centre` (fine), `age` steps after it fell: its hull, every part
/// broken and every plate cracked, burnt dark from the inks it wore (a
/// champion's tint too; its crests burnt off) and sinking until its
/// last big blast; its plates flung out, tumbling. A warden's wreck is
/// its own small hull. (The blasts are drawn over it.)
pub fn draw_fallen(canvas: &mut Canvas, look: &BossLook, centre: (i32, i32), age: u64, area: Rect) {
    let burnt = boss_ramps::wrecked(look.worn());
    if age < WRECK_HULL_STEPS {
        let sink = (age * SINK_EIGHTHS / 8) as i32;
        let k = canvas.scale();
        let box_at = (
            centre.0 - look.size.0 * k / 2,
            centre.1 - look.size.1 * k / 2 + sink,
        );
        let wreck = BossLook {
            inks: burnt,
            tint: None,
            stage: 2,
            open: false,
            firing: false,
            ring: false,
            bays: false,
            mk2: look.mk2.map(|_| false),
            wreck: true,
            steps: age,
            hit: false,
            struck: None,
            armoured: u32::MAX,
            ..*look
        };
        draw(canvas, box_at, &wreck, area);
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
