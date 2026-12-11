use super::*;

const FIRE: Held = Held {
    left: false,
    right: false,
    fire: true,
};
const NOTHING: Held = Held {
    left: false,
    right: false,
    fire: false,
};

/// A field that holds still: no march, no bombs, no queen, no hedges.
fn still() -> Field {
    let mut field = Field::new(7);
    field.hold = u32::MAX;
    field.hedges.clear();
    field
}

/// Leave only the creatures at these (column, row) alive.
fn only(field: &mut Field, keep: &[(usize, usize)]) {
    for c in &mut field.creatures {
        c.alive = keep.contains(&(c.column, c.row));
    }
}

fn creature(field: &Field, column: usize, row: usize) -> Creature {
    field.creatures[row * COLUMNS + column]
}

/// Put the sprayer right under the middle of `x`.
fn aim(field: &mut Field, x: f32) {
    field.sprayer_x = x - SPRAYER_W / 2.0;
}

/// Step with `held` until no shot is left (or a limit).
fn until_no_shots(field: &mut Field) -> Vec<Event> {
    let mut events = vec![field.step(FIRE)];
    for _ in 0..200 {
        if field.shots.is_empty() {
            return events;
        }
        events.push(field.step(NOTHING));
    }
    panic!("a shot never landed");
}

fn rightmost(field: &Field) -> f32 {
    field
        .alive_rects()
        .map(|r| r.x + r.w)
        .fold(f32::MIN, f32::max)
}

#[test]
fn the_formation_marches_sideways_one_beat_at_a_time() {
    let mut field = Field::new(1);
    field.hold = 0;
    field.bomb_timer = u32::MAX;
    field.queen_timer = u32::MAX;
    let start = field.origin;
    for _ in 1..field.beat_interval() {
        field.step(NOTHING);
    }
    assert_eq!(field.origin, start, "not before the beat");
    field.take_sounds();
    field.step(NOTHING);
    assert_eq!(field.origin, (start.0 + MARCH_DX, start.1));
    assert!(field.frame, "the sprites change frame");
    assert_eq!(field.take_sounds(), [Sound::March(0)]);
}

#[test]
fn the_march_notes_go_round_four() {
    let mut field = still();
    let notes: Vec<Sound> = (0..6)
        .flat_map(|_| {
            field.beat();
            field.take_sounds()
        })
        .collect();
    let expected = [0, 1, 2, 3, 0, 1].map(Sound::March);
    assert_eq!(notes, expected);
}

#[test]
fn the_formation_steps_down_and_turns_at_the_margin() {
    let mut field = still();
    let top = field.origin.1;
    let mut beats = 0;
    while field.origin.1 == top {
        let before = (field.origin.0, rightmost(&field));
        field.beat();
        beats += 1;
        assert!(rightmost(&field) <= WIDTH - MARGIN);
        if field.origin.1 != top {
            assert_eq!(field.origin.0, before.0, "down, not sideways");
            assert!(before.1 + MARCH_DX > WIDTH - MARGIN);
        }
        assert!(beats < 100, "never turned");
    }
    assert_eq!(field.origin.1, top + DROP_DY);
    assert_eq!(field.dir, -1.0);
    let x = field.origin.0;
    field.beat();
    assert_eq!(field.origin.0, x - MARCH_DX, "now marching left");
    // 32 px of room at 4 px a beat, then the drop.
    assert_eq!(beats, 9);
}

#[test]
fn a_thinner_formation_marches_further_before_turning() {
    let beats_to_turn = |field: &mut Field| {
        let mut beats = 0;
        while field.dir > 0.0 {
            field.beat();
            beats += 1;
        }
        beats
    };
    let mut whole = still();
    let mut thin = still();
    for c in &mut thin.creatures {
        c.alive = c.column < COLUMNS - 2;
    }
    assert_eq!(
        beats_to_turn(&mut thin),
        beats_to_turn(&mut whole) + (2.0 * COLUMN_GAP / MARCH_DX) as u32
    );
}

#[test]
fn fewer_creatures_march_faster() {
    let total = COLUMNS * ROWS;
    assert_eq!(beat_interval(total, 0), BEAT_START);
    assert_eq!(beat_interval(1, 0), BEAT_LAST);
    for alive in 2..=total {
        assert!(beat_interval(alive, 0) >= beat_interval(alive - 1, 0));
    }
    let mut field = still();
    let full = field.beat_interval();
    only(&mut field, &[(0, 0), (1, 1), (2, 2)]);
    assert!(field.beat_interval() < full / 4);
    // The last creature runs at 2 px a step, still slower than the sprayer.
    assert!(MARCH_DX / BEAT_LAST as f32 <= SPRAYER_SPEED);
}

#[test]
fn later_waves_start_lower_and_faster() {
    for wave in 1..=8 {
        assert!(formation_start(wave).1 >= formation_start(wave - 1).1);
        assert!(beat_interval(45, wave) <= beat_interval(45, wave - 1));
        assert!(bomb_speed(wave) >= bomb_speed(wave - 1));
        assert!(bomb_gap(wave) <= bomb_gap(wave - 1));
        assert!(max_bombs(wave) >= max_bombs(wave - 1));
    }
    assert_eq!(formation_start(1).1, FORMATION_TOP + WAVE_LOWER);
    assert_eq!(formation_start(50), formation_start(LOWER_WAVES));
    assert_eq!(beat_interval(45, 50), BEAT_FLOOR);
    assert_eq!(bomb_speed(50), BOMB_SPEED_MAX);
    // The lowest start still leaves room for the march: at least ten drops
    // before the bottom row reaches the sprayer.
    let bottom = formation_start(LOWER_WAVES).1 + (ROWS - 1) as f32 * ROW_GAP + CREATURE_H;
    assert!((SPRAYER_Y - bottom) / DROP_DY >= 10.0);
}

#[test]
fn a_shot_kills_the_lowest_creature_in_its_way_and_scores_its_kind() {
    let mut field = still();
    let blob = field.creature_rect(&creature(&field, 3, 4));
    aim(&mut field, blob.middle());
    let events = until_no_shots(&mut field);
    assert!(events.iter().all(|&e| e == Event::Nothing));
    assert!(!creature(&field, 3, 4).alive);
    assert!(creature(&field, 3, 3).alive, "the one behind lives");
    assert_eq!(field.score, Kind::Mite.points());
    assert_eq!(field.alive(), COLUMNS * ROWS - 1);
    assert_eq!(field.pops.len(), 1);
    assert!(field.take_sounds().contains(&Sound::Hit));

    // A bystander keeps the wave going.
    only(&mut field, &[(3, 0), (5, 4)]);
    field.score = 0;
    for _ in 0..FIRE_COOLDOWN {
        field.step(NOTHING);
    }
    until_no_shots(&mut field);
    assert!(!creature(&field, 3, 0).alive);
    assert_eq!(field.score, Kind::Wasp.points());
}

#[test]
fn a_shot_between_columns_passes_the_formation() {
    let mut field = still();
    let left = field.creature_rect(&creature(&field, 3, 4));
    aim(
        &mut field,
        left.x + left.w + (COLUMN_GAP - CREATURE_W) / 2.0,
    );
    until_no_shots(&mut field);
    assert_eq!(field.alive(), COLUMNS * ROWS);
}

#[test]
fn one_or_two_shots_at_a_time() {
    let mut field = still();
    field.sprayer_x = MARGIN; // left of the formation: nothing to hit
    let mut most = 0;
    let mut fired = 0;
    for _ in 0..240 {
        field.step(FIRE);
        most = most.max(field.shots.len());
        fired += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Shot)
            .count();
    }
    assert_eq!(most, MAX_SHOTS);
    // Each shot takes about 54 steps to leave the field, so the second
    // shot waits on the cooldown and the third on the first shot.
    assert!((6..=10).contains(&fired), "{fired} shots in 4 s");
    let mut field = still();
    field.sprayer_x = MARGIN;
    field.step(FIRE);
    field.step(FIRE);
    assert_eq!(field.shots.len(), 1, "the cooldown spaces shots");
}

#[test]
fn the_sprayer_moves_while_held_and_stays_on_the_field() {
    let mut field = still();
    let x = field.sprayer_x;
    let left = Held {
        left: true,
        ..NOTHING
    };
    field.step(left);
    assert_eq!(field.sprayer_x, x - SPRAYER_SPEED);
    for _ in 0..200 {
        field.step(left);
    }
    assert_eq!(field.sprayer_x, MARGIN);
    let both = Held {
        left: true,
        right: true,
        fire: false,
    };
    field.step(both);
    assert_eq!(field.sprayer_x, MARGIN);
    for _ in 0..200 {
        field.step(Held {
            right: true,
            ..NOTHING
        });
    }
    assert_eq!(field.sprayer_x, WIDTH - MARGIN - SPRAYER_W);
}

#[test]
fn shots_crumble_hedges_from_below() {
    let mut field = still();
    field.hedges = vec![Hedge::new(1)];
    let whole = field.hedges[0].count();
    let hedge = field.hedges[0].clone();
    aim(&mut field, hedge.cell_rect(4, 0).middle());
    until_no_shots(&mut field);
    let hit = &field.hedges[0];
    assert!(hit.count() < whole);
    assert_eq!(field.alive(), COLUMNS * ROWS, "the hedge took the shot");
    assert!(!hit.solid(4, HEDGE_ROWS - 1), "the bottom crumbles");
    assert!(hit.solid(4, 4), "not the top");
}

#[test]
fn bombs_crumble_hedges_from_above() {
    let mut field = still();
    field.hedges = vec![Hedge::new(0)];
    let whole = field.hedges[0].count();
    let x = field.hedges[0].cell_rect(11, 0).x;
    field.bombs.push(Missile {
        x: x - BOMB_W / 2.0,
        y: HEDGE_Y - 20.0,
    });
    for _ in 0..30 {
        field.step(NOTHING);
    }
    let hit = &field.hedges[0];
    assert!(field.bombs.is_empty());
    assert!(hit.count() < whole);
    assert!(!hit.solid(11, 0) && !hit.solid(10, 0), "the top crumbles");
    assert!(hit.solid(11, 6), "not the middle");
}

#[test]
fn creatures_eat_the_hedges_they_march_into() {
    let mut field = still();
    field.hedges = vec![Hedge::new(1)];
    let whole = field.hedges[0].count();
    // The bottom row just into the hedges' top; the next beat drops it
    // further in.
    field.origin.1 = HEDGE_Y - (ROWS - 1) as f32 * ROW_GAP - CREATURE_H + 4.0;
    field.origin.0 = MARGIN; // the next beat drops it after turning
    field.dir = -1.0;
    field.beat();
    assert!(field.hedges[0].count() < whole);
}

#[test]
fn nothing_passes_through_a_one_pixel_hedge() {
    // A hedge cut down to one row of pixels, met at every sub-pixel
    // offset, by shots from below and bombs from above.
    let row = 6;
    let thin = || {
        let mut hedge = Hedge::new(1);
        for (i, cell) in hedge.cells.iter_mut().enumerate() {
            *cell = i / HEDGE_COLUMNS == row;
        }
        hedge
    };
    for quarter in 0..(4.0 * SHOT_SPEED) as u32 {
        let mut field = still();
        field.hedges = vec![thin()];
        let line = field.hedges[0].cell_rect(10, row);
        field.shots.push(Missile {
            x: line.x,
            y: line.bottom() + 3.0 + quarter as f32 / 4.0,
        });
        for _ in 0..10 {
            field.step(NOTHING);
        }
        assert!(field.shots.is_empty(), "offset {quarter}/4");
        assert!(!field.hedges[0].solid(10, row), "offset {quarter}/4");
    }
    for quarter in 0..(4.0 * BOMB_SPEED_MAX) as u32 {
        let mut field = still();
        field.wave = 50; // the fastest bombs
        field.hedges = vec![thin()];
        let line = field.hedges[0].cell_rect(10, row);
        field.bombs.push(Missile {
            x: line.x,
            y: line.y - BOMB_H - 3.0 - quarter as f32 / 4.0,
        });
        for _ in 0..10 {
            field.step(NOTHING);
        }
        assert!(field.bombs.is_empty(), "offset {quarter}/4");
        assert!(!field.hedges[0].solid(10, row), "offset {quarter}/4");
    }
}

#[test]
fn no_shot_passes_through_a_creature() {
    for quarter in 0..(4.0 * SHOT_SPEED) as u32 {
        let mut field = still();
        only(&mut field, &[(4, 2), (4, 3)]);
        let low = field.creature_rect(&creature(&field, 4, 3));
        // Only the creature's last pixel column is in the shot's way.
        field.shots.push(Missile {
            x: low.x + low.w - 1.0,
            y: low.bottom() + 1.0 + quarter as f32 / 4.0,
        });
        for _ in 0..10 {
            field.step(NOTHING);
        }
        assert!(!creature(&field, 4, 3).alive, "offset {quarter}/4");
        assert!(creature(&field, 4, 2).alive, "offset {quarter}/4");
    }
}

#[test]
fn shooting_a_bomb_destroys_both() {
    let mut field = still();
    field.sprayer_x = MARGIN;
    let x = field.sprayer().middle();
    field.bombs.push(Missile {
        x: x - BOMB_W / 2.0,
        y: 100.0,
    });
    until_no_shots(&mut field);
    assert!(field.bombs.is_empty());
    assert_eq!(field.lives, START_LIVES);
    assert!(field.take_sounds().contains(&Sound::Hit));
}

#[test]
fn bombs_drop_from_the_lowest_creatures_and_fall() {
    let mut field = still();
    only(&mut field, &[(2, 0), (2, 1), (6, 3)]);
    for _ in 0..20 {
        field.drop_bomb();
    }
    let bottoms = [
        field.creature_rect(&creature(&field, 2, 1)).bottom(),
        field.creature_rect(&creature(&field, 6, 3)).bottom(),
    ];
    assert!(field.bombs.iter().all(|b| bottoms.contains(&b.y)));
    field.bombs.truncate(1);
    let y = field.bombs[0].y;
    field.step(NOTHING);
    assert!((field.bombs[0].y - y - bomb_speed(0)).abs() < 1e-4);
}

#[test]
fn bombs_come_more_often_in_later_waves() {
    let count = |wave: u32| {
        let mut field = Field::new(3);
        field.wave = wave;
        let mut dropped = 0;
        for _ in 0..3600 {
            field.bombard();
            dropped += field.bombs.len();
            field.bombs.clear();
        }
        dropped
    };
    let (first, fifth) = (count(0), count(5));
    // Every 48 to 72 steps against every 23 to 34.
    assert!((50..=75).contains(&first), "{first} bombs in a minute");
    assert!(fifth > first * 3 / 2, "{fifth} against {first}");
}

#[test]
fn a_new_wave_holds_still_before_it_marches_and_bombs() {
    let mut field = Field::new(5);
    let origin = field.origin;
    for _ in 0..WAVE_HOLD {
        field.step(NOTHING);
    }
    assert_eq!(field.origin, origin);
    assert!(field.bombs.is_empty());
    for _ in 0..BEAT_START + BOMB_GAP_START {
        field.step(NOTHING);
    }
    assert_ne!(field.origin, origin);
    assert!(!field.bombs.is_empty());
}

#[test]
fn a_bomb_on_the_sprayer_costs_a_life_and_a_new_sprayer_comes() {
    let mut field = still();
    field.sprayer_x = MARGIN;
    field.shots.push(Missile { x: 300.0, y: 200.0 });
    field.bombs.push(Missile {
        x: field.sprayer().middle(),
        y: SPRAYER_Y - 20.0,
    });
    let mut event = Event::Nothing;
    for _ in 0..20 {
        event = field.step(NOTHING);
        if event != Event::Nothing {
            break;
        }
    }
    assert_eq!(event, Event::SprayerHit);
    assert_eq!(field.lives, START_LIVES - 1);
    assert!(field.bombs.is_empty() && field.shots.is_empty());
    assert!(field.take_sounds().contains(&Sound::SprayerHit));
    // Everything holds still, the sprayer too, until the new one comes.
    let x = field.sprayer_x;
    for _ in 1..RESPAWN_STEPS {
        field.step(FIRE);
    }
    assert_eq!(field.sprayer_x, x);
    assert!(field.shots.is_empty());
    field.step(NOTHING);
    assert_eq!(field.respawn, 0);
    assert_eq!(field.sprayer_x, (WIDTH - SPRAYER_W) / 2.0);
}

#[test]
fn every_sub_pixel_bomb_on_the_sprayer_hits() {
    for quarter in 0..(4.0 * BOMB_SPEED_MAX) as u32 {
        let mut field = still();
        field.wave = 50;
        field.bombs.push(Missile {
            x: field.sprayer().x + SPRAYER_W - 1.0,
            y: SPRAYER_Y - BOMB_H - 1.0 - quarter as f32 / 4.0,
        });
        // At most 4.75 px away: hit on the first or second step.
        let first = field.step(NOTHING);
        let event = if first == Event::Nothing {
            field.step(NOTHING)
        } else {
            first
        };
        assert_eq!(event, Event::SprayerHit, "offset {quarter}/4");
    }
}

#[test]
fn the_last_sprayer_ends_the_game() {
    let mut field = still();
    field.lives = 1;
    field.bombs.push(Missile {
        x: field.sprayer().middle(),
        y: SPRAYER_Y - 2.0,
    });
    assert_eq!(field.step(NOTHING), Event::GameOver);
    assert_eq!(field.lives, 0);
}

#[test]
fn a_landing_ends_the_game_whatever_the_lives() {
    let mut field = still();
    let bottom = |f: &Field| f.alive_rects().map(|r| r.bottom()).fold(0.0, f32::max);
    // Drop until the bottom row is one drop from the sprayer.
    while bottom(&field) + DROP_DY <= SPRAYER_Y {
        field.origin.1 += DROP_DY;
    }
    assert_eq!(field.step(NOTHING), Event::Nothing);
    field.origin.1 += DROP_DY;
    assert_eq!(field.step(NOTHING), Event::GameOver);
    assert_eq!(field.lives, 0);

    // With the bottom rows shot away the rest can come lower.
    let mut field = still();
    only(&mut field, &[(0, 0)]);
    field.origin.1 = SPRAYER_Y - CREATURE_H - 1.0;
    assert_eq!(field.step(NOTHING), Event::Nothing);
}

#[test]
fn clearing_the_formation_brings_a_lower_wave_with_new_hedges() {
    let mut field = still();
    only(&mut field, &[(4, 4)]);
    field.hedges = vec![Hedge::new(0)];
    field.hedges[0].cells[0..40].fill(false);
    let target = field.creature_rect(&creature(&field, 4, 4));
    aim(&mut field, target.middle());
    let events = until_no_shots(&mut field);
    assert!(events.contains(&Event::WaveCleared), "{events:?}");
    assert_eq!(field.wave, 1);
    assert_eq!(field.alive(), COLUMNS * ROWS);
    assert_eq!(field.origin, formation_start(1));
    assert_eq!(field.hedges.len(), HEDGES);
    assert_eq!(field.hedges[0], Hedge::new(0));
    assert_eq!(field.hold, WAVE_HOLD);
    assert!(field.take_sounds().contains(&Sound::Wave));
}

#[test]
fn an_extra_life_comes_once_at_the_threshold() {
    let mut field = still();
    field.score = EXTRA_LIFE_SCORE - 10;
    let target = field.creature_rect(&creature(&field, 0, 4));
    aim(&mut field, target.middle());
    let events = until_no_shots(&mut field);
    assert!(events.contains(&Event::ExtraLife), "{events:?}");
    assert_eq!(field.lives, START_LIVES + 1);
    assert!(field.take_sounds().contains(&Sound::ExtraLife));
    for _ in 0..FIRE_COOLDOWN {
        field.step(NOTHING);
    }
    until_no_shots(&mut field);
    // The blob behind it.
    assert_eq!(field.score, EXTRA_LIFE_SCORE + 10);
    assert_eq!(field.lives, START_LIVES + 1, "only once");
}

#[test]
fn the_queen_crosses_and_pays_from_its_table() {
    let mut field = Field::new(9);
    field.hold = 0;
    field.bomb_timer = u32::MAX;
    field.hedges.clear();
    field.launch_queen();
    let queen = field.queen.expect("a queen");
    assert!(QUEEN_POINTS.contains(&queen.points));
    assert!(field.take_sounds().contains(&Sound::Queen));
    // It warbles as it goes, and leaves on the far side.
    let crossing = ((WIDTH + QUEEN_W) / QUEEN_SPEED).ceil() as u32 + 1;
    let mut warbles = 0;
    for _ in 0..crossing {
        field.step(NOTHING);
        warbles += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Queen)
            .count();
    }
    assert!(field.queen.is_none());
    assert!(warbles >= 10);

    let mut field = still();
    field.queen = Some(Queen {
        x: MARGIN,
        dir: 1.0,
        points: 150,
        age: 0,
    });
    field.sprayer_x = MARGIN + (QUEEN_W - SPRAYER_W) / 2.0;
    until_no_shots(&mut field);
    assert!(field.queen.is_none());
    assert_eq!(field.score, 150);
    assert_eq!(field.pops[0].points, Some(150));
    assert!(field.take_sounds().contains(&Sound::QueenHit));
}

#[test]
fn a_queen_comes_on_its_own_but_not_for_the_last_few() {
    let run = |keep: usize| {
        let mut field = Field::new(4);
        field.hold = 0;
        field.bomb_timer = u32::MAX;
        field.origin.1 = 0.0; // far from landing while it marches
        for (i, c) in field.creatures.iter_mut().enumerate() {
            c.alive = i < keep;
        }
        (0..QUEEN_GAP + QUEEN_JITTER + 1).any(|_| {
            field.step(NOTHING);
            field.queen.is_some()
        })
    };
    assert!(run(COLUMNS * ROWS));
    assert!(!run(QUEEN_MIN_LEFT - 1));
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let play = |seed: u64| {
        let mut field = Field::new(seed);
        for i in 0..2000u32 {
            let held = Held {
                left: (i / 50) % 3 == 0,
                right: (i / 50) % 3 == 1,
                fire: true,
            };
            if field.step(held) == Event::GameOver {
                break;
            }
        }
        (field.score, field.lives, field.alive(), field.bombs.clone())
    };
    assert_eq!(play(11), play(11));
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
fn the_autopilot_is_pure_and_rests_while_the_sprayer_is_out() {
    let field = Field::new(9);
    assert_eq!(autopilot(&field, 5), autopilot(&field, 5));
    let mut out = Field::new(9);
    out.respawn = 10;
    assert_eq!(autopilot(&out, 5), Held::default());
}

#[test]
fn the_autopilot_steps_out_from_under_a_drop() {
    let mut field = Field::new(3);
    let middle = field.sprayer().middle();
    field.bombs.push(Missile {
        x: middle - 6.0,
        y: SPRAYER_Y - 40.0,
    });
    let held = autopilot(&field, 1);
    assert!(held.right && !held.left && !held.fire, "{held:?}");
}
