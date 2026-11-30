//! The menu screens' buttons ([`Item`]s, placed on the view so they
//! work in both layouts) and what each does: the bullpen and bench, the
//! custom teams, the team builder, the roster card, the letter picker,
//! the league setup and the league table. A tap works a button; the
//! arrows move the keys' pick (the picker's grid by rows too, the roster
//! card's left and right turn the card) and A or enter works it; B, q or
//! esc goes back (B deletes a letter in the picker).

use super::*;
use pitch_core::league::{MAX_CLUBS, MAX_MEETINGS, MIN_CLUBS};
use pitch_core::roster::{LETTERS, Player, ROSTER, STARTER, clean_name, code_for, upgrade_cost};
use pitch_core::teams::COLORS;

/// A button on a menu screen: its action, its text and whether it works
/// now (a dead one is drawn dim).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub action: &'static str,
    pub text: String,
    pub rect: Rect,
    pub live: bool,
}

fn item(action: &'static str, text: impl Into<String>, rect: Rect, live: bool) -> Item {
    Item {
        action,
        text: text.into(),
        rect,
        live,
    }
}

const CLUBS: [&str; 4] = ["club0", "club1", "club2", "club3"];
const SUBS: [&str; 3] = ["sub0", "sub1", "sub2"];
const UPS: [&str; 4] = ["up0", "up1", "up2", "up3"];
const PICK_DOWN: [&str; MAX_CLUBS] = ["pick0-", "pick1-", "pick2-", "pick3-", "pick4-", "pick5-"];
const PICK_UP: [&str; MAX_CLUBS] = ["pick0+", "pick1+", "pick2+", "pick3+", "pick4+", "pick5+"];
const WHO: [&str; MAX_CLUBS] = ["who0", "who1", "who2", "who3", "who4", "who5"];
/// The letter picker's keys: every letter of [`LETTERS`], then delete.
#[rustfmt::skip]
const KEYS: [&str; 40] = [
    "k0", "k1", "k2", "k3", "k4", "k5", "k6", "k7", "k8", "k9",
    "k10", "k11", "k12", "k13", "k14", "k15", "k16", "k17", "k18", "k19",
    "k20", "k21", "k22", "k23", "k24", "k25", "k26", "k27", "k28", "k29",
    "k30", "k31", "k32", "k33", "k34", "k35", "k36", "k37", "k38", "k39",
];
/// The picker's delete key.
pub const DELETE: usize = KEYS.len() - 1;
/// Keys a row in the picker's grid.
pub const KEY_COLUMNS: usize = 10;

/// The index in `list` of `action`, if it is one of them.
fn index_of(list: &[&str], action: &str) -> Option<usize> {
    list.iter().position(|&a| a == action)
}

/// A player's ratings in short: `C5 P8 S3 F5` or `V6 B6 C4 S3`.
pub fn ratings_short(p: &Player) -> String {
    let letters = if p.pitcher() {
        ["V", "B", "C", "S"]
    } else {
        ["C", "P", "S", "F"]
    };
    let parts: Vec<String> = letters
        .iter()
        .zip(p.levels)
        .map(|(l, v)| format!("{l}{v}"))
        .collect();
    parts.join(" ")
}

/// Where player `slot` stands on a roster: his place and position, the
/// bench, or the pitching staff.
pub fn slot_name(slot: usize) -> String {
    match slot {
        s if s < roster::LINEUP => format!("{}. {}", s + 1, roster::POSITIONS[s]),
        s if s < STARTER => "BENCH".to_string(),
        STARTER => "STARTER".to_string(),
        _ => "BULLPEN".to_string(),
    }
}

impl Game {
    /// The buttons of the menu screen shown, on `view`.
    pub fn items(&self, view: Rect) -> Vec<Item> {
        let at = |x: i32, y: i32, w: i32, h: i32| Rect::new(view.x + x, view.y + y, w, h);
        match self.phase {
            Phase::Subs => self.sub_items(at),
            Phase::Teams => {
                let mut items: Vec<Item> = self
                    .customs
                    .iter()
                    .enumerate()
                    .map(|(i, club)| {
                        let text = format!("{}  CASH {}", club.full_name(), club.money);
                        item(CLUBS[i], text, at(14, 28 + 38 * i as i32, 324, 32), true)
                    })
                    .collect();
                items.push(item("back", "BACK", at(126, 190, 100, 28), true));
                items
            }
            Phase::Builder => {
                let club = &self.customs[self.slot];
                let park = if club.turf { "TURF" } else { "GRASS" };
                vec![
                    item(
                        "city",
                        format!("CITY  {}", club.city),
                        at(14, 26, 324, 24),
                        true,
                    ),
                    item(
                        "name",
                        format!("NAME  {}", club.name),
                        at(14, 54, 324, 24),
                        true,
                    ),
                    item("jersey-", "<", at(14, 84, 30, 24), true),
                    item("jersey+", ">", at(308, 84, 30, 24), true),
                    item("trim-", "<", at(14, 112, 30, 24), true),
                    item("trim+", ">", at(308, 112, 30, 24), true),
                    item("park", format!("PARK  {park}"), at(14, 140, 324, 24), true),
                    item("roster", "PLAYERS", at(14, 186, 150, 30), true),
                    item("back", "DONE", at(188, 186, 150, 30), true),
                ]
            }
            Phase::Roster => {
                let club = &self.customs[self.slot];
                let player = &club.players[self.card];
                let mut items = vec![
                    item("prev", "<", at(14, 24, 30, 26), true),
                    item("next", ">", at(308, 24, 30, 26), true),
                ];
                for (r, &action) in UPS.iter().enumerate() {
                    let cost = upgrade_cost(player.levels[r]);
                    let text = cost.map_or("MAX".to_string(), |c| format!("+ {c}"));
                    let live = cost.is_some_and(|c| c <= club.money);
                    items.push(item(
                        action,
                        text,
                        at(250, 58 + 28 * r as i32, 88, 24),
                        live,
                    ));
                }
                let movable = self.card != 0 && self.card != STARTER;
                items.extend([
                    item("rename", "NAME", at(14, 182, 100, 28), true),
                    item("moveup", "MOVE UP", at(124, 182, 104, 28), movable),
                    item("back", "DONE", at(238, 182, 100, 28), true),
                ]);
                items
            }
            Phase::Picker => {
                let mut items: Vec<Item> = KEYS
                    .iter()
                    .enumerate()
                    .map(|(i, &action)| {
                        let (col, row) = ((i % KEY_COLUMNS) as i32, (i / KEY_COLUMNS) as i32);
                        let text = match LETTERS.chars().nth(i) {
                            Some(' ') => "SP".to_string(),
                            Some(c) => c.to_string(),
                            None => "DEL".to_string(),
                        };
                        item(action, text, at(16 + 32 * col, 44 + 28 * row, 30, 26), true)
                    })
                    .collect();
                items.push(item("cancel", "CANCEL", at(14, 190, 100, 28), true));
                items.push(item("ok", "OK", at(238, 190, 100, 28), true));
                items
            }
            Phase::Setup => {
                let mut items = Vec::new();
                for (i, &(_, human)) in self.setup.iter().enumerate() {
                    let y = 22 + 22 * i as i32;
                    items.push(item(PICK_DOWN[i], "<", at(14, y, 24, 20), true));
                    items.push(item(PICK_UP[i], ">", at(246, y, 24, 20), true));
                    let who = if human { "YOU" } else { "CPU" };
                    items.push(item(WHO[i], who, at(276, y, 62, 20), true));
                }
                let count = self.setup.len();
                items.extend([
                    item("count-", "<", at(14, 160, 24, 22), count > MIN_CLUBS),
                    item("count+", ">", at(128, 160, 24, 22), count < MAX_CLUBS),
                    item("meet-", "<", at(176, 160, 24, 22), self.meetings > 1),
                    item(
                        "meet+",
                        ">",
                        at(314, 160, 24, 22),
                        self.meetings < MAX_MEETINGS,
                    ),
                    item("back", "BACK", at(14, 192, 100, 28), true),
                    item("start", "START", at(238, 192, 100, 28), true),
                ]);
                items
            }
            Phase::League => {
                let finished = self.league.as_ref().is_none_or(League::finished);
                let go = if finished { "NEW" } else { "PLAY" };
                vec![
                    item("back", "MENU", at(14, 192, 100, 28), true),
                    item("go", go, at(238, 192, 100, 28), true),
                ]
            }
            _ => Vec::new(),
        }
    }

    /// The bullpen (the human pitching) or the bench (batting), between
    /// batters only.
    fn sub_items(&self, at: impl Fn(i32, i32, i32, i32) -> Rect) -> Vec<Item> {
        let g = &self.ballgame;
        let mut items = Vec::new();
        for (k, slot) in self.sub_slots().into_iter().enumerate() {
            let side = if g.human_fields() {
                g.fielding()
            } else {
                g.batting()
            };
            let p = &g.clubs[side].players[slot];
            let text = format!("{}  {}", p.name, ratings_short(p));
            items.push(item(
                SUBS[k],
                text,
                at(14, 70 + 30 * k as i32, 324, 26),
                true,
            ));
        }
        items.push(item("back", "BACK TO THE GAME", at(76, 190, 200, 28), true));
        items
    }

    /// The roster slots the human can send in now: relievers when
    /// pitching, bench players when batting; none mid count.
    pub fn sub_slots(&self) -> Vec<usize> {
        let g = &self.ballgame;
        if !g.can_substitute() {
            Vec::new()
        } else if g.human_fields() {
            g.relievers(g.fielding())
        } else if g.human_bats() {
            g.bench(g.batting())
        } else {
            Vec::new()
        }
    }

    /// A key on a menu screen.
    pub(super) fn menu_key(&mut self, key: Key) -> Outcome {
        let items = self.items(Rect::new(0, 0, VIEW.0, VIEW.1));
        let count = items.len().max(1);
        self.focus = self.focus.min(count - 1);
        match key {
            Key::Escape | Key::Menu => return self.menu_back(),
            Key::B | Key::Back if self.phase == Phase::Picker => self.type_key(DELETE),
            Key::B => return self.menu_back(),
            Key::Lineup | Key::Pause if self.phase == Phase::Subs => self.close_subs(),
            Key::Left if self.phase == Phase::Roster => return self.menu_act("prev"),
            Key::Right if self.phase == Phase::Roster => return self.menu_act("next"),
            Key::Up | Key::Down | Key::Left | Key::Right => {
                let step: isize = match (self.phase, key) {
                    (Phase::Picker, Key::Up) => -(KEY_COLUMNS as isize),
                    (Phase::Picker, Key::Down) => KEY_COLUMNS as isize,
                    (_, Key::Up | Key::Left) => -1,
                    _ => 1,
                };
                self.focus = (self.focus as isize + step).rem_euclid(count as isize) as usize;
            }
            Key::Enter if self.phase == Phase::Picker => return self.menu_act("ok"),
            Key::A | Key::Enter => {
                if let Some(it) = items.get(self.focus).filter(|it| it.live) {
                    return self.menu_act(it.action);
                }
            }
            _ => {}
        }
        Outcome::Continue
    }

    /// A tap on a menu screen: the live button under it.
    pub(super) fn menu_tap(&mut self, pos: (i32, i32), layout: &Layout) -> Outcome {
        let items = self.items(layout.view);
        match items
            .iter()
            .position(|it| it.live && contains(it.rect, pos))
        {
            Some(i) => {
                self.focus = i;
                self.menu_act(items[i].action)
            }
            None => Outcome::Continue,
        }
    }

    /// Back from a menu screen: where it was opened from.
    fn menu_back(&mut self) -> Outcome {
        match self.phase {
            Phase::Subs => self.close_subs(),
            Phase::Builder => {
                self.open(Phase::Teams);
                self.focus = self.slot;
                return Outcome::Save;
            }
            Phase::Roster => {
                self.open(Phase::Builder);
                return Outcome::Save;
            }
            Phase::Picker => return self.close_picker(false),
            _ => {
                self.phase = Phase::Ready;
                self.sounds.push("click");
            }
        }
        Outcome::Continue
    }

    /// Work the button `action` on the menu screen shown.
    fn menu_act(&mut self, action: &str) -> Outcome {
        match (self.phase, action) {
            (Phase::Subs, "back") => self.close_subs(),
            (Phase::Subs, _) => {
                let slots = self.sub_slots();
                if let Some(&slot) = index_of(&SUBS, action).and_then(|k| slots.get(k)) {
                    let g = &mut self.ballgame;
                    if g.human_fields() {
                        let side = g.fielding();
                        g.bring_in(side, slot);
                    } else {
                        g.pinch_hit(slot);
                    }
                    for sound in g.take_sounds() {
                        self.sounds.push(sound_name(sound));
                    }
                    self.phase = Phase::Playing;
                }
            }
            (Phase::Teams, _) => match index_of(&CLUBS, action) {
                Some(slot) if slot < self.customs.len() => {
                    self.slot = slot;
                    self.open(Phase::Builder);
                }
                _ => return self.menu_back(),
            },
            (Phase::Builder, "city") => self.open_picker(Text::City),
            (Phase::Builder, "name") => self.open_picker(Text::Name),
            (Phase::Builder, "jersey-") => self.shift_kit(0, -1),
            (Phase::Builder, "jersey+") => self.shift_kit(0, 1),
            (Phase::Builder, "trim-") => self.shift_kit(1, -1),
            (Phase::Builder, "trim+") => self.shift_kit(1, 1),
            (Phase::Builder, "park") => {
                let club = &mut self.customs[self.slot];
                club.turf = !club.turf;
                self.sounds.push("click");
            }
            (Phase::Builder, "roster") => {
                self.card = 0;
                self.open(Phase::Roster);
            }
            (Phase::Roster, "prev" | "next") => {
                let by = if action == "prev" { ROSTER - 1 } else { 1 };
                self.card = (self.card + by) % ROSTER;
                self.sounds.push("click");
            }
            (Phase::Roster, "rename") => self.open_picker(Text::Player(self.card)),
            (Phase::Roster, "moveup") => {
                if self.customs[self.slot].swap(self.card, self.card.wrapping_sub(1)) {
                    self.card -= 1;
                    self.sounds.push("click");
                    return Outcome::Save;
                }
            }
            (Phase::Roster, _) if action.starts_with("up") => {
                let rating = index_of(&UPS, action).unwrap_or(0);
                return match self.customs[self.slot].upgrade(self.card, rating) {
                    Ok(_) => {
                        self.sounds.push("cash");
                        Outcome::Save
                    }
                    Err(_) => {
                        self.sounds.push("nope");
                        Outcome::Continue
                    }
                };
            }
            (Phase::Picker, "ok") => return self.close_picker(true),
            (Phase::Picker, "cancel") => return self.close_picker(false),
            (Phase::Picker, _) => {
                if let Some(k) = index_of(&KEYS, action) {
                    self.type_key(k);
                }
            }
            (Phase::Setup, "count-") if self.setup.len() > MIN_CLUBS => {
                self.setup.pop();
                self.sounds.push("click");
            }
            (Phase::Setup, "count+") if self.setup.len() < MAX_CLUBS => {
                let free = (0..Pick::COUNT)
                    .map(Pick::nth)
                    .find(|p| self.setup.iter().all(|s| s.0 != *p));
                if let Some(pick) = free {
                    self.setup.push((pick, false));
                }
                self.sounds.push("click");
            }
            (Phase::Setup, "meet-") => {
                self.meetings = (self.meetings - 1).max(1);
                self.sounds.push("click");
            }
            (Phase::Setup, "meet+") => {
                self.meetings = (self.meetings + 1).min(MAX_MEETINGS);
                self.sounds.push("click");
            }
            (Phase::Setup, "start") => return self.start_league(),
            (Phase::Setup, _) => {
                if let Some(i) = index_of(&PICK_DOWN, action) {
                    self.shift_pick(i, -1);
                } else if let Some(i) = index_of(&PICK_UP, action) {
                    self.shift_pick(i, 1);
                } else if let Some(i) = index_of(&WHO, action) {
                    if let Some(entry) = self.setup.get_mut(i) {
                        entry.1 = !entry.1;
                        self.sounds.push("click");
                    }
                } else if action == "back" {
                    return self.menu_back();
                }
            }
            (Phase::League, "go") => {
                if self.league.as_ref().is_none_or(League::finished) {
                    self.open(Phase::Setup);
                } else {
                    self.play_league_game();
                }
            }
            (Phase::League, _) | (Phase::Builder, _) => return self.menu_back(),
            _ => {}
        }
        Outcome::Continue
    }

    /// Change the custom club's jersey (`part` 0) or trim (1) colour,
    /// never to the same as the other.
    fn shift_kit(&mut self, part: usize, by: isize) {
        let kit = &mut self.customs[self.slot].kit;
        let count = COLORS.len() as isize;
        loop {
            kit[part] = (kit[part] as isize + by).rem_euclid(count) as u8;
            if kit[part] != kit[1 - part] {
                break;
            }
        }
        self.sounds.push("click");
    }

    /// Move league club `i` on to the next club not picked yet.
    fn shift_pick(&mut self, i: usize, by: isize) {
        let Some(&(mut pick, _)) = self.setup.get(i) else {
            return;
        };
        for _ in 0..Pick::COUNT {
            pick = pick.shifted(by);
            if !self
                .setup
                .iter()
                .enumerate()
                .any(|(j, s)| j != i && s.0 == pick)
            {
                break;
            }
        }
        self.setup[i].0 = pick;
        self.sounds.push("click");
    }

    /// START: the league as set up begins, at the innings picked.
    fn start_league(&mut self) -> Outcome {
        self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        match League::new(&self.setup, self.meetings, self.innings, self.seed) {
            Some(league) => {
                self.league = Some(league);
                self.mode = Mode::League;
                self.news = "A NEW LEAGUE. PLAY BALL!".to_string();
                self.open_league()
            }
            None => {
                self.sounds.push("nope");
                Outcome::Continue
            }
        }
    }

    /// The letter picker on the custom club's city, nickname or a
    /// player's name.
    fn open_picker(&mut self, what: Text) {
        let club = &self.customs[self.slot];
        let text = match what {
            Text::City => club.city.clone(),
            Text::Name => club.name.clone(),
            Text::Player(i) => club.players[i].name.clone(),
        };
        self.picker = Some(Picker { what, text });
        self.open(Phase::Picker);
    }

    /// The picker's key `k`: a letter, or delete.
    fn type_key(&mut self, k: usize) {
        let Some(picker) = &mut self.picker else {
            return;
        };
        let max = picker.max();
        if k == DELETE {
            picker.text.pop();
        } else if let Some(c) = LETTERS.chars().nth(k)
            && picker.text.chars().count() < max
        {
            picker.text.push(c);
        }
        self.sounds.push("click");
    }

    /// Leave the picker, keeping the name (`keep`, if it is a usable
    /// one) or not, back to the screen it came from.
    fn close_picker(&mut self, keep: bool) -> Outcome {
        let Some(picker) = self.picker.take() else {
            self.phase = Phase::Builder;
            return Outcome::Continue;
        };
        let back = match picker.what {
            Text::Player(_) => Phase::Roster,
            _ => Phase::Builder,
        };
        let name = clean_name(picker.text.trim(), picker.max()).filter(|_| keep);
        let saved = name.is_some();
        if let Some(name) = name {
            let club = &mut self.customs[self.slot];
            match picker.what {
                Text::City => club.city = name,
                Text::Name => {
                    club.code = code_for(&name);
                    club.name = name;
                }
                Text::Player(i) => club.players[i].name = name,
            }
        }
        self.phase = back;
        self.focus = 0;
        self.sounds
            .push(if keep && !saved { "nope" } else { "click" });
        if saved {
            Outcome::Save
        } else {
            Outcome::Continue
        }
    }
}
