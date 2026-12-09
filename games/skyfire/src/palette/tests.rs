use super::*;
use crate::sprites;
use pixelfont::Rect;
use sandbox_ui::Canvas;

const THEMES: [Theme; 3] = [Theme::Outpost, Theme::Refinery, Theme::Fortress];

/// Graphics against what they sit on (WCAG 1.4.11).
const GRAPHICS: f32 = 3.0;

/// Everything that can kill the ship or that it wants to pick up, and
/// the ship itself, by name.
/// (The hi-bit cast, the pods and scrap among it, has its own test:
/// `game::tests::hibit_cast`.)
const THREATS: [(&str, Palette); 2] = [("pellet", PELLET), ("ship", SHIP)];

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
        // The fortress is the dark station by design: its lavender rims
        // carry it (its lights are square points now, rule B7).
        let tone = match theme {
            Theme::Fortress => tiles(theme).hull[2],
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
    // A hi-bit dart keyed over each plate of each station: every fine
    // pixel next to its art (up, down, left, right) is the keyline,
    // everything else round it is the plate, and the line stands off
    // the plate.
    use sandbox_ui::pixel::fine::{Art, RampSprite};
    use sandbox_ui::pixel::{Look, ramp};
    let art = RampSprite::new(&sprites::hibit_cast::DART[0]);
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
            let inks = cast_ramps::DART;
            art.draw_keyed(&mut canvas, at, &inks, Look::PLAIN, KEYLINE, area);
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
            let edge = contrast(KEYLINE, plate).max(contrast(ramp::CRIMSON[4], plate));
            assert!(edge >= GRAPHICS, "{theme:?} {plate:?}: {edge:.2}");
        }
    }
}

#[test]
fn every_plate_stands_off_every_deck() {
    // Round ten (section 5.2): a banner's plate is framed by a black
    // keyline outside a 2 px rim of its light colour; on every hull and
    // glow tone (and the hi-bit deck's and sky's) one of the two stands
    // off the deck at 3:1. Its words stand off its body: GOLD titles,
    // WHITE ones on the warning, WHITE second lines.
    use sandbox_ui::pixel::ramp;
    let mut decks: Vec<Rgb> = THEMES
        .iter()
        .flat_map(|&t| tiles(t).hull.into_iter().chain(tiles(t).glow))
        .collect();
    decks.extend(&ramp::DECK[..=4]);
    decks.extend(&ramp::SKY[..=3]);
    let plates = [
        ("plain", cast_ramps::PLATE_PLAIN, GOLD),
        ("item", cast_ramps::PLATE_ITEM, GOLD),
        ("warning", cast_ramps::PLATE_WARNING, WHITE),
    ];
    for (name, plate, title) in plates {
        for &deck in &decks {
            let best = contrast(BLACK, deck).max(contrast(plate.rim, deck));
            assert!(best >= GRAPHICS, "{name} on {deck:?}: {best:.2}");
        }
        for body in plate.body {
            for words in [title, WHITE] {
                let read = contrast(words, body);
                assert!(read >= 4.5, "{name}: {words:?} on {body:?}: {read:.2}");
            }
        }
        // Never the enemy bullets' hues (rule B4).
        let reserved = |c: &Rgb| ramp::ROSE[4..].contains(c) || ramp::VIOLET[4..].contains(c);
        assert!(
            !plate
                .body
                .iter()
                .chain([&plate.rim, &plate.mid])
                .any(reserved)
        );
    }
}
