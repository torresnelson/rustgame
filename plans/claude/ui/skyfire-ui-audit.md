# Skyfire: UI audit (master 1fe7473, round nine)

Status: audit and spec; built (section 9). Author: `ui-expert`.
Scope: every screen and flow of `games/skyfire` in both layouts, the
HUD, banners, pods and shots as information, touch and keys.

## 0. How this was measured

- **Screens**: `shots.sh skyfire` at 1fe7473 (123 screens a layout), looked at screen by screen.
- **Scratch tests** on a `git archive` copy (nothing committed),
  appended to `games/skyfire/src/game/tests/qa.rs`:
  - `ui_audit_banners`: the QA hunter (`hunter_keys`, route picked by
    key) plays 40 seeds x 20 000 steps in portrait, once as a new pilot
    (hints on, rookie shields) and once as a veteran. Each fight step
    (waves, warning, boss) with a banner up is drawn through
    `draw::log::record`; the band it reports is checked for enemy
    bullets and enemies under it. A banner replaced before its 120
    steps is counted as cut, with what replaced it.
  - `ui_audit_frames`: the five pods plus scrap and each family's
    shots over all three station decks; a brand-new pilot's title, a
    tap at the field's centre, then 30 s with no finger down.
- **Colour**: WCAG contrast from the master palette; colour-blind
  distances as CIE76 dE after the Machado 2009 matrices (severity 1) in
  linear RGB; the same matrices applied to whole frames.
- **Phone size**: the browser letterboxes the canvas at
  `min(cssW / canvasW, cssH / canvasH)`, not an integer.

| Viewport (CSS px) | Canvas | Scale | Scale-1 text (7 px cap) | Scale 2 | Field on screen |
|---|---|---|---|---|---|
| 390 x 844 upright, full screen | 256 x 460 | 1.523 | 10.7 | 21.3 | 366 x 487 |
| 390 x about 660 upright, browser bars shown | 256 x 460 | about 1.43 | 10.0 | 20.1 | 344 x 458 |
| 844 x 390 sideways | 560 x 336 | 1.161 | 8.1 | 16.3 | 279 x 372 |
| 844 x 340 sideways, bars shown | 560 x 336 | 1.012 | 7.1 | 14.2 | 243 x 324 |

At 390 x 844 the upright canvas fills 390 x 701: 143 CSS px of the
phone's height are black bars.

Text targets: Apple's 11 pt minimum (about 11 CSS px); Microsoft's
Xbox guideline for mobile asks for about 29 CSS px. Scale 2 passes the
first everywhere and the second nowhere; scale 1 fails both.

## 1. Evidence

### 1.1 Screens and flows (observed)

| Screen | Next action shown | Notes |
|---|---|---|
| Title (ready) | `TAP OR PRESS SPACE`, blinking 2/3 of 1.5 s | Upright: no word on how to fly by touch. Sideways: `TOUCH: DRAG TO FLY, FIRES WHILE HELD` in the key help, scale 1 DIM (8.1 CSS px), gone once a run starts (CARGO takes its place). Sideways shows the logo twice and the best twice. The medal pips under BEST are DUSK on the field, 1.09:1: unearned medals are invisible. |
| Mode chip | `< NORMAL >` / `< CADET >`, halves step the mode | The chip, its slop and its 12 px moat take 164 x 72 canvas px round the field's centre (15 % of the field). A new pilot's first tap at the screen's centre flips NORMAL to CADET and does not start (observed, `ui-portrait-new-centre-tap`). |
| Legend | 2 pages, 4 s each | Drops page: pods drawn at 12 px with their 3 x 5 letters. |
| Start | `SECTOR 1` banner | With no finger down the ship does not fire: 0 shots in 30 s idle; the first ship is lost at 28.3 s (observed). |
| In play | HUD (1.3) | |
| Banners | 2.0 s plate at field y 96 (1.4) | Drawn over the play. |
| Pause | `TAP TO GO ON`, MUSIC chip, END RUN (two taps) | Good: chips 183 x 61 CSS px upright; a stray tap resumes. Q (end run) and F (full screen) are on no screen. |
| Game over | `TAP TO FLY AGAIN` after 0.5 s | Two pages turning every 4 s on their own (run, then medals); page pips 6 x 3 px. A tap 0.5 s after the crash restarts before the medal page has shown. |
| New best | `NEW BEST` banner in play; gold SCORE; `NEW BEST!` and `BEATEN BY` on game over | Upright has no BEST box in play: the pilot sees how far off the best only on the tally's PACE line. |
| CADET clear | `CADET CLEAR!` green, `NOW TRY NORMAL`, chip turned to NORMAL | Clear and good. `NEXT: 2 LOSS MAX` after a clear losing 3. |
| Route | Two cards, `TAP OR FIRE` | Cards pass 44 px (existing test). |
| Salvage, dock, shop | `TAKE ONE`, `LEAVE`, prices gold or scarlet | `LEAVE` (lime, scale 2) can sit on the foot status line (observed, `tally`). |

### 1.2 Sizes on a phone (computed from the layouts)

| Thing | Canvas px | Upright CSS px | Sideways CSS px (844 x 340) |
|---|---|---|---|
| Gun pod letter (F, R, H) | 3 x 5 | 4.6 x 7.6 | 3.5 x 5.8 (5.1) |
| S and B item letters | 4 x 7, white on SKY 2.09:1, on GOLD 1.73:1 | 10.7 tall | 8.1 (7.1) |
| A pod, the ship, a pellet | 12, 16, 6 | 18, 24, 9 | 14, 19, 7 |
| SCORE value, 5 digits / 6+ digits (upright box 70 px) | scale 2 / scale 1 | 21.3 / **10.7** | 16.3 (landscape box fits 11 digits) |
| Points pops, `QUICK`, `FULL` (0.3 s), DANGER label, foot status line, lives count | scale 1 | 10.7 | 8.1 (7.1) |
| Key help (sideways only) | scale 1 DIM | | 8.1 (7.1) |
| Gun level pip | 5 x 7 | 7.6 x 10.7 | 5.8 x 8.1 |

Touch targets (Apple 44 pt, Material 48 dp with 8 dp gaps, WCAG 2.5.8
24 px):

| Target | Upright CSS px | Sideways CSS px | Gap to its neighbour |
|---|---|---|---|
| PAUSE | 61 x 61 | 111 x 51 | 6 (upright) / 4.6 (sideways) to SOUND |
| SOUND | 61 x 61 | 51 x 51 | as above |
| ACTIVE, BOMB | 177 x 91 | 167 x 116 | 12 between them; 6 between the field's frame and them (upright) |
| Mode chip with slop | 213 x 73 | 163 x 56 (49 at 844 x 340) | moat 18 / 14 |
| MUSIC, END RUN chips | 183 x 61 | 139 x 46 | |
| FULL | 85 x 67 | 65 x 51 | |

All pass size. The PAUSE and SOUND pair sits under Material's 8 dp
gap. Upright, the ship's lowest centre is field y 310: with the ship
low there are 2 canvas px of field under its tail, then the frame, then
BOMB and ACTIVE (inferred: a thumb dragging below the ship rests on
the buttons, so it must rest on the field beside or over the ship).

### 1.3 Contrast (computed)

| Pair | Ratio | Target |
|---|---|---|
| Empty gun level pip, empty DANGER cell, empty ACTIVE pip (DUSK on BLACK) | 1.15 | 3:1 for meaning |
| Medal pip, unearned (DUSK on SPACE) | 1.09 | 3:1 |
| QUICK line below it (NIGHT on SPACE) / above it (BROWN) / edge ticks (GOLD) | 1.52 / 5.33 / 11.2 | 3:1 |
| HOUND dart stem / body / tip on GUNMETAL deck | 1.26 / 2.78 / 5.15 | 3:1 |
| HOUND dart stem / body on BRONZE deck | 1.38 / 3.04 | 3:1 |
| RAY bolt tail / body on GUNMETAL | **1.06 / 2.46** | 3:1 |
| RAY bolt body on BRONZE | 2.69 | 3:1 |
| FAN bolt body on GUNMETAL / BRONZE | 2.98 / 3.26 | 3:1 |
| Keyline (BLACK) on GUNMETAL / BRONZE | 3.98 / 3.63 | 3:1 |
| Pellet body on GUNMETAL (keyed, so 3.98 via the keyline) | 1.97 | 3:1 |
| DIM text on BLACK / on the calm sky (MIDNIGHT) | 4.93 / 3.80 | 4.5:1 |
| Banner text: GOLD on hull plates, WHITE on MAROON | 9.1 or more / 7.6 | 4.5:1 |

So the round eight critique's dart finding stands, and it is not only
the HOUND: RAY and FAN bolts also fall under 3:1 on the gunmetal deck,
the RAY's tail to 1.06 (observed in `ui-portrait-deck-*-outpost`; the
white tips carry them).

### 1.4 Colour blindness (computed dE, normal / deuteranopia / protanopia / tritanopia)

| Pair | dE | Reading |
|---|---|---|
| R pod vs S pod (both [NAVY, SKY, WHITE]) | 0 / 0 / 0 / 0 | identical |
| F pod vs B pod (both GOLD bodies) | 0 / 0 / 0 / 0 | identical |
| R/S vs H (SKY vs SILVER) | 43.8 / 46.0 / 37.3 / 41.8 | apart |
| F/B vs pellet body (GOLD vs SALMON) | 55.7 / 36.2 / 48.3 / 32.7 | close under deuteranopia |
| Scrap vs pellet (SAND vs SALMON) | 29.1 / **18.3** / 28.3 / 20.3 | reward and threat close |
| Scrap vs F pod (SAND vs GOLD) | 26.8 / 18.1 / 20.1 / 12.5 | |
| Chain x2 vs x3 (GREEN vs GOLD) | 81.2 / 26.9 / **9.6** / 78.7 | text X2 / X3 carries it |
| Danger green vs scarlet | 137.5 / **6.9** / 31.2 / 133.5 | the number and cells carry it |
| QUICK pop vs gold points (LIME vs GOLD) | 58.6 / **9.1** / 20.8 / 54.3 | the word carries it |
| Round nine's proposed R body vs S (BLUE vs SKY) | 75.6 / 52.5 / 50.8 / 32.5 | apart |
| Round nine's proposed B body vs F (BRONZE vs GOLD) | 58.1 / 53.5 / 56.2 / 34.3 | apart |
| Round nine's proposed B body vs pellet (BRONZE vs SALMON) | 31.4 / 24.3 / **19.4** / 29.6 | nearer than today's 48.3 under protanopia |

Simulated frames (`cvd-busy`, `cvd-pods`, observed): under deuteranopia
and protanopia the pellets turn olive, the same family as gold marked
enemies, FAN bolts, F and B pods and scrap; the pellet still reads by
its round 6 px shape, white core and black keyline. Under tritanopia
the F and B pods turn pink, near the pellets. No bright master colour
sits 40 dE from all of GOLD, BLUE, SILVER, SKY, SALMON, SAND and RED
under the three simulations (searched): colour cannot separate five
pods and a pellet on its own; the letter and the shape must.

### 1.5 Timings (from the code)

| Thing | Shown for |
|---|---|
| Banner (sector, warning, item, hint, medal, ship down, extra ship) | 120 steps, 2.0 s; opens in 8 steps |
| Gun swap callout over the ship | 30 steps, 0.5 s |
| Chain tier callout | 40 steps, 0.67 s |
| Points pops, `QUICK` | 18 steps, 0.3 s, scale 1 |
| Sector tally | 220 steps, 3.7 s |
| Legend pages, game over pages | 240 steps, 4 s each, turning on their own |
| Restart allowed after game over | 30 steps, 0.5 s |
| Flashing: x5 multiplier white/scarlet | 3.75 cycles a second, text only |
| Flashing: burning gauge scarlet/tier | 7.5 a second, a 2 px bar |
| Flashing: WARNING text | 3 a second, at the limit |

The two fast flashes are small areas (under WCAG 2.3.1's area), so they
pass, but they are the fastest saturated-red changes in the game.

### 1.6 Banners in fights (observed, scratch test, 40 seeds)

| Pilot | Fight time | Banner up | Band over a bullet | Band over an enemy | Banners cut short |
|---|---|---|---|---|---|
| New (hints on) | 12 100 s | 2 156 s (17.8 %) | 163 s | 150 s | 159 |
| Veteran | 12 181 s | 2 051 s (16.8 %) | 140 s | 152 s | 102 |

- While a banner is up and any bullet is on the field, a bullet is
  under the band 40 % of the time (new pilot). Up to 7 bullets at once
  (`banner-worst-new`, a DILATOR banner over the LANCER's fan).
- The 44 px band spans field y 96 to 140; the ship's highest centre is
  y 140, so a ship flying as high as it can has its nose under the
  plate (the plate is drawn after the ship). At pellet speeds of 1.6
  to 2.8 px a step, a bullet leaving the band reaches a ship at the
  hunter's height (y 180) in 0.24 to 0.42 s: about one reaction time.
- By time in fights: SECTOR n 598 s, SHIP DOWN 470 s, WARNING 410 s,
  CHAIN NEVER WAITS 138 s (new pilots), PIERCES ARMOUR 72 s, RAY CUTS
  ARMOUR 58 s, MEDAL 42 s, NEW BEST 30 to 68 s, item names the rest.
- Cut short: `PICK NEXT SECTOR` by `SECTOR 2` at 1.8 s; `MEDAL: FAST
  BOSS` and `MEDAL: CLEAN SECTOR` by the next item's name after 0.6 s
  (the bot takes a pod at once; a person waits longer, inferred);
  `EXTRA SHIP` by `SHIP DOWN` after 0.4 to 0.9 s.

## 2. Problems, ranked by cost to play

| # | Problem in player terms | Cost | Evidence | Tag |
|---|---|---|---|---|
| P1 | **A banner hides the bullets that are about to hit you.** Every fight message is an opaque plate across the upper field, drawn over the play, right above the QUICK band the game asks you to fly in. | Missed threat: a death the player could not see coming | 1.6: 17 % of fight time; 0.8 s a fight minute with a bullet hidden; up to 7; the ship's nose under the plate at its top | observed (frames, bots); inferred (deaths for people) |
| P2 | **Medals and item effects flash by or vanish.** `show` replaces a live banner at once: a medal shows 0.6 s, an extra ship 0.5 s. | Missed reward, missed learning | 1.6: 159 cuts in 138 runs | observed (bot); inferred (people wait longer) |
| P3 | **Pods are told apart by colour, and two pairs share it.** R wears the shield's exact colours and F the bomb's; the gun letters are 3 x 5 (7.6 CSS px upright, 5.8 sideways); the S and B letters are bigger but white on light (2.09 and 1.73:1). Touching a gun pod swaps the gun. | Wrong action (a swap you did not want), or a hesitation mid-dodge | 1.2, 1.4, `deck-pods`, `cvd-pods` | observed (sizes, colours); inferred (misreads) |
| P4 | **Your own shots fade over station decks.** Darts 1.26 / 2.78:1, RAY 1.06 / 2.46:1, FAN 2.98:1 on gunmetal; only white tips read. Decks are where the hull guns sit. | Lost aim feedback where it matters | 1.3, `deck-shots-outpost` | observed |
| P5 | **Upright, a newcomer is not told how to fly, and the obvious tap changes the mode.** No drag hint upright; the first tap at the centre lands on the mode chip; with no finger down the ship never fires. | Newcomer lost in the first minute | 1.1, `newcomer` strip | observed (flow); inferred (people) |
| P6 | **Upright, the score halves in size past 99 999.** The 70 px SCORE box drops six digits to scale 1 (21.3 -> 10.7 CSS px). A won lap scores about 200 000. | The main number of an arcade game becomes the smallest | `over-page2`, `over-best` | observed |
| P7 | **Every meter's empty state is invisible.** Empty gun pip, DANGER cells, ACTIVE pips, ration pips, unearned medals: 1.09 to 1.15:1. A meter shows its fill, never its size. | Players do not know the gun has a level or how full a meter can get | 1.3 | observed |
| P8 | **Red-green: threat and reward share a hue.** Under deuteranopia and protanopia pellets, scrap, gold pods, gold enemies and FAN bolts are all olive to gold (scrap vs pellet 18.3). Shape and the white core carry the pellet. | Hesitation for about 1 man in 12 | 1.4, `cvd-busy` | observed (simulation); inferred (play) |
| P9 | **Small text in play.** Points, `QUICK`, `FULL`, DANGER label, the foot line: 10.7 CSS px upright, 7.1 to 8.1 sideways; `QUICK` lasts 0.3 s. | Mostly juice; `QUICK` is the only confirmation in words of the x2 line (the gold flame backs it) | 1.2, 1.5 | observed (sizes); inferred (reading) |
| P10 | **Smaller things.** `SHIELD GONE` in gold scale 2 at field y 161, in the flying band among gold pods and enemies (round eight's critique, unchanged); `LEAVE` over the foot line; sideways title shows the logo and best twice; the game over pages turn on their own and a restart at 0.5 s skips the medal page; PAUSE and SOUND 4.6 to 6 CSS px apart; Q and F are on no screen; the QUICK line below it is 1.52:1 (its gold edge ticks carry it). | Clutter, small misses | 1.1 to 1.5 | observed |

What works and stays: one action per screen, every screen's call to
act at scale 2; touch targets all past 44 px; pause with a two-tap END
RUN; the gold QUICK flame (show, then tell); pellets keyed and on top
of every other actor; the CADET path and its tips; route cards.

## 3. Options for the main problems

### 3.1 P1 and P2: fight banners (decision 1)

**A. The plate goes under the play, and a live banner is never cut.**
Draw the banner's plate and text inside `draw_field` after the station
and before the enemies (where `SHIELD GONE` already sits), so enemies,
bullets, the ship and callouts draw over it; `show` pushes behind a
live banner instead of replacing it (keep one exception: `SHIP DOWN`
may replace a hint). Scratch mock-up from the worst frame (bullets
composited back over the plate):

Mock-up: `v/mock-banner.png` (section 8).

    today                         A: plate under the play
    |   ##############   o     |  |   ##############   o     |
    |===========================|  |========o==================|
    |  DILATOR (plate hides)    |  |  DILATOR   o  o           |
    |  ENEMIES HALF SPEED       |  |  ENEMIES HALF o SPEED     |
    |===========================|  |=====o=====o===============|
    |        ^  ship            |  |        ^  ship            |

Cost: about 30 lines in `game/draw.rs` and `game.rs`; text over a
bullet is crossed by it (the 8-bit way). Risk: busy frames make the
words harder to read, so the banner may need its 2 s more often.

**B. A ticker for fights, plates between fights.** In a fight a
message is one scale 2 line on the field's top row (where the boss bar
goes; under it when a boss is up), no plate, outlined, 1.5 s; the big
plate stays for SECTOR, SECTOR CLEAR, VICTORY, route and dock, when no
bullet flies. Never cut: a queue.

    |CORE [###########......]   |
    |   MEDAL: FAST BOSS        |  <- 14 px outlined line, no plate
    |      ##############       |
    |    o        o             |

Cost: about 60 lines, a rule per message for where it goes (designer
sign-off on the list). Covers 14 px instead of 44, at the field's
edge, under the play.

**C. A dithered plate** (`Dither::Half` of the plate colour), drawn
over the play as today. Cost: small. Bullets show through half their
pixels; it still covers, and dithered text on a moving field shimmers.

**Recommendation: A**, with the queue. It fixes the hidden bullets
completely for the least code and keeps the look; B is the better
long-term shape if a human check (H2) finds the words unreadable under
the play.

### 3.2 P3: pods (decision 2)

Scratch mock-up, the five pods at 6x (top: today; middle: option A;
bottom: option B):

Mock-up: `v/mock-pods.png` (section 8).

**A. Round nine section 2.4, re-measured, extended to S and B.**
F, R, H letters 5 x 7 (the font's own capitals), white with the black
keyline, centred in the diamond; the S and B letters also white with a
black keyline (today white on light, 2.09 and 1.73:1, become 21:1
inside a 3.6:1 or better keyline); R body BLUE ([NAVY, BLUE, SKY]); B
body BRONZE ([UMBER, BRONZE, SAND]), and the HUD bomb icon with it.
Letters 10.7 CSS px upright (was 7.6), 8.1 sideways (was 5.8). Pairs:
R-S 75.6 / 52.5 / 50.8 / 32.5; F-B 58.1 / 53.5 / 56.2 / 34.3. Cost:
the B body comes nearer the pellet under protanopia (19.4, was 48.3),
left to the size difference (12 px square vs 6 px round) and the
letter. The 5 x 7 letter's keyline touches the diamond's rim at rows 2
and 9: the letter becomes the pod's main shape.

**B. Letters only.** 5 x 7 keyed letters on all five, colours as
today. Fixes the reading size, leaves R = S and F = B identical, so a
glance by colour still misleads.

**C. A plus a label.** A, and while a gun pod falls in a fight its
letter also rides 9 px above it at scale 1, outlined (10.7 CSS px).
Doubles the cue; adds clutter in the busiest moments.

**Recommendation: A.** It removes both identical pairs and the tiny
letters, it was already designed and only cut for time, and the mock-up
reads at phone size. Proof: `pod_letters_are_five_by_seven`,
`pod_bodies_stand_apart` (every pair at least 37 dE in normal,
deuteranopia and protanopia; least with A: S-H 37.3 under protanopia), screenshots
of the five pods on open space and the three decks.

### 3.3 P4: shots over decks (no decision; craft)

Draw the HOUND dart keyed (`draw_keyed`, BLACK): 3.98:1 on gunmetal,
3.63 on bronze (round nine 2.4). Extend to the RAY: its bolt is 2 px
wide, so a 1 px BLACK edge on each side of the body and tail (4 px
total) gives 3.98 / 3.63 against the deck. The FAN's twin 1 px bolts
are too thin to key without merging; they pass on bronze (3.26) and
miss on gunmetal by little (2.98): leave them, recheck in H4.

    RAY today   RAY keyed      dart today   dart keyed
       ww         kwwk             w           kwk
       ss         kssk            sss         ksssk
       ss         kssk             g           kgk
       bb         kbbk             g           kgk
    (w white tip, s body, b BLUE tail, g GREY stem, k BLACK keyline)

Test: `shots_stand_out_on_every_hull` (each family's darkest body
pixel or its keyline at least 3:1 on GUNMETAL and BRONZE).

### 3.4 P5: the upright newcomer (decision 3)

**A. Tell, in context, and clear the centre.** In a pilot's first runs
(`Progress::hints`), if no finger and no key is down 1.5 s after the
first wave appears, show `TOUCH AND DRAG TO FLY` (outlined scale 2 on
the field above the ship, no plate) until the first drag or key; and
move the mode chip from field y 144 to below the legend (field y 256,
the clear sky under it), so the screen's centre starts a run. Cost:
about 40 lines in the game crate; the legend moves up 12 px.

    today                      A
    |      SKYFIRE        |    |      SKYFIRE        |
    |  ROOKIE SHIELD ON   |    |  ROOKIE SHIELD ON   |
    | TAP OR PRESS SPACE  |    | TAP OR PRESS SPACE  |
    |     BEST 0          |    |     BEST 0          |
    |   < NORMAL >        |    | V GOLD ONES DROP    |
    | V GOLD ONES DROP    |    | FRH GUN: NEW OR UP  |
    | FRH GUN: NEW OR UP  |    | S TAKES A HIT       |
    | S TAKES A HIT       |    | B ONE MORE BOMB     |
    | B ONE MORE BOMB     |    |   < NORMAL >        |
    |        ^            |    |        ^            |

**B. A thumb shelf.** Use the upright phone's spare height: a 256 x
500 canvas with a 40 px strip between the field and ACTIVE / BOMB
(61 CSS px) where a press always starts a drag and never a button, its
first-run face reading `DRAG HERE TO FLY`. At 390 x 844 the scale stays
1.523; in a browser tab with bars (about 390 x 660) it falls to about
1.32, so everything is 13 % smaller there. Cost: layout change, every
layout test, `frontend` checks the letterbox and orientation.

    |   field   ^ ship    |
    |=====================|
    |  DRAG HERE TO FLY   |  <- 40 px shelf, no buttons
    |=====================|
    | ACTIVE   |   BOMB   |

**C. An attract demo.** After 8 s on the title the fighter flies a short
demo with a drawn finger under it. The classic answer, but the most
code and art, and it only teaches those who wait.

**Recommendation: A now.** It reaches every newcomer in their first
minute for little code; B answers the thumb-over-ship problem as well,
but trades size in a browser tab and should wait for H1.

### 3.5 P6: the upright score (decision 4)

Today's top row (canvas px): SCORE 70, SECTOR 46, LIVES 36, SOUND 40,
PAUSE 40. Six digits need a 78 px box at scale 2, seven 90, eight 102.

**A. The sector leaves the top row in play.** SCORE takes SECTOR's
place: 120 px, nine digits at scale 2. The sector stays on its banner,
the route (`SECTOR 3 OF 8`), the tally, the pause box (a new line
`SECTOR 3`) and game over. Lowest-ranked information off the top.

    | SCORE 412300         | LIVES | SND | II |
    | X3 27 ======         | DANGER 2 #####   |

**B. SOUND moves into the pause box** (a chip beside MUSIC; M still
works). SCORE grows to 114 px, eight digits. Costs the one-tap mute in
play on a phone.

**C. Keep** (scale 1 past 99 999).

**Recommendation: A.** The score is the arcade's main number and
progress is the HUD's lowest rank; SECTOR is shown at every place it
changes. Test: `the_upright_score_stays_big_to_nine_digits`.

## 4. Craft fixes with no decision

1. **P7 empty states.** Every empty cell, pip and slot gets a hollow
   look: a 1 px DIM rim (4.93:1 on black) round a DUSK inside. Applies
   to the gun level pip, DANGER cells, ACTIVE charge pips, ration pips,
   the title's medal pips and the game over page pips. Test:
   `every_empty_cell_reads_on_black` (rim at least 3:1 on BLACK and
   SPACE).
2. **P10 `SHIELD GONE`.** Move it out of the flying band to just above
   the field's foot (field y 296, under play), or show it only as the
   shatter and the emptied shield slot at the foot. Recommend the
   former; test that its rect misses `PLAYER_TOP..SHIP_BOTTOM` minus
   the bottom 24 px.
3. **P10 game over.** Allow a restart after 1.0 s instead of 0.5 s
   only while the medal page has not shown and a medal was earned;
   otherwise unchanged. Or show `+1 MEDAL` on page 0. Designer call;
   low cost either way.
4. **P10 `LEAVE`.** Clamp its label above the foot status line (field
   y 300 at most).
5. **P10 sideways title.** Drop the field's copy of the logo or the
   corner one (the corner one stays in play); drop `BEST` from the
   field's title when the BEST box shows.
6. **P9 `QUICK`.** Keep scale 1 (juice) but hold it 30 steps instead
   of 18; the flame stays the main cue. No other text change.
7. **P10 keys.** Add `Q: END RUN` to the pause box when not on the web
   and `F: FULL` to the key help, if they fit (`text::drawable`, width
   tests).
8. **P8 red-green.** No change now: the pellet keeps shape, core and
   keyline; a human check with a filter (H5) decides.

## 5. Decisions for the user

| # | Question | Options | Recommendation |
|---|---|---|---|
| 1 | Fight banners hide bullets 17 % of fight time | A plate under the play, never cut; B ticker in fights, plates between; C dithered plate | **A** |
| 2 | Pods: R = S, F = B, 3 x 5 letters | A round nine 2.4 plus keyed S and B letters; B letters only; C A plus floating labels | **A** |
| 3 | Upright newcomer: no drag hint, centre tap flips the mode | A context hint plus the chip below the legend; B thumb shelf (taller canvas); C attract demo | **A** (B after H1) |
| 4 | Upright score halves past 99 999 | A SECTOR leaves the top row; B SOUND into pause; C keep | **A** |

**Taken (2026-12-06, the user):** 1 A, 2 A, 3 A, 4 A, all as recommended. The craft fixes of section 4 and the shot keylines of 3.3 go with them.

## 6. Who builds what

| Part | Agent | Files | Items |
|---|---|---|---|
| UI | `ui-expert` | `games/skyfire/src/game.rs`, `game/draw.rs`, `sprites.rs`, `palette.rs`, `game/tests/**` | decisions 1 to 4 as picked; section 4 items 1, 2, 4 to 7; 3.3; one commit per item, failing test first; before and after screenshots |
| Rules | `game-designer` | none (sign-off) | which messages may show in a fight (needed for 1 B only); section 4 item 3 |
| Core | `game-rust-dev` | none | no core change is needed for any option above |
| Browser | `frontend` | none, or `web/` for a defect | at 390 x 844, 390 x 660, 844 x 390 and 844 x 340: CSS heights of the pod letters, the score and scale 1 text; decision 3 B's letterbox if picked |
| QA | `game-tester` | tests for bugs found | stray taps on the title and pause, banners queued not cut, banners under play over a boss fight, both layouts |
| Review | `game-critic` | `plans/claude/reviews/` | re-critique of the round against 1fe7473 |

No sound changes; `game-music` not needed.

Tests to add (all in the game crate): `a_banner_never_covers_a_bullet`
(a bullet under the band keeps its pixels), `a_live_banner_is_never_cut`
(a second `show` waits), `pod_letters_are_five_by_seven`,
`pod_bodies_stand_apart`, `shots_stand_out_on_every_hull`,
`every_empty_cell_reads_on_black`,
`the_upright_score_stays_big_to_nine_digits`,
`a_still_newcomer_is_told_to_drag` and `a_tap_at_the_titles_centre_starts`
(decision 3 A), and the existing layout, overlap and
`every_screen_draws_in_both_layouts` tests for each moved piece.

## 7. Human checks

| Check | Bears on | Changes |
|---|---|---|
| H1. A newcomer, phone upright, first minute, no instructions: how do they start, which mode, how long until they drag? | P5, decision 3 | still lost with A: build B |
| H2. Sector 2 and the first boss, upright, flying high: after decision 1 A, can you read each banner, and do you lose ships under it? | P1, decision 1 | words unreadable: B |
| H3. Sectors 2 to 3 upright, pods among pellets: name each pod before it reaches the ship | P3 | misreads remain: decision 2 C |
| H4. FAN, RAY and HOUND over a gunmetal deck in sector 1: can you follow your own shots? | P4 | FAN lost: key it at the cost of a wider bolt |
| H5. A red-green colour-blind player, or a filter on a phone, sector 3: are pellets and scrap ever confused? | P8 | yes: scrap gets a non-round shape or a cool colour |

## 8. Evidence files

Scratch, not committed (session scratchpad, folder `ui-audit/`):

- `v/banner-hides.png`: the same frame with and without the DILATOR
  banner, 7 bullets under it; `v/mock-banner.png`: option 1 A.
- `v/deck-pods.png`, `v/cvd-pods.png`: the pods over three decks, and
  under deuteranopia, protanopia and tritanopia.
- `v/deck-shots-outpost.png`: HOUND, RAY, FAN over the gunmetal deck.
- `v/newcomer.png`: title, centre tap flipping to CADET, start, idle.
- `v/mock-pods.png`: pods today, option A, option B.
- `v/cvd-busy.png`: a busy frame normal and simulated.
- `v/screens1.png`, `v/screens2.png`, `v/land.png`: pause, game over
  pages, new best, CADET clear, route, tally, warning, hints,
  sideways.
- `shots/`: all 246 screens of `shots.sh`; `ui/`: the scratch tests'
  frames; `ui.log`, `ui2.log`: the banner counts.

## 9. As built

Built by `ui-expert` on the decisions taken (1 A, 2 A, 3 A, 4 A), with
3.3 and section 4 items 1, 2, 4, 5, 6 and 7, test first, one commit an
item, in the game crate only (no core, shared crate or web change).

| Item | Built | Test |
|---|---|---|
| 1 A banners | `Game::show` queues behind a live banner, never cuts it (no exception: the decision says never, so SHIP DOWN waits too); `draw_live_banner` draws plate and words on the field after the station, under everything that flies, steady through a shake | `a_live_banner_is_never_cut`, `a_banner_never_covers_a_bullet` |
| 2 A pods | `POD_LETTERS` 5 x 7 (F, R, H, S, B) white in a black keyline at `LETTER_AT` (3, 3); S and B share the round `ITEM_POD`; RAY [NAVY, BLUE, SKY]; B and the bomb icons [UMBER, BRONZE, SAND]; a gun's name in text keeps its shots' mid colour (`palette::gun_text`: BLUE is 3.75:1 on black) | `pod_letters_are_five_by_seven`, `pod_bodies_stand_apart` |
| 3.3 shots | HOUND dart keyed; RAY bolt with a black line down both sides of body and tail and under the tail (the bottom row touched the deck otherwise); FAN as before | `shots_stand_out_on_every_hull` |
| 3 A newcomer | `HEAT_CHIP` at field y 216, not 256: 256 puts the chip on the waiting fighter (field y 272 to 288) and its moat over FULL. The logo and lines rise to fit (`LOGO_Y` 30, `TAGLINE_Y` 72, `CALL_Y` 90, `BEST_Y` 107, `MEDALS_Y` 121, `LEGEND_Y` 178 -> 134). `DRAG_HINT` `TOUCH AND DRAG` / `TO FLY` (two lines: one is 250 px, the field 240), white outlined, 44 px over the ship, under the play, `DRAG_HINT_STEPS` 90 after the first enemy, until a drag or a key, in both layouts | `a_tap_at_the_titles_centre_starts`, `a_still_newcomer_is_told_to_drag` |
| 4 A score | Upright SCORE 120 px, no SECTOR box; the pause box says `SECTOR n` under PAUSED in both layouts (`PAUSE_LINES` 78 -> 88, `PAUSE_GAP` 34 -> 24: END RUN still starts below the field's middle, the CARGO list keeps its 12 px) | `the_upright_score_stays_big_to_nine_digits`, `the_pause_box_names_the_sector` |
| 4.1 empty cells | `draw_cell`: DIM rim round DUSK for every empty cell listed | `every_empty_cell_reads_on_black` |
| 4.2 SHIELD GONE | field y 161 -> 296 | `shield_gone_sits_below_the_flying_band` |
| 4.4 LEAVE | With the ship above the beacon, LEAVE stands beside it (`LEAVE_BESIDE` 41, away from the ship), not clamped to y 300, which would lay the word on the beacon | `leave_stays_above_the_foot_line` |
| 4.5 sideways title | Corner logo in play only; the title's BEST line only without a BEST box | `the_sideways_title_says_each_thing_once` |
| 4.6 QUICK | `QUICK_STEPS` 30 through `Game::quick_echoes` (the core's pop keeps 18) | `quick_holds_for_half_a_second` |
| 4.7 keys | `PRESS Q` small under END RUN in the desktop's chip (no room for a `Q: END RUN` line upright); `F: FULL SCREEN` under the sideways key help when full screen is offered | `the_q_and_f_keys_are_on_a_screen` |

Not built: section 4 item 3 (the game over restart, a designer's call)
and item 8 (no change by design); round nine 2.4's spent-dart look and
flavour line (not in the decisions).

Re-measured (before at 9a0fee1, after at this branch):

| Measure | Before | After |
|---|---|---|
| Fight time with a banner up, new / veteran (40 seeds x 20 000 steps, the same hunter; route picked by key) | 17.8 / 16.8 % | 18.8 / 17.1 % (nothing cut short) |
| Bullet pixels a banner covers, new / veteran | 606 433 px over 158.5 s / 631 855 px over 137.6 s | 0 / 0 |
| Banners cut short, new / veteran | 159 / 102 | 0 / 0 |
| Wait in the queue, new: median, p90, max | 1.25, 2.00, 8.53 s | 1.32, 3.40, 6.65 s |
| Gun pod letter, CSS px at 390 x 844 / 844 x 390 / 844 x 340 | 7.6 / 5.8 / 5.1 | 10.7 / 8.1 / 7.1 |
| S, B letters | white on SKY 2.09, on GOLD 1.73 | white in a black keyline (20.5:1); the keyline 9.79 on SKY, 3.63 on BRONZE |
| R-S, F-B dE (normal / deut / prot / trit) | 0 / 0 / 0 / 0 each | 75.6 / 52.5 / 50.8 / 32.5; 58.1 / 53.5 / 56.2 / 34.3 |
| Least pod pair, normal, deut, prot | 0 | 37.3 (S-H, protanopia) |
| HOUND dart on gunmetal / bronze (weakest) | 1.26 / 1.38 | keyline 3.98 / 3.63 |
| RAY bolt on gunmetal / bronze (weakest) | 1.06 / 2.69 | keyline 3.98 / 3.63 |
| Empty cells on black | 1.09 to 1.15 | rim 4.93 (4.65 on space) |
| Upright score, 6 to 9 digits | 10.7 CSS px | 21.3 CSS px |
| First tap on the title's middle | flips NORMAL to CADET | starts the run |
| `QUICK` shown | 0.3 s | 0.5 s |

Costs seen: the B pod's bronze sits 19.4 dE from the pellet's salmon
under protanopia (was 48.3); on the darkest deck tones (MIDNIGHT, WINE)
the RAY and B bodies reach only 2.69 to 2.89:1, so there the white
letter (15.8:1) carries the pod; a queued banner can now wait up to
6.7 s (a medal behind SECTOR CLEAR behind SHIP DOWN). H2 and H3 are the
checks for both.
