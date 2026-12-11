//! Tests of the cast in the retro 8-bit look: the enemies, the escort
//! and decoy, the pods, letters and scrap, the elite and plate marks.
//!
//! Owner: F2, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (threats 3:1 on every deck tone, kinds apart as silhouettes and
//! under deuteranopia, the bullets' hues kept off, four-beat idles, a
//! lead that only grows, barrels that point where they aim) go here;
//! the registry rules every family shares are in `retro8.rs`.

use super::retro8::family_draws;
use super::*;
use crate::game::draw::retro8::{self as look8, Look};
use crate::palette::retro8 as pal8;
use crate::sprites::retro8::cast as art;
use crate::sprites::retro8::{Class, Entry};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::Layers;
use sandbox_ui::pixel::palette::{
    BLACK, BROWN, CREAM, DIM, GOLD, INDIGO, LAVENDER, MAGENTA, ORCHID, contrast,
};
use skyfire_core::{Elite, Enemy, Pickup, Theme};

#[test]
fn cast_entries_draw_in_their_boxes() {
    family_draws(crate::sprites::retro8::cast::ALL);
}

/// The nine kinds and the leading stacker: the threats.
fn threats() -> Vec<&'static Entry> {
    let mut all: Vec<&Entry> = KINDS.into_iter().map(art::enemy).collect();
    all.push(art::entry("STACKER_LEAD"));
    all
}

/// `actor` painted on a backing no cast sprite uses ([`DIM`]): a grid
/// of its top colours, `None` where it is clear.
fn painted(actor: Layers<'_>) -> Vec<Vec<Option<Rgb>>> {
    let (w, h) = actor.size();
    let mut canvas = Canvas::new(w, h);
    canvas.fill(DIM);
    actor.draw(
        &mut canvas,
        (0, 0),
        look8::Look8::PLAIN,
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

/// The colour an actor shows most, black aside (black is its keyline's
/// colour, so it counts as keyline): its body.
fn body(actor: Layers<'_>) -> Rgb {
    let mut counts: Vec<(Rgb, usize)> = Vec::new();
    for c in painted(actor).into_iter().flatten().flatten() {
        if c == BLACK {
            continue;
        }
        match counts.iter_mut().find(|(k, _)| *k == c) {
            Some((_, n)) => *n += 1,
            None => counts.push((c, 1)),
        }
    }
    counts.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    counts[0].0
}

/// Every tone a threat flies over: each station's hull tones and every
/// band of every sky (F5's palettes, read as they are).
fn grounds() -> Vec<Rgb> {
    let mut all: Vec<Rgb> = pal8::scene::SKIES.iter().flat_map(|s| s.bands).collect();
    for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        all.extend(pal8::scene::tiles(theme).hull);
    }
    all.sort_unstable();
    all.dedup();
    all
}

#[test]
fn threats_stand_out_on_every_deck_tone() {
    // Where the black keyline cannot reach 3:1 (a dark deck or sky),
    // the body must; a carrier's gold body too.
    for e in threats() {
        for f in 0..e.frames.len() {
            let actor = e.layers(f);
            for (look, color) in [("body", body(actor)), ("marked", pal8::cast::MARKED[1])] {
                for ground in grounds() {
                    let best = contrast(color, ground).max(contrast(BLACK, ground));
                    assert!(
                        best >= 3.0,
                        "{} frame {f} {look} {color:?} on {ground:?}: {best:.2}",
                        e.name
                    );
                }
            }
        }
    }
}

/// The inked cells of `entry`'s first frame, centred in a `w` x `h`
/// box.
fn silhouette(entry: &Entry, (w, h): (i32, i32)) -> Vec<(i32, i32)> {
    let grid = painted(entry.layers(0));
    let (sw, sh) = entry.size();
    let (ox, oy) = ((w - sw) / 2, (h - sh) / 2);
    let mut cells = Vec::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            if c.is_some() {
                cells.push((x as i32 + ox, y as i32 + oy));
            }
        }
    }
    cells
}

#[test]
fn kinds_are_apart_as_silhouettes() {
    // Black shapes on white (the silhouette sheet): no two kinds share
    // more than two thirds of their union, centred on each other.
    let kinds: Vec<&Entry> = KINDS.into_iter().map(art::enemy).collect();
    let w = kinds.iter().map(|e| e.size().0).max().unwrap_or(0);
    let h = kinds.iter().map(|e| e.size().1).max().unwrap_or(0);
    for (i, a) in kinds.iter().enumerate() {
        for b in &kinds[i + 1..] {
            let (sa, sb) = (silhouette(a, (w, h)), silhouette(b, (w, h)));
            let both = sa.iter().filter(|c| sb.contains(c)).count();
            let either = sa.len() + sb.len() - both;
            let overlap = both as f32 / either as f32;
            assert!(overlap < 0.67, "{} and {}: {overlap:.2}", a.name, b.name);
        }
    }
}

/// Deuteranopia (Machado, Oliveira and Fernandes 2009, severity 1).
fn deutan((r, g, b): Rgb) -> Rgb {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let c = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    (
        c(0.367_322 * r + 0.860_646 * g - 0.227_968 * b),
        c(0.280_085 * r + 0.672_501 * g + 0.047_413 * b),
        c(-0.011_820 * r + 0.042_940 * g + 0.968_881 * b),
    )
}

#[test]
fn darts_and_sweepers_stay_apart_under_deuteranopia() {
    // The round 17 risk: crimson and green collapse to olive. Their
    // bodies must still differ by value (dark dart, light sweeper) on
    // every beat, and their shapes by more than a third.
    let (dart, sweeper) = (art::enemy(Kind::Dart), art::enemy(Kind::Sweeper));
    for f in 0..4 {
        let (d, s) = (body(dart.layers(f)), body(sweeper.layers(f)));
        let apart = contrast(deutan(d), deutan(s));
        assert!(apart >= 3.0, "beat {f}: {apart:.2}");
        assert!(luminance(deutan(d)) < luminance(deutan(s)));
    }
    let size = dart.size();
    assert_eq!(size, sweeper.size());
    let (sd, ss) = (silhouette(dart, size), silhouette(sweeper, size));
    let both = sd.iter().filter(|c| ss.contains(c)).count();
    assert!((both as f32) < 0.67 * (sd.len() + ss.len() - both) as f32);
}

fn luminance(c: Rgb) -> f32 {
    sandbox_ui::pixel::palette::luminance(c)
}

/// Every colour the cast family draws with: its registry and its
/// overlays.
fn cast_colors() -> Vec<(String, Rgb)> {
    let mut all = Vec::new();
    for e in art::ALL {
        for f in 0..e.frames.len() {
            for c in e.layers(f).colors() {
                all.push((e.name.to_owned(), c));
            }
        }
    }
    for kind in KINDS {
        for c in pal8::cast::enemy(kind)
            .into_iter()
            .chain(pal8::cast::part(kind))
        {
            all.push((format!("{kind:?}"), c));
        }
    }
    for c in [pal8::cast::ELITE_RIM, pal8::cast::PLATE_RIM] {
        all.push(("rims".to_owned(), c));
    }
    for c in pal8::cast::MARKED
        .into_iter()
        .chain(pal8::cast::STACKER_LEAD)
    {
        all.push(("marks".to_owned(), c));
    }
    for elite in [Elite::Armoured, Elite::Shielded, Elite::Gunner] {
        for c in pal8::cast::elite(elite) {
            all.push((format!("{elite:?}"), c));
        }
    }
    for quality in 0..4 {
        for c in pal8::cast::cradle(quality) {
            all.push(("cradle".to_owned(), c));
        }
    }
    all
}

#[test]
fn the_cast_keeps_off_the_bullet_hues() {
    // Rule B4: magenta, orchid, lavender and indigo are enemy bullets'
    // alone (the hunter and the elite rim wore them before).
    for (name, color) in cast_colors() {
        assert!(
            ![MAGENTA, ORCHID, LAVENDER, INDIGO].contains(&color),
            "{name}: {color:?}"
        );
    }
}

#[test]
fn no_enemy_body_is_gold_like_a_carrier() {
    // A carrier's body turns gold: no kind's body may already be in the
    // carrier's colours, nor in gold.
    for kind in KINDS {
        let body = pal8::cast::enemy(kind)[1];
        assert!(!pal8::cast::MARKED.contains(&body), "{kind:?}");
        assert_ne!(body, GOLD, "{kind:?}");
    }
    assert_eq!(pal8::cast::MARKED[1], GOLD);
    assert!(![BROWN, CREAM].contains(&pal8::cast::MARKED[0]));
}

#[test]
fn every_kind_idles_on_four_beats_in_one_shape() {
    for e in KINDS.into_iter().map(art::enemy) {
        assert_eq!(e.frames.len(), art::IDLE_BEATS, "{}", e.name);
        let grids: Vec<_> = (0..4).map(|f| painted(e.layers(f))).collect();
        for f in 0..4 {
            // Each beat moves something...
            assert_ne!(grids[f], grids[(f + 1) % 4], "{} beat {f}", e.name);
            // ... but the body holds still: nine in ten cells keep their
            // ink or their clear.
            let cells = grids[0].iter().flatten().count();
            let same = grids[0]
                .iter()
                .flatten()
                .zip(grids[f].iter().flatten())
                .filter(|(a, b)| a.is_some() == b.is_some())
                .count();
            assert!(same * 10 >= cells * 9, "{} beat {f}", e.name);
        }
    }
    // Beats change at most every `IDLE_HOLD` steps, offset by x.
    let beats: Vec<usize> = (0..64).map(|s| look8::cast::idle(s, 37.0)).collect();
    let changes = beats.windows(2).filter(|w| w[0] != w[1]).count();
    let most = 64 / art::IDLE_HOLD as usize;
    assert!((most - 1..=most).contains(&changes), "{changes}");
    // Two enemies a few px apart keep different beats.
    assert_ne!(look8::cast::idle(0, 40.0), look8::cast::idle(0, 48.0));
}

#[test]
fn the_lead_only_grows() {
    // A stacker's tell brightens stage by stage, never back.
    let lead = art::entry("STACKER_LEAD");
    assert_eq!(lead.frames.len(), 3);
    let heat = |f: usize| {
        painted(lead.layers(f))
            .into_iter()
            .flatten()
            .flatten()
            .map(|c| luminance(c) as u32)
            .sum::<u32>()
    };
    assert!(heat(0) > heat_of(art::enemy(Kind::Stacker)));
    assert!(heat(0) < heat(1) && heat(1) < heat(2));
    let stages: Vec<usize> = (0..=skyfire_core::STACK_LEAD)
        .rev()
        .map(crate::game::draw::cast::lead_stage)
        .collect();
    assert!(stages.windows(2).all(|w| w[0] <= w[1]));
    assert_eq!((stages[0], stages[stages.len() - 1]), (0, 2));
}

fn heat_of(e: &Entry) -> u32 {
    (0..e.frames.len())
        .map(|f| {
            painted(e.layers(f))
                .into_iter()
                .flatten()
                .flatten()
                .map(|c| luminance(c) as u32)
                .sum::<u32>()
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn barrels_point_where_the_turret_aims() {
    // Sixteen headings from five drawn ones: the drawn muzzle (its
    // furthest inked cell from the centre) lies within 15 degrees of
    // every aim.
    let barrel = art::entry("TURRET_BARREL");
    assert_eq!(barrel.size(), (art::BARREL_BOX, art::BARREL_BOX));
    for step in 0..64 {
        let a = step as f32 * std::f32::consts::TAU / 64.0;
        let (dx, dy) = (a.sin(), a.cos());
        let (frame, flip_x, flip_y) = art::barrel(dx, dy);
        let grid = painted(barrel.layers(frame));
        let half = art::BARREL_BOX as f32 / 2.0;
        let tip = grid
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter(|(_, c)| c.is_some())
                    .map(move |(x, _)| (x as f32 + 0.5 - half, y as f32 + 0.5 - half))
            })
            .max_by(|p, q| p.0.hypot(p.1).total_cmp(&q.0.hypot(q.1)))
            .expect("inked");
        let tip = (
            if flip_x { -tip.0 } else { tip.0 },
            if flip_y { -tip.1 } else { tip.1 },
        );
        let off = (tip.0.atan2(tip.1) - dx.atan2(dy)).abs();
        let off = off.min(std::f32::consts::TAU - off).to_degrees();
        assert!(off <= 15.0, "aim {step}/64: muzzle {off:.1} degrees off");
    }
}

#[test]
fn marks_are_readable() {
    // Rule 7: what the player must read is at least 3 px across.
    for letter in art::POD_LETTERS {
        assert_eq!(sandbox_ui::pixel::Sprite::new(&letter).size(), (5, 7));
    }
    let pips: Vec<&Entry> = [Elite::Armoured, Elite::Shielded, Elite::Gunner]
        .into_iter()
        .map(art::pip)
        .collect();
    for (i, pip) in pips.iter().enumerate() {
        assert_eq!(pip.size(), (5, 5), "{}", pip.name);
        // Apart by shape, not by colour alone.
        for other in &pips[i + 1..] {
            let (a, b) = (silhouette(pip, (5, 5)), silhouette(other, (5, 5)));
            assert_ne!(a, b, "{} and {}", pip.name, other.name);
        }
    }
    const { assert!(draw::SPITE_CORE >= 3) };
    // A pod's letter sits on its face, inside the pod.
    for pod in [&art::GUN_POD[0], &art::ITEM_POD[0]] {
        let (lx, ly) = art::LETTER_AT;
        for y in ly..ly + 7 {
            for x in lx..lx + 5 {
                assert_ne!(pod[y as usize].as_bytes()[x as usize], b'.');
            }
        }
    }
}

#[test]
fn no_item_is_round_and_small() {
    // Rule B3: round and small means a bullet. The S and B capsule is
    // squared: its corners cut by two cells at most.
    let pod = &art::ITEM_POD[0];
    let inked = |x: usize, y: usize| pod[y].as_bytes()[x] != b'.';
    let w = pod[0].len();
    let h = pod.len();
    // Every edge runs flat over at least two thirds of its length.
    assert!((0..w).filter(|&x| inked(x, 0)).count() * 3 >= w * 2);
    assert!((0..h).filter(|&y| inked(0, y)).count() * 3 >= h * 2);
}

/// One enemy of `kind` alone on the retro8 field, drawn at `steps`.
fn alone(kind: Kind, steps: u64, edit: impl Fn(&mut Enemy)) -> (Canvas, Enemy, Layout) {
    let layout = landscape();
    let mut game = playing();
    game.banners.live = None;
    game.field.spawn(Wave::Column { x: 120.0, count: 1 }, None);
    game.field.step(NOTHING);
    let enemy = &mut game.field.enemies[0];
    enemy.kind = kind;
    enemy.y = 100.0;
    edit(enemy);
    game.steps = steps;
    let enemy = game.field.enemies[0];
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    look8::forced(Look::Retro8, || game.draw(&mut canvas, &layout));
    (canvas, enemy, layout)
}

/// The colours drawn inside `enemy`'s box.
fn colors_in(canvas: &Canvas, layout: &Layout, enemy: &Enemy) -> Vec<Rgb> {
    let rect = enemy.rect();
    let (x0, y0) = layout.to_canvas((rect.x, rect.y));
    let mut all = Vec::new();
    for y in y0..y0 + rect.h as i32 {
        for x in x0..x0 + rect.w as i32 {
            if let Some(c) = canvas.get(x, y)
                && !all.contains(&c)
            {
                all.push(c);
            }
        }
    }
    all
}

#[test]
fn a_carrier_wears_gold_on_its_body_and_keeps_its_canopy() {
    let plain = |e: &mut Enemy| e.carries = None;
    let marked = |e: &mut Enemy| e.carries = Some(Pickup::Shield);
    let (canvas, dart, layout) = alone(Kind::Dart, 0, plain);
    let colors = colors_in(&canvas, &layout, &dart);
    assert!(colors.contains(&pal8::cast::DART[1]));
    let (canvas, dart, layout) = alone(Kind::Dart, 0, marked);
    let colors = colors_in(&canvas, &layout, &dart);
    assert!(colors.contains(&pal8::cast::MARKED[1]), "{colors:?}");
    assert!(!colors.contains(&pal8::cast::DART[1]), "{colors:?}");
    // The engine's white heat is the second layer's: it stays.
    assert!(colors.contains(&pal8::cast::DART_LIT[2]), "{colors:?}");
}

#[test]
fn a_turret_draws_its_barrel_towards_its_aim() {
    // The ship waits below the turret: the barrel points down, out of
    // the dome's box by two px.
    let (canvas, turret, layout) = alone(Kind::Turret, 0, |_| {});
    let rect = turret.rect();
    let (x0, y0) = layout.to_canvas((rect.x, rect.y));
    let below = (y0 + rect.h as i32..y0 + rect.h as i32 + 2)
        .flat_map(|y| (x0 + 7..x0 + 9).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            canvas
                .get(x, y)
                .is_some_and(|c| pal8::cast::TURRET_RING.contains(&c) && c != BLACK)
        })
        .count();
    assert!(below >= 2, "{below}");
}

#[test]
fn an_elite_shows_its_pip_and_rim() {
    let (canvas, dart, layout) = alone(Kind::Dart, 0, |e| e.elite = Some(Elite::Gunner));
    let rect = dart.rect();
    let (x0, y0) = layout.to_canvas((rect.x, rect.y));
    // The rim: silver just outside the keyline somewhere round it.
    let rim = (y0 - 2..y0 + rect.h as i32 + 2)
        .flat_map(|y| (x0 - 2..x0 + rect.w as i32 + 2).map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.get(x, y) == Some(pal8::cast::ELITE_RIM))
        .count();
    assert!(rim > 10, "{rim}");
    // The gunner's pip: its red cross at the top right.
    let pip = (x0 + rect.w as i32 - 3, y0 - 2);
    let red = (0..5)
        .flat_map(|dy| (0..5).map(move |dx| (pip.0 + dx, pip.1 + dy)))
        .filter(|&(x, y)| canvas.get(x, y) == Some(pal8::cast::elite(Elite::Gunner)[1]))
        .count();
    assert!(red >= 3, "{red}");
}

#[test]
fn the_cast_classes_hold() {
    // Kinds are small or big by size; the pods are pickups.
    for e in KINDS.into_iter().map(art::enemy) {
        let (w, h) = e.size();
        let class = if w * h > 16 * 16 {
            Class::Big
        } else {
            Class::Small
        };
        assert_eq!(e.class, class, "{}", e.name);
    }
    for name in ["GUN_POD", "ITEM_POD", "SCRAP", "CRADLE", "EXIT_BEACON"] {
        assert_eq!(art::entry(name).class, Class::Pickup, "{name}");
    }
}

#[test]
fn the_cradle_draws_in_its_quality_colour() {
    for quality in 1..4u8 {
        let mut canvas = Canvas::new(20, 20);
        let area = Rect::new(0, 0, 20, 20);
        look8::cast::draw_cradle(&mut canvas, quality, (10, 10), area);
        let light = pal8::cast::cradle(quality)[2];
        let lit = (0..20)
            .flat_map(|y| (0..20).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) == Some(light))
            .count();
        assert!(lit >= 4, "quality {quality}: {lit}");
    }
}

/// The cast's own sheets, written only when `RUSTGAME_SHOTS` names a
/// folder: the silhouette sheet (each threat's first beat, black on
/// white, at 1x and 4x) and a frame strip of everything that moves
/// (each beat at 4x, keyed, on the calm sky).
#[test]
fn retro8_cast_sheets() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let mut kinds: Vec<&Entry> = threats();
    kinds.push(art::entry("TURRET_BARREL"));
    let width: i32 = kinds.iter().map(|e| e.size().0 * 5 + 12).sum::<i32>() + 4;
    let height = kinds.iter().map(|e| e.size().1).max().unwrap_or(0) * 4 + 8;
    let mut canvas = Canvas::new(width, height);
    canvas.fill(sandbox_ui::pixel::palette::WHITE);
    let area = Rect::new(0, 0, width, height);
    let mut x = 2;
    let black = |_, _| [BLACK; 3];
    for e in &kinds {
        let (w, _) = e.size();
        let actor = e.layers(0);
        actor.draw_swapped(&mut canvas, (x, 2), look8::Look8::PLAIN, None, black, area);
        x += w + 4;
        let big = look8::Look8::scaled(4);
        actor.draw_swapped(&mut canvas, (x, 2), big, None, black, area);
        x += w * 4 + 8;
    }
    shots.save("retro8-sheet-cast-silhouettes", &canvas);
    let all: Vec<&Entry> = art::ALL.iter().filter(|e| e.frames.len() > 1).collect();
    let width = all
        .iter()
        .map(|e| (e.size().0 * 4 + 8) * e.frames.len() as i32)
        .max()
        .unwrap_or(0)
        + 8;
    let height: i32 = all.iter().map(|e| e.size().1 * 4 + 8).sum::<i32>() + 8;
    let mut canvas = Canvas::new(width, height);
    canvas.fill(pal8::scene::SKIES[0].bands[0]);
    let area = Rect::new(0, 0, width, height);
    let mut y = 4;
    for e in all {
        let (w, h) = e.size();
        for f in 0..e.frames.len() {
            let at = (4 + f as i32 * (w * 4 + 8), y);
            e.layers(f)
                .draw_keyed(&mut canvas, at, look8::Look8::scaled(4), BLACK, area);
        }
        y += h * 4 + 8;
    }
    shots.save("retro8-sheet-cast-strips", &canvas);
}
