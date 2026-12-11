//! Round eight's screens: three gun families (their shots, pods, the
//! HUD's gun and the swap), plated heavies (their rim and sparks), and
//! the new rules' bests.

use super::*;
use crate::game::draw;
use crate::game::draw::RENDER_SCALE;
use crate::game::draw::{draw_shot, hound_look};
use crate::palette::cast_ramps;
use crate::palette::field_ramps::{self as inks, bullet_only};
use crate::sprites::hibit_field::{HOUND_SIDE, HOUND_SLANT, HOUND_UP};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::Look;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::ramp::is_ramp_step;
use skyfire_core::{Family, SHOT_H, SHOT_W, Shot};

/// Every look a shot can take: the three families and no family (wing
/// pods, drones, shards).
const LOOKS: [Option<Family>; 4] = [
    Some(Family::Fan),
    Some(Family::Ray),
    Some(Family::Hound),
    None,
];

/// A shot of `family` at field `(x, y)` flying `(vx, vy)`, its hit box
/// `w` x `h`.
fn shot(
    family: Option<Family>,
    (x, y): (f32, f32),
    (vx, vy): (f32, f32),
    (w, h): (f32, f32),
) -> Shot {
    let mut shot = Shot::fired(&playing().field.stats, (x, y), vx);
    (shot.vy, shot.w, shot.h, shot.from) = (vy, w, h, family);
    shot
}

/// A family's shot as the game makes it: the RAY's long bolt, a 2 x 8
/// otherwise.
fn gun_shot(family: Option<Family>, at: (f32, f32)) -> Shot {
    let h = if family == Some(Family::Ray) {
        14.0
    } else {
        SHOT_H
    };
    shot(family, at, (0.0, -8.0), (SHOT_W, h))
}

/// The fine pixels `shot` alone paints on a clear canvas at render
/// scale 2, from its centre, with their colours: its ramp steps and
/// keyline, not the light it adds round itself.
fn shot_pixels(shot: &Shot) -> Vec<((i32, i32), Rgb)> {
    let area = Rect::new(0, 0, 64, 64);
    let mut canvas = Canvas::with_scale(64, 64, RENDER_SCALE);
    draw_shot(&mut canvas, shot, (64, 64), area);
    let mut drawn = Vec::new();
    for y in 0..128 {
        for x in 0..128 {
            let color = canvas.get_fine(x, y).unwrap();
            if color != master::BLACK && is_ramp_step(color) {
                drawn.push(((x - 64, y - 64), color));
            }
        }
    }
    drawn
}

/// The ramp a family's shot draws in.
fn shot_ramp(family: Option<Family>) -> sandbox_ui::pixel::Ramp {
    match family {
        Some(Family::Ray) => inks::RAY_RAMP,
        Some(Family::Hound) => inks::HOUND_INKS[0],
        _ => inks::BOLT_RAMP,
    }
}

#[test]
fn player_shots_avoid_the_pellet_hues() {
    for family in LOOKS {
        // What it draws keeps to its ramp, none of it a bullet's.
        let ramp = shot_ramp(family);
        let drawn = shot_pixels(&gun_shot(family, (0.0, 0.0)));
        assert!(!drawn.is_empty(), "{family:?}");
        for (_, color) in drawn {
            assert!(ramp.contains(&color), "{family:?}: {color:?}");
            assert!(!bullet_only(color), "{family:?}: {color:?}");
        }
    }
    // And the pellet wears them: its body is a bullet's own.
    assert!(bullet_only(palette::PELLET[1]));
}

#[test]
fn each_family_draws_its_own_shot() {
    let k = RENDER_SCALE;
    let looks = [Family::Fan, Family::Ray, Family::Hound].map(|family| {
        let shot = gun_shot(Some(family), (0.0, 0.0));
        let drawn = shot_pixels(&shot);
        assert!(!drawn.is_empty(), "{family:?}");
        // Within its box (in field px): the hit box, or the HOUND's 4 px
        // head.
        let half = match family {
            Family::Hound => (2, SHOT_H as i32 / 2),
            _ => (shot.w as i32 / 2, shot.h as i32 / 2),
        };
        let top = drawn.iter().map(|&((_, y), _)| y).min().unwrap();
        let bottom = drawn.iter().map(|&((_, y), _)| y).max().unwrap();
        for &((x, y), _) in &drawn {
            let (x, y) = (x.div_euclid(k), y.div_euclid(k));
            assert!(x >= -half.0 && x <= half.0, "{family:?} x {x}");
            assert!(y >= -half.1 && y < half.1, "{family:?} y {y}");
        }
        // As tall as its hit box: the RAY's bolt is the long one.
        assert_eq!(bottom - top + 1, shot.h as i32 * k, "{family:?}");
        // Its body (step 5 of its ramp) is its family's alone.
        let body = shot_ramp(Some(family))[5];
        assert!(drawn.iter().any(|&(_, c)| c == body), "{family:?}");
        (body, drawn)
    });
    for (i, a) in looks.iter().enumerate() {
        for b in &looks[i + 1..] {
            assert_ne!(a.0, b.0);
            assert_ne!(a.1, b.1);
        }
    }
    // The RAY is one bolt, the FAN two (in field px).
    let columns = |drawn: &[((i32, i32), Rgb)]| {
        let mut xs: Vec<i32> = drawn
            .iter()
            .filter(|&&(_, c)| c != palette::KEYLINE)
            .map(|&((x, _), _)| x.div_euclid(k))
            .collect();
        xs.sort();
        xs.dedup();
        xs
    };
    assert_eq!(columns(&looks[0].1), [-1, 1]);
    assert_eq!(columns(&looks[1].1), [-1, 0]);
}

#[test]
fn a_hound_dart_points_where_it_flies() {
    let up = |look: Look| (look.flip_x, look.flip_y);
    // A heading, the art for it and its flips.
    type Case = ((f32, f32), &'static [&'static str], (bool, bool));
    let cases: [Case; 8] = [
        ((0.0, -6.0), &HOUND_UP, (false, false)),
        ((4.0, -4.0), &HOUND_SLANT, (false, false)),
        ((6.0, 0.0), &HOUND_SIDE, (false, false)),
        ((4.0, 4.0), &HOUND_SLANT, (false, true)),
        ((0.0, 6.0), &HOUND_UP, (false, true)),
        ((-4.0, 4.0), &HOUND_SLANT, (true, true)),
        ((-6.0, 0.0), &HOUND_SIDE, (true, false)),
        ((-4.0, -4.0), &HOUND_SLANT, (true, false)),
    ];
    for ((vx, vy), rows, flips) in cases {
        let (art, look) = hound_look(vx, vy);
        assert_eq!((art, up(look)), (rows, flips), "({vx}, {vy})");
    }
    // A dart leaving the ship 0.7 px a step sideways still points up.
    assert_eq!(hound_look(0.7, -6.0).0, &HOUND_UP[..]);
}

#[test]
fn player_shots_draw_under_enemy_bullets() {
    let layout = landscape();
    for family in LOOKS {
        let draw = |with_shot: bool| {
            let mut game = playing();
            game.banners.live = None;
            game.field.ship.x = 40.0;
            let at = (150.0, 120.0);
            game.field.bullets.push(Bullet {
                x: at.0,
                y: at.1,
                vx: 0.0,
                vy: 0.0,
                ttl: None,
                revenge: false,
            });
            if with_shot {
                game.field.shots.push(gun_shot(family, at));
            }
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            (canvas, layout.to_canvas(at))
        };
        let ((plain, (x, y)), (shot, _)) = (draw(false), draw(true));
        // The pellet (6 x 6 round its centre) is whole over the shot.
        for dy in -2..2 {
            for dx in -2..2 {
                let p = (x + dx, y + dy);
                assert_eq!(plain.get(p.0, p.1), shot.get(p.0, p.1), "{family:?} {p:?}");
            }
        }
    }
}

// Gun pods.

/// Where the pod centred on field pixel `(cx, cy)` has its letter's top
/// left and its face, in fine pixels.
pub(super) fn pod_spots((cx, cy): (i32, i32)) -> ((i32, i32), (i32, i32)) {
    use crate::sprites::hibit_cast::{LETTER_AT, POD_FACE};
    let k = RENDER_SCALE;
    let (fx, fy) = (cx * k, cy * k);
    let left = (fx - 12 + LETTER_AT.0, fy - 12 + LETTER_AT.1);
    (left, (fx + POD_FACE.0, fy + POD_FACE.1))
}

/// Whether the pod for letter `index` shows its face (not a facet or
/// its rim) under the letter's fine `(x, y)`: where a gap in the letter
/// must not read as the letter.
pub(super) fn on_face(index: usize, (x, y): (i32, i32)) -> bool {
    use crate::sprites::hibit_cast::{GUN_POD, ITEM_POD, LETTER_AT};
    let pod = if index < 3 { &GUN_POD[0] } else { &ITEM_POD[0] };
    let (px, py) = ((LETTER_AT.0 + x) as usize, (LETTER_AT.1 + y) as usize);
    pod.get(py)
        .and_then(|r| r.as_bytes().get(px))
        .is_some_and(|&b| b == b'5' || b == b'6')
}

/// Whether the hi-bit pod letter `index` has ink at fine `(x, y)`.
pub(super) fn letter_ink(index: usize, (x, y): (i32, i32)) -> bool {
    let rows = &crate::sprites::hibit_cast::POD_LETTERS[index];
    rows.get(y as usize)
        .and_then(|r| r.as_bytes().get(x as usize))
        .is_some_and(|&b| b != b'.')
}

#[test]
fn gun_pods_show_their_letter() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    let layout = landscape();
    let mut seen = Vec::new();
    for family in Family::ALL {
        let mut game = playing();
        game.banners.live = None;
        game.steps = 0;
        let at = (120.0, 150.0);
        game.field.drops.push(Drop {
            item: Pickup::Gun(family),
            x: at.0,
            y: at.1,
        });
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let item = Pickup::Gun(family);
        let (left, face) = pod_spots(layout.to_canvas(at));
        let index = draw::family_index(family);
        let dark = cast_ramps::pod_letter(item);
        for y in 0..14 {
            for x in 0..10 {
                let p = canvas.get_fine(left.0 + x, left.1 + y);
                // The letter dark, its gaps not.
                let ink = letter_ink(index, (x, y));
                if ink || on_face(index, (x, y)) {
                    assert_eq!(p == Some(dark), ink, "{family:?} ({x}, {y})");
                }
            }
        }
        let name = family.letter().to_string();
        assert_eq!(item_look(item).0, name);
        // The diamond's face in the family's colours, right of the
        // letter.
        let body = cast_ramps::pod_body(item);
        assert_eq!(canvas.get_fine(face.0, face.1), Some(body), "{family:?}");
        seen.push(index);
    }
    seen.dedup();
    assert_eq!(seen.len(), 3, "each family its own letter");
}

#[test]
fn gun_pods_are_the_item_size_and_stand_out_on_every_hull() {
    use crate::sprites::hibit_cast::{GUN_POD, ITEM_POD, LETTER_AT};
    use sandbox_ui::pixel::palette::contrast;
    let fine = ITEM_SIZE * RENDER_SCALE as f32;
    for frame in GUN_POD.iter().chain(&ITEM_POD) {
        assert_eq!(frame.len() as f32, fine);
        assert!(frame.iter().all(|row| row.len() as f32 == fine));
    }
    // Every 5 x 7 letter (10 x 14 fine) sits inside its pod, on the face.
    for index in 0..5 {
        let pod = if index < 3 { &GUN_POD[0] } else { &ITEM_POD[0] };
        for y in 0..14 {
            for x in 0..10 {
                let px = (LETTER_AT.0 + x) as usize;
                let py = (LETTER_AT.1 + y) as usize;
                if letter_ink(index, (x, y)) {
                    assert_ne!(pod[py].as_bytes()[px], b'.', "{index} ({px}, {py})");
                }
            }
        }
    }
    for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        let tiles = palette::tiles(theme);
        for tone in tiles.hull.into_iter().chain(tiles.glow) {
            for family in Family::ALL {
                // The face or its keyline.
                let body = cast_ramps::pod_body(Pickup::Gun(family));
                let edge = contrast(body, tone).max(contrast(palette::KEYLINE, tone));
                assert!(edge >= 3.0, "{family:?} on {theme:?} {tone:?}: {edge:.2}");
            }
        }
    }
    for family in Family::ALL {
        let item = Pickup::Gun(family);
        let body = cast_ramps::pod_body(item);
        assert!(contrast(body, palette::KEYLINE) >= 3.0, "{family:?}");
        // The dark letter reads on the face as text does.
        let letter = contrast(cast_ramps::pod_letter(item), body);
        assert!(letter >= 4.5, "{family:?}: {letter:.2}");
    }
}

// The HUD's gun.

#[test]
fn the_hud_shows_the_gun() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    use crate::game::draw::{GUN_ICON_X, GUN_PIP_X, item_strip_y};
    for layout in [landscape(), portrait()] {
        let area = layout.field_rect();
        let icon = (area.x + GUN_ICON_X + 6, item_strip_y(area) + 6);
        let pip = (area.x + GUN_PIP_X + 2, area.y + area.h - 7);
        for family in Family::ALL {
            for level in [0, 1] {
                let mut game = playing();
                game.banners.live = None;
                game.field.ship.family = family;
                game.field.ship.level = level;
                let mut canvas = Canvas::new(layout.size.0, layout.size.1);
                let log = draw::log::record(|| game.draw(&mut canvas, &layout));
                // The held family's pod, its face right of its letter,
                // its letter dark.
                let item = Pickup::Gun(family);
                let (left, face) = pod_spots(icon);
                let body = cast_ramps::pod_body(item);
                assert_eq!(canvas.get_fine(face.0, face.1), Some(body), "{family:?}");
                let index = draw::family_index(family);
                let (x0, y0) = (0..10)
                    .flat_map(|y| (0..10).map(move |x| (x, y)))
                    .find(|&p| letter_ink(index, p))
                    .unwrap();
                let ink = canvas.get_fine(left.0 + x0, left.1 + y0);
                assert_eq!(ink, Some(cast_ramps::pod_letter(item)));
                // The first level's pip, lit once the gun is up.
                let lit = if level > 0 {
                    master::GOLD
                } else {
                    master::DUSK
                };
                assert_eq!(canvas.get(pip.0, pip.1), Some(lit), "level {level}");
                assert!(log.said.iter().all(|s| s.text != "PWR"));
            }
        }
    }
}

#[test]
fn the_pause_names_the_gun_and_its_level() {
    use crate::game::draw::Size;
    for layout in [landscape(), portrait()] {
        let area = layout.field_rect();
        let mut game = playing();
        (game.field.ship.family, game.field.ship.level) = (Family::Ray, 1);
        key(&mut game, Key::Pause);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        let line = log.said.iter().find(|s| s.text == "GUN RAY 1");
        let line = line.expect("the gun line");
        assert_eq!(line.size, Size::Scale(2));
        assert_eq!(line.color, palette::gun_text(Family::Ray));
        // In the pause box, under NEXT SHIP and above the MUSIC chip.
        let pause = Game::pause_rect(area);
        let music = Game::music_chip(area);
        let next = log.said.iter().find(|s| s.text.starts_with("NEXT SHIP"));
        let next = next.unwrap().rect;
        assert!(line.rect.x >= pause.x && line.rect.x + line.rect.w <= pause.x + pause.w);
        assert!(line.rect.y >= next.y + next.h, "{:?} {next:?}", line.rect);
        assert!(
            line.rect.y + line.rect.h <= music.y,
            "{:?} {music:?}",
            line.rect
        );
    }
    // Each family by its name, at level 0 after a loss.
    let mut game = playing();
    for family in Family::ALL {
        game.field.ship.family = family;
        game.field.ship.level = 0;
        assert_eq!(game.gun_line(), format!("GUN {} 0", family.name()));
    }
}

// The swap, the points a full gun pays, and the hints.

/// What `game` says on the landscape layout now.
fn texts(game: &Game) -> Vec<draw::log::Said> {
    let layout = landscape();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw::log::record(|| game.draw(&mut canvas, &layout)).said
}

/// Whether `text` is on a banner now or waiting for one.
fn bannered(game: &Game, text: &str) -> bool {
    let up = game.banner() == Some(text);
    up || game.waiting().into_iter().any(|b| b == text)
}

#[test]
fn a_gun_swap_calls_out_its_family_and_says_it_once() {
    let mut game = playing();
    game.banners.live = None;
    game.field.ship.family = Family::Ray;
    game.step(NOTHING);
    assert_eq!(game.swap, Some((Family::Ray, game.steps)));
    assert!(bannered(&game, flavour(Family::Ray)));
    // RAY over the ship, in the RAY's text colour (its shots' sky: the
    // pod's blue is too dark for words), for `SWAP_STEPS`.
    let said = texts(&game);
    let call = said.iter().find(|s| s.text == "RAY").expect("the callout");
    assert!(call.outlined);
    assert_eq!(call.color, palette::gun_text(Family::Ray));
    let ship = landscape().to_canvas(game.field.ship.pos());
    assert!(call.rect.y + call.rect.h <= ship.1 - 8, "{:?}", call.rect);
    for _ in 1..SWAP_STEPS {
        game.step(NOTHING);
    }
    assert!(texts(&game).iter().any(|s| s.text == "RAY"));
    game.step(NOTHING);
    assert!(texts(&game).iter().all(|s| s.text != "RAY"));
    // The next swap calls out, but its flavour waits for another run.
    game.banners.waiting.clear();
    game.banners.live = None;
    game.field.ship.family = Family::Hound;
    game.step(NOTHING);
    assert!(texts(&game).iter().any(|s| s.text == "HOUND"));
    assert!(!bannered(&game, flavour(Family::Hound)));
    // A lost ship keeps its gun: no swap.
    let swap = game.swap;
    shoot_ship(&mut game);
    assert_eq!(game.swap, swap);
}

#[test]
fn every_flavour_and_the_ray_hint_fit_a_banner() {
    let width = skyfire_core::WIDTH as i32 - 16;
    for text in Family::ALL.map(flavour).into_iter().chain([RAY_HINT]) {
        assert!(sandbox_ui::pixel::text::drawable(text), "{text}");
        assert!(pixelfont::text_size(text, 2).0 <= width, "{text}");
    }
}

#[test]
fn a_full_gun_pod_pops_its_points_and_a_raise_does_not() {
    for (level, paid) in [(0, false), (MAX_LEVEL, true)] {
        let mut game = playing();
        game.banners.live = None;
        game.field.ship.level = level;
        let (x, y) = game.field.ship.pos();
        game.field.drops.push(Drop {
            item: Pickup::Gun(Family::Fan),
            x,
            y,
        });
        let score = game.field.score;
        game.step(NOTHING);
        assert!(game.field.drops.is_empty(), "taken");
        assert_eq!(game.bonus.is_some(), paid, "level {level}");
        let points = game.field.score - score;
        assert_eq!(points >= skyfire_core::ITEM_POINTS, paid, "{points}");
        let popped = texts(&game).iter().any(|s| s.text == "+500");
        assert_eq!(popped, paid, "level {level}");
    }
}

// Plated heavies.

/// A game at run sector `sector` (CADET if `cadet`) with one enemy of
/// the wave's kind parked at field (120, 100), and nothing else.
fn parked(wave: Wave, sector: u32, cadet: bool) -> Game {
    let mut game = game_on_ready();
    if cadet {
        key(&mut game, Key::Left);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.cadet_run(), cadet);
    game.field.leg = Leg::Boss;
    game.banners.live = None;
    game.field.stage = sector;
    game.field.spawn(wave, None);
    game.field.enemies.truncate(1);
    let enemy = &mut game.field.enemies[0];
    (enemy.x, enemy.y) = (120.0, 100.0);
    game
}

/// Fine pixels.
type Cells = Vec<(i32, i32)>;

/// Where `game`'s first enemy's art is drawn on `layout`: its frame now
/// as fine cells, and the fine cells its plated rim covers, the lowest
/// two of each column.
fn enemy_cells(game: &Game, layout: &Layout) -> (Cells, Cells, Rgb) {
    use sandbox_ui::pixel::fine::Art;
    let k = RENDER_SCALE;
    let enemy = &game.field.enemies[0];
    let rect = enemy.rect();
    let frame = ((game.steps + enemy.x as u64) / 8 % 2) as usize;
    let (x, y) = layout.to_canvas((rect.x, rect.y));
    let (x, y) = (x * k, y * k);
    let (frames, _) = draw::enemy_cast(enemy.kind);
    let art = frames[frame];
    let (w, h) = art.size();
    let cells = (0..h)
        .flat_map(|r| (0..w).map(move |c| (c, r)))
        .filter(|&(c, r)| art.row(r as usize)[c as usize] != b'.')
        .map(|(c, r)| (x + c, y + r))
        .collect();
    let rim = draw::underside(&art)
        .into_iter()
        .flat_map(|(c, r)| [(x + c, y + r - 1), (x + c, y + r)])
        .collect();
    (cells, rim, cast_ramps::PLATE_RIM)
}

#[test]
fn plated_heavies_wear_a_rim_from_their_sector_and_never_in_cadet() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    use skyfire_core::PLATE_FROM;
    let layout = landscape();
    let waves = [
        Wave::Gunship { x: 120.0 },
        Wave::Column { x: 120.0, count: 1 },
    ];
    for wave in waves {
        for (sector, cadet) in [
            (PLATE_FROM - 1, false),
            (PLATE_FROM, false),
            (PLATE_FROM, true),
        ] {
            let game = parked(wave, sector, cadet);
            let enemy = game.field.enemies[0];
            let rimmed = enemy.kind.plated() && sector >= PLATE_FROM && !cadet;
            assert_eq!(game.field.is_plated(&enemy), rimmed, "{:?}", enemy.kind);
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            let (cells, under, color) = enemy_cells(&game, &layout);
            let rim = under
                .iter()
                .filter(|&&(x, y)| canvas.get_fine(x, y) == Some(color))
                .count();
            let want = if rimmed { under.len() } else { 0 };
            assert_eq!(rim, want, "{:?} sector {sector} cadet {cadet}", enemy.kind);
            // Only the underside: the rest keeps its colours.
            let silver = cells
                .iter()
                .filter(|&&(x, y)| canvas.get_fine(x, y) == Some(color))
                .count();
            assert_eq!(silver, want, "{:?}", enemy.kind);
        }
    }
    // Every plated kind's colours leave the rim apart.
    for kind in KINDS.into_iter().filter(|k| k.plated()) {
        let (frames, inks) = draw::enemy_cast(kind);
        for art in frames {
            for symbol in sandbox_ui::pixel::fine::Art::symbols(&art) {
                let ink = sandbox_ui::pixel::fine::ink(symbol, &inks);
                assert_ne!(ink, Some(cast_ramps::PLATE_RIM), "{kind:?}");
            }
        }
    }
}

/// The pixels of `game` drawn on `layout` round field point `(x, y)`
/// (8 px each way) in any of `colors`.
fn lit_round(game: &Game, layout: &Layout, (x, y): (f32, f32), colors: &[Rgb]) -> usize {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, layout);
    let (cx, cy) = layout.to_canvas((x, y));
    (cy - 8..cy + 8)
        .flat_map(|y| (cx - 8..cx + 8).map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.get(x, y).is_some_and(|c| colors.contains(&c)))
        .count()
}

/// The colour most of the gunship's art wears, in `inks`.
fn gunship_body(inks: sandbox_ui::pixel::ramp::Inks) -> Rgb {
    use sandbox_ui::pixel::fine::{Art, ink};
    let (frames, _) = draw::enemy_cast(Kind::Gunship);
    let art = frames[0];
    let mut counts = std::collections::BTreeMap::new();
    for r in 0..art.size().1 as usize {
        for &symbol in art.row(r).iter().filter(|&&b| b != b'.') {
            *counts.entry(symbol).or_insert(0) += 1;
        }
    }
    let body = counts.into_iter().max_by_key(|&(_, n)| n).unwrap().0;
    ink(body, &inks).unwrap()
}

#[test]
fn a_plated_hit_throws_sparks_instead_of_the_flash() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    use skyfire_core::PLATE_FROM;
    let layout = landscape();
    let canvas = |game: &Game| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        canvas
    };
    let mut game = parked(Wave::Gunship { x: 120.0 }, PLATE_FROM, false);
    let enemy = game.field.enemies[0];
    let rect = enemy.rect();
    game.field.enemies[0].flash = 2;
    let spark = Spark {
        x: enemy.x,
        y: rect.y + rect.h + 2.0,
        step: game.steps,
    };
    // No white flash on the gunship: its body keeps its teal.
    game.sparks.push(spark);
    let teal = gunship_body(cast_ramps::GUNSHIP);
    assert!(lit_round(&game, &layout, (enemy.x, enemy.y), &[teal]) > 10);
    // The sparks alone, the flash over.
    game.field.enemies[0].flash = 0;
    for age in 0..=SPARK_STEPS {
        game.steps = spark.step + age;
        let with = canvas(&game);
        let sparks = std::mem::take(&mut game.sparks);
        let without = canvas(&game);
        game.sparks = sparks;
        let mut changed = 0;
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                if with.get(x, y) != without.get(x, y) {
                    let color = with.get(x, y).unwrap();
                    assert!(palette::SPARK.contains(&color), "{color:?}");
                    changed += 1;
                }
            }
        }
        // Three 2 x 2 sparks while they last, then none.
        let live = age < SPARK_STEPS;
        assert_eq!(changed > 0, live, "age {age}: {changed}");
        assert!(changed <= 4 * SPARK_COUNT, "age {age}: {changed}");
    }
    // Unplated, the same hit flashes as before.
    let mut flat = parked(Wave::Gunship { x: 120.0 }, PLATE_FROM - 1, false);
    flat.field.enemies[0].flash = 2;
    flat.sparks = vec![spark];
    flat.steps = spark.step;
    let flashed = gunship_body(cast_ramps::FLASHED);
    assert_ne!(flashed, teal);
    assert!(lit_round(&flat, &layout, (enemy.x, enemy.y), &[flashed]) > 10);
}

/// A game at sector `PLATE_FROM` holding `family`, its ship under a
/// gunship held at (120, 100), firing for `steps` steps; and whether it threw
/// sparks on the way.
fn firing_at_plate(family: Family, steps: u32) -> (Game, bool) {
    let mut game = parked(Wave::Gunship { x: 120.0 }, skyfire_core::PLATE_FROM, false);
    game.field.ship.family = family;
    game.field.ship.invulnerable = 10 * steps;
    game.step(NOTHING);
    game.banners.waiting.clear();
    game.field.ship.x = 120.0;
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    let mut sparked = false;
    for _ in 0..steps {
        // Held in place: the gunship's path would fly it off.
        if let Some(enemy) = game.field.enemies.first_mut() {
            (enemy.x, enemy.y) = (120.0, 100.0);
        }
        game.step(fire);
        sparked |= !game.sparks.is_empty();
    }
    (game, sparked)
}

#[test]
fn plated_hits_throw_sparks_and_the_fan_learns_the_ray_cuts_armour() {
    let (mut fan, sparked) = firing_at_plate(Family::Fan, 60);
    assert!(sparked);
    assert!(bannered(&fan, RAY_HINT), "{:?}", fan.waiting());
    // Once a run.
    fan.banners.waiting.clear();
    fan.banners.live = None;
    for _ in 0..60 {
        fan.step(NOTHING);
    }
    assert!(!bannered(&fan, RAY_HINT));
    // The RAY is not plated: no sparks, no hint.
    let (ray, sparked) = firing_at_plate(Family::Ray, 60);
    assert!(!sparked);
    assert!(!bannered(&ray, RAY_HINT));
}

// The title's legend.

#[test]
fn the_legend_shows_the_three_gun_pods_on_one_line() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // (On the first launch's BRIEFING board, where the title had it.)
    use crate::game::draw::{LEGEND_POD_PITCH, board_origin};
    for layout in [landscape(), portrait()] {
        let mut game = game_on_ready();
        game.steps = 0;
        assert_eq!(draw::legend_page(game.steps), 0);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        let area = layout.hangar.board;
        let (x, y) = board_origin(&layout.hangar);
        let top = y + 22;
        let mut right = 0;
        for (k, family) in Family::ALL.into_iter().enumerate() {
            let cx = x + 6 + k as i32 * LEGEND_POD_PITCH;
            let body = cast_ramps::pod_body(Pickup::Gun(family));
            let (_, face) = pod_spots((cx, top + 6));
            assert_eq!(canvas.get_fine(face.0, face.1), Some(body), "{family:?}");
            right = cx + 6;
        }
        let line = log.said.iter().find(|s| s.text == "GUN: NEW OR UP");
        let line = line.expect("the gun pods' line").rect;
        assert!(line.x > right, "{line:?} after {right}");
        assert!(line.x + line.w <= area.x + area.w, "{line:?}");
        assert!(line.y <= top + 6 && top + 6 < line.y + line.h, "{line:?}");
        // No word of a wider shot.
        assert!(log.said.iter().all(|s| s.text != "WIDER SHOT"));
    }
}

// The new rules' bests.

/// The storage keys of the bests before round eight: read by nothing,
/// written by nothing.
const OLD_KEYS: [&str; 4] = [
    "skyfire.best",
    "skyfire.splits",
    "skyfire.best.cadet",
    "skyfire.splits.cadet",
];

/// A game loaded from `store`.
fn loaded(store: &[(String, String)]) -> Game {
    let mut game = Game::new(false, 1, 0);
    game.load(|key| store.iter().find(|(k, _)| k == key).map(|(_, t)| t.clone()));
    game
}

/// Whether the title says `NEW RULES`.
fn says_new_rules(game: &Game) -> bool {
    texts(game).iter().any(|s| s.text == NEW_RULES_LINE)
}

#[test]
fn the_new_rules_keep_their_bests_apart_and_say_so_once() {
    let old = |key: &str, text: &str| (key.to_string(), text.to_string());
    let mut store = vec![
        old("skyfire.best", "90000"),
        old("skyfire.splits", "10000,20000"),
        old("skyfire.best.cadet", "50000"),
        old("skyfire.best.h1", "70000"),
        old(PROGRESS_KEY, "runs=5;sector=4;normal=4;heat=1"),
    ];
    let mut game = loaded(&store);
    // The old bests are not this round's to beat.
    assert_eq!((game.best, game.rival.clone()), (0, vec![]));
    game.pick_heat(1);
    assert_eq!(game.best, 0);
    game.pick_mode(true, 0);
    assert_eq!(game.best, 0);
    game.pick_mode(false, 0);
    assert!(game.new_rules());
    assert!(says_new_rules(&game));
    // The first run under them ends the news, and keeps the round.
    key(&mut game, Key::Start);
    assert_eq!(game.progress.rules, RULES);
    game.field.leg = Leg::Boss;
    game.field.score = 1_000;
    game.step(NOTHING);
    let saves = game.saves();
    assert!(saves.contains(&(STORAGE_KEY.to_string(), "1000".to_string())));
    for (key, _) in &saves {
        assert!(!OLD_KEYS.contains(&key.as_str()), "{key} written");
        assert!(!key.starts_with("skyfire.best.h"), "{key} written");
    }
    store.retain(|(k, _)| saves.iter().all(|(s, _)| s != k));
    store.extend(saves);
    let mut again = loaded(&store);
    assert_eq!(again.best, 1_000);
    assert!(!again.new_rules());
    assert!(!says_new_rules(&again));
    // The old values are still there, untouched.
    for (key, text) in [("skyfire.best", "90000"), ("skyfire.best.cadet", "50000")] {
        let kept = store
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, t)| t.as_str());
        assert_eq!(kept, Some(text));
    }
    again.pick_mode(true, 0);
    assert_eq!(again.best, 0, "CADET's best starts afresh too");
    // A new pilot is never told.
    let new = loaded(&[]);
    assert!(!new.new_rules());
    assert!(!says_new_rules(&new));
}

// Screenshots.

/// A busy fight with the ship holding `family` at `level`, firing for a
/// while (it cannot be hit).
fn flying(family: Family, level: u32) -> Game {
    let mut game = playing();
    busy(&mut game);
    game.banners.live = None;
    game.field.ship.family = family;
    game.field.ship.level = level;
    game.field.ship.invulnerable = u32::MAX;
    game.step(NOTHING);
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    for _ in 0..24 {
        game.step(fire);
    }
    // Steady frames: no swap callout, no banner, no lance beam over
    // the shots, the ship drawn (not blinking).
    game.swap = None;
    game.banners.live = None;
    game.banners.waiting.clear();
    game.field.lance = 0;
    game.field.ship.invulnerable = 0;
    game
}

/// A plated gunship over the ship holding `family`, under its fire.
/// Under FAN fire it stops while the plate throws sparks; the RAY's
/// bolts throw none, so it stops once they hit (the gunship flashes).
fn plate_fight(family: Family) -> Game {
    let (mut game, _) = firing_at_plate(family, 1);
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    for _ in 0..120 {
        let hit = game.field.enemies.first().is_some_and(|e| e.flash > 0);
        if game.sparks.len() >= 2 || (family == Family::Ray && hit) {
            break;
        }
        game.step(fire);
    }
    game.banners.live = None;
    game.banners.waiting.clear();
    game.swap = None;
    game.field.ship.invulnerable = 0;
    game
}

/// Round eight's screens for the `screenshots` test, by name: each
/// family on a busy field, the five pods side by side, a plated gunship
/// under FAN and RAY fire, the HUD's gun at levels 0 and 1, the pause,
/// a swap's callout, a full pod's points and the NEW RULES title.
pub(super) fn screens() -> Vec<(&'static str, Game)> {
    let mut all = vec![
        ("r8-fan", flying(Family::Fan, 1)),
        ("r8-ray", flying(Family::Ray, 1)),
        ("r8-hound", flying(Family::Hound, 1)),
    ];
    let mut pods = playing();
    pods.banners.live = None;
    let items = Family::ALL
        .map(Pickup::Gun)
        .into_iter()
        .chain([Pickup::Shield, Pickup::Bomb]);
    for (i, item) in items.enumerate() {
        let x = 40.0 + 40.0 * i as f32;
        pods.field.drops.push(Drop { item, x, y: 150.0 });
    }
    all.push(("r8-pods", pods));
    all.push(("r8-plate-fan", plate_fight(Family::Fan)));
    all.push(("r8-plate-ray", plate_fight(Family::Ray)));
    for (screen, level) in [("r8-hud-0", 0), ("r8-hud-1", 1)] {
        let mut hud = playing();
        hud.banners.live = None;
        (hud.field.ship.family, hud.field.ship.level) = (Family::Ray, level);
        all.push((screen, hud));
    }
    let mut paused = playing();
    (paused.field.ship.family, paused.field.ship.level) = (Family::Hound, 1);
    paused.field.take_item(Item::SeekerChip);
    paused.field.take_item(Item::HeavySlugs);
    key(&mut paused, Key::Pause);
    all.push(("r8-paused", paused));
    let mut swap = playing();
    swap.banners.live = None;
    swap.field.ship.family = Family::Ray;
    for _ in 0..6 {
        swap.step(NOTHING);
    }
    swap.banners.waiting.clear();
    all.push(("r8-swap", swap));
    let mut bonus = playing();
    bonus.banners.live = None;
    bonus.field.ship.level = MAX_LEVEL;
    let (x, y) = bonus.field.ship.pos();
    bonus.field.drops.push(Drop {
        item: Pickup::Gun(Family::Fan),
        x,
        y,
    });
    for _ in 0..6 {
        bonus.step(NOTHING);
    }
    all.push(("r8-bonus", bonus));
    let mut news = loaded(&[(PROGRESS_KEY.to_string(), "runs=5;normal=4".to_string())]);
    news.steps = 0;
    all.push(("r8-new-rules", news));
    all
}
