//! Drawing Swarm: a garden at night under a dim moon (banded sky, far
//! trees, a picket fence, the lawn), living hedges of leaves that show
//! bare twigs where they were chewed, the bugs, the queen moth and the
//! sprayer as layered sprites, squashes, splashes and the queen's
//! points, the shake and the gated flash, the HUD and the screens.
//! Sprites come from `sprites`, colours from `palette`, the shared pieces
//! (layers, sized blasts, banners, the title and game over screens,
//! juice) from `sandbox_ui`; everything on the field is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{self, DROP, LEAVES, LIFE_ICON, QUEEN, SHOT, SPRAYER, TWIGS};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::blast::{BlastSize, BlastTones, draw_sized};
use sandbox_ui::pixel::palette::{self as master, BLACK, WHITE, solid};
use sandbox_ui::pixel::sprite::{Layers, Look, beat, frame};
use sandbox_ui::pixel::{
    Dither, Drift, Layer, Sprite, Starfield, banner, dither, fill, hash, logo, outlined, sphere,
};
use sandbox_ui::widgets::{
    DIM, GOLD, Legend, Over, Prompt, Title, centered, draw_box, draw_button, draw_sound_button,
    game_over, label, stat_box, title_card,
};
use swarm_core::{
    BOMB_H, BOMB_W, CREATURE_H, CREATURE_W, GROUND_Y, HEDGE_COLUMNS, HEDGE_ROWS, Hedge, PX,
    QUEEN_H, QUEEN_W, QUEEN_Y, SHOT_H, SHOT_W, SPRAYER_H, SPRAYER_W, bomb_rect, shot_rect,
};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// Steps a squashed bug's burst lasts; the queen's and a drop's are
/// near it, the sprayer's twice it.
pub const BOOM_STEPS: u32 = 20;

/// Far and near stars over the garden, still dimmer than anything
/// alive; they drift down very slowly.
const LAYERS: [Layer; 2] = [
    Layer {
        count: 40,
        speed: 0.02,
        color: master::STAR_FAR,
    },
    Layer {
        count: 12,
        speed: 0.05,
        color: master::GREY,
    },
];

const STARS: Starfield<'static> = Starfield {
    width: FIELD_W as i32,
    height: 220,
    layers: &LAYERS,
    drift: Drift::Down,
};

/// Where each sky band starts (field px from the top), darkest first.
const BANDS: [i32; 3] = [0, 120, 240];
/// The moon's middle (field px) and radius.
const MOON_AT: (i32, i32) = (258, 70);
const MOON_R: i32 = 18;
/// The far trees: their middles and crowns' radii (field px).
const TREES: [(i32, i32); 9] = [
    (14, 16),
    (48, 22),
    (88, 14),
    (124, 20),
    (166, 16),
    (204, 24),
    (246, 15),
    (280, 21),
    (316, 17),
];
/// The trees' crowns sit on this line, the fence's pickets rise from the
/// ground to this one.
const TREE_LINE: i32 = 352;
const FENCE_TOP: i32 = 344;

/// How far up and left of its hit box a sprite of `size` sits.
fn inset(size: (i32, i32), (w, h): (f32, f32)) -> (i32, i32) {
    ((size.0 - w as i32) / 2, (size.1 - h as i32) / 2)
}

/// The size, colours and length of an effect.
fn boom_look(what: What) -> (BlastSize, &'static BlastTones, u32) {
    match what {
        What::Bug(_) => (BlastSize::Small, &palette::SQUASH, BOOM_STEPS),
        What::Drop => (BlastSize::Small, &palette::SQUASH, BOOM_STEPS - 6),
        What::Queen => (BlastSize::Medium, &palette::SQUASH, BOOM_STEPS + 6),
        What::Sprayer => (BlastSize::Large, &palette::SPLASH, 2 * BOOM_STEPS),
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
}

/// How long (steps) a bug holds each pose of its idle: a wasp's wings
/// blur, a beetle works its jaws, a mite glances about.
fn idle_hold(kind: Kind) -> u64 {
    match kind {
        Kind::Wasp => 4,
        Kind::Beetle => 18,
        Kind::Mite => 30,
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some(at) = layout.title_pos {
            logo(canvas, "SWARM", at, 4, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "WAVE" => self.field.wave + 1,
                _ => {
                    stat_box(canvas, rect, name, "");
                    self.draw_lives(canvas, rect);
                    continue;
                }
            };
            stat_box(canvas, rect, name, &value.to_string());
        }
        if self.input == InputKind::Keys {
            for (i, line) in layout.help.iter().enumerate() {
                let (x, y) = layout.help_pos;
                label(canvas, line, (x, y + i as i32 * 20), DIM, 2);
            }
        }
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let color = if self.lit(button.action) { GOLD } else { WHITE };
            draw_button(canvas, button, color);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// Sprayers left as small sprayers (one and a count when they do not
    /// fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.field.lives as i32;
        let (x, y) = center(rect);
        let icon = Sprite::new(&LIFE_ICON);
        let (w, _) = icon.size();
        let fit = (rect.w - 8) / (w + 2);
        if lives <= fit {
            let width = lives * (w + 2) - 2;
            for i in 0..lives {
                let at = (x - width / 2 + i * (w + 2), y);
                icon.draw(canvas, at, &palette::SPRAYER, rect);
            }
        } else {
            icon.draw(canvas, (x - 22, y), &palette::SPRAYER, rect);
            label(canvas, &format!("X{lives}"), (x - 8, y - 1), WHITE, 2);
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let area = layout.field_rect();
        draw_backdrop(canvas, area, self.steps);
        let (dx, dy) = self.shake.offset(self.steps, self.motion);
        let view = View {
            origin: (area.x + dx, area.y + dy),
            area,
        };
        let field = &self.field;
        let whole = Hedge::new(0);
        for hedge in &field.hedges {
            draw_hedge(canvas, view, hedge, &whole);
        }
        if self.phase == Phase::Ready && !self.demo() {
            return;
        }
        let pose = usize::from(field.frame) * 2;
        for creature in field.creatures.iter().filter(|c| c.alive) {
            let rect = field.creature_rect(creature);
            let (x, y) = view.at((rect.x, rect.y));
            let idle = beat(self.steps, x, idle_hold(creature.kind), 2);
            let actor = Layers::new(sprites::bug(creature.kind)[pose + idle]);
            let (ix, iy) = inset(actor.size(), (CREATURE_W, CREATURE_H));
            actor.draw_keyed(canvas, (x - ix, y - iy), Look::PLAIN, BLACK, area);
        }
        if let Some(queen) = field.queen {
            let actor = Layers::new(QUEEN[frame(self.steps, 6, 2)]);
            let (ix, iy) = inset(actor.size(), (QUEEN_W, QUEEN_H));
            let (x, y) = view.at((queen.x, QUEEN_Y));
            actor.draw_keyed(canvas, (x - ix, y - iy), Look::PLAIN, BLACK, area);
        }
        for boom in &self.booms {
            self.draw_boom(canvas, view, boom);
        }
        let jet = Sprite::new(&SHOT[frame(self.steps, 3, 2)]);
        for shot in &field.shots {
            let rect = shot_rect(shot);
            let (x, y) = view.at((rect.x, rect.y));
            let (ix, iy) = inset(jet.size(), (SHOT_W, SHOT_H));
            jet.draw_keyed(canvas, (x - ix, y - iy), &palette::SHOT, BLACK, area);
        }
        if field.respawn == 0 && self.phase != Phase::Over {
            let roll = ((field.sprayer_x / 4.0) as usize) % 2;
            let actor = Layers::new(SPRAYER[roll]);
            let (ix, iy) = inset(actor.size(), (SPRAYER_W, SPRAYER_H));
            let (x, y) = view.at((field.sprayer_x, SPRAYER_Y));
            actor.draw_keyed(canvas, (x - ix, y - iy), Look::PLAIN, BLACK, area);
        }
        // The drops come last, over everything: they are the danger.
        let drop = Sprite::new(&DROP[frame(self.steps, 6, 2)]);
        for bomb in &field.bombs {
            let rect = bomb_rect(bomb);
            let (x, y) = view.at((rect.x, rect.y));
            let (ix, iy) = inset(drop.size(), (BOMB_W, BOMB_H));
            drop.draw_keyed(canvas, (x - ix, y - iy), &palette::DROP, BLACK, area);
        }
        if self.phase == Phase::Playing || self.demo() {
            self.popups
                .draw_offset(canvas, view.origin, area, self.steps, self.motion);
        }
        self.flash.draw(canvas, area, self.steps, self.motion);
        if !self.sound_on {
            // On the soil under the lawn, where nothing moves.
            let (_, ground) = layout.to_canvas((0.0, GROUND_Y));
            let at = (area.x + 66, ground + 8);
            outlined(canvas, "SOUND OFF", at, DIM, BLACK, 2, area);
        }
    }

    /// A squash, burst or splash: a squashed bug shows as a white
    /// silhouette a moment (its hit flash) before it bursts.
    fn draw_boom(&self, canvas: &mut Canvas, view: View, boom: &Boom) {
        let age = self.steps.saturating_sub(boom.step);
        let (cx, cy) = view.at(boom.at);
        if let What::Bug(kind) = boom.what
            && age < SQUASH_FLASH
        {
            let actor = Layers::new(sprites::bug(kind)[0]);
            let (w, h) = actor.size();
            let at = (cx - w / 2, cy - h / 2);
            let white = |_, _| solid(WHITE);
            actor.draw_swapped(canvas, at, Look::PLAIN, Some(BLACK), white, view.area);
            return;
        }
        let late = if matches!(boom.what, What::Bug(_)) {
            SQUASH_FLASH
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
                let rect = Rect::new(area.x + (area.w - w) / 2, area.y + 120 - h / 2, w, h);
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
        let rect = Rect::new(middle - 116, button.y - 66, 232, 110);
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

    /// A banner on a band opening above the hedges: leaf green for a
    /// wave, sky blue for an extra life, red with stripes for a sting.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let y = area.y + 250;
        let (band, open) = banner::opening(area, y, 26, age, BANNER_GROW);
        let (colors, stripes) = match text {
            "EXTRA LIFE" => (palette::PLATE_LIFE, None),
            "STUNG!" => (palette::PLATE_HIT, Some((BLACK, self.steps as i32 / 2))),
            _ => (palette::PLATE_WAVE, None),
        };
        banner::plate(canvas, band, colors, stripes, area);
        if open {
            let middle = area.x + area.w / 2;
            outlined(canvas, text, (middle, band.y + 12), GOLD, BLACK, 2, area);
        }
    }

    /// The ready screen on a card over the garden: the logo, a tagline,
    /// how to start, the best, and the swarm itself (each bug in its
    /// idle, the queen beating her wings).
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let bug = |kind: Kind, lag: u64| {
            let idle = frame(self.steps + lag, idle_hold(kind), 2);
            let step = frame(self.steps + lag, 24, 2) * 2;
            Layers::new(sprites::bug(kind)[step + idle])
        };
        let legend = [
            Legend {
                art: bug(Kind::Wasp, 0),
                text: "WASP",
            },
            Legend {
                art: bug(Kind::Beetle, 7),
                text: "BEETLE",
            },
            Legend {
                art: bug(Kind::Mite, 13),
                text: "MITE",
            },
            Legend {
                art: Layers::new(QUEEN[frame(self.steps, 6, 2)]),
                text: "QUEEN MOTH",
            },
        ];
        let title = Title {
            logo: "SWARM",
            look: palette::LOGO,
            tagline: "SAVE THE GARDEN",
            prompt: Prompt::start(self.input),
            best: Some(u64::from(self.best)),
            legend: &legend,
            step: self.steps,
        };
        let inside = Rect::new(area.x + 12, area.y + 12, area.w - 24, area.h - 24);
        title_card(canvas, inside, &title);
    }
}

/// The night garden: banded sky with 2 x 2 dithered seams, the far
/// stars, the moon, the trees' dark crowns, a picket fence and the lawn.
fn draw_backdrop(canvas: &mut Canvas, area: Rect, steps: u64) {
    let ground = GROUND_Y as i32;
    for (i, &top) in BANDS.iter().enumerate() {
        let bottom = BANDS.get(i + 1).copied().unwrap_or(ground);
        let band = Rect::new(area.x, area.y + top, area.w, bottom - top);
        fill(canvas, band, area, palette::SKY_BANDS[i]);
        if i > 0 {
            let seam = Rect::new(area.x, area.y + top - 2, area.w, 2);
            dither(canvas, seam, Dither::Half, palette::SKY_BANDS[i], area);
        }
    }
    let sky = Rect::new(area.x, area.y, area.w, 220);
    STARS.draw(canvas, sky, steps as f32, 0.0, steps);
    let moon = (area.x + MOON_AT.0, area.y + MOON_AT.1);
    sphere(canvas, moon, MOON_R, palette::MOON, true, area);
    draw_trees(canvas, area);
    draw_fence(canvas, area);
    draw_lawn(canvas, area);
}

/// The far trees: round crowns in one dark tone, a dithered fringe on
/// top so they sit soft against the sky.
fn draw_trees(canvas: &mut Canvas, area: Rect) {
    for x in (0..area.w).step_by(2) {
        let top = TREES
            .iter()
            .map(|&(cx, r)| {
                let d = (x + 1 - cx) as f32;
                let r = r as f32;
                if d.abs() < r {
                    TREE_LINE - (r * r - d * d).sqrt() as i32
                } else {
                    TREE_LINE
                }
            })
            .min()
            .unwrap_or(TREE_LINE);
        let crown = Rect::new(area.x + x, area.y + top, 2, FENCE_TOP + 8 - top);
        fill(canvas, crown, area, palette::TREES);
        let fringe = Rect::new(area.x + x, area.y + top - 2, 2, 2);
        dither(canvas, fringe, Dither::Half, palette::TREES, area);
    }
}

/// A picket fence along the back of the lawn: pointed pickets lit on
/// their left, two rails across.
fn draw_fence(canvas: &mut Canvas, area: Rect) {
    let [shade, wood, lit] = palette::FENCE;
    let ground = GROUND_Y as i32;
    for rail in [FENCE_TOP + 10, FENCE_TOP + 26] {
        fill(
            canvas,
            Rect::new(area.x, area.y + rail, area.w, 3),
            area,
            shade,
        );
    }
    for x in (2..area.w).step_by(12) {
        let picket = |dx: i32, w: i32, top: i32, color: Rgb, canvas: &mut Canvas| {
            let rect = Rect::new(area.x + x + dx, area.y + top, w, ground - top);
            fill(canvas, rect, area, color);
        };
        picket(0, 6, FENCE_TOP + 2, wood, canvas);
        picket(2, 2, FENCE_TOP, wood, canvas);
        picket(0, 1, FENCE_TOP + 2, lit, canvas);
        picket(5, 1, FENCE_TOP + 2, shade, canvas);
    }
}

/// The lawn under the sprayer: a lit edge of grass with blades rising
/// into the fence, then dark soil with a few pebbles (placed by a steady
/// hash, so it never flickers).
fn draw_lawn(canvas: &mut Canvas, area: Rect) {
    let y = area.y + GROUND_Y as i32;
    let (x, w) = (area.x, area.w);
    let [dark, mid, light] = palette::GRASS;
    let [_, soil, pebble] = palette::SOIL;
    fill(canvas, Rect::new(x, y, w, area.y + area.h - y), area, soil);
    fill(canvas, Rect::new(x, y, w, 1), area, light);
    fill(canvas, Rect::new(x, y + 1, w, 2), area, mid);
    fill(canvas, Rect::new(x, y + 3, w, 1), area, dark);
    dither(canvas, Rect::new(x, y + 4, w, 2), Dither::Half, dark, area);
    for k in 0..40 {
        let bx = (hash(k, 3, 29) * w as f32) as i32;
        let tall = 2 + (hash(k, 4, 29) * 3.0) as i32;
        fill(canvas, Rect::new(x + bx, y - tall, 1, tall), area, mid);
        fill(canvas, Rect::new(x + bx, y - tall, 1, 1), area, light);
    }
    for k in 0..20 {
        let px = (hash(k, 1, 17) * w as f32) as i32;
        let py = 8 + (hash(k, 2, 17) * 6.0) as i32;
        fill(canvas, Rect::new(x + px, y + py, 2, 1), area, pebble);
    }
}

/// A living hedge: each 2 px cell standing shows its part of the leaf
/// tile, its top and left edges lit and its bottom and right in shade
/// where it meets the air, and bare twigs where a neighbour that grew
/// there (`whole`) was chewed away. Drawn row by row in runs of one
/// colour.
fn draw_hedge(canvas: &mut Canvas, view: View, hedge: &Hedge, whole: &Hedge) {
    let (ox, oy) = view.at((hedge.x, hedge.y));
    let px = PX as i32;
    let solid = |c: i32, r: i32| {
        (0..HEDGE_COLUMNS as i32).contains(&c)
            && (0..HEDGE_ROWS as i32).contains(&r)
            && hedge.solid(c as usize, r as usize)
    };
    let grew = |c: i32, r: i32| {
        (0..HEDGE_COLUMNS as i32).contains(&c)
            && (0..HEDGE_ROWS as i32).contains(&r)
            && whole.solid(c as usize, r as usize)
    };
    let letter = |rows: &[&str], x: i32, y: i32| {
        let row = rows[y as usize % rows.len()].as_bytes();
        row[x as usize % row.len()]
    };
    let pick = |palette: &palette::Palette, l: u8| match l {
        b'a' => palette[0],
        b'b' => palette[1],
        _ => palette[2],
    };
    for y in 0..HEDGE_ROWS as i32 * px {
        let r = y / px;
        let mut run: Option<(i32, Rgb)> = None;
        for x in 0..=HEDGE_COLUMNS as i32 * px {
            let c = x / px;
            let color = (x < HEDGE_COLUMNS as i32 * px && solid(c, r)).then(|| {
                let (top, left) = (y % px == 0, x % px == 0);
                let open = [
                    (top, c, r - 1, b'c'),
                    (!top, c, r + 1, b'a'),
                    (left, c - 1, r, b'c'),
                    (!left, c + 1, r, b'a'),
                ]
                .into_iter()
                .find(|&(here, nc, nr, _)| here && !solid(nc, nr));
                match open {
                    Some((_, nc, nr, _)) if grew(nc, nr) => {
                        pick(&palette::TWIGS, letter(&TWIGS, x, y))
                    }
                    Some((_, _, _, rim)) => pick(&palette::LEAVES, rim),
                    None => pick(&palette::LEAVES, letter(&LEAVES, x, y)),
                }
            });
            match (run, color) {
                (Some((_, c)), Some(color)) if c == color => {}
                _ => {
                    if let Some((start, c)) = run {
                        let rect = Rect::new(ox + start, oy + y, x - start, 1);
                        fill(canvas, rect, view.area, c);
                    }
                    run = color.map(|c| (x, c));
                }
            }
        }
    }
}
