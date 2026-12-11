//! A small pilot for the attract demo: it steps out from under any drop
//! falling on it, otherwise lines up under the queen or the nearest
//! bottom bug and sprays when lined up. Pure: the same field and step
//! always give the same controls.

use super::{
    BOMB_W, FRect, Field, Held, MARGIN, QUEEN_SPEED, SHOT_SPEED, SPRAYER_W, SPRAYER_Y, WIDTH,
    bomb_rect,
};

/// A drop this far (px) above the sprayer, over it or this close beside
/// it, is one to step away from.
pub const DANGER_ABOVE: f32 = 110.0;
pub const DANGER_SIDE: f32 = 6.0;
/// The pilot sprays when its middle is this close (px) to the target's.
pub const AIM_TOLERANCE: f32 = 4.0;

/// The controls the pilot holds this step. `step` makes it hold fire one
/// step in eight, so the demo does not spray in lock step.
pub fn autopilot(field: &Field, step: u64) -> Held {
    if field.respawn > 0 {
        return Held::default();
    }
    let sprayer = field.sprayer();
    let middle = sprayer.middle();
    if let Some(dir) = dodge(field, sprayer) {
        return Held {
            left: dir < 0.0,
            right: dir > 0.0,
            fire: false,
        };
    }
    let Some(target) = target(field, middle) else {
        return Held::default();
    };
    let dx = target - middle;
    let lined_up = dx.abs() <= AIM_TOLERANCE;
    Held {
        left: dx < -AIM_TOLERANCE / 2.0,
        right: dx > AIM_TOLERANCE / 2.0,
        fire: lined_up && !step.is_multiple_of(8),
    }
}

/// Which way to step (-1 or +1) to get out from under a drop, if one is
/// coming down on the sprayer: towards the side with more room.
fn dodge(field: &Field, sprayer: FRect) -> Option<f32> {
    let reach = FRect::new(
        sprayer.x - DANGER_SIDE,
        SPRAYER_Y - DANGER_ABOVE,
        sprayer.w + 2.0 * DANGER_SIDE,
        DANGER_ABOVE,
    );
    let drop = field
        .bombs
        .iter()
        .map(bomb_rect)
        .filter(|b| b.overlaps(&reach))
        .max_by(|a, b| a.y.total_cmp(&b.y))?;
    let left_room = sprayer.x - MARGIN;
    let right_room = WIDTH - MARGIN - (sprayer.x + SPRAYER_W);
    // Away from the side the drop falls on; from one dead above, towards
    // the roomier side.
    let left_of = drop.middle() + BOMB_W / 2.0 < sprayer.middle();
    let right_of = drop.middle() - BOMB_W / 2.0 > sprayer.middle();
    let away = if left_of || (!right_of && left_room <= right_room) {
        1.0
    } else {
        -1.0
    };
    // Against a wall, the only way out is the other one.
    let room = if away < 0.0 { left_room } else { right_room };
    Some(if room < 2.0 { -away } else { away })
}

/// The x to line up under: where the queen will be when a shot gets to
/// her, or else the middle of the bottom bug nearest the sprayer.
fn target(field: &Field, middle: f32) -> Option<f32> {
    if let Some(queen) = field.queen {
        let rect = queen.rect();
        let flight = (SPRAYER_Y - rect.bottom()) / SHOT_SPEED;
        let ahead = rect.middle() + queen.dir * QUEEN_SPEED * flight;
        if (MARGIN..WIDTH - MARGIN).contains(&ahead) {
            return Some(ahead);
        }
    }
    let lowest = (0..super::COLUMNS).filter_map(|column| {
        field
            .creatures
            .iter()
            .filter(|c| c.alive && c.column == column)
            .max_by_key(|c| c.row)
            .map(|c| field.creature_rect(c).middle())
    });
    lowest.min_by(|a, b| (a - middle).abs().total_cmp(&(b - middle).abs()))
}
