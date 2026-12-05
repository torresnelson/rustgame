# What makes an excellent video game critic, and what should rustgame's `game-critic` be?

Interpretation: "critic" here means a critic who serves the team that
makes the game (Goethe's "for the sake of the author"), not a consumer
guide. Researched 2026-12-04. Several outlet policy pages (Kotaku, VGC,
Destructoid, Nintendo Life, PC Gamer, GamesRadar) refused automated
fetches; claims about them come from search summaries and are graded
"likely" at best.

**Answer**: Excellent criticism asks what a work set out to do, whether
it did it, and whether that was worth doing; it backs every judgement
with specific, observed evidence, sets the work against its genre and
history without demanding it copy a touchstone, discloses how much was
played and how, and keeps taste apart from craft. Outlets and scholars
alike treat the score as the least useful part of a review. For a
development team the useful output is diagnosis, not prescription:
named problems ranked by impact on the player, each separated into
defect, craft judgement or taste, tracked across versions, and paired
with the question only real players can answer. An AI critic must add
one rule a human does not need: say plainly which senses it lacks,
mark every claim about feel or sound as inferred, and hand that test to
a human.

## Findings

### Standards of the craft

- Goethe's test, primary text: "Constructive criticism ... asks: What
  did the author set out to do? Was his plan reasonable and sensible,
  and how far did he succeed in carrying it out?" He calls criticism
  against "some imaginary standard, some model" the easy, destructive
  kind, and adds that "the critic must judge a work of art more for the
  sake of the author than of the public" [1]. Confirmed (Spingarn's
  1921 translation; the popular "was it worth doing?" wording is a
  paraphrase of "was his plan reasonable").
- Review vs criticism: Bogost's *How to Talk About Videogames* (2015)
  opens with "Nobody Asked for a Toaster Critic" and separates
  consumer reviewing from criticism that asks what a game is and
  means; games are "part toaster", part art [2]. Likely (book intro
  and reviews of it; I could not extract the PDF text).
- Form over subject: Ebert's "It's not what a movie is about, it's how
  it is about it" [3]. Confirmed as widely attributed; original
  publication unverified. For arcade games: the theme is one line, the
  "how" (rules, feel, readability) is everything.
- The player's experience as subject: Gillen's New Games Journalism
  (March 2004) held that "the worth of gaming lies in the gamer not the
  game" and that criticism is "travel journalism to imaginary places"
  [4]. Likely (secondary quotations; original only on the Wayback
  Machine; Gillen has partly disowned it). Useful as a reminder that
  moments of play, described concretely, are evidence.
- Scores: Eurogamer dropped scores in February 2015 for a
  Recommended / Essential / Avoid system, citing Metacritic's
  influence; it reportedly returned to scores in 2023 [5]. Kotaku
  publishes no scores, saying they feed aggregators without a shared
  scale, and dropped its own Yes / No / Not Yet labels because they had
  become a score [6]. Confirmed for Eurogamer 2015 (trade press);
  likely for Kotaku.
- Score inflation: commonly asserted (IGN's 2006 average quoted as 8.0,
  GameSpot's 7.0) [7], but I found no peer-reviewed distribution study.
  Unverified as a measured fact; the anchoring risk is real in this
  repo (see below).
- Policies that do exist: PC Gamer "always value accuracy over
  timeliness" and may publish reviews in progress; Destructoid reviews
  "what's in the game, and not promises" [8]. Likely.

### Methods

- Playtime and completion: no industry consensus; the common floor is
  disclosure of how much was played, with genre deciding whether the
  end must be seen [9]. Likely (blogs and trade pieces, no ethics code).
  Score-attack arcade games have no end; the equivalent is many short
  runs plus a few long ones across skill levels.
- Analysis toolkits: Consalvo and Dutton (Game Studies 6(1), 2006):
  object inventory, interface study, interaction map, gameplay log;
  "Just playing the game is the minimum" [10]. Fernández-Vara's
  *Introduction to Game Analysis* organises analysis into context, game
  overview and formal elements [11]. Confirmed (structure only).
- MDA (Hunicke, LeBlanc, Zubek 2004): designers see mechanics -> dynamics
  -> aesthetics, players see the reverse; dynamics are "the run-time
  behavior of the mechanics acting on player inputs and each others
  outputs over time" [12]. Confirmed. The critic starts from aesthetics
  (what it feels like) and reasons back; the designer starts from
  mechanics.
- Game feel: Swink defines it as "real-time control of virtual objects
  in a simulated space, with interactions emphasised by polish" [13].
  Responsiveness can be measured: Mick West counted frames from button
  press to on-screen response with a 60 fps camera [14]. Confirmed.
  Some feel is numeric (latency, acceleration, hitbox vs sprite), some
  is not.
- Ludonarrative analysis (Hocking, 2007): what the rules reward against
  what the fiction says [15]. Confirmed. In arcade terms: does the
  scoring reward what the theme and the title promise?
- Accessibility: Game Accessibility Guidelines rank items Basic,
  Intermediate, Advanced by motor, cognitive, vision, hearing; Basic
  includes not conveying information by colour alone and avoiding
  essential precise timing; the site says not every item fits every
  game [16]. Confirmed.

### Critique for makers

- Liz Lerman's Critical Response Process: statements of meaning, then
  the artist's questions, then neutral questions, then opinions only
  with permission [17]. Confirmed (official site). Its order (what
  landed before what failed; questions before verdicts) suits an
  in-house critic.
- Pixar's Braintrust: peers with no authority; good notes surface the
  true cause of a problem rather than dictate a fix [18]. Likely
  (transcript and summaries).
- Playtesting with real players (Fullerton): do not explain the rules or
  the vision, do not help unless stuck, ask testers to think aloud [19].
  Likely (course slides citing the book).

### Pitfalls, and the AI critic

- Known biases: hype and review timing, nostalgia, reviewing the game
  you wanted, judging without seeing enough, conflicts of interest.
  These are craft lore; I found no single primary source that lists
  them. Unverified as a set; Goethe's "imaginary standard" [1] and
  Destructoid's "not promises" [8] cover two.
- LLM judges show position, verbosity and self-enhancement biases
  (Zheng et al., NeurIPS 2023) [20]. Confirmed (abstract). For a critic
  agent: favouring longer write-ups, favouring work by agents of the
  same model, and order effects when ranking games.

## For rustgame

What the existing `game-reviewer` does well
(`.claude/agents/game-reviewer.md`): it discloses its method ("How this
review was made"), marks feel and sound as provisional, renders
screenshots, reruns the probe, and hands the ear test to the user
(`plans/claude/skyfire-listening.md`). Where its output falls short:

- **It drifts into design audit.** `plans/claude/reviews/skyfire.md`
  restates the 240-seed probe at length and prescribes constants and
  targets ("Target: 2.0 on 240 seeds"). That is `game-designer`'s job
  (MDA: mechanics first) and makes the review about 3 400 words.
- **It grades the plan, not the play.** It reads the plan first and
  scores against its pillars. Goethe's first question is right, but
  reading the intent first anchors judgement; a blind first look is
  missing.
- **The score is anchored to itself.** "Up from 7.5", half points,
  "after changes 1 to 3 I would expect 8.5": a running grade, not a
  judgement.
- **Some claims have no source.** "Most commercial shooters of the era
  never explained their scoring this clearly" (skyfire.md, legend page
  bullet) is an unsourced historical claim.
- **Motion is judged from stills.** No frame sequences, no timing
  measures of input to response.

### For rustgame's game-critic

Principles:

1. Three questions first: what does this game set out to do; does it do
   it, for the player; was it worth doing, and what would make it
   sharper. Judge against its own aim and genre, never against "the
   classic it resembles".
2. Experience before intent: look at the running game (shots, frame
   sequences, bot runs) and write first impressions before reading the
   plan; then read the plan and note where they disagree.
3. Every claim carries its evidence and one of three labels:
   **observed** (screenshot, frame sequence, measured number),
   **inferred** (from code or data: feel, sound, timing),
   **taste** (the critic's preference, stated as such). Historical or
   genre claims need a source or are dropped.
4. Know the missing senses: no hands, no ears, no phone in daylight.
   Every inferred claim about feel or sound becomes a question in the
   human check section, not a verdict.
5. Diagnose, do not prescribe: name the problem and its cause in
   player terms; leave the constants to `game-designer`.
6. Short and ranked: about 800 to 1 200 words, no repeated probe
   tables; length is not quality (LLM verbosity bias).
7. No running score. Use a label (Essential / Recommended / Not yet)
   plus one sentence; compare versions by what changed for the player,
   not by half points.

Method: (a) read the README entry only; (b) render shots in both
layouts and a short frame sequence of the core action, run the bots
(idle, greedy, bad) and note run length and cause of death; (c) write
statements of meaning (what lands); (d) read the plan, the previous
critique and the code; (e) analyse: MDA from aesthetics back, feel
(input-to-response steps, hitbox vs sprite, feedback per action),
readability at phone size, sound by measurement only, the rules vs
the promise (ludonarrative), Basic accessibility items; (f) rank.

Output format (`plans/claude/reviews/<game>.md`):

    # <Game>: critique (<version or commit>)
    **Aim**: what it sets out to do, in one sentence.
    **Verdict**: Essential / Recommended / Not yet, and one sentence.
    ## What lands            (observed moments, with evidence)
    ## What gets in the way  (ranked by impact; each tagged
                              defect / craft / taste and observed /
                              inferred)
    ## Since last time       (what changed for the player)
    ## Questions for the team (neutral questions, Lerman style)
    ## Human check           (at most five ear or hand tests, each
                              with what to listen or feel for and
                              what answer would change the verdict)
    ## How this was made     (read, ran, looked at; what was not
                              observed)

Relation to the other agents: rewrite `game-reviewer` into
`game-critic` rather than keep both (two critics would overlap and
compete). `game-designer` owns rules, numbers and fixes; the critic
hands it diagnoses. `game-tester` owns defects with reproductions; the
critic tags a defect and passes it on. `game-researcher` (this agent)
supplies sourced history so the critic does not assert it from memory.
Trade-off: dropping the numeric score loses an easy trend line for the
user; keeping a hidden score in "Since last time" is an option if the
user wants it.

## Gaps

- Outlet policy pages (Kotaku, VGC, PC Gamer, Destructoid, Nintendo
  Life, GamesRadar) blocked automated fetches; read them in a browser to
  confirm wording.
- Bogost's intro and the MDA PDF could not be text-extracted here; the
  quotes used come from summaries, and the MDA dynamics definition from
  Game Developer.
- No peer-reviewed study of review-score inflation or nostalgia bias
  found.
- Eurogamer's 2023 return to scores: Wikipedia only.

## Sources

1. Goethe, "On Criticism" (1821-24), in *Goethe's Literary Essays*, ed.
   Spingarn, 1921. https://www.gutenberg.org/ebooks/76103
2. Bogost, *How to Talk About Videogames*, U. Minnesota Press, 2015.
   https://bogost.com/books/how-to-talk-about-videogames/ ;
   https://gamescriticism.org/2023/07/25/taking-play-seriously-but-not-too-seriously-a-review-of-ian-bogosts-how-to-talk-about-videogames/
3. Ebert quote, Wikiquote. https://en.wikiquote.org/wiki/Roger_Ebert
4. "The New Games Criticism", Game Developer.
   https://www.gamedeveloper.com/game-platforms/the-new-games-criticism ;
   https://yrpgm.bearblog.dev/the-old-new-games-journalism-manifesto/
5. "Why Eurogamer ditched review scores", MCV, Feb 2015.
   https://mcvuk.com/business-news/why-eurogamer-ditched-review-scores/
6. Kotaku, "How Kotaku reviews work".
   https://kotaku.com/how-kotaku-reviews-work-1654470944 ;
   https://kotaku.com/we-re-making-a-change-to-video-game-reviews-at-kotaku-1752356236
7. "An Examination of the Current Inadequacy of Video Game Reviews",
   Game Developer.
   https://www.gamedeveloper.com/game-platforms/an-examination-of-the-current-inadequacy-of-video-game-reviews
8. PC Gamer reviews policy https://www.pcgamer.com/pc-gamer-reviews-policy/ ;
   Destructoid review guide https://www.destructoid.com/official-review-guide/
9. "Misleading with Play Counts", Game Developer
   https://www.gamedeveloper.com/business/misleading-with-play-counts ;
   https://indiecator.org/2022/11/03/do-reviewers-have-to-finish-games-to-review-them/
10. Consalvo and Dutton, Game Studies 6(1), 2006.
    https://www.gamestudies.org/0601/articles/consalvo_dutton
11. Fernández-Vara, *Introduction to Game Analysis*, Routledge (2nd ed.
    2019). https://www.routledge.com/Introduction-to-Game-Analysis/Fernandez-Vara/p/book/9781032318349
12. Hunicke, LeBlanc, Zubek, "MDA", AAAI workshop 2004.
    https://users.cs.northwestern.edu/~hunicke/MDA.pdf ;
    https://www.gamedeveloper.com/design/revisiting-the-mda-framework
13. Swink, *Game Feel*, 2008/2009, via Game Developer.
    https://gamasutra.com/design/game-feel-the-secret-ingredient (Gamasutra, now Game Developer)
14. West, "Measuring Responsiveness in Video Games", Game Developer.
    https://www.gamedeveloper.com/design/measuring-responsiveness-in-video-games
15. Hocking, "Ludonarrative Dissonance in Bioshock", 2007-10-07.
    Click Nothing blog (original URL not verified here); summary at
    https://en.wikipedia.org/wiki/Ludonarrative_dissonance
16. Game Accessibility Guidelines.
    https://gameaccessibilityguidelines.com/why-and-how/
17. Lerman, Critical Response Process.
    https://lizlerman.com/critical-response-process
18. "Inside the Braintrust" transcript, Stanford eCorner.
    https://stvp.stanford.edu/wp-content/uploads/sites/3/2024/09/inside-the-braintrust-transcript.pdf
19. Playtesting slides after Fullerton, TUM.
    https://www.cs.cit.tum.de/fileadmin/w00cfj/cg/Teaching/WS1819/ComputerGamesLaboratory/playtesting.pdf
20. Zheng et al., "Judging LLM-as-a-Judge", 2023.
    https://arxiv.org/abs/2306.05685
21. Repo: `.claude/agents/game-reviewer.md`,
    `plans/claude/reviews/skyfire.md`,
    `plans/claude/reviews/skyfire-music.md`,
    `plans/claude/skyfire-listening.md`.
