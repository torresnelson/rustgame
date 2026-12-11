//! Round sixteen, phase 6 polish (`plans/claude/skyfire-round16.md`):
//! the STACKER's lead glow, every held synergy in the pause list, and
//! the last 8-bit marks on the field redrawn hi-bit (the elite's ward
//! ring, the dock's exit beacon, the danger haze's edges and the free
//! shield pips).

use super::round16_ui::{deep, drawn, overlap, salvage, within};
use super::*;
use crate::game::draw::cast::{
    GLARE_ARM, GLARE_AT, draw_glare, draw_ward, lead_frame, lead_stage, stacker_lead,
};
use crate::palette::{cast_ramps, scene_ramps};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::Look;
use sandbox_ui::pixel::fine::{Art, RampSprite, ink};
use sandbox_ui::pixel::palette::{contrast, luminance};
use sandbox_ui::pixel::ramp;
use skyfire_core::{Family, SHIELD_ZONE, STACK_LEAD, Theme};

// 1. The STACKER's lead: a tell that grows, never blinks, and outshines
// its hot core.

/// A field of `back` with a stacker drawn keyed at (40, 40) fine, in
/// its lead at `left` steps to go (or idle on beat 0), under a hot core
/// (zone 6 kills fire back) as the field draws it: a 4 px gold square
/// in a black key at its centre.
fn stacker_on(back: Rgb, left: Option<u32>) -> Canvas {
    let k = RENDER_SCALE;
    let area = Rect::new(0, 0, 60, 60);
    let mut canvas = Canvas::with_scale(60, 60, k);
    canvas.fill_rect(area, back);
    let at = (40, 40);
    let (idle, inks) = draw::enemy_cast(Kind::Stacker);
    let art = match left.map(lead_stage) {
        Some(stage) => stacker_lead()[lead_frame(stage)],
        None => idle[0],
    };
    art.draw_keyed(&mut canvas, at, &inks, Look::PLAIN, palette::KEYLINE, area);
    if let Some(stage) = left.map(lead_stage) {
        draw_glare(&mut canvas, at, stage, area);
    }
    let centre = (at.0 / k + 8, at.1 / k + 8);
    let half = draw::SPITE_CORE / 2;
    let key = Rect::new(centre.0 - half - 1, centre.1 - half - 1, 6, 6);
    canvas.fill_rect(key, sandbox_ui::pixel::palette::BLACK);
    let core = Rect::new(centre.0 - half, centre.1 - half, 4, 4);
    canvas.fill_rect(core, sandbox_ui::pixel::palette::GOLD);
    canvas
}

/// The fine pixels at least `step`:1 lighter (WCAG contrast) on `lead`
/// than on `idle`.
fn lit_up(idle: &Canvas, lead: &Canvas, step: f32) -> usize {
    let (w, h) = idle.fine_size();
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let (a, b) = (idle.get_fine(x, y).unwrap(), lead.get_fine(x, y).unwrap());
            luminance(b) > luminance(a) && contrast(a, b) >= step
        })
        .count()
}

#[test]
fn the_stacker_lead_lights_a_wide_area_by_a_strong_step() {
    // The warning must outshine the hot core: at every stage of the lead,
    // on every sky and deck tone a stacker flies over, at least twice the
    // hot core's area (4 x 4 px, 64 fine) turns 3:1 or more lighter than
    // the idle stacker, and the area grows stage by stage.
    let core_area = (draw::SPITE_CORE * RENDER_SCALE).pow(2) as usize;
    let mut tones = scene_ramps::SKY_FURY.to_vec();
    tones.extend(&ramp::SKY[..4]);
    tones.extend(&ramp::DECK[..5]);
    for back in tones {
        let idle = stacker_on(back, None);
        let mut last = 0;
        for left in [STACK_LEAD, 20, 1] {
            let lead = stacker_on(back, Some(left));
            let lit = lit_up(&idle, &lead, 3.0);
            assert!(lit >= 2 * core_area, "{back:?} at {left}: {lit} fine px");
            assert!(lit > last, "{back:?} at {left}: grows ({last} then {lit})");
            last = lit;
        }
    }
}

#[test]
fn the_stacker_lead_only_grows_and_never_blinks() {
    // Its frame and glare follow the steps left, never the beat: over the
    // whole lead the stage only rises, three stages, each at least 10
    // steps (well under 3 changes a second), and the nose's light never
    // dims on the way.
    let stages: Vec<usize> = (1..=STACK_LEAD).rev().map(lead_stage).collect();
    assert_eq!(stages.first(), Some(&0));
    assert_eq!(stages.last(), Some(&2));
    assert!(stages.windows(2).all(|w| w[1] >= w[0]));
    for stage in 0..3 {
        let held = stages.iter().filter(|&&s| s == stage).count();
        assert!(held >= 10, "stage {stage}: {held} steps");
    }
    let back = scene_ramps::SKY_FURY[2];
    let nose = |left| {
        let canvas = stacker_on(back, Some(left));
        let (x, y) = (40 + GLARE_AT.0, 40 + GLARE_AT.1);
        luminance(canvas.get_fine(x, y).unwrap())
    };
    let lights: Vec<f32> = (1..=STACK_LEAD).rev().map(nose).collect();
    assert!(lights.windows(2).all(|w| w[1] >= w[0]), "{lights:?}");
}

#[test]
fn the_stacker_glare_is_square_armed_warm_and_cheap() {
    // A cross of square arms, never round (rule B3: round and small is a
    // bullet): the corners of its bounding square stay unlit. No colour
    // it adds, nor any of the lead's art, is a bullet's ROSE or VIOLET
    // step 4 to 7 (rule B4); at its largest it blends a few hundred fine
    // px, a sliver of the frame's budget.
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    for glare in [cast_ramps::LEAD_ARM, cast_ramps::LEAD_CORE] {
        assert!(!reserved.contains(&glare), "{glare:?}");
        assert!(ramp::FIRE.contains(&glare), "{glare:?}");
    }
    for art in stacker_lead() {
        for symbol in art.symbols() {
            let color = ink(symbol, &cast_ramps::STACKER).unwrap();
            assert!(!reserved.contains(&color), "{color:?}");
        }
    }
    let k = RENDER_SCALE;
    let black = sandbox_ui::pixel::palette::BLACK;
    for (stage, &reach) in GLARE_ARM.iter().enumerate() {
        let area = Rect::new(0, 0, 60, 60);
        let mut canvas = Canvas::with_scale(60, 60, k);
        canvas.fill_rect(area, black);
        canvas.reset_blended();
        draw_glare(&mut canvas, (40, 40), stage, area);
        assert!(
            canvas.blended() <= 800,
            "stage {stage}: {}",
            canvas.blended()
        );
        let (cx, cy) = (40 + GLARE_AT.0, 40 + GLARE_AT.1);
        let arm = reach - 1;
        for (dx, dy) in [(-arm, -arm), (arm, -arm), (-arm, arm), (arm, arm)] {
            assert_eq!(canvas.get_fine(cx + dx, cy + dy), Some(black), "{stage}");
        }
        for (dx, dy) in [(-arm, 0), (arm, 0), (0, -arm), (0, arm)] {
            assert_ne!(canvas.get_fine(cx + dx, cy + dy), Some(black), "{stage}");
        }
    }
}

#[test]
fn a_real_glowing_stacker_draws_its_glare() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // Through the game: a zone 6 stacker leading its stack lights the sky
    // under its nose with the glare's added light; idle, it does not.
    for layout in [portrait(), landscape()] {
        let under_nose = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            let s = game.field.enemies.iter().find(|e| e.kind == Kind::Stacker);
            let rect = s.unwrap().rect();
            let (x, y) = layout.to_canvas((rect.x, rect.y));
            let k = canvas.scale();
            let below = (x * k + GLARE_AT.0, y * k + 32 + 4);
            canvas.get_fine(below.0, below.1).unwrap()
        };
        let idle = stacker_until(6, |e| e.y > 40.0 && !e.stack_lead());
        let lead = stacker_until(6, |e| e.stack_left() == Some(5));
        let (dark, lit) = (under_nose(&idle), under_nose(&lead));
        assert!(luminance(lit) > luminance(dark), "{dark:?} -> {lit:?}");
        assert!(contrast(dark, lit) >= 3.0, "{dark:?} -> {lit:?}");
    }
}

// 2. Every synergy held reads in the pause list.

#[test]
fn the_pause_list_names_every_held_synergy_in_both_layouts() {
    use crate::game::draw::synergy::SYNERGY_MARK;
    use crate::game::draw::{SYNERGY_LINE, build_rows, item_strip_y, synergy_cell};
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        let rows = build_rows(&layout);
        let list = Game::build_rect(area, rows);
        assert!(within(area, list));
        if layout.cargo.is_none() {
            // The list keeps its size, clear of the upright icon row.
            assert!(item_strip_y(area) - (list.y + list.h) >= 12);
        }
        for n in 1..=4 {
            let game = paused_with_synergies(n);
            let log = drawn(&game, &layout);
            let mut marks: Vec<Rect> = Vec::new();
            for s in game.held_synergies() {
                let name = log
                    .said
                    .iter()
                    .find(|l| l.text == s.name() && within(list, l.rect))
                    .unwrap_or_else(|| panic!("{n} held: {s:?} named in the list"));
                assert_eq!(name.color, sandbox_ui::widgets::GOLD);
                let sigil = log
                    .synergies
                    .iter()
                    .find(|(f, r)| *f == s && within(list, *r))
                    .map(|&(_, r)| r)
                    .unwrap_or_else(|| panic!("{n} held: {s:?} has its sigil"));
                assert_eq!((sigil.w, sigil.h), (SYNERGY_MARK, SYNERGY_MARK));
                // The name beside its own sigil, on its line.
                assert!(name.rect.x > sigil.x + sigil.w, "{s:?}");
                assert!(name.rect.y < sigil.y + sigil.h, "{s:?}");
                assert!(name.rect.y + name.rect.h > sigil.y, "{s:?}");
                marks.push(sigil);
                marks.push(name.rect);
            }
            for (i, a) in marks.iter().enumerate() {
                for b in &marks[i + 1..] {
                    assert!(!overlap(*a, *b), "{n} held: {a:?} {b:?}");
                }
            }
            // The newest item keeps a row under the synergies.
            let newest = Item::FusionCell.info().name;
            let item = log
                .said
                .iter()
                .find(|l| l.text == newest && within(list, l.rect))
                .unwrap_or_else(|| panic!("{n} held: the newest item"));
            assert!(marks.iter().all(|m| m.y + m.h <= item.rect.y), "{n}");
        }
        // The shared row's grid: four cells in two lines within one row,
        // each wide enough for FORK STORM.
        let cells: Vec<Rect> = (0..4).map(|i| synergy_cell(list, i).0).collect();
        assert_eq!(cells[2].y - cells[0].y, SYNERGY_LINE);
        assert!(cells[3].y + cells[3].h <= list.y + 10 + 26);
        let fork = pixelfont::text_size("FORK STORM", 1).0;
        let name_x = synergy_cell(list, 1).1.0;
        assert!(name_x + fork <= list.x + list.w - 4, "room for FORK STORM");
        assert!(synergy_cell(list, 0).1.0 + fork < cells[1].x);
    }
}

// 4. The last 8-bit marks, redrawn hi-bit.

#[test]
fn the_exit_beacon_and_shield_pips_are_ramp_art_in_budget() {
    use crate::sprites::hibit_cast::SHIELD_PIP;
    use crate::sprites::hibit_scene::EXIT_BEACON;
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    let k = RENDER_SCALE;
    let check = |art: RampSprite, inks: &ramp::Inks, size: (i32, i32), budget: usize| {
        assert_eq!(art.check(), Ok(()));
        assert_eq!(art.size(), (size.0 * k, size.1 * k));
        let symbols = art.symbols();
        assert!(symbols.len() <= budget, "{} colours", symbols.len());
        for s in symbols {
            let color = ink(s, inks).unwrap();
            assert!(ramp::is_ramp_step(color), "{color:?}");
            assert!(!reserved.contains(&color), "{color:?}");
        }
    };
    for frame in &EXIT_BEACON {
        check(
            RampSprite::new(frame),
            &scene_ramps::EXIT_BEACON,
            (16, 16),
            12,
        );
    }
    check(
        RampSprite::new(&SHIELD_PIP[0]),
        &cast_ramps::POD_SHIELD,
        (3, 7),
        6,
    );
    check(
        RampSprite::new(&SHIELD_PIP[1]),
        &cast_ramps::SHIELD_EMPTY,
        (3, 7),
        6,
    );
    // The beacon's core lamp is square (4 x 4 px lit, never round) and
    // its two frames differ only there: lit, then dim.
    let (on, off) = (
        RampSprite::new(&EXIT_BEACON[0]),
        RampSprite::new(&EXIT_BEACON[1]),
    );
    for y in 0..32 {
        for (x, (a, b)) in on.row(y).iter().zip(off.row(y)).enumerate() {
            if a != b {
                assert!((11..21).contains(&x) && (11..21).contains(&y), "({x}, {y})");
            }
        }
    }
    for y in 12..20 {
        let lamp = &on.row(y)[12..20];
        assert!(lamp.iter().all(|s| (b'd'..=b'h').contains(s)), "{y}");
    }
    // A lit pip stands well off a spent one by value (not colour alone).
    let face = |art: &RampSprite, inks: &ramp::Inks| ink(art.row(6)[2], inks).unwrap();
    let lit = face(&RampSprite::new(&SHIELD_PIP[0]), &cast_ramps::POD_SHIELD);
    let spent = face(&RampSprite::new(&SHIELD_PIP[1]), &cast_ramps::SHIELD_EMPTY);
    assert!(contrast(lit, spent) >= 4.5, "{lit:?} {spent:?}");
}

#[test]
fn the_ward_ring_is_drawn_on_the_fine_grid() {
    // Its rims are finer than a field px could draw: the ring lights some
    // fine pixels of a field px and not the others, its light rim inside
    // a darker keyline ring.
    let k = RENDER_SCALE;
    let area = Rect::new(0, 0, 60, 60);
    let mut canvas = Canvas::with_scale(60, 60, k);
    let back = ramp::DECK[3];
    canvas.fill_rect(area, back);
    canvas.reset_blended();
    draw_ward(&mut canvas, (60, 60), 22, area);
    assert!(canvas.blended() > 0 && canvas.blended() < 2_000);
    let split = (0..60).any(|y| {
        (0..60).any(|x| {
            let block: Vec<Rgb> = (0..4)
                .map(|i| canvas.get_fine(2 * x + i % 2, 2 * y + i / 2).unwrap())
                .collect();
            block.iter().any(|c| *c != block[0])
        })
    });
    assert!(split, "a fine ring");
    // Out along a row from the centre: the light rim, then the key.
    let at = |x| luminance(canvas.get_fine(x, 60).unwrap());
    assert!(at(60 + 21) > luminance(back), "the light rim");
    assert!(at(60 + 23) < luminance(back), "the dark key");
}

#[test]
fn the_danger_haze_fades_in_fine_dots_from_the_edge() {
    use crate::backdrop::{self, HAZE_W, haze_cover};
    use sandbox_ui::pixel::Dither;
    // Each band thinner than the one outside it, on the fine grid (dots
    // half a field px), mirrored on both sides.
    for level in [Dither::Quarter, Dither::Half, Dither::ThreeQuarters] {
        let cover = haze_cover(level);
        assert!(cover.windows(2).all(|w| w[1] < w[0]), "{level:?}");
    }
    let fury = palette::SKIES[3];
    let (color, _) = fury.haze.unwrap();
    let k = RENDER_SCALE;
    let area = Rect::new(0, 0, 240, 320);
    let mut canvas = Canvas::with_scale(240, 320, k);
    let skies = backdrop::Skies {
        now: fury,
        blend: None,
    };
    backdrop::draw_sky(&mut canvas, area, skies);
    let planet = palette::planet(Theme::Outpost);
    // In the jump (warp 1): no nebula and no planet over the edges.
    backdrop::draw(&mut canvas, area, (0.0, 1.0, 0), planet, skies, false);
    let (w, h) = canvas.fine_size();
    let band = HAZE_W * k / 3;
    let count = |x0: i32| {
        (x0..x0 + band)
            .flat_map(|x| (0..h).map(move |y| (x, y)))
            .filter(|&(x, y)| canvas.get_fine(x, y) == Some(color))
            .count()
    };
    let left: Vec<usize> = (0..3).map(|b| count(b * band)).collect();
    let right: Vec<usize> = (0..3).map(|b| count(w - (b + 1) * band)).collect();
    assert!(left.windows(2).all(|p| p[1] < p[0]), "{left:?}");
    let near = |a: usize, b: usize| a.abs_diff(b) * 20 <= a.max(b);
    assert!(
        left.iter().zip(&right).all(|(&a, &b)| near(a, b)),
        "{left:?} {right:?}"
    );
    // Dots, not field px blocks: a dotted fine pixel's neighbour in its
    // field px is clear.
    let dot = (0..h)
        .find(|&y| canvas.get_fine(0, y) == Some(color))
        .unwrap();
    assert_ne!(canvas.get_fine(1, dot), Some(color));
}

/// The held items that form `n` synergies (1 to 4, the most a ship can
/// hold: one gun's and the three item pairs), with a FUSION CELL newest.
pub(super) fn holding_synergies(n: usize) -> Vec<Item> {
    let mut held = vec![Item::NeedleRounds, Item::ThermiteTips, Item::ArcEmitter];
    let more = [Item::ShatterShells, Item::ReactivePlating, Item::PhaseShunt];
    held.truncate(if n == 1 { 1 } else { 3 });
    if n >= 3 {
        held.push(more[0]);
    }
    if n >= 4 {
        held.extend(&more[1..]);
    }
    held.push(Item::FusionCell);
    held
}

/// A RAY ship paused in a zone 5 fight holding `n` synergies.
pub(super) fn paused_with_synergies(n: usize) -> Game {
    let mut game = salvage(Family::Ray, &holding_synergies(n), &[]);
    game.field.leg = Leg::Waves;
    assert_eq!(game.held_synergies().len(), n);
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    game
}

/// One STACKER flown in over zone `zone`'s field (its kill fires back
/// from zone 3), stepped until `until` holds for it; the game, and the
/// stacker's steps of lead left then.
pub(super) fn stacker_until(zone: u32, until: impl Fn(&skyfire_core::Enemy) -> bool) -> Game {
    let mut game = deep(zone, 1);
    game.banners.live = None;
    game.field.script.clear();
    game.field.enemies.clear();
    game.field.bullets.clear();
    game.field
        .spawn(Wave::Stackers { x: 120.0, count: 1 }, None);
    for _ in 0..600 {
        game.field.ship.invulnerable = u32::MAX / 2;
        game.step(NOTHING);
        game.banners = Default::default();
        if let Some(stacker) = game.field.enemies.iter().find(|e| e.kind == Kind::Stacker)
            && until(stacker)
        {
            return game;
        }
    }
    panic!("the stacker never got there");
}

/// The lead's frames before and after: the STACKER coming in, its lead
/// early, mid and late, and its stack just fired; the pause list with
/// two, three and four synergies; the ward ring, the exit beacon, the
/// fury sky's haze and the free shield pips.
#[test]
fn round16_p6_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r16p6") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let coming = stacker_until(6, |e| e.y > 40.0);
        shot(&coming, "stacker-idle");
        for (label, left) in [("early", STACK_LEAD - 1), ("mid", 20), ("late", 6)] {
            let game = stacker_until(6, |e| e.stack_left() == Some(left));
            shot(&game, &format!("stacker-lead-{label}"));
        }
        let fired = stacker_until(6, |e| e.y >= 59.0 && !e.stack_lead());
        shot(&fired, "stacker-fired");
        shot(&super::round16_ui::late_field(), "late-field");
        for n in 1..=4 {
            shot(&paused_with_synergies(n), &format!("paused-synergies-{n}"));
        }
        // An elite gunship's ward, and the exit beacon at a salvage.
        let mut ward = salvage(Family::Ray, &[], &[]);
        ward.field
            .spawn_led(Wave::Gunship { x: 120.0 }, None, Some(Elite::Shielded));
        if let Some(e) = ward.field.enemies.last_mut() {
            (e.x, e.y) = (120.0, 120.0);
            e.ward = 10;
        }
        ward.steps = 0;
        ward.field.ship.x = 60.0;
        shot(&ward, "ward-exit");
        // The fury sky's haze, at the free shield pips' zone.
        let mut fury = playing();
        fury.banners.live = None;
        fury.field.stage = 21;
        fury.field.set_zone(SHIELD_ZONE);
        fury.field.leg = Leg::Waves;
        let mood = palette::mood(fury.field.difficulty());
        fury.sky = SkyChange {
            from: mood,
            to: mood,
            at: 0,
        };
        fury.field.free_shields = 1;
        fury.travel = 300.0;
        shot(&fury, "fury-haze-pips");
    }
}
