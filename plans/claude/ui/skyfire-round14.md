# Skyfire: round fourteen interface (spec and as built)

Status: built (section 7). Author: `ui-expert`. Base: `ce5e047` (master
after PR #124) plus `origin/skyfire-runs-plan`. Input:
`plans/claude/skyfire-runs-design.md`, direction A (section 3A) and its
binding "Decisions (2026-12-08)"; the core rules are the
`game-designer`'s, on `skyfire-round14-core` ("Round 14 API" in the
plan). No rule or number is set here.

Everything is in the game crate (`games/skyfire/src`): no core, shared
crate or `web/` change.

## 0. How this was measured

- Screenshots: the crate's `screenshots` test before (a scratch copy of
  `ce5e047` plus the plan merge) and after, both layouts (portrait canvas
  256 x 460, landscape 560 x 336).
- Phone size, from the web shell's fit (as round thirteen):

  | View (CSS px) | Canvas | CSS px per canvas px |
  |---|---|---|
  | 390 x 844 upright | 256 x 460 | 1.523 |
  | 844 x 390 sideways | 560 x 336 | 1.161 |

- Contrast: the text checks of `game/tests/text.rs` (4.5:1 on black for
  every line drawn) now cover the new screens (`round14::screens`).

Every item is **observed** (screenshot, run, measurement) unless tagged
**inferred**.

## 1. What the plan fixes, and what was left to the interface

The decisions fix the rules: SETUP code entry by keys and an 8-slot
touch wheel (2), a seeded run keeps nothing (3), the wipe award never
gives power (5), old bests shown as `R8` in the LOG (6). Plan A says
where the code shows: "pause, game over and the DAILY card".

Choices the plan leaves, and what was picked (plan intent, no user
decision needed):

| # | Choice | Picked | Why |
|---|---|---|---|
| I1 | Where the entry lives | A fourth SETUP row, `SEED   KX7M 4QPA >`, opening a sub-page (as LOG's splits do) | SETUP is the plan's place; one tap from the wall, BACK returns to the rows |
| I2 | The wheel's form | 8 drums, the symbol in a lit window, the neighbours dim above and below; a tap on the upper half brings the symbol above in, the lower half the one below; a drag turns a symbol per 14 px | the drum shows its own controls (the neighbour you see is the one you get); a drag spares 16 taps for a far symbol |
| I3 | Layout | Upright two rows of four (the code's two groups); sideways one row of eight with a gap between the groups | 52 x 96 and 58 x 96 canvas px: every half-target is 79 x 73 CSS px upright, 67 x 56 sideways |
| I4 | When a code is judged | live: once all eight are set the line says `CODE OK` (green) or `CODE REFUSED / A SYMBOL IS WRONG` (salmon, two lines); FLY CODE is dim until it reads, and a tap on it then nudges the line gold | the refusal is said before the press, in words, not by colour alone |
| I5 | Mode of a seeded run | the chip's mode (CADET, NORMAL or an open heat), said on the entry as `FLIES AT NORMAL`; no rookie shields | the same code must fly the same for every pilot; the chip is the one mode control |
| I6 | Where the code shows | cut into the top edge of the pause box and the game over box at scale 2: `CODE KX7M 4QPA`, `DAILY ...` or `SEEDED ...` (sky blue); DAILY's card has a `CODE` row; sideways, a seeded run's BEST box shows it | one place on both screens, no line moved, readable at 21 CSS px upright and 16 sideways |
| I7 | The SEEDED label | the HUD box where the best would be is titled `SEEDED` (sideways the BEST box, holding the code; upright the SCORE box); the game over says `SEEDED / NO BEST KEPT` where the best goes, `SEEDED: NO MEDALS` on the medal page, the tip `SHARE THE CODE`; the entry says `KEEPS NO BEST` before launch | the player is told before, during and after, each time where the best would have been |
| I8 | FLY AGAIN after a seeded run | flies the same code (no mode chip on that game over, as DAILY) | a code is a challenge to retry |

Real choices for the user: section 4 (wipe award feedback).

## 2. Mock-ups (as built)

Upright, left to right: SETUP's rows, the blank entry, a code that
reads, a refused one (`round14/built-entry-upright@2x.png`):

    +--------------------+   +--------------------+
    | SETUP              |   | SETUP     RUN CODE |
    | [SOUND        ON ] |   |  TYPE A RUN CODE   |
    | [MUSIC         3 ] |   | [Q ][9 ][N ][S ]   |
    | [SEED  RAPT BZFW >]|   | [R ][A ][P ][T ]   |  window
    |  KEYS ...          |   | [S ][B ][Q ][U ]   |
    |                    |   | [A ][Y ][E ][V ]   |
    |                    |   | [B ][Z ][F ][W ]   |
    |                    |   | [C ][2 ][G ][X ]   |
    |                    |   |     CODE OK        |
    |                    |   |  KEEPS NO BEST     |
    |                    |   | FLIES AT NORMAL    |
    | [< BACK]           |   | [< BACK][FLY CODE] |
    +--------------------+   +--------------------+

The pause and game over with the code on the box's top edge:

    +-SEEDED RAPT BZFW-+     +-CODE 2222 2239---+
    |      PAUSED      |     |    GAME OVER     |
    |     SECTOR 1     |     |      1000        |

## 3. Built in this round (no decision needed)

See section 7 for commits and the measurements.

## 4. Decision for the user: wipe award feedback

A wipe comes in a fight, often with bullets up. Round thirteen measured
what a fight banner costs: item plates crossed by bullets went unread
70 % of the time; the fix was to show news on the gear first (D2 B).
So no option here puts a plate on the field.

    in a fight, a formation's last dart falls:

    A (built)                 B                      C
    field: WIPE rises off      field: nothing          field: WIPE +4 SCRAP
      the last kill, small,    HUD: as A               plate across the
      outlined (like QUICK)                            field (1 s)
    HUD: the gear that took    tally row at the
      it pulses its gold rim   clear: WIPES 3 OF 5
      2 a second for 1 s;
      scrap shows +n beside
      the number

- **A. Show the wipe where it happened, the award on the gear
  (recommended, built).** `WIPE` (sky blue, the size and outline of a
  QUICK, `WIPE_POP_STEPS` 40) rises off the formation's last kill, so
  the player learns which act paid. The award goes to the HUD: the
  SCRAP box's rim (sideways) or the scrap icon (upright) pulses gold on
  `ITEM_PULSE_BEAT` 15 for `WIPE_PULSE_STEPS` 60 (2 flashes a second,
  under 3) with `+n` beside the number; charge pulses the ACTIVE plate,
  a bomb the BOMB plate, a shield the shield icon. A wipe that paid
  nothing shows `WIPE` alone: the roll happened. Cost: built, about 60
  lines. Inferred risk: `WIPE` over a busy field is read late or not
  at all, which costs nothing (the award is on the HUD).
- **B. HUD only, and a tally row.** No word on the field; the sector
  tally gains `WIPES 3 OF 5` (needs the core to count). Quieter, but
  the player may never connect the scrap to the wipe. Cost: A's HUD
  part plus about 10 lines and a core field.
- **C. A plate.** Rejected by round thirteen's numbers; listed for
  completeness.

Recommendation: **A**, with B's tally row added if the core counts
wipes per sector (`game-designer`).

## 5. Human checks

1. Phone upright: open SETUP, SEED, and enter a friend's code with the
   wheels only. How long does it take, and is any symbol hard to tell
   (`2`/`Z`, `5`/`S`, `8`/`B`)?
2. Phone sideways: the same with a thumb; do the two halves of a wheel
   feel like two buttons?
3. Desktop: type a code with a mistake; is `CODE REFUSED / A SYMBOL IS
   WRONG` clear enough to find the wrong symbol?
4. A seeded run, then the game over: is anyone surprised that no best
   or medal was kept?
5. Read the code off the pause box to someone else on a phone held
   sideways (16 CSS px letters).
