# Skyfire: critique (round seven, a14050e)

**Aim**: a one-tap vertical shooter with a score chase (chain, QUICK
line, tally) and a roguelite run on top. Round seven stops the shield
cue from hiding play, fixes the dead words and the pause list, and
softens a new pilot's first NORMAL runs with rookie shields.
**Verdict**: Recommended. The round six defect and the three screen
problems are fixed, but the rookie shields only postpone NORMAL's
sector 1 wall, and they leave the newcomer's first best set with help.

## What lands

- **`SHIELD GONE` hides nothing.** The ship and a nearby pellet draw over
  the letters in both layouts and modes (observed, `normal-shield-gone`).
  It shows for 63 steps (the 60-step blink plus the 3-step freeze) and
  turns on and off once, so it does not flash (observed, `critic_frames`).
- **The words to tap work.** Upright, `TAP TO FLY AGAIN` starts 5 canvas
  px below the moat. A tap on the words flies. A tap in the moat plays
  `nudge` and lights the call gold for 20 steps (observed).
- **The pause names what you just took**: `CARGO 3 OF 7`, newest first,
  clear of the icon row (observed, `paused-seven-items`).
- **The CADET gate opens.** In 30 lapsing-pilot careers, the median is 3
  CADET runs to `NOW TRY NORMAL`, and 27 of 30 careers get there in 8
  runs (observed, `probe_careers`).
- **While they last, the rookie shields work.** The lapsing pilot ends
  4 of 77 rookie runs in sector 1, and its median run rises from 80 to
  129 s (observed).

## What gets in the way

1. **The rookie shields postpone the cliff and leave a best set with
   help.** A scratch career probe ran 30 pilots, 8 full runs each, on
   `probe_careers`' seeds. At lapse 0.6, runs end in sector 1 in 4 of
   77 shielded runs, then in 89 of 163 runs after the rookie days, about
   two runs in. The median score falls from 31 750 to 10 000. The median
   first unshielded run scores 6 850 against a median rookie best of
   128 250, and 8 of 30 careers beat that best within three runs. Lapse
   0.4 gives the same pattern. For the player, the first two NORMAL runs
   play a forgiving game and the third plays the old one, measured
   against a record the forgiving game set. Its game over says
   `MISSED BY` a margin out of reach, and two quick deaths bring
   `TRY CADET`, which sends a graduate back. The plan foresaw the
   inflated best. These figures add how steep the step is and how long
   the best stands. Bots do not learn and people do, so for people the
   drop is smaller. *Craft; observed (bots), inferred (people).*
2. **`SHIELD GONE` sits where you fly, in the colour of your shots.**
   The label is fixed at field y 154 to 168, inside the band between the
   ship's ceiling (140) and the QUICK line (200) that the chain rewards.
   Flown there, the ship cuts the word (`SHIEL_ GONE`). On a busy field
   the gold letters weave between turrets and the gold-edged player
   bolts, while a red `X1` callout sits on the ship and a banner is up
   (observed, frames `critic-break-000` to `066`). Nothing is hidden, so
   this is clutter, not a defect, but the message comes in the busiest
   place just when bullets matter most. In a calm field it reads cleanly.
   *Craft; observed (frames), inferred (attention).*
3. **`CHAIN NEVER WAITS` explains a rule by a contrast the player may
   never have met.** The chip starts on NORMAL for a new pilot
   (observed, `ready-rookie`), so a newcomer may never see CADET's
   waiting gauge. In a scripted first run the hint came 2.5 s in, at
   chain 5 (observed). To a graduate it is a fair warning; to a
   first-timer it is a negative about a gauge it has barely seen.
   *Craft; observed (timing), inferred (understanding).*

Smaller items:

- **The nudge is faint where it matters.** The sound lasts 40 ms at
  -22.1 dB RMS, among the quietest effects (`pause` -14.3) (observed).
  Upright, the lit words are about 8 CSS px below the moat, likely under
  the thumb, and on game over they turn the same gold as `GAME OVER`.
  *Craft; inferred.*
- **The rookie labels say "on" and "over", not what changes.**
  `ROOKIE SHIELD ON` is singular, though every ship in sectors 1 and 2
  is shielded, and `ROOKIE DAYS OVER` does not say the shields stop
  (observed). *Taste.*
- **A shield break stacks cues**: the shatter, the shake, the label, the
  `X1` callout and two sounds, in one 3-step freeze (observed). One big
  event or a pile? *Inferred.*

## Since last time

1. **`SHIELD GONE` hid the ship**: resolved; the cost moved to item 2,
   now clutter rather than hiding.
2. **The step to NORMAL gated more than eased**: the gate is eased. The
   wall is postponed: after the rookie days, 55 % of the lapsing pilot's
   runs still end in sector 1 (item 1).
3. **The moat ate the instruction**: resolved; the new feedback is faint.
4. **The pause named the oldest four**: resolved.
5. **The launch shield was unexplained**: partly resolved. It is named
   on the title and at its end, but not in play.
6. **A faint shatter outside CADET**: resolved in size, freeze and
   shake; the feel is a human check.

Read new against old, round seven is better on 1, 3, 4 and 6 and mixed
on 2. Read old against new, round six had no inflated rookie best and no
gold text in the flying band, but it hid the ship. Better both ways.

## Questions for the team

- What should a new pilot's first unshielded NORMAL run feel like?
- Should a run with rookie shields set the NORMAL best that later runs
  are measured against?
- Who is `CHAIN NEVER WAITS` for: the CADET graduate, the first-time
  NORMAL pilot, or both?
- Where should the player's eyes be in the second after a shield breaks?
- On an upright phone, where is the thumb when the nudge lights the
  words?

## Human check

1. **Phone, a rookie NORMAL run: fly just above the QUICK line through a
   busy wave and take a shield hit.** Do the gold letters read as a
   message or as clutter? A hit in the next second that you blame on the
   text raises item 2.
2. **A newcomer starting in NORMAL**: after `CHAIN NEVER WAITS`, ask what
   it means. A blank or wrong answer raises item 3.
3. **The same newcomer, runs 1 to 5**: where does each run end, did they
   notice the shields go, and how did the first unshielded run feel?
   Quitting or going back to CADET after two sector 1 deaths raises item
   1 and could move the verdict to Not yet. A steady climb lowers it.
4. **Upright phone, game over: tap beside the chip five times with the
   thumb.** Neither the gold seen nor the blip heard means the nudge is
   not feedback.
5. **Ears and hands, a shield break**: one event or a pile?

## How this was made

Before any plan: the README entry, all 222 screens (`shots.sh`),
`probe_metrics` on seeds 1 to 20 with and without the launch shield,
and `probe_careers`. In an archive of a14050e: a scratch career probe
(30 pilots, 8 full runs, lapse 0.6 and 0.4) and a `critic_frames` test
(input response, a rookie shield break on a busy field, the nudges, a
scripted rookie first run), plus `sound_probe.sh`. Afterwards: the
round six critique, the round seven plan and summary, and the label,
hint, tip and nudge code. Not observed: hands, ears, a real phone, a
browser. Touch and display latency come on top of the one step
measured. The bots do not learn, so the career figures measure the
rules, not people.
