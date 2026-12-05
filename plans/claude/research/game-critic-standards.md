# What concrete, citable standards can `game-critic` apply?

Companion to `plans/claude/research/game-critic.md` (method and
principles; not repeated here). Researched 2026-12-04/05. Scope: small
8-bit arcade and puzzle games, keys and touch, desktop and phone
browsers, 60 Hz fixed step (`crates/rocks-core/src/lib.rs:5`: "All
speeds are per 1/60 s step"). 1 frame = 16.7 ms.

**Answer**: Several criteria have hard, published numbers: touch targets
(WCAG 24 / 44 CSS px, Apple 44 pt, Google 48 dp, about 9 mm), contrast
(4.5:1 standard, 3:1 large, 7:1 high-contrast mode), minimum text
(Xbox XAG 101 gives mobile sizes per DPI), console/portable loudness
(-24 / -18 LUFS, -1 dBTP), and response time (0.1 s feels instant; good
60 fps games answer in 3 to 4 frames, display included). Feel
conventions (coyote time, acceleration, hit-stop) have real examples
in shipped source code but no standard. Genre excellence and critique
practice are judgement, best framed as questions. The LLM-judge
literature gives four practices that transfer directly: evidence before
verdict, swapped-order pairwise comparison with ties on disagreement,
length caps, and separate passes so one judgement does not anchor the
next. One correction to the agent file: "no essential precise timing"
is not a Game Accessibility Guidelines Basic item.

## 1. Game feel

- **Swink's six components**: input, response, context, polish,
  metaphor, rules [1][2]. Confirmed (list); his chapters "How to
  Measure Feel" and "Four Metrics for Feel" were not readable here
  (gap). How a critic can assess each (our synthesis, not Swink's):
  - *input*: what device, how many buttons, analogue or digital; for
    touch, where the thumbs rest and what they cover;
  - *response*: frames from input to first visible change; frames to
    top speed and to stop;
  - *context*: does the space (walls, gaps, enemy spacing) give the
    motion meaning and choices;
  - *polish*: does every action have sound, animation, particles that
    start on the same frame as the action;
  - *metaphor*: does the motion match what the sprite claims to be
    (a tank turning like a hovercraft is a mismatch);
  - *rules*: do the rules make the motion matter (score, risk).
- **Latency thresholds**:
  - 0.1 s "is about the limit for having the user feel that the system
    is reacting instantaneously" (Nielsen 1993, after Miller 1968 and
    Card et al. 1991) [3]. Confirmed. = 6 frames.
  - West measured button-to-screen with a 60 fps camera: 60 fps games
    at 3 to 4 frames (50 to 67 ms), which he calls very good; 60 fps
    games should not exceed 4; 30 fps games 6 to 8 frames at best; 10
    frames "can be too long"; inconsistent latency across moves is a
    bug [4]. Confirmed (2008; includes display lag after his
    correction).
  - Touch: users told apart 1 ms from 6 ms when dragging (Ng et al.
    2012); tapping thresholds reported around 24 ms, and in one
    condition 1 vs 64 ms on "land-on" was not distinguished (Jota et al.
    2013); commercial touch end-to-end latency was 65 to 120 ms
    (Ng et al. 2014) [5][6]. Likely (secondary summaries; the papers'
    full text was not readable). Reading: taps tolerate tens of ms;
    dragged objects visibly trail the finger at any latency.
- **Movement conventions** (one shipped reference, not norms):
  Celeste's public `Player.cs` [7], confirmed from source: coyote time
  `JumpGraceTime = 0.1f` (6 frames); variable jump hold `VarJumpTime =
  .2f`; `RunAccel = 1000` to `MaxRun = 90` px/s, so top speed in about
  0.09 s (5 to 6 frames); `AirMult = .65` (less control in the air);
  half gravity near the jump peak while jump is held. Thorson's 2020
  thread lists coyote time, jump buffering ("a few frames", no number),
  corner correction, and wall jumps from 2 px on a 320x180 screen [8].
  Typical jump-buffer values: unverified.
- **Hit-stop**: Sakurai caps freeze time "regardless of how much
  damage" and eases into the hurt pose over 4 frames [9] (likely, fan
  translation). Smash Melee hitlag = floor(d/3 + 3) frames, cap 20 (8
  frames at 15 % damage); Ultimate floor(d x 0.65 + 6), cap 30 [10]
  (likely, community wiki from frame data). Arcade-shooter values
  (10 to 20 ms freeze, 6 px kick) remain unverified
  (`plans/claude/research/skyfire-shmup-design.md`, section 6).
- **Juice has an optimum**: four builds of one game with none, medium,
  high and extreme effects; none and extreme both lowered play time,
  experience, motivation and performance (Kao 2020) [11]. Likely
  (abstract and summaries). Critic question: does feedback ever hide
  the play (shake over bullets, particles over the hitbox)?
- **Words**: no authoritative definitions of "floaty", "heavy",
  "responsive" were found (gap). Working definitions for the critic,
  each tied to a measurable proxy: *responsive* = few frames to first
  motion and to top speed, consistent across actions; *floaty* = long
  airtime or slow fall relative to jump height, weak air deceleration;
  *heavy* = long ramp-up and ramp-down, high gravity, momentum the
  player must plan around. Heavy is a choice, sluggish is a defect: ask
  whether the weight fits the metaphor.

## 2. Readability on small screens

- **Touch targets**: WCAG 2.5.8 (AA) 24 x 24 CSS px, or spacing so
  24 px circles do not overlap; 2.5.5 (AAA) 44 x 44 CSS px [12];
  Apple 44 x 44 pt [13]; Material 48 x 48 dp with 8 dp gaps, about
  9 mm, Google range 7 to 10 mm [14]. Confirmed. The CSS px is an
  angle (about 0.0213 degrees), not a length [12].
- **Text size**: XAG 101 minimum default body height (lowest descender
  to highest ascender): console 26 px at 1080p; PC 18 px at 1080p;
  mobile 18 px at 100 DPI, 36 at 200, 72 at 400, linear [15].
  Confirmed (archived page dated 2026-11-13). 18 px at 100 DPI =
  4.6 mm body height (derived), about 29 CSS px on a 163 pt/inch
  phone (derived). Apple's 17 pt body and 11 pt minimum [13] are much
  smaller: conflict, see Gaps. Glyph text inside icons must meet the
  same minimum [15].
- **Contrast**: XAG 102: 4.5:1 standard text and important visual
  elements, 3:1 large text and large elements, 7:1 in a high-contrast
  mode; measure against the lowest-contrast part of a busy background
  [16]. Confirmed. WCAG 1.4.3 / 1.4.11 use the same 4.5:1 and 3:1
  (not re-fetched this session).
- **Colour vision**: red-green deficiency affects about 8 % of men and
  0.4 % of women of European descent, 4 to 6.5 % of Chinese and
  Japanese men [17]. Confirmed (peer-reviewed review). XAG 102 warns
  against red/green for key elements, recommends outlines (white
  outer, black inner) and colour choice [16]; GAG Basic: no essential
  information "conveyed by a fixed colour alone" [18]. Repo practice for
  bullets (bright core, dark border, red/pink/purple) is in
  `skyfire-shmup-design.md` section 4.
- **At a glance** (critic checks, our synthesis): friend, foe, pickup
  and hazard differ in silhouette, not only hue; the player sprite is
  findable in under a second in a busy frame; hitbox is no larger than
  the sprite reads.

## 3. Accessibility for small games

- **GAG Basic** (28 unique items, fetched 2026-12-04) [18]. Relevant to
  arcade games: large, well-spaced virtual controls; adjustable game
  speed; remappable controls; controls as simple as possible; UI
  reachable with the gameplay input; avoid flicker and repetitive
  patterns; readable default font size; high contrast text/UI; no
  essential information by colour alone or by sound alone; separate
  volume for effects and music; start without menu layers; settings
  remembered; a wide choice of difficulty levels. Timing, holding
  buttons and quick-time events are not in Basic.
- **XAG v3.2** (2023-06-08; docs moved to docs.xbox.com) [19]:
  relevant are 101 Text, 102 Contrast, 103 Additional cues, 105 Audio,
  107 Input, 108 Difficulty, 109 Object clarity, 110 Haptics, 116 Time
  limits, 117 Visual distractions and motion, 118 Photosensitivity.
  AbleGamers' APX patterns ("Clear Text", "Distinguish This From
  That") are linked from XAG 101 [15].
- **Checks without a human**:
  - text: measure glyph cell height in a phone-layout screenshot,
    convert to mm with the target DPI;
  - contrast: compute WCAG ratios from palette RGB for text, player,
    bullets and hazards against their darkest and lightest backgrounds;
  - colour: run screenshots through a CVD simulation (XAG lists Color
    Oracle [16]) and check every category stays distinct;
  - flashes: count large luminance flips per second across a frame
    sequence (WCAG 2.3.1 uses three per second; not re-fetched);
  - sound-only cues: list each event whose only signal is audio;
  - targets: read button rects from the layout or `crates/touch` and
    compare with 44 / 48 CSS px.

## 4. Sound and music

- **Loudness norms**: Sony ASWG-R001 as reported: console -24 LUFS
  +-2 LU, portable -18 +-2, true peak -1 dBTP, loudness range up to
  20 LU, measured over at least 30 minutes; GANG IESD suggests -16 for
  handheld [20][21]. Likely (consistent secondary sources; ASWG itself
  is on a closed portal). For a phone-first browser game, -18 to -16
  LUFS integrated over a representative run is the defensible target.
- **Small speakers**: phone speakers roll off steeply in the bass
  (one guide: below about 500 Hz); bass is heard through its overtones
  ("missing fundamental"); mixes are checked on device and in mono
  [22]. Unverified as a number (device spread is large). Proxy: share
  of energy above 300 Hz and above 500 Hz for each song and for the
  effects; a theme whose melody sits below 300 Hz is inferred lost on
  phones.
- **What listeners judge** (critic questions; no single standard
  found): can every gameplay effect be heard over the music (masking,
  same band, same moment); does loudness jump between songs, screens
  and effects; does a loop announce its seam or wear thin over a long
  run; are harsh highs (2 to 5 kHz) sustained (fatigue); is music
  below effects (repo rule: music around half the loudness of effects,
  `.claude/skills/rustgame-music-compose/SKILL.md:50`); can sound be
  turned off separately (GAG Basic [18]).

## 5. Genre questions (framing, not templates)

- **Shooters**: can a player read every threat in a busy frame; does
  scoring pay risk (chain, proximity, speed); is a death always
  explicable? Sources and numbers in `skyfire-shmup-design.md`.
- **Maze**: do the chasers have readable, distinct behaviours the
  player can learn and exploit; is there a rhythm of pressure and
  relief? Pac-Man's ghosts alternate scatter and chase on timers, with
  forced reversals at mode changes, producing Iwatani's "wave" [23].
  Likely.
- **Runners**: is the single action easy and repeated under rising
  speed; is the next obstacle readable at top speed? Canabalt
  generates buildings from the runner's speed and ties jump to hold
  time; "what you have to do is very easy, but you have to do it loads
  of times" [24]. Likely.
- **Falling-block / puzzle**: is the randomness fair (7-bag deals each
  piece once per bag [25]); does lock delay leave time to finish a
  move; is failure the player's fault? Likely.
- **Pinball**: is there flow (shots that feed back to the flippers),
  do the rules give the shots meaning [26]? Unverified beyond designer
  interviews.
- **Driving**: does catch-up keep races close without making good
  driving pointless; can the player feel the speed? Rubber-band design
  works best invisible, and players resent visible intent [27].
  Unverified (essays).
- **Sports** (pong, kick, hoops, pitch): no expert source gathered
  (gap). Questions: does the AI make human-plausible errors; does the
  player control the angle or power of every shot?

## 6. Critique practice

- **Lerman CRP** [28], confirmed: roles of artist, responders,
  facilitator. (1) statements of meaning: what was meaningful,
  striking; (2) artist asks questions; (3) responders ask neutral
  questions, "neutral when they do not have an opinion couched in
  them"; (4) permissioned opinions: "I have an opinion about ____,
  would you like to hear it?", and the artist may say no. Responders
  turn an opinion into a neutral question first (Lerman and Borstel,
  via [29]); example: "What was your intention with the poem's last
  stanza?" not "Why did your poem end so abruptly?" [29]. Game form:
  "What should the player feel when the tempo rises?" not "Why is the
  music so loud?"
- **Pixar notes**: Braintrust notes surface "the true causes of
  problems", not "a specific remedy"; any fix offered is illustration;
  "a good note is specific"; the Braintrust has no authority [30].
  Likely.
- **Design-school crits**: desk crit (one to one, during the work)
  vs pin-up or jury (public, formal); public juries are reported as
  gruelling and humiliating, and non-evaluative interim pin-ups are a
  documented alternative [31]. Likely.
- **Rubric vs holistic**: the evidence on which is more reliable is
  "inconclusive" [32]. Likely. Practice: a checklist for the
  measurable items (sections 2 to 4), a holistic label for the verdict.

## 7. AI-judge bias

- Position: GPT-4 kept its verdict on 65 % of swapped pairs; fix by
  judging twice with the order swapped and calling a tie on
  disagreement; few-shot examples raised consistency to 77.5 % [33].
  Balanced position calibration and evidence-before-score (MEC) also
  reduce it [34]. Confirmed.
- Verbosity: padding with repeated list items fooled weaker judges
  91 % of the time [33]; length control raises agreement with human
  rankings [35]. Confirmed.
- Self-preference: models recognise their own text and self-preference
  rises with self-recognition [36]; Zheng's self-enhancement result is
  "inconclusive" [33]. Confirmed.
- Anchoring: rating several aspects in one output lets earlier
  ratings sway later ones; judges also favour familiar text and round
  numbers [37]. 12 bias types quantified in [38]. Confirmed (abstracts).
- Reference first: having the judge produce its own answer before
  grading cut wrong verdicts from 70 % to 15 % on maths [33].

## 8. Comparing versions

No published practice was found (gap). Synthesis from the above: re-run
the same probes, seeds, screenshot positions and frame sequences as
last time; re-measure the same feel numbers (frames to response, frames
to top speed) the way West measured, so a change is a measured delta
[4]; write "since last time" as what the player now meets, gains or
loses (MDA from the aesthetic side); write first impressions of the new
build before re-reading the old critique (anchoring [37]); compare old
and new twice in swapped order and call a tie if the verdict flips
[33]; flag any regression of feel as a defect for `game-tester`.

## For rustgame

- Correct `.claude/agents/game-critic.md` Method 4 ("no essential
  precise timing without slack" is not GAG Basic): either cite XAG 116
  (Time limits) and XAG 108 (Difficulty) for it, or replace it with GAG
  Basic "adjustable game speed" and "wide choice of difficulty".
- The critic should measure, not prescribe: numbers here are what it
  checks against; fixes go to `game-designer`.

## For the skills

Three proposed skills; each line is a check the critic runs.

**critic-evidence** (gather before judging)
- [ ] README entry only; no plan yet.
- [ ] Shots in both layouts at phone size; one frame sequence (every
      2 to 4 steps) of the core action, one of a death, one of a hit.
- [ ] Frames from input to first visible change, to top speed, to
      stop, for each action; note any action slower than the others.
- [ ] Glyph body height in px -> mm at the target DPI (XAG 101 mobile:
      18 px at 100 DPI = 4.6 mm).
- [ ] Touch rects vs 24 / 44 CSS px (WCAG), 48 dp (Material).
- [ ] WCAG contrast of text, player, bullets, hazards vs their
      backgrounds (4.5:1, 3:1 large, 7:1 high-contrast mode).
- [ ] CVD simulation of a busy frame; categories still distinct.
- [ ] Flash count per second in the frame sequence (3 per second).
- [ ] Integrated LUFS and true peak per song and for effects (aim -18
      to -16 LUFS, -1 dBTP); energy share above 300 and 500 Hz.
- [ ] Bots: run length and cause of end, same seeds as last time.
- [ ] Everything labelled observed or inferred as it is recorded.

**critic-lenses** (questions to ask of the evidence)
- [ ] Swink six: input, response, context, polish, metaphor, rules.
- [ ] Responsive, floaty or heavy: which, from which number, and does
      it fit the metaphor.
- [ ] Juice: does any effect hide play (Kao: too much hurts).
- [ ] Glance test: friend, foe, pickup, hazard by silhouette; player
      found in under a second.
- [ ] GAG Basic items that apply (section 3), each pass, fail or n/a.
- [ ] Sound: masking of gameplay cues, loudness jumps, loop seams,
      music below effects, separate mute.
- [ ] Genre questions (section 5) for this game's genre only.
- [ ] Rules vs promise: does scoring reward what the title says.

**critic-writing** (form and bias control)
- [ ] First impressions written before the plan and the old critique.
- [ ] Order: what lands -> what gets in the way -> questions -> human
      check (Lerman steps 1 to 4).
- [ ] Each problem: evidence first, then diagnosis in player terms,
      no remedy; tag defect, craft or taste.
- [ ] Questions are neutral (no opinion couched in them).
- [ ] Version compare: judge old vs new twice in swapped order; tie
      if the verdict flips; report only measured or seen deltas.
- [ ] Separate passes per lens; do not rate all aspects in one breath.
- [ ] Ignore which agent or model wrote the work.
- [ ] 800 to 1,200 words; cut anything that repeats a table.
- [ ] Verdict label last, after the evidence.

## Gaps

- Swink's "Four Metrics for Feel" not read; Jota 2013 and Ng 2012/2014
  numbers from secondary summaries (read the ACM papers).
- Text size conflict: XAG mobile (4.6 mm body height) vs Apple 11 to
  17 pt; XAG is stricter. Apple figures came from a mirror, not
  developer.apple.com (which returned no text).
- ASWG-R001 not seen directly; phone speaker cutoff has no measured
  source here; no study on loop fatigue found.
- Jump-buffer and arcade hit-stop values, sports-game and pinball
  analyses, and version-comparison practice: no primary source.

## Sources

1. Swink, *Game Feel*, Morgan Kaufmann 2008. https://shop.elsevier.com/books/game-feel/swink/9780123743282
2. "Game Feel - The Secret Ingredient" (feature summary), Game Developer, 2007-11-23. https://www.gamedeveloper.com/game-platforms/feature-game-feel---the-secret-ingredient-
3. Nielsen, "Response Times: The 3 Important Limits", 1993. https://www.nngroup.com/articles/response-times-3-important-limits/
4. West, "Measuring Responsiveness in Video Games", 2008-07-16. https://www.gamedeveloper.com/design/measuring-responsiveness-in-video-games
5. Jota, Ng, Dietz, Wigdor, "How fast is fast enough?", CHI 2013. https://doi.org/10.1145/2470654.2481317
6. Annett et al., GI 2014 (summary of Ng 2012, Jota 2013); Ng et al., CHI 2014. https://sites.ualberta.ca/~wfb/publications/C-2014-GI-Latency.pdf ; https://doi.org/10.1145/2556288.2557037
7. Celeste `Player.cs`, lines 23-51. https://github.com/NoelFB/Celeste/blob/master/Source/Player/Player.cs
8. Thorson thread, 2020-03-13. https://threadreaderapp.com/thread/1238338574220546049.html
9. Sakurai, "Thinking About Hitstop", Famitsu vol. 490 (translation). https://sourcegaming.info/2015/11/11/thoughts-on-hitstop-sakurais-famitsu-column-vol-490-1/
10. SmashWiki, "Hitlag". https://www.ssbwiki.com/Hitlag
11. Kao, "The effects of juiciness in an action RPG", Entertainment Computing 34, 2020. https://doi.org/10.1016/j.entcom.2020.100359
12. W3C, Understanding SC 2.5.8 Target Size (Minimum). https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
13. Apple, design tips (44 pt); HIG mirror (17/11 pt). https://developer.apple.com/design/tips ; https://unpkg.com/apple-hig-mcp@1.1.3/content/accessibility.md
14. Google, "Touch target size". https://support.google.com/accessibility/android/answer/7101858
15. XAG 101 Text display (archived 2026-11-13). https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101
16. XAG 102 Contrast. https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/102
17. Birch, "Worldwide prevalence of red-green color deficiency", JOSA A 2012. https://pubmed.ncbi.nlm.nih.gov/22472762/
18. Game Accessibility Guidelines, Basic. https://gameaccessibilityguidelines.com/basic/
19. XAG overview, v3.2. https://docs.xbox.com/build/game-principles/accessibility/xbox-accessibility-guidelines ; https://learn.microsoft.com/en-us/gaming/accessibility/guidelines
20. Audiokinetic, "Mastering a game with Wwise, part 1", 2024. https://audiokinetic.com/en/mastering-a-game-with-wwise-part1
21. Interview with Sony's Garry Taylor, 2012; GANG IESD Mix Ref Levels. https://designingsound.org/2012/07/30/video-games-and-loudness-standards-interview-with-sonys-garry-taylor/ ; https://www.audiogang.org/wp-content/uploads/2015/04/IESD-Mix-Ref-Levels-v03.02.pdf
22. LANDR, "How to make bass audible on phone speakers". https://blog.landr.com/make-bass-audible-phone-speakers
23. Pittman, "The Pac-Man Dossier". https://www.gamedeveloper.com/design/the-pac-man-dossier
24. "Lessons from a master: Adam Saltsman"; Canabalt. https://www.gamedeveloper.com/design/lessons-from-a-master-adam-saltsman ; https://en.wikipedia.org/wiki/Canabalt
25. Tetris Wiki, "Guideline". https://tetris.fandom.com/wiki/Guideline
26. Game Informer, Stern interview, 2014-08-01. https://gameinformer.com/b/features/archive/2014/08/01/behind-the-wizardry-our-interview-with-stern-pinball
27. "More than meets the eye: dynamic difficulty adjustment", Game Developer. https://gamedeveloper.com/design/more-than-meets-the-eye-the-secrets-of-dynamic-difficulty-adjustment
28. Lerman, Critical Response Process. https://lizlerman.com/critical-response-process
29. Purdue OWL, Lerman CRP. https://owl.purdue.edu/owl/subject_specific_writing/creative_writing/teachers/workshop_creative_writing_guide/liz_lerman_critical_response_process.html
30. Fast Company, "Getting to Frozen". https://fastcompany.com/3027544/getting-to-frozen-how-the-disney-braintrust-grew-up
31. Pratt faculty presentation, "Crit the Crit" (formats); OAA, "The jury is out" (jury practice). https://www.pratt.edu/wp-content/uploads/2022/07/Crit-the-Crit-FLC-Presentation.pdf ; https://oaa.on.ca/whats-on/news-and-insights/news-and-insights-detail/the-jury-is-out-rethinking-assessment-in-architectural-education
32. Frontiers in Education 2019, 10.3389/feduc.2019.00089. https://frontiersin.org/article/10.3389/feduc.2019.00089/full
33. Zheng et al., "Judging LLM-as-a-Judge", NeurIPS 2023. https://arxiv.org/abs/2306.05685
34. Wang et al., "Large Language Models are not Fair Evaluators", ACL 2024. https://aclanthology.org/2024.acl-long.511.pdf
35. Dubois et al., "Length-Controlled AlpacaEval", COLM 2024. https://arxiv.org/abs/2404.04475
36. Panickssery, Bowman, Feng, NeurIPS 2024. https://arxiv.org/abs/2404.13076
37. Stureborg, Alikaniotis, Suhara, 2024. https://arxiv.org/abs/2405.01724
38. Ye et al., "Justice or Prejudice?", ICLR 2025. https://arxiv.org/abs/2410.02736
