//! The retro 8-bit look's registry tests (`plans/claude/skyfire-retro8.md`,
//! phase 0 step 6), its preview sheets (step 7) and its plays-and-draws
//! check. Every family's `ALL` is walked here, so a phase 1 family that
//! adds an entry is checked without touching this file; its own rules
//! go in its own `retro8_<family>.rs`.

use super::*;
use crate::game::draw::retro8::{self as look8, Look};
use crate::palette::retro8 as pal8;
use crate::sprites::retro8::{self as art8, Class, Entry};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::{BLACK, MASTER};
use skyfire_core::{BossKind, Elite, Family, Item, Node, Pickup, Theme, Tint, Warden};

/// Every registered entry with its family's name.
fn entries() -> Vec<(&'static str, &'static Entry)> {
    art8::families()
        .into_iter()
        .flat_map(|(family, all)| all.iter().map(move |e| (family, e)))
        .collect()
}

#[test]
fn master_stays_small() {
    // Decision 6 (b): the 43 master colours there are, no more.
    assert_eq!(MASTER.len(), 43);
}

#[test]
fn every_family_registers_its_art() {
    for (family, all) in art8::families() {
        // Screens has no sprites of its own until F7 draws them.
        assert!(family == "screens" || !all.is_empty(), "{family}");
    }
    let mut names: Vec<&str> = entries().iter().map(|(_, e)| e.name).collect();
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), count, "two entries share a name");
    for (_, e) in entries() {
        assert!(!e.frames.is_empty(), "{}", e.name);
    }
    for name in art8::drafts() {
        assert!(art8::find(name).is_some(), "draft {name} is not registered");
    }
}

#[test]
fn every_layer_has_three_colours_and_clear() {
    for (family, e) in entries() {
        for (f, frame) in e.frames.iter().enumerate() {
            let actor = sandbox_ui::pixel::Layers::new(frame);
            assert_eq!(actor.check(), Ok(()), "{family} {} frame {f}", e.name);
            for layer in frame.iter() {
                assert!(layer.sprite.letters().len() <= 3, "{}", e.name);
            }
        }
    }
}

#[test]
fn every_actor_keeps_its_layer_budget() {
    for (family, e) in entries() {
        let budget = e.class.budget();
        for (f, frame) in e.frames.iter().enumerate() {
            let actor = sandbox_ui::pixel::Layers::new(frame);
            assert!(
                frame.len() <= budget.layers,
                "{family} {} frame {f}: {} layers, budget {}",
                e.name,
                frame.len(),
                budget.layers
            );
            let colors: Vec<Rgb> = actor.colors().into_iter().filter(|&c| c != BLACK).collect();
            assert!(
                colors.len() <= budget.colors,
                "{family} {} frame {f}: {} colours, budget {}",
                e.name,
                colors.len(),
                budget.colors
            );
        }
    }
}

/// Every sub-palette the retro8 look draws with: the registries' and
/// the palette modules' functions over every case.
fn palettes() -> Vec<(String, Rgb)> {
    let mut all = Vec::new();
    let mut add = |name: String, colors: &[Rgb]| {
        for &c in colors {
            all.push((name.clone(), c));
        }
    };
    for (_, e) in entries() {
        for frame in e.frames {
            for layer in frame.iter() {
                add(e.name.to_owned(), &layer.palette);
            }
        }
    }
    for family in [
        None,
        Some(Family::Fan),
        Some(Family::Ray),
        Some(Family::Hound),
    ] {
        add(format!("shot {family:?}"), &pal8::field::shot(family));
    }
    for p in [
        pal8::field::FLAME_QUICK,
        pal8::field::SHIELD,
        pal8::field::BOLT,
        pal8::field::RAY,
    ] {
        add("field".into(), &p);
    }
    add("guard".into(), &pal8::field::GUARD);
    for kind in KINDS {
        add(format!("{kind:?}"), &pal8::cast::enemy(kind));
    }
    for item in [
        Pickup::Gun(Family::Fan),
        Pickup::Gun(Family::Ray),
        Pickup::Gun(Family::Hound),
        Pickup::Shield,
        Pickup::Bomb,
        Pickup::Scrap,
    ] {
        add(format!("{item:?}"), &pal8::cast::pod(item));
    }
    for quality in 0..4 {
        add("cradle".into(), &pal8::cast::cradle(quality));
    }
    for elite in [Elite::Armoured, Elite::Shielded, Elite::Gunner] {
        add(format!("{elite:?}"), &pal8::cast::elite(elite));
    }
    add(
        "cast".into(),
        &[pal8::cast::ELITE_RIM, pal8::cast::PLATE_RIM],
    );
    add("marked".into(), &pal8::cast::MARKED);
    add("letter".into(), &pal8::cast::LETTER);
    for kind in BossKind::ALL {
        for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
            for zone in 1..5 {
                let armour = pal8::bosses::armour(kind, theme, zone);
                add(format!("{kind:?} {theme:?}"), &armour);
                for tint in [None, Some(Tint::Ember), Some(Tint::Quick), Some(Tint::Gilt)] {
                    add("tint".into(), &pal8::bosses::tinted(armour, tint));
                }
            }
        }
    }
    for p in [
        pal8::bosses::PORT,
        pal8::bosses::FIRE,
        pal8::bosses::STRUCK,
        pal8::bosses::BURNT,
    ] {
        add("bosses".into(), &p);
    }
    for p in [pal8::fx::BLAST_HOT, pal8::fx::BLAST_COOL, pal8::fx::SPARK] {
        add("fx".into(), &p);
    }
    add("fx".into(), &pal8::fx::DEBRIS);
    add("fx".into(), &pal8::fx::SMOKE);
    add("fx".into(), &pal8::fx::BOMB_FLASH);
    for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        let tiles = pal8::scene::tiles(theme);
        add(format!("tiles {theme:?}"), &tiles.hull);
        add(format!("glow {theme:?}"), &tiles.glow);
        add(format!("planet {theme:?}"), &pal8::scene::planet(theme));
    }
    for sky in pal8::scene::SKIES {
        add("sky".into(), &sky.bands);
        add("sky".into(), &[sky.core, sky.edge, sky.far]);
        if let Some((haze, _)) = sky.haze {
            add("haze".into(), &[haze]);
        }
    }
    for item in Item::ALL {
        add(format!("{item:?}"), &pal8::marks::icon(item));
    }
    for node in [
        Node::Normal,
        Node::Hard,
        Node::Nest,
        Node::Treasure,
        Node::Shop,
        Node::Derelict,
        Node::Repair,
        Node::Beacon,
        Node::Boss,
    ] {
        add(format!("{node:?}"), &pal8::marks::node(node));
    }
    let logo = pal8::screens::LOGO;
    add("logo".into(), &logo.rows);
    add("logo".into(), &[logo.outline, logo.shadow]);
    for p in [
        pal8::screens::ITEM_BANNER,
        pal8::screens::SIGN_LIT,
        pal8::screens::SIGN_FOCUS,
        pal8::screens::SIGN_SHUT,
    ] {
        add("screens".into(), &p);
    }
    add("panel".into(), &pal8::screens::PANEL);
    all
}

#[test]
fn every_palette_is_master() {
    // Strictly the 43 (`is_master` would also take hi-bit ramp steps).
    for (name, color) in palettes() {
        assert!(MASTER.contains(&color), "{name}: {color:?} is not master");
    }
}

/// The hit box (art px) an entry stands for, where it has one.
fn hit_box(name: &str) -> Option<(i32, i32)> {
    let px = |(w, h): (f32, f32)| (w.round() as i32, h.round() as i32);
    let kind = KINDS
        .into_iter()
        .find(|k| format!("{k:?}").to_uppercase() == name.trim_end_matches("_LEAD"));
    if let Some(kind) = kind {
        return Some(px(kind.size()));
    }
    let item = skyfire_core::ITEM_SIZE;
    let boss = |kind: BossKind| px(kind.size());
    Some(match name {
        "SHIP" => px((skyfire_core::SHIP_W, skyfire_core::SHIP_H)),
        "GUN_POD" | "ITEM_POD" => px((item, item)),
        "CRADLE" => px((PEDESTAL_SIZE, PEDESTAL_SIZE)),
        "SLAB" => boss(BossKind::Core),
        "BARGE" => boss(BossKind::Carrier),
        "SPIRE" => boss(BossKind::Lancer),
        "SKIFF" => px(Warden::Skiff.size()),
        "PICKET" => px(Warden::Picket.size()),
        // A part's box on its socket (32 x 32 fine at the hi-bit scale).
        "PART_TURRET" | "PART_IRIS" | "PART_VENT" | "PART_BAY" => (16, 16),
        _ => return None,
    })
}

#[test]
fn sprites_match_their_hit_boxes() {
    let mut checked = 0;
    for (_, e) in entries() {
        let Some((w, h)) = hit_box(e.name) else {
            continue;
        };
        checked += 1;
        let size = e.size();
        if e.class == Class::Hull {
            // Whole tiles: the hit box rounded up to 8, its ink inside
            // the hit box.
            let up = |v: i32| (v + 7) / 8 * 8;
            assert_eq!(size, (up(w), up(h)), "{}", e.name);
            for layer in e.frames[0].iter() {
                for (y, row) in layer.sprite.rows.iter().enumerate() {
                    let inked = row.bytes().any(|b| b != b'.');
                    let y = y as i32 + layer.at.1;
                    assert!(!inked || y < h, "{} row {y} below its hit box", e.name);
                }
            }
        } else {
            assert_eq!(size, (w, h), "{}", e.name);
        }
    }
    // The ship, nine kinds and the lead, three pods, five hulls, four
    // parts.
    assert!(checked >= 22, "{checked}");
}

#[test]
fn frames_are_one_size() {
    for (_, e) in entries() {
        let size = e.size();
        for f in 0..e.frames.len() {
            assert_eq!(e.layers(f).size(), size, "{} frame {f}", e.name);
        }
    }
}

#[test]
fn bosses_are_tiles() {
    let hulls: Vec<&Entry> = entries()
        .into_iter()
        .filter(|(_, e)| e.class == Class::Hull)
        .map(|(_, e)| e)
        .collect();
    assert_eq!(hulls.len(), 5);
    for e in hulls {
        for (f, frame) in e.frames.iter().enumerate() {
            let (w, h) = e.layers(f).size();
            assert_eq!((w % 8, h % 8), (0, 0), "{} is {w} x {h}", e.name);
            // At most two tile sub-palettes, and every 8 x 8 cell in one.
            assert!(frame.len() <= 2, "{}", e.name);
            for cy in 0..h / 8 {
                for cx in 0..w / 8 {
                    let inked = |layer: &sandbox_ui::pixel::SpriteLayer| {
                        (0..8).any(|dy| {
                            (0..8).any(|dx| {
                                let (x, y) = (cx * 8 + dx - layer.at.0, cy * 8 + dy - layer.at.1);
                                y >= 0
                                    && x >= 0
                                    && layer.sprite.rows.get(y as usize).is_some_and(|r| {
                                        r.as_bytes().get(x as usize).is_some_and(|&b| b != b'.')
                                    })
                            })
                        })
                    };
                    let palettes = frame.iter().filter(|l| inked(l)).count();
                    assert!(palettes <= 1, "{} tile ({cx}, {cy}) mixes layers", e.name);
                }
            }
        }
    }
}

#[test]
fn every_twin_stands_for_its_own_art() {
    // A hi-bit sprite finds one retro8 twin, of its own frame count.
    for (_, e) in entries() {
        for (i, rows) in e.twin.iter().enumerate() {
            let (found, frame) = art8::twin(rows).expect(e.name);
            assert_eq!((found.name, frame), (e.name, i), "{}", e.name);
        }
    }
}

/// Phase 2's gate (`plans/claude/skyfire-retro8.md`): no script draft
/// is left; the phase 1 families redrew every one by hand.
#[test]
fn no_drafts_left() {
    assert_eq!(art8::drafts(), Vec::<&str>::new());
}

/// Every screen of the screenshot set, drawn in the retro look: at
/// render scale 1, opaque (no blends: decision 3, the plan's
/// `retro8_draws_opaque`), with every hi-bit sprite it meets found as a
/// retro8 twin.
#[test]
fn retro8_draws_every_screen() {
    let screens = std::cell::Cell::new(0);
    let log = draw::log::record(|| {
        look8::forced(Look::Retro8, || {
            screenshot_set(&|name, canvas| {
                assert_eq!(canvas.scale(), 1, "{name}");
                assert_eq!(canvas.fine_size(), canvas.size(), "{name}");
                assert_eq!(canvas.blended(), 0, "{name} blends");
                screens.set(screens.get() + 1);
            });
        });
    });
    assert!(screens.get() > 300, "{}", screens.get());
    let mut missing = log.untwinned.clone();
    missing.sort_unstable();
    missing.dedup();
    assert_eq!(
        missing,
        Vec::<String>::new(),
        "hi-bit art with no retro8 twin"
    );
}

#[test]
fn the_look_is_draw_only_and_retro_by_default() {
    // Phase 2 flipped the default; the browser (no environment) and the
    // desktop draw the retro look unless SKYFIRE_LOOK=hibit.
    let game = Game::new(false, 1, 0);
    assert_eq!(game.look, Look::Retro8);
    assert_eq!(Look::default(), Look::Retro8);
    assert_eq!(Look::HiBit.render_scale(), RENDER_SCALE);
    assert_eq!(Look::Retro8.render_scale(), 1);
    let layout = portrait();
    let retro = playing();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    retro.draw(&mut canvas, &layout);
    assert_eq!(canvas.scale(), 1);
    // The same canvas switches to the hi-bit look and back: the web and
    // desktop displays take a new fine size like a turned phone.
    let mut hibit = playing();
    hibit.look = Look::HiBit;
    hibit.draw(&mut canvas, &layout);
    assert_eq!(canvas.scale(), RENDER_SCALE);
    retro.draw(&mut canvas, &layout);
    assert_eq!(canvas.scale(), 1);
    // Drawing changes nothing the rules see.
    let (mut a, mut b) = (playing(), playing());
    a.look = Look::HiBit;
    for _ in 0..120 {
        let mut c = Canvas::new(layout.size.0, layout.size.1);
        a.draw(&mut c, &layout);
        b.draw(&mut c, &layout);
        a.step(NOTHING);
        b.step(NOTHING);
    }
    assert_eq!(a.field.score, b.field.score);
    assert_eq!(a.field.ship.pos(), b.field.ship.pos());
}

/// A sheet of one family (`retro8_sheets`): each entry on a row, every
/// frame at 1x, then at 4x, then its first frame keyed on each sky band
/// and deck tone.
fn sheet(all: &[Entry]) -> Canvas {
    let grounds: Vec<Rgb> = {
        let mut g: Vec<Rgb> = pal8::scene::SKIES.iter().flat_map(|s| s.bands).collect();
        for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
            g.extend(pal8::scene::tiles(theme).hull);
        }
        g.dedup();
        g
    };
    let row_h = |e: &Entry| e.size().1 * 4 + 6;
    let width = all
        .iter()
        .map(|e| {
            let (w, _) = e.size();
            let n = e.frames.len() as i32;
            n * (w + 2) + n * (4 * w + 4) + grounds.len() as i32 * (w + 4) + 8
        })
        .max()
        .unwrap_or(16)
        .max(16);
    let height = all.iter().map(row_h).sum::<i32>().max(16) + 4;
    let mut canvas = Canvas::new(width, height);
    canvas.fill(master_dim());
    let mut y = 2;
    for e in all {
        let (w, h) = e.size();
        let area = Rect::new(0, 0, width, height);
        let mut x = 2;
        for f in 0..e.frames.len() {
            e.layers(f)
                .draw(&mut canvas, (x, y), look8::Look8::PLAIN, area);
            x += w + 2;
        }
        for f in 0..e.frames.len() {
            e.layers(f)
                .draw(&mut canvas, (x, y), look8::Look8::scaled(4), area);
            x += 4 * w + 4;
        }
        for &ground in &grounds {
            canvas.fill_rect(Rect::new(x - 1, y - 1, w + 2, h + 2), ground);
            e.layers(0)
                .draw_keyed(&mut canvas, (x, y), look8::Look8::PLAIN, BLACK, area);
            x += w + 4;
        }
        y += row_h(e);
    }
    canvas
}

/// The sheet's backing: a mid grey that is no sprite's colour.
fn master_dim() -> Rgb {
    sandbox_ui::pixel::palette::DIM
}

/// `canvas` with every pixel passed through `f`.
fn mapped(canvas: &Canvas, f: impl Fn(Rgb) -> Rgb) -> Canvas {
    let (w, h) = canvas.size();
    let mut out = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            if let Some(c) = canvas.get(x, y) {
                out.fill_rect(Rect::new(x, y, 1, 1), f(c));
            }
        }
    }
    out
}

/// Greyscale by luminance.
fn grey((r, g, b): Rgb) -> Rgb {
    let l = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32).round() as u8;
    (l, l, l)
}

/// Deuteranopia (Machado, Oliveira and Fernandes 2009, severity 1), on
/// the stored values: a preview, not a measurement.
fn deutan((r, g, b): Rgb) -> Rgb {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let c = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    (
        c(0.367_322 * r + 0.860_646 * g - 0.227_968 * b),
        c(0.280_085 * r + 0.672_501 * g + 0.047_413 * b),
        c(-0.011_820 * r + 0.042_940 * g + 0.968_881 * b),
    )
}

/// The preview sheets (phase 0 step 7), written only when
/// `RUSTGAME_SHOTS` names a folder: per family, every sprite at 1x and
/// 4x and on every sky band and deck tone, plus the sheet in greyscale
/// and under deuteranopia (`skyfire-retro8-sheet-<family>[-grey|-deutan]`).
#[test]
fn retro8_sheets() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    for (family, all) in art8::families() {
        if all.is_empty() {
            continue;
        }
        let canvas = sheet(all);
        shots.save(&format!("retro8-sheet-{family}"), &canvas);
        shots.save(
            &format!("retro8-sheet-{family}-grey"),
            &mapped(&canvas, grey),
        );
        shots.save(
            &format!("retro8-sheet-{family}-deutan"),
            &mapped(&canvas, deutan),
        );
    }
}

#[test]
fn the_sheets_draw_every_family() {
    for (family, all) in art8::families() {
        if all.is_empty() {
            continue;
        }
        let canvas = sheet(all);
        let (w, h) = canvas.size();
        let lit = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) != Some(master_dim()))
            .count();
        assert!(lit > 0, "{family}");
        assert_eq!(grey((10, 200, 30)), grey(grey((10, 200, 30))));
        assert_eq!(deutan((0, 0, 0)), (0, 0, 0));
    }
}

#[test]
fn the_kinds_and_the_pods_find_their_entries() {
    for kind in KINDS {
        let e = art8::cast::enemy(kind);
        assert_eq!(e.name, format!("{kind:?}").to_uppercase());
    }
    for kind in BossKind::ALL {
        let (hull, ports, holes) = art8::bosses::hull(kind);
        assert_eq!(hull.class, Class::Hull);
        assert!(!ports.is_empty() && holes.len() >= 3);
        assert_eq!(art8::bosses::mk2(kind).0.frames.len(), 2);
    }
    for warden in [Warden::Skiff, Warden::Picket] {
        assert_eq!(art8::bosses::warden(warden).class, Class::Hull);
    }
}

/// Every entry of `all` draws inside its own box, and something in it
/// (each family's own test file starts from this).
pub(super) fn family_draws(all: &[Entry]) {
    for e in all {
        let (w, h) = e.size();
        for f in 0..e.frames.len() {
            let mut canvas = Canvas::new(w + 4, h + 4);
            let area = Rect::new(0, 0, w + 4, h + 4);
            e.layers(f)
                .draw(&mut canvas, (2, 2), look8::Look8::PLAIN, area);
            let lit: Vec<(i32, i32)> = (0..h + 4)
                .flat_map(|y| (0..w + 4).map(move |x| (x, y)))
                .filter(|&(x, y)| canvas.get(x, y) != Some(BLACK))
                .collect();
            let inside = |&(x, y): &(i32, i32)| (2..w + 2).contains(&x) && (2..h + 2).contains(&y);
            assert!(lit.iter().all(inside), "{} frame {f} draws outside", e.name);
        }
    }
}
