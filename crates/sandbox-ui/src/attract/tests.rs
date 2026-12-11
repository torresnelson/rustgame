use super::*;
use crate::pixel::measure::STEPS_PER_SECOND;
use crate::pixel::palette::DUSK;
use crate::widgets::{BLINK_ON, BLINK_STEPS};

#[test]
fn a_demo_waits_ten_seconds_and_lasts_thirty() {
    assert_eq!(ATTRACT_IDLE as usize, 10 * STEPS_PER_SECOND);
    assert_eq!(DEMO_STEPS as usize, 30 * STEPS_PER_SECOND);
}

/// Steps `attract` quietly `n` times and returns the last event.
fn quiet(attract: &mut Attract, n: u32) -> Event {
    (0..n).fold(Event::None, |_, _| attract.step(false))
}

#[test]
fn idle_starts_a_demo_at_exactly_attract_idle() {
    let mut attract = Attract::new();
    for _ in 1..ATTRACT_IDLE {
        assert_eq!(attract.step(false), Event::None);
        assert!(!attract.playing());
    }
    assert_eq!(attract.step(false), Event::Start(DEMO_SEEDS[0]));
    assert_eq!(
        attract.demo,
        Some(Demo {
            seed: DEMO_SEEDS[0],
            steps: 0
        })
    );
}

#[test]
fn input_on_the_title_restarts_the_wait_and_passes_on() {
    let mut attract = Attract::new();
    quiet(&mut attract, ATTRACT_IDLE - 1);
    assert_eq!(attract.input(), Event::None);
    assert_eq!(attract.idle, 0);
    assert_eq!(quiet(&mut attract, ATTRACT_IDLE - 1), Event::None);
    assert_eq!(attract.step(true), Event::None);
    assert_eq!(
        quiet(&mut attract, ATTRACT_IDLE),
        Event::Start(DEMO_SEEDS[0])
    );
}

#[test]
fn any_input_ends_a_demo_and_is_swallowed() {
    for at in [0, 1, 500, DEMO_STEPS - 1] {
        let mut attract = Attract::new();
        quiet(&mut attract, ATTRACT_IDLE + at);
        assert!(attract.playing());
        assert_eq!(attract.input(), Event::Swallow);
        assert!(!attract.playing());
        assert_eq!(attract.idle, 0);
        // The same through `step`, and only the first input swallows.
        quiet(&mut attract, ATTRACT_IDLE);
        assert_eq!(attract.step(true), Event::Swallow);
        assert_eq!(attract.step(true), Event::None);
    }
}

#[test]
fn a_demo_ends_at_demo_steps() {
    let mut attract = Attract::new();
    quiet(&mut attract, ATTRACT_IDLE);
    assert_eq!(quiet(&mut attract, DEMO_STEPS - 1), Event::None);
    assert!(attract.playing());
    assert_eq!(attract.step(false), Event::End);
    assert!(!attract.playing());
    // Back on the title, the next demo waits the whole idle time again.
    assert_eq!(quiet(&mut attract, ATTRACT_IDLE - 1), Event::None);
    assert_eq!(attract.step(false), Event::Start(DEMO_SEEDS[1]));
}

#[test]
fn a_demo_ends_at_its_game_over() {
    let mut attract = Attract::new();
    quiet(&mut attract, ATTRACT_IDLE + 42);
    attract.over();
    assert!(!attract.playing());
    assert_eq!(attract.idle, 0);
    assert_eq!(
        quiet(&mut attract, ATTRACT_IDLE),
        Event::Start(DEMO_SEEDS[1])
    );
}

#[test]
fn seeds_rotate_and_come_round_again() {
    let mut attract = Attract::new();
    let mut seeds = Vec::new();
    for _ in 0..2 * DEMO_SEEDS.len() {
        let Event::Start(seed) = quiet(&mut attract, ATTRACT_IDLE) else {
            panic!("no demo started");
        };
        seeds.push(seed);
        attract.over();
    }
    let twice: Vec<u64> = DEMO_SEEDS.iter().chain(&DEMO_SEEDS).copied().collect();
    assert_eq!(seeds, twice);
    let mut unique = DEMO_SEEDS.to_vec();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), DEMO_SEEDS.len());
}

/// A stand-in game: scores every step, over after a seeded number of
/// steps; its draw depends only on its state.
#[derive(Clone, Debug, PartialEq)]
struct Toy {
    score: u32,
    left: u32,
    seed: u64,
}

impl Toy {
    fn new(seed: u64) -> Self {
        Self {
            score: 0,
            // The last demo seed never dies: its demo runs out of time.
            left: if seed == DEMO_SEEDS[3] {
                u32::MAX
            } else {
                400 + (seed % 7) as u32 * 50
            },
            seed,
        }
    }

    /// One step with the autopilot; true at game over.
    fn step(&mut self) -> bool {
        self.score += 10 + (self.seed % 5) as u32;
        self.left = self.left.saturating_sub(1);
        self.left == 0
    }

    fn draw(&self, canvas: &mut Canvas, area: Rect, step: u64) {
        let x = area.x + (self.score as i32 % area.w);
        canvas.fill_rect(Rect::new(x, area.y + 40, 2, 2), SKY);
        overlay(canvas, area, step, "TAP TO START");
    }
}

/// A stand-in host: the title, real games started by input, demos, and
/// a best kept live on the HUD and saved at the end of a real run, the
/// way the games do.
#[derive(Default)]
struct Host {
    attract: Attract,
    best: u32,
    saves: Vec<u32>,
    game: Option<Toy>,
    demo: Option<Toy>,
    started: u32,
    timed_out: u32,
}

impl Host {
    /// One frame of one step; `input` is a key, tap or click.
    fn frame(&mut self, input: bool) {
        if let Some(game) = &mut self.game {
            let over = game.step();
            self.best = self.attract.best(self.best, game.score);
            if over {
                self.game = None;
                self.saves.push(self.best);
            }
            return;
        }
        if input {
            if self.attract.input() == Event::Swallow {
                // Back to the title; the demo is dropped, never scored.
                self.demo = None;
            } else {
                self.started += 1;
                self.game = Some(Toy::new(99));
            }
            return;
        }
        match self.attract.step(false) {
            Event::Start(seed) => self.demo = Some(Toy::new(seed)),
            Event::End | Event::Swallow => {
                self.timed_out += 1;
                self.demo = None;
            }
            Event::None => {
                if let Some(demo) = &mut self.demo {
                    let over = demo.step();
                    self.best = self.attract.best(self.best, demo.score);
                    if over {
                        self.demo = None;
                        self.attract.over();
                    }
                }
            }
        }
    }
}

#[test]
fn a_demo_never_changes_the_best() {
    let mut host = Host {
        best: 5,
        ..Host::default()
    };
    // Two rounds of the seeds: demos ended by input on even rounds, by
    // game over (seeds 0 to 2) or by time (seed 3) on odd ones.
    for round in 0..2 * DEMO_SEEDS.len() {
        while !host.attract.playing() {
            host.frame(false);
        }
        for _ in 0..300 {
            host.frame(false);
        }
        assert_eq!(host.attract.playing(), host.demo.is_some());
        if round % 2 == 0 {
            host.frame(true);
            assert!(!host.attract.playing());
            assert_eq!(
                host.started, 0,
                "the input that ended a demo started a game"
            );
        } else {
            while host.attract.playing() {
                host.frame(false);
            }
        }
    }
    assert_eq!(host.timed_out, 2);
    assert_eq!(host.best, 5);
    assert!(host.saves.is_empty(), "{:?}", host.saves);
    // A real game still sets and saves its best.
    host.frame(true);
    assert_eq!(host.started, 1);
    while host.game.is_some() {
        host.frame(false);
    }
    assert!(host.best > 5);
    assert_eq!(host.saves, vec![host.best]);
}

#[test]
fn the_best_during_a_demo_stays_put() {
    let mut attract = Attract::new();
    assert_eq!(attract.best(10, 30), 30);
    assert_eq!(attract.best(10, 3), 10);
    quiet(&mut attract, ATTRACT_IDLE);
    assert_eq!(attract.best(10, 30), 10);
}

const AREA: Rect = Rect {
    x: 6,
    y: 4,
    w: 180,
    h: 240,
};

/// A canvas filled with DUSK, bigger than [`AREA`] on every side.
fn backed() -> Canvas {
    let mut canvas = Canvas::new(200, 260);
    canvas.fill_rect(Rect::new(0, 0, 200, 260), DUSK);
    canvas
}

#[test]
fn the_same_seed_draws_the_same_frames() {
    let (mut a, mut b) = (Toy::new(DEMO_SEEDS[2]), Toy::new(DEMO_SEEDS[2]));
    for step in 0..120 {
        a.step();
        b.step();
        let (mut ca, mut cb) = (backed(), backed());
        a.draw(&mut ca, AREA, step);
        b.draw(&mut cb, AREA, step);
        assert!(ca == cb, "step {step}");
    }
}

#[test]
fn the_overlay_draws_inside_the_area() {
    let blank = backed();
    for prompt in ["TAP TO START", "PRESS SPACE OR TAP TO PLAY", ""] {
        for step in [0, 39, 40, 59, 61] {
            let mut canvas = backed();
            overlay(&mut canvas, AREA, step, prompt);
            for y in 0..260 {
                for x in 0..200 {
                    let inside = (AREA.x..AREA.x + AREA.w).contains(&x)
                        && (AREA.y..AREA.y + AREA.h).contains(&y);
                    if !inside {
                        assert_eq!(canvas.get(x, y), blank.get(x, y), "{prompt:?} ({x}, {y})");
                    }
                }
            }
        }
    }
}

#[test]
fn the_overlay_says_demo_and_blinks_the_prompt() {
    let said = |step| {
        let mut canvas = backed();
        canvas.record_text(true);
        overlay(&mut canvas, AREA, step, "TAP TO START");
        canvas
            .said()
            .iter()
            .map(|s| (s.text.clone(), s.scale))
            .collect::<Vec<_>>()
    };
    let demo = ("DEMO".to_owned(), 2);
    let prompt = ("TAP TO START".to_owned(), 2);
    assert_eq!(said(0), vec![demo.clone(), prompt.clone()]);
    assert_eq!(said(BLINK_ON - 1), vec![demo.clone(), prompt]);
    assert_eq!(said(BLINK_ON), vec![demo]);
    // The kit's blink: on two thirds of the time, under three changes
    // a second.
    let on = (0..BLINK_STEPS).filter(|&s| blink_on(s)).count() as u64;
    assert_eq!(3 * on, 2 * BLINK_STEPS);
    let changes = (1..STEPS_PER_SECOND as u64)
        .filter(|&s| blink_on(s) != blink_on(s - 1))
        .count();
    assert!(changes <= 3, "{changes} changes a second");
}

#[test]
fn a_long_prompt_drops_to_scale_one() {
    let mut canvas = backed();
    canvas.record_text(true);
    let long = "PRESS SPACE OR TAP TO PLAY";
    overlay(&mut canvas, AREA, 0, long);
    let line = canvas.said().iter().find(|s| s.text == long).unwrap();
    assert_eq!(line.scale, 1);
    assert!(line.rect.x >= AREA.x && line.rect.x + line.rect.w <= AREA.x + AREA.w);
}
