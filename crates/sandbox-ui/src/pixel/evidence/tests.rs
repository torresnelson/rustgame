use super::*;
use crate::juice::{FlashGate, Motion};
use crate::music::cues;
use crate::music::kit::{MUSIC_BUDGET, fixture};
use crate::pixel::palette::{BLACK, BLUE, GOLD, MASTER, NAVY, NIGHT, RED, SKY, SPACE, WHITE};
use crate::pixel::registry::Budget;
use crate::pixel::shots::{ENV, read_ppm};
use crate::pixel::sprite::{Look, SpriteLayer};
use crate::widgets::{
    Over, Prompt, centered, draw_sound_button, fit_scale, game_over, sound_button, stat_box,
    stat_box_size,
};
use touch::phone::css_per_px;

/// A folder of its own under the system's temporary folder.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rustgame-evidence-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// The files in `dir`, sorted.
fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

// The kit's fixture game: a ship on a night field, a score box, a play
// button and a sound button, drawn with the kit's widgets.

const HULL: [Rgb; 3] = [NAVY, BLUE, SKY];
const LAMP: [Rgb; 3] = [RED, GOLD, WHITE];
#[rustfmt::skip]
const SHIP_A: [&str; 6] = [
    "..aa..",
    ".abca.",
    "abccba",
    "abbbba",
    "a.aa.a",
    "a....a",
];
#[rustfmt::skip]
const SHIP_B: [&str; 6] = [
    "..aa..",
    ".acba.",
    "abccba",
    "abbbba",
    ".a..a.",
    "......",
];
const LIGHT: [&str; 2] = ["c", "b"];
const SHIP: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&SHIP_A, HULL, (0, 0)),
        SpriteLayer::new(&LIGHT, LAMP, (2, 1)),
    ],
    &[SpriteLayer::new(&SHIP_B, HULL, (0, 0))],
];
const SHOT: [&str; 3] = ["c", "b", "a"];

/// The fixture's grounds.
const GROUNDS: [Rgb; 2] = [SPACE, NIGHT];

/// The fixture's art.
fn art() -> Vec<Art<'static>> {
    vec![
        Art::new("ship", Budget::LARGE, SHIP),
        Art::plain("shot", &[&SHOT], LAMP),
    ]
}

/// A fixture layout: canvas size, field, play button and sound button.
struct Layout {
    size: (i32, i32),
    field: Rect,
    play: Rect,
    sound: Rect,
    score: (i32, i32),
}

fn landscape() -> Layout {
    Layout {
        size: (320, 240),
        field: Rect::new(8, 8, 240, 224),
        play: Rect::new(256, 168, 56, 64),
        sound: Rect::new(272, 8, 40, 40),
        score: (256, 64),
    }
}

fn portrait() -> Layout {
    Layout {
        size: (240, 400),
        field: Rect::new(8, 56, 224, 256),
        play: Rect::new(8, 320, 224, 72),
        sound: Rect::new(192, 8, 40, 40),
        score: (8, 12),
    }
}

/// A fixture screen (`ready`, `playing` or `over`), with its text
/// recorded, and its buttons.
fn draw(layout: &Layout, screen: &str, input: InputKind, step: u64) -> (Canvas, Vec<Rect>) {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    canvas.record_text(true);
    canvas.fill(BLACK);
    let field = layout.field;
    canvas.fill_rect(field, NIGHT);
    let ship = &art()[0];
    let at = (field.x + field.w / 2 - 3, field.y + field.h - 24);
    let frame = (step / 8) as usize;
    ship.layers(frame)
        .draw_keyed(&mut canvas, at, Look::PLAIN, BLACK, field);
    art()[1]
        .layers(0)
        .draw(&mut canvas, (at.0 + 2, at.1 - 12), Look::PLAIN, field);
    let size = stat_box_size("SCORE", "120", layout.size);
    let score = Rect::new(layout.score.0, layout.score.1, size.0, size.1);
    stat_box(&mut canvas, score, "SCORE", "120");
    draw_sound_button(&mut canvas, &sound_button(layout.sound), true);
    canvas.fill_rect(layout.play, BLUE);
    let cx = layout.play.x + layout.play.w / 2;
    centered(
        &mut canvas,
        "FLY",
        (cx, layout.play.y + layout.play.h / 2),
        WHITE,
        2,
    );
    let middle = (field.x + field.w / 2, field.y + field.h / 3);
    match screen {
        "ready" => {
            let prompt = Prompt::start(input);
            let scale = fit_scale(prompt, field.w - 8);
            centered(&mut canvas, prompt, middle, WHITE, scale);
        }
        "over" => {
            let over = Over {
                score: 120,
                best: 450,
                new_best: false,
                prompt: Prompt::restart(input),
                step,
            };
            let (w, h) = over.size();
            let rect = Rect::new(field.x + (field.w - w) / 2, middle.1 - h / 2, w, h);
            game_over(&mut canvas, rect, &over);
        }
        _ => {}
    }
    (canvas, vec![layout.play, layout.sound])
}

/// The fixture's frames as a bomb goes off every step, gated by a
/// [`FlashGate`].
fn flash_frames(layout: &Layout) -> Vec<Canvas> {
    let mut gate = FlashGate::default();
    (0..90)
        .map(|step| {
            let (mut canvas, _) = draw(layout, "playing", InputKind::Keys, step);
            gate.try_flash(step);
            gate.draw(&mut canvas, layout.field, step, Motion::default());
            canvas
        })
        .collect()
}

/// The kit's own evidence: the fixture game's screens in both layouts
/// and both inputs, its sheet, a flash strip, the fixture effects and
/// the demo cue sheet (`sfx::music::compose::demo`). Writes only when
/// `RUSTGAME_SHOTS` names a folder (`evidence.sh kit`).
#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("kit") else {
        return;
    };
    evidence.decision_words(&["START", "AGAIN"]);
    for (input, word) in [(InputKind::Keys, "keys"), (InputKind::Touch, "touch")] {
        evidence.input(input);
        for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
            for screen in ["ready", "playing", "over"] {
                let (canvas, buttons) = draw(&layout, screen, input, 0);
                let frame = Frame {
                    field: layout.field,
                    buttons: &buttons,
                };
                evidence.screen(&format!("{name}-{word}-{screen}"), &canvas, &frame);
            }
        }
    }
    evidence.sheet("cast", &art(), &GROUNDS);
    evidence.strip_canvases("bomb", &flash_frames(&landscape()), landscape().field);
    let blip = sfx::fx::centred(&[sfx::Note::new(
        sfx::Wave::Square { duty: 0.25 },
        (880.0, 1_320.0),
        0.08,
        (0.3, 0.0),
    )]);
    let sounds = vec![("hit", fixture::hit()), ("blip", blip)];
    evidence.effects(&sounds, &[]);
    let tracks = cues::tracks(&sfx::music::compose::demo::sheet());
    evidence.music(&tracks, &cues::CueNames::default(), MUSIC_BUDGET);
    evidence.note("The kit's fixture game and demo cue sheet: no game plays them.");
    evidence.finish();
}

/// `evidence.sh`'s fallback for a game with no `evidence` test: when
/// [`PICTURES_ENV`] names the game and `RUSTGAME_SHOTS` its folder, the
/// screenshots its `screenshots` test saved there are read back and
/// measured as pictures (no text, no buttons, the whole screen as the
/// field). Writes nothing otherwise.
#[test]
fn saved_screens() {
    let Some(game) = std::env::var_os(PICTURES_ENV).and_then(|g| g.into_string().ok()) else {
        return;
    };
    let Some(mut evidence) = Evidence::from_env(&game) else {
        return;
    };
    let dir = evidence.shots().dir.clone();
    let prefix = format!("{game}-");
    let mut found = 0;
    for file in listing(&dir) {
        let Some(name) = file
            .strip_prefix(&prefix)
            .and_then(|f| f.strip_suffix(".ppm"))
        else {
            continue;
        };
        let bytes = std::fs::read(dir.join(&file)).unwrap();
        let canvas = read_ppm(&bytes).unwrap_or_else(|e| panic!("{file}: {e}"));
        let (w, h) = canvas.size();
        let frame = Frame {
            field: Rect::new(0, 0, w, h),
            buttons: &[],
        };
        evidence.screen(name, &canvas, &frame);
        found += 1;
    }
    evidence.note(&format!(
        "Measured from {found} saved screenshots alone: the game has no `evidence` \
         test, so there is no text record, no touch target, and the field is the whole \
         screen (field colours count the HUD too). Opt in with `game/tests/kit.rs`."
    ));
    evidence.finish();
}

#[test]
fn nothing_is_written_without_the_variable() {
    if std::env::var_os(ENV).is_some_and(|d| !d.is_empty()) {
        return; // an evidence run; the normal run checks this
    }
    assert_eq!(Evidence::from_env("demo"), None);
}

#[test]
fn every_part_saves_its_pictures_and_tables() {
    let dir = scratch("save");
    let mut evidence = Evidence::new(Shots::new(dir.clone(), "demo"));
    let canvas = Canvas::new(4, 3);
    let frame = Frame {
        field: Rect::new(0, 0, 4, 3),
        buttons: &[],
    };
    evidence.screen("landscape-ready", &canvas, &frame);
    evidence.strip_canvases("flash", &[canvas.clone(), canvas], Rect::new(0, 0, 4, 3));
    evidence.sheet("cast", &art(), &GROUNDS);
    evidence.sheet("none", &[], &[]);
    evidence.strip("lums", &[0.0, 1.0]);
    evidence.effects(&[("hit", fixture::hit())], &[]);
    evidence.music(&fixture::tracks(), &cues::CueNames::default(), MUSIC_BUDGET);
    evidence.finish();
    assert_eq!(
        listing(&dir),
        [
            "demo-evidence.csv",
            "demo-evidence.md",
            "demo-landscape-ready.ppm",
            "demo-music",
            "demo-sheet-cast-deutan.ppm",
            "demo-sheet-cast-grey.ppm",
            "demo-sheet-cast-protan.ppm",
            "demo-sheet-cast-tritan.ppm",
            "demo-sheet-cast.ppm",
            "demo-sounds",
            "demo-sounds.csv",
            "demo-strip-flash.ppm",
        ]
    );
    assert_eq!(listing(&dir.join("demo-sounds")), ["hit.wav"]);
    let music = listing(&dir.join("demo-music"));
    assert!(music.contains(&"title-twice.wav".to_owned()), "{music:?}");
    assert!(music.contains(&"stage-t1.wav".to_owned()), "{music:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_screen_gives_one_row_equal_to_the_checks() {
    let layout = portrait();
    let input = InputKind::Touch;
    let (canvas, buttons) = draw(&layout, "over", input, 0);
    let dir = scratch("row");
    let mut evidence = Evidence::new(Shots::new(dir.clone(), "demo"));
    evidence.input(input);
    evidence.decision_words(&["AGAIN"]);
    let frame = Frame {
        field: layout.field,
        buttons: &buttons,
    };
    evidence.screen("portrait-over", &canvas, &frame);
    evidence.finish();
    let csv = std::fs::read_to_string(dir.join("demo-evidence.csv")).unwrap();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 2, "{csv}");
    assert_eq!(lines[0], CSV_HEADER);
    let row: Vec<&str> = lines[1].split(',').collect();
    let column = |name: &str| row[CSV_HEADER.split(',').position(|c| c == name).unwrap()];

    // The checks' own values.
    let size = canvas.size();
    let whole = Rect::new(0, 0, size.0, size.1);
    let said = canvas.said();
    let caps: Vec<f32> = said.iter().map(|l| cap_css(l.scale, size)).collect();
    let smallest_cap = caps.iter().copied().fold(f32::INFINITY, f32::min);
    let contrast = (said.iter())
        .filter_map(|l| text_contrast(&canvas, l))
        .fold(f32::INFINITY, f32::min);
    let targets: Vec<(&str, Rect)> = vec![("play", buttons[0]), ("sound", buttons[1])];
    let target = (buttons.iter())
        .map(|&r| target_css(r, size))
        .fold(f32::INFINITY, f32::min);
    let misses = check_hard(&canvas).len()
        + check_one_grid(&canvas, 1).len()
        + check_text(said, &canvas, CAP_FLOOR_CSS).len()
        + check_prompts(said, input).len()
        + check_decision_text(said, &["AGAIN"]).len()
        + check_game_over(said).len()
        + check_targets(&targets, size, TARGET_FLOOR_CSS).len();

    assert_eq!(column("screen"), "portrait-over");
    assert_eq!(column("input"), "touch");
    assert_eq!(column("width"), "240");
    assert_eq!(column("height"), "400");
    assert_eq!(column("colours"), colours(&canvas, whole).len().to_string());
    assert_eq!(
        column("field_colours"),
        colours(&canvas, layout.field).len().to_string()
    );
    assert_eq!(
        column("off_master"),
        off_master(&canvas, whole).len().to_string()
    );
    assert_eq!(column("blended"), canvas.blended().to_string());
    assert_eq!(column("scale"), canvas.scale().to_string());
    assert_eq!(column("text_lines"), said.len().to_string());
    assert_eq!(column("smallest_cap_css"), format!("{smallest_cap:.2}"));
    let under = caps.iter().filter(|&&c| c < CAP_FLOOR_CSS).count();
    assert_eq!(column("lines_under_floor"), under.to_string());
    assert_eq!(column("worst_text_contrast"), format!("{contrast:.2}"));
    assert_eq!(column("buttons"), "2");
    assert_eq!(column("smallest_target_css"), format!("{target:.2}"));
    assert_eq!(column("misses"), misses.to_string());

    // The fixture's numbers, worked by hand: a 240 x 400 portrait canvas
    // shows 390 / 240 = 1.625 CSS px a canvas px; the score label at
    // scale 1 has 7 x 1.625 = 11.38 CSS px capitals; the sound button's
    // 40 px is 65 CSS px.
    assert!((css_per_px(size) - 1.625).abs() < 1e-6);
    assert_eq!(column("smallest_cap_css"), "11.38");
    assert_eq!(column("smallest_target_css"), "65.00");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_summary_marks_a_value_over_its_threshold() {
    // 41 master colours on one field, over FIELD_MAX (40).
    let mut canvas = Canvas::new(41, 2);
    for (x, &c) in (0..41).zip(MASTER.iter()) {
        canvas.fill_rect(Rect::new(x, 0, 1, 2), c);
    }
    let mut evidence = Evidence::new(Shots::new(scratch("unused"), "demo"));
    let frame = Frame {
        field: Rect::new(0, 0, 41, 2),
        buttons: &[],
    };
    evidence.screen("landscape-busy", &canvas, &frame);
    // Four flashes in one second, over FLASH_LIMIT (3).
    let lums: Vec<f32> = (0..60)
        .map(|s| if (5..7).contains(&(s % 15)) { 1.0 } else { 0.0 })
        .collect();
    evidence.strip("bomb", &lums);
    let summary = evidence.summary();
    assert!(summary.contains("| **41 FAIL** |"), "{summary}");
    assert!(
        summary.contains(
            "- FAIL field colour budget: landscape-busy: 41 colours on the field, over 40"
        ),
        "{summary}"
    );
    assert!(
        summary.contains("- FAIL strip bomb: 4 flashes in its worst second, over 3"),
        "{summary}"
    );
    assert!(summary.contains("| **4 FAIL** | 3 |"), "{summary}");
    let _ = std::fs::remove_dir_all(&evidence.shots().dir);
}

#[test]
fn a_clean_screen_has_no_fails_and_lists_what_is_missing() {
    let layout = landscape();
    let (canvas, buttons) = draw(&layout, "ready", InputKind::Keys, 0);
    let dir = scratch("clean");
    let mut evidence = Evidence::new(Shots::new(dir.clone(), "demo"));
    let frame = Frame {
        field: layout.field,
        buttons: &buttons,
    };
    evidence.screen("landscape-ready", &canvas, &frame);
    assert_eq!(evidence.fails(), Vec::<String>::new());
    let summary = evidence.summary();
    assert!(summary.contains("## Fails\n\nNone.\n"), "{summary}");
    for part in ["no art sheets", "no flash strip", "no effects", "no music"] {
        assert!(summary.contains(part), "{part}: {summary}");
    }
    assert!(!summary.contains("no text record"), "{summary}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_touch_screen_that_says_press_fails() {
    let layout = landscape();
    let (canvas, buttons) = draw(&layout, "ready", InputKind::Keys, 0);
    let dir = scratch("press");
    let mut evidence = Evidence::new(Shots::new(dir.clone(), "demo"));
    evidence.input(InputKind::Touch);
    let frame = Frame {
        field: layout.field,
        buttons: &buttons,
    };
    evidence.screen("landscape-ready", &canvas, &frame);
    let fails = evidence.fails();
    assert!(
        fails.iter().any(|f| f.contains("on a touch screen")),
        "{fails:#?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_screen_without_a_text_record_says_so() {
    let dir = scratch("silent");
    let mut evidence = Evidence::new(Shots::new(dir.clone(), "demo"));
    let canvas = Canvas::new(8, 8);
    let frame = Frame {
        field: Rect::new(0, 0, 8, 8),
        buttons: &[],
    };
    evidence.screen("portrait-ready", &canvas, &frame);
    let row = evidence.csv();
    assert!(
        row.ends_with("portrait-ready,keys,8,8,1,1,0,0,1,,,,,0,,0\n"),
        "{row}"
    );
    let missing = evidence.missing();
    assert!(
        missing[0].starts_with("no text record on 1 of 1 screens"),
        "{missing:#?}"
    );
    assert!(missing[1].starts_with("no touch targets"), "{missing:#?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bad_art_effects_and_music_fail_in_the_summary() {
    let dir = scratch("bad");
    let mut evidence = Evidence::new(Shots::new(dir.clone(), "demo"));
    const FOUR: [&str; 1] = ["abcd"];
    evidence.sheet("bad", &[Art::plain("four", &[&FOUR], HULL)], &GROUNDS);
    let loud = vec![0.0, 0.9, -0.9, 0.0];
    evidence.effects(&[("loud", loud)], &[]);
    let mut tracks = fixture::tracks();
    tracks.retain(|t| t.name != "over");
    evidence.music(&tracks, &cues::CueNames::default(), MUSIC_BUDGET);
    evidence.check("sizes", vec!["ship: 1 px off".to_owned()]);
    let fails = evidence.fails();
    let has = |start: &str| fails.iter().any(|f| f.starts_with(start));
    assert!(has("sheet bad: "), "{fails:#?}");
    assert!(has("effect loud: too loud"), "{fails:#?}");
    assert!(has("music: no jingle \"over\""), "{fails:#?}");
    assert!(has("sizes: ship: 1 px off"), "{fails:#?}");
    let summary = evidence.summary();
    assert!(summary.contains("**0.900 FAIL**"), "{summary}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mixed_pixel_sizes_fail_and_flat_ramps_are_noted() {
    use crate::pixel::blast::{Burst, FIRE};
    use crate::pixel::palette::{FOREST, GREEN, LEAF};
    let layout = landscape();
    let (mut canvas, buttons) = draw(&layout, "ready", InputKind::Keys, 0);
    let burst = Burst {
        center: (60, 60),
        age: 1,
        steps: 20,
        scale: 2,
        speed: 1.0,
        seed: 1,
    };
    FIRE.draw(&mut canvas, burst, layout.field);
    let dir = scratch("grid");
    let mut evidence = Evidence::new(Shots::new(dir.clone(), "demo"));
    let frame = Frame {
        field: layout.field,
        buttons: &buttons,
    };
    evidence.screen("landscape-ready", &canvas, &frame);
    let fails = evidence.fails();
    assert_eq!(fails.len(), 1, "{fails:#?}");
    assert!(
        fails[0].starts_with("screen landscape-ready: 1 art draws with 4 fine px"),
        "{fails:#?}"
    );
    // The hue report: the fixture's ramps shift, a green one does not.
    const LEAF_ROWS: [&str; 1] = ["abc"];
    let mut cast = art();
    cast.push(Art::plain("leaf", &[&LEAF_ROWS], [FOREST, GREEN, LEAF]));
    evidence.sheet("cast", &cast, &GROUNDS);
    let notes = evidence.hue_notes();
    assert_eq!(notes.len(), 1, "{notes:#?}");
    let summary = evidence.summary();
    assert!(summary.contains("1 of 3 sub-palettes"), "{summary}");
    assert!(summary.contains("- NOTE flat ramp leaf "), "{summary}");
    assert_eq!(evidence.fails().len(), 1, "a note is not a fail");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn grey_pairs_fail_under_the_ratio_and_say_when_unmeasured() {
    use crate::pixel::palette::{BROWN, LAVENDER};
    let dir = scratch("grey");
    let mut evidence = Evidence::new(Shots::new(dir.clone(), "demo"));
    let summary = evidence.summary();
    assert!(
        summary.contains("- grey pairs: the game declares no"),
        "{summary}"
    );
    assert!(
        summary.contains("Not measured: the game declares no pairs."),
        "{summary}"
    );
    evidence.grey_pairs(&[
        ("bat", LAVENDER, "stone", BROWN),
        ("bat", LAVENDER, "sky", SPACE),
    ]);
    let fails = evidence.fails();
    assert_eq!(fails.len(), 1, "{fails:#?}");
    assert!(fails[0].starts_with("grey pairs: bat "), "{fails:#?}");
    let summary = evidence.summary();
    assert!(!summary.contains("- grey pairs: the game"), "{summary}");
    assert!(
        summary.contains("| bat | stone | **1.13 FAIL** |"),
        "{summary}"
    );
    assert!(summary.contains("| bat | sky |"), "{summary}");
    let _ = std::fs::remove_dir_all(&dir);
}
