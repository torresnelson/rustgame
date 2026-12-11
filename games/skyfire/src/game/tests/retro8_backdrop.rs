//! Tests of the backdrop and decks in the retro 8-bit look: the sky's
//! bands, stars, planets, nebula, the station tiles and their lights.
//!
//! Owner: F5, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (`backdrop_stays_in_its_set`, lights square, at most 2 x 2 and
//! steady or slow) go here; the registry rules every family shares are
//! in `retro8.rs`.

use super::retro8::family_draws;
use super::*;
use crate::game::draw::retro8::backdrop::{self as sky8, Gloom, SEAM_ROWS, band_rect, gloom};
use crate::game::draw::retro8::deck::{self as deck8, light_step};
use crate::palette::retro8::scene::{self as pal, BAND_TOPS, LIGHT_HOLD, SKIES, Tiles, tiles_lit};
use crate::sprites::retro8::scene::{self as art, Ink, planet_art, tile_art};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::{self as master, MASTER, contrast, luminance};
use sandbox_ui::pixel::ramp::DECK;
use skyfire_core::{BOSS_Y, Tile as Cell};
use std::collections::BTreeSet;

const THEMES: [Theme; 3] = [Theme::Outpost, Theme::Refinery, Theme::Fortress];

/// Every station cell kind but space (`Special` is the dish, the tank
/// or the core, by theme).
const CELLS: [Cell; 22] = [
    Cell::Top,
    Cell::Bottom,
    Cell::Left,
    Cell::Right,
    Cell::TopLeft,
    Cell::TopRight,
    Cell::BottomLeft,
    Cell::BottomRight,
    Cell::PanelTopLeft,
    Cell::PanelTopRight,
    Cell::PanelBottomLeft,
    Cell::PanelBottomRight,
    Cell::Window,
    Cell::Vent,
    Cell::Hatch,
    Cell::Grate,
    Cell::Special,
    Cell::Girder,
    Cell::Dock,
    Cell::Pipe,
    Cell::Mast,
    Cell::Beacon,
];

/// The backdrop's ceiling: the old DECK step 4's luminance.
fn ceiling() -> f32 {
    luminance(DECK[4])
}

/// The colours the enemy bullets own (B4), and the pellet's and its
/// neighbour's, which no backdrop light may wear.
const BULLET_HUES: [Rgb; 7] = [
    master::MAGENTA,
    master::ORCHID,
    master::LAVENDER,
    master::INDIGO,
    master::RED,
    master::SALMON,
    master::PURPLE,
];

/// The dark set a theme's backdrop may draw in (BLACK the hull's
/// shadow): its sky, nebulae, haze and far stars at every mood, its
/// planet and its decks, lit and dim.
fn dark_set(theme: Theme) -> BTreeSet<Rgb> {
    let mut set = BTreeSet::from([master::BLACK]);
    for sky in SKIES {
        set.extend(sky.bands);
        set.extend(sky.boss);
        set.extend([sky.core, sky.edge]);
        set.extend(sky.haze.map(|(c, _)| c));
    }
    set.extend(pal::planet(theme));
    for dim in [false, true] {
        let tiles = tiles_lit(theme, dim);
        set.extend(tiles.hull);
        set.extend(&tiles.glow[..2]);
        set.extend(&tiles.lamp[..2]);
    }
    set
}

/// The lights a theme's backdrop may show: the stars and its decks'
/// cycled lights.
fn light_set(theme: Theme) -> BTreeSet<Rgb> {
    let mut set: BTreeSet<Rgb> = crate::backdrop::LAYERS.iter().map(|l| l.color).collect();
    set.extend(SKIES.iter().map(|s| s.far));
    set.extend(tiles_lit(theme, false).cycle);
    set
}

/// The game over `stage`'s station (1 outpost, 2 refinery, 3 fortress),
/// out of its jump, under `mood`, at `travel`, with a boss `way` of
/// the way down (none: no boss).
fn scene(stage: u32, mood: usize, travel: f32, way: Option<f32>) -> Game {
    let mut game = over_hull(stage);
    game.field.enemies.clear();
    game.field.clock = 10_000;
    game.sky = SkyChange {
        from: mood,
        to: mood,
        at: 0,
    };
    game.steps = 1_000;
    game.travel = travel;
    if let Some(way) = way {
        game.field.start_boss();
        let boss = game.field.boss.as_mut().unwrap();
        let top = -boss.kind.size().1;
        boss.y = top + way * (BOSS_Y - top);
    }
    game
}

/// The backdrop alone (sky, stars, planet, nebula, decks), drawn by the
/// retro8 hooks on a field of the portrait layout.
fn backdrop(game: &Game) -> (Canvas, Rect) {
    let layout = portrait();
    let area = layout.field_rect();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    sky8::draw_sky(game, &mut canvas, area);
    sky8::draw(game, &mut canvas, area);
    deck8::draw_station(game, &mut canvas, &layout);
    (canvas, area)
}

/// The bounding boxes of the 4-connected groups of `area`'s pixels
/// that pass `bright`.
fn groups(canvas: &Canvas, area: Rect, bright: impl Fn(Rgb) -> bool) -> Vec<(i32, i32)> {
    let (w, h) = (area.w as usize, area.h as usize);
    let lit = |x: usize, y: usize| {
        canvas
            .get(area.x + x as i32, area.y + y as i32)
            .is_some_and(&bright)
    };
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if seen[y * w + x] || !lit(x, y) {
                continue;
            }
            let (mut x0, mut y0, mut x1, mut y1) = (x, y, x, y);
            let mut todo = vec![(x, y)];
            seen[y * w + x] = true;
            while let Some((px, py)) = todo.pop() {
                (x0, y0, x1, y1) = (x0.min(px), y0.min(py), x1.max(px), y1.max(py));
                let near = [
                    (px.wrapping_sub(1), py),
                    (px + 1, py),
                    (px, py.wrapping_sub(1)),
                    (px, py + 1),
                ];
                for (nx, ny) in near {
                    if nx < w && ny < h && !seen[ny * w + nx] && lit(nx, ny) {
                        seen[ny * w + nx] = true;
                        todo.push((nx, ny));
                    }
                }
            }
            out.push(((x1 - x0 + 1) as i32, (y1 - y0 + 1) as i32));
        }
    }
    out
}

/// The distinct colours on `area`.
fn colours(canvas: &Canvas, area: Rect) -> BTreeSet<Rgb> {
    (area.y..area.y + area.h)
        .flat_map(|y| (area.x..area.x + area.w).map(move |x| (x, y)))
        .filter_map(|(x, y)| canvas.get(x, y))
        .collect()
}

/// Every frame the backdrop tests walk: each station, each mood, the
/// planet and the nebula in and out of view, and a boss coming down
/// (half dark) and at its height (dark).
fn frames() -> Vec<(String, Theme, Game)> {
    let mut out = Vec::new();
    for (stage, theme) in [1, 2, 3].into_iter().zip(THEMES) {
        for mood in 0..SKIES.len() {
            for travel in [0.0, 3_000.0, 6_000.0, 9_000.0] {
                for way in [None, Some(0.5), Some(1.0)] {
                    let name = format!("{theme:?} mood {mood} travel {travel} boss {way:?}");
                    out.push((name, theme, scene(stage, mood, travel, way)));
                }
            }
        }
    }
    out
}

#[test]
fn scene_entries_draw_in_their_boxes() {
    family_draws(art::ALL);
}

#[test]
fn backdrop_stays_in_its_set() {
    // Every backdrop pixel of every frame is either in its theme's
    // named dark set, all at or under the ceiling, or a light: a star
    // or a deck light, square and at most 2 x 2.
    let ceiling = ceiling();
    for theme in THEMES {
        for c in dark_set(theme) {
            assert!(
                luminance(c) <= ceiling,
                "{theme:?}: {c:?} above the ceiling"
            );
        }
        for c in light_set(theme) {
            assert!(
                !BULLET_HUES.contains(&c),
                "{theme:?}: light {c:?} is a bullet's"
            );
        }
    }
    for (name, theme, game) in frames() {
        let (canvas, area) = backdrop(&game);
        let (dark, light) = (dark_set(theme), light_set(theme));
        for c in colours(&canvas, area) {
            assert!(
                dark.contains(&c) || light.contains(&c),
                "{name}: {c:?} is in no set"
            );
        }
        for (w, h) in groups(&canvas, area, |c| luminance(c) > ceiling) {
            // Square deck lights of 2 x 2 and single stars; two stars
            // may touch, but nothing bright grows past 2 x 2.
            assert!(w <= 2 && h <= 2, "{name}: a {w} x {h} light");
        }
    }
}

#[test]
fn the_backdrop_leaves_room_for_the_cast() {
    // Decision 6 and the plan's `field_colour_budget`: at most 32
    // colours on the busiest field. The backdrop keeps to 14 of them
    // (BLACK and WHITE, shared with the cast, included), the most in any
    // frame: fury, its planet and nebula, a boss darkening the field.
    let mut most = (0, String::new());
    for (name, _, game) in frames() {
        let (canvas, area) = backdrop(&game);
        let n = colours(&canvas, area).len();
        if n > most.0 {
            most = (n, name);
        }
    }
    assert!(most.0 <= 14, "{} colours: {}", most.0, most.1);
    // A changing sky adds the next mood's bands for a third of the fade.
    let mut change = scene(2, 2, 6_000.0, None);
    change.sky = SkyChange {
        from: 2,
        to: 3,
        at: change.steps - crate::backdrop::SKY_FADE / 2,
    };
    let (canvas, area) = backdrop(&change);
    let n = colours(&canvas, area).len();
    assert!(n <= 15, "a changing sky: {n} colours");
}

#[test]
fn every_mood_bands_its_sky() {
    // Decision 4: at most four flat bands, the top one thin and the
    // bottom one wide; each seam dithered in two colours only; the
    // boss's bands never lighter than the mood's.
    assert_eq!(BAND_TOPS[0], 0);
    assert!(BAND_TOPS.windows(2).all(|w| w[0] < w[1]));
    let area = Rect::new(0, 0, 240, 320);
    let heights: Vec<i32> = (0..4).map(|i| band_rect(area, i).h).collect();
    assert!(heights.windows(2).all(|w| w[0] <= w[1]), "{heights:?}");
    assert_eq!(heights.iter().sum::<i32>(), 320);
    for (mood, sky) in SKIES.into_iter().enumerate() {
        for (band, boss) in sky.bands.into_iter().zip(sky.boss) {
            assert!(luminance(boss) <= luminance(band), "mood {mood}");
        }
        let game = scene(1, mood, 9_000.0, None);
        let mut canvas = Canvas::new(240, 320);
        sky8::draw_sky(&game, &mut canvas, area);
        for i in 1..4 {
            let seam = band_rect(area, i).y;
            let (above, below) = (sky.bands[i - 1], sky.bands[i]);
            // Flat just above the seam's dither, flat below the seam.
            assert_eq!(canvas.get(7, seam - SEAM_ROWS - 1), Some(above));
            assert_eq!(canvas.get(7, seam), Some(below));
            let rows = Rect::new(0, seam - SEAM_ROWS, 240, SEAM_ROWS);
            let seen = colours(&canvas, rows);
            let want: BTreeSet<Rgb> = [above, below].into();
            assert_eq!(seen, want, "mood {mood} seam {i}");
            if above != below {
                // Denser toward the seam: each pair of rows has more of
                // the band below than the pair above it.
                let count = |y: i32| {
                    (0..240)
                        .filter(|&x| canvas.get(x, y) == Some(below))
                        .count()
                };
                let pairs: Vec<usize> = (0..SEAM_ROWS / 2)
                    .map(|k| count(seam - SEAM_ROWS + 2 * k) + count(seam - SEAM_ROWS + 2 * k + 1))
                    .collect();
                assert!(
                    pairs.windows(2).all(|w| w[0] < w[1]),
                    "mood {mood} seam {i}: {pairs:?}"
                );
            }
        }
    }
}

#[test]
fn the_field_darkens_under_a_boss() {
    // The plan's option A: the sky takes its darker bands and the decks
    // their dimmer palettes once the boss is near its height; half way
    // down, a half dither of both.
    assert_eq!(gloom(&scene(1, 0, 0.0, None)), Gloom::Clear);
    assert_eq!(gloom(&scene(1, 0, 0.0, Some(0.1))), Gloom::Clear);
    assert_eq!(gloom(&scene(1, 0, 0.0, Some(0.5))), Gloom::Half);
    assert_eq!(gloom(&scene(1, 0, 0.0, Some(1.0))), Gloom::Full);
    for theme in THEMES {
        let (lit, dim) = (tiles_lit(theme, false), tiles_lit(theme, true));
        for (a, b) in lit.hull.into_iter().zip(dim.hull) {
            assert!(luminance(b) < luminance(a), "{theme:?}");
        }
        assert_eq!(lit.cycle, dim.cycle, "{theme:?}: the lights stay lit");
    }
    let mean = |game: &Game| {
        let (canvas, area) = backdrop(game);
        let total: f32 = (area.y..area.y + area.h)
            .flat_map(|y| (area.x..area.x + area.w).map(move |x| (x, y)))
            .filter_map(|(x, y)| canvas.get(x, y))
            .map(luminance)
            .sum();
        total / (area.w * area.h) as f32
    };
    for stage in 1..=3 {
        for mood in 0..SKIES.len() {
            let clear = mean(&scene(stage, mood, 6_000.0, None));
            let half = mean(&scene(stage, mood, 6_000.0, Some(0.5)));
            let full = mean(&scene(stage, mood, 6_000.0, Some(1.0)));
            assert!(full < half && half < clear, "stage {stage} mood {mood}");
        }
    }
}

#[test]
fn deck_lights_are_square_points() {
    // Rule B7: a station's lights are square, at most 2 x 2, never a
    // bullet's colour; only the glow and lamp tiles have them, and the
    // hull tiles stay in the deck's dark steps.
    for cell in CELLS {
        for theme in THEMES {
            let Some((art, ink)) = tile_art(cell, theme) else {
                continue;
            };
            let mut canvas = Canvas::new(8, 8);
            sandbox_ui::pixel::Sprite::new(art).draw(
                &mut canvas,
                (0, 0),
                &[(1, 1, 1), (2, 2, 2), (250, 250, 250)],
                Rect::new(0, 0, 8, 8),
            );
            let whole = Rect::new(0, 0, 8, 8);
            let lights = groups(&canvas, whole, |c| c == (250, 250, 250));
            if ink == Ink::Hull {
                continue;
            }
            assert!(!lights.is_empty(), "{cell:?} {theme:?} has no light");
            for (w, h) in lights {
                assert!(w == h && w <= 2, "{cell:?}: a {w} x {h} light");
            }
        }
    }
}

#[test]
fn lights_change_slowly() {
    // Steady or slow: a cycled light holds each colour `LIGHT_HOLD`
    // steps, at most 3 changes a second (the flash rule's rate), and
    // neighbours are out of step.
    const { assert!(LIGHT_HOLD >= 20) };
    for (column, row) in [(0, 0), (3, 7), (29, 211)] {
        let changes = (1..180)
            .filter(|&s| light_step(s, column, row) != light_step(s - 1, column, row))
            .count();
        assert!(changes <= 9, "{changes} changes in 3 s");
    }
    assert_ne!(light_step(0, 0, 0), light_step(0, 1, 0));
    // A window is steady: its palette is the same at every step.
    for theme in THEMES {
        let tiles: Tiles = tiles_lit(theme, false);
        let window = art::tile_palette(theme, Ink::Window, false, 0);
        for step in 0..3 {
            assert_eq!(art::tile_palette(theme, Ink::Window, false, step), window);
            let glow = art::tile_palette(theme, Ink::Glow, false, step);
            assert_eq!(glow[2], tiles.cycle[step]);
        }
    }
}

#[test]
fn no_backdrop_palette_wears_a_bullet_hue() {
    // Rule B4: MAGENTA, ORCHID, LAVENDER and INDIGO are the enemy
    // bullets' alone (the pellet's old RED and SALMON, and PURPLE beside
    // them, are kept off the backdrop too): no sky band, nebula, haze,
    // star, planet, deck tile or light of any station, lit or dim,
    // wears one.
    let mut all: Vec<(String, Rgb)> = Vec::new();
    for (mood, sky) in SKIES.into_iter().enumerate() {
        let colors = sky.bands.into_iter().chain(sky.boss);
        let colors = colors.chain([sky.core, sky.edge, sky.far]);
        all.extend(colors.map(|c| (format!("sky {mood}"), c)));
        all.extend(sky.haze.map(|(c, _)| (format!("haze {mood}"), c)));
    }
    let stars = crate::backdrop::LAYERS.iter();
    all.extend(stars.map(|l| ("stars".to_owned(), l.color)));
    for theme in THEMES {
        all.extend(pal::planet(theme).map(|c| (format!("planet {theme:?}"), c)));
        for dim in [false, true] {
            let tiles = tiles_lit(theme, dim);
            let colors = tiles.hull.into_iter().chain(tiles.glow).chain(tiles.lamp);
            let colors = colors.chain(tiles.cycle);
            all.extend(colors.map(|c| (format!("tiles {theme:?} dim {dim}"), c)));
        }
    }
    for e in art::ALL {
        for frame in e.frames {
            for layer in frame.iter() {
                all.extend(layer.palette.map(|c| (e.name.to_owned(), c)));
            }
        }
    }
    for (name, color) in all {
        assert!(
            !BULLET_HUES.contains(&color),
            "{name}: {color:?} is a bullet's hue"
        );
    }
}

#[test]
fn backdrop_tones_leave_the_cast_its_contrast() {
    // F2's `threats_stand_out_on_every_deck_tone`: the dart's RED body
    // needs 3:1 on whatever it flies over, and the BLACK keyline cannot
    // carry a tone under the ceiling. So every dark tone of the backdrop
    // (sky, nebula, haze, planets, decks, lit and dim) stays dark enough
    // for RED: nothing in the dead band.
    for theme in THEMES {
        for c in dark_set(theme) {
            let ratio = contrast(master::RED, c);
            assert!(ratio >= 3.0, "{theme:?}: {c:?} leaves RED {ratio:.2}:1");
        }
    }
}

#[test]
fn planets_are_one_round_disc() {
    // Every planet is the same 40 x 40 disc (radius `PLANET_R`), its
    // outline's steps never shorter then longer then shorter again
    // (no jaggies), lit on its top left and shaded on its bottom right.
    let mask = |rows: &[&str; 40]| -> Vec<Vec<bool>> {
        rows.iter()
            .map(|r| r.bytes().map(|b| b != b'.').collect())
            .collect()
    };
    let ice = mask(planet_art(Theme::Outpost));
    for theme in THEMES {
        let art = planet_art(theme);
        assert_eq!(art.len() as i32, 2 * crate::backdrop::PLANET_R);
        assert!(art.iter().all(|r| r.len() == 40));
        assert_eq!(mask(art), ice, "{theme:?}");
        assert_eq!(&art[8][3..5], "cc", "{theme:?}: lit top left");
        assert_eq!(&art[31][34..36], "aa", "{theme:?}: shaded bottom right");
    }
    let half: Vec<usize> = ice[..20]
        .iter()
        .map(|r| r.iter().filter(|&&b| b).count() / 2)
        .collect();
    let steps: Vec<usize> = half.windows(2).map(|w| w[1] - w[0]).collect();
    // Steps of the top quarter only shrink, then the side's rows hold
    // longer and longer.
    let falling: Vec<usize> = steps.iter().copied().filter(|&s| s > 0).collect();
    assert!(falling.windows(2).all(|w| w[0] >= w[1]), "{steps:?}");
    let holds: Vec<usize> = half
        .chunk_by(|a, b| a == b)
        .map(|c| c.len())
        .skip_while(|&n| n == 1)
        .collect();
    assert!(holds.windows(2).all(|w| w[0] <= w[1]), "{holds:?}");
}

#[test]
fn every_scene_colour_is_master() {
    for theme in THEMES {
        for c in dark_set(theme).into_iter().chain(light_set(theme)) {
            assert!(MASTER.contains(&c), "{theme:?}: {c:?}");
        }
    }
}

/// The backdrop sheet: every mood's band set (its own, then under a
/// boss) at 1x, each theme's tiles in its hull, glow and lamp palettes
/// (lit and dim) at 4x, and the planets at 2x; written only when
/// `RUSTGAME_SHOTS` names a folder, with greyscale and deuteranopia
/// copies (`skyfire-retro8-sheet-backdrop[-grey|-deutan]`).
fn backdrop_sheet() -> Canvas {
    let (w, h) = (8 + 22 * 36, 4 + 320 + 8 + 6 * 38 + 96);
    let mut canvas = Canvas::new(w, h);
    canvas.fill(master::DIM);
    let whole = Rect::new(0, 0, w, h);
    // The skies, a strip 60 wide each, own then boss.
    for mood in 0..SKIES.len() {
        for k in 0..2 {
            let area = Rect::new(4 + (2 * mood + k) as i32 * 64, 4, 60, 320);
            let way = (k == 1).then_some(1.0);
            let game = scene(1, mood, 9_000.0, way);
            sky8::draw_sky(&game, &mut canvas, area);
        }
    }
    // The tiles, 4x, per theme and palette.
    let mut y = 4 + 320 + 8;
    for theme in THEMES {
        for dim in [false, true] {
            let mut x = 4;
            for cell in CELLS {
                let Some((art, ink)) = tile_art(cell, theme) else {
                    continue;
                };
                let colors = art::tile_palette(theme, ink, dim, 0);
                let big: Vec<String> = art
                    .iter()
                    .flat_map(|r| {
                        let wide: String = r.chars().flat_map(|c| [c; 4]).collect();
                        [wide.clone(), wide.clone(), wide.clone(), wide]
                    })
                    .collect();
                let rows: Vec<&str> = big.iter().map(String::as_str).collect();
                canvas.fill_rect(Rect::new(x - 1, y - 1, 34, 34), SKIES[0].bands[2]);
                sandbox_ui::pixel::Sprite::new(&rows).draw(&mut canvas, (x, y), &colors, whole);
                x += 36;
            }
            y += 38;
        }
    }
    // The planets, 2x, on the calm and the fury sky.
    for (i, theme) in THEMES.into_iter().enumerate() {
        let art = planet_art(theme);
        let big: Vec<String> = art
            .iter()
            .flat_map(|r| {
                let wide: String = r.chars().flat_map(|c| [c; 2]).collect();
                [wide.clone(), wide]
            })
            .collect();
        let rows: Vec<&str> = big.iter().map(String::as_str).collect();
        for (k, ground) in [SKIES[0].bands[2], SKIES[3].bands[1]]
            .into_iter()
            .enumerate()
        {
            let at = (4 + (2 * i + k) as i32 * 88, y + 4);
            canvas.fill_rect(Rect::new(at.0 - 2, at.1 - 2, 84, 84), ground);
            sandbox_ui::pixel::Sprite::new(&rows).draw(&mut canvas, at, &pal::planet(theme), whole);
        }
    }
    canvas
}

#[test]
fn retro8_backdrop_sheet() {
    let canvas = backdrop_sheet();
    let (w, h) = canvas.size();
    let lit = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.get(x, y) != Some(master::DIM))
        .count();
    assert!(lit > 0);
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    shots.save("retro8-sheet-backdrop", &canvas);
    let map = |f: fn(Rgb) -> Rgb| {
        let mut out = Canvas::new(w, h);
        for y in 0..h {
            for x in 0..w {
                if let Some(c) = canvas.get(x, y) {
                    out.fill_rect(Rect::new(x, y, 1, 1), f(c));
                }
            }
        }
        out
    };
    shots.save("retro8-sheet-backdrop-grey", &map(grey));
    shots.save("retro8-sheet-backdrop-deutan", &map(deutan));
}

/// Greyscale by luminance (as the shared sheets).
fn grey((r, g, b): Rgb) -> Rgb {
    let l = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32).round() as u8;
    (l, l, l)
}

/// Deuteranopia (Machado, Oliveira and Fernandes 2009), a preview.
fn deutan((r, g, b): Rgb) -> Rgb {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let c = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    (
        c(0.367_322 * r + 0.860_646 * g - 0.227_968 * b),
        c(0.280_085 * r + 0.672_501 * g + 0.047_413 * b),
        c(-0.011_820 * r + 0.042_940 * g + 0.968_881 * b),
    )
}

/// A frame strip of the decks' lights and the lower deck: 8 frames
/// `LIGHT_HOLD / 2` steps apart over the refinery, written under
/// `RUSTGAME_SHOTS` (`skyfire-retro8-strip-deck`).
#[test]
fn retro8_deck_strip() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    for (stage, name) in [(1, "outpost"), (2, "refinery"), (3, "fortress")] {
        let mut game = scene(stage, 1, 6_000.0, None);
        let frames = 8;
        let (fw, fh) = (240, 320);
        let mut strip = Canvas::new(fw * frames, fh);
        for f in 0..frames {
            let (canvas, area) = backdrop(&game);
            for y in 0..fh {
                for x in 0..fw {
                    if let Some(c) = canvas.get(area.x + x, area.y + y) {
                        strip.fill_rect(Rect::new(f * fw + x, y, 1, 1), c);
                    }
                }
            }
            game.steps += LIGHT_HOLD / 2;
            game.field.scroll += 3.0;
            game.travel += 6.0;
        }
        shots.save(&format!("retro8-strip-deck-{name}"), &strip);
    }
}
