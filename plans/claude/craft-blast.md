# Blast craft pass (wave A2)

Keep the rules; raise art, juice, HUD, text, touch, music wiring and
evidence to the collection kit (`plans/claude/collection-kit.md`,
table 3.3), and fix the audit's defects
(`plans/claude/collection-audit.md`, Blast).

## Gaps found (before)

- observed: miners, enemies, pickups and lanterns were one flat
  three-colour sprite each, drawn in a 16 px cell but filling 10 to
  12 px of it; the flame cross was the only big shape on the grid; the
  grey bevelled pillars were the brightest thing on the field.
- observed: player 2 differed from player 1 by overall colour only
  (lavender against blue, the bat's purple next door).
- observed: a chain of foes burnt by one lantern earned and showed
  nothing beyond each foe's burst: no points where they were scored, no
  count, no stop or shake; a caught miner had no stop, shake or flash.
- observed: the HUD's MINER box packed helmets and three powers with
  scale-1 values; the title legend was three scale-1 lines; prompts
  said keys on touch screens ("ENTER TO GO ON") and the game over panel
  had no restart line in the input's words.
- inferred: in grey, the miners (azure, red) and the foes (green,
  magenta, teal) were all about 0.2 luminance: apart only by hue.
- observed: no music, no tap guard, no reduced motion, no demo, no kit
  tests.

## What changed

- Art (`sprites.rs`, `palette.rs`; pictures drafted as combined maps,
  split into layers by a scratch script, then reviewed on 1x and 4x
  sheets in colour, grey and deuteranopia and corrected by hand):
  - miners 16 x 16 on the 10 x 10 body: overalls and a head layer;
    player 1 a wide gold helmet with a lamp, player 2 a narrow cream
    bobble cap (a silhouette test asks 8 px or more apart in every
    pose); stand, two steps and a blink, in three directions (right is
    the left pose mirrored);
  - slime, bat, wisp: two layers (body and eyes) on four-beat idles
    (rest, squash, blink, stretch; wings up, glide, down, glide; a
    swaying flame), offset by x;
  - lantern: iron cage and flame, two flickers, and a swollen white-hot
    frame alternating near the end of the fuse; pickups: a gold tablet
    with a dark inset and a sign (lantern, flame cross, bolt);
  - flames in three widths (fresh, burning, dying), the palette cooling
    with them; ends rounded; upward and leftward pieces are mirrors;
  - pillars and blocks in a three-quarter view (lit top, front face in
    shadow; sandstone strata), the crumble's first frame cracked along
    them.
- Value over hue: the miners are the lightest actors (overalls sky
  `[BLUE, SKY, ICE]` and sand `[RUST, SAND, CREAM]`), the foes darker
  (slime `[SLATE, FOREST, GREEN]`, wisp core teal), the floor a step
  darker `[BLACK, SPACE, DUSK]`, the block's shadow `WINE`; ramps lean
  blue or red in shadow and yellow in light.
- Juice (`game.rs`, `note_juice`): each foe's points rise where it
  burns (solo, scale 1); from the second foe within 40 steps,
  `CHAIN Xn` (scale 2, gold then lime), a `chain` chime, a 3-step stop
  and a 2 px shake; a caught miner stops 6 steps, shakes 3 px over 14
  and flashes through the flash gate; a power-up names itself over the
  miner; foes burst in sized blasts in their own colours (goo, violet,
  spirit), a miner in fire. Only the grid shakes (a test compares the
  HUD), the shadows' dither is locked to the grid, all honour `Motion`.
  No rule or score changed: the chain shows, it earns nothing extra.
- HUD: stat boxes; LIVES a life box of helmets; POWER with scale-2
  values; BEST moves to the title and the game over panel; on keys the
  pad says ARROWS and the buttons SPACE or ENTER; the hurry clock blinks
  scarlet and gold (4.5:1).
- Screens: a title panel (logo, tagline, the 1P and 2P choice as 30 px
  buttons, TAP A MODE / CLICK A MODE / PRESS 1 OR 2, the best, a
  scale-2 legend of foes, power-ups and the lantern on their beats);
  the kit's game over panel, after which a tap, Enter or space plays the
  same mode again (1 or 2 pick, Q the menu); a match panel with the
  winner walking; pause with `Prompt::pause`, a MOTION switch (R) and
  MENU (Q); the tap guard on every screen change; an attract demo after
  10 s idle on the title.
- Core: `blast_core::autopilot` (a bot, no rule change; tests).
- Music: `songs.rs` placeholder (`compose::demo::sheet`), wired with
  `GameMusic::new(cues::tracks(&songs()))` and `cues::apply`: title
  (and under the demo), stage a layer every two levels or rounds,
  hurry when the clock is short alone or the squeeze is on in versus,
  silence on game over; start, clear (level clear and match), over and
  best jingles in place of the old `start`, `clear` and `over` effects;
  the music ducks under `boom`, `down` and `chain`.

## Evidence

`evidence.sh blast`, before (b4de425, an exported copy) and after.

| | Before | After |
|---|---|---|
| FAIL lines | 0 | 0 |
| Screens | 22, pictures only | 44 (both layouts, keys and touch) |
| Field colours | 18 to 33 (whole screen) | 18 to 32 (budget 32, 0 over) |
| Off master, blends | 0, 0 | 0, 0 |
| Smallest capital | not measured | 11.4 CSS px landscape, 10.7 portrait |
| Worst text contrast | not measured | 4.65 |
| Smallest target | not measured | 65.0 CSS px landscape, 60.9 portrait |
| Art sheet | none | `cast` 30 entries, 73 frames, pass |
| Flash strip | none | catches: 120 steps, 5 flashes, worst second 3 |
| Effects | 18 WAVs, unchecked | 16, all pass `check_effects` |
| Music | none | demo sheet, 6 cues, peaks 0.20 to 0.31 |

Before and after side by side (title, play, busy, game over, versus,
both layouts) and the sheets with grey, deuteranopia, protanopia and
tritanopia copies are in the session scratchpad
(`craft-blast/sbs/`, `craft-blast/after/blast-sheet-cast-*.png`).

Under deuteranopia the bat's magenta turns the blue of player 1's
overalls; they stay apart by value (2.0:1 in grey) and by shape.


### Final, wave A2

`evidence.sh blast` on `wave-a2` (this game with the other three of
wave A2, their songs, and master at 5c17e16 with the pixel-craft
kit checks: one grid, grey pairs, hue report; CSS sizes now from
the whole-number display scale):

- 0 FAIL, nothing unmeasured; 44 screens, field colours 18 to 32,
  0 off master, 0 blends, one grid on every screen.
- Smallest capital 11.38 CSS px landscape, 10.66 portrait; worst
  text contrast 4.65; smallest target 65.00 CSS px landscape,
  60.94 portrait.
- Catches strip worst second 3 (limit 3); 16 effects, peaks 0.12 to
  0.45; 6 tracks, sheet, loops, mix and memory pass.
- Grey pairs (`palette::grey_pairs`): 18 measured, lowest 1.76:1.

## Pixel principles checked

- One grid, no mixels: every sprite at scale 1; the old 2x lantern on
  the BOMB button is now 1x; text at scale 1 or 2 only (`check_hard`).
- No run-time rotation or stretching: vertical flames are their own
  drawn art, left and up are mirrors.
- Hue-shifted ramps within the master palette; value over hue:
  `miners_part_from_hazards_in_grey` (1.5:1 in grey against every
  hazard and floor tone; the lowest is 1.76 against a burning flame).
- World-locked dither: the grid's shadows dither from the shaken
  origin (`View::dither`), not from the clip.
- Particles step palette colours: sized blasts, no alpha; no
  `Burst { scale: 2 }`.
- Play layer brightest: floor `[BLACK, SPACE, DUSK]`, pillars a dim
  granite; threats stand out 3:1 on every ground they cross.
- UI never shakes: a test compares everything off the grid with and
  without a shake.
- Fewer, held frames and breathing idles: four-beat foes, a blinking
  miner, a lantern that swells only near its end.

## Kit gaps

- `paint::dither` anchors its pattern to the clip area; a shaken field
  needs a world-anchored form (Blast has its own `View::dither`).
- `cvd::check_pairs` passes a pair on hue alone; a grey-contrast check
  (`grey` + `contrast` at 1.5) would make value over hue a kit rule.
- `title_card` has no place for a mode choice; Blast draws its own
  title panel with the kit's pieces.
- `Over::size` with the keys' restart line ("SPACE TO PLAY AGAIN") is
  246 px wide, more than Blast's 240 px grid; the panel overhangs the
  grid by 3 px a side in landscape.

## For the integrator

- README (Blast entry): "Hand-drawn miners (a lamp helmet and a bobble
  cap, so the two players differ by shape), slimes, bats and wisps on
  four-beat idles, lanterns that swell before they burst, flames that
  thin as they burn out; points and chains rise where foes burn, with
  hit-stop and a little shake; a demo plays itself on the title; music
  with a hurry for the clock and the squeeze; reduced motion in the
  pause box (R)."
- README controls: after a game over, Enter, space or a tap play the
  same mode again (1 or 2 pick a mode, Q goes to the menu); R in the
  pause box switches reduced motion.
- `xtask/src/main.rs`: rules unchanged; no text change needed.
- `web/shots.sh` / `web/shots/`: the screenshots test now saves
  `blast-<layout>-<keys|touch>-<screen>` (ready, demo, playing, burst,
  busy, banner, paused, muted, over, versus, match); pick
  `landscape-touch-busy` and `portrait-touch-versus` for the site.
- `songs.rs` is a placeholder; take the music agent's file. Blast plays
  `best` when the sheet has it (`game::cue_names`).

## Originality (a question, not a redesign)

The look is our own: a night quarry, miners in overalls with lamp
helmets and bobble caps, iron lanterns with a flame inside, sandstone
and granite, slimes, bats and wisps. The rules, though, follow the
genre's founding bomb-maze game closely in their particulars: fixed
pillars on every even cell, soft blocks, the exit hidden under a block
that opens once every foe is gone, exactly the three power-ups of more
bombs, longer flames and more speed, and blocks falling to squeeze the
arena late in a versus round. This pass changes no rule.

## Human checks

1. A phone at arm's length in portrait, a busy level: do miner, slime,
   bat, wisp, lantern and pickups read apart at a glance, and do the
   two miners read apart by their headgear in versus?
2. A chain of three foes and a caught miner: do the pop-ups, chime,
   stop and shake feel earned without hiding the flames, and is the
   grid calm with MOTION: LESS?
3. Leave the title for 10 s: does the demo look like someone playing
   (no stalls, no walking into flames), and does the first tap return
   to the title without starting a game?

(this plan was written in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
