//! The hi-bit bosses (`plans/claude/ui/skyfire-hibit-look.md`, sections
//! 4, 5 and 9, phase 6): every hull and part keeps its colour budget, off
//! the enemy bullets' hues; a boss stands 3:1 off every deck and sky in
//! normal sight and as the three dichromats see it; damage and the core
//! read by shape; the bays and the second-form parts telegraph; the
//! smoke and the wreck stay within the effect budget.

use super::hibit_field::{DICHROMATS, seen_lum};
use super::*;
use crate::game::draw::boss::{self, BossLook};
use crate::palette::{KEYLINE, boss_ramps, cast_ramps};
use crate::sprites::hibit_bosses::{
    ACTIVE, BARRELS, BROKEN, COLLAR, CROWN, EMBER_CREST, EMITTER, GILT_CREST, PICKET, Part,
    QUICK_CREST, REST, SHARDS, SKIFF, Socket, VISOR,
};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::fine::{Art, RampSprite, ink};
use sandbox_ui::pixel::palette::contrast;
use sandbox_ui::pixel::ramp::{self, DECK, Inks, ORGAN, PLATE, SKY};
use std::collections::HashMap;

const THEMES: [Theme; 3] = [Theme::Outpost, Theme::Refinery, Theme::Fortress];

/// Colour budgets (section 4): a boss hull 15, a part 12.
const HULL_BUDGET: usize = 15;
const PART_BUDGET: usize = 12;

/// Every set of inks a boss draws with: each form over each station,
/// hit-flashed, and burnt as a wreck.
fn all_inks() -> Vec<(String, Inks)> {
    let mut all = Vec::new();
    for theme in THEMES {
        for zone in [1, skyfire_core::SECOND_FORM_ZONE] {
            let inks = boss_ramps::inks(theme, zone);
            all.push((format!("{theme:?} zone {zone}"), inks));
            all.push((
                format!("{theme:?} zone {zone} wreck"),
                boss_ramps::wrecked(inks),
            ));
            // A champion's (round sixteen): its tint's hull ramp.
            for tint in boss_ramps::TINTS {
                let tinted = boss_ramps::tinted(inks, Some(tint));
                all.push((format!("{theme:?} zone {zone} {tint:?}"), tinted));
                all.push((
                    format!("{theme:?} zone {zone} {tint:?} wreck"),
                    boss_ramps::wrecked(tinted),
                ));
            }
        }
    }
    all.push(("flash".into(), cast_ramps::FLASHED));
    all
}

/// Every boss sprite: its name, rows and colour budget.
fn all_art() -> Vec<(String, &'static [&'static str], usize)> {
    let mut all: Vec<(String, &'static [&'static str], usize)> = Vec::new();
    for kind in BossKind::ALL {
        all.push((format!("{kind:?} hull"), hull_rows(kind), HULL_BUDGET));
    }
    for part in Part::ALL {
        for (i, frame) in part.frames().iter().enumerate() {
            all.push((format!("{part:?} {i}"), &frame[..], PART_BUDGET));
        }
    }
    for (name, frames) in [
        ("collar", COLLAR.iter().map(|f| &f[..]).collect::<Vec<_>>()),
        ("barrels", BARRELS.iter().map(|f| &f[..]).collect()),
        ("crown", CROWN.iter().map(|f| &f[..]).collect()),
    ] {
        for (i, rows) in frames.into_iter().enumerate() {
            all.push((format!("{name} {i}"), rows, PART_BUDGET));
        }
    }
    for kind in BossKind::ALL {
        for crack in boss::hull(kind).cracks {
            all.push(("crack".into(), crack.art, PART_BUDGET));
        }
    }
    for shard in SHARDS {
        all.push(("shard".into(), shard, PART_BUDGET));
    }
    // Round sixteen: the wardens' hulls, their visor and cracks, and the
    // champions' crests (the size of a part's detail, its budget).
    all.push(("SKIFF".into(), &SKIFF[..], HULL_BUDGET));
    all.push(("PICKET".into(), &PICKET[..], HULL_BUDGET));
    for (i, frame) in VISOR.iter().enumerate() {
        all.push((format!("visor {i}"), &frame[..], PART_BUDGET));
    }
    for (name, rows) in [
        ("ember crest", &EMBER_CREST),
        ("quick crest", &QUICK_CREST),
        ("gilt crest", &GILT_CREST),
    ] {
        all.push((name.into(), &rows[..], PART_BUDGET));
    }
    all
}

fn hull_rows(kind: BossKind) -> &'static [&'static str] {
    use crate::sprites::hibit_bosses::{BARGE, SLAB, SPIRE};
    match kind {
        BossKind::Core => &SLAB,
        BossKind::Carrier => &BARGE,
        BossKind::Lancer => &SPIRE,
    }
}

#[test]
fn every_boss_sprite_keeps_its_budget() {
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    let inks = all_inks();
    for (name, rows, budget) in all_art() {
        let art = RampSprite::new(rows);
        assert_eq!(art.check(), Ok(()), "{name}");
        let symbols = art.symbols();
        assert!(
            symbols.len() <= budget,
            "{name}: {} colours, budget {budget}",
            symbols.len()
        );
        for (look, inks) in &inks {
            for &symbol in &symbols {
                let color = ink(symbol, inks).unwrap();
                assert!(ramp::is_15_bit(color), "{name} {look}: {color:?}");
                // Rule B4: the bullets' hues are theirs alone.
                assert!(!reserved.contains(&color), "{name} {look}: {color:?}");
            }
        }
    }
    // The emitter is light added in the fire ramp, off the bullets' too.
    for symbol in RampSprite::new(&EMITTER).symbols() {
        let color = ink(symbol, &boss_ramps::EMITTER).unwrap();
        assert!(!reserved.contains(&color), "emitter: {color:?}");
    }
    for color in boss_ramps::SMOKE_PUFF.into_iter().chain(boss_ramps::SPARK) {
        assert!(!reserved.contains(&color), "smoke or spark: {color:?}");
    }
}

#[test]
fn boss_ramps_are_15_bit_and_rise() {
    use sandbox_ui::pixel::palette::luminance;
    for (name, ramp) in boss_ramps::RAMPS {
        for pair in ramp.windows(2) {
            assert!(luminance(pair[0]) < luminance(pair[1]), "{name}: {pair:?}");
        }
        assert!(ramp.iter().all(|&c| ramp::is_15_bit(c)), "{name}");
    }
}

/// The symbols a boss of `kind` shows at rest, hull and parts together
/// (each part over the hull), counted.
fn dressed(kind: BossKind) -> HashMap<u8, usize> {
    let hull = boss::hull(kind);
    let (w, h) = hull.art.size();
    let mut grid: Vec<Vec<u8>> = (0..h as usize).map(|r| hull.art.row(r).to_vec()).collect();
    for socket in hull.sockets {
        let part = boss::part_art(socket.part, REST);
        let (pw, ph) = part.size();
        for r in 0..ph {
            for c in 0..pw {
                let symbol = part.row(r as usize)[c as usize];
                let (x, y) = (socket.at.0 + c, socket.at.1 + r);
                if symbol != b'.' && (0..w).contains(&x) && (0..h).contains(&y) {
                    grid[y as usize][x as usize] = symbol;
                }
            }
        }
    }
    let mut counts = HashMap::new();
    for symbol in grid.into_iter().flatten().filter(|&s| s != b'.') {
        *counts.entry(symbol).or_insert(0) += 1;
    }
    counts
}

/// Every tone a boss flies over: each station's plates and glows, the
/// hi-bit deck's steps 0 to 4 and the sky's 0 to 3.
pub(super) fn deck_tones() -> Vec<Rgb> {
    let mut tones: Vec<Rgb> = THEMES
        .iter()
        .flat_map(|&t| {
            let tiles = palette::tiles(t);
            tiles.hull.into_iter().chain(tiles.glow)
        })
        .collect();
    tones.extend(&DECK[..=4]);
    tones.extend(&SKY[..=3]);
    tones
}

#[test]
fn bosses_stand_out_on_every_deck() {
    // The critique (round 15): CARRIER II went olive on the grey deck
    // under deuteranopia. Now every boss's body (the colour most of it
    // wears, hull and parts at rest) or its black keyline stands 3:1 off
    // every deck and sky tone, in normal sight and as each dichromat sees
    // it, in each form over each station; and the body off its keyline.
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let tones = deck_tones();
    let mut misses = Vec::new();
    for kind in BossKind::ALL {
        let counts = dressed(kind);
        let most = counts.iter().max_by_key(|&(s, n)| (n, s)).unwrap().0;
        for theme in THEMES {
            for zone in [1, skyfire_core::SECOND_FORM_ZONE] {
                let inks = boss_ramps::inks(theme, zone);
                let body = ink(*most, &inks).unwrap();
                assert_eq!(body, inks[0][boss_ramps::FACE], "{kind:?}");
                let name = format!("{kind:?} {theme:?} zone {zone}");
                for &tone in &tones {
                    let edge = contrast(body, tone).max(contrast(KEYLINE, tone));
                    if edge < 3.0 {
                        misses.push(format!("{name} on {tone:?}: {edge:.2}"));
                    }
                    for (sight, matrix) in DICHROMATS {
                        let deck = seen_lum(tone, &matrix);
                        let edge = ratio(seen_lum(body, &matrix), deck)
                            .max(ratio(seen_lum(KEYLINE, &matrix), deck));
                        if edge < 3.0 {
                            misses.push(format!("{name} {sight} on {tone:?}: {edge:.2}"));
                        }
                    }
                }
                let inside = contrast(body, KEYLINE);
                if inside < 3.0 {
                    misses.push(format!("{name} inside its keyline: {inside:.2}"));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The symbols in the `size` square centred on `(cx, cy)` of `art`.
fn square(art: &RampSprite, (cx, cy): (i32, i32), size: i32) -> Vec<u8> {
    let mut out = Vec::new();
    for y in cy - size / 2..cy + size / 2 {
        for x in cx - size / 2..cx + size / 2 {
            out.push(art.row(y as usize)[x as usize]);
        }
    }
    out
}

#[test]
fn a_broken_part_reads_by_shape() {
    // Rule 7 of the art bar: a broken part is a black socket at least 3
    // art px (6 fine) across where its works were, not only a colour.
    for part in Part::ALL {
        let whole = RampSprite::new(&part.frames()[REST]);
        let broken = RampSprite::new(&part.frames()[BROKEN]);
        let centre = match part {
            Part::Turret | Part::Vent => (16, 12),
            Part::Iris | Part::Bay => (16, 16),
        };
        let hole = square(&broken, centre, 6);
        assert!(hole.iter().all(|&s| s == b'0'), "{part:?}: {hole:?}");
        assert!(
            square(&whole, centre, 6).iter().any(|&s| s != b'0'),
            "{part:?} whole"
        );
        // And most of what was there is gone.
        let (w, h) = whole.size();
        let changed = (0..h as usize)
            .flat_map(|r| (0..w as usize).map(move |c| (r, c)))
            .filter(|&(r, c)| whole.row(r)[c] != broken.row(r)[c])
            .count();
        assert!(changed >= 150, "{part:?}: {changed} px");
    }
}

#[test]
fn the_core_opens_by_shape() {
    // Shut: four lit shutters, no organ showing. Open: the organ, a deep
    // magenta lens round a white slit, at least 3 art px wide and 6 tall
    // (a lens, never round and small, so never a bullet).
    let shut = RampSprite::new(&Part::Iris.frames()[REST]);
    let open = RampSprite::new(&Part::Iris.frames()[ACTIVE]);
    let organ = |s: u8| (b'p'..=b'w').contains(&s) || s == b'W';
    assert!(shut.symbols().iter().all(|&s| !organ(s)));
    let light = |s: u8| matches!(s, b's' | b'W');
    let (w, h) = open.size();
    let rows: Vec<i32> = (0..h)
        .filter(|&r| open.row(r as usize).iter().any(|&s| light(s)))
        .collect();
    let widest = (0..h)
        .map(|r| open.row(r as usize).iter().filter(|&&s| light(s)).count())
        .max()
        .unwrap();
    assert!(rows.len() >= 12, "slit {} tall", rows.len());
    assert!(widest >= 6, "slit {widest} wide");
    assert!((widest as i32) < w / 2, "a slit, not a disc");
    // The open core's organ never wears a bullet's step (B4), and its
    // lens is ORGAN's dark steps, a ramp of the cores alone.
    let reserved = |c: Rgb| ramp::ROSE[4..].contains(&c) || ramp::VIOLET[4..].contains(&c);
    for s in open.symbols() {
        let c = ink(s, &[PLATE, ramp::BRONZE, ORGAN]).unwrap();
        assert!(!reserved(c), "{c:?}");
    }
}

/// How many of a boss's parts are broken and plates cracked at `stage`.
fn damage_seen(kind: BossKind, stage: u8) -> (usize, usize) {
    let hull = boss::hull(kind);
    let mut boss = Boss::in_zone(0, kind, 1);
    boss.y = skyfire_core::BOSS_Y;
    let mut look = BossLook::of(&boss, boss_ramps::inks(Theme::Outpost, 1), false, 0);
    look.stage = stage;
    let broken = hull
        .sockets
        .iter()
        .enumerate()
        .filter(|&(i, s)| look.frame(s, i) == BROKEN)
        .count();
    let cracked = hull.cracks.iter().filter(|c| look.cracked(c)).count();
    (broken, cracked)
}

#[test]
fn every_crack_lies_on_its_hull() {
    // A crack drawn over clear would float beside the boss: each of its
    // pixels sits on the hull, a pixel inside its edge.
    for kind in BossKind::ALL {
        let hull = boss::hull(kind);
        let (w, h) = hull.art.size();
        let solid = |x: i32, y: i32| {
            (0..w).contains(&x)
                && (0..h).contains(&y)
                && hull.art.row(y as usize)[x as usize] != b'.'
        };
        for crack in hull.cracks {
            let art = RampSprite::new(crack.art);
            let (cw, ch) = art.size();
            for r in 0..ch {
                for c in 0..cw {
                    if art.row(r as usize)[c as usize] == b'.' {
                        continue;
                    }
                    let (x, y) = (crack.at.0 + c, crack.at.1 + r);
                    let inside = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .all(|&(dx, dy)| solid(x + dx, y + dy));
                    assert!(inside, "{kind:?} {crack:?} at ({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn damage_shows_in_two_stages() {
    assert_eq!(boss::damage(300, 300), 0);
    assert_eq!(boss::damage(201, 300), 0);
    assert_eq!(boss::damage(199, 300), 1);
    assert_eq!(boss::damage(99, 300), 2);
    assert_eq!(boss::damage(0, 300), 2);
    for kind in BossKind::ALL {
        let seen = [0, 1, 2].map(|stage| damage_seen(kind, stage));
        assert_eq!(seen[0], (0, 0), "{kind:?}");
        assert!(seen[1].0 >= 1 && seen[1].1 >= 2, "{kind:?}: {:?}", seen[1]);
        assert!(
            seen[2].0 > seen[1].0 && seen[2].1 > seen[1].1,
            "{kind:?}: {seen:?}"
        );
        // What fires (the chin gun, the dart bays) and the core never
        // break while the boss lives.
        for socket in boss::hull(kind).sockets {
            let fires = matches!(socket.part, Part::Iris | Part::Bay)
                || (kind == BossKind::Core && socket.at == (48, 32));
            assert_eq!(socket.breaks.is_none(), fires, "{kind:?} {socket:?}");
        }
    }
}

#[test]
fn the_core_is_shut_while_the_boss_comes_down() {
    let socket = Socket {
        part: Part::Iris,
        at: (0, 0),
        breaks: None,
    };
    for kind in BossKind::ALL {
        let mut boss = Boss::in_zone(0, kind, 1);
        let inks = boss_ramps::inks(Theme::Outpost, 1);
        assert!(boss.entering());
        assert_eq!(BossLook::of(&boss, inks, false, 0).frame(&socket, 0), REST);
        boss.y = skyfire_core::BOSS_Y;
        assert_eq!(
            BossLook::of(&boss, inks, false, 0).frame(&socket, 0),
            ACTIVE
        );
    }
}

#[test]
fn the_bays_open_before_the_darts_drop() {
    let mut game = playing();
    game.field.script.clear();
    let mut boss = Boss::in_zone(5, BossKind::Carrier, 1);
    boss.y = skyfire_core::BOSS_Y;
    boss.hp = u32::MAX;
    game.field.boss = Some(boss);
    let inks = boss_ramps::inks(Theme::Outpost, 1);
    let mut opened: Option<u32> = None;
    let mut launches = 0;
    for step in 0..3 * skyfire_core::ATTACK_STEPS {
        game.field.ship.invulnerable = u32::MAX;
        let before = game.field.enemies.len();
        game.field.step(NOTHING);
        let boss = game.field.boss.unwrap();
        let look = BossLook::of(&boss, inks, false, u64::from(step));
        match (look.bays, opened) {
            (true, None) => opened = Some(step),
            (false, _) => opened = None,
            _ => {}
        }
        if game.field.enemies.len() > before {
            let since = step - opened.expect("bays open before darts drop");
            launches += 1;
            if launches == 1 {
                assert!(since + 1 >= boss::BAY_LEAD, "opened {since} steps before");
            }
        }
        game.field.enemies.clear();
    }
    assert!(launches > 0);
}

#[test]
fn a_wreck_burns_and_breaks() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // The wreck's hull wears its inks two steps darker, every socket
    // black; it is gone after its last big blast, its plates flying on.
    let layout = landscape();
    for kind in BossKind::ALL {
        let mut game = playing();
        game.banners.live = None;
        game.field.leg = Leg::Salvage;
        let (x, y) = (120.0, skyfire_core::BOSS_Y);
        game.wreck = Some(Wreck {
            x,
            y,
            step: game.steps,
            theme: Theme::Outpost,
            kind,
            lap: 1,
            warden: None,
            attack: skyfire_core::Attack::Fan,
            champion: None,
        });
        let face = boss_ramps::wrecked(boss_ramps::inks(Theme::Outpost, 1))[0][boss_ramps::FACE];
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.steps += 4;
        game.draw(&mut canvas, &layout);
        let (w, h) = kind.size();
        let k = canvas.scale();
        let (cx, cy) = fx_at(&canvas, &layout, (x, y));
        let count = |canvas: &Canvas, c: Rgb| {
            let (hw, hh) = (w as i32 * k / 2, h as i32 * k / 2);
            (cy - hh..cy + hh)
                .flat_map(|py| (cx - hw..cx + hw).map(move |px| (px, py)))
                .filter(|&(px, py)| canvas.get_fine(px, py) == Some(c))
                .count()
        };
        assert!(count(&canvas, face) > 400, "{kind:?} burnt hull");
        let mut later = Canvas::new(layout.size.0, layout.size.1);
        game.steps += boss::WRECK_HULL_STEPS;
        game.draw(&mut later, &layout);
        assert!(count(&later, face) < 200, "{kind:?} hull gone");
    }
}

fn fx_at(canvas: &Canvas, layout: &Layout, at: (f32, f32)) -> (i32, i32) {
    crate::game::draw::fx::fine_at(canvas, layout, at)
}

/// A boss fight at its busiest: the busy field, every bullet the rules
/// allow, a boss in its second form at a quarter of its health (every
/// part that can break broken and smoking, its part open) and a wreck
/// going up beside it; the boss just hit, the cap biting (armour
/// sparks flying).
fn boss_fight(kind: BossKind) -> Game {
    let mut game = playing();
    game.banners.live = None;
    game.field.set_zone(skyfire_core::SECOND_FORM_ZONE);
    busy(&mut game);
    game.field.leg = Leg::Boss;
    let mut boss = Boss::in_zone(5, kind, skyfire_core::SECOND_FORM_ZONE);
    boss.y = skyfire_core::BOSS_Y;
    boss.hp = boss.max_hp / 4;
    boss.flash = skyfire_core::FLASH_STEPS;
    boss.struck = Some((4, 10));
    boss.armoured = 1;
    game.field.boss = Some(boss);
    game.field.bullets = (0..skyfire_core::BULLETS_READABLE)
        .map(|i| Bullet {
            x: 10.0 + (i % 12) as f32 * 20.0,
            y: 20.0 + (i / 12) as f32 * 40.0,
            vx: 0.0,
            vy: 1.0,
            ttl: None,
            revenge: false,
        })
        .collect();
    game.wreck = Some(Wreck {
        x: 60.0,
        y: 120.0,
        step: game.steps.saturating_sub(20),
        theme: Theme::Outpost,
        kind,
        lap: skyfire_core::SECOND_FORM_ZONE,
        warden: None,
        attack: skyfire_core::Attack::Fan,
        champion: None,
    });
    game
}

#[test]
fn a_boss_fight_keeps_the_effect_budget() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // Section 6: about 80,000 blended fine pixels a frame at render
    // scale 2, with the boss's shadow, smoke and sparks, the wreck's and
    // every other glow.
    let budget = 20_000 * (RENDER_SCALE * RENDER_SCALE) as usize;
    for kind in BossKind::ALL {
        for layout in [landscape(), portrait()] {
            let game = boss_fight(kind);
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            let blended = canvas.blended();
            assert!(blended > 0);
            assert!(
                blended <= budget,
                "{kind:?} {:?}: {blended} of {budget}",
                layout.size
            );
        }
    }
}

#[test]
fn bullets_read_over_a_boss() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // Rule B1: a pellet over the boss's hull still shows its white core
    // and its keyline (enemy bullets draw last).
    let layout = landscape();
    for kind in BossKind::ALL {
        let mut game = playing();
        game.banners.live = None;
        game.field.leg = Leg::Boss;
        let mut boss = Boss::in_zone(0, kind, 1);
        boss.y = skyfire_core::BOSS_Y;
        game.field.boss = Some(boss);
        let (x, y) = (boss.x - 10.0, boss.y + 2.0);
        game.field.bullets = vec![Bullet {
            x,
            y,
            vx: 0.0,
            vy: 1.0,
            ttl: None,
            revenge: false,
        }];
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let (cx, cy) = fx_at(&canvas, &layout, (x, y));
        assert_eq!(canvas.get_fine(cx, cy), Some(ramp::WHITE), "{kind:?}");
        assert_eq!(
            canvas.get_fine(cx - 2, cy - 7),
            Some(crate::game::draw::fx::KEY),
            "{kind:?}"
        );
    }
}

/// Every boss in every state, and a fight and a wreck frame by frame,
/// written only when `RUSTGAME_SHOTS` names a folder:
/// `skyfire-boss-<kind>-<state>` and `skyfire-bossfight-<layout>-<nn>`.
#[test]
fn boss_frames() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let k = RENDER_SCALE;
    // The sheet: each hull at each stage, in each form, over each deck.
    for kind in BossKind::ALL {
        let (w, h) = kind.size();
        let (w, h) = (w as i32, h as i32);
        let tones = [
            DECK[1],
            DECK[3],
            DECK[4],
            palette::tiles(Theme::Outpost).hull[1],
        ];
        let cell = (w + 24, h + 24);
        let mut canvas = Canvas::with_scale(cell.0 * 6, cell.1 * tones.len() as i32, k);
        for (row, &tone) in tones.iter().enumerate() {
            let y0 = row as i32 * cell.1;
            canvas.fill_rect(Rect::new(0, y0, cell.0 * 6, cell.1), tone);
            for col in 0..6 {
                let area = Rect::new(col * cell.0, y0, cell.0, cell.1);
                let zone = if col >= 3 { 3 } else { 1 };
                let mut boss = Boss::in_zone(0, kind, zone);
                boss.y = skyfire_core::BOSS_Y;
                let theme = THEMES[row % 3];
                let mut look = BossLook::of(&boss, boss_ramps::inks(theme, zone), col == 5, 2);
                look.stage = (col % 3) as u8;
                look.bays = col == 4;
                let at = ((area.x + 12) * k, (area.y + 8) * k);
                boss::draw(&mut canvas, at, &look, area);
            }
        }
        shots.save(&format!("boss-sheet-{kind:?}").to_lowercase(), &canvas);
    }
    // A fight, frame by frame, and a wreck going up.
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let mut game = playing();
        game.banners.live = None;
        game.field.set_zone(3);
        game.field.script.clear();
        game.field.leg = Leg::Boss;
        let mut boss = Boss::in_zone(5, BossKind::Carrier, 3);
        boss.y = skyfire_core::BOSS_Y;
        boss.hp = boss.max_hp / 2;
        game.field.boss = Some(boss);
        for frame in 0..24 {
            for _ in 0..4 {
                game.field.ship.invulnerable = u32::MAX / 2;
                game.step(Held {
                    fire: true,
                    ..NOTHING
                });
            }
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("bossfight-{name}-{frame:02}"), &canvas);
        }
        let mut wreck = playing();
        wreck.banners.live = None;
        wreck.field.leg = Leg::Salvage;
        wreck.wreck = Some(Wreck {
            x: 120.0,
            y: skyfire_core::BOSS_Y,
            step: wreck.steps,
            theme: Theme::Outpost,
            kind: BossKind::Core,
            lap: 3,
            warden: None,
            attack: skyfire_core::Attack::Fan,
            champion: None,
        });
        for frame in 0..16 {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            wreck.draw(&mut canvas, &layout);
            shots.save(&format!("bosswreck-{name}-{frame:02}"), &canvas);
            wreck.steps += 6;
        }
    }
}
