Turn the landing page into a game picker

- Give each `xtask` `Game` a `blurb`, a `genre` (`Genre`: Arcade, Puzzle,
  Board, Toy), `players` (`Play`: 1P, VS CPU, 2P), `touch` and a 16x12
  `picture` in `PALETTE` letters, and reorder `GAMES` into page order
  (by genre, strongest first)
- Render pictures as inline SVG pixel art (`picture_svg`, one path per
  colour of horizontal runs) instead of screenshots: the draw code needs
  bevy and there is no image encoder, so real thumbnails would mean a
  heavy xtask
- Build a card per game (picture, name, blurb, tags) and a section per
  genre; filter chips are jump links without JS and filters with it
- Rewrite `web/landing.html`: header, chips, tag legend, a grid of 2
  columns on phones, 3 from 600 px and 4 from 900 px, the white border
  with the blue inner outline, a gold focus ring, and no hover motion
  under `prefers-reduced-motion`
- Replace the landing tests: card data, pictures, genre order, SVG runs,
  tags, one card and link per game, chips and sections, empty genres,
  escaping, and no commercial game names in blurbs
- Document the new fields in the README and the `rustgame-new-game` skill

## Stats

- 1 commit
- xtask: 22 tests (9 new or rewritten)
- checks.sh: all 6 steps passed (fmt, clippy, test, docs, clippy-wasm32, build-wasm32), 734 tests passed, 0 failed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
