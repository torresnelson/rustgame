use super::*;
use crate::sprites;
use pixelfont::Rect;
use sandbox_ui::Canvas;
use sandbox_ui::pixel::Sprite;

const THEMES: [Theme; 3] = [Theme::Outpost, Theme::Refinery, Theme::Fortress];

/// Graphics against what they sit on (WCAG 1.4.11).
const GRAPHICS: f32 = 3.0;

/// Everything that can kill the ship or that it wants to pick up, and
/// the ship itself, by name.
const THREATS: [(&str, Palette); 15] = [
    ("dart", DART),
    ("sweeper", SWEEPER),
    ("gunship", GUNSHIP),
    ("turret", TURRET),
    ("layer", LAYER),
    ("hunter", HUNTER),
    ("mine", MINE),
    ("marked", MARKED),
    ("pellet", PELLET),
    ("spread", ITEM_SPREAD),
    ("shield", ITEM_SHIELD),
    ("bomb", ITEM_BOMB),
    ("scrap", SCRAP),
    ("ship", SHIP),
    ("elite", ELITE),
];

/// Every tone a station draws: its hull's and its glow's.
fn tones(theme: Theme) -> impl Iterator<Item = Rgb> {
    let tiles = tiles(theme);
    tiles.hull.into_iter().chain(tiles.glow)
}

#[test]
fn threats_stand_out_on_every_hull() {
    let mut misses = Vec::new();
    for theme in THEMES {
        for tone in tones(theme) {
            for (name, colors) in THREATS {
                let body = colors[1];
                // The body or its keyline stands off the plate.
                let edge = contrast(body, tone).max(contrast(KEYLINE, tone));
                if edge < GRAPHICS {
                    misses.push(format!("{name} on {theme:?} {tone:?}: {edge:.2}"));
                }
            }
        }
    }
    for (name, colors) in THREATS {
        // And the body stands off its own keyline.
        let inside = contrast(colors[1], KEYLINE);
        if inside < GRAPHICS {
            misses.push(format!("{name} inside its keyline: {inside:.2}"));
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn pellet_cores_read_on_every_plate() {
    for theme in THEMES {
        let plate = tiles(theme).hull[1];
        let core = contrast(PELLET[2], plate);
        assert!(core >= 4.5, "{theme:?}: {core:.2}");
    }
}

#[test]
fn stations_still_read_on_the_sky() {
    for theme in THEMES {
        // The fortress is the dark station by design: its glow carries it.
        let tone = match theme {
            Theme::Fortress => tiles(theme).glow[1],
            _ => tiles(theme).hull[1],
        };
        for sky in [SPACE].into_iter().chain(SKIES.map(|s| s.core)) {
            let read = contrast(tone, sky);
            assert!(read >= 2.5, "{theme:?} {tone:?} on {sky:?}: {read:.2}");
        }
    }
}

#[test]
fn a_dart_over_a_hull_has_its_outline() {
    // A dart keyed over each plate of each station: every pixel next to
    // its art (up, down, left, right) is the keyline, everything else
    // round it is the plate, and the line stands off the plate.
    let art = Sprite::new(&sprites::DART[0]);
    let (w, h) = art.size();
    let at = (4, 4);
    let area = Rect::new(0, 0, w + 8, h + 8);
    let opaque = |x: i32, y: i32| {
        let (c, r) = (x - at.0, y - at.1);
        (0..w).contains(&c)
            && (0..h).contains(&r)
            && art.rows[r as usize].as_bytes()[c as usize] != b'.'
    };
    for theme in THEMES {
        for plate in tiles(theme).hull {
            let mut canvas = Canvas::new(area.w, area.h);
            canvas.fill_rect(area, plate);
            art.draw_keyed(&mut canvas, at, &DART, KEYLINE, area);
            let mut keyed = 0;
            for y in 0..area.h {
                for x in 0..area.w {
                    if opaque(x, y) {
                        continue;
                    }
                    let near = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                        .iter()
                        .any(|&(dx, dy)| opaque(x + dx, y + dy));
                    let want = if near { KEYLINE } else { plate };
                    assert_eq!(
                        canvas.get(x, y),
                        Some(want),
                        "{theme:?} {plate:?} ({x}, {y})"
                    );
                    keyed += usize::from(near);
                }
            }
            assert!(
                keyed >= (w + h) as usize,
                "{theme:?}: {keyed} keyline pixels"
            );
            let edge = contrast(KEYLINE, plate).max(contrast(DART[1], plate));
            assert!(edge >= GRAPHICS, "{theme:?} {plate:?}: {edge:.2}");
        }
    }
}
