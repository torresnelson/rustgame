//! Drawing Garden: a steam greenhouse at night (dark glass in deep brass
//! frames, the vents the pests creep from, steam drifting, the brick
//! potting floor behind a rail), the seedling pots in the wave's glaze
//! (four damage stages; blighted ones violet with wilted leaves hanging
//! over the rim), the cogchain, springer, sower and smogcrab, the
//! sprinkler bot and its jets as layered sprites, bursts, pop-ups, the
//! shake and the gated flash, the HUD and the screens. Sprites come from
//! `sprites`, colours from `palette`, the shared pieces (layers, sized
//! blasts, banners, the title and game over screens, juice) from
//! `sandbox_ui`; everything on the field is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{self, BOT, CRAB, HEAD, JET, LIFE, LINK, SOWER, SPRINGER};
use garden_core::{
    CROSSER_H, CROSSER_W, Crawler, DROPPER_H, DROPPER_W, JUMPER_H, JUMPER_W, POT_HP, SHOT_H,
    SHOT_W, ZONE_TOP, ZONE_TOP_ROW,
};
use sandbox_ui::Canvas;
use sandbox_ui::pixel::blast::{BlastSize, BlastTones, draw_sized};
use sandbox_ui::pixel::palette::{BLACK, WHITE};
use sandbox_ui::pixel::sprite::{Layers, Look, beat, frame};
use sandbox_ui::pixel::{Dither, Sprite, banner, dither, fill, hash, logo, outlined};
use sandbox_ui::widgets::{
    DIM, GOLD, Legend, Over, Prompt, Title, center, centered, draw_box, draw_button,
    draw_sound_button, game_over, label, life_box, stat_box, title_card,
};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// Steps a shot link's burst lasts; a pest's a little longer, a pot's
/// shorter, the bot's twice it.
pub const BOOM_STEPS: u32 = 20;
/// The glass panes' width and the transoms' rows (field px).
const PANE: i32 = 48;
const TRANSOMS: [i32; 2] = [96, 192];
/// The side vents the cogchain creeps from: their height (field px).
const VENT_H: i32 = 14;
/// A steam puff rises this many px over its life of this many steps.
const STEAM_RISE: i32 = 40;
const STEAM_LIFE: u64 = 160;

/// How far up and left of its hit box a sprite of `size` sits.
fn inset(size: (i32, i32), (w, h): (f32, f32)) -> (i32, i32) {
    ((size.0 - w as i32) / 2, (size.1 - h as i32) / 2)
}

/// The size, colours and length of an effect.
fn boom_look(what: What) -> (BlastSize, &'static BlastTones, u32) {
    match what {
        What::Link => (BlastSize::Small, &palette::COGS, BOOM_STEPS),
        What::Pot => (BlastSize::Small, &palette::CLAY, BOOM_STEPS - 6),
        What::Pest => (BlastSize::Medium, &palette::COGS, BOOM_STEPS + 6),
        What::Bot => (BlastSize::Large, &palette::SPLASH, 2 * BOOM_STEPS),
    }
}

/// Where the field's things land on the canvas: the field's top-left
/// (moved by a shake) and the field itself, which clips them.
#[derive(Clone, Copy)]
struct View {
    origin: (i32, i32),
    area: Rect,
}

impl View {
    fn at(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.origin.0 + x.round() as i32,
            self.origin.1 + y.round() as i32,
        )
    }

    /// Draw `actor` centred on a hit box of `size` at its top-left
    /// `corner`, keyed in black.
    fn actor(
        &self,
        canvas: &mut Canvas,
        actor: Layers,
        corner: (f32, f32),
        size: (f32, f32),
        look: Look,
    ) {
        let (ix, iy) = inset(actor.size(), size);
        let (x, y) = self.at(corner);
        actor.draw_keyed(canvas, (x - ix, y - iy), look, BLACK, self.area);
    }
}

/// A pot's damage stage, 0 (whole) to 3 (broken), from its hits left.
pub fn stage(hp: u8) -> usize {
    usize::from(POT_HP - hp.clamp(1, POT_HP))
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some(at) = layout.title_pos {
            logo(canvas, "GARDEN", at, 3, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "WAVE" => self.field.wave + 1,
                _ => {
                    life_box(canvas, rect, name, self.field.lives, Layers::new(&LIFE));
                    continue;
                }
            };
            stat_box(canvas, rect, name, &value.to_string());
        }
        let help = match self.input {
            InputKind::Touch => layout.touch_help,
            _ => layout.keys_help,
        };
        let (x, y) = layout.help_pos;
        for (i, line) in help.iter().enumerate() {
            if layout.title_pos.is_some() {
                let at = (x, y + i as i32 * 10 * layout.help_scale);
                label(canvas, line, at, DIM, layout.help_scale);
            } else {
                centered(canvas, line, (x, y), DIM, layout.help_scale);
            }
        }
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let shown = match (self.phase, button.label) {
                (Phase::Paused, "II") => Button::new(button.action, ">", button.rect),
                (Phase::Paused, _) => Button::new(button.action, "GO ON", button.rect),
                _ => button.clone(),
            };
            draw_button(canvas, &shown, WHITE);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let area = layout.field_rect();
        draw_greenhouse(canvas, area, self.steps);
        let (dx, dy) = self.shake.offset(self.steps, self.motion);
        let view = View {
            origin: (area.x + dx, area.y + dy),
            area,
        };
        let field = &self.field;
        let glaze = palette::glaze(field.wave);
        for (cell, pot) in field.pots.iter() {
            let layers = sprites::pot(stage(pot.hp), glaze, pot.blighted);
            let at = view.at((cell.0 as f32 * CELL, cell.1 as f32 * CELL));
            Layers::new(&layers).draw_keyed(canvas, at, Look::PLAIN, BLACK, area);
        }
        let live = self.phase != Phase::Ready || self.demo();
        if live {
            for crawler in &field.crawlers {
                self.draw_crawler(canvas, view, crawler);
            }
        }
        if let Some(crab) = field.crosser {
            let rect = crab.rect();
            let legs = frame(self.steps, 10, 2);
            let size = (CROSSER_W, CROSSER_H);
            view.actor(
                canvas,
                Layers::new(CRAB[legs]),
                (rect.x, rect.y),
                size,
                Look::PLAIN,
            );
        }
        if let Some(sower) = field.dropper {
            let rotor = frame(self.steps, 3, 2);
            let size = (DROPPER_W, DROPPER_H);
            let actor = Layers::new(SOWER[rotor]);
            view.actor(canvas, actor, (sower.x, sower.y), size, Look::PLAIN);
        }
        if let Some(springer) = field.jumper {
            let pose = usize::from(springer.vy >= 0.0);
            let look = if springer.vx < 0.0 {
                Look::FLIP_X
            } else {
                Look::PLAIN
            };
            let size = (JUMPER_W, JUMPER_H);
            let actor = Layers::new(SPRINGER[pose]);
            view.actor(canvas, actor, (springer.x, springer.y), size, look);
        }
        for boom in &self.booms {
            self.draw_boom(canvas, view, boom);
        }
        if let Some(rect) = field.shot_rect() {
            let jet = Sprite::new(&JET[frame(self.steps, 3, 2)]);
            let (ix, iy) = inset(jet.size(), (SHOT_W, SHOT_H));
            let (x, y) = view.at((rect.x, rect.y));
            jet.draw_keyed(canvas, (x - ix, y - iy), &palette::JET, BLACK, area);
        }
        if field.respawn == 0 && self.phase != Phase::Over {
            let tread = ((field.shooter.0 + field.shooter.1) / 3.0) as usize % 2;
            let size = (SHOOTER_W, SHOOTER_H);
            view.actor(
                canvas,
                Layers::new(BOT[tread]),
                field.shooter,
                size,
                Look::PLAIN,
            );
        }
        if self.phase == Phase::Playing || self.demo() {
            self.popups
                .draw_offset(canvas, view.origin, area, self.steps, self.motion);
        }
        self.flash.draw(canvas, area, self.steps, self.motion);
        if !self.sound_on {
            let at = (area.x + area.w / 2, area.y + 26);
            outlined(canvas, "SOUND OFF", at, DIM, BLACK, 2, area);
        }
    }

    /// Every link where it glides, turning out of step with its
    /// neighbours, tail first so each link sits over the one behind;
    /// the head last, facing its way.
    fn draw_crawler(&self, canvas: &mut Canvas, view: View, crawler: &Crawler) {
        let size = (CELL, CELL);
        for i in (0..crawler.segments.len()).rev() {
            let corner = crawler.segment_pos(i);
            if i == 0 {
                let legs = frame(self.steps, 6, 2);
                let look = if crawler.dir < 0 {
                    Look::FLIP_X
                } else {
                    Look::PLAIN
                };
                view.actor(canvas, Layers::new(HEAD[legs]), corner, size, look);
            } else {
                let (x, _) = view.at(corner);
                let turn = beat(self.steps, x, 5, 2);
                view.actor(canvas, Layers::new(LINK[turn]), corner, size, Look::PLAIN);
            }
        }
    }

    /// A burst: a shot link shows as a white silhouette a moment (its
    /// hit flash) before it bursts.
    fn draw_boom(&self, canvas: &mut Canvas, view: View, boom: &Boom) {
        let age = self.steps.saturating_sub(boom.step);
        let (cx, cy) = view.at(boom.at);
        if boom.what == What::Link && age < LINK_FLASH {
            let actor = Layers::new(LINK[0]);
            let (w, h) = actor.size();
            let at = (cx - w / 2, cy - h / 2);
            actor.draw_white(canvas, at, Look::PLAIN, Some(BLACK), view.area);
            return;
        }
        let late = if boom.what == What::Link {
            LINK_FLASH
        } else {
            0
        };
        let (size, tones, steps) = boom_look(boom.what);
        let age = age.saturating_sub(late) as u32;
        let seed = (boom.at.0 * 7.0 + boom.at.1 * 13.0) as i64;
        draw_sized(canvas, size, tones, (cx, cy), (age, steps), seed, view.area);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        match self.phase {
            Phase::Ready if self.demo() => {
                sandbox_ui::attract::overlay(canvas, area, self.steps, Prompt::start(self.input));
            }
            Phase::Ready => self.draw_title(canvas, area),
            Phase::Paused => self.draw_pause(canvas, layout),
            Phase::Over => {
                let ready = self.steps >= self.over_step + RESTART_STEPS;
                let over = Over {
                    score: u64::from(self.field.score),
                    best: u64::from(self.best),
                    new_best: self.new_best,
                    prompt: if ready {
                        Prompt::restart(self.input)
                    } else {
                        ""
                    },
                    step: self.steps,
                };
                let (w, h) = over.size();
                let rect = Rect::new(area.x + (area.w - w) / 2, area.y + 130 - h / 2, w, h);
                game_over(canvas, rect, &over);
            }
            Phase::Playing => {
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, until)) = banner {
                    let age = self.steps + BANNER_STEPS - until;
                    self.draw_banner(canvas, area, text, age);
                }
            }
        }
    }

    /// The pause box: PAUSED, how to go on, and the reduced-motion switch.
    fn draw_pause(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let button = self.motion_button(layout);
        let rect = Rect::new(middle - 120, button.y - 66, 240, 110);
        draw_box(canvas, rect, None);
        centered(canvas, "PAUSED", (middle, rect.y + 20), GOLD, 2);
        let prompt = Prompt::pause(self.input);
        centered(canvas, prompt, (middle, rect.y + 44), WHITE, 2);
        draw_box(canvas, button, None);
        let text = match self.input {
            InputKind::Keys => format!("R {}", self.motion.label()),
            _ => self.motion.label().to_string(),
        };
        centered(canvas, &text, center(button), WHITE, 2);
    }

    /// A banner on a band opening across the upper middle of the field:
    /// leaf green for a wave, sky blue for an extra bot, red with stripes
    /// when the bot is down.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let (band, open) = banner::opening(area, area.y + 110, 26, age, BANNER_GROW);
        let (colors, stripes) = match text {
            "EXTRA LIFE" => (palette::PLATE_LIFE, None),
            "BOT DOWN" => (palette::PLATE_HIT, Some((BLACK, self.steps as i32 / 2))),
            _ => (palette::PLATE_WAVE, None),
        };
        banner::plate(canvas, band, colors, stripes, area);
        if open {
            let middle = area.x + area.w / 2;
            outlined(canvas, text, (middle, band.y + 12), GOLD, BLACK, 2, area);
        }
    }

    /// The ready screen on a card over the greenhouse: the logo, a
    /// tagline, how to start, the best, and who is who with what each
    /// pest does, each in its own motion.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let legend = [
            Legend {
                art: Layers::new(HEAD[frame(self.steps, 6, 2)]),
                text: "COGCHAIN SPLITS",
            },
            Legend {
                art: Layers::new(SPRINGER[frame(self.steps, 14, 2)]),
                text: "SPRINGER EATS POTS",
            },
            Legend {
                art: Layers::new(SOWER[frame(self.steps, 3, 2)]),
                text: "SOWER PLANTS POTS",
            },
            Legend {
                art: Layers::new(CRAB[frame(self.steps, 10, 2)]),
                text: "SMOGCRAB BLIGHTS",
            },
        ];
        let title = Title {
            logo: "GARDEN",
            look: palette::LOGO,
            tagline: "GUARD THE SEEDLINGS",
            prompt: Prompt::start(self.input),
            best: Some(u64::from(self.best)),
            legend: &legend,
            step: self.steps,
        };
        let inside = Rect::new(area.x + 8, area.y + 16, area.w - 16, area.h - 32);
        title_card(canvas, inside, &title);
    }
}

/// The greenhouse at night: the glass in three dark bands with dithered
/// seams and faint reflections, the frame's mullions and transoms, the
/// ceiling grille and the side vents, steam rising from the vents, and
/// the brick potting floor behind its rail.
fn draw_greenhouse(canvas: &mut Canvas, area: Rect, steps: u64) {
    let zone = ZONE_TOP as i32;
    let bands = [0, TRANSOMS[0], TRANSOMS[1], zone];
    for (i, glass) in palette::GLASS.iter().enumerate() {
        let band = Rect::new(area.x, area.y + bands[i], area.w, bands[i + 1] - bands[i]);
        fill(canvas, band, area, *glass);
    }
    // Reflections: two short diagonal streaks in each pane, placed by a
    // steady hash so they never flicker.
    for pane in 0..area.w / PANE {
        for (row, &top) in bands[..3].iter().enumerate() {
            let k = i64::from(pane * 3) + row as i64;
            let x0 = area.x + pane * PANE + 8 + (hash(k, 1, 13) * 16.0) as i32;
            let y0 = area.y + top + 14 + (hash(k, 2, 13) * 40.0) as i32;
            let long = 10 + (hash(k, 3, 13) * 10.0) as i32;
            for (dx, len) in [(0, long), (5, long / 2)] {
                for d in 0..len {
                    let at = Rect::new(x0 + dx + d, y0 + len - d, 1, 1);
                    fill(canvas, at, area, palette::GLINT);
                }
            }
        }
    }
    let [frame_lit, frame_shade] = palette::FRAME;
    for x in (PANE..area.w).step_by(PANE as usize) {
        fill(
            canvas,
            Rect::new(area.x + x - 1, area.y, 2, zone),
            area,
            frame_lit,
        );
        fill(
            canvas,
            Rect::new(area.x + x + 1, area.y, 1, zone),
            area,
            frame_shade,
        );
    }
    for y in TRANSOMS {
        fill(
            canvas,
            Rect::new(area.x, area.y + y - 1, area.w, 2),
            area,
            frame_lit,
        );
        fill(
            canvas,
            Rect::new(area.x, area.y + y + 1, area.w, 1),
            area,
            frame_shade,
        );
    }
    // The ceiling grille the sower drops through.
    fill(
        canvas,
        Rect::new(area.x, area.y, area.w, 3),
        area,
        frame_shade,
    );
    for x in (2..area.w).step_by(6) {
        fill(canvas, Rect::new(area.x + x, area.y, 3, 2), area, BLACK);
    }
    // The side vents the cogchain creeps from, steam puffing out.
    for left in [true, false] {
        let x = if left { area.x } else { area.x + area.w - 8 };
        fill(canvas, Rect::new(x, area.y + 2, 8, VENT_H), area, frame_lit);
        let mouth = Rect::new(x + usize::from(left) as i32, area.y + 4, 7, VENT_H - 4);
        fill(canvas, mouth, area, BLACK);
        for k in 0..2 {
            let age = (steps + k * STEAM_LIFE / 2 + u64::from(left) * 40) % STEAM_LIFE;
            let rise = (age as i32 * STEAM_RISE) / STEAM_LIFE as i32;
            let grow = 2 + (age as i32 * 6) / STEAM_LIFE as i32;
            let px = if left {
                x + 8 + rise / 2
            } else {
                x - grow - rise / 2
            };
            let puff = Rect::new(px, area.y + VENT_H + 4 + rise, grow * 2, grow);
            let tone = palette::STEAM[usize::from(age > STEAM_LIFE / 2)];
            dither(canvas, puff, Dither::Half, tone, area);
        }
    }
    // The potting floor: bricks in courses, each lit along its top, the
    // joints offset course to course, behind a rail.
    let [brick, lit, mortar] = palette::BRICKS;
    fill(
        canvas,
        Rect::new(area.x, area.y + zone, area.w, area.h - zone),
        area,
        brick,
    );
    for row in ZONE_TOP_ROW..garden_core::ROWS {
        let y = area.y + row * CELL as i32;
        fill(canvas, Rect::new(area.x, y, area.w, 1), area, mortar);
        fill(canvas, Rect::new(area.x, y + 1, area.w, 1), area, lit);
        let offset = if row % 2 == 0 { 0 } else { 12 };
        for x in (offset..area.w).step_by(24) {
            fill(
                canvas,
                Rect::new(area.x + x, y, 1, CELL as i32),
                area,
                mortar,
            );
        }
    }
    fill(
        canvas,
        Rect::new(area.x, area.y + zone - 2, area.w, 2),
        area,
        frame_lit,
    );
}
