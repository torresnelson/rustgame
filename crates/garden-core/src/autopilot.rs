//! A simple pilot for the attract demo: it keeps the shooter low in the
//! patch, steps sideways away from anything coming at it (a segment, the
//! jumper or the dropper), and otherwise lines up under the lowest
//! segment and keeps shooting. It plays through the same [`Held`] a
//! player's finger gives (a target to steer to), so the demo shows the
//! game as it is played. Pure: the same field and step give the same
//! held input.

use crate::{FRect, Field, HEIGHT, Held, SHOOTER_H, SHOOTER_W, WIDTH, ZONE_TOP};

/// How far (px) to the side of the shooter a threat makes it step away.
pub const DANGER_SIDE: f32 = 20.0;
/// How far (px) above the shooter a threat makes it step away.
pub const DANGER_ABOVE: f32 = 30.0;
/// How far (px) the shooter steps aside from a threat.
pub const STEP_ASIDE: f32 = 36.0;
/// How far ahead (px) of a segment the pilot aims, the way it is going.
pub const LEAD: f32 = 6.0;
/// The pilot rides this far (px) above the bottom of the patch, so it
/// can slip up past a segment bouncing along the bottom row.
pub const RIDE: f32 = 14.0;

/// What the pilot holds this step.
pub fn autopilot(field: &Field, step: u64) -> Held {
    if field.respawn > 0 {
        return Held::default();
    }
    let me = field.shooter_rect();
    let (mx, _) = me.center();
    let low = HEIGHT - SHOOTER_H - RIDE;
    let reach = FRect::new(
        me.x - DANGER_SIDE,
        me.y - DANGER_ABOVE,
        me.w + 2.0 * DANGER_SIDE,
        me.h + DANGER_ABOVE + DANGER_SIDE,
    );
    let threat = threats(field)
        .filter(|t| t.overlaps(&reach))
        .min_by(|a, b| {
            let d = |r: &FRect| (r.center().0 - mx).abs() + (me.y - r.y).abs();
            d(a).total_cmp(&d(b))
        });
    let x = match threat {
        Some(t) => {
            let mut away = if t.center().0 < mx { 1.0 } else { -1.0 };
            let edge = me.x + away * STEP_ASIDE;
            if !(0.0..=WIDTH - SHOOTER_W).contains(&edge) {
                away = -away;
            }
            me.x + away * STEP_ASIDE
        }
        None => aim(field).map_or(me.x, |x| x - SHOOTER_W / 2.0),
    };
    // Below a threat in the patch it rides higher, else it keeps low.
    let y = match threat {
        Some(t) if t.y > me.y => ZONE_TOP,
        _ => low,
    };
    Held {
        fire: !step.is_multiple_of(24),
        target: Some((x.clamp(0.0, WIDTH - SHOOTER_W), y)),
        ..Held::default()
    }
}

/// Everything that hurts the shooter, by its hit box.
fn threats(field: &Field) -> impl Iterator<Item = FRect> + '_ {
    let segments = field
        .crawlers
        .iter()
        .flat_map(|c| (0..c.segments.len()).map(move |s| c.segment_rect(s)));
    segments
        .chain(field.jumper.map(|j| j.rect()))
        .chain(field.dropper.map(|d| d.rect()))
}

/// The middle (px) to stand under: a little ahead of the lowest segment
/// above the shooter, or the crosser or dropper when no segment is.
fn aim(field: &Field) -> Option<f32> {
    let me = field.shooter_rect();
    let lowest = field
        .crawlers
        .iter()
        .flat_map(|c| (0..c.segments.len()).map(move |s| (c.segment_rect(s), c.dir)))
        .filter(|(r, _)| r.bottom() <= me.y)
        .max_by(|a, b| a.0.y.total_cmp(&b.0.y));
    if let Some((rect, dir)) = lowest {
        return Some(rect.center().0 + dir as f32 * LEAD);
    }
    field
        .crosser
        .map(|c| c.rect().center().0)
        .or(field.dropper.map(|d| d.rect().center().0))
}
