# How does The Binding of Isaac build its floors and decide what drops during a run?

Interpretation: a design study of two systems in *The Binding of Isaac:
Rebirth* (2014) and its expansions *Afterbirth* (AB), *Afterbirth+*
(AB+), *Repentance* (Rep) and *Repentance+* (Rep+), with notes where the
original Flash game (2011) differs. The aim is to understand the
mechanisms and the design reasoning, not to recreate the game: no art,
music, room data or code is collected here, only rules, numbers and
their sources. Researched 2026-12-08.

Version tags used below: **Flash** (original 2011 game and Wrath of the
Lamb), **Reb** (Rebirth), **AB**, **AB+**, **Rep**, **Rep+**. "nr" means
"before Repentance".

Confidence grades: **confirmed** (primary or reverse-engineered source
plus a second independent source), **likely** (one good source),
**unverified** (single weak source or not checked).

---

## Summary

- **Seeds**: a run has one 32-bit start seed shown as 8 characters from a
  32-symbol alphabet (no `5`, `I`, `O`, `U`), with an 8-bit checksum and
  an XOR mask in the string. All randomness uses a family of xorshift
  generators; one seed per stage is derived up front from the start seed
  (14 values from an xorshift chain), so a floor's layout does not depend
  on what the player did on earlier floors, except where generation reads
  player state (coins, keys, health, some items). Confirmed.
- **Floor plan**: a 13 x 13 cell grid with the start room fixed in the
  centre. Target rooms = `min(20, 5 + rand(0..1) + floor(stage * 10/3))`,
  x1.8 (max 45) with Curse of the Labyrinth, +4 with Curse of the Lost,
  +2..3 on Hard. Rooms grow from the start room through a deque; a new
  cell is accepted only if it touches fewer than two occupied cells,
  which prevents loops and 2 x 2 clumps. Large shapes (2 x 1, 2 x 2, L,
  narrow corridors) are offered as rare candidates. A floor needs at
  least 5 dead ends (6 after the first floor, +1 XL, +2 Void); failed
  floors are regenerated (up to 100 tries in the reimplementation).
  Confirmed for Reb to AB+; Rep details partly unverified.
- **Special rooms** fill dead ends from farthest to nearest in a fixed
  order: Boss, Super Secret, Shop, Treasure, (Planetarium in Rep),
  Dice/Sacrifice, Library, Curse, Mini-Boss, Challenge, Arcade/Vault,
  Bedroom; then the Secret Room is placed in an empty cell scored by how
  many rooms it touches, then (Rep) the Ultra Secret Room. Several rooms
  only appear when the player's state allows (full health, 5+ coins, 2+
  keys, low health). Confirmed, one conflict on the Curse Room chance.
- **Room contents** come from hand-authored layout files (STB binaries,
  editable as XML in tools) filtered by stage, room type, shape, required
  doors and a difficulty band; a weighted pick prefers layouts whose door
  set matches exactly, and a used layout's weight drops to 10% for the
  rest of the floor. Confirmed (reimplementation plus modding docs).
- **Items** come from about 25 room-specific pools with per-item weights
  (mostly 1.0, some 0.1 to 0.5). Seeing an item decrements its weight
  (fully in most pools, by 0.5 / 0.4 / 0.1 in a few), touching it removes
  it everywhere; an empty pool falls back to the Treasure pool, then to
  Breakfast. Quality 0 to 4 (Rep) only matters for a few rerolling
  effects, not room generation. Confirmed.
- **Pickups**: each cleared room rolls once from its own award seed:
  22% nothing, 8% card/pill/trinket, 15% coin, 15% heart, 20% key, 15%
  bomb, 5% chest, then 5% battery and 2% sack overrides. Luck (0 to 10)
  adds a second uniform roll scaled by Luck/10, so Luck 10 turns 55% of
  rooms into chests. Hard mode deletes a share of heart drops. No
  inventory-based pity term exists in the room-clear code. Confirmed for
  AB+; Rep changes only partly documented.
- **Fairness levers** are generation-time and visible: free first
  Treasure Room, health-gated rooms that reward or rescue, coin- and
  key-gated rooms, a Devil chance driven by not taking damage and
  damped after each sighting, an Angel/Devil fork that punishes taking
  deals, a Planetarium chance that grows with each Treasure Room
  skipped, and pools that shrink so a run rarely repeats an item.

---

## 1. Seeds and the RNG

### 1.1 Seed format

| Fact | Detail | Source | Confidence |
|---|---|---|---|
| Value range | Start seed is an integer 1 to 2^32 - 1 (0 is invalid and crashes RNG calls) | IsaacDocs `Seeds.GetStartSeed`, `RNG` [6][7] | confirmed |
| Display | 8 characters, shown `ABCD EFGH` | IsaacDocs [6], wiki Seeds [3] | confirmed |
| Alphabet | 32 symbols, all alphanumerics except `5 I O U`; on PC typing I, O, U gives 1, 0, V | wiki Seeds [3] | confirmed |
| Encoding | alphabet `ABCDEFGHJKLMNPQRSTWXYZ01234V6789`; string = 5 bits per char of `((seed XOR 0x0FEF7FFD) << 8) OR checksum` | two independent reimplementations [9][10] | confirmed |
| Checksum | loop: `c = (c + (s & 0xFF)) & 0xFF; c = (2c + (c >> 7)) & 0xFF; s >>= 5` until `s == 0` | same [9][10] | confirmed |
| Platform | same seed gives same run on every platform at the same game version | wiki Seeds [3] | likely |
| Special seeds | 70 named seeds (e.g. `BASE MENT`, `KEEP AWAY`, curse and immunity seeds); typing any seed except some special ones disables achievements | wiki Seeds [3] | confirmed |
| Locked content | an item that the seed would spawn but the save has not unlocked is replaced by an unlocked one, so the same seed can differ between save files | wiki Seeds trivia [3] | likely |
| Flash | no seed entry; the decompiled Flash code calls ActionScript `random(n)` directly | Flash decompile [11] | likely |

The checksum makes typos detectable (`Seeds.IsStringValidSeed` exists in
the API [6]); the XOR mask scrambles the visible string so nearby seeds
do not look alike.

### 1.2 The generator

- **Xorshift with selectable shift triplets.** The game's `RNG` is
  Xorshift; a "shift index" 0 to 80 selects one of 81 (a, b, c)
  triplets; index 35 is "what most of the game's internal functions use"
  [7]. The room-clear pseudo-code seeds with index 35 and comments it as
  `5, 9, 7` [4]. Blade's C# reimplementation uses
  `x ^= x >> a; x ^= x << b; x ^= x >> c` with triplets (5,9,7) for the
  stage RNG, (3,23,25) to derive stage seeds, (5,15,17) for boss rooms,
  (1,5,16) for secret rooms and (1,21,20) for the layout picker [10].
  Confirmed.
- **Float and int draws**: `RandomInt(n) = Next() % n` and
  `RandomFloat = Next() * 2^-32` (constant `0x2F7FFFFE` as a float) [10].
  Likely (one reimplementation, validated against game dumps).

### 1.3 Separate streams and per-floor determinism

- **Stage seeds**: 14 values are drawn in sequence from
  `xorshift(start_seed, 3, 23, 25)`, one per stage [10] (`Program.cs`).
  The API exposes `Seeds:GetStageSeed(stage)` and `ForgetStageSeed`
  [6]. Consequence: Basement II's layout is fixed by the start seed no
  matter how long Basement I took. Likely (reimplementation; API names
  agree).
- **Within a floor** the stage RNG (5,9,7) drives curse roll, room count,
  boss choice, special-room rolls and layout picks; sub-RNGs are spawned
  from it for boss rooms, secret rooms and layout picks [10].
- **Per-room seeds**: each room has an award seed (room-clear drop), a
  spawn seed and a decoration seed (`Room:GetAwardSeed`,
  `GetSpawnSeed`, `GetDecorationSeed`) [8]. The room-clear roll is
  seeded from the room's award seed [4], so the drop for a given room is
  fixed by the seed, not by clear order. Confirmed for the API; the
  "not by order" reading is an inference from the pseudo-code.
- **Per-player streams**: `GetCollectibleRNG`, `GetCardRNG`,
  `GetPillRNG`, `GetTrinketRNG`, and `Entity.GetDropRNG()` exist [7].
  The IsaacDocs RNG page tells modders to derive from the run, level or
  room seed and says seeding from pure randomness "would be a bug" [7].
- **What players can change**: anything the generator reads at floor
  entry (coins, keys, health, held trinkets and items; see section 3),
  Luck and items at room-clear time (section 6), and the order in which
  item pedestals are first seen (pools are run-global, see section 5;
  inference from the mechanism). Curses come from the stage seed, before
  any of that [10].
- **Pill pool**: at run start each pill colour gets an effect fixed for
  the run (9 effects before AB, 13 since) [25].

### 1.4 Flash differences

- Flash generated with unseeded `random()` [11], so runs could not be
  shared. Rebirth's seeds made daily runs, races and seed sharing
  possible; the wiki notes some special seeds were first shared by the
  developers [3].

---

## 2. Floor generation algorithm

### 2.1 Grid

| Version | Grid | Start cell | Source |
|---|---|---|---|
| Flash | 9 x 8, cells numbered `yx` so moves are +-1 and +-10; column x = 0 always empty | 35 | Boris [1], confirmed by Flash decompile [11] |
| Reb to Rep+ | 13 x 13, index `x + 13 y` (0..168) | centre (6,6) | reimplementation [10]; wiki Red Key: "The starting room of a floor is always in the center of the 13x13 area" [20] |

Rep's API constant `MAX_GRID_ROOMS = 507` = 3 x 169, consistent with
three 13 x 13 "dimensions" (main floor plus mirror/mineshaft-style
alternates) [8b]. Confirmed for 13 x 13; the dimension reading of 507 is
an inference.

### 2.2 Room count

**Reb to Rep** (Blade's pseudo-code on the wiki [2] and his C#
reimplementation [10] agree; "stage" is the floor number 1 to 12,
Basement I = 1, The Void = 12):

```
rooms = min(20, 5 + rand(0..1) + floor(stage * 10 / 3))
if Labyrinth:   rooms = min(45, floor(rooms * 1.8))
elif Lost:      rooms += 4
if Void:        rooms = 50 + rand(0..9)
if Hard:        rooms += 2 + rand(0..1)
```

| Floor | Normal | Labyrinth (XL) | Hard adds |
|---|---|---|---|
| 1 (Basement I) | 8-9 | 14-16 | +2-3 |
| 2 | 11-12 | (not on 2nd floors) | +2-3 |
| 3 | 15-16 | 27-28 | +2-3 |
| 4 | 18-19 | - | +2-3 |
| 5 and later | 20 (cap) | 36 | +2-3 |
| 12 (Void) | 50-59 | - | +2-3 |

Values computed from the formula. Curse of the Lost adds 4 after the
cap. The start room is not counted (it is placed before the counter
starts [10]).

**Flash**: `f6 = Math.min(20, random(2) + 5 + _root.chaps * 2.6)` [11];
Boris reads this as 7 or 8 rooms on the first floor, rising by 2 to 3
per floor [1]. Confirmed (decompile and article).

### 2.3 Dead-end minimum

```
min_dead_ends = 5
if stage != 1:  +1
if Labyrinth:   +1
if Void:        +2
if Voodoo Head (Rep): +1
```

Source: wiki pseudo-code and prose [2], same in C# [10] (Voodoo Head is
Rep-only, wiki only). Confirmed. The reason is capacity: every special
room except the Secret and Ultra Secret rooms needs its own dead end.

### 2.4 Expansion (Reb to AB+, per Blade's reimplementation [10])

1. Place the start room (1 x 1) at the centre; it does not count.
2. Keep a deque of rooms to expand. Pop from the end.
3. For the popped room, list **candidates**: for each door slot (4 for
   1 x 1, up to 8 for 2 x 2), the neighbouring cell as a 1 x 1, plus
   each larger shape that could cover that cell, each offered only with
   a 1-in-N chance (N = 24 to 72 depending on shape and offset; e.g. a
   2 x 1 sideways 1/48, a 2 x 2 at each of two offsets 1/24, an L 1/36
   or 1/72, narrow corridors 1/24). Shapes are offered only if the
   floor's layout files contain that shape in the current difficulty
   band ("enabled shapes"). Shuffle the candidates.
4. **How many children**: the start room wants 2 or 3 (or every
   candidate if the target is above 15, which echoes Boris's note that
   the Flash game re-queued the start room on large maps [1]); any other
   room wants `sum of four coin flips` = 0 to 4 (binomial, mean 2),
   capped at the candidate count.
5. **Accept a candidate** if its whole footprint is empty and in bounds,
   the target cell has **fewer than two occupied neighbours**, and every
   neighbour it touches has a matching door there. On XL floors and in
   the Void the neighbour rule is waived with a 1/10 chance (so those
   maps can have loops and clumps). The cell above the start room is
   reserved on the Dark Room / Chest stage for the Mega Satan door.
6. Push the new room to the **end** of the deque (expanded next) with
   2/3 chance, or to the **front** (expanded last) with 1/3. This mixes
   long depth-first corridors with breadth.
7. Stop when the target count is reached or the deque is empty.
8. Each room's **distance** is its parent's distance + 1 (path length in
   rooms, big rooms count as one). The wiki talk page measured the same
   thing empirically: "the game uses simple room count" [2b].
9. **Dead ends** = rooms (not the start) with fewer than two neighbours
   and no children. If there are fewer than 5, up to 5 attempts add an
   extra 1 x 1 dead end next to an existing room. Dead ends are sorted by
   distance, farthest first, with an unstable selection sort.
10. **Retry**: if dead ends < minimum, or any later step cannot place a
    required room or find a layout, the whole floor is regenerated; the
    reimplementation gives up after 100 tries [10]. What the game does on
    the 100th failure is not documented.

Confidence: likely-to-confirmed. The C# was "validated against dumps"
of real game floors (the repo ships a dump file and compares layouts
[10]); the wiki pseudo-code by the same author matches it. It is AB+ era
(commits Feb to Apr 2020); Rep changes are not covered by it.

**Flash version** (Boris [1]): breadth-first queue from cell 35; for each
of four neighbours skip if occupied, skip if it already has more than one
filled neighbour, stop at the room count, else 50% skip; place and
enqueue. Rooms that add nothing become dead ends. Restart if the count
is wrong or the boss room is adjacent to the start. Secret room: random
search for an empty cell next to at least three rooms and no end rooms,
relaxing after 300 and 600 attempts. Confirmed (article cites the
decompile and the original programmer, Florian Himsl, who also explains
it in the video "Binding of Isaac: Room Generation Explained!" [12]).

### 2.5 Room shapes

| Shape (enum) | Cells | Notes |
|---|---|---|
| `1x1` | 1 | default; Flash only had this |
| `IH`, `IV` | 1 | narrow horizontal / vertical corridor (doors on 2 sides only) |
| `1x2`, `2x1` | 2 | tall / wide |
| `IIV`, `IIH` | 2 | long narrow corridors |
| `2x2` | 4 | |
| `LTL`, `LTR`, `LBL`, `LBR` | 3 | 2 x 2 minus one corner |
| Closet | 1 | not a shape: a rare dead-end 1 x 1 layout (AB+) |

Sources: IsaacDocs `RoomShape` (13 values incl. `NUM_ROOMSHAPES`) [8c];
wiki Rooms [13]: AB added L rooms, narrow hallways and tiny rooms, and
clearing a 2 x 2 or L room gives two active-item charges. Closets: "rare,
small, dead end Normal Rooms" with layouts weighted 0.1 (rare), 0.25 or
0.5 (uncommon), 1.0 (common) per an editor comment on the wiki [14].
Large rooms may create loops because only the door cell is checked
against the neighbour rule (Boris [1]). Boris also reports that after a
large room is placed there is a 95% chance its shape is removed from
further consideration [1]; this is not visible in the C# [10], so treat
it as unverified for AB+.

Large boss rooms (Rep: Tuff Twins, Great Gideon, The Shell in 2 x 1;
Hush and Delirium 2 x 2) must still be dead ends; the dead end is
resized to the layout's shape at placement (`DequeueDeadend` "also
resizes the deadend ... most deadends get changed to a 1x1") [2][15].

---

## 3. Special room placement

### 3.1 Order and rules

Special rooms take dead ends in this order; each takes the **farthest**
remaining dead end that fits its layout's shape and doors. If a roll
fails, the dead end goes back for the next type. When dead ends run out,
remaining types are skipped. Sources: wiki prose and pseudo-code [2],
C# [10]. Odds below are per floor.

| # | Room | Chance / condition | Stage limits | Conf. |
|---|---|---|---|---|
| 1 | Boss | always; XL floors place a second boss room adjoining the first | all | confirmed |
| 2 | Super Secret | always; 2 with Luna (Rep) | all | confirmed |
| 3 | Shop | always | stages 1-6; 7-8 with Silver Dollar; Ch.5 with Holy/Wicked Crown (Rep); not on 3rd+ Victory Lap | confirmed |
| 4 | Treasure | always; 2 on XL | stages 1-6; 7-8 with Bloody Crown; Ch.5 with Holy/Wicked Crown (Rep) | confirmed |
| 5 | Planetarium (Rep) | base 1%, see 3.4 | Ch.1-3 (Ch.4 with Telescope Lens) | confirmed |
| 6 | Dice or Sacrifice | `1/7`, plus independent `1/4` if health >= heart containers (total 5/14 = 36%). Type: Dice if `1/50`, or `1/5` with 2+ keys (total about 22%) | stage < 12 | confirmed |
| 7 | Library | `1/20` (5%) | all with dead ends | confirmed |
| 8 | Curse | **conflict**: prose 1/7 (nr) / 1/4 (Rep); pseudo-code and C# test `Rng() & 1 == 0` = 1/2 | | conflicting |
| 9 | Mini-Boss (Sins) | `1/4`, plus `1/3` on floor 1 (total 1/2) | | confirmed |
| 10 | Challenge | only if health >= heart containers; never floor 1; 50% on floor 2; always on later floors; Boss Challenge on 2nd floor of a chapter | stage > 1 | confirmed |
| 11 | Arcade or Vault | only with 5+ coins on the 2nd floor of a chapter (stages 2,4,6,8); Vault instead if `1/10` or `1/3` with 2+ keys (40%). Rep: 2+ keys alone can still give a Vault | | confirmed |
| 12 | Bedroom (clean or dirty, 50/50) | `1/50`, plus `1/5` when nearly dead (<= half red heart and no soul hearts, or no red containers and <= 1 soul heart): about 22% | stages 1-6 | confirmed |
| 13 | Secret | always (see 3.2); +1 with Fragmented Card (AB+) or Luna (Rep) | all | confirmed |
| 14 | Ultra Secret (Rep) | always if a valid spot exists (see 3.3) | all | confirmed |
| 15 | Grave room | Dark Room only | | confirmed |

The Chest, Dark Room and Void get only Boss and Secret/Super Secret
rooms (plus the Grave room) [2]. The "second chance" rolls are
independent, not additive [2]. AB+ code contains dead flags meant to
raise Library odds after touching a book and Curse odds after visiting
a Devil room; they are never set, and Rep removed them [2].

Empirical order from start to far end, observed by a wiki editor in
2020, matches the reverse of the placement order (Bedroom nearest, Boss
farthest) [2b]. Later editors found exceptions (a Vault farther than the
Treasure room), and one plausible explanation is that a type whose
chosen layout needs a door on a side the far dead end lacks skips to a
nearer one; the C# supports that, because `PopDeadEnd` takes the layout's
shape and doors [2b][10]. Likely.

Treasure Room subtype (AB+ C#): a `1/100` roll, or 15% with Golden Horse
Shoe, gives the "two items, take one" variant [10]; the wiki gives no
number ("rare chance") [16]. Likely. The first floor's Treasure Room
needs no key; later ones do [16]. Shop: in Rep, Normal mode always uses
the highest unlocked shop level; Hard picks any unlocked level, with a
1/256 rare-shop roll [17].

### 3.2 Secret Room scoring (Reb to AB+)

From the C# [10] and the wiki prose [2]:

```
for each empty cell (not blacklisted):
    w = 10 + rand(0..4)
    for each of 4 neighbours that is a room:
        if that room has no door on this side: w -= 100
        else neighbours += 1
    skip if neighbours == 0 or w < 0
    if neighbours < 3: w -= 3
    if neighbours < 2: w -= 3
pick uniformly among cells with the highest w
```

Blacklist: cells next to a Boss, Secret or Super Secret room (and the
start room in the Chest / Dark Room) [2][10]. Effect: 3- and 4-neighbour
cells tie (wiki: "equally as likely" [18]); a 2-neighbour cell (7..11)
wins only if it out-rolls every 3+ cell; a 1-neighbour cell (4..8)
almost never wins unless nothing else is available, which matches
players' observations [2b][18]. Confirmed.

### 3.3 Ultra Secret Room and red rooms (Rep)

- Not connected to any room; reached by opening **Red Rooms** with Red
  Key, Cracked Key, Soul of Cain and similar, or by teleporting [18].
- Placement (empirical, wiki): prefers spots whose adjacent red rooms
  connect to 3+ normal rooms; "a specific 3+ room location is 11.5x more
  likely than a specific 2 room location", a figure the editors derived
  by applying the Secret Room scoring and checking it by testing. Cannot
  touch red rooms that lead to Secret, Super Secret or Curse rooms, or
  invalid sides (boss rooms, sides of narrow rooms). May fail to
  generate if no spot is valid [18]. Likely.
- Red rooms created by Red Key have a 10% chance to be a special room;
  a door leading outside the 13 x 13 area goes to the **I AM ERROR**
  room [20][21].

### 3.4 Devil and Angel rooms (after the boss)

Devil chance (wiki table [19]):

| Factor | Effect |
|---|---|
| Base | 1% |
| No red-heart damage on the whole floor | +99% |
| No red-heart damage in the boss fight | +35% |
| Bombed a beggar on this floor | +35% |
| Bombed a shopkeeper on this floor | +10% |
| Pentagram / second Pentagram | +20% / +10% (nr AB values halved) |
| Black Candle, Book of Revelations, Book of Belial | various (+12.5% to +35%) |
| Goat Head | guaranteed; Eucharist (AB+): guaranteed and always Angel |
| Deal door seen two floors ago | x0.5 |
| Deal door seen last floor | x0.25 |

- Doors only appear from the 2nd floor of Chapter 1 to Chapter 4 (an XL
  first floor can show one after its second boss) [15][19].
- Only red-heart damage counts; self-damage (blood donation, Sacrifice
  room in Rep) does not [19].
- **Angel vs Devil**: an Angel room is possible only if a Devil door has
  appeared before and no deal was taken; then a series of independent
  coin flips: base 50%, +50% if 10 coins went to the shop's donation
  machine this floor, +25% for each Key Piece, +25% for killing a Devil
  Beggar (nr+) or paying out a normal Beggar; paying out a Devil Beggar
  counts against [23]. Rep: if the first offered Devil room is not
  entered, the next offer is guaranteed to be an Angel room [19].
- Deals cost 1 or 2 red heart containers, 3 soul hearts if the player has
  none (Rep: mixed prices when short) [19].

Confidence: confirmed (single wiki but detailed and cross-referenced;
API `GetAngelRoomChance` says "the actual effective chance for a deal to
be an Angel room is 50% plus this value" [8d]).

### 3.5 Planetarium chance (Rep)

Base 1%; +20% for each floor descended, -20% for each Treasure Room
entered (so +20% per Treasure Room skipped, floor 0%); Telescope Lens
+24%, Crystal Ball +15% (+100% if a Treasure Room was skipped), Magic 8
Ball +15%; entering a Planetarium resets it to 1% (10% with Telescope
Lens). Not in Chapter 4+ without Telescope Lens [24]. Confirmed.

### 3.6 Other Rep areas

- **Alternate path** (Downpour/Dross, Mines/Ashpit, Mausoleum/Gehenna):
  after the "A Secret Exit" unlock a key-locked door appears in the boss
  room of each Ch.1-3 floor; it never closes [26]. Alt Treasure Rooms
  hold at least two items, one hidden [13].
- **Mirrored World** (Downpour II / Dross II): the same floor flipped left
  to right, entered as a ghost through a mirror; its Treasure Room holds
  Knife Piece 1 [27]. **Mineshaft** (Mines II, with Knife Piece 1 held):
  a double-sized room with a broken rail; three Rail Plates on the floor
  repair it and a minecart leads to an area where items are disabled and
  Knife Piece 2 waits, with Mother's Shadow chasing on the way out [5][56]. Both are reached by
  special doors (`ROOM_MIRROR_IDX = -100`, `ROOM_MINESHAFT_IDX = -101`)
  [8b].
- **I AM ERROR**: off-grid room (index -2), reached by glitch-style
  effects or the red-room boundary; always has an exit [21].

---

## 4. Room layouts and stage types

### 4.1 Layout files

- Rooms are hand-authored in binary **STB** files per stage (Reb used
  its own STB variant, AB onward a shared one), under
  `resources/rooms`; mods add rooms in `content/rooms` with the same file
  name. Community editor: Basement Renovator, which also uses XML for
  configuration [28].
- Per-layout metadata (IsaacDocs `RoomConfig_Room` [8e]): Type, Variant,
  Subtype, Shape, Doors (bitmask of valid door slots), Difficulty ("0
  means this room cannot show up naturally"; normally 1, 5, 10, 15, 20),
  Weight, InitialWeight, StageID, spawn list.
- Basement alone had 174 normal rooms when Boris wrote in 2020 [1].

### 4.2 How a layout is picked (C# `RoomsProvider.GetRandomRoom` [10])

1. Filter by stage file, room type, shape (or any), variant range,
   difficulty range, required doors (layout must have at least the doors
   the floor plan needs) and subtype.
2. Sum the weights of all candidates and of the **exact-door matches**.
3. If there are exact matches, use them with probability
   `matchWeight / totalWeight * 9.99` (so almost always), else use all
   candidates; pick by weight.
4. If the call asked to reduce weight, multiply the chosen layout's
   weight by 0.1 (floor 1e-7). Weights reset at the start of each floor
   (`ResetWeights` for the stage and for the shared special-room file).

Result: a layout rarely repeats on the same floor, exact door matches
avoid walls where a door could be, and authors control rarity by
weight. Likely (one reimplementation; Repentogon's `GetRandomRoom` has
the same parameters incl. `ReduceWeight` [29]).

### 4.3 Difficulty bands per floor

| Mode / floor | Reb | AB / AB+ | Rep |
|---|---|---|---|
| Normal, 1st floor of chapter | 1-5 | 1-5 | 1-5 |
| Normal, 2nd floor | 5-10 | 5-10 | 5-10 |
| Hard, 1st floor | 5 | 5 | 1-10 (1 and 10 rarer) |
| Hard, 2nd floor | 10 | 10-15 | 5-15 (5 rarer) |
| XL floor counts as | 1st floor | 1st floor | both |
| Ch.5-6 count as | 1st floor | 1st floor | 2nd floor |
| Void | 5-10 / Hard 5-15 | same | adds 20; Hard 5-20 |

Source: wiki [2]; C# matches AB+ [10]. Confirmed for AB+, Rep values
from the wiki only (likely).

### 4.4 Stage types (alternate skins)

- Each chapter has a base stage and unlockable variants (Basement /
  Cellar / Burning Basement; Caves / Catacombs / Flooded Caves; Depths /
  Necropolis / Dank Depths; Womb / Utero / Scarred Womb) plus Rep's alt
  path chapters [30]. Cellar unlocks by defeating every Basement boss;
  Burning Basement (AB+) by defeating Mom's Heart 11 times [31].
- Choice (AB+ C#, helper present but commented out in the test harness):
  from the stage seed, variant 1 if the seed is even, variant 2 if
  divisible by 3, else variant 0: about 1/3 each when all are unlocked
  [10]. Unverified (the code path is not exercised in the repo); the
  wiki does not state odds, and a 2016 Steam thread only guesses [32].
- Repentance variants are separate stage IDs with their own room files;
  Basement-style room sets are shared across a chapter's variants with
  substitutions (Closet page shows Cellar reusing Basement closets with
  swaps) [14].

### 4.5 Curses

| Curse | Effect on generation |
|---|---|
| Labyrinth | 1st floor of a chapter only; merges two floors: x1.8 rooms (max 45), +1 dead end, two Boss and two Treasure rooms, counts as two floors |
| Lost | hides map (Reb+), +4 rooms (Flash: only +4 rooms) |
| Darkness, Unknown, Maze, Blind | no layout change (Maze swaps rooms with identical door sets at runtime) |
| Cursed | challenge / seed only; all doors become curse doors |
| Giant (Rep, unused) | merges rooms into large shapes; disabled because it made "buggy or unfair rooms" |

Chance per floor, by progress [33]: New game 1/80 (Hard 1/10); after
Mom 1/30 (1/5); after "Everything Is Terrible" 1/10 (1/3); after
Isaac 1/5 (Hard: 1/2 nr, 1/3 Rep). Then one of six curses uniformly; if
Labyrinth is rolled where it cannot apply, the floor gets no curse. The
C# confirms the 1/5 and 1/2 full-unlock values and the 1-in-6 pick [10].
Black Candle blocks curses. Confirmed.

### 4.6 Progression across a run

Chapters 1 to 4 have two floors each (Rep adds a parallel alt chapter
1.5 to 3.5), Chapter 4.5 (??? / Corpse), Chapter 5 (Cathedral / Sheol),
Chapter 6 (Chest / Dark Room), and endgame floors (Void, Home) [30]. The
fork into later chapters and alt paths is gated by save-file unlocks
(achievements), so early runs are shorter and simpler; new bosses,
variants, pickups and items join the pools only when unlocked. Unlocked
content also raises the curse rate (table above). McMillen described the
intent in 2012: "Instead of using traditional difficulty settings, I
simply made the game adjust to players as they played," adding content
as players progress [34]. Confirmed.

---

## 5. Item pools

### 5.1 Pools

Normal/Hard pools (wiki [35]): Treasure Room (largest; default for any
room without its own pool, e.g. crawl spaces, challenge rooms, Boss
Rush; also the fallback), Shop, Library, Curse Room, Boss, Secret Room,
Devil Room, Angel Room, Golden Chest (also Vault), Red Chest, Beggar,
Devil Beggar, Key Master, Bomb Bum (AB), and in Rep: Planetarium, Ultra
Secret, Crane Game, Shell Game, Rotten Beggar, Battery Bum, Old Chest,
Wooden Chest, Mom's Chest, Baby Shop. Greed mode has its own nine.
`itempools.xml` also has unused `bossrush`, `challenge`, `dungeon`
pools (nr) [35]. The API's `ItemPool:GetPoolForRoom(RoomType, Seed)`
maps room type to pool [8f]. Confirmed.

**Set drops** bypass pools: e.g. Sins drop fixed items, Mom always drops
The Polaroid and The Negative once unlocked, machines have fixed prizes;
most set drops only spawn if not already obtained [35].

### 5.2 Weights and removal

- Each entry has a **Weight** (almost all 1.0; examples in Rep Treasure
  pool: Epic Fetus, Mega Mush, Pyro, Skeleton Key, Spindown Dice at 0.1;
  Mom's Knife, Holy Mantle, The Mind at 0.2; Gello, Eternal D6 at 0.5)
  [35].
- `itempools.xml` entries carry **DecreaseBy** and **RemoveOn**: after an
  item is generated its weight drops by DecreaseBy; below RemoveOn it can
  no longer appear (2016 tests on AB) [36].
- Decrement on sight, by pool [35]:

| Decrement | Pools |
|---|---|
| 50% | Beggar, Bomb Bum, Curse Room, Devil Beggar, Key Master, Battery Bum (Rep), Shop (nr only), Mom's Chest (Rep) |
| 40% | Golden Chest, Red Chest, Ultra Secret (Rep), Old Chest (Rep) |
| 10% | Library, Crane Game (Rep) |
| 100% | all others (Treasure, Boss, Devil, Angel, Secret, Shop in Rep, ...) |

- Touching an item removes it from **all** pools [35][36].
- **Conflict**: the wiki says a sighting decrements the item in every
  pool that contains it [35]; the 2016 Steam tests found sightings did
  not affect other pools [36]. Different versions may explain it.
- Cycling pedestals (Glitched Crown) count every shown item as seen [35].

### 5.3 Empty pools, rerolls, duplicates

- API: if a pool "has run out of repicks" the game tries the Treasure
  pool (Rep+: a caller-supplied backup pool), then returns **Breakfast**
  [8f]. Wiki: once the Treasure pool is empty it only yields Breakfast;
  other empty pools fall back to Treasure items [37]. Confirmed.
- Rerolls (D6 and kin) draw a new item from the room's pool; because the
  new item is "seen", rerolling consumes the pool. Shop example: in nr,
  a Shop item could reappear once after a reroll (0.5 decrement); in Rep
  it never reappears [35]. Restock machines guarantee 4 rerolls, then
  50% per further reroll to break [38].
- Duplicates happen only via set drops, Breakfast fallback, partial
  decrement pools, or rare exploits (e.g. The Small Rock from tinted
  rocks in nr) [35][39].
- Same seed, different order: since pools are global, visiting a Shop
  before the Treasure room can change what the Treasure room shows
  (inference from global, decrement-on-sight pools; not stated as such
  by a source).

### 5.4 Quality (Rep)

Hidden 0 to 4 per item in `items_metadata.xml` [40]. It affects only
specific effects: Sacred Orb rerolls quality 0-1 and 33% of quality 2;
Tainted Lost rerolls 20% of quality <= 2; stacked NO! rerolls quality 0;
Poker Chip (Rep+) upgrades chest items; Bag of Crafting uses it; Tainted
Bethany's Birthright wisps are quality 3+ [40]. No source found that
room generation or a room type filters by quality. Confirmed for the
list; absence of room gating is "not found", not proven.

---

## 6. Pickups and other drops

### 6.1 Room clear award (AB+ pseudo-code by Blade, on the wiki [4])

```
rng = RNG(room.AwardSeed, shift 35)
p = rng.float()                       -- 0..1
if LuckyFoot: p = p * 0.9 + 0.1
luck = clamp(player.Luck, 0, 10)
p = rng.float() * luck * 0.1 + p      -- Luck widens the range to 0..2
if LuckyToe: p = p * 0.9 + 0.1        (0.98/0.02 if also Lucky Foot and luck > 0)
```

| p range | Reward | Base chance |
|---|---|---|
| < 0.22 | nothing | 22% |
| 0.22-0.30 | card 1/3, else trinket 1/2, else pill | 8% |
| 0.30-0.45 | coin (to 0.50 with Rib of Greed) | 15% |
| 0.45-0.60 | heart (Daemon's Tail: 80% become key) | 15% |
| 0.60-0.80 | key | 20% |
| 0.80-0.95 | bomb | 15% |
| >= 0.95 | chest | 5% |

Then, only if something was awarded: 1/20 becomes a Lil' Battery (+1/15
with Watch Battery), 1/50 becomes a sack (grab bag); trinket overrides
(Ace of Spades, Safety Cap, Match Stick, Child's Heart, Rusted Key 1/10
each, first that fires wins), Smelter 1/50 trinket; Guppy's Tail,
Contract From Below (extra copies, chance of nothing), Broken Modem
(1/4 extra copy) [4].

Hard mode: heart rewards become nothing with 65% in this code (wiki
prose: 66% nr; Rep 33% or 34% depending on page) [4][41]. Before update
1.03 Hard mode cut all pickups, not only hearts [41].

**Effect of Luck** (computed by simulation of the formula above, before
the battery/sack overrides; not from a source):

| Luck | nothing | card/pill/trinket | coin | heart | key | bomb | chest |
|---|---|---|---|---|---|---|---|
| 0 | 22% | 8% | 15% | 15% | 20% | 15% | 5% |
| 1 | 17% | 8% | 15% | 15% | 20% | 15% | 10% |
| 2 | 12% | 8% | 15% | 15% | 20% | 15% | 15% |
| 5 | 5% | 4% | 11% | 15% | 20% | 15% | 30% |
| 10 | 2% | 2% | 6% | 8% | 14% | 13% | 55% |

So Luck mostly converts "nothing" into chests, one step at a time
(about +5% chest per Luck point up to 3).

Rep note: Rep+ co-op sums luck of on-screen characters [42]. The wiki
does not mark the pseudo-code as Rep-accurate; the heart cut differs,
so other Rep details may too. Likely for Rep.

### 6.2 Pickup variants (wiki tables; mostly the chance among random
pickups of that kind)

| Kind | Variants (Rep values unless noted) | Source |
|---|---|---|
| Hearts | Red 40%, Half Red 40%, Soul 6.7%, Double 5% (Rep; 2% Hard), Half Soul 2.2%, Eternal 1.8%, Rotten 1.7%, Scared 0.9%, Blended 0.9%, Gold 0.6%, Black 0.5%, Bone 0.5% | [43] |
| Coins | Penny 91.7%, Nickel 4.9%, Dime 1.0%, Sticky Nickel 0.9%, Lucky Penny 0.9%, Golden Penny 0.5% (Rep+ table; Rep and AB+ tabs differ slightly) | [44] |
| Keys | Key 96.1%, Golden 2.0%, Charged 2.0% | [45] |
| Bombs | Bomb 74.8%, Double 12.5%, Troll 9.9%, Mega Troll 1.8%, Golden 0.9%, Golden Troll 0.1% | [46] |
| Batteries (Rep) | Micro 65% (80% Hard), Lil' 33%, Mega 1%, Golden 0.8% | [47] |
| Cards | tarot 66.7%, reversed tarot 11.2% (Rep), face 7.7%, soul stones 6.0%, runes 3.6%, special 3.5% | [48] |
| Trinkets | 2% golden (Rep) | [49] |
| Sacks | Grab bag 99% (contents: 35% key, 27% penny, 26% bomb, 7% card/rune, 6% battery); Black sack 1% | [50] |

The heart percentages sum to about 100.8%, a sign of measured or rounded
values. Treat all variant odds as likely, not exact.

### 6.3 Chests (Rep)

| Chest | Opens with | Contents |
|---|---|---|
| Brown | free | 78% 2-3 pickup batches (coins 1-3 35%, bomb 30%, heart 20%, key 15%), 10% trinket, 10% pill, 1% chest, 1% locked chest |
| Locked (gold) | key | 20% Golden Chest item, 58% 2-6 batches, 10% trinket, 10% card, 1% chest, 1% locked chest |
| Red | free | 10% Red Chest item, 5% teleport to deal room, 13% spiders, 13% Mega Troll Bomb, 15% two troll bombs, 15% two pills, 15% 1-2 soul hearts, 14% blue flies/spiders |
| Bomb (stone) | explosion | as locked |
| Eternal | key, reopens | as locked; 25% nothing, guaranteed at least one payout (Rep) |
| Mega | | replaces 0.83% of locked chests |

Source: wiki Chests [51]. Likely (many rows; contents are complex and
item-modified).

### 6.4 Other sources

| Source | Drop | Ref |
|---|---|---|
| Tinted rock (1 per room max) | 10% The Small Rock (if unlocked); else soul hearts, keys, bombs in combos (e.g. 27% one soul heart, 16% two); 17% locked chest, 1% chest | [39] |
| Super Special rock (AB+) | two tinted-rock rolls | [39] |
| Fire place | 25% (Hard Rep 10%): coins 75% / hearts 25%; blue/purple fires 25% soul heart | [52] |
| Poop | 10%: coin 7.5%, heart 2.5%; golden poop 5-7 coins | [53] |
| Slot machine (1 coin) | Normal: 54% nothing, 11% one coin, 9% heart, 6% two coins, 5% bomb, 5% pill, 3% key, 0.5% A Dollar, flies; 2% explodes; Hard halves wins; Lucky Foot x1.4 | [38] |
| Beggar (coins) | per payout: 16.6% heart, bomb, key each, 25% card, 12.6% food item, 12.6% Beggar pool item (then leaves); Rep Hard: first payout needs 6+ donations, later 3+ | [54] |
| Devil Beggar | Rep Normal pays between 1 and 7, guaranteed by 8 | [54] |
| Champion enemies | drop a pickup matching their colour on Normal; 33% on Hard; none in Greed | [55] |
| Boss | Boss pool item (set drop if one exists); hearts on Normal; Hard nr: only champion bosses drop hearts | [15][41] |

### 6.5 Pity and balance systems

What the sources support:

- **No inventory-based pity in room clears**: the AB+ room-clear code
  reads only RNG, Luck, items/trinkets and difficulty; there is no term
  for having 0 keys or 0 bombs [4]. A targeted search found no source for
  a key/bomb pity counter. Status: not found (absence of evidence).
- **State-aware generation** (section 3.1): the Challenge room and the
  extra Sacrifice/Dice roll need full health (reward healthy play); the
  Bedroom gets an extra 1/5 roll when nearly dead (rescue); Arcade/Vault
  need 5 coins and favour Vaults with 2+ keys; Dice favoured with 2+
  keys [2].
- **First floor kindness**: Basement I's Treasure Room needs no key [16];
  floor 1 has the extra Mini-Boss roll and no Challenge room [2]; no deal
  door on floor 1 [19].
- **Deal pacing**: x0.5 / x0.25 penalties after a sighting stop deals
  from appearing every floor; no-damage bonuses make the deal a reward
  for clean play [19].
- **Skip compensation**: Planetarium +20% per skipped Treasure Room [24];
  Rep's first-deal skip guarantees an Angel offer next [19].
- **Guaranteed payouts**: Devil Beggar by the 8th donation (Rep Normal),
  Eternal Chest at least once (Rep), Restock machine 4 rerolls [38][51][54].
- **Pill pool balance**: each run's 13 pill effects include five class-3,
  two class-2, two class-1 and one class-0 effect, three random [25].
- **Devil deal price fallback**: deals cost soul hearts when the player
  has no red containers, so they are never simply unavailable [19].

---

## 7. Design reading

Why the systems give variety and still feel fair:

1. **Structure is fixed, content is random.** Every floor has the same
   guaranteed set (Boss, Treasure, Shop, Secret, Super Secret) and a
   predictable topology rule (boss far away, specials on dead ends,
   secret rooms where several rooms meet). Players learn to read the map
   (where a secret room must be) while the contents change. The
   neighbour rule keeps maps tree-like, so every dead end is a real
   choice and backtracking costs are bounded.
2. **Authored rooms, random assembly.** Hand-made layouts carry the
   design quality (fair enemy placement, door paths kept clear; secret
   room entrances are never blocked [18]); the generator only chooses
   which one and avoids repeats with the 0.1 weight cut. Difficulty
   bands tie layouts to depth.
3. **A run-wide memory of items.** Removing seen items means a run
   rarely repeats and every reroll has a cost; partial decrement in
   Shop/Beggar pools lets cheap staples recur. Weights below 1 keep
   build-defining items rare without removing them.
4. **Resources are the real economy.** Keys open Treasure rooms, shops,
   chests and alt paths; bombs open secret rooms and tinted rocks; coins
   buy shop items, Arcade access and Angel odds. The room-clear table
   gives keys the largest single share (20%) because keys gate the most
   content. Each resource has several sinks, so spending is always a
   trade-off.
5. **Risk and reward are explicit.** Devil deals trade max health for
   power and close the Angel path; curse rooms hurt on entry; Sacrifice
   rooms trade health for escalating rewards; slot machines and beggars
   are visible gambles with known costs. Avoiding damage is rewarded
   twice (deal chance, Challenge and Sacrifice access).
6. **Luck is a stat, not a secret.** It shifts the drop curve in a way
   the player can feel (more chests), within a cap (0 to 10).
7. **Unlocks widen the game slowly.** New stages, items, curses and
   harder curse rates arrive with achievements, so first runs are
   simpler and later runs richer.

### Lessons for a small roguelite

- Use one seed, derive one seed per floor up front, and give each system
  (layout, room drops, item pools, enemy behaviour) its own stream, so a
  change in one does not shift the others and seeds stay shareable.
- Grow the map on a small grid from the centre, reject cells with two or
  more neighbours, demand a minimum number of dead ends and regenerate
  on failure; it is simple, fast and produces readable trees.
- Put the boss on the farthest dead end and special rooms on the next
  ones in priority order; let low-priority rooms be optional rolls.
- Keep authored room layouts small and many; filter by doors needed and
  depth band; damp repeats within a floor.
- A single uniform roll split into bands is an easy, tunable drop table;
  a second roll scaled by a stat gives a gentle, visible upgrade path.
- Track seen items per run and fall back to a harmless default when a
  pool empties, so generation can never fail.
- Prefer visible, state-based help (rooms that appear when the player is
  low or healthy) over hidden pity counters; it reads as fair.

---

## For rustgame

- **No current game is a roguelite**; the closest generated content is
  Burrow's seeded levels (`crates/burrow-core/src/level.rs`, seeded with
  `fastrand::Rng::with_seed` in `crates/burrow-core/src/lib.rs:434`).
  The workspace already depends on `fastrand = "2"` (`Cargo.toml:47`),
  so a future dungeon game needs no new crate.
- **Per-floor and per-system streams** map well onto `fastrand`: derive
  `floor_seed[i]` from the run seed once at start (Isaac draws 14 values
  in a row), then `Rng::with_seed(floor_seed ^ SYSTEM_SALT)` for layout,
  drops and pools. Trade-off: more seeds to keep in save state, but
  replays and shareable seeds come for free.
- **A minimal original floor generator** (mechanism only, own data):
  9 x 8 or 13 x 13 grid, the neighbour rule, a dead-end minimum, boss on
  the farthest dead end, retry loop with a cap and a known-good fallback
  layout, plus a test that runs thousands of seeds and asserts every
  floor is connected and meets the minimums.
- **Drop table** as a const array of `(upper_bound, reward)` with one
  `f32` roll and a Luck-style second roll; unit tests can check band
  shares by sampling, as done in this brief.
- Keep it original: rooms, items, names and numbers should be our own;
  this brief only describes how one game solved the problem.

---

## Gaps

- **Repentance generation**: the most detailed sources (Blade's
  pseudo-code and C#) are AB+ era (2020). Rep-specific changes
  (Planetarium slot in the order, Ultra Secret placement, red rooms,
  mirror and mineshaft, Rep difficulty bands) come from wiki prose and
  player testing. To settle: Repentogon source or a Rep disassembly.
- **Curse Room chance**: prose 1/7 (nr) or 1/4 (Rep) vs code `& 1` = 1/2.
  Could be a pseudo-code transcription error; needs a disassembly check
  or a large seed sample.
- **Large-room 95% removal** (Boris) is not visible in the C#.
- **Stage-type odds** (Basement vs Cellar vs Burning) only from an
  unused helper in the C#; no confirmed source.
- **Item decrement across pools**: wiki and 2016 Steam tests disagree.
- **Hard mode heart removal in Rep**: 33% (Room Clear Awards, Luck pages)
  vs 34% (Hard mode page).
- **Room-clear rules in Rep**: no Rep-specific pseudo-code was found;
  only the heart cut is documented as changed.
- **Pickup variant percentages** appear measured or rounded (hearts sum
  to about 100.8%); exact weights live in the game's XML and code.
- **Key/bomb pity**: none found; a disassembly would be needed to prove
  absence.
- **Developer sources**: Florian Himsl's video on room generation [12]
  could not be watched (no transcript fetched); McMillen's 2012
  postmortem covers the Flash game only at a high level [34].

---

## Sources

1. Boris the Brave, "Dungeon Generation in Binding of Isaac",
   https://www.boristhebrave.com/2020/09/12/dungeon-generation-in-binding-of-isaac/
   (2020-09-12, updated 2025-02-28).
2. Binding of Isaac: Rebirth Wiki (wiki.gg), "Level Generation" (pseudo-code
   by Blade), https://bindingofisaacrebirth.wiki.gg/wiki/Level_Generation
   (accessed 2026-12-08). 2b. "Talk:Level Generation",
   https://bindingofisaacrebirth.wiki.gg/wiki/Talk:Level_Generation (2020-2023).
3. Wiki, "Seeds", https://bindingofisaacrebirth.wiki.gg/wiki/Seeds (accessed 2026-12-08).
4. Wiki, "Room Clear Awards" (pseudo-code from Blade's gist
   https://gist.github.com/bladecoding/e2822580734366633347ac98dfe4a8d9),
   https://bindingofisaacrebirth.wiki.gg/wiki/Room_Clear_Awards (accessed 2026-12-08).
5. Wiki, "Item Pool" (set drops: Knife Piece 2 at the end of the Mine
   Cart Room area), https://bindingofisaacrebirth.wiki.gg/wiki/Item_Pool.
6. IsaacDocs (Repentance modding API), "Seeds", https://wofsauge.github.io/IsaacDocs/rep/Seeds.html.
7. IsaacDocs, "RNG", https://wofsauge.github.io/IsaacDocs/rep/RNG.html.
8. IsaacDocs, "Room", https://wofsauge.github.io/IsaacDocs/rep/Room.html.
   8b. "GridRooms" enum, https://wofsauge.github.io/IsaacDocs/rep/enums/GridRooms.html.
   8c. "RoomShape" enum, https://wofsauge.github.io/IsaacDocs/rep/enums/RoomShape.html.
   8d. "Level", https://wofsauge.github.io/IsaacDocs/rep/Level.html.
   8e. "RoomConfig_Room", https://wofsauge.github.io/IsaacDocs/rep/RoomConfig_Room.html.
   8f. "ItemPool", https://wofsauge.github.io/IsaacDocs/rep/ItemPool.html.
9. SolarPolarMan, seed generator script (gist),
   https://gist.github.com/ChildishGiant/bf39d195dbdc9093417bc8f5b85b57e8.
10. Blade (bladecoding), isaac-levelgen, C# reimplementation of AB+ floor
    generation validated against game dumps,
    https://github.com/bladecoding/isaac-levelgen (files `LevelGen.cs`,
    `LayoutGenerator.cs`, `Rng.cs`, `RoomsProvider.cs`, `Room.cs`,
    `StageLayout.cs`, `Program.cs`, `GameStateInput.cs`; commits 2020-02 to 2020-04).
11. elucidater, decompiled ActionScript of the Flash `isaac.swf` (read as
    text for the room-count line only), https://gist.github.com/elucidater/6965659.
12. Himsl Games (Florian Himsl), "Binding of Isaac: Room Generation
    Explained!", https://www.youtube.com/watch?v=1-HIA6-LBJc (not watched).
13. Wiki, "Rooms", https://bindingofisaacrebirth.wiki.gg/wiki/Rooms.
14. Wiki, "Closet", https://bindingofisaacrebirth.wiki.gg/wiki/Closet.
15. Wiki, "Boss Room", https://bindingofisaacrebirth.wiki.gg/wiki/Boss_Room.
16. Wiki, "Treasure Room", https://bindingofisaacrebirth.wiki.gg/wiki/Treasure_Room.
17. Wiki, "Shop", https://bindingofisaacrebirth.wiki.gg/wiki/Shop.
18. Wiki, "Secret Room" (incl. Super Secret and Ultra Secret),
    https://bindingofisaacrebirth.wiki.gg/wiki/Secret_Room.
19. Wiki, "Devil Room", https://bindingofisaacrebirth.wiki.gg/wiki/Devil_Room.
20. Wiki, "Red Key", https://bindingofisaacrebirth.wiki.gg/wiki/Red_Key.
21. Wiki, "I AM ERROR", https://bindingofisaacrebirth.wiki.gg/wiki/I_AM_ERROR.
22. (unused)
23. Wiki, "Angel Room", https://bindingofisaacrebirth.wiki.gg/wiki/Angel_Room.
24. Wiki, "Planetarium", https://bindingofisaacrebirth.wiki.gg/wiki/Planetarium.
25. Wiki, "Pills", https://bindingofisaacrebirth.wiki.gg/wiki/Pills.
26. Wiki, "Basement" and "Downpour", https://bindingofisaacrebirth.wiki.gg/wiki/Basement,
    https://bindingofisaacrebirth.wiki.gg/wiki/Downpour.
27. Wiki, "Mirrored World", https://bindingofisaacrebirth.wiki.gg/wiki/Mirrored_World.
28. Basement Renovator README, https://github.com/Basement-Renovator/basement-renovator.
29. Repentogon docs, "RoomConfig", https://repentogon.com/RoomConfig.html.
30. Wiki, "Chapters", https://bindingofisaacrebirth.wiki.gg/wiki/Chapters.
31. Wiki, "Cellar" and "Burning Basement", https://bindingofisaacrebirth.wiki.gg/wiki/Cellar,
    https://bindingofisaacrebirth.wiki.gg/wiki/Burning_Basement.
32. Steam discussion on floor variants (2016),
    https://steamcommunity.com/app/250900/discussions/0/305509857562819156.
33. Wiki, "Curses", https://bindingofisaacrebirth.wiki.gg/wiki/Curses.
34. Edmund McMillen, "Postmortem: McMillen and Himsl's The Binding of
    Isaac", Game Developer, https://www.gamedeveloper.com/business/postmortem-mcmillen-and-himsl-s-i-the-binding-of-isaac-i-
    (2012-11-28; first printed in Game Developer magazine, Nov 2012).
35. Wiki, "Item Pool", https://bindingofisaacrebirth.wiki.gg/wiki/Item_Pool.
36. Steam discussion "About item generation: item pools and
    itempools.xml" (tests on AB, 2016-08-25),
    https://steamcommunity.com/app/250900/discussions/0/352792037311226986.
37. Wiki, "Breakfast", https://bindingofisaacrebirth.wiki.gg/wiki/Breakfast.
38. Wiki, "Machines", https://bindingofisaacrebirth.wiki.gg/wiki/Machines.
39. Wiki, "Rocks" (Tinted and Super Special rocks), https://bindingofisaacrebirth.wiki.gg/wiki/Rocks.
40. Wiki, "Item Quality", https://bindingofisaacrebirth.wiki.gg/wiki/Item_Quality.
41. Wiki, "Hard mode", https://bindingofisaacrebirth.wiki.gg/wiki/Hard_mode.
42. Wiki, "Luck", https://bindingofisaacrebirth.wiki.gg/wiki/Luck.
43. Wiki, "Hearts", https://bindingofisaacrebirth.wiki.gg/wiki/Hearts.
44. Wiki, "Coins", https://bindingofisaacrebirth.wiki.gg/wiki/Coins.
45. Wiki, "Keys", https://bindingofisaacrebirth.wiki.gg/wiki/Keys.
46. Wiki, "Bombs", https://bindingofisaacrebirth.wiki.gg/wiki/Bombs.
47. Wiki, "Batteries", https://bindingofisaacrebirth.wiki.gg/wiki/Batteries.
48. Wiki, "Cards and Runes", https://bindingofisaacrebirth.wiki.gg/wiki/Cards_and_Runes.
49. Wiki, "Trinkets", https://bindingofisaacrebirth.wiki.gg/wiki/Trinkets.
50. Wiki, "Sacks", https://bindingofisaacrebirth.wiki.gg/wiki/Sacks.
51. Wiki, "Chests", https://bindingofisaacrebirth.wiki.gg/wiki/Chests.
52. Wiki, "Fire Places", https://bindingofisaacrebirth.wiki.gg/wiki/Fire_Places.
53. Wiki, "Poops", https://bindingofisaacrebirth.wiki.gg/wiki/Poops.
54. Wiki, "Beggar", https://bindingofisaacrebirth.wiki.gg/wiki/Beggar.
55. Wiki, "Champions", https://bindingofisaacrebirth.wiki.gg/wiki/Champions.
56. Wiki, "Mines", https://bindingofisaacrebirth.wiki.gg/wiki/Mines.

Wiki pages were read as raw wikitext on 2026-12-08; wiki pages carry no
single publication date, and individual statements are tagged by DLC on
the pages themselves.
