//! Drawing the hangar (`plans/claude/ui/skyfire-hangar.md`): the riveted
//! wall, the launch door with the heat beacons and the logo, the pinned
//! goal, the six bays (lit, shut, lighting up, NEW), the first launch's
//! BRIEFING board, the mode chip and its best, the launch rail with the
//! fighter and the LAUNCH plate; the six station panels; the game over's
//! HANGAR and FLY AGAIN plates.

use super::*;
use crate::game::draw::assist::{
    self, ASSIST_LINES_SIDEWAYS, ASSIST_LINES_UPRIGHT, ASSIST_NOTE, ASSIST_PLATE, DROP_ASK,
    NEW_RUN, RECORDS_SIDEWAYS, RECORDS_UPRIGHT, RESUME_CALL, RESUME_COST, SETUP_PLATE, SHIELD_ROW,
    SPEED_ROW, SURE, draw_assist_tag_scaled,
};
use crate::game::entry::{self, Entry, Status};
use crate::game::hangar::{self as rules, Light, Mode, Part, Station};
use crate::game::hub::{
    ASSIST_PAGE, Control, Focus, Fresh, HangarLayout, LOCKED_LINE, Lamp, NEW_PERIOD, Open,
    RATTLE_STEPS, Target,
};
use crate::game::lanes;
use crate::palette::scene_ramps;
use crate::sprites::hibit_scene::{
    CHART_ICON, DAILY_ICON, GOAL_FLAG, LOG_ICON, MEDAL_DISC, MEDAL_ICON, SETUP_ICON, WIN_MARK,
};
use sandbox_ui::pixel::banner::hazard;
use sandbox_ui::pixel::{Drift, Layer, Starfield};
use skyfire_core::Assist;
use skyfire_core::SeedCode;
use touch::Button;

/// The hangar's own art, for the sprite checks: name, frames, inks.
#[cfg(test)]
pub const ART: [(&str, &[&str], Inks); 9] = [
    ("MEDAL_ICON", &MEDAL_ICON, scene_ramps::MEDAL_METAL),
    ("MEDAL_ICON gold", &MEDAL_ICON, scene_ramps::MEDAL_GOLD),
    ("LOG_ICON", &LOG_ICON, scene_ramps::LOG_BARS),
    ("CHART_ICON", &CHART_ICON, scene_ramps::CHART_ROUTE),
    ("DAILY_ICON", &DAILY_ICON, scene_ramps::DAILY_PAGE),
    ("SETUP_ICON", &SETUP_ICON, scene_ramps::SETUP_SPEAKER),
    ("WIN_MARK", &WIN_MARK, scene_ramps::WIN_MARK),
    ("GOAL_FLAG", &GOAL_FLAG, scene_ramps::GOAL_FLAG),
    ("MEDAL_DISC", &MEDAL_DISC, scene_ramps::DISC_GOLD),
];

/// A bay's sign plate is this tall.
pub const SIGN_H: i32 = 20;
/// The first launch's tagline when no goal is pinned.
pub const TAGLINE: &str = "DEEP SPACE STRIKE";
/// The call under the rail: on a first launch, and after a stray tap.
pub const CALL_FIRST: &str = "TAP OR PRESS SPACE";
pub const CALL_LATER: &str = "TAP LAUNCH OR SPACE";
/// Upright, a DAILY best past this many points shows in thousands
/// (`123K`), so it fits a bay at scale 2.
pub const DAILY_DIGITS_MAX: u64 = 99_999;
/// The seed entry's words (round fourteen): what a code is, the action,
/// the status lines and the keys sideways.
/// The LOG's mark on a best from the rules before (rules round 10).
pub const OLD_MARK: &str = "R10";
pub const ENTRY_INTRO: &str = "SET A CODE";
pub const FLY_CODE: &str = "FLY CODE";
pub const CODE_OK: &str = "CODE OK";
pub const CODE_REFUSED: &str = "CODE REFUSED";
pub const CODE_WHY: &str = "A SYMBOL IS WRONG";
pub const ENTRY_UNUSED: &str = "NO 0, 1, I OR O";
pub const ENTRY_KEEPS: &str = "KEEPS NO BEST";
pub const ENTRY_KEYS: &str = "TYPE IT, OR ARROWS TO TURN  ENTER: FLY";
/// `KEY_HELP`'s bomb and pause line, split for the upright SETUP panel.
pub const KEY_HELP_SPLIT: [&str; 2] = ["B, K: BOMB", "P: PAUSE"];

/// A black-backed area the tests read text on (like a box).
fn note_box(rect: Rect) {
    #[cfg(test)]
    log::with(|log| log.boxes.push(rect));
    #[cfg(not(test))]
    let _ = rect;
}

/// The whole canvas.
fn whole(layout: &Layout) -> Rect {
    Rect::new(0, 0, layout.size.0, layout.size.1)
}

/// Small cells in a row from `(x, y)`: `lit` of `count` lit in `on`
/// (a white top line), the rest hollow (`draw_cell`'s dim rim).
fn pips(canvas: &mut Canvas, (x, y): (i32, i32), count: u32, lit: u32, on: Rgb, size: (i32, i32)) {
    for i in 0..count as i32 {
        let cell = Rect::new(x + i * (size.0 + 2), y, size.0, size.1);
        let fill = ((i as u32) < lit).then_some((on, master::WHITE));
        draw_cell(canvas, cell, fill);
    }
}

/// The width of `count` pips of `size`.
fn pips_w(count: u32, size: (i32, i32)) -> i32 {
    count as i32 * (size.0 + 2) - 2
}

/// The keyboard focus: a 2 px white ring 2 px outside `rect`.
fn focus_ring(canvas: &mut Canvas, rect: Rect) {
    let ring = Rect::new(rect.x - 4, rect.y - 4, rect.w + 8, rect.h + 8);
    canvas.outline(ring, master::WHITE, 2);
    #[cfg(test)]
    log::with(|log| log.frames.push((ring, 2)));
}

/// A NEW tag at `tag`'s top left, letters at `scale`.
fn new_tag(canvas: &mut Canvas, (x, y): (i32, i32), scale: i32) -> Rect {
    let (tw, th) = pixelfont::text_size("NEW", scale);
    let tag = Rect::new(x, y, tw + 2 * scale + 2, th + 2 * scale + 2);
    canvas.fill_rect(
        Rect::new(tag.x - 1, tag.y - 1, tag.w + 2, tag.h + 2),
        master::BLACK,
    );
    canvas.fill_rect(tag, GOLD);
    canvas.fill_rect(Rect::new(tag.x, tag.y, tag.w, 1), master::CREAM);
    // Black on gold (11.8:1): logged as on a box so the tests read it.
    let size = if scale == 1 {
        Size::Small(Small::New)
    } else {
        Size::Scale(scale)
    };
    let at = (tag.x + scale + 1, tag.y + scale + 1);
    let rect = widgets::label(canvas, "NEW", at, master::BLACK, scale);
    #[cfg(test)]
    log::with(|log| {
        log.said.push(log::Said {
            text: "NEW".to_string(),
            size,
            color: master::BLACK,
            outlined: true,
            rect,
        })
    });
    #[cfg(not(test))]
    let _ = (size, rect);
    tag
}

/// The size of a NEW tag at `scale`.
fn tag_size(scale: i32) -> (i32, i32) {
    let (tw, th) = pixelfont::text_size("NEW", scale);
    (tw + 2 * scale + 2, th + 2 * scale + 2)
}

/// A gun pod of `family` centred on `(cx, cy)` at `scale`, its letter
/// on it.
fn gun_pod(canvas: &mut Canvas, family: Family, at: (i32, i32), scale: i32, area: Rect) {
    draw_pod_at(canvas, Pickup::Gun(family), 0, at, scale, area);
}

/// A shield or bomb pod centred on `(cx, cy)` at `scale`.
fn item_pod(canvas: &mut Canvas, shield: bool, at: (i32, i32), scale: i32, area: Rect) {
    let item = if shield { Pickup::Shield } else { Pickup::Bomb };
    draw_pod_at(canvas, item, 0, at, scale, area);
}

/// A pod's dark silhouette with a dim rim: a family not open yet.
fn pod_shadow(canvas: &mut Canvas, (cx, cy): (i32, i32), scale: i32, area: Rect) {
    let pod = RampSprite::new(&hibit_cast::GUN_POD[0]);
    if retro8::on(canvas) {
        let paint = retro8::Paint::Silhouette(DIM);
        retro8::twin_centred(canvas, pod.rows, (cx, cy), (scale, paint), area);
        return;
    }
    let look = Look::scaled(scale);
    let k = canvas.scale();
    let at = pod.centred_at((cx * k, cy * k), look);
    // The rim a field pixel wide, then the silhouette black.
    for reach in [k * scale, scale] {
        for (dx, dy) in [(0, -reach), (-reach, 0), (reach, 0), (0, reach)] {
            pod.draw(canvas, (at.0 + dx, at.1 + dy), &[[DIM; 8]; 3], look, area);
        }
    }
    pod.draw(canvas, at, &[[master::BLACK; 8]; 3], look, area);
}

/// A route node's icon at `at`, lit or a silhouette.
fn node_at(canvas: &mut Canvas, node: Node, at: (i32, i32), lit: bool, area: Rect) {
    if lit {
        scene::art_at(
            canvas,
            node_icon(node),
            at,
            (&palette::node(node), 1, true),
            area,
        );
    } else {
        scene::silhouette(canvas, node_icon(node), at, (DIM, 1), area);
    }
}

impl Game {
    /// The hangar: the wall, or the panel open.
    pub(super) fn draw_hangar(&self, canvas: &mut Canvas, layout: &Layout) {
        if let Some(open) = self.hub.open {
            return self.draw_panel(canvas, layout, open);
        }
        let wall = &layout.hangar;
        let area = whole(layout);
        self.draw_wall(canvas, area);
        self.draw_door(canvas, wall, area);
        self.draw_goal(canvas, layout);
        if self.first_launch() {
            self.draw_board(canvas, wall, area);
        } else {
            for i in 0..Station::ALL.len() {
                self.draw_bay(canvas, layout, i);
            }
        }
        self.draw_wall_chip(canvas, layout);
        self.draw_rail(canvas, layout);
        let sound = Button::new(SOUND, "", wall.sound);
        draw_sound_button(canvas, &sound, self.sound_on);
        panel_frame(canvas, sound.rect);
        if self.fullscreen {
            // Four corner brackets: full screen.
            let rect = wall.full;
            draw_box(canvas, rect, None);
            let (cx, cy) = center(rect);
            for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (x, y) = (cx + dx * 8, cy + dy * 8);
                canvas.fill_rect(Rect::new(x.min(x - dx * 6), y - 1, 7, 3), WHITE);
                canvas.fill_rect(Rect::new(x - 1, y.min(y - dy * 6), 3, 7), WHITE);
            }
        }
    }

    /// The back wall: dark riveted plates in brick bond.
    fn draw_wall(&self, canvas: &mut Canvas, area: Rect) {
        fill(canvas, area, area, master::SPACE);
        let (pw, ph) = (32, 24);
        let mut y = area.y;
        let mut row = 0;
        while y < area.y + area.h {
            let shift = if row % 2 == 0 { 0 } else { pw / 2 };
            let mut x = area.x - shift;
            while x < area.x + area.w {
                let plate = Rect::new(x + 1, y + 1, pw - 1, ph - 1);
                fill(canvas, plate, area, master::DUSK);
                fill(
                    canvas,
                    Rect::new(x + 1, y + 1, pw - 1, 1),
                    area,
                    master::MIDNIGHT,
                );
                fill(canvas, Rect::new(x + 3, y + 3, 1, 1), area, master::NIGHT);
                fill(
                    canvas,
                    Rect::new(x + pw - 3, y + 3, 1, 1),
                    area,
                    master::NIGHT,
                );
                x += pw;
            }
            y += ph;
            row += 1;
        }
    }

    /// The launch door: a star window between hazard jambs, the heat
    /// beacons on its lintel, the logo over the stars.
    fn draw_door(&self, canvas: &mut Canvas, wall: &HangarLayout, area: Rect) {
        let door = wall.door;
        let jamb = 8;
        let frame = Rect::new(door.x - jamb, door.y - 6, door.w + 2 * jamb, door.h + 10);
        fill(
            canvas,
            Rect::new(frame.x - 1, frame.y - 1, frame.w + 2, frame.h + 2),
            area,
            master::BLACK,
        );
        fill(canvas, frame, area, master::GUNMETAL);
        fill(
            canvas,
            Rect::new(frame.x, frame.y, frame.w, 1),
            area,
            master::SILVER,
        );
        for x in [door.x - jamb, door.x + door.w] {
            let side = Rect::new(x, door.y, jamb, door.h);
            fill(canvas, side, area, master::BLACK);
            hazard(canvas, side, master::BROWN, 0, area);
        }
        // The field's stars, drifting slowly past the door.
        const STARS: [Layer; 3] = [
            Layer {
                count: 30,
                speed: 0.08,
                color: master::STAR_FAR,
            },
            Layer {
                count: 12,
                speed: 0.18,
                color: master::GREY,
            },
            Layer {
                count: 5,
                speed: 0.32,
                color: master::WHITE,
            },
        ];
        fill(canvas, door, area, master::SPACE);
        let stars = Starfield {
            width: door.w,
            height: door.h,
            layers: &STARS,
            drift: Drift::Down,
        };
        stars.draw(canvas, door, self.travel * 2.0 + 400.0, 0.0, self.steps);
        fill(
            canvas,
            Rect::new(door.x - jamb, door.y + door.h, door.w + 2 * jamb, 2),
            area,
            master::SILVER,
        );
        // A lamp per heat open; one lighting up blinks with its bay's beat.
        for heat in 1..=HEAT_LEVELS {
            let cx = door.x + door.w / 2 + (heat as i32 - 2) * 16;
            let lamp = Rect::new(cx - 3, door.y - 5, 7, 4);
            let lamp_on = match self.lighting() {
                Some((Lamp::Beacon(h), age)) if h == heat => sign_on(age),
                _ => self.progress.heat >= heat && !self.lamp_waiting(Lamp::Beacon(heat)),
            };
            let [body, glint] = if lamp_on {
                palette::BEACON_ON
            } else {
                palette::BEACON_OFF
            };
            fill(canvas, lamp, area, body);
            fill(canvas, Rect::new(lamp.x + 1, lamp.y, 3, 1), area, glint);
        }
        let scale = 3;
        let top = door.y + (door.h - 7 * scale) / 2 - 2;
        let at = (door.x + door.w / 2, top);
        draw_logo(canvas, at, scale, self.steps, self.reduced_motion, area);
    }

    /// Under the door: the pinned goal (gold flag, gold then white), or
    /// on a first launch the tagline (NEW RULES, CADET's or the rookie's
    /// line, else the game's).
    fn draw_goal(&self, canvas: &mut Canvas, layout: &Layout) {
        let wall = &layout.hangar;
        let area = whole(layout);
        let cx = layout.size.0 / 2;
        let line = |canvas: &mut Canvas, text: &str, top: i32, colour: Rgb| {
            outlined(canvas, text, (cx, top + 7), colour, master::BLACK, 2, area);
        };
        // A saved run of another version was dropped as the tab opened:
        // said once, in the goal's place, until the first input.
        if self.dropped_save {
            line(canvas, assist::DROPPED_LINES[0], wall.goal_y, GOLD);
            line(canvas, assist::DROPPED_LINES[1], wall.goal_y + 18, WHITE);
            return;
        }
        // A shut bay just tapped: how it opens, big, in the goal's place.
        if let Some((station, why)) = self.caption() {
            let head = format!("TO OPEN {}:", station.sign());
            line(canvas, &head, wall.goal_y, GOLD);
            line(
                canvas,
                &format!("{} {}", why[0], why[1]),
                wall.goal_y + 18,
                WHITE,
            );
            return;
        }
        let goal = self.pinned_goal();
        let tagline = match &goal {
            _ if self.new_rules() => Some(NEW_RULES_LINE.to_string()),
            // News once, over any goal (round thirteen, 2 C).
            _ if self.first_bare_launch() => Some(ROOKIE_OFF_LINE.to_string()),
            None if self.cadet => Some(CADET_LINE.to_string()),
            // Round sixteen, 2.3: the help level where ROOKIE was.
            None if self.help_level() > 0 => Some(assist::shielded_line(self.help_level())),
            None => Some(TAGLINE.to_string()),
            Some(_) => None,
        };
        if let Some(text) = tagline {
            return line(canvas, &text, wall.goal_y + 2, master::SKY);
        }
        let Some([first, second]) = goal else { return };
        let width = pixelfont::text_size(&first, 2).0;
        let flag = (&scene_ramps::GOAL_FLAG, 1, false);
        scene::art_at(
            canvas,
            &GOAL_FLAG,
            (cx - width / 2 - 13, wall.goal_y),
            flag,
            area,
        );
        line(canvas, &first, wall.goal_y, GOLD);
        line(canvas, &second, wall.goal_y + 18, WHITE);
    }

    /// The first launch's BRIEFING board where the bays will be: what
    /// gold enemies drop (page 1) and the chain (page 2), as the title
    /// always showed.
    fn draw_board(&self, canvas: &mut Canvas, wall: &HangarLayout, area: Rect) {
        draw_box(canvas, wall.board, Some("BRIEFING"));
        let (x, y) = board_origin(wall);
        if legend_page(self.steps) == 0 {
            self.draw_drops_legend(canvas, area, (x, y));
        } else {
            draw_chain_legend(canvas, area, (x, y));
        }
    }

    /// Bay `i`: its rim, sign, inside (contents, or the shutter and its
    /// condition), the light-up, the NEW tag and the focus ring.
    fn draw_bay(&self, canvas: &mut Canvas, layout: &Layout, i: usize) {
        let wall = &layout.hangar;
        let area = whole(layout);
        let station = Station::ALL[i];
        let light = rules::bay(&self.progress, station);
        let mut r = wall.bays[i];
        // A shut bay tapped rattles 1 px left and right.
        if let Some((bay, at)) = self.hub.rattle
            && bay == i
            && self.steps < at + RATTLE_STEPS
        {
            r.x += if ((self.steps - at) / 2).is_multiple_of(2) {
                1
            } else {
                -1
            };
        }
        fill(
            canvas,
            Rect::new(r.x - 1, r.y - 1, r.w + 2, r.h + 2),
            area,
            master::BLACK,
        );
        fill(canvas, r, area, master::GUNMETAL);
        fill(canvas, Rect::new(r.x, r.y, r.w, 1), area, master::SILVER);
        fill(canvas, Rect::new(r.x, r.y, 1, r.h), area, master::SILVER);
        let sign = Rect::new(r.x, r.y + 1, r.w, SIGN_H);
        let inside = Rect::new(r.x + 2, r.y + 2 + SIGN_H, r.w - 4, r.h - 4 - SIGN_H);
        fill(canvas, inside, area, master::BLACK);
        note_box(inside);
        // How far the shutter is down (of 15) and whether the sign is on.
        let lamp = Lamp::Bay(i);
        let lit = !matches!(light, Light::Shut { .. });
        let (down, sign_lit, rim) = match self.lighting() {
            Some((Lamp::Bay(b), age)) if b == i => {
                let rise = age.min(15) as i32;
                (15 - rise, sign_on(age), (23..30).contains(&age))
            }
            _ if self.lamp_waiting(lamp) => (15, false, false),
            _ if lit => (0, true, false),
            _ => (15, false, false),
        };
        if sign_lit {
            dither(
                canvas,
                Rect::new(inside.x, inside.y, inside.w, 6),
                Dither::Quarter,
                master::NAVY,
                inside,
            );
        }
        if lit {
            self.draw_bay_inside(canvas, wall, station, inside);
        }
        if down > 0 {
            let shutter = Rect::new(inside.x, inside.y, inside.w, inside.h * down / 15);
            fill(canvas, shutter, inside, master::NIGHT);
            let mut y = shutter.y + 3;
            while y < shutter.y + shutter.h {
                fill(
                    canvas,
                    Rect::new(shutter.x, y, shutter.w, 1),
                    inside,
                    master::DUSK,
                );
                y += 4;
            }
            if shutter.h >= 5 {
                let foot = Rect::new(shutter.x, shutter.y + shutter.h - 5, shutter.w, 5);
                fill(canvas, foot, inside, master::BLACK);
                hazard(canvas, foot, master::UMBER, 0, inside);
            }
            if let (Light::Shut { why, mark }, 15) = (light, down) {
                self.draw_why(canvas, wall, inside, why, mark, i);
            }
        }
        let focused = self.hub.focus == Focus::Bay(i);
        let colours = match (sign_lit, focused) {
            (true, true) => scene_ramps::SIGN_FOCUS,
            (true, false) => scene_ramps::SIGN_LIT,
            (false, _) => scene_ramps::SIGN_SHUT,
        };
        scene::sign_plate(canvas, sign, &colours, area);
        note_box(sign);
        let ink = if sign_lit { WHITE } else { DIM };
        centered(
            canvas,
            station.sign(),
            (sign.x + sign.w / 2, sign.y + sign.h / 2 - 1),
            ink,
            2,
        );
        if rim {
            canvas.outline(
                Rect::new(r.x - 2, r.y - 2, r.w + 4, r.h + 4),
                master::WHITE,
                1,
            );
        }
        if focused {
            focus_ring(canvas, r);
        }
        let blink_on = self.steps % NEW_PERIOD < NEW_PERIOD * 2 / 3;
        let lighting = matches!(self.lighting(), Some((now, _)) if now == lamp);
        if light == Light::New && down == 0 && !lighting && blink_on {
            let s = wall.small;
            let (w, _) = tag_size(s);
            let at = if s == 1 {
                (r.x + r.w - w - 4, r.y + SIGN_H + 4)
            } else {
                (r.x + r.w - w - 4, r.y + 2)
            };
            new_tag(canvas, at, s);
        }
    }

    /// A shut bay's condition: two lines on black labels, and pips for
    /// the pilot's number; gold after a tap on it.
    fn draw_why(
        &self,
        canvas: &mut Canvas,
        wall: &HangarLayout,
        inside: Rect,
        why: [&str; 2],
        mark: Option<(u32, u32)>,
        i: usize,
    ) {
        let s = wall.small;
        let tapped = self
            .hub
            .rattle
            .is_some_and(|(bay, at)| bay == i && self.steps < at + MOAT_NUDGE_STEPS);
        let ink = if tapped { GOLD } else { master::SILVER };
        let size = if s == 1 {
            Size::Small(Small::Status)
        } else {
            Size::Scale(s)
        };
        let lh = 7 * s;
        let pitch = lh + 2 + s;
        let mark_h = if mark.is_some() { 4 + 2 * s } else { 0 };
        let total = 2 * pitch - (2 + s) + mark_h;
        let mut y = inside.y + (inside.h - 5 - total) / 2;
        for line in why {
            let w = pixelfont::text_size(line, s).0;
            let at = (inside.x + (inside.w - w) / 2, y);
            let back = Rect::new(at.0 - 2, at.1 - 1, w + 4, lh + 2);
            canvas.fill_rect(back, master::BLACK);
            note_box(back);
            label(canvas, line, at, ink, size);
            y += pitch;
        }
        if let Some((have, need)) = mark {
            let pip = (3 * s + 1, 2 * s);
            let w = pips_w(need, pip);
            let x = inside.x + (inside.w - w) / 2;
            y += 2;
            canvas.fill_rect(Rect::new(x - 2, y - 1, w + 4, pip.1 + 2), master::BLACK);
            pips(canvas, (x, y), need, have, master::SKY, pip);
        }
    }

    /// A lit bay's inside: its icon and what it holds in a word (pips
    /// upright, a scale 2 line sideways).
    fn draw_bay_inside(
        &self,
        canvas: &mut Canvas,
        wall: &HangarLayout,
        station: Station,
        inside: Rect,
    ) {
        let progress = &self.progress;
        let rack_full = rules::earned(progress, Part::Rack);
        let medals = progress.medals.count_ones();
        let reached = progress.sector.min(RUN_STAGES);
        let status = match station {
            Station::Medals => format!("{medals} OF {}", MEDALS.len()),
            // Upright the value alone, big: the sign and icon name it.
            Station::Log if wall.portrait => progress.runs.to_string(),
            Station::Log => format!("RUNS {}", progress.runs),
            Station::Armory => String::new(),
            Station::Chart => lanes::run_leg(progress.sector),
            Station::Daily if wall.portrait => match self.daily_today().best {
                0 => "NONE".to_string(),
                best if best > DAILY_DIGITS_MAX => format!("{}K", best / 1_000),
                best => best.to_string(),
            },
            Station::Daily => match self.daily_today().best {
                0 => "NOT FLOWN".to_string(),
                best => format!("BEST {best}"),
            },
            Station::Setup if wall.portrait && self.sound_on => "ON".to_string(),
            Station::Setup if wall.portrait => "OFF".to_string(),
            Station::Setup if self.sound_on => "SOUND ON".to_string(),
            Station::Setup => "SOUND OFF".to_string(),
        };
        let pip_count = match station {
            Station::Medals => Some((MEDALS.len() as u32, medals)),
            Station::Chart => Some((RUN_STAGES, reached)),
            _ => None,
        };
        let s = if wall.portrait { 1 } else { 2 };
        let icon = |canvas: &mut Canvas, at: (i32, i32)| {
            let (rows, inks): (&[&str], Inks) = match station {
                Station::Medals if rack_full => (&MEDAL_ICON, scene_ramps::MEDAL_GOLD),
                Station::Medals => (&MEDAL_ICON, scene_ramps::MEDAL_METAL),
                Station::Log => (&LOG_ICON, scene_ramps::LOG_BARS),
                Station::Chart => (&CHART_ICON, scene_ramps::CHART_ROUTE),
                Station::Daily => (&DAILY_ICON, scene_ramps::DAILY_PAGE),
                Station::Setup => (&SETUP_ICON, scene_ramps::SETUP_SPEAKER),
                Station::Armory => return,
            };
            scene::art_centred(canvas, rows, at, &inks, s, inside);
        };
        if station == Station::Armory {
            // The three families' pods; one not open yet a silhouette.
            let guns = rules::earned(progress, Part::Ray);
            let cy = inside.y + if wall.portrait { 13 } else { inside.h / 2 };
            for (k, family) in Family::ALL.into_iter().enumerate() {
                let k = k as i32;
                let at = if wall.portrait {
                    (inside.x + inside.w / 2 - 22 + k * 14, cy)
                } else {
                    (inside.x + inside.w / 2 + (k - 1) * 30, cy)
                };
                if k == 0 || guns {
                    gun_pod(canvas, family, at, s, inside);
                } else {
                    pod_shadow(canvas, at, s, inside);
                }
            }
            return;
        }
        if wall.portrait {
            let cx = inside.x + inside.w / 2;
            // Over a value the icon sits higher, so both fit 40 px.
            let raised = if pip_count.is_none() { 10 } else { 13 };
            icon(canvas, (cx, inside.y + raised));
            let top = inside.y + 27;
            match pip_count {
                Some((count, lit)) => {
                    let size = (5, 4);
                    let w = pips_w(count, size);
                    pips(canvas, (cx - w / 2, top + 1), count, lit, master::SKY, size);
                }
                None => {
                    centered(canvas, &status, (cx, top + 4), WHITE, 2);
                }
            }
        } else {
            let cy = inside.y + inside.h / 2;
            icon(canvas, (inside.x + 24, cy));
            let x = inside.x + 50;
            match pip_count {
                Some((count, lit)) => {
                    pips(canvas, (x, cy - 10), count, lit, master::SKY, (7, 5));
                    label(canvas, &status, (x, cy - 1), WHITE, 2);
                }
                None => {
                    label(canvas, &status, (x, cy - 7), WHITE, 2);
                }
            }
        }
    }

    /// The mode chip and under it the mode's best, or on a locked heat
    /// `LOCKED_LINE` (gold after a launch on it); the pinned goal says
    /// what opens it.
    fn draw_wall_chip(&self, canvas: &mut Canvas, layout: &Layout) {
        let wall = &layout.hangar;
        let chip = wall.chip;
        self.draw_mode_chip(canvas, chip);
        let heat_new = (1..=self.progress.heat)
            .any(|heat| rules::light(&self.progress, Part::Heat(heat)) == Light::New);
        if heat_new && self.steps % NEW_PERIOD < NEW_PERIOD * 2 / 3 {
            let (w, h) = tag_size(wall.small);
            new_tag(
                canvas,
                (chip.x + chip.w - w - 4, chip.y - h + 3),
                wall.small,
            );
        }
        let (text, colour) = match self.mode() {
            Mode::Heat(_) if self.hub.locked => {
                let colour = if self.nudged() { GOLD } else { master::SILVER };
                (LOCKED_LINE.to_string(), colour)
            }
            _ if self.best > 0 => (format!("BEST {}", self.best), master::SILVER),
            // No best yet: an assisted next run still shows its tag.
            _ if self.assist != Assist::OFF => ("BEST 0".to_string(), master::SILVER),
            _ => return,
        };
        let (x, y) = wall.best_at;
        // The next run is assisted: its best is the assist best, tagged
        // at scale 2 left of the words (decision 6), the pair centred.
        let tagged = self.assist != Assist::OFF && !self.hub.locked;
        let tag_w = assist::TAG.0 * 2 + 6;
        let shift = if tagged { tag_w / 2 } else { 0 };
        let words = outlined(
            canvas,
            &text,
            (x + shift, y + 7),
            colour,
            master::BLACK,
            2,
            whole(layout),
        );
        if tagged {
            let at = (words.x - tag_w, words.y + (words.h - assist::TAG.1 * 2) / 2);
            draw_assist_tag_scaled(canvas, at, 2, whole(layout));
        }
    }

    /// The launch rail: its band (the launch target) with a hazard edge,
    /// the deck with the win marks, the fighter idling on it, the LAUNCH
    /// plate and the call.
    fn draw_rail(&self, canvas: &mut Canvas, layout: &Layout) {
        let wall = &layout.hangar;
        let area = whole(layout);
        let band = wall.band;
        fill(canvas, band, area, master::BLACK);
        hazard(
            canvas,
            Rect::new(band.x, band.y, band.w, 4),
            master::BROWN,
            0,
            area,
        );
        fill(
            canvas,
            Rect::new(band.x, band.y + 4, band.w, 1),
            area,
            master::DUSK,
        );
        if let Some(saved) = self.resume_offer() {
            // The plates take the deck's place: no fighter waits on it.
            return self.draw_saved_rail(canvas, layout, saved);
        }
        let deck = wall.deck;
        fill(
            canvas,
            Rect::new(deck.x - 1, deck.y - 1, deck.w + 2, deck.h + 2),
            area,
            master::BLACK,
        );
        fill(canvas, deck, area, master::GUNMETAL);
        fill(
            canvas,
            Rect::new(deck.x, deck.y, deck.w, 1),
            area,
            master::SILVER,
        );
        // A chevron per win, up to 9; past that one and the count.
        let wins = self.progress.wins;
        let marks = if wins > 9 { 1 } else { wins as i32 };
        let count = format!("X{wins}");
        let count_w = if wins > 9 {
            4 + pixelfont::text_size(&count, 1).0
        } else {
            0
        };
        let mut x = deck.x + deck.w / 2 - (marks * 8 + count_w) / 2;
        for _ in 0..marks {
            let mark = (&scene_ramps::WIN_MARK, 1, false);
            scene::art_at(canvas, &WIN_MARK, (x, deck.y + 2), mark, area);
            x += 8;
        }
        if wins > 9 {
            let back = Rect::new(x + 1, deck.y, count_w - 2, deck.h);
            canvas.fill_rect(back, master::BLACK);
            note_box(back);
            label(canvas, &count, (x + 2, deck.y + 1), WHITE, Small::Status);
        }
        // The fighter, nose up, its flame idling, its shadow on the deck.
        let (fx, fy) = wall.fighter;
        // The hi-bit fighter shown big (two fine px a symbol); on a heat
        // not yet open it is cold: no flame.
        let flame = (!self.hub.locked).then_some(((self.steps / 8) % 2) as usize);
        scene::fighter(canvas, (fx - 16, fy - 16), (2, Some((4, 6)), flame), area);
        // LAUNCH, gold after a stray tap; shut (a grey edge, a dim
        // word) on a heat not yet open.
        let plate_rect = wall.launch;
        draw_box(canvas, plate_rect, None);
        let nudged = self.nudged() && !self.hub.locked;
        if nudged {
            canvas.outline(plate_rect, GOLD, 1);
        } else if self.hub.locked {
            canvas.outline(plate_rect, master::GREY, 1);
        }
        let ink = match (nudged, self.hub.locked) {
            (true, _) => GOLD,
            (false, true) => DIM,
            (false, false) => WHITE,
        };
        let (px, py) = center(plate_rect);
        let ships = self.help_level();
        if ships > 0 && !self.hub.locked {
            // The help level on the launch itself (round sixteen, 2.3):
            // this launch, and the next ships, come shielded.
            centered(canvas, "LAUNCH", (px, py - 5), ink, 3);
            let help = assist::shielded_line(ships);
            centered(canvas, &help, (px, py + 14), master::SKY, Small::Label);
        } else {
            centered(canvas, "LAUNCH", (px, py), ink, 3);
        }
        if self.hub.focus == Focus::Launch {
            focus_ring(canvas, plate_rect);
        }
        // The call to start: on the first launch its own; later always
        // there (round eleven, D1), blinking white, gold after a stray
        // tap; none on a heat not yet open.
        let call = match (self.first_launch(), nudged) {
            (true, false) => self.call_color().map(|c| (CALL_FIRST, c)),
            (true, true) => Some((CALL_FIRST, GOLD)),
            (false, true) => Some((CALL_LATER, GOLD)),
            (false, false) if self.hub.locked => None,
            (false, false) => self.call_color().map(|c| (CALL_LATER, c)),
        };
        if let Some((text, colour)) = call {
            outlined(canvas, text, wall.call, colour, master::BLACK, 2, area);
        }
    }

    /// The saved run's mode, when it is not the one picked on the chip
    /// ([`assist::resume_mode`]).
    pub fn resume_mode(&self) -> Option<String> {
        let (save, _) = self.saved_run.as_ref()?;
        assist::resume_mode(save, self.cadet, self.heat)
    }

    /// The rail with a run saved (round sixteen, 2.5): RESUME ZONE n in
    /// LAUNCH's place, NEW RUN above it where the fighter idles (SURE? in
    /// red once asked), and under them the cost, the ask or the call.
    fn draw_saved_rail(&self, canvas: &mut Canvas, layout: &Layout, (zone, costs): (u32, bool)) {
        let wall = &layout.hangar;
        let area = whole(layout);
        let nudged = self.nudged();
        let asked = self.drop_asked() == Some(Fresh::Launch);
        // RESUME: the main action, under the thumb.
        let resume = wall.resume;
        draw_box(canvas, resume, None);
        if nudged {
            canvas.outline(resume, GOLD, 1);
        }
        let ink = if nudged { GOLD } else { WHITE };
        let (px, py) = center(resume);
        match self.resume_mode() {
            // Not the mode on the chip: said under the zone, so a tap
            // never resumes a CADET run the pilot took for NORMAL.
            Some(mode) => {
                centered(canvas, &assist::resume_line(zone), (px, py - 8), ink, 2);
                centered(canvas, &mode, (px, py + 9), master::SKY, 2);
            }
            None => {
                centered(canvas, &assist::resume_line(zone), (px, py), ink, 2);
            }
        }
        if self.hub.focus == Focus::Launch {
            focus_ring(canvas, resume);
        }
        // NEW RUN: drops the save, so it asks first.
        let fresh = wall.fresh;
        draw_box(canvas, fresh, None);
        let (text, ink) = match (asked, self.hub.locked) {
            (true, _) => (SURE, master::RED),
            (false, true) => (NEW_RUN, DIM),
            (false, false) => (NEW_RUN, WHITE),
        };
        if asked {
            canvas.outline(fresh, master::RED, 1);
        }
        centered(canvas, text, center(fresh), ink, 2);
        if self.hub.focus == Focus::Fresh {
            focus_ring(canvas, fresh);
        }
        let line = if asked {
            Some((DROP_ASK, master::RED))
        } else if costs {
            Some((RESUME_COST, GOLD))
        } else {
            self.call_color().map(|c| (RESUME_CALL, c))
        };
        if let Some((text, colour)) = line {
            let at = (center(wall.band).0, wall.call.1);
            outlined(canvas, text, at, colour, master::BLACK, 2, area);
        }
    }

    /// A station panel: the frame, its head plate, its content, BACK
    /// and the action plate.
    fn draw_panel(&self, canvas: &mut Canvas, layout: &Layout, open: Open) {
        let area = whole(layout);
        let panel = &layout.hangar.panel;
        fill(canvas, area, area, master::BLACK);
        draw_box(canvas, Rect::new(2, 2, area.w - 4, area.h - 4), None);
        scene::sign_plate(canvas, panel.head, &scene_ramps::SIGN_LIT, area);
        note_box(panel.head);
        let head = panel.head;
        label(
            canvas,
            open.station.sign(),
            (head.x + 8, head.y + 5),
            WHITE,
            3,
        );
        let note = self.panel_note(open, layout.hangar.portrait);
        if !note.is_empty() {
            label_right(canvas, &note, (head.x + head.w - 8, head.y + 8), WHITE, 2);
        }
        let targets = self.panel_targets(layout);
        let focused = targets.get(open.focus).map(|&(t, _)| t);
        for &(target, rect) in &targets {
            let text = match target {
                Target::Back => "< BACK".to_string(),
                Target::Action if open.station == Station::Armory && open.page == 0 => {
                    "CHAIN >".to_string()
                }
                Target::Action if open.station == Station::Armory => "< PODS".to_string(),
                Target::Action if self.panel_asked(open) => SURE.to_string(),
                Target::Action if open.station == Station::Setup && self.hub.entry.is_some() => {
                    FLY_CODE.to_string()
                }
                Target::Action if open.station == Station::Setup && open.page == ASSIST_PAGE => {
                    SETUP_PLATE.to_string()
                }
                Target::Action if open.station == Station::Setup => ASSIST_PLATE.to_string(),
                Target::Action => "FLY TODAY".to_string(),
                Target::Row(_) => continue,
            };
            draw_box(canvas, rect, None);
            // FLY CODE is dim until the code reads (a tap still answers).
            let ready = matches!(self.entry_status(), None | Some(Status::Ready(_)));
            let ink = match target {
                Target::Action if self.panel_asked(open) => master::RED,
                Target::Action if !ready => DIM,
                _ => WHITE,
            };
            centered(canvas, &text, center(rect), ink, 2);
            if focused == Some(target) {
                focus_ring(canvas, rect);
            }
        }
        if self.panel_asked(open) {
            // The ask, between BACK and the action plate sideways, over
            // them upright.
            let at = if layout.hangar.portrait {
                (area.w / 2, panel.back.y - 12)
            } else {
                (area.w / 2, panel.back.y + panel.back.h / 2)
            };
            centered(canvas, DROP_ASK, at, master::RED, 2);
        }
        let setup_pages = open.station == Station::Setup && self.hub.entry.is_none();
        if open.station == Station::Armory || setup_pages {
            let cx = area.w / 2;
            for page in 0..2 {
                let pip = Rect::new(cx - 10 + page * 10, panel.pips_y, 6, 3);
                let lit = page as usize == open.page;
                draw_cell(canvas, pip, lit.then_some((master::WHITE, master::WHITE)));
            }
        }
        if !layout.hangar.portrait && !self.panel_asked(open) {
            let y = panel.back.y + panel.back.h / 2;
            centered(canvas, "ESC: BACK", (area.w / 2, y + 8), DIM, 2);
        }
        let content = panel.content;
        match open.station {
            Station::Medals => self.draw_medals(canvas, layout, content),
            Station::Log => match open.splits {
                Some(row) => self.draw_splits(canvas, layout, content, row),
                None => self.draw_log(canvas, layout, focused),
            },
            Station::Armory => self.draw_armory(canvas, layout, content, open),
            Station::Chart => self.draw_chart(canvas, layout, content, open),
            Station::Daily => self.draw_daily(canvas, layout, content),
            Station::Setup => match &self.hub.entry {
                Some(entry) => self.draw_entry(canvas, layout, entry),
                None if open.page == ASSIST_PAGE => self.draw_assist(canvas, layout, focused),
                None => self.draw_setup(canvas, layout, focused),
            },
        }
    }

    /// The head plate's right-hand note.
    fn panel_note(&self, open: Open, portrait: bool) -> String {
        match open.station {
            Station::Medals => {
                format!("{} OF {}", self.progress.medals.count_ones(), MEDALS.len())
            }
            Station::Log => match open.splits {
                Some(row) => self
                    .log_rows()
                    .get(row)
                    .map_or(String::new(), |r| r.name.clone()),
                None if portrait => String::new(),
                None => format!("RUNS {}  WINS {}", self.progress.runs, self.progress.wins),
            },
            Station::Armory => format!("{} OF 2", open.page + 1),
            Station::Daily => sandbox_ui::clock::iso_date(self.today()),
            Station::Setup if self.hub.entry.is_some() => "CODE".to_string(),
            Station::Setup if open.page == ASSIST_PAGE => ASSIST_NOTE.to_string(),
            Station::Chart | Station::Setup => String::new(),
        }
    }

    /// MEDALS: a row per medal (the disc, the name, earned, the hint, or
    /// the pinned one's number in gold), then the next goals.
    fn draw_medals(&self, canvas: &mut Canvas, layout: &Layout, content: Rect) {
        let area = whole(layout);
        let wide = !layout.hangar.portrait;
        let (cols, row_h) = if wide { (2, 42) } else { (1, 37) };
        let col_w = content.w / cols;
        let second = Size::Scale(2);
        let goal = self.pinned_goal();
        for (i, medal) in MEDALS.iter().enumerate() {
            let i32_ = i as i32;
            let (col, row) = if wide {
                (i32_ / 4, i32_ % 4)
            } else {
                (0, i32_)
            };
            let cell = Rect::new(
                content.x + col * col_w,
                content.y + row * row_h,
                col_w - 6,
                row_h - 4,
            );
            let earned = self.progress.medals & (1 << i) != 0;
            let at = (cell.x + 4, cell.y + 3);
            if earned {
                let gold = (&scene_ramps::DISC_GOLD, 1, true);
                scene::art_at(canvas, &MEDAL_DISC, at, gold, area);
            } else {
                scene::silhouette(canvas, &MEDAL_DISC, at, (DIM, 1), area);
            }
            let ink = if earned { WHITE } else { master::SILVER };
            label(canvas, medal.name, (cell.x + 22, cell.y + 2), ink, 2);
            let pinned = goal.as_ref().is_some_and(|[name, _]| name == medal.name);
            let (line, colour) = match (&goal, pinned, earned) {
                (Some([_, mark]), true, _) => (mark.clone(), GOLD),
                (_, _, true) => ("EARNED".to_string(), GREEN),
                _ => (medal.hint.to_string(), DIM),
            };
            label(canvas, &line, (cell.x + 22, cell.y + 18), colour, second);
            if pinned {
                canvas.outline(cell, GOLD, 1);
                let flag = (&scene_ramps::GOAL_FLAG, 1, false);
                scene::art_at(
                    canvas,
                    &GOAL_FLAG,
                    (cell.x + cell.w - 14, cell.y + 3),
                    flag,
                    area,
                );
            }
        }
        let rows = if wide { 4 } else { MEDALS.len() as i32 };
        let y = content.y + rows * row_h + 4;
        let also = rules::also_goals(&self.progress, self.mode(), self.best);
        if also.is_empty() {
            return;
        }
        label(canvas, "ALSO", (content.x + 4, y + 4), DIM, Small::Label);
        for (k, line) in also.iter().enumerate() {
            let k = k as i32;
            let at = if wide {
                (content.x + 44 + k * col_w, y)
            } else {
                (content.x + 44, y + k * 18)
            };
            label(canvas, line, at, master::SILVER, 2);
        }
    }

    /// LOG: a row per mode (its best and how far its best run got); the
    /// next heat not yet open, outlined, with its condition; the totals.
    fn draw_log(&self, canvas: &mut Canvas, layout: &Layout, focused: Option<Target>) {
        let content = layout.hangar.panel.content;
        let portrait = layout.hangar.portrait;
        let head = if portrait {
            Size::Small(Small::Label)
        } else {
            Size::Scale(2)
        };
        label(canvas, "MODE", (content.x + 8, content.y), DIM, head);
        for (i, row) in self.log_rows().iter().enumerate() {
            let cell = Game::log_row_rect(layout, i);
            let ty = cell.y + (cell.h - 14) / 2;
            let right = cell.x + cell.w - 8;
            match row.slot {
                Some(_) => {
                    draw_box(canvas, cell, None);
                    if row.old > 0 {
                        // The rules round 9 best under the name, marked.
                        // Upright small (10.7 CSS px), sideways at scale 2.
                        let (size, old_h, space) = if portrait {
                            (Size::Small(Small::Label), 7, 2)
                        } else {
                            (Size::Scale(2), 14, 4)
                        };
                        let top = cell.y + (cell.h - 14 - space - old_h) / 2;
                        label(canvas, &row.name, (cell.x + 8, top), WHITE, 2);
                        let old = format!("{OLD_MARK} {}", row.old);
                        let at = (cell.x + 8, top + 14 + space);
                        label(canvas, &old, at, master::SILVER, size);
                    } else {
                        label(canvas, &row.name, (cell.x + 8, ty), WHITE, 2);
                    }
                    let best = if row.best > 0 {
                        row.best.to_string()
                    } else {
                        "-".to_string()
                    };
                    let far = match row.cleared {
                        0 => String::new(),
                        n => lanes::run_leg(n as u32),
                    };
                    label_right(canvas, &format!("{best} {far} >"), (right, ty), WHITE, 2);
                    if focused == Some(Target::Row(i)) {
                        focus_ring(canvas, cell);
                    }
                }
                None => {
                    canvas.outline(cell, master::NIGHT, 1);
                    label(canvas, &row.name, (cell.x + 8, ty), DIM, 2);
                    let heat = self.progress.heat + 1;
                    let why = format!("WIN AT {}", Mode::Heat(heat - 1).name());
                    let (size, y) = if portrait {
                        (Size::Small(Small::Status), ty + 4)
                    } else {
                        (Size::Scale(2), ty)
                    };
                    label_right(canvas, &why, (right, y), master::SILVER, size);
                }
            }
        }
        if !portrait {
            return;
        }
        let rows = self.log_rows().len();
        let y = Game::log_row_rect(layout, rows).y + 4;
        let runs = format!("RUNS {}  WINS {}", self.progress.runs, self.progress.wins);
        label(canvas, &runs, (content.x + 8, y), WHITE, 2);
        let far = format!("FURTHEST: {}", lanes::run_leg(self.progress.sector));
        label(canvas, &far, (content.x + 8, y + 18), WHITE, 2);
    }

    /// LOG's splits: one mode's best run, the points each sector added
    /// as a bar, sector numbers under them, and how far it got.
    fn draw_splits(&self, canvas: &mut Canvas, layout: &Layout, content: Rect, row: usize) {
        let Some(slot) = self.log_rows().get(row).and_then(|r| r.slot) else {
            return;
        };
        let splits = if slot == self.slot() {
            self.best_splits.clone()
        } else {
            self.records[slot].1.clone()
        };
        let small = if layout.hangar.portrait {
            Size::Small(Small::Label)
        } else {
            Size::Scale(2)
        };
        label(
            canvas,
            "POINTS BY LEG",
            (content.x + 4, content.y),
            DIM,
            small,
        );
        let gains: Vec<u64> = (0..RUN_STAGES as usize)
            .map(|i| {
                let before = if i == 0 {
                    0
                } else {
                    splits.get(i - 1).copied().unwrap_or(0)
                };
                splits.get(i).map_or(0, |&s| s.saturating_sub(before))
            })
            .collect();
        let top_gain = gains.iter().copied().max().unwrap_or(0).max(1);
        let base = content.y + content.h - 44;
        let top = content.y + 24;
        let bw = (content.w - 16) / RUN_STAGES as i32;
        for (i, &gain) in gains.iter().enumerate() {
            let x = content.x + 8 + i as i32 * bw;
            let flown = i < splits.len();
            if flown {
                let h = (((base - top) as u64).saturating_mul(gain) / top_gain).max(2) as i32;
                let bar = Rect::new(x + 3, base - h, bw - 6, h);
                canvas.fill_rect(bar, master::BLUE);
                canvas.fill_rect(Rect::new(bar.x, bar.y, bar.w, 2), master::SKY);
                canvas.fill_rect(Rect::new(bar.x + bar.w - 1, bar.y, 1, bar.h), master::NAVY);
            } else {
                canvas.outline(Rect::new(x + 3, base - 6, bw - 6, 6), master::NIGHT, 1);
            }
            let ink = if flown { WHITE } else { DIM };
            centered(
                canvas,
                &(i + 1).to_string(),
                (x + bw / 2, base + 12),
                ink,
                2,
            );
        }
        canvas.fill_rect(
            Rect::new(content.x + 4, base, content.w - 8, 1),
            master::GREY,
        );
        let end = match splits.len() {
            0 => "NO RUN YET".to_string(),
            n if n >= RUN_STAGES as usize => "FIRST LIGHT".to_string(),
            n => format!("CLEARED {n} OF {RUN_STAGES}"),
        };
        centered(
            canvas,
            &end,
            (content.x + content.w / 2, base + 32),
            master::SILVER,
            2,
        );
    }

    /// ARMORY: page 1 the pods (the three families, shield and bomb, each
    /// with its line; a family not open a silhouette and its condition),
    /// page 2 the chain legend.
    fn draw_armory(&self, canvas: &mut Canvas, layout: &Layout, content: Rect, open: Open) {
        let area = whole(layout);
        if open.page == 1 {
            let x = content.x + if layout.hangar.portrait { 8 } else { 120 };
            draw_chain_legend(canvas, area, (x, content.y + 8));
            return;
        }
        let wide = !layout.hangar.portrait;
        let rows: [(Option<Family>, bool, &str, &str); 5] = [
            (Some(Family::Fan), false, "FAN", flavour(Family::Fan)),
            (Some(Family::Ray), false, "RAY", flavour(Family::Ray)),
            (Some(Family::Hound), false, "HOUND", flavour(Family::Hound)),
            (None, true, "SHIELD", "TAKES A HIT"),
            (None, false, "BOMB", "ONE MORE BOMB"),
        ];
        let (row_h, col_w) = if wide {
            (70, content.w / 2)
        } else {
            (62, content.w)
        };
        let guns = rules::light(&self.progress, Part::Ray);
        for (i, &(family, shield, name, line)) in rows.iter().enumerate() {
            let i32_ = i as i32;
            let (col, row) = if wide {
                (i32_ / 3, i32_ % 3)
            } else {
                (0, i32_)
            };
            let cell = Rect::new(
                content.x + col * col_w,
                content.y + row * row_h,
                col_w - 8,
                row_h - 6,
            );
            let locked = matches!(family, Some(Family::Ray | Family::Hound))
                && matches!(guns, Light::Shut { .. });
            canvas.outline(cell, master::NIGHT, 1);
            let at = (cell.x + 18, cell.y + cell.h / 2);
            match family {
                _ if locked => pod_shadow(canvas, at, 2, area),
                Some(family) => gun_pod(canvas, family, at, 2, area),
                None => item_pod(canvas, shield, at, 2, area),
            }
            let text_x = cell.x + 40;
            if let (true, Light::Shut { why, mark }) = (locked, guns) {
                label(canvas, name, (text_x, cell.y + 8), DIM, 2);
                let why = format!("{} {}", why[0], why[1]);
                label(canvas, &why, (text_x, cell.y + 28), master::SILVER, 2);
                if let Some((have, need)) = mark {
                    let x = cell.x + cell.w - pips_w(need, (7, 4)) - 6;
                    pips(canvas, (x, cell.y + 12), need, have, master::SKY, (7, 4));
                }
            } else {
                label(canvas, name, (text_x, cell.y + 8), WHITE, 2);
                label(canvas, line, (text_x, cell.y + 28), master::SKY, 2);
            }
            let part = match family {
                Some(Family::Ray) => Some(Part::Ray),
                Some(Family::Hound) => Some(Part::Hound),
                _ => None,
            };
            if part.is_some_and(|p| open.fresh & p.bit() != 0) {
                let s = if wide { 2 } else { 1 };
                let (w, _) = tag_size(s);
                new_tag(canvas, (cell.x + cell.w - w - 4, cell.y + 4), s);
            }
        }
    }

    /// CHART: the track of eight sectors lit to the furthest reached (a
    /// LAP 2 mark past it), then the eight route nodes with their hints;
    /// the shop and the derelict shut until they open.
    fn draw_chart(&self, canvas: &mut Canvas, layout: &Layout, content: Rect, open: Open) {
        let area = whole(layout);
        let wide = !layout.hangar.portrait;
        let small = if wide {
            Size::Scale(2)
        } else {
            Size::Small(Small::Label)
        };
        label(canvas, "FURTHEST", (content.x + 4, content.y), DIM, small);
        let cw = if wide { 40 } else { 24 };
        let tx = content.x + if wide { 120 } else { 4 };
        let ty = content.y + if wide { 0 } else { 12 };
        let reached = self.progress.sector.min(RUN_STAGES) as i32;
        for i in 0..RUN_STAGES as i32 {
            let cell = Rect::new(tx + i * cw, ty, cw - 4, 16);
            let lit = i < reached;
            canvas.fill_rect(cell, if lit { master::NAVY } else { master::BLACK });
            canvas.outline(cell, if lit { master::SKY } else { master::NIGHT }, 1);
            let ink = if lit { WHITE } else { DIM };
            centered(
                canvas,
                &(i + 1).to_string(),
                center(cell),
                ink,
                Small::Status,
            );
        }
        if self.progress.sector > RUN_STAGES {
            let at = (tx + RUN_STAGES as i32 * cw, ty + 4);
            let far = lanes::run_leg(self.progress.sector);
            label(canvas, &far, at, GOLD, Small::Status);
        }
        let (cols, cell_h) = if wide { (4, 84) } else { (2, 74) };
        let cell_w = content.w / cols;
        let top = content.y + if wide { 28 } else { 40 };
        for (i, &node) in NODES.iter().enumerate() {
            let i = i as i32;
            let cell = Rect::new(
                content.x + (i % cols) * cell_w,
                top + (i / cols) * cell_h,
                cell_w - 6,
                cell_h - 6,
            );
            canvas.outline(cell, master::NIGHT, 1);
            let part = match node {
                Node::Shop => Some(Part::Shop),
                Node::Derelict => Some(Part::Derelict),
                _ => None,
            };
            let light = part.map_or(Light::Lit, |p| rules::light(&self.progress, p));
            let at = (cell.x + 6, cell.y + 6);
            let name_at = if wide {
                (cell.x + 26, cell.y + 7)
            } else {
                (cell.x + 6, cell.y + 26)
            };
            let hint_y = if wide { cell.y + 30 } else { cell.y + 46 };
            match light {
                Light::Shut { why, .. } => {
                    node_at(canvas, node, at, false, area);
                    label(canvas, node.name(), name_at, DIM, 2);
                    if wide {
                        label(canvas, why[0], (cell.x + 6, hint_y), master::SILVER, 2);
                        label(canvas, why[1], (cell.x + 6, hint_y + 18), master::SILVER, 2);
                    } else {
                        // One line: `REACH 2-A`, or the place alone
                        // (`ZONE 2-A`) where that runs past the cell.
                        let short = why[1].replace("ZONE ", "");
                        let line = format!("{} {short}", why[0]);
                        let fits = pixelfont::text_size(&line, 2).0 <= cell.w - 12;
                        let line = if fits { line } else { why[1].to_string() };
                        label(canvas, &line, (cell.x + 6, hint_y), master::SILVER, 2);
                    }
                }
                _ => {
                    node_at(canvas, node, at, true, area);
                    label(canvas, node.name(), name_at, WHITE, 2);
                    label(
                        canvas,
                        node_hint(node),
                        (cell.x + 6, hint_y),
                        master::SKY,
                        2,
                    );
                }
            }
            if part.is_some_and(|p| open.fresh & p.bit() != 0) {
                let s = if wide { 2 } else { 1 };
                let (w, _) = tag_size(s);
                new_tag(canvas, (cell.x + cell.w - w - 3, cell.y + 3), s);
            }
        }
    }

    /// SETUP: SOUND, MUSIC and FULL SCREEN as rows with their value, the
    /// keys under them.
    fn draw_setup(&self, canvas: &mut Canvas, layout: &Layout, focused: Option<Target>) {
        let content = layout.hangar.panel.content;
        let rows = self.setup_rows();
        for (i, control) in rows.iter().enumerate() {
            let cell = Game::setup_row_rect(layout, i, rows.len());
            draw_box(canvas, cell, None);
            let ty = cell.y + (cell.h - 14) / 2;
            let (name, value) = match control {
                Control::Sound => (
                    "SOUND",
                    if self.sound_on { "ON" } else { "OFF" }.to_string(),
                ),
                Control::Music => (
                    "MUSIC",
                    match self.music_level {
                        0 => "OFF".to_string(),
                        level => level.to_string(),
                    },
                ),
                Control::Full => ("FULL SCREEN", "TAP".to_string()),
                Control::Scanlines => (
                    "SCANLINES",
                    if self.scanlines { "ON" } else { "OFF" }.to_string(),
                ),
                // ASSIST's rows are on its own page.
                Control::Speed | Control::Shield => continue,
                Control::Seed => {
                    // The last code flown, and the way in.
                    label(canvas, "CODE", (cell.x + 10, ty), WHITE, 2);
                    let code = self
                        .typed_code
                        .map_or("SET".to_string(), |code| code.spaced());
                    let right = (cell.x + cell.w - 10, ty);
                    label_right(canvas, &format!("{code} >"), right, WHITE, 2);
                    if focused == Some(Target::Row(i)) {
                        focus_ring(canvas, cell);
                    }
                    continue;
                }
            };
            label(canvas, name, (cell.x + 10, ty), WHITE, 2);
            let chip = Rect::new(cell.x + cell.w - 64, cell.y + 6, 56, cell.h - 12);
            canvas.fill_rect(chip, master::NAVY);
            canvas.fill_rect(Rect::new(chip.x, chip.y, chip.w, 1), master::SKY);
            note_box(chip);
            centered(canvas, &value, center(chip), WHITE, 2);
            if focused == Some(Target::Row(i)) {
                focus_ring(canvas, cell);
            }
        }
        let wide = !layout.hangar.portrait;
        let last = Game::setup_row_rect(layout, rows.len() - 1, rows.len());
        let bottom = (0..rows.len())
            .map(|i| {
                let r = Game::setup_row_rect(layout, i, rows.len());
                r.y + r.h
            })
            .max()
            .unwrap_or(last.y + last.h);
        // Five rows upright (FULL SCREEN offered) leave the keys less room:
        // they sit closer under the rows.
        let tight = !wide && rows.len() > 4;
        let y = bottom + if tight { 8 } else { 12 };
        label(canvas, "KEYS", (content.x + 4, y), DIM, Small::Label);
        // Upright the bomb and pause line is split to fit at scale 2.
        let mut keys: Vec<&str> = if wide {
            KEY_HELP[..5].to_vec()
        } else {
            let [bomb, pause] = KEY_HELP_SPLIT;
            vec![
                KEY_HELP[0],
                KEY_HELP[1],
                bomb,
                pause,
                KEY_HELP[3],
                KEY_HELP[4],
            ]
        };
        if self.fullscreen {
            keys.push(FULL_KEY_LINE);
        }
        for (k, line) in keys.iter().enumerate() {
            let k = k as i32;
            let at = if wide {
                (
                    content.x + 4 + (k % 2) * (content.w / 2),
                    y + 12 + (k / 2) * 16,
                )
            } else {
                (content.x + 4, y + if tight { 12 } else { 14 } + k * 16)
            };
            if at.1 + 14 <= content.y + content.h {
                label(canvas, line, at, master::SILVER, 2);
            }
        }
    }

    /// Whether `open`'s action plate asks SURE? (a new run with a run
    /// saved: DAILY's FLY TODAY, the seed entry's FLY CODE).
    fn panel_asked(&self, open: Open) -> bool {
        match self.drop_asked() {
            Some(Fresh::Daily) => open.station == Station::Daily,
            Some(Fresh::Code) => open.station == Station::Setup && self.hub.entry.is_some(),
            _ => false,
        }
    }

    /// SETUP's ASSIST page: GAME SPEED and EXTRA SHIELD as rows with their
    /// value, then what each does and, led by the tag, that assisted runs
    /// keep their own best and win no medals (decision 6).
    fn draw_assist(&self, canvas: &mut Canvas, layout: &Layout, focused: Option<Target>) {
        let content = layout.hangar.panel.content;
        let area = whole(layout);
        let rows = self.setup_page_rows(ASSIST_PAGE);
        for (i, control) in rows.iter().enumerate() {
            let cell = Game::assist_row_rect(layout, i);
            draw_box(canvas, cell, None);
            let ty = cell.y + (cell.h - 14) / 2;
            let (name, value) = match control {
                Control::Speed => (SPEED_ROW, assist::speed_text(self.assist.speed)),
                _ => (
                    SHIELD_ROW,
                    if self.assist.shield { "ON" } else { "OFF" }.to_string(),
                ),
            };
            label(canvas, name, (cell.x + 10, ty), WHITE, 2);
            let chip = Rect::new(cell.x + cell.w - 64, cell.y + 6, 56, cell.h - 12);
            canvas.fill_rect(chip, master::NAVY);
            canvas.fill_rect(Rect::new(chip.x, chip.y, chip.w, 1), master::SKY);
            note_box(chip);
            centered(canvas, &value, center(chip), WHITE, 2);
            if focused == Some(Target::Row(i)) {
                focus_ring(canvas, cell);
            }
        }
        let last = Game::assist_row_rect(layout, rows.len() - 1);
        let mut y = last.y + last.h + 14;
        let (about, records): (&[&str], &[&str]) = if layout.hangar.portrait {
            (&ASSIST_LINES_UPRIGHT, &RECORDS_UPRIGHT)
        } else {
            (&ASSIST_LINES_SIDEWAYS, &RECORDS_SIDEWAYS)
        };
        for line in about {
            label(canvas, line, (content.x + 4, y), master::SKY, 2);
            y += 18;
        }
        y += 10;
        // The tag as the HUD shows it (here at scale 2, beside scale-2
        // words), then what it means.
        let tag = draw_assist_tag_scaled(canvas, (content.x + 4, y - 1), 2, area);
        for (i, line) in records.iter().enumerate() {
            let at = if i == 0 {
                (tag.x + tag.w + 6, y)
            } else {
                (content.x + 4, y)
            };
            label(canvas, line, at, WHITE, 2);
            y += 18;
        }
    }

    /// The seed entry: what a code is, the eight wheels (the symbol in
    /// the window, its neighbours dim above and below, the cursor ringed),
    /// the wheels' status (how many set, CODE OK or CODE REFUSED, with
    /// why), that nothing is kept and the mode it flies at.
    fn draw_entry(&self, canvas: &mut Canvas, layout: &Layout, entry: &Entry) {
        let content = layout.hangar.panel.content;
        let wide = !layout.hangar.portrait;
        let middle = content.x + content.w / 2;
        centered(
            canvas,
            ENTRY_INTRO,
            (middle, content.y + 7),
            master::SILVER,
            2,
        );
        for i in 0..entry::CODE_LEN {
            let rect = Game::wheel_rect(layout, i);
            self.draw_wheel(canvas, rect, entry, i);
        }
        let (x, y) = Game::entry_status_at(layout);
        for (k, (text, colour)) in self.entry_lines(entry).iter().enumerate() {
            centered(canvas, text, (x, y + k as i32 * 18), *colour, 2);
        }
        if wide {
            centered(
                canvas,
                ENTRY_KEYS,
                (middle, content.y + content.h - 4),
                DIM,
                Small::KeyHelp,
            );
        }
    }

    /// One wheel: a drum with the symbol in its window, the neighbours
    /// dim above and below (tap one to bring it in), rolling a few px
    /// after a spin.
    fn draw_wheel(&self, canvas: &mut Canvas, rect: Rect, entry: &Entry, i: usize) {
        draw_box(canvas, rect, None);
        let slot = entry.slots[i];
        let (cx, cy) = center(rect);
        let roll = match entry.roll {
            Some((at, by, step)) if at == i && self.steps < step + entry::ROLL_STEPS => {
                by * (entry::ROLL_STEPS - (self.steps - step)) as i32
            }
            _ => 0,
        };
        // The window: a lit band across the drum's middle.
        let window = Rect::new(rect.x + 4, cy - 15, rect.w - 8, 30);
        canvas.fill_rect(window, master::NAVY);
        canvas.fill_rect(Rect::new(window.x, window.y, window.w, 1), master::SKY);
        note_box(window);
        let (above, below) = Entry::neighbours(slot);
        let symbol = slot.map_or('-', |at| char::from(entry::ALPHABET[at as usize]));
        let ink = if slot.is_some() { WHITE } else { DIM };
        centered(canvas, &symbol.to_string(), (cx, cy + roll), ink, 3);
        let reach = rect.h / 2 - 12;
        centered(canvas, &above.to_string(), (cx, cy - reach), DIM, 2);
        centered(canvas, &below.to_string(), (cx, cy + reach), DIM, 2);
        if entry.cursor == i {
            focus_ring(canvas, rect);
        }
    }

    /// The seed entry's status lines and colours: the wheels' state, then
    /// what a seeded run keeps and the mode it flies at.
    pub(crate) fn entry_lines(&self, entry: &Entry) -> Vec<(String, Rgb)> {
        let nudged = entry
            .nudge
            .filter(|&(at, _)| self.steps < at + entry::NUDGE_STEPS);
        let mut lines = match (entry.status(), nudged) {
            (_, Some((_, true))) => vec![(ENTRY_UNUSED.to_string(), GOLD)],
            (Status::Short(n), nudge) => {
                let colour = if nudge.is_some() {
                    GOLD
                } else {
                    master::SILVER
                };
                vec![(format!("{n} OF {} SET", entry::CODE_LEN), colour)]
            }
            (Status::Ready(_), _) => vec![(CODE_OK.to_string(), GREEN)],
            (Status::Refused, _) => vec![
                (CODE_REFUSED.to_string(), master::SALMON),
                (CODE_WHY.to_string(), master::SALMON),
            ],
        };
        if lines.len() == 1 {
            lines.push((ENTRY_KEEPS.to_string(), master::SILVER));
        }
        lines.push((format!("FLIES AT {}", self.seeded_mode().name()), WHITE));
        lines
    }

    /// DAILY: the day's date, what it is, the day's route (what the seed
    /// alone fixes: the sector 1 patrol, the six pairs of cards, the
    /// final), the day's best, tries and the hours to the next route.
    fn draw_daily(&self, canvas: &mut Canvas, layout: &Layout, content: Rect) {
        let area = whole(layout);
        let wide = !layout.hangar.portrait;
        let small = if wide {
            Size::Scale(2)
        } else {
            Size::Small(Small::Label)
        };
        let mut y = content.y + 2;
        label(canvas, "ONE ROUTE A DAY", (content.x + 4, y), WHITE, 2);
        y += 18;
        label(
            canvas,
            "NORMAL PACE, NO SHIELD",
            (content.x + 4, y),
            master::SILVER,
            small,
        );
        y += if wide { 26 } else { 18 };
        label(canvas, "ROUTE", (content.x + 4, y), DIM, small);
        y += if wide { 18 } else { 12 };
        let next = Progress {
            runs: self.progress.runs.saturating_add(1),
            ..self.progress
        };
        let route = rules::daily_route(self.today(), next.unlocks());
        let pitch = if wide { 40 } else { 28 };
        let columns: Vec<Vec<Node>> = route
            .nodes
            .iter()
            .map(|column| column.iter().flatten().copied().collect())
            .collect();
        for (i, column) in columns.iter().enumerate() {
            let x = content.x + 6 + i as i32 * pitch;
            for (k, &node) in column.iter().enumerate() {
                let top = y + k as i32 * 20 + if column.len() == 1 { 10 } else { 0 };
                node_at(canvas, node, (x, top), true, area);
            }
            if i + 1 < columns.len() {
                canvas.fill_rect(Rect::new(x + 18, y + 18, pitch - 20, 1), master::NIGHT);
            }
        }
        y += 50;
        let today = self.daily_today();
        let row = |canvas: &mut Canvas, name: &str, value: String, y: i32, colour: Rgb| {
            label(canvas, name, (content.x + 4, y), DIM, 2);
            label_right(canvas, &value, (content.x + content.w - 4, y), colour, 2);
        };
        let best = match today.best {
            0 => "-".to_string(),
            best => best.to_string(),
        };
        row(canvas, "BEST TODAY", best, y, WHITE);
        row(canvas, "TRIES", today.tries.to_string(), y + 20, WHITE);
        let hours = rules::hours_left(self.clock_ms);
        row(
            canvas,
            "NEW ROUTE IN",
            format!("{hours} H"),
            y + 40,
            master::SKY,
        );
        // The day's code, to share (round fourteen).
        let code = SeedCode::from_seed(rules::daily_seed(self.today())).spaced();
        row(canvas, "CODE", code, y + 60, WHITE);
    }

    /// The game over's plates, where ACTIVE and BOMB were: HANGAR (NEW
    /// INSIDE when something lit) and FLY AGAIN.
    pub(super) fn draw_over_plates(&self, canvas: &mut Canvas, layout: &Layout) -> bool {
        let Some((hangar, again)) = self.over_plates(layout) else {
            return false;
        };
        let portrait = layout.hangar.portrait;
        draw_box(canvas, hangar, None);
        let scale = if portrait { 2 } else { 3 };
        let inside = self.new_inside();
        let (cx, cy) = center(hangar);
        let word_y = if inside { cy - 6 } else { cy };
        centered(canvas, "HANGAR", (cx, word_y), WHITE, scale);
        let under = (cx, word_y + 7 * scale / 2 + 10);
        if inside {
            let s = if portrait { 1 } else { 2 };
            let size = if portrait {
                Size::Small(Small::New)
            } else {
                Size::Scale(2)
            };
            centered(canvas, "NEW INSIDE", under, GOLD, size);
            // Inside the plate's corner: above it sits PAUSE sideways.
            let (w, _) = tag_size(s);
            new_tag(canvas, (hangar.x + hangar.w - w - 4, hangar.y + 4), s);
        } else if !portrait {
            centered(canvas, "KEY H", under, DIM, Small::KeyHelp);
        }
        draw_box(canvas, again, None);
        centered(canvas, "FLY AGAIN", center(again), WHITE, 2);
        true
    }
}

/// Where the BRIEFING board's legend starts: its first icon's top left.
pub fn board_origin(wall: &HangarLayout) -> (i32, i32) {
    let board = wall.board;
    (board.x + if wall.portrait { 14 } else { 130 }, board.y + 14)
}

/// Whether a light-up's sign is on at `age`: on from `LIGHT_SIGN_ON`, one
/// blink off (19 to 22), then on to stay: two flashes in a second.
fn sign_on(age: u64) -> bool {
    matches!(age, 15..=18) || age >= 23
}
