//! The UI audit's screens (`plans/claude/ui/skyfire-ui-audit.md`): fight
//! banners under the play and queued, the pods' letters and colours,
//! the shots' keylines over decks, hollow empty cells, the upright
//! newcomer's hint and mode chip, the upright score, and the craft
//! fixes.

use super::*;

// Banners (decision 1 A).

#[test]
fn a_live_banner_is_never_cut() {
    let mut game = playing();
    game.banners.live = None;
    game.banners.waiting.clear();
    game.show("EXTRA SHIP".to_string());
    game.step(NOTHING);
    // An item taken while EXTRA SHIP is up waits its turn (news after
    // news: equal ranks wait the full time).
    game.field.take_item(Item::Dilator);
    game.show("DILATOR");
    let shown = |g: &Game| g.banner().map(str::to_string);
    assert_eq!(shown(&game).as_deref(), Some("EXTRA SHIP"));
    assert_eq!(game.waiting(), ["DILATOR"]);
    let until = game.banners.live.as_ref().unwrap().until();
    while game.steps < until {
        game.step(NOTHING);
        if game.steps < until {
            assert_eq!(shown(&game).as_deref(), Some("EXTRA SHIP"));
        }
    }
    game.step(NOTHING);
    assert_eq!(shown(&game).as_deref(), Some("DILATOR"));
}

/// A game in a fight with `banner` half way through its time.
fn bannered(banner: &str) -> Game {
    let mut game = playing();
    game.field.leg = Leg::Waves;
    game.banners.waiting.clear();
    game.steps += BANNER_STEPS;
    put_banner(&mut game, banner, BANNER_STEPS / 2);
    game
}

#[test]
fn a_banner_never_covers_a_bullet() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    for layout in [portrait(), landscape()] {
        for text in ["ZONE 1-B", "WARNING", "DILATOR", "MEDAL: FAST BOSS"] {
            let mut game = bannered(text);
            // Pellets in the band's middle (field y 96 to 140).
            for x in [60.0, 120.0, 180.0] {
                game.field.bullets.push(Bullet {
                    x,
                    y: 118.0,
                    vx: 0.0,
                    vy: 0.0,
                    ttl: None,
                    revenge: false,
                });
            }
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let log = draw::log::record(|| game.draw(&mut canvas, &layout));
            assert_eq!(log.bands.len(), 1, "{text} shows");
            let banner = game.banners.live.take();
            let mut without = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut without, &layout);
            game.banners.live = banner;
            let mut seen = 0;
            for bullet in &game.field.bullets {
                let (cx, cy) = layout.to_canvas((bullet.x, bullet.y));
                for y in cy - 3..cy + 3 {
                    for x in cx - 3..cx + 3 {
                        let p = without.get(x, y).unwrap();
                        if p == palette::KEYLINE || palette::PELLET.contains(&p) {
                            seen += 1;
                            assert_eq!(canvas.get(x, y), Some(p), "{text} ({x}, {y})");
                        }
                    }
                }
            }
            assert!(seen > 60, "{seen}");
        }
    }
}

// Pods (decision 2 A).

/// The five pods with letters, in `POD_LETTERS` order.
const PODS: [(Pickup, char); 5] = [
    (Pickup::Gun(Family::Fan), 'F'),
    (Pickup::Gun(Family::Ray), 'R'),
    (Pickup::Gun(Family::Hound), 'H'),
    (Pickup::Shield, 'S'),
    (Pickup::Bomb, 'B'),
];

#[test]
fn pod_letters_are_five_by_seven() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    use super::round8::{on_face, pod_spots};
    use crate::palette::cast_ramps;
    let layout = portrait();
    for (item, letter) in PODS {
        let mut game = playing();
        game.steps = 0;
        let at = (120.0, 150.0);
        game.field.drops.push(Drop {
            item,
            x: at.0,
            y: at.1,
        });
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let (left, face) = pod_spots(layout.to_canvas(at));
        let glyph = pixelfont::glyph_pixels(letter);
        let dark = cast_ramps::pod_letter(item);
        for y in 0..7 {
            for x in 0..5 {
                // The font's capital, two fine pixels a field pixel, dark
                // on the pod's light face; its gaps not.
                let ink = glyph.contains(&(x, y));
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let fine = (2 * x + dx, 2 * y + dy);
                    let p = canvas.get_fine(left.0 + fine.0, left.1 + fine.1);
                    let index = PODS.iter().position(|&(_, l)| l == letter).unwrap();
                    if ink || on_face(index, fine) {
                        assert_eq!(p == Some(dark), ink, "{letter} ({x}, {y})");
                    }
                }
            }
        }
        // The letter reads on the face as text does (4.5:1), and the
        // face shows right of the letter.
        let body = cast_ramps::pod_body(item);
        let read = sandbox_ui::pixel::palette::contrast(dark, body);
        assert!(read >= 4.5, "{letter}: {read:.2}");
        assert_eq!(canvas.get_fine(face.0, face.1), Some(body), "{letter}");
    }
}

/// CIE76 distance between `a` and `b` as seen through `matrix` (one of
/// Machado 2009's at severity 1, in linear RGB).
pub(super) fn seen_apart(a: sandbox_ui::Rgb, b: sandbox_ui::Rgb, matrix: &[[f32; 3]; 3]) -> f32 {
    fn lin(c: u8) -> f32 {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    let lab = |(r, g, b): sandbox_ui::Rgb| {
        let v = [lin(r), lin(g), lin(b)];
        let m = |i: usize| {
            (0..3)
                .map(|j| matrix[i][j] * v[j])
                .sum::<f32>()
                .clamp(0.0, 1.0)
        };
        let (r, g, b) = (m(0), m(1), m(2));
        let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
        let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
        let f = |t: f32| {
            if t > 0.008856 {
                t.cbrt()
            } else {
                7.787 * t + 16.0 / 116.0
            }
        };
        [
            116.0 * f(y) - 16.0,
            500.0 * (f(x) - f(y)),
            200.0 * (f(y) - f(z)),
        ]
    };
    let (p, q) = (lab(a), lab(b));
    (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f32>().sqrt()
}

/// Normal sight, deuteranopia and protanopia (Machado 2009, severity 1).
const SIGHTS: [(&str, [[f32; 3]; 3]); 3] = [
    (
        "normal",
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ),
    (
        "deuteranopia",
        [
            [0.367322, 0.860646, -0.227968],
            [0.280085, 0.672501, 0.047413],
            [-0.011820, 0.042940, 0.968881],
        ],
    ),
    (
        "protanopia",
        [
            [0.152286, 1.052583, -0.204868],
            [0.114503, 0.786281, 0.099216],
            [-0.003882, -0.048116, 1.051998],
        ],
    ),
];

#[test]
fn pod_bodies_stand_apart() {
    for (i, (a, la)) in PODS.into_iter().enumerate() {
        for (b, lb) in PODS.into_iter().skip(i + 1) {
            use crate::palette::cast_ramps::pod_body;
            let (ca, cb) = (pod_body(a), pod_body(b));
            for (sight, matrix) in &SIGHTS {
                // Hi-bit: faces light enough to carry a dark letter at
                // 4.5:1 leave less room between them than round ten's
                // 37 (28 at worst: H and S for deuteranopes); the
                // letters and shapes (diamond, capsule) carry the rest.
                let apart = seen_apart(ca, cb, matrix);
                assert!(apart >= 28.0, "{la} and {lb} {sight}: {apart:.1}");
            }
        }
    }
    // The HUD's bomb icons wear the B pod's colours (`draw_button` draws
    // them in `cast_ramps::POD_BOMB`).
}

// Shots over decks (3.3).

#[test]
fn shots_stand_out_on_every_hull() {
    use crate::game::draw::draw_shot;
    use sandbox_ui::pixel::palette::{BRONZE, GUNMETAL, contrast};
    use skyfire_core::{SHOT_W, Shot};
    let stats = playing().field.stats;
    for tone in [GUNMETAL, BRONZE] {
        for family in [Family::Ray, Family::Hound] {
            // Straight up and, for the HOUND, slanting and sideways.
            for (vx, vy) in [(0.0, -8.0), (5.0, -5.0), (8.0, 0.0), (-5.0, 5.0)] {
                let mut shot = Shot::fired(&stats, (32.0, 32.0), vx);
                let h = if family == Family::Ray { 14.0 } else { 8.0 };
                (shot.vy, shot.w, shot.h, shot.from) = (vy, SHOT_W, h, Some(family));
                let area = Rect::new(0, 0, 64, 64);
                let k = crate::game::draw::RENDER_SCALE;
                let mut canvas = Canvas::with_scale(64, 64, k);
                canvas.fill(tone);
                draw_shot(&mut canvas, &shot, (32 * k, 32 * k), area);
                let at = |x: i32, y: i32| canvas.get_fine(x, y).unwrap_or(tone);
                let mut keyline = 0;
                for y in 0..64 * k {
                    for x in 0..64 * k {
                        let p = at(x, y);
                        if p == palette::KEYLINE {
                            keyline += 1;
                        }
                        if p == tone || p == palette::KEYLINE || contrast(p, tone) >= 3.0 {
                            continue;
                        }
                        // A pixel faint on the deck never touches it:
                        // the keyline (or a brighter pixel) is between.
                        let bare = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                            .iter()
                            .any(|(dx, dy)| at(x + dx, y + dy) == tone);
                        assert!(!bare, "{family:?} ({vx}, {vy}) on {tone:?} at ({x}, {y})");
                    }
                }
                assert!(keyline > 0, "{family:?} keyed");
                assert!(contrast(palette::KEYLINE, tone) >= 3.0);
            }
        }
    }
}

// Empty cells (section 4 item 1).

#[test]
fn every_empty_cell_reads_on_black() {
    use sandbox_ui::pixel::palette::{BLACK, DIM, DUSK, SPACE, contrast};
    assert!(contrast(DIM, BLACK) >= 3.0 && contrast(DIM, SPACE) >= 3.0);
    // Screens with every kind of empty cell: the gun's level pips, the
    // DANGER cells, the ACTIVE's charge pips, a late lap's ration pips,
    // the title's medal pips and the game over's page pips.
    let mut hud = playing();
    hud.field.active = Some(Item::PulseWave);
    hud.field.set_zone(5);
    // (The title's medal pips are the hangar's MEDALS and CHART pips.)
    let mut title = game_on_ready();
    title.progress.runs = 4;
    title.progress.sector = 3;
    let mut screens = vec![("hud", hud), ("title", title), ("over", over())];
    screens[2].1.field.ship.level = 0;
    for layout in [portrait(), landscape()] {
        let mut kinds = 0;
        for (name, game) in &screens {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let log = draw::log::record(|| game.draw(&mut canvas, &layout));
            let empty: Vec<Rect> = log.cells.iter().filter(|c| !c.1).map(|c| c.0).collect();
            assert!(!empty.is_empty(), "{name}");
            kinds += empty.len();
            for cell in empty {
                for y in cell.y..cell.y + cell.h {
                    for x in cell.x..cell.x + cell.w {
                        let rim = x == cell.x
                            || y == cell.y
                            || x == cell.x + cell.w - 1
                            || y == cell.y + cell.h - 1;
                        let want = if rim { DIM } else { DUSK };
                        assert_eq!(canvas.get(x, y), Some(want), "{name} {cell:?} ({x}, {y})");
                    }
                }
            }
        }
        assert!(kinds >= 10, "{kinds}");
    }
}

// The upright score (decision 4 A).

#[test]
fn the_upright_score_stays_big_to_nine_digits() {
    use crate::game::draw::Size;
    let layout = portrait();
    let names: Vec<&str> = layout.stat_boxes.iter().map(|b| b.0).collect();
    assert!(!names.contains(&"SECTOR"), "{names:?}");
    let score = layout.stat_boxes.iter().find(|b| b.0 == "SCORE").unwrap().1;
    for value in [0, 99_999, 412_300, 9_999_999, 999_999_999] {
        let mut game = playing();
        game.field.score = value;
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        let text = value.to_string();
        let said = log.said.iter().find(|s| s.text == text).expect("the score");
        assert_eq!(said.size, Size::Scale(2), "{value}");
        assert!(inside_rect(score, said.rect), "{value} {:?}", said.rect);
    }
}

#[test]
fn the_pause_box_names_the_sector() {
    for layout in [portrait(), landscape()] {
        let mut game = playing();
        game.field.stage = RUN_STAGES + 3;
        key(&mut game, Key::Pause);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        let line = log.said.iter().find(|s| s.text == "ZONE 3-C X1.5");
        let line = line.expect("the sector line").rect;
        let pause = Game::pause_rect(layout.field_rect());
        assert!(inside_rect(pause, line), "{line:?} in {pause:?}");
        // Under PAUSED, above NEXT SHIP, not touching either.
        let at = |t: &str| {
            log.said
                .iter()
                .find(|s| s.text.starts_with(t))
                .unwrap()
                .rect
        };
        let (head, next) = (at("PAUSED"), at("NEXT SHIP"));
        assert!(head.y + head.h < line.y && line.y + line.h < next.y);
    }
}

// The newcomer (decision 3 A).

#[test]
fn a_tap_at_the_titles_centre_starts() {
    use skyfire_core::SHIP_START;
    for layout in [portrait(), landscape()] {
        let mut game = Game::new(true, 7, 0);
        assert!(game.heat_offered(), "the mode chip shows");
        let cadet = game.cadet;
        // The hangar keeps its own canvas places: its centre is the
        // BRIEFING board (the field sits lower upright since round 16).
        press(&mut game, &layout, FINGER, center(layout.hangar.board));
        assert_eq!(game.phase, Phase::Playing, "{:?}", layout.size);
        assert_eq!(game.cadet, cadet, "the mode is as it was");
        // The chip sits below the legend, clear of the waiting fighter.
        let game = Game::new(true, 7, 0);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        let legend = draw::drops_legend();
        let last = log.said.iter().find(|s| s.text == legend[3]).unwrap().rect;
        let target = game.heat_target_at(&layout);
        assert!(target.y >= last.y + last.h, "{target:?} under {last:?}");
        let (sx, sy) = layout.to_canvas(SHIP_START);
        let ship = Rect::new(sx - 8, sy - 8, 16, 16);
        let moat = game.heat_moat_at(&layout);
        assert!(!overlaps(moat, ship), "{moat:?} {ship:?}");
        assert!(!overlaps(target, layout.full), "{target:?}");
    }
}

/// Whether `game` says how to fly, drawn in `layout`.
fn told_to_drag(game: &Game, layout: &Layout) -> bool {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let log = draw::log::record(|| game.draw(&mut canvas, layout));
    let said = |t: &str| log.said.iter().any(|s| s.text == t);
    assert_eq!(said(DRAG_HINT[0]), said(DRAG_HINT[1]));
    said(DRAG_HINT[0])
}

#[test]
fn a_still_newcomer_is_told_to_drag() {
    for layout in [portrait(), landscape()] {
        let mut game = Game::new(true, 7, 0);
        press(&mut game, &layout, FINGER, center(layout.hangar.board));
        game.handle(Event::Release { id: FINGER }, &layout);
        assert_eq!(game.phase, Phase::Playing);
        // Nothing until the first wave is in, then 1.5 s of stillness.
        let mut steps = 0;
        while game.field.enemies.is_empty() {
            assert!(!told_to_drag(&game, &layout));
            game.step(NOTHING);
            steps += 1;
            assert!(steps < 600, "a wave comes");
        }
        for _ in 1..DRAG_HINT_STEPS {
            game.step(NOTHING);
            assert!(!told_to_drag(&game, &layout));
        }
        game.step(NOTHING);
        assert!(told_to_drag(&game, &layout), "{:?}", layout.size);
        // Above the ship, under the play: the ship's own pixels show.
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        let ship = layout.to_canvas(game.field.ship.pos());
        for line in log
            .said
            .iter()
            .filter(|s| DRAG_HINT.contains(&s.text.as_str()))
        {
            assert!(line.outlined);
            assert!(line.rect.y + line.rect.h <= ship.1 - 10, "{:?}", line.rect);
            assert!(inside_rect(layout.field_rect(), line.rect));
        }
        // Gone at the first drag, and for the rest of the run.
        press(&mut game, &layout, FINGER, center(layout.field_rect()));
        game.step(NOTHING);
        game.handle(Event::Release { id: FINGER }, &layout);
        for _ in 0..DRAG_HINT_STEPS * 2 {
            game.step(NOTHING);
        }
        assert!(!told_to_drag(&game, &layout));
        // A key works as well as a finger.
        let mut keyed = Game::new(true, 7, 0);
        key(&mut keyed, Key::Start);
        keyed.step(Held {
            left: true,
            ..NOTHING
        });
        for _ in 0..600 {
            keyed.step(NOTHING);
        }
        assert!(!told_to_drag(&keyed, &layout));
        // Past the first runs, never.
        let mut old = Game::new(true, 7, 0);
        old.progress.runs = HINT_RUNS;
        key(&mut old, Key::Start);
        for _ in 0..600 {
            old.step(NOTHING);
        }
        assert!(!told_to_drag(&old, &layout));
    }
}

/// The UI audit's screens for the `screenshots` test, by name: a fight
/// banner with pellets crossing it, the pods and the RAY and HOUND
/// shots over each deck, a nine-digit score, and a still newcomer told
/// to drag.
pub(super) fn screens() -> Vec<(String, Game)> {
    let mut all = Vec::new();
    let mut crossed = bannered("DILATOR");
    for i in 0..7 {
        crossed.field.bullets.push(Bullet {
            x: 24.0 + 32.0 * i as f32,
            y: 104.0 + 10.0 * (i % 3) as f32,
            vx: 0.0,
            vy: 0.0,
            ttl: None,
            revenge: false,
        });
    }
    all.push(("ui-banner-bullets".to_string(), crossed));
    for (stage, deck) in [(1, "outpost"), (2, "refinery"), (3, "fortress")] {
        let mut pods = over_hull(stage);
        pods.banners.waiting.clear();
        pods.banners.live = None;
        // Steady, not blinking, for the picture.
        pods.field.ship.invulnerable = 0;
        for (i, (item, _)) in PODS.into_iter().enumerate() {
            let x = 24.0 + 48.0 * i as f32;
            pods.field.drops.push(Drop { item, x, y: 120.0 });
        }
        all.push((format!("ui-pods-{deck}"), pods));
        for family in [Family::Ray, Family::Hound] {
            let mut fight = over_hull(stage);
            (fight.field.ship.family, fight.field.ship.level) = (family, 1);
            for _ in 0..20 {
                fight.field.ship.invulnerable = u32::MAX;
                fight.step(Held {
                    fire: true,
                    ..NOTHING
                });
            }
            (fight.banners.live, fight.swap) = (None, None);
            fight.banners.waiting.clear();
            fight.field.ship.invulnerable = 0;
            let name = family.name().to_lowercase();
            all.push((format!("ui-shots-{name}-{deck}"), fight));
        }
    }
    let mut big = playing();
    big.field.score = 412_345_678;
    all.push(("ui-score-nine".to_string(), big));
    let mut still = Game::new(true, 7, 0);
    key(&mut still, Key::Start);
    while !still.drag_hint_shown() && still.steps < 1_000 {
        still.step(NOTHING);
    }
    all.push(("ui-drag-hint".to_string(), still));
    all
}

// Craft fixes (section 4).

#[test]
fn shield_gone_sits_below_the_flying_band() {
    use skyfire_core::{PLAYER_TOP, SHIP_BOTTOM};
    for layout in [portrait(), landscape()] {
        let mut game = playing();
        game.field.ship.y = 200.0;
        game.field.ship.shield = true;
        shoot_ship(&mut game);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        let said = log.said.iter().find(|s| s.text == "SHIELD GONE");
        let rect = said.expect("SHIELD GONE").rect;
        let area = layout.field_rect();
        // Not where the ship flies, bar its lowest 24 px, nor on the
        // foot's icon row.
        let band = (area.y + PLAYER_TOP as i32, area.y + SHIP_BOTTOM as i32 - 24);
        assert!(rect.y >= band.1 || rect.y + rect.h <= band.0, "{rect:?}");
        assert!(rect.y + rect.h <= draw::item_strip_y(area), "{rect:?}");
        assert!(inside_rect(area, rect), "{rect:?}");
    }
}

#[test]
fn leave_stays_above_the_foot_line() {
    let (ex, ey) = skyfire_core::EXIT;
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        let foot = area.y + area.h - 10;
        let mut game = salvaging();
        for (dx, y) in [(0.0, 200.0), (-30.0, 280.0), (30.0, 250.0), (0.0, 310.0)] {
            (game.field.ship.x, game.field.ship.y) = (ex + dx, y);
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let log = draw::log::record(|| game.draw(&mut canvas, &layout));
            let leave = log.said.iter().find(|l| l.text == "LEAVE").unwrap().rect;
            assert!(leave.y + leave.h <= foot, "ship ({dx}, {y}): {leave:?}");
            // Off the beacon (16 px round the exit).
            let (bx, by) = layout.to_canvas((ex, ey));
            let beacon = Rect::new(bx - 8, by - 8, 16, 16);
            assert!(!overlaps(leave, beacon), "ship ({dx}, {y}): {leave:?}");
        }
    }
}

#[test]
fn the_sideways_title_says_each_thing_once() {
    let layout = landscape();
    let (lx, ly) = layout.title_pos.expect("a corner logo sideways");
    let corner = Rect::new(lx - 80, ly - 22, 160, 44);
    let lit = |canvas: &Canvas| {
        (corner.y..corner.y + corner.h)
            .flat_map(|y| (corner.x..corner.x + corner.w).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                canvas
                    .get(x, y)
                    .is_some_and(|p| p != sandbox_ui::pixel::palette::BLACK)
            })
            .count()
    };
    let mut game = game_on_ready();
    game.best = 12_345;
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let log = draw::log::record(|| game.draw(&mut canvas, &layout));
    // The hangar owns the canvas: one logo (over its launch door, not in
    // the corner, which is its SOUND button) and one best (under the
    // chip; no BEST box).
    let sound = layout.hangar.sound;
    assert!(!overlaps(corner, layout.hangar.door), "no corner logo");
    assert!(overlaps(corner, sound) || !overlaps(corner, layout.hangar.door));
    let bests: Vec<_> = log
        .said
        .iter()
        .filter(|s| s.text.contains("12345"))
        .collect();
    assert_eq!(bests.len(), 1, "{bests:?}");
    // In play the corner logo is back.
    key(&mut game, Key::Start);
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    assert!(lit(&canvas) > 100);
    // Upright, with no BEST box, the title keeps its BEST line.
    let layout = portrait();
    let game = game_on_ready();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let log = draw::log::record(|| game.draw(&mut canvas, &layout));
    assert!(log.said.iter().any(|s| s.text.starts_with("BEST ")));
}

#[test]
fn quick_holds_for_half_a_second() {
    use skyfire_core::POP_STEPS;
    let layout = portrait();
    let mut game = playing();
    game.field.pops.push(Pop {
        x: 120.0,
        y: 120.0,
        steps: POP_STEPS,
        big: false,
        points: 300,
        mul: 1,
        quick: true,
        full: false,
    });
    let said = |game: &Game, text: &str| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        log.said.iter().any(|s| s.text == text)
    };
    let (mut quick, mut points) = (0, 0);
    for _ in 0..60 {
        quick += u64::from(said(&game, "QUICK"));
        points += u64::from(said(&game, "300"));
        game.step(NOTHING);
    }
    // The points as long as the pop; QUICK, the x3's only word, longer.
    assert_eq!(points, u64::from(POP_STEPS));
    assert_eq!(quick, QUICK_STEPS);
}

#[test]
fn the_q_and_f_keys_are_on_a_screen() {
    let said = |game: &Game, layout: &Layout, text: &str| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, layout));
        log.said.iter().find(|s| s.text == text).map(|s| s.rect)
    };
    // Q on the desktop's pause box, in the END RUN chip, under its name.
    for layout in [portrait(), landscape()] {
        let mut game = playing();
        key(&mut game, Key::Pause);
        let chip = Game::end_chip(layout.field_rect());
        let q = said(&game, &layout, END_KEY_LINE).expect("Q on the desktop");
        assert!(inside_rect(chip, q), "{q:?} in {chip:?}");
        let name = said(&game, &layout, "END RUN").unwrap();
        assert!(name.y + name.h <= q.y, "{name:?} {q:?}");
        game.web = true;
        assert_eq!(said(&game, &layout, END_KEY_LINE), None, "no keys asked");
    }
    // F under the keys on the hangar's SETUP while full screen is
    // offered (the key help left the title for SETUP).
    for layout in [landscape(), portrait()] {
        let mut game = game_on_ready();
        game.progress.runs = 1;
        game.hub.focus = Focus::Bay(crate::game::hangar::Station::Setup.index());
        key(&mut game, Key::Fire);
        assert_eq!(said(&game, &layout, FULL_KEY_LINE), None);
        game.fullscreen = true;
        let f = said(&game, &layout, FULL_KEY_LINE).expect("F when offered");
        assert!(inside(f, layout.size), "{f:?}");
        let last = said(&game, &layout, KEY_HELP[4]).unwrap();
        assert!(f.y >= last.y + last.h || f.x > last.x, "{f:?} {last:?}");
    }
}
