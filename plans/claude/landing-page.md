# Landing page game picker

## Request

Make the site's main page (https://torresnelson.github.io/rustgame/) a
friendlier game selection. Today `web/landing.html` shows 18 text-only
uppercase boxes in one column, in the order the games were added, with no
hint of what each game is or who it suits.

Wanted: a responsive grid of cards (2 columns on a 360 px phone, more on
wider screens), each with a picture, the name, a one-line description and
tags (genre; 1P, 2P on one device, vs computer; touch-friendly); genre
filter chips that degrade to "show all" without JS; a short header; good
accessibility; the same 8-bit look; no new dependencies; a static site.

## Pictures: icons, not screenshots

A real thumbnail would mean rendering each game's first frame at build
time. The draw code lives in `games/<name>/src/game.rs` and draws on
`sandbox_ui::Canvas`, and `sandbox-ui` depends on bevy, so xtask would have
to depend on bevy and all 18 game crates (minutes of extra build for every
`cargo xtask`), plus a PNG encoder, which the repo does not have (no game
test writes images). That is the "lot of machinery" case, so each game
gets a tiny pixel-art picture instead:

- `picture: [&str; 12]` in the game's `GAMES` entry, 16 letters per row;
  each letter is a colour of `PALETTE` (the games' NES-like colours from
  `sandbox_ui::widgets`, plus sky, orange, purple, sand and brown), `.` is
  the background (`BACKGROUND`, `#08081a`).
- `picture_svg` turns it into inline SVG: one `<path>` per colour made of
  the horizontal runs (`M x y h w v1 h-w z`), `shape-rendering="crispEdges"`,
  `role="img"` and an `aria-label`. About 1 KB per card; no files to fetch.

## Data, one place

`xtask/src/main.rs` `Game` gains `blurb`, `genre: Genre`
(`Arcade`, `Puzzle`, `Board`, `Toy`), `players: &[Play]`
(`Solo` = 1P, `Computer` = VS CPU, `Duo` = 2P) and `touch: bool`
(plays with plain taps, holds and swipes; false for the games that need
on-screen pads: Rocks, Swarm, Lander). `GAMES` is reordered into page
order: grouped by genre, strongest first.

| Genre  | Games (page order)                                                  |
|--------|---------------------------------------------------------------------|
| Arcade | Pinball, Rocks, Runner, Flap, Swarm, Hopper, Bricks, Lander, Snake, Pong |
| Puzzle | Tetris, Merge, Crates, Minesweeper, Lights                          |
| Board  | Four in a Row                                                       |
| Toy    | Sand Simulator, Game of Life                                        |

## Page

- Header: `rustgame` and one line (small 8-bit games for browser and
  desktop, touch or keyboard).
- Filter chips (`All` + each genre with games) are links to `#<genre>`
  sections; without JS they jump there and every game shows. A few lines of
  JS turn them into filters (hide other sections, `aria-current` on the
  chosen chip, the hash kept so a filtered link can be shared).
- A legend line explains the tags.
- One `<section>` per genre with an `h2` and a grid of cards:
  `repeat(2, minmax(0, 1fr))`, 3 columns from 600 px, 4 from 900 px, max
  width 1080 px, 16 px side padding.
- Card: the whole card is one link (big tap target) with the white border
  and blue inner outline; picture, name, blurb, tags (genre tag in gold).
  Hover lifts the card 2 px unless `prefers-reduced-motion`; focus shows a
  gold ring outside the card.
- Contrast: white `#fcfcfc` and `#bcbcbc` text on black or the hover
  `#28285a`; gold `#f8b800` on black.

## Tests (xtask)

- every game has a blurb (ASCII, 20 to 64 chars, full stop), players;
- blurbs name no common commercial game;
- every picture is 16x12 in palette letters with something drawn;
- `GAMES` is sorted by genre;
- `picture_svg` emits the expected runs and no empty colours;
- tags per game;
- the page has one card, one link and one picture per game, a chip and a
  section per genre in order, header, viewport, focus and reduced motion;
  empty genres are left out; titles and blurbs are escaped.

## Docs

README "Browser build" paragraph on the picker and its fields; the
`rustgame-new-game` skill lists the new `Game` fields; xtask module doc.
