//! Retro8 boss drawing: the hull, its parts on their sockets in their
//! states, cracks, a warden's visor, the second-form part, gun ports,
//! burning holes, a champion's tint and crests; the wreck.
//!
//! Owner: F3 (bosses), `plans/claude/skyfire-retro8.md` phase 1. Art in
//! `sprites::retro8::bosses`, palettes in `palette::retro8::bosses`.
//! Hooks (called from the shared code, phase 0): [`draw_boss`]
//! (`Game::draw_boss`), [`draw_wreck`] (`Game::draw_wreck`). They work
//! the boss's state out with the hi-bit `boss::BossLook` (part frames,
//! cracks, the hit, the wreck); its socket and crack places are fine px
//! of the hi-bit hull, so halve them for the 1x art.
//!
//! Phase 0: the 15d6c57 hulls, ports and holes, with the script-drafted
//! parts, cracks, visor and crests over them. Not yet tiles with a
//! darkened field (F3).

use super::super::boss::BossLook;
use super::*;
use crate::palette::retro8::bosses as pal;
use crate::sprites::hibit_bosses::{BROKEN, Part};
use crate::sprites::retro8::bosses as art;
use sandbox_ui::pixel::Sprite;
use skyfire_core::Tint;

/// A hit-box px from a hi-bit fine px.
fn half((x, y): (i32, i32)) -> (i32, i32) {
    (x / 2, y / 2)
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

/// The boss as `look` shows it in `armour`, its hit box's top-left at
/// `at`.
pub fn draw(
    canvas: &mut Canvas,
    at: (i32, i32),
    look: &BossLook,
    armour: sandbox_ui::pixel::Palette,
    area: Rect,
) {
    let hull = look.hull();
    let (entry, ports, holes): (_, art::Spots, art::Spots) = match look.warden {
        Some(warden) => (art::warden(warden), &[], &[]),
        None => art::hull(look.kind),
    };
    let armour = pal::tinted(armour, look.tint);
    let armour = if look.wreck { pal::BURNT } else { armour };
    let flash = look.hit && !look.deflected() && (look.steps / 4).is_multiple_of(2);
    let worn = if flash { master::flash(armour) } else { armour };
    let swap = |_, _| worn;
    let actor = entry.layers(0);
    actor.draw_swapped(canvas, at, Look8::PLAIN, Some(master::BLACK), swap, area);
    if let Some(tint) = look.tint
        && !look.wreck
    {
        let crest = art::entry(match tint {
            Tint::Ember => "EMBER_CREST",
            Tint::Quick => "QUICK_CREST",
            Tint::Gilt => "GILT_CREST",
        });
        for &place in hull.crests {
            let (x, y) = half(place);
            let p = (at.0 + x, at.1 + y);
            crest
                .layers(0)
                .draw_swapped(canvas, p, Look8::PLAIN, Some(master::BLACK), swap, area);
        }
    }
    for crack in hull.cracks.iter().filter(|c| look.cracked(c)) {
        let (x, y) = half(crack.at);
        let rows = if crack.art.len() == 12 {
            &art::CRACK_LONG[..]
        } else {
            &art::CRACK_FORK[..]
        };
        let dark = [master::BLACK, armour[0], armour[0]];
        Sprite::new(rows).draw(canvas, (at.0 + x, at.1 + y), &dark, area);
    }
    if let Some(place) = hull.visor {
        let (x, y) = half(place);
        let visor = art::entry("VISOR").layers(look.visor_frame());
        visor.draw_swapped(
            canvas,
            (at.0 + x, at.1 + y),
            Look8::PLAIN,
            Some(master::BLACK),
            swap,
            area,
        );
    }
    for (i, socket) in hull.sockets.iter().enumerate() {
        let (x, y) = half(socket.at);
        let frame = look.frame(socket, i);
        let part = part_entry(socket.part).layers(frame);
        let colors = if frame == BROKEN { pal::BURNT } else { worn };
        let swap = |_, _| colors;
        part.draw_swapped(
            canvas,
            (at.0 + x, at.1 + y),
            Look8::PLAIN,
            Some(master::BLACK),
            swap,
            area,
        );
    }
    if let Some(open) = look.mk2 {
        let open = open && !look.wreck;
        let (entry, (x, y)) = art::mk2(look.kind);
        if open && look.kind == skyfire_core::BossKind::Core {
            let (ex, ey) = art::CORE_EMITTER_AT;
            Sprite::new(&art::CORE_EMITTER).draw(canvas, (at.0 + ex, at.1 + ey), &pal::FIRE, area);
        }
        entry.layers(usize::from(open)).draw_swapped(
            canvas,
            (at.0 + x, at.1 + y),
            Look8::PLAIN,
            None,
            swap,
            area,
        );
    }
    if look.wreck {
        return;
    }
    let glow = ((look.steps / 6) % 2) as usize;
    if look.firing {
        for (px, py) in ports {
            Sprite::new(&art::PORT[glow]).draw(canvas, (at.0 + px, at.1 + py), &pal::PORT, area);
        }
    }
    let burning = match look.stage {
        2 => holes.len(),
        1 => 3.min(holes.len()),
        _ => 0,
    };
    let flicker = ((look.steps / 4) % 2) as usize;
    for (i, (hx, hy)) in holes.iter().take(burning).enumerate() {
        let hole = Sprite::new(&art::HOLE[(flicker + i) % 2]);
        hole.draw(canvas, (at.0 + hx, at.1 + hy), &pal::FIRE, area);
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
    draw(canvas, at, &look, armour, area);
}

/// A fallen boss going up (`Game::draw_wreck`): its burnt hull sinking,
/// its plates flung out, under the chain of blasts.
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
            blast(canvas, at, (age - start) as u32, big, i as i64, area);
        }
    }
}

/// A fallen boss as `look` showed it, centred on `centre`, `age` steps
/// after it fell: its burnt hull sinking until its last big blast, its
/// plates flung out.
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
        draw(canvas, at, &wreck, pal::BURNT, area);
    }
    let shards = [
        &art::SHARD_WIDE[..],
        &art::SHARD_TALL[..],
        &art::SHARD_STRIP[..],
    ];
    for k in 0..10i64 {
        let angle = hash(k, 5, 21) * TAU;
        let reach = 6.0 + age as f32 * (0.8 + hash(k, 6, 21));
        let (x, y) = (
            centre.0 + (angle.cos() * reach) as i32,
            centre.1 + (angle.sin() * reach) as i32,
        );
        let shard = Sprite::new(shards[k as usize % shards.len()]);
        shard.draw_keyed(canvas, (x, y), &pal::BURNT, master::BLACK, area);
    }
}
