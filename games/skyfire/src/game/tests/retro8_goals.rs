//! Phase 2's goals for the retro 8-bit look
//! (`plans/claude/skyfire-retro8.md`, "Goals that tests check") that no
//! family test covers on its own: the field's colour budget, and the
//! flash rate of the whole game (bombs mashed, a boss going down) in
//! both looks. The others are the families' and `retro8.rs`'s (the
//! plan's "Phase 2 results" maps each goal to its test).

use super::retro8_fx::{flashes, mean_luminance, worst_second};
use super::*;
use crate::game::draw::retro8::{self as look8, Look};
use std::collections::BTreeSet;

/// The plan's budget of distinct colours on the field at once (the
/// hi-bit look: about 150 to 180). Phase 2 measured 40 on the busiest
/// screens (a boss and a warning plate over the hottest sky, the
/// status lines on the field in portrait): 28 of the 432 screens are
/// over it, so it holds for [`FIELD_COLOURS_SHARE`] of them, and
/// [`FIELD_COLOURS_MAX`] caps the rest until the art is trimmed.
const FIELD_COLOURS: usize = 32;
/// The share of screens (percent) that must keep [`FIELD_COLOURS`].
const FIELD_COLOURS_SHARE: usize = 90;
/// No screen's field has more colours than this (phase 2: 40, of the
/// master's 43).
const FIELD_COLOURS_MAX: usize = 40;

/// The distinct colours inside `rect` on `canvas`.
fn colours(canvas: &Canvas, rect: Rect) -> BTreeSet<sandbox_ui::Rgb> {
    let mut set = BTreeSet::new();
    for y in rect.y..rect.y + rect.h {
        for x in rect.x..rect.x + rect.w {
            if let Some(c) = canvas.get(x, y) {
                set.insert(c);
            }
        }
    }
    set
}

/// Every screen of the screenshot set drawn in the retro look: its
/// name and the colours on its field.
fn field_colours() -> Vec<(String, BTreeSet<sandbox_ui::Rgb>)> {
    let out = std::cell::RefCell::new(Vec::new());
    look8::forced(Look::Retro8, || {
        screenshot_set(&|name, canvas| {
            let layout = if name.starts_with("portrait") {
                portrait()
            } else {
                landscape()
            };
            let set = colours(canvas, layout.field_rect());
            out.borrow_mut().push((name.to_owned(), set));
        });
    });
    out.into_inner()
}

#[test]
fn field_colour_budget() {
    let mut all = field_colours();
    assert!(all.len() > 300, "{}", all.len());
    all.sort_by_key(|(_, set)| std::cmp::Reverse(set.len()));
    let (name, busiest) = &all[0];
    let over: Vec<(&str, usize)> = all
        .iter()
        .filter(|(_, set)| set.len() > FIELD_COLOURS)
        .map(|(name, set)| (name.as_str(), set.len()))
        .collect();
    assert!(
        busiest.len() <= FIELD_COLOURS_MAX,
        "{name}: {} colours on the field: {busiest:?}",
        busiest.len()
    );
    assert!(
        over.len() * 100 <= all.len() * (100 - FIELD_COLOURS_SHARE),
        "{} of {} screens over {FIELD_COLOURS} colours: {over:?}",
        over.len(),
        all.len()
    );
}

/// The mean luminance of the field (and of `focus`, if any) on each of
/// `steps` steps of `game` in `look`, each step taking the keys `act`
/// gives (after any change it makes to the game).
fn strip(
    mut game: Game,
    look: Look,
    steps: u64,
    focus: Option<Rect>,
    mut act: impl FnMut(&mut Game, u64) -> Held,
) -> (Vec<f32>, Vec<f32>) {
    let layout = portrait();
    let area = layout.field_rect();
    game.look = look;
    let mut field = Vec::new();
    let mut box_ = Vec::new();
    for step in 0..steps {
        let keys = act(&mut game, step);
        game.step(keys);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        field.push(mean_luminance(&canvas, area));
        if let Some(rect) = focus {
            let rect = Rect::new(area.x + rect.x, area.y + rect.y, rect.w, rect.h);
            box_.push(mean_luminance(&canvas, rect));
        }
    }
    (field, box_)
}

/// A game in play with a full rack of bombs.
fn armed() -> Game {
    let mut game = playing();
    game.field.bombs = 99;
    game
}

#[test]
fn a_bomb_too_soon_after_a_flash_does_not_flash() {
    let mut flash = BombFlash::default();
    flash.bomb(100);
    assert!(flash.lit);
    flash.bomb(100 + BOMB_FLASH_GAP - 1);
    assert!(!flash.lit, "too soon");
    // The gap runs from the last flash, not from the last bomb.
    flash.bomb(100 + BOMB_FLASH_GAP);
    assert!(flash.lit);
    // Drawing only: a bomb still goes off (and clears the bullets) each
    // time, flash or not.
    let mut game = armed();
    let before = game.field.bombs;
    for _ in 0..3 {
        key(&mut game, Key::Bomb);
        game.step(NOTHING);
    }
    assert_eq!(game.field.bombs, before - 3);
}

#[test]
fn flashes_stay_under_three_a_second() {
    for look in [Look::Retro8, Look::HiBit] {
        // Bombs mashed at every pace, over 3 seconds: the field flashes
        // at most 3 times in any second.
        for every in [1, 2, 5, 10, 13, 20, 40] {
            let (lums, _) = strip(armed(), look, 180, None, |game, step| {
                if step.is_multiple_of(every) {
                    key(game, Key::Bomb);
                }
                NOTHING
            });
            let seen = flashes(&lums);
            assert!(!seen.is_empty(), "{look:?} every {every}: no flash");
            assert!(worst_second(&seen) <= 3, "{look:?} every {every}: {seen:?}");
        }
        // A boss shot down a phase at a time, then going up: neither the
        // field nor the boss's own box flashes more than 3 times a
        // second (its parts' hits, its fall, the wreck's chain).
        let mut game = playing();
        game.field.start_boss();
        game.field.boss.as_mut().unwrap().y = skyfire_core::BOSS_Y;
        let boss = game.field.boss.unwrap().rect();
        let focus = Rect::new(
            boss.x as i32 - 8,
            boss.y as i32 - 8,
            boss.w as i32 + 16,
            boss.h as i32 + 16,
        );
        let fire = Held {
            fire: true,
            ..NOTHING
        };
        let mut fell = false;
        let (field, near) = strip(game, look, 300, Some(focus), |game, _| {
            if let Some(boss) = game.field.boss.as_mut() {
                boss.hp = boss.hp.min(1);
                game.field.ship.x = boss.x;
            } else {
                fell = true;
            }
            fire
        });
        assert!(fell, "{look:?}: the boss fell");
        for lums in [field, near] {
            let seen = flashes(&lums);
            assert!(worst_second(&seen) <= 3, "{look:?} boss: {seen:?}");
        }
    }
}

/// Phase 2's boss strip, written only under `RUSTGAME_SHOTS`
/// (`skyfire-retro8-strip-boss`): a boss shot down a phase at a time,
/// its parts breaking, its second form and its fall, one frame every
/// 6 steps, 10 to a row.
#[test]
fn retro8_boss_strip() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let layout = portrait();
    let area = layout.field_rect();
    let mut game = playing();
    game.field.start_boss();
    game.field.boss.as_mut().unwrap().y = skyfire_core::BOSS_Y;
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    let (cw, ch) = (area.w, 96);
    let (cols, frames): (i32, i32) = (4, 48);
    let mut sheet = Canvas::new(cw * cols, ch * (frames + cols - 1) / cols);
    for frame in 0..frames {
        for _ in 0..6 {
            if let Some(boss) = game.field.boss.as_mut() {
                boss.hp = boss.hp.min(1);
                game.field.ship.x = boss.x;
            }
            game.step(fire);
        }
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let (ox, oy) = ((frame % cols) * cw, (frame / cols) * ch);
        for y in 0..ch {
            for x in 0..cw {
                if let Some(c) = canvas.get(area.x + x, area.y + y) {
                    sheet.set(ox + x, oy + y, c);
                }
            }
        }
    }
    shots.save("retro8-strip-boss", &sheet);
}
