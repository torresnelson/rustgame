# Skyfire: critique

**Aim**: a vertical shooter you pick up in one tap, with a score chase
(chain, QUICK line, tally) and a roguelite run (items, routes, laps)
layered on top, driven by "Acid Drive", chip techno that speeds up
with the danger.
**Verdict**: Recommended. The shooting is quick, fair and clearly
drawn, but the stations hide the things that kill you, and the run's
many systems talk to a phone in text it can barely show.

## What lands

- **Instant controls.** On keys, moving, firing and stopping each
  change the state and the pixels on step 1. Top speed comes on step 1
  and stopping takes one step (observed, `critic_frames`).
- **Bullets that read on open sky.** The pink pellets have white cores
  and stay distinct in a deuteranopia simulation of a lap-5 frame.
  Gold "drop" enemies stay brighter than the red darts (observed).
  The 3 px hit core inside the 16 px ship is the small, fair hitbox
  the genre asks for (`research/skyfire-shmup-design.md` [2]).
- **Risk pays.** On 20 seeds the greedy bot scores 2.05 times the safe
  bot's points a minute and wins lap 1 in 9 runs (observed).
- **Restrained effects.** A bomb is one field flash, back to normal in
  6 steps, far under 3 flashes a second (observed, brightness curve).
- **A clean title.** The logo, tagline, prompt, best score and a
  four-line legend fit both layouts (observed, `portrait-ready`).
- **Cues stay above the music on a phone.** Above 300 Hz, the hit,
  explosion, player-hit and warning sounds sit 6 to 14 dB over the
  stage loops (observed, measured; the sound itself is inferred).

## What gets in the way

1. **The stations hide the threats.** In sector 1 the outpost hull
   covers 46 to 51 % of the field (observed, frames 600 to 657). On its
   grey plates:
   - the red dart body measures 1.1:1;
   - the pink bullet ring measures 1.8:1, and its white core 4.1:1;
   - the silver ship measures 2.2:1.

   On the refinery's copper plates, darts measure 1.3:1. The
   readability test (`enemy_bullets_and_pickups_stand_out_on_every_sky`)
   checks the skies only, not the hulls. My bot died to a dart over red
   plating. The research brief advises low-contrast, mid-tone
   backgrounds [1]. *Craft; observed (contrast), inferred (effect on
   play).*
2. **The run speaks in small text.** The tally, the route cards, the
   game over box (about eleven lines) and the hints are at text scale
   1. On a phone that is 10.7 CSS px capitals upright and 8.1 sideways:
   under Apple's 11 pt and about a third of the Xbox guideline's
   29 px. The game layers chain, QUICK, danger, scrap, pods, routes,
   laps, heats and medals (the README entry alone is 830 words), so the
   reasons to play again risk going unread. *Craft; observed (sizes),
   inferred (comprehension).*
3. **On touch, the ship trails a fast finger.** Dragging is capped at
   4 px a step:
   - a 40 px drag lands after 10 steps (0.17 s);
   - a 120 px flick takes about 0.5 s;
   - keys move at 2.5 px a step, with no lag.

   The scoring pushes touch players upward, into revenge fire (QA's
   D1). *Craft; observed (steps), inferred (feel).*
4. **No easier way in.** The random bot loses a ship at 14 s and its
   run at 56 s. HEAT only goes up, and there is no speed or assist
   option. Time pressure is the challenge here, so this fails the Game
   Accessibility Guidelines basic tier and Xbox guideline 108.
   *Craft; observed (bots), inferred (newcomers).*
5. **One switch for all sound.** Music and effects mute together. The
   boss's final loop (-15.9 dBFS RMS) is louder than the hit effect
   (-19.1). On a phone, the shot sits level with the music above
   300 Hz (-27.9 against -27.8). *Craft; observed (levels), inferred
   (masking).*
6. **The danger meter stops moving.** On seed 18 it reads 10 from
   sector 9 to sector 20, so for most of a winning run (median 21.7
   minutes) neither the meter nor the sky changes. The escalation that
   continues shows only on banners. *Craft; observed (probe).*
7. **The portrait multiplier cuts its frame.** `X3` and `X5` erase the
   strip's top and left lines (QA M1, still open). *Defect, for
   `game-tester`; observed.*

## Since last time

No rule has changed since the earlier reviews (14946f8 to 9525565).
The diff touches only the music, the music cues and the boss bar.
That review ran 240 seeds and I ran 20, so I do not compare the bot
figures. The mix table agrees with the music review that the boss is
heavier only off the phone: it loses 9.3 to 10.0 dB below 300 Hz,
against 6.9 to 7.4 for the stage. I have no measurement of the old
version, so neither reading order changes the verdict.

## Questions for the team

- When the ship flies over a station, what is the station to the
  player: terrain, cover or scenery?
- What should a first-time player understand by their first game over?
- Is the drag cap there to match the keys, or to keep dodging fair?
- In lap 3, what should the DANGER meter tell the player?
- Should a player be able to turn down the pods after a boss? The
  salvage leg has no time-out, and my bot sat at TAKE ONE for 60 s.
- Is a separate music volume a goal?

## Human check

1. **A phone, upright, sectors 1 to 3.** Watch darts and bullets over
   the grey and copper hulls. If something you did not see over a hull
   hits you more than once in three runs, item 1 makes it Not yet.
2. **Touch, the sector 2 boss.** Dodge with quick flicks. If the ship
   trails into hits you would dodge on keys, item 3 goes to the top.
3. **A phone speaker, the boss in its rage.** If you cannot hear the
   shot and the hit tick over the music, item 5 becomes urgent.
4. **A newcomer, three runs, no explanation.** Then ask what chain,
   QUICK and DANGER mean. If they cannot name two of the three, item 2
   is the main problem.
5. **A 20-minute run.** Does lap 3 feel more dangerous than lap 2 with
   the meter stuck at 10? Does the one stage loop tire you?

## How this was made

- **First contact:** I read the README entry only, then rendered all
  screens in both layouts from a scratch copy.
- **Frame test:** a scratch `critic_frames` test timed input to
  response for the keys, the bomb, the active button and a drag. It
  also captured frames of play, a hit, a death and a bot run to game
  over (sector 2).
- **Bots:** I ran `probe_metrics` on 20 seeds.
- **Measurements:** palette contrast; a deuteranopia simulation on
  three busy frames; the bomb's brightness curve; the hull's share of
  the field; `sound_probe` on the effects; `write_the_music` and
  `print_the_mix` for the music.
- **Context, read afterwards:** the plans, the summaries, the test
  reports and the earlier reviews.
- **Not observed:**
  - No hands, ears or real phone.
  - No browser session, and no QA hunts.
  - The touch figures are code steps only. A touch screen adds 65 to
    120 ms on top.
