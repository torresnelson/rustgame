//! The hi-bit field (`plans/claude/ui/skyfire-hibit-look.md`, phases
//! 2, 3 and 5): the ramp sprites' budgets, the bullet rules B1 to B8,
//! the backdrop's ceiling, the ship's poses and the effect budget.

use super::*;
use crate::game::draw::RENDER_SCALE;
use crate::game::draw::fx::{self, KEY};
use crate::palette::field_ramps::{self as inks, bullet_only};
use crate::sprites::hibit_field::{FLAME, HOUND_SIDE, HOUND_SLANT, HOUND_UP, MINE, PELLET, SHIP};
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
        entry(
            "SHIP",
            SHIP.iter().map(|f| &f[..]).collect(),
            inks::SHIP_INKS,
            12,
            false,
        ),
        entry(
            "FLAME",
            FLAME.iter().map(|f| &f[..]).collect(),
            inks::FLAME_INKS,
            6,
            false,
        ),
        entry(
            "FLAME_QUICK",
            FLAME.iter().map(|f| &f[..]).collect(),
            inks::FLAME_QUICK_INKS,
            6,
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
    // The fighter: its hit box, in every pose.
    for pose in &SHIP {
        assert_eq!(size(pose), (SHIP_W as i32 * k, SHIP_H as i32 * k));
    }
}

#[test]
fn the_ship_has_five_poses_lit_from_the_top_left() {
    let mean = |rows: &[&str], left: bool| {
        let steps: Vec<u32> = rows
            .iter()
            .flat_map(|row| {
                let half = if left { &row[..16] } else { &row[16..] };
                half.bytes()
                    .filter(u8::is_ascii_digit)
                    .map(|b| u32::from(b - b'0'))
            })
            .collect();
        steps.iter().sum::<u32>() as f32 / steps.len() as f32
    };
    // Level: the left half, toward the light, the lighter.
    assert!(mean(&SHIP[2], true) > mean(&SHIP[2], false));
    // Each pose its own, the banks mirror each other's shape.
    for (i, a) in SHIP.iter().enumerate() {
        for b in &SHIP[i + 1..] {
            assert_ne!(a, b);
        }
    }
    let opaque = |rows: &[&str]| -> Vec<Vec<bool>> {
        rows.iter()
            .map(|r| r.bytes().map(|b| b != b'.').collect())
            .collect()
    };
    for (left, right) in [(0, 4), (1, 3)] {
        let mirrored: Vec<Vec<bool>> = opaque(&SHIP[right])
            .into_iter()
            .map(|row| row.into_iter().rev().collect())
            .collect();
        assert_eq!(opaque(&SHIP[left]), mirrored, "pose {left}");
    }
}

#[test]
fn the_shield_is_a_translucent_bubble() {
    let tone = SKY[2];
    let draw = |shield: bool| {
        let area = Rect::new(0, 0, 40, 40);
        let mut canvas = Canvas::with_scale(40, 40, RENDER_SCALE);
        canvas.fill_rect(area, tone);
        let look = fx::ShipLook {
            lean: 0,
            flame: 0,
            quick: false,
            shield,
            guarded: false,
            steps: 0,
        };
        fx::draw_ship(&mut canvas, (40, 40), look, area);
        canvas
    };
    let (bare, shielded) = (draw(false), draw(true));
    // Beside the hull, inside the bubble: tinted, not painted over.
    let beside = (40 - 22, 40);
    let tinted = shielded.get_fine(beside.0, beside.1).unwrap();
    assert_eq!(bare.get_fine(beside.0, beside.1), Some(tone));
    assert_ne!(tinted, tone);
    assert_ne!(tinted, inks::SHIELD_TINT);
    // Its rim lit, and nothing past it.
    let rim = shielded.get_fine(40 - fx::SHIELD_R, 40).unwrap();
    assert!(lum(rim) > lum(tinted), "{rim:?}");
    assert_eq!(shielded.get_fine(40 - fx::SHIELD_R - 2, 40), Some(tone));
    // The hull reads through it: the canopy's glint (row 11, column 15).
    let glass = |c: &Canvas| c.get_fine(39, 35).unwrap();
    assert_ne!(glass(&shielded), tone);
    assert!(contrast(glass(&shielded), tinted) >= 3.0);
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
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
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
pub(super) const DICHROMATS: [(&str, [[f32; 3]; 3]); 3] = [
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
pub(super) fn seen_lum((r, g, b): Rgb, matrix: &[[f32; 3]; 3]) -> f32 {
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

/// The 4-connected groups of fine pixels in `area` (fine) for which
/// `bright` holds, as their bounding boxes (w, h).
fn bright_groups(canvas: &Canvas, area: Rect, bright: impl Fn(Rgb) -> bool) -> Vec<(i32, i32)> {
    let index = |x: i32, y: i32| ((y - area.y) * area.w + (x - area.x)) as usize;
    let mut seen = vec![false; (area.w * area.h) as usize];
    let mut groups = Vec::new();
    for y in area.y..area.y + area.h {
        for x in area.x..area.x + area.w {
            if seen[index(x, y)] || !bright(canvas.get_fine(x, y).unwrap()) {
                continue;
            }
            let (mut x0, mut y0, mut x1, mut y1) = (x, y, x, y);
            let mut todo = vec![(x, y)];
            seen[index(x, y)] = true;
            while let Some((px, py)) = todo.pop() {
                (x0, y0, x1, y1) = (x0.min(px), y0.min(py), x1.max(px), y1.max(py));
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (px + dx, py + dy);
                    let inside = (area.x..area.x + area.w).contains(&nx)
                        && (area.y..area.y + area.h).contains(&ny);
                    if inside && !seen[index(nx, ny)] && bright(canvas.get_fine(nx, ny).unwrap()) {
                        seen[index(nx, ny)] = true;
                        todo.push((nx, ny));
                    }
                }
            }
            groups.push((x1 - x0 + 1, y1 - y0 + 1));
        }
    }
    groups
}

#[test]
fn backdrop_stays_under_its_ceiling() {
    // Rule 3.5: no backdrop pixel brighter than DECK step 4 (the sky,
    // its nebulae, haze and planets), lights apart: stars, at most a
    // field px square (2 x 2 fine).
    let ceiling = lum(inks::BACKDROP_CEILING);
    let k = RENDER_SCALE;
    let area = Rect::new(0, 0, 240, 320);
    let fine = Rect::new(0, 0, 240 * k, 320 * k);
    for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        for (mood, sky) in palette::SKIES.into_iter().enumerate() {
            for travel in [0.0, 3_000.0, 7_000.0, 11_000.0, 15_000.0] {
                let mut canvas = Canvas::with_scale(240, 320, k);
                let skies = backdrop::Skies {
                    now: sky,
                    blend: None,
                };
                backdrop::draw_sky(&mut canvas, area, skies);
                let planet = palette::planet(theme);
                backdrop::draw(&mut canvas, area, (travel, 0.0, 0), planet, skies, false);
                for (w, h) in bright_groups(&canvas, fine, |c| lum(c) > ceiling) {
                    assert!(
                        w <= k && h <= k,
                        "{theme:?} mood {mood} travel {travel}: a {w} x {h} bright patch"
                    );
                }
            }
        }
    }
    // The calm sky is SKY steps 3 to 0, top to bottom.
    let mut canvas = Canvas::with_scale(240, 320, k);
    let calm = backdrop::Skies {
        now: palette::SKIES[0],
        blend: None,
    };
    backdrop::draw_sky(&mut canvas, area, calm);
    assert_eq!(canvas.get_fine(0, 0), Some(SKY[3]));
    assert_eq!(canvas.get_fine(0, 320 * k - 1), Some(SKY[0]));
}

#[test]
fn deck_lights_are_square_points() {
    // Rule B7: a station's lights (the theme's light, symbol `e`) are
    // square and at most 2 x 2 field px (4 x 4 fine), steady and never
    // a bullet hue, so none reads as a bullet; the rest of every tile
    // wears the deck's own steps, under the backdrop's ceiling.
    let ceiling = lum(inks::BACKDROP_CEILING);
    let k = RENDER_SCALE;
    let whole = Rect::new(0, 0, 8, 8);
    let fine = Rect::new(0, 0, 8 * k, 8 * k);
    for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        let colors = palette::tiles(theme);
        let light = colors.glow[0];
        assert!(!bullet_only(light));
        assert!(colors.hull.iter().all(|&c| lum(c) <= ceiling), "{theme:?}");
        let mut lit = 0;
        for tile in [
            Tile::Window,
            Tile::Beacon,
            Tile::Special,
            Tile::Vent,
            Tile::Top,
        ] {
            let Some((art, glows)) = draw::tile_art(tile, theme) else {
                continue;
            };
            let mut canvas = Canvas::with_scale(8, 8, k);
            draw::deck::draw_tile(&mut canvas, art, (0, 0), &colors.inks, whole);
            let lights = bright_groups(&canvas, fine, |c| c == light);
            assert_eq!(glows, !lights.is_empty(), "{tile:?}");
            lit += usize::from(glows);
            for (w, h) in lights {
                assert!(
                    w == h && w <= 2 * k,
                    "{tile:?} on {theme:?}: a {w} x {h} light"
                );
            }
        }
        assert_eq!(lit, 2, "windows and beacons light up");
    }
}

/// An explosion alone on a black canvas.
fn explosion(age: u32, big: bool) -> Canvas {
    let area = Rect::new(0, 0, 80, 80);
    let mut canvas = Canvas::with_scale(80, 80, RENDER_SCALE);
    let blast = fx::Explosion {
        centre: (80, 80),
        age,
        steps: if big { 36 } else { 18 },
        size: if big { 2 } else { 1 },
        seed: 7,
    };
    fx::explode(&mut canvas, blast, area);
    canvas
}

/// Every fine pixel of `canvas`.
fn fine_pixels(canvas: &Canvas) -> Vec<Rgb> {
    let (w, h) = canvas.fine_size();
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| canvas.get_fine(x, y).unwrap())
        .collect()
}

#[test]
fn explosions_cool_through_the_fire_ramp() {
    for big in [false, true] {
        let steps = if big { 36 } else { 18 };
        let at = |age| fine_pixels(&explosion(age, big));
        // A white flash first, then a gold heart, then red embers and
        // smoke, then nothing.
        assert!(at(0).contains(&ramp::WHITE), "big {big}");
        let mid = at(steps / 4);
        assert!(mid.iter().any(|c| FIRE[4..7].contains(c)), "big {big}");
        let late = at(steps / 2 + steps / 8);
        assert!(!late.iter().any(|c| FIRE[6..].contains(c)), "big {big}");
        assert!(late.iter().any(|c| FIRE[..4].contains(c)), "big {big}");
        assert!(at(steps).iter().all(|&c| c == (0, 0, 0)), "big {big}: over");
        // The same arguments draw the same frame.
        assert_eq!(at(steps / 3), at(steps / 3));
        // A big one reaches further than a small one.
        let reach = |pixels: &[Rgb]| pixels.iter().filter(|&&c| c != (0, 0, 0)).count();
        if big {
            assert!(reach(&mid) > reach(&fine_pixels(&explosion(steps / 8, false))));
        }
    }
}

#[test]
fn explosions_stay_on_the_field() {
    // Clipped to its area: a blast at the corner of a field drawn in the
    // middle of a larger canvas paints nothing outside it.
    let mut canvas = Canvas::with_scale(100, 100, RENDER_SCALE);
    let area = Rect::new(20, 20, 60, 60);
    for age in [0, 4, 10, 20, 30] {
        let blast = fx::Explosion {
            centre: (40, 40),
            age,
            steps: 36,
            size: 2,
            seed: 3,
        };
        fx::explode(&mut canvas, blast, area);
    }
    let (w, h) = canvas.fine_size();
    for y in 0..h {
        for x in 0..w {
            let inside = (40..160).contains(&x) && (40..160).contains(&y);
            if !inside {
                assert_eq!(canvas.get_fine(x, y), Some((0, 0, 0)), "({x}, {y})");
            }
        }
    }
}

#[test]
fn effect_budget_holds() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // Section 6: at most about 20,000 blended pixels a frame at render
    // scale 1, so 80,000 fine pixels at 2, on the busiest field: every
    // enemy, the readable ceiling of bullets, blasts big and small at
    // their hottest, the ship shielded and firing.
    let budget = 20_000 * (RENDER_SCALE * RENDER_SCALE) as usize;
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.banners.live = None;
        busy(&mut game);
        game.field.ship.shield = true;
        game.field.ship.invulnerable = u32::MAX / 2;
        for _ in 0..20 {
            game.step(Held {
                fire: true,
                ..NOTHING
            });
        }
        game.field.ship.invulnerable = 0;
        game.field.bullets = (0..skyfire_core::BULLETS_READABLE)
            .map(|i| Bullet {
                x: 10.0 + (i % 12) as f32 * 20.0,
                y: 20.0 + (i / 12) as f32 * 40.0,
                vx: 0.0,
                vy: 1.0,
                ttl: None,
                revenge: false,
            })
            .collect();
        game.field.pops = (0..8)
            .map(|i| Pop {
                x: 30.0 + i as f32 * 25.0,
                y: 120.0 + (i % 2) as f32 * 60.0,
                steps: if i < 2 {
                    2 * skyfire_core::POP_STEPS - 12
                } else {
                    10
                },
                big: i < 2,
                ..Pop::default()
            })
            .collect();
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let blended = canvas.blended();
        println!("{:?}: {blended} blended of {budget}", layout.size);
        assert!(blended > 0);
        assert!(
            blended <= budget,
            "{:?}: {blended} of {budget}",
            layout.size
        );
    }
}

/// A busy fight frame by frame (bullets over explosions, the ship
/// banking and firing, shielded), written only when `RUSTGAME_SHOTS`
/// names a folder: `skyfire-fight-<layout>-<nn>`.
#[test]
fn fight_frames() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let mut game = playing();
        game.banners.live = None;
        busy(&mut game);
        game.field.ship.shield = true;
        game.field.ship.invulnerable = u32::MAX / 2;
        for _ in 0..10 {
            game.step(NOTHING);
        }
        // Two blasts with pellets flying through them.
        for (i, &(x, y, big)) in [(80.0, 150.0, true), (160.0, 190.0, false)]
            .iter()
            .enumerate()
        {
            game.field.pops.push(Pop {
                x,
                y,
                steps: if big {
                    2 * skyfire_core::POP_STEPS
                } else {
                    skyfire_core::POP_STEPS
                },
                big,
                ..Pop::default()
            });
            for k in 0..5 {
                game.field.bullets.push(Bullet {
                    x: x - 16.0 + 8.0 * k as f32,
                    y: y - 20.0 + 4.0 * (k + i) as f32,
                    vx: 0.3 * (k as f32 - 2.0),
                    vy: 1.4,
                    ttl: None,
                    revenge: false,
                });
            }
        }
        for frame in 0..12 {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("fight-{name}-{frame:02}"), &canvas);
            for _ in 0..3 {
                game.step(Held {
                    fire: true,
                    left: frame < 6,
                    right: frame >= 8,
                    ..NOTHING
                });
            }
        }
    }
}
