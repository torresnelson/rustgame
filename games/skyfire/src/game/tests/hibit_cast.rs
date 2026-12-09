//! The hi-bit cast (`plans/claude/ui/skyfire-hibit-look.md`, sections 4,
//! 5 and 9): every redrawn enemy, pickup and icon keeps its colour
//! budget, its size (`RENDER_SCALE` times its hit box), off the enemy
//! bullets' hues, and stands off every deck and sky it flies over.

use super::*;
use crate::palette::cast_ramps;
use sandbox_ui::pixel::fine::{Art, RampSprite, ink};
use sandbox_ui::pixel::palette::{BLACK, contrast};
use sandbox_ui::pixel::ramp::{self, Inks};

/// A sprite's class (section 4) and its colour budget, clear and the
/// keyline not counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    /// Darts, sweepers, hunters, mines, drones, the decoy: 10.
    Small,
    /// Gunships, freighters, turrets, layers: 13.
    Big,
    /// Pods and scrap: 8, the letter apart.
    Pickup,
}

impl Class {
    fn budget(self) -> usize {
        match self {
            Class::Small => 10,
            Class::Big => 13,
            Class::Pickup => 8,
        }
    }
}

/// One redrawn sprite: its name, class, frames, inks and hit box (logical
/// px).
struct Cast {
    name: String,
    class: Class,
    frames: Vec<RampSprite<'static>>,
    inks: Inks,
    size: (f32, f32),
    /// An enemy (which may also fly marked, in gold).
    enemy: bool,
}

/// Every hi-bit cast sprite so far.
fn cast() -> Vec<Cast> {
    let mut all = Vec::new();
    for kind in KINDS {
        let (frames, inks) = draw::enemy_cast(kind);
        let class = match kind {
            Kind::Gunship | Kind::Freighter | Kind::Turret | Kind::Layer => Class::Big,
            _ => Class::Small,
        };
        all.push(Cast {
            name: format!("{kind:?}"),
            class,
            frames: frames.to_vec(),
            inks,
            size: kind.size(),
            enemy: true,
        });
    }
    // A mine is drawn like a pellet: centred, a little over its hit
    // circle (6 x 6 field pixels).
    all.push(Cast {
        name: "mine".into(),
        class: Class::Small,
        frames: crate::sprites::hibit_cast::MINE
            .iter()
            .map(|f| RampSprite::new(f))
            .collect(),
        inks: cast_ramps::MINE,
        size: (6.0, 6.0),
        enemy: false,
    });
    for item in [
        Pickup::Gun(skyfire_core::Family::Fan),
        Pickup::Gun(skyfire_core::Family::Ray),
        Pickup::Gun(skyfire_core::Family::Hound),
        Pickup::Shield,
        Pickup::Bomb,
        Pickup::Scrap,
    ] {
        let (frames, inks) = draw::item_art(item);
        let size = if item == Pickup::Scrap {
            // Scrap is small, centred on its drop.
            (6.0, 6.0)
        } else {
            (ITEM_SIZE, ITEM_SIZE)
        };
        all.push(Cast {
            name: format!("{item:?}"),
            class: Class::Pickup,
            frames: frames.to_vec(),
            inks,
            size,
            enemy: false,
        });
    }
    for item in Item::ALL {
        let (rows, inks) = draw::item_icon(item);
        all.push(Cast {
            name: format!("icon {item:?}"),
            class: Class::Pickup,
            frames: vec![RampSprite::new(rows)],
            inks,
            size: (ITEM_SIZE, ITEM_SIZE),
            enemy: false,
        });
    }
    for (name, frames, inks) in [
        (
            "life",
            vec![RampSprite::new(&crate::sprites::hibit_cast::LIFE_ICON)],
            cast_ramps::LIFE,
        ),
        (
            "bomb",
            vec![RampSprite::new(&crate::sprites::hibit_cast::BOMB_ICON)],
            cast_ramps::POD_BOMB,
        ),
        (
            "shield",
            vec![RampSprite::new(&crate::sprites::hibit_cast::SHIELD_ICON[0])],
            cast_ramps::POD_SHIELD,
        ),
    ] {
        all.push(Cast {
            name: format!("hud {name}"),
            class: Class::Pickup,
            frames,
            inks,
            size: (7.0, 7.0),
            enemy: false,
        });
    }
    all.push(Cast {
        name: "letters".into(),
        class: Class::Pickup,
        frames: crate::sprites::hibit_cast::POD_LETTERS
            .iter()
            .map(|f| RampSprite::new(f))
            .collect(),
        inks: cast_ramps::POD_FAN,
        size: (5.0, 7.0),
        enemy: false,
    });
    all.push(Cast {
        name: "drone".into(),
        class: Class::Small,
        frames: vec![RampSprite::new(&crate::sprites::hibit_cast::DRONE)],
        inks: cast_ramps::DRONE,
        size: (8.0, 8.0),
        enemy: false,
    });
    all.push(Cast {
        name: "decoy".into(),
        class: Class::Small,
        frames: vec![RampSprite::new(&crate::sprites::hibit_cast::DECOY)],
        inks: cast_ramps::DECOY,
        size: (10.0, 10.0),
        enemy: false,
    });
    all
}

/// Whether `color` is a step the cast may draw with: a shared ramp's, a
/// Skyfire ramp's, or white.
fn is_cast_step(color: Rgb) -> bool {
    ramp::is_ramp_step(color) || cast_ramps::RAMPS.iter().any(|(_, r)| r.contains(&color))
}

#[test]
fn every_cast_sprite_keeps_its_budget() {
    let k = RENDER_SCALE as f32;
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    let all = cast();
    assert!(!all.is_empty());
    for sprite in all {
        let name = &sprite.name;
        let first = sprite.frames[0].size();
        for art in &sprite.frames {
            assert_eq!(art.check(), Ok(()), "{name}");
            assert_eq!(art.size(), first, "{name}: frames differ in size");
            let (w, h) = art.size();
            assert_eq!((w as f32 / k, h as f32 / k), sprite.size, "{name}");
            let symbols = art.symbols();
            assert!(
                symbols.len() <= sprite.class.budget(),
                "{name}: {} colours, budget {}",
                symbols.len(),
                sprite.class.budget()
            );
            for symbol in symbols {
                let color = ink(symbol, &sprite.inks).unwrap();
                assert!(is_cast_step(color), "{name}: {color:?}");
                // Rule B4: the bullets' hues are theirs alone.
                assert!(!reserved.contains(&color), "{name}: {color:?}");
            }
        }
    }
}

#[test]
fn skyfire_ramps_are_15_bit_and_rise() {
    use sandbox_ui::pixel::palette::luminance as relative_luminance;
    for (name, ramp) in cast_ramps::RAMPS {
        for pair in ramp.windows(2) {
            assert!(
                relative_luminance(pair[0]) < relative_luminance(pair[1]),
                "{name}: {pair:?}"
            );
        }
        assert!(ramp.iter().all(|&c| ramp::is_15_bit(c)), "{name}");
    }
    assert!(cast_ramps::FLASH.iter().all(|&c| ramp::is_15_bit(c)));
}

/// The colour most of `art`'s pixels wear: its body.
fn body(art: &RampSprite, inks: &Inks) -> Rgb {
    let (w, h) = art.size();
    let mut counts = std::collections::HashMap::new();
    for r in 0..h as usize {
        for &symbol in &art.row(r)[..w as usize] {
            if symbol != b'.' {
                *counts.entry(symbol).or_insert(0) += 1;
            }
        }
    }
    let most = counts.into_iter().max_by_key(|&(s, n)| (n, s)).unwrap().0;
    ink(most, inks).unwrap()
}

#[test]
fn the_cast_stands_out_on_every_deck_and_sky() {
    // Every tone under the action: the stations' plates and glows, the
    // hi-bit sky (steps 0 to 3) and the deck's dark steps (0 and 1; its
    // steps 2 to 4 sit in the dead band where neither a mid body nor a
    // black keyline reaches 3:1, so a deck drawn in them needs its own
    // check). The body or the keyline stands 3:1 off each (WCAG
    // 1.4.11), and the body off its own keyline.
    let themes = [Theme::Outpost, Theme::Refinery, Theme::Fortress];
    let mut tones: Vec<Rgb> = themes
        .iter()
        .flat_map(|&t| {
            let tiles = palette::tiles(t);
            tiles.hull.into_iter().chain(tiles.glow)
        })
        .collect();
    tones.extend(&ramp::DECK[..=1]);
    tones.extend(&ramp::SKY[..=3]);
    let mut misses = Vec::new();
    // (The pods' letters are text on a face, checked with the pods; the
    // item icons sit in the HUD and in their pods' cradles, below.)
    let field = |s: &Cast| s.name != "letters" && !s.name.starts_with("icon ");
    for sprite in cast().into_iter().filter(field) {
        let mut looks = vec![(sprite.name.clone(), sprite.inks)];
        if sprite.enemy {
            looks.push((
                format!("marked {}", sprite.name),
                cast_ramps::marked(sprite.inks),
            ));
        }
        for (name, inks) in looks {
            let body = body(&sprite.frames[0], &inks);
            for &tone in &tones {
                let edge = contrast(body, tone).max(contrast(BLACK, tone));
                if edge < 3.0 {
                    misses.push(format!("{name} on {tone:?}: {edge:.2}"));
                }
            }
            let inside = contrast(body, BLACK);
            if inside < 3.0 {
                misses.push(format!("{name} inside its keyline: {inside:.2}"));
            }
        }
    }
    // An elite's rim (round its keyline) stands off every tone too.
    for &tone in &tones {
        let rim = contrast(cast_ramps::ELITE_RIM, tone).max(contrast(BLACK, tone));
        assert!(rim >= 3.0, "elite rim on {tone:?}: {rim:.2}");
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn every_item_icon_reads_on_the_panels() {
    // An icon's lit step stands 4.5:1 off the panels' darkest fill and
    // its body (the colour most of it wears) 2:1, so line icons (rings,
    // bolts) read by their light edges.
    use sandbox_ui::pixel::palette::luminance;
    for item in Item::ALL.into_iter().chain(Item::SERVICES) {
        let (rows, inks) = draw::item_icon(item);
        let art = RampSprite::new(rows);
        let lightest = art
            .symbols()
            .into_iter()
            .filter_map(|s| ink(s, &inks))
            .max_by(|a, b| luminance(*a).total_cmp(&luminance(*b)))
            .unwrap();
        for back in [BLACK, ramp::SKY[2]] {
            let lit = contrast(lightest, back);
            assert!(lit >= 4.5, "{item:?} on {back:?}: {lit:.2}");
            let read = contrast(body(&art, &inks), back);
            assert!(read >= 2.0, "{item:?} body on {back:?}: {read:.2}");
        }
    }
}

#[test]
fn panels_wear_the_hibit_frame() {
    // Spec section 7: lit steel top and left, shaded steel bottom and
    // right, a glass line inside, a two-step sky fill; the frame stands
    // off the black round it, and the panel's text off its fill.
    let rect = Rect::new(10, 10, 60, 40);
    let mut canvas = Canvas::with_scale(80, 60, RENDER_SCALE);
    draw::draw_box(&mut canvas, rect, None);
    assert_eq!(canvas.get(10, 30), Some(cast_ramps::FRAME_LIT));
    assert_eq!(canvas.get(40, 10), Some(cast_ramps::FRAME_LIT));
    assert_eq!(canvas.get(69, 30), Some(cast_ramps::FRAME_SHADE));
    assert_eq!(canvas.get(40, 49), Some(cast_ramps::FRAME_SHADE));
    assert_eq!(canvas.get(12, 30), Some(cast_ramps::FRAME_INNER));
    assert_eq!(canvas.get(30, 14), Some(cast_ramps::PANEL[0]));
    assert_eq!(canvas.get(30, 46), Some(cast_ramps::PANEL[1]));
    for edge in [
        cast_ramps::FRAME_LIT,
        cast_ramps::FRAME_SHADE,
        cast_ramps::FRAME_INNER,
    ] {
        assert!(contrast(edge, BLACK) >= 3.0, "{edge:?}");
    }
    for fill in cast_ramps::PANEL {
        use sandbox_ui::pixel::palette::{DIM, WHITE};
        assert!(contrast(WHITE, fill) >= 4.5, "{fill:?}");
        assert!(contrast(DIM, fill) >= 4.5, "{fill:?}");
    }
}

#[test]
fn white_values_wear_a_metal_gradient() {
    // A score drawn white at scale 2: its top glyph rows white, its
    // lower rows light steel, which still reads 4.5:1 on the darkest
    // and the lightest panel fill.
    let layout = landscape();
    let mut game = playing();
    game.field.score = 888_888;
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let log = draw::log::record(|| game.draw(&mut canvas, &layout));
    let said = log
        .said
        .iter()
        .find(|s| s.text == "888888" && s.color == sandbox_ui::pixel::palette::WHITE)
        .expect("the score");
    let k = RENDER_SCALE;
    let (top, foot) = (said.rect.y * k, (said.rect.y + said.rect.h) * k - 1);
    let row = |y: i32| -> Vec<Rgb> {
        (said.rect.x * k..(said.rect.x + said.rect.w) * k)
            .filter_map(|x| canvas.get_fine(x, y))
            .collect()
    };
    assert!(row(top).contains(&sandbox_ui::pixel::palette::WHITE));
    assert!(!row(foot).contains(&sandbox_ui::pixel::palette::WHITE));
    assert!(row(foot).contains(&cast_ramps::VALUE_FOOT));
    for fill in cast_ramps::PANEL.into_iter().chain([BLACK]) {
        assert!(contrast(cast_ramps::VALUE_FOOT, fill) >= 4.5);
    }
}

#[test]
fn the_logo_sheen_sweeps_every_four_seconds_unless_calm() {
    // Gold graded 7 to 3; a sheen (additive, so lighter, never another
    // hue) crosses it in its first `SHEEN_STEPS` of every 240 steps and
    // never under reduced motion; under 3 sweeps a second (WCAG 2.3.1).
    use sandbox_ui::pixel::palette::luminance;
    assert_eq!(palette::LOGO.rows[0], ramp::GOLD[7]);
    assert_eq!(palette::LOGO.rows[6], ramp::GOLD[3]);
    const { assert!(draw::SHEEN_EVERY >= 60 && draw::SHEEN_STEPS < draw::SHEEN_EVERY) };
    let area = Rect::new(0, 0, 120, 40);
    let shot = |steps: u64, calm: bool| {
        let mut canvas = Canvas::with_scale(area.w, area.h, RENDER_SCALE);
        draw::draw_logo(&mut canvas, (60, 10), 2, steps, calm, area);
        canvas
    };
    let still = shot(draw::SHEEN_STEPS, false);
    let lit = |canvas: &Canvas| {
        let (w, h) = canvas.fine_size();
        let mut n = 0;
        for y in 0..h {
            for x in 0..w {
                let (a, b) = (canvas.get_fine(x, y), still.get_fine(x, y));
                if a != b {
                    assert!(luminance(a.unwrap()) >= luminance(b.unwrap()));
                    n += 1;
                }
            }
        }
        n
    };
    assert!(lit(&shot(draw::SHEEN_STEPS / 2, false)) > 0);
    assert_eq!(lit(&shot(draw::SHEEN_STEPS / 2, true)), 0);
    assert_eq!(lit(&shot(draw::SHEEN_EVERY - 1, false)), 0);
    assert!(lit(&shot(draw::SHEEN_EVERY + 10, false)) > 0);
}
