//! Banners on time (round ten, `plans/claude/ui/skyfire-banners.md`):
//! the rules of [`Banners`] on a world of plain values, then in the game.

use super::*;
use crate::game::banners::{
    ALERT_AFTER, BANNER_STEPS, Banners, CROSSED_MAX, Expiry, GROW, Message, Now, READ_STEPS,
    READ_STEPS_TWO, Rank, SHIP_DOWN_FRESH,
};
use sandbox_ui::pixel::palette as master;

/// The little of the game the banners see.
struct World {
    step: u64,
    leg: Leg,
    run_sector: u32,
    lap: u32,
    family: Family,
    items: Vec<Item>,
    active: Option<Item>,
    crossed: bool,
    tally: bool,
    banners: Banners,
}

impl World {
    fn new() -> Self {
        Self {
            step: 1_000,
            leg: Leg::Waves,
            run_sector: 1,
            lap: 1,
            family: Family::Fan,
            items: Vec::new(),
            active: None,
            crossed: false,
            tally: false,
            banners: Banners::default(),
        }
    }

    /// What the banners see now, with `items` held.
    fn now<'a>(&self, items: &'a [Item]) -> Now<'a> {
        Now {
            step: self.step,
            leg: self.leg,
            run_sector: self.run_sector,
            lap: self.lap,
            family: self.family,
            items,
            active: self.active,
            crossed: self.crossed,
            tally: self.tally,
        }
    }

    /// Ask for `message`.
    fn ask_message(&mut self, message: Message) {
        let items = self.items.clone();
        let now = self.now(&items);
        self.banners.ask(message, &now);
    }

    /// Ask for `text` now.
    fn ask(&mut self, text: &str, rank: Rank, expiry: Expiry) {
        self.ask_message(Message::new(text, rank, expiry, self.step));
    }

    /// Ask for a two-line `text` now.
    fn ask_two(&mut self, text: &str, rank: Rank, expiry: Expiry) {
        self.ask_message(Message::new(text, rank, expiry, self.step).two_lines());
    }

    /// `steps` steps of play.
    fn wait(&mut self, steps: u64) {
        let items = self.items.clone();
        for _ in 0..steps {
            self.step += 1;
            let now = self.now(&items);
            self.banners.step(&now);
        }
    }

    /// The text up now.
    fn up(&self) -> Option<&str> {
        self.banners
            .shown(self.step)
            .map(|live| live.message.text.as_str())
    }

    /// Steps of play until `text` shows (at most `limit`).
    fn until_up(&mut self, text: &str, limit: u64) -> Option<u64> {
        for waited in 0..=limit {
            if self.up() == Some(text) {
                return Some(waited);
            }
            self.wait(1);
        }
        None
    }
}

#[test]
fn a_warning_never_shows_after_the_boss_comes() {
    // Waiting behind SHIP DOWN (an alert, never cut) as the warning
    // ends: dropped.
    let mut world = World::new();
    world.leg = Leg::Warning(30);
    world.ask("SHIP DOWN", Rank::Alert, Expiry::Steps(SHIP_DOWN_FRESH));
    world.ask("WARNING", Rank::Alert, Expiry::WarningLeg);
    assert_eq!(world.up(), Some("SHIP DOWN"));
    world.wait(30);
    world.leg = Leg::Boss;
    assert_eq!(world.until_up("WARNING", 3 * BANNER_STEPS), None);
    assert!(world.banners.waiting.is_empty());
    // Live as the boss comes: it ends once read, not before.
    let mut world = World::new();
    world.leg = Leg::Warning(20);
    world.ask("WARNING", Rank::Alert, Expiry::WarningLeg);
    world.wait(20);
    world.leg = Leg::Boss;
    world.wait(1);
    assert_eq!(world.up(), Some("WARNING"), "still being read");
    world.wait(GROW + READ_STEPS - 21);
    assert_eq!(world.up(), None, "read, and the boss is in");
}

#[test]
fn an_alert_interrupts_and_the_banner_comes_back() {
    let mut world = World::new();
    // Records show at the calm (round thirteen, D2 B).
    world.leg = Leg::Salvage;
    world.ask("MEDAL: FAST BOSS", Rank::Record, Expiry::Never);
    world.wait(20);
    world.ask("SHIP DOWN", Rank::Alert, Expiry::Steps(SHIP_DOWN_FRESH));
    assert_eq!(world.up(), Some("SHIP DOWN"), "at once, the medal open");
    assert_eq!(world.banners.waiting(), ["MEDAL: FAST BOSS"]);
    world.wait(BANNER_STEPS - 1);
    assert_eq!(world.up(), Some("SHIP DOWN"), "an alert is never cut");
    world.wait(1);
    assert_eq!(world.up(), Some("MEDAL: FAST BOSS"), "back after it");
    world.wait(BANNER_STEPS - 1);
    assert_eq!(world.up(), Some("MEDAL: FAST BOSS"), "in full");
    assert_eq!(world.banners.resumed, 1);
    // Not before the band has opened.
    let mut world = World::new();
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    world.wait(2);
    world.ask("SHIP DOWN", Rank::Alert, Expiry::Steps(SHIP_DOWN_FRESH));
    assert_eq!(world.up(), Some("EXTRA SHIP"));
    assert_eq!(world.until_up("SHIP DOWN", 20), Some(ALERT_AFTER - 2));
    // A banner already read is not brought back.
    let mut world = World::new();
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    world.wait(GROW + READ_STEPS);
    world.ask("SHIP DOWN", Rank::Alert, Expiry::Steps(SHIP_DOWN_FRESH));
    assert_eq!(world.up(), Some("SHIP DOWN"));
    assert!(world.banners.waiting.is_empty());
}

#[test]
fn a_sector_name_shows_within_a_read() {
    // Behind any lower banner, the longest a two-line item's read.
    for (text, rank, lines) in [
        ("DILATOR", Rank::News, 2),
        ("PICK NEXT SECTOR", Rank::Prompt, 1),
        ("MEDAL: CLEAN LEG", Rank::Record, 1),
    ] {
        let mut world = World::new();
        world.leg = Leg::Clear(10);
        world.items.push(Item::Dilator);
        let message = Message::new(text, rank, Expiry::Never, world.step);
        let message = if lines == 2 {
            message.two_lines()
        } else {
            message
        };
        world.ask_message(message);
        world.wait(1);
        world.run_sector = 2;
        world.leg = Leg::Waves;
        world.ask_two("ZONE 1-B", Rank::Place, Expiry::RunSector(2));
        let waited = world.until_up("ZONE 1-B", BANNER_STEPS).unwrap();
        assert!(waited < GROW + READ_STEPS_TWO, "{text}: {waited}");
    }
}

#[test]
fn a_prompt_is_dropped_once_its_moment_passes() {
    // PICK NEXT SECTOR behind a sector clear, the pick made.
    let mut world = World::new();
    world.leg = Leg::Route(45);
    world.ask("LEG CLEAR", Rank::Place, Expiry::RunSector(1));
    world.ask("PICK NEXT SECTOR", Rank::Prompt, Expiry::Route);
    world.wait(10);
    world.leg = Leg::Clear(170);
    assert_eq!(world.until_up("PICK NEXT SECTOR", 3 * BANNER_STEPS), None);
    // FLY INTO A POD behind the dock's name, the dock over.
    let mut world = World::new();
    world.leg = Leg::Dock(100);
    world.run_sector = 3;
    world.ask_two("SECTOR 3", Rank::Place, Expiry::RunSector(3));
    world.ask("FLY INTO A POD", Rank::Prompt, Expiry::DockOrSalvage);
    world.wait(50);
    world.leg = Leg::Clear(180);
    assert_eq!(world.until_up("FLY INTO A POD", 3 * BANNER_STEPS), None);
    // Still on the route: shown as soon as the clear is read.
    let mut world = World::new();
    world.leg = Leg::Route(45);
    world.ask("LEG CLEAR", Rank::Place, Expiry::RunSector(1));
    world.ask("PICK NEXT SECTOR", Rank::Prompt, Expiry::Route);
    assert_eq!(
        world.until_up("PICK NEXT SECTOR", 3 * BANNER_STEPS),
        Some(BANNER_STEPS)
    );
}

#[test]
fn a_swapped_item_is_not_announced() {
    let mut world = World::new();
    world.leg = Leg::Salvage;
    world.ask("LEG CLEAR", Rank::Place, Expiry::RunSector(1));
    world.active = Some(Item::Dilator);
    world.ask_two("DILATOR", Rank::News, Expiry::Held(Item::Dilator));
    world.wait(5);
    world.active = Some(Item::Decoy);
    world.ask_two("DECOY", Rank::News, Expiry::Held(Item::Decoy));
    let mut seen = Vec::new();
    for _ in 0..4 * BANNER_STEPS {
        if let Some(up) = world.up()
            && seen.last() != Some(&up.to_string())
        {
            seen.push(up.to_string());
        }
        world.wait(1);
    }
    assert_eq!(seen, ["LEG CLEAR", "DECOY"]);
}

#[test]
fn equal_ranks_wait_their_full_time() {
    let mut world = World::new();
    world.items.push(Item::Dilator);
    world.ask_two("DILATOR", Rank::News, Expiry::Held(Item::Dilator));
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    assert_eq!(
        world.until_up("EXTRA SHIP", 3 * BANNER_STEPS),
        Some(BANNER_STEPS)
    );
    // Lower too.
    let mut world = World::new();
    // Records show at the calm (round thirteen, D2 B).
    world.leg = Leg::Salvage;
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    world.ask("NEW BEST", Rank::Record, Expiry::Never);
    assert_eq!(
        world.until_up("NEW BEST", 3 * BANNER_STEPS),
        Some(BANNER_STEPS)
    );
}

#[test]
fn a_read_banner_is_replaced_only_by_a_higher_rank() {
    // A prompt after a news item: once the news is read.
    let mut world = World::new();
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    world.wait(10);
    world.ask("PICK NEXT SECTOR", Rank::Prompt, Expiry::Never);
    assert_eq!(
        world.until_up("PICK NEXT SECTOR", BANNER_STEPS),
        Some(GROW + READ_STEPS - 10)
    );
    // Two lines take longer to read.
    let mut world = World::new();
    world.ask_two("DECOY", Rank::News, Expiry::Never);
    world.ask("PICK NEXT SECTOR", Rank::Prompt, Expiry::Never);
    assert_eq!(
        world.until_up("PICK NEXT SECTOR", BANNER_STEPS),
        Some(GROW + READ_STEPS_TWO)
    );
    // A read banner whose moment passed ends then; one still true stays.
    let mut world = World::new();
    world.leg = Leg::Route(50);
    world.ask("PICK NEXT SECTOR", Rank::Prompt, Expiry::Route);
    world.wait(GROW + READ_STEPS - 1);
    world.leg = Leg::Clear(100);
    world.wait(1);
    assert_eq!(world.up(), None, "read and gone stale");
    let mut world = World::new();
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    world.wait(GROW + READ_STEPS + 1);
    assert_eq!(world.up(), Some("EXTRA SHIP"));
}

#[test]
fn crossed_words_hold_the_clock_up_to_a_second() {
    let mut world = World::new();
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    world.crossed = true;
    // Not while the band opens (no words yet).
    world.wait(GROW - 1);
    assert_eq!(world.banners.live.as_ref().unwrap().held, 0);
    world.wait(30);
    assert_eq!(world.banners.live.as_ref().unwrap().held, 30);
    world.crossed = false;
    world.wait(BANNER_STEPS - GROW);
    assert_eq!(world.up(), Some("EXTRA SHIP"), "30 steps longer");
    world.wait(30);
    assert_eq!(world.up(), None);
    // At most a second in all.
    let mut world = World::new();
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    world.crossed = true;
    world.wait(BANNER_STEPS + CROSSED_MAX - 1);
    assert_eq!(world.banners.live.as_ref().unwrap().held, CROSSED_MAX);
    assert_eq!(world.up(), Some("EXTRA SHIP"));
    world.wait(1);
    assert_eq!(world.up(), None);
    // The read counts words seen: a held clock delays a replacement.
    let mut world = World::new();
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    world.ask("PICK NEXT SECTOR", Rank::Prompt, Expiry::Never);
    world.crossed = true;
    assert_eq!(
        world.until_up("PICK NEXT SECTOR", BANNER_STEPS + CROSSED_MAX),
        Some(GROW + READ_STEPS + CROSSED_MAX)
    );
}

#[test]
fn records_waiting_together_share_a_plate() {
    let mut world = World::new();
    // Records show at the calm (round thirteen, D2 B).
    world.leg = Leg::Salvage;
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    world.ask("MEDAL: CHAIN 25", Rank::Record, Expiry::Never);
    world.ask("NEW BEST", Rank::Record, Expiry::Never);
    world.wait(BANNER_STEPS);
    let live = world.banners.shown(world.step).unwrap();
    assert_eq!(live.message.text, "MEDAL: CHAIN 25");
    assert_eq!(live.more.as_deref(), Some("+ NEW BEST"));
    assert!(world.banners.waiting.is_empty());
    assert!(
        !live.read(world.step + GROW + READ_STEPS),
        "two lines to read"
    );
    // Three or more: a count.
    let mut world = World::new();
    // Records show at the calm (round thirteen, D2 B).
    world.leg = Leg::Salvage;
    world.ask("EXTRA SHIP", Rank::News, Expiry::Never);
    for record in [
        "NEW BEST",
        "MEDAL: CHAIN 25",
        "MEDAL: FAST BOSS",
        "HEAT 2 OPEN",
    ] {
        world.ask(record, Rank::Record, Expiry::Never);
    }
    world.wait(BANNER_STEPS);
    let live = world.banners.shown(world.step).unwrap();
    assert_eq!(live.message.text, "NEW BEST");
    assert_eq!(live.more.as_deref(), Some("+ 3 MORE"));
    // Each one logged as shown.
    assert!(world.banners.log.iter().all(|s| s.shown.is_some()));
}

#[test]
fn a_two_line_plate_waits_for_the_tally() {
    // The tally box sits under a one-line plate: an item (or merged
    // records) waits for it to go; one record alone does not.
    let mut world = World::new();
    world.leg = Leg::Salvage;
    world.tally = true;
    world.items.push(Item::Dilator);
    world.ask_two("DILATOR", Rank::News, Expiry::Held(Item::Dilator));
    world.ask("NEW BEST", Rank::Record, Expiry::Never);
    assert_eq!(world.up(), Some("NEW BEST"));
    world.wait(BANNER_STEPS + 10);
    assert_eq!(world.up(), None, "the item waits");
    world.tally = false;
    world.wait(1);
    assert_eq!(world.up(), Some("DILATOR"));
    let mut world = World::new();
    world.leg = Leg::Salvage;
    world.tally = true;
    world.ask("NEW BEST", Rank::Record, Expiry::Never);
    world.ask("HEAT 2 OPEN", Rank::Record, Expiry::Never);
    assert_eq!(world.up(), Some("NEW BEST"), "alone when asked");
    world.wait(BANNER_STEPS);
    assert_eq!(world.up(), Some("HEAT 2 OPEN"), "one left: one line");
}

// In the game.

/// Every text the game can put on a banner.
fn every_banner_text() -> Vec<String> {
    let mut texts: Vec<String> = [
        "WARNING",
        "SHIP DOWN",
        "LEG CLEAR",
        "ESCAPED",
        "PICK NEXT SECTOR",
        "FLY INTO A POD",
        "PODS COST SCRAP",
        CHAIN_WAITS_HINT,
        CHAIN_NEVER_WAITS_HINT,
        RAY_HINT,
        "EXTRA SHIP",
        "NEW BEST",
    ]
    .map(str::to_string)
    .to_vec();
    texts.extend([Family::Fan, Family::Ray, Family::Hound].map(|f| flavour(f).to_string()));
    let mut game = playing();
    for lap in 1..=12 {
        // Of a lap's news only scarce shields is a banner of its own
        // (round eleven, D2 A); the twists are second lines.
        let own = lap_banners(lap).iter().filter(|&&t| t == SHIELD_NEWS);
        texts.extend(own.map(|t| t.to_string()));
        for stage in 1..=RUN_STAGES {
            game.field.stage = RUN_STAGES * (lap - 1) + stage;
            texts.push(game.sector_name());
        }
    }
    let items = Item::ALL.into_iter().chain(Item::SERVICES);
    texts.extend(items.map(|i| i.info().name.to_string()));
    texts.extend(MEDALS.iter().map(|m| format!("MEDAL: {}", m.name)));
    texts.extend((1..=HEAT_LEVELS).map(|h| format!("HEAT {h} OPEN")));
    texts
}

#[test]
fn every_message_has_a_rank() {
    let game = playing();
    for text in every_banner_text() {
        assert!(game.plan(&text).is_some(), "{text} has no row");
        // Big on one line of the field.
        assert!(pixelfont::text_size(&text, 2).0 <= FIELD_W as i32, "{text}");
    }
    // The lap's twists ride on a title or a WARNING (round eleven, F6):
    // no row of their own, so a stray ask fails `show`'s assert; each
    // fits the field as a second line.
    for twist in WAVE_TWISTS.into_iter().chain(BOSS_TWISTS) {
        assert!(game.plan(twist).is_none(), "{twist} has a row");
        assert!(
            pixelfont::text_size(twist, 2).0 <= FIELD_W as i32,
            "{twist}"
        );
    }
    for twist in LAP_NEWS {
        let told = WAVE_TWISTS.contains(&twist) || BOSS_TWISTS.contains(&twist);
        assert!(told || twist == SHIELD_NEWS, "{twist} is told nowhere");
    }
    // A text the table does not know has none (`show` asserts it).
    for text in [
        "HELLO",
        "SECTOR 3",
        "LAP 2 SECTOR 3",
        "ZONE 2-A",
        "ZONE X",
        "MEDAL: NONE",
    ] {
        assert!(game.plan(text).is_none(), "{text}");
    }
    // Survive, act, progress, record.
    let rank = |text: &str| game.plan(text).unwrap().0;
    assert_eq!(rank("WARNING"), Rank::Alert);
    assert_eq!(rank("SHIP DOWN"), Rank::Alert);
    assert_eq!(rank("ZONE 4-D"), Rank::Place);
    assert_eq!(rank("FLY INTO A POD"), Rank::Prompt);
    assert_eq!(rank("DILATOR"), Rank::News);
    assert_eq!(rank("MEDAL: FAST BOSS"), Rank::Record);
}

#[test]
fn a_warning_shows_at_once_over_an_item() {
    let mut game = playing();
    game.field.leg = Leg::Waves;
    game.field.take_item(Item::Dilator);
    game.show("DILATOR");
    for _ in 0..20 {
        game.step(NOTHING);
    }
    game.field.leg = Leg::Warning(100);
    game.show("WARNING");
    assert_eq!(game.banner(), Some("WARNING"));
    assert_eq!(game.waiting(), ["DILATOR"], "it comes back after");
}

#[test]
fn the_next_sector_names_itself_as_it_starts() {
    // A first run's clear: its news, the item, the route's prompt while
    // the cards are up, then the next sector named as it starts.
    let mut game = playing();
    game.progress.runs = 1;
    let mut game = cleared_from(game);
    let pod = loop {
        game.step(NOTHING);
        if !game.field.pedestals.is_empty() && game.field.pedestals.iter().all(Pedestal::stopped) {
            break game.field.pedestals[0];
        }
    };
    (game.field.ship.x, game.field.ship.y) = (pod.x, pod.y);
    while !matches!(game.field.leg, Leg::Route(_)) {
        game.step(NOTHING);
    }
    let mut prompt = false;
    while matches!(game.field.leg, Leg::Route(_)) {
        prompt |= game.banner() == Some("PICK NEXT SECTOR");
        if matches!(game.field.leg, Leg::Route(shown) if shown >= ROUTE_WAIT + 120) {
            key(&mut game, Key::Fire);
        }
        game.step(NOTHING);
    }
    // Round fifteen: no banner over the map; its foot says how to pick.
    assert!(!prompt, "no prompt banner over the map");
    while game.field.stage == 2 {
        game.step(NOTHING);
    }
    let start = game.steps;
    while game.banner() != Some(&*game.sector_name()) {
        game.step(NOTHING);
        assert!(game.steps - start < GROW + READ_STEPS_TWO, "late");
    }
}

#[test]
fn a_banners_words_sit_on_its_band() {
    let mut game = playing();
    game.field.stage = 2;
    for (text, more, two) in [
        ("EXTRA SHIP", None, false),
        ("ZONE 1-B", None, true),
        ("DILATOR", None, true),
        ("NEW BEST", Some("+ FAST BOSS"), true),
    ] {
        let [title, second] = game.banner_words(text, more);
        assert_eq!(title.w, pixelfont::text_size(text, 2).0, "{text}");
        assert_eq!(title.x * 2 + title.w, FIELD_W as i32, "{text} centred");
        assert!(title.y >= 96 && title.y + title.h <= 96 + 26, "{text}");
        assert_eq!(second.w > 0, two, "{text}");
        if two {
            assert!(second.y > title.y + title.h && second.y + second.h <= 96 + 44);
        }
    }
}

#[test]
fn a_drone_over_the_words_holds_the_banner() {
    let mut game = playing();
    game.field.leg = Leg::Waves;
    game.field.ship.invulnerable = u32::MAX;
    game.field.spawn(Wave::Column { x: 120.0, count: 1 }, None);
    game.show("EXTRA SHIP");
    let [words, _] = game.banner_words("EXTRA SHIP", None);
    let held = |game: &Game| game.banners.live.as_ref().map_or(0, |l| l.held);
    for _ in 0..40 {
        // On the title's middle, wherever its path would take it.
        let drone = &mut game.field.enemies[0];
        (drone.x, drone.y) = (120.0, (words.y + words.h / 2) as f32);
        game.step(NOTHING);
    }
    // Held from the band's opening on.
    assert!((30..=33).contains(&held(&game)), "{}", held(&game));
    // Clear of the words: the clock runs again.
    let before = held(&game);
    game.field.enemies.clear();
    for _ in 0..10 {
        game.step(NOTHING);
    }
    assert_eq!(held(&game), before);
    // Not out of a fight.
    let mut calm = playing();
    calm.field.leg = Leg::Salvage;
    calm.field.spawn(Wave::Column { x: 120.0, count: 1 }, None);
    calm.show("EXTRA SHIP");
    for _ in 0..40 {
        let drone = &mut calm.field.enemies[0];
        (drone.x, drone.y) = (120.0, (words.y + words.h / 2) as f32);
        calm.step(NOTHING);
    }
    assert_eq!(held(&calm), 0);
}

// Medals at a clear (decision 2 A).

#[test]
fn medals_at_a_clear_are_tally_rows() {
    let mut game = playing();
    game.field.chain.links = 26;
    game.field.chain.gauge = 60;
    let mut game = cleared_from(game);
    assert!(game.take_sounds().contains(&"medal"), "the jingle stays");
    // CLEAN LEG and FAST BOSS came with the clear: rows, not plates.
    for name in ["CLEAN LEG", "FAST BOSS"] {
        assert!(game.tally_medals.contains(&name), "{:?}", game.tally_medals);
        let plate = format!("MEDAL: {name}");
        assert!(!game.waiting().contains(&plate.as_str()), "{plate}");
        assert_ne!(game.banner(), Some(plate.as_str()));
    }
    for _ in 0..TALLY_STEPS {
        game.step(NOTHING);
    }
    let rows = game.tally_rows();
    for name in ["CLEAN LEG", "FAST BOSS"] {
        let row = (
            name.to_string(),
            draw::TALLY_MEDAL.to_string(),
            master::WHITE,
        );
        assert!(rows.contains(&row), "{rows:?}");
    }
    // Gone with the tally; the next clear starts afresh.
    let mut again = cleared_from(game);
    assert!(again.tally_medals.is_empty(), "earned before");
    again.step(NOTHING);
    // A medal with no tally up is a plate, once the fight is over
    // (round thirteen, D2 B).
    let mut chain = playing();
    chain.field.chain.best = 30;
    chain.step(NOTHING);
    chain.step(NOTHING);
    assert!(chain.tally_medals.is_empty());
    assert!(chain.waiting().contains(&"MEDAL: CHAIN 25"));
}

#[test]
fn the_tally_fits_four_medals() {
    let mut game = cleared();
    game.tally = game.tally.map(|(t, step, _)| (t, step, Some(-123_456)));
    game.tally_medals = vec!["CLEAN LEG", "NEST RAIDER", "DEEP RUN", "HARD WON"];
    let rows = game.tally_rows();
    // Eight rows, and a ninth for the warden's NO-HIT once the core pays
    // it in `Tally::no_hit` (round seventeen: one NO-HIT row for every
    // boss, read from that field alone).
    let no_hit = game.tally.unwrap().0.no_hit > 0;
    assert_eq!(rows.len(), 8 + usize::from(no_hit), "{rows:?}");
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let rect = Game::tally_rect(field, rows.len());
        assert!(inside_rect(field, rect), "{rect:?} in {field:?}");
        // Clear of the upright field's item row at its foot.
        assert!(rect.y + rect.h <= draw::item_strip_y(field), "{rect:?}");
        for (name, value, _) in &rows {
            let size = draw::tally_row_size(name, value, rect.w - 16);
            assert_eq!(size, draw::Size::Scale(2), "{name} {value} in {}", rect.w);
        }
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        for name in &game.tally_medals {
            let line = log.said.iter().find(|s| s.text == *name).unwrap();
            assert_eq!(line.color, master::GOLD, "{name} in gold");
            assert_eq!(line.size, draw::Size::Scale(2), "{name} big");
        }
    }
    // At most four: a fifth is a plate.
    assert_eq!(draw::TALLY_MEDALS, 4);
}

// Framed plates (section 5.2).

#[test]
fn every_plate_is_framed() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    for layout in [landscape(), portrait()] {
        use crate::palette::cast_ramps::{PLATE_ITEM, PLATE_PLAIN};
        for (text, plate) in [("DILATOR", PLATE_ITEM), ("EXTRA SHIP", PLATE_PLAIN)] {
            let mut game = playing();
            game.steps += BANNER_STEPS;
            game.field.leg = Leg::Salvage;
            put_banner(&mut game, text, 30);
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let log = draw::log::record(|| game.draw(&mut canvas, &layout));
            let band = log.bands[0];
            // A column clear of the words.
            let x = band.x + 3;
            let at = |y: i32| canvas.get(x, y).unwrap();
            assert_eq!(at(band.y - 1), master::BLACK, "{text}: keyline");
            assert_eq!([at(band.y), at(band.y + 1)], [plate.rim; 2], "{text}: rim");
            assert_eq!(at(band.y + 2), plate.mid, "{text}");
            let foot = band.y + band.h;
            assert_eq!([at(foot - 4), at(foot - 3)], [plate.rim; 2], "{text}");
            assert_eq!([at(foot - 2), at(foot - 1)], [master::BLACK; 2], "{text}");
        }
    }
}

// Round eleven (`plans/claude/ui/skyfire-round11.md`, F2 and F5): news
// that cannot be read before the jump waits, so the next sector's
// title is never late behind it.

impl World {
    /// The Clear leg's last `left` steps, counting down, then the jump
    /// into run sector `sector`'s waves.
    fn clear_then_jump(&mut self, left: u32, sector: u32) {
        for steps in (1..=left).rev() {
            self.leg = Leg::Clear(steps);
            self.wait(1);
        }
        self.leg = Leg::Waves;
        self.run_sector = sector;
    }
}

#[test]
fn news_waits_for_the_jump() {
    let mut world = World::new();
    world.leg = Leg::Clear(40);
    world.ask_two("MISSILE RACK", Rank::News, Expiry::Never);
    assert_eq!(world.up(), None, "it cannot be read before the jump");
    world.ask("MEDAL: FAST BOSS", Rank::Record, Expiry::Never);
    assert_eq!(world.up(), None, "nor a record");
    world.clear_then_jump(40, 2);
    world.ask_two("ZONE 1-B", Rank::Place, Expiry::RunSector(2));
    assert_eq!(world.up(), Some("ZONE 1-B"), "the title at once");
    let waited = world.until_up("MISSILE RACK", BANNER_STEPS);
    assert!(waited.is_some(), "the item after it");
}

#[test]
fn news_that_fits_before_the_jump_still_shows() {
    let mut world = World::new();
    world.leg = Leg::Clear((GROW + READ_STEPS_TWO) as u32);
    world.ask_two("MISSILE RACK", Rank::News, Expiry::Never);
    assert_eq!(world.up(), Some("MISSILE RACK"));
    let mut world = World::new();
    world.leg = Leg::Clear((GROW + READ_STEPS) as u32);
    world.ask("NEW BEST", Rank::Record, Expiry::Never);
    assert_eq!(world.up(), Some("NEW BEST"));
    // A prompt or a place is never held back.
    let mut world = World::new();
    world.leg = Leg::Clear(5);
    world.ask("VICTORY", Rank::Place, Expiry::Never);
    assert_eq!(world.up(), Some("VICTORY"));
}

#[test]
fn a_sector_title_never_waits_behind_late_news() {
    // `qa_banner_timing`, seed 18: two items taken on the route; the
    // second came up 7 steps before the jump and held `LAP 2 SECTOR 4`
    // (now `ZONE 3-D`) 91 steps.
    let mut world = World::new();
    world.leg = Leg::Route(0);
    world.ask_two("REACTIVE PLATE", Rank::News, Expiry::Never);
    world.wait(8);
    world.ask_two("MISSILE RACK", Rank::News, Expiry::Never);
    assert_eq!(world.up(), Some("REACTIVE PLATE"));
    // REACTIVE PLATE ends with 7 steps of the Clear leg left.
    world.wait(BANNER_STEPS - 8 - 23);
    world.clear_then_jump(30, 12);
    world.ask_two("ZONE 3-D", Rank::Place, Expiry::RunSector(12));
    let waited = world.until_up("ZONE 3-D", 60);
    assert!(waited.is_some_and(|w| w <= 60), "{waited:?}");
}

#[test]
fn a_surge_warning_cuts_ship_down_and_never_waits_it_out() {
    use crate::game::banners::SURGE_WORD;
    // The game's own expiry for SURGE: the warning and half a second.
    let surge = Expiry::Steps(u64::from(skyfire_core::SURGE_WARN) + 30);
    // A ship lost on each step up to SHIP DOWN's read before the
    // warning: SURGE is up within ALERT_AFTER of SHIP DOWN's coming.
    for before in 0..=GROW + READ_STEPS {
        let mut world = World::new();
        world.ask("SHIP DOWN", Rank::Alert, Expiry::Steps(SHIP_DOWN_FRESH));
        world.wait(before);
        world.ask(SURGE_WORD, Rank::Alert, surge);
        let waited = world
            .until_up(SURGE_WORD, BANNER_STEPS)
            .expect("SURGE shows");
        assert!(
            before + waited <= ALERT_AFTER.max(before),
            "{before}: {waited}"
        );
        // It then runs its time: nothing cuts it.
        world.wait(BANNER_STEPS - 1);
        assert_eq!(world.up(), Some(SURGE_WORD), "{before}");
    }
    // The other way round: SHIP DOWN waits behind SURGE, as before.
    let mut world = World::new();
    world.ask(SURGE_WORD, Rank::Alert, surge);
    world.wait(ALERT_AFTER);
    world.ask("SHIP DOWN", Rank::Alert, Expiry::Steps(SHIP_DOWN_FRESH));
    world.wait(1);
    assert_eq!(world.up(), Some(SURGE_WORD));
    // And SURGE does not cut the boss's WARNING.
    let mut world = World::new();
    world.leg = Leg::Warning(200);
    world.ask("WARNING", Rank::Alert, Expiry::WarningLeg);
    world.wait(ALERT_AFTER);
    world.ask(SURGE_WORD, Rank::Alert, surge);
    world.wait(1);
    assert_eq!(world.up(), Some("WARNING"));
}
