use super::*;
use crate::canvas::Rgb;
use crate::pixel::blast::{Blast, Burst, FIRE};
use crate::pixel::palette::{BLACK, MASTER};

/// FNV-1a over a canvas's pixels: a short fingerprint of a drawing.
fn fingerprint(canvas: &Canvas) -> u64 {
    canvas.pixels().iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Every pixel that is not the black ground.
fn lit(canvas: &Canvas) -> Vec<(i32, i32)> {
    let (w, h) = canvas.size();
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.get(x, y) != Some(BLACK))
        .collect()
}

#[test]
fn every_frame_is_well_formed_and_fits_its_box() {
    for size in BlastSize::ALL {
        let frames = size.frames();
        assert_eq!(frames.len(), size.holds().len(), "{size:?}");
        for (i, parts) in frames.iter().enumerate() {
            assert!((1..=MAX_PARTS).contains(&parts.len()), "{size:?} {i}");
            let (layers, n) = size.layers(i, &RETRO_FIRE);
            let actor = Layers::new(&layers[..n]);
            assert_eq!(actor.check(), Ok(()), "{size:?} {i}");
            // The body fills the box; a top layer stays inside it.
            assert_eq!(actor.size(), size.size(), "{size:?} {i}");
            assert_eq!(Sprite::new(parts[0].rows).size(), size.size());
        }
        // The star alone, then the smoke alone.
        assert_eq!(frames[0][0].tone, Tone::Flash);
        assert_eq!(frames[frames.len() - 1].len(), 1);
        assert_eq!(frames[frames.len() - 1][0].tone, Tone::Smoke);
    }
    for rows in &DEBRIS {
        assert_eq!(Sprite::new(rows).check(), Ok(()));
    }
    for rows in &SPARK {
        assert_eq!(Sprite::new(rows).check(), Ok(()));
    }
    for rows in &PUFF {
        assert_eq!(Sprite::new(rows).check(), Ok(()));
    }
}

#[test]
fn frames_run_in_order_and_end() {
    for size in BlastSize::ALL {
        let last = size.frames().len() - 1;
        for steps in [6, 20, 37, 80] {
            let frames: Vec<Option<usize>> = (0..=steps).map(|a| size.frame(a, steps)).collect();
            assert_eq!(frames[0], Some(0), "{size:?} {steps}");
            assert_eq!(frames[steps as usize - 1], Some(last), "{size:?} {steps}");
            assert_eq!(frames[steps as usize], None);
            assert!(frames.windows(2).all(|w| w[1].is_none() || w[0] <= w[1]));
        }
        // A long enough life shows every frame.
        let seen: Vec<usize> = (0..80).filter_map(|a| size.frame(a, 80)).collect();
        assert!((0..=last).all(|f| seen.contains(&f)), "{size:?}");
    }
}

#[test]
fn retro_fire_is_master_colours() {
    let t = RETRO_FIRE;
    for p in [t.flash, t.hot, t.cool, t.smoke, t.debris, t.debris_cool] {
        assert!(p.iter().all(|c| MASTER.contains(c)), "{p:?}");
    }
}

#[test]
fn sized_blasts_draw_inside_the_area_the_same_every_time_and_end() {
    let area = Rect::new(20, 20, 40, 40);
    for size in BlastSize::ALL {
        let mut drew = false;
        for age in 0..60 {
            let draw = || {
                let mut canvas = Canvas::new(80, 80);
                draw_sized(&mut canvas, size, &RETRO_FIRE, (40, 40), (age, 60), 9, area);
                canvas
            };
            let canvas = draw();
            assert_eq!(canvas, draw(), "{size:?} {age}");
            let lit = lit(&canvas);
            drew |= !lit.is_empty();
            assert!(
                lit.iter()
                    .all(|&(x, y)| (20..60).contains(&x) && (20..60).contains(&y)),
                "{size:?} {age}"
            );
        }
        assert!(drew, "{size:?}");
        let mut canvas = Canvas::new(80, 80);
        draw_sized(&mut canvas, size, &RETRO_FIRE, (40, 40), (60, 60), 9, area);
        assert_eq!(canvas, Canvas::new(80, 80), "{size:?}");
    }
}

#[test]
fn a_sized_blast_moves_with_a_shaken_field() {
    // Arena's gap: a blast on a shaken field is drawn at the field's
    // offset, the same picture moved, without the caller shifting it.
    const SIDE: i32 = 200;
    let area = Rect::new(0, 0, SIDE, SIDE);
    for size in BlastSize::ALL {
        for age in [0, 6, 14, 30] {
            let blast = SizedBlast {
                size,
                tones: &RETRO_FIRE,
                centre: (100, 100),
                life: (age, 48),
                seed: 7,
            };
            let mut still = Canvas::new(SIDE, SIDE);
            draw_sized(
                &mut still,
                size,
                &RETRO_FIRE,
                (100, 100),
                (age, 48),
                7,
                area,
            );
            for (dx, dy) in [(0, 0), (3, -2), (-1, 3)] {
                let mut moved = Canvas::new(SIDE, SIDE);
                blast.draw_offset(&mut moved, (dx, dy), area);
                for y in 8..SIDE - 8 {
                    for x in 8..SIDE - 8 {
                        let (a, b) = (still.get(x, y), moved.get(x + dx, y + dy));
                        assert_eq!(a, b, "{size:?} {age} ({dx}, {dy}) at ({x}, {y})");
                    }
                }
            }
        }
    }
}

#[test]
fn a_sized_blast_takes_the_callers_tones() {
    let area = Rect::new(0, 0, 64, 64);
    let ice = BlastTones {
        flash: [
            crate::pixel::palette::SKY,
            crate::pixel::palette::SILVER,
            WHITE,
        ],
        ..RETRO_FIRE
    };
    let mut fire = Canvas::new(64, 64);
    let mut cold = Canvas::new(64, 64);
    draw_sized(
        &mut fire,
        BlastSize::Large,
        &RETRO_FIRE,
        (32, 32),
        (0, 40),
        3,
        area,
    );
    draw_sized(
        &mut cold,
        BlastSize::Large,
        &ice,
        (32, 32),
        (0, 40),
        3,
        area,
    );
    let colours = |c: &Canvas| -> Vec<Rgb> {
        let mut v: Vec<Rgb> = lit(c).iter().filter_map(|&(x, y)| c.get(x, y)).collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    assert!(colours(&fire).contains(&GOLD));
    assert!(!colours(&cold).contains(&GOLD));
    assert!(colours(&cold).contains(&crate::pixel::palette::SKY));
}

/// Fingerprints of every size at every age, seed 5, in [`RETRO_FIRE`]:
/// pinned from a run checked pixel for pixel against Skyfire's
/// `fx::burst` (a throwaway probe in its tests), so Skyfire can draw its
/// blasts from here with no pixel changed.
#[test]
fn sized_blasts_draw_as_skyfires() {
    let area = Rect::new(0, 0, 96, 96);
    let mut all = 0xcbf2_9ce4_8422_2325u64;
    for size in BlastSize::ALL {
        for age in 0..48 {
            let mut canvas = Canvas::new(96, 96);
            draw_sized(&mut canvas, size, &RETRO_FIRE, (48, 48), (age, 48), 5, area);
            all = (all ^ fingerprint(&canvas)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    assert_eq!(all, SKYFIRE_PRINT, "{all:#x}");
}

const SKYFIRE_PRINT: u64 = 0x841c_4d5b_a354_44d9;

/// The five-frame blast every current game draws, pinned before the
/// sized blasts were added: it must stay as it was.
#[test]
fn the_five_frame_blast_draws_as_before() {
    let area = Rect::new(0, 0, 96, 96);
    let mut all = 0xcbf2_9ce4_8422_2325u64;
    for scale in [1, 2] {
        for age in 0..24 {
            let mut canvas = Canvas::new(96, 96);
            let burst = Burst {
                center: (48, 48),
                age,
                steps: 22,
                scale,
                speed: 1.3,
                seed: 7,
            };
            FIRE.draw(&mut canvas, burst, area);
            assert_eq!(Blast::frame(age, 22).is_none(), lit(&canvas).is_empty());
            all = (all ^ fingerprint(&canvas)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    assert_eq!(all, FIVE_FRAME_PRINT, "{all:#x}");
}

const FIVE_FRAME_PRINT: u64 = 0xd483_e025_6748_b441;
