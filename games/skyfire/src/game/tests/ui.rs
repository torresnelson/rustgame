//! The UI audit's screens (`plans/claude/ui/skyfire-ui-audit.md`): fight
//! banners under the play and queued, the pods' letters and colours,
//! the shots' keylines over decks, hollow empty cells, the upright
//! newcomer's hint and mode chip, the upright score, and the craft
//! fixes.

use super::*;

// Banners (decision 1 A).

#[test]
fn a_live_banner_is_never_cut() {
    let mut game = playing();
    game.banner = None;
    game.next_banners.clear();
    game.show("EXTRA SHIP".to_string());
    game.step(NOTHING);
    // An item taken while EXTRA SHIP is up waits its turn.
    game.show("DILATOR".to_string());
    let shown = |g: &Game| g.banner.as_ref().map(|b| b.0.clone());
    assert_eq!(shown(&game).as_deref(), Some("EXTRA SHIP"));
    assert_eq!(game.next_banners, ["DILATOR"]);
    let until = game.banner.as_ref().unwrap().1;
    while game.steps < until {
        game.step(NOTHING);
        if game.steps < until {
            assert_eq!(shown(&game).as_deref(), Some("EXTRA SHIP"));
        }
    }
    game.step(NOTHING);
    assert_eq!(shown(&game).as_deref(), Some("DILATOR"));
}

/// A game in a fight with `banner` half way through its time.
fn bannered(banner: &str) -> Game {
    let mut game = playing();
    game.field.leg = Leg::Waves;
    game.next_banners.clear();
    game.banner = Some((banner.to_string(), game.steps + BANNER_STEPS / 2));
    game
}

#[test]
fn a_banner_never_covers_a_bullet() {
    for layout in [portrait(), landscape()] {
        for text in ["SECTOR 2", "WARNING", "DILATOR", "MEDAL: FAST BOSS"] {
            let mut game = bannered(text);
            // Pellets in the band's middle (field y 96 to 140).
            for x in [60.0, 120.0, 180.0] {
                game.field.bullets.push(Bullet {
                    x,
                    y: 118.0,
                    vx: 0.0,
                    vy: 0.0,
                    ttl: None,
                    revenge: false,
                });
            }
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let log = draw::log::record(|| game.draw(&mut canvas, &layout));
            assert_eq!(log.bands.len(), 1, "{text} shows");
            let banner = game.banner.take();
            let mut without = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut without, &layout);
            game.banner = banner;
            let mut seen = 0;
            for bullet in &game.field.bullets {
                let (cx, cy) = layout.to_canvas((bullet.x, bullet.y));
                for y in cy - 3..cy + 3 {
                    for x in cx - 3..cx + 3 {
                        let p = without.get(x, y).unwrap();
                        if p == palette::KEYLINE || palette::PELLET.contains(&p) {
                            seen += 1;
                            assert_eq!(canvas.get(x, y), Some(p), "{text} ({x}, {y})");
                        }
                    }
                }
            }
            assert!(seen > 60, "{seen}");
        }
    }
}
