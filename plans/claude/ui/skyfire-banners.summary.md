Skyfire's banners on time: ranked, expiring, read

- Every banner has a rank (alert, place, prompt, news, record) and an
  expiry (`game/banners.rs`, table 3.1 in `Game::plan`): the most
  urgent waiting shows next, a message whose moment has passed is
  dropped, a read banner gives way to a higher rank, and `WARNING` and
  `SHIP DOWN` cut in once a banner has opened, an unread one coming
  back in full after them (decision 1 A). 30 seeds of the critic's
  pilot: messages shown after their moment 145 of 1807 -> 0; `SECTOR
  2` 4.34 s median, 7.65 max -> 0, 0.42; `WARNING` max 10.08 -> 0.13
  s; `SHIP DOWN` max 4.63 -> 0; `PICK NEXT SECTOR` now always on the
  route (slow pilot max 1.42 s)
- In a fight a banner's clock waits while an enemy covers its words,
  up to 1 s: fight banners with under 1 s of clear words 29 -> 5,
  fight time with a banner up 14.4 -> 13.1 %
- Medals won at a clear are rows of the sector's tally, gold name and
  white MEDAL, at most four (decision 2 A): 157 of 197 medals shown
  at the clear, medal waits median 2.0 -> 0 s; other records share
  one plate; a two-line plate waits while the tally shows
- Every plate is framed (black keyline, 2 px rims): keyline or rim at
  least 3:1 on every deck tone; the item plate is framed in the pods'
  gold, no longer the fortress deck's lavender
- `qa_banner_timing` (ignored, release) re-measures it all and fails
  on a late message; README and the spec's section 10 describe it

## Deferred

- The spec's human checks (section 9), `game-designer`'s sign-off of
  table 3.1, `game-tester`'s slow-pilot and stray-tap pass and
  `game-critic`'s re-run

## Stats

- 6 commits (one an item) and this docs commit, on the spec's merge
- checks.sh: all 6 steps passed, 2336 tests passed, 0 failed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
