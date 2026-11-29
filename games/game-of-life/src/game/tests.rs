//! Ports of `tests/test_game_of_life_ui.py`, plus behaviour tests.

use super::*;
use crate::palette;
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::{GREEN, WHITE, is_master};
use sandbox_ui::pixel::text::drawable;
use std::collections::HashSet;

#[test]
fn wrap_greedily() {
    assert!(wrap("", 10).is_empty());
    assert_eq!(wrap("one", 10), ["one"]);
    assert_eq!(
        wrap("fires a new glider every 30", 10),
        ["fires a", "new glider", "every 30"]
    );
    assert_eq!(
        wrap("supercalifragilistic word", 5),
        ["supercalifragilistic", "word"]
    );
}

#[test]
fn every_description_fits_the_preview_column() {
    for pattern in CATALOGUE {
        assert!(
            wrap(pattern.description, 17)
                .iter()
                .all(|l| l.len() <= DESCRIPTION_CHARS)
        );
    }
}

#[test]
fn status_text_matches_python() {
    assert_eq!(status_text(127, 58, 60, true), "GEN 127  POP 58  60/S  RUN");
    assert!(status_text(0, 0, 10, false).ends_with("PAUSE"));
}

#[test]
fn menu_index_at_maps_rows() {
    for i in 0..CATALOGUE.len() {
        assert_eq!(
            menu_index_at((40, MENU_TOP + i as i32 * MENU_ROW + 4)),
            Some(i)
        );
    }
    assert_eq!(menu_index_at((PREVIEW.x + 5, MENU_TOP)), None);
    assert_eq!(
        menu_index_at((40, MENU_TOP + CATALOGUE.len() as i32 * MENU_ROW + 10)),
        None
    );
}

#[test]
fn pick_tap_mouse_starts_touch_only_selects() {
    assert_eq!(pick_tap(3, false), (3, true));
    assert_eq!(pick_tap(3, true), (3, false));
}

fn inside(rect: Rect, size: (i32, i32)) -> bool {
    rect.x >= 0 && rect.y >= 0 && rect.x + rect.w <= size.0 && rect.y + rect.h <= size.1
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

#[test]
fn layout_buttons_fit_below_the_board_without_overlapping() {
    for layout in [landscape(), portrait()] {
        for button in &layout.buttons {
            assert!(
                inside(button.rect, layout.size),
                "{} {}",
                layout.name,
                button.action
            );
            assert!(button.rect.y >= BOARD_SIZE + STATUS_HEIGHT);
        }
        for (i, a) in layout.buttons.iter().enumerate() {
            for b in &layout.buttons[i + 1..] {
                assert!(!overlaps(a.rect, b.rect), "{} {}", a.action, b.action);
            }
        }
        let actions: HashSet<&str> = layout.buttons.iter().map(|b| b.action).collect();
        assert_eq!(actions, BOARD_ACTIONS.iter().map(|&(a, _)| a).collect());
    }
}

#[test]
fn start_button_is_clear_of_the_menu_and_descriptions() {
    let longest = CATALOGUE
        .iter()
        .map(|p| wrap(p.description, DESCRIPTION_CHARS).len())
        .max()
        .unwrap();
    let description_bottom = PREVIEW.y + PREVIEW.h + 16 + longest as i32 * DESCRIPTION_ROW;
    let menu_bottom = MENU_TOP + CATALOGUE.len() as i32 * MENU_ROW;
    for layout in [landscape(), portrait()] {
        let start = layout.start.rect;
        assert!(inside(start, layout.size));
        assert!(start.y >= description_bottom);
        assert!(start.y >= menu_bottom || start.x >= PREVIEW.x - 8);
        assert_eq!(menu_index_at((start.x + 2, start.y + 2)), None);
    }
}

#[test]
fn layouts_match_python_sizes() {
    assert_eq!(landscape().size, (649, 741));
    assert_eq!(portrait().size, (649, 1009));
    let tallest = portrait().buttons.iter().map(|b| b.rect.h).min().unwrap();
    assert!(tallest > 2 * landscape().buttons.iter().map(|b| b.rect.h).max().unwrap());
}

fn press(game: &mut Game, pos: (i32, i32), touch: bool, layout: &Layout) {
    game.handle(Event::Press { pos, touch }, layout);
}

fn board(game: &Game) -> &Board {
    match &game.screen {
        Screen::Board(board) => board,
        Screen::Picker { .. } => panic!("still on the picker"),
    }
}

fn row(index: usize) -> (i32, i32) {
    (40, MENU_TOP + index as i32 * MENU_ROW + 4)
}

#[test]
fn touch_selects_then_start_loads_mouse_click_starts() {
    let layout = landscape();
    let mut game = Game::new(true, 1);
    press(&mut game, row(2), true, &layout);
    press(&mut game, row(2), true, &layout); // a second tap still only selects
    assert!(matches!(game.screen, Screen::Picker { selected: 2 }));
    let start = layout.start.rect;
    press(&mut game, (start.x + 5, start.y + 5), true, &layout);
    assert_eq!(board(&game).pattern, 2);

    let mut game = Game::new(false, 1);
    game.handle(Event::Hover(row(5)), &layout);
    assert!(matches!(game.screen, Screen::Picker { selected: 5 }));
    press(&mut game, row(5), false, &layout);
    assert_eq!(board(&game).pattern, 5);
}

#[test]
fn keys_move_the_selection_and_escape_quits_only_on_desktop() {
    let layout = landscape();
    let mut game = Game::new(false, 1);
    assert_eq!(game.handle(Event::Key(Key::Up), &layout), Outcome::Continue);
    assert!(matches!(game.screen, Screen::Picker { selected: 12 }));
    assert_eq!(game.handle(Event::Key(Key::Escape), &layout), Outcome::Quit);
    let mut web = Game::new(true, 1);
    assert_eq!(
        web.handle(Event::Key(Key::Escape), &layout),
        Outcome::Continue
    );
}

#[test]
fn board_runs_steps_and_stops_when_everything_dies() {
    let layout = landscape();
    let mut game = Game::new(false, 1);
    game.handle(Event::Key(Key::Down), &layout);
    game.handle(Event::Key(Key::Down), &layout); // blinker
    game.handle(Event::Key(Key::Enter), &layout);
    assert_eq!(board(&game).cells.len(), 3);

    game.handle(Event::Key(Key::Step), &layout);
    game.update(0);
    assert_eq!(board(&game).generation, 1);

    game.handle(Event::Key(Key::Space), &layout);
    assert!(board(&game).running);
    game.update(1000); // 10/s: due
    game.update(1050); // not yet
    assert_eq!(board(&game).generation, 2);
    game.handle(Event::Key(Key::Faster), &layout);
    assert_eq!(board(&game).speed, DEFAULT_SPEED + 1);

    // Clearing stops it; running an empty board does nothing.
    game.handle(Event::Key(Key::Clear), &layout);
    assert!(board(&game).cells.is_empty() && !board(&game).running);
    game.handle(Event::Key(Key::Space), &layout);
    assert!(!board(&game).running);
}

#[test]
fn running_keeps_the_chosen_speed_at_60_hz() {
    let layout = landscape();
    let mut game = Game::new(false, 1);
    game.handle(Event::Key(Key::Down), &layout);
    game.handle(Event::Key(Key::Down), &layout); // blinker: lives forever
    game.handle(Event::Key(Key::Enter), &layout);
    game.handle(Event::Key(Key::Space), &layout);
    for faster in [0, 1] {
        // 10/s, then 20/s: generations only start on a frame (16.67 ms).
        for _ in 0..faster {
            game.handle(Event::Key(Key::Faster), &layout);
        }
        let speed = SPEEDS[board(&game).speed];
        let start = board(&game).generation;
        let offset = 100_000 * (faster + 1);
        for frame in 0..=600 {
            game.update(offset + frame * 1000 / 60);
        }
        let generations = u64::from(board(&game).generation - start);
        // 10 seconds; the first frame counts as a generation too.
        assert!(
            (10 * speed..=10 * speed + 1).contains(&generations),
            "{speed}/s ran {generations} generations in 10 s"
        );
    }
}

#[test]
fn a_stalled_tab_does_not_fast_forward() {
    let layout = landscape();
    let mut game = Game::new(false, 1);
    game.handle(Event::Key(Key::Down), &layout);
    game.handle(Event::Key(Key::Down), &layout);
    game.handle(Event::Key(Key::Enter), &layout);
    game.handle(Event::Key(Key::Space), &layout);
    game.update(1000);
    game.update(60_000); // a minute later: one generation, not 590
    game.update(60_017);
    assert_eq!(board(&game).generation, 2);
}

#[test]
fn tapping_cells_toggles_them_only_while_paused() {
    let layout = landscape();
    let mut game = Game::new(false, 1);
    for _ in 0..12 {
        game.handle(Event::Key(Key::Down), &layout); // empty board
    }
    game.handle(Event::Key(Key::Enter), &layout);
    press(&mut game, (SIZE + GAP + 1, 1), true, &layout);
    assert!(board(&game).cells.contains(&(0, 1)));
    game.handle(Event::Key(Key::Space), &layout);
    press(&mut game, (1, 1), true, &layout);
    assert!(!board(&game).cells.contains(&(0, 0)));
}

#[test]
fn back_returns_to_the_picker_on_the_same_pattern() {
    let layout = portrait();
    let mut game = Game::new(true, 1);
    game.handle(Event::Key(Key::Down), &layout);
    game.handle(Event::Key(Key::Enter), &layout);
    let back = layout
        .buttons
        .iter()
        .find(|b| b.action == "back")
        .unwrap()
        .rect;
    press(&mut game, (back.x + 5, back.y + 5), true, &layout);
    assert!(matches!(game.screen, Screen::Picker { selected: 1 }));
}

#[test]
fn draws_the_picker_and_the_board() {
    let layout = landscape();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let mut game = Game::new(false, 1);
    game.draw(&mut canvas, &layout);
    // Selected row highlight and the preview frame.
    assert_eq!(canvas.get(14, MENU_TOP - 8), Some(palette::SELECTED));
    assert_eq!(canvas.get(PREVIEW.x, PREVIEW.y + 8), Some(WHITE));

    game.handle(Event::Key(Key::Enter), &layout); // glider
    game.draw(&mut canvas, &layout);
    let (row, column) = *board(&game).cells.iter().next().unwrap();
    let pitch = SIZE + GAP;
    // A steady cell's body in the middle of its slot, a dark slot's board.
    assert_eq!(canvas.get(column * pitch + 6, row * pitch + 6), Some(GREEN));
    assert_eq!(canvas.get(6, 6), Some(palette::BOARD));
}

/// A game on the board of pattern `index`, after `generations` steps.
fn on_board(index: usize, generations: u32) -> Game {
    let layout = landscape();
    let mut game = Game::new(false, 7);
    for _ in 0..index {
        game.handle(Event::Key(Key::Down), &layout);
    }
    game.handle(Event::Key(Key::Enter), &layout);
    for _ in 0..generations {
        game.handle(Event::Key(Key::Step), &layout);
        game.update(0);
    }
    game
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("game-of-life") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1);
        shot(&game, "ready");
        for _ in 0..5 {
            game.handle(Event::Key(Key::Down), &layout);
        }
        shot(&game, "picker-pulsar");
        shot(&on_board(0, 0), "glider");
        shot(&on_board(7, 40), "gun");
        let mut soup = on_board(11, 6);
        shot(&soup, "soup");
        soup.handle(Event::Key(Key::Space), &layout);
        shot(&soup, "running");
        shot(&on_board(12, 0), "empty");
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        for web in [false, true] {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let mut game = Game::new(web, 3);
            for now_ms in [0, 400, 800] {
                game.update(now_ms);
                for _ in 0..CATALOGUE.len() {
                    game.draw(&mut canvas, &layout);
                    game.handle(Event::Key(Key::Down), &layout);
                }
            }
            for index in 0..CATALOGUE.len() {
                let mut game = on_board(index, 3);
                game.web = web;
                game.draw(&mut canvas, &layout);
                game.handle(Event::Key(Key::Space), &layout);
                game.draw(&mut canvas, &layout);
                game.handle(Event::Key(Key::Clear), &layout);
                game.draw(&mut canvas, &layout);
            }
        }
    }
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    for (name, frames) in draw::all_sprites() {
        let size = Sprite::new(frames[0]).size();
        for rows in frames {
            let sprite = Sprite::new(rows);
            assert_eq!(sprite.check(), Ok(()), "{name}");
            assert_eq!(sprite.size(), size, "{name}: frames differ in size");
        }
    }
}

#[test]
fn every_colour_is_in_the_master_palette() {
    for colors in palette::ALL {
        assert!(colors.iter().all(|&c| is_master(c)), "{colors:?}");
    }
    assert!(palette::COLOURS.iter().all(|&c| is_master(c)));
    let logo = palette::LOGO;
    assert!(logo.rows.iter().all(|&c| is_master(c)));
    assert!(is_master(logo.outline) && is_master(logo.shadow));
}

#[test]
fn cells_fit_inside_their_slots() {
    // The board is unchanged: 50 x 50 slots of 12 pixels, 1 apart.
    assert_eq!((AMOUNT, SIZE, GAP), (50, 12, 1));
    for (name, frames) in draw::all_sprites().into_iter().take(2) {
        let (w, h) = Sprite::new(frames[0]).size();
        assert!(w + 2 * draw::INSET <= SIZE, "{name}");
        assert!(h + 2 * draw::INSET <= SIZE, "{name}");
    }
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    let layout = landscape();
    let mut full = Cells::new();
    for r in 0..AMOUNT {
        for c in 0..AMOUNT {
            full.insert((r, c));
        }
    }
    let draw = |ages: &Ages| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        draw::draw_field(&mut canvas, ages);
        canvas
    };
    let (lit, dark) = (
        draw(&Ages::settled(&full)),
        draw(&Ages::settled(&Cells::new())),
    );
    let field = draw::FIELD;
    for y in 0..layout.size.1 {
        for x in 0..layout.size.0 {
            let pitch = SIZE + GAP;
            let in_slot = |v: i32| v % pitch >= draw::INSET && v % pitch < SIZE - draw::INSET;
            let off_cells =
                !(in_slot(x) && in_slot(y)) || x >= field.x + field.w || y >= field.y + field.h;
            // Outside the field, the frame, the grid and the slot edges
            // look the same with every cell lit.
            if off_cells {
                assert_eq!(lit.get(x, y), dark.get(x, y), "({x}, {y})");
            }
        }
    }
    assert_eq!(lit.get(0, 300), Some(palette::FRAME));
    assert_eq!(lit.get(BOARD_SIZE - 1, 300), Some(palette::FRAME));
}

#[test]
fn every_text_is_in_the_font() {
    for text in draw::TEXTS {
        assert!(drawable(text), "{text}");
    }
    for pattern in CATALOGUE {
        assert!(drawable(&pattern.name.to_uppercase()), "{}", pattern.name);
        assert!(drawable(&pattern.kind.to_uppercase()), "{}", pattern.kind);
        for line in wrap(pattern.description, DESCRIPTION_CHARS) {
            let line = draw::shown(&line);
            assert!(drawable(&line), "{line}");
            assert!(
                PREVIEW.x + pixelfont::text_size(&line, 2).0 <= BOARD_SIZE,
                "{line}"
            );
        }
    }
    for layout in [landscape(), portrait()] {
        for button in layout.buttons.iter().chain([&layout.start]) {
            assert!(drawable(button.label));
        }
    }
    assert!(drawable("PAUSE") && drawable(&status_text(12_345, 2_500, 60, false)));
}

#[test]
fn runs_draw_the_same_cells_as_the_sprites() {
    let mut ages = Ages::settled(&[(0, 0), (3, 4)].into_iter().collect());
    ages.set((0, 1), true);
    ages.advance(&[(0, 0), (0, 1), (5, 5)].into_iter().collect());
    ages.advance(&[(0, 0), (0, 1), (5, 5)].into_iter().collect());
    ages.advance(&[(0, 0), (5, 5)].into_iter().collect());
    let layout = landscape();
    let mut fast = Canvas::new(layout.size.0, layout.size.1);
    draw::draw_field(&mut fast, &ages);
    let mut slow = Canvas::new(layout.size.0, layout.size.1);
    draw::draw_field(&mut slow, &Ages::settled(&Cells::new()));
    for (cell, age) in ages.lit() {
        let (rows, colors) = draw::cell_look(age).unwrap();
        let at = (
            cell.1 * (SIZE + GAP) + draw::INSET,
            cell.0 * (SIZE + GAP) + draw::INSET,
        );
        Sprite::new(rows).draw(&mut slow, at, &colors, draw::FIELD);
    }
    // (0, 0) and (5, 5) live, (0, 1) glows, (3, 4) has faded.
    assert_eq!(ages.lit().count(), 3);
    assert!(fast.pixels() == slow.pixels());
}

#[test]
fn a_dead_cell_glows_then_fades() {
    // Born, lives on, dies: the afterglow counts down to dark.
    let mut age = next_age(0, true);
    assert_eq!(age, 1);
    age = next_age(age, true);
    assert_eq!(age, 2);
    age = next_age(age, false);
    assert_eq!(age, -AFTERGLOW);
    for _ in 0..AFTERGLOW {
        assert!(draw::cell_look(age).is_some());
        age = next_age(age, false);
    }
    assert_eq!(age, 0);
    assert!(draw::cell_look(age).is_none());
    // A cell reborn in its afterglow is a newborn again.
    assert_eq!(next_age(-1, true), 1);
    assert_eq!(next_age(i8::MAX, true), i8::MAX);
}

#[test]
fn a_blinker_shows_newborn_steady_and_afterglow() {
    let before = board(&on_board(2, 0)).cells.clone(); // blinker
    let game = on_board(2, 1);
    let after = &board(&game).cells;
    let ages = &board(&game).ages;
    let middle: Vec<_> = before.intersection(after).collect();
    assert_eq!(middle.len(), 1);
    assert_eq!(ages.get(*middle[0]), 3);
    for &cell in after.difference(&before) {
        assert_eq!(ages.get(cell), 1);
    }
    for &cell in before.difference(after) {
        assert_eq!(ages.get(cell), -AFTERGLOW);
    }
    assert_eq!(ages.lit().count(), 5);
}

#[test]
fn ages_follow_the_cells() {
    let layout = landscape();
    let mut game = on_board(11, 0); // random soup
    let check = |game: &Game| {
        let board = board(game);
        for r in 0..AMOUNT {
            for c in 0..AMOUNT {
                let alive = board.cells.contains(&(r, c));
                assert_eq!(board.ages.get((r, c)) > 0, alive, "({r}, {c})");
            }
        }
    };
    for _ in 0..20 {
        game.handle(Event::Key(Key::Step), &layout);
        game.update(0);
        check(&game);
    }
    game.handle(Event::Key(Key::Clear), &layout);
    check(&game);
    assert_eq!(board(&game).ages.lit().count(), 0);
    press(&mut game, (1, 1), false, &layout);
    check(&game);
    assert_eq!(board(&game).ages.get((0, 0)), 1);
}
