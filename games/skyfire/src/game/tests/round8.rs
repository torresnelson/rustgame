//! Round eight's screens: three gun families (their shots, pods, the
//! HUD's gun and the swap), plated heavies (their rim and sparks), and
//! the new rules' bests.

use super::*;
use crate::game::draw::{draw_shot, hound_look};
use crate::sprites::{HOUND_SIDE, HOUND_SLANT, HOUND_UP};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::Look;
use sandbox_ui::pixel::palette as master;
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

/// The pixels `shot` alone draws on a clear canvas, with their colours.
fn shot_pixels(shot: &Shot) -> Vec<((i32, i32), Rgb)> {
    let area = Rect::new(0, 0, 64, 64);
    let mut canvas = Canvas::new(64, 64);
    draw_shot(&mut canvas, shot, (32, 32), area);
    let mut drawn = Vec::new();
    for y in 0..64 {
        for x in 0..64 {
            let color = canvas.get(x, y).unwrap();
            if color != master::BLACK {
                drawn.push(((x - 32, y - 32), color));
            }
        }
    }
    drawn
}

#[test]
fn player_shots_avoid_the_pellet_hues() {
    for family in LOOKS {
        let colors = palette::shot(family);
        for color in colors {
            assert!(is_master(color));
            assert!(
                !palette::PELLET_HUES.contains(&color),
                "{family:?} shot in {color:?}"
            );
        }
        // And what it draws keeps to its palette.
        for (_, color) in shot_pixels(&gun_shot(family, (0.0, 0.0))) {
            assert!(colors.contains(&color), "{family:?}: {color:?}");
        }
    }
    for color in palette::PELLET {
        if color != master::WHITE {
            assert!(palette::PELLET_HUES.contains(&color), "{color:?}");
        }
    }
}

#[test]
fn each_family_draws_its_own_shot() {
    let looks = [Family::Fan, Family::Ray, Family::Hound].map(|family| {
        let shot = gun_shot(Some(family), (0.0, 0.0));
        let drawn = shot_pixels(&shot);
        assert!(!drawn.is_empty(), "{family:?}");
        // Within its box: the hit box, or the HOUND's 4 px head.
        let half = match family {
            Family::Hound => (2, SHOT_H as i32 / 2),
            _ => (shot.w as i32 / 2, shot.h as i32 / 2),
        };
        let top = drawn.iter().map(|&((_, y), _)| y).min().unwrap();
        let bottom = drawn.iter().map(|&((_, y), _)| y).max().unwrap();
        for &((x, y), _) in &drawn {
            assert!(x >= -half.0 && x <= half.0, "{family:?} x {x}");
            assert!(y >= -half.1 && y < half.1, "{family:?} y {y}");
        }
        // As tall as its hit box: the RAY's bolt is the long one.
        assert_eq!(bottom - top + 1, shot.h as i32, "{family:?}");
        // Its body (the mid colour) is its family's alone.
        let body = palette::shot(Some(family))[1];
        assert!(drawn.iter().any(|&(_, c)| c == body), "{family:?}");
        (body, drawn)
    });
    for (i, a) in looks.iter().enumerate() {
        for b in &looks[i + 1..] {
            assert_ne!(a.0, b.0);
            assert_ne!(a.1, b.1);
        }
    }
    // The RAY is one bolt, the FAN two.
    let columns = |drawn: &[((i32, i32), Rgb)]| {
        let mut xs: Vec<i32> = drawn.iter().map(|&((x, _), _)| x).collect();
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
fn hound_darts_fit_round_their_hit_box() {
    let size = |rows: &[&str]| (rows[0].len() as f32, rows.len() as f32);
    // Up and down: as tall as the hit box, 4 px wide over its 2.
    assert_eq!(size(&HOUND_UP), (4.0, SHOT_H));
    assert!(size(&HOUND_UP).0 >= SHOT_W);
    // Sideways: the same box turned.
    assert_eq!(size(&HOUND_SIDE), (SHOT_H, 4.0));
    assert_eq!(size(&HOUND_SLANT), (6.0, 6.0));
    for rows in [&HOUND_UP[..], &HOUND_SLANT, &HOUND_SIDE] {
        assert_eq!(Sprite::new(rows).check(), Ok(()));
    }
}

#[test]
fn player_shots_draw_under_enemy_bullets() {
    let layout = landscape();
    for family in LOOKS {
        let draw = |with_shot: bool| {
            let mut game = playing();
            game.banner = None;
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

#[test]
fn gun_pods_show_their_letter() {
    use crate::sprites::{GUN_LETTER_AT, GUN_LETTERS};
    let layout = landscape();
    let mut seen = Vec::new();
    for family in Family::ALL {
        let mut game = playing();
        game.banner = None;
        game.steps = 0;
        let at = (120.0, 150.0);
        game.field.drops.push(Drop {
            item: Pickup::Gun(family),
            x: at.0,
            y: at.1,
        });
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let (cx, cy) = layout.to_canvas(at);
        let left = (cx - 6 + GUN_LETTER_AT.0, cy - 6 + GUN_LETTER_AT.1);
        let letter = &GUN_LETTERS[draw::family_index(family)];
        for (y, row) in letter.iter().enumerate() {
            for (x, cell) in row.chars().enumerate() {
                let p = canvas.get(left.0 + x as i32, left.1 + y as i32);
                // The letter white, its gaps not.
                let white = p == Some(master::WHITE);
                assert_eq!(white, cell == 'c', "{family:?} ({x}, {y})");
            }
        }
        let name = family.letter().to_string();
        assert_eq!(item_look(Pickup::Gun(family)).0, name);
        // The diamond's body in the family's colours, beside the letter.
        let body = palette::gun_pod(family)[1];
        assert_eq!(canvas.get(cx - 4, cy), Some(body), "{family:?}");
        seen.push(letter);
    }
    seen.dedup();
    assert_eq!(seen.len(), 3, "each family its own letter");
}

#[test]
fn gun_pods_are_the_item_size_and_stand_out_on_every_hull() {
    use crate::sprites::{GUN_LETTER_AT, GUN_LETTERS, GUN_POD};
    use sandbox_ui::pixel::palette::contrast;
    for frame in &GUN_POD {
        assert_eq!(frame.len() as f32, ITEM_SIZE);
        assert!(frame.iter().all(|row| row.len() as f32 == ITEM_SIZE));
    }
    // A letter and its keyline sit inside the diamond.
    for letter in &GUN_LETTERS {
        for (y, row) in letter.iter().enumerate() {
            for x in 0..row.len() {
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (0, 0)] {
                    let px = (GUN_LETTER_AT.0 + x as i32 + dx) as usize;
                    let py = (GUN_LETTER_AT.1 + y as i32 + dy) as usize;
                    assert_ne!(GUN_POD[0][py].as_bytes()[px], b'.', "({px}, {py})");
                }
            }
        }
    }
    for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        let tiles = palette::tiles(theme);
        for tone in tiles.hull.into_iter().chain(tiles.glow) {
            for family in Family::ALL {
                let body = palette::gun_pod(family)[1];
                let edge = contrast(body, tone).max(contrast(palette::KEYLINE, tone));
                assert!(edge >= 3.0, "{family:?} on {theme:?} {tone:?}: {edge:.2}");
            }
        }
    }
    for family in Family::ALL {
        let body = palette::gun_pod(family)[1];
        assert!(contrast(body, palette::KEYLINE) >= 3.0, "{family:?}");
    }
}

// The HUD's gun.

#[test]
fn the_hud_shows_the_gun() {
    use crate::game::draw::{GUN_ICON_X, GUN_PIP_X, item_strip_y};
    for layout in [landscape(), portrait()] {
        let area = layout.field_rect();
        let icon = (area.x + GUN_ICON_X + 6, item_strip_y(area) + 6);
        let pip = (area.x + GUN_PIP_X + 2, area.y + area.h - 7);
        for family in Family::ALL {
            for level in [0, 1] {
                let mut game = playing();
                game.banner = None;
                game.field.ship.family = family;
                game.field.ship.level = level;
                let mut canvas = Canvas::new(layout.size.0, layout.size.1);
                let log = draw::log::record(|| game.draw(&mut canvas, &layout));
                // The held family's pod, its body beside its letter.
                let body = palette::gun_pod(family)[1];
                assert_eq!(canvas.get(icon.0 - 4, icon.1), Some(body), "{family:?}");
                assert_eq!(canvas.get(icon.0 - 1, icon.1 - 3), Some(master::WHITE));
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
        assert_eq!(line.color, palette::GUN_RAY[1]);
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

