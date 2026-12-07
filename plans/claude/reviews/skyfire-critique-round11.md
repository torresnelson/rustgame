# Skyfire: critique (round eleven, 99d5dd7)

**Aim**: give the pilot a ship before act two's attrition point, say on
the hangar wall how to start and how each shut bay opens, tell each
lap's new rule when it starts to matter, and let the fighter leave the
rail.
**Verdict**: Recommended. The hangar and the lap news now do what they
say, but the newcomer still dies at the same door, and the earlier ship
mostly helps pilots who were already getting through.

## What lands

- **A shut bay explains itself.** A tap on DAILY swaps the goal for
  `TO OPEN DAILY: / SECTOR 4 AT NORMAL` at scale 2 (21 CSS px upright)
  and lights the bay's own lines gold. The caption is up at step 118
  and gone at 121 (observed, `hangar-shut-tapped`, scratch frames, both
  layouts).
- **The later wall says how to start.** `TAP LAUNCH OR SPACE` is
  always under LAUNCH, on 1 s and off 0.5 s, well under 3 flashes a
  second. Upright, the plate now ends at row 437 and the call fills
  rows 445 to 458, so no frame cuts it (observed, zoomed crops).
- **A locked heat looks shut**: dim LAUNCH, grey edge, no flame, no
  call (observed, `hangar-locked-heat`).
- **The lap news comes at its moment.** `REVENGE FIRE` sits on lap 2's
  first title, shown at a wait of 0, and the first revenge bullet comes
  a median 2.9 s later. `BOSSES MK II` waits for the first WARNING
  (40.8 s). `qa_banner_timing` passes with a reading wait of 0 and of
  120; in round ten it failed at 0 (observed, 30 seeds,
  `qa_lap_twists`).
- **The fighter leaves.** The rail drops under the ship and is off the
  field by step 18 (observed, frames every 3 steps).
- **Careful pilots now see EXTRA SHIP.** The safe bot earns 55 ships in
  200 lap 1s, against 25 before (observed).

## What gets in the way

1. **The newcomer still dies at the same door, and practice does not
   move it.** With rookie shields, the lapsing bot (0.6) ends 45 of the
   79 runs that reach sector 4 there (57 %; round ten 59 %). It clears
   lap 1 in 4 runs of 200. Of those 45 deaths in sector 4, 22 came
   after the earlier extra ship had been earned, so the ship arrived
   and still ran out. Up the skill ladder, at lapse 0.4, clears rise to
   31, yet sector 4 is still the most common place for a run to end
   (56 of 169 failed runs): getting better shows as the odd win, not as
   runs that end deeper. The cause: act two opens just as the rookie
   shields stop, so each ship goes from two hits to one and the margin
   halves when the fights harden. A score-earned ship cannot cover
   that, since the newcomer's median run scores 46 050. The plan's "in
   reach before act two's opening" holds for the practised bots
   (greedy lap 1 ships 89 -> 103), not for the newcomer. *Craft;
   observed (bots), inferred (people).*
2. **Space does not launch after a click on a bay.** A mouse click on
   shut DAILY moves the focus there. After the caption fades, Space
   rattles DAILY again (`nudge`) and does not launch, while the call
   below still says `TAP LAUNCH OR SPACE`. After opening a bay and
   pressing Back, Space opens the bay again (observed, scratch test,
   both layouts). In that state the instruction on screen is wrong.
   *Defect for `game-tester`; observed. It affects desktop players who
   mix mouse and keys.*
3. **The new words share the plate with the first wave.** The news
   adds a second line at the busiest point of the game. In the shots,
   drones cross `WARNING` and a blast covers `SHIELDS`; in the probe,
   151 of 1 133 fight banners had words crossed (13 %; round ten 156
   of 1 178). *Craft; observed (frames,
   probe). Whether it can be read in motion is inferred.*
4. **A tap during a light-up is swallowed in silence.** A tap on LAUNCH
   while a bay lights up only skips the light-up. It plays no sound and
   does not launch; the next tap does (observed). A key at the same
   moment launches at once. It happens only on visits that light
   something, which are the visits of a pilot who is improving. *Craft; observed.*
Smaller (observed): a locked heat shows `WIN AT NORMAL` twice, as the
pinned goal and under the chip; upright, the call's outline reaches the
canvas's last row.

## Since last time

Same seeds and probes as round ten (200 seeds; banner probe at 30).
The plan's own numbers match mine.

1. **Newcomer's wall**: unchanged for the newcomer (rookie 0.6 sector 4
   ends 59 -> 57 %, act two's opening 62 -> 56 %, clears 3 -> 4);
   greedy wins 58 -> 62, safe 49 -> 54.
2. **The later tap rule**: still differs from the first visit, but now
   said on screen.
3. **Lap 2's news queue** and **the frame cutting the call**: fixed.
4. **Upright small print**: bay values, medal lines and keys now 21.3
   CSS px; the shutter lines stay small by choice, covered by the
   caption.
5. **Smaller**: locked LAUNCH and the launch cut, both fixed.

New against old: an honest wall, news on time and a take-off, for an
unchanged newcomer curve. Old against new: nothing old is better. New
wins in both orders.

## Questions for the team

- What should a pilot who loses three runs in a row in act two's
  opening try differently on the fourth, and where does the game tell
  them?
- When the rookie shields stop, how should the player learn that the
  rule has changed?
- After a mouse click on a bay, which thing should Space act on?

## Human check

1. **A newcomer, five NORMAL runs with rookie shields.** Note where
   each run ends and when EXTRA SHIP appears. If the runs keep ending
   in act two's opening and the player stops wanting another go, the
   verdict moves to Not yet. If any run goes deeper, item 1 drops.
2. **Desktop.** Click shut DAILY, read the caption, then press Space.
   If the player expected a launch and is puzzled, item 2 is confirmed
   as felt.
3. **Lap 2's start on a phone.** Can you read `REVENGE FIRE` while the
   first wave crosses the plate, before the first revenge bullet? If
   not, item 3 rises.
4. **The launch with sound on.** Does the rail's fall with the `start`
   sound read as a take-off, or pass unnoticed? Taste; it moves no
   ranked item.
5. **A return visit with a light-up, phone upright.** Tap LAUNCH
   straight away. Does the silent first tap feel like a dropped input?

## How this was made

First contact: the README entry, every `shots.sh` screen in both
layouts with zoomed crops, and a scratch test (call blink, shut-bay
caption, light-up taps, rail frames, Space after a bay click). Probes:
`probe_metrics` at 200 seeds (NORMAL, rookie, CADET, rookie lapses 0.2
to 0.6), `probe_careers`, `qa_banner_timing` (waits 0 and 120),
`qa_lap_twists`, `sound_probe`, against my round ten logs. Then the
round eleven plan, summary and UI spec.

Not observed: hands, ears, a real phone, a browser, the music. Bots do
not learn, so these figures measure the rules, not people.
