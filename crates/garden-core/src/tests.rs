use super::*;

const NOTHING: Held = Held {
    left: false,
    right: false,
    up: false,
    down: false,
    fire: false,
    target: None,
};

const FIRE: Held = Held {
    fire: true,
    ..NOTHING
};

/// A field with no pots, no crawlers and no creatures due.
fn bare() -> Field {
    let mut field = Field::new(7);
    field.pots = Pots::default();
    field.crawlers.clear();
    field.jumper_timer = u32::MAX;
    field.dropper_timer = u32::MAX;
    field.crosser_timer = u32::MAX;
    field
}

/// A crawler of `len` segments laid out in a row, its head on `head`,
/// heading `dir`, the body trailing behind.
fn crawler(len: usize, head: Cell, dir: i32) -> Crawler {
    let segments = (0..len as i32)
        .map(|i| {
            let cell = (head.0 - dir * i, head.1);
            Segment { cell, prev: cell }
        })
        .collect();
    Crawler {
        segments,
        dir,
        vy: 1,
        diving: false,
        progress: 0.0,
    }
}

fn cells(crawler: &Crawler) -> Vec<Cell> {
    crawler.segments.iter().map(|s| s.cell).collect()
}

#[test]
fn a_crawler_steps_sideways_and_turns_down_at_an_edge() {
    let empty = Pots::default();
    let mut c = crawler(3, (COLUMNS - 2, 3), 1);
    c.advance(&empty);
    assert_eq!(c.head(), (COLUMNS - 1, 3));
    c.advance(&empty);
    assert_eq!(c.head(), (COLUMNS - 1, 4), "down a row at the edge");
    assert_eq!(c.dir, -1, "and turned round");
    c.advance(&empty);
    assert_eq!(c.head(), (COLUMNS - 2, 4));
    // The left edge works the same.
    let mut c = crawler(1, (0, 7), -1);
    c.advance(&empty);
    assert_eq!((c.head(), c.dir), ((0, 8), 1));
}

#[test]
fn a_pot_in_the_way_turns_it_down_and_round() {
    let mut pots = Pots::default();
    pots.set((10, 5), Some(Pot::WHOLE));
    let mut c = crawler(2, (9, 5), 1);
    c.advance(&pots);
    assert_eq!(cells(&c), [(9, 6), (9, 5)]);
    assert_eq!(c.dir, -1);
    c.advance(&pots);
    assert_eq!(cells(&c), [(8, 6), (9, 6)], "the body follows the head");
}

#[test]
fn the_body_follows_the_heads_path_exactly() {
    let mut field = bare();
    field.pots.set((12, 2), Some(Pot::WHOLE));
    let mut c = crawler(6, (8, 2), 1);
    let mut path = vec![c.head()];
    for _ in 0..30 {
        c.advance(&field.pots);
        path.push(c.head());
        for (i, segment) in c.segments.iter().enumerate() {
            if path.len() > i {
                assert_eq!(segment.cell, path[path.len() - 1 - i]);
            }
        }
    }
}

#[test]
fn a_blighted_pot_sends_it_diving_to_the_bottom() {
    let mut pots = Pots::default();
    pots.set(
        (6, 4),
        Some(Pot {
            hp: POT_HP,
            blighted: true,
        }),
    );
    // Pots below do not stop a dive.
    pots.set((5, 9), Some(Pot::WHOLE));
    let mut c = crawler(3, (5, 4), 1);
    c.advance(&pots);
    assert!(c.diving);
    assert_eq!(c.head(), (5, 5));
    let mut rows = vec![];
    while c.diving {
        c.advance(&pots);
        rows.push(c.head());
    }
    assert!(rows.iter().all(|&(x, _)| x == 5), "straight down: {rows:?}");
    assert_eq!(c.head().1, ROWS - 1);
    // At the bottom it goes on sideways, ready to bounce back up.
    let (x, y) = c.head();
    c.advance(&pots);
    assert_eq!(c.head().1, y);
    assert_ne!(c.head().0, x);
    assert_eq!(c.vy, -1);
}

#[test]
fn in_the_patch_it_bounces_between_the_bottom_and_the_zone_top() {
    let mut field = bare();
    // A few pots in the patch to turn on too.
    for cell in [(4, 26), (15, 28), (20, 25)] {
        field.pots.set(cell, Some(Pot::WHOLE));
    }
    let mut c = crawler(4, (3, ZONE_TOP_ROW - 3), 1);
    let mut reached = false;
    let mut rows = std::collections::BTreeSet::new();
    for _ in 0..2000 {
        c.advance(&field.pots);
        let (_, y) = c.head();
        reached |= y == ROWS - 1;
        if reached {
            assert!(y >= ZONE_TOP_ROW, "left the patch at row {y}");
            rows.insert(y);
        }
    }
    assert!(reached);
    assert!(rows.contains(&ZONE_TOP_ROW) && rows.contains(&(ROWS - 1)));
}

#[test]
fn a_crawler_comes_in_from_the_side() {
    let empty = Pots::default();
    let mut c = Crawler::entering(5, true, 0, 0);
    assert_eq!(c.head(), (0, 0));
    assert_eq!(c.segments[4].cell, (-4, 0), "the body trails off the field");
    for _ in 0..4 {
        c.advance(&empty);
    }
    assert!(c.segments.iter().all(|s| in_field(s.cell)));
    // From the right, a few cells out: it walks in, it does not turn.
    let mut c = Crawler::entering(1, false, 3, ZONE_TOP_ROW);
    assert_eq!(c.head(), (COLUMNS + 2, ZONE_TOP_ROW));
    for _ in 0..4 {
        c.advance(&empty);
    }
    assert_eq!(c.head(), (COLUMNS - 2, ZONE_TOP_ROW));
}

#[test]
fn the_segment_glides_between_cells() {
    let mut c = crawler(1, (4, 4), 1);
    c.advance(&Pots::default());
    c.progress = 0.5;
    assert_eq!(c.segment_pos(0), (4.5 * CELL, 4.0 * CELL));
}

#[test]
fn shooting_a_middle_segment_splits_the_crawler_in_two() {
    let mut field = bare();
    field.crawlers.push(crawler(5, (10, 5), 1));
    field.hit_segment(0, 2);
    assert_eq!(field.pots.get((8, 5)), Some(Pot::WHOLE));
    assert_eq!(field.score, BODY_POINTS);
    assert_eq!(field.crawlers.len(), 2);
    let (front, rear) = (&field.crawlers[0], &field.crawlers[1]);
    assert_eq!(cells(front), [(10, 5), (9, 5)]);
    assert_eq!(front.dir, 1);
    assert_eq!(cells(rear), [(7, 5), (6, 5)], "the rear has its own head");
    assert_eq!(rear.dir, 1, "the new head goes on the same way");
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::SegmentHit) && sounds.contains(&Sound::Split));
    // The new head meets the new pot, so it drops and turns.
    let mut rear = field.crawlers[1].clone();
    rear.advance(&field.pots);
    assert_eq!((rear.head(), rear.dir), ((7, 6), -1));
}

#[test]
fn shooting_the_head_makes_the_next_segment_the_head() {
    let mut field = bare();
    field.crawlers.push(crawler(4, (10, 5), -1));
    field.hit_segment(0, 0);
    assert_eq!(field.score, HEAD_POINTS);
    assert_eq!(field.crawlers.len(), 1);
    assert_eq!(field.crawlers[0].head(), (11, 5));
    assert_eq!(field.crawlers[0].dir, -1);
    assert!(!field.take_sounds().contains(&Sound::Split));
    // The tail leaves the rest as it was; the last one leaves nothing.
    field.hit_segment(0, 2);
    assert_eq!(cells(&field.crawlers[0]), [(11, 5), (12, 5)]);
    field.crawlers = vec![crawler(1, (3, 3), 1)];
    field.hit_segment(0, 0);
    assert!(field.crawlers.is_empty());
}

#[test]
fn a_split_just_after_a_turn_keeps_the_rear_heading_the_way_it_came() {
    let mut field = bare();
    // Head turned down at the right edge: (23, 6) <- (23, 5) <- (22, 5).
    let mut c = crawler(3, (COLUMNS - 1, 5), 1);
    c.advance(&field.pots);
    assert_eq!(cells(&c), [(23, 6), (23, 5), (22, 5)]);
    field.crawlers.push(c);
    field.hit_segment(0, 0);
    let rear = &field.crawlers[0];
    assert_eq!(rear.head(), (23, 5));
    assert_eq!(rear.dir, 1, "it was going right");
}

#[test]
fn a_hit_on_a_segment_already_on_a_pot_leaves_that_pot() {
    let mut field = bare();
    let worn = Pot {
        hp: 2,
        blighted: false,
    };
    field.pots.set((10, 5), Some(worn));
    field.crawlers.push(crawler(1, (10, 5), 1));
    field.hit_segment(0, 0);
    assert_eq!(field.pots.get((10, 5)), Some(worn));
}

/// A shot fired at `rect`'s middle from `gap` px below it.
fn shot_under(field: &mut Field, rect: FRect, gap: f32) {
    field.shot = Some((rect.center().0 - SHOT_W / 2.0, rect.bottom() + gap));
}

#[test]
fn a_shot_cannot_pass_through_a_pot_at_full_speed() {
    let cell = (12, 10);
    for tenth in 0..(SHOT_SPEED * 10.0) as i32 * 3 {
        let mut field = bare();
        field.pots.set(cell, Some(Pot::WHOLE));
        shot_under(&mut field, FRect::cell(cell), tenth as f32 / 10.0);
        for _ in 0..10 {
            field.move_shot();
        }
        assert_eq!(field.shot, None);
        assert_eq!(field.pots.get(cell).unwrap().hp, POT_HP - 1);
    }
}

#[test]
fn a_shot_cannot_pass_through_a_moving_segment_at_full_speed() {
    for tenth in 0..(SHOT_SPEED * 10.0) as i32 * 3 {
        let mut field = bare();
        field.wave = 99; // the fastest crawler
        // Crawlers dropping a row (moving down towards the shot) and
        // gliding sideways over its path.
        field.crawlers.push(crawler(1, (12, 10), 1));
        field.crawlers[0].progress = 0.95;
        let rect = field.crawlers[0].segment_rect(0);
        shot_under(&mut field, rect, tenth as f32 / 10.0);
        for _ in 0..10 {
            field.move_shot();
            field.move_crawlers();
            if field.shot.is_none() {
                break;
            }
        }
        assert_eq!(field.shot, None);
        assert_eq!(field.score, HEAD_POINTS, "gap {}", tenth as f32 / 10.0);
    }
}

#[test]
fn pots_take_four_hits_showing_each_stage() {
    let mut field = bare();
    let cell = (3, 3);
    field.pots.set(cell, Some(Pot::WHOLE));
    for hp in (1..POT_HP).rev() {
        field.hit_pot(cell);
        assert_eq!(field.pots.get(cell).unwrap().hp, hp);
        assert_eq!(field.take_sounds(), [Sound::PotHit]);
    }
    assert_eq!(field.score, 0);
    field.hit_pot(cell);
    assert_eq!(field.pots.get(cell), None);
    assert_eq!(field.take_sounds(), [Sound::PotCleared]);
    assert_eq!(field.score, POT_POINTS);
}

#[test]
fn shots_from_the_shooter_wear_a_pot_down() {
    let mut field = bare();
    field.crawlers.push(crawler(1, (0, 0), -1));
    let column = (field.shooter_rect().center().0 / CELL) as i32;
    let cell = (column, 15);
    field.pots.set(cell, Some(Pot::WHOLE));
    let mut shots = 0;
    for _ in 0..400 {
        field.crawlers[0] = crawler(1, (0, 0), -1); // parked out of the way
        field.step(FIRE);
        shots += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Shot)
            .count();
        if field.pots.get(cell).is_none() {
            break;
        }
    }
    assert_eq!(field.pots.get(cell), None);
    assert_eq!(shots, POT_HP as usize, "one shot a hit");
}

#[test]
fn only_one_shot_flies_at_a_time() {
    let mut field = bare();
    field.crawlers.push(crawler(1, (0, 0), -1));
    let mut most = 0;
    let mut fired = 0;
    for _ in 0..120 {
        field.crawlers[0] = crawler(1, (0, 0), -1);
        field.step(FIRE);
        most = most.max(usize::from(field.shot.is_some()));
        fired += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Shot)
            .count();
    }
    assert_eq!(most, 1);
    // 2 s of auto-fire: a shot takes 36 steps to the top, then a cooldown.
    let flight = (SHOOTER_START.1 / SHOT_SPEED).ceil() as usize + FIRE_COOLDOWN as usize;
    assert!(
        fired >= 120 / flight && fired <= 120 / flight + 1,
        "{fired}"
    );
}

#[test]
fn a_lost_life_restores_spoiled_pots_for_a_bonus() {
    let mut field = bare();
    field.crawlers.push(crawler(5, (4, 2), 1));
    let damaged = Pot {
        hp: 1,
        blighted: false,
    };
    let blighted = Pot {
        hp: POT_HP,
        blighted: true,
    };
    field.pots.set((1, 1), Some(damaged));
    field.pots.set((2, 2), Some(blighted));
    field.pots.set((3, 3), Some(Pot { hp: 2, ..blighted }));
    field.pots.set((4, 4), Some(Pot::WHOLE));
    assert_eq!(field.lose_life(), Event::LifeLost);
    let mut steps = 0;
    let mut restores = 0;
    while field.respawn > 0 {
        field.step(FIRE);
        steps += 1;
        restores += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Restore)
            .count();
    }
    assert_eq!(steps, RESPAWN_STEPS);
    assert_eq!(restores, 3);
    assert_eq!(field.score, 3 * RESTORE_POINTS);
    assert!(field.pots.iter().all(|(_, m)| m == Pot::WHOLE));
    assert_eq!(field.pots.count(), 4);
    // The crawler comes in again from the top at its length; the shooter
    // is back at the start.
    assert_eq!(field.crawlers.len(), 1);
    assert_eq!(field.crawlers[0].segments.len(), 5);
    assert_eq!(field.crawlers[0].head().1, 0);
    assert_eq!(field.shooter, SHOOTER_START);
}

#[test]
fn many_spoiled_pots_hold_the_shooter_back_until_restored() {
    let mut field = bare();
    field.crawlers.push(crawler(1, (4, 2), 1));
    let spoiled = 40;
    for i in 0..spoiled {
        let cell = (i % COLUMNS, 2 + i / COLUMNS);
        field.pots.set(
            cell,
            Some(Pot {
                hp: 1,
                blighted: true,
            }),
        );
    }
    field.lose_life();
    let mut steps = 0;
    while field.respawn > 0 {
        field.step(NOTHING);
        steps += 1;
    }
    assert_eq!(steps, spoiled as u32 * RESTORE_EVERY);
    assert_eq!(field.score, spoiled as u32 * RESTORE_POINTS);
}

#[test]
fn waves_get_faster_with_more_heads_up_to_caps() {
    assert_eq!(speed(0), SPEED_START);
    for wave in 0..40 {
        assert!(speed(wave + 1) >= speed(wave));
        assert!(speed(wave) <= SPEED_MAX);
        assert!(heads(wave) <= HEADS_MAX);
        assert!(trickle_gap(wave) >= TRICKLE_FLOOR);
        assert!(jumper_gap(wave) >= JUMPER_GAP_FLOOR);
        assert!(dropper_gap(wave) >= DROPPER_GAP_FLOOR);
        assert!(crosser_gap(wave) >= CROSSER_GAP_FLOOR);
    }
    assert_eq!(speed(1000), SPEED_MAX);
    assert_eq!(heads(1000), HEADS_MAX);
    assert!(speed(1) > speed(0));
    // The fastest crawler moves less than a third of a cell a step, far
    // slower than a shot, and the long crawler is never empty.
    const {
        assert!(SPEED_MAX * CELL < SHOT_SPEED / 2.0);
        assert!(SEGMENTS > HEADS_MAX as usize);
    }
}

#[test]
fn each_wave_brings_twelve_segments_with_more_single_heads() {
    let mut field = bare();
    for wave in 0..10 {
        field.wave = wave;
        field.start_wave();
        assert_eq!(field.segments(), SEGMENTS);
        assert_eq!(field.crawlers.len(), 1 + heads(wave) as usize);
        assert!(field.crawlers.iter().all(|c| c.head().1 == 0));
    }
}

#[test]
fn clearing_every_crawler_starts_a_faster_wave() {
    let mut field = bare();
    field.crawlers.push(crawler(1, (5, 5), 1));
    field.hit_segment(0, 0);
    assert_eq!(field.step(NOTHING), Event::WaveCleared);
    assert_eq!(field.wave, 1);
    assert_eq!(field.segments(), SEGMENTS);
    assert_eq!(field.crawlers.len(), 2);
    assert!(field.take_sounds().contains(&Sound::WaveClear));
    // The pots stay, including the one the segment left.
    assert!(field.pots.get((5, 5)).is_some());
}

#[test]
fn heads_trickle_in_once_the_bottom_is_reached() {
    let mut field = bare();
    field.crawlers.push(crawler(1, (5, ROWS - 2), 1));
    field.crawlers[0].vy = 1;
    for _ in 0..trickle_gap(0) {
        field.step(NOTHING);
    }
    assert_eq!(field.crawlers.len(), 1, "nothing before the bottom");
    // Off the right edge: down to the bottom row.
    field.crawlers[0] = crawler(1, (COLUMNS - 1, ROWS - 2), 1);
    field.shooter = (0.0, ZONE_TOP);
    let mut steps = 0;
    while !field.bottom_reached {
        field.step(NOTHING);
        steps += 1;
        assert!(steps < 60);
    }
    for _ in 0..trickle_gap(0) {
        field.shooter = (0.0, ZONE_TOP);
        field.step(NOTHING);
    }
    assert_eq!(field.crawlers.len(), 2);
    let new = &field.crawlers[1];
    assert_eq!(new.segments.len(), 1);
    assert!(new.head().1 >= ZONE_TOP_ROW);
    // Never more than the cap.
    field.crawlers = (0..CRAWLERS_MAX)
        .map(|i| crawler(1, (i as i32 * 2, 26), 1))
        .collect();
    for _ in 0..trickle_gap(0) * 3 {
        field.shooter = (0.0, ZONE_TOP);
        field.step(NOTHING);
        assert!(field.crawlers.len() <= CRAWLERS_MAX);
    }
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let play = |seed: u64| {
        let mut field = Field::new(seed);
        for i in 0..3000u32 {
            let held = Held {
                left: i % 200 < 70,
                right: i % 200 >= 130,
                up: i % 90 < 20,
                down: i % 90 >= 60,
                fire: i % 7 != 0,
                target: None,
            };
            if field.step(held) == Event::GameOver {
                break;
            }
        }
        format!("{field:?}")
    };
    assert_eq!(play(42), play(42));
    assert_ne!(play(42), play(43));
}

#[test]
fn the_first_pots_leave_the_top_row_and_the_shooter_clear() {
    for seed in 0..20 {
        let field = Field::new(seed);
        assert_eq!(field.pots.count(), START_POTS);
        assert!(field.pots.iter().all(|((_, y), _)| y > 0 && y < ROWS - 1));
        assert_eq!(field.pots.under(field.shooter_rect()).count(), 0);
    }
    let a: Vec<Cell> = Field::new(1).pots.iter().map(|(c, _)| c).collect();
    let b: Vec<Cell> = Field::new(2).pots.iter().map(|(c, _)| c).collect();
    assert_ne!(a, b);
}

#[test]
fn the_shooter_moves_in_the_patch_only() {
    let mut field = bare();
    field.crawlers.push(crawler(1, (0, 0), -1));
    let up = Held {
        up: true,
        left: true,
        ..NOTHING
    };
    for _ in 0..200 {
        field.move_shooter(up);
    }
    assert_eq!(field.shooter, (0.0, ZONE_TOP));
    let down = Held {
        down: true,
        right: true,
        ..NOTHING
    };
    let mut x = field.shooter.0;
    field.move_shooter(down);
    assert_eq!(field.shooter.0 - x, SHOOTER_SPEED);
    for _ in 0..200 {
        field.move_shooter(down);
    }
    assert_eq!(field.shooter, (WIDTH - SHOOTER_W, HEIGHT - SHOOTER_H));
    // A target pulls it at most `FOLLOW_SPEED` a step, and keys win.
    x = field.shooter.0;
    let target = Held {
        target: Some((0.0, HEIGHT)),
        ..NOTHING
    };
    field.move_shooter(target);
    assert_eq!(x - field.shooter.0, FOLLOW_SPEED);
    let x = field.shooter.0;
    field.move_shooter(Held {
        right: true,
        ..target
    });
    assert!(field.shooter.0 > x);
}

#[test]
fn pots_block_the_shooter_but_never_trap_it() {
    let mut field = bare();
    field.shooter = (5.0 * CELL, 27.0 * CELL);
    field.pots.set((7, 27), Some(Pot::WHOLE));
    let right = Held {
        right: true,
        ..NOTHING
    };
    for _ in 0..40 {
        field.move_shooter(right);
    }
    assert_eq!(field.shooter.0, 7.0 * CELL - SHOOTER_W, "stopped flush");
    // A pot planted on it does not hold it.
    field.pots.set((5, 27), Some(Pot::WHOLE));
    field.pots.set((6, 27), Some(Pot::WHOLE));
    let left = Held {
        left: true,
        ..NOTHING
    };
    let x = field.shooter.0;
    field.move_shooter(left);
    assert!(field.shooter.0 < x);
    // It fits a one-cell gap.
    let mut field = bare();
    field.pots.set((9, 26), Some(Pot::WHOLE));
    field.pots.set((11, 26), Some(Pot::WHOLE));
    field.shooter = (10.0 * CELL + 1.0, 28.0 * CELL);
    let up = Held {
        up: true,
        ..NOTHING
    };
    for _ in 0..40 {
        field.move_shooter(up);
    }
    assert_eq!(field.shooter.1, ZONE_TOP);
}

#[test]
fn a_segment_reaching_the_shooter_costs_a_life_and_the_last_ends_it() {
    let mut field = bare();
    let (x, y) = field.shooter;
    let cell = ((x / CELL) as i32, (y / CELL) as i32);
    field.crawlers.push(crawler(3, cell, 1));
    assert_eq!(field.step(NOTHING), Event::LifeLost);
    assert_eq!(field.lives, START_LIVES - 1);
    assert!(field.take_sounds().contains(&Sound::PlayerHit));
    assert!(field.respawn > 0);
    // Everything holds still meanwhile.
    let before = field.crawlers.clone();
    field.step(NOTHING);
    assert_eq!(field.crawlers, before);
    let mut field = bare();
    field.lives = 1;
    field.crawlers.push(crawler(3, cell, 1));
    assert_eq!(field.step(NOTHING), Event::GameOver);
    assert_eq!(field.lives, 0);
}

#[test]
fn a_graze_is_forgiven() {
    let mut field = bare();
    // A segment on cell (0, 0) overlapping the shooter's corner by 1 px,
    // then by 4 px.
    field.crawlers.push(crawler(1, (0, 0), 1));
    field.shooter = (CELL - 1.0, CELL - 1.0);
    assert!(!field.shooter_hurt());
    field.shooter = (CELL - 4.0, CELL - 4.0);
    assert!(field.shooter_hurt());
}

#[test]
fn the_jumper_bounces_in_the_patch_and_eats_pots() {
    let mut field = bare();
    field.crawlers.push(crawler(1, (0, 0), -1));
    for x in 0..COLUMNS {
        for y in ZONE_TOP_ROW..ROWS {
            field.pots.set((x, y), Some(Pot::WHOLE));
        }
    }
    let full = field.pots.count();
    field.shooter = (0.0, HEIGHT - SHOOTER_H);
    field.spawn_jumper();
    let mut bounces = 0;
    while let Some(jumper) = field.jumper {
        assert!(jumper.y >= ZONE_TOP && jumper.y <= HEIGHT - JUMPER_H);
        field.move_jumper();
        bounces += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Jumper)
            .count();
    }
    assert!(bounces >= 2, "it hops");
    let eaten = full - field.pots.count();
    assert!(eaten >= 5, "ate {eaten}");
}

#[test]
fn a_jumper_is_worth_more_the_closer_it_is_shot() {
    assert_eq!(jumper_points(10.0), JUMPER_POINTS[0]);
    assert_eq!(jumper_points(30.0), JUMPER_POINTS[1]);
    assert_eq!(jumper_points(100.0), JUMPER_POINTS[2]);
    let mut field = bare();
    let (x, y) = field.shooter;
    field.jumper = Some(Jumper {
        x: x - 3.0,
        y: y - 30.0,
        vx: 0.0,
        vy: 0.0,
        cell: (-1, -1),
    });
    let rect = field.jumper.unwrap().rect();
    shot_under(&mut field, rect, 0.0);
    field.move_shot();
    assert_eq!(field.jumper, None);
    assert_eq!(field.score, JUMPER_POINTS[1]);
    assert!(field.take_sounds().contains(&Sound::CreatureHit));
}

#[test]
fn the_dropper_comes_when_the_patch_is_bare_and_plants_pots() {
    let mut field = bare();
    field.crawlers.push(crawler(1, (0, 0), -1));
    field.dropper_timer = 1;
    field.step(NOTHING);
    assert_eq!(field.dropper, None, "not in the first wave");
    field.wave = DROPPER_FROM_WAVE;
    for x in 0..DROPPER_ZONE_MIN as i32 {
        field.pots.set((x * 2, ZONE_TOP_ROW), Some(Pot::WHOLE));
    }
    field.dropper_timer = 1;
    field.crawlers[0] = crawler(1, (0, 0), -1);
    field.step(NOTHING);
    assert_eq!(field.dropper, None, "the patch has enough");
    field.pots = Pots::default();
    field.dropper_timer = 1;
    field.crawlers[0] = crawler(1, (0, 0), -1);
    field.step(NOTHING);
    assert!(field.dropper.is_some());
    assert!(field.take_sounds().contains(&Sound::Dropper));
    let column = field.dropper.unwrap().column();
    while field.dropper.is_some() {
        field.move_dropper();
    }
    let planted: Vec<Cell> = field.pots.iter().map(|(c, _)| c).collect();
    assert!(!planted.is_empty());
    assert!(planted.iter().all(|&(x, y)| x == column && y < ROWS - 1));
}

#[test]
fn the_crosser_blights_the_pots_on_its_row() {
    let mut field = bare();
    field.wave = CROSSER_FROM_WAVE;
    field.spawn_crosser();
    let row = field.crosser.unwrap().row;
    assert!(CROSS_ROWS.contains(&row));
    for x in (0..COLUMNS).step_by(3) {
        field.pots.set((x, row), Some(Pot::WHOLE));
    }
    field.pots.set((1, row + 1), Some(Pot::WHOLE));
    field.take_sounds();
    while field.crosser.is_some() {
        field.move_crosser();
    }
    for (cell, pot) in field.pots.iter() {
        assert_eq!(pot.blighted, cell.1 == row, "{cell:?}");
    }
    let blights = field
        .take_sounds()
        .iter()
        .filter(|&&s| s == Sound::Blight)
        .count();
    assert_eq!(blights, COLUMNS as usize / 3);
}

#[test]
fn creatures_come_by_the_wave() {
    let count = |wave: u32| {
        let mut field = bare();
        field.wave = wave;
        field.jumper_timer = 1;
        field.dropper_timer = 1;
        field.crosser_timer = 1;
        let mut seen = (0, 0, 0);
        for _ in 0..6000 {
            field.crawlers = vec![crawler(1, (0, 0), -1)];
            field.shooter = (WIDTH - SHOOTER_W, ZONE_TOP);
            field.lives = 9;
            field.pots = Pots::default();
            if field.step(NOTHING) == Event::LifeLost {
                field.respawn = 0;
            }
            for sound in field.take_sounds() {
                match sound {
                    Sound::Jumper if field.jumper.is_some_and(|j| j.cell == (-1, -1)) => {
                        seen.0 += 1
                    }
                    Sound::Dropper => seen.1 += 1,
                    Sound::Crosser if field.crosser.is_some_and(|c| c.age == 0) => seen.2 += 1,
                    _ => {}
                }
            }
        }
        seen
    };
    let first = count(0);
    assert!(first.0 > 0 && first.1 == 0 && first.2 == 0, "{first:?}");
    let third = count(CROSSER_FROM_WAVE);
    assert!(third.0 > first.0 && third.1 > 0 && third.2 > 0, "{third:?}");
}

#[test]
fn an_extra_life_comes_every_few_thousand_points_up_to_a_cap() {
    let mut field = bare();
    field.crawlers.push(crawler(1, (0, 0), -1));
    field.score = EXTRA_LIFE_EVERY - 1;
    assert_eq!(field.check_extra_life(), Event::Nothing);
    field.score += 1;
    assert_eq!(field.check_extra_life(), Event::ExtraLife);
    assert_eq!(field.lives, START_LIVES + 1);
    assert_eq!(field.check_extra_life(), Event::Nothing, "once");
    field.lives = LIVES_MAX;
    field.score = 10 * EXTRA_LIFE_EVERY;
    field.check_extra_life();
    assert_eq!(field.lives, LIVES_MAX);
}

#[test]
fn a_drag_moves_the_shooter_by_the_fingers_motion() {
    let anchor = (100.0, 300.0);
    // The finger went down far from the shooter: no jump.
    assert_eq!(drag_target(anchor, (20, 40), (20, 40)), anchor);
    assert_eq!(
        drag_target(anchor, (20, 40), (35, 30)),
        (115.0, 300.0 - 10.0)
    );
    // Kept in the patch.
    assert_eq!(drag_target(anchor, (0, 0), (-500, -500)), (0.0, ZONE_TOP));
    assert_eq!(
        drag_target(anchor, (0, 0), (500, 500)),
        (WIDTH - SHOOTER_W, HEIGHT - SHOOTER_H)
    );
    // Past an edge the anchor moves along, so turning back moves at once.
    let rebased = drag_rebase(anchor, (0, 0), (-150, 0));
    assert_eq!(rebased, (150.0, 300.0));
    assert_eq!(drag_target(rebased, (0, 0), (-149, 0)), (1.0, 300.0));
    assert_eq!(drag_rebase(anchor, (0, 0), (10, 5)), anchor, "inside: kept");
}

#[test]
fn the_autopilot_scores_and_lasts_on_fixed_seeds() {
    for seed in [1_u64, 2, 3, 4] {
        let mut field = Field::new(seed);
        let mut steps = 0;
        while steps < 1_800 {
            let held = autopilot(&field, steps);
            if field.step(held) == Event::GameOver {
                break;
            }
            steps += 1;
        }
        assert!(field.score >= 300, "seed {seed}: scored {}", field.score);
        assert!(steps >= 900, "seed {seed}: over after {steps} steps");
    }
}

#[test]
fn the_autopilot_is_pure_and_rests_while_the_shooter_is_out() {
    let field = Field::new(9);
    assert_eq!(autopilot(&field, 5), autopilot(&field, 5));
    let mut out = Field::new(9);
    out.respawn = 10;
    assert_eq!(autopilot(&out, 5), Held::default());
}

#[test]
fn the_autopilot_steps_aside_from_a_dropper_above() {
    let mut field = Field::new(3);
    let me = field.shooter_rect();
    field.dropper = Some(Dropper {
        x: me.x - 4.0,
        y: me.y - 24.0,
        row: 0,
    });
    let target = autopilot(&field, 1).target.expect("a target");
    assert!(target.0 > me.x, "away to the right: {target:?}");
}
