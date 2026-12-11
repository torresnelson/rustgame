//! Retro8 boss drawing: the tile-built hull in its form's frame, a
//! champion's crests, cracks, a warden's visor, the parts on their
//! sockets in their states (with their opening frames), the second-form
//! part, gun ports, burning holes, smoke over what broke, a hit's flash
//! and a capped hit's sparks; the wreck.
//!
//! Owner: F3 (bosses), `plans/claude/skyfire-retro8.md` phase 1. Art in
//! `sprites::retro8::bosses`, palettes in `palette::retro8::bosses`.
//! Hooks (called from the shared code, phase 0): [`draw_boss`]
//! (`Game::draw_boss`), [`draw_wreck`] (`Game::draw_wreck`). They work
//! the boss's state out with the hi-bit `boss::BossLook` (part frames,
//! cracks, the hit, the wreck); its socket places are fine px of the
//! hi-bit hull, so they are halved for the 1x art.
//!
//! No blends (decision 3): smoke is hand-drawn puffs, glows are frames
//! and palette swaps. Every light that changes does so at most 3 times a
//! second: a hit lights one part (or the rim near it) on the boss's
//! flash beat (`boss::PART_FLASH_STEPS` in every `PART_FLASH_GAP`), a
//! turret heats on its 20-step beat, ports and fire cycle slowly.

use super::super::boss::{BossLook, HOT_EVERY, HOT_STEPS, Lit};
use super::*;
use crate::palette::retro8::bosses as pal;
use crate::sprites::hibit_bosses::{Part, Socket};
use crate::sprites::retro8::bosses::{
    self as art, ACTIVE, BROKEN, OPENING, REST, SECOND_FORM, VISOR_OPENING,
};
use sandbox_ui::pixel::{Layers, Palette};
use skyfire_core::{Attack, Boss, BossKind, Tint};

/// The hi-bit look's fine px per art px.
const HIBIT: i32 = 2;
/// A port's light moves every this many steps (two frames: 3 a second).
pub const PORT_HOLD: u64 = 10;
/// A burning hole's fire holds each of its three frames this long.
pub const FIRE_HOLD: u64 = 8;
/// The core's shutters take this many steps a frame to open once the
/// boss reaches its height.
pub const IRIS_OPEN_HOLD: u32 = 6;
/// A bay's doors take this many steps a frame to part.
pub const BAY_OPEN_HOLD: u32 = 6;
/// A vent's slats open this many steps before its ring fires.
pub const VENT_LEAD: u32 = 24;
/// A smoke puff's life, in steps, and puffs in the air at once.
pub const PUFF_STEPS: u64 = 36;
const PUFFS: u64 = 3;
/// Sparks spit from a broken socket for 4 steps in every this many.
const SPARK_EVERY: u64 = 30;
/// A capped hit throws sparks for this many steps.
const ARMOUR_STEPS: u32 = super::super::boss::ARMOUR_STEPS;

/// A hit-box px from a hi-bit fine px.
fn half((x, y): (i32, i32)) -> (i32, i32) {
    (x / HIBIT, y / HIBIT)
}

/// The timers a part's opening frames need (from the boss in play;
/// sheets and the wreck have none: every part shows its plain state).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timing {
    /// Steps since the boss reached its height (the core opening).
    pub sway: Option<u32>,
    /// Steps until its darts drop (`Boss::steps_to(Attack::Spawn)`).
    pub spawn_in: Option<u32>,
    /// Steps until its ring fires (`Boss::steps_to(Attack::Ring)`).
    pub ring_in: Option<u32>,
}

impl Timing {
    /// The timers of `boss` now.
    pub fn of(boss: &Boss) -> Self {
        Self {
            sway: (!boss.entering()).then_some(boss.sway),
            spawn_in: boss.steps_to(Attack::Spawn),
            ring_in: boss.steps_to(Attack::Ring),
        }
    }
}

/// A part's retro8 entry.
fn part_entry(part: Part) -> &'static crate::sprites::retro8::Entry {
    art::entry(match part {
        Part::Turret => "PART_TURRET",
        Part::Iris => "PART_IRIS",
        Part::Vent => "PART_VENT",
        Part::Bay => "PART_BAY",
    })
}

/// The frame of the part on `socket` (its `index`): the hi-bit look's
/// rest, active or broken, with the opening frames between.
pub fn part_frame(look: &BossLook, timing: Timing, socket: &Socket, index: usize) -> usize {
    let base = look.frame(socket, index);
    if base == BROKEN {
        return BROKEN;
    }
    match socket.part {
        Part::Iris => match (look.open, timing.sway) {
            (false, _) => REST,
            (true, Some(s)) if s < IRIS_OPEN_HOLD => OPENING[0],
            (true, Some(s)) if s < 2 * IRIS_OPEN_HOLD => OPENING[1],
            _ => ACTIVE,
        },
        Part::Bay => match (look.bays, timing.spawn_in) {
            (false, _) => REST,
            (true, Some(s)) if s + BAY_OPEN_HOLD > super::super::boss::BAY_LEAD => OPENING[0],
            (true, Some(s)) if s + 2 * BAY_OPEN_HOLD > super::super::boss::BAY_LEAD => OPENING[1],
            _ => ACTIVE,
        },
        Part::Turret => {
            if !look.firing {
                return REST;
            }
            // The same beat as the hi-bit look's hot mouths: aim, warm,
            // fire, cool; one rise and fall every HOT_EVERY steps.
            let phase = (look.steps + index as u64 * HOT_EVERY / 2) % HOT_EVERY;
            match phase {
                p if p < HOT_STEPS => ACTIVE,
                p if p < HOT_STEPS + 2 => OPENING[1],
                p if p >= HOT_EVERY - 2 => OPENING[1],
                p if p >= HOT_EVERY - 4 => OPENING[0],
                _ => REST,
            }
        }
        Part::Vent => match timing.ring_in {
            Some(0) if base == ACTIVE => ACTIVE,
            Some(0) => OPENING[1],
            Some(s) if s <= VENT_LEAD => OPENING[0],
            _ => base,
        },
    }
}

/// A warden's visor frame: shut, opening, open, broken.
fn visor_frame(look: &BossLook, timing: Timing) -> usize {
    let frame = look.visor_frame();
    match (frame, timing.sway) {
        (ACTIVE, Some(s)) if s < IRIS_OPEN_HOLD * 2 => VISOR_OPENING,
        _ => frame,
    }
}

/// The hull entry `look` wears and its frame: a zone hull's second form
/// from `SECOND_FORM_ZONE`, a wreck's torn frame (always the last).
fn hull_frame(
    look: &BossLook,
) -> (
    &'static crate::sprites::retro8::Entry,
    art::Spots,
    art::Spots,
    usize,
) {
    let (entry, ports, holes) = match look.warden {
        Some(warden) => (art::warden(warden), &[][..], &[][..]),
        None => art::hull(look.kind),
    };
    let frame = if look.wreck {
        entry.frames.len() - 1
    } else if look.mk2.is_some() && look.warden.is_none() {
        SECOND_FORM
    } else {
        0
    };
    (entry, ports, holes, frame)
}

/// Whether the hull's armour layer is inked at `(x, y)` (art px from
/// its top-left): where a crack may show.
fn armour_at(hull: &Layers, (x, y): (i32, i32)) -> bool {
    let Some(layer) = hull.layers.first() else {
        return false;
    };
    (x >= 0 && y >= 0)
        && layer
            .sprite
            .rows
            .get(y as usize)
            .and_then(|r| r.as_bytes().get(x as usize))
            .is_some_and(|&b| b != b'.')
}

/// The boss as `look` shows it in `armour`, its hit box's top-left at
/// `at` (the hull's top-left: hulls are drawn from it, padded below to
/// whole tiles), its parts' opening frames from `timing`.
pub fn draw(
    canvas: &mut Canvas,
    at: (i32, i32),
    look: &BossLook,
    (armour, timing): (Palette, Timing),
    area: Rect,
) {
    let hull = look.hull();
    let (entry, ports, holes, frame) = hull_frame(look);
    let armour = if look.wreck {
        pal::BURNT
    } else {
        pal::tinted(armour, look.tint)
    };
    let wreck = look.wreck;
    let swap = move |_: usize, p: Palette| pal::worn(p, armour, wreck);
    let key = Some(master::BLACK);
    let lit = look.lit(HIBIT);
    let actor = entry.layers(frame);
    actor.draw_swapped(canvas, at, Look8::PLAIN, key, swap, area);
    if let Some(Lit::Rim(p)) = lit {
        rim_glint(canvas, &actor, at, half(p), swap, area);
    }
    let (cracks, crests) = art::marks(entry.name);
    if let Some(tint) = look.tint
        && !wreck
    {
        let crest = art::entry(match tint {
            Tint::Ember => "EMBER_CREST",
            Tint::Quick => "QUICK_CREST",
            Tint::Gilt => "GILT_CREST",
        });
        for &(x, y) in crests {
            let p = (at.0 + x, at.1 + y);
            crest
                .layers(0)
                .draw_swapped(canvas, p, Look8::PLAIN, key, swap, area);
        }
    }
    for (crack, &(cx, cy)) in hull.cracks.iter().zip(cracks) {
        if !look.cracked(crack) {
            continue;
        }
        let rows = if crack.art.len() == 12 {
            &art::CRACK_LONG[..]
        } else {
            &art::CRACK_FORK[..]
        };
        let colours = pal::crack(armour);
        for (y, row) in rows.iter().enumerate() {
            for (x, b) in row.bytes().enumerate() {
                let (hx, hy) = (cx + x as i32, cy + y as i32);
                let Some(c) = sandbox_ui::pixel::sprite::color_of(b, &colours) else {
                    continue;
                };
                if armour_at(&actor, (hx, hy)) {
                    fill(canvas, Rect::new(at.0 + hx, at.1 + hy, 1, 1), area, c);
                }
            }
        }
    }
    if let Some(place) = hull.visor {
        let (x, y) = half(place);
        let visor = art::entry("VISOR").layers(visor_frame(look, timing));
        visor.draw_swapped(canvas, (at.0 + x, at.1 + y), Look8::PLAIN, key, swap, area);
    }
    for (i, socket) in hull.sockets.iter().enumerate() {
        let (x, y) = half(socket.at);
        let part = part_entry(socket.part).layers(part_frame(look, timing, socket, i));
        let p = (at.0 + x, at.1 + y);
        if lit == Some(Lit::Part(i)) {
            let struck = |_: usize, p: Palette| match p {
                pal::ARMOUR => pal::STRUCK,
                other => master::flash(other),
            };
            part.draw_swapped(canvas, p, Look8::PLAIN, key, struck, area);
        } else {
            part.draw_swapped(canvas, p, Look8::PLAIN, key, swap, area);
        }
    }
    if let Some(open) = look.mk2
        && look.warden.is_none()
    {
        let open = open && !wreck;
        let (part, (x, y)) = art::mk2(look.kind);
        if open && look.kind == BossKind::Core {
            let (ex, ey) = art::emitter_at();
            let emitter = art::entry("CORE_EMITTER").layers(0);
            emitter.draw(canvas, (at.0 + ex, at.1 + ey), Look8::PLAIN, area);
        }
        part.layers(usize::from(open)).draw_swapped(
            canvas,
            (at.0 + x, at.1 + y),
            Look8::PLAIN,
            key,
            swap,
            area,
        );
    }
    for (i, socket) in hull.sockets.iter().enumerate() {
        if look.frame(socket, i) == BROKEN {
            let (x, y) = half(socket_centre(socket));
            // F4 hook: `retro8::fx::smoke_plume(canvas, centre, steps,
            // i as i64, area)` may replace this family's `smoke` at
            // integration, after F4 merges.
            smoke(canvas, (at.0 + x, at.1 + y), look.steps, i as i64, area);
        }
    }
    if wreck {
        return;
    }
    if look.firing {
        let port = art::entry("PORT");
        let glow = ((look.steps / PORT_HOLD) % 2) as usize;
        for &(px, py) in ports {
            port.layers(glow)
                .draw(canvas, (at.0 + px, at.1 + py), Look8::PLAIN, area);
        }
    }
    let burning = match look.stage {
        2 => holes.len(),
        1 => 3.min(holes.len()),
        _ => 0,
    };
    let hole = art::entry("HOLE");
    for (i, &(hx, hy)) in holes.iter().take(burning).enumerate() {
        let f = (look.steps / FIRE_HOLD) as usize + i;
        hole.layers(f % hole.frames.len())
            .draw(canvas, (at.0 + hx, at.1 + hy), Look8::PLAIN, area);
    }
    if look.deflected()
        && let Some(p) = look.struck_at(HIBIT)
    {
        let (x, y) = half(p);
        armour_sparks(canvas, (at.0 + x, at.1 + y), look, area);
    }
}

/// The hull's keyline near a hit on no part, lit for the flash beat:
/// its outline in the rim colour within `RIM_REACH` of `hit` (art px
/// from the hull's top-left), the plate inside kept as it was.
fn rim_glint(
    canvas: &mut Canvas,
    hull: &Layers,
    at: (i32, i32),
    hit: (i32, i32),
    swap: impl Fn(usize, Palette) -> Palette + Copy,
    area: Rect,
) {
    let reach = super::super::boss::RIM_REACH;
    let near = Rect::new(
        at.0 + hit.0 - reach,
        at.1 + hit.1 - reach,
        2 * reach,
        2 * reach,
    );
    let Some(near) = clip(near, area) else {
        return;
    };
    hull.draw_swapped(canvas, at, Look8::PLAIN, Some(pal::RIM_LIT), swap, near);
}

/// The part of `rect` inside `area`, if any.
fn clip(rect: Rect, area: Rect) -> Option<Rect> {
    let (x0, y0) = (rect.x.max(area.x), rect.y.max(area.y));
    let x1 = (rect.x + rect.w).min(area.x + area.w);
    let y1 = (rect.y + rect.h).min(area.y + area.h);
    (x1 > x0 && y1 > y0).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
}

/// The centre of the part on `socket`, fine px of the hi-bit hull.
fn socket_centre(socket: &Socket) -> (i32, i32) {
    let (x, y) = socket.at;
    match socket.part {
        Part::Turret | Part::Vent => (x + 16, y + 12),
        Part::Iris | Part::Bay => (x + 16, y + 16),
    }
}

/// Smoke rising from a broken socket at `centre`: `PUFFS` hand-drawn
/// puffs climbing and drifting right, each swelling then thinning
/// through its three frames; and every `SPARK_EVERY` steps a spit of
/// sparks. Opaque and steady: the same step draws the same.
pub fn smoke(canvas: &mut Canvas, (cx, cy): (i32, i32), steps: u64, seed: i64, area: Rect) {
    let puff = art::entry("PUFF");
    let frames = puff.frames.len() as u64;
    for i in 0..PUFFS {
        let t = (steps + seed as u64 * 17 + i * PUFF_STEPS / PUFFS) % PUFF_STEPS;
        let frame = (t * frames / PUFF_STEPS) as usize;
        let sway = (hash(seed, i as i64, 61) * 3.0) as i32;
        let at = (cx - 3 + t as i32 / 5 + sway - 1, cy - 5 - t as i32 * 2 / 5);
        puff.layers(frame).draw(canvas, at, Look8::PLAIN, area);
    }
    let beat = (steps + seed as u64 * 11) % SPARK_EVERY;
    if beat < 4 {
        let color = pal::SOCKET_SPARK[usize::from(beat >= 2)];
        for j in 0..3 {
            let angle = TAU * hash(seed, j + 10 * (steps / SPARK_EVERY) as i64, 67);
            let reach = 2.0 + beat as f32 * 1.5;
            let x = cx + (angle.cos() * reach) as i32;
            let y = cy + (angle.sin() * reach) as i32;
            fill(canvas, Rect::new(x, y, 1, 1), area, color);
        }
    }
}

/// A capped hit's sparks at `hit`: five chips glancing back down off
/// the plate, white to grey as they fly. Nothing flashes.
fn armour_sparks(canvas: &mut Canvas, (cx, cy): (i32, i32), look: &BossLook, area: Rect) {
    let age = look.armoured;
    let seed = look.steps.wrapping_sub(u64::from(age)) as i64 + i64::from(cx) * 31;
    let color = pal::ARMOUR_SPARK[(age as usize * 3 / ARMOUR_STEPS as usize).min(2)];
    let reach = 2.0 + age as f32 * 1.2;
    for j in 0..5 {
        let spread = (j as f32 + hash(seed, j, 71)) / 5.0;
        let angle = TAU * (0.1 + 0.3 * spread);
        let x = cx + (angle.cos() * reach) as i32;
        let y = cy + (angle.sin() * reach) as i32;
        fill(canvas, Rect::new(x, y, 1, 1), area, color);
    }
}

/// The boss in play (`Game::draw_boss`): its look worked out as the
/// hi-bit one is, in its kind's armour over its station.
pub fn draw_boss(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    let Some(boss) = &game.field.boss else {
        return;
    };
    let area = layout.field_rect();
    let rect = boss.rect();
    let at = layout.to_canvas((rect.x, rect.y));
    let inks = boss_ramps::inks(game.field.theme(), boss.zone);
    let look = BossLook::of(boss, inks, mk2_open(boss), game.steps);
    let armour = pal::armour(boss.kind, game.field.theme(), boss.zone);
    draw(canvas, at, &look, (armour, Timing::of(boss)), area);
}

/// A fallen boss going up (`Game::draw_wreck`): its burnt, torn hull
/// sinking, its plates flung out, under the chain of blasts.
pub fn draw_wreck(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    let Some(wreck) = game.wreck else {
        return;
    };
    let age = game.steps.saturating_sub(wreck.step);
    if age >= WRECK_STEPS {
        return;
    }
    let area = layout.field_rect();
    let inks = boss_ramps::inks(wreck.theme, wreck.lap);
    let look = BossLook::fallen(&wreck, inks);
    let centre = layout.to_canvas((wreck.x, wreck.y));
    draw_fallen(canvas, &look, centre, age, area);
    for (i, &(dx, dy, start, big)) in WRECK_BLASTS.iter().enumerate() {
        if age >= start {
            let at = (centre.0 + dx, centre.1 + dy);
            // F4 hook: for `big == false`, draw
            // `retro8::fx::burst(canvas, Size::Medium, at, (age - start, 2 * POP_STEPS), i as i64, area)`
            // instead of `blast` (wired at integration, after F4 merges).
            blast(canvas, at, (age - start) as u32, big, i as i64, area);
        }
    }
}

/// A fallen boss as `look` showed it, centred on `centre`, `age` steps
/// after it fell: its wreck frame (torn tiles) burnt, every part broken
/// and every plate cracked, sinking until its last big blast; its
/// plates flung out, tumbling by flips.
pub fn draw_fallen(canvas: &mut Canvas, look: &BossLook, centre: (i32, i32), age: u64, area: Rect) {
    if age < super::super::boss::WRECK_HULL_STEPS {
        let sink = (age * 3 / 16) as i32;
        let at = (
            centre.0 - look.size.0 / 2,
            centre.1 - look.size.1 / 2 + sink,
        );
        let wreck = BossLook {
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
        draw(canvas, at, &wreck, (pal::BURNT, Timing::default()), area);
        // F4 hook: `retro8::fx::burn(canvas, hull_rect, age, seed, area)`
        // over the sinking hull's rect (`at`, `look.size`), wired at
        // integration after F4 merges.
    }
    let shards = ["SHARD_WIDE", "SHARD_TALL", "SHARD_STRIP"];
    for k in 0..10i64 {
        let angle = hash(k, 5, 21) * TAU;
        let reach = 6.0 + age as f32 * (0.8 + hash(k, 6, 21));
        let (x, y) = (
            centre.0 + (angle.cos() * reach) as i32,
            centre.1 + (angle.sin() * reach) as i32,
        );
        let shard = art::entry(shards[k as usize % shards.len()]).layers(0);
        let tumble = (age / 6 + k as u64) % 4;
        let flips = Look8 {
            flip_x: tumble & 1 == 1,
            flip_y: tumble & 2 == 2,
            scale: 1,
        };
        let (w, h) = shard.size();
        shard.draw_keyed(canvas, (x - w / 2, y - h / 2), flips, master::BLACK, area);
    }
}
