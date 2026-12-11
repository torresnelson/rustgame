//! Tests of the bosses in the retro 8-bit look: hulls as tiles with
//! their forms as tile swaps, parts in readable states, tints as palette
//! swaps only, flash rates, bullet hues kept off every boss.
//!
//! Owner: F3, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules go here; the registry rules every family shares
//! (`bosses_are_tiles` among them) are in `retro8.rs`.

use super::retro8::family_draws;
use crate::game::draw::boss::BossLook;
use crate::game::draw::retro8::boss::{self as draw8, Timing, part_frame};
use crate::palette::boss_ramps;
use crate::palette::retro8::bosses as pal;
use crate::sprites::hibit_bosses::{Part, Socket};
use crate::sprites::retro8::bosses::{self as art, ACTIVE, BROKEN, OPENING, REST};
use crate::sprites::retro8::{Class, Entry};
use pixelfont::Rect;
use sandbox_ui::Canvas;
use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::{BLACK, DIM, INDIGO, LAVENDER, MAGENTA, MASTER, ORCHID, WHITE};
use skyfire_core::{BossKind, Theme, Tint, Warden};

const HULLS: [&str; 5] = ["SLAB", "BARGE", "SPIRE", "SKIFF", "PICKET"];
const PARTS: [&str; 4] = ["PART_TURRET", "PART_IRIS", "PART_VENT", "PART_BAY"];
const THEMES: [Theme; 3] = [Theme::Outpost, Theme::Refinery, Theme::Fortress];
const TINTS: [Option<Tint>; 4] = [None, Some(Tint::Ember), Some(Tint::Quick), Some(Tint::Gilt)];

#[test]
fn bosses_entries_draw_in_their_boxes() {
    family_draws(art::ALL);
}

/// The colours frame `frame` of `entry` shows, px by px (None: clear).
fn pixels(entry: &Entry, frame: usize) -> Vec<Vec<Option<Rgb>>> {
    let (w, h) = entry.size();
    let mut canvas = Canvas::new(w, h);
    canvas.fill(DIM);
    entry.layers(frame).draw(
        &mut canvas,
        (0, 0),
        sandbox_ui::pixel::Look::PLAIN,
        Rect::new(0, 0, w, h),
    );
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| canvas.get(x, y).filter(|&c| c != DIM))
                .collect()
        })
        .collect()
}

#[test]
fn every_hull_has_its_forms_as_tile_swaps() {
    // A second form and a wreck redraw a few whole tiles of the hull
    // and swap its palette: never new hull art (decision 1, the era's
    // tile swaps). Zone hulls: whole, second form, wreck; wardens:
    // whole, wreck.
    for name in HULLS {
        let e = art::entry(name);
        let zone = !matches!(name, "SKIFF" | "PICKET");
        assert_eq!(e.frames.len(), if zone { 3 } else { 2 }, "{name}");
        let whole = pixels(e, 0);
        let (w, h) = e.size();
        let tiles = (w / 8 * h / 8) as usize;
        for f in 1..e.frames.len() {
            let swapped = pixels(e, f);
            let changed = (0..h / 8)
                .flat_map(|ty| (0..w / 8).map(move |tx| (tx, ty)))
                .filter(|&(tx, ty)| {
                    (0..8).any(|dy| {
                        (0..8).any(|dx| {
                            let (x, y) = ((tx * 8 + dx) as usize, (ty * 8 + dy) as usize);
                            whole[y][x] != swapped[y][x]
                        })
                    })
                })
                .count();
            assert!(
                (2..=tiles / 4).contains(&changed),
                "{name} frame {f}: {changed} of {tiles} tiles swapped"
            );
        }
    }
}

/// The px that differ between two frames, and their box (w, h).
fn difference(a: &[Vec<Option<Rgb>>], b: &[Vec<Option<Rgb>>]) -> (usize, (usize, usize)) {
    let mut n = 0;
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for (y, (ra, rb)) in a.iter().zip(b).enumerate() {
        for (x, (pa, pb)) in ra.iter().zip(rb).enumerate() {
            if pa != pb {
                n += 1;
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
    }
    (
        n,
        if n == 0 {
            (0, 0)
        } else {
            (x1 - x0 + 1, y1 - y0 + 1)
        },
    )
}

#[test]
fn every_part_state_reads_at_three_art_px() {
    // Rest, active and broken differ from each other in a patch at
    // least 3 art px across both ways (quality bar 7), and each opening
    // frame differs from both ends of its move.
    for name in PARTS.into_iter().chain(["VISOR"]) {
        let e = art::entry(name);
        let states: Vec<_> = (0..e.frames.len()).map(|f| pixels(e, f)).collect();
        let pairs = [(REST, ACTIVE), (REST, BROKEN), (ACTIVE, BROKEN)];
        let opening = (3..e.frames.len()).flat_map(|o| [(REST, o), (ACTIVE, o)]);
        for (a, b) in pairs.into_iter().chain(opening) {
            let (n, (w, h)) = difference(&states[a], &states[b]);
            // The visor is a 12 x 4 slot: its states change the whole
            // slot's 2-row inside instead.
            let reads = if name == "VISOR" {
                n >= 8 && w >= 8
            } else {
                n >= 6 && w >= 3 && h >= 3
            };
            assert!(reads, "{name} {a} {b}: {n} px in {w} x {h}");
        }
    }
}

#[test]
fn a_broken_part_reads_as_broken() {
    // A broken part is a black socket: inside its torn ring at least
    // three quarters of the ink is black (the rest its glowing torn
    // edges), a hole of at least 12 px, and none of its working states'
    // light (hot, organ, steel highlights) left.
    for name in PARTS.into_iter().chain(["VISOR"]) {
        let e = art::entry(name);
        let broken = pixels(e, BROKEN);
        let ink: Vec<Rgb> = broken.iter().flatten().flatten().copied().collect();
        let socket = ink.iter().filter(|c| pal::SCORCH.contains(c)).count();
        let black = ink.iter().filter(|&&c| c == BLACK).count();
        assert!(
            black >= 12 && 4 * black >= 3 * socket,
            "{name}: {black} of {socket}"
        );
        for c in pal::HOT.into_iter().chain(pal::ORGAN).chain([pal::TRIM[2]]) {
            assert!(
                c == BLACK || !ink.contains(&c) || pal::SCORCH.contains(&c),
                "{name}"
            );
        }
        for layer in e.frames[BROKEN].iter().skip(1) {
            assert_eq!(layer.palette, pal::SCORCH, "{name}");
        }
    }
}

#[test]
fn tints_are_palette_swaps_only() {
    // A champion is its hull in a tinted armour: the same px inked, the
    // armour layer's colours swapped for three master colours of the
    // same order, and a crest of its tint's shape on its plate.
    for kind in BossKind::ALL {
        for theme in THEMES {
            for zone in [1, skyfire_core::SECOND_FORM_ZONE] {
                let armour = pal::armour(kind, theme, zone);
                for tint in TINTS {
                    let worn = pal::tinted(armour, tint);
                    assert!(worn.iter().all(|c| MASTER.contains(c)));
                    assert!(worn.iter().all(|&c| c != BLACK));
                    let luma = |c: Rgb| 2 * c.0 as u32 + 7 * c.1 as u32 + c.2 as u32;
                    assert!(luma(worn[0]) < luma(worn[1]) && luma(worn[1]) < luma(worn[2]));
                }
            }
        }
    }
    let area = Rect::new(0, 0, 100, 60);
    let inks = boss_ramps::inks(Theme::Outpost, 1);
    for kind in BossKind::ALL {
        let draw = |tint| {
            let mut canvas = Canvas::new(100, 60);
            canvas.fill(DIM);
            let look = BossLook {
                tint,
                ..BossLook::plain(kind, inks, 0)
            };
            let armour = pal::boss(kind, Theme::Outpost);
            draw8::draw(
                &mut canvas,
                (10, 10),
                &look,
                (armour, Timing::default()),
                area,
            );
            canvas
        };
        let plain = draw(None);
        let (hull, _, _) = art::hull(kind);
        let (_, crests) = art::marks(hull.name);
        for tint in TINTS.into_iter().flatten() {
            let tinted = draw(Some(tint));
            for y in 0..60 {
                for x in 0..100 {
                    let on_crest = crests.iter().any(|&(cx, cy)| {
                        (cx + 9..cx + 19).contains(&x) && (cy + 9..cy + 17).contains(&y)
                    });
                    let inked = |c: &Canvas| c.get(x, y) != Some(DIM);
                    if !on_crest {
                        assert_eq!(
                            inked(&plain),
                            inked(&tinted),
                            "{kind:?} {tint:?} ({x}, {y})"
                        );
                    } else if inked(&tinted) {
                        // A crest sits on the plate, never on the sky.
                        assert!(
                            inked(&plain),
                            "{kind:?} {tint:?} crest off its plate ({x}, {y})"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn no_boss_wears_a_bullet_hue() {
    // B4: magenta, orchid, lavender and indigo are enemy bullets' only.
    let reserved = [MAGENTA, ORCHID, LAVENDER, INDIGO];
    let mut all: Vec<Rgb> = Vec::new();
    for e in art::ALL {
        for frame in e.frames {
            for layer in frame.iter() {
                all.extend(layer.palette);
            }
        }
    }
    for kind in BossKind::ALL {
        for theme in THEMES {
            for zone in 1..6 {
                for tint in TINTS {
                    all.extend(pal::tinted(pal::armour(kind, theme, zone), tint));
                }
            }
        }
    }
    all.extend(pal::BURNT_TRIM);
    all.extend(pal::ARMOUR_SPARK);
    all.extend(pal::SOCKET_SPARK);
    all.extend(pal::STRUCK);
    for c in all {
        assert!(MASTER.contains(&c), "{c:?}");
        assert!(!reserved.contains(&c), "{c:?} is a bullet hue");
    }
}

/// Rising edges of `lit` over `steps` steps.
fn rises(steps: u64, lit: impl Fn(u64) -> bool) -> usize {
    (1..steps).filter(|&s| lit(s) && !lit(s - 1)).count()
}

#[test]
fn a_hit_flashes_at_most_three_times_a_second() {
    // Shots land every step for three seconds, on a part and on the
    // rim: the boss lights white at most 3 times a second (WCAG 2.3.1).
    let area = Rect::new(0, 0, 100, 60);
    let inks = boss_ramps::inks(Theme::Outpost, 1);
    for kind in BossKind::ALL {
        for struck in [(0, -14), (-30, 6), (0, 0)] {
            let white = |steps: u64| {
                let look = BossLook {
                    hit: true,
                    struck: Some(struck),
                    open: true,
                    ..BossLook::plain(kind, inks, steps)
                };
                let mut canvas = Canvas::new(100, 60);
                let armour = pal::boss(kind, Theme::Outpost);
                draw8::draw(
                    &mut canvas,
                    (10, 10),
                    &look,
                    (armour, Timing::default()),
                    area,
                );
                (0..60).any(|y| (0..100).any(|x| canvas.get(x, y) == Some(WHITE)))
            };
            let n = rises(180, white);
            assert!(
                (1..=9).contains(&n),
                "{kind:?} {struck:?}: {n} flashes in 3 s"
            );
        }
    }
}

#[test]
fn parts_heat_and_open_under_three_a_second() {
    let inks = boss_ramps::inks(Theme::Outpost, 1);
    let firing = |steps| BossLook {
        firing: true,
        open: true,
        ..BossLook::plain(BossKind::Core, inks, steps)
    };
    let turret = Socket {
        part: Part::Turret,
        at: (0, 0),
        breaks: None,
    };
    let hot = |s| part_frame(&firing(s), Timing::default(), &turret, 0) == ACTIVE;
    let n = rises(180, hot);
    assert!((1..=9).contains(&n), "turret heats {n} times in 3 s");
    // It aims and warms before it fires, and cools after.
    let frames: Vec<usize> = (0..40)
        .map(|s| part_frame(&firing(s), Timing::default(), &turret, 0))
        .collect();
    let first = frames.iter().position(|&f| f == ACTIVE).unwrap();
    let before = frames[..first]
        .iter()
        .rev()
        .take(4)
        .copied()
        .collect::<Vec<_>>();
    assert!(before.contains(&OPENING[0]) || first < 4, "{frames:?}");
    // The core opens through both opening frames once the boss is up.
    let iris = Socket {
        part: Part::Iris,
        at: (0, 0),
        breaks: None,
    };
    let seq: Vec<usize> = (0..20)
        .map(|sway| {
            let timing = Timing {
                sway: Some(sway),
                ..Timing::default()
            };
            part_frame(&firing(100), timing, &iris, 0)
        })
        .collect();
    assert_eq!(seq[0], OPENING[0]);
    let at = |f| seq.iter().position(|&x| x == f).unwrap();
    assert!(at(OPENING[0]) < at(OPENING[1]) && at(OPENING[1]) < at(ACTIVE));
    assert_eq!(*seq.last().unwrap(), ACTIVE);
}

#[test]
fn every_hull_and_part_keeps_the_family_palettes() {
    // Hull layers are the swapped armour or the steel fittings; part
    // layers the armour or one state sub-palette.
    let states = [pal::TRIM, pal::HOT, pal::ORGAN, pal::SCORCH, pal::DOORS];
    for e in art::ALL {
        for frame in e.frames {
            for (i, layer) in frame.iter().enumerate() {
                match e.class {
                    Class::Hull => {
                        assert_eq!(layer.palette, [pal::ARMOUR, pal::TRIM][i], "{}", e.name)
                    }
                    Class::Part if i == 1 => {
                        assert!(states.contains(&layer.palette), "{}", e.name)
                    }
                    _ => {}
                }
            }
        }
    }
    for w in [Warden::Skiff, Warden::Picket] {
        assert_eq!(art::warden(w).class, Class::Hull);
    }
}
