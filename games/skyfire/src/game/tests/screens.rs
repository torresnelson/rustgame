//! Round six's screens: the dead moat round the mode chip, END RUN in
//! the pause box, and the shield's shatter (with `SHIELD GONE` in CADET).

use super::*;

// The chip's moat (S9).

#[test]
fn a_tap_in_the_chip_moat_does_nothing() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let game = chip_up(over);
            let target = game.heat_target_at(&layout);
            let moat = game.heat_moat_at(&layout);
            assert!(inside_rect(layout.field_rect(), moat), "{moat:?}");
            let (mx, my) = center(target);
            let (left, right) = (target.x - 1, target.x + target.w);
            let (top, bottom) = (target.y - 1, target.y + target.h);
            let m = CHIP_MOAT;
            // Just outside the slop, the moat's far edges and its corners.
            for pos in [
                (left, my),
                (right, my),
                (mx, top),
                (mx, bottom),
                (left, top),
                (right, bottom),
                (target.x - m, my),
                (right - 1 + m, my),
                (mx, target.y - m),
                (mx, bottom - 1 + m),
                (target.x - m, target.y - m),
                (right - 1 + m, bottom - 1 + m),
            ] {
                assert!(contains(moat, pos), "{pos:?} in {moat:?}");
                let mut game = chip_up(over);
                game.take_sounds();
                let tapped = tap_chip(&mut game, &layout, pos);
                assert_eq!(tapped, ("< NORMAL >".to_string(), true), "{over} {pos:?}");
                assert!(game.take_sounds().is_empty(), "{over} {pos:?}");
                // Nothing waits for the next step either.
                game.step(NOTHING);
                assert_eq!(game.phase, chip_up(over).phase, "{over} {pos:?}");
            }
        }
    }
}

#[test]
fn a_tap_beyond_the_moat_starts() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let moat = chip_up(over).heat_moat_at(&layout);
            let (mx, my) = center(moat);
            for pos in [
                (moat.x - 1, my),
                (moat.x + moat.w, my),
                (mx, moat.y - 1),
                (mx, moat.y + moat.h),
            ] {
                let mut game = chip_up(over);
                press(&mut game, &layout, FINGER, pos);
                assert_eq!(game.phase, Phase::Playing, "{over} {pos:?}");
                assert_eq!(game.field.heat, 0, "NORMAL, as picked");
            }
        }
    }
}

#[test]
fn the_chip_moat_covers_no_button() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let moat = chip_up(over).heat_moat_at(&layout);
            let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
            rects.push(layout.full);
            for rect in rects {
                assert!(!overlaps(moat, rect), "{over} {moat:?} {rect:?}");
            }
        }
    }
}

// END RUN in the pause box (S11).

/// A game in play at `score` (the best 500), paused.
fn paused_at(score: u32) -> Game {
    let mut game = playing();
    game.field.score = score;
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    game.take_sounds();
    game
}

/// Tap at `pos` and lift; what `handle` said to the press.
fn tap(game: &mut Game, layout: &Layout, pos: (i32, i32)) -> Outcome {
    let outcome = game.handle(Event::Press { id: FINGER, pos }, layout);
    game.handle(Event::Release { id: FINGER }, layout);
    outcome
}

/// What the pause box's END RUN chip says now.
fn end_chip_says(game: &Game, layout: &Layout) -> String {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let log = draw::log::record(|| game.draw(&mut canvas, layout));
    let chip = Game::end_chip(layout.field_rect());
    let line = log.said.iter().find(|l| overlaps(l.rect, chip));
    line.map(|l| l.text.clone()).unwrap_or_default()
}

#[test]
fn end_run_takes_two_taps() {
    for layout in [landscape(), portrait()] {
        let mut game = paused_at(1_000);
        let chip = center(Game::end_chip(layout.field_rect()));
        assert_eq!(end_chip_says(&game, &layout), "END RUN");
        assert_eq!(tap(&mut game, &layout, chip), Outcome::Continue);
        assert_eq!(game.phase, Phase::Paused, "the first tap arms it");
        assert_eq!(end_chip_says(&game, &layout), "SURE?");
        for _ in 0..END_RUN_STEPS - 1 {
            game.step(NOTHING);
        }
        assert_eq!(tap(&mut game, &layout, chip), Outcome::Save);
        assert_eq!(game.phase, Phase::Over, "the second ends the run");
        assert_eq!(game.field.score, 1_000, "with its score");
    }
}

#[test]
fn end_run_disarms_after_two_seconds_or_another_tap() {
    for layout in [landscape(), portrait()] {
        let area = layout.field_rect();
        let chip = center(Game::end_chip(area));
        // Too slow: the second tap arms it again.
        let mut game = paused_at(1_000);
        tap(&mut game, &layout, chip);
        for _ in 0..END_RUN_STEPS {
            game.step(NOTHING);
        }
        assert_eq!(end_chip_says(&game, &layout), "END RUN");
        tap(&mut game, &layout, chip);
        assert_eq!(game.phase, Phase::Paused);
        assert_eq!(end_chip_says(&game, &layout), "SURE?");
        // The MUSIC chip between: disarmed.
        let mut game = paused_at(1_000);
        tap(&mut game, &layout, chip);
        tap(&mut game, &layout, center(Game::music_chip(area)));
        assert_eq!(end_chip_says(&game, &layout), "END RUN");
        tap(&mut game, &layout, chip);
        assert_eq!(game.phase, Phase::Paused);
        // A tap elsewhere goes on, and the next pause starts unarmed.
        tap(&mut game, &layout, layout.to_canvas((120.0, 300.0)));
        assert_eq!(game.phase, Phase::Playing);
        key(&mut game, Key::Pause);
        tap(&mut game, &layout, chip);
        assert_eq!(game.phase, Phase::Paused);
    }
}

#[test]
fn q_twice_ends_the_run() {
    let mut game = paused_at(1_000);
    assert_eq!(key(&mut game, Key::End), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(key(&mut game, Key::End), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    // Any other key between disarms it.
    let mut game = paused_at(1_000);
    key(&mut game, Key::End);
    key(&mut game, Key::Music);
    key(&mut game, Key::End);
    assert_eq!(game.phase, Phase::Paused);
    // Q in play does nothing, nor arms a later pause.
    let mut game = playing();
    key(&mut game, Key::End);
    assert_eq!(game.phase, Phase::Playing);
    key(&mut game, Key::Pause);
    key(&mut game, Key::End);
    assert_eq!(game.phase, Phase::Paused);
}

#[test]
fn an_ended_run_keeps_its_best() {
    let mut game = paused_at(1_000);
    game.take_jingles();
    key(&mut game, Key::End);
    assert_eq!(key(&mut game, Key::End), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert!(game.new_best);
    assert_eq!(game.best, 1_000);
    let saves = game.saves();
    assert!(
        saves.contains(&(STORAGE_KEY.to_string(), "1000".to_string())),
        "{saves:?}"
    );
    assert_eq!(game.take_jingles(), [JINGLE_OVER]);
    assert!(lines_of(&game).contains(&"NEW BEST!".to_string()));
    // The game over screen restarts as after a crash.
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Fire);
    assert_eq!((game.phase, game.field.score), (Phase::Playing, 0));
}

#[test]
fn an_ended_run_is_no_cadet_tip_loss() {
    let mut game = game_on_ready();
    // Lost, ended, lost: the ended run neither counts nor breaks the
    // streak, so the second loss brings the tip.
    for (run, end) in [(0, false), (1, true), (2, false)] {
        key(&mut game, Key::Start);
        game.field.leg = Leg::Boss;
        if end {
            key(&mut game, Key::Pause);
            key(&mut game, Key::End);
            key(&mut game, Key::End);
        } else {
            game.field.lives = 1;
            game.field.bombs = 0;
            shoot_ship(&mut game);
        }
        assert_eq!(game.phase, Phase::Over, "run {run}");
        let tip = game.summary_tip();
        assert_eq!(tip == "TRY CADET", run == 2, "run {run}: {tip}");
        for _ in 0..RESTART_STEPS {
            game.step(NOTHING);
        }
    }
}

#[test]
fn the_pause_box_fits_both_layouts() {
    for layout in [landscape(), portrait()] {
        let area = layout.field_rect();
        let pause = Game::pause_rect(area);
        assert!(inside_rect(area, pause), "{pause:?}");
        let (music, end) = (Game::music_chip(area), Game::end_chip(area));
        for chip in [music, end] {
            assert!(inside_rect(pause, chip), "{chip:?} in {pause:?}");
            assert!(chip.w >= 120 && chip.h >= 40, "{chip:?}");
            assert!(!overlaps(chip, layout.full), "{chip:?}");
        }
        assert!(end.y >= music.y + music.h + 4, "END RUN under MUSIC");
        // A tap to go on on the field's middle, or just below it, never
        // lands on a chip.
        for dy in 0..4 {
            let (x, y) = center(area);
            assert!(!contains(end, (x, y + dy)) && !contains(music, (x, y + dy)));
        }
        // The CARGO list at its longest stays on the field, under the box.
        let cargo = Game::build_rect(area, draw::BUILD_ROWS);
        assert!(inside_rect(area, cargo), "{cargo:?}");
        assert!(cargo.y >= pause.y + pause.h, "{cargo:?} {pause:?}");
        // Drawn with every item held, the box's lines stay inside it.
        let mut game = paused_at(1_000);
        for item in Item::ALL {
            game.field.take_item(item);
        }
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        let starts_in = |l: &&draw::log::Said| contains(pause, (l.rect.x, l.rect.y));
        for line in log.said.iter().filter(starts_in) {
            assert!(
                inside_rect(pause, line.rect),
                "{} {:?}",
                line.text,
                line.rect
            );
        }
    }
}

/// Round six's screens for `screenshots` (`shot` draws a game, `save`
/// keeps a canvas): the pause box with END RUN and armed, a shield's
/// shatter at four ages, CADET's SHIELD GONE, and debug shots of the
/// chip's target (green) and moat (red) on the title and game over.
pub(super) fn round_six_shots(
    shot: &dyn Fn(&Game, &str),
    save: &dyn Fn(&str, &Canvas),
    layout: &Layout,
) {
    let mut pause = paused_at(48_200);
    for item in Item::ALL.into_iter().take(6) {
        pause.field.take_item(item);
    }
    shot(&pause, "paused-end-run");
    key(&mut pause, Key::End);
    shot(&pause, "paused-end-armed");
    let mut broken = shield_broken(false);
    for age in 0..SHATTER_STEPS {
        if age % 3 == 0 {
            shot(&broken, &format!("shield-shatter-{age}"));
        }
        broken.step(NOTHING);
    }
    let mut cadet = shield_broken(true);
    for _ in 0..4 {
        cadet.step(NOTHING);
    }
    shot(&cadet, "cadet-shield-gone");
    for (over, screen) in [(false, "chip-moat-ready"), (true, "chip-moat-over")] {
        let game = chip_up(over);
        let mut canvas = frame(&game, layout);
        canvas.outline(
            game.heat_moat_at(layout),
            sandbox_ui::pixel::palette::RED,
            1,
        );
        let target = game.heat_target_at(layout);
        canvas.outline(target, sandbox_ui::pixel::palette::GREEN, 1);
        save(screen, &canvas);
    }
}

// The shield's break (S15).

/// A game in play (CADET if `cadet`) whose ship's shield a bullet has
/// just broken.
fn shield_broken(cadet: bool) -> Game {
    let mut game = game_on_ready();
    if cadet {
        key(&mut game, Key::Left);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.cadet_run(), cadet);
    game.field.leg = Leg::Boss;
    game.banner = None;
    game.field.ship.shield = true;
    game.take_sounds();
    shoot_ship(&mut game);
    assert!(!game.field.ship.shield && game.field.ship.in_play());
    assert!(game.take_sounds().contains(&"shield"), "the sound stays");
    game
}

fn frame(game: &Game, layout: &Layout) -> Canvas {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, layout);
    canvas
}

/// The pixels of `rect` that differ between two frames.
fn changed(a: &Canvas, b: &Canvas, rect: Rect) -> usize {
    (rect.y..rect.y + rect.h)
        .flat_map(|y| (rect.x..rect.x + rect.w).map(move |x| (x, y)))
        .filter(|&(x, y)| a.get(x, y) != b.get(x, y))
        .count()
}

#[test]
fn a_shield_break_shatters() {
    for layout in [landscape(), portrait()] {
        let mut game = shield_broken(false);
        let shatter = game.shatter.expect("the ring shatters");
        let (x, y) = layout.to_canvas((shatter.x, shatter.y));
        // The ring's box, out to the shards' reach.
        let r = 14 + SHATTER_REACH;
        let ring = Rect::new(x - r, y - r, 2 * r + 1, 2 * r + 1);
        for age in 0..=SHATTER_STEPS {
            let with = frame(&game, &layout);
            let shards = game.shatter.take();
            let plain = frame(&game, &layout);
            game.shatter = shards;
            let shown = changed(&with, &plain, ring);
            assert_eq!(shown > 0, age < SHATTER_STEPS, "age {age}: {shown}");
            game.step(NOTHING);
        }
    }
}

#[test]
fn the_shards_stay_on_the_field() {
    for layout in [landscape(), portrait()] {
        let mut game = shield_broken(false);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        let area = layout.field_rect();
        for corner in [(0.0, 0.0), (240.0, 320.0)] {
            game.shatter = Some(Shatter {
                x: corner.0,
                y: corner.1,
                step: game.steps,
            });
            let with = frame(&game, &layout);
            let shards = game.shatter.take();
            let plain = frame(&game, &layout);
            game.shatter = shards;
            assert!(changed(&with, &plain, area) > 0, "{corner:?}");
            assert_eq!(
                changed(&with, &plain, whole),
                changed(&with, &plain, area),
                "{corner:?}"
            );
        }
    }
}

#[test]
fn cadet_says_shield_gone() {
    for layout in [landscape(), portrait()] {
        let says = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let log = draw::log::record(|| game.draw(&mut canvas, &layout));
            log.said
                .iter()
                .find(|l| l.text == "SHIELD GONE")
                .map(|l| (l.size, l.color))
        };
        let mut normal = shield_broken(false);
        let mut cadet = shield_broken(true);
        for age in 0..SHIELD_GONE_STEPS {
            let said = says(&cadet);
            assert_eq!(said, Some((draw::Size::Scale(2), GOLD)), "age {age}");
            assert_eq!(says(&normal), None, "only in CADET");
            cadet.step(NOTHING);
            normal.step(NOTHING);
        }
        assert_eq!(says(&cadet), None, "gone after {SHIELD_GONE_STEPS}");
        // A new shield takes it down at once.
        let mut back = shield_broken(true);
        back.field.ship.shield = true;
        assert_eq!(says(&back), None);
    }
}
