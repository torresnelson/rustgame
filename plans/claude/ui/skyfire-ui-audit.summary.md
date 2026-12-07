Skyfire's UI audit: banners under the play, pods by letter

- Banners never hide a bullet and are never cut: the plate and its
  words lie on the field under every enemy, bullet, the ship and its
  callouts, and a banner waits for the one up to end (decision 1 A).
  40 seeds of the QA hunter: 606 433 bullet pixels covered over
  158.5 s -> 0, 159 banners cut -> 0 (new pilots; veterans 631 855 px,
  102 cuts -> 0, 0)
- Every pod wears a 5 x 7 white letter in a black keyline (F, R, H,
  S, B; 7.6 -> 10.7 CSS px upright, 5.8 -> 8.1 sideways), the RAY pod
  turns blue and the B pod and bomb icons bronze: R-S and F-B, the same
  colours before, now 75.6 and 58.1 dE apart, every pair at least 37.3
  under deuteranopia and protanopia (decision 2 A)
- HOUND darts are keyed and RAY bolts edged in black: 3.98:1 on the
  gunmetal deck, 3.63 on bronze, where they fell to 1.26 and 1.06
- Upright, the SCORE box takes the SECTOR box's room and holds nine
  digits at scale 2 (21.3 CSS px; six dropped to 10.7); the pause box
  says the sector (decision 4 A)
- The title's mode chip moves under the legend, so a newcomer's tap on
  the screen's middle starts a run, and in the first runs a ship no
  finger or key flies 1.5 s into the first wave hears TOUCH AND DRAG
  TO FLY (decision 3 A)
- Craft: hollow empty meter cells (1.1 -> 4.9:1), SHIELD GONE at the
  field's foot, LEAVE off the status line, one logo and one best on
  the sideways title, QUICK held 0.5 s, PRESS Q under END RUN on the
  desktop and F: FULL SCREEN in the sideways key help
- README, `plans/claude/skyfire.md` and the audit's section 9 (as
  built, with every before and after) describe it

## Deferred

- Section 4 item 3 (the game over restart), a designer's call; round
  nine 2.4's spent-dart look and HOUND flavour line
- The human checks H1 to H5 of the audit, the browser pass at device
  sizes (`frontend`), the QA pass (`game-tester`) and a re-critique
  (`game-critic`)

## Stats

- 13 commits (12 items and a screenshot fix) and this docs commit, on
  the audit's spec
- `checks.sh`: all 6 steps pass, 2 317 tests passed, 0 failed (2 302
  before; 15 new in `game/tests/ui.rs`)

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
