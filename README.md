# rustgame

Small 8-bit games in Rust and [bevy](https://bevy.org), playable on the
desktop and in the browser, phones included:
https://torresnelson.github.io/rustgame/

- **Game of Life**: pick one of 13 classic patterns (or draw your own) and
  watch it evolve.
- **Tetris**: the classic falling blocks, with a top-10 table of named
  high scores.
- **Sand Simulator**: pour sand and water, build stone walls. Every finger
  paints on its own, so one can paint while another picks a tool.
- **Pong**: against a computer that levels up as the game goes on, or
  two players on one keyboard; first to three matches of ten points.
- **Snake**: eat, grow and speed up on a walled 20x20 grid.
- **Minesweeper**: easy, medium and hard boards; the first opening is
  always safe, and the best time of each is kept.
- **Merge**: slide number tiles on a 4x4 board; equal tiles merge, aim for
  2048.
- **Bricks**: a paddle, a ball and four levels of bricks, faster every
  round.
- **Pinball**: a heavy ball, two flippers, a plunger, pop bumpers, a
  shuttling bumper, slingshots, a bank of drop targets and three rollover
  lanes that raise the bonus multiplier; three balls a game, each saved
  once if it drains in its first ten seconds, with 8-bit sound effects
  made in code (`crates/sfx`).
- **Rocks**: steer a little ship with inertia around a field that wraps
  at every edge and shoot the drifting rocks; large ones split into two
  faster medium ones, those into two small ones, and smaller rocks score
  more. Clear the field for a bigger wave; three ships, an extra one every
  10 000 points, and 8-bit sound effects. Shaded, cratered rocks tumble
  past a nebula and burst into dust.
- **Crates**: push every crate onto a goal, one push at a time and never
  pulling, through 15 original levels; unlimited undo, a level select,
  the fewest moves per level kept, and 8-bit sound effects. A brick
  warehouse with a tiled floor, glowing goal pads, nailed wooden crates
  that light up on a pad, and a worker who turns and leans into a push.
- **Four in a Row**: drop discs into a 7x6 board and line up four across,
  up or diagonally, against the computer (easy, medium or hard, with a
  record of wins, losses and draws for each) or a friend on the same
  device.
- **Swarm**: a fixed shooter. A formation of creatures marches sideways
  and steps down at the walls, faster as it thins out; shoot it down from
  behind four shelters that crumble pixel by pixel, dodge its bombs, and
  hit the bonus flyer for extra points. Each wave starts lower and faster;
  three cannons and one more at 1500 points, with 8-bit sound. Animated
  moths, beetles and jellies march over dark hills; the shelters are
  brick walls that crumble.
- **Garden**: a fixed shooter in a night garden. A vine worm winds down
  through the toadstools, sideways, a row lower and turning round at each
  edge or toadstool; a small gnome-bot in the vegetable patch at the
  bottom shoots it up with seeds. A hit segment becomes a toadstool and
  cuts the worm in two, the rear part growing its own head; toadstools
  take four hits. A cricket hops through the patch eating toadstools, a
  seed beetle drops planting new ones, and a snail poisons the ones it
  slides over, sending the worm diving straight down. Each wave is faster
  with more heads and new toadstool colours; lost bots restore the
  damaged toadstools for a bonus, with 8-bit sound.
- **Defend**: guard the six glowing domes of a moon colony from meteors
  falling on them. Pick a point in the sky and one of three launch towers
  fires an interceptor that bursts there; whatever the blast catches is
  destroyed and bursts too, setting off chains. Splitters fork on the way
  down, streaks fall fast and drones drop warheads as they cross. Each
  wave is faster and denser; unused interceptors and standing domes score
  a bonus, and a lost dome comes back every 10 000 points. With sound.
  A moonscape with glass domes, launch towers with ammo racks and fiery
  meteor trails.
- **Lander**: turn a small craft and fire its engine to set it down on a
  landing pad, slow and upright, before the fuel runs out. The ground is
  new every game; narrow pads pay more, fuel left over is a bonus, and
  each level pulls harder over rougher ground. Three craft a game, with
  sound.
- **Lights**: a 5x5 grid of lights; pressing a cell toggles it and its
  four neighbours. Turn every light off in as few moves as you can: each
  grid shows its par (the fewest presses, found by a solver) and the best
  is kept.
- **Runner**: an endless side-scroller. A little robot runs right, faster
  the further it gets: jump over blocks and across gaps (hold the jump to
  go higher), duck under low flyers, and grab gems. The course is made
  from a seed and always clearable; one touch or one fall ends the run.
  Score is metres plus gems, with 8-bit sound.
- **Rally**: a top-down road racer. A little red rally car drives up a
  road that bends, narrows, widens, splits round islands and crosses
  bridges, through countryside, desert and night stages (at night only
  the headlights light the road). Pass slow trucks, cars that blink
  before changing lane and racers that come fast from behind (warned at
  the bottom edge); the grass slows you, oil makes you skid, and a
  barrier or a car costs one of three cars. Fuel drains with distance
  and speed, so grab the cans: an empty tank ends the run. Each stage
  ends at a checkpoint with a bonus (more for a clean stage), and
  traffic grows each stage up to a cap. With sound.
- **Hopper**: hop a small creature across a busy road and a river of
  drifting logs and lily pads into the five goal slots at the top, one
  hop at a time. Cars squash it, the water drowns it, and a log carrying
  it off the edge sweeps it away; each crossing has a timer. Filling every
  slot clears the level and the next is faster. Three hoppers a game,
  with sound.
- **Flap**: a one-button game. Gravity pulls a small bat down and each
  press flaps it up; fly it through the gaps between stone columns without
  touching the stone, the roof or the ground. A point per column; the gaps
  narrow and the columns speed up a little with the score, and every gap
  is reachable from the one before. With sound.
- **Arena**: a twin-stick shooter. A small robot walks one way and fires
  another in a walled arena with four pillars, while waves of slimes,
  drones, splitting blobs, turrets and armoured brutes come in through
  gates that flash first. Each wave is bigger and mixes in harder kinds;
  kills without being hit raise a score multiplier up to x8, and pickups
  give rapid fire, triple shot or an extra life. Three lives, with sound.
- **Blast**: a grid-maze bomb game in a night stone quarry. Little miners
  drop fizzing lantern-bombs that burst in a cross of flames: the flames
  stop at granite pillars, break the first sandstone block they reach
  (some hide an extra bomb, longer flames or a faster walk) and set off
  any other lantern in a chain. Alone, clear each level's slimes, bats
  and block-passing wisps to open the exit hidden under a block before
  the clock runs out; three lives, score for blocks, foes and time left.
  With a friend on one screen, be the last miner standing (caught in the
  same flames is a draw), first to three rounds, while late in a round
  stones fall in a spiral and squeeze the quarry. With sound.
- **Tanks**: a top-down tank duel. Two small tracked tanks in a walled
  maze of sandstone brick and grass turn on the spot, drive forward and
  back, and fire shells that bounce off the walls; a shell hits any tank,
  its own too once it has flown a moment, so a careless bank shot comes
  home. Each round is a new maze with loops; the first to five round wins
  takes the match. Against the computer (easy, normal or hard: it hunts
  you through the maze, banks shots off a wall and dodges shells it sees
  coming), keeping the longest run of rounds won at each level, or two
  players on one device. With sound.
- **Kick**: 5-a-side arcade soccer seen from above on an indoor pitch
  with boards round it, the view scrolling with the ball. You play the
  teammate nearest the ball (a marker shows who, switching by itself):
  dribble with the ball at your feet, pass to the teammate you face or
  slide in to win it back, and hold shoot for power, then steer to curl
  the shot or pull back to lift it. Keepers dive, catch soft shots and
  parry hard ones; the computer's players press, cover, sidestep and
  shoot. Two one-minute halves with ends changed and a kick-off after
  every goal. Win to face a better side (eight levels), draw to play the
  level again, lose and the run is over; the run's goal difference is
  its score, and the best is kept. With sound: kicks, whistles and a
  crowd that cheers or groans.
- **Hoops**: fast 2-on-2 arcade basketball on a side-view court that
  scrolls with the ball. You steer one player (always the one with the
  ball) and the computer plays your partner and the other team. Dribble,
  burn turbo for bursts of speed, pass, steal and block; hold shoot to
  go up and let go at the top of the jump for the best shot, 3 points
  from beyond the arc, and close to the rim a slam dunk shakes the board
  and flashes the screen. Shots bounce off rim and board for rebounds;
  three baskets in a row and the ball catches fire. Four two-minute
  quarters, an 18 second shot clock and overtime on a tie. Each win banks
  the winning margin and brings a better computer team (faster, sharper,
  double-teaming near its hoop); the first loss ends the run, and the
  best run is kept. With sound.
- **Pitch**: arcade baseball between 15 original teams, one per city
  (made-up nicknames, each in its own two colours and with its own
  character: sluggers, speed, control pitchers...), and up to four
  teams of your own, 3, 5 or 9 innings a game (3 by default). Pitch
  from behind the mound: pick a fastball, curve or change-up and a
  spot, then steer the ball with aftertouch while it flies. Bat: move
  in the box and time the swing; timing and where the ball meets the
  bat make a grounder, a liner, a fly or a home run. In the field the
  fielder nearest the ball is yours and throws go to a base by
  direction; runners run on their own, or when sent, or called back,
  and steal. Every player has ratings (contact, power, speed and
  fielding; velocity, break, control and stamina for pitchers) that
  drive the play: the timing window, how far the ball goes, how fast
  runners and fielders are, how often a ball is booted, how fast and
  sharp a pitch is and how wild. Pitchers tire with their pitch count;
  between batters bring in a reliever or send up a pinch hitter.
  Errors, wild pitches and passed balls, catchable foul flies, balls,
  strikes, outs, force and tag outs, a line score, day and night games,
  grass or faster turf by home park, and banners and stings for home
  runs, grand slams, double and triple plays and strikeouts. Build a
  team: its city, nickname, kit colours, park and every player's name,
  on an on-screen letter picker; its games earn cash that buys rating
  levels on the roster card (dearer each level, up to 9). A quick game
  against any team, a season (one game against each other team,
  playoffs for the top four and a best-of-three final series, with the
  best season record kept), or a league of up to six clubs, each yours
  or the computer's, where each pair meets one to four times and the
  computer's games are simulated. Everything is saved as it goes. With
  sound.
- **Dive**: a diving-formation shooter. Glowing moths, wasps and two-hit
  beetle commanders fly in along curved paths, settle into a swaying
  formation, then peel off and dive at your ship along swooping curves,
  firing, before looping back or coming round from the top. Divers are
  worth more; each stage brings more and faster divers, up to a cap, and
  every fourth is a bonus stage of enemies flying past. Three ships, more
  at 10 000 and every 30 000 points, with 8-bit sound. Three-colour
  sprites with beating wings over a falling starfield.
- **Skyfire**: a vertical scrolling shooter in deep space. Fly a small
  fighter over a parallax starfield and the metal stations that scroll
  by below (an outpost, a refinery, a fortress), and shoot down drones
  in lines and V shapes, sweeping discs, hovering gunships, hull guns,
  mine layers and hunter drones; some waves are led by an armoured,
  shielded or extra-gun elite. Gold enemies drop a lettered gun pod, a
  shield or a bomb, each with a big white letter in a black keyline on
  a body of its own: F gold, R blue and H silver diamonds, an S sky and
  a B bronze round pod. You hold one of three guns, at level 0 or 1: the
  FAN (F, gold: one shot, then three narrow ones), the RAY (R, blue:
  long bolts that pierce and pass plating, two at level 1) or the HOUND
  (H, silver: darts that home on small targets, heavies and the boss
  only when nothing small is near, for 150 px when fired from the
  QUICK line or above, 132 px from below it, then fly straight, two at
  level 1). A pod
  of another gun swaps to it and keeps the level, one of yours raises
  the level (500 points once full), and a lost ship keeps its gun but
  loses a level (in CADET it keeps the level too); the first pod is always the FAN, and from sector 3
  each sector offers all three. From sector 3 the heavies (gunships,
  hull guns, mine layers, freighters) are plated: a silver rim along
  their underside, and every hit but a RAY bolt's does half a hit less,
  with a clink and sparks. Each sector ends
  with a boss (a core, a carrier or a lancer) that leaves item pods: a
  passive changes your gun for the run (damage, rate, piercing,
  shattering or seeking shots, wing guns, drones, and they combine), an
  active charges with kills and fires a pulse, a time dilator, a lance,
  a decoy or missiles (or fly into the LEAVE beacon to take none; left
  alone, the pods drift off 10 s after they settle, counting down the
  last three). Kills drop scrap; a freighter carries more. Then
  pick the next sector from two route cards (a patrol, a hard fight, a
  nest of elites, or a dock: treasure, a shop, a cursed derelict, a
  repair yard); the first pick is always a patrol or a hard fight, the
  shop opens from your second run, the derelict from sector 5. Kills
  build a CHAIN whose gauge drains whenever the sector fights (twice as
  fast while your ship hangs below the QUICK line), so you fly up to
  meet each wave: 8, 20 and 40 links score x2, x3 and x5
  (shown big in the tier's colour, called out over the ship, and as a
  thin gauge along the field's foot), an empty gauge, a shield hit or a
  bomb drops one tier, a lost ship breaks it. A kill within 3/4 s of an enemy arriving scores triple
  (QUICK) when it leads its group and your ship flies above the dashed
  QUICK line across the field (it lights up, and your flame turns gold;
  below it the gauge burns red), whatever the gun. The DANGER meter
  (0 to 10, and past it from lap 2: one level more a lap, in magenta,
  up to 16 on lap 7) rises with each sector, with time in combat and with your
  gear (from sector 3, each item past a full gun adds 3/4 of a level,
  at most 2 on lap 1 and 3 after; in sectors 1 and 2 a full gun and
  two items are free; bosses of a strong ship are tougher, less so
  under the short fuse), eases for a moment after a
  lost ship and by one level through lap 1's first fight from sector
  3 on at NORMAL (sector 3, or sector 4 after a dock), and a boss nearly down rages one level harder; the sky
  warms with it, from deep blue through violet and wine to ember. A
  boss pays a SECTOR CLEAR tally (fast kill, NO MISS, NO BOMB, the chain
  held times its multiplier, your pace against
  your best run, and a row for each medal the clear won), or escapes
  after 50 s. The eighth sector is the final,
  whose fall wins the lap; the run flies on, lap 2 opening as hot as
  lap 1's final and climbing to the top, and from lap 2 every boss returns in its second form (CORE II,
  CARRIER II, LANCER II: new colours, new hardware that opens before a
  third attack, told on the lap's first WARNING) among new mixed
  squadrons, and REVENGE FIRE (told on the lap's first title; shot-down
  fliers fire back unless you
  kill them up close; a lit core in a flier means a kill from where you
  are fires back, and the core goes out as you close in, where a kill
  is free: lap 1 teaches it from sector 4 with a few spite fliers, and
  from lap 2 every flier carries one); lap 3 adds an ELITE TIDE (on
  its first title), lap 4 a SHORT FUSE on the boss clock (on its first
  WARNING), and from lap 3 each lap brings bigger
  waves, more elites and faster revenge fire, and SHIELDS SCARCE (told
  with the lap's first free shield): free
  shields (drops, the deflector rim) are rationed, 3 on lap 3, 2 on lap
  4, then 1, shown as pips beside the shield, so a winning run ends. Winning opens HEAT 1 to 3, each a level harder
  with its own best; CADET, offered from the first run, is a training
  lap: the enemy world (fliers, bullets, guns, bosses, the wave clock)
  at three quarters speed while your ship keeps full speed, half as
  many enemy waves, every ship you fly shielded (the first hit breaks
  the shield, not the ship) and bosses at half their hit points;
  between waves, flying at or above the QUICK line holds the chain (its
  gauge drains five times slower and shows mint, and the game says
  CHAIN WAITS UP HIGH the first time); clearing the lap's final ends
  the run with CADET CLEAR, and a clear losing at most two ships turns
  the mode chip to NORMAL (otherwise the tip says NEXT: 2 LOSS MAX).
  CADET flies the three guns too, with no plating and two more items
  free of danger. CADET has its own best and earns no medals or heats.
  Round eight's guns score lower, so its bests are kept apart from the
  older ones (the hangar says NEW RULES once). Until one of
  your NORMAL runs reaches sector 3, you fly rookie runs: the hangar
  says ROOKIE SHIELD ON, and your first ship and every ship lost in
  sector 1 come shielded; the chain's gauge never waits at NORMAL (the
  game says so once a rookie run). The run that first reaches sector 3
  ends with your promotion, and the next launch is the first without
  the rookie shield; from then on a NORMAL run is judged against your
  bare best (your best run without rookie shields) until that catches
  up with your NORMAL best. A broken shield shatters with a jolt, and SHIELD GONE shows
  at the field's foot, under the play, while a glass rim pulses round
  the ship (it never blinks out). Banners
  (a sector, a warning, an item, a medal, a hint) lie on a framed plate
  under the play, so bullets, enemies and your ship cross them. The
  most urgent comes first: WARNING and SHIP DOWN cut in at once (a
  banner they cut before you read it comes back in full), a sector
  names itself as it starts, a banner gives way only once read, and a
  message whose moment has passed (a pick made, a dock left, an item
  swapped away) is dropped, never shown late; while an enemy crosses a
  banner's words its clock waits, up to a second. Between runs
  the fighter waits in a carrier's HANGAR, on a launch rail under the
  launch door (plans: `plans/claude/skyfire-hangar.md`,
  `plans/claude/ui/skyfire-hangar.md`): above the rail the goal pinned
  for you (the medal your last run came nearest to with your number,
  the next sector to reach, a heat to win, or your best to beat), the
  mode chip with that mode's best, and six bays that light up as you
  earn them, each with a sign and what it holds or, while shut, how to
  open it: MEDALS (all eight, the pinned one and the next goals), LOG
  (each mode's best and its best run sector by sector), ARMORY (the
  pods and the chain), CHART (the furthest sector and the route's
  nodes), SETUP (sound, music, full screen, the keys) and DAILY (one
  seeded route a day, its own best, from a NORMAL run reaching sector
  4). A bay that lights after a run switches on with a flicker and a
  chime the next time you are back, and wears NEW until you open it;
  a new heat lights a beacon over the door. On your very first launch
  a BRIEFING board stands where the bays will be and any tap but the
  chip's starts the run; after that the rail (and LAUNCH) starts and
  says so under LAUNCH (TAP LAUNCH OR SPACE), a tap on a bay opens it,
  a tap on a shut bay says big in the goal's place how it opens, a tap
  during a bay's light-up only skips it, and a stray tap lights LAUNCH
  gold. As a run starts the rail falls away under the ship. The chip
  also shows the next heat not yet open, dim, with what wins it (and
  LAUNCH goes dim, its flame out).
  In your first runs a ship no
  finger or key has flown 1.5 s into the first wave hears TOUCH AND
  DRAG TO FLY. Upright the SCORE box holds nine digits at full size;
  the sector shows on its banner, the route, the tally, the pause box
  and the game over. Every threat, pickup and your ship carry a black
  keyline over the calm station decks, as do the RAY's bolts and the
  HOUND's darts; a meter's empty cells and pips are hollow, so its
  size shows, and everything the game tells
  you to decide or to learn a result is in the big letters. Eight medals (chains, a clean sector, a fast boss,
  a hard sector, a nest, the victory, lap 2) show in the hangar's
  MEDALS bay; the
  game over screen turns two pages every 4 s: your score against your
  best, how far you got and a tip, then the medals earned, the one you
  came nearest to with your number, the next ship and your best chain. Three ships, four at most;
  the score gives more at doubling gaps (60 000, 180 000, 420 000,
  900 000...; one earned with four in hand pays 20 000), and the pause
  box and game over say when the next comes,
  with sound and "Acid Drive", chip techno made in code (kick and bass,
  a resonant acid line, stabs and the game's motif with an echo, noise
  drums; 16-bar stage loops at 120 to 150 BPM with the danger on lap 1,
  then each later sector opening on its lap's floor and lifting a step
  after 15 s, up to 163.6 from lap 3, switching on bar lines, the filter
  opening as the tempo climbs, a lost ship holding the lift off; a
  heavier boss theme in B flat up to 180 BPM in its final stretch; a
  calm title and jingles; the loops render a slice a frame after
  start-up; muted with the sound, with its own level (3, 2, 1, OFF);
  plans: `plans/claude/music-engine.md`,
  `plans/claude/skyfire-music-v3.md`); all art drawn in code, in 15-bit
  ramps at twice the field's density, hand shaded, over a smooth sky
  (plans: `plans/claude/ui/skyfire-hibit-look.md`,
  `plans/claude/skyfire-look.md`, `plans/claude/skyfire-addictive.md`,
  `plans/claude/skyfire-round2.md`, `plans/claude/skyfire-round3.md`,
  `plans/claude/skyfire-round4.md`, `plans/claude/skyfire-round5.md`,
  `plans/claude/skyfire-round8.md`, `plans/claude/skyfire-round9.md`).
- **Trails**: a light-trail duel on a walled 40x30 grid. Two light bikes
  never stop and leave solid trails of light; turn a quarter turn to box
  the other rider in, because whoever hits a wall, a trail or the other
  bike loses the round (both at once is a draw). The riders speed up
  during a round and each has a short boost that recharges. First to five
  rounds wins, against the computer (easy, medium or hard; it looks ahead
  for the most room) or a friend on the same device, with the longest
  streak of rounds won against the computer kept as the best, and 8-bit
  sound. Glowing blue and amber trails with white-hot ends on a dark
  circuit-grid floor.
- **Burrow**: a tunnel-digging game. A mole in a miner's helmet digs
  through layered soil (sandy topsoil, orange clay, red earth, deep
  violet rock) for crystals, a bonus for four in quick succession.
  Boulders wobble and fall once the dirt under them is dug, crushing the
  beetles (or the mole) below, and break into gold after a long fall;
  the mole can push one sideways into an empty tunnel. Beetles come out
  of a den in a corner: walkers follow the tunnels toward the mole, and
  diggers tunnel straight at it for a while. The mole's lamp fires a bolt
  along open tunnel once it has recharged. A level clears when its
  crystals are gone or all its beetles are; each level is generated from
  a seed, denser and faster than the last. Three lives, one more every
  10 000 points, with 8-bit sound.

Game of Life, Tetris and Sand Simulator are ports of the Python/pygame
versions in [torresnelson/pygame](https://github.com/torresnelson/pygame)
(plan: `plans/claude/rust-rewrite.md`). Pong is a port of the C/raylib game
in [torresnelson/pong](https://github.com/torresnelson/pong) (plan:
`plans/claude/pong-port.md`). Snake, Minesweeper, Merge, Bricks,
Pinball (plan: `plans/claude/pinball.md`), Rocks (plan:
`plans/claude/rocks.md`), Crates (plan: `plans/claude/crates.md`), Four in
a Row (plan: `plans/claude/four.md`), Swarm (plan:
`plans/claude/swarm.md`), Lander (plan: `plans/claude/lander.md`),
Lights (plan: `plans/claude/lights.md`), Runner (plan:
`plans/claude/runner.md`), Hopper (plan: `plans/claude/hopper.md`),
Flap (plan: `plans/claude/flap.md`), Arena (plan:
`plans/claude/arena.md`), Defend (plan: `plans/claude/defend.md`),
Dive (plan: `plans/claude/dive.md`), Skyfire (plan:
`plans/claude/skyfire.md`), Blast (plan: `plans/claude/blast.md`),
Burrow (plan: `plans/claude/burrow.md`), Garden (plan:
`plans/claude/garden.md`), Rally (plan: `plans/claude/rally.md`), Tanks
(plan: `plans/claude/tanks.md`), Kick (plan: `plans/claude/kick.md`),
Hoops (plan: `plans/claude/hoops.md`), Pitch (plan:
`plans/claude/pitch.md`) and Trails (plan: `plans/claude/trails.md`)
are new to this repository, with their own look (and, for Crates,
levels designed here); each keeps its best score (best times for
Minesweeper, fewest moves per level for Crates, fewest moves for Lights,
a win, loss and draw record per difficulty for Four in a Row, the
longest streak of rounds won for Trails, per level for Tanks, the best
run's goal difference for Kick, the best run's total winning margin for
Hoops and the most wins in a season for Pitch) like Tetris keeps its
table. Pitch's upgrade (team builder, ratings, league) is planned in
`plans/claude/pitch-upgrade.md`.

## Controls

Every game with sound has a speaker button on screen (next to the pause
button, or in a corner of the HUD) that turns the sound off and on, the
same as the mute key; it shows a red cross while the sound is off. M is
the mute key in every game except Pinball and Four in a Row, where M
already does something else and S mutes. Lander, Flap, Rocks, Swarm and
Dive also keep S as a second mute key.

- Game of Life: tap a pattern to preview it and START to load it (a mouse
  click loads it straight away). On the board the buttons run/pause, step,
  change speed, reset, clear and go back; tap cells while paused. Keys:
  up/down (or k/j) + enter, space, n, + -, r, c, esc.
- Tetris: tap rotates, drag sideways moves, drag down soft drops, flick down
  hard drops; PAUSE and END buttons. Held upright, thumb buttons `<` `ROT`
  `>` `DOWN` `DROP` sit under the board (left, right and down repeat while
  held). A high score asks for a name on an on-screen keyboard. Keys:
  arrows, enter, space, p, esc. Scores are kept in the browser's local storage, or
  in `~/.local/share/rustgame/` on the desktop (saves from the old
  `pygame-sandbox` folder still load).
- Sand Simulator: paint with a finger or the left mouse button, erase with
  the right one; the toolbar picks sand, water, stone or the eraser, the
  brush size, pause, clear and menu. Keys: 1-4, [ ], mouse wheel, space, c,
  esc.
- Pong: pick ONE PLAYER or TWO PLAYERS with up/down or w/s and enter, 1 or
  2, a click or a tap. Player one moves with w/s (and the arrows when
  playing alone), player two with the arrows; space pauses, m goes back
  to the menu when paused or after a win, enter asks for a rematch, esc
  quits on the desktop (pauses in the browser). On a phone, slide a
  finger up and down to steer: against the computer a finger anywhere
  steers your paddle; with two players each finger steers the paddle of
  the half it landed in, both at once. The button on the net pauses, a
  tap continues and MENU goes back to the menu.

- Snake: arrows or WASD turn, enter starts, space or p pauses, esc ends
  the game. Swipe anywhere to turn and tap to start or go on; held
  upright, thumb buttons sit under the board.
- Minesweeper: pick a board with up/down + enter, 1 2 3, or a tap. Click
  or tap digs, right click or a held finger flags; DIG/FLAG swaps the two
  for taps. Digging an open number whose flags are all placed opens its
  other neighbours. Keys: arrows move a cursor, enter or space dig, f, n,
  esc.
- Merge: arrows or WASD slide, or swipe anywhere; NEW (or n) starts over.
- Bricks: left/right, A/D or the mouse move the paddle; space, enter, up
  or a click launch the ball, p pauses. On a phone drag anywhere to move
  the paddle (upright, there is a strip under the field for it) and tap
  to launch.
- Pinball: left/A/Z and right/D/M (or /) work the flippers, as do the
  left and right mouse buttons; hold space or down to pull the plunger and
  let go to launch; enter starts a game, p pauses, esc quits on the
  desktop (keeping a new best) and pauses in the browser; s turns the
  sound off and on. Each flipper press shifts the lit lanes. On a phone
  hold either half of the screen for that flipper, and hold LAUNCH for the
  plunger. In the browser the sound starts with the first tap or key
  press, as browsers require.
- Rocks: left/right or A/D turn, up or W thrusts, hold space to fire (a
  left click on the field fires too); enter or space starts, p pauses, m
  (or s) turns the sound off and on, esc quits on the desktop (keeping a new
  best) and pauses in the browser. On a phone hold the big buttons: `<`
  and `>` under the left thumb, THRUST and FIRE under the right, any of
  them at once; a thumb can slide from one button to the next, and a touch
  on the field fires. Upright, the buttons sit under the field.
- Crates: any key or tap closes the title card; then arrows or WASD
  move, u or backspace undoes (as far back as you like), r restarts the
  level, n or enter goes on once it is solved, l opens the level select
  (arrows + enter or a click), m turns the sound off and on, esc quits on
  the desktop and opens the level select in the browser. On a phone swipe anywhere to move (keep dragging to keep
  walking) and tap UNDO, RESTART or LEVELS; held upright, a d-pad under
  the board walks too, repeating while held.
- Four in a Row: pick EASY, MEDIUM or HARD against the computer, or TWO
  PLAYERS, with up/down + enter, 1-4, a click or a tap. Left/right or A/D
  move the column cursor (so does the mouse), enter, space or down drops,
  and a click or tap on a column drops there; u takes the last disc back
  (two players only), n starts a new game, m goes to the menu, s turns
  the sound off and on, esc quits on the desktop and goes to the menu in
  the browser. Held upright, the board sits above big NEW, UNDO, MENU and
  SOUND buttons.
- Swarm: left/A and right/D move the cannon, space or up fires (hold for
  steady fire, two shots in the air at most), as does a left click on the
  field; enter starts, p pauses, m (or s) turns the sound off and on, esc quits
  on the desktop (keeping a new best) and pauses in the browser. On a
  phone hold `<` or `>` to move and FIRE to shoot, both at once; held
  sideways the move buttons sit left of the field and FIRE right of it,
  held upright all three sit under the field.
- Garden: arrows or WASD move the bot inside the patch, space fires
  (hold for auto-fire, one seed in the air at a time); the mouse moves
  the bot towards the cursor within the patch and its left button fires.
  Enter or space starts, p pauses and goes on (and starts from the ready
  screen), m turns the sound off and on, esc quits on the desktop
  (keeping a new best) and pauses in the browser. On a phone drag
  anywhere: the bot moves by the finger's motion (it never jumps to the
  finger) and fires while a finger is down; a second finger does not
  disturb the first. Upright is the natural way to hold it.
- Defend: a tap or click fires at that point from the nearest tower with
  interceptors left. On the keyboard the arrows move the crosshair (so
  does the mouse), Q, W (or S) and E fire from the left, centre and right
  tower, and space from the nearest; enter or space starts, p pauses and
  goes on (and starts from the ready screen), m turns the sound off and
  on, esc quits on the desktop (keeping a new best) and pauses in the
  browser. Each tower's interceptors left show as pips under it.
- Lander: left/A and right/D turn the craft, up/W/space fires the engine;
  enter starts, p pauses, m (or s) turns the sound off and on, esc quits on the
  desktop (keeping a new best) and pauses in the browser. On a phone hold
  the `<` and `>` buttons to turn and THRUST to fire, several fingers at
  once (upright, the buttons sit under the field). The readouts (speeds,
  tilt, fuel, altitude) are green when safe; the legs turn green when a
  touch now would land.
- Lights: click or tap a cell to press it (a tap between cells presses the
  nearest one); arrows or WASD move a cursor and space or enter press
  under it. RESET (or r) starts the same grid over, NEW (or n) deals
  another, and once solved a tap or enter deals a new one. m turns the
  sound off and on, esc quits on the desktop. Upright, RESET, NEW and the
  speaker button sit under the grid.
- Runner: space, up or W jump (hold for a higher jump, up to a cap), down
  or S duck (in the air, a dive); enter starts, p pauses (and starts from
  the ready screen), m turns the sound off and on, esc quits on the
  desktop (keeping a new best) and pauses in the browser. On a phone a
  press anywhere jumps, higher the longer it is held, and DUCK ducks while
  held; swipe down to duck and up to jump. Held sideways DUCK is under
  the left thumb and JUMP under the right; held upright JUMP sits over
  DUCK under the field.
- Rally: left/right or A/D steer, up, W or space accelerate, down or S
  brake; enter (or the gas) starts, p pauses, goes on and starts from the
  ready screen, m turns the sound off and on, esc quits on the desktop
  (keeping a new best) and pauses in the browser. On a phone a finger
  down accelerates and steers by where it is: left of the middle steers
  left, right of it right, the middle straight (a left and a right
  finger cancel out); a finger that lands on BRAKE brakes wherever it
  slides. Upright, the natural way to hold it, BRAKE runs along the
  bottom; sideways the road shows more verge and a BRAKE pad sits under
  each thumb.
- Hopper: arrows or WASD hop, one hop per press; enter or space starts, p
  pauses, goes on and starts from the ready screen, m turns the sound off
  and on, esc quits on the desktop (keeping a new best) and pauses in the
  browser. On a phone swipe to hop that way, or tap above, below, left or
  right of the hopper to hop towards the tap (a mouse click does the
  same). Held sideways, `<` and `>` sit left of the field and UP and DOWN
  right of it; held upright, the four sit in a cross under the field.
- Flap: space, up, W or a mouse click flaps; on a phone a tap anywhere
  flaps. The bat bobs until the first flap; enter, or p on the ready
  screen, starts without one. P or the pause button pauses and goes on,
  m (or s) turns the sound off and on, esc quits on the desktop (keeping a new
  best) and pauses in the browser. Upright is the natural way to hold it.
- Arena: WASD walk, the arrow keys aim and fire (8 directions, auto-fire
  while held), and the left mouse button held aims at the cursor and
  fires; enter or space starts, p pauses and goes on (and starts from the
  ready screen), m turns the sound off and on, esc quits on the desktop
  (keeping a new best) and pauses in the browser. On a phone two virtual
  thumbsticks appear where the thumbs land: a thumb in the left half
  walks, one in the right half aims and fires, both at once, and each
  keeps its stick wherever it slides; the speaker button mutes. Sideways
  is the natural way to hold it; upright, the arena sits on top with room
  for the thumbs under it.
- Blast: on the ready screen 1 or 2 start one or two players (up and
  down pick, enter, space or p start the one picked). Alone, arrows or
  WASD walk and space or Z drops a lantern; two players, player 1 WASD
  and space, player 2 the arrows and enter. P pauses and goes on, Q on
  the pause screen goes back to the ready screen, m turns the sound off
  and on, esc quits on the desktop (keeping a new best) and pauses in
  the browser. On a phone a 4-way thumbstick appears where the thumb
  lands and a BOMB button drops: alone, the left half walks and the
  right half drops; with two players each owns a half (left and right
  held sideways; bottom and top held upright, player 2's controls turned
  to face them across the table) with their own stick and BOMB button,
  and each finger keeps the control it landed on.
- Tanks: on the ready screen 1 and 2 (or up/down) pick one player
  against the computer or two players, left/right the level, and enter,
  space or p start (or tap the buttons). Alone, the arrows or WASD turn
  and drive and space fires (F, enter and right ctrl too); two players:
  player one WASD with space or F, player two the arrows with enter or
  right ctrl. Up to five shells each in the air. P pauses and goes on, q
  goes back to the ready screen from a pause, m turns the sound off and
  on, esc quits on the desktop (keeping a new best) and pauses in the
  browser. On a phone each player has a thumbstick that appears where the
  thumb lands (the tank turns towards it and drives while it is pushed)
  and a FIRE pad: alone the left half steers and the right half fires;
  with two, each player owns half the screen (left and right held
  sideways, bottom and top held upright, the top player's side turned to
  face them), several fingers at once, each keeping the job it landed on.
- Kick: arrows or WASD run, Z or J (and enter) pass with the ball or
  slide tackle without it, X or K (and space) shoot: hold to charge,
  release to shoot, then steer to curl it (pull back to lift it). Enter
  or space start and go on, p pauses and goes on, q goes back to the
  ready screen from a pause, m turns the sound off and on, esc quits on
  the desktop and pauses in the browser. On a phone the left half is a
  thumbstick that appears where the thumb lands, and the right half has
  the PASS (TACKLE when defending) and SHOOT pads; a finger works the
  nearer pad and keeps it as it slides. Sideways or upright both work;
  upright, the pitch is on top and the thumbs below it.
- Hoops: the arrows or WASD run, X or K (or space) shoots, jumps and
  blocks (hold it and let go at the top of the jump), Z or J passes or,
  on defence, steals, and shift, C or L is turbo. Enter or space starts
  and goes on, p pauses and goes on, q goes back to the ready screen from
  a pause, m turns the sound off and on, esc quits on the desktop
  (keeping a new best) and pauses in the browser. On a phone the left
  half is a thumbstick that appears where the thumb lands, and the right
  half has the PASS (STEAL on defence), SHOOT and TURBO pads; several
  fingers at once, each keeping the job it landed on.
- Pitch: on the ready screen 1, 2 or 3 pick a quick game, the season
  or the league, left/right your team, up/down the computer's (quick
  game), N starts a new season or league, T opens your teams, I changes
  the innings (3, 5, 9), enter or space plays (or tap the buttons). In
  a game the arrows or WASD are the stick: aim the pitch, then steer it
  in the air (aftertouch); move the batter in the box; run your fielder
  and point the throw (right first, up second, left third, down home).
  Z, J or space is A: pitch, swing, throw, and with the ball in play
  while batting it calls the runners back. X, K or shift is B: the next
  pitch type, send the runners (or call a steal before the pitch),
  throw. 1, 2 and 3 pick the fastball, curve and change-up. L or the
  SUB button opens the bullpen or the bench between batters. On the
  menu screens (teams, builder, roster, letter picker, league) tap a
  button, or move with the arrows and pick with A or enter; B, q or esc
  goes back, and B or backspace deletes a letter in the picker; on the
  roster card left/right turns to the next player. P pauses and goes
  on, q goes back to the ready screen from a pause, m turns the sound
  off and on, esc quits on the desktop and pauses in the browser. On a
  phone a thumbstick appears where the thumb lands and the A and B
  buttons sit under the other thumb.
- Dive: left/A and right/D move the ship, space or up fires (hold to fire
  again whenever a shot lands, two on screen at most); enter starts, p
  pauses, goes on and starts from the ready screen, m (or s) turns the sound off
  and on, esc quits on the desktop (keeping a new best) and pauses in the
  browser. On a phone press low on the field and drag: the ship flies to
  your finger's column and fires while you touch (a mouse does the same).
  Upright, the natural way to hold it, a steering pad under the field
  keeps the finger off the ship.
- Skyfire: arrows or WASD move the fighter, space or J fires (hold for
  auto-fire), B or K drops a bomb, L or E fires the charged active; enter
  or space starts, p pauses and
  goes on (and starts from the hangar), m turns the sound off and
  on, n turns the music down a step (3, 2, 1, OFF, then 3 again; the
  pause box's MUSIC chip does the same), q twice within 2 s in the
  pause ends the run as a game over, its best kept (so does the pause
  box's END RUN chip, which reads SURE? after a first tap and on the
  desktop says PRESS Q), esc quits
  on the desktop (keeping a new best) and pauses in the browser. On a
  phone drag
  anywhere to fly: the fighter follows the finger's
  motion (at up to 5 px a step, twice the keys' speed) and keeps its
  distance from it, so the finger never covers it,
  and fires while the finger is down; BOMB drops a bomb and ACTIVE fires
  the active (upright they sit under the field, sideways right of it). A
  left click and drag works the same. On the route screen left and right
  (arrows, A, D) pick a card and fire or enter takes it; a tap on a card
  takes it. At a dock fly into a pod to take it (a shop's pods cost
  scrap), or into the exit beacon to leave (a boss's pods have one too).
  In the hangar LAUNCH has the focus, so space, J, enter or P flies at
  once; up and down (arrows, W, S) move the focus to the bays and back,
  left and right move along a row, fire or enter opens a bay, esc or
  backspace closes it; on LAUNCH left and right pick CADET, NORMAL or a
  heat once open (also on the game over screen); on the mode chip a tap
  on the left half steps back and on the right half forward, a tap just
  beside the chip changes the mode, and one a little further (12 px
  round it) does nothing, rather than starting a run. After a
  game over one tap or
  key flies again (FLY AGAIN sits where BOMB was), and H, esc or the
  HANGAR plate (where ACTIVE was, saying NEW INSIDE when a bay has lit)
  goes back to the hangar. Where the page offers full screen, F or the
  FULL button (in the hangar's corner and on the pause screen) turns it
  on and off (SETUP lists F: FULL SCREEN then). A game in
  play pauses when the page is hidden or the window loses focus. Upright
  is the natural way to hold it.
- Trails: on the ready screen up/down (or W/S) pick 1P EASY, MEDIUM,
  HARD or 2 PLAYERS, and enter, space or p starts (a tap on a mode starts
  it). Alone, the arrows or WASD turn and space or either shift boosts;
  with two players, player one turns with WASD and boosts with left
  shift, player two turns with the arrows and boosts with right shift or
  enter. P pauses and goes on, m turns the sound off and on, esc quits on
  the desktop (keeping a new best) and in the browser pauses (and from
  the pause or match over screen goes back to the menu). On a phone swipe
  to turn your rider towards the swipe (a swipe straight back is
  ignored) and hold a finger still to boost; with two players each finger
  steers the rider of the half of the screen it landed in, both at once.
  Upright, the board is turned with player one at the bottom and player
  two at the top, whose score, boost meter and pause button are drawn
  upside down for them.
- Burrow: arrows or WASD move and dig (the newest key held wins), space
  or Z fires the lamp once it is charged (hold to fire whenever it is);
  enter or space starts, p pauses and goes on (and starts from the ready
  screen), m turns the sound off and on, esc quits on the desktop
  (keeping a new best) and pauses in the browser. On a phone a virtual
  thumbstick appears where a thumb lands in the left half (four ways,
  with a dead zone) and a thumb held in the right half fires, both at
  once; each finger keeps the control it landed on. Sideways is the
  natural way to hold it; upright, the field sits on top with room for
  the thumbs under it.

In every game but Pong, a phone held upright gets a portrait layout with
bigger buttons, and the game follows the phone when it is turned; on the
desktop, `--portrait` opens that layout. Pong's portrait layout is its
field turned a quarter turn, so two players can hold the two ends of an
upright phone: player one at the bottom, player two at the top.

## Layout

```
crates/pixelfont     5x7 bitmap font
crates/touch         buttons, gestures, canvas fitting
crates/life          Game of Life rules and patterns
crates/sand          falling-sand physics
crates/tetris-core   tetris rules and high score table
crates/pong-core     pong rules and computer opponent
crates/snake-core    snake rules
crates/mines-core    minesweeper rules: safe first opening, flood, chords
crates/merge-core    sliding and merging tiles
crates/bricks-core   paddle, ball and brick physics, levels
crates/pinball-core  pinball physics: flippers, plunger, bumpers, targets, lanes
crates/rocks-core    rocks rules: wrapping field, ship, shots, splitting rocks, waves
crates/crates-core   crate pushing rules, undo, text levels, best moves
crates/four-core     four in a row rules, computer opponent (alpha-beta), record
crates/swarm-core    fixed shooter rules: formation march, bombs, shelters, flyer
crates/garden-core   garden shooter rules: crawler on a mushroom grid, splitting, creatures, restore
crates/defend-core   missile-defence rules: threats, interceptors, chain blasts, waves
crates/lander-core   lander physics, fuel, seeded terrain with pads, landing rules
crates/lights-core   lights rules: toggling crosses, deals, a fewest-presses solver
crates/runner-core   runner rules: variable jumps, ducking, speed ramp, seeded clearable course
crates/rally-core    road racer rules: seeded bending road, islands, bridges, traffic, fuel, stages
crates/hopper-core   hopper rules: hops, traffic, riding platforms, goal slots, timer
crates/flap-core     flap rules: bat physics, seeded columns with reachable gaps, ramp
crates/arena-core    arena rules: move and aim apart, swept bullets, gated waves, multiplier, two-stick touch
crates/blast-core    grid bomb rules: corner-assisted walking, chain blasts, pickups, enemy levels, versus squeeze
crates/tanks-core    tank duel rules: seeded mazes with loops, bouncing swept shells, rounds, computer opponent
crates/kick-core     5-a-side soccer rules: ball physics, dribbling, passes, curling shots, tackles, keepers, halves, computer sides
crates/hoops-core    2-on-2 basketball rules: ball arcs off rim and board, shot odds, dunks, clocks, computer players
crates/pitch-core    baseball rules: pitches with break and aftertouch, swing timing, ball flight, fielding, runners, ratings and fatigue, errors, rosters, teams, season, league
crates/dive-core     dive rules: curved entry and dive paths, swaying formation, stages, bonus
crates/skyfire-core  scrolling shooter rules: waves, items, bosses, routes, stations
crates/trails-core   light-trail duel rules: turns, trails, crashes, boost, rounds, computer rider
crates/burrow-core   digging rules: boulders, beetles, tunnel pathing, seeded levels, thumbstick
crates/sfx           8-bit sound effects synthesised in code
crates/sandbox-ui    shared bevy layer: pixel canvas, pointers, orientation, focus,
                     saves, 8-bit widgets, pixel-art toolkit, sound playback,
                     page bridge (fullscreen, loading screen)
games/*              one bevy app per game
web/                 page templates (landing page, game page with loading screen),
                     landing screenshots (shots/, refreshed by shots.sh)
xtask/               build tasks (`cargo xtask`, aliased in .cargo/config.toml)
plans/               design plans and their summaries
ai/                  prompt records for AI-assisted changes
```

The game logic crates do not depend on bevy and carry most of the tests.

## Graphics

The games aim for the look of an 8-bit home console cartridge. The shared
toolkit is `sandbox_ui::pixel` (`crates/sandbox-ui/src/pixel`): one master
palette of NES-like colours, sprites written as rows of palette letters
(three colours plus clear) with frames, flips and hit flashes, clipped
painting with ordered dithering and gradients, a parallax starfield,
chunky explosions, banners and graded title logos. The style guide every
restyle follows is the `rustgame-pixel-art` project skill
(`.claude/skills/rustgame-pixel-art/SKILL.md`); Skyfire is its worked
example; Pinball, Bricks, Pong and Snake follow it (plan:
`plans/claude/restyle-arcade1.md`), and so does Game of Life
(`plans/claude/restyle-life.md`). To look at a game's screens without
a display, render them to PNG (the game needs a `screenshots` test;
every restyled game has one):

    .claude/skills/rustgame-pixel-art/scripts/shots.sh skyfire [out_dir]

## Run

Bevy needs some native libraries. On NixOS `shell.nix` provides them, the
pinned toolchain (`rust-toolchain.toml`, with the `wasm32-unknown-unknown`
target) and the browser build tools:

    nix-shell
    cargo run -p game-of-life        # or tetris, sand-simulator, pong,
                                     # snake, minesweeper, merge, bricks,
                                     # pinball, rocks, crates, four-in-a-row,
                                     # swarm, lander, lights, runner,
                                     # hopper, flap, arena, blast, defend,
                                     # dive, skyfire, trails, garden, tanks,
                                     # burrow, rally, kick, hoops,
                                     # pitch
    cargo test --workspace

On Debian or Ubuntu, install them with rustup and:

    sudo apt install pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev

The first build compiles bevy and takes several minutes.

## Browser build

    cargo xtask build-web            # every game + landing page into site/
    cargo xtask build-web sandsimulator
    python3 -m http.server -d site   # then open http://localhost:8000

The landing page (`web/landing.html`) is a game library in an 80s neon
look: a shelf of every game by genre with a search box (a strip that
scrolls sideways on a phone), and the picked game's page with real
screenshots, a one-line blurb, tags (genre; 1P, 2P on one device or VS
CPU; Touch when plain taps and swipes are enough), an about text, the
controls and a PLAY link. Each page comes from the game's entry in the
`GAMES` table in `xtask/src/main.rs` (`blurb`, `about`, `keys`, `genre`,
`players`, `touch` and a 16x12 shelf icon `picture` drawn in palette
letters), so a new game fills those fields in there. The screenshots are
`web/shots/<path>-<n>.png` (1 is the big one); `web/shots.sh` renders
every game headlessly and rewrites them from its list of screens, so a new
game adds a line there.

It needs `wasm-bindgen-cli` at the version of `wasm-bindgen` in
`Cargo.lock` (0.2.130) and, optionally, `wasm-opt` from binaryen for a
smaller download; `nix-shell` has both. Each game is about 1.5 MB compressed.

Every pull request and push to `master` runs `.github/workflows/ci.yml`
(format, clippy, tests, docs, wasm build); every push to `master` also runs
`.github/workflows/pages.yml`, which publishes the site.
