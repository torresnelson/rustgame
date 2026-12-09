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
    // (The pods' letters are text on a face, checked with the pods.)
    for sprite in cast().into_iter().filter(|s| s.name != "letters") {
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
