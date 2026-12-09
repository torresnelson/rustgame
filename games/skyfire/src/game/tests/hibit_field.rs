//! The hi-bit field (`plans/claude/ui/skyfire-hibit-look.md`, phases
//! 2, 3 and 5): the ramp sprites' budgets, the bullet rules B1 to B8,
//! the backdrop's ceiling, the ship's poses and the effect budget.

use super::*;
use crate::game::draw::RENDER_SCALE;
use crate::game::draw::fx::{self, KEY};
use crate::palette::field_ramps::{self as inks, bullet_only};
use crate::sprites::hibit_field::{HOUND_SIDE, HOUND_SLANT, HOUND_UP, MINE, PELLET};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::fine::{Art, RampSprite, ink};
use sandbox_ui::pixel::palette::contrast;
use sandbox_ui::pixel::ramp::{self, DECK, FIRE, Inks, NEBULA, SKY};

/// A ramp sprite's frames, the inks it draws with, its colour budget
/// (section 4 of the spec) and whether it is an enemy bullet.
struct Entry {
    name: &'static str,
    frames: Vec<&'static [&'static str]>,
    inks: Inks,
    budget: usize,
    bullet: bool,
}

/// Every ramp sprite of the field this phase drew.
fn field_sprites() -> Vec<Entry> {
    let entry = |name, frames: Vec<&'static [&'static str]>, inks, budget, bullet| Entry {
        name,
        frames,
        inks,
        budget,
        bullet,
    };
    vec![
        entry(
            "PELLET",
            PELLET.iter().map(|f| &f[..]).collect(),
            inks::PELLET_INKS,
            4,
            true,
        ),
        entry(
            "MINE",
            MINE.iter().map(|f| &f[..]).collect(),
            inks::MINE_INKS,
            10,
            false,
        ),
        entry("HOUND_UP", vec![&HOUND_UP[..]], inks::HOUND_INKS, 4, false),
        entry(
            "HOUND_SLANT",
            vec![&HOUND_SLANT[..]],
            inks::HOUND_INKS,
            4,
            false,
        ),
        entry(
            "HOUND_SIDE",
            vec![&HOUND_SIDE[..]],
            inks::HOUND_INKS,
            4,
            false,
        ),
    ]
}

/// The WCAG relative luminance of `color`.
fn lum(color: Rgb) -> f32 {
    0.05 * contrast(color, (0, 0, 0)) - 0.05
}

#[test]
fn every_sprite_keeps_its_budget() {
    for sprite in field_sprites() {
        let first = RampSprite::new(sprite.frames[0]).size();
        for rows in &sprite.frames {
            let art = RampSprite::new(rows);
            assert_eq!(art.check(), Ok(()), "{}", sprite.name);
            let used = art.symbols();
            assert!(
                used.len() <= sprite.budget,
                "{}: {} colours over {}",
                sprite.name,
                used.len(),
                sprite.budget
            );
            // Whole field pixels at render scale 2, every frame the same.
            let (w, h) = art.size();
            assert!(
                w % RENDER_SCALE == 0 && h % RENDER_SCALE == 0,
                "{}",
                sprite.name
            );
            assert_eq!((w, h), first, "{}: frames differ in size", sprite.name);
            for symbol in used {
                let color = ink(symbol, &sprite.inks).unwrap();
                assert!(
                    sprite.bullet || !bullet_only(color),
                    "{} wears a bullet's {color:?}",
                    sprite.name
                );
            }
        }
    }
}

#[test]
fn field_sprites_fit_their_hit_boxes() {
    use skyfire_core::{SHOT_H, SHOT_W};
    let size = |rows: &[&str]| RampSprite::new(rows).size();
    let k = RENDER_SCALE;
    // A pellet and a mine: 6 field px, a little over the hit circle.
    assert_eq!(size(&PELLET[0]), (6 * k, 6 * k));
    assert_eq!(size(&MINE[0]), (6 * k, 6 * k));
    // A HOUND dart: as tall as its hit box, 4 px wide over its 2; turned
    // for the sides and the diagonals.
    assert_eq!(size(&HOUND_UP), (4 * k, SHOT_H as i32 * k));
    assert!(size(&HOUND_UP).0 >= SHOT_W as i32 * k);
    assert_eq!(size(&HOUND_SIDE), (SHOT_H as i32 * k, 4 * k));
    assert_eq!(size(&HOUND_SLANT), (6 * k, 6 * k));
}

/// Every tone a bullet can fly over: the sky's steps, the decks', the
/// nebulae's, an explosion's (FIRE 1 to 4), each station's plates and
/// lights and each sky mood's colours.
fn backdrop_tones() -> Vec<Rgb> {
    let mut tones: Vec<Rgb> = SKY[..4].to_vec();
    tones.extend(&DECK[..5]);
    tones.extend(NEBULA);
    tones.extend(&FIRE[1..5]);
    for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        let tiles = palette::tiles(theme);
        tones.extend(tiles.hull.into_iter().chain(tiles.glow));
    }
    for sky in palette::SKIES {
        tones.extend([sky.core, sky.edge, sky.far]);
    }
    tones
}

/// A pellet (or a mine) drawn on a field of `tone` at fine (16, 16).
fn bullet_on(tone: Rgb, mine: bool, steps: u64) -> Canvas {
    let area = Rect::new(0, 0, 16, 16);
    let mut canvas = Canvas::with_scale(16, 16, RENDER_SCALE);
    canvas.fill_rect(area, tone);
    let bullet = Bullet {
        x: 8.0,
        y: 8.0,
        vx: 0.0,
        vy: 1.0,
        ttl: mine.then_some(MINE_STEPS),
        revenge: false,
    };
    fx::draw_bullet(&mut canvas, &bullet, (16, 16), steps, area);
    canvas
}

#[test]
fn bullets_stand_out_on_every_backdrop() {
    for tone in backdrop_tones() {
        for steps in [0, fx::PELLET_BLINK] {
            let canvas = bullet_on(tone, false, steps);
            // The white core in the middle, the keyline over the rim's
            // top (the art's row 0 runs from column 4: fine (14, 10)).
            assert_eq!(canvas.get_fine(16, 16), Some(ramp::WHITE), "{tone:?}");
            assert_eq!(canvas.get_fine(14, 9), Some(KEY), "{tone:?}");
            let edge = contrast(KEY, tone).max(contrast(ramp::WHITE, tone));
            assert!(edge >= 4.5, "{tone:?}: {edge:.2}");
            // On the opaque backdrop (not a translucent nebula's full
            // step, nor fire), the body or the keyline stands 3:1 off it
            // too, as every threat's does.
            let body = contrast(palette::PELLET[1], tone).max(contrast(KEY, tone));
            let cloud = NEBULA.contains(&tone) || FIRE.contains(&tone);
            assert!(cloud || body >= 3.0, "{tone:?}: body {body:.2}");
        }
        let mine = bullet_on(tone, true, 0);
        assert_eq!(mine.get_fine(16, 16), Some(ramp::WHITE), "mine on {tone:?}");
        assert_eq!(mine.get_fine(15, 9), Some(KEY), "mine on {tone:?}");
    }
}

#[test]
fn a_pellet_halo_stays_soft() {
    // Rule B6: added light no wider than 2.4 x the bullet's radius, and
    // never lifting the darker backdrop over DECK step 5.
    assert!(fx::HALO_R as f32 <= 2.4 * 3.0 * RENDER_SCALE as f32);
    for &tone in SKY[..4].iter().chain(&DECK[..5]) {
        let canvas = bullet_on(tone, false, 0);
        let lit = canvas.get_fine(16, 16 - 8).unwrap();
        assert_ne!(lit, tone, "a halo shows on {tone:?}");
        assert!(lum(lit) <= lum(DECK[5]), "{tone:?} -> {lit:?}");
        // Past the halo, the backdrop as it was.
        assert_eq!(canvas.get_fine(16, 16 - fx::HALO_R - 2), Some(tone));
    }
}

#[test]
fn pellets_blink_under_three_a_second() {
    // Two frames, each held PELLET_BLINK steps of 60 a second.
    let cycles = 60.0 / (2 * fx::PELLET_BLINK) as f32;
    assert!(cycles <= 3.0, "{cycles}");
    let cycles = 60.0 / (2 * fx::MINE_BLINK) as f32;
    assert!(cycles <= 3.0, "{cycles}");
    assert_ne!(PELLET[0], PELLET[1]);
}

#[test]
fn bullets_draw_over_explosions() {
    let layout = landscape();
    let mut game = playing();
    game.banners.live = None;
    for big in [false, true] {
        game.field.pops = vec![Pop {
            x: 120.0,
            y: 150.0,
            steps: skyfire_core::POP_STEPS - 3,
            big,
            ..Pop::default()
        }];
        game.field.bullets = vec![Bullet {
            x: 120.0,
            y: 150.0,
            vx: 0.0,
            vy: 0.0,
            ttl: None,
            revenge: false,
        }];
        for steps in [0, fx::PELLET_BLINK] {
            game.steps = steps;
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            let (cx, cy) = fx::fine_at(&canvas, &layout, (120.0, 150.0));
            assert_eq!(
                canvas.get_fine(cx, cy),
                Some(ramp::WHITE),
                "core, big {big}"
            );
            assert_eq!(
                canvas.get_fine(cx - 2, cy - 7),
                Some(KEY),
                "keyline, big {big}"
            );
        }
    }
}

/// Machado, Oliveira and Fernandes (2009) dichromat matrices at full
/// severity, on linear sRGB.
const DICHROMATS: [(&str, [[f32; 3]; 3]); 3] = [
    (
        "deuteranopia",
        [
            [0.367_322, 0.860_646, -0.227_968],
            [0.280_085, 0.672_501, 0.047_413],
            [-0.011_820, 0.042_940, 0.968_881],
        ],
    ),
    (
        "protanopia",
        [
            [0.152_286, 1.052_583, -0.204_868],
            [0.114_503, 0.786_281, 0.099_216],
            [-0.003_882, -0.048_116, 1.051_998],
        ],
    ),
    (
        "tritanopia",
        [
            [1.255_528, -0.076_749, -0.178_779],
            [-0.078_411, 0.930_809, 0.147_602],
            [0.004_733, 0.691_367, 0.303_900],
        ],
    ),
];

/// The relative luminance of `color` as a dichromat (`matrix`) sees it.
fn seen_lum((r, g, b): Rgb, matrix: &[[f32; 3]; 3]) -> f32 {
    let linear = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let rgb = [linear(r), linear(g), linear(b)];
    let [r, g, b] = matrix.map(|row| (0..3).map(|i| row[i] * rgb[i]).sum::<f32>().clamp(0.0, 1.0));
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

#[test]
fn bullets_survive_colour_blindness() {
    // Rule B5: whatever a dichromat makes of the pink, the white core or
    // the dark keyline stands 3:1 off the ship's colours and every
    // backdrop tone, by luminance alone.
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let mut others: Vec<Rgb> = backdrop_tones();
    others.extend(ramp::STEEL);
    others.extend(ramp::GLASS);
    for (name, matrix) in DICHROMATS {
        let core = seen_lum(ramp::WHITE, &matrix);
        let key = seen_lum(KEY, &matrix);
        for &other in &others {
            let them = seen_lum(other, &matrix);
            let best = ratio(core, them).max(ratio(key, them));
            assert!(best >= 3.0, "{name}: {other:?} {best:.2}");
        }
    }
}

#[test]
fn bullet_hues_are_reserved() {
    // Rule B4: a busy field with no bullet on it shows no ROSE or
    // VIOLET step 4 to 7 anywhere: not a shot, a ship, a pickup, a deck
    // light nor an explosion.
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.banners.live = None;
        busy(&mut game);
        for _ in 0..30 {
            game.step(Held {
                fire: true,
                ..NOTHING
            });
        }
        game.field.bullets.clear();
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let (w, h) = canvas.fine_size();
        for y in 0..h {
            for x in 0..w {
                let color = canvas.get_fine(x, y).unwrap();
                assert!(!bullet_only(color), "({x}, {y}) {color:?}");
            }
        }
    }
}
