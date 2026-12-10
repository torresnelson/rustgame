//! Round seventeen's screens (`plans/claude/skyfire-round17.md`, 2.6
//! and 2.7): the boss plate's armour time and lamp, phone text, the
//! tally, the beacon line and the map. Track B fills it in.

use super::round16_ui::{deep, drawn, overlap, said, within};
use super::*;
use crate::game::draw::plate;
use skyfire_core::{BossEnd, Tally, Tint};

/// A fight in zone `zone`, leg `leg`, its boss at its height.
fn boss_fight(zone: u32, leg: u32) -> Game {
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
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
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
                    let words = said(&log, &plate::armour_text(armour)).expect("armour");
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
    assert!(["70%", "7/10"].contains(&plate::share_text(7).as_str()));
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
        assert!(["70% PAID", "7/10 PAID"].contains(&line), "{line}");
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
