//! Ports of `tests/test_sand_ui.py`, plus behaviour tests.

use super::*;
use pixelfont::Rect;
use sandbox_ui::pixel::palette::BLACK;

/// Empty cells: the sandbox's back wall.
const BACKGROUND: Rgb = crate::palette::BACK[0];
use std::collections::HashSet;

const KEY_ACTIONS: [&str; 9] = [
    "sand", "water", "stone", "erase", "smaller", "bigger", "pause", "clear", "menu",
];

#[test]
fn status_text_matches_python() {
    assert_eq!(
        status_text(Material::Sand, 3, 59.6, false),
        "SAND  BRUSH 3  60 FPS"
    );
    assert!(status_text(Material::Water, 0, 30.0, true).ends_with("PAUSED"));
    assert!(status_text(Material::Empty, 2, 60.0, false).starts_with("ERASER"));
}

#[test]
fn hud_text_only_uses_characters_the_pixel_font_can_draw() {
    let charset: HashSet<char> = pixelfont::charset().collect();
    let mut texts = vec![
        HELP.to_owned(),
        status_text(Material::Stone, 12, 60.0, true),
        "TAP TO START".into(),
        "PLAY".into(),
    ];
    texts.extend(landscape().toolbar.iter().map(|b| b.label.to_owned()));
    for text in texts {
        assert!(
            text.to_uppercase().chars().all(|c| charset.contains(&c)),
            "{text}"
        );
    }
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

#[test]
fn toolbars_fit_below_the_world_without_overlapping() {
    for layout in [landscape(), portrait()] {
        let (width, height) = layout.size;
        for button in &layout.toolbar {
            let r = button.rect;
            assert!(
                r.y >= layout.world_size.1,
                "{} {}",
                layout.name,
                button.action
            );
            assert!(r.x >= 0 && r.x + r.w <= width && r.y + r.h <= height);
            assert!(!layout.in_world((r.x + 1, r.y + 1)));
        }
        for (i, a) in layout.toolbar.iter().enumerate() {
            for b in &layout.toolbar[i + 1..] {
                assert!(!overlaps(a.rect, b.rect), "{} {}", a.action, b.action);
            }
        }
        let actions: HashSet<&str> = layout.toolbar.iter().map(|b| b.action).collect();
        assert_eq!(actions, KEY_ACTIONS.into_iter().collect());
    }
}

#[test]
fn layouts_match_python() {
    assert_eq!(landscape().size, (800, 664));
    assert_eq!(portrait().size, (600, 1044));
    let (lc, lr) = landscape().cells();
    let (pc, pr) = portrait().cells();
    assert_eq!(lc * lr, pc * pr); // same cell count: same speed
    let tallest = portrait().toolbar.iter().map(|b| b.rect.h).min().unwrap();
    assert!(tallest > 2 * landscape().toolbar.iter().map(|b| b.rect.h).max().unwrap());
}

#[test]
fn in_world_depends_on_the_layout() {
    assert!(landscape().in_world((700, 100)));
    assert!(!portrait().in_world((700, 100)));
    assert!(portrait().in_world((100, 700)));
    assert!(!landscape().in_world((100, 700)));
}

#[test]
fn resize_brush_is_clamped() {
    assert_eq!(resize_brush(3, "bigger"), 4);
    assert_eq!(resize_brush(3, "smaller"), 2);
    assert_eq!(resize_brush(MAX_BRUSH, "bigger"), MAX_BRUSH);
    assert_eq!(resize_brush(MIN_BRUSH, "smaller"), MIN_BRUSH);
}

#[test]
fn small_pixel_scrolls_add_up_to_brush_steps() {
    let mut carry = 0.0;
    let steps: Vec<i32> = [15.0, 15.0, 15.0, 15.0]
        .iter()
        .map(|&pixels| pixel_wheel_steps(&mut carry, pixels))
        .collect();
    assert_eq!(steps, [0, 0, 1, 0]);
    assert_eq!(carry, 20.0);
    assert_eq!(pixel_wheel_steps(&mut carry, -100.0), -2);
    assert_eq!(carry, 0.0);
    assert_eq!(pixel_wheel_steps(&mut carry, 100.0), 2);
}

#[test]
fn every_tool_can_paint() {
    for (action, tool) in TOOLS {
        assert_eq!(tool_for(action), Some(tool));
        assert!(fill(tool) > 0.0);
    }
    assert_eq!(tool_name(Material::Empty), "eraser");
}

fn sandbox(game: &Game) -> &Sandbox {
    match &game.screen {
        Screen::Sandbox(sandbox) => sandbox,
        Screen::Title => panic!("still on the title"),
    }
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let r = layout
        .toolbar
        .iter()
        .find(|b| b.action == action)
        .unwrap()
        .rect;
    (r.x + r.w / 2, r.y + r.h / 2)
}

#[test]
fn a_press_starts_then_toolbar_and_keys_change_the_tool() {
    let layout = landscape();
    let mut game = Game::new(true, 1);
    game.handle(Event::Press((10, 10)), &layout);
    assert_eq!(sandbox(&game).tool, Material::Sand);
    game.handle(Event::Press(button(&layout, "water")), &layout);
    assert_eq!(sandbox(&game).tool, Material::Water);
    game.handle(Event::Key(Some("erase")), &layout);
    assert_eq!(sandbox(&game).tool, Material::Empty);
    // A press inside the world never triggers a button.
    game.handle(Event::Press((10, 10)), &layout);
    assert_eq!(sandbox(&game).tool, Material::Empty);
    game.handle(Event::Wheel(20), &layout);
    assert_eq!(sandbox(&game).brush, MAX_BRUSH);
    game.handle(Event::Key(Some("menu")), &layout);
    assert!(matches!(game.screen, Screen::Title));
}

#[test]
fn painting_pours_sand_and_the_right_button_erases() {
    let layout = landscape();
    let mut game = Game::new(false, 1);
    game.handle(Event::Key(None), &layout); // any key starts
    game.handle(Event::Key(Some("pause")), &layout);
    for _ in 0..10 {
        game.update(
            &[Paint {
                pos: (400, 300),
                erase: false,
                start_ms: 1,
            }],
            1,
        );
    }
    let poured = sandbox(&game).world.count(Material::Sand);
    assert!(poured > 10, "{poured}");
    game.update(
        &[Paint {
            pos: (400, 300),
            erase: true,
            start_ms: 1,
        }],
        1,
    );
    assert!(sandbox(&game).world.count(Material::Sand) < poured);
}

#[test]
fn pause_stops_the_physics() {
    let layout = landscape();
    let mut game = Game::new(false, 1);
    game.handle(Event::Key(None), &layout);
    game.update(
        &[Paint {
            pos: (400, 5),
            erase: false,
            start_ms: 1,
        }],
        1,
    );
    game.handle(Event::Key(Some("pause")), &layout);
    let before = sandbox(&game).world.material.clone();
    game.update(&[], 1);
    assert_eq!(sandbox(&game).world.material, before);
}

#[test]
fn the_physics_runs_as_many_steps_as_the_clock_allows() {
    let layout = landscape();
    let mut game = Game::new(false, 1);
    game.handle(Event::Key(None), &layout);
    game.update(&[], 0); // a 144 Hz frame with no step due
    assert_eq!(sandbox(&game).world.tick, 0);
    game.update(&[], 2); // a 30 Hz frame catches up two steps
    assert_eq!(sandbox(&game).world.tick, 2);
}

#[test]
fn turning_the_phone_keeps_the_sand() {
    let mut game = Game::new(true, 1);
    game.handle(Event::Press((10, 10)), &landscape());
    for _ in 0..200 {
        game.update(
            &[Paint {
                pos: (100, 300),
                erase: false,
                start_ms: 1,
            }],
            1,
        );
    }
    let grains = sandbox(&game).world.count(Material::Sand);
    game.relayout(&portrait());
    let world = &sandbox(&game).world;
    assert_eq!((world.width, world.height), portrait().cells());
    // Bottom-left aligned: the pile near x = 20 cells fits the narrower world.
    assert_eq!(world.count(Material::Sand), grains);
}

#[test]
fn draws_the_world_toolbar_and_title() {
    let layout = landscape();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let mut game = Game::new(false, 1);
    game.draw(&mut canvas, &layout, 0, 60.0);
    assert_eq!(canvas.get(0, 0), Some(BLACK));

    game.handle(Event::Key(None), &layout);
    if let Screen::Sandbox(sandbox) = &mut game.screen {
        sandbox.world.set(10, 100, Material::Stone);
    }
    game.draw(&mut canvas, &layout, 0, 60.0);
    let stone = canvas.get(10 * CELL_SIZE + 2, 100 * CELL_SIZE + 2).unwrap();
    assert_ne!(stone, BACKGROUND);
    assert_eq!(canvas.get(400, 300), Some(BACKGROUND));
    // The selected tool's button is framed in gold, the others are not.
    let framed = |action: &str| {
        let rect = layout
            .toolbar
            .iter()
            .find(|b| b.action == action)
            .unwrap()
            .rect;
        canvas.get(rect.x, rect.y + rect.h / 2) == Some(sandbox_ui::pixel::palette::GOLD)
    };
    assert!(framed("sand"));
    assert!(!framed("water"));
}

#[test]
fn the_tap_that_opens_the_sandbox_does_not_paint() {
    let layout = landscape();
    let mut game = Game::new(true, 1);
    game.now_ms = 500;
    game.handle(Event::Press((400, 300)), &layout);
    game.handle(Event::Key(Some("pause")), &layout);
    // Still held: same press, started at 500.
    game.update(
        &[Paint {
            pos: (400, 300),
            erase: false,
            start_ms: 500,
        }],
        1,
    );
    assert_eq!(sandbox(&game).world.count(Material::Sand), 0);
    // A new press paints.
    game.update(
        &[Paint {
            pos: (400, 300),
            erase: false,
            start_ms: 900,
        }],
        1,
    );
    assert!(sandbox(&game).world.count(Material::Sand) > 0);
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    for (name, rows) in crate::sprites::ALL {
        let sprite = sandbox_ui::pixel::Sprite::new(rows);
        assert_eq!(sprite.check(), Ok(()), "{name}");
        assert_eq!(sprite.letters(), b"abc", "{name}: three colours");
        assert_eq!(sprite.size(), (8, 8), "{name}");
    }
}

#[test]
fn every_colour_is_from_the_master_palette() {
    use sandbox_ui::pixel::palette::is_master;
    for palette in crate::palette::ALL {
        assert!(palette.iter().all(|&c| is_master(c)), "{palette:?}");
    }
    let logo = crate::palette::LOGO;
    assert!(logo.rows.iter().all(|&c| is_master(c)));
    assert!(is_master(logo.outline) && is_master(logo.shadow));
    assert!(is_master(BACKGROUND) && is_master(BLACK));
}

#[test]
fn every_title_and_pause_text_is_in_the_font() {
    use sandbox_ui::pixel::text::drawable;
    for text in [
        "SAND",
        "SIMULATOR",
        "POUR IT, BUILD IT, WATCH IT FLOW",
        "PRESS ANY KEY",
        "TAP TO START",
        "SAND PILES UP",
        "WATER FLOWS AND LEVELS",
        "STONE STAYS PUT",
        "ERASE CLEARS",
        "TITOREBOOT INC",
        "PAUSED",
        "TAP PLAY TO GO ON",
        "SPACE TO GO ON",
    ] {
        assert!(drawable(text), "{text}");
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        for web in [false, true] {
            let mut game = Game::new(web, 1);
            game.draw(&mut canvas, &layout, 0, 60.0);
            game.handle(Event::Key(None), &layout);
            for tool in ["sand", "water", "stone", "erase", "pause"] {
                game.handle(Event::Key(Some(tool)), &layout);
                game.draw(&mut canvas, &layout, 700, 59.5);
            }
        }
    }
}

#[test]
fn nothing_in_the_sandbox_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let draw = |fill: Material| {
            let mut game = Game::new(true, 1);
            game.handle(Event::Key(None), &layout);
            if let Screen::Sandbox(sandbox) = &mut game.screen {
                let (w, h) = (sandbox.world.width, sandbox.world.height);
                for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
                    sandbox.world.set(x, y, fill);
                }
            }
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout, 500, 60.0);
            canvas
        };
        let empty = draw(Material::Empty);
        let world = layout.world_size;
        for fill in [Material::Sand, Material::Water, Material::Stone] {
            let full = draw(fill);
            for y in world.1..layout.size.1 {
                for x in 0..layout.size.0 {
                    assert_eq!(empty.get(x, y), full.get(x, y), "{fill:?} at ({x}, {y})");
                }
            }
        }
    }
}

/// A sandbox with stone ledges, a sand pile and a pool of water.
fn busy(layout: &Layout) -> Game {
    let mut game = Game::new(false, 1);
    game.handle(Event::Key(None), layout);
    let (w, h) = layout.world_size;
    let pour = |game: &mut Game, tool: &'static str, pos: (i32, i32), steps: u32| {
        game.handle(Event::Key(Some(tool)), layout);
        for _ in 0..steps {
            let paint = Paint {
                pos,
                erase: false,
                start_ms: 1,
            };
            game.update(&[paint], 1);
        }
    };
    for x in (w / 8..w * 7 / 8).step_by(20) {
        pour(&mut game, "stone", (x, h * 3 / 4), 1);
    }
    for x in (w / 2..w * 7 / 8).step_by(20) {
        pour(&mut game, "stone", (x, h * 3 / 4 - 60 + (x - w / 2) / 4), 1);
    }
    pour(&mut game, "sand", (w / 4, h / 3), 160);
    pour(&mut game, "water", (w * 2 / 3, h / 4), 120);
    pour(&mut game, "sand", (w / 2, 40), 30);
    game.update(&[], 20);
    game
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("sand-simulator") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str, now_ms: u64| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout, now_ms, 60.0);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let game = Game::new(false, 1);
        shot(&game, "ready", 0);
        let mut game = busy(&layout);
        shot(&game, "playing", 1_000);
        game.handle(Event::Key(Some("water")), &layout);
        shot(&game, "water-tool", 1_300);
        game.handle(Event::Key(Some("pause")), &layout);
        shot(&game, "paused", 2_000);
    }
}
