//! Screen and input tests for Skyfire.

use super::*;
use crate::backdrop::{self, LAYERS};
use crate::palette;
use crate::sounds::sound_name;
use crate::sprites::POD;
use pixelfont::Rect;
use sandbox_ui::Canvas;
use sandbox_ui::audio::{Music, Track};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::paint::overlaps;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::sprite::Sprite;
use sandbox_ui::widgets::{SOUND, SOUND_MIN, center};
use skyfire_core::items::PEDESTAL_SIZE;
use skyfire_core::{
    BOSS_H, BOSS_W, Boss, Bullet, CLEAR_STEPS, DANGER_MAX, Drop, Elite, Guns, ITEM_SIZE, Item,
    Kind, Leg, MAX_LEVEL, MINE_STEPS, Node, Pedestal, Pickup, Pop, RESPAWN_STEPS, ROUTE_WAIT,
    RUN_STAGES, SHIP_H, SHIP_SPEED, SHIP_W, START_BOMBS, START_LIVES, Tile, Wave,
};

const FINGER: PointerId = PointerId::Touch(1);
/// Steps through a gate's jump (round fifteen: the jump after a dive
/// stands where the lap's victory did).
const VICTORY_STEPS: u32 = CLEAR_STEPS + 2;
const NOTHING: Held = Held {
    left: false,
    right: false,
    up: false,
    down: false,
    fire: false,
    target: None,
};

/// Every `Game` this test draws is drawn in the hi-bit look until the
/// guard drops: that look's own rules, kept while it exists (the retro
/// 8-bit look is the default, `plans/claude/skyfire-retro8.md`).
fn hibit_look() -> draw::retro8::Forced {
    draw::retro8::Forced::new(Look::HiBit)
}

/// Whether `color` is an enemy bullet's (either look's pellet).
fn pellet_color(color: sandbox_ui::Rgb) -> bool {
    palette::PELLET.contains(&color) || crate::palette::retro8::field::PELLET.contains(&color)
}

/// A game whose pilot has flown NORMAL to sector 3: no launch shield
/// (round six), so a test's first ship is as it was before it.
fn game() -> Game {
    veteran(Game::new(false, 1, 500))
}

/// `game` with a pilot past the launch shield. Its bare best is its
/// best, as the load rule reads a veteran's save (round thirteen): kept
/// at the top so a best set later by a test stays one with it.
fn veteran(mut game: Game) -> Game {
    game.progress.normal = LAUNCH_SHIELD_SECTOR;
    game.progress.help = 0;
    game.progress.bare = Some(u64::MAX);
    game
}

/// Put `text` on the banner as if it came `age` steps ago.
fn put_banner(game: &mut Game, text: &str, age: u64) {
    game.banners.live = Some(crate::game::banners::Live {
        message: game.message(text.to_string()),
        shown: game.steps.checked_sub(age).expect("a game that old"),
        held: 0,
        more: None,
    });
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game in play with nothing on the field yet (the script is held back)
/// and no banner up: SECTOR 1 is over, so the next banner shows at once
/// (a live banner is never cut, a later one waits).
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game.field.leg = Leg::Boss;
    game.banners.live = None;
    game.take_sounds();
    game
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Press { id, pos }, layout);
}

fn drag_to(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Move { id, pos }, layout);
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// A game on the route screen after sector 1, the cards taking picks.
fn on_route() -> Game {
    let mut game = playing();
    game.field.leg = Leg::Route(0);
    for _ in 0..ROUTE_WAIT {
        game.step(NOTHING);
    }
    game.take_sounds();
    game
}

/// Fly the jump after a pick, to the next sector's first step.
fn jump(game: &mut Game) {
    while matches!(game.field.leg, Leg::Clear(_)) {
        game.step(NOTHING);
    }
}

/// A game arrived at a dock of kind `node` (sector 2), its pods at rest.
fn docked(node: Node) -> Game {
    let mut game = playing();
    game.field.node = node;
    game.field.leg = Leg::Clear(1);
    game.step(NOTHING);
    while !game.field.pedestals.iter().all(Pedestal::stopped) {
        game.step(NOTHING);
    }
    game
}

/// A game whose zone 2 boss has just fallen, at gate 2 (FIRST LIGHT,
/// the lap 1 win before round fifteen).
fn won() -> Game {
    let mut game = playing();
    game.field.stage = RUN_STAGES;
    game.field.node = Node::Boss;
    game.field.leg = Leg::Salvage;
    game.field.pedestals.clear();
    for _ in 0..2_000 {
        if game.field.leg == Leg::Gate {
            break;
        }
        game.step(NOTHING);
    }
    assert_eq!(game.field.leg, Leg::Gate);
    // (Round fifteen: no victory points; a score that is a new best
    // as the gate opens, as the victory's points were.) The next step
    // reports the gate.
    game.field.score = 20_000;
    game.step(NOTHING);
    game
}

/// One step, diving at once through a gate that waits for the pilot
/// (the old laps' victory flew on by itself).
fn pass(game: &mut Game) -> Outcome {
    if game.field.leg == Leg::Gate && game.field.banked.is_none() && game.field.bank_at.is_none() {
        game.field.pick_boon(0);
        // From gate 3 a DIVE takes a fracture card (round seventeen).
        if !game.field.dive() {
            game.field.dive_with(Some(0));
        }
    }
    game.step(NOTHING)
}

/// Take the gate's first boon and DIVE, then fly the jump to the next
/// zone's first step.
fn dive_on(game: &mut Game) {
    key(game, Key::Fire);
    game.steps += GATE_ARM_STEPS;
    key(game, Key::Right);
    key(game, Key::Fire);
    // From `FRACTURE_GATE` DIVE opens the cards: take the first.
    if game.fracture_step() {
        game.steps += GATE_ARM_STEPS;
        key(game, Key::Fire);
    }
    assert!(
        matches!(game.field.leg, Leg::Clear(_)),
        "{:?}",
        game.field.leg
    );
    jump(game);
}

/// Put a still bullet on the ship and step once.
fn shoot_ship(game: &mut Game) -> Outcome {
    let ship = game.field.ship;
    game.field.bullets.push(Bullet {
        x: ship.x,
        y: ship.y,
        vx: 0.0,
        vy: 0.0,
        ttl: None,
        revenge: false,
    });
    game.step(NOTHING)
}

#[test]
fn any_start_key_or_tap_begins_a_game_with_the_start_sound() {
    for start in [Key::Start, Key::Fire, Key::Pause] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing, "{start:?}");
        assert_eq!(game.take_sounds(), ["start"]);
        assert_eq!(game.banner(), Some("ZONE 1"));
    }
    let mut game = veteran(Game::new(true, 1, 0));
    let layout = portrait();
    // Anywhere off the mode chip (always up since CADET).
    press(&mut game, &layout, FINGER, layout.to_canvas((120.0, 280.0)));
    assert_eq!(game.phase, Phase::Playing);
    // The tap that starts does not fly or fire.
    assert_eq!(game.held(NOTHING), NOTHING);
    // Bombs and moves do not start a game.
    let mut game = veteran(Game::new(true, 1, 0));
    key(&mut game, Key::Bomb);
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn held_keys_move_and_fire() {
    let mut game = playing();
    let x = game.field.ship.x;
    game.step(Held {
        left: true,
        fire: true,
        ..NOTHING
    });
    assert_eq!(game.field.ship.x, x - SHIP_SPEED);
    assert_eq!(game.field.shots.len(), 1);
    assert!(game.take_sounds().contains(&"shot"));
}

#[test]
fn a_drag_flies_the_ship_by_the_fingers_motion_and_fires() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let start = game.field.ship.pos();
        // Down well below the ship, so the finger does not cover it.
        let finger = layout.to_canvas((start.0, start.1 + 30.0));
        press(&mut game, &layout, FINGER, finger);
        let held = game.held(NOTHING);
        assert!(held.fire, "fires while touching");
        assert_eq!(held.target, Some(start), "a press alone does not move it");
        drag_to(&mut game, &layout, FINGER, (finger.0 + 30, finger.1 - 20));
        for _ in 0..30 {
            game.step(NOTHING);
        }
        assert_eq!(game.field.ship.pos(), (start.0 + 30.0, start.1 - 20.0));
        assert!(!game.field.shots.is_empty());
        game.handle(Event::Release { id: FINGER }, &layout);
        assert_eq!(game.held(NOTHING), NOTHING);
    }
}

#[test]
fn a_finger_past_the_edge_turns_the_ship_back_at_once() {
    let layout = portrait();
    let mut game = playing();
    let finger = layout.to_canvas((120.0, 300.0));
    press(&mut game, &layout, FINGER, finger);
    // Far past the left wall, then back right by 20.
    drag_to(&mut game, &layout, FINGER, (finger.0 - 300, finger.1));
    drag_to(&mut game, &layout, FINGER, (finger.0 - 280, finger.1));
    for _ in 0..60 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.ship.x, SHIP_LEFT + 20.0);
}

#[test]
fn the_next_ship_is_flown_from_where_it_comes_in() {
    let layout = portrait();
    let mut game = playing();
    game.field.bombs = 0;
    let finger = layout.to_canvas((60.0, 300.0));
    press(&mut game, &layout, FINGER, finger);
    drag_to(&mut game, &layout, FINGER, (finger.0 - 40, finger.1));
    for _ in 0..30 {
        game.step(NOTHING);
    }
    shoot_ship(&mut game);
    for _ in 0..HITSTOP_SHIP + RESPAWN_STEPS + 5 {
        game.step(NOTHING);
    }
    assert_eq!(
        game.field.ship.pos(),
        SHIP_START,
        "not pulled to the finger"
    );
}

#[test]
fn the_bomb_key_and_button_drop_bombs() {
    let layout = portrait();
    let mut game = playing();
    game.field.bullets.push(Bullet {
        x: 20.0,
        y: 20.0,
        vx: 0.0,
        vy: 0.0,
        ttl: None,
        revenge: false,
    });
    key(&mut game, Key::Bomb);
    game.step(NOTHING);
    assert_eq!(game.field.bombs, START_BOMBS - 1);
    assert!(game.field.bullets.is_empty());
    assert!(game.take_sounds().contains(&"bomb"));
    press(&mut game, &layout, FINGER, button(&layout, "bomb"));
    assert_eq!(game.held(NOTHING), NOTHING, "the button does not fly");
    game.step(NOTHING);
    assert_eq!(game.field.bombs, START_BOMBS - 2);
    // Not while paused.
    key(&mut game, Key::Pause);
    key(&mut game, Key::Bomb);
    key(&mut game, Key::Pause);
    game.step(NOTHING);
    assert_eq!(game.field.bombs, START_BOMBS - 2);
}

#[test]
fn pause_by_key_or_button_freezes_the_field_with_sounds() {
    let layout = portrait();
    let mut game = playing();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    let scroll = game.field.scroll;
    for _ in 0..100 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.scroll, scroll);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
    game.step(NOTHING);
    assert!(game.field.scroll > scroll);
    // A tap on the field goes on from a pause too.
    key(&mut game, Key::Pause);
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut game = veteran(Game::new(true, 1, 0));
    key(&mut game, Key::Start);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert!(game.take_sounds().contains(&"pause"));
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = playing();
    game.field.score = 900;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (900, true));

    let mut game = playing();
    game.field.score = 100;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn a_lost_ship_shows_a_banner_and_the_last_one_ends_the_game() {
    let mut game = playing();
    game.field.ship.level = MAX_LEVEL;
    shoot_ship(&mut game);
    assert_eq!(game.field.lives, START_LIVES - 1);
    assert_eq!(game.field.ship.level, MAX_LEVEL - 1);
    assert_eq!(game.banner(), Some("SHIP DOWN"));
    assert!(game.take_sounds().contains(&"playerhit"));
    for _ in 0..HITSTOP_SHIP + RESPAWN_STEPS + skyfire_core::INVULNERABLE_STEPS {
        game.step(NOTHING);
    }
    game.field.lives = 1;
    game.field.score = 900;
    assert_eq!(shoot_ship(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (900, true));
    // The game over jingle, and no crash under it.
    let sounds = game.take_sounds();
    assert!(!sounds.contains(&"playerhit"), "{sounds:?}");
    assert_eq!(game.take_jingles(), [JINGLE_OVER]);
}

#[test]
fn a_low_score_keeps_the_best() {
    let mut game = playing();
    game.field.lives = 1;
    game.field.score = 499;
    // The run's end is saved (the progress), the best stays.
    assert_eq!(shoot_ship(&mut game), Outcome::Save);
    assert_eq!((game.best, game.new_best), (500, false));
    assert!(
        game.saves()
            .contains(&(STORAGE_KEY.to_string(), "500".to_string()))
    );
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    game.field.lives = 1;
    shoot_ship(&mut game);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!((game.field.score, game.field.lives), (0, START_LIVES));
    assert_eq!(game.field.stage, 1);
}

#[test]
fn the_boss_is_announced_and_its_fall_clears_the_stage() {
    let mut game = playing();
    game.field.leg = Leg::Waves;
    game.field.clock = skyfire_core::STAGE_STEPS;
    game.field.next_cue = usize::MAX;
    game.step(NOTHING);
    assert_eq!(game.banner(), Some("WARNING"));
    // Leg A ends with a warden: its siren is `Sound::WardenWarning`
    // (round sixteen); the zone boss keeps "warning".
    assert!(game.take_sounds().contains(&"warden"));
    game.field.start_boss();
    // The fight is cut short here: WARNING is long over by its end.
    game.banners.live = None;
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.hp = 1;
    game.field.ship.x = boss.x;
    game.field.ship.invulnerable = 1000;
    game.field.shots.push(wide_shot());
    for _ in 0..60 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
        if game.field.boss.is_none() {
            break;
        }
    }
    assert_eq!(game.banner(), Some("LEG CLEAR"));
    assert!(game.take_sounds().contains(&"bossdown"));
    // Then two pods; flying into one takes its item, with its banner.
    assert_eq!(game.field.leg, Leg::Salvage);
    while !game.field.pedestals.iter().all(Pedestal::stopped) {
        game.step(NOTHING);
    }
    let pod = game.field.pedestals[0];
    (game.field.ship.x, game.field.ship.y) = (pod.x, pod.y);
    game.step(NOTHING);
    assert_eq!(game.field.taken, Some(pod.item));
    // Its name shows now, or after the medal up now (never cut).
    let name = pod.item.info().name.to_string();
    let shown = game.banner() == Some(&*name);
    // (The map opens in the same step: the name waits under it for
    // the next leg, round fifteen.)
    let held = game.held_banners.contains(&name);
    assert!(shown || held || game.waiting().contains(&&*name), "{name}");
    assert!(game.take_sounds().contains(&"item"));
    // Then the map: it opens, fire takes the leftmost stop, the jump.
    assert_eq!(game.field.leg, Leg::Route(0));
    for _ in 0..ROUTE_WAIT {
        game.step(NOTHING);
    }
    assert!(game.take_sounds().contains(&"route"));
    let node = game.field.choices()[0].1;
    key(&mut game, Key::Fire);
    jump(&mut game);
    assert_eq!((game.field.stage, game.field.node), (2, node));
    // ZONE 1-B shows, or waits for the news before it (this test flies
    // the salvage and the map faster than any pilot).
    let sector = "ZONE 1-B".to_string();
    let shown = game.banner() == Some(&*sector);
    assert!(shown || game.waiting().contains(&&*sector));
}

// The lane map's plates, keys and taps: `tests/round15_ui.rs`.

#[test]
fn first_light_is_saved_and_a_dive_goes_on_to_zone_three() {
    let mut game = won();
    assert!(game.jingles.contains(&JINGLE_VICTORY));
    assert_eq!(game.progress.wins, 1);
    assert_eq!((game.best, game.new_best), (game.field.score, true));
    // The gate waits for the pilot: nothing is timed.
    for _ in 0..600 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.leg, Leg::Gate);
    dive_on(&mut game);
    assert_eq!(game.phase, Phase::Playing, "the run goes on");
    assert_eq!((game.field.zone(), game.field.zone_leg()), (3, 1));
    // The zone's title at once; the gate's records wait for it (round
    // eleven, F2).
    let title = Some("ZONE 3");
    assert!(
        game.banner() == title || game.waiting().first() == title.as_ref(),
        "{:?} {:?}",
        game.banner(),
        game.waiting()
    );
    let heat = "HEAT 1 OPEN";
    assert!(
        game.banner() == Some(heat) || game.waiting().contains(&heat),
        "{:?}",
        game.waiting()
    );
    assert_eq!(game.progress.sector, RUN_STAGES + 1);
    // Zone 4's gate (no rung) is no second win.
    game.field.stage = 2 * RUN_STAGES;
    game.field.node = Node::Boss;
    game.field.leg = Leg::Salvage;
    for _ in 0..2_000 {
        if game.field.leg == Leg::Gate {
            break;
        }
        game.step(NOTHING);
    }
    assert_eq!(game.progress.wins, 1);
}

#[test]
fn the_zone_box_reads_zone_dash_leg() {
    let mut game = playing();
    assert_eq!(game.sector_label(), "1-A");
    game.field.stage = RUN_STAGES + 3;
    assert_eq!(game.sector_label(), "3-C");
    assert_eq!(game.sector_name(), "ZONE 3-C");
    game.field.stage = RUN_STAGES + 1;
    assert_eq!(game.sector_name(), "ZONE 3");
    // Sideways only: upright, the score has the sector's room.
    let layout = landscape();
    let rect = layout.stat_boxes.iter().find(|b| b.0 == "ZONE").unwrap().1;
    assert!(
        pixelfont::text_size("9-B", 2).0 <= rect.w - 8,
        "fits the box"
    );
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
}

fn inside(rect: Rect, size: (i32, i32)) -> bool {
    rect.x >= 0 && rect.y >= 0 && rect.x + rect.w <= size.0 && rect.y + rect.h <= size.1
}

#[test]
fn layouts_fit_the_canvas_without_overlaps() {
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let frame = Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8);
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.stat_boxes.iter().map(|&(_, r)| r));
        rects.push(frame);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let actions: Vec<&str> = layout.buttons.iter().map(|b| b.action).collect();
        assert_eq!(actions, ["pause", "active", "bomb", SOUND]);
        let sound = layout.buttons[3].rect;
        assert!(sound.w >= SOUND_MIN && sound.h >= SOUND_MIN, "{sound:?}");
        // Active and bomb buttons big enough to find without looking.
        for button in &layout.buttons[1..3] {
            let rect = button.rect;
            assert!(rect.w >= 112 && rect.h >= 56, "{rect:?}");
        }
        // The CARGO box (where the help was) stays clear of the rest.
        if let Some(cargo) = layout.cargo {
            assert!(inside(cargo, layout.size), "{cargo:?}");
            assert!(rects.iter().all(|r| !overlaps(cargo, *r)), "{cargo:?}");
        }
        // The help lines stay on the canvas, clear of the boxes.
        let (x, y) = layout.help_pos;
        for (i, line) in layout.help.iter().enumerate() {
            let (w, h) = pixelfont::text_size(line, 1);
            let rect = Rect::new(x, y + i as i32 * 14, w, h);
            assert!(inside(rect, layout.size), "{line}");
            assert!(rects.iter().all(|r| !overlaps(rect, *r)), "{line}");
        }
    }
    // Upright, ACTIVE and BOMB sit under the field.
    let layout = portrait();
    let field = layout.field_rect();
    for button in &layout.buttons[1..3] {
        assert!(button.rect.y > field.y + field.h);
    }
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the hangar (its own button, in the corner) the tap mutes
        // without starting a game.
        let mut game = game();
        press(&mut game, &layout, FINGER, center(layout.hangar.sound));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it neither flies the ship nor fires.
        let mut game = playing();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.drags.is_empty());
        game.handle(Event::Release { id: FINGER }, &layout);
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["start"], "the same chime as the key");
        assert_eq!(game.phase, Phase::Playing);
    }
}

#[test]
fn the_active_key_and_button_use_the_active() {
    let layout = portrait();
    let mut game = playing();
    // Nothing held: nothing happens.
    key(&mut game, Key::Active);
    game.step(NOTHING);
    assert!(!game.take_sounds().contains(&"active"));
    game.field.take_item(Item::PulseWave);
    key(&mut game, Key::Active);
    game.step(NOTHING);
    assert_eq!(game.field.charge, 0);
    assert!(game.field.pulse.is_some());
    assert!(game.take_sounds().contains(&"active"));
    // The button, once charged again; it does not fly the ship.
    game.field.charge = 6;
    press(&mut game, &layout, FINGER, button(&layout, "active"));
    assert_eq!(game.held(NOTHING), NOTHING);
    game.step(NOTHING);
    assert_eq!(game.field.charge, 0);
    // Not while paused, and a press before the pause is dropped.
    game.field.charge = 6;
    key(&mut game, Key::Active);
    key(&mut game, Key::Pause);
    key(&mut game, Key::Active);
    key(&mut game, Key::Pause);
    game.step(NOTHING);
    assert_eq!(game.field.charge, 6);
}

#[test]
fn the_item_banner_names_the_item_just_taken() {
    let mut game = playing();
    game.field.take_item(Item::FusionCell);
    let pod = Pedestal {
        armed: true,
        ..Pedestal::new(Item::Lance, 60.0, 200.0, 7)
    };
    game.field.pedestals.push(pod);
    (game.field.ship.x, game.field.ship.y) = (pod.x, pod.y);
    game.step(NOTHING);
    assert_eq!(game.field.active, Some(Item::Lance));
    assert_eq!(game.banner(), Some("LANCE"));
}

#[test]
fn sprites_match_their_hit_boxes() {
    let size = |rows: &[&str]| {
        assert!(rows.iter().all(|r| r.len() == rows[0].len()), "{rows:?}");
        (rows[0].len() as f32, rows.len() as f32)
    };
    for kind in KINDS {
        // Hi-bit art is `RENDER_SCALE` times its hit box.
        for art in draw::enemy_cast(kind).0 {
            use sandbox_ui::pixel::fine::Art;
            let (w, h) = art.size();
            let k = RENDER_SCALE as f32;
            assert_eq!((w as f32 / k, h as f32 / k), kind.size(), "{kind:?}");
        }
    }
    assert_eq!(BossKind::Core.size(), (BOSS_W, BOSS_H));
    for kind in BossKind::ALL {
        // A hi-bit hull is `RENDER_SCALE` times its hit box; its parts
        // (16 x 16 boxes) and cracks sit inside it.
        use sandbox_ui::pixel::fine::{Art, RampSprite};
        let hull = boss_art(kind);
        let (w, h) = hull.art.size();
        let k = RENDER_SCALE;
        assert_eq!(((w / k) as f32, (h / k) as f32), kind.size(), "{kind:?}");
        assert_eq!((w % k, h % k), (0, 0), "{kind:?}");
        let inside = |(x, y): (i32, i32), (pw, ph): (i32, i32)| {
            x >= 0 && y >= 0 && x + pw <= w && y + ph <= h
        };
        for socket in hull.sockets {
            let part = draw::boss::part_art(socket.part, 0);
            assert_eq!(part.size(), (16 * k, 16 * k), "{:?}", socket.part);
            assert!(inside(socket.at, part.size()), "{kind:?} {socket:?}");
        }
        for crack in hull.cracks {
            let size = RampSprite::new(crack.art).size();
            assert!(inside(crack.at, size), "{kind:?} {crack:?}");
        }
        assert!(hull.cracks.len() > 3);
    }
    assert_eq!(size(&POD), (PEDESTAL_SIZE, PEDESTAL_SIZE));
    for item in Item::ALL {
        // Hi-bit: 24 x 24 fine, twice the 12 x 12 item.
        let k = RENDER_SCALE as f32;
        let (w, h) = size(&item_icon(item).0[..]);
        assert_eq!((w / k, h / k), (ITEM_SIZE, ITEM_SIZE));
    }
    // Pellets, mines and HOUND darts: `tests::hibit_field`.
    for (name, frames) in all_sprites() {
        let first = size(frames[0]);
        for frame in &frames {
            assert_eq!(size(frame), first, "{name}: frames differ in size");
        }
    }
}

#[test]
fn a_spite_enemy_pulses_a_hot_core_inside_its_sprite() {
    use sandbox_ui::pixel::palette::{GOLD as HOT, SCARLET};
    let layout = landscape();
    // A dart at rest, with and without spite, on its two beats.
    let draw = |spite: bool, steps: u64| {
        let mut game = playing();
        game.banners.live = None;
        game.field.spawn(Wave::Column { x: 120.0, count: 1 }, None);
        game.field.step(NOTHING);
        let dart = &mut game.field.enemies[0];
        dart.spite = spite;
        dart.y = 100.0;
        game.steps = steps;
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        (canvas, game.field.enemies[0])
    };
    let dart_x = 120.0f32;
    // Its beat starts at its x (see `draw_enemy`): gold, then scarlet.
    let on = (16 - dart_x as u64 % 16) % 16;
    for (steps, color) in [(on, HOT), (on + 8, SCARLET)] {
        let (lit, dart) = draw(true, steps);
        let (plain, _) = draw(false, steps);
        let rect = dart.rect();
        let (x0, y0) = layout.to_canvas((rect.x, rect.y));
        let (cx, cy) = layout.to_canvas((dart.x, dart.y));
        let mut lit_px = 0;
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                if lit.get(x, y) != plain.get(x, y) {
                    // Only the core and its keyline change, inside the
                    // sprite's box (round thirteen, F2: 4 x 4 in a 6 x 6
                    // key).
                    let half = draw::SPITE_CORE / 2;
                    let core =
                        (cx - half..cx + half).contains(&x) && (cy - half..cy + half).contains(&y);
                    let key = (cx - half - 1..=cx + half).contains(&x)
                        && (cy - half - 1..=cy + half).contains(&y);
                    assert!(key, "({x}, {y})");
                    assert!(x >= x0 && y >= y0 && x < x0 + rect.w as i32 && y < y0 + rect.h as i32);
                    if core {
                        assert_eq!(lit.get(x, y), Some(color));
                        lit_px += 1;
                    } else {
                        assert_eq!(lit.get(x, y), Some(sandbox_ui::pixel::palette::BLACK));
                    }
                }
            }
        }
        assert_eq!(lit_px, 16, "a 4 x 4 core");
    }
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    for (name, frames) in all_sprites() {
        for frame in frames {
            assert_eq!(Sprite::new(frame).check(), Ok(()), "{name}");
        }
    }
    // Every palette is three colours of the master palette.
    let palettes = [
        palette::SHIP,
        palette::PELLET,
        palette::BOLT,
        palette::RAY,
        palette::HOUND,
        FIRE.hot,
        FIRE.cool,
        palette::LOGO.rows[..3].try_into().unwrap(),
        palette::LOGO.rows[4..].try_into().unwrap(),
        palette::pod(1),
        palette::pod(2),
        palette::pod(3),
        palette::LANCE,
        palette::PULSE,
    ];
    let themes = [Theme::Outpost, Theme::Refinery, Theme::Fortress];
    let themed = themes.iter().map(|&t| palette::planet(t));
    for colors in palettes.into_iter().chain(themed) {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
    // A deck's tones are steps of its named ramps (hi-bit).
    let deck_ramps = crate::palette::scene_ramps::RAMPS;
    for &theme in &themes {
        let tiles = palette::tiles(theme);
        for color in tiles.hull.into_iter().chain(tiles.glow) {
            let named = is_master(color) || deck_ramps.iter().any(|(_, r)| r.contains(&color));
            assert!(named, "{theme:?}: {color:?} is not a ramp step");
        }
    }
    // Each station has its own tile colours.
    for (i, a) in themes.iter().enumerate() {
        for b in &themes[i + 1..] {
            assert_ne!(palette::tiles(*a).hull, palette::tiles(*b).hull);
        }
    }
}

#[test]
fn every_station_tile_is_sixteen_fine_symbols() {
    let tiles = [
        Tile::Top,
        Tile::Bottom,
        Tile::Left,
        Tile::Right,
        Tile::TopLeft,
        Tile::TopRight,
        Tile::BottomLeft,
        Tile::BottomRight,
        Tile::PanelTopLeft,
        Tile::PanelTopRight,
        Tile::PanelBottomLeft,
        Tile::PanelBottomRight,
        Tile::Window,
        Tile::Vent,
        Tile::Hatch,
        Tile::Grate,
        Tile::Special,
        Tile::Girder,
        Tile::Dock,
        Tile::Pipe,
        Tile::Mast,
        Tile::Beacon,
    ];
    for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        assert_eq!(tile_art(Tile::Space, theme), None);
        for tile in tiles {
            let (art, _) = tile_art(tile, theme).unwrap();
            // 8 x 8 field px at render scale 2, deck steps 0 to 4 and
            // the light `e` only.
            assert_eq!(art.len(), 8 * RENDER_SCALE as usize);
            for row in art {
                assert_eq!(row.len(), art.len(), "{tile:?}");
                assert!(
                    row.bytes().all(|b| b"01234e.".contains(&b)),
                    "{tile:?}: {row}"
                );
                // Hull is solid; only grates and pieces over space let it show.
                if tile.is_hull() && tile != Tile::Grate {
                    assert!(!row.contains('.'), "{tile:?}: {row}");
                }
            }
        }
    }
    // The specials differ by station.
    let special = |t| tile_art(Tile::Special, t).unwrap().0;
    assert_ne!(special(Theme::Outpost), special(Theme::Refinery));
    assert_ne!(special(Theme::Refinery), special(Theme::Fortress));
}

#[test]
fn the_star_layers_drift_at_their_own_speeds() {
    let speeds: Vec<f32> = LAYERS.iter().map(|l| l.speed).collect();
    for pair in speeds.windows(2) {
        assert!(pair[0] < pair[1], "{speeds:?}: far layers are slower");
    }
    // All slower than the stations, which are nearer.
    assert!(speeds[2] < skyfire_core::SCROLL_SPEED);
    // Over 100 steps each layer's stars move by its own speed.
    for (layer, l) in LAYERS.iter().enumerate() {
        let before: Vec<_> = backdrop::STARS.stars(layer, 0.0, 0.0, 0).collect();
        let after: Vec<_> = backdrop::STARS.stars(layer, 100.0, 0.0, 0).collect();
        assert_eq!(before.len(), l.count as usize);
        let step = (100.0 * l.speed).round() as i32;
        let moved = before
            .iter()
            .zip(&after)
            .filter(|(a, b)| ((b.y - a.y).rem_euclid(FIELD_H as i32) - step).abs() <= 1)
            .count();
        assert!(moved * 10 >= before.len() * 8, "layer {layer}: {moved}");
        // The same travel always gives the same stars: no flicker.
        assert_eq!(
            after,
            backdrop::STARS
                .stars(layer, 100.0, 0.0, 0)
                .collect::<Vec<_>>()
        );
    }
    // A jump streaks them.
    let streak = backdrop::STARS
        .stars(2, 0.0, backdrop::WARP_MAX, 0)
        .next()
        .unwrap();
    assert!(streak.length > 10);
}

#[test]
fn a_cleared_sector_jumps_to_the_next() {
    let mut game = playing();
    game.field.leg = Leg::Clear(skyfire_core::CLEAR_STEPS);
    let mut fastest = 0.0f32;
    let mut travel = game.travel;
    while game.field.stage == 1 {
        game.step(NOTHING);
        fastest = fastest.max(game.travel - travel);
        travel = game.travel;
    }
    assert!(fastest > 10.0, "{fastest}");
    // The station left behind dropped off the field during the jump, and
    // nothing ahead of it showed.
    let mut field = Field::new(1);
    field.leg = Leg::Clear(backdrop::WARP_IN / 4);
    let (drop, horizon) = backdrop::station_drop(&field).unwrap();
    assert!(drop > FIELD_H, "{drop}");
    assert!(horizon < field.scroll);
    // Below the new sector's station everything on screen is open space.
    let top = (game.field.scroll / skyfire_core::TILE) as i64;
    assert!((top - 40..=top).all(|r| (0..30).all(|c| game.field.tile_at(c, r) == Tile::Space)));
    for _ in 0..backdrop::WARP_OUT {
        game.step(NOTHING);
    }
    assert_eq!(backdrop::warp(&game.field), 0.0);
}

/// A field with a bit of everything on it.
fn busy(game: &mut Game) {
    let field = &mut game.field;
    for wave in [
        Wave::Vee { x: 120.0, arm: 2 },
        Wave::Gunship { x: 60.0 },
        Wave::Turrets(Guns::new(&[200.0])),
        Wave::Sweep {
            left: true,
            y: 60.0,
            count: 2,
        },
    ] {
        field.spawn(wave, Some(Pickup::Shield));
    }
    field.spawn_led(
        Wave::Column { x: 30.0, count: 1 },
        Some(Pickup::Bomb),
        Some(Elite::Shielded),
    );
    field.spawn_led(
        Wave::Gunship { x: 180.0 },
        Some(Pickup::Gun(skyfire_core::Family::Fan)),
        Some(Elite::Gunner),
    );
    field.spawn(
        Wave::Layers {
            left: false,
            y: 40.0,
            count: 1,
        },
        None,
    );
    field.spawn(Wave::Hunters { x: 90.0, count: 2 }, None);
    for _ in 0..40 {
        field.step(NOTHING);
    }
    field.bullets.push(Bullet {
        x: 200.0,
        y: 180.0,
        vx: 0.0,
        vy: 0.0,
        ttl: Some(MINE_STEPS),
        revenge: false,
    });
    for (i, item) in [
        Pickup::Gun(skyfire_core::Family::Fan),
        Pickup::Shield,
        Pickup::Bomb,
    ]
    .into_iter()
    .enumerate()
    {
        field.drops.push(Drop {
            item,
            x: 40.0 + 40.0 * i as f32,
            y: 160.0,
        });
    }
    field.pops.push(Pop {
        x: 30.0,
        y: 30.0,
        steps: 5,
        big: true,
        points: 1200,
        mul: 3,
        quick: true,
        full: false,
    });
    field.ship.shield = true;
    field.ship.level = 2;
    for item in [Item::SeekerChip, Item::HeavySlugs, Item::ShatterShells] {
        field.take_item(item);
    }
    field
        .shots
        .push(skyfire_core::Shot::fired(&field.stats, (150.0, 200.0), 0.0));
    for (i, item) in [Item::FusionCell, Item::NeedleRounds]
        .into_iter()
        .enumerate()
    {
        let x = 70.0 + 100.0 * i as f32;
        field.pedestals.push(Pedestal::new(item, x, 170.0, 1));
    }
    // A priced pod the ship cannot afford yet.
    field.pedestals.push(Pedestal {
        price: 15,
        ..Pedestal::new(Item::RailCoil, 120.0, 170.0, 2)
    });
    // An active, drones, a decoy, a lance and scrap.
    field.take_item(Item::EscortDrone);
    field.take_item(Item::EscortDrone);
    field.take_item(Item::Lance);
    field.step(NOTHING);
    field.use_active();
    field.decoy = Some((60.0, 250.0, 100));
    field.scrap = 7;
    for i in 0..3 {
        field.drops.push(Drop {
            item: Pickup::Scrap,
            x: 150.0 + 8.0 * i as f32,
            y: 130.0,
        });
    }
    field.spawn(Wave::Freighter { x: 180.0 }, None);
    field.start_boss();
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = veteran(Game::new(false, 1, 99_999));
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        busy(&mut game);
        key(&mut game, Key::Bomb);
        game.step(NOTHING);
        // After the bomb, which clears every bullet.
        game.field.bullets.push(Bullet {
            x: 100.0,
            y: 200.0,
            vx: 0.0,
            vy: 1.0,
            ttl: None,
            revenge: false,
        });
        key(&mut game, Key::Sound);
        game.draw(&mut canvas, &layout);
        // A pulse going off and time slowed.
        game.field.pulse = Some((120.0, 250.0, 6));
        game.field.dilate = 50;
        game.draw(&mut canvas, &layout);
        game.field.pulse = None;
        game.field.dilate = 0;
        game.draw(&mut canvas, &layout);
        let (x, y) = layout.to_canvas((100.0, 201.0));
        let pellet = canvas.get(x, y).unwrap();
        assert!(pellet_color(pellet), "a bullet: {pellet:?}");
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        // Every stage's ground, the warning banner and the boss bar.
        for stage in 1..=4 {
            game.field.leg = Leg::Clear(1);
            game.stop = 0;
            game.step(NOTHING);
            assert_eq!(game.field.stage, stage + 1);
            for _ in 0..30 {
                game.step(NOTHING);
            }
            game.draw(&mut canvas, &layout);
        }
        game.show("WARNING".to_string());
        game.draw(&mut canvas, &layout);
        // Every kind of boss, whole and burning.
        for kind in BossKind::ALL {
            let mut boss = Boss::new(game.field.difficulty(), kind);
            boss.y = skyfire_core::BOSS_Y;
            game.field.boss = Some(boss);
            game.draw(&mut canvas, &layout);
            game.field.boss.as_mut().unwrap().hp = 1;
            game.draw(&mut canvas, &layout);
        }
        // An item's banner, and every item held: the CARGO box or the
        // row at the foot of the field, and the pause screen's list.
        for item in Item::ALL {
            game.field.take_item(item);
        }
        game.show(Item::SeekerChip.info().name.to_string());
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.field.lives = 1;
        game.field.score = 123_456;
        game.field.ship.invulnerable = 0;
        game.field.ship.shield = false;
        game.field.bomb_steps = 0;
        shoot_ship(&mut game);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
        // The route, dim then open, and every dock, the final and the
        // victory.
        let mut game = playing();
        game.field.leg = Leg::Route(0);
        game.draw(&mut canvas, &layout);
        let game = on_route();
        game.draw(&mut canvas, &layout);
        for node in [Node::Treasure, Node::Shop, Node::Derelict, Node::Repair] {
            let game = docked(node);
            game.draw(&mut canvas, &layout);
        }
        let mut game = won();
        game.draw(&mut canvas, &layout);
        for _ in 0..VICTORY_STEPS {
            pass(&mut game);
        }
        game.draw(&mut canvas, &layout);
        assert_eq!(game.field.lap(), 2);
    }
}

#[test]
fn every_route_node_has_its_own_icon_colours_and_a_line_that_fits() {
    use crate::game::draw::{NODES, node_hint, node_icon};
    for (i, a) in NODES.iter().enumerate() {
        for b in &NODES[i + 1..] {
            assert_ne!(node_icon(*a), node_icon(*b), "{a:?} and {b:?}");
            assert_ne!(palette::node(*a), palette::node(*b), "{a:?} and {b:?}");
        }
        // The name at scale 1 inside a map plate, and at scale 2 with
        // its hint across the map's foot (round fifteen).
        for text in [a.name(), node_hint(*a), "DANGER 10"] {
            assert!(sandbox_ui::pixel::text::drawable(text), "{text}");
        }
        let plate = crate::game::lanes::PLATE.0 - 8;
        assert!(pixelfont::text_size(a.name(), 1).0 <= plate, "{a:?}");
        let foot =
            pixelfont::text_size(a.name(), 2).0 + 12 + pixelfont::text_size(node_hint(*a), 2).0;
        assert!(foot <= crate::game::lanes::PANEL.2 - 12, "{a:?}");
        assert!(pixelfont::text_size(&format!("{} DANGER 10", a.name()), 2).0 <= 216);
    }
    for text in [draw::map::MAP_HELP, "LEAVE", "GATE"] {
        assert!(sandbox_ui::pixel::text::drawable(text), "{text}");
    }
}

/// Whether the level ship's hull (above its flames) is drawn centred on
/// fine pixel `at`.
fn ship_shown(canvas: &Canvas, (x, y): (i32, i32)) -> bool {
    use crate::palette::field_ramps::SHIP_INKS;
    use crate::sprites::hibit_field::SHIP;
    use sandbox_ui::pixel::fine::ink;
    SHIP[2][..28].iter().enumerate().all(|(r, row)| {
        row.bytes().enumerate().all(|(c, symbol)| {
            let want = ink(symbol, &SHIP_INKS);
            want.is_none() || canvas.get_fine(x - 16 + c as i32, y - 16 + r as i32) == want
        })
    })
}

#[test]
fn the_ship_draws_at_its_place_and_is_guarded_after_a_hit() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // After a respawn the ship never blinks out: it shows every step,
    // a GLASS guard rim round its keyline pulsing under 3 a second,
    // and the rim goes when the guard does.
    use draw::fx::{GUARD_HOLD, GUARD_STEPS, guard_color};
    let layout = portrait();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let mut game = playing();
    game.banners.live = None;
    game.draw(&mut canvas, &layout);
    let at = draw::fx::fine_at(&canvas, &layout, game.field.ship.pos());
    assert!(ship_shown(&canvas, at));
    // Two fine px over the nose's keyline (art row 0, column 15).
    let rim = (at.0 - 16 + 15, at.1 - 16 - 2);
    let bare = canvas.get_fine(rim.0, rim.1).unwrap();
    assert!(!GUARD_STEPS.contains(&bare), "{bare:?}");
    game.field.ship.invulnerable = 100;
    let mut seen = Vec::new();
    for _ in 0..GUARD_HOLD as usize * GUARD_STEPS.len() {
        game.step(NOTHING);
        game.draw(&mut canvas, &layout);
        assert!(ship_shown(&canvas, at), "step {}", game.steps);
        let color = canvas.get_fine(rim.0, rim.1).unwrap();
        assert_eq!(color, guard_color(game.steps));
        if seen.last() != Some(&color) {
            seen.push(color);
        }
    }
    // A whole pulse in the loop, slower than 3 a second.
    assert!(seen.len() >= GUARD_STEPS.len(), "{seen:?}");
    let cycles = 60.0 / (GUARD_HOLD as f32 * GUARD_STEPS.len() as f32);
    assert!(cycles <= 3.0, "{cycles}");
    game.field.ship.invulnerable = 0;
    game.draw(&mut canvas, &layout);
    assert!(!GUARD_STEPS.contains(&canvas.get_fine(rim.0, rim.1).unwrap()));
}

#[test]
fn the_ship_banks_as_it_moves_sideways() {
    let mut game = playing();
    game.step(Held {
        left: true,
        ..NOTHING
    });
    assert_eq!(game.bank, -1);
    // Its pose leans in at once, and hard once the bank has held.
    assert_eq!(game.lean, -1);
    for _ in 0..LEAN_STEPS {
        game.step(Held {
            left: true,
            ..NOTHING
        });
    }
    assert_eq!(game.lean, -2);
    game.step(Held {
        right: true,
        ..NOTHING
    });
    assert_eq!(game.bank, 1);
    assert_eq!(game.lean, 1, "straight over to the first lean");
    game.step(Held {
        up: true,
        ..NOTHING
    });
    assert_eq!(game.bank, 0);
    assert_eq!(game.lean, 0, "level a step a step");
}

#[test]
fn a_fallen_boss_goes_up_in_a_chain_of_blasts() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    let layout = portrait();
    let mut game = playing();
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.hp = 1;
    game.field.ship.x = boss.x;
    game.field.ship.invulnerable = 1000;
    game.field.shots.push(wide_shot());
    for _ in 0..120 {
        if game.field.boss.is_none() {
            break;
        }
        game.step(Held {
            fire: true,
            ..NOTHING
        });
    }
    let wreck = game.wreck.expect("the boss fell");
    assert_eq!(wreck.theme, Theme::Outpost);
    let mut fires = 0;
    for _ in 0..WRECK_STEPS {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let (x, y) = layout.to_canvas((wreck.x, wreck.y));
        let around = (-12..=12).flat_map(|dx| (-8..=8).map(move |dy| (x + dx, y + dy)));
        if around
            .filter_map(|(x, y)| canvas.get(x, y))
            .any(|c| crate::palette::field_ramps::FIRE[2..].contains(&c))
        {
            fires += 1;
        }
        game.step(NOTHING);
    }
    assert!(fires > 40, "{fires}");
}

fn master_white() -> sandbox_ui::Rgb {
    sandbox_ui::pixel::palette::WHITE
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    // In both looks (the retro one the default, the plan's phase 2 goal).
    for (layout, look) in [landscape(), portrait()]
        .into_iter()
        .flat_map(|layout| [Look::Retro8, Look::HiBit].map(|look| (layout.clone(), look)))
    {
        let mut game = playing();
        game.look = look;
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // Enemies half in at every edge, a boss coming in at the top.
        game.field.spawn(Wave::Gunship { x: 4.0 }, None);
        game.field.spawn(Wave::Gunship { x: FIELD_W - 4.0 }, None);
        game.field.start_boss();
        game.field.pops.push(Pop {
            x: 2.0,
            y: FIELD_H - 2.0,
            steps: 5,
            big: true,
            points: 600,
            mul: 2,
            quick: true,
            full: false,
        });
        game.field.bullets.push(Bullet {
            x: 0.5,
            y: FIELD_H - 0.5,
            vx: 0.0,
            vy: 0.0,
            ttl: None,
            revenge: false,
        });
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        let area = layout.field_rect();
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                let on_field = contains(area, (x, y));
                if !on_field {
                    assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

fn contains(rect: Rect, (x, y): (i32, i32)) -> bool {
    rect.x <= x && x < rect.x + rect.w && rect.y <= y && y < rect.y + rect.h
}

#[test]
fn each_gun_and_the_plate_have_their_own_sound() {
    let names = [Sound::Shot, Sound::Ray, Sound::Hound, Sound::Clink].map(sound_name);
    assert_eq!(
        names,
        [Some("shot"), Some("ray"), Some("hound"), Some("clink")]
    );
}

#[test]
fn the_sound_key_turns_sound_off_and_on() {
    let layout = landscape();
    let mut game = playing();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    let mut quiet = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut quiet, &layout);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["start"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

#[test]
fn every_item_name_and_flavour_can_be_written_and_fits_the_field() {
    for item in Item::ALL {
        let info = item.info();
        for (text, scale) in [(info.name, 2), (info.flavour, 1)] {
            assert!(sandbox_ui::pixel::text::drawable(text), "{text}");
            let (w, _) = pixelfont::text_size(text, scale);
            assert!(w <= FIELD_W as i32 - 8, "{text} is {w} px wide");
        }
    }
}

#[test]
fn every_item_icon_differs() {
    for (i, a) in Item::ALL.iter().enumerate() {
        for b in &Item::ALL[i + 1..] {
            assert_ne!(item_icon(*a).0, item_icon(*b).0, "{a:?} and {b:?}");
        }
    }
    // Hi-bit: 31 icons over the cast's ramps share some ramps; their
    // shapes tell them apart, and no ramp dresses more than four.
    let mut by_ramp = std::collections::HashMap::new();
    for item in Item::ALL {
        *by_ramp.entry(item_icon(item).1[0]).or_insert(0) += 1;
    }
    assert!(by_ramp.values().all(|&n| n <= 4), "{by_ramp:?}");
}

#[test]
fn the_items_held_show_beside_the_field_or_at_its_foot() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let mut before = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut before, &layout);
        game.field.take_item(Item::CoolantLoop);
        let mut after = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut after, &layout);
        let (rows, inks) = item_icon(Item::CoolantLoop);
        // Hi-bit: look for the icon's fine pixels at every field pixel.
        let k = RENDER_SCALE;
        let found = (0..layout.size.1).any(|y| {
            (0..layout.size.0).any(|x| {
                rows.iter().enumerate().all(|(r, row)| {
                    row.bytes().enumerate().all(|(c, symbol)| {
                        let want = sandbox_ui::pixel::fine::ink(symbol, &inks);
                        want.is_none() || after.get_fine(k * x + c as i32, k * y + r as i32) == want
                    })
                })
            })
        });
        assert!(found, "the icon is drawn");
        assert_ne!(before, after);
    }
}

#[test]
fn every_item_has_its_own_letter_and_colour() {
    use skyfire_core::Family;
    // Gun pods are diamonds and the others round: a gun pod may share a
    // colour with a round pod (the RAY's blue, the shield's), never its
    // letter, and pods of one shape never share either.
    let gun = |item: &Pickup| matches!(item, Pickup::Gun(_));
    let items = [
        Pickup::Gun(Family::Fan),
        Pickup::Gun(Family::Ray),
        Pickup::Gun(Family::Hound),
        Pickup::Shield,
        Pickup::Bomb,
    ];
    for (i, a) in items.iter().enumerate() {
        for b in &items[i + 1..] {
            let (look_a, look_b) = (item_look(*a), item_look(*b));
            assert_ne!(look_a.0, look_b.0, "{a:?} {b:?}");
            if gun(a) == gun(b) {
                assert_ne!(look_a.1, look_b.1, "{a:?} {b:?}");
            }
        }
    }
}

/// A fight over the stage's station where its hull covers the most of
/// the field: darts diving and pellets flying over the plates.
fn over_hull(stage: u32) -> Game {
    let mut game = playing();
    game.banners.live = None;
    game.field.start_stage(stage);
    game.field.script.clear();
    game.field.leg = Leg::Waves;
    game.field.ship.invulnerable = u32::MAX;
    let tile = skyfire_core::TILE as i64;
    let hull = |field: &skyfire_core::Field| {
        let scroll = field.scroll.floor() as i64;
        let rows = (scroll - FIELD_H as i64).div_euclid(tile)..=scroll.div_euclid(tile);
        rows.flat_map(|row| (0..(FIELD_W / skyfire_core::TILE) as i32).map(move |c| (c, row)))
            .filter(|&(c, row)| field.tile_at(c, row).is_hull())
            .count()
    };
    let start = game.field.scroll;
    let best = (0..240)
        .map(|k| start + k as f32 * skyfire_core::TILE)
        .max_by_key(|&scroll| {
            game.field.scroll = scroll;
            hull(&game.field)
        })
        .unwrap();
    // The darts come in from the top while the station scrolls on.
    game.field.scroll = best - 60.0 * skyfire_core::SCROLL_SPEED;
    game.field.spawn(Wave::Vee { x: 120.0, arm: 3 }, None);
    for _ in 0..60 {
        game.field.ship.invulnerable = u32::MAX;
        game.step(NOTHING);
    }
    for i in 0..6 {
        game.field.bullets.push(Bullet {
            x: 30.0 + 36.0 * i as f32,
            y: 150.0 + 12.0 * (i % 2) as f32,
            vx: 0.0,
            vy: 0.0,
            ttl: None,
            revenge: false,
        });
    }
    game
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
/// A game in play on a x3 chain with points popping up, and a bullet
/// over a gold number.
fn chained() -> Game {
    let mut game = playing();
    game.banners.live = None;
    game.field.chain.links = 27;
    game.field.chain.gauge = 60;
    game.field.score = 48_250;
    for (x, points, mul, quick) in [
        (50.0, 300, 3, false),
        (120.0, 1_800, 3, true),
        (190.0, 200, 1, false),
    ] {
        game.field.pops.push(Pop {
            x,
            y: 120.0,
            steps: 12,
            points,
            mul,
            quick,
            ..Pop::default()
        });
    }
    game.field.bullets.push(Bullet {
        x: 52.0,
        y: 106.0,
        vx: 0.0,
        vy: 0.0,
        ttl: None,
        revenge: false,
    });
    game
}

/// A game whose sector 3 boss has just fallen fast, with a chain on.
fn cleared() -> Game {
    let mut game = playing();
    game.field.chain.links = 26;
    game.field.chain.gauge = 60;
    cleared_from(game)
}

/// A game whose boss is getting away.
fn escaping() -> Game {
    let mut game = playing();
    game.field.ship.invulnerable = u32::MAX;
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.sway = skyfire_core::BOSS_TIMEOUT;
    while game.field.boss.is_some() {
        game.step(NOTHING);
    }
    for _ in 0..20 {
        game.step(NOTHING);
    }
    game
}

/// A game late in a hard run: danger 7 and rising (the meter flashing
/// for `flash` steps more), on the route to a nest.
fn dangerous(flash: u32) -> Game {
    let mut game = playing();
    game.banners.live = None;
    game.field.stage = 6;
    old_base(&mut game.field, 1, 6);
    game.field.combat = 30_000;
    game.field.sector_combat = 3_500;
    // The rise to 7 sounds on the first step.
    game.step(NOTHING);
    game.take_sounds();
    game.danger_flash = flash;
    game
}

/// The hi-bit cast on one field: one enemy of each kind in a grid (a
/// marked dart, an elite gunship), a mine, every pod and scrap, the
/// decoy and two drones, over the outpost's deck.
fn cast_scene() -> Game {
    let mut game = playing();
    game.banners.live = None;
    game.field.script.clear();
    game.field.ship.invulnerable = u32::MAX;
    let field = &mut game.field;
    field.enemies.clear();
    field.bullets.clear();
    field.spawn(Wave::Column { x: 30.0, count: 1 }, None);
    field.spawn(Wave::Column { x: 30.0, count: 1 }, Some(Pickup::Bomb));
    field.spawn(
        Wave::Sweep {
            left: true,
            y: 60.0,
            count: 1,
        },
        None,
    );
    field.spawn_led(Wave::Gunship { x: 60.0 }, None, Some(Elite::Armoured));
    field.spawn(Wave::Turrets(Guns::new(&[200.0])), None);
    field.spawn(Wave::Freighter { x: 120.0 }, None);
    field.spawn(
        Wave::Layers {
            left: false,
            y: 40.0,
            count: 1,
        },
        None,
    );
    field.spawn(Wave::Hunters { x: 90.0, count: 1 }, None);
    let spots = [
        (30.0, 40.0),
        (80.0, 40.0),
        (130.0, 40.0),
        (190.0, 50.0),
        (40.0, 100.0),
        (110.0, 100.0),
        (190.0, 110.0),
        (60.0, 150.0),
    ];
    for (enemy, (x, y)) in field.enemies.iter_mut().zip(spots) {
        (enemy.x, enemy.y) = (x, y);
    }
    field.enemies.truncate(spots.len());
    field.bullets.push(Bullet {
        x: 150.0,
        y: 150.0,
        vx: 0.0,
        vy: 0.0,
        ttl: Some(MINE_STEPS),
        revenge: false,
    });
    let pods = [
        Pickup::Gun(skyfire_core::Family::Fan),
        Pickup::Gun(skyfire_core::Family::Ray),
        Pickup::Gun(skyfire_core::Family::Hound),
        Pickup::Shield,
        Pickup::Bomb,
        Pickup::Scrap,
    ];
    for (i, item) in pods.into_iter().enumerate() {
        field.drops.push(Drop {
            item,
            x: 30.0 + 36.0 * i as f32,
            y: 200.0,
        });
    }
    field.decoy = Some((190.0, 160.0, 100));
    field.drones = vec![(100.0, 250.0), (140.0, 250.0)];
    game.steps = 3;
    game
}

#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    // The retro 8-bit look, the default (`plans/claude/skyfire-retro8.md`).
    screenshot_set(&|name, canvas| shots.save(name, canvas));
    // Once per look while the hi-bit one exists: its set, named
    // `hibit-...`.
    draw::retro8::forced(Look::HiBit, || {
        screenshot_set(&|name, canvas| shots.save(&format!("hibit-{name}"), canvas));
    });
}

/// Every screenshot of the set (both layouts), each handed to `save`
/// with its name: the `screenshots` test's, and the retro8 tests'.
pub(crate) fn screenshot_set(save: &dyn Fn(&str, &Canvas)) {
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = veteran(Game::new(false, 1, 12_345));
        shot(&game, "ready");
        key(&mut game, Key::Start);
        for _ in 0..40 {
            game.step(NOTHING);
        }
        shot(&game, "banner");
        for _ in 0..200 {
            game.step(Held {
                fire: true,
                ..NOTHING
            });
        }
        shot(&game, "playing");
        // Muted, with a six-digit score (big in the upright box too).
        let mut muted = playing();
        muted.field.score = 123_456;
        key(&mut muted, Key::Sound);
        shot(&muted, "muted");
        shot(&chained(), "chain");
        let short = over_with(6, 412_300, 498_650);
        shot(&short, "over-short");
        let mut beaten = over_with(6, 510_950, 498_650);
        beaten.facts.best_chain = 41;
        beaten.field.chain.best = 41;
        // A chain of 41 earned CHAIN 25 on the way.
        beaten.progress.medals = 1;
        shot(&beaten, "over-best");
        let mut medals = over_with(6, 412_300, 498_650);
        medals.run_medals = 0b0001_1101;
        medals.progress.medals = 0b0001_1101;
        medals.progress.heat = 1;
        medals.heat_before = 0;
        medals.field.chain.best = 41;
        medals.facts = RunFacts {
            best_chain: 41,
            run_sector: 6,
            lap: 1,
            ..RunFacts::default()
        };
        medals.steps += RESTART_STEPS;
        shot(&medals, "over-medals");
        for (mul, links) in [(1, 3), (2, 12), (3, 27), (5, 52)] {
            let mut chain = playing();
            chain.banners.live = None;
            chain.field.chain.links = links;
            chain.field.chain.gauge = 50;
            shot(&chain, &format!("chain-x{mul}"));
        }
        for (mul, up) in [(3, true), (2, false)] {
            let mut called = playing();
            called.banners.live = None;
            called.steps = 100;
            called.field.chain.links = if up { 20 } else { 8 };
            called.field.chain.gauge = 60;
            called.callout = Some(Callout { mul, up, step: 90 });
            shot(&called, if up { "callout-up" } else { "callout-down" });
        }
        let mut high = playing();
        high.banners.live = None;
        high.field.ship.y = skyfire_core::QUICK_LINE - 10.0;
        shot(&high, "quick");
        shot(&dangerous(0), "danger");
        shot(&dangerous(DANGER_FLASH - 1), "danger-up");
        let mut tallied = cleared();
        for _ in 0..TALLY_STEPS / 2 {
            tallied.step(NOTHING);
        }
        shot(&tallied, "tally");
        for _ in 0..TALLY_STEPS {
            tallied.step(NOTHING);
        }
        shot(&tallied, "tally-done");
        // A first clear's medals (CHAIN 25, CLEAN LEG, FAST BOSS),
        // with the tally half counted, then once it has counted.
        let mut medalled = cleared();
        for _ in 0..TALLY_STEPS / 2 {
            medalled.step(NOTHING);
        }
        shot(&medalled, "tally-medals");
        for _ in 0..TALLY_STEPS / 2 + 20 {
            medalled.step(NOTHING);
        }
        shot(&medalled, "tally-medals-late");
        shot(&escaping(), "escaped");
        // The title's chain page; the QUICK line under and over the
        // ship, the gauge burning below it.
        let mut page = game_on_ready();
        page.steps = draw::LEGEND_PAGE_STEPS;
        shot(&page, "ready-page2");
        for (name, dy) in [("line-below", 40.0), ("line-above", -10.0)] {
            let mut line = playing();
            line.banners.live = None;
            line.field.chain.links = 12;
            line.field.chain.gauge = 50;
            line.field.start_boss();
            line.field.boss.as_mut().unwrap().y = skyfire_core::BOSS_Y;
            line.field.ship.y = skyfire_core::QUICK_LINE + dy;
            line.steps = 1_000;
            shot(&line, name);
        }
        // The sky at danger 0, 4, 7 and 10, a busy field over it, and a
        // boss at the top.
        // (Run legs: zone 1 A, zone 2 D, zone 4 B, zone 6 A.)
        for (d, stage) in [(0, 1), (4, 8), (7, 14), (10, 21)] {
            let mut sky = playing();
            sky.banners.live = None;
            sky.field.stage = stage;
            sky.field.leg = Leg::Waves;
            assert_eq!(sky.field.difficulty(), d);
            let mood = palette::mood(d);
            sky.sky = SkyChange {
                from: mood,
                to: mood,
                at: 0,
            };
            busy(&mut sky);
            sky.travel = 300.0;
            shot(&sky, &format!("sky-d{d}"));
            if d == 10 {
                sky.field.start_boss();
                let boss = sky.field.boss.as_mut().unwrap();
                boss.y = skyfire_core::BOSS_Y;
                sky.field.ship.invulnerable = u32::MAX;
                for _ in 0..150 {
                    sky.step(NOTHING);
                }
                shot(&sky, "sky-d10-boss");
            }
        }
        // Each MK II, its part closed and open; the open ones at the
        // top danger in the fury sky, firing.
        for kind in BossKind::ALL {
            for open in [false, true] {
                let mut mk2 = playing();
                mk2.banners.live = None;
                mk2.field.stage = skyfire_core::RUN_STAGES + 6;
                mk2.field.script.clear();
                mk2.field.ship.invulnerable = u32::MAX;
                mk2.sky = SkyChange {
                    from: 3,
                    to: 3,
                    at: 0,
                };
                let mut boss = Boss::in_zone(skyfire_core::DANGER_MAX, kind, 2);
                boss.y = skyfire_core::BOSS_Y;
                if open {
                    boss.attack = kind.attacks(3)[2];
                }
                mk2.field.boss = Some(boss);
                let steps = if open { 60 } else { 1 };
                for _ in 0..steps {
                    mk2.field.ship.invulnerable = u32::MAX;
                    mk2.step(NOTHING);
                }
                let pose = if open { "open" } else { "closed" };
                shot(&mk2, &format!("mk2-{kind:?}-{pose}").to_lowercase());
            }
        }
        shot(&cast_scene(), "cast");
        // A ship earned on a full stock pays points.
        let mut full = playing();
        full.banners.live = None;
        full.field.lives = skyfire_core::MAX_LIVES;
        full.field.score = full.field.next_ship_at();
        for _ in 0..6 {
            full.step(NOTHING);
        }
        shot(&full, "full-stock");
        // Lap 1 sector 5: a vee and a sweep, some of them spite enemies,
        // their cores on one beat or the other.
        let mut spite = playing();
        spite.banners.live = None;
        spite.field.node = Node::Normal;
        spite.field.start_stage(5);
        spite.field.script.clear();
        spite.field.spawn(Wave::Vee { x: 120.0, arm: 3 }, None);
        spite.field.spawn(
            Wave::Sweep {
                left: true,
                y: 40.0,
                count: 4,
            },
            None,
        );
        for _ in 0..70 {
            spite.field.step(NOTHING);
        }
        for (i, enemy) in spite.field.enemies.iter_mut().enumerate() {
            enemy.spite = i % 3 != 1;
        }
        for beat in [0, 8] {
            spite.steps = 2_000 + beat;
            shot(&spite, &format!("spite-{beat}"));
        }
        // Late laps: lap 3 and lap 5 at the top danger, their bigger
        // waves coming in, the ship firing so revenge flies back.
        for (lap, stage) in [(3, 4), (5, 3)] {
            let mut late = playing();
            late.banners.live = None;
            late.best = 2_400_000;
            late.field
                .start_stage(skyfire_core::RUN_STAGES * (lap - 1) + stage);
            late.field.script.clear();
            late.field.sector_combat = skyfire_core::SURGE_STEPS as u32;
            late.sky = SkyChange {
                from: 3,
                to: 3,
                at: 0,
            };
            late.field.spawn(Wave::Vee { x: 120.0, arm: 2 }, None);
            late.field.spawn(
                Wave::Sweep {
                    left: true,
                    y: 40.0,
                    count: 3,
                },
                None,
            );
            let fire = Held {
                fire: true,
                ..NOTHING
            };
            for _ in 0..80 {
                late.field.ship.invulnerable = 0;
                late.field.ship.shield = true;
                late.step(fire);
                late.field.lives = 3;
            }
            late.travel = 300.0;
            // Lap 3 has taken one of its free shields (two pips left).
            late.field.free_shields = u32::from(lap == 3);
            shot(&late, &format!("late-lap{lap}"));
            if lap == 3 {
                // Its news, with the lap's free shields all gone and
                // none held: an empty slot and three dark pips.
                late.field.free_shields = 3;
                late.field.ship.shield = false;
                put_banner(&mut late, "SHIELDS SCARCE", 30);
                shot(&late, "shields-scarce");
            }
        }
        // Round eleven, D2 A: lap 2's title with its wave twist, its
        // first WARNING with the boss twist.
        let mut lap2 = over_hull(1);
        lap2.field.set_zone(3);
        let title = lap2.sector_name();
        put_banner(&mut lap2, &title, 40);
        shot(&lap2, "plate-lap2-sector1");
        let mut mk2 = over_hull(1);
        mk2.field.set_zone(3);
        mk2.warning_twist = Some("BOSSES MK II");
        put_banner(&mut mk2, "WARNING", 40);
        shot(&mk2, "plate-warning-mk2");
        for (stage, theme) in [(1, "outpost"), (2, "refinery"), (3, "fortress")] {
            shot(&over_hull(stage), &format!("hull-{theme}"));
            // Each plate over the deck: an item's, the sector's, WARNING.
            let mut plate = over_hull(stage);
            let sector = plate.sector_name();
            let plates = [
                ("DILATOR", "item"),
                (sector.as_str(), "sector"),
                ("WARNING", "warning"),
            ];
            for (text, kind) in plates {
                put_banner(&mut plate, text, 40);
                shot(&plate, &format!("plate-{kind}-{theme}"));
            }
        }
        // Round four: the CADET chip, the meter past 10 on lap 3, a
        // salvage counting down with its beacon, the second game over
        // page.
        let mut cadet = game_on_ready();
        key(&mut cadet, Key::Left);
        shot(&cadet, "ready-cadet");
        // Round five: a CADET clear with the chip on NORMAL, the chip's
        // left half lit by a tap, LEAVE under the beacon after a boss.
        let mut clear = cadet_cleared();
        clear.steps += RESTART_STEPS;
        shot(&clear, "over-cadet-clear");
        let mut halves = chip_up(false);
        let chip = halves.heat_chip_at(&layout);
        press(&mut halves, &layout, FINGER, (chip.x + 8, chip.y + 8));
        shot(&halves, "chip-halves");
        let mut leave = salvaging();
        (leave.field.ship.x, leave.field.ship.y) = (120.0, 280.0);
        shot(&leave, "salvage-leave");
        let mut late = playing();
        late.banners.live = None;
        late.field.start_stage(skyfire_core::RUN_STAGES * 2 + 8);
        shot(&late, "meter-late");
        let mut ending = salvaging();
        while ending.field.salvage_left().is_some_and(|left| left > 150) {
            ending.step(NOTHING);
        }
        ending.steps -= ending.steps % 12;
        shot(&ending, "salvage-countdown");
        let mut page = over_with(3, 412_300, 498_650);
        page.run_medals = 0b1001;
        page.steps = page.over_step + draw::SUMMARY_PAGE_STEPS + RESTART_STEPS;
        shot(&page, "over-page2");
        let mut full = game_on_ready();
        full.fullscreen = true;
        shot(&full, "ready-full");
        let mut hot = game_on_ready();
        hot.progress.heat = 2;
        hot.pick_heat(2);
        hot.progress.medals = 0b0010_1101;
        shot(&hot, "ready-heat");
        let mut best = playing();
        best.banners.live = None;
        best.field.score = 12_400;
        best.step(NOTHING);
        for _ in 0..12 {
            best.step(NOTHING);
        }
        shot(&best, "new-best");
        for (screen, r8) in round8::screens() {
            shot(&r8, screen);
        }
        for (screen, ui) in ui::screens() {
            shot(&ui, &screen);
        }
        busy(&mut game);
        for _ in 0..60 {
            game.step(NOTHING);
        }
        shot(&game, "boss");
        // Blasts at every age, small and big, and a boss going up.
        let mut blasts = veteran(Game::new(false, 1, 0));
        key(&mut blasts, Key::Start);
        blasts.field.leg = Leg::Boss;
        blasts.steps = 1_000;
        for (i, steps) in (2..=20).step_by(3).enumerate() {
            for big in [false, true] {
                blasts.field.pops.push(Pop {
                    x: 20.0 + 32.0 * i as f32,
                    y: if big { 150.0 } else { 100.0 },
                    steps,
                    big,
                    ..Pop::default()
                });
            }
        }
        blasts.wreck = Some(Wreck {
            x: 120.0,
            y: 230.0,
            step: 1_000 - 30,
            theme: Theme::Fortress,
            kind: BossKind::Carrier,
            lap: 1,
            warden: None,
            attack: skyfire_core::Attack::Fan,
            champion: None,
        });
        shot(&blasts, "blasts");
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        // A fallen boss's pods, then an item's banner.
        let mut salvage = veteran(Game::new(false, 1, 0));
        key(&mut salvage, Key::Start);
        salvage.field.leg = Leg::Boss;
        salvage.field.ship.invulnerable = u32::MAX;
        salvage.field.start_boss();
        let boss = salvage.field.boss.as_mut().unwrap();
        boss.y = skyfire_core::BOSS_Y;
        boss.hp = 1;
        salvage.field.ship.x = boss.x;
        while salvage.field.boss.is_some() {
            salvage.step(Held {
                fire: true,
                ..NOTHING
            });
        }
        while !salvage.field.pedestals.iter().all(Pedestal::stopped) {
            salvage.step(NOTHING);
        }
        salvage.field.ship.x = 120.0;
        salvage.field.ship.y = 250.0;
        shot(&salvage, "salvage");
        let pod = salvage.field.pedestals[0];
        (salvage.field.ship.x, salvage.field.ship.y) = (pod.x, pod.y);
        for _ in 0..12 {
            salvage.step(NOTHING);
        }
        shot(&salvage, "item");
        for item in Item::ALL {
            if !salvage.field.items.contains(&item) {
                salvage.field.take_item(item);
            }
        }
        for _ in 0..skyfire_core::CLEAR_STEPS + 60 {
            salvage.step(Held {
                fire: true,
                ..NOTHING
            });
        }
        shot(&salvage, "armed");
        key(&mut salvage, Key::Pause);
        shot(&salvage, "cargo");
        game.show("WARNING".to_string());
        game.step(NOTHING);
        for _ in 0..12 {
            game.step(NOTHING);
        }
        shot(&game, "warning");
        for _ in 0..10 {
            game.step(NOTHING);
        }
        shot(&game, "warning-text");
        // The route after each sector, picking the left card each time.
        for stage in 2..=3 {
            game.field.boss = None;
            game.field.leg = Leg::Route(0);
            for _ in 0..ROUTE_WAIT + 10 {
                game.step(NOTHING);
            }
            if stage == 2 {
                shot(&game, "route");
            }
            key(&mut game, Key::Fire);
            assert_eq!(game.field.leg, Leg::Clear(CLEAR_STEPS));
            for _ in 0..CLEAR_STEPS + 60 {
                game.step(NOTHING);
            }
            assert_eq!(game.field.stage, stage);
            shot(&game, &format!("sector-{stage}"));
        }
        // Each kind of boss at two thirds of its health, over its own
        // sector, with the elites and mines of the busy field.
        for (kind, stage) in [
            (BossKind::Core, 1),
            (BossKind::Carrier, 2),
            (BossKind::Lancer, 3),
        ] {
            let mut bosses = veteran(Game::new(false, 1, 0));
            key(&mut bosses, Key::Start);
            bosses.field.start_stage(stage);
            bosses.field.leg = Leg::Boss;
            bosses.steps = 500;
            let mut boss = Boss::new(0, kind);
            boss.y = skyfire_core::BOSS_Y;
            boss.hp = boss.max_hp / 2;
            bosses.field.boss = Some(boss);
            let name = kind.label(1).to_lowercase();
            shot(&bosses, &format!("boss-{name}"));
            // Its second form, from lap 2.
            bosses.field.set_zone(3);
            let mut second = boss;
            second.zone = 3;
            second.hp = boss.max_hp / 4;
            bosses.field.boss = Some(second);
            shot(&bosses, &format!("boss-{name}-mk2"));
        }
        let mut elites = veteran(Game::new(false, 1, 0));
        key(&mut elites, Key::Start);
        elites.field.start_stage(3);
        elites.field.leg = Leg::Boss;
        for (x, elite) in [
            (40.0, Elite::Armoured),
            (120.0, Elite::Shielded),
            (200.0, Elite::Gunner),
        ] {
            let wave = Wave::Vee { x, arm: 0 };
            elites.field.spawn_led(
                wave,
                Some(Pickup::Gun(skyfire_core::Family::Fan)),
                Some(elite),
            );
        }
        elites
            .field
            .spawn(Wave::Hunters { x: 120.0, count: 3 }, None);
        for _ in 0..50 {
            elites.step(NOTHING);
        }
        elites.banners.live = None;
        shot(&elites, "elites");
        let mut mines = veteran(Game::new(false, 1, 0));
        key(&mut mines, Key::Start);
        mines.field.start_stage(3);
        mines.field.leg = Leg::Boss;
        mines.field.ship.invulnerable = u32::MAX;
        mines.field.spawn(
            Wave::Layers {
                left: true,
                y: 40.0,
                count: 2,
            },
            None,
        );
        for _ in 0..200 {
            mines.step(NOTHING);
        }
        mines.field.ship.invulnerable = 0;
        mines.banners.live = None;
        shot(&mines, "mines");
        for (node, screen) in [
            (Node::Shop, "shop"),
            (Node::Derelict, "derelict"),
            (Node::Repair, "repair"),
            (Node::Treasure, "treasure"),
        ] {
            let mut dock = docked(node);
            (dock.field.ship.x, dock.field.ship.y) = (120.0, 250.0);
            dock.step(NOTHING);
            shot(&dock, screen);
        }
        let mut last = playing();
        last.field.stage = RUN_STAGES;
        last.field.node = Node::Boss;
        last.field.ship.invulnerable = u32::MAX;
        last.field.start_boss();
        for _ in 0..200 {
            last.step(NOTHING);
        }
        shot(&last, "final");
        let mut victory = won();
        for _ in 0..30 {
            victory.step(NOTHING);
        }
        shot(&victory, "victory-banner");
        for _ in 0..VICTORY_STEPS + 30 {
            pass(&mut victory);
        }
        shot(&victory, "lap-2");
        game.field.lives = 1;
        game.field.score = 4_321;
        game.field.ship.invulnerable = 0;
        game.field.ship.shield = false;
        game.field.bomb_steps = 0;
        game.field.leg = Leg::Boss;
        game.field.chain.best = 64;
        game.run_medals = 0b10;
        game.progress.medals = 0b11;
        game.stop = 0;
        shoot_ship(&mut game);
        assert_eq!(game.phase, Phase::Over);
        shot(&game, "over");
        actives_shots(&shot);
        let save = |screen: &str, canvas: &Canvas| save(&format!("{name}-{screen}"), canvas);
        screens::round_six_shots(&shot, &save, &layout);
        cadet::round_six_shots(&shot);
        hub::hangar_shots(&shot);
        cadet::round_seven_shots(&shot);
        round7::round_seven_shots(&shot);
        round13::round13_shots(&shot);
        round14_ui::round14_shots(&shot);
        round15_ui::round15_shots(&shot);
    }
}

/// The screenshots of the actives, scrap and the freighter.
fn actives_shots(shot: &dyn Fn(&Game, &str)) {
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    let mut game = veteran(Game::new(false, 1, 0));
    key(&mut game, Key::Start);
    let field = &mut game.field;
    field.leg = Leg::Boss;
    field.ship.invulnerable = u32::MAX;
    field.ship.shield = true;
    field.ship.level = 1;
    field.scrap = 42;
    for item in [Item::EscortDrone, Item::EscortDrone, Item::RailCoil] {
        field.take_item(item);
    }
    field.take_item(Item::Lance);
    field.spawn(Wave::Vee { x: 120.0, arm: 2 }, None);
    field.spawn(Wave::Turrets(Guns::new(&[60.0, 180.0])), None);
    for _ in 0..50 {
        game.step(NOTHING);
    }
    game.steps = 60;
    shot(&game, "active-ready");
    shot(&game, "scrap-hud");
    key(&mut game, Key::Active);
    for _ in 0..10 {
        game.step(fire);
    }
    shot(&game, "lance");
    game.field.take_item(Item::PulseWave);
    for _ in 0..30 {
        game.step(NOTHING);
    }
    key(&mut game, Key::Active);
    for _ in 0..5 {
        game.step(NOTHING);
    }
    shot(&game, "pulse");
    game.field.take_item(Item::Dilator);
    game.field.spawn(
        Wave::Sweep {
            left: true,
            y: 50.0,
            count: 4,
        },
        None,
    );
    key(&mut game, Key::Active);
    for _ in 0..40 {
        game.step(NOTHING);
    }
    shot(&game, "dilate");
    // A freighter, then its cargo pod.
    // A seed whose first sector has a freighter, so it carries cargo.
    let seed = (1..100)
        .find(|&seed| {
            let script = &Field::new(seed).script;
            script
                .iter()
                .any(|c| matches!(c.wave, Wave::Freighter { .. }))
        })
        .unwrap();
    let mut cargo = veteran(Game::new(false, seed, 0));
    key(&mut cargo, Key::Start);
    cargo.field.leg = Leg::Boss;
    cargo.field.ship.invulnerable = u32::MAX;
    cargo.field.spawn(Wave::Freighter { x: 120.0 }, None);
    for _ in 0..150 {
        cargo.step(NOTHING);
    }
    shot(&cargo, "freighter");
    cargo.field.enemies[0].hp = 1;
    key(&mut cargo, Key::Bomb);
    cargo.step(NOTHING);
    assert_eq!(cargo.field.pedestals.len(), 1, "the freighter fell");
    while cargo.field.pedestals.iter().any(|p| !p.stopped()) {
        cargo.step(NOTHING);
    }
    shot(&cargo, "cargo-pod");
}

#[test]
fn a_shop_price_is_red_while_the_scrap_is_short() {
    for layout in [landscape(), portrait()] {
        let red_under_pod = |scrap: u32| {
            let mut game = docked(Node::Shop);
            game.field.scrap = scrap;
            let pod = game.field.pedestals[0];
            assert!(pod.price > 0);
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            let (x, y) = layout.to_canvas((pod.x, pod.y));
            // Scarlet: red text is under 4.5:1 on black.
            let red = sandbox_ui::pixel::palette::SCARLET;
            (x - 10..x + 10)
                .flat_map(|cx| (y + 10..y + 19).map(move |cy| (cx, cy)))
                .filter(|&(cx, cy)| canvas.get(cx, cy) == Some(red))
                .count()
        };
        assert!(red_under_pod(0) > 0, "short of scrap: red");
        assert_eq!(red_under_pod(99), 0, "paid for: gold");
    }
}

// Juice.

/// A dart coming down at `x`, an elite if `elite` says so.
fn incoming(game: &mut Game, x: f32, elite: Option<Elite>) {
    game.field
        .spawn_led(Wave::Column { x, count: 1 }, None, elite);
}

#[test]
fn a_lost_ship_freezes_the_field_for_hitstop_steps() {
    let mut game = playing();
    game.field.lives = 3;
    shoot_ship(&mut game);
    assert_eq!(game.stop, HITSTOP_SHIP);
    let scroll = game.field.scroll;
    for _ in 0..HITSTOP_SHIP {
        game.step(NOTHING);
        assert_eq!(game.field.scroll, scroll, "frozen");
    }
    game.step(NOTHING);
    assert!(game.field.scroll > scroll, "moving again");
    assert!(game.shake.reach() > 0 || game.shake.left == 0);
}

#[test]
fn two_big_events_freeze_for_the_larger_not_the_sum() {
    let mut game = playing();
    game.juice(&[Sound::EliteDown, Sound::PlayerHit, Sound::BossDown]);
    assert_eq!(game.stop, HITSTOP_BOSS.max(HITSTOP_SHIP));
    assert!(game.stop <= HITSTOP_MAX);
    assert_eq!(game.shake.px, SHAKE_BOSS.0);
    // A bomb shakes but never freezes.
    let mut game = playing();
    game.juice(&[Sound::Bomb]);
    assert_eq!((game.stop, game.shake.px), (0, SHAKE_BOMB.0));
}

#[test]
fn ordinary_kills_never_freeze() {
    let mut game = playing();
    game.field.ship.invulnerable = u32::MAX;
    incoming(&mut game, SHIP_START.0, None);
    for _ in 0..60 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
        assert_eq!(game.stop, 0);
    }
    assert!(game.field.enemies.is_empty(), "it was shot down");
    // An elite kill does freeze, briefly.
    let mut game = playing();
    game.field.ship.invulnerable = u32::MAX;
    incoming(&mut game, SHIP_START.0, Some(Elite::Shielded));
    let mut stopped = 0;
    for _ in 0..120 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
        stopped = stopped.max(game.stop);
    }
    assert_eq!(stopped, HITSTOP_ELITE);
}

#[test]
fn the_shake_moves_the_field_but_not_the_hud_and_decays() {
    let layout = landscape();
    let mut game = playing();
    let draw = |game: &Game| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        canvas
    };
    let calm = draw(&game);
    game.juice(&[Sound::BossDown]);
    let shaken = (0..4).any(|_| {
        game.steps += 1;
        draw(&game) != calm
    });
    assert!(shaken, "the field moved");
    let field = layout.field_rect();
    let canvas = draw(&game);
    for y in 0..layout.size.1 {
        for x in 0..field.x - 4 {
            assert_eq!(canvas.get(x, y), calm.get(x, y), "HUD at {x},{y}");
        }
    }
    for _ in 0..SHAKE_BOSS.1 {
        game.step(NOTHING);
    }
    assert_eq!(game.shake.reach(), 0);
}

#[test]
fn a_danger_rise_flashes_the_meter_white_then_red() {
    let layout = landscape();
    let mut game = dangerous(0);
    assert_eq!(game.field.difficulty(), 7);
    let rect = layout
        .stat_boxes
        .iter()
        .find(|b| b.0 == "DANGER")
        .unwrap()
        .1;
    let colors = |game: &Game| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let (x, y) = center(rect);
        (x - 8..x + 8)
            .flat_map(|x| (y - 12..y + 4).map(move |y| (x, y)))
            .filter_map(|(x, y)| canvas.get(x, y))
            .collect::<Vec<_>>()
    };
    let calm = colors(&game);
    assert!(
        calm.contains(&sandbox_ui::pixel::palette::SCARLET),
        "level 7 reads scarlet (red text is under 4.5:1 on black)"
    );
    game.juice(&[Sound::DangerUp]);
    assert!(colors(&game).contains(&master_white()), "white first");
    for _ in 0..DANGER_WHITE {
        game.step(NOTHING);
    }
    assert!(!colors(&game).contains(&master_white()), "then red");
    for _ in 0..DANGER_FLASH {
        game.step(NOTHING);
    }
    assert_eq!(game.danger_flash, 0);
}

#[test]
fn a_fallen_boss_shows_its_tally_counting_up_with_ticks() {
    let mut game = cleared();
    let (tally, _, _) = game.tally.expect("a tally");
    assert!(tally.no_miss > 0 && tally.no_bomb > 0);
    assert_eq!(tally.chain, 26 + skyfire_core::CHAIN_BOSS_LINKS);
    game.take_sounds();
    let mut ticks = 0;
    for _ in 0..TALLY_SHOW {
        game.step(NOTHING);
        ticks += game.take_sounds().iter().filter(|&&s| s == "tally").count();
    }
    // A tick every few steps of the count, none in the boss's hit-stop.
    let most = TALLY_STEPS / TALLY_TICK;
    assert!((most - 4..=most).contains(&(ticks as u64)), "{ticks}");
    assert_eq!(game.tally_age(), None, "gone");
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        cleared().draw(&mut canvas, &layout);
    }
}

#[test]
fn the_tally_pays_the_chain_on_its_own_row_in_both_layouts() {
    let mut game = cleared();
    let (tally, _, _) = game.tally.unwrap();
    let links = 26 + skyfire_core::CHAIN_BOSS_LINKS;
    assert_eq!((tally.chain, tally.chain_mul), (links, 3));
    assert_eq!(
        tally.chain_bonus,
        u64::from(links) * skyfire_core::CHAIN_TALLY_POINTS * 3
    );
    // To the count's last step: the tally goes once it is counted and
    // the pods rest (round seventeen phase 3).
    for _ in 0..TALLY_STEPS + HITSTOP_MAX as u64 {
        if game.tally_age() == Some(TALLY_STEPS) {
            break;
        }
        game.step(NOTHING);
    }
    assert_eq!(game.tally_age(), Some(TALLY_STEPS));
    let rows = game.tally_rows();
    let row = (
        format!("CHAIN {links} X3"),
        tally.chain_bonus.to_string(),
        GOLD,
    );
    assert!(rows.contains(&row), "{rows:?}");
    // Every row (a pace too) fits its box, and the box the field.
    game.tally = game.tally.map(|(t, step, _)| (t, step, Some(-123_456)));
    let rows = game.tally_rows();
    // The four rows, the warden's NO-HIT first (round seventeen pays it
    // in `Tally::no_hit`, one NO-HIT row for every boss; this warden
    // fell with no hit), and the medals this clear won (round ten).
    let no_hit = tally.no_hit > 0;
    assert!(no_hit, "{tally:?}");
    assert_eq!(rows[0].0, "NO-HIT", "{rows:?}");
    let rows_in_all = 4 + usize::from(no_hit) + game.tally_medals.len();
    assert_eq!(rows.len(), rows_in_all, "{rows:?}");
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let rect = Game::tally_rect(field, rows.len());
        assert!(inside_rect(field, rect), "{rect:?} in {field:?}");
        // At scale 2 since round four.
        for (name, value, _) in &rows {
            let size = draw::tally_row_size(name, value, rect.w - 16);
            assert_eq!(size, draw::Size::Scale(2), "{name} {value} in {}", rect.w);
        }
    }
}

/// Whether `inner` lies wholly inside `outer`.
fn inside_rect(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.w <= outer.x + outer.w
        && inner.y + inner.h <= outer.y + outer.h
}

#[test]
fn an_escaping_boss_shows_escaped() {
    let game = escaping();
    assert_eq!(game.banner(), Some("ESCAPED"));
    assert_eq!(game.field.leg, Leg::Salvage);
}

// Best pace, NEW BEST and the restart.

/// A game whose last ship has just gone down.
fn over() -> Game {
    let mut game = playing();
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    game
}

#[test]
fn restarting_takes_at_most_31_steps_and_one_press() {
    let mut game = over();
    let mut steps = 0;
    while game.phase != Phase::Playing {
        key(&mut game, Key::Fire);
        game.step(NOTHING);
        steps += 1;
        assert!(steps <= 31, "still over after {steps} steps");
    }
    assert!(steps >= RESTART_STEPS, "not before the wait: {steps}");
    assert_eq!(game.field.score, 0);
}

#[test]
fn a_held_fire_key_does_not_restart() {
    let mut game = over();
    for _ in 0..10 * RESTART_STEPS {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
    }
    assert_eq!(game.phase, Phase::Over, "only a new press restarts");
}

#[test]
fn passing_the_best_mid_run_shows_new_best_once_and_saves() {
    let mut game = playing();
    game.field.ship.invulnerable = u32::MAX;
    game.field.score = 400;
    assert_eq!(game.step(NOTHING), Outcome::Continue);
    game.field.score = 501;
    assert_eq!(game.step(NOTHING), Outcome::Save);
    // Its plate waits out the fight (round thirteen, D2 B).
    assert!(game.waiting().contains(&"NEW BEST"));
    assert_eq!(game.take_jingles(), [JINGLE_BEST]);
    assert_eq!((game.best, game.new_best), (501, true));
    // Once only, but the best follows the score from then on.
    game.field.score = 900;
    assert_eq!(game.step(NOTHING), Outcome::Continue);
    assert!(game.take_jingles().is_empty());
    assert_eq!(game.best, 900);
    let saves = game.saves();
    assert!(saves.contains(&(STORAGE_KEY.to_string(), "900".to_string())));
    // A first run ever (best 0) has nothing to celebrate mid-run.
    let mut first = veteran(Game::new(false, 1, 0));
    key(&mut first, Key::Start);
    first.field.leg = Leg::Boss;
    first.field.score = 100;
    assert_eq!(first.step(NOTHING), Outcome::Continue);
    assert!(first.banner() != Some("NEW BEST"));
}

#[test]
fn pace_compares_with_the_best_runs_splits() {
    // (Sector 2 since round fifteen: sector 3 goes straight to the boss.)
    let mut game = cleared_with_rival(&[1_000, 2_000, 3_000]);
    let (_, _, pace) = game.tally.unwrap();
    assert_eq!(pace, Some(game.field.score.cast_signed() - 2_000));
    assert_eq!(game.splits.len(), 2);
    assert_eq!(game.splits[1], game.field.score);
    // The best run never got here: no pace.
    game = cleared_with_rival(&[1_000]);
    assert_eq!(game.tally.unwrap().2, None);
    // A dock's split is the score as it ends.
    let mut game = docked(Node::Repair);
    game.field.score = 777;
    game.field.leg = Leg::Dock(1);
    while game.field.stage == 2 {
        if matches!(game.field.leg, Leg::Route(s) if s >= ROUTE_WAIT) {
            game.field.choose(0);
        }
        game.step(NOTHING);
    }
    assert_eq!(game.splits, [0, 777]);
}

/// [`cleared`] after a best run with these splits.
fn cleared_with_rival(rival: &[u64]) -> Game {
    let mut game = playing();
    game.rival = rival.to_vec();
    let mut done = cleared_from(game);
    done.take_sounds();
    done
}

/// A shot as wide as the field just under the boss, so its sway cannot
/// dodge it (a warden's own hull is narrow).
fn wide_shot() -> skyfire_core::Shot {
    let at = (skyfire_core::WIDTH / 2.0, skyfire_core::BOSS_Y + 20.0);
    let mut shot = skyfire_core::Shot::fired(&skyfire_core::Stats::default(), at, 0.0);
    shot.w = skyfire_core::WIDTH;
    shot
}

/// A game whose sector 2 boss (of its zone) has just fallen.
fn cleared_from(mut game: Game) -> Game {
    game.field.stage = skyfire_core::zone_stage(game.field.zone(), 2);
    game.field.ship.invulnerable = u32::MAX;
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.hp = 1;
    game.field.ship.x = boss.x;
    game.field.shots.push(wide_shot());
    while game.field.boss.is_some() {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
    }
    game
}

#[test]
fn splits_round_trip_through_text() {
    let splits = [0, 1_500, 30_250, 4_000_000];
    assert_eq!(parse_splits(&splits_text(&splits)), splits);
    assert_eq!(splits_text(&[]), "");
    assert!(parse_splits("").is_empty());
    assert!(parse_splits("12,x,3").is_empty(), "a bad save gives none");
    // Saved and loaded with the best.
    let mut game = over();
    game.best_splits = vec![10, 20];
    let saves = game.saves();
    let mut loaded = veteran(Game::new(false, 2, 0));
    loaded.load(|key| saves.iter().find(|(k, _)| k == key).map(|(_, t)| t.clone()));
    assert_eq!(
        (loaded.best, loaded.rival.clone()),
        (game.best, vec![10, 20])
    );
}

#[test]
fn the_pause_box_and_game_over_say_when_the_next_ship_comes() {
    let mut game = playing();
    game.field.score = 250_000;
    game.step(NOTHING);
    game.step(NOTHING);
    assert_eq!(game.next_ship_line(), "NEXT SHIP 420000");
    key(&mut game, Key::Pause);
    for layout in [landscape(), portrait()] {
        let area = layout.field_rect();
        let rect = Game::pause_rect(area);
        assert!(inside_rect(area, rect), "{rect:?}");
        let width = pixelfont::text_size("NEXT SHIP 2480000", 1).0;
        assert!(width <= rect.w - 8);
        // The line shows inside the box, above the MUSIC chip.
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let sky = sandbox_ui::pixel::palette::SKY;
        let chip = Game::music_chip(area);
        let lit = (rect.y..chip.y)
            .flat_map(|y| (rect.x..rect.x + rect.w).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) == Some(sky))
            .count();
        assert!(lit > 20, "{lit}");
    }
    let game = over_with(4, 90_000, 500_000);
    let lines: Vec<String> = game.summary_lines().into_iter().map(|l| l.0).collect();
    assert!(lines.contains(&"NEXT SHIP 180000".to_string()), "{lines:?}");
}

#[test]
fn a_ship_earned_on_a_full_stock_shows_full_in_both_layouts() {
    let mut game = playing();
    game.banners.live = None;
    game.field.lives = skyfire_core::MAX_LIVES;
    game.field.score = game.field.next_ship_at();
    game.step(NOTHING);
    let pop = *game.field.pops.last().unwrap();
    assert!(pop.full);
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let mut bare = Canvas::new(layout.size.0, layout.size.1);
        let pops = std::mem::take(&mut game.field.pops);
        game.draw(&mut bare, &layout);
        game.field.pops = pops;
        // Only words, over the ship: no blast.
        let (x, y) = layout.to_canvas((pop.x, pop.y));
        let gold = sandbox_ui::pixel::palette::GOLD;
        let changed: Vec<(i32, i32)> = (0..layout.size.1)
            .flat_map(|y| (0..layout.size.0).map(move |x| (x, y)))
            .filter(|&(px, py)| canvas.get(px, py) != bare.get(px, py))
            .collect();
        assert!(!changed.is_empty());
        assert!(changed.iter().all(|&(_, py)| py < y - 4), "above the ship");
        assert!(
            changed
                .iter()
                .any(|&(px, py)| canvas.get(px, py) == Some(gold))
        );
        assert!(changed.iter().all(|&(px, _)| (px - x).abs() < 40));
    }
}

#[test]
fn the_game_over_screen_names_the_sector_reached_and_best_chain() {
    let mut game = playing();
    game.field.stage = 5;
    game.field.chain.best = 27;
    game.field.lives = 1;
    shoot_ship(&mut game);
    let lines: Vec<String> = game.summary_lines().into_iter().map(|l| l.0).collect();
    for line in ["LOST IN ZONE 2-A", "NO BANK BONUS", "BEST CHAIN 27"] {
        assert!(lines.contains(&line.to_string()), "{lines:?}");
    }
    // Five legs of eight is nearer VICTORY than 27 links are CHAIN 60.
    assert!(lines.contains(&"CLEAR ZONE 2".to_string()));
    assert!(lines.contains(&"YOU: 5 OF 8".to_string()));
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
    }
}

// Progress and first-time hints.

#[test]
fn progress_round_trips_and_tolerates_old_saves() {
    let progress = Progress {
        runs: 12,
        wins: 1,
        sector: 9,
        heat: 1,
        medals: 37,
        pick: 1,
        cadet: true,
        normal: 5,
        rules: RULES,
        seen: Some(5),
        lit: Some(7),
        near: 2,
        mark: 41,
        bare: Some(48_200),
        scanlines: true,
        help: 1,
        depth: 6,
        assist: Assist {
            speed: 80,
            shield: true,
        },
    };
    assert_eq!(Progress::parse(&progress.to_text()), progress);
    assert_eq!(Progress::parse(""), Progress::default());
    let odd = Progress::parse("runs=3;wins=x;junk;sector=;medals=5;more=9");
    assert_eq!((odd.runs, odd.wins, odd.sector, odd.medals), (3, 0, 0, 5));
    // An old save has only the best: it loads as a first run (with
    // nothing seen or lit in the hangar yet: both are set on load).
    let mut game = veteran(Game::new(false, 1, 0));
    game.load(|key| (key == STORAGE_KEY).then(|| "4200".to_string()));
    let first = Progress {
        seen: Some(0),
        lit: Some(0),
        ..Progress::default()
    };
    assert_eq!((game.best, game.progress), (4200, first));
}

#[test]
fn runs_are_counted_and_open_the_shop_then_the_derelict() {
    let mut game = veteran(Game::new(false, 1, 0));
    assert_eq!(
        key(&mut game, Key::Start),
        Outcome::Save,
        "a run start is kept"
    );
    assert_eq!(game.progress.runs, 1);
    assert_eq!(
        game.field.unlocks,
        skyfire_core::Unlocks {
            shop: false,
            derelict: false
        }
    );
    let mut game = veteran(Game::new(false, 1, 0));
    game.progress.runs = SHOP_FROM_RUN - 1;
    key(&mut game, Key::Start);
    assert!(game.field.unlocks.shop && !game.field.unlocks.derelict);
    let mut game = veteran(Game::new(false, 1, 0));
    game.progress.runs = 3;
    game.progress.sector = DERELICT_FROM_SECTOR;
    key(&mut game, Key::Start);
    assert!(game.field.unlocks.derelict);
    let mut game = veteran(Game::new(false, 1, 0));
    game.progress.runs = DERELICT_FROM_RUN - 1;
    key(&mut game, Key::Start);
    assert!(game.field.unlocks.derelict, "nobody is locked out for ever");
    // The furthest sector moves on as the run does.
    let mut game = on_route();
    game.progress.sector = 1;
    game.field.choose(0);
    jump(&mut game);
    assert_eq!(game.progress.sector, 2);
}

#[test]
fn the_first_run_sees_the_route_hint_once() {
    let mut first = veteran(Game::new(false, 1, 0));
    key(&mut first, Key::Start);
    first.field.leg = Leg::Boss;
    let hints = |game: &mut Game| {
        game.banners.live = None;
        let mut seen = Vec::new();
        for _ in 0..2 {
            game.field.leg = Leg::Route(0);
            for _ in 0..ROUTE_WAIT + BANNER_STEPS as u32 + 2 {
                game.step(NOTHING);
                if let Some(text) = &game.banner().map(str::to_string)
                    && !seen.contains(text)
                {
                    seen.push(text.clone());
                }
            }
        }
        seen
    };
    // Round fifteen: the map carries its own help (`MAP_HELP`), so no
    // banner hint shows on it, first run or not.
    assert!(hints(&mut first).is_empty());
    // Not past the first runs.
    let mut later = veteran(Game::new(false, 1, 0));
    later.progress.runs = HINT_RUNS;
    key(&mut later, Key::Start);
    assert!(hints(&mut later).is_empty());
    // A dock's hint follows its sector banner (SECTOR 1 long over).
    let mut game = veteran(Game::new(false, 1, 0));
    key(&mut game, Key::Start);
    game.banners.live = None;
    game.field.node = Node::Treasure;
    game.field.leg = Leg::Clear(1);
    game.step(NOTHING);
    assert_eq!(game.waiting(), ["FLY INTO A POD"]);
}

// Focus and full screen.

#[test]
fn losing_focus_pauses_only_a_game_in_play() {
    let mut game = playing();
    game.focus_lost();
    assert_eq!(game.phase, Phase::Paused);
    assert!(game.take_sounds().is_empty(), "quietly");
    game.focus_lost();
    assert_eq!(game.phase, Phase::Paused);
    for phase_game in [game_on_ready(), over()] {
        let mut other = phase_game;
        let phase = other.phase;
        other.focus_lost();
        assert_eq!(other.phase, phase);
    }
}

fn game_on_ready() -> Game {
    game()
}

#[test]
fn the_full_button_shows_only_on_ready_and_pause_when_available() {
    for layout in [landscape(), portrait()] {
        let full = layout.full;
        let field = layout.field_rect();
        assert!(full.w >= 44 && full.h >= 44, "{full:?}");
        assert!(
            full.x >= field.x
                && full.y >= field.y
                && full.x + full.w <= field.x + field.w
                && full.y + full.h <= field.y + field.h,
            "on the field: {full:?}"
        );
        // Clear of the fighter waiting at the start.
        let ship = layout.to_canvas(SHIP_START);
        assert!(!contains(full, ship));
        let tap = center(full);
        // The hangar's FULL is its own, in the corner (the pause box's
        // on the field): not offered, a first launch's tap there starts
        // the game as any other.
        let corner = center(layout.hangar.full);
        let mut game = game_on_ready();
        press(&mut game, &layout, FINGER, corner);
        assert!(!game.take_fullscreen());
        assert_eq!(game.phase, Phase::Playing);
        // Offered: on the hangar it asks, and does not start.
        let mut game = game_on_ready();
        game.fullscreen = true;
        assert!(game.full_shown());
        press(&mut game, &layout, FINGER, corner);
        assert!(game.take_fullscreen());
        assert!(!game.take_fullscreen(), "once");
        assert_eq!(game.phase, Phase::Ready);
        // In play it is gone: the tap flies.
        key(&mut game, Key::Start);
        assert!(!game.full_shown());
        press(&mut game, &layout, FINGER, tap);
        assert!(!game.take_fullscreen());
        assert!(!game.drags.is_empty());
        // Paused it shows again, and does not resume.
        key(&mut game, Key::Pause);
        assert!(game.full_shown());
        press(&mut game, &layout, FINGER, tap);
        assert!(game.take_fullscreen());
        assert_eq!(game.phase, Phase::Paused);
        // The F key asks on any screen, only when offered.
        key(&mut game, Key::Full);
        assert!(game.take_fullscreen());
        game.fullscreen = false;
        key(&mut game, Key::Full);
        assert!(!game.take_fullscreen());
        // Drawn only when shown.
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        let mut paused = playing();
        key(&mut paused, Key::Pause);
        let hidden = draw(&paused);
        paused.fullscreen = true;
        assert_ne!(draw(&paused), hidden);
    }
}

// Heat.

#[test]
fn heat_is_offered_only_once_unlocked() {
    let layout = landscape();
    let chip = center(heat_chip(&layout));
    // A new pilot chooses only CADET or NORMAL; a tap elsewhere starts
    // at heat 0.
    let mut game = game_on_ready();
    assert!(game.heat_offered());
    key(&mut game, Key::Right);
    assert_eq!((game.cadet, game.heat), (true, 0));
    key(&mut game, Key::Right);
    assert_eq!((game.cadet, game.heat), (false, 0));
    press(&mut game, &layout, FINGER, layout.to_canvas((120.0, 280.0)));
    assert_eq!((game.phase, game.field.heat), (Phase::Playing, 0));
    // A win opens heat 1, once.
    let won = won();
    assert_eq!(won.progress.heat, 1);
    // Under the gate's panel it waits for play (round fifteen).
    assert!(won.held_banners.contains(&"HEAT 1 OPEN".to_string()));
    // Then the chip and the keys pick it, and the run starts at it.
    let mut game = game_on_ready();
    game.progress.heat = 2;
    assert!(game.heat_offered());
    press(&mut game, &layout, FINGER, chip);
    assert_eq!((game.phase, game.heat), (Phase::Ready, 1));
    key(&mut game, Key::Right);
    key(&mut game, Key::Right);
    assert!(game.cadet, "CADET after the highest open");
    key(&mut game, Key::Right);
    assert_eq!((game.cadet, game.heat), (false, 0), "then round");
    key(&mut game, Key::Left);
    key(&mut game, Key::Left);
    assert_eq!(game.heat, 2);
    key(&mut game, Key::Start);
    assert_eq!(
        (game.field.heat, game.field.base()),
        (2, 2 * skyfire_core::HEAT_STEP)
    );
    assert_eq!(game.progress.pick, 2, "remembered");
    for layout in [landscape(), portrait()] {
        let mut ready = veteran(Game::new(false, 1, 0));
        ready.progress.heat = 1;
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        ready.draw(&mut canvas, &layout);
        // (The hangar's chip: on the canvas, clear of its FULL button.)
        let chip = heat_chip(&layout);
        assert!(chip.x >= 0 && chip.x + chip.w <= layout.size.0);
        assert!(!overlaps(chip, layout.hangar.full));
    }
}

#[test]
fn each_heat_saves_its_own_best() {
    let mut store: Vec<(String, String)> = vec![
        (STORAGE_KEY.to_string(), "1000".to_string()),
        (heat_key(STORAGE_KEY, 1), "300".to_string()),
        (heat_key(SPLITS_KEY, 1), "100,200".to_string()),
        (PROGRESS_KEY.to_string(), "runs=4;heat=1;pick=1".to_string()),
    ];
    let mut game = veteran(Game::new(false, 1, 0));
    let saved = store.clone();
    game.load(|key| saved.iter().find(|(k, _)| k == key).map(|(_, t)| t.clone()));
    assert_eq!(
        (game.heat, game.best, game.rival.clone()),
        (1, 300, vec![100, 200])
    );
    game.pick_heat(0);
    assert_eq!(game.best, 1000);
    game.pick_heat(1);
    key(&mut game, Key::Start);
    game.field.leg = Leg::Boss;
    game.field.score = 500;
    game.step(NOTHING);
    let saves = game.saves();
    assert!(saves.contains(&("skyfire.best.r11.h1".to_string(), "500".to_string())));
    assert!(
        !saves.iter().any(|(k, _)| k == STORAGE_KEY),
        "heat 0 untouched"
    );
    store.extend(saves);
    assert_eq!(heat_key(SPLITS_KEY, 2), "skyfire.splits.r11.h2");
}

// Medals.

/// The medal bit of `name`.
fn medal(name: &str) -> u32 {
    1 << MEDALS.iter().position(|m| m.name == name).unwrap()
}

/// What a fresh game, set up by `setup` and stepped once, has earned.
fn earned_after(setup: impl Fn(&mut Game)) -> u32 {
    let mut game = playing();
    setup(&mut game);
    game.step(NOTHING);
    game.progress.medals
}

#[test]
fn chain_medals_come_at_25_and_60_links() {
    assert_eq!(earned_after(|g| g.field.chain.best = 24), 0);
    assert_eq!(earned_after(|g| g.field.chain.best = 25), medal("CHAIN 25"));
    let both = medal("CHAIN 25") | medal("CHAIN 60");
    assert_eq!(earned_after(|g| g.field.chain.best = 60), both);
}

#[test]
fn a_clean_fast_sector_earns_clean_sector_and_fast_boss() {
    let game = cleared();
    assert_eq!(
        game.progress.medals & (medal("CLEAN LEG") | medal("FAST BOSS")),
        medal("CLEAN LEG") | medal("FAST BOSS")
    );
    assert_eq!(game.progress.medals & medal("HARD WON"), 0, "a patrol");
    // A bomb dropped, a slow boss: neither.
    let mut game = playing();
    game.field.stage = 3;
    game.field.ship.invulnerable = u32::MAX;
    game.field.bomb();
    game.field.bomb_steps = 0;
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.hp = 1;
    boss.sway = medals::FAST_BOSS_STEPS + 60;
    while game.field.boss.is_some() {
        let x = game.field.boss.map_or(0.0, |b| b.x);
        game.step(Held {
            fire: true,
            target: Some((x, 280.0)),
            ..NOTHING
        });
    }
    let won = medal("CLEAN LEG") | medal("FAST BOSS");
    assert_eq!(game.progress.medals & won, 0);
}

#[test]
fn hard_won_and_nest_raider_need_their_nodes() {
    let mut hard = playing();
    hard.field.node = Node::Hard;
    assert_ne!(cleared_from(hard).progress.medals & medal("HARD WON"), 0);
    let mut lost = playing();
    lost.field.node = Node::Hard;
    lost.field.sector_losses = 1;
    assert_eq!(cleared_from(lost).progress.medals & medal("HARD WON"), 0);
    let mut nest = playing();
    nest.field.node = Node::Nest;
    nest.field.sector_losses = 1;
    assert_ne!(cleared_from(nest).progress.medals & medal("NEST RAIDER"), 0);
}

#[test]
fn victory_and_deep_run_medals() {
    assert_ne!(won().progress.medals & medal("VICTORY"), 0);
    let mut second = playing();
    second.field.set_zone(3);
    let game = cleared_from(second);
    assert_ne!(game.progress.medals & medal("DEEP RUN"), 0);
    assert_eq!(game.progress.medals & medal("VICTORY"), 0);
    let mut zone1 = playing();
    zone1.field.set_zone(1);
    assert_eq!(cleared_from(zone1).progress.medals & medal("DEEP RUN"), 0);
}

#[test]
fn a_medal_is_announced_once() {
    let mut game = playing();
    game.banners.live = None;
    game.field.chain.best = 30;
    assert_eq!(game.step(NOTHING), Outcome::Save, "kept at once");
    assert!(game.take_sounds().contains(&"medal"));
    // Its banner waits out the fight (round thirteen, D2 B), then
    // comes at the calm.
    game.step(NOTHING);
    assert_eq!(game.waiting(), ["MEDAL: CHAIN 25"]);
    game.field.leg = Leg::Salvage;
    game.step(NOTHING);
    assert_eq!(game.banner(), Some("MEDAL: CHAIN 25"));
    for _ in 0..3 * BANNER_STEPS {
        game.step(NOTHING);
        assert!(!game.take_sounds().contains(&"medal"));
    }
    // The game over screen names it and the next goal.
    game.field.lives = 1;
    shoot_ship(&mut game);
    let lines: Vec<String> = game.summary_lines().into_iter().map(|l| l.0).collect();
    assert!(lines.contains(&"MEDAL CHAIN 25".to_string()), "{lines:?}");
    assert!(lines.contains(&"A CHAIN OF 60".to_string()), "{lines:?}");
    assert!(lines.contains(&"YOU: 30 OF 60".to_string()), "{lines:?}");
    // A medal earned before is not new.
    let mut again = playing();
    again.progress.medals = medal("CHAIN 25");
    again.field.chain.best = 30;
    again.step(NOTHING);
    assert!(!again.take_sounds().contains(&"medal"));
    assert_eq!(again.run_medals, 0);
}

#[test]
fn every_medal_name_and_hint_can_be_written_and_fits() {
    for medal in &MEDALS {
        let banner = format!("MEDAL: {}", medal.name);
        assert!(sandbox_ui::pixel::text::drawable(&banner), "{banner}");
        assert!(
            pixelfont::text_size(&banner, 2).0 <= FIELD_W as i32 - 8,
            "{banner}"
        );
        // The game over box's lines, at scale 2 (round four).
        for line in [format!("MEDAL {}", medal.name), medal.hint.to_string()] {
            assert!(sandbox_ui::pixel::text::drawable(&line), "{line}");
            assert!(line.len() <= draw::SUMMARY_CHARS, "{line}");
        }
    }
}

#[test]
fn a_medal_finished_by_the_last_crash_still_counts() {
    let mut game = playing();
    game.field.lives = 1;
    game.field.chain.best = 25;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    assert_ne!(game.progress.medals & medal("CHAIN 25"), 0);
}

mod banners;
mod cadet;
mod hibit_bosses;
mod hibit_cast;
mod hibit_field;
mod hub;
mod qa;
mod retro8;
mod retro8_backdrop;
mod retro8_bosses;
mod retro8_cast;
mod retro8_field;
mod retro8_fx;
mod retro8_goals;
mod retro8_marks;
mod retro8_screens;
mod round11;
mod round12;
mod round13;
mod round14;
mod round14_ui;
mod round15_ui;
mod round16_art;
mod round16_p6;
mod round16_rules;
mod round16_sound;
mod round16_ui;
mod round17_art;
mod round17_rules;
mod round17_sound;
mod round17_ui;
mod round7;
mod round8;
mod scene;
mod screens;
mod text;
mod ui;

// Music cues.

/// A game in play in sector `stage`'s waves (heat `heat`), the script
/// held back so nothing comes in.
/// The base danger of lap `lap`'s sector `sector` before round fifteen.
fn base_before_zones(lap: u32, sector: u32) -> u32 {
    let lap_base = [0, 6, 9][(lap.max(1) - 1).min(2) as usize];
    (sector.saturating_sub(1).min(6) + lap_base).min(DANGER_MAX)
}

/// Round fifteen's zones climb more slowly than the laps did: heat
/// stands in for the difference, so a test written for lap `lap`'s
/// sector `sector` meets the danger it was written for.
fn old_base(field: &mut skyfire_core::Field, lap: u32, sector: u32) {
    let now = skyfire_core::difficulty(field.stage);
    field.lift += base_before_zones(lap, sector).saturating_sub(now);
}

fn in_waves(stage: u32, heat: u32) -> Game {
    let mut game = playing();
    // Heat lifted every base before round sixteen; it is fractures now.
    game.field.lift = heat;
    game.field.stage = stage;
    old_base(&mut game.field, 1, stage);
    // Fly act two's eased opening first, as a real run would, so the
    // sector's danger (and the music's tempo) is its full value.
    if stage >= skyfire_core::PLATE_FROM {
        game.field.start_stage(skyfire_core::PLATE_FROM);
    }
    game.field.start_stage(stage);
    game.field.script.clear();
    game.field.ship.invulnerable = 0;
    game
}

/// A game whose boss (sector 3) falls on the next step or two.
fn boss_about_to_fall() -> Game {
    let mut game = playing();
    game.field.stage = 3;
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.hp = 1;
    let mut shot = skyfire_core::Shot::fired(
        &skyfire_core::Stats::default(),
        (120.0, skyfire_core::BOSS_Y + 30.0),
        0.0,
    );
    shot.w = skyfire_core::WIDTH;
    game.field.shots.push(shot);
    game
}

#[test]
fn the_title_plays_on_the_ready_screen_and_after_game_over() {
    let title = MusicCue {
        song: Some(SONG_TITLE),
        tempo: TEMPO_TITLE,
        paused: false,
    };
    let game = game();
    assert_eq!(game.music(), title);
    let mut game = playing();
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    // Silence under the game over jingle, then the title again.
    for _ in 1..OVER_JINGLE_STEPS {
        assert_eq!(game.music().song, None);
        game.step(NOTHING);
    }
    game.step(NOTHING);
    assert_eq!(game.music(), title);
    // Docks play the title too, at its one tempo.
    let game = docked(Node::Shop);
    assert_eq!(
        game.music(),
        MusicCue {
            paused: false,
            ..title
        }
    );
}

/// A game in sector `stage`'s waves on lap 1 with its surge full: the
/// danger is the sector's base plus one.
fn surged(stage: u32) -> Game {
    let mut game = in_waves(stage, 0);
    game.field.sector_combat = skyfire_core::SURGE_STEPS as u32;
    game
}

/// Sector 3 surged (DANGER 3, step 1), stepped once, then a ship lost:
/// the ease takes the danger to 2 (step 0), and the music holds step 1.
fn eased_in_sector_three() -> Game {
    let mut game = surged(3);
    game.step(NOTHING);
    assert_eq!(game.field.difficulty(), 3);
    assert_eq!(game.music().tempo, 1);
    shoot_ship(&mut game);
    assert_eq!(game.field.difficulty(), 2, "the ease");
    assert_eq!(stage_tempo(game.field.difficulty(), 1), 0);
    assert_eq!(game.music().tempo, 1, "held");
    game
}

#[test]
fn the_stage_tempo_follows_the_skys_mood() {
    // DANGER 0 to 10 on lap 1: the sky's four moods, one step each.
    let table: Vec<u8> = (0..=DANGER_MAX).map(|d| stage_tempo(d, 1)).collect();
    assert_eq!(table, [0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3]);
    for d in 0..=DANGER_MAX {
        assert_eq!(stage_tempo(d, 1), STAGE_TEMPOS[palette::mood(d)], "{d}");
    }
    assert_eq!(STAGE_TEMPOS.len(), palette::SKIES.len());
    // In play the cue reads the live danger (what the meter shows).
    for (stage, heat, tempo) in [(1, 0, 0), (3, 0, 0), (4, 0, 1), (7, 0, 2), (7, 3, 3)] {
        let game = in_waves(stage, heat);
        let d = game.field.difficulty();
        let cue = game.music();
        assert_eq!(cue.song, Some(SONG_STAGE), "stage {stage}");
        assert_eq!(cue.tempo, tempo, "stage {stage} heat {heat} danger {d}");
        assert_eq!(cue.tempo, stage_tempo(d, 1));
    }
}

#[test]
fn the_tempo_steps_are_ordered_and_the_hold_fits_in_the_ease() {
    assert!(STAGE_TEMPOS.windows(2).all(|w| w[0] < w[1]));
    const {
        assert!(TEMPO_OVERDRIVE > STAGE_TEMPOS[STAGE_TEMPOS.len() - 1]);
        assert!(TEMPO_BOSS < TEMPO_BOSS_TOP && TEMPO_BOSS_TOP < TEMPO_FINAL);
    }
    assert!(TEMPO_LAP_MIN.windows(2).all(|w| w[0] <= w[1]));
    assert!(TEMPO_LAP_MIN.iter().all(|t| STAGE_TEMPOS.contains(t)));
    // A lost ship's fall is heard: the hold plus the longest bar (2.4 s
    // at 100 BPM) is under the ease.
    const LONGEST_BAR: u64 = 144;
    const { assert!(TEMPO_HOLD_STEPS + LONGEST_BAR < skyfire_core::EASE_STEPS as u64) };
}

#[test]
fn a_rise_is_in_the_cue_at_once() {
    let mut game = in_waves(3, 0);
    assert_eq!(game.music().tempo, 0);
    // The surge takes DANGER 2 to 3: step 1 before any step follows it.
    game.field.sector_combat = skyfire_core::SURGE_STEPS as u32;
    assert_eq!(game.music().tempo, 1);
    game.step(NOTHING);
    assert_eq!(game.music().tempo, 1);
}

#[test]
fn a_lost_ship_drops_the_tempo_only_after_the_hold() {
    let mut game = eased_in_sector_three();
    for held in 1..TEMPO_HOLD_STEPS {
        game.step(NOTHING);
        assert_eq!(game.music().tempo, 1, "after {held} steps");
    }
    game.step(NOTHING);
    assert_eq!(game.music().tempo, 0, "the hold is over");
    // When the ease wears off the step comes back at once.
    while game.field.ease > 0 {
        assert_eq!(game.music().tempo, 0);
        game.step(NOTHING);
    }
    assert_eq!(game.field.difficulty(), 3);
    assert_eq!(game.music().tempo, 1);
}

#[test]
fn a_dip_shorter_than_the_hold_changes_nothing() {
    // Sector 3 (base 2) with two items over a full gun: 2 + 1.5, step 1.
    let mut game = in_waves(3, 0);
    game.field.ship.level = MAX_LEVEL;
    game.field.take_item(Item::FusionCell);
    game.field.take_item(Item::CoolantLoop);
    assert_eq!(game.field.difficulty(), 3);
    game.step(NOTHING);
    assert_eq!(game.music().tempo, 1);
    // A spread level lost for one step, then for one step short of the
    // hold: the music never moves.
    for blip in [1, TEMPO_HOLD_STEPS - 1] {
        game.field.ship.level = MAX_LEVEL - 1;
        assert_eq!(game.field.difficulty(), 2);
        for _ in 0..blip {
            game.step(NOTHING);
            assert_eq!(game.music().tempo, 1, "blip of {blip}");
        }
        game.field.ship.level = MAX_LEVEL;
        game.step(NOTHING);
        assert_eq!(game.music().tempo, 1, "blip of {blip}");
    }
    // Gear lost for the whole hold: the music falls.
    game.field.ship.level = MAX_LEVEL - 1;
    for _ in 0..TEMPO_HOLD_STEPS {
        game.step(NOTHING);
    }
    assert_eq!(game.music().tempo, 0);
}

#[test]
fn the_follower_rises_at_once_and_falls_after_the_hold() {
    let mut follow = TempoFollow::new(2);
    assert_eq!(follow.heard(3), 3, "a rise is heard before it is followed");
    assert_eq!(follow.follow(3), 3);
    assert_eq!(follow.heard(1), 3);
    // Lower steps in a row, whichever: the fall lands on the 90th, on
    // the step wanted then.
    for i in 1..TEMPO_HOLD_STEPS {
        assert_eq!(follow.follow(if i % 2 == 0 { 1 } else { 2 }), 3, "{i}");
    }
    assert_eq!(follow.follow(1), 1);
    // One step back at the step heard restarts the hold.
    let mut follow = TempoFollow::new(3);
    for _ in 1..TEMPO_HOLD_STEPS {
        follow.follow(0);
    }
    assert_eq!(follow.follow(3), 3);
    for _ in 1..TEMPO_HOLD_STEPS {
        assert_eq!(follow.follow(0), 3);
    }
    // A reset (a new loop) carries no hold.
    follow.reset(1);
    assert_eq!(follow.heard(0), 1);
    assert_eq!(follow.follow(4), 4);
}

#[test]
fn a_pause_holds_a_pending_fall() {
    let mut game = eased_in_sector_three();
    for _ in 0..40 {
        game.step(NOTHING);
    }
    key(&mut game, Key::Pause);
    for _ in 0..1_000 {
        game.step(NOTHING);
        assert_eq!(
            game.music(),
            MusicCue {
                song: Some(SONG_STAGE),
                tempo: 1,
                paused: true
            }
        );
    }
    key(&mut game, Key::Pause);
    for _ in 41..TEMPO_HOLD_STEPS {
        game.step(NOTHING);
        assert_eq!(game.music().tempo, 1);
    }
    game.step(NOTHING);
    assert_eq!(game.music().tempo, 0);
}

#[test]
fn a_new_loop_starts_on_its_own_step() {
    // Holding step 1 over a wanted 0 ...
    let mut game = eased_in_sector_three();
    for _ in 0..10 {
        game.step(NOTHING);
    }
    assert_eq!(game.music().tempo, 1);
    // ... the next sector's waves start on their own step, no hold
    // carried over, even on the same song.
    game.field.start_stage(2);
    game.field.script.clear();
    assert_eq!(game.music().song, Some(SONG_STAGE));
    assert_eq!(game.music().tempo, 0);
    game.step(NOTHING);
    assert_eq!(game.music().tempo, 0);
    // A new run starts afresh too: its sector 3 (DANGER 2) is not held
    // at the step the last run's sector 3 reached.
    let mut game = surged(3);
    game.step(NOTHING);
    assert_eq!(game.music().tempo, 1);
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
    game.field.start_stage(3);
    game.field.script.clear();
    assert_eq!(game.music().tempo, 0);
}

#[test]
fn the_warning_silences_the_stage_and_the_boss_brings_its_theme() {
    let mut game = in_waves(2, 0);
    assert_eq!(game.music().song, Some(SONG_STAGE));
    game.field.clock = skyfire_core::STAGE_STEPS;
    game.step(NOTHING);
    assert!(matches!(game.field.leg, Leg::Warning(_)));
    assert_eq!(game.music().song, None);
    while matches!(game.field.leg, Leg::Warning(_)) {
        game.step(NOTHING);
    }
    assert_eq!(game.field.leg, Leg::Boss);
    assert_eq!(
        game.music(),
        MusicCue {
            song: Some(SONG_BOSS),
            tempo: TEMPO_BOSS,
            paused: false
        }
    );
    // The breathers are quiet.
    for leg in [Leg::Salvage, Leg::Route(0), Leg::Clear(9), Leg::Gate] {
        game.field.leg = leg;
        assert_eq!(game.music().song, None, "{leg:?}");
    }
}

#[test]
fn each_jingle_is_queued_once() {
    // A boss falls.
    let mut game = boss_about_to_fall();
    for _ in 0..30 {
        game.step(NOTHING);
    }
    assert!(game.field.boss.is_none());
    assert_eq!(game.take_jingles(), [JINGLE_CLEAR]);
    // The score passes the best.
    let mut game = playing();
    game.field.score = game.best + 100;
    game.step(NOTHING);
    game.field.score += 100;
    game.step(NOTHING);
    assert_eq!(game.take_jingles(), [JINGLE_BEST]);
    // A final falls: the victory (not the clear, and not the best its
    // points pass).
    let mut game = won();
    for _ in 0..VICTORY_STEPS + 10 {
        pass(&mut game);
    }
    assert_eq!(game.take_jingles(), [JINGLE_VICTORY]);
    // The last ship is lost, with a new best: only the game over.
    let mut game = playing();
    game.field.lives = 1;
    game.field.score = game.best + 100;
    shoot_ship(&mut game);
    for _ in 0..OVER_JINGLE_STEPS {
        game.step(NOTHING);
    }
    assert_eq!(game.take_jingles(), [JINGLE_OVER]);
    assert!(game.take_jingles().is_empty());
}

#[test]
fn pause_holds_the_music() {
    let mut game = in_waves(5, 0);
    let playing = game.music();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(
        game.music(),
        MusicCue {
            paused: true,
            ..playing
        }
    );
    key(&mut game, Key::Pause);
    assert_eq!(game.music(), playing);
}

#[test]
fn each_lap_has_its_tempo_floor() {
    // A sector opens on its lap's floor: lap 1's mood (never under 0),
    // lap 2 and later the arc's floor whatever the danger.
    for lap in 1..=7 {
        let floor = TEMPO_LAP_MIN[(lap as usize - 1).min(2)];
        for d in 0..=DANGER_MAX {
            let step = stage_tempo(d, lap);
            assert!(step >= floor, "lap {lap} danger {d}");
            if lap > 1 {
                assert_eq!(step, floor, "lap {lap} danger {d}");
            }
        }
        assert_eq!(stage_tempo(0, lap), floor, "lap {lap}");
    }
    assert_eq!(TEMPO_LAP_MIN, [0, 2, 3]);
    // Lap 2's first sector opens at its base (6): step 2.
    let mut game = playing();
    game.field.start_stage(skyfire_core::RUN_STAGES + 1);
    game.field.leg = Leg::Waves;
    assert_eq!(game.field.difficulty(), 4);
    assert_eq!(game.music().tempo, TEMPO_LAP_MIN[1]);
}

/// A game in sector `stage`'s waves on lap `lap`, the script held back
/// so nothing comes in.
fn in_lap_waves(lap: u32, stage: u32) -> Game {
    let mut game = in_waves(1, 0);
    game.field.stage = skyfire_core::RUN_STAGES * (lap - 1) + stage;
    old_base(&mut game.field, lap, stage);
    game.field
        .start_stage(skyfire_core::RUN_STAGES * (lap - 1) + stage);
    game.field.script.clear();
    game
}

#[test]
fn late_laps_climb_within_each_sector() {
    // Lap 2 opens each sector on 138.5 BPM and lifts to 150 after
    // `ARC_STEPS` of combat; lap 3 and later open on 150 and lift to
    // the overdrive, whatever the danger (top from lap 2's middle on).
    // With `DEEP_RANKS` (3) fracture ranks held every floor is one step
    // higher: lap 3 and later open on the overdrive and lift to 180 BPM
    // (round sixteen, phase 6); two ranks change nothing.
    assert_eq!(OVERDRIVE_LAP, 3);
    assert_eq!(DEEP_RANKS, 3);
    let two = skyfire_core::Fractures::default().with(skyfire_core::Fracture::Crowded, 2);
    let three = two.with(skyfire_core::Fracture::ThinHull, 1);
    let cases = [(2, 2), (3, 3), (4, 3), (7, 3)]
        .into_iter()
        .flat_map(|(lap, floor)| {
            [(two, floor), (three, floor + 1)]
                .map(|(held, deep)| (lap, held, deep))
                .into_iter()
                .chain([(lap, skyfire_core::Fractures::default(), floor)])
        });
    for (lap, held, floor) in cases {
        for stage in [1, 2, 5] {
            let mut game = in_lap_waves(lap, stage);
            game.field.fractures = held;
            let at = format!("lap {lap} sector {stage} ranks {}", held.taken());
            let song = stage_song(game.field.zone());
            assert_eq!(game.music().song, Some(song), "{at}");
            assert_eq!(game.music().tempo, floor, "{at} opens");
            while game.field.sector_combat < ARC_STEPS {
                assert_eq!(game.music().tempo, floor, "{at}");
                assert_eq!(stage_step(&game.field), floor, "{at}");
                game.step(NOTHING);
            }
            assert_eq!(game.music().tempo, floor + 1, "{at} lifts");
            assert_eq!(stage_step(&game.field), floor + 1, "{at}");
            // The lift holds to the sector's end ...
            for _ in 0..600 {
                game.step(NOTHING);
                assert_eq!(game.music().tempo, floor + 1, "{at} holds");
            }
            // ... and the next sector opens on the floor again.
            game.field.start_stage(game.field.stage + 1);
            game.field.script.clear();
            assert_eq!(game.music().tempo, floor, "{at}: the next sector");
            game.step(NOTHING);
            assert_eq!(game.music().tempo, floor, "{at}: the next sector");
        }
    }
    // The overdrive comes from lap 3's lift only.
    for lap in 1..=7 {
        let lifted = TEMPO_LAP_MIN[(lap as usize - 1).min(2)] + 1;
        assert_eq!(lifted == TEMPO_OVERDRIVE, lap >= OVERDRIVE_LAP, "{lap}");
        for d in 0..=DANGER_MAX {
            assert_ne!(stage_tempo(d, lap), TEMPO_OVERDRIVE, "lap {lap} {d}");
        }
    }
    // 180 BPM comes from a deep run's lift on lap 3 and later only.
    for lap in 1..=7 {
        let deep = TEMPO_LAP_MIN[(lap as usize - 1).min(2)] + deep_lift(&three) + 1;
        assert_eq!(deep == TEMPO_DEEP, lap >= OVERDRIVE_LAP, "{lap}");
    }
    // Lap 1 has no arc: the sky's mood alone (DANGER 0 to 1 here), even
    // with three ranks held.
    let mut game = in_waves(1, 0);
    game.field.sector_combat = 2 * ARC_STEPS;
    game.field.fractures = three;
    assert_eq!(game.music().tempo, STAGE_TEMPOS[0]);
    game.step(NOTHING);
    assert_eq!(game.music().tempo, STAGE_TEMPOS[0]);
}

#[test]
fn a_lost_ship_cancels_the_late_laps_lift() {
    for (lap, floor) in [(2, 2), (3, 3), (5, 3)] {
        // Lifted, then a ship lost: the lift holds through the hold,
        // falls to the floor, and comes back when the ease ends.
        let mut game = in_lap_waves(lap, 1);
        game.field.sector_combat = ARC_STEPS;
        game.step(NOTHING);
        assert_eq!(game.music().tempo, floor + 1, "lap {lap}");
        shoot_ship(&mut game);
        assert!(game.field.ease > 0, "lap {lap}");
        assert_eq!(stage_step(&game.field), floor, "lap {lap}");
        for held in 1..TEMPO_HOLD_STEPS {
            game.step(NOTHING);
            assert_eq!(game.music().tempo, floor + 1, "lap {lap} after {held}");
        }
        game.step(NOTHING);
        assert_eq!(game.music().tempo, floor, "lap {lap}: the hold is over");
        while game.field.ease > 0 {
            assert_eq!(game.music().tempo, floor, "lap {lap}");
            game.step(NOTHING);
        }
        assert_eq!(game.music().tempo, floor + 1, "lap {lap}: back");
        // On the floor, a lost ship changes nothing: never under it.
        let mut game = in_lap_waves(lap, 1);
        game.step(NOTHING);
        shoot_ship(&mut game);
        assert!(game.field.ease > 0, "lap {lap}");
        while game.field.ease > 0 {
            assert_eq!(stage_step(&game.field), floor, "lap {lap}");
            assert_eq!(game.music().tempo, floor, "lap {lap}: on the floor");
            game.step(NOTHING);
        }
        assert_eq!(game.music().tempo, floor, "lap {lap}");
        // An ease over the arc's mark puts the lift off to its end (the
        // arc counts the sector's combat from its start).
        let mut game = in_lap_waves(lap, 1);
        game.field.sector_combat = ARC_STEPS - 100;
        game.step(NOTHING);
        shoot_ship(&mut game);
        while game.field.ease > 0 {
            assert_eq!(game.music().tempo, floor, "lap {lap}: eased");
            game.step(NOTHING);
        }
        assert!(game.field.sector_combat >= ARC_STEPS, "lap {lap}");
        assert_eq!(game.music().tempo, floor + 1, "lap {lap}: lifted");
    }
}

#[test]
fn the_arc_fits_the_hold() {
    // The ease (6 s) outlasts the hold, so a lost ship is heard; so
    // does the floor half of a sector, so a lift is never a blip.
    const {
        assert!(skyfire_core::EASE_STEPS as u64 > TEMPO_HOLD_STEPS);
        assert!(ARC_STEPS as u64 > TEMPO_HOLD_STEPS);
        assert!(ARC_STEPS < skyfire_core::STAGE_STEPS);
    }
}

#[test]
fn the_boss_is_never_slower_than_the_stage() {
    // Every lap: lifted waves, then the warning and the boss.
    for lap in 1..=5 {
        let mut game = in_lap_waves(lap, 3);
        game.field.sector_combat = ARC_STEPS;
        game.step(NOTHING);
        let stage = game.music().tempo;
        game.field.clock = skyfire_core::STAGE_STEPS;
        game.step(NOTHING);
        assert!(matches!(game.field.leg, Leg::Warning(_)), "lap {lap}");
        while matches!(game.field.leg, Leg::Warning(_)) {
            game.step(NOTHING);
        }
        assert_eq!(game.field.leg, Leg::Boss, "lap {lap}");
        assert_eq!(game.music().song, Some(SONG_BOSS), "lap {lap}");
        assert!(game.music().tempo >= stage, "lap {lap}: {stage}");
    }
    // Even where the boss's own step is lower: today no danger makes
    // one (the top mood from lap 3 on), so the lap 1 sector 3 waves
    // here are taken to have asked for the overdrive.
    let mut game = in_waves(3, 0);
    game.step(NOTHING);
    assert_eq!(game.stage_asked, Some((3, STAGE_TEMPOS[0])));
    game.stage_asked = Some((3, TEMPO_OVERDRIVE));
    game.field.leg = Leg::Boss;
    game.field.start_boss();
    assert_eq!(boss_tempo(&game.field), TEMPO_BOSS);
    assert_eq!(game.music().tempo, TEMPO_OVERDRIVE);
    game.step(NOTHING);
    assert_eq!(game.music().tempo, TEMPO_OVERDRIVE);
    // The next sector's boss does not inherit it.
    game.field.start_stage(4);
    game.field.leg = Leg::Boss;
    game.field.start_boss();
    assert_eq!(game.music().tempo, TEMPO_BOSS);
}

/// A game in sector `stage`'s boss fight on lap `lap`, the boss at its
/// height, the ship unhittable.
fn in_boss_fight(lap: u32, stage: u32) -> Game {
    let mut game = playing();
    game.field.stage = skyfire_core::RUN_STAGES * (lap - 1) + stage;
    old_base(&mut game.field, lap, stage);
    game.field
        .start_stage(skyfire_core::RUN_STAGES * (lap - 1) + stage);
    game.field.script.clear();
    game.field.leg = Leg::Boss;
    game.field.start_boss();
    game.field.boss.as_mut().unwrap().y = skyfire_core::BOSS_Y;
    game.field.ship.invulnerable = u32::MAX;
    game
}

#[test]
fn every_zone_plays_its_band_s_stage_song() {
    // Round seventeen: "Acid Drive" in zones 1 and 2, then a song for
    // each band of zones (was: one stage track every zone).
    for zone in 1..=30 {
        let song = match zone {
            1 | 2 => SONG_STAGE,
            3 | 4 => "crosswind",
            5..=8 => "ionstorm",
            _ => "farsignal",
        };
        assert_eq!(stage_song(zone), song, "zone {zone}");
    }
    for (lap, stage) in [(1, 1), (2, 1), (2, 4), (3, 3), (3, 4), (5, 2)] {
        let game = in_lap_waves(lap, stage);
        let cue = game.music();
        let song = stage_song(game.field.zone());
        assert_eq!(cue.song, Some(song), "lap {lap} sector {stage}");
        assert!(cue.tempo >= TEMPO_LAP_MIN[(lap as usize - 1).min(2)]);
    }
}

#[test]
fn the_boss_fights_at_150_and_at_163_at_the_top_danger() {
    // Lap 1 sector 3 (DANGER 2) and lap 2 sector 3 (8): 150 BPM.
    for lap in [1, 2] {
        let game = in_boss_fight(lap, 3);
        assert_eq!(game.music().song, Some(SONG_BOSS));
        assert_eq!(game.music().tempo, TEMPO_BOSS, "lap {lap}");
        assert_eq!(boss_tempo(&game.field), TEMPO_BOSS);
    }
    // The top mood (DANGER 9 and 10): 163.6.
    let game = in_boss_fight(3, 3);
    assert!(game.field.difficulty() >= 9);
    assert_eq!(game.music().tempo, TEMPO_BOSS_TOP);
}

#[test]
fn a_raging_boss_brings_the_final_step() {
    let mut game = in_boss_fight(1, 3);
    assert_eq!(game.music().tempo, TEMPO_BOSS);
    let boss = game.field.boss.as_mut().unwrap();
    boss.hp = boss.max_hp / 3 + 1;
    assert!(!boss.raging());
    assert_eq!(game.music().tempo, TEMPO_BOSS);
    let boss = game.field.boss.as_mut().unwrap();
    boss.hp = boss.max_hp / 3 - 1;
    assert!(boss.raging());
    assert_eq!(game.music().tempo, TEMPO_FINAL);
}

#[test]
fn a_last_clock_running_low_brings_the_final_step() {
    // Round sixteen: the last phase's clock (a warden's only one) under
    // the plate's red 5 s brings the final step, as the overload did.
    let mut game = in_boss_fight(1, 3);
    let left = game.field.boss_steps_left().expect("a clock");
    assert!(left >= draw::plate::CLOCK_LOW, "{left}");
    assert_eq!(game.music().tempo, TEMPO_BOSS);
    while game
        .field
        .boss_steps_left()
        .is_some_and(|s| s >= draw::plate::CLOCK_LOW)
    {
        game.step(NOTHING);
    }
    assert!(!game.field.boss.unwrap().raging());
    assert_eq!(game.music().tempo, TEMPO_FINAL);
}

#[test]
fn the_boss_tempo_never_falls_within_a_fight() {
    // A lap 3 boss under fire to its fall: the tempo rises once, from
    // the top fight step to the final as it rages, and holds.
    let mut game = in_boss_fight(3, 3);
    let boss = game.field.boss.as_mut().unwrap();
    boss.hp = boss.max_hp / 3 + 30;
    let mut tempo = game.music().tempo;
    assert_eq!(tempo, TEMPO_BOSS_TOP);
    let mut rose = 0;
    while game.field.leg == Leg::Boss {
        if game.steps.is_multiple_of(7)
            && let Some(boss) = game.field.boss.as_mut()
        {
            boss.hp = boss.hp.saturating_sub(1).max(1);
        }
        game.step(NOTHING);
        let now = game.music();
        if now.song != Some(SONG_BOSS) {
            break;
        }
        assert!(now.tempo >= tempo, "fell at step {}", game.steps);
        rose += u32::from(now.tempo > tempo);
        tempo = now.tempo;
    }
    assert_eq!(tempo, TEMPO_FINAL);
    assert_eq!(rose, 1);
}

/// Skyfire's tracks, rendered once for all the tests, the progressive
/// ones to the end (so every cue is heard from the first frame).
fn skyfire_tracks() -> &'static [Track] {
    static TRACKS: std::sync::OnceLock<Vec<Track>> = std::sync::OnceLock::new();
    TRACKS.get_or_init(|| {
        let tracks = crate::music::tracks().into_iter();
        tracks.map(Track::render_now).collect()
    })
}

/// Skyfire's music.
fn skyfire_music() -> Music {
    Music::new(skyfire_tracks().to_vec())
}

/// Asserts that `music` plays `game`'s cued loop at its cued tempo (every
/// tempo the cues send is a variant of its track).
fn assert_cued_tempo(game: &Game, music: &Music, what: &str) {
    let cue = game.music();
    assert_eq!(
        music.tempo(),
        cue.song.map(|_| cue.tempo),
        "{what}: {cue:?}"
    );
}

/// One frame of `game` cued to `music`, with the frame's effects.
fn frame(game: &mut Game, music: &mut Music) {
    let sounds = game.take_sounds();
    game.cue_music(music, &sounds);
}

#[test]
fn the_music_plays_what_the_game_cues() {
    let mut music = skyfire_music();
    // The ready screen: the title.
    let mut ready = game();
    frame(&mut ready, &mut music);
    assert_eq!(music.playing(), Some((SONG_TITLE, 1)));
    assert_cued_tempo(&ready, &music, "title");
    // A fight: the stage, its one stem, at the variant its tempo cues.
    for (stage, heat) in [(1, 0), (5, 0), (5, 3), (1, 0)] {
        let mut game = in_waves(stage, heat);
        frame(&mut game, &mut music);
        assert_eq!(
            music.playing(),
            Some((SONG_STAGE, 1)),
            "stage {stage} heat {heat}"
        );
        assert_cued_tempo(&game, &music, &format!("stage {stage} heat {heat}"));
    }
    // The boss brings its theme; the breathers are quiet.
    let mut game = in_waves(2, 0);
    game.field.leg = Leg::Boss;
    frame(&mut game, &mut music);
    assert_eq!(music.playing(), Some((SONG_BOSS, 1)));
    assert_cued_tempo(&game, &music, "boss");
    for leg in [Leg::Salvage, Leg::Route(0), Leg::Clear(9), Leg::Gate] {
        game.field.leg = leg;
        frame(&mut game, &mut music);
        assert_eq!(music.playing(), None, "{leg:?}");
        game.field.leg = Leg::Boss;
        frame(&mut game, &mut music);
    }
    // The last ship: the game over jingle over silence, then the title.
    let mut game = playing();
    frame(&mut game, &mut music);
    game.field.lives = 1;
    shoot_ship(&mut game);
    frame(&mut game, &mut music);
    assert_eq!(music.jingle_playing(), Some(JINGLE_OVER));
    assert_eq!(music.playing(), None);
    for _ in 1..OVER_JINGLE_STEPS {
        game.step(NOTHING);
        frame(&mut game, &mut music);
        assert_eq!(music.playing(), None);
    }
    game.step(NOTHING);
    frame(&mut game, &mut music);
    assert_eq!(music.playing(), Some((SONG_TITLE, 1)));
}

#[test]
fn the_sound_switch_mutes_the_music_too() {
    let mut music = skyfire_music();
    let mut game = playing();
    frame(&mut game, &mut music);
    assert!(!music.muted);
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    frame(&mut game, &mut music);
    assert!(music.muted);
    // A jingle due while muted is dropped, not kept for later.
    game.jingles.push(JINGLE_BEST);
    frame(&mut game, &mut music);
    assert_eq!(music.jingle_playing(), None);
    key(&mut game, Key::Sound);
    frame(&mut game, &mut music);
    assert!(!music.muted);
    assert_eq!(music.jingle_playing(), None);
}

#[test]
fn the_jingles_of_one_frame_play_in_order() {
    // Each jingle replaces the one before: the last due is the one heard.
    for order in [[JINGLE_CLEAR, JINGLE_BEST], [JINGLE_BEST, JINGLE_CLEAR]] {
        let mut music = skyfire_music();
        let mut game = playing();
        game.jingles.extend(order);
        frame(&mut game, &mut music);
        assert_eq!(music.jingle_playing(), Some(order[1]));
        assert!(game.take_jingles().is_empty());
    }
}

#[test]
fn every_music_name_is_distinct() {
    for (i, a) in MUSIC_NAMES.iter().enumerate() {
        assert!(!MUSIC_NAMES[i + 1..].contains(a), "{a}");
    }
}

/// The colours drawn in the flame's fine rows under a ship at field `y`.
fn flame_colours(y: f32) -> Vec<Rgb> {
    let layout = landscape();
    let mut game = playing();
    game.banners.live = None;
    game.field.ship.y = y;
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (x, y) = draw::fx::fine_at(&canvas, &layout, game.field.ship.pos());
    let mut colours = Vec::new();
    let top = y + crate::sprites::hibit_field::FLAME_AT;
    for py in top..top + 8 {
        for px in x - 16..x + 16 {
            colours.extend(canvas.get_fine(px, py));
        }
    }
    colours
}

#[test]
fn the_flame_turns_gold_above_the_quick_line() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    let line = skyfire_core::QUICK_LINE;
    let low = flame_colours(line + 1.0);
    let high = flame_colours(line);
    // FIRE's red-orange steps below the line, GOLD's above (added as
    // light over the dark sky).
    let red = |&(r, g, _): &Rgb| r >= 200 && g <= 120;
    let gold = |&(r, g, b): &Rgb| r >= 230 && g >= 150 && b <= 110;
    assert!(low.iter().any(red), "{low:?}");
    assert!(!high.iter().any(red), "{high:?}");
    assert!(high.iter().any(gold), "{high:?}");
}

#[test]
fn the_quick_line_ticks_sit_on_the_field_edges() {
    for layout in [landscape(), portrait()] {
        let game = playing();
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let area = layout.field_rect();
        let (_, y) = layout.to_canvas((0.0, skyfire_core::QUICK_LINE));
        for x in [area.x, area.x + area.w - 1] {
            assert_eq!(canvas.get(x, y), Some(sandbox_ui::pixel::palette::GOLD));
        }
        // Not on the title.
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game_on_ready().draw(&mut canvas, &layout);
        assert_ne!(
            canvas.get(area.x, y),
            Some(sandbox_ui::pixel::palette::GOLD)
        );
    }
}

/// The QUICK line's row on `layout`'s canvas after `game` draws: how
/// many field pixels are each of `colors`.
fn quick_row(game: &Game, layout: &Layout, colors: &[Rgb]) -> Vec<usize> {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, layout);
    let area = layout.field_rect();
    let (_, y) = layout.to_canvas((0.0, skyfire_core::QUICK_LINE));
    colors
        .iter()
        .map(|&c| {
            (area.x..area.x + area.w)
                .filter(|&x| canvas.get(x, y) == Some(c))
                .count()
        })
        .collect()
}

// The warming sky.

#[test]
fn the_sky_mood_follows_the_danger() {
    let moods: Vec<usize> = (0..=10).map(palette::mood).collect();
    assert_eq!(moods, [0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3]);
    let mut game = playing();
    game.banners.live = None;
    assert_eq!(game.skies().now, palette::SKIES[0]);
    // The danger jumps to the top: the old sky a third of the fade,
    // both half dithered the next, then the fury sky.
    game.field.stage = skyfire_core::RUN_STAGES + 6;
    old_base(&mut game.field, 2, 6);
    assert_eq!(game.field.difficulty(), skyfire_core::DANGER_MAX);
    game.step(NOTHING);
    let third = backdrop::SKY_FADE / 3;
    let mut seen = Vec::new();
    for _ in 0..backdrop::SKY_FADE {
        let skies = game.skies();
        if seen.last() != Some(&skies) {
            seen.push(skies);
        }
        game.step(NOTHING);
    }
    let calm = palette::SKIES[0];
    let fury = palette::SKIES[3];
    assert_eq!(
        seen,
        [
            backdrop::Skies {
                now: calm,
                blend: None
            },
            backdrop::Skies {
                now: calm,
                blend: Some(fury)
            },
            backdrop::Skies {
                now: fury,
                blend: None
            },
        ]
    );
    assert!(third > 0);
    // The title is always calm.
    assert_eq!(game_on_ready().skies().now, calm);
}

#[test]
fn every_sky_colour_is_master() {
    for sky in palette::SKIES {
        let haze = sky.haze.map(|h| h.0);
        for color in [Some(sky.core), Some(sky.edge), Some(sky.far), haze]
            .into_iter()
            .flatten()
        {
            assert!(is_master(color), "{color:?}");
        }
    }
}

#[test]
fn enemy_bullets_and_pickups_stand_out_on_every_sky() {
    use sandbox_ui::pixel::palette::{BROWN, DUSK, MIDNIGHT, SPACE, luminance};
    // The mid and light colours of every bullet (revenge fire draws as
    // a pellet too) and pickup, and the QUICK line's lit colour.
    let mut fronts = vec![BROWN];
    fronts.extend([palette::PELLET[1], palette::PELLET[2]]);
    // Every pickup's face and lit step (hi-bit).
    for item in [
        Pickup::Gun(skyfire_core::Family::Fan),
        Pickup::Gun(skyfire_core::Family::Ray),
        Pickup::Gun(skyfire_core::Family::Hound),
        Pickup::Shield,
        Pickup::Bomb,
        Pickup::Scrap,
    ] {
        let inks = crate::palette::cast_ramps::pod(item);
        fronts.extend([inks[0][5], inks[0][6]]);
    }
    // A marked enemy's gold and a mine's copper and core (hi-bit: their
    // bodies and lit steps).
    fronts.extend([
        sandbox_ui::pixel::ramp::COPPER[4],
        sandbox_ui::pixel::ramp::EMBER[7],
        sandbox_ui::pixel::ramp::GOLD[4],
        sandbox_ui::pixel::ramp::GOLD[6],
    ]);
    let gap = |front: Rgb, backs: &[Rgb]| {
        backs
            .iter()
            .map(|&b| (luminance(front) - luminance(b)).abs())
            .fold(f32::MAX, f32::min)
    };
    // Today's calm sky: the space and its nebula.
    let calm = [SPACE, MIDNIGHT, DUSK];
    let floor = fronts
        .iter()
        .map(|&f| gap(f, &calm))
        .fold(f32::MAX, f32::min);
    for sky in palette::SKIES {
        let mut backs = vec![SPACE, sky.core, sky.edge];
        backs.extend(sky.haze.map(|h| h.0));
        for &front in &fronts {
            assert!(gap(front, &backs) >= floor, "{front:?} on {sky:?}");
        }
    }
}

#[test]
fn the_quick_line_crosses_the_field() {
    use sandbox_ui::pixel::palette::{BROWN, NIGHT};
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.banners.live = None;
        game.field.leg = Leg::Waves;
        let width = layout.field_rect().w as usize;
        let lit = quick_row(&game, &layout, &[NIGHT, BROWN]);
        assert!(100 * (lit[0] + lit[1]) >= 35 * width, "{lit:?} of {width}");
        // Not on the title, nor at a dock or on the route.
        assert_eq!(
            quick_row(&game_on_ready(), &layout, &[NIGHT, BROWN]),
            [0, 0]
        );
        for leg in [Leg::Route(0), Leg::Dock(100), Leg::Salvage, Leg::Gate] {
            game.field.leg = leg;
            assert_eq!(
                quick_row(&game, &layout, &[NIGHT, BROWN]),
                [0, 0],
                "{leg:?}"
            );
        }
        // In pause too.
        game.field.leg = Leg::Boss;
        key(&mut game, Key::Pause);
        let lit = quick_row(&game, &layout, &[NIGHT, BROWN]);
        assert!(lit[0] + lit[1] > 0);
    }
}

#[test]
fn the_quick_line_lights_above_it() {
    use sandbox_ui::pixel::palette::{BROWN, NIGHT};
    let layout = landscape();
    let mut game = playing();
    game.banners.live = None;
    game.field.ship.y = skyfire_core::QUICK_LINE + 20.0;
    let low = quick_row(&game, &layout, &[NIGHT, BROWN]);
    assert!(low[0] > 50 && low[1] == 0, "{low:?}");
    // On the line counts as above.
    game.field.ship.y = skyfire_core::QUICK_LINE;
    let high = quick_row(&game, &layout, &[NIGHT, BROWN]);
    assert!(high[1] > 50 && high[0] == 0, "{high:?}");
}

#[test]
fn the_gauge_burns_below_the_line() {
    let layout = landscape();
    let area = layout.field_rect();
    let foot = |game: &Game| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        canvas.get(area.x + 2, area.y + area.h - 1)
    };
    let mut game = playing();
    game.banners.live = None;
    game.field.chain.links = 12;
    game.field.chain.gauge = skyfire_core::CHAIN_STEPS;
    // A boss fight with the boss down: the gauge drains.
    game.field.start_boss();
    game.field.boss.as_mut().unwrap().y = skyfire_core::BOSS_Y;
    game.field.ship.y = skyfire_core::QUICK_LINE + 30.0;
    assert!(game.field.gauge_burning());
    let scarlet = Some(sandbox_ui::pixel::palette::SCARLET);
    let green = Some(sandbox_ui::pixel::palette::GREEN);
    game.steps = 0;
    assert_eq!(foot(&game), scarlet);
    game.steps = draw::GAUGE_BURN_STEPS;
    assert_eq!(foot(&game), green);
    // Above the line it never burns.
    game.field.ship.y = skyfire_core::QUICK_LINE;
    assert!(!game.field.gauge_burning());
    game.steps = 0;
    assert_eq!(foot(&game), green);
}

#[test]
fn the_title_legend_turns_its_page() {
    assert_eq!(draw::legend_page(0), 0);
    assert_eq!(draw::legend_page(draw::LEGEND_PAGE_STEPS - 1), 0);
    assert_eq!(draw::legend_page(draw::LEGEND_PAGE_STEPS), 1);
    assert_eq!(draw::legend_page(2 * draw::LEGEND_PAGE_STEPS), 0);
    for layout in [landscape(), portrait()] {
        // (On the first launch's BRIEFING board.)
        let legend = layout.hangar.board;
        let page = |steps: u64| {
            let mut game = game_on_ready();
            game.steps = steps;
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            (legend.y..legend.y + legend.h)
                .flat_map(|y| (legend.x..legend.x + legend.w).map(move |x| (x, y)))
                .map(|(x, y)| canvas.get(x, y))
                .collect::<Vec<_>>()
        };
        // (Steps a multiple of 30 keep the blinking prompt the same.)
        let (one, two) = (page(0), page(draw::LEGEND_PAGE_STEPS));
        assert_ne!(one, two);
        // The chain page shows the fury sky's colours, its swatch.
        let ember = Some(palette::SKIES[3].core);
        assert!(two.contains(&ember) && !one.contains(&ember));
    }
}

#[test]
fn every_legend_line_fits_in_both_layouts() {
    assert!(draw::chain_legend()[1].ends_with(&format!("X{}", skyfire_core::QUICK_MUL)));
    let lines: Vec<String> = draw::chain_legend()
        .into_iter()
        .chain(draw::drops_legend().map(str::to_string))
        .collect();
    // On the first launch's BRIEFING board.
    for layout in [landscape(), portrait()] {
        let area = layout.hangar.board;
        let (x, top) = draw::board_origin(&layout.hangar);
        let x = x + draw::LEGEND_TEXT;
        // Four lines end inside the board.
        assert!(top + 22 + 2 * 18 + 6 + 7 <= area.y + area.h - 4);
        // At scale 2 since round four: 17 characters at most.
        for line in &lines {
            assert!(line.len() <= 17, "{line}");
            assert!(sandbox_ui::pixel::text::drawable(line), "{line}");
            // The gun pods' line starts after its three pods.
            let gun = line == draw::drops_legend()[1];
            let x = x + if gun { 2 * draw::LEGEND_POD_PITCH } else { 0 };
            let right = x + pixelfont::text_size(line, 2).0;
            assert!(right <= area.x + area.w - 2, "{line}: {right}");
        }
    }
}

#[test]
fn the_quick_line_never_covers_a_bullet() {
    let layout = landscape();
    let mut game = playing();
    game.banners.live = None;
    game.field.ship.y = skyfire_core::QUICK_LINE;
    // A bullet centred on the line, on a dash.
    let x = 1.0 + QUICK_DASH as f32 / 2.0;
    game.field.bullets.push(Bullet {
        x,
        y: skyfire_core::QUICK_LINE,
        vx: 0.0,
        vy: 0.0,
        ttl: None,
        revenge: false,
    });
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (cx, cy) = layout.to_canvas((x, skyfire_core::QUICK_LINE));
    let core = canvas.get(cx, cy).unwrap();
    assert_ne!(core, sandbox_ui::pixel::palette::BROWN);
    assert_ne!(core, sandbox_ui::pixel::palette::NIGHT);
}

#[test]
fn lap_two_shows_both_banners() {
    let mut game = won();
    for _ in 0..VICTORY_STEPS + 2 {
        pass(&mut game);
    }
    assert_eq!(game.field.lap(), 2);
    // The lap's title shows as the lap starts; the victory's records
    // wait for it (round eleven, F2).
    for _ in 0..3 * BANNER_STEPS {
        if game.banner() == Some("ZONE 3") {
            break;
        }
        game.field.ship.invulnerable = u32::MAX;
        game.step(NOTHING);
    }
    assert_eq!(game.banner(), Some("ZONE 3"));
    // Each twist at its moment (round eleven, D2 A): revenge fire on
    // the title's second line, the bosses' second form on the first
    // WARNING; neither waits in line.
    assert_eq!(game.second_line("ZONE 3", None), Some("REVENGE FIRE"));
    for news in ["BOSSES MK II", "REVENGE FIRE"] {
        assert!(!game.waiting().contains(&news), "{:?}", game.waiting());
    }
    let banners: Vec<_> = (1..=7).map(lap_banners).collect();
    let none: &[&str] = &[];
    assert_eq!(
        banners,
        [
            none,
            none,
            &["BOSSES MK II", "REVENGE FIRE"],
            none,
            &["ELITE TIDE"],
            none,
            &["SHIELDS SCARCE"]
        ]
    );
    for lap in 2..=8 {
        for text in lap_banners(lap) {
            assert!(sandbox_ui::pixel::text::drawable(text), "{text}");
            assert!(pixelfont::text_size(text, 2).0 <= skyfire_core::WIDTH as i32 - 16);
        }
    }
}

/// The fine pixels of a boss of `kind` met in zone `zone` (its part
/// closed, or `open`), drawn in its first form's inks on a black canvas
/// as wide as its box.
fn boss_pixels(kind: BossKind, zone: u32, open: bool) -> Vec<Option<sandbox_ui::Rgb>> {
    let (w, h) = kind.size();
    let (w, h) = (w as i32, h as i32);
    let mut canvas = Canvas::with_scale(w + 8, h + 8, RENDER_SCALE);
    let area = Rect::new(0, 0, w + 8, h + 8);
    let mut boss = Boss::in_zone(0, kind, zone);
    boss.y = skyfire_core::BOSS_Y;
    let inks = crate::palette::boss_ramps::inks(Theme::Outpost, 1);
    let look = draw::boss::BossLook::of(&boss, inks, open, 0);
    let k = RENDER_SCALE;
    draw::boss::draw(&mut canvas, (4 * k, 4 * k), &look, area);
    (0..(h + 8) * k)
        .flat_map(|y| (0..(w + 8) * k).map(move |x| (x, y)))
        .map(|(x, y)| canvas.get_fine(x, y))
        .collect()
}

#[test]
fn every_second_form_boss_has_a_part_the_first_lacks() {
    use sandbox_ui::pixel::fine::Art;
    let k = RENDER_SCALE;
    for kind in BossKind::ALL {
        let first = boss_pixels(kind, 1, false);
        for open in [false, true] {
            let second = boss_pixels(kind, 3, open);
            let new = first.iter().zip(&second).filter(|(a, b)| a != b).count();
            // At least 40 field px of new hardware.
            let least = 40 * (k * k) as usize;
            assert!(new >= least, "{kind:?} open {open}: {new} fine px");
        }
        // The part fits inside the boss's box (its hit box), both frames.
        let (frames, (x, y)) = draw::mk2_part(kind, 3).unwrap();
        let (w, h) = kind.size();
        for frame in frames {
            let (fw, fh) = frame.size();
            assert!(x >= 0 && y >= 0, "{kind:?}");
            assert!(x + fw <= w as i32 * k, "{kind:?}");
            assert!(y + fh <= h as i32 * k, "{kind:?}");
        }
        assert_eq!(frames[0].size(), frames[1].size());
        assert!(draw::mk2_part(kind, 1).is_none());
    }
}

#[test]
fn the_mk2_part_opens_before_the_third_attack() {
    for kind in BossKind::ALL {
        let mut game = playing();
        game.field.set_zone(3);
        game.field.script.clear();
        game.field.ship.invulnerable = u32::MAX;
        let mut boss = Boss::in_zone(5, kind, 3);
        boss.y = skyfire_core::BOSS_Y;
        boss.hp = u32::MAX;
        game.field.boss = Some(boss);
        let third = kind.attacks(3)[2];
        let mut opened = None;
        for step in 0..3 * skyfire_core::ATTACK_STEPS {
            game.field.ship.invulnerable = u32::MAX;
            // (The carrier's darts would fire too: only the boss here.)
            game.field.enemies.clear();
            let before = game.field.bullets.len();
            game.field.step(NOTHING);
            let boss = game.field.boss.unwrap();
            if opened.is_none() && draw::mk2_open(&boss) {
                assert_eq!(boss.attack, third, "{kind:?} opened early");
                opened = Some(step);
            }
            let fired = game.field.bullets.len() > before;
            if boss.attack == third && fired {
                let since = step - opened.expect("open before it fires");
                // The telegraph leads the first volley by MK2_POSE_STEPS.
                assert!(since + 1 >= draw::MK2_POSE_STEPS, "{kind:?}: {since}");
                break;
            }
            if opened.is_some() {
                assert!(draw::mk2_open(&boss), "{kind:?} closed while winding up");
            }
        }
        assert!(opened.is_some(), "{kind:?} never opened");
    }
}

#[test]
fn a_second_form_boss_wears_its_mk_two_colours() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    use crate::palette::boss_ramps::{FACE, SCORCH};
    use sandbox_ui::pixel::ramp::PLATE;
    for kind in BossKind::ALL {
        let draw = |lap: u32| {
            let layout = landscape();
            let mut game = playing();
            game.banners.live = None;
            game.field.set_zone(2 * lap - 1);
            let mut boss = Boss::in_zone(0, kind, lap);
            boss.y = skyfire_core::BOSS_Y;
            game.field.boss = Some(boss);
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            let rect = boss.rect();
            let k = canvas.scale();
            let (x, y) = layout.to_canvas((rect.x, rect.y));
            let (w, h) = (rect.w as i32, rect.h as i32);
            let mut colours = Vec::new();
            for py in y * k..(y + h) * k {
                for px in x * k..(x + w) * k {
                    colours.extend(canvas.get_fine(px, py));
                }
            }
            colours
        };
        let (first, second) = (draw(1), draw(3));
        // The hull's face: PLATE in its first form, SCORCH in its second.
        assert!(second.contains(&SCORCH[FACE]), "{kind:?}");
        assert!(!second.contains(&PLATE[FACE]), "{kind:?}");
        assert!(first.contains(&PLATE[FACE]), "{kind:?}");
        assert_ne!(first, second, "{kind:?}");
    }
}

// The multiplier where the eyes are.

use sandbox_ui::widgets::{DIM, GOLD};

/// The field's foot in `layout`: the colour at the middle of each place
/// a late lap's free shield pip can go ('L' lit, 'E' empty, '.' other).
fn ration_pips(game: &Game, layout: &Layout) -> String {
    use crate::palette::cast_ramps::{POD_SHIELD, SHIELD_EMPTY};
    use draw::{RATION_PITCH, RATION_X};
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, layout);
    let area = layout.field_rect();
    let k = RENDER_SCALE;
    // Across a pip's middle row (fine): its lit bar's rim, glint side
    // and face, or its spent socket's rim, lip and floor (three colours,
    // so never the sky's one a row).
    let y = (area.y + area.h - 10) * k + 6;
    let (lit, spent) = (POD_SHIELD[0], SHIELD_EMPTY[0]);
    (0..skyfire_core::SHIELD_SUPPLY as i32)
        .map(|i| {
            let x = (area.x + RATION_X + i * RATION_PITCH) * k;
            let row: Vec<_> = (0..3).filter_map(|dx| canvas.get_fine(x + dx, y)).collect();
            if row == [lit[2], lit[6], lit[5]] {
                'L'
            } else if row == [spent[3], spent[2], spent[0]] {
                'E'
            } else {
                '.'
            }
        })
        .collect()
}

#[test]
fn a_late_lap_shows_its_free_shields_at_the_fields_foot() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    use draw::{ICON_PITCH, RATION_PITCH, STRIP_ITEMS};
    use skyfire_core::{SHIELD_ZONE, shield_supply};
    assert_eq!(skyfire_core::SHIELD_SUPPLY, 2, "the strings below");
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.field.set_zone(SHIELD_ZONE - 1);
        assert_ne!(ration_pips(&game, &layout).find(['L', 'E']), Some(0));
        game.field.set_zone(SHIELD_ZONE);
        assert_eq!(ration_pips(&game, &layout), "LL");
        game.field.free_shields = 1;
        assert_eq!(ration_pips(&game, &layout), "LE");
        game.field.free_shields = 2;
        assert_eq!(ration_pips(&game, &layout), "EE");
        game.field.set_zone(SHIELD_ZONE + 2);
        game.field.free_shields = 0;
        assert_eq!(ration_pips(&game, &layout), "L.", "the floor's one");
    }
    // Upright, scrap moves over for the pips and the item strip still
    // ends before SOUND OFF.
    let layout = portrait();
    let area = layout.field_rect();
    let supply = shield_supply(SHIELD_ZONE).unwrap() as i32;
    let strip_end =
        area.x + 92 + supply * RATION_PITCH + (STRIP_ITEMS as i32 - 1) * (ICON_PITCH - 3) + 12;
    assert!(strip_end <= area.x + area.w - 58, "{strip_end}");
}

#[test]
fn the_hud_shows_x5_in_the_top_tiers_colour() {
    // At the top tier the multiplier reads X5, flashing white and
    // scarlet (red text is under 4.5:1 on black): on a scarlet beat, the
    // box's scarlet pixels are exactly the X5 glyphs.
    let red = sandbox_ui::pixel::palette::SCARLET;
    let reds = |canvas: &Canvas, rect: Rect| {
        let mut n = 0;
        for y in rect.y..rect.y + rect.h {
            for x in rect.x..rect.x + rect.w {
                n += usize::from(canvas.get(x, y) == Some(red));
            }
        }
        n
    };
    let mut glyphs = Canvas::new(40, 20);
    sandbox_ui::widgets::label(&mut glyphs, "X5", (1, 1), red, 2);
    let want = reds(&glyphs, Rect::new(0, 0, 40, 20));
    for layout in [landscape(), portrait()] {
        let rect = layout
            .stat_boxes
            .iter()
            .find(|(name, _)| *name == "CHAIN")
            .unwrap()
            .1;
        let mut game = playing();
        game.field.chain.links = skyfire_core::CHAIN_TIERS[2];
        game.field.chain.gauge = skyfire_core::CHAIN_STEPS;
        game.steps = TOP_TIER_FLASH;
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        assert_eq!(reds(&canvas, rect), want, "{:?}", layout.size);
    }
    assert_eq!(draw::tier_color(5, TOP_TIER_FLASH), red);
}

#[test]
fn the_chain_box_holds_a_flashing_x5_and_a_long_chain() {
    for layout in [landscape(), portrait()] {
        let rect = layout
            .stat_boxes
            .iter()
            .find(|(name, _)| *name == "CHAIN")
            .unwrap()
            .1;
        // A box's title is cut into its top edge, 3 px above it.
        let reach = Rect::new(rect.x, rect.y - 3, rect.w, rect.h + 3);
        for (links, steps) in [(9_999, 0), (9_999, TOP_TIER_FLASH), (45, 3), (0, 0)] {
            let mut game = playing();
            game.field.chain.links = links;
            game.field.chain.gauge = skyfire_core::CHAIN_STEPS;
            game.steps = steps;
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            let mut bare = Canvas::new(layout.size.0, layout.size.1);
            game.field.chain.links = 0;
            game.draw(&mut bare, &layout);
            let field = layout.field_rect();
            for y in 0..layout.size.1 {
                for x in 0..layout.size.0 {
                    if !contains(reach, (x, y)) && !contains(field, (x, y)) {
                        assert_eq!(canvas.get(x, y), bare.get(x, y), "({x}, {y}) {links}");
                    }
                }
            }
        }
    }
    // Upright, the multiplier is at scale 2 and the strip holds it.
    let layout = portrait();
    let strip = layout
        .stat_boxes
        .iter()
        .find(|(n, _)| *n == "CHAIN")
        .unwrap()
        .1;
    assert!(pixelfont::text_size("X5", 2).1 < strip.h);
    // The tier colours.
    let colours: Vec<Rgb> = (1..=3).map(|m| draw::tier_color(m, 0)).collect();
    assert_eq!(colours, [DIM, sandbox_ui::pixel::palette::GREEN, GOLD]);
    assert_ne!(draw::tier_color(5, 0), draw::tier_color(5, TOP_TIER_FLASH));
}

#[test]
fn the_tier_callout_shows_on_a_tier_change_and_fades() {
    let mut game = playing();
    game.banners.live = None;
    game.field.chain.links = 7;
    game.field.chain.gauge = skyfire_core::CHAIN_STEPS;
    game.field.ship.y = 250.0;
    game.field.spawn(Wave::Vee { x: 120.0, arm: 0 }, None);
    let dart = game.field.enemies[0];
    game.field.shots.push(skyfire_core::Shot::fired(
        &skyfire_core::Stats::default(),
        (dart.x, dart.y + 4.0),
        0.0,
    ));
    game.step(NOTHING);
    let callout = game.callout.expect("a callout");
    assert_eq!((callout.mul, callout.up), (2, true));
    // Drawn over the ship while it lasts, then gone.
    let layout = landscape();
    let gold_above = |game: &Game| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let (x, y) = layout.to_canvas(game.field.ship.pos());
        (y - 40..y - 8).any(|py| (x - 12..x + 12).any(|px| canvas.get(px, py) == Some(GOLD)))
    };
    assert!(gold_above(&game));
    for _ in 0..CALLOUT_STEPS {
        game.step(NOTHING);
    }
    assert!(!gold_above(&game));
    // A drop calls out the lower tier.
    game.field.chain.links = 25;
    game.field.chain.gauge = 1;
    game.field.leg = Leg::Boss;
    game.field.start_boss();
    game.field.boss.as_mut().unwrap().y = skyfire_core::BOSS_Y;
    game.field.ship.invulnerable = u32::MAX;
    game.step(NOTHING);
    let callout = game.callout.unwrap();
    assert_eq!((callout.mul, callout.up), (2, false));
}

#[test]
fn the_field_gauge_draws_only_inside_the_field() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.banners.live = None;
        let mut bare = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut bare, &layout);
        game.field.chain.links = 25;
        game.field.chain.gauge = skyfire_core::CHAIN_STEPS;
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let area = layout.field_rect();
        let chain = layout
            .stat_boxes
            .iter()
            .find(|(n, _)| *n == "CHAIN")
            .unwrap()
            .1;
        let reach = Rect::new(chain.x, chain.y - 3, chain.w, chain.h + 3);
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                if !contains(area, (x, y)) && !contains(reach, (x, y)) {
                    assert_eq!(canvas.get(x, y), bare.get(x, y), "({x}, {y})");
                }
            }
        }
        // A full gauge spans the field's bottom rows, in the tier colour.
        let bottom = area.y + area.h - 1;
        for x in [area.x, area.x + area.w / 2, area.x + area.w - 1] {
            assert_eq!(canvas.get(x, bottom), Some(GOLD), "x {x}");
        }
        // Half a gauge, half the width.
        game.field.chain.gauge = skyfire_core::CHAIN_STEPS / 2;
        let mut half = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut half, &layout);
        assert_eq!(half.get(area.x + area.w / 4, bottom), Some(GOLD));
        assert_ne!(half.get(area.x + area.w * 3 / 4, bottom), Some(GOLD));
    }
}

// The game over screen.

/// A game over at sector `stage` with `score`, the best `best` before
/// the run.
fn over_with(stage: u32, score: u64, best: u64) -> Game {
    let mut game = veteran(Game::new(false, 1, best));
    key(&mut game, Key::Start);
    game.field.leg = Leg::Boss;
    game.field.stage = stage;
    game.field.score = score;
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    game
}

fn lines_of(game: &Game) -> Vec<String> {
    game.summary_lines().into_iter().map(|l| l.0).collect()
}

#[test]
fn the_summary_shows_the_gap_to_the_best_or_the_margin_of_a_new_best() {
    let short = over_with(3, 412_300, 498_650);
    assert!(lines_of(&short).contains(&"MISSED BY 86350".to_string()));
    let beaten = over_with(3, 510_950, 498_650);
    assert!(beaten.new_best);
    assert!(lines_of(&beaten).contains(&"BEATEN BY 12300".to_string()));
    // No best yet: no gap line at all.
    let first = over_with(3, 1_000, 0);
    let lines = lines_of(&first);
    let gap = |l: &String| l.contains("BEAT") || l.contains("MISSED");
    assert!(!lines.iter().any(gap), "{lines:?}");
}

#[test]
fn the_gap_line_says_missed_by() {
    // A twin of BEATEN BY, in gold, under the best: how close the run
    // came, never a second record to read (round five, R13).
    let game = over_with(3, 412_300, 498_650);
    let page = game.summary_page(0);
    let best = page.iter().position(|l| l.0 == "BEST 498650").unwrap();
    assert_eq!(page[best + 1], ("MISSED BY 86350".to_string(), GOLD));
    assert!(page.iter().all(|l| !l.0.contains("TO BEAT")), "{page:?}");
    // A gap too long for the box goes in thousands.
    let far = over_with(3, 123_456_789, 987_654_321);
    let lines = lines_of(&far);
    assert!(
        lines.contains(&"MISSED BY 864197K".to_string()),
        "{lines:?}"
    );
}

#[test]
fn the_summary_lists_every_medal_the_run_earned() {
    let mut game = playing();
    game.field.lives = 1;
    game.run_medals = 0b0000_0011;
    shoot_ship(&mut game);
    let lines = lines_of(&game);
    for name in ["MEDAL CHAIN 25", "+1 MORE MEDAL"] {
        assert!(lines.contains(&name.to_string()), "{lines:?}");
    }
    // One by name (a page holds seven lines), then how many more.
    game.run_medals = 0b0011_1101;
    let lines = lines_of(&game);
    let medals: Vec<&String> = lines.iter().filter(|l| l.starts_with("MEDAL ")).collect();
    assert_eq!(medals, ["MEDAL CHAIN 25"]);
    assert!(lines.contains(&"+4 MORE MEDALS".to_string()), "{lines:?}");
}

#[test]
fn the_nearest_medal_is_the_closest_not_the_first() {
    // A chain of 55 and no clear: CHAIN 60, not CLEAN LEG (first in
    // the list) nor VICTORY (one sector of eight).
    let facts = RunFacts {
        best_chain: 55,
        run_sector: 1,
        lap: 1,
        ..RunFacts::default()
    };
    let have = 1; // CHAIN 25
    let (medal, number) = medals::nearest(&facts, have).unwrap();
    assert_eq!((medal.name, number), ("CHAIN 60", Some((55, 60))));
    // On the screen.
    let mut game = playing();
    game.progress.medals = have;
    game.field.chain.best = 55;
    game.field.lives = 1;
    shoot_ship(&mut game);
    let lines = lines_of(&game);
    assert!(lines.contains(&"A CHAIN OF 60".to_string()), "{lines:?}");
    assert!(lines.contains(&"YOU: 55 OF 60".to_string()), "{lines:?}");
    // A fast boss nearly made: its seconds against fifteen.
    let facts = RunFacts {
        fastest_boss: Some(16 * 60),
        run_sector: 2,
        lap: 1,
        ..RunFacts::default()
    };
    let have = !(1 << 3);
    let (medal, number) = medals::nearest(&facts, have).unwrap();
    assert_eq!((medal.name, number), ("FAST BOSS", Some((16, 15))));
    // Ties go in list order; everything earned leaves none.
    assert_eq!(
        medals::nearest(&RunFacts::default(), 0).unwrap().0.name,
        "NEST RAIDER"
    );
    assert!(medals::nearest(&facts, u32::MAX).is_none());
}

#[test]
fn a_tap_on_the_heat_chip_picks_and_a_tap_elsewhere_flies() {
    for layout in [landscape(), portrait()] {
        let mut game = over_with(3, 1_000, 500);
        game.progress.heat = 2;
        // Not before taps fly again.
        assert!(!game.heat_offered());
        for _ in 0..RESTART_STEPS {
            game.step(NOTHING);
        }
        assert!(game.heat_offered());
        let chip = game.heat_chip_at(&layout);
        let summary = game.summary_rect(layout.field_rect());
        assert!(
            contains(summary, (chip.x, chip.y)),
            "the chip sits in the box"
        );
        press(&mut game, &layout, FINGER, center(chip));
        assert_eq!((game.phase, game.heat), (Phase::Over, 1));
        // The run's numbers stay up.
        assert_eq!(game.field.score, 1_000);
        game.handle(Event::Release { id: FINGER }, &layout);
        key(&mut game, Key::Right);
        assert_eq!(game.heat, 2);
        key(&mut game, Key::Left);
        assert_eq!(game.heat, 1);
        // A tap elsewhere flies again, at the heat picked.
        let elsewhere = layout.to_canvas((120.0, 20.0));
        press(&mut game, &layout, FINGER, elsewhere);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.field.heat, 1);
        assert_eq!(game.progress.pick, 1);
    }
    // The run's best stays its heat's; the picked heat's comes in.
    let mut game = over_with(3, 9_000, 500);
    game.progress.heat = 1;
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Right);
    assert!(
        game.saves()
            .contains(&(STORAGE_KEY.to_string(), "9000".to_string()))
    );
    key(&mut game, Key::Fire);
    assert_eq!((game.field.heat, game.best), (1, 0));
    key(&mut game, Key::Left);
    game.field.lives = 1;
    game.field.leg = Leg::Boss;
    // (The help an early end brings back, round sixteen.)
    game.field.ship.shield = false;
    shoot_ship(&mut game);
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Left);
    key(&mut game, Key::Fire);
    assert_eq!((game.field.heat, game.best), (0, 9_000));
}

#[test]
fn the_summary_fits_the_field_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut game = over_with(8, 123_456_789, 987_654_321);
        game.field.heat = 3;
        game.field.set_zone(23);
        game.field.chain.best = 9_999;
        game.progress.heat = 3;
        game.heat = 3;
        game.run_medals = 0b1111_1111;
        game.heat_before = 1;
        for _ in 0..RESTART_STEPS {
            game.step(NOTHING);
        }
        let area = layout.field_rect();
        let rect = game.summary_rect(area);
        assert!(
            rect.y >= area.y && rect.y + rect.h <= area.y + area.h,
            "{rect:?}"
        );
        let chip = game.summary_chip(area);
        for page in 0..2 {
            let lines = game.summary_page(page);
            let big = if page == 0 {
                game.summary_big().len()
            } else {
                0
            };
            for (text, scale) in lines
                .iter()
                .map(|l| (l.0.as_str(), 2))
                .chain(game.summary_big().iter().map(|l| (l.0.as_str(), 3)))
            {
                assert!(sandbox_ui::pixel::text::drawable(text), "{text}");
                let width = pixelfont::text_size(text, scale).0;
                assert!(width <= rect.w - 8, "{text}: {width} in {}", rect.w);
            }
            // The last line ends above the heat chip.
            let last = rect.y + 20 + 28 * big as i32 + 20 * (lines.len() as i32 - 1) + 7;
            assert!(last < chip.y, "page {page}: {last} {chip:?}");
        }
        assert!(contains(rect, (chip.x, chip.y)) && contains(rect, (chip.x + chip.w + 24, chip.y)));
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
    }
}

#[test]
fn n_steps_the_music_level() {
    let mut game = playing();
    assert_eq!(game.music_level, MUSIC_LEVELS - 1, "full by default");
    let mut heard = Vec::new();
    for _ in 0..4 {
        key(&mut game, Key::Music);
        heard.push(game.music_level);
    }
    // Down a step each press, OFF back to full; play goes on.
    assert_eq!(heard, [2, 1, 0, 3]);
    assert_eq!(game.phase, Phase::Playing);
    // A short note on the foot status line says the level.
    key(&mut game, Key::Music);
    assert_eq!(game.music_note().as_deref(), Some("MUSIC 2"));
    for _ in 0..MUSIC_NOTE_STEPS {
        game.step(NOTHING);
    }
    assert_eq!(game.music_note(), None);
    // OFF stays on the line while it is off.
    game.music_level = 0;
    assert_eq!(game.music_note().as_deref(), Some("MUSIC OFF"));
    // The key works on every screen.
    let mut ready = game_on_ready();
    key(&mut ready, Key::Music);
    assert_eq!((ready.phase, ready.music_level), (Phase::Ready, 2));
}

#[test]
fn the_music_chip_steps_on_a_tap() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        key(&mut game, Key::Pause);
        let chip = Game::music_chip(layout.field_rect());
        // A touch target big enough for a thumb, inside the field.
        assert!(chip.w >= 120 && chip.h >= 40, "{chip:?}");
        assert!(inside_rect(layout.field_rect(), chip), "{chip:?}");
        let pause = Game::pause_rect(layout.field_rect());
        assert!(inside_rect(pause, chip), "{chip:?} in {pause:?}");
        press(&mut game, &layout, FINGER, center(chip));
        assert_eq!(game.music_level, 2);
        // It does not resume the game.
        assert_eq!(game.phase, Phase::Paused);
        game.handle(Event::Release { id: FINGER }, &layout);
        // A tap elsewhere still goes on.
        press(&mut game, &layout, FINGER, layout.to_canvas((120.0, 20.0)));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.music_level, 2);
        // In play the chip's place is the field: the tap flies the ship.
        game.handle(Event::Release { id: FINGER }, &layout);
        press(&mut game, &layout, FINGER, center(chip));
        assert_eq!(game.music_level, 2);
    }
}

#[test]
fn music_off_holds_and_sound_off_silences_both() {
    let mut music = skyfire_music();
    let mut game = in_waves(1, 0);
    frame(&mut game, &mut music);
    assert!(!music.muted);
    assert_eq!(music.volume, 1.0);
    // Each level a step quieter (6 dB), OFF mutes (holding the loop).
    for (level, volume) in [(2, 0.5), (1, 0.25)] {
        game.music_level = level;
        frame(&mut game, &mut music);
        assert!(!music.muted);
        assert_eq!(music.volume, volume, "level {level}");
    }
    game.music_level = 0;
    frame(&mut game, &mut music);
    assert!(music.muted);
    assert!(music.playing().is_some(), "the loop is held, not dropped");
    // Sound off silences the music at any level, and the effects too.
    game.music_level = 3;
    key(&mut game, Key::Sound);
    frame(&mut game, &mut music);
    assert!(music.muted && !game.sound_on);
    key(&mut game, Key::Sound);
    frame(&mut game, &mut music);
    assert!(!music.muted);
}

#[test]
fn the_music_level_is_saved() {
    let mut game = playing();
    key(&mut game, Key::Music);
    // A change is kept at once.
    assert_eq!(key(&mut game, Key::Music), Outcome::Save);
    let saves = game.saves();
    assert!(
        saves.contains(&(MUSIC_KEY.to_string(), "1".to_string())),
        "{saves:?}"
    );
    let mut back = veteran(Game::new(false, 1, 0));
    back.load(|key| saves.iter().find(|(k, _)| k == key).map(|(_, t)| t.clone()));
    assert_eq!(back.music_level, 1);
    // Nothing saved, or nonsense: full.
    let mut fresh = veteran(Game::new(false, 1, 0));
    fresh.load(|key| (key == MUSIC_KEY).then(|| "9".to_string()));
    assert_eq!(fresh.music_level, 3);
    fresh.load(|_| None);
    assert_eq!(fresh.music_level, 3);
}

#[test]
fn a_dart_over_a_hull_is_keylined() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // A dart over the outpost's plates, in both layouts: every field
    // pixel 1 px outside its art (up, down, left, right), and not inside
    // another sprite, is the keyline.
    for layout in [landscape(), portrait()] {
        let mut game = over_hull(1);
        game.field.bullets.clear();
        game.field.drops.clear();
        game.field.enemies.retain(|e| e.kind == Kind::Dart);
        game.field.enemies.truncate(1);
        let dart = game.field.enemies[0];
        game.field.ship.y = 300.0;
        game.field.ship.x = 20.0;
        game.callout = None;
        game.field.pops.clear();
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        // Hi-bit: the art and its keyline are in fine pixels.
        let k = RENDER_SCALE;
        let rect = dart.rect();
        let at = layout.to_canvas((rect.x, rect.y));
        let at = (at.0 * k, at.1 * k);
        let rows =
            &crate::sprites::hibit_cast::DART[((game.steps + dart.x as u64) / 8 % 2) as usize];
        let art = |x: i32, y: i32| {
            let (c, r) = (x - at.0, y - at.1);
            r >= 0
                && c >= 0
                && rows
                    .get(r as usize)
                    .is_some_and(|row| row.as_bytes().get(c as usize).is_some_and(|&b| b != b'.'))
        };
        let area = layout.field_rect();
        let area = Rect::new(area.x * k, area.y * k, area.w * k, area.h * k);
        let mut keyed = 0;
        for y in at.1 - 1..=at.1 + k * rect.h as i32 {
            for x in at.0 - 1..=at.0 + k * rect.w as i32 {
                let near = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .any(|&(dx, dy)| art(x + dx, y + dy));
                if art(x, y) || !near || !contains(area, (x, y)) {
                    continue;
                }
                assert_eq!(
                    canvas.get_fine(x, y),
                    Some(palette::KEYLINE),
                    "({x}, {y}) {:?}",
                    layout.size
                );
                keyed += 1;
            }
        }
        assert!(keyed > 20, "{keyed}");
    }
}

/// A game in a salvage after a boss, its pods at rest.
fn salvaging() -> Game {
    let mut game = cleared();
    for _ in 0..2_000 {
        if game.field.salvage_left().is_some() {
            break;
        }
        game.step(NOTHING);
    }
    assert!(game.field.salvage_left().is_some(), "{:?}", game.field.leg);
    game.take_sounds();
    game
}

#[test]
fn a_salvage_shows_the_leave_beacon() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    for layout in [landscape(), portrait()] {
        let game = salvaging();
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        assert!(
            log.said.iter().any(|l| l.text == "LEAVE"),
            "{:?}",
            layout.size
        );
        // Where the beacon blinks: its hi-bit pad and lamps.
        let (x, y) = layout.to_canvas(skyfire_core::EXIT);
        let k = RENDER_SCALE;
        let near: Vec<Rgb> = ((x - 8) * k..(x + 8) * k)
            .flat_map(|cx| ((y - 8) * k..(y + 8) * k).map(move |cy| (cx, cy)))
            .filter_map(|(cx, cy)| canvas.get_fine(cx, cy))
            .collect();
        let [pad, lamps, _] = crate::palette::scene_ramps::EXIT_BEACON;
        assert!(near.contains(&pad[6]) && near.contains(&lamps[5]));
    }
}

#[test]
fn a_salvage_counts_down_its_last_three_seconds() {
    let mut game = salvaging();
    let mut blips = Vec::new();
    let mut shown = Vec::new();
    while let Some(left) = game.field.salvage_left() {
        if left == 150 || left == 300 {
            shown.extend(game.pod_hint());
        }
        game.step(NOTHING);
        if game.take_sounds().contains(&"countdown") {
            blips.push(game.field.salvage_left().unwrap_or(0));
        }
    }
    // A blip at 3, 2 and 1 seconds left, and the time on the hint.
    assert_eq!(blips, [180, 120, 60]);
    assert_eq!(shown, ["TAKE ONE", "TAKE ONE 3"]);
    // Then the run goes on with no item.
    assert!(!matches!(game.field.leg, Leg::Salvage));
}

#[test]
fn a_dock_counts_down_too() {
    let mut game = docked(Node::Repair);
    let mut blips = 0;
    while matches!(game.field.leg, Leg::Dock(_)) {
        game.step(NOTHING);
        blips += game
            .take_sounds()
            .iter()
            .filter(|&&s| s == "countdown")
            .count();
    }
    assert_eq!(blips, 3);
}

// CADET (round four, finding 4).

#[test]
fn the_mode_chip_cycles_cadet_normal_and_open_heats() {
    use skyfire_core::Pace;
    // CADET is offered from the first run, below NORMAL.
    let mut game = game_on_ready();
    assert!(game.heat_offered());
    assert_eq!(game.mode_label(), "< NORMAL >");
    key(&mut game, Key::Left);
    assert_eq!(
        (game.cadet, game.mode_label().as_str()),
        (true, "< CADET >")
    );
    assert_eq!(game.field.pace(), Pace::Cadet, "the waiting field is CADET");
    key(&mut game, Key::Right);
    assert_eq!((game.cadet, game.heat), (false, 0));
    // With heats open: NORMAL, HEAT 1, HEAT 2, then round to CADET.
    let mut game = game_on_ready();
    game.progress.heat = 2;
    let mut seen = Vec::new();
    for _ in 0..4 {
        key(&mut game, Key::Right);
        seen.push(game.mode_label());
    }
    assert_eq!(
        seen,
        ["< HEAT 1 >", "< HEAT 2 >", "< CADET >", "< NORMAL >"]
    );
    // A tap on the chip steps like right, in both layouts.
    for layout in [landscape(), portrait()] {
        let mut game = game_on_ready();
        let chip = center(game.heat_chip_at(&layout));
        press(&mut game, &layout, FINGER, chip);
        game.handle(Event::Release { id: FINGER }, &layout);
        assert!(game.cadet, "{:?}", layout.size);
        assert_eq!(game.phase, Phase::Ready);
    }
}

#[test]
fn one_tap_still_starts() {
    for layout in [landscape(), portrait()] {
        let mut game = game_on_ready();
        press(&mut game, &layout, FINGER, layout.to_canvas((120.0, 280.0)));
        assert_eq!(game.phase, Phase::Playing, "{:?}", layout.size);
        assert_eq!(game.field.pace(), skyfire_core::Pace::Full);
    }
}

#[test]
fn cadet_has_its_own_best() {
    let mut game = veteran(Game::new(false, 1, 0));
    game.load(|key| (key == STORAGE_KEY).then(|| "5000".to_string()));
    key(&mut game, Key::Left);
    assert!(game.cadet);
    assert_eq!(game.best, 0, "CADET's own best");
    key(&mut game, Key::Start);
    assert_eq!(game.field.pace(), skyfire_core::Pace::Cadet);
    game.field.leg = Leg::Boss;
    game.field.score = 7_000;
    game.field.lives = 1;
    shoot_ship(&mut game);
    let saves = game.saves();
    assert!(
        saves.contains(&(CADET_BEST_KEY.to_string(), "7000".to_string())),
        "{saves:?}"
    );
    assert!(saves.iter().all(|(k, _)| k != STORAGE_KEY), "{saves:?}");
    // The game over box says it was CADET.
    let lines: Vec<String> = game.summary_page(0).into_iter().map(|l| l.0).collect();
    assert!(lines.contains(&"CADET BEST 7000".to_string()) || game.new_best);
    // Loaded back: each mode keeps its own best, and CADET stays picked.
    let mut back = veteran(Game::new(false, 1, 0));
    let mut all = saves.clone();
    all.push((STORAGE_KEY.to_string(), "5000".to_string()));
    back.load(|key| all.iter().find(|(k, _)| k == key).map(|(_, t)| t.clone()));
    assert!(back.cadet);
    assert_eq!(back.best, 7_000);
    key(&mut back, Key::Right);
    assert_eq!(back.best, 5_000);
}

#[test]
fn cadet_earns_no_medal_and_opens_no_heat() {
    let mut game = game_on_ready();
    key(&mut game, Key::Left);
    key(&mut game, Key::Start);
    game.take_sounds();
    game.banners.live = None;
    game.field.leg = Leg::Boss;
    game.field.chain.best = 30;
    game.step(NOTHING);
    assert_eq!(game.run_medals, 0);
    assert!(!game.take_sounds().contains(&"medal"));
    // A CADET win opens no heat.
    game.field.stage = RUN_STAGES;
    game.field.node = Node::Boss;
    game.field.leg = Leg::Dock(1);
    for _ in 0..VICTORY_STEPS as usize + 10 {
        pass(&mut game);
    }
    assert_eq!(game.progress.heat, 0);
    assert!(game.waiting().into_iter().all(|b| !b.starts_with("HEAT")));
}

/// A CADET run whose final has just fallen, stepped to its end.
fn cadet_cleared() -> Game {
    let mut game = game_on_ready();
    key(&mut game, Key::Left);
    key(&mut game, Key::Start);
    assert_eq!(game.field.pace(), skyfire_core::Pace::Cadet);
    game.field.stage = RUN_STAGES;
    game.field.node = Node::Boss;
    game.field.leg = Leg::Dock(1);
    for _ in 0..VICTORY_STEPS as usize + 10 {
        if game.phase == Phase::Over {
            break;
        }
        game.step(NOTHING);
    }
    assert_eq!(game.phase, Phase::Over);
    assert!(game.field.cadet_clear());
    game
}

#[test]
fn a_cadet_clear_says_so_and_offers_normal() {
    // Round five, finding 1: the clear ends the run as a win, and the
    // chip has already turned to NORMAL; its left half takes it back.
    let mut game = cadet_cleared();
    assert!(game.field.lives > 0, "won with ships left");
    let green = sandbox_ui::widgets::GREEN;
    assert_eq!(game.summary_big()[0], ("CADET CLEAR!".to_string(), green));
    let box_w = game.summary_rect(landscape().field_rect()).w;
    assert!(pixelfont::text_size("CADET CLEAR!", 3).0 <= box_w - 8);
    assert_eq!(game.summary_tip(), "NOW TRY NORMAL");
    let jingles = game.take_jingles();
    assert!(
        !jingles.contains(&JINGLE_OVER),
        "no sad jingle: {jingles:?}"
    );
    assert_eq!(
        (game.cadet, game.mode_label().as_str()),
        (false, "< NORMAL >")
    );
    // No medal and nothing opened.
    assert_eq!((game.run_medals, game.progress.heat), (0, 0));
    let open = || {
        let mut game = cadet_cleared();
        for _ in 0..RESTART_STEPS {
            game.step(NOTHING);
        }
        game
    };
    for layout in [landscape(), portrait()] {
        // A tap anywhere else flies NORMAL.
        let mut normal = open();
        press(
            &mut normal,
            &layout,
            FINGER,
            layout.to_canvas((120.0, 20.0)),
        );
        assert_eq!(normal.phase, Phase::Playing);
        assert_eq!(normal.field.pace(), skyfire_core::Pace::Full);
        // The chip's left half: CADET again.
        let mut again = open();
        let chip = again.heat_chip_at(&layout);
        let (x, y) = (chip.x + 4, chip.y + chip.h / 2);
        press(&mut again, &layout, FINGER, (x, y));
        assert_eq!(again.mode_label(), "< CADET >");
    }
    // A plain CADET loss says GAME OVER and keeps CADET picked.
    let mut lost = game_on_ready();
    key(&mut lost, Key::Left);
    key(&mut lost, Key::Start);
    lost.field.leg = Leg::Boss;
    lost.field.lives = 1;
    shoot_ship(&mut lost);
    assert!(!lost.field.cadet_clear());
    assert_eq!(lost.summary_big()[0].0, "GAME OVER");
    assert!(lost.cadet);
}

#[test]
fn the_cadet_line_shows_with_the_chip() {
    // While the chip shows CADET the tagline says what CADET does.
    assert!(CADET_LINE.len() <= 17, "{CADET_LINE}");
    assert!(sandbox_ui::pixel::text::drawable(CADET_LINE));
    for layout in [landscape(), portrait()] {
        let says = |game: &Game, text: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let log = draw::log::record(|| game.draw(&mut canvas, &layout));
            log.said.iter().any(|l| l.text == text)
        };
        let mut game = game_on_ready();
        assert!(says(&game, "DEEP SPACE STRIKE"));
        assert!(!says(&game, CADET_LINE));
        key(&mut game, Key::Left);
        assert!(says(&game, CADET_LINE));
        assert!(!says(&game, "DEEP SPACE STRIKE"));
        key(&mut game, Key::Right);
        assert!(says(&game, "DEEP SPACE STRIKE"));
    }
}

#[test]
fn two_short_runs_suggest_cadet() {
    let mut game = game_on_ready();
    for run in 0..2 {
        key(&mut game, Key::Start);
        game.field.leg = Leg::Boss;
        game.field.lives = 1;
        game.field.bombs = 0;
        // (The help an early end brings back, round sixteen.)
        game.field.ship.shield = false;
        shoot_ship(&mut game);
        let tip = game.summary_tip();
        assert_eq!(tip == "TRY CADET", run == 1, "run {run}: {tip}");
        for _ in 0..RESTART_STEPS {
            game.step(NOTHING);
        }
    }
    // Never to a CADET pilot.
    key(&mut game, Key::Left);
    key(&mut game, Key::Start);
    game.field.leg = Leg::Boss;
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_ne!(game.summary_tip(), "TRY CADET");
}

#[test]
fn the_mode_chips_are_thumb_targets() {
    // At least 44 CSS px tall upright on a 390 x 844 phone (T21).
    let layout = portrait();
    let css = (390.0 / layout.size.0 as f32).min(844.0 / layout.size.1 as f32);
    let mut over = over_with(3, 1_000, 500);
    for _ in 0..RESTART_STEPS {
        over.step(NOTHING);
    }
    for chip in [
        heat_chip(&layout),
        over.summary_chip(layout.field_rect()),
        Game::music_chip(layout.field_rect()),
    ] {
        assert!(chip.h as f32 * css >= 44.0, "{chip:?}");
        assert!(chip.w as f32 * css >= 44.0, "{chip:?}");
    }
}

// The mode chip's halves and slop (round five, finding 3).

/// A game whose mode chip is up, `over` on the game over screen once it
/// takes taps (else the ready screen), with heats 1 and 2 open and
/// NORMAL picked.
fn chip_up(over: bool) -> Game {
    let mut game = if over {
        let mut game = over_with(3, 1_000, 500);
        for _ in 0..RESTART_STEPS {
            game.step(NOTHING);
        }
        game
    } else {
        game_on_ready()
    };
    game.progress.heat = 2;
    assert!(game.heat_offered());
    assert_eq!(game.mode_label(), "< NORMAL >");
    game
}

/// Tap at `pos` and lift: the mode picked after, and whether the screen
/// stayed (no run started).
fn tap_chip(game: &mut Game, layout: &Layout, pos: (i32, i32)) -> (String, bool) {
    let phase = game.phase;
    press(game, layout, FINGER, pos);
    game.handle(Event::Release { id: FINGER }, layout);
    (game.mode_label(), game.phase == phase)
}

#[test]
fn the_mode_chip_steps_back_on_its_left_half() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let mut game = chip_up(over);
            let chip = game.heat_chip_at(&layout);
            let (_, y) = center(chip);
            for x in [chip.x, chip.x + chip.w / 2 - 1] {
                let mut game = chip_up(over);
                let tapped = tap_chip(&mut game, &layout, (x, y));
                assert_eq!(tapped, ("< CADET >".to_string(), true), "{over} {x}");
            }
            // Back again: from CADET round to the last heat open.
            tap_chip(&mut game, &layout, (chip.x + 2, y));
            let tapped = tap_chip(&mut game, &layout, (chip.x + 2, y));
            assert_eq!(tapped, ("< HEAT 2 >".to_string(), true));
        }
    }
}

#[test]
fn the_mode_chip_steps_forward_on_its_right_half() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let mut game = chip_up(over);
            let chip = game.heat_chip_at(&layout);
            let (_, y) = center(chip);
            for x in [chip.x + chip.w / 2, chip.x + chip.w - 1] {
                let mut game = chip_up(over);
                let tapped = tap_chip(&mut game, &layout, (x, y));
                assert_eq!(tapped, ("< HEAT 1 >".to_string(), true), "{over} {x}");
            }
            tap_chip(&mut game, &layout, (chip.x + chip.w - 2, y));
            let tapped = tap_chip(&mut game, &layout, (chip.x + chip.w - 2, y));
            assert_eq!(tapped, ("< HEAT 2 >".to_string(), true));
        }
    }
}

#[test]
fn a_tap_beside_the_mode_chip_does_not_start_a_run() {
    let (sx, sy) = CHIP_SLOP;
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let game = chip_up(over);
            let chip = game.heat_chip_at(&layout);
            let (mx, my) = center(chip);
            let (left, right) = (chip.x - sx, chip.x + chip.w - 1 + sx);
            let (top, bottom) = (chip.y - sy, chip.y + chip.h - 1 + sy);
            // The slop's edges and corners, by the half they are on.
            for (pos, mode) in [
                ((left, my), "< CADET >"),
                ((left, top), "< CADET >"),
                ((mx - 1, top), "< CADET >"),
                ((left, bottom), "< CADET >"),
                ((right, my), "< HEAT 1 >"),
                ((mx, bottom), "< HEAT 1 >"),
                ((right, top), "< HEAT 1 >"),
                ((right, bottom), "< HEAT 1 >"),
            ] {
                let mut game = chip_up(over);
                let tapped = tap_chip(&mut game, &layout, pos);
                assert_eq!(tapped, (mode.to_string(), true), "{over} {pos:?}");
            }
            assert_eq!(game.heat_target_at(&layout), chip_target(chip));
        }
    }
}

#[test]
fn the_mode_chips_are_thumb_targets_sideways() {
    // With the slop, at least 44 CSS px tall and wide sideways on an
    // 844 x 390 phone, at 844 x 340 with the browser's bars showing
    // (R11; the bars case found by the headless browser check), and on
    // viewports down to 308 CSS px tall (round six, S10). Compared as
    // `px * h >= 44 * canvas h`, exact at 308.
    let layout = landscape();
    let (cw, ch) = layout.size;
    for (w, h) in [(844, 390), (844, 340), (844, 308)] {
        // Sideways the height sets the scale: h / ch CSS px a pixel.
        assert!(w * ch >= h * cw, "{w}x{h}");
        for over in [false, true] {
            let target = chip_up(over).heat_target_at(&layout);
            let (tw, th) = (target.w * h, target.h * h);
            assert!(th >= 44 * ch, "{w}x{h} {over}: {} tall", th / ch);
            assert!(tw >= 44 * ch, "{w}x{h} {over}: {} wide", tw / ch);
        }
    }
}

#[test]
fn the_chip_slop_covers_no_button() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let target = chip_up(over).heat_target_at(&layout);
            // The game over's buttons, or the hangar's corners and rail.
            let rects: Vec<Rect> = if over {
                let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
                rects.push(layout.full);
                rects
            } else {
                let wall = &layout.hangar;
                vec![wall.sound, wall.full, wall.band, wall.launch]
            };
            for rect in rects {
                assert!(!overlaps(target, rect), "{over} {target:?} {rect:?}");
            }
            // On the field at the game over, on the canvas on the hangar.
            let field = if over {
                layout.field_rect()
            } else {
                Rect::new(0, 0, layout.size.0, layout.size.1)
            };
            let far = (target.x + target.w - 1, target.y + target.h - 1);
            assert!(
                contains(field, (target.x, target.y)) && contains(field, far),
                "the slop stays on the field: {target:?}"
            );
        }
    }
}

#[test]
fn the_half_tapped_flashes_for_a_moment() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            for left in [true, false] {
                let mut game = chip_up(over);
                let chip = game.heat_chip_at(&layout);
                let (mx, my) = center(chip);
                let (near, far) = ((chip.x + 5, my), (chip.x + chip.w - 6, my));
                let (tapped, other) = if left { (near, far) } else { (far, near) };
                let lit = |game: &Game, at: (i32, i32)| {
                    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
                    game.draw(&mut canvas, &layout);
                    canvas.get(at.0, at.1) == Some(CHIP_FLASH)
                };
                assert!(!lit(&game, tapped));
                tap_chip(&mut game, &layout, (if left { mx - 1 } else { mx }, my));
                for _ in 0..CHIP_FLASH_STEPS {
                    assert!(lit(&game, tapped), "{over} {left}");
                    assert!(!lit(&game, other), "{over} {left}");
                    game.step(NOTHING);
                }
                assert!(!lit(&game, tapped), "{over} {left}: over after the flash");
            }
        }
    }
}

// Small readings (round five, finding 5).

#[test]
fn the_leave_label_never_covers_the_ship() {
    // The ship anywhere round the beacon: LEAVE stands on its far side,
    // clear of the ship's sprite and keyline (R15).
    let (ex, ey) = skyfire_core::EXIT;
    for layout in [landscape(), portrait()] {
        let mut game = salvaging();
        let mut sides = (0, 0);
        for dx in (-40..=40).step_by(4) {
            for y in ((ey - 60.0) as i32..=SHIP_BOTTOM as i32).step_by(2) {
                game.field.ship.x = ex + dx as f32;
                game.field.ship.y = y as f32;
                let (sx, sy) = layout.to_canvas(game.field.ship.pos());
                let ship = Rect::new(sx - 9, sy - 9, 18, 18);
                let mut canvas = Canvas::new(layout.size.0, layout.size.1);
                let log = draw::log::record(|| game.draw(&mut canvas, &layout));
                let leave = log.said.iter().find(|l| l.text == "LEAVE").unwrap();
                assert!(
                    !overlaps(leave.rect, ship),
                    "ship at ({dx}, {y}): {:?} {ship:?}",
                    leave.rect
                );
                assert!(contains(layout.field_rect(), (leave.rect.x, leave.rect.y)));
                let field_bottom = layout.field_rect().y + layout.field_rect().h;
                assert!(
                    leave.rect.y + leave.rect.h <= field_bottom,
                    "{:?}",
                    leave.rect
                );
                if leave.rect.y > sy {
                    sides.1 += 1;
                } else {
                    sides.0 += 1;
                }
            }
        }
        assert!(sides.0 > 0 && sides.1 > 0, "both sides: {sides:?}");
    }
}
