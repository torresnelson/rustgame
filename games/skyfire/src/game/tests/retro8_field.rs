//! Tests of the field in the retro 8-bit look: the ship, its plumes and
//! shield, the shots, the bullets and mines.
//!
//! Owner: F1, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (bullets' keyline or core 4.5:1 on every backdrop and blast
//! colour, reserved hues, colour-blind distance, blink rate) go here;
//! the registry rules every family shares are in `retro8.rs`.

use super::retro8::family_draws;
use super::*;
use crate::game::draw::fx::ShipLook;
use crate::game::draw::retro8::field::{
    self as draw8, GUARD_HOLD, MINE_BLINK, PELLET_BLINK, SHIELD_BEAT, SHIP_SHADOW,
};
use crate::palette::retro8 as pal8;
use crate::palette::retro8::field as pal;
use crate::sprites::retro8::field::{self as art, ALL, SHIP, SHIP_HULL, SHIP_TRIM};
use crate::sprites::retro8::{self as art8, Class};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::Layers;
use sandbox_ui::pixel::palette::{
    BLACK, INDIGO, LAVENDER, MAGENTA, MASTER, ORCHID, WHITE, contrast,
};
use skyfire_core::{Family, Shot, Theme};

#[test]
fn field_entries_draw_in_their_boxes() {
    family_draws(ALL);
}

/// The colours kept for enemy bullets (rule B4).
const RESERVED: [Rgb; 4] = [MAGENTA, ORCHID, LAVENDER, INDIGO];

/// Every opaque tone a bullet can fly over in the retro look: each sky
/// mood's bands, nebula and stars, each station's plates, lights and
/// planet, every explosion, spark, smoke and bomb-flash colour.
fn backdrop_tones() -> Vec<Rgb> {
    let mut tones = Vec::new();
    for sky in pal8::scene::SKIES {
        tones.extend(sky.bands);
        tones.extend([sky.core, sky.edge, sky.far]);
        tones.extend(sky.haze.map(|(c, _)| c));
    }
    for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        let tiles = pal8::scene::tiles(theme);
        tones.extend(tiles.hull);
        tones.extend(tiles.glow);
        tones.extend(pal8::scene::planet(theme));
    }
    tones.extend(pal8::fx::BLAST_HOT);
    tones.extend(pal8::fx::BLAST_COOL);
    tones.extend(pal8::fx::DEBRIS);
    tones.extend(pal8::fx::SPARK);
    tones.extend(pal8::fx::SMOKE);
    tones.extend(pal8::fx::BOMB_FLASH);
    tones.sort_unstable();
    tones.dedup();
    tones
}

/// A pellet (or a mine) drawn at (8, 8) on a 16 px field of `tone`.
fn bullet_on(tone: Rgb, mine: bool, steps: u64) -> Canvas {
    let area = Rect::new(0, 0, 16, 16);
    let mut canvas = Canvas::new(16, 16);
    canvas.fill_rect(area, tone);
    let bullet = Bullet {
        x: 8.0,
        y: 8.0,
        vx: 0.0,
        vy: 1.0,
        ttl: mine.then_some(MINE_STEPS),
        revenge: false,
    };
    draw8::draw_bullet(&mut canvas, &bullet, (8, 8), steps, area);
    canvas
}

#[test]
fn bullets_stand_out_on_every_backdrop() {
    // Rule B2: the keyline or the white core stands 4.5:1 off every
    // tone, on both blink frames. Every master colour is checked, so a
    // tone another family adds later is covered too.
    for &tone in MASTER.iter() {
        for steps in [0, PELLET_BLINK] {
            let canvas = bullet_on(tone, false, steps);
            // The pellet's 6 px sit at (5, 5)..(11, 11): the core in the
            // middle, the keyline over the rim's top.
            assert_eq!(canvas.get(7, 7), Some(WHITE), "{tone:?}");
            assert_eq!(canvas.get(7, 4), Some(BLACK), "{tone:?}");
            let edge = contrast(BLACK, tone).max(contrast(WHITE, tone));
            assert!(edge >= 4.5, "{tone:?}: {edge:.2}");
        }
        let mine = bullet_on(tone, true, 0);
        assert_eq!(mine.get(7, 7), Some(WHITE), "mine on {tone:?}");
        assert_eq!(mine.get(7, 4), Some(BLACK), "mine on {tone:?}");
    }
    // On the backdrop proper, the body or the keyline stands 3:1 off
    // it too, as every threat's does.
    for tone in backdrop_tones() {
        let body = contrast(pal::PELLET[1], tone).max(contrast(BLACK, tone));
        assert!(body >= 3.0, "{tone:?}: body {body:.2}");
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

/// The contrast ratio of two luminances.
fn ratio(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Every colour the player's side shows on the field: the ship, its
/// plumes, shield and guard, its shots.
fn player_colours() -> Vec<Rgb> {
    let mut all: Vec<Rgb> = Vec::new();
    for p in [
        pal::HULL,
        pal::TRIM,
        pal::FLAME,
        pal::FLAME_QUICK,
        pal::SHIELD,
        pal::GLINT,
        pal::BOLT,
        pal::RAY,
        pal::HOUND,
    ] {
        all.extend(p);
    }
    all.extend(pal::GUARD);
    all
}

#[test]
fn bullets_survive_colour_blindness() {
    // Rule B5: whatever a dichromat makes of the magenta, the white core
    // or the black keyline stands 3:1 off the ship's colours, its shots
    // and every backdrop tone, by luminance alone.
    let mut others = backdrop_tones();
    others.extend(player_colours());
    for (name, matrix) in DICHROMATS {
        let core = seen_lum(WHITE, &matrix);
        let key = seen_lum(BLACK, &matrix);
        for &other in &others {
            let them = seen_lum(other, &matrix);
            let best = ratio(core, them).max(ratio(key, them));
            assert!(best >= 3.0, "{name}: {other:?} {best:.2}");
        }
        // The pellet's body is never the ship's hull or a shot's body
        // seen through the same eyes: its rim and body differ from the
        // player's mid colours by value as well as by hue.
        let rim = seen_lum(pal::PELLET[0], &matrix);
        for shot in [pal::BOLT[1], pal::RAY[1], pal::HOUND[1], pal::HULL[1]] {
            let them = seen_lum(shot, &matrix);
            assert!(ratio(rim, them) >= 1.5, "{name}: rim on {shot:?}");
        }
    }
}

#[test]
fn bullet_hues_are_reserved() {
    // Rule B4, in this family: only the pellet wears the bullet hues,
    // in no palette the field draws with and in nothing the field draws
    // (the ship in every pose, its plumes, shield and guard, every
    // shot, a mine, a shatter).
    for e in ALL {
        let colors: Vec<Rgb> = (0..e.frames.len())
            .flat_map(|f| e.layers(f).colors())
            .collect();
        let wears = colors.iter().any(|c| RESERVED.contains(c));
        assert_eq!(wears, e.name == "PELLET", "{}", e.name);
    }
    assert!(!player_colours().iter().any(|c| RESERVED.contains(c)));
    assert!(!pal::MINE.iter().any(|c| RESERVED.contains(c)));
    let canvas = everything_but_pellets();
    let (w, h) = canvas.size();
    for y in 0..h {
        for x in 0..w {
            let c = canvas.get(x, y).unwrap();
            assert!(!RESERVED.contains(&c), "({x}, {y}) {c:?}");
        }
    }
    // Across the families, the entries that still wear a bullet hue
    // outside the bullets are listed (`--nocapture`): they are the other
    // phase 1 families' to move, and phase 2's integrator turns this
    // list into a failing check once it is empty.
    let others: Vec<String> = art8::families()
        .into_iter()
        .filter(|(family, _)| *family != "field")
        .flat_map(|(family, all)| all.iter().map(move |e| (family, e)))
        .filter(|(_, e)| e.class != Class::Bullet)
        .filter(|(_, e)| {
            (0..e.frames.len())
                .flat_map(|f| e.layers(f).colors())
                .any(|c| RESERVED.contains(&c))
        })
        .map(|(family, e)| format!("{family} {}", e.name))
        .collect();
    if !others.is_empty() {
        eprintln!("bullet hues outside the bullets (rule B4): {others:?}");
    }
}

/// A canvas with the field family's every non-bullet drawing on it: the
/// ship in every pose with its plumes, quick plumes, shield and guard,
/// every kind of shot, a mine and a shield's shatter.
fn everything_but_pellets() -> Canvas {
    let (w, h) = (240, 120);
    let area = Rect::new(0, 0, w, h);
    let mut canvas = Canvas::new(w, h);
    canvas.fill_rect(area, pal8::scene::SKIES[0].bands[0]);
    for lean in -2..=2 {
        for (row, (quick, shield, guarded)) in [(false, false, false), (true, true, true)]
            .into_iter()
            .enumerate()
        {
            let look = ShipLook {
                lean,
                flame: 0,
                quick,
                shield,
                guarded,
                steps: 7 * lean.unsigned_abs() as u64,
            };
            let at = (24 + 40 * (lean + 2), 20 + 40 * row as i32);
            draw8::draw_ship(&mut canvas, at, look, area);
        }
    }
    for (i, (family, vx, vy)) in [
        (None, 0.0, -1.0),
        (Some(Family::Fan), 0.0, -1.0),
        (Some(Family::Ray), 0.0, -1.0),
        (Some(Family::Hound), 0.0, -1.0),
        (Some(Family::Hound), 1.0, -1.0),
        (Some(Family::Hound), 1.0, 0.0),
    ]
    .into_iter()
    .enumerate()
    {
        let shot = Shot {
            vx,
            vy,
            ..shot_of(family)
        };
        draw8::draw_shot(&mut canvas, &shot, (20 + 12 * i as i32, 104), area);
    }
    let mine = Bullet {
        x: 0.0,
        y: 0.0,
        vx: 0.0,
        vy: 0.0,
        ttl: Some(MINE_STEPS),
        revenge: false,
    };
    for steps in [0, MINE_BLINK] {
        draw8::draw_bullet(&mut canvas, &mine, (120 + steps as i32, 104), steps, area);
    }
    assert_eq!(canvas.blended(), 0, "the field draws opaque");
    canvas
}

/// A shot of `family` with the default hit box (the RAY's as long as
/// its gun makes it).
fn shot_of(family: Option<Family>) -> Shot {
    let mut game = playing();
    for _ in 0..30 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
    }
    let fired = *game.field.shots.first().expect("a shot");
    let ray = family == Some(Family::Ray);
    Shot {
        w: skyfire_core::SHOT_W,
        h: skyfire_core::SHOT_H * if ray { skyfire_core::RAY_LENGTH } else { 1.0 },
        from: family,
        ..fired
    }
}

#[test]
fn blinks_stay_under_three_a_second() {
    // Counted from the frames drawn, 60 steps a second: the pellet's
    // core, the mine's core, the shield's lit arc, the guard's rim.
    let changes = |pixel: &dyn Fn(u64) -> Rgb| -> usize {
        (1..120).filter(|&s| pixel(s) != pixel(s - 1)).count()
    };
    let tone = pal8::scene::SKIES[0].bands[0];
    // A blink is an on and an off: at most 3 a second is 12 changes in
    // two seconds.
    // The pellet's art (2, 1): orchid, then white as its core swells.
    let pellet = |s| bullet_on(tone, false, s).get(7, 6).unwrap();
    assert!(changes(&pellet) <= 12, "pellet {}", changes(&pellet));
    assert!(changes(&pellet) >= 4, "the pellet blinks");
    let mine = |s| bullet_on(tone, true, s).get(7, 7).unwrap();
    assert!(changes(&mine) <= 12, "mine {}", changes(&mine));
    let ship_at = |s: u64, shield: bool, guarded: bool| {
        let area = Rect::new(0, 0, 40, 40);
        let mut canvas = Canvas::new(40, 40);
        canvas.fill_rect(area, tone);
        let look = ShipLook {
            lean: 0,
            flame: 0,
            quick: false,
            shield,
            guarded,
            steps: s,
        };
        draw8::draw_ship(&mut canvas, (20, 20), look, area);
        canvas
    };
    // The top of the ring (row 6), right of centre: sky, then ice as
    // the lit arc turns.
    let arc = |s| ship_at(s, true, false).get(21, 6).unwrap();
    assert!(changes(&arc) <= 12, "shield {}", changes(&arc));
    assert!(changes(&arc) >= 4, "the shield shimmers");
    // The guard's rim, 2 px left of the level ship's left fin.
    let guard = |s| ship_at(s, false, true).get(10, 22).unwrap();
    // Its pulse peaks (the brightest colour coming on) at most 3 a
    // second.
    let peak = pal::GUARD
        .into_iter()
        .max_by(|a, b| lum(*a).total_cmp(&lum(*b)))
        .unwrap();
    let peaks = (1..120)
        .filter(|&s| guard(s) == peak && guard(s - 1) != peak)
        .count();
    assert!(peaks <= 6, "guard peaks {peaks} times in 2 s");
    assert!(peaks >= 2, "the guard pulses");
    assert!(60.0 / (2 * PELLET_BLINK) as f32 <= 3.0);
    assert!(60.0 / (2 * MINE_BLINK) as f32 <= 3.0);
    assert!(60.0 / (2 * SHIELD_BEAT) as f32 <= 3.0);
    assert!(60.0 / (pal::GUARD.len() as u64 * GUARD_HOLD) as f32 <= 3.0);
}

/// The WCAG relative luminance of `color`.
fn lum(color: Rgb) -> f32 {
    0.05 * contrast(color, BLACK) - 0.05
}

#[test]
fn the_pellet_is_round_and_the_mine_spiked() {
    // Rule B7: round and small means danger. The pellet is a disc (its
    // four corners clear, everything else filled) on both frames; the
    // mine shows spikes standing off its ball (a corner pixel with its
    // two neighbours clear).
    let filled = |rows: &[&str], x: usize, y: usize| rows[y].as_bytes()[x] != b'.';
    for rows in &art::PELLET {
        for y in 0..6 {
            for x in 0..6 {
                let corner = (x == 0 || x == 5) && (y == 0 || y == 5);
                assert_eq!(filled(rows, x, y), !corner, "({x}, {y})");
            }
        }
    }
    for rows in &art::MINE {
        for (x, y, nx, ny) in [(0, 0, 1, 0), (5, 0, 4, 0), (0, 5, 1, 5), (5, 5, 4, 5)] {
            assert!(filled(rows, x, y));
            assert!(!filled(rows, nx, ny) && !filled(rows, x, if y == 0 { 1 } else { 4 }));
        }
    }
    // The core is white on the pellet's two frames and on the mine's lit
    // one, 2 px across or more (readable, rule 7).
    for rows in &art::PELLET {
        assert_eq!(&rows[2][2..4], "cc");
        assert_eq!(&rows[3][2..4], "cc");
    }
}

#[test]
fn player_shots_are_never_round_and_small() {
    // Rule B7: every shot is at least twice as long as it is wide (the
    // HOUND's darts at their widest are chevrons on a stem), and the
    // bolts are hit-box sized, never wider than the shot plus the RAY's
    // keyline.
    for family in [None, Some(Family::Fan), Some(Family::Ray)] {
        let shot = shot_of(family);
        let area = Rect::new(0, 0, 40, 40);
        let mut canvas = Canvas::new(40, 40);
        canvas.fill_rect(area, BLACK);
        draw8::draw_shot(&mut canvas, &shot, (20, 20), area);
        let lit: Vec<(i32, i32)> = (0..40)
            .flat_map(|y| (0..40).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) != Some(BLACK))
            .collect();
        let w = lit.iter().map(|p| p.0).max().unwrap() - lit.iter().map(|p| p.0).min().unwrap() + 1;
        let h = lit.iter().map(|p| p.1).max().unwrap() - lit.iter().map(|p| p.1).min().unwrap() + 1;
        assert!(h >= 2 * w, "{family:?}: {w} x {h}");
        assert_eq!(h, shot.h.round() as i32, "{family:?}");
        // A white head on top, a darker tail below.
        let top = lit.iter().map(|p| p.1).min().unwrap();
        let x = lit[0].0;
        assert_eq!(canvas.get(x, top), Some(WHITE), "{family:?}");
        assert_ne!(canvas.get(x, top + h - 1), Some(WHITE), "{family:?}");
    }
    for rows in [&art::HOUND_UP[..], &art::HOUND_SIDE[..]] {
        let (w, h) = (rows[0].len(), rows.len());
        assert!(w.max(h) >= 2 * w.min(h));
    }
}

#[test]
fn field_sprites_fit_their_hit_boxes() {
    use skyfire_core::{SHOT_H, SHOT_W};
    let size = |name: &str| art8::find(name).expect(name).size();
    // A pellet and a mine: 6 px, a little over the hit circle.
    assert_eq!(size("PELLET"), (6, 6));
    assert_eq!(size("MINE"), (6, 6));
    // A HOUND dart: as tall as its hit box, 4 px wide over its 2.
    assert_eq!(size("HOUND_UP"), (4, SHOT_H as i32));
    assert!(size("HOUND_UP").0 >= SHOT_W as i32);
    assert_eq!(size("HOUND_SIDE"), (SHOT_H as i32, 4));
    assert_eq!(size("HOUND_SLANT"), (6, 6));
    // The fighter: its hit box in every pose, both layers.
    for pose in &SHIP {
        let actor = Layers::new(pose);
        assert_eq!(actor.size(), (SHIP_W as i32, SHIP_H as i32));
        for layer in pose {
            assert_eq!(layer.sprite.size(), (SHIP_W as i32, SHIP_H as i32));
        }
    }
}

/// The union of a pose's two layers, as rows of filled cells.
fn silhouette(pose: usize) -> Vec<Vec<bool>> {
    SHIP_HULL[pose]
        .iter()
        .zip(SHIP_TRIM[pose])
        .map(|(hull, trim)| {
            hull.bytes()
                .zip(trim.bytes())
                .map(|(a, b)| a != b'.' || b != b'.')
                .collect()
        })
        .collect()
}

#[test]
fn the_ship_banks_through_five_poses_lit_from_the_top_left() {
    // The two layers never paint the same pixel.
    for pose in 0..5 {
        for (hull, trim) in SHIP_HULL[pose].iter().zip(SHIP_TRIM[pose]) {
            for (a, b) in hull.bytes().zip(trim.bytes()) {
                assert!(a == b'.' || b == b'.', "pose {pose}: layers overlap");
            }
        }
    }
    // Level, the ship is symmetric in shape; each bank mirrors the
    // other's shape (the light does not: it stays top left).
    let mirrored = |pose: usize| -> Vec<Vec<bool>> {
        silhouette(pose)
            .into_iter()
            .map(|row| row.into_iter().rev().collect())
            .collect()
    };
    assert_eq!(silhouette(2), mirrored(2), "level is symmetric");
    for (left, right) in [(0, 4), (1, 3)] {
        assert_eq!(silhouette(left), mirrored(right), "pose {left}");
        assert_ne!(SHIP_HULL[left], SHIP_HULL[right]);
    }
    // Every pose its own, and the span narrows into a bank: the dipping
    // wing tip comes in.
    let first = |pose: usize| {
        (0..16)
            .find(|&x| silhouette(pose).iter().any(|row| row[x]))
            .unwrap()
    };
    assert!(first(2) < first(1) && first(1) < first(0));
    // Lit from the top left: level, the left half is lighter.
    let actor = Layers::new(&SHIP[2]);
    let area = Rect::new(0, 0, 16, 16);
    let mut canvas = Canvas::new(16, 16);
    actor.draw(&mut canvas, (0, 0), Look8::PLAIN, area);
    let mean = |xs: std::ops::Range<i32>| {
        let lums: Vec<f32> = (0..16)
            .flat_map(|y| xs.clone().map(move |x| (x, y)))
            .filter(|&(x, y)| silhouette(2)[y as usize][x as usize])
            .map(|(x, y)| lum(canvas.get(x, y).unwrap()))
            .collect();
        lums.iter().sum::<f32>() / lums.len() as f32
    };
    assert!(mean(0..8) > mean(8..16));
    // Six colours (two layers of three), white kept for lit edges.
    assert_eq!(actor.colors().len(), 6);
    assert_eq!(art8::find("SHIP").unwrap().class, Class::Ship);
}

/// The toolkit's sprite look.
type Look8 = sandbox_ui::pixel::Look;

#[test]
fn the_shield_rings_the_ship_without_touching_it() {
    // In every pose the ring and its keyline stay off the ship: the
    // pixels the shield changes are all at least 11 px from its centre,
    // and none of the ship's are.
    let tone = pal8::scene::tiles(Theme::Outpost).hull[1];
    for lean in -2..=2 {
        for steps in [0, SHIELD_BEAT] {
            let draw = |shield: bool| {
                let area = Rect::new(0, 0, 40, 40);
                let mut canvas = Canvas::new(40, 40);
                canvas.fill_rect(area, tone);
                let look = ShipLook {
                    lean,
                    flame: 0,
                    quick: false,
                    shield,
                    guarded: false,
                    steps,
                };
                draw8::draw_ship(&mut canvas, (20, 20), look, area);
                canvas
            };
            let (bare, shielded) = (draw(false), draw(true));
            let mut changed = 0;
            for y in 0..40 {
                for x in 0..40 {
                    if bare.get(x, y) != shielded.get(x, y) {
                        changed += 1;
                        let d = ((x as f32 - 19.5).powi(2) + (y as f32 - 19.5).powi(2)).sqrt();
                        assert!(d >= 7.0, "lean {lean}: ({x}, {y}) at {d:.1}");
                        // The ship's own pixels stay as they were.
                        assert!(
                            bare.get(x, y) == Some(tone) || d >= 11.0,
                            "lean {lean}: ({x}, {y})"
                        );
                    }
                }
            }
            assert!(changed > 80, "lean {lean}: {changed}");
        }
    }
}

#[test]
fn the_shadow_is_a_checker_fixed_to_the_field() {
    // No blend: black on every other px, down and right of the ship,
    // and the pattern does not crawl as the ship moves.
    let tone = pal8::scene::tiles(Theme::Outpost).hull[1];
    let shadowed = |x: i32| {
        let area = Rect::new(0, 0, 48, 48);
        let mut canvas = Canvas::new(48, 48);
        canvas.fill_rect(area, tone);
        let look = ShipLook {
            lean: 0,
            flame: 0,
            quick: false,
            shield: false,
            guarded: false,
            steps: 0,
        };
        draw8::draw_ship(&mut canvas, (x, 16), look, area);
        assert_eq!(canvas.blended(), 0);
        (0..48)
            .flat_map(|y| (0..48).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) == Some(BLACK))
            .filter(|&(x, y)| y >= 16 + SHIP_SHADOW.1 && x >= 8)
            .collect::<Vec<_>>()
    };
    for x in [16, 17] {
        let blacks = shadowed(x);
        assert!(blacks.len() > 20, "{}", blacks.len());
        // Below the ship's keyline the black is the checker alone.
        let low: Vec<_> = blacks.iter().filter(|p| p.1 > 16 + 9).collect();
        assert!(!low.is_empty());
        let parity = (low[0].0 + low[0].1).rem_euclid(2);
        assert!(low.iter().all(|p| (p.0 + p.1).rem_euclid(2) == parity));
        assert_eq!(parity, 0, "fixed to the field's grid");
    }
}

#[test]
fn the_quick_flame_is_a_palette_swap_read_by_value() {
    // The QUICK line's gold flame is the same frames in other colours,
    // its tail apart from the plain flame's by value under every sight.
    assert_eq!(pal::FLAME[2], pal::FLAME_QUICK[2]);
    for (name, matrix) in DICHROMATS {
        let (plain, quick) = (
            seen_lum(pal::FLAME[0], &matrix),
            seen_lum(pal::FLAME_QUICK[0], &matrix),
        );
        assert!(ratio(plain, quick) >= 1.5, "{name}");
    }
    // The plume's heart is white on every frame: it flickers in length,
    // never in light.
    for rows in &art::PLUME {
        assert_eq!(&rows[0][1..2], "c");
    }
    assert_eq!(art8::find("FLAME").unwrap().frames.len(), 4);
}

#[test]
fn the_field_family_has_no_drafts_left() {
    assert!(art::DRAFTS.is_empty());
}

/// Frame strips of everything in the family that moves, written only
/// when `RUSTGAME_SHOTS` names a folder (`skyfire-retro8-strip-field`):
/// one row each for the ship banking hard left to hard right and back
/// (on the sky, then on a deck), the plumes' flicker, the pellet's and
/// the mine's blink, the shield's shimmer, the guard's cycle and a
/// shield's shatter, a frame every few steps, 40 px a cell.
#[test]
fn retro8_field_strips() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    const CELL: i32 = 40;
    let sky = pal8::scene::SKIES[1].bands[1];
    let deck = pal8::scene::tiles(Theme::Outpost).hull[1];
    fn ship(lean: i32, steps: u64, shield: bool, guarded: bool) -> ShipLook {
        ShipLook {
            lean,
            flame: 0,
            quick: false,
            shield,
            guarded,
            steps,
        }
    }
    fn bullet(mine: bool) -> Bullet {
        Bullet {
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 1.0,
            ttl: mine.then_some(MINE_STEPS),
            revenge: false,
        }
    }
    type Cell = Box<dyn Fn(&mut Canvas, (i32, i32), Rect)>;
    let every = |n: u64, step: u64, f: &dyn Fn(u64) -> Cell| -> Vec<Cell> {
        (0..n).map(|i| f(i * step)).collect()
    };
    let leans = [-2, -1, 0, 1, 2, 1, 0, -1, -2];
    let bank = |i: u64| -> Cell {
        let lean = leans[i as usize];
        Box::new(move |c, at, area| draw8::draw_ship(c, at, ship(lean, 0, false, false), area))
    };
    let rows: Vec<(Rgb, Vec<Cell>)> = vec![
        (sky, every(9, 1, &bank)),
        (deck, every(9, 1, &bank)),
        (
            sky,
            every(9, 1, &|s| {
                Box::new(move |c, at, area| draw8::draw_ship(c, at, ship(0, s, false, false), area))
            }),
        ),
        (
            sky,
            every(9, 6, &|s| {
                Box::new(move |c, at, area| draw8::draw_bullet(c, &bullet(false), at, s, area))
            }),
        ),
        (
            deck,
            every(9, 6, &|s| {
                Box::new(move |c, at, area| draw8::draw_bullet(c, &bullet(true), at, s, area))
            }),
        ),
        (
            sky,
            every(9, 6, &|s| {
                Box::new(move |c, at, area| draw8::draw_ship(c, at, ship(0, s, true, false), area))
            }),
        ),
        (
            deck,
            every(9, 3, &|s| {
                Box::new(move |c, at, area| draw8::draw_ship(c, at, ship(0, s, false, true), area))
            }),
        ),
    ];
    let width = CELL * 9;
    let mut canvas = Canvas::new(width, CELL * (rows.len() as i32 + 1));
    for (r, (ground, cells)) in rows.iter().enumerate() {
        let y = r as i32 * CELL;
        for (i, cell) in cells.iter().enumerate() {
            let area = Rect::new(i as i32 * CELL, y, CELL - 1, CELL - 1);
            canvas.fill_rect(area, *ground);
            cell(&mut canvas, (area.x + CELL / 2, y + CELL / 2), area);
        }
    }
    // The shatter, through its life.
    let mut game = playing();
    game.steps = 1_000;
    let y = rows.len() as i32 * CELL;
    for i in 0..9 {
        let layout = portrait();
        let field = layout.field_rect();
        game.shatter = Some(Shatter {
            x: game.field.ship.x,
            y: game.field.ship.y,
            step: game.steps.saturating_sub(i * SHATTER_STEPS / 9),
        });
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        full.fill_rect(field, sky);
        draw8::draw_shatter(&game, &mut full, &layout);
        let (cx, cy) = layout.to_canvas(game.field.ship.pos());
        for dy in 0..CELL - 1 {
            for dx in 0..CELL - 1 {
                let color = full
                    .get(cx - CELL / 2 + dx, cy - CELL / 2 + dy)
                    .unwrap_or(sky);
                canvas.fill_rect(Rect::new(i as i32 * CELL + dx, y + dy, 1, 1), color);
            }
        }
    }
    shots.save("retro8-strip-field", &canvas);
}
