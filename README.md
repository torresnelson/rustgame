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
- **Snake**: eat, grow and speed up on a walled 20x20 grid. A
  hand-drawn snake with bends, a tail and a face that opens for the
  fruit, blinks and smiles after a meal; apple, pear and plum in turn;
  juice, a gulp down the body, hit-stop, shake and a turn to stone on a
  crash; sound effects and music; an attract demo; arrow pad in
  portrait; reduced motion in the pause box (R).
- **Minesweeper**: easy, medium and hard boards; the first opening is
  always safe, and the best time of each is kept.
- **Merge**: slide number tiles on a 4x4 board; equal tiles merge, aim for
  2048.
- **Bricks**: a sled, a ball and four levels of tiles, faster every
  round. Glazed tiles that crack as they wear down, iron straps that
  count their hits, a brass sled and a white-hot ball; shards, points
  and sparks; sound effects and music; an attract demo; mute and
  reduced motion (pause box, R).
- **Pinball**: a heavy ball, two flippers, a plunger, pop bumpers, a
  shuttling bumper, slingshots, a bank of drop targets and three rollover
  lanes that raise the bonus multiplier; three balls a game, each saved
  once if it drains in its first ten seconds, with 8-bit sound effects
  made in code (`crates/sfx`).
- **Rocks**: steer a little ship with inertia around a field that wraps
  at every edge and shoot the drifting rocks; large ones split into two
  faster medium ones, those into two small ones, and smaller rocks score
  more. Clear the field for a bigger wave; three ships, an extra one every
  10 000 points, and 8-bit sound effects. Rocks tumble through
  hand-drawn frames and the ship has 32 drawn headings; pop-ups,
  hit-stop, shake and a gated flash on a loss; music with a hurry for
  the last rocks of a wave; an attract demo; reduced motion in the
  pause box (R).
- **Crates**: push every crate onto a goal, one push at a time and never
  pulling, through 15 original levels; unlimited undo, a level select,
  the fewest moves per level kept, and 8-bit sound effects. A brick
  warehouse with a tiled floor, glowing goal pads, nailed wooden crates
  that light up on a pad, and a worker who turns and leans into a push.
- **Four in a Row**: drop discs into a 7x6 board and line up four across,
  up or diagonally, against the computer (easy, medium or hard, with a
  record of wins, losses and draws for each) or a friend on the same
  device.
- **Swarm**: a fixed shooter. A swarm of garden bugs (wasps, beetles,
  mites) descends on a garden, marching sideways and stepping down at the
  walls, faster as it thins out; spray it down from behind living hedges
  the bugs chew away, dodge their acid drops, and hit the queen moth for
  bonus points. Each wave starts lower and faster; three sprayers and one
  more at 1500 points, with sound and music (a hurry for the last bugs);
  an attract demo; reduced motion in the pause box (R).
- **Garden**: a fixed shooter in a steam greenhouse at night. A
  cogchain of brass links led by a copper head winds down through the
  seedling pots; a hit link becomes a pot and splits the chain, the rear
  part growing its own head; pots take four hits. A springer hops
  through eating pots, a sower drops planting new ones, and a smogcrab
  scuttles across blighting the pots it touches; a chain that meets a
  blighted pot dives straight for the floor. Each wave is faster.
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
  Score is metres plus gems, with 8-bit sound. A wider landscape view
  (512 x 288) over five layers of parallax; music with a hurry as the
  run speeds up; an attract demo; reduced motion (R, or the pause box).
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
- **Hopper**: a clockwork frog hops across a steam railway yard at
  night: ore carts and little engines on the tracks knock it flat,
  barges and floating crates carry it over the canal lanes between
  them, and the four nests ride cargo lifts that slide along the top
  and turn round each time one is filled (a miss, or a nest already
  filled, costs a frog). Its mainspring runs down on every crossing;
  fill all four nests to clear a level, and the next is faster. Three
  frogs a game, with sound effects and music; an attract demo; reduced
  motion in the pause box (R).
- **Flap**: a one-button game. Gravity pulls a small bat down and each
  press flaps it up; fly it through the gaps between stone columns without
  touching the stone, the roof or the ground. A point per column; the gaps
  narrow and the columns speed up a little with the score, and every gap
  is reachable from the one before. With sound and music; left alone,
  the ready screen plays a demo.
- **Arena**: a twin-stick shooter. A small robot walks one way and fires
  another in a walled arena with four pillars, while waves of slimes,
  drones, splitting blobs, turrets and armoured brutes come in through
  gates that flash first. Each wave is bigger and mixes in harder kinds;
  kills without being hit raise a score multiplier up to x8, and pickups
  give rapid fire, triple shot or an extra life. Three lives, with sound.
  A hand-drawn robot with front, back and side walks and every enemy in
  its own idle (bouncing slimes, spinning drones, wobbling blobs,
  cracking brutes); sized blasts, score pop-ups at the multiplier,
  hit-stop, shake and a gated flash when hit; music with a hurry for a
  long streak; thumb decks in portrait; reduced motion in the pause box
  (R).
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
  Hand-drawn miners (a lamp helmet and a bobble cap, so the two players
  differ by shape), slimes, bats and wisps on four-beat idles, lanterns
  that swell before they burst, flames that thin as they burn out;
  points and chains rise where foes burn, with hit-stop and a little
  shake; a demo plays itself on the title; music with a hurry for the
  clock and the squeeze; reduced motion in the pause box (R).
- **Tanks**: a top-down tank duel. Two small tracked tanks in a walled
  maze of sandstone brick and grass turn on the spot, drive forward and
  back, and fire shells that bounce off the walls; a shell hits any tank,
  its own too once it has flown a moment, so a careless bank shot comes
  home. Each round is a new maze with loops; the first to five round wins
  takes the match. Against the computer (easy, normal or hard: it hunts
  you through the maze, banks shots off a wall and dodges shells it sees
  coming), keeping the longest run of rounds won at each level, or two
  players on one device. With sound. Hand-drawn tanks in eight headings
  (a round turret and one gun against a square turret and two), shells
  with a white-hot core, a brick maze with real walls and shadows; a
  hit blasts, stops and shakes the field; the computer plays a demo on
  the title; music with a hurry at match point; reduced motion in the
  pause box (R).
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
  at 10 000 and every 30 000 points, with 8-bit sound and music.
  Three-colour sprites with beating wings over a falling starfield; an
  attract demo on the title; reduced motion in the pause box (R).
- **Skyfire**: an endless vertical scrolling shooter in deep space. Fly
  a small fighter down into the deep sky, zone by zone, with no last
  zone, over a parallax starfield and the metal stations that scroll
  by below (an outpost, a refinery, a fortress). Shoot down drones in
  lines and V shapes, sweeping discs, hovering gunships, hull guns,
  mine layers and hunter drones; from zone 4 STACKERs dive, glow at
  the nose and fire one aimed stack of three bullets on a line, and
  from zone 6 WALLERs cross high and drop whole rows of bullets with
  one gap, marked ahead by brackets. Some waves are led by an
  armoured, shielded or extra-gun elite. Gold enemies drop a lettered
  gun pod, a shield or a bomb, each with a big white letter in a black
  keyline: F gold, R blue and H silver diamonds, an S sky and a B
  bronze round pod. You hold one of three guns, at level 0 or 1: the
  FAN (one shot, then three narrow ones), the RAY (long bolts that
  pierce and pass plating) or the HOUND (darts that home on small
  targets, then the heavies and the boss). A pod of another gun swaps
  to it and keeps the level, one of yours raises it (500 points once
  full), and a lost ship loses a level; from zone 1's leg C the
  heavies are plated (a silver rim; every hit but a RAY bolt's does
  less, with a clink).
  **Zones and legs.** A zone is four legs, about three minutes: leg A
  is a fight, legs B and C are picked on the zone's lane map (2 or 3
  lanes that never cross: a PATROL, a HARD fight, a NEST of elites, or
  a dock with no enemies: TREASURE, a SHOP that sells for scrap, a
  cursed DERELICT, a REPAIR yard), and leg D is 30 s of waves and the
  zone boss, shown at the top of the map. A fight leg ends with a
  WARDEN (a SKIFF or a PICKET: a small hull with one gun and one
  attack, about 8 s to shoot down, gone in 25 s with one pod and the
  share of its points and scrap you shot off). The DANGER meter reads
  0 to 10 as the zone, the leg and time in combat raise it (green to 3,
  gold to 6, scarlet to 10), and the table stops at 10 from zone 6;
  past that the sky brings new rules instead (revenge fire from zone 3, the elite
  tide from 5, bigger waves and rationed shields from 7, regrouping
  sweepers from 8), and the meter adds a level as each comes, at zones
  3, 5, 7, 9, 11 and 13, up to 16 in magenta. From zone 4 every fight
  leg brings a SURGE, warned by a hazard band, a banner and a siren:
  for 15 s waves fly three more fliers, elites shed rings of bullets
  as they fall, and kills fill a pot paid at its end, lost with a ship.
  **Zone bosses** (a core, a carrier or a lancer; from zone 3 in its
  second form, CORE II, CARRIER II, LANCER II, with new hardware)
  fight in three PHASES of one attack each (FAN, STREAM, RING, SWEEP or
  DARTS, named on a plate as each phase breaks): crossing a third of
  its hull clears every bullet and gives a breath, and a phase not
  broken in 15 s sheds to the next with nothing paid (the last one's
  clock running out, the boss escapes with no pod but pays the share
  of it you destroyed, ESCAPED 70%). An armoured hull caps the damage it takes
  (grey sparks and a ring show it), but the armour yields to your
  build: every gun level, item and active past the sixth (a synergy
  counts twice) takes 2/3 s off its least fight time, from 30 s (26 s
  in zones 1 and 2) down to 12 s, shown on its plate (ARMOUR 14S). A
  zone boss downed under that time pays TIME, and one downed with no
  hit on the ship and no bomb pays NO-HIT, 10 000 times the
  multiplier, while a lamp on the plate holds lit. A boss leaves
  three item pods: a passive changes your gun for the run (damage,
  rate, piercing, shattering or seeking shots, wing guns, drones), an
  active charges with kills and fires a pulse, a time dilator, a
  lance, a decoy or missiles. Six pairs form a named SYNERGY that
  changes a rule (SKEWER, PACK, HALO, FORK STORM, WILDFIRE, BACKLASH),
  told on the pod's card before you take it, with a banner, a chime
  and a sigil on the HUD. From zone 3 a leg C lane may hold the
  BEACON: fly it and the zone boss comes as a CHAMPION in one tint
  shown a zone ahead (EMBER fires harder, QUICK fires faster, GILT
  stands half as long again), for a fourth pod, twice the scrap and
  twice the NO-HIT; a champion's armour keeps its full 30 s whatever
  the build.
  **Gates.** After each zone boss the ship reaches a GATE: the run is
  saved, you take one of three boons (SHIELD REFIT, +2 BOMBS, RE-STOCK
  for the next shop, and +1 SHIP at a rung), then BANK or DIVE. BANK
  ends the run as a clear and pays a bonus (30 000 x the gate x your
  ships + 1, doubled at a rung, times the multiplier); DIVE goes on.
  Every point is worth a quarter more each zone dived (X1.25, X1.5,
  ...), shown beside the zone (Z5-C) on the HUD. Every second gate is a
  rung where banking pays double: FIRST LIGHT (gate 2, the old win),
  OUTER DARK (4), THE SEAM (6), then STORM 1, 2, ...; the gate and the
  game over say how many gates lie to the next.
  **Fractures.** From gate 3 to DIVE is to take one of two FRACTURE
  cards, a rule that lasts the run: CROWDED (more enemies in every
  wave), HEAVY SKY (a slower ship, a bomb more), SECOND WIND (elites
  fire a ring as they fall) and THIN HULL (no shields at all), the
  first three to rank III. Each rank multiplies the score by 1.5 on
  top of the depth, so the deep score is bought with the wall that
  ends the run; BANK is the way out. Their sigils sit on the HUD with
  pips for the ranks. The DIVE card names the next zone's boss and
  shows the multiplier with the card.
  Kills build a CHAIN whose gauge drains whenever a leg fights (twice
  as fast while your ship hangs below the QUICK line): 8, 20 and 40
  links score x2, x3 and x5; an empty gauge, a shield hit or a bomb
  drops one tier, a lost ship breaks it. A kill within 3/4 s of an
  enemy arriving scores triple (QUICK) when it leads its group and
  your ship flies above the dashed QUICK line. Kills drop scrap for
  the shops. Three ships, four at most; the score gives more at
  doubling gaps (60 000, 180 000, 420 000, ...).
  **Help, assist and records.** A new pilot's first ships in zone 1
  come shielded (SHIELDED START 3): each NORMAL run that ends before
  zone 1's leg D adds one back (up to 3), each that reaches it takes
  one away, so the help tapers over runs instead of stopping at once.
  CADET, offered from the first run, is a training run: the enemy
  world at three quarters speed, half the waves, every ship shielded,
  bosses at half strength and shorter fights, and it banks itself at
  FIRST LIGHT. SETUP's ASSIST rows slow the enemy world (GAME SPEED
  90, 80 or 70 %; your ship keeps full speed) and give an EXTRA SHIELD
  each zone; an assisted run wears an ASSIST tag and keeps its own
  best. Winning FIRST LIGHT opens HEAT 1 to 3: each starts the run
  with that many fractures at rank I. Each mode keeps its best and its
  splits, and the deepest zone reached. Close the tab or the app at
  any time: the hangar offers RESUME ZONE n from the last gate (a run
  saved after DIVE costs a ship to resume), and a new run asks DROP
  SAVED RUN? first. DAILY flies one seeded run a day, and a seed code
  flies any run again (SEEDED, which records nothing).
  Between runs the fighter waits in a carrier's HANGAR on a launch rail
  (plans: `plans/claude/skyfire-hangar.md`,
  `plans/claude/ui/skyfire-hangar.md`): above the rail the goal pinned
  for you, the mode chip with that mode's best, and six bays that light
  up as you earn them: MEDALS, LOG (each mode's best and its splits),
  ARMORY (the pods, the chain, the synergies), CHART (the deepest zone
  and the map's nodes), SETUP (sound, music, full screen, assist, the
  keys) and DAILY. Banners (a zone, a warning, a phase, an item, a
  medal) lie on a framed plate under the play, the most urgent first.
  Every threat, pickup and your ship carry a black keyline, enemy
  bullets are round with a white core, and everything you must decide
  on is in big letters. Sound and chip music made in code: "Acid
  Drive" in zones 1 and 2, then "Crosswind" (3 and 4), "Ion Storm" (5
  to 8) and "Far Signal" (from 9), stage loops whose tempo climbs with
  the danger, a boss theme that climbs when the boss rages, a calm
  title and jingles (its own level, 3, 2, 1, OFF), and a sound for
  every event, pitched to carry on a phone speaker. All art is drawn
  in code in a retro 8-bit cartridge style, every pixel on the field's
  grid and in the master palette: sprites of up to two layers of three
  colours each, a ship in five bank poses, four-beat enemy idles,
  bosses built from 8 x 8 tiles whose parts open, crack and break,
  hand-drawn blasts of six to eight frames, no blends, and a sky of up
  to four flat bands with dithered seams that warms with the danger
  (plans: `plans/claude/skyfire-retro8.md`,
  `plans/claude/ui/skyfire-hibit-look.md`,
  `plans/claude/skyfire-endless-design.md`,
  `plans/claude/skyfire-round16.md`,
  `plans/claude/skyfire-round17.md`).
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
  the game, m mutes and r switches reduced motion. Swipe anywhere to
  turn and tap to start or go on; held upright, four arrow buttons sit
  under the board, and END GAME and MOTION are in the pause box.
- Minesweeper: pick a board with up/down + enter, 1 2 3, or a tap. Click
  or tap digs, right click or a held finger flags; DIG/FLAG swaps the two
  for taps. Digging an open number whose flags are all placed opens its
  other neighbours. Keys: arrows move a cursor, enter or space dig, f, n,
  esc.
- Merge: arrows or WASD slide, or swipe anywhere; NEW (or n) starts over.
- Bricks: left/right, A/D or the mouse move the sled; space, enter, up
  or a click launch the ball, p pauses, m turns the sound off and on, r
  (or the pause box's switch) turns reduced motion on or off, esc quits
  on the desktop (keeping a new best). On a phone drag anywhere to move
  the sled (upright, there is a strip under the field for it) and tap
  to launch; the speaker button mutes. Left alone, the ready screen
  plays a demo.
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
  on the field fires. Upright, the buttons sit under the field. The
  pause box turns reduced motion on or off (r, or a tap), saved for
  every game; left alone, the title plays a demo until any input.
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
- Swarm: left/A and right/D move the sprayer, space or up sprays (hold
  for steady spray, two jets in the air at most), as does a left click on
  the field; enter starts, p pauses, m (or s) turns the sound off and on,
  esc quits on the desktop (keeping a new best) and pauses in the browser.
  On a phone hold `<` or `>` to move and SPRAY to shoot, both at once (a
  thumb may slide from `<` to `>`); held sideways the move buttons sit
  left of the field and SPRAY right of it, held upright all three sit
  under the field. The pause box turns reduced motion on or off (r, or a
  tap); left alone, the title plays a demo until any input.
- Garden: arrows or WASD move the bot across the floor, space fires
  (hold for auto-fire, one water jet in the air at a time); the mouse
  moves the bot towards the cursor within the floor and its left button
  fires.
  Enter or space starts, p pauses and goes on (and starts from the ready
  screen), m turns the sound off and on, esc quits on the desktop
  (keeping a new best) and pauses in the browser. On a phone drag
  anywhere: the bot moves by the finger's motion (it never jumps to the
  finger) and fires while a finger is down; a second finger does not
  disturb the first. Upright is the natural way to hold it. Left alone,
  the title plays a demo until any input; the pause box has a
  reduced-motion switch (r, or a tap).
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
  DUCK under the field. R (or the pause box's switch) turns reduced
  motion on or off; left alone, the ready screen runs a demo.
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
  right of the frog to hop towards the tap (a mouse click does the
  same). Held sideways, `<` and `>` sit left of the field and UP and DOWN
  right of it; held upright, the four sit in a cross under the field.
  The pause box has END GAME, and r in it turns reduced motion on or
  off; left alone, the title plays a demo.
- Flap: space, up, W or a mouse click flaps; on a phone a tap anywhere
  flaps. The bat bobs until the first flap; enter, or p on the ready
  screen, starts without one. P or the pause button pauses and goes on,
  r (or the pause box's button) turns reduced motion on or off, m (or s)
  turns the sound off and on, esc quits on the desktop (keeping a new
  best) and pauses in the browser. Upright is the natural way to hold it.
  Left alone, the ready screen plays a demo until any input.
- Arena: WASD walk, the arrow keys aim and fire (8 directions, auto-fire
  while held), and the left mouse button held aims at the cursor and
  fires; enter or space starts, p pauses and goes on (and starts from the
  ready screen), m turns the sound off and on, esc quits on the desktop
  (keeping a new best) and pauses in the browser. On a phone two virtual
  thumbsticks appear where the thumbs land: a thumb in the left half
  walks, one in the right half aims and fires, both at once, and each
  keeps its stick wherever it slides; the speaker button mutes. Sideways
  is the natural way to hold it; upright, the arena sits on top with room
  for the thumbs under it. The pause box turns reduced motion on or off
  (r, or a tap).
- Blast: on the ready screen 1 or 2 start one or two players (up and
  down pick, enter, space or p start the one picked). Alone, arrows or
  WASD walk and space or Z drops a lantern; two players, player 1 WASD
  and space, player 2 the arrows and enter. P pauses and goes on, Q on
  the pause screen goes back to the ready screen, r in the pause box
  switches reduced motion, m turns the sound off
  and on, esc quits on the desktop (keeping a new best) and pauses in
  the browser. On a phone a 4-way thumbstick appears where the thumb
  lands and a BOMB button drops: alone, the left half walks and the
  right half drops; with two players each owns a half (left and right
  held sideways; bottom and top held upright, player 2's controls turned
  to face them across the table) with their own stick and BOMB button,
  and each finger keeps the control it landed on. After a game over,
  enter, space or a tap play the same mode again (1 or 2 pick a mode,
  Q goes to the menu).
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
  After a match enter, space or a tap play it again, q goes to the
  menu; r in the pause box switches reduced motion.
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
  keeps the finger off the ship. The pause box turns reduced motion on
  or off (r, or a tap); left alone, the title plays a demo until any
  input.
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
  left click and drag works the same. On the lane map left and right
  (arrows, A, D) pick a node and fire or enter takes it; a tap on a
  node takes it. At the gate up and down pick a boon and fire takes it,
  then left and right pick BANK or DIVE (from gate 3 DIVE opens the two
  fracture cards and BACK); taps work the same. At a dock fly into a pod to take it (a shop's pods cost
  scrap), or into the exit beacon to leave (a boss's pods have one too).
  In the hangar LAUNCH has the focus, so space, J, enter or P flies at
  once (with a run saved it reads RESUME and resumes it; NEW RUN asks
  DROP SAVED RUN? and starts on a second press); up and down (arrows, W, S) move the focus to the bays and back,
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
crates/bricks-core   paddle, ball and brick physics, levels, autopilot
crates/pinball-core  pinball physics: flippers, plunger, bumpers, targets, lanes
crates/rocks-core    rocks rules: wrapping field, ship, shots, splitting rocks, waves
crates/crates-core   crate pushing rules, undo, text levels, best moves
crates/four-core     four in a row rules, computer opponent (alpha-beta), record
crates/swarm-core    fixed shooter rules: swarm march, acid drops, hedges, queen moth
crates/garden-core   garden shooter rules: cogchain on a pot grid, splitting, pests, restore, autopilot
crates/defend-core   missile-defence rules: threats, interceptors, chain blasts, waves
crates/lander-core   lander physics, fuel, seeded terrain with pads, landing rules
crates/lights-core   lights rules: toggling crosses, deals, a fewest-presses solver
crates/runner-core   runner rules: variable jumps, ducking, speed ramp, seeded clearable course, autopilot
crates/rally-core    road racer rules: seeded bending road, islands, bridges, traffic, fuel, stages
crates/hopper-core   steam yard rules: rails, canal, sliding nests, mainspring, autopilot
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
palette of 8-bit console colours, sprites written as rows of palette letters
(three colours plus clear) with frames, flips and hit flashes, clipped
painting with ordered dithering and gradients, a parallax starfield,
chunky explosions, banners and graded title logos. The style guide every
restyle follows is the `rustgame-pixel-art` project skill
(`.claude/skills/rustgame-pixel-art/SKILL.md`). Skyfire is its most
elaborate 8-bit game: sprites stacked from up to two three-colour
layers (`pixel::Layers`), bosses built from tiles, palette swaps and
cycles in place of blends (plan: `plans/claude/skyfire-retro8.md`).
Its earlier hi-bit look (render scale 2, 15-bit ramps, blends; plan:
`plans/claude/ui/skyfire-hibit-look.md`) still draws with
`SKYFIRE_LOOK=hibit` on the desktop until it is removed. Pinball, Bricks, Pong and Snake follow it (plan:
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
