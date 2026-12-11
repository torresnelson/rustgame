//! Round seventeen's screens (`plans/claude/skyfire-round17.md`, 2.6
//! and 2.7): the boss plate's armour time and lamp, phone text, the
//! tally, the beacon line and the map. Track B fills it in.

use super::round15_ui::at_gate;
use super::round16_ui::{deep, drawn, overlap, said, within};
use super::*;
use crate::game::draw::plate;
use crate::game::draw::{Size, Small};
use sandbox_ui::pixel::palette as master;
use skyfire_core::route::ZONE_LEGS;
use skyfire_core::{BossEnd, Tally, Tint};

/// A fight in zone `zone`, leg `leg`, its boss at its height.
pub(super) fn boss_fight(zone: u32, leg: u32) -> Game {
    let mut game = deep(zone, leg);
    game.field.ship.invulnerable = u32::MAX;
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.sway = 1;
    game.banners.live = None;
    game
}

/// The tally a zone boss's fall paid, fast and with no hit.
fn fell_tally() -> Tally {
    Tally {
        sector: 12,
        boss: 5_000,
        no_miss: 1_000,
        no_bomb: 1_000,
        chain: 40,
        chain_mul: 3,
        chain_bonus: 4_000,
        steps: 1_000,
        time_bonus: 3_250,
        no_hit: 10_000,
        ..Default::default()
    }
}

/// The tally an escape paid: 70 % of the boss.
fn escaped_tally() -> Tally {
    Tally {
        sector: 12,
        boss: 3_500,
        escaped: Some(7),
        ..Default::default()
    }
}

/// In zone 3's salvage, `tally` counted up in full.
fn tallied(tally: Tally) -> Game {
    let mut game = deep(3, 4);
    game.steps = 1_000;
    game.field.leg = Leg::Salvage;
    game.tally = Some((tally, game.steps.saturating_sub(TALLY_STEPS), None));
    game
}

/// Round seventeen phase 1's screens in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder.
#[test]
fn round17_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r17") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let zone = boss_fight(3, 4);
        shot(&zone, "boss");
        let mut out = boss_fight(3, 4);
        out.field.bomb();
        out.field.bullets.clear();
        shot(&out, "boss-lamp-out");
        for tint in [Tint::Ember, Tint::Gilt] {
            let mut champion = boss_fight(5, 4);
            champion.field.boss.as_mut().unwrap().crown(tint);
            shot(&champion, &format!("boss-{}", tint.name().to_lowercase()));
        }
        shot(&boss_fight(2, 2), "warden");
        shot(&tallied(fell_tally()), "tally");
        shot(&tallied(escaped_tally()), "tally-escaped");
        let mut escaped = deep(3, 4);
        escaped.steps = 1_000;
        escaped.field.leg = Leg::Salvage;
        escaped.boss_ends.push((
            BossEnd {
                escaped: true,
                share_tenths: 7,
                points: 3_500,
                x: 120.0,
                y: 52.0,
                ..Default::default()
            },
            990,
        ));
        put_banner(&mut escaped, "ESCAPED", 30);
        shot(&escaped, "escaped-banner");
        let mut fell = deep(3, 4);
        fell.steps = 1_000;
        fell.field.leg = Leg::Salvage;
        fell.boss_ends.push((
            BossEnd {
                fell: true,
                no_hit_bonus: 10_000,
                time_bonus: 3_250,
                share_tenths: 10,
                x: 120.0,
                y: 52.0,
                ..Default::default()
            },
            980,
        ));
        put_banner(&mut fell, "LEG CLEAR", 20);
        shot(&fell, "boss-fell");
    }
}

/// The plate's band on the field: its top to [`plate::PLATE_FOOT`].
fn plate_band(layout: &Layout) -> Rect {
    let area = layout.field_rect();
    Rect::new(area.x, area.y, area.w, plate::PLATE_FOOT + 1)
}

/// A zone boss's plate by hand: phase 2 of 3, the widest clock and
/// attack, `armour` steps of armour, its lamp `lit`.
fn zone_plate(armour: u32, lit: bool, champion: Option<Tint>) -> plate::Plate {
    plate::Plate {
        name: if champion.is_some() {
            plate::CHAMPION_WORD
        } else {
            "ZONE BOSS"
        },
        hp: (130, 240),
        clock: Some(599 * 60),
        warden: false,
        row: plate::Row::Phase {
            phase: 2,
            phases: 3,
            attack: "STREAM",
            breaking: false,
        },
        champion,
        armour: Some(armour),
        lamp: Some(lit),
    }
}

/// What `plate` draws on `layout`'s field.
fn plate_drawn(plate: &plate::Plate, layout: &Layout) -> draw::log::Log {
    let mut canvas = Canvas::with_scale(layout.size.0, layout.size.1, RENDER_SCALE);
    let area = layout.field_rect();
    draw::log::record(|| plate::draw_plate(&mut canvas, area, plate, 0))
}

/// CSS px per canvas px on a 390 x 844 phone.
fn css(layout: &Layout) -> f32 {
    (390.0 / layout.size.0.min(layout.size.1) as f32)
        .min(844.0 / layout.size.0.max(layout.size.1) as f32)
}

#[test]
fn armour_reads_in_whole_seconds_rounded_up() {
    assert_eq!(plate::armour_text(720), "ARMOUR 12S");
    assert_eq!(plate::armour_text(840), "ARMOUR 14S");
    assert_eq!(plate::armour_text(841), "ARMOUR 15S");
    assert_eq!(plate::armour_text(2_700), "ARMOUR 45S");
    assert!(sandbox_ui::pixel::text::drawable(&plate::armour_text(
        2_700
    )));
}

#[test]
fn a_zone_boss_plate_carries_its_armour_and_lamp() {
    let mut game = boss_fight(3, 4);
    let boss = game.field.boss.unwrap();
    let real = game.boss_plate().unwrap();
    assert_eq!(real.armour, Some(boss.armour_steps()));
    assert_eq!(real.lamp, Some(true));
    // A bomb puts the lamp out.
    assert!(game.field.bomb());
    assert_eq!(game.boss_plate().unwrap().lamp, Some(false));
    // A warden has neither: its plate stays the small one.
    let warden = boss_fight(2, 2).boss_plate().unwrap();
    assert!(warden.warden);
    assert_eq!((warden.armour, warden.lamp), (None, None));
}

#[test]
fn armour_and_lamp_fit_the_plate_without_overlaps_in_both_layouts() {
    let tints = [None, Some(Tint::Ember), Some(Tint::Quick), Some(Tint::Gilt)];
    for layout in [portrait(), landscape()] {
        let band = plate_band(&layout);
        let area = layout.field_rect();
        for champion in tints {
            // The longest armour (a GILT champion's 45 s; 3 digits to spare).
            for armour in [720, 2_700, 599 * 60] {
                for lit in [true, false] {
                    let plate = zone_plate(armour, lit, champion);
                    let log = plate_drawn(&plate, &layout);
                    // The word small, its time at 1.5x, feet on one line.
                    let word = said(&log, plate::ARMOUR_WORD).expect("armour");
                    let words = said(&log, &plate::armour_time(armour)).expect("time");
                    assert_eq!(word.size, Size::Small(Small::Label));
                    assert_eq!(words.size, Size::Mid);
                    assert!((word.rect.y + word.rect.h - words.rect.y - words.rect.h).abs() <= 1);
                    assert!(said(&log, plate.name).is_none(), "the name gives way");
                    let &(lamp, shown) = log.lamps.first().expect("the lamp");
                    assert_eq!(shown, lit);
                    let pip = *log.pips.first().expect("the pip");
                    let clock = said(&log, "9:59").expect("clock");
                    let (left, right) = plate::bar_span(&plate, area.w);
                    let bar = Rect::new(area.x + left, area.y + 3, right - left, 9);
                    // The zone boss's bar stays longer than a warden's.
                    assert!(bar.w > plate::WARDEN_BAR_W, "{bar:?}");
                    let mut rects = vec![
                        ("lamp", lamp),
                        ("pip", pip),
                        ("bar", bar),
                        ("armour", words.rect),
                    ];
                    rects.extend(log.said.iter().map(|s| (s.text.as_str(), s.rect)));
                    for (i, (a, ra)) in rects.iter().enumerate() {
                        assert!(within(band, *ra), "{a} {ra:?}");
                        for (b, rb) in &rects[i + 1..] {
                            if a != b && !(*a == "armour" && *b == words.text) {
                                assert!(!overlap(*ra, *rb), "{a} over {b}");
                            }
                        }
                    }
                    // The lamp stands left of the clock, apart from it.
                    assert!(lamp.x + lamp.w + plate::LAMP_GAP <= clock.rect.x);
                    // Small words at least 8 CSS px on a phone.
                    assert!(7.0 * css(&layout) >= 8.0);
                }
            }
        }
    }
}

#[test]
fn the_lamp_keeps_its_place_while_the_clock_is_off() {
    let layout = portrait();
    let mut plate = zone_plate(840, true, None);
    let on = plate_drawn(&plate, &layout).lamps[0].0;
    plate.clock = None;
    let off = plate_drawn(&plate, &layout).lamps[0].0;
    assert_eq!(on, off);
}

#[test]
fn the_tally_says_time_no_hit_and_no_phase_rows() {
    let game = tallied(fell_tally());
    let rows = game.tally_rows();
    let row = |name: &str| rows.iter().find(|r| r.0 == name).cloned();
    // A fight of 1 000 steps: 17 s.
    assert_eq!(row("TIME 17S").expect("TIME").1, "3250");
    assert_eq!(row(plate::NO_HIT_WORD).expect("NO-HIT").1, "10000");
    assert!(!rows.iter().any(|r| r.0.contains('/')), "{rows:?}");
    assert!(!rows.iter().any(|r| r.0.starts_with("ESCAPED")));
    // Nothing paid, nothing said.
    let plain = tallied(Tally {
        time_bonus: 0,
        no_hit: 0,
        ..fell_tally()
    });
    let rows = plain.tally_rows();
    assert!(
        !rows
            .iter()
            .any(|r| r.0.starts_with("TIME") || r.0 == plate::NO_HIT_WORD)
    );
}

#[test]
fn an_escape_tallies_its_share_first() {
    let game = tallied(escaped_tally());
    let rows = game.tally_rows();
    let first = rows.first().expect("a row");
    assert_eq!(first.0, format!("ESCAPED {}", plate::share_text(7)));
    assert_eq!(first.1, "3500");
    assert_eq!(plate::share_text(7), "70%");
    assert!(sandbox_ui::pixel::text::drawable(&first.0));
}

#[test]
fn every_tally_row_fits_its_box_in_both_layouts() {
    // Every row at once: the widest the tally gets.
    let full = Tally {
        escaped: Some(10),
        time_bonus: 4_500,
        no_hit: 80_000,
        steps: 59 * 60,
        boss: 999_999,
        ..fell_tally()
    };
    for tally in [fell_tally(), escaped_tally(), full] {
        let game = tallied(tally);
        let rows = game.tally_rows();
        for layout in [portrait(), landscape()] {
            let rect = Game::tally_rect(layout.field_rect(), rows.len());
            let log = drawn(&game, &layout);
            for (name, value, _) in &rows {
                let name = said(&log, name).expect("name drawn");
                let value = log
                    .said
                    .iter()
                    .find(|s| s.text == *value && s.rect.y == name.rect.y)
                    .expect("value drawn");
                assert!(within(rect, name.rect) && within(rect, value.rect));
                assert!(!overlap(name.rect, value.rect), "{}", name.text);
                assert!(sandbox_ui::pixel::text::drawable(&name.text));
            }
        }
    }
}

#[test]
fn the_escaped_banner_says_the_share_paid() {
    for (zone, leg) in [(3, 4), (2, 2)] {
        let mut game = deep(zone, leg);
        game.boss_ends.push((
            BossEnd {
                escaped: true,
                share_tenths: 7,
                ..Default::default()
            },
            0,
        ));
        let line = game.second_line("ESCAPED", None).expect("a line");
        assert_eq!(line, plate::escaped_line(7));
        assert_eq!(line, "70% PAID");
        assert!(sandbox_ui::pixel::text::drawable(line));
    }
    // Every share fits a banner at scale 2.
    for tenths in 0..=10 {
        let line = plate::escaped_line(tenths);
        assert!(pixelfont::text_size(line, 2).0 <= 240 - 16, "{line}");
    }
    // An escape with no end recorded says nothing was paid.
    let game = deep(3, 4);
    assert_eq!(
        game.second_line("ESCAPED", None),
        Some(plate::escaped_line(0))
    );
}

#[test]
fn a_zone_boss_phase_that_paid_nothing_pops_no_no_hit() {
    use skyfire_core::PhaseEnd;
    let clean = |bonus| PhaseEnd {
        phase: 1,
        no_hit: true,
        bonus,
        ..Default::default()
    };
    // Round seventeen: a zone boss's clean phase pays 0, and says nothing.
    assert_eq!(plate::pop_word(&clean(0)), None);
    let mut game = deep(3, 4);
    game.banners.phase_ended(&[clean(0)], 10);
    assert!(game.banners.phase_pops.is_empty());
    // A warden's paid one still pops.
    assert_eq!(
        plate::pop_word(&clean(1_000)).unwrap().0,
        plate::NO_HIT_WORD
    );
    game.banners.phase_ended(&[clean(1_000)], 10);
    assert_eq!(game.banners.phase_pops.len(), 1);
}

/// Zone `zone`'s boss in its last phase, climbing away: a real escape
/// through [`Game::step`], with the pilot `tenths` of it destroyed.
fn escaping_zone_boss(zone: u32, tenths: u32) -> Game {
    let mut game = boss_fight(zone, ZONE_LEGS);
    let boss = game.field.boss.as_mut().unwrap();
    boss.hp = boss.max_hp * (10 - tenths) / 10;
    boss.leaving = true;
    for _ in 0..2_000 {
        game.step(NOTHING);
        if game.field.boss.is_none() {
            break;
        }
    }
    assert!(game.field.boss.is_none(), "it got away");
    game
}

/// Gate panel `log`'s escape words and pay, and everything else it drew
/// (words and boxes), the panel and the frames round it left out.
fn escape_on_panel(log: &draw::log::Log, layout: &Layout) -> (Rect, Rect, Vec<(String, Rect)>) {
    let panel = lanes::on_canvas(lanes::panel(), layout);
    let i = log
        .said
        .iter()
        .position(|s| s.text.starts_with("ESCAPED "))
        .expect("the escape's words");
    let pay = &log.said[i + 1];
    assert!(pay.text.starts_with('+'), "{}", pay.text);
    let mut rest: Vec<(String, Rect)> = log
        .said
        .iter()
        .enumerate()
        .filter(|&(j, _)| j != i && j != i + 1)
        .map(|(_, s)| (s.text.clone(), s.rect))
        .collect();
    rest.extend(
        log.boxes
            .iter()
            .filter(|&&b| !within(b, panel))
            .map(|&b| ("box".to_string(), b)),
    );
    (log.said[i].rect, pay.rect, rest)
}

/// The escape's words and pay sit inside the panel's frame, apart, and
/// over nothing else the panel draws.
fn assert_escape_reads(game: &Game, layout: &Layout) {
    let log = drawn(game, layout);
    let (words, pay, rest) = escape_on_panel(&log, layout);
    let panel = lanes::on_canvas(lanes::panel(), layout);
    let inside = Rect::new(panel.x + 4, panel.y + 4, panel.w - 8, panel.h - 8);
    for rect in [words, pay] {
        assert!(within(inside, rect), "{rect:?} out of {inside:?}");
        for (what, other) in &rest {
            assert!(
                !overlap(rect, *other),
                "the escape {rect:?} covers {what} {other:?}"
            );
        }
    }
    assert!(words.x + words.w < pay.x, "a gap between words and pay");
}

/// Take the gate's first boon, arm, and choose DIVE.
fn boon_then_dive(game: &mut Game) {
    key(game, Key::Fire);
    game.steps += GATE_ARM_STEPS;
    key(game, Key::Right);
    key(game, Key::Fire);
}

#[test]
fn a_zone_boss_escape_reads_on_the_gate_panel_not_under_a_tally() {
    for zone in [1, 2, 3] {
        let mut game = escaping_zone_boss(zone, 7);
        assert_eq!(game.field.leg, Leg::Gate, "zone {zone}");
        assert!(game.at_gate().is_some());
        let (end, _) = *game.boss_ends.last().unwrap();
        assert!(end.escaped && end.share_tenths == 7, "{end:?}");
        assert!(end.points > 0);
        assert_eq!(game.gate_escape(), Some((7, end.points)));
        let pay = format!("+{}", end.points);
        for layout in [portrait(), landscape()] {
            // No tally box over the cards, all the time it would show.
            for _ in 0..3 {
                assert!(game.tally_rows().is_empty());
                let log = drawn(&game, &layout);
                assert!(said(&log, "ESCAPED 70%").is_some(), "zone {zone}");
                assert!(said(&log, &pay).is_some());
                assert_escape_reads(&game, &layout);
                game.step(NOTHING);
            }
        }
    }
}

#[test]
fn the_escape_line_keeps_to_the_note_row_on_every_gate_step() {
    for zone in [2, 3, 4] {
        let mut game = escaping_zone_boss(zone, 4);
        let rung = game.at_gate().unwrap().rung.is_some();
        for layout in [portrait(), landscape()] {
            assert_escape_reads(&game, &layout);
            // A rung's note waits for BANK's card.
            let log = drawn(&game, &layout);
            assert!(said(&log, draw::map::RUNG_NOTE).is_none());
        }
        // The boon taken, BANK and DIVE: a rung's note is back (it is
        // about BANK); with no rung the escape stays.
        key(&mut game, Key::Fire);
        game.steps += GATE_ARM_STEPS;
        for layout in [portrait(), landscape()] {
            let log = drawn(&game, &layout);
            if rung {
                assert!(said(&log, draw::map::RUNG_NOTE).is_some());
                assert!(!log.said.iter().any(|s| s.text.starts_with("ESCAPED")));
            } else {
                assert_escape_reads(&game, &layout);
            }
        }
        // DIVE: the fracture step, where a gate deals cards, says the
        // escape again.
        key(&mut game, Key::Right);
        key(&mut game, Key::Fire);
        if game.fracture_step() {
            game.steps += GATE_ARM_STEPS;
            for layout in [portrait(), landscape()] {
                assert_escape_reads(&game, &layout);
            }
        }
    }
}

#[test]
fn the_escape_line_on_bank_and_dive_keeps_clear() {
    // A gate with no rung, its boon taken: BANK and DIVE under the line.
    let mut game = escaping_zone_boss(3, 9);
    if game.at_gate().unwrap().rung.is_none() {
        key(&mut game, Key::Fire);
        game.steps += GATE_ARM_STEPS;
        for layout in [portrait(), landscape()] {
            assert_escape_reads(&game, &layout);
        }
    }
}

#[test]
fn every_escape_line_fits_the_panel() {
    for tenths in 0..=10 {
        for points in [0, 350, 99_999, 1_234_567, u64::from(u32::MAX)] {
            let (words, pay) = plate::gate_escape_words(tenths, points);
            assert!(sandbox_ui::pixel::text::drawable(&words));
            assert!(sandbox_ui::pixel::text::drawable(&pay));
            let small = pixelfont::text_size(&words, 1).0
                + draw::map::GATE_ESCAPE_GAP
                + pixelfont::text_size(&pay, 1).0;
            assert!(small <= draw::map::GATE_ESCAPE_W, "{words} {pay}");
        }
    }
    // Up to 90% and five digits of pay (escapes come in zones 1 and 2)
    // reads at scale 2.
    let (words, pay) = plate::gate_escape_words(9, 99_999);
    let big = pixelfont::text_size(&words, 2).0
        + 2 * draw::map::GATE_ESCAPE_GAP
        + pixelfont::text_size(&pay, 2).0;
    assert!(big <= draw::map::GATE_ESCAPE_W);
}

#[test]
fn a_fallen_zone_boss_says_nothing_at_the_gate() {
    let mut game = at_gate(3);
    game.boss_ends.push((
        BossEnd {
            fell: true,
            share_tenths: 10,
            points: 5_000,
            ..Default::default()
        },
        0,
    ));
    assert_eq!(game.gate_escape(), None);
    let log = drawn(&game, &portrait());
    assert!(!log.said.iter().any(|s| s.text.starts_with("ESCAPED")));
}

#[test]
fn an_escape_that_sets_a_new_best_loses_neither() {
    let mut game = boss_fight(3, ZONE_LEGS);
    game.old_best = game.field.score;
    let boss = game.field.boss.as_mut().unwrap();
    boss.hp = boss.max_hp * 3 / 10;
    boss.leaving = true;
    for _ in 0..2_000 {
        // The best is the score until the escape: its share's pay is
        // what passes it. (`playing` passed the empty best of a first
        // run, and the climb's points are no new best yet.)
        game.best = game.field.score;
        game.old_best = game.field.score;
        game.new_best = false;
        game.banners.clear();
        game.step(NOTHING);
        if game.field.boss.is_none() {
            break;
        }
    }
    assert_eq!(game.field.leg, Leg::Gate);
    assert!(game.new_best, "the share passed the best");
    // The gate says the escape ...
    assert_eq!(game.gate_escape().map(|e| e.0), Some(7));
    for layout in [portrait(), landscape()] {
        assert_escape_reads(&game, &layout);
    }
    // ... and NEW BEST waits under it for the next leg, then shows.
    assert!(
        game.held_banners.iter().any(|t| t == "NEW BEST"),
        "{:?} {:?} {:?}",
        game.held_banners,
        game.waiting(),
        game.banner()
    );
    boon_then_dive(&mut game);
    if game.fracture_step() {
        game.steps += GATE_ARM_STEPS;
        key(&mut game, Key::Fire);
    }
    assert_ne!(game.field.leg, Leg::Gate, "dived");
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..1_200 {
        game.step(NOTHING);
        if let Some(text) = game.banner()
            && seen.last().is_none_or(|t| t != text)
        {
            seen.push(text.to_string());
        }
    }
    // A record waits out a fight for the calm (round thirteen, D2 B):
    // through the next leg's waves it shows or still waits, never
    // dropped.
    let shown = seen.iter().any(|t| t == "NEW BEST");
    let waits = game.waiting().contains(&"NEW BEST");
    assert!(shown || waits, "{seen:?} {:?}", game.waiting());
    // The gate panel said the escape: the next zone's leg A does not
    // say it again as a banner.
    assert!(!seen.iter().any(|t| t == "ESCAPED"), "{seen:?}");
    assert!(!game.waiting().contains(&"ESCAPED"), "{:?}", game.waiting());
    let said: Vec<_> = game
        .banners
        .log
        .iter()
        .filter(|s| s.text == "NEW BEST")
        .collect();
    assert!(
        !said.is_empty() && said.iter().all(|s| !s.dropped),
        "{said:?}"
    );
}

/// A surge `warn` steps from its start (0: under way), `left` steps of
/// its window left, `pot` in its pot.
fn surge(warn: u32, left: u32, pot: u64) -> skyfire_core::Surge {
    skyfire_core::Surge {
        warn,
        left,
        pot,
        kills: (pot / 50) as u32,
    }
}

/// In zone 5's leg B, in waves; the surge is left to the test.
fn surging() -> Game {
    let mut game = deep(5, 2);
    game.field.leg = Leg::Waves;
    game.banners.live = None;
    game
}

/// What `game`'s surge layer draws on `layout` with `surge` up.
fn surge_drawn(game: &Game, layout: &Layout, surge: Option<skyfire_core::Surge>) -> draw::log::Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw::log::record(|| {
        game.draw_surge_band(&mut canvas, layout, surge);
        game.draw_surge(&mut canvas, layout, surge);
    })
}

/// The pixels of `color` on a canvas `draw` drew on.
fn count_color(layout: &Layout, color: Rgb, draw: impl FnOnce(&mut Canvas)) -> usize {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw(&mut canvas);
    let (w, h) = layout.size;
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.get(x, y) == Some(color))
        .count()
}

#[test]
fn the_surge_warning_lays_its_band_on_the_field_top() {
    let game = surging();
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        let log = surge_drawn(&game, &layout, Some(surge(30, 900, 0)));
        let band = *log.surge_bands.first().expect("the band");
        assert_eq!((band.x, band.y, band.w), (area.x, area.y, area.w));
        assert!(band.h <= plate::PLATE_FOOT, "{band:?}");
        assert!(log.said.is_empty(), "the banner says SURGE, not the band");
        // Under way: no band.
        let log = surge_drawn(&game, &layout, Some(surge(0, 900, 0)));
        assert!(log.surge_bands.is_empty());
    }
}

#[test]
fn the_surge_banner_wears_the_warning_plate_and_blink() {
    use crate::game::banners::{Expiry, Live, Message, Rank, SURGE_WORD};
    let mut game = surging();
    game.steps = 1_000;
    let message = Message::new(SURGE_WORD, Rank::Alert, Expiry::Steps(60), game.steps);
    game.banners.live = Some(Live {
        message,
        shown: game.steps - 20,
        held: 0,
        more: None,
    });
    // On, it says SURGE in white; it blinks as WARNING does (3 a
    // second at most: 10 steps on, 10 off).
    let mut on = 0;
    for _ in 0..20 {
        game.steps += 1;
        game.banners.live.as_mut().unwrap().shown += 1;
        let log = drawn(&game, &portrait());
        if let Some(word) = said(&log, SURGE_WORD) {
            assert_eq!(word.color, master::WHITE);
            on += 1;
        }
    }
    assert_eq!(on, 10);
}

#[test]
fn the_live_surge_strip_reads_time_and_pot_in_the_plate_row() {
    use crate::game::draw::surge::SURGE_NAME;
    let game = surging();
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        let row = Rect::new(area.x, area.y, area.w, plate::PLATE_FOOT);
        for pot in [0, 150, 99_999, 9_999_999] {
            for left in [900, 450, 1] {
                let log = surge_drawn(&game, &layout, Some(surge(0, left, pot)));
                let name = said(&log, SURGE_NAME).expect("name");
                let pot_words = said(&log, &format!("+{pot}")).expect("pot");
                assert_eq!(pot_words.color, GOLD);
                assert!(within(row, name.rect) && within(row, pot_words.rect));
                assert!(name.rect.x + name.rect.w < pot_words.rect.x);
            }
        }
        // Small words at least 8 CSS px on a phone.
        assert!(7.0 * css(&layout) >= 8.0);
    }
}

#[test]
fn the_surge_strip_drains_and_keeps_off_its_words() {
    use crate::game::draw::surge::{BAR_INKS, draw_strip};
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        let gold = |left| {
            count_color(&layout, BAR_INKS.0, |canvas| {
                draw_strip(canvas, area, surge(0, left, 99_999), 0)
            })
        };
        assert!(
            gold(900) > gold(450) && gold(450) > gold(1),
            "the bar drains"
        );
        // The bar's frame stops short of the pot.
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| draw_strip(&mut canvas, area, surge(0, 900, 99_999), 0));
        let pot = said(&log, "+99999").unwrap().rect;
        for x in pot.x - 1..pot.x + pot.w {
            for y in area.y + 3..area.y + 12 {
                assert_ne!(
                    canvas.get(x, y),
                    Some(master::SILVER),
                    "the bar runs into the pot"
                );
            }
        }
    }
}

#[test]
fn the_surge_strip_stands_under_a_boss_plate() {
    let game = boss_fight(5, 2);
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        let plate_words: Vec<Rect> = drawn(&game, &layout).said.iter().map(|s| s.rect).collect();
        let strip = surge_drawn(&game, &layout, Some(surge(0, 600, 300)));
        assert!(!strip.said.is_empty());
        for s in &strip.said {
            assert!(
                s.rect.y > area.y + plate::PLATE_FOOT,
                "{} {:?}",
                s.text,
                s.rect
            );
            for p in &plate_words {
                assert!(!overlap(s.rect, *p), "{} over the plate", s.text);
            }
        }
    }
}

#[test]
fn the_pot_pops_paid_or_lost_in_words() {
    use crate::game::banners::{SURGE_POP_STEPS, SurgePop};
    use crate::game::draw::surge::{POT_LOST, pop_words};
    use skyfire_core::SurgeEnd;
    let paid = SurgeEnd {
        pot: 1_500,
        lost: false,
    };
    let lost = SurgeEnd { pot: 0, lost: true };
    let pop = |end| SurgePop { end, step: 0 };
    assert_eq!(pop_words(&pop(paid)), ("SURGE +1500".to_string(), GOLD));
    assert_eq!(pop_words(&pop(lost)).0, POT_LOST);
    assert_ne!(pop_words(&pop(lost)).1, GOLD);
    for end in [paid, lost] {
        let mut game = surging();
        game.steps = 1_000;
        game.banners.surge_ended(&[end], game.steps - 10);
        let (words, _) = pop_words(&pop(end));
        for layout in [portrait(), landscape()] {
            let area = layout.field_rect();
            let log = surge_drawn(&game, &layout, None);
            let shown = said(&log, &words).expect("the pop");
            assert!(within(area, shown.rect));
            // Over the strip's row's foot, above the banner's row.
            assert!(shown.rect.y > area.y + 12);
            assert!(shown.rect.y + shown.rect.h < area.y + 96);
        }
        // Gone after its time.
        game.steps += SURGE_POP_STEPS;
        assert!(surge_drawn(&game, &portrait(), None).said.is_empty());
    }
    // Nothing of the surge at the gate.
    let mut gate = escaping_zone_boss(2, 5);
    gate.banners.surge_ended(&[lost], gate.steps);
    let log = surge_drawn(&gate, &portrait(), Some(surge(0, 10, 10)));
    assert!(log.said.is_empty() && log.surge_bands.is_empty());
}

/// At gate 3's fracture step after an escape, armed: the first gate
/// whose DIVE takes a card (`FRACTURE_GATE`).
fn gate_three_cards() -> Game {
    assert_eq!(skyfire_core::FRACTURE_GATE, 3);
    let mut game = escaping_zone_boss(3, 6);
    assert_eq!(game.at_gate().unwrap().number, 3);
    boon_then_dive(&mut game);
    assert!(game.fracture_step());
    game.steps += GATE_ARM_STEPS;
    game
}

#[test]
fn gate_three_fits_fracture_cards_in_both_layouts() {
    let game = gate_three_cards();
    let cards = game.fracture_offer();
    assert!(!cards.is_empty());
    for layout in [portrait(), landscape()] {
        let log = drawn(&game, &layout);
        let number = game.at_gate().unwrap().number;
        assert!(said(&log, &format!("GATE {number}")).is_some());
        for f in &cards {
            assert!(said(&log, f.name()).is_some(), "{f:?}");
        }
        let panel = lanes::on_canvas(lanes::panel(), &layout);
        // Every word over the panel is inside it, apart from the rest.
        let words: Vec<_> = log.said.iter().filter(|s| overlap(panel, s.rect)).collect();
        for s in &words {
            assert!(within(panel, s.rect), "{} {:?}", s.text, s.rect);
        }
        for (i, a) in words.iter().enumerate() {
            for b in &words[i + 1..] {
                assert!(!overlap(a.rect, b.rect), "{} over {}", a.text, b.text);
            }
        }
        for i in 0..cards.len() {
            let card = lanes::on_canvas(lanes::fracture_card(i), &layout);
            assert!(within(panel, card));
            assert!(!overlap(card, lanes::on_canvas(lanes::back_row(), &layout)));
        }
        assert_escape_reads(&game, &layout);
    }
}

/// Round seventeen phase 2's screens in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder.
#[test]
fn round17_p2_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r17p2") else {
        return;
    };
    use skyfire_core::SurgeEnd;
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str, surge: Option<skyfire_core::Surge>| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw_staged(&mut canvas, &layout, surge);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let gate = escaping_zone_boss(2, 7);
        shot(&gate, "gate-escaped", None);
        let gate3 = escaping_zone_boss(3, 7);
        shot(&gate3, "gate3-escaped", None);
        let mut cards = escaping_zone_boss(3, 7);
        key(&mut cards, Key::Fire);
        cards.steps += GATE_ARM_STEPS;
        shot(&cards, "gate3-escaped-cards", None);
        shot(&gate_three_cards(), "gate3-fracture", None);
        let mut warn = surging();
        warn.steps = 1_000;
        warn.banners.live = Some(crate::game::banners::Live {
            message: crate::game::banners::Message::new(
                crate::game::banners::SURGE_WORD,
                crate::game::banners::Rank::Alert,
                crate::game::banners::Expiry::Steps(60),
                980,
            ),
            shown: 980,
            held: 0,
            more: None,
        });
        shot(&warn, "surge-warning", Some(surge(25, 900, 0)));
        let live = surging();
        shot(&live, "surge-live", Some(surge(0, 520, 1_350)));
        shot(&boss_fight(5, 2), "surge-warden", Some(surge(0, 300, 900)));
        for (end, screen) in [
            (
                SurgeEnd {
                    pot: 2_250,
                    lost: false,
                },
                "surge-paid",
            ),
            (SurgeEnd { pot: 0, lost: true }, "surge-lost"),
        ] {
            let mut game = surging();
            game.steps = 1_000;
            game.banners.surge_ended(&[end], 990);
            shot(&game, screen, None);
        }
    }
}

/// A run started from the title and put on zone 4's leg A (the first
/// zone with surges), a plain fight, its waves under way `before` combat
/// steps short of the surge's warning; the ship out of reach.
fn zone_four_leg_a(before: u32) -> Game {
    use skyfire_core::surge::{SURGE_START, SURGE_WARN, SURGE_ZONE};
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game.field.set_zone(SURGE_ZONE);
    game.field.node = Node::Normal;
    game.field.next_node = Some(Node::Normal);
    game.field
        .start_stage(skyfire_core::zone_stage(SURGE_ZONE, 1));
    assert_eq!(game.field.leg, Leg::Waves);
    assert!(game.field.surges_here());
    game.field.ship.invulnerable = u32::MAX;
    game.field.sector_combat = SURGE_START - SURGE_WARN - before;
    game.banners.live = None;
    game.take_sounds();
    game
}

#[test]
fn a_zone_four_surge_warns_runs_and_pays_through_the_game() {
    let mut game = zone_four_leg_a(20);
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    let mut sounds: Vec<&str> = Vec::new();
    let mut shown = 0;
    let mut last: Option<String> = None;
    let mut band = false;
    let mut pop = None;
    for _ in 0..3_000 {
        game.step(fire);
        sounds.extend(game.take_sounds());
        let banner = game.banner().map(str::to_string);
        if banner.as_deref() == Some(crate::game::banners::SURGE_WORD) && banner != last {
            shown += 1;
        }
        last = banner;
        let surge = game.field.surge();
        if surge.is_some_and(|s| s.warn > 0) && !band {
            // The warning's band, under the SURGE banner, in both layouts.
            for layout in [portrait(), landscape()] {
                let log = drawn(&game, &layout);
                assert_eq!(log.surge_bands.len(), 1, "{layout:?}");
            }
            band = true;
        }
        if band && surge.is_none() {
            // The pot pops in words on the next draw.
            let end = *game.banners.surge_pops.last().expect("a pot pop");
            let (words, _) = draw::surge::pop_words(&end);
            for layout in [portrait(), landscape()] {
                assert!(said(&drawn(&game, &layout), &words).is_some(), "{words}");
            }
            pop = Some(end);
            for _ in 0..5 {
                game.step(fire);
                sounds.extend(game.take_sounds());
            }
            break;
        }
    }
    let pop = pop.expect("the surge warned and ended");
    assert_eq!(shown, 1, "SURGE shows once");
    let count = |name: &str| sounds.iter().filter(|&&s| s == name).count();
    assert_eq!(count("surge"), 1, "{sounds:?}");
    assert!(!pop.end.lost);
    assert!(pop.end.pot > 0, "the guns filled the pot");
    assert_eq!(count("surgeend"), 1, "{sounds:?}");
}

/// When [`flown_surge`] stops: 20 steps into the warning (25 left),
/// 400 into the window, or 20 after it closes.
#[derive(Clone, Copy, PartialEq)]
enum At {
    Warning,
    Live,
    End,
}

/// Zone 4 leg A's surge flown through `Game::step` with the guns on,
/// a ship lost `lose_at` steps into the window if asked, stopped `at`.
fn flown_surge(lose_at: Option<u32>, at: At) -> Game {
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    let mut game = zone_four_leg_a(20);
    let mut open = 0;
    for _ in 0..3_000 {
        // Out of reach again (a new ship comes with its own guard).
        game.field.ship.invulnerable = u32::MAX;
        game.step(fire);
        game.take_sounds();
        let surge = game.field.surge();
        if at == At::Warning && surge.is_some_and(|s| s.warn == 25) {
            return game;
        }
        if surge.is_some_and(|s| s.warn == 0) {
            open += 1;
            if Some(open) == lose_at {
                // A spare ship, so the run goes on after the loss.
                game.field.lives += 1;
                game.field.ship.invulnerable = 0;
                shoot_ship(&mut game);
            }
            if at == At::Live && open == 400 {
                return game;
            }
        }
        if open > 0 && surge.is_none() {
            for _ in 0..20 {
                game.step(fire);
            }
            return game;
        }
    }
    panic!("the surge never ended: {:?}", game.field.surge());
}

#[test]
fn a_ship_lost_in_a_flown_surge_loses_its_pot() {
    let end = flown_surge(Some(100), At::End);
    let pop = end.banners.surge_pops.last().expect("a pop");
    assert!(pop.end.lost && pop.end.pot == 0, "{pop:?}");
    let log = drawn(&end, &portrait());
    assert!(said(&log, draw::surge::POT_LOST).is_some());
}

/// Round seventeen phase 2's screens from real play (a surge flown
/// through `Game::step`, a zone boss's real escape), both layouts,
/// written only when `RUSTGAME_SHOTS` names a folder.
#[test]
fn round17_p2_play_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r17p2-play") else {
        return;
    };
    let warn = flown_surge(None, At::Warning);
    let live = flown_surge(None, At::Live);
    let paid = flown_surge(None, At::End);
    let lost = flown_surge(Some(100), At::End);
    let gate = escaping_zone_boss(4, 7);
    let cards = gate_three_cards();
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        for (game, screen) in [
            (&warn, "surge-warning"),
            (&live, "surge-live"),
            (&paid, "surge-paid"),
            (&lost, "surge-lost"),
            (&gate, "gate4-escaped"),
            (&cards, "gate3-fracture"),
        ] {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        }
    }
}

// Phase 3: readability and defects (2.6, 2.7).

/// A zone boss downed through the real step in zone `zone` (one hit
/// point a phase, the guns on), the ship sent low: the step it fell is
/// the game's last.
fn felled(zone: u32) -> Game {
    let mut game = deep(zone, ZONE_LEGS);
    game.field.ship.invulnerable = u32::MAX;
    game.field.start_boss();
    game.field.boss.as_mut().unwrap().y = skyfire_core::BOSS_Y;
    game.banners.live = None;
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    for _ in 0..3_000 {
        let Some(boss) = game.field.boss.as_mut() else {
            break;
        };
        boss.hp = boss.hp.min(1);
        game.field.ship.x = boss.x;
        game.step(fire);
    }
    assert!(game.field.boss.is_none(), "it fell");
    game.field.ship.x = 120.0;
    game.field.ship.y = 280.0;
    game
}

/// Round seventeen phase 3's screens in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder: a real fall's tally as its pods come
/// down, the beacon on the map, a champion over the boss.
#[test]
fn round17_p3_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r17p3") else {
        return;
    };
    use super::round16_ui::{beacon_map, lit};
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut fall = felled(3);
        for age in (0..160).step_by(10) {
            shot(&fall, &format!("fall-{age:03}"));
            for _ in 0..10 {
                fall.step(NOTHING);
            }
        }
        shot(&beacon_map(0).0, "map-beacon-may");
        shot(&beacon_map(1).0, "map-beacon-cursor");
        shot(&lit(beacon_map(0).0), "map-beacon-lit");
        let mut champion = boss_fight(5, 4);
        champion.field.boss.as_mut().unwrap().crown(Tint::Quick);
        shot(&champion, "boss-quick");
    }
}

/// The 1.5x lines (`Size::Mid`) in `log`.
fn mid_lines(log: &draw::log::Log) -> Vec<&draw::log::Said> {
    log.said.iter().filter(|l| l.size == Size::Mid).collect()
}

#[test]
fn text15_draws_each_font_pixel_as_a_three_by_three_fine_block() {
    use crate::game::draw::text15;
    assert_eq!(text15::size("CHAMPION"), (71, 11));
    assert_eq!(text15::size("14S"), (26, 11));
    for glyph in ['H', '%', '/', '+'] {
        let text = glyph.to_string();
        let mut canvas = Canvas::with_scale(24, 24, RENDER_SCALE);
        let area = Rect::new(0, 0, 24, 24);
        let rect = draw::log::record(|| {
            text15::label(&mut canvas, &text, (2, 3), master::WHITE, area);
        });
        let lit = (0..48)
            .flat_map(|y| (0..48).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get_fine(x, y) == Some(master::WHITE))
            .count();
        assert_eq!(lit, pixelfont::glyph_pixels(glyph).len() * 9, "{glyph}");
        // Every lit fine pixel within the box it says it drew.
        for y in 0..48 {
            for x in 0..48 {
                if canvas.get_fine(x, y) == Some(master::WHITE) {
                    let (lx, ly) = (x / RENDER_SCALE, y / RENDER_SCALE);
                    assert!(within(rect.said[0].rect, Rect::new(lx, ly, 1, 1)));
                }
            }
        }
    }
}

#[test]
fn choice_text_stands_at_1_5x_in_both_layouts() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    use super::round16_ui::{beacon_map, lit};
    let mut heights = Vec::new();
    for layout in [portrait(), landscape()] {
        let px = css(&layout);
        let map = drawn(&lit(beacon_map(1).0), &layout);
        let boss = drawn(&boss_fight(3, 4), &layout);
        for (log, text) in [
            (&map, plate::CHAMPION_WORD.to_string()),
            (&map, draw::map::BEACON_REWARD.to_string()),
            (
                &boss,
                plate::armour_time(boss_fight(3, 4).field.boss.unwrap().armour_steps()),
            ),
        ] {
            let line = mid_lines(log)
                .into_iter()
                .find(|l| l.text == text)
                .unwrap_or_else(|| panic!("{text} at 1.5x"));
            // 21 fine px of capitals: 10.5 canvas px.
            assert_eq!(line.rect.h, 11, "{text}");
            assert!(within(layout.field_rect(), line.rect), "{text}");
            heights.push((layout.size, text, 10.5 * px));
        }
    }
    for (size, text, css_px) in &heights {
        // Upright (390 CSS px wide) at least 14; sideways the canvas is
        // height-bound (336 px into 390), 12.2.
        let floor = if size.0 < size.1 { 14.0 } else { 12.0 };
        assert!(*css_px >= floor, "{size:?} {text}: {css_px:.1}");
    }
}

#[test]
fn the_beacon_pay_names_pod_scrap_and_no_hit_and_fits_the_foot() {
    use super::round16_ui::beacon_map;
    use crate::game::draw::map::BEACON_REWARD;
    for word in ["+1 POD", "X2", "SCRAP", "NO-HIT"] {
        assert!(BEACON_REWARD.contains(word), "{word}");
    }
    for cursor in [0, 1] {
        for layout in [portrait(), landscape()] {
            let (game, _) = beacon_map(cursor);
            let log = drawn(&game, &layout);
            let pay = said(&log, BEACON_REWARD).expect("the pay");
            assert_eq!(pay.size, Size::Mid);
            // Inside the panel's inner frame.
            let p = lanes::on_canvas(lanes::panel(), &layout);
            let inner = Rect::new(p.x + 3, p.y + 3, p.w - 6, p.h - 6);
            assert!(within(inner, pay.rect), "{:?} in {inner:?}", pay.rect);
            let mark = log
                .champions
                .iter()
                .find(|(m, _)| m.y < pay.rect.y + pay.rect.h && m.y + m.h > pay.rect.y)
                .expect("the mark leads it")
                .0;
            assert!(within(inner, mark) && mark.x + mark.w <= pay.rect.x);
            for line in log.said.iter().filter(|l| l.text != BEACON_REWARD) {
                assert!(!overlap(line.rect, pay.rect), "{} over the pay", line.text);
            }
        }
    }
}

#[test]
fn the_champion_tag_clears_the_gate_line_the_boss_and_the_plates() {
    use super::round16_ui::{beacon_map, lit};
    for layout in [portrait(), landscape()] {
        let game = lit(beacon_map(0).0);
        let log = drawn(&game, &layout);
        let tag = said(&log, plate::CHAMPION_WORD).expect("the tag");
        assert_eq!(tag.size, Size::Mid);
        let (x, y) = lanes::node_center(ZONE_LEGS, skyfire_core::MIDDLE);
        let icon = lanes::on_canvas(Rect::new(x - 16, y - 16, 32, 32), &layout);
        assert!(tag.rect.y + tag.rect.h <= icon.y, "{:?}", tag.rect);
        assert!(tag.rect.y >= layout.field.1 + lanes::GATE_LINE_Y + 8);
        for other in log.said.iter().filter(|l| l.text != tag.text) {
            assert!(
                !overlap(other.rect, tag.rect),
                "{} over the tag",
                other.text
            );
        }
        for (mark, _) in &log.champions {
            assert!(!overlap(*mark, tag.rect));
        }
    }
}

#[test]
fn map_links_stop_under_the_boss_name_on_every_seed() {
    let mut reached = 0;
    for seed in 1..=50 {
        for layout in [portrait(), landscape()] {
            let game = super::round15_ui::on_map_c(seed, 1 + (seed % 9) as u32);
            let name = game.map_boss_name(&layout);
            let log = drawn(&game, &layout);
            assert!(said(&log, game.field.map.boss.label(game.field.zone())).is_some());
            for link in &log.links {
                assert!(!overlap(*link, name), "seed {seed}: {link:?} in {name:?}");
            }
            let under = name.y + name.h + draw::map::LINK_CLEAR;
            if log.links.iter().any(|l| l.y == under) {
                reached += 1;
            }
        }
    }
    // The links still reach the name's foot.
    assert!(reached >= 90, "{reached}");
}

/// The banner's band and the tally's box as drawn in `log`: the box is
/// the one holding `row`'s name.
fn band_and_box(log: &draw::log::Log, row: &str) -> (Rect, Rect) {
    let band = *log.bands.first().expect("a band");
    let name = said(log, row).expect("a tally row").rect;
    // The smallest box round it (the field's frame holds it too).
    let tally = *log
        .boxes
        .iter()
        .filter(|b| within(**b, name))
        .min_by_key(|b| b.w * b.h)
        .expect("the tally box");
    (band, tally)
}

#[test]
fn a_two_line_plate_stands_whole_over_the_tally_box() {
    for layout in [portrait(), landscape()] {
        for (text, lines) in [("LEG CLEAR", 1), ("ESCAPED", 2)] {
            let mut game = tallied(fell_tally());
            put_banner(&mut game, text, 30);
            let log = drawn(&game, &layout);
            let (band, tally) = band_and_box(&log, "NO-HIT");
            // The box stands under the plate, never over its lines.
            assert!(tally.y >= band.y + band.h, "{text}: {band:?} {tally:?}");
            let words: Vec<&draw::log::Said> =
                log.said.iter().filter(|l| within(band, l.rect)).collect();
            assert_eq!(words.len(), lines, "{text}: {words:?}");
            for word in words {
                assert!(!overlap(word.rect, tally), "{}", word.text);
            }
            assert!(within(layout.field_rect(), tally));
            // A one-line plate leaves the box where it always stood.
            if lines == 1 {
                let field = layout.field_rect();
                assert_eq!(tally, Game::tally_rect(field, game.tally_rows().len()));
            }
        }
    }
}

/// Fine pixels inside `rect` (canvas px) where `a` and `b` differ.
fn differ_in(a: &Canvas, b: &Canvas, rect: Rect) -> usize {
    let k = a.scale();
    let mut n = 0;
    for y in rect.y * k..(rect.y + rect.h) * k {
        for x in rect.x * k..(rect.x + rect.w) * k {
            if a.get_fine(x, y) != b.get_fine(x, y) {
                n += 1;
            }
        }
    }
    n
}

/// `game` drawn with and then without its pods. The pods are moved off
/// the field's side, not taken away: their height is what says they
/// rest, and whether they rest decides how long the tally shows.
fn with_and_without_pods(game: &mut Game, layout: &Layout) -> (Canvas, Canvas) {
    let mut with = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut with, layout);
    let xs: Vec<f32> = game.field.pedestals.iter().map(|p| p.x).collect();
    for p in &mut game.field.pedestals {
        p.x = -1_000.0;
    }
    let mut bare = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut bare, layout);
    for (p, x) in game.field.pedestals.iter_mut().zip(xs) {
        p.x = x;
    }
    (with, bare)
}

#[test]
fn salvage_pods_pass_behind_the_plate_and_the_tally() {
    for layout in [portrait(), landscape()] {
        let mut game = felled(3);
        let mut crossed = 0;
        for _ in 0..TALLY_SHOW / 4 {
            let area = layout.field_rect();
            if let Some(board) = game.board(area) {
                let (with, bare) = with_and_without_pods(&mut game, &layout);
                let pods_in = game.field.pedestals.iter().any(|p| {
                    let (x, y) = layout.to_canvas((p.x, p.y));
                    overlap(Rect::new(x - 8, y - 12, 16, 30), board)
                });
                crossed += usize::from(pods_in);
                assert_eq!(differ_in(&bare, &with, board), 0, "{:?}", game.steps);
            }
            for _ in 0..4 {
                game.step(NOTHING);
            }
        }
        // The pods did come down across the plate or the box.
        assert!(crossed > 5, "{crossed}");
    }
}

#[test]
fn surge_shows_in_its_warning_when_a_ship_was_just_lost() {
    use crate::game::banners::SURGE_WORD;
    // Ships lost 2 to 20 steps before the warning: SURGE still shows
    // while its band is up, SHIP DOWN first.
    for lost_before in [2, 6, 12, 20] {
        let mut game = zone_four_leg_a(lost_before + 2);
        let fire = Held {
            fire: true,
            ..NOTHING
        };
        game.step(fire);
        game.step(fire);
        game.field.lives += 1;
        game.field.ship.invulnerable = 0;
        shoot_ship(&mut game);
        assert_eq!(game.banner(), Some("SHIP DOWN"), "{lost_before}");
        let mut shown = None;
        for _ in 0..200 {
            game.field.ship.invulnerable = u32::MAX;
            game.step(fire);
            if game.banner() == Some(SURGE_WORD) {
                shown = game.field.surge();
                break;
            }
        }
        let surge = shown.unwrap_or_else(|| panic!("{lost_before}: SURGE never showed"));
        assert!(surge.warn > 0, "{lost_before}: late, {surge:?}");
    }
}

#[test]
fn the_tally_ends_once_counted_and_its_pods_rest() {
    // A real zone boss fall in both layouts (phase 3's rule, phase 4's
    // hold): the box stays while its rows count up and hold or the pods
    // still fall, then goes, so the pods are never left resting under
    // it and the full count is up at least 0.75 s.
    for layout in [portrait(), landscape()] {
        let mut game = felled(3);
        let (tally, start, _) = game.tally.expect("a fall's tally");
        assert!(tally.time_bonus > 0 && tally.no_hit > 0, "{tally:?}");
        let area = layout.field_rect();
        let mut heard = game.take_sounds();
        let mut last_rows = Vec::new();
        let mut rested = None;
        let mut gone = None;
        for _ in 0..TALLY_SHOW + 30 {
            let age = game.steps - start;
            let resting = game.field.salvage_left().is_some();
            if resting && rested.is_none() {
                rested = Some(age);
            }
            match game.tally_age() {
                Some(_) => last_rows = game.tally_rows(),
                None if gone.is_none() => gone = Some(age),
                None => {}
            }
            if resting && age > TALLY_STEPS + TALLY_HOLD {
                // Counted and at rest: no box, and every pod draws,
                // clear of the plate.
                assert_eq!(game.tally_age(), None, "box at {age}");
                let plate = game.board(area);
                let (with, bare) = with_and_without_pods(&mut game, &layout);
                for p in &game.field.pedestals {
                    let (x, y) = layout.to_canvas((p.x, p.y));
                    let rect = Rect::new(x - 8, y - 12, 16, 30);
                    assert!(plate.is_none_or(|b| !overlap(b, rect)), "{age}");
                    assert!(differ_in(&bare, &with, rect) > 0, "pod at {age}");
                }
            }
            game.step(NOTHING);
            heard.extend(game.take_sounds());
        }
        let rested = rested.expect("the pods came to rest");
        let gone = gone.expect("the tally went");
        // It goes on the first step both hold, never later: here as the
        // pods land, with the full count up 0.75 s or more by then.
        let held = TALLY_STEPS + TALLY_HOLD + 1;
        assert_eq!(gone, rested.max(held), "rested at {rested}");
        assert_eq!(gone, rested, "the count and its hold end first");
        assert!(
            gone - TALLY_STEPS >= 45,
            "full count up {}",
            gone - TALLY_STEPS
        );
        // The last rows it showed were fully counted.
        let value = |name: &str| {
            let row = last_rows.iter().find(|(n, _, _)| n.starts_with(name));
            row.map(|(_, v, _)| v.clone())
        };
        assert_eq!(value("TIME"), Some(tally.time_bonus.to_string()));
        assert_eq!(value(plate::NO_HIT_WORD), Some(tally.no_hit.to_string()));
        let runs = heard.iter().filter(|&&s| s == "timebonus").count();
        assert_eq!(runs, 1, "{heard:?}");
    }
}

/// Round seventeen phase 3's merged screens in both layouts, written
/// only when `RUSTGAME_SHOTS` names a folder: a full build's boss plate
/// (`ARMOUR 14S`), a real fall until its tally goes, and SURGE right
/// after a ship is lost.
#[test]
fn round17_p3_merge_screenshots() {
    use crate::game::banners::SURGE_WORD;
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r17p3m") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        // A build of rank 30 meets a zone 6 boss: 30 s less 24 ranks of
        // 0.67 s, ARMOUR 14S.
        let mut built = deep(6, ZONE_LEGS);
        let passives: Vec<Item> = Item::ALL
            .into_iter()
            .filter(|i| i.info().slot == skyfire_core::Slot::Passive)
            .collect();
        for item in passives.iter().cycle() {
            if built.field.build_rank() >= 30 {
                break;
            }
            built.field.items.push(*item);
        }
        built.field.ship.invulnerable = u32::MAX;
        built.field.start_boss();
        let boss = built.field.boss.as_mut().unwrap();
        boss.y = skyfire_core::BOSS_Y;
        boss.sway = 1;
        built.banners.live = None;
        assert_eq!(plate::armour_time(boss.armour_steps()), "14S");
        shot(&built, "boss-armour-14s");
        // A real fall: the plate, the count, the pods, the box gone.
        let mut fall = felled(3);
        let (_, start, _) = fall.tally.unwrap();
        let mut gone = false;
        for _ in 0..TALLY_SHOW {
            let age = fall.steps - start;
            if age.is_multiple_of(30) || (!gone && fall.tally_age().is_none()) {
                shot(&fall, &format!("fall-{age:03}"));
            }
            gone |= fall.tally_age().is_none();
            fall.step(NOTHING);
        }
        // SURGE's warning right after a ship was lost.
        let mut surge = zone_four_leg_a(14);
        let fire = Held {
            fire: true,
            ..NOTHING
        };
        surge.step(fire);
        surge.step(fire);
        surge.field.lives += 1;
        surge.field.ship.invulnerable = 0;
        shoot_ship(&mut surge);
        for _ in 0..8 {
            surge.field.ship.invulnerable = u32::MAX;
            surge.step(fire);
        }
        shot(&surge, "ship-down");
        for _ in 0..200 {
            surge.field.ship.invulnerable = u32::MAX;
            surge.step(fire);
            if surge.banner() == Some(SURGE_WORD) {
                break;
            }
        }
        // The banner opens over a few steps and blinks: its first
        // frame, then the first with the word on.
        shot(&surge, "surge-after-loss-open");
        for _ in 0..40 {
            surge.step(fire);
            if said(&drawn(&surge, &layout), SURGE_WORD).is_some() {
                break;
            }
        }
        shot(&surge, "surge-after-loss");
        for _ in 0..30 {
            surge.step(fire);
        }
        shot(&surge, "surge-running");
    }
}

#[test]
fn the_readme_gives_the_danger_range_the_hud_shows() {
    use crate::game::draw::danger_color;
    use skyfire_core::{DANGER_MAX, LATE_LEVELS, late_level};
    let readme = include_str!("../../../../../README.md");
    // The README's lines are wrapped: read it as one line of words.
    let text = readme.split_whitespace().collect::<Vec<_>>().join(" ");
    let top = DANGER_MAX + LATE_LEVELS;
    let zones: Vec<String> = (1..=30)
        .filter(|&z| late_level(z) > late_level(z - 1))
        .map(|z| z.to_string())
        .collect();
    let (last, rest) = zones.split_last().unwrap();
    let joins = format!("at zones {} and {last}", rest.join(", "));
    for phrase in [
        format!("reads 0 to {DANGER_MAX}"),
        format!("green to 3, gold to 6, scarlet to {DANGER_MAX}"),
        joins,
        format!("up to {top} in magenta"),
    ] {
        assert!(text.contains(&phrase), "README lacks {phrase:?}");
    }
    // The colours the README names are the meter's.
    let colours = [
        (0, master::GREEN),
        (3, master::GREEN),
        (4, master::GOLD),
        (6, master::GOLD),
        (7, master::SCARLET),
        (DANGER_MAX, master::SCARLET),
        (DANGER_MAX + 1, master::MAGENTA),
        (top, master::MAGENTA),
    ];
    for (d, colour) in colours {
        assert_eq!(danger_color(d), colour, "{d}");
    }
    assert!(!text.contains("DANGER meter (0 to 10)"), "the old range");
}
