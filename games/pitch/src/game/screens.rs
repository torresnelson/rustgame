//! Drawing the menu screens over the view: the bullpen and bench (a
//! panel over the paused game), the custom teams, the team builder (kit
//! swatches and a player in the colours), the roster card (rating pips
//! and prices), the letter picker, the league setup and the league table.
//! The buttons come from `menus`; the one the keys picked is ringed in
//! gold, a dead one is dim.

use super::menus::{ratings_short, slot_name};
use super::*;
use crate::palette::{self, kit};
use crate::sprites::PLAYER;
use pitch_core::roster::{LEVEL_MAX, Player};
use pitch_core::teams::COLORS;
use sandbox_ui::BLACK;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{Look, Sprite, fill};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, WHITE, center, centered, draw_box, draw_button, label, title,
};

/// A kit's two colours as a small swatch at `(x, y)`.
fn swatch(canvas: &mut Canvas, (x, y): (i32, i32), kit: [u8; 2], area: Rect) {
    let (jersey, trim) = palette::kit_colors(kit);
    fill(canvas, Rect::new(x - 1, y - 1, 16, 12), area, BLACK);
    fill(canvas, Rect::new(x, y, 8, 10), area, jersey);
    fill(canvas, Rect::new(x + 8, y, 6, 10), area, trim);
}

/// The largest scale (2 or 1) at which `text` fits `width`.
fn fit(text: &str, width: i32) -> i32 {
    if pixelfont::text_size(text, 2).0 <= width {
        2
    } else {
        1
    }
}

impl Game {
    /// The menu screen shown, over the view.
    pub(super) fn draw_menu(&self, canvas: &mut Canvas, view: Rect) {
        if self.phase == Phase::Subs {
            draw_box(
                canvas,
                Rect::new(view.x + 6, view.y + 6, view.w - 12, view.h - 12),
                None,
            );
        } else {
            canvas.fill_rect(view, master::SPACE);
            draw_box(
                canvas,
                Rect::new(view.x + 2, view.y + 2, view.w - 4, view.h - 4),
                None,
            );
        }
        match self.phase {
            Phase::Subs => self.draw_subs(canvas, view),
            Phase::Teams => {
                title(
                    canvas,
                    "YOUR TEAMS",
                    (view.x + view.w / 2, view.y + 14),
                    GOLD,
                    2,
                );
            }
            Phase::Builder => self.draw_builder(canvas, view),
            Phase::Roster => self.draw_roster(canvas, view),
            Phase::Picker => self.draw_picker(canvas, view),
            Phase::Setup => self.draw_setup(canvas, view),
            Phase::League => self.draw_league(canvas, view),
            _ => {}
        }
        self.draw_items(canvas, view);
        if self.phase == Phase::Teams {
            for (i, club) in self.customs.iter().enumerate() {
                swatch(
                    canvas,
                    (view.x + 20, view.y + 39 + 38 * i as i32),
                    club.kit,
                    view,
                );
            }
        }
    }

    /// Every button of the screen, the keys' pick ringed in gold.
    fn draw_items(&self, canvas: &mut Canvas, view: Rect) {
        for (i, it) in self.items(view).iter().enumerate() {
            draw_button(canvas, &Button::new(it.action, "", it.rect), WHITE);
            let color = if it.live { WHITE } else { master::GREY };
            // The teams list keeps one size, clear of the kit swatches.
            let scale = if it.rect.h >= 22 && !it.action.starts_with("club") {
                fit(&it.text, it.rect.w - 10)
            } else {
                1
            };
            let (x, y) = center(it.rect);
            centered(canvas, &it.text, (x, y + 1), color, scale);
            if i == self.focus {
                let r = it.rect;
                canvas.outline(Rect::new(r.x - 2, r.y - 2, r.w + 4, r.h + 4), GOLD, 1);
            }
        }
    }

    /// The bullpen or the bench: who is in now, and who can come in.
    fn draw_subs(&self, canvas: &mut Canvas, view: Rect) {
        let g = &self.ballgame;
        let middle = view.x + view.w / 2;
        let (heading, line) = if g.human_fields() {
            let side = g.fielding();
            let p = g.on_mound(side);
            let arm = ((1.0 - g.fatigue(side)) * 100.0).round() as u32;
            let line = format!("{}  PITCHES {}  ARM {arm}", p.name, g.pitches[side]);
            ("BULLPEN", line)
        } else {
            let p = g.at_bat();
            ("BENCH", format!("UP NOW {}  {}", p.name, ratings_short(p)))
        };
        title(canvas, heading, (middle, view.y + 20), GOLD, 2);
        centered(canvas, &line, (middle, view.y + 38), WHITE, 1);
        let note = if !g.can_substitute() {
            "BETWEEN BATTERS ONLY"
        } else if self.sub_slots().is_empty() {
            "NOBODY LEFT TO SEND IN"
        } else if g.human_fields() {
            "PICK A FRESH ARM"
        } else {
            "PICK A PINCH HITTER"
        };
        centered(canvas, note, (middle, view.y + 54), DIM, 1);
    }

    /// The builder: the team's number, a player in its kit, and the
    /// colour rows' names and swatches.
    fn draw_builder(&self, canvas: &mut Canvas, view: Rect) {
        let club = &self.customs[self.slot];
        let text = format!("TEAM {}  {}", self.slot + 1, club.code);
        title(canvas, &text, (view.x + view.w / 2, view.y + 13), GOLD, 2);
        let player = Sprite::new(&PLAYER[frame_of(self.steps)]);
        player.draw_as(
            canvas,
            (view.x + 300, view.y + 5),
            &kit(club.kit),
            Look::scaled(2),
            view,
        );
        for (row, part, name) in [(84, 0, "JERSEY"), (112, 1, "TRIM")] {
            let y = view.y + row;
            swatch(canvas, (view.x + 60, y + 7), [club.kit[part]; 2], view);
            let text = format!("{name}  {}", COLORS[club.kit[part] as usize]);
            centered(canvas, &text, (view.x + 190, y + 13), WHITE, 1);
        }
        let hint = "TAP A LINE TO CHANGE IT";
        centered(canvas, hint, (view.x + view.w / 2, view.y + 176), DIM, 1);
    }

    /// The roster card: the club's cash, the player, his four ratings
    /// as pips with the price of the next level.
    fn draw_roster(&self, canvas: &mut Canvas, view: Rect) {
        let club = &self.customs[self.slot];
        let p: &Player = &club.players[self.card];
        label(canvas, &club.name, (view.x + 12, view.y + 9), GOLD, 1);
        let cash = format!("CASH {}", club.money);
        let width = pixelfont::text_size(&cash, 1).0;
        label(
            canvas,
            &cash,
            (view.x + view.w - 12 - width, view.y + 9),
            GREEN,
            1,
        );
        let middle = view.x + 176;
        let place = format!("{}  {}", slot_name(self.card), p.role.name());
        centered(canvas, &place, (middle, view.y + 31), DIM, 1);
        centered(canvas, &p.name, (middle, view.y + 43), WHITE, 1);
        for (r, name) in p.rating_names().iter().enumerate() {
            let y = view.y + 58 + 28 * r as i32;
            label(canvas, name, (view.x + 14, y + 9), WHITE, 1);
            for k in 0..LEVEL_MAX {
                let lit = k < p.levels[r];
                let color = match (lit, k) {
                    (false, _) => master::NIGHT,
                    (true, 0..=2) => master::SALMON,
                    (true, 3..=5) => GOLD,
                    (true, _) => GREEN,
                };
                let x = view.x + 82 + 16 * i32::from(k);
                fill(canvas, Rect::new(x, y + 6, 12, 12), view, color);
            }
            let level = p.levels[r].to_string();
            label(canvas, &level, (view.x + 230, y + 9), WHITE, 1);
        }
    }

    /// The letter picker: what is being named and the name so far.
    fn draw_picker(&self, canvas: &mut Canvas, view: Rect) {
        let Some(picker) = &self.picker else {
            return;
        };
        let heading = match picker.what {
            Text::City => "CITY",
            Text::Name => "NICKNAME",
            Text::Player(_) => "PLAYER NAME",
        };
        let field = Rect::new(view.x + 16, view.y + 12, 320, 26);
        draw_box(canvas, field, Some(heading));
        let cursor = if (self.steps / 20).is_multiple_of(2) {
            "_"
        } else {
            ""
        };
        let text = format!("{}{cursor}", picker.text);
        label(canvas, &text, (field.x + 10, field.y + 6), WHITE, 2);
        let count = format!("{}/{}", picker.text.chars().count(), picker.max());
        let width = pixelfont::text_size(&count, 1).0;
        label(
            canvas,
            &count,
            (field.x + field.w - 8 - width, field.y + 10),
            DIM,
            1,
        );
        centered(
            canvas,
            "B OR DEL TAKES ONE BACK",
            (view.x + view.w / 2, view.y + 174),
            DIM,
            1,
        );
    }

    /// The league setup: each club with its kit, how many clubs and how
    /// many meetings.
    fn draw_setup(&self, canvas: &mut Canvas, view: Rect) {
        let text = format!("NEW LEAGUE  {} INNINGS", self.innings);
        centered(canvas, &text, (view.x + view.w / 2, view.y + 12), GOLD, 1);
        for (i, &(pick, _)) in self.setup.iter().enumerate() {
            let y = view.y + 22 + 22 * i as i32;
            let club = self.pick_club(pick);
            swatch(canvas, (view.x + 44, y + 5), club.kit, view);
            label(canvas, &club.full_name(), (view.x + 62, y + 7), WHITE, 1);
        }
        let clubs = format!("CLUBS {}", self.setup.len());
        centered(canvas, &clubs, (view.x + 83, view.y + 171), WHITE, 1);
        let meets = format!("MEET {}X", self.meetings);
        centered(canvas, &meets, (view.x + 257, view.y + 171), WHITE, 1);
    }

    /// The league table, the next game and the latest news.
    fn draw_league(&self, canvas: &mut Canvas, view: Rect) {
        let middle = view.x + view.w / 2;
        let Some(league) = &self.league else {
            title(canvas, "LEAGUE", (middle, view.y + 14), GOLD, 2);
            return;
        };
        let heading = format!("LEAGUE  {}", self.league_line());
        centered(canvas, &heading, (middle, view.y + 12), GOLD, 1);
        let top = view.y + 24;
        for (x, text) in [
            (42, "CLUB"),
            (204, "W"),
            (228, "L"),
            (252, "T"),
            (276, "RD"),
        ] {
            label(canvas, text, (view.x + x, top), DIM, 1);
        }
        for (place, &i) in league.standings().iter().enumerate() {
            let e = &league.entries[i];
            let club = self.pick_club(e.pick);
            let y = top + 12 + 12 * place as i32;
            let color = if e.human { GOLD } else { WHITE };
            label(canvas, &format!("{}", place + 1), (view.x + 14, y), DIM, 1);
            swatch(canvas, (view.x + 24, y - 2), club.kit, view);
            label(canvas, &club.full_name(), (view.x + 42, y), color, 1);
            for (x, n) in [(204, e.wins), (228, e.losses), (252, e.ties)] {
                label(canvas, &n.to_string(), (view.x + x, y), WHITE, 1);
            }
            let rd = e.run_difference();
            let rd = if rd > 0 {
                format!("+{rd}")
            } else {
                rd.to_string()
            };
            label(canvas, &rd, (view.x + 276, y), WHITE, 1);
            if e.human {
                label(canvas, "YOU", (view.x + 310, y), GOLD, 1);
            }
        }
        let next = match league.next() {
            Some((a, h)) => {
                let code = |i: usize| self.pick_club(league.entries[i].pick).code;
                format!("NEXT: {} AT {}", code(a), code(h))
            }
            None => "THE LEAGUE IS OVER".to_string(),
        };
        title(
            canvas,
            &next,
            (middle, view.y + 128),
            WHITE,
            fit(&next, view.w - 20),
        );
        centered(canvas, &self.news, (middle, view.y + 146), master::SAND, 1);
        if let Some((a, h)) = league.next()
            && league.entries[a].human
            && league.entries[h].human
        {
            let note = "TWO HUMANS: EACH BATS, THE CPU PITCHES";
            centered(canvas, note, (middle, view.y + 162), DIM, 1);
        }
    }
}

/// The player sprite's frame for a little march on the builder.
fn frame_of(steps: u64) -> usize {
    sandbox_ui::pixel::frame(steps, 16, 2)
}
