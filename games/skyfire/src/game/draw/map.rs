//! Drawing the lane map and the gate (round fifteen,
//! `plans/claude/ui/skyfire-round15.md`): the zone read bottom to top,
//! the next leg's plates, what each opens; the gate's boons, then BANK
//! and DIVE with the stakes in words. Places are in `game::lanes`.

use super::*;
use crate::game::lanes::{
    self, BOON_CALL_Y, FOOT_Y, FRACTURE_CALL_Y, FRACTURE_MUL_Y, GATE_LINE_Y, GATE_NOTE_Y,
    GATE_TITLE_Y, HELP_Y, LEG_Y, NEXT_RUNG_Y, RUNG_Y, STAKES_Y, TOOK_Y, on_canvas,
};
use skyfire_core::Tint;
use skyfire_core::route::{LANES, MIDDLE, Node, ZONE_LEGS};
use skyfire_core::zone::Rung;

/// How a link between two nodes is drawn: by width as well as colour,
/// so the plan reads without colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// Flown or no longer reachable: 1 px, dusk.
    Off,
    /// Reachable from here: 2 px, silver.
    Open,
    /// From the cursor's plate (and to it): 3 px, gold.
    Lit,
    /// Flown: 2 px, slate.
    Flown,
}

impl Link {
    fn look(self) -> (i32, Rgb) {
        match self {
            Link::Off => (1, master::DUSK),
            Link::Open => (2, master::SILVER),
            Link::Lit => (3, GOLD),
            Link::Flown => (2, master::SLATE),
        }
    }
}

/// How a node is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Flown: a dusk frame, its icon slate.
    Flown,
    /// The next leg's: a plate, the touch target.
    Choice,
    /// Reachable later: a small frame, its icon in colour.
    Ahead,
    /// No path from here reaches it: a small frame, its icon dusk.
    Cut,
}

/// The legend under the map, for the cursor's stop: its name, then the
/// danger for a fight or what it holds for a dock.
pub fn stop_words(node: Node, danger: u32) -> (String, String) {
    let right = if node.fights() {
        format!("DANGER {danger}")
    } else {
        node_hint(node).to_string()
    };
    (node.name().to_string(), right)
}

/// The map's help line.
pub const MAP_HELP: &str = "TAP A LIT STOP";

/// What a beacon holds, where a stop's hint is asked for.
pub const BEACON_HINT: &str = "CHAMPION";
/// What the beacon pays, in the help's place at the map's foot while a
/// beacon is a choice (led by the champion mark), at 1.5x: one more pod,
/// and the boss's scrap and its NO-HIT prize twice over
/// (`CHAMPION_PODS`, `CHAMPION_PAY`). One line: the foot has no room
/// for a second under the cursor's stop (round seventeen, 2.7).
pub const BEACON_REWARD: &str = "+1 POD  X2 SCRAP/NO-HIT";
/// The px between the champion mark and the words it leads.
pub const BEACON_MARK_GAP: i32 = 3;
/// Under the beacon leg's title: flying it lights the beacon.
pub const BEACON_LIT_LINE: &str = "CHAMPION AHEAD";

/// What the map shows of a champion zone boss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Champion {
    /// A beacon can still be flown: the mark and the word dim.
    May,
    /// The beacon is lit, or the cursor is on it: bright.
    Will,
}
/// The gate's words.
pub const TAKE_ONE: &str = "TAKE ONE";
pub const RUNG_NOTE: &str = "BANK BONUS X2 HERE";
pub const STAKES: [&str; 3] = [
    "DIE AFTER A DIVE:",
    "THIS BONUS IS LOST",
    "YOUR SCORE IS KEPT",
];
pub const BANK_WORDS: [&str; 2] = ["BANK", "RUN ENDS"];
pub const DIVE_WORDS: [&str; 2] = ["DIVE", "DEEPER"];
/// The DIVE card's foot from `FRACTURE_GATE` (gate 3): diving takes a
/// fracture card.
pub const DIVE_FRACTURE: &str = "FRACTURE";
/// Over the next zone's boss on the DIVE card.
pub const DIVE_BOSS: &str = "BOSS";
/// The DIVE card's champion row (2.6): px between the mark and the
/// tint's name, and between the name and `BOSS`.
pub const DIVE_MARK_GAP: i32 = 3;
pub const DIVE_WORD_GAP: i32 = 4;
/// The fracture step's call, and its way back.
pub const FRACTURE_CALL: &str = "A FRACTURE TO DIVE";
pub const BACK_WORDS: &str = "BACK TO BANK";
pub const GATE_HELP: &str = "TAP OR FIRE";

impl Game {
    /// What each node of the zone's map is now, by leg (A first) and
    /// lane: flown, a choice, ahead or cut off. `None` where the map has
    /// no node.
    pub fn stops(&self) -> [[Option<Stop>; LANES]; ZONE_LEGS as usize] {
        let field = &self.field;
        let map = &field.map;
        let at = field.zone_leg();
        let mut out = [[None; LANES]; ZONE_LEGS as usize];
        // What can still be reached: the choices, then what they lead to.
        let mut reach = [[false; LANES]; ZONE_LEGS as usize];
        if (at as usize) <= reach.len() {
            reach[at as usize - 1][field.lane.min(LANES - 1)] = true;
        }
        for leg in at..ZONE_LEGS {
            for lane in 0..LANES {
                if reach[leg as usize - 1][lane] {
                    for (to, _) in map.next(leg, lane) {
                        reach[leg as usize][to] = true;
                    }
                }
            }
        }
        for (k, column) in map.nodes.iter().enumerate() {
            let leg = k as u32 + 1;
            for lane in 0..LANES {
                if column[lane].is_none() {
                    continue;
                }
                out[k][lane] = Some(match leg {
                    l if l < at => {
                        if self.flown_lane(l) == Some(lane) {
                            Stop::Flown
                        } else {
                            Stop::Cut
                        }
                    }
                    l if l == at => {
                        if lane == field.lane {
                            Stop::Flown
                        } else {
                            Stop::Cut
                        }
                    }
                    l if l == at + 1 && reach[k][lane] && l < ZONE_LEGS => Stop::Choice,
                    _ if reach[k][lane] => Stop::Ahead,
                    _ => Stop::Cut,
                });
            }
        }
        out
    }

    /// The lane flown at leg `leg` (before the one in play): A and D
    /// stand in the middle; B is known while C is being picked (the lane
    /// in play), else from the lane in play's links back.
    fn flown_lane(&self, leg: u32) -> Option<usize> {
        let field = &self.field;
        match leg {
            1 | ZONE_LEGS => Some(MIDDLE),
            l if l == field.zone_leg() => Some(field.lane),
            _ => None,
        }
    }

    /// How the link from `leg`'s `from` lane to the next leg's `to` is
    /// drawn, given the stops and the cursor's choice lane.
    pub fn link(
        &self,
        leg: u32,
        from: usize,
        to: usize,
        stops: &[[Option<Stop>; LANES]],
        cursor: Option<usize>,
    ) -> Link {
        let at = self.field.zone_leg();
        let k = leg as usize - 1;
        let (a, b) = (stops[k][from], stops.get(k + 1).and_then(|s| s[to]));
        match (a, b) {
            (Some(Stop::Flown), Some(Stop::Flown)) => Link::Flown,
            (Some(Stop::Flown), Some(Stop::Choice)) if leg == at => {
                if cursor == Some(to) {
                    Link::Lit
                } else {
                    Link::Open
                }
            }
            (Some(Stop::Choice), Some(Stop::Ahead)) if cursor == Some(from) => Link::Lit,
            (Some(Stop::Choice | Stop::Ahead), Some(Stop::Ahead)) => Link::Open,
            _ => Link::Off,
        }
    }

    /// The tint the map's champion marks wear: the lit beacon's, or the
    /// one this zone's beacon would light.
    pub fn map_tint(&self) -> Option<Tint> {
        self.champion_tint().or_else(|| self.field.zone_beacon())
    }

    /// The lane of the beacon on offer as a choice now, if one is.
    pub fn beacon_choice(&self) -> Option<usize> {
        self.field
            .choices()
            .into_iter()
            .find_map(|(lane, node)| (node == Node::Beacon).then_some(lane))
    }

    /// What the map shows over the zone boss: a champion that will come
    /// (the beacon lit, or the cursor on a beacon plate), one that may (a
    /// beacon still ahead), or none.
    pub fn map_champion(
        &self,
        stops: &[[Option<Stop>; LANES]],
        cursor: Option<usize>,
    ) -> Option<Champion> {
        if self.beacon_lit() {
            return Some(Champion::Will);
        }
        let map = &self.field.map;
        let mut may = false;
        for (k, row) in stops.iter().enumerate() {
            for (lane, stop) in row.iter().enumerate() {
                if map.node(k as u32 + 1, lane) != Some(Node::Beacon) {
                    continue;
                }
                match stop {
                    Some(Stop::Choice) if cursor == Some(lane) => return Some(Champion::Will),
                    Some(Stop::Choice | Stop::Ahead) => may = true,
                    _ => {}
                }
            }
        }
        may.then_some(Champion::May)
    }

    /// The choice under the keyboard cursor: its lane.
    pub fn cursor_lane(&self) -> Option<usize> {
        let choices = self.field.choices();
        choices
            .get(self.route_cursor.min(choices.len().saturating_sub(1)))
            .map(|&(lane, _)| lane)
    }

    /// The lane map over the field (`Leg::Route`).
    pub(super) fn draw_map(&self, canvas: &mut Canvas, layout: &Layout) {
        let Leg::Route(shown) = self.field.leg else {
            return;
        };
        let field = &self.field;
        let map = &field.map;
        let area = layout.field_rect();
        let open = shown >= ROUTE_WAIT;
        let at = field.zone_leg();
        let stops = self.stops();
        let cursor = self.cursor_lane();
        let (fx, fy) = layout.field;
        draw_box(canvas, on_canvas(lanes::panel(), layout), None);
        // The gate this zone ends at, and its rung.
        let zone = field.zone();
        let (gate, color) = match Rung::at(zone) {
            Some(rung) => (format!("GATE {zone} {}", rung.label()), master::ORCHID),
            None => (format!("GATE {zone}"), WHITE),
        };
        let size = fit(&gate, lanes::PANEL.2 - 8, Small::Overflow);
        centered(canvas, &gate, (fx + 120, fy + GATE_LINE_Y), color, size);
        // Links under the nodes.
        for leg in 1..ZONE_LEGS {
            for from in 0..LANES {
                for to in 0..LANES {
                    if !map.links[leg as usize - 1][from][to] {
                        continue;
                    }
                    let look = self.link(leg, from, to, &stops, cursor);
                    let a = lanes::node_center(leg, from);
                    let b = lanes::node_center(leg + 1, to);
                    // A link to the zone boss stops under its name.
                    let top = if leg + 1 == ZONE_LEGS {
                        let name = self.map_boss_name(layout);
                        name.y + name.h + LINK_CLEAR
                    } else {
                        area.y
                    };
                    let clip = Rect::new(area.x, top, area.w, area.y + area.h - top);
                    draw_link(
                        canvas,
                        (fx + a.0, fy + a.1),
                        (fx + b.0, fy + b.1),
                        look,
                        clip,
                    );
                }
            }
        }
        // The nodes.
        for leg in 1..=ZONE_LEGS {
            for (lane, &stop) in stops[leg as usize - 1].iter().enumerate() {
                let (Some(node), Some(stop)) = (map.node(leg, lane), stop) else {
                    continue;
                };
                if node == Node::Boss {
                    let champion = self.map_champion(&stops, cursor);
                    self.draw_map_boss(canvas, layout, champion);
                    continue;
                }
                match stop {
                    Stop::Choice => {
                        let lit = open && cursor == Some(lane);
                        self.draw_plate(canvas, layout, (leg, lane), node, open, lit);
                    }
                    _ => draw_node(canvas, layout, (leg, lane), node, stop),
                }
            }
        }
        // The ship on the node it flew.
        let (x, y) = lanes::node_center(at, field.lane);
        scene::fighter(canvas, (fx + x - 8, fy + y - 8), (1, None, None), area);
        // Zone and multiplier either side of leg A.
        let row = fy + LEG_Y[0] - 7;
        label(canvas, &format!("ZONE {zone}"), (fx + 10, row), GOLD, 2);
        let mul = self.field.multiplier_label();
        label_right(canvas, &mul, (fx + 230, row), GREEN, 2);
        // The cursor's stop in words, and the help.
        let (bright, plain) = if open { (GOLD, WHITE) } else { (DIM, DIM) };
        if let Some(lane) = cursor
            && let Some(node) = map.node(at + 1, lane)
        {
            let d = field.shown_base_for(field.stage + 1, node);
            let (name, right) = stop_words(node, d);
            let y = fy + FOOT_Y[0] - 7;
            label(canvas, &name, (fx + 10, y), bright, 2);
            let color = match (open, node.fights()) {
                (true, true) => danger_color(d),
                _ => plain,
            };
            label_right(canvas, &right, (fx + 230, y), color, 2);
        }
        if self.beacon_choice().is_some() {
            // The beacon's reward, led by its mark: the risk is the
            // crowned boss at the top, the pay is here.
            let (w, h) = text15::size_on(canvas, BEACON_REWARD);
            let (mw, mh) = plate::MARK_SIZE;
            let left = fx + 120 - (mw + BEACON_MARK_GAP + w) / 2;
            let y = fy + FOOT_Y[1];
            let mark = (self.map_tint(), 1, !open);
            plate::draw_champion_mark(canvas, (left, y - mh / 2), mark, area);
            let color = if open { GOLD } else { DIM };
            let at = (left + mw + BEACON_MARK_GAP, y - h / 2);
            text15::label(canvas, BEACON_REWARD, at, color, area);
        } else {
            centered(canvas, MAP_HELP, (fx + 120, fy + FOOT_Y[1]), DIM, 2);
        }
    }

    /// A choice's plate: its icon at scale 2 over its name; a fight's
    /// danger in its corner; the cursor's outlined gold, blinking.
    fn draw_plate(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        (leg, lane): (u32, usize),
        node: Node,
        open: bool,
        lit: bool,
    ) {
        let area = layout.field_rect();
        let rect = on_canvas(lanes::plate(leg, lane), layout);
        draw_box(canvas, rect, None);
        if lit && (self.steps / 12) % 4 != 3 {
            canvas.outline(rect, GOLD, 2);
        }
        let (x, _) = center(rect);
        // The hi-bit icon at two fine px a symbol: 32 field px.
        let at = (x - 16, rect.y + 4);
        if open {
            scene::art_at(
                canvas,
                node_icon(node),
                at,
                (&palette::node(node), 2, true),
                area,
            );
        } else {
            scene::silhouette(canvas, node_icon(node), at, (master::SLATE, 2), area);
        }
        if node == Node::Beacon {
            // The champion mark: the same as over the boss it lights.
            let (dx, dy) = lanes::BEACON_MARK_IN;
            let mark = (self.map_tint(), 1, !open);
            plate::draw_champion_mark(canvas, (rect.x + dx, rect.y + dy), mark, area);
        }
        let color = if open { WHITE } else { DIM };
        centered(
            canvas,
            node.name(),
            (x, rect.y + rect.h - 9),
            color,
            Small::MapNode,
        );
        if node.fights() {
            let d = self.field.shown_base_for(self.field.stage + 1, node);
            let color = if open { danger_color(d) } else { DIM };
            label_right(
                canvas,
                &d.to_string(),
                (rect.x + rect.w - 5, rect.y + 5),
                color,
                Small::MapNode,
            );
        }
    }

    /// The zone boss at the map's top: the final's icon, its name under;
    /// a champion's mark and `CHAMPION` over it.
    fn draw_map_boss(&self, canvas: &mut Canvas, layout: &Layout, champion: Option<Champion>) {
        let area = layout.field_rect();
        let (x, y) = lanes::node_center(ZONE_LEGS, MIDDLE);
        let (x, y) = (layout.field.0 + x, layout.field.1 + y);
        if let Some(champion) = champion {
            let dim = champion == Champion::May;
            let word = plate::CHAMPION_WORD;
            let (w, h) = text15::size_on(canvas, word);
            let (mw, mh) = plate::MARK_SIZE;
            let left = x - (mw + BEACON_MARK_GAP + w) / 2;
            let row = layout.field.1 + lanes::CHAMPION_ROW_Y;
            plate::draw_champion_mark(
                canvas,
                (left, row - mh / 2),
                (self.map_tint(), 1, dim),
                area,
            );
            let color = if dim { DIM } else { master::SALMON };
            let at = (left + mw + BEACON_MARK_GAP, row - h / 2);
            text15::label(canvas, word, at, color, area);
        }
        let inks = palette::node(Node::Boss);
        scene::art_at(
            canvas,
            node_icon(Node::Boss),
            (x - 16, y - 16),
            (&inks, 2, true),
            area,
        );
        let name = self.field.map.boss.label(self.field.zone());
        centered(canvas, name, (x, y + BOSS_NAME_BELOW), master::ORCHID, 2);
    }

    /// The zone boss's name under its icon on the map (canvas px): the
    /// links from leg C stop under it.
    pub fn map_boss_name(&self, layout: &Layout) -> Rect {
        let (x, y) = lanes::node_center(ZONE_LEGS, MIDDLE);
        let name = self.field.map.boss.label(self.field.zone());
        let at = (layout.field.0 + x, layout.field.1 + y + BOSS_NAME_BELOW);
        word_rect(name, 2, at)
    }

    /// The gate (`Leg::Gate`): the boon first, then BANK or DIVE.
    pub(super) fn draw_gate(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some(gate) = self.at_gate() else {
            return;
        };
        let (fx, fy) = layout.field;
        let middle = fx + 120;
        draw_box(canvas, on_canvas(lanes::panel(), layout), None);
        let number = gate.number;
        centered(
            canvas,
            &format!("GATE {number}"),
            (middle, fy + GATE_TITLE_Y),
            GOLD,
            2,
        );
        // The note row holds one line (round seventeen phase 2): the
        // rung's note while BANK is on the cards, else a zone boss's
        // escape, else the rung's note while the boons wait.
        let escape = self.gate_escape();
        let fracture = self.fracture_step();
        let cards = gate.boon.is_some() && !fracture;
        match gate.rung {
            Some(rung) => {
                let name = rung.label();
                let size = if pixelfont::text_size(&name, 3).0 <= 220 {
                    3
                } else {
                    2
                };
                title(canvas, &name, (middle, fy + RUNG_Y), master::ORCHID, size);
            }
            None => {
                let (_, rung) = Rung::next_from(number + 1);
                let text = format!("{} NEXT", rung.label());
                let size = fit(&text, 220, Small::Overflow);
                centered(canvas, &text, (middle, fy + RUNG_Y), master::ORCHID, size);
            }
        }
        let note = (middle, fy + GATE_NOTE_Y);
        match (gate.rung.is_some(), escape) {
            (true, _) if cards => {
                centered(canvas, RUNG_NOTE, note, GOLD, 2);
            }
            (_, Some(escape)) => draw_gate_escape(canvas, note, escape),
            // The note is about BANK, which the fracture step puts
            // behind BACK: the step's call takes its room.
            (true, None) if !fracture => {
                centered(canvas, RUNG_NOTE, note, GOLD, 2);
            }
            _ => {}
        }
        let Some(boon) = gate.boon else {
            // Step 1: three boons, one to take.
            for (i, boon) in gate.boons.iter().enumerate() {
                let rect = on_canvas(lanes::boon_row(i), layout);
                draw_box(canvas, rect, None);
                if i == self.gate_cursor && (self.steps / 12) % 4 != 3 {
                    canvas.outline(rect, GOLD, 2);
                }
                let (x, y) = center(rect);
                centered(canvas, boon.name(), (x, y - 8), GOLD, 2);
                let about = boon.about();
                let size = fit(about, rect.w - 8, Small::Overflow);
                centered(canvas, about, (x, y + 9), WHITE, size);
            }
            centered(canvas, TAKE_ONE, (middle, fy + BOON_CALL_Y), WHITE, 2);
            centered(canvas, GATE_HELP, (middle, fy + HELP_Y), DIM, 2);
            return;
        };
        if self.fracture_step() {
            return self.draw_fracture_step(canvas, layout);
        }
        // Step 2: BANK or DIVE.
        let took = format!("TOOK {}", boon.name());
        centered(canvas, &took, (middle, fy + TOOK_Y), GREEN, 2);
        let armed = self.gate_armed();
        for (i, lines) in self.choice_lines().into_iter().enumerate() {
            let rect = on_canvas(lanes::choice_card(i), layout);
            draw_box(canvas, rect, None);
            if armed && i == self.gate_cursor && (self.steps / 12) % 4 != 3 {
                canvas.outline(rect, GOLD, 2);
            }
            let (x, _) = center(rect);
            for (text, y, color, why) in lines {
                if i == 1
                    && text == DIVE_BOSS
                    && let Some(tint) = self.field.next_zone_beacon()
                {
                    let at = (x, rect.y + y);
                    self.draw_dive_champion(canvas, at, tint, armed, layout.field_rect());
                    continue;
                }
                let color = if armed { color } else { DIM };
                // A small word stays small; a value goes small only
                // when too wide.
                let size = match why {
                    Small::Label => Size::Small(why),
                    _ => fit(&text, rect.w - 8, why),
                };
                centered(canvas, &text, (x, rect.y + y), color, size);
            }
        }
        for (i, line) in STAKES.iter().enumerate() {
            let color = if i < 2 { master::SALMON } else { WHITE };
            centered(canvas, line, (middle, fy + STAKES_Y[i]), color, 2);
        }
        // How far the next rung is, where banking pays double.
        let (legs, rung) = legs_to_rung(number + 1, 1);
        let text = legs_line(legs, rung);
        let size = fit(&text, lanes::PANEL.2 - 12, Small::MapNode);
        centered(
            canvas,
            &text,
            (middle, fy + NEXT_RUNG_Y),
            master::ORCHID,
            size,
        );
        centered(canvas, GATE_HELP, (middle, fy + HELP_Y), DIM, 2);
    }

    /// The zone boss's escape this gate stands behind, as its share in
    /// tenths and its pay: the run screen's last boss end, when it got
    /// away. A gate comes only after its zone's boss, so the last end
    /// is that boss's.
    pub fn gate_escape(&self) -> Option<(u8, u64)> {
        self.at_gate()?;
        let (end, _) = self.boss_ends.last()?;
        end.escaped.then_some((end.share_tenths, end.points))
    }

    /// The DIVE card's boss row when the next zone offers a beacon
    /// (2.6): the champion mark, the tint its champion would wear and
    /// `BOSS`, centred on `at` (canvas px); dim until the cards arm.
    fn draw_dive_champion(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        tint: Tint,
        armed: bool,
        area: Rect,
    ) {
        let (mw, mh) = plate::MARK_SIZE;
        let (tw, th) = pixelfont::text_size(tint.name(), 1);
        let (bw, _) = pixelfont::text_size(DIVE_BOSS, 1);
        let left = at.0 - (mw + DIVE_MARK_GAP + tw + DIVE_WORD_GAP + bw) / 2;
        let top = at.1 - th / 2;
        plate::draw_champion_mark(canvas, (left, at.1 - mh / 2), (Some(tint), 1, !armed), area);
        let (name, word) = if armed {
            (plate::mark_inks_on(canvas, Some(tint)).1, DIM)
        } else {
            (DIM, DIM)
        };
        let x = left + mw + DIVE_MARK_GAP;
        label(canvas, tint.name(), (x, top), name, Small::Label);
        let x = x + tw + DIVE_WORD_GAP;
        label(canvas, DIVE_BOSS, (x, top), word, Small::Label);
    }

    /// The lines of the BANK and DIVE cards: text, its centre's row in
    /// the card, its colour when armed, and why it may go small. DIVE
    /// names the next zone, the multiplier it brings (with the fracture
    /// it takes from gate 3) and the next zone's boss (its `BOSS` row
    /// led by the champion mark and tint when its beacon is offered:
    /// [`Game::draw_dive_champion`]).
    pub fn choice_lines(&self) -> [Vec<(String, i32, Rgb, Small)>; 2] {
        let zone = self.field.zone() + 1;
        let fractured = !self.fracture_offer().is_empty();
        let (_, boss) = self.field.next_zone_boss();
        let foot = if fractured {
            (DIVE_FRACTURE, master::SALMON)
        } else {
            (DIVE_WORDS[1], WHITE)
        };
        let o = Small::Overflow;
        [
            vec![
                (BANK_WORDS[0].to_string(), 18, GOLD, o),
                (format!("+{}", self.field.bank_bonus()), 46, WHITE, o),
                ("NOW".to_string(), 70, WHITE, o),
                (BANK_WORDS[1].to_string(), 98, WHITE, o),
            ],
            vec![
                (DIVE_WORDS[0].to_string(), 15, master::SKY, o),
                (format!("ZONE {zone}"), 35, WHITE, o),
                (self.field.dive_label(fractured), 55, GREEN, o),
                (DIVE_BOSS.to_string(), 72, DIM, Small::Label),
                (boss.to_string(), 87, master::ORCHID, Small::MapNode),
                (foot.0.to_string(), 105, foot.1, o),
            ],
        ]
    }

    /// The gate's third step (from gate 3, after DIVE): the fracture
    /// cards, each its sigil and the rank it comes at, its name and what
    /// it does; the multiplier now and with it; BACK to BANK and DIVE.
    fn draw_fracture_step(&self, canvas: &mut Canvas, layout: &Layout) {
        let (fx, fy) = layout.field;
        let middle = fx + 120;
        let area = layout.field_rect();
        let armed = self.gate_armed();
        let blink = (self.steps / 12) % 4 != 3;
        let row = self.fracture_row();
        centered(
            canvas,
            FRACTURE_CALL,
            (middle, fy + FRACTURE_CALL_Y),
            master::SALMON,
            2,
        );
        let cards = self.fracture_offer();
        // One size for every card's line, so the cards read alike.
        let sigil = FRACTURE_MARK * CARD_SIGIL_SCALE;
        let width = lanes::FRACTURE_CARD.2 - (sigil + 24);
        let all_fit = cards.iter().all(|&f| {
            let about = f.about(self.fracture_rank_next(f));
            pixelfont::text_size(about, 2).0 <= width
        });
        let about_size = if all_fit {
            Size::Scale(2)
        } else {
            Size::Small(Small::MapNode)
        };
        for (i, &fracture) in cards.iter().enumerate() {
            let rect = on_canvas(lanes::fracture_card(i), layout);
            draw_box(canvas, rect, None);
            if armed && row == i && blink {
                canvas.outline(rect, GOLD, 2);
            }
            let rank = self.fracture_rank_next(fracture);
            let at = (rect.x + 8, rect.y + 7);
            // The sigil's own pips show the rank it comes at.
            draw_fracture_sigil(canvas, fracture, rank, at, CARD_SIGIL_SCALE, area);
            let (head, plain) = if armed { (GOLD, WHITE) } else { (DIM, DIM) };
            let left = rect.x + 8 + sigil + 8;
            label(canvas, fracture.name(), (left, rect.y + 9), head, 2);
            let right = rect.x + rect.w - 8;
            label_right(canvas, roman(rank), (right, rect.y + 9), plain, 2);
            let about = fracture.about(rank);
            let y = rect.y + if all_fit { 33 } else { 37 };
            label(canvas, about, (left, y), plain, about_size);
        }
        let mul = format!(
            "SCORE {} -> {}",
            self.field.multiplier_label(),
            self.field.dive_label(true)
        );
        let size = fit(&mul, lanes::PANEL.2 - 12, Small::MapNode);
        centered(canvas, &mul, (middle, fy + FRACTURE_MUL_Y), GREEN, size);
        let back = on_canvas(lanes::back_row(), layout);
        draw_box(canvas, back, None);
        if armed && row >= cards.len() && blink {
            canvas.outline(back, GOLD, 2);
        }
        let color = if armed { WHITE } else { DIM };
        centered(canvas, BACK_WORDS, center(back), color, 2);
    }
}

/// Legs still to fly, from leg `leg` (1 is A, not yet cleared) of zone
/// `zone`, to the gate of the next rung, and that rung: at gate 4 (the
/// next zone's leg A) 8 to THE SEAM.
pub fn legs_to_rung(zone: u32, leg: u32) -> (u32, Rung) {
    let (gate, rung) = Rung::next_from(zone);
    let legs = (gate - zone.min(gate)) * ZONE_LEGS + (ZONE_LEGS + 1 - leg.clamp(1, ZONE_LEGS));
    (legs, rung)
}

/// The goal line: `8 LEGS TO THE SEAM`, `1 LEG TO OUTER DARK`.
pub fn legs_line(legs: u32, rung: Rung) -> String {
    let s = if legs == 1 { "" } else { "S" };
    format!("{legs} LEG{s} TO {}", rung.label())
}

/// The widest the gate's escape line may be (the panel's inside, as the
/// rung's name).
pub const GATE_ESCAPE_W: i32 = 220;
/// Between the escape's words and its pay, at scale 1 (doubled at 2).
pub const GATE_ESCAPE_GAP: i32 = 5;

/// A zone boss's escape on the gate's note row, centred on `at`:
/// `ESCAPED 70%` in salmon, then the pay in gold; scale 2, or small
/// when the pay is too long for the panel at 2 (read with no time
/// limit, as the map's stops).
fn draw_gate_escape(canvas: &mut Canvas, at: (i32, i32), (tenths, points): (u8, u64)) {
    let (words, pay) = plate::gate_escape_words(tenths, points);
    let width = |scale: i32| {
        pixelfont::text_size(&words, scale).0
            + GATE_ESCAPE_GAP * scale
            + pixelfont::text_size(&pay, scale).0
    };
    let size = if width(2) <= GATE_ESCAPE_W {
        Size::Scale(2)
    } else {
        Size::Small(Small::MapNode)
    };
    let scale = size.scale();
    let (_, h) = pixelfont::text_size(&words, scale);
    let left = at.0 - width(scale) / 2;
    let top = at.1 - h / 2;
    label(canvas, &words, (left, top), master::SALMON, size);
    let x = left + pixelfont::text_size(&words, scale).0 + GATE_ESCAPE_GAP * scale;
    label(canvas, &pay, (x, top), GOLD, size);
}

/// A node that is not a choice: a small frame and its icon at scale 1,
/// in colour when it can still be reached, slate when flown, dusk when
/// cut off.
fn draw_node(
    canvas: &mut Canvas,
    layout: &Layout,
    (leg, lane): (u32, usize),
    node: Node,
    stop: Stop,
) {
    let area = layout.field_rect();
    let rect = on_canvas(lanes::node_box(leg, lane), layout);
    canvas.fill_rect(rect, master::BLACK);
    let (rim, colors) = match stop {
        Stop::Flown => (master::SLATE, [[master::SLATE; 8]; 3]),
        Stop::Cut => (master::DUSK, [[master::DUSK; 8]; 3]),
        _ => (BOX_BLUE, palette::node(node)),
    };
    canvas.outline(rect, rim, 1);
    #[cfg(test)]
    log::with(|log| log.frames.push((rect, 1)));
    let at = (rect.x + 4, rect.y + 4);
    scene::art_at(canvas, node_icon(node), at, (&colors, 1, false), area);
}

/// A link from `a` to `b` (canvas px), a run of rects row by row, its
/// width and colour by `look`; its ends stay under the nodes.
/// The zone boss's name on the map: its centre this far under the
/// icon's.
pub const BOSS_NAME_BELOW: i32 = 27;
/// Links to the zone boss stop this far under its name.
pub const LINK_CLEAR: i32 = 2;

/// A link from `a` to `b` (canvas px), clipped to `area`.
fn draw_link(canvas: &mut Canvas, a: (i32, i32), b: (i32, i32), look: Link, area: Rect) {
    let (width, color) = look.look();
    let (top, bottom) = if a.1 < b.1 { (a, b) } else { (b, a) };
    let rows = (bottom.1 - top.1).max(1);
    for dy in 0..=rows {
        let x = top.0 + (bottom.0 - top.0) * dy / rows;
        let rect = Rect::new(x - width / 2, top.1 + dy, width, 1);
        if look == Link::Off && dy % 4 >= 2 {
            // Cut off: dotted, so it reads as gone without colour.
            continue;
        }
        fill(canvas, rect, area, color);
        #[cfg(test)]
        if let Some(drawn) = clip_rect(rect, area) {
            log::with(|log| log.links.push(drawn));
        }
    }
}

/// The part of `rect` inside `area`, if any.
#[cfg(test)]
fn clip_rect(rect: Rect, area: Rect) -> Option<Rect> {
    let (x, y) = (rect.x.max(area.x), rect.y.max(area.y));
    let right = (rect.x + rect.w).min(area.x + area.w);
    let bottom = (rect.y + rect.h).min(area.y + area.h);
    (right > x && bottom > y).then(|| Rect::new(x, y, right - x, bottom - y))
}
