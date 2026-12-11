//! Tests of the effects in the retro 8-bit look: explosions, debris,
//! sparks, smoke, a wreck's burn, screen flashes.
//!
//! Owner: F4, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (no blends, flash rate, bullets readable over every blast
//! frame) go here; the registry rules every family shares are in
//! `retro8.rs`.

use super::retro8::family_draws;
use super::*;
use crate::game::draw::fx::Explosion;
use crate::game::draw::retro8::fx as fx8;
use crate::game::draw::retro8::{self as look8, Look8};
use crate::palette::retro8::fx as pal;
use crate::sprites::retro8::Entry;
use crate::sprites::retro8::fx::{self as art, Size};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::blast::{RETRO_FIRE, draw_sized};
use sandbox_ui::pixel::palette::{
    self as master, BLACK, INDIGO, LAVENDER, MAGENTA, MASTER, ORCHID, PURPLE, WHITE, contrast,
};
use skyfire_core::{BOMB_STEPS, Bullet, POP_STEPS};

#[test]
fn fx_entries_draw_in_their_boxes() {
    family_draws(art::ALL);
}

/// Every colour the effects can show: the entries' and every palette's
/// (the burn's whole cycle, the bomb's flash).
fn effect_colours() -> Vec<Rgb> {
    let mut all: Vec<Rgb> = art::ALL
        .iter()
        .flat_map(|e| (0..e.frames.len()).flat_map(|f| e.layers(f).colors()))
        .collect();
    for p in [
        pal::FLASH,
        pal::BLAST_HOT,
        pal::BLAST_COOL,
        pal::SMOKE,
        pal::DEBRIS,
        pal::DEBRIS_COOL,
        pal::SPARK,
        pal::BURN,
    ] {
        all.extend(p);
    }
    all.extend(pal::BURN_CYCLE);
    all.extend(pal::BOMB_FLASH);
    all.sort_unstable();
    all.dedup();
    all
}

/// The blasts' own colours, every frame of every size, with their
/// debris and sparks: what a bullet can pass over.
fn blast_colours() -> Vec<Rgb> {
    let mut all: Vec<Rgb> = Size::ALL
        .iter()
        .flat_map(|s| {
            let e = art::entry(*s);
            (0..e.frames.len()).flat_map(|f| e.layers(f).colors())
        })
        .collect();
    for p in [pal::DEBRIS, pal::DEBRIS_COOL, pal::SPARK, pal::FLASH] {
        all.extend(p);
    }
    all.extend(pal::burn(0));
    all.extend(pal::BURN_CYCLE);
    all.sort_unstable();
    all.dedup();
    all
}

#[test]
fn effects_are_master_colours() {
    // Strict: `is_master` would also take hi-bit ramp steps.
    for c in effect_colours() {
        assert!(MASTER.contains(&c), "{c:?} is not a master colour");
    }
}

#[test]
fn blasts_come_in_three_sizes_of_six_to_eight_frames() {
    for (size, side, frames) in [
        (Size::Small, 16, 6),
        (Size::Medium, 24, 7),
        (Size::Large, 32, 8),
    ] {
        let e = art::entry(size);
        assert_eq!(e.size(), (side, side), "{}", e.name);
        assert_eq!(e.frames.len(), frames, "{}", e.name);
        assert_eq!(size.holds().len(), frames, "{}", e.name);
        // Each frame shows, in order, from the star at once to the
        // smoke at the end, then nothing.
        for steps in [POP_STEPS, 2 * POP_STEPS] {
            let seen: Vec<usize> = (0..steps).filter_map(|a| size.frame(a, steps)).collect();
            assert_eq!(seen.len(), steps as usize);
            assert_eq!(seen[0], 0);
            assert_eq!(*seen.last().unwrap(), frames - 1, "{} {steps}", e.name);
            assert!(seen.windows(2).all(|w| w[1] == w[0] || w[1] == w[0] + 1));
            let mut shown = seen.clone();
            shown.dedup();
            assert_eq!(
                shown.len(),
                frames,
                "{} {steps}: a frame never shows",
                e.name
            );
            assert_eq!(size.frame(steps, steps), None);
        }
    }
    // The core's two blasts: small kills small, gunships, the ship and
    // the boss large.
    assert_eq!(fx8::size_of(1), Size::Small);
    assert_eq!(fx8::size_of(2), Size::Large);
}

/// The blast entries the sheets and registry checks walk are the
/// frames the kit's `draw_sized` draws in `RETRO_FIRE`: the same rows,
/// palettes and offsets, layer for layer.
#[test]
fn blast_entries_are_the_kits_frames_in_retro_fire() {
    for size in Size::ALL {
        let e = art::entry(size);
        assert_eq!(e.frames.len(), size.frames().len(), "{}", e.name);
        assert_eq!(e.size(), size.size(), "{}", e.name);
        for (f, frame) in e.frames.iter().enumerate() {
            let (kit, n) = size.layers(f, &RETRO_FIRE);
            assert_eq!(frame.len(), n, "{} frame {f}", e.name);
            for (ours, theirs) in frame.iter().zip(&kit[..n]) {
                assert_eq!(ours.sprite.rows, theirs.sprite.rows, "{} frame {f}", e.name);
                assert_eq!(ours.palette, theirs.palette, "{} frame {f}", e.name);
                assert_eq!(ours.at, theirs.at, "{} frame {f}", e.name);
            }
        }
    }
}

#[test]
fn blasts_keep_their_heart_up_and_left() {
    // Light from the top left: in every fire frame the brightest ink
    // sits up and left of the frame's middle.
    for size in Size::ALL {
        let e = art::entry(size);
        let (w, h) = e.size();
        for f in 1..3 {
            let mut canvas = Canvas::new(w, h);
            e.layers(f)
                .draw(&mut canvas, (0, 0), Look8::PLAIN, Rect::new(0, 0, w, h));
            let hot: Vec<(i32, i32)> = (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    matches!(canvas.get(x, y), Some(c) if c == WHITE || c == master::CREAM)
                })
                .collect();
            assert!(!hot.is_empty(), "{} frame {f}", e.name);
            let n = hot.len() as i32;
            let (sx, sy) = hot.iter().fold((0, 0), |(a, b), &(x, y)| (a + x, b + y));
            assert!(sx / n < w / 2 && sy / n < h / 2, "{} frame {f}", e.name);
        }
    }
}

/// A canvas of `w` x `h`, scale 1, filled `ground`.
fn ground(w: i32, h: i32, ground: Rgb) -> Canvas {
    let mut canvas = Canvas::new(w, h);
    canvas.fill(ground);
    canvas
}

/// Every effect drawn once on `canvas` round `at` at `steps`.
fn every_effect(canvas: &mut Canvas, at: (i32, i32), steps: u64, area: Rect) {
    for size in Size::ALL {
        for age in 0..2 * POP_STEPS {
            draw_sized(canvas, size, &RETRO_FIRE, at, (age, 2 * POP_STEPS), 7, area);
        }
    }
    for age in 0..SPARK_STEPS {
        fx8::plated_sparks(canvas, at, age, 3, area);
    }
    for s in 0..fx8::PUFF_STEPS {
        fx8::smoke_plume(canvas, at, steps + s, 5, area);
    }
    let hull = Rect::new(at.0 - 36, at.1 - 14, 72, 28);
    for s in 0..12 {
        fx8::burn(canvas, hull, steps + s, 9, area);
    }
    for age in 0..8 {
        fx8::bomb_flash(canvas, area, age);
    }
}

#[test]
fn effects_draw_opaque_at_scale_one() {
    let mut canvas = ground(240, 320, master::SPACE);
    let area = Rect::new(0, 0, 240, 320);
    every_effect(&mut canvas, (120, 160), 1_000, area);
    assert_eq!(canvas.scale(), 1);
    assert_eq!(canvas.blended(), 0, "an effect blends");
}

#[test]
fn effects_stay_in_the_field() {
    // Drawn at the corners and edges of a field inset in a bigger
    // canvas, nothing lands outside the field.
    let field = Rect::new(20, 30, 200, 260);
    for at in [
        (20, 30),
        (219, 30),
        (20, 289),
        (219, 289),
        (120, 30),
        (20, 160),
    ] {
        let mut canvas = ground(240, 320, BLACK);
        every_effect(&mut canvas, at, 500, field);
        for y in 0..320 {
            for x in 0..240 {
                let inside = (field.x..field.x + field.w).contains(&x)
                    && (field.y..field.y + field.h).contains(&y);
                assert!(
                    inside || canvas.get(x, y) == Some(BLACK),
                    "drawn outside the field at ({x}, {y}) for {at:?}"
                );
            }
        }
    }
}

/// The hues kept for enemy bullets (rule B4).
const RESERVED: [Rgb; 5] = [MAGENTA, ORCHID, LAVENDER, INDIGO, PURPLE];

#[test]
fn effects_keep_out_of_bullet_hues() {
    for c in effect_colours() {
        assert!(!RESERVED.contains(&c), "{c:?} is a bullet's hue");
    }
}

/// Deuteranopia (Machado, Oliveira and Fernandes 2009, severity 1).
fn deutan((r, g, b): Rgb) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let c = |v: f32| v.round().clamp(0.0, 255.0);
    (
        c(0.367_322 * r + 0.860_646 * g - 0.227_968 * b),
        c(0.280_085 * r + 0.672_501 * g + 0.047_413 * b),
        c(-0.011_820 * r + 0.042_940 * g + 0.968_881 * b),
    )
}

fn distance(a: (f32, f32, f32), b: (f32, f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)).sqrt()
}

#[test]
fn bullets_read_over_every_blast_colour() {
    // A pellet's keyline (black) or core (white) stands at least 4.5:1
    // against every colour a blast, its debris, sparks or a burn shows
    // (rule B2), and its rim and body stay apart from every one of them
    // under deuteranopia. The bomb's flash is left out: a bomb clears
    // every bullet.
    for c in blast_colours() {
        let best = contrast(BLACK, c).max(contrast(WHITE, c));
        assert!(best >= 4.5, "{c:?}: keyline or core {best:.2}");
        for bullet in [MAGENTA, ORCHID] {
            let d = distance(deutan(c), deutan(bullet));
            assert!(
                d >= 60.0,
                "{c:?} against {bullet:?}: {d:.0} under deuteranopia"
            );
        }
    }
}

/// A pellet at `at` drawn by the field family's hook over `canvas`.
fn pellet(canvas: &mut Canvas, at: (i32, i32), area: Rect) {
    let bullet = Bullet {
        x: at.0 as f32,
        y: at.1 as f32,
        vx: 0.0,
        vy: 1.0,
        ttl: None,
        revenge: false,
    };
    look8::field::draw_bullet(canvas, &bullet, at, 0, area);
}

#[test]
fn bullets_draw_whole_over_every_blast_frame() {
    // A pellet over every frame of every blast keeps every one of its
    // pixels, keyline included: the blasts draw under it (rule B1) and
    // nothing of theirs shows through it.
    let area = Rect::new(0, 0, 48, 48);
    let mut alone = ground(48, 48, master::SILVER);
    pellet(&mut alone, (24, 24), area);
    let plain = ground(48, 48, master::SILVER);
    let footprint: Vec<(i32, i32)> = (0..48)
        .flat_map(|y| (0..48).map(move |x| (x, y)))
        .filter(|&(x, y)| alone.get(x, y) != plain.get(x, y))
        .collect();
    assert!(footprint.len() >= 16, "{}", footprint.len());
    for size in Size::ALL {
        let steps = 2 * POP_STEPS;
        for age in 0..steps {
            for off in [(0, 0), (-5, -4), (6, 5)] {
                let mut canvas = ground(48, 48, master::SPACE);
                draw_sized(
                    &mut canvas,
                    size,
                    &RETRO_FIRE,
                    (24, 24),
                    (age, steps),
                    3,
                    area,
                );
                pellet(&mut canvas, (24 + off.0, 24 + off.1), area);
                for &(x, y) in &footprint {
                    let (px, py) = (x + off.0, y + off.1);
                    assert_eq!(
                        canvas.get(px, py),
                        alone.get(x, y),
                        "{size:?} age {age}: pellet pixel ({x}, {y})"
                    );
                }
            }
        }
    }
}

/// The mean relative luminance of `rect` on `canvas`.
pub(super) fn mean_luminance(canvas: &Canvas, rect: Rect) -> f32 {
    let mut sum = 0.0;
    for y in rect.y..rect.y + rect.h {
        for x in rect.x..rect.x + rect.w {
            let c = canvas.get(x, y).unwrap_or(BLACK);
            // WCAG relative luminance, from the contrast against black.
            sum += 0.05 * contrast(c, BLACK) - 0.05;
        }
    }
    sum / (rect.w * rect.h) as f32
}

/// General flashes in a run of luminances (one a step): pairs of
/// opposing changes of at least 0.1 (WCAG 2.3.1's general flash), the
/// darker side under 0.8.
pub(super) fn flashes(lums: &[f32]) -> Vec<usize> {
    let mut out = Vec::new();
    let (mut low, mut high) = (lums[0], lums[0]);
    let mut rising = None;
    for (i, &l) in lums.iter().enumerate() {
        match rising {
            None if l - low >= 0.1 && low < 0.8 => {
                rising = Some(i);
                high = l;
            }
            None => low = low.min(l),
            Some(_) => {
                high = high.max(l);
                if high - l >= 0.1 {
                    out.push(i);
                    rising = None;
                    low = l;
                }
            }
        }
    }
    out
}

/// The most flashes in any one second (60 steps) of `at`.
pub(super) fn worst_second(at: &[usize]) -> usize {
    at.iter()
        .map(|&s| at.iter().filter(|&&t| t >= s && t < s + 60).count())
        .max()
        .unwrap_or(0)
}

#[test]
fn flashes_stay_under_three_a_second() {
    let field = Rect::new(0, 0, 240, 320);
    // A bomb: one flash, white over the field for 2 steps. Four bombs
    // as fast as one can follow another without cutting it short.
    let lums: Vec<f32> = (0..180)
        .map(|step| {
            let mut canvas = ground(240, 320, master::SPACE);
            if (10..10 + BOMB_STEPS * 4).contains(&step) {
                fx8::bomb_flash(&mut canvas, field, (step - 10) % BOMB_STEPS);
            }
            mean_luminance(&canvas, field)
        })
        .collect();
    let bombs = flashes(&lums);
    assert_eq!(bombs.len(), 4, "{bombs:?}");
    assert!(worst_second(&bombs) <= 3, "{bombs:?}");
    // A boss going up: a large blast every 8 steps (faster than the
    // wreck's chain) over the boss's own 64 x 64, for 180 steps.
    let boss = Rect::new(88, 128, 64, 64);
    let lums: Vec<f32> = (0..180u32)
        .map(|step| {
            let mut canvas = ground(240, 320, master::SPACE);
            for start in (0..=step).step_by(8) {
                let k = start as i32 / 8;
                let at = (120 + (k * 37) % 30 - 15, 160 + (k * 23) % 20 - 10);
                let steps = 2 * POP_STEPS;
                draw_sized(
                    &mut canvas,
                    Size::Large,
                    &RETRO_FIRE,
                    at,
                    (step - start, steps),
                    k as i64,
                    field,
                );
            }
            mean_luminance(&canvas, boss)
        })
        .collect();
    let chain = flashes(&lums);
    assert!(worst_second(&chain) <= 3, "{chain:?}");
    // A blast's white star is small: under a tenth of the boss's box.
    for size in Size::ALL {
        let e = art::entry(size);
        let (w, h) = e.size();
        let mut canvas = ground(w, h, BLACK);
        e.layers(0)
            .draw(&mut canvas, (0, 0), Look8::PLAIN, Rect::new(0, 0, w, h));
        let white = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) == Some(WHITE))
            .count();
        assert!(white * 10 < 64 * 64 / 4, "{}: {white} white px", e.name);
    }
}

#[test]
fn the_burn_cycles_its_light_in_three_steps() {
    let lights: Vec<Rgb> = (0..6)
        .map(|i| pal::burn(i * pal::BURN_CYCLE_HOLD)[2])
        .collect();
    assert_eq!(&lights[..3], &pal::BURN_CYCLE);
    assert_eq!(&lights[3..], &pal::BURN_CYCLE);
    // Only the light moves: the rim and the body hold.
    for s in 0..30 {
        assert_eq!(pal::burn(s)[..2], pal::BURN[..2]);
    }
}

#[test]
fn effects_draw_the_same_for_the_same_step() {
    let area = Rect::new(0, 0, 120, 120);
    let draw = || {
        let mut canvas = ground(120, 120, master::SPACE);
        fx8::explode(
            &mut canvas,
            Explosion {
                centre: (60, 60),
                age: 9,
                steps: 2 * POP_STEPS,
                size: 2,
                seed: 41,
            },
            area,
        );
        fx8::smoke_plume(&mut canvas, (30, 90), 77, 2, area);
        canvas
    };
    let (a, b) = (draw(), draw());
    for y in 0..120 {
        for x in 0..120 {
            assert_eq!(a.get(x, y), b.get(x, y));
        }
    }
}

/// One entry's frames side by side at `scale`, each on `back`.
fn strip(e: &Entry, scale: i32, backs: &[Rgb]) -> Canvas {
    let (w, h) = e.size();
    let n = e.frames.len() as i32;
    let (cw, ch) = (
        (w * scale + 4) * n + 4,
        (h * scale + 4) * backs.len() as i32 + 4,
    );
    let mut canvas = ground(cw, ch, master::DIM);
    let area = Rect::new(0, 0, cw, ch);
    for (row, &back) in backs.iter().enumerate() {
        let y = 4 + row as i32 * (h * scale + 4);
        for f in 0..n {
            let x = 4 + f * (w * scale + 4);
            canvas.fill_rect(Rect::new(x, y, w * scale, h * scale), back);
            e.layers(f as usize)
                .draw(&mut canvas, (x, y), Look8::scaled(scale), area);
        }
    }
    canvas
}

/// Frame strips of every effect, and each blast's life step by step
/// with its debris and sparks and a pellet over it, written only when
/// `RUSTGAME_SHOTS` names a folder (`skyfire-retro8-fx-*`).
#[test]
fn retro8_fx_strips() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let backs = [master::SPACE, master::NIGHT, master::GUNMETAL];
    for e in art::ALL {
        let name = e.name.to_lowercase().replace('_', "-");
        shots.save(&format!("retro8-fx-{name}-1x"), &strip(e, 1, &backs));
        shots.save(&format!("retro8-fx-{name}-4x"), &strip(e, 4, &backs));
    }
    // Each blast's life, every second step, at 1x and 3x, a pellet
    // passing through the middle row.
    for size in Size::ALL {
        let steps = 2 * POP_STEPS;
        let (w, _) = art::entry(size).size();
        let cell = w + 24;
        let n = (steps / 2) as i32;
        let mut canvas = ground(cell * n, cell * 2, master::SPACE);
        for i in 0..n {
            for row in 0..2 {
                let area = Rect::new(i * cell, row * cell, cell, cell);
                let at = (i * cell + cell / 2, row * cell + cell / 2);
                draw_sized(
                    &mut canvas,
                    size,
                    &RETRO_FIRE,
                    at,
                    (2 * i as u32, steps),
                    5,
                    area,
                );
                if row == 1 {
                    pellet(&mut canvas, (at.0 + 3, at.1 - 2), area);
                }
            }
        }
        let name = format!("{size:?}").to_lowercase();
        shots.save(&format!("retro8-fx-life-{name}"), &canvas);
    }
    // Smoke and burn over a strip of steps.
    let mut canvas = ground(36 * 12, 80, master::SPACE);
    for i in 0..12 {
        let area = Rect::new(i * 36, 0, 36, 80);
        fx8::smoke_plume(&mut canvas, (i * 36 + 14, 60), 3 * i as u64, 1, area);
    }
    shots.save("retro8-fx-plume", &canvas);
    let mut canvas = ground(80 * 8, 40, master::SPACE);
    for i in 0..8 {
        let area = Rect::new(i * 80, 0, 80, 40);
        canvas.fill_rect(Rect::new(i * 80 + 4, 16, 72, 20), master::UMBER);
        fx8::burn(
            &mut canvas,
            Rect::new(i * 80 + 4, 16, 72, 20),
            2 * i as u64,
            4,
            area,
        );
    }
    shots.save("retro8-fx-burn", &canvas);
}
