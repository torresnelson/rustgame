//! Where the lane map and the gate stand on the field (round fifteen,
//! `plans/claude/ui/skyfire-round15.md`). The map is read bottom to top
//! like the flight: leg A at the foot, the zone boss at the top and the
//! gate above it; a lane is a column. The next leg's nodes are plates,
//! the touch targets; the gate's boons are rows, BANK and DIVE two
//! cards. Everything here is in field pixels (the field is 240 x 320),
//! so the screens draw the same in both layouts and at any render scale.

use super::{Game, Layout};
use sandbox_ui::Rect;
use skyfire_core::Tint;
use skyfire_core::route::{LANES, ZONE_LEGS};

/// The panel the map and the gate draw in: the field down to the foot's
/// status row (scrap and gun, field y 306 on), black, so the links never
/// read against a busy starfield.
pub const PANEL: (i32, i32, i32, i32) = (4, 4, 232, 302);
/// Each lane's centre (left, middle, right).
pub const LANE_X: [i32; LANES] = [44, 120, 196];
/// Each leg's row centre, A first (at the foot) to D (the boss).
pub const LEG_Y: [i32; ZONE_LEGS as usize] = [254, 190, 126, 62];
/// A choice's plate: an icon at scale 2 (32 px) over its name at scale
/// 1. 97 x 79 CSS px upright, 74 x 60 sideways; 12 px between plates.
pub const PLATE: (i32, i32) = (64, 52);
/// Any other node: its icon at scale 1 in a frame this big.
pub const NODE_BOX: i32 = 24;
/// The gate line (its number, a rung's name) at the map's top.
pub const GATE_LINE_Y: i32 = 22;
/// The foot: the cursor's name and danger, then the help.
pub const FOOT_Y: [i32; 2] = [276, 294];

/// The centre of the node at `leg` (1 is A) in `lane`.
pub fn node_center(leg: u32, lane: usize) -> (i32, i32) {
    let row = (leg.clamp(1, ZONE_LEGS) - 1) as usize;
    (LANE_X[lane.min(LANES - 1)], LEG_Y[row])
}

/// The plate of a choice at `leg` in `lane`.
pub fn plate(leg: u32, lane: usize) -> Rect {
    let (x, y) = node_center(leg, lane);
    let (w, h) = PLATE;
    Rect::new(x - w / 2, y - h / 2, w, h)
}

/// The small frame of any other node.
pub fn node_box(leg: u32, lane: usize) -> Rect {
    let (x, y) = node_center(leg, lane);
    Rect::new(x - NODE_BOX / 2, y - NODE_BOX / 2, NODE_BOX, NODE_BOX)
}

/// The panel in field pixels.
pub fn panel() -> Rect {
    let (x, y, w, h) = PANEL;
    Rect::new(x, y, w, h)
}

/// A field rect in canvas pixels.
pub fn on_canvas(rect: Rect, layout: &Layout) -> Rect {
    Rect::new(
        rect.x + layout.field.0,
        rect.y + layout.field.1,
        rect.w,
        rect.h,
    )
}

/// The gate's title (`GATE 2`), a rung's name (scale 3) and the note
/// under it.
pub const GATE_TITLE_Y: i32 = 20;
pub const RUNG_Y: i32 = 44;
pub const GATE_NOTE_Y: i32 = 66;
/// The boon rows: full width, this tall, from this row down, this far
/// apart. 341 x 73 CSS px upright, 260 x 56 sideways.
pub const BOON_ROW: (i32, i32, i32, i32) = (8, 82, 224, 48);
pub const BOON_PITCH: i32 = 56;
/// `TAKE ONE` under the boons.
pub const BOON_CALL_Y: i32 = 262;
/// The boon taken, said over BANK and DIVE.
pub const TOOK_Y: i32 = 84;
/// BANK and DIVE, left and right, inside the panel's frame, 8 px apart.
pub const CHOICE_CARDS: [(i32, i32, i32, i32); 2] = [(12, 96, 104, 120), (124, 96, 104, 120)];
/// The stakes in words under the cards (scale 2, 2 px apart), then the
/// next rung.
pub const STAKES_Y: [i32; 3] = [224, 240, 256];
pub const NEXT_RUNG_Y: i32 = 271;
/// The help at the panel's foot: its scale-2 line ends 8 px above the
/// panel's inner frame (round sixteen phase 2: at 296 the frame cut its
/// foot).
pub const HELP_Y: i32 = 286;

/// The fracture step (from `FRACTURE_GATE`, gate 3 since round
/// seventeen): the call over the cards, two full-width cards, the
/// multiplier line, then BACK.
/// Each card is 341 x 91 CSS px upright, 260 x 70 sideways, 8 px apart;
/// BACK 243 x 67 and 186 x 51.
pub const FRACTURE_CALL_Y: i32 = 84;
pub const FRACTURE_CARD: (i32, i32, i32, i32) = (8, 96, 224, 60);
pub const FRACTURE_PITCH: i32 = 68;
pub const FRACTURE_MUL_Y: i32 = 237;
pub const BACK_ROW: (i32, i32, i32, i32) = (40, 250, 160, 44);

/// Fracture card `index` (0 or 1).
pub fn fracture_card(index: usize) -> Rect {
    let (x, y, w, h) = FRACTURE_CARD;
    Rect::new(x, y + index.min(1) as i32 * FRACTURE_PITCH, w, h)
}

/// BACK, under the fracture cards: back to BANK and DIVE.
pub fn back_row() -> Rect {
    let (x, y, w, h) = BACK_ROW;
    Rect::new(x, y, w, h)
}

/// Boon row `index`.
pub fn boon_row(index: usize) -> Rect {
    let (x, y, w, h) = BOON_ROW;
    Rect::new(x, y + index as i32 * BOON_PITCH, w, h)
}

/// BANK (0) or DIVE (1).
pub fn choice_card(index: usize) -> Rect {
    let (x, y, w, h) = CHOICE_CARDS[index.min(1)];
    Rect::new(x, y, w, h)
}

/// The leg letter: A to D.
pub fn leg_letter(leg: u32) -> char {
    char::from(b'A' + (leg.clamp(1, ZONE_LEGS) - 1) as u8)
}

/// A zone and leg as the HUD and banners say it: `2-B`.
pub fn zone_leg(zone: u32, leg: u32) -> String {
    format!("{zone}-{}", leg_letter(leg))
}

/// Run leg `stage` (the records' count, zone 2's leg A is 5) as the
/// hangar and the LOG say it: `2-A`.
pub fn run_leg(stage: u32) -> String {
    zone_leg(skyfire_core::zone_of(stage), skyfire_core::leg_of(stage))
}

/// The boss challenge beacon (round sixteen phase 4, 2.7), on the map:
/// the champion mark in a beacon plate's top left corner; over the
/// zone boss the mark and `CHAMPION` (dim while it only may come,
/// bright once the beacon is lit or the cursor is on it); and, while a
/// beacon is a choice, the reward line in the help's place.
///
/// The mark's plate's offset from a beacon plate's top left.
pub const BEACON_MARK_IN: (i32, i32) = (4, 4);
/// The champion line over the zone boss's icon: its centre row.
pub const CHAMPION_ROW_Y: i32 = LEG_Y[ZONE_LEGS as usize - 1] - 16 - 7;

impl Game {
    /// The boss challenge beacon is lit this zone: its boss comes as a
    /// champion (`Field::beacon_lit`).
    pub fn beacon_lit(&self) -> bool {
        self.field.beacon_lit()
    }

    /// The tint this zone's champion wears: its own once it is up, and
    /// before it spawns the lit beacon's (`Field::champion_tint`); none
    /// while the beacon is unlit.
    pub fn champion_tint(&self) -> Option<Tint> {
        let crowned = self.field.boss.as_ref().and_then(|b| b.champion);
        crowned.or_else(|| self.field.champion_tint())
    }
}
