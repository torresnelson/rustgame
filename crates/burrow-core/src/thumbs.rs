//! Touch controls as pure functions: a virtual 4-way thumbstick that
//! appears where the thumb lands, and a fire area. Each finger belongs to
//! the control it landed on (left of the split: the stick; right of it:
//! fire) and keeps it wherever it slides, so both thumbs work at once.

use crate::Dir;

/// A stick tilted less than this many pixels points nowhere, so a
/// resting thumb does not walk.
pub const STICK_DEAD: i32 = 8;
/// The stick's drawn reach, in pixels.
pub const STICK_RADIUS: i32 = 28;

/// The way a stick points from where the thumb landed (`start`) to where
/// it is (`at`): the longer axis wins, nothing inside the dead zone.
pub fn stick_dir(start: (i32, i32), at: (i32, i32)) -> Option<Dir> {
    let (dx, dy) = (at.0 - start.0, at.1 - start.1);
    if dx.abs().max(dy.abs()) < STICK_DEAD {
        return None;
    }
    Some(if dx.abs() >= dy.abs() {
        if dx > 0 { Dir::Right } else { Dir::Left }
    } else if dy > 0 {
        Dir::Down
    } else {
        Dir::Up
    })
}

/// What a finger works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    /// A stick from where the finger landed to where it is now.
    Stick { start: (i32, i32), at: (i32, i32) },
    /// Fires while held.
    Fire,
}

/// The fingers on the screen, oldest first, each with its control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thumbs<Id> {
    fingers: Vec<(Id, Control)>,
}

impl<Id> Default for Thumbs<Id> {
    fn default() -> Self {
        Self {
            fingers: Vec::new(),
        }
    }
}

impl<Id: Copy + PartialEq> Thumbs<Id> {
    /// A finger lands at `pos`: left of `split_x` it is a stick, else fire.
    pub fn press(&mut self, id: Id, pos: (i32, i32), split_x: i32) {
        self.release(id);
        let control = if pos.0 < split_x {
            Control::Stick {
                start: pos,
                at: pos,
            }
        } else {
            Control::Fire
        };
        self.fingers.push((id, control));
    }

    /// A finger moved; it keeps its control.
    pub fn slide(&mut self, id: Id, pos: (i32, i32)) {
        for (finger, control) in &mut self.fingers {
            if *finger == id
                && let Control::Stick { at, .. } = control
            {
                *at = pos;
            }
        }
    }

    pub fn release(&mut self, id: Id) {
        self.fingers.retain(|(finger, _)| *finger != id);
    }

    pub fn clear(&mut self) {
        self.fingers.clear();
    }

    /// The oldest stick, as (where it landed, where it is).
    pub fn stick(&self) -> Option<((i32, i32), (i32, i32))> {
        self.fingers.iter().find_map(|(_, control)| match *control {
            Control::Stick { start, at } => Some((start, at)),
            Control::Fire => None,
        })
    }

    /// The way the stick points, if any.
    pub fn dir(&self) -> Option<Dir> {
        self.stick().and_then(|(start, at)| stick_dir(start, at))
    }

    /// A finger is on fire.
    pub fn fire(&self) -> bool {
        self.fingers
            .iter()
            .any(|(_, control)| *control == Control::Fire)
    }
}
