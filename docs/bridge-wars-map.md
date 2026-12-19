# Bridge Wars' map

> Moved out of `CLAUDE.md` on 2026-11-14, word for word, to keep that file
> short: `CLAUDE.md` has the rules and how things stand now; this is the full
> account of what was built, why, in whose words, what was tried, and what was
> and was not checked. Dated entries are newest first. Where the text says
> "above" or "below", or names another section in quotes, that section may be
> in another file here: the table in `CLAUDE.md` says which.

### The PvP map itself

(Since the night of 2026-11-08 the map has no bridges: Hajun's `bridge`
object was taken out of `pvptownmap.blend`, and every bridge is built by
walking, "Games" above. What follows describes the bridges as they were.)

**The city's `Plane.020` on the grid** (Hajun, later on 2026-12-19, told
that blue's bare roof toward the roof with a sapphire pad at (0, -70),
`Plane.020`, stood 6.9 m off the grid the rest stand on: "ok i chaged it
to -70. update, build apk and repush", and "i also updated the preview
img"). His export of 17:18:12 that day (`pvptownmap5.glb`, 3,699,144
bytes, sha256 9b899cab...; the `.blend` saved 15 s before it, 671,193
bytes, in git as he saved it; his picture of the map, `pvptownmap5.png`,
at 17:19:41), read node by node against the `.glb` in git: the same 69
nodes, meshes and materials, and one node moved, `Plane.020`, from y
-63.137 to -70 in Blender, (35, -63.1) to (35, -70) in the game. His
`.blend` is the one in git but for that object's place (every object's
place and corners compared), and exported as he exports, by a script of
mine on a copy, it is his `.glb` to the byte. So each of the eight bare
roofs beside the towers is now 11.6 m of void from its tower, 15 from
its roof with a sapphire pad and 15 from its team's roof with an
amethyst pad, where blue's was 8.1 m from blue's.

- **`Layout::CITY`'s bare roofs with it** (`CITY_BARS`, `shared/`:
  (35, -70)).
- **`city.nav` baked again** (`RT_BAKE_NAV=1 cargo test --lib
  nav_bake`), 17,437 bytes to 17,469; the other four maps' grids the same
  to the byte.
- **The vote's card** (`assets/vote/city.jpg`) cut again out of his new
  picture as the four were (its middle, 768 by 552, JPEG 86, Mars's cut
  again the same to the byte as the one in git first): of the card, only
  the building at its left edge changed, further off.
- **`PROTOCOL_VERSION` 45** (mine): an app from before draws that roof,
  and stands its own person on it, where it was, 6.9 m from where the
  server's computer's players walk it; so APK 115 and older are told to
  update by the server deployed with it.
- **How the computer's players play it, and eighty whole games of them
  on it**: `docs/bridge-wars.md`, at its top.

**The city's roofs are flat to their edges** (Hajun, 2026-12-19: "i
changed pvptownmap5 a bit (no more edge rises on top of buildings).
update and adjust anything necessary for it to work"). His export of
14:36:46 that day (`pvptownmap5.glb`, 3,699,160 bytes, sha256
08770d3e...; the `.blend` saved 8 s before it, 670,453 bytes, sha256
468a86c6..., in git as he saved it; his picture of the map,
`pvptownmap5.png`, 5 s before the `.blend`), read part by part against
his of 2026-12-18 in the game's coordinates:

- **The same 69 objects and 23 materials**, 108,156 triangles (108,012).
- **Every roof flat at 0.25 to its edge, its rim gone**: 312 m2 facing
  up at that height on each tower, 382 or 392 on each square roof, and
  nothing at -0.25. Where every other map's land is, and a plank's top.
- **Everything on the roofs half a metre higher with them**: the pads
  (their tops at 0.5), the red and blue stands and the black stall, the
  shops' outlines (0.27), the anchors' feet and the anchors on them
  (`spawn`), and the two posts by each tower's stands: at Mars's
  heights, to the millimetre.
- **The middle's building 1.5 m deeper**, to -31.25 (its window panes
  with it); nothing else moved. `Plane.020`, the bare roof off the grid
  at (35, -63.1), is where it was (asked of him on 2026-12-18; on the
  grid since his export of 17:18 on 2026-12-19, above).
- **A lip past each of the middle roof's four cut corners**: the top of
  the building under that roof (`Plane`), which went down with it to
  -1.75, is square where the roof's corners are cut, and shows past each
  cut, out to 18 m in |x| + |z| where the cut is at 17: a strip 0.7 m
  wide at the most, two metres under the roof. Until this export it was
  half a metre under the rim, at the old roof's height, and was walked
  as part of the roof. With this export a person who stepped or was
  knocked off one of those corners landed on it and could not jump back
  up (a jump is 1.64 m). Taken as he exported it, and asked of him; the
  computer's players take it for no floor (below). **Since later that
  day it is nothing to anyone** (Hajun, told of it: "ye just fix it in
  code"; APK 115): drawn as it is, and a body over it falls on past it
  into the void (`Island::over_the_void`; `docs/maps-and-collision.md`,
  at its top).
- **But one pad was left where it was**: `sapphiregen.001`, the sapphire
  pad on the roof between green's tower and yellow's, at (0, 70) in the
  game and at x 0, y 70 in Blender, stood at z 0.5 in his `.blend` where
  the other twelve pads stand at 1.0: its top a quarter of a metre under
  its roof's, buried, the sapphire made over it floating. The bake's test
  found it (every pad's top where `Layout::pad_top` says,
  `the_city_is_twenty_five_roofs_a_body_walks_with_the_void_between_them`).
  **The `.glb` in git is exported again from a copy of his `.blend`, with
  that pad at z 1.0** (mine), by Blender 5.2.2's own glTF exporter with
  Apply Modifiers, as he exports: exported so without the change it is
  his file to the byte, and with it the one node's height differs (0.5
  to 1), every other byte his (compared by a script of mine, outside the
  repository). **His `.blend` is as he saved it: before he exports it
  again, `sapphiregen.001` wants raising to z 1.0**, or the bake's test
  stops the next bake there. **He raised it there at 16:05 that day**,
  nothing else of his `.blend` changed (every object's place and corners
  compared), committed with APK 115's work; and exported as he exports,
  by a script of mine on a copy, it is the `.glb` in git to the byte.

What changed with it, all of it mine:

- **`Layout::CITY.sunk` is nothing** (half a metre since 2026-12-18): the
  floor everyone stands on, the pads' tops, the shops' outlines and the
  anchors' feet are every other map's (`Layout::floor`, `pad_top`). The
  mechanism is kept for a map that wants it ("remove" meaning turn
  off): `Layout::sunk`, nothing on every map now; the catch of a body
  coming down (`Body::step`, 0.3 m on every map again, to the bit); and
  the bake's step (`nav_bake::step_of`, a body's own on every map now,
  `CITY_STEP` for a map whose land is sunk).
- **No grid keeps a floor lower than it can keep one**
  (`nav::FLOOR_BASE`, -0.5: a floor's height is kept in centimetres over
  it). The bake had kept any such floor at that height, and none was ever
  so low until the lips, 36 squares of the city's grid kept three
  quarters of a metre under the roof where they are two metres under it.
  The computer's players stepped out onto one from a corner to lay a
  bridge, under its planks, and went over: eleven of them in the eight
  games of the city's test, every one at the middle's corners. Now a
  lower floor is none (`nav_bake::bake`; a test that no grid keeps one,
  and the city's that the lips are none and the roof is floor to its
  corners), and the eight games have none walk off. The other four
  maps' grids are the same to the byte: none of them had such a floor.
- **`city.nav` baked again** (`RT_BAKE_NAV=1 cargo test --lib
  nav_bake`); the other four maps' grids baked again the same to the
  byte. Each tower walked over 270.25 m2, each roof with a sapphire pad
  or an amethyst pad 358, each bare red roof 351, the bare roofs 351
  (one 358), the middle 343.75, every gap still 8 m of void at the least
  and no roof joined to another until something is built.
- **The vote's card** (`assets/vote/city.jpg`) cut again out of his new
  picture as the four were (its middle, 768 by 552, JPEG 86): the roofs
  flat in it.
- **`PROTOCOL_VERSION` 44**: an app from before plays on the roofs as
  they were, sunk inside their rims, half a metre under where the server,
  its computer's players and everyone else stand on them; so APK 113 and
  older are told to update by the server deployed with it.

**Hajun's fifth map, the city, is thrown with Mars, the volcano and the
atoll** (Hajun, 2026-12-18: "add the new map, pvptownmap5 to the
bridgewars map list. make the map specific bot strategies. then build apk
and push."). His export of 01:51:43 that night (`pvptownmap5.glb`,
3,748,292 bytes, sha256 452cbb8d...; the `.blend` saved 6 s before it,
709,889 bytes, sha256 769393a7...; both in git from this commit, his own
as the other maps are), made in Blender out of Mars and laid out as his
sketch `mapideas/Canal City@1x.png` of 2026-12-15 is (out of git): 69
objects, 108,012 triangles, 23 materials, no pictures, no water and no
lava. Read part by part in the game's coordinates and stood 0.25 m up as
it loads, as Mars, the volcano and the atoll are (`island::lift`):

- **A grid of roofs, five by five, 35 m apart**, each the top of a
  building that goes 30 m down into the void, with window sills down its
  sides under its roof: 20 m across, their corners cut, 15 m of void
  between two side by side and 24 between two cornerwise. **Every roof is
  sunk half a metre inside a rim**, a metre wide round the middle's, a
  metre and a half round the other square ones and two round the
  towers: the rim's top at 0.25, where every other map's land is and
  where a bridge is laid from, the roof inside it at -0.25.
- **The teams' four roofs are round**, 20 m across, on the corners,
  where Mars's islands are, on the diagonals 94.1 m out: red's at
  (-66.6, -66.6), blue, green and yellow a quarter turn on each. Its
  anchor, pad and red and blue stands are where Mars has them to the
  millimetre; the anchor's foot, Mars's, two steps of a quarter of a
  metre over the roof, and the anchor on it are sunk with the roof.
- **A roof with a sapphire pad on each axis**, 70 m out, each between two
  teams.
- **Two bare roofs beside each team's** (`Layout::bars`,
  `nav::Region::Bar`, numbered as the atoll's sandbars: a team's first
  toward the sapphire roof of its own number, its second toward the
  next), 11.6 m of void from the tower and 15 from the sapphire roof and
  from the roof with an amethyst pad beside them. **One of them, blue's
  toward the sapphire roof at (0, -70), was 6.9 m off the grid** until
  his export of 17:18 on 2026-12-19, at (35, -63.1), and 8.1 m of void
  from blue's roof with an amethyst pad (taken as he exported it; asked
  of him, and put on the grid by him: above).
- **A roof with an amethyst pad in from each team's**, on the diagonals
  49.5 m out, 21.9 m of void from the tower (`nav::Region::Landing`, as
  Mars's landings with their pads: `Layout::landings`).
- **A bare red roof between the middle and each sapphire roof**, 35 m
  out (`Layout::stones`, `nav::Region::Stone`, as Mars's landings with a
  rock on each, without the rock).
- **The middle**, a roof with the fifth amethyst pad and the black stall
  where Mars has them under its dome.
- No jumps of its own, no lava, no roads and no buses.

**Half a metre up onto a rim** (as he made it; asked of him whether it
is meant, and kept meanwhile, mine): a body steps up 0.495 m at the most
(`LAND_STEP_UP`), so a person on a roof jumps onto its rim to lay a
bridge from it, and steps down off a rim onto the roof at the far end;
the computer's players step up 0.51 (`bots::STEP`) and walk onto it, as
their map has a roof and its rim as one land (below); and anyone of
theirs coming down onto a rim off a hop or a knock lands on it
(`Body::step`, `docs/bridge-wars.md`). **`Layout::sunk`**
(0.5 on the city, nothing on the other four) has every rule that went by
the land's top, 0.25, go by the city's floor instead
(`Layout::floor`, `Layout::pad_top`): where everyone arrives, a quarter
of a metre under the floor as on every map (`roundtown_net::arrival`,
`island::arrival`); where the server stands one of the computer's
players again (`Game::bot_spot`) and keeps one of the old ones
(`RT_ARENA_BOTS=old`, `think`); where what a generator makes comes down
on a pad (`Mint::make`, `loot::PadTop::on`, offline `arena::gather`),
and the words over each pad; and the tests of every map, which read
each of them off the model. On the other four maps each of those is
what it was to the bit.

**The bots' map**, `shared/src/city.nav` (24,221 bytes;
`RT_BAKE_NAV=1 cargo test --lib nav_bake`): twenty-five lands, kept in
it as the atoll's twenty-five are (`nav::ATOLL_LANDS`), each a roof
walked with its rim (`nav_bake::step_of`: a step of
0.505 m there and the body's everywhere else, so the other four grids
are baked the same to the byte): a team's roof 270 m2, a sapphire roof
and a roof with an amethyst pad 358, a bare roof, a bare red roof and the
middle 351. Nothing is joined to anything until it is bridged, and there
is no jump. The bridges, rim to rim: from a team's roof to a bare roof
beside it 12.6 m, on to the sapphire roof 16.1 (blue's 16.4), in to the
bare red roof 16.1 and on to the middle 16.1; straight in to the roof
with its amethyst pad 23.1, and on from that to the middle, corner to
corner, 25.1, a tenth of a metre over a buy (`BRIDGE_A_BUY` 25); 94 m
walked from home to the pad in the middle over those two.

**The minimap** draws it 170 m across (`minimap::half` 85), its marks as
big as Mars's, 5.5, and of the land only what faces up higher than
-0.75 m, a metre under the rims' top (`land_from`, as the volcano's): the
roofs and their rims, not the sills down the buildings' sides, the
highest of which is at -1.0.

**Mars in redder colours** (Hajun's export of 23:46 on 2026-12-17,
`pvptownmap2.glb`, 1,147,464 bytes, sha256 55bf7e2c...; its `.blend` saved
at 23:45; nothing said of it, found in the tree as APK 108 was built).
Four of its materials have other colours and nothing else is changed:
the ground of the islands, `mars`, from #6b4a3c to #9f4c2f; the middle's,
`mainmars`, from #a64f4f to #a83e26; the landings', `landing`, from
#3d3733 to #532f1f; and `marsisland` by a hair. **Its geometry is the
same to the byte** (the model's whole binary part, 1,069,840 bytes), so
its `Layout`, the bots' `mars.nav` and the server are as they were:
nothing baked, nothing deployed, protocol 41 still. **Committed and built
into APK 108 unasked, mine**: Gradle packs the tree's `assets/` into an
APK, so it would have gone out in one that git did not have, and the
iPhone is built from what is pushed. Checked: the game's unit tests, which
read every map, pass with it (848 in the tree). Not looked at in the game
from here. (`assets/pvptownmap5.blend`, saved a minute before it and
nearly its size, is his, loaded by nothing, and left out of git.)

**Hajun's fourth map, the atoll, is thrown with Mars and the volcano**
(Hajun, 2026-12-17: "add pvptownmap4 as the new bridgewars map. i want
everything setup and ready just like pvptownmap3, and pvptownmap2. so it
needs tailored ai strategies for this map specifically, correct
minimaps, generators, stalls, etc, so that its playable along with the
other maps and make it the available map for the bridgewars game map
seletion. build apk and push to git when complete."). His export of
01:52:27 that night (`pvptownmap4.glb`, 2,586,196 bytes, sha256
612d79f1...; the `.blend` saved 4 s before it, 859,118 bytes; both in
git from this commit, his own as the other maps are), laid out as his
sketch `mapideas/Atoll@1x.png` of 2026-12-15 is (out of git): 159
objects, 72,552 triangles, 13 materials, no water and no lava, and one
picture, the palms' (`Atlas_Pirate`, byte for byte the one in `pvptownmap.glb`,
`bridgeracemap.glb` and `laststandmap.glb`, in git since 2026-11-18).
Read part by part in the game's coordinates and stood 0.25 m up as it
loads, as Mars and the volcano are (`island::lift`), so that every top
is at 0.25 but two dozen islets' (below):

- **A team's island on each axis**, the volcano's to the centimetre:
  its middle 94.1 m out, 20 m across, red's at (-94.1, 0) and blue,
  green and yellow a quarter turn on each; the anchor 6 m from its
  middle toward the middle of the map, the pad 6 m the other way, the
  red stand's outline and the blue's 5.3 m to either side.
- **Two sandbars off each team's island**, 30 m by 14, their middles 88
  m out and 22 to 23 degrees either side of its axis, red's at (-81.0,
  34.3) and (-81.6, -33.0) (`Layout::bars`, `nav::Region::Bar`): 11.8
  and 10.4 m of void from home.
- **A smaller island with a sapphire pad on each diagonal**, 92 m out at
  (±65, ±65), 19 to 20 m across, **between two teams' islands**: a
  sandbar of each of the two reaches out to it, one 9.8 m of void from
  it and the other 11.5. So each team has two smaller islands, each
  shared with the team beside it, two bridges of 10 to 12 m away, and
  none of its own.
- **An island with an amethyst pad in from each smaller island**, 60 m
  out on the diagonals at (±42.5, ±42.5), 16 m across, 14 m of void
  from the smaller island, 21 from the nearest sandbar and 40 from the
  middle (`Layout::stones`, `nav::Region::Stone`, the name Mars's
  landings with a rock on them have in the code).
- **The middle**, an island 23 m across, with the fifth amethyst pad in
  its very middle, **the black stall** 4.4 m off it (its outline at
  (3.1, -3.2)) and a palm; and **four stepping stones** 3.9 m across
  off it on the axes, 15 m out, each 1.5 m of void from the middle (a
  jump) and 67 m from the team's island out on its axis
  (`Layout::halfway`, `nav::Region::Landing`): the way straight in is
  67 m of bridge and a jump.
- **72 islets**, 3.6 to 6 m across: three each side of every sandbar,
  the bigger one of each three with a palm on it; four round the outer
  side of every smaller island and two on the inner sides of every
  island with an amethyst pad, those 24 with their tops 0.28 m lower
  than the rest (a step). Each is 2.4 to 5 m off the land beside it and
  2.8 to 4.1 m from the next, but the islets with a palm on the inner
  side of a sandbar, 5.3 and 5.5 m off it, which are two jumps by the
  islet beside them. None of them is on a way from one land to
  another.
- A glass waiting room 200 m over the map, as the others have. No roads
  and no buses.

**What the game makes of it** (all of these mine, he having said to put
it in as the other two are, with the computer's players tuned to it):

- **It is `ArenaMap::Atoll`**, after his sketch: a name for the code and
  the test knob (`RT_ARENA_MAP=atoll`, or `4`), said nowhere on the
  screen. **Each game is on one of three, a third each**, Mars, the
  volcano and the atoll (`ArenaMap::thrown_among`; the town's still out,
  `TOWN_THROWN` off). "make it the available map" I took as one of the
  maps thrown, as the other two are: to have every game on it alone,
  `thrown_among`'s list is one line. An app from before does not know
  the map, so **`PROTOCOL_VERSION` is 41**, and APK 104 and older are
  told to update.
- **The sandbars are lands of their own** (`Region::Bar`, eight of them,
  codes 40 to 47 in the baked map): a team's island and a smaller island
  beside it are joined over the sandbar between them
  (`bots::lands_between`), and a sandbar of a team's own counts as home
  to its computer's players.
- **The gaps between the middle and its stepping stones, and between an
  islet and what it is beside, are jumps the map has of its own**
  (`Layout::leaps`, 5 m at the most, as the volcano's; `Nav::hops`,
  found as the map is baked: 107 of them, 4 from the middle to a
  stepping stone and the rest onto the islets and back, none from one
  land to another). An islet is somewhere to jump to and stand: the
  baking seeds each, as nothing else reaches it
  (`nav_bake::islets`).
- **`Layout::ATOLL`** has every place read off the model, and the
  game's tests read the model against it (the anchors, the pads, the
  shops' outlines and their roofs, the black stall, the waiting room,
  where everyone arrives, where the zombies rise; at the black stall
  without its roof nobody was left on the counter in 264 scenes, as on
  the volcano); and a test of its own,
  `the_atoll_is_twenty_five_lands_round_a_void_with_its_islets_a_jump_off`,
  the 25 lands' sizes, the 72 islets each stood on and a jump back, the
  jumps, where the zombies rise, and the bridges the computer's players
  lay over it, a team walking home to the middle's pad over them.
  `atoll.nav` (22,053 bytes) is baked by `RT_BAKE_NAV=1 cargo test
  --lib nav_bake`; the other three, baked again with it, came out byte
  for byte as they were.
- **The zombies of sudden death** rise on the middle 8 m out, round it
  by turns clear of the pad and the stall (`ATOLL_ZOMBIE_RING`,
  `ATOLL_ARC_SPOTS`), on the smaller islands 4 m from the pad, and on
  the teams' islands, as ever.
- **The minimap** draws 112 m each way, as the volcano's
  (`minimap::half`: the outer islets reach 106 m out), its picture from
  everything low that faces up, as the town's and Mars's, the islands
  going straight down (`minimap::land_from`), and its marks 4.5 of the
  picture's 100 (`minimap::mark`: the islands with an amethyst pad are
  7 of it).
- **The computer's players** play it by leanings of its own
  (`bots::Tactics::ATOLL`, and the atoll's ways in `Squad::next_span`
  and `scheme`): `docs/bridge-wars.md`, its entry of 2026-12-17.

**Looked at**, hidden, in the desktop build with a scripted driver
(taken out again): a game the computer played alone on it, offline,
fourteen pictures from 1.5 s to 260 s into the fight, the view moving
from player to player, five of them from 120 m and 250 m over the
middle; and the minimap enlarged. Every island, sandbar and islet is
drawn where the model has it, the palms on their islets, the stands,
the pads and the anchors on the teams' islands as on the volcano, the
stall on the middle; the minimap has every island, sandbar and islet,
the teams' islands ringed in their colours and the pads marked; by 90 s
the computer's players had bridged out over the sandbars to the smaller
islands and in to the middle straight. Nothing in the run's log but the
game's own lines. **The sand shines white where the sun is caught in
it**, by his material (`sand`: metallic 0.4, roughness 0.18, as Mars's
and the volcano's ground, whose dark colours show it less): his to
change in Blender, should he not want it. **And online**, after the
deploy: a game on it against the commit's server run on this PC
(`RT_ARENA_MAP=atoll`, the server's knob), from the desktop build,
hidden, its seat standing at home: opened, found and seated on the
atoll, drawn as offline, the computer's players bridging out over the
sandbars and in to the islands with amethyst pads and the middle,
buying, laying traps and fighting on it (`docs/online.md`, at its top).

**Not done, and his to say**: the computer's players have no plan of
their own for the islets, each being walked as a piece of the land it
lies by, and one knocked onto an islet jumps back; nothing on the screen
names the map. **Not seen on a phone.**

**Since 2026-12-16 the town's map is out of the throw, for now** (Hajun:
"also for now, disable the pvptownmap from the bridgewars map list, only
pvptownmap2 and 3 (mars & volcano maps)"): every game is on Mars or the
volcano, half and half (`ArenaMap::TOWN_THROWN`, off; `ArenaMap::
thrown_among`, `ArenaMap::thrown`, which the server's `thrown_map` and
offline's alike go by). Nothing of the town's map is gone: its model, its
`Layout::TOWN`, `arena.nav` and its tactics are as they were,
`RT_ARENA_MAP=town` still plays it, so does the whole-games test with
`RT_MAP=town`, and the switch on throws a third each again. Nothing sent
is new: which map a game is on was always the server's to say
(`Tell::Seated`), so online it is a server deploy alone, and offline the
next APK. The even odds are mine. Checked: roundtown_net's test of the
throw (never the town's map, Mars and the volcano 500 each of a thousand
rolls, the town's still named), its whole suite and the server's. Not
checked: a game on the VM, a phone.

**Hajun's third map, the volcano, is thrown with the other two** (Hajun,
on the evening of 2026-12-14, while the round of that afternoon was
still building: "after ur done building apk and pushing to git and
deploying server, work on the next step: adding pvptownmap3.glb to the
bridgewars random map selection, and making this map specific bot
tweaks, then build apk and push to git once u done with that"; done in
the night of 2026-12-14 to 15). His export of 21:29:36 that evening
(`pvptownmap3.glb`, 990,064 bytes, sha256 6cc32aaa...; the `.blend`
saved 19 s before it; both in git from this commit, his own as the other
two maps are): 79 objects, 16,984 triangles, 15 materials, no pictures,
no water. Read part by part in the game's coordinates and stood 0.25 m
up as it loads, as Mars is (`island::lift`), so that every top is at
0.25:

- **A team's island on each axis**, its middle 94.1 m out and 20 m
  across: red's at (-94.1, 0), then blue, green and yellow a quarter
  turn on each, as on the other maps (team 0's the one his `gen1` is
  on). The anchor 6 m from its middle toward the middle of the map, the
  pad 6 m the other way, the red stand's outline and the blue's 5 m to
  either side.
- **An island half way in on each axis**, 50 m out and some 9 m across
  (`Layout::halfway`, `nav::Region::Landing`): 29.8 m of void from the
  team's island and 16.2 m on to the land round the crater. The way
  straight in, 46 m of bridge.
- **A smaller island with a sapphire pad beside each team's island**,
  78.8 m out and 25.6 degrees round from it (red's pad at (-71.0,
  34.1)), some 11.5 m across, 25.7 m of void from home: each team has
  one of its own, the next nearest team's island 77 m from it. **From it
  a row of three small islands curves in to the middle**
  (`Layout::chains`, `nav::Region::Chain`: 68.8, 57.7 and 44.1 m out,
  6.5 to 8 m across): four bridges of 9.2 to 10.7 m, 40.8 m in all,
  from the smaller island to the land round the crater.
- **The middle is a crater of lava with land round it.** The lava
  (material `lava`) is a flat sheet 29.3 m round, 5.5 m under the tops.
  The land (black rock, `basalt`) lies 17.4 to 30 m out and is **cut
  right through by eight channels of lava into eight pieces**: four on
  the axes, where a team's way straight in comes ashore, and four on
  the diagonals between them, **each of those with an amethyst pad** at
  (±16.5, ±16.5), and each where one team's row of small islands comes
  in. A channel is 2.1 to 4.1 m of lava across: a jump. Under the land
  the rock goes down 41 m, widening, a mountain seen from every island
  round it.
- **In the crater, eight pillars** 2.3 to 3.1 m across
  (`Layout::steps`, `Region::Step`): four 11.3 to 12.3 m out, each 3.9
  to 4.9 m of lava from the island in the lava and 3.8 to 5.1 from the
  land, and four 13.4 to 13.6 m out, 2.8 to 3.3 m from the land and
  over 6 m from the island. He put them by hand: no two are a quarter
  turn apart.
- **The island in the lava**, 12.5 m across, in the very middle, 11 m
  from the land: the fifth amethyst pad a hand's breadth off the middle,
  and **the black stall** beside it (`Layout::black_market`).
- A glass waiting room 200 m over the map, as the other two have. No
  roads and no buses.

**What the game makes of it** (all of these mine, he having said only to
put it in and to tune the players to it):

- **It is `ArenaMap::Volcano`**, after its materials (`basalt`, `lava`):
  a name for the code and the test knob (`RT_ARENA_MAP=volcano`, or `3`),
  said nowhere on the screen. **Each game is on one of the three, a third
  each** (`ArenaMap::thrown`; half and half until then). An app from
  before does not know the map, so **`PROTOCOL_VERSION` is 38** and APK
  94 and older are told to update.
- **Lava is not land, and kills** (`island::LAVA_MATERIAL`,
  `Layout::lava`, `bridge_wars::lava_under`, `dead_under`): it is drawn
  as his material has it, a red lit as anything is, with no glow of its
  own (**until later on 2026-12-15, when he asked for lava that looks
  molten: `src/lava.rs`, the top entry of
  `docs/rendering-and-frame-rate.md`**), and is left out of what anyone
  stands on or bumps into, as water is; whoever
  is a metre under its top is dead, as one who has fallen 30 m into the
  void is, and so is a Knight, a Graveyard's zombie or an RC car
  (`Units::take_under`); and there is no ground there for anything
  thrown to land on, as over the void. A sheet of it 5.5 m down a pit
  with sheer walls would otherwise be somewhere to stand with no way
  out. Nothing else of the model below its tops can be stood on (read
  off its triangles: no face under 50 degrees but the tops, the pads,
  the stands and the waiting room).
- **A channel of lava, and the gaps between the pillars, the land and
  the island in the lava, are jumps the map has of its own**
  (`Layout::leaps`, 5 m at the most; `Nav::hops`, found as the map is
  baked: 39 of them, 2.1 to 5.05 m), as the town's four stone steps are:
  the eight pieces of land are one `Region::Middle`, the computer's
  players find their way over as many jumps as it takes
  (`Nav::crossing`), and a person jumps them as they jump anything.
- **`Layout::VOLCANO`** has every place read off the model, and tests in
  the game read the model against it (the anchors, the pads, the shops'
  outlines and their roofs, the black stall, the waiting room, where
  everyone arrives, where the zombies rise). `volcano.nav` (12,601
  bytes; `RTNAV5`, the other two baked again in that format, their
  content as it was) is baked by `RT_BAKE_NAV=1 cargo test --lib
  nav_bake`.
- **The zombies of sudden death** rise on the land round the crater, on
  every piece of it by turns, 23.6 m out, half way across it
  (`VOLCANO_ARC_SPOTS`, `VOLCANO_ZOMBIE_RING`); on the smaller islands
  2.6 m from the pad, not the 4 m of the other maps, theirs being
  smaller (`zombie_spot`); on the teams' islands as ever.
- **The minimap** draws 112 m each way (`minimap::half`); its picture is
  of the tops alone (`minimap::land_from`: the pieces of land round the
  crater, the pillars and the island in the lava widen downward, and
  drawn with their sides the channels all but closed), the lava clear as
  the void is; and its marks are 3.5 of the picture's 100 where the other
  maps' are 5.5 (`minimap::mark`), the smaller islands being 5 of it.

**Looked at**, hidden, in the desktop build with the scripted driver
(taken out again): an offline game on it stood at thirteen places in
turn (home, the anchor, the pad, the island half way, the smaller
island, the row's first and last, two pieces of the land, a channel,
two pillars, and the island in the lava with the stall), each from
overhead, and the minimap enlarged; then a game the computer played
alone, looked on at for five minutes. The lava shows a clear orange red
between the black rock; the pillars, seen from over the island, lean
out as columns do from above, their tops the lighter end; from a team's
island the mountain's side fills the edge of the screen toward the
middle, dark with red bands. Nothing in either run's log but the
game's own lines.

**Not done, and his to say**: the lava has no glow and no light of its
own, by day or night (he said, later on 2026-12-15, and it has both
since: `docs/rendering-and-frame-rate.md`); nothing says "lava" on the
screen, and a death in
it reads as one in the void does ("... knocked ... off the world"); the
zombies and the Black Market's walkers (a Knight, a Graveyard's zombie)
walk and never jump, so each keeps to the piece of land it is on unless
a bridge leads off it, and an RC car likewise; the minimap has no colour
for lava. **Not seen on a phone.**

**The town's map as Hajun changed it in the night of 2026-12-13 to 14,
with the Black Market's stall on both maps** (Hajun: "i made some change
to pvptownmap like moving the islands a bit closer to center and also
putting a gap between the inner amethyst semicircles", then three more
exports and "oh i didnt mean for the four stone steps to be low, so i
moved it up 0.25m and reexported it"; the export that ships is 00:19 on
2026-12-14, sha256 a1ffd21d...). Read off its triangles: the teams'
islands 125 m out on the axes (130 until then), anchors, pads and shops
with them; round the void four arcs of path with a gap of void between
each two, on the diagonals, where the road (a quarter of a metre lower)
borders the void; the island in the void 7.2 m round (14.4 across; 6
until then) with three short arcs of wall and **the black stall** on
it; four stone steps (`stone`) on the diagonals round it, 9.5 to 14.3 m
out, their tops level with the island and the path, each 2.1 m of void
from the island: a jump. Mars has the stall too, inside the dome, and is
otherwise as it was on 2026-12-12. `roundtown_net::Layout` has each map's
stall (`black_market`) and the town's new distances, read off the models
by tests; `arena.nav` and `mars.nav` are baked again (`RT_BAKE_NAV=1
cargo test --lib nav_bake`), and the computer's players' ways to the
island in the void go by the steps or a bridge (`bots::Tactics`).
**The buses on this map stop for nobody** (Hajun: "bus will no longer
stop even if player is in crossway"; `bridge_wars::STOPS_AT_CROSSINGS`,
off). **A bridge begun on the road joins the paths** (Hajun: "if u
bridge from the crosswalk part, it will be 0.25m lower ..."): it already
did, every plank lying at the paths' height wherever its bridge begins
(`nav::PLANK_TOP` 0.24), a body stepping up onto it from the road;
nothing was changed. All of it, with what was measured and seen, is
`docs/black-market/bmmaps.md`. Not seen on a phone.

**Mars as Hajun changed it on 2026-12-12** (Hajun: "i modified
pvptownmap2. adjust the map setings, minimap, and ai bots accordingly.
then build apk and push to git and deploy"). His export of 15:28 that day
(`pvptownmap2.glb`, 1,090,244 bytes, 885,024 until then; the `.blend`
saved a minute before): 74 objects where there were 66, 18,132 triangles
(15,236), 16 materials (15), no pictures, the dome and the waiting room's
glass see-through as before. Read part by part against the export
before it, in the game's coordinates, stood 0.25 m up as ever:

- **The teams' islands 10 m further out on each axis**: their middles at
  (±66.57, ±66.57), 94.1 m from the middle of the map where they were
  80, and everything on them with them to the millimetre: the anchors,
  the pads, the stands and their outlines, the barrels.
- **The smaller islands 10 m further out**: their sapphire pads 69.5 m
  out on the axes (59.5).
- **The middle a tenth bigger** (`Circle.005`, scaled 1.1): its edge 13.7
  to 15.8 m from the middle; the walls, the dome, its five ways in and
  its amethyst pad as they were.
- **Four landings more, each with a rock on it** (`Circle.013` to `.016`,
  the `landing` material, scaled 1.3; the rocks `roche .001` to `.004`, a
  grey of their own, `Material.040`, about 5 m across and 4.3 m high):
  one on each axis, their middles 27.2 to 27.6 m out, between the middle
  and each smaller island, each about 20 m across with its rock in the
  middle of it; no pad on any. The game calls them stones
  (`Layout::stones`, by the number of the smaller island beyond each;
  the bots' `Region::Stone`; the word mine).
- **What lies a jump apart** (the computer's players clear 6.1 m at a
  run, `Squad::reach_of_a_jump`): the middle and each stone, 2.5 to 3.4 m
  of void; each stone and the landings either side of it, 4.3 to 4.9 m;
  the middle and those landings, 5.3 to 6.0 m (8 to 9 until then). And
  what does not: a stone and its smaller island, 24.3 to 25.1 m, a bridge
  of one buy; each team's island and its landing, 48.1 m (34 until then),
  and its smaller islands, 49.1 to 49.3 m (39), two buys, or three where
  the bridge does not go straight; the middle and a smaller island, 47 m.
- The landings before the teams' islands, their amethyst pads at
  (±20, ±20), the waiting room and the rest are where they were.

What changed with it (protocol 34: an app from before would stand the
pads, stands and anchors where the server has none):

- **`Layout::MARS`** read off the export again: the islands, anchors,
  pads, stands, the smaller islands' pads, the middle's radius 14.2 m
  (12.9), the stones' middles (`stones`, empty on the town's map), and
  how far out anything is, `reach`, 82 m (72): the furthest land is 77.1
  m out on an axis. The tests that read each thing off the map pass as
  they did, the stones with them.
- **The minimap** of Mars is drawn 82 m each way from its middle
  (`minimap::half`, 72 until then), nearly twice as big as the town's
  map's.
- **The bots' grid** (`shared/src/mars.nav`, 11,461 bytes, baked again,
  and `arena.nav` with it, in the new format alone, its squares and
  middles as they were): seventeen lands where there were thirteen, the
  four stones, each seeded 6 m in from its middle toward the map's,
  242 m² of each walked (the middle 552, a landing 158); the rocks are
  not walked, and the ground round them is their stone's. The format is
  `RTNAV4`, a land's number in six bits of a square where it was four
  (`nav::region_of`), eighteen middles (`LANDS`); `RTNAV3`, `RTNAV2` and
  `RTNAV1` are still read, Bridge Race's and the town's being the last.
  The bake's test holds it: every stone's area, each rock walked round
  5.5 m out, the spans (the middle to a stone 3.6 to 4.6 m, a stone to
  its smaller island 25.6 to 26.6 m, a landing to a stone 5.3 to 5.9 m;
  home to a smaller island 50.7 m, three buys where two did).
- **The computer's players** (`docs/bridge-wars.md`, its top entry):
  from the middle to a smaller island over its stone, and back, short
  bridges a jump long and one of 25 m (`bots::way_on`); a quarter of the
  teams, thrown, fetching their first sapphire straight from home and
  the rest from the middle (`Tactics::sapphire_from_home`); opening for
  a smaller island a little less likely (`Tactics::MARS`); and one left
  on a stone or a landing with no way home jumps for ground a jump off
  that leads home, rather than stepping off (`Squad::jump_home`).

**Mars, the second map, since later on 2026-12-11** (Hajun: "i also added
pvptownmap2 for bridgewars. make every gen/spawnpoint work similar to
pvptownmap. and make it so that each bridgewar game, it will choose random
between pvptownmap or pvptownmap2, and also make the bots work for this
map too - u might need map specific/map dependent bot gameplay specs cuz
the 2 map is different in what is good strategy and what is good playstyle
etc."). Hajun's `pvptownmap2.glb`, exported at 23:23 that night (the `.blend`
saved a minute after): 66 objects, 15,236 triangles, 15 materials, no
pictures, every material opaque but the waiting room's glass and the
dome's (`dome`, 15% solid). In the game it is `ArenaMap::Mars`
(`roundtown_net`, the name mine, after its red ground: `mars`,
`mainmars`, `marsisland`), a map of its own beside the town's
(`Venue::Arena(ArenaMap)`, `island::model`); every game of Bridge Wars is
played on one of the two, thrown half and half as it is opened (the
server's `arena::thrown_map`, the device's offline; `RT_ARENA_MAP=town|mars`
on either says which). What it has, in the game's coordinates (the loader
turns a model half round), **stood 0.25 m up as it loads**
(`ArenaMap::lift`), its tops being at 0 where the town's are at 0.25:
the islands' tops 0.25 and the pads' 0.5 as on the town's, so that every
height the game and the server go by is the same on both (mine):

- **The teams' islands** (`Circle` to `.003`, `marsisland`): discs 10 m
  out from their middles, which are 80 m out on the diagonals, at
  (±56.57, ±56.57), stone under them 3 m down. Each is the town's island
  turned an eighth: its anchor (`spawn`, a pillar 2 m square and 3 m high
  on a slab, `Cube.002`...) 6 m from its middle toward the middle of the
  map, its pad (`gen1` to `gen4`) 6 m the other way, **turned 45° with
  the island**, its red-roofed and blue-roofed stands (`MarketStand_2`...)
  either side, with their outlines (`Plane.003` to `.006`: both of an
  island's one object, each 1.5 by 2.49 m, turned 45°, its corners cut),
  and two barrels (`Cylinder`...). Team 0's island, red, is the one
  `gen1` is on, (-56.57, -56.57), top left from overhead, and the teams
  go round from it as on the town's, a quarter turn each, clockwise on
  the screen (mine; on the town's, red's island is `gen3`'s, at the
  bottom: which team begins where is thrown for each game either way).
- **The smaller islands** (`Circle.004`, `.007`, `.009`, `.010`, `mars`):
  about 15 m across, their sapphire pads (`sapphiregen`...) 59.5 m out
  on the axes, between two teams' islands, 39 m of void from each.
- **The landings** (`Circle.006`, `.008`, `.011`, `.012`, `landing`):
  about 15 m across, one before each team's island, 28.3 m out on the
  diagonals, each with an amethyst pad (`amethystgen` to `.003`) at
  (±20, ±20): 34 m of void from its team's island and 8 to 9 m from the
  middle's edge.
- **The middle** (`Circle.005`, `mainmars`): an island about 27 m across,
  its fifth amethyst pad (`amethystgen.004`) at the very middle, ringed 9
  to 10 m out by walls 4 m high (`Cube.001`..., `domewall`) with **five
  ways in, 72° apart**, each about 2.8 m wide, one facing west, toward
  the smaller island at (-59.5, 0); and over it a dome
  (`Icosphere.002`, `dome`, 15% solid), 4.1 to 14.25 m up, on the walls'
  tops. Nobody reaches it, a thrown stick or trap comes down under it
  (`dynamite::lobbed` looks for ground from 2 m over the thrower's feet),
  and the camera, 15.5 m over you, looks down through it.
- **The waiting room**: the town's map's, glass 30 m square, its floor's
  top 200.5 m up, as on the town's (`bridge_wars::WAITING_FLOOR`; measured).
- **No buses, no roads, no water**: the void all round and under
  (`island::bottomless`); nothing of the town's middle, its lamps or its
  ring.

What the game goes by on it is `roundtown_net::Layout::MARS`, beside the
town's `Layout::TOWN` (until then constants, `ARENA_ISLANDS` and the
rest): every island, anchor, pad, shop and arrival, read off the export
and held to it by the tests, per map (`ArenaMap::ALL`), that held the
town's. The team pads' turn is `Layout::pad_turn`: what a pad makes comes
up square to it (`bridge_wars::pad_turn`, `Pile::make`), a shop's outline
is a box turned as it is (`market::Zone::turn`, found from its corners:
square to the world, exactly as ever, on the town's map and Last
Stand's), and a pad's words stand clear of its corner. Where the zombies
come up on it: each team's island, its smaller islands and its landings,
three metres off each landing's pad (`bridge_wars::zombie_spot`; mine).
The bots' grid of it is `shared/src/mars.nav`, baked as the town's is
(`src/arena/nav_bake.rs`): thirteen lands, the teams' four, the smaller
four, the four landings (`Region::Landing`) and the middle under its
dome.

**The map as it is since 2026-12-11** (Hajun: "update the bridge wars
map with the updated pvptownmap. i moved the waiting room a bit up. i also
removed the water fountain in the middle and put void, and also put
another island in the middle that will be the 5th amysyst gen, so u need
to bridge to it. also i added some props like benches and bushes. update
the map and update the bots so they work with the new updated map"; his
export of 20:34 that day, the modifiers applied: 144 objects, 97,050
triangles, 89 and 78,380 until then, three pictures, every material
opaque but the glass). Read part by part against the export before it;
what the game goes by, and what changed in it:

- **The waiting room is 50 m higher again**: its floor's top 200.5 m up,
  its walls to 205.5 (`roundtown_net::bridge_wars::WAITING_FLOOR` 200.5,
  150.5 until then; offline the floor is read off the map as ever, and a
  test holds the two together).
- **The pond is void**: the fountain (`outerfountain`), the path beside it
  (`peoplepathnexttofountain`) and the water are gone, and nothing is
  under the middle of the map inside 27.46 m but the island in it. Off the
  path's inner edge is a fall as off any island's. The path round it
  (`peoplepathoutsideoffountain`, 27.46 to 44 m out, its top 0.25), the
  road, its crossings and the lamps are as they were.
- **The island in the void** (`Circle.007`): a disc 6 m out at the most,
  its top 0.25 as every island's, stone under it to -0.75; on it four
  curved walls (the material `road`) 3.6 to 4.72 m out and 2.9 m high,
  each an eighth of the way round, between 0 and 45 degrees, 90 and 135,
  180 and 225, and 270 and 315 (turned from east toward +z, as the game
  has it), an eighth open between each and the next, with a walk about a
  metre wide round them inside the rim; and in the middle
  `amethystgen.004`, a pad 2 m square as the others are, at (0, 0), its
  top 0.5 (`PAD_TOP`). From the path to the island is 21.5 m of void; a
  bridge laid straight in from a team's side is 22.6 m, inside one buy
  (25 m). `roundtown_net::AMETHYST_PADS` has it fifth (`MIDDLE_PAD`): the
  fifth amethyst generator, made at the same rates as the four on the path
  (`bridge_wars::GENERATORS` 17, `FIRST_AMETHYST` 12; each team's forge
  numbered from 17 since, 16 until then). The bots' map calls the island
  `Region::Core`.
- **Benches and planters** (Hajun's "some props like benches and
  bushes"): 47 benches (`Node.001` to `Node.048`, the materials `mat20` and
  `mat23`) in two rings round the path, 32 to 33.5 and 37 to 39 m out,
  and eight planters of bushes (`PlanterBushes`: `dirt`, `plant`, `wood`)
  35 m out, 6 m either side of each axis, beside the amethyst pads; solid,
  as everything of the map is, and walked round (the road and its four
  lanes, 44 to 71 m out, are clear of them, so the buses go as they did).
  Two of the three trees (`pine_tree`, `tree01.001`) stand a few metres
  from where they stood.
- The anchors, the shops, the pads but the fifth, the team islands and
  the smaller ones are where they were: the tests that read each off the
  map pass as they did.
- **The bots' map baked again** (`RT_BAKE_NAV=1 cargo test --lib
  nav_bake`, `shared/src/arena.nav`, 42,632 bytes, 39,832 until then): ten
  lands where there were nine (`RTNAV2`; Bridge Race's and the town's
  grids, baked before it, are read as they are, with nine), a team's
  island 294 m2 a body walks, a smaller one 422, the path round the void
  15,005, the island in it 68 (its walls and its rim not walked); and no
  `Pocket` any more (the pond's water, 1,936 m2 that held a body and could
  not be walked out of). Drawn as a picture from the bytes, the benches,
  the planters and the lamps stand on the path as holes in it, the void is
  bare, and the island in it is ringed by its walls with the four ways in
  between them.

**The map as it is since 2026-11-11** (Hajun: "i updated the pvp map
slightly. adjust the spawn locations/etc accordingly. dont rebuild apk.
just fix"; their export of 18:50, with the modifiers applied, the islands'
arrays whole: 89 objects, 78,380 triangles, three PNG textures embedded,
the trees'). What the game goes by, and what changed in it:

- **The waiting room is 50 m higher**: its floor's top 150.5 m up, its
  walls to 155.5, its glass white at a twentieth. From it, under the
  camera 24 m over you, the whole middle of the map and the islands either
  side are in sight. `roundtown_net::bridge_wars::WAITING_FLOOR` is 150.5
  (100.5 until then); offline the floor is read off the map as ever.
- **The anchors** are the objects `spawn` to `spawn.003`, still in the
  material `spawn`: two pyramids base to base, 8 triangles, standing on
  their point on the slab's top, 0.75 m up, 1.41 m square at 2.25 and
  ending at 3.75 (a cube on its corner, 0.54 to 3.96, until then), 124 m
  out and 0.16 m off each axis, each a quarter turn on from the last
  about the middle. `ARENA_ANCHORS` is (0.16, 124), (-124, 0.16), (-0.16,
  -124), (124, -0.16); the bar over each stands 4.4 m up
  (`arena::ANCHOR_BAR_OVER`, 4.6 until then). They had stood up to 0.92 m
  from there, placed one by one; left at the old numbers, six of the
  eight triangles of team 0's pillar would have stayed in the way after
  it broke, being further from where the game had it than `is_pillar`
  reaches (the test that reads the pillars off the map failed on the
  distance).
- **Each island's middle is open ground**: the desk is gone, and in its
  place two market stands (`MarketStand_2` to `.007`, the model in
  `assets/polypizza/`, blue-roofed and red-roofed) 4.65 to 5.94 m either
  side of the middle, a barrel behind each (`Cylinder` to `.007`), and
  round the front of each a white outline on the ground (`Plane.003` to
  `.006`, in a material called `activation`, 2 cm over the island: drawn,
  and walked over as the road's paint is; the one at the red stand is
  where the shop opens, since that night, `market`). Everyone still
  arrives in the middle (`ARENA_ISLANDS`), and is no
  longer shoved to a desk's edge; the second of a team, 4 m toward +X,
  stands on islands 0 and 2 0.65 m from a stand, at the edge of its
  outline, and on islands 1 and 3 between the middle and the anchor's
  slab or the pad. The anchor's slab is where it was, and the low pad at
  the far edge is `gen1` to `gen4`. **No lamp stands on an island any
  more** (the four at their far edges went: 20 lamps, all in the middle),
  so at night an island had the moon alone, until its anchor was made to
  glow and light it the same evening ("Bridge Wars' respawn anchors glow
  and light their islands by night", with the street lamps, near the top
  of this file).
- **The rest**: the four smaller islands, `SapphireIslands`, 24 m across
  and 125 m out on the diagonals, each with a pad (`sapphiregen` to `4`)
  and two palm trees; four more pads in the middle, 35.8 m out on the
  axes (`amethystgen` to `.003`); a pine and two trees on the planters;
  the fountain's tower and bowls gone from the pond, which stays; the
  islands' tops `stone`. None of it is anything to the game but land and
  scenery. Hajun's `amethyst_item.glb`, `gold_item.glb`,
  `sapphire_item.glb` and `silver_item.glb` in `assets/` were loaded by
  nothing, and the pads were scenery, until that night, when they became
  what the generators make and where ("Games", above).
- **Checked on the map itself** (a throwaway test drawing what a body
  bumps into, removed): the stands, the barrels, the slabs and the trees'
  trunks are solid and nothing else is; no invisible wall under a stand's
  roof or a tree's leaves, which a part left open over a walkable place
  would make ("A solid has to be a closed shape"). A test keeps every
  arrival on the island's own top with nothing reaching into a body there
  (`every_arrival_is_dry_land_in_the_map_with_the_void_beyond_the_islands`).
  The server's bots, which have no map, walk through the stands as they
  did the desk.
- **`PROTOCOL_VERSION` is 10 still, and the server was deployed with the
  new numbers** (2026-11-11, the binary before kept on the VM as
  `roundtown-server.prev-2026-11-11`): without it the server put everyone
  100.5 m up, under the new room, over nothing. An app with the map
  before (APK 17, which was not rebuilt) is put 50 m over its own room
  online, which is open to the sky, and falls into it; the server lets
  any fall go (`Pace::take`), so nothing is put back.
- Seen in the desktop build, scripted (`arena::Ask::Enter` and `Skip`
  written by a throwaway module, removed), offline and online against the
  VM: waiting at (0, 150.5, 3), the map under the glass; arriving at
  (0, 0.25, 130) and staying there; the anchor with its bar over it, the
  stands, the barrels and the outlines drawn, the minimap with all eight
  islands; and back in the town. Not by hand, and not on a phone.

The map (Hajun, 2026-11-07: "use pvptownmap instead of roudntownmap ...
make the player start in the center of one of the 4 bridge connected
island, remove the ocean and it will be a void that if you step over, u
fall and then u 'die' and respawn back at your spawn ... pressing melee
(the punch) actually deals 'knockback' (minecraft 1.8.9 bedwars style
melee knockback) ... make the camera top down for even the player mode")
is Hajun's `pvptownmap.glb`: Round Town's middle, the pond and its
fountain (the fountain's water is drawn but does not run there, the
fountain being read off the town's model alone), the ring road round it
in its two halves with the strip of grass between, the lamps and the
paving out to 76 m, and no houses, trees or outer road; and out of it
four wooden bridges, one along each axis, each to a round island at 130 m
(`roundtown_net::ARENA_ISLANDS`; since the evening of 2026-11-07, when
Hajun scaled the islands' object to 0.65 across the ground, its array of
four with it, and shortened the bridges to meet them: 200 m, 32 m across,
over a smaller island at 125 m, with 14 m bridges, that morning), 20.8 m
across and 3 m thick, its top 0.25 m up, the smaller island's far half
under it; the bridges planked, 3.5 m wide, their deck 0.5 m up with a lip
either side to 0.75; and, since 23:21 that night, the waiting room over
the middle (above). All of it stands in the sky. No buses drive it (the
buses are the town's, `car`) and no AI of the town walks it, only the
game's bots. **Everyone arrives in the very middle of their island**
(`roundtown_net::ARENA_ISLANDS`, 130 m out on each axis; later that
night, Hajun: "make the spawnpoint in the center of the island so that u
dont need to hide the purple rotated cube"): the `spawn` pillar and its
slab are drawn and solid as anything else now (the game hid the pillar
and arrived at it for the evening before, `island::SPAWN_MATERIAL`,
gone). The desk across each island's middle (there until the map of
2026-11-11) begins 0.1 m past the
middle, so a body arriving is shoved to its edge, toward the bridge; and
the pillar's slab, 0.5 m high, is a wall to walking (as the fountain's
rim is, "A body steps up anything under 0.5 m"), to be jumped onto or
gone round: a scripted run north from the middle stopped at it.

- **The islands and the bridges are Geometry Nodes arrays in
  `pvptownmap.blend`**, which Hajun's exports leave off (that morning,
  and again at 16:44 that evening): their `.glb` has one island, one
  small island and one bridge (124, 124 and 44 triangles, where applied
  they are 496, 496 and 176). `assets/pvptownmap.glb` is the file
  exported again with Apply Modifiers ticked (`export_apply`, and from
  `assets/` itself: exported from a copy elsewhere, the bridges' wood
  texture, `assets/woodplanktexture.jpg` by a path relative to the
  `.blend`, is silently dropped), 41,006 triangles since that evening
  (40,878 that morning), and that is how to export it after a change.
  That evening's change: the islands pulled in to 130 m (above), the
  bridges planked, the `wood` material a texture embedded in the `.glb`
  (the game's second texture, after the Soft Couch's) on a bridge of 44
  triangles, its deck 0.5 m up and a lip either side to 0.75 (a
  see-through blue box of 12 until then), and the islands' tops `path2`,
  the paving's brown, in place of `stone`. **The texture is a JPEG, which
  Bevy decodes only with its `jpeg` feature**, on in `Cargo.toml` since:
  without it the whole town fails to load ("invalid image mime type:
  image/jpeg" in the log) and everyone waits in the air over nothing.
  Every part has a material and every walkable top faces up (checked both
  times). **The map's third version of the day (17:31), exported by Hajun
  with the modifiers applied** (their `.glb` is byte for byte the applied
  export: so it is the file as they made it, 41,642 triangles, 46
  objects), furnishes one island, the one at the game's +Z
  (`TOWN_ISLANDS[0]` since late that evening, `[2]` for an hour;
  Blender's +Y, the top of Hajun's screen in Blender and the bottom of
  the game's, the camera's top being -Z): two stone slabs (`Cube`, 2 m
  square, 0.25 m high at the far edge; `Cube.001`, 0.5 m high, a jump,
  toward the bridge), on the second a purple pillar 3.4 m tall in a
  material called `spawn` (`Cube.002`, 5 m from the island's middle
  toward the town), and a cafe desk 11.3 m long and 0.9 m high
  (`Cube.003`) lying across the island's middle. **A `spawn` part marks
  where that island's first arrival stands** (`island::SPAWN_MATERIAL`,
  since Hajun's "make the user spawn in the bottom one with the
  furnishes"): the game neither draws it nor stands anyone on it, and
  `TOWN_ISLANDS[0]` is set by hand to its spot, on the slab (the server
  has no map to read it from); the ring of seven round it, 4 m out,
  clears the slab, the desk and the bridge. For an hour seat 0 arrived
  on the bare island opposite. **The fourth version (18:27) furnishes
  all four islands alike**, each with its slabs, desk and `spawn` pillar
  turned a quarter on from the last, so every island's arrival is its
  own marker (`roundtown_net::ARENA_ISLANDS`, `TOWN_ISLANDS` that day, all four by hand, 123.8 to 124.9 m out),
  and stands a street lamp at the far edge of each (24 lamps now):
  50,270 triangles, 62 objects. Hajun's export of it again had one small
  island and one bridge, so `assets/pvptownmap.glb` is the applied
  export. **A glTF position is not a game
  position**: the game turns every model half round about the upright
  ("Models"), so a point read off the `.glb`'s JSON is at (-x, y, -z) in
  the game, and a dump that forgets it puts a thing on the opposite
  island (as mine did for an hour that evening); the game's own reader,
  `island::glb::read`, has it right. **The
  pond has a floor under its water**, 0.1 m up, out to 24.8 m, inside a
  rim 0.7 m high: standing room that nobody walks into or out of, the
  rim being higher than a step, and that a knock can put a body in, to
  jump out of. Until 2026-11-12 this said it had none, and that under
  the pond was the void, which was wrong of this map: found baking it
  for the computer's players ("The computer's players play the game",
  above).
- **There is no sea round the town** (`island::bottomless`, which only
  `Venue::Town` is; the home, the lobby and the plots keep theirs):
  `spawn_island` spawns none for it, and `support` in `src/lib.rs` has
  nothing for a body off the land to come down on (`Ground::bottomless`),
  so it falls, at `FALL_GRAVITY`, until it is `VOID_Y` down, 15 m, a
  second's fall, and dead: `lobby::respawn_the_fallen` puts it back where
  its seat arrives (`send`), you and this device's AIs alike. The sky's
  clear colour is what shows below. Online you are put back at once, no
  move is sent, and the server is asked to put you there too
  (`Ask::Respawn`, `net::ask_to_respawn`, `Online::venue` cleared until its
  `Tell::Arrive` comes), as a fresh arrival: the leap back would not pass
  its check on moves, and be undone. AIs never walk off (`strands`, as
  ever): only a punch takes one over the edge.
- **Everyone arrives on an island, by seat** (`roundtown_net::arrival`,
  `arena_island`, `town_island` that day: seat modulo four, the first of each at the island's
  `spawn` marker's spot, 5 to 6 m from its middle toward the town (its
  middle until the markers came), the next seven on a ring 4 m out, all
  facing the town down the
  bridge; the server works out the same), so that the first four seats of a
  town channel, four people, are on four different islands (Hajun: "when
  there is 2 players+ you will not spawn in the same bridge connected
  island"), and the AIs fill the islands round them, eight to each
  (`lobby::TOWN_SPOTS`, 32). Offline you are seat 0: since late on
  2026-11-07 the island at the game's +Z, the bottom of the screen (the
  top of Hajun's in Blender, its +Y), the one they furnished first, arriving on
  the stone slab its `spawn` marker stands on, 5 m from its middle toward
  the town (Hajun: "make the user spawn in the bottom one with the
  furnishes"; the bare island at -Z until then). Coming online, the
  server seats you, and a
  seat on another island than the one you arrived on sends you there as if
  you had fallen (`net::hear`, `Tell::Arrive` with a `spot`, which until
  then never moved you), with the same `Ask::Respawn` after. **This is
  `PROTOCOL_VERSION` 5**: the arrivals, `Ask::Respawn`, and the punch's
  `Ask::Punch` and `Tell::Knocked` (below); **and 6** since that evening,
  the islands at 130 m, which an app with them at 200 m would arrive
  beside, in the void, and have every move put back; **and 7** late that
  evening, the first island the furnished one at +Z, its arrival at its
  `spawn` marker; **and 8** at the day's end, every island's arrival at
  its own marker. The server was deployed with each (2026-11-07; the
  binaries before kept on the VM as `roundtown-server.prev-2026-11-06`,
  `.prev-2026-11-07`, `.prev-2026-11-07b` and `.prev-2026-11-07c`).
- **The punch knocks whoever it lands on back** (`start_punch`,
  `punch_lands`, `Shove`, `Shove::knock` in `src/lib.rs`, the numbers in
  `assets/ui.ron`'s `melee`, `ui::Melee`, Minecraft 1.8.9's throughout, its
  blocks a tick made metres a second): a press of the fist, or F, lands on
  the nearest body in front of you within `reach`, 3 m from your middle to
  their side, and `cone`, 60 degrees all told, no higher or lower than a
  body (Hajun: "if done while both facing the other player/ai and pressed
  when within range"; Minecraft's three blocks from the eyes to the hitbox
  and the crosshair on it), at the press, as Minecraft lands a click, and
  there is no cooldown on the punch itself, as 1.8.9 had none. The swing
  is 0.12 s out and 0.18 back (`swing_out`, `swing_back`: its six ticks;
  0.07 and 0.11 until then). Whoever it lands on is thrown up at `knock_up`
  (8 m/s, 0.4 blocks a tick; their rise halved first and the whole no more
  than that) and carried away from you at `knock_back` (8 m/s, 0.4) and
  `sprint_bonus` more (10 m/s, 0.5, its sprint hit) if you were on the
  move (`Intent::walk` half pushed), what already carried them halved
  first; the carry dies away by `air_drag` (0.91) each twentieth of a
  second in the air and `ground_drag` (0.546: 0.6 friction times 0.91) on
  the ground, in `Motion::step`, through walls and bodies as a walk goes,
  without turning them, and off any edge, `strands` or no, which is what
  knocks an AI into the void. One punch standing still carries a body
  about 3 m; on the move, about 7. Once a punch has landed on a body no
  other moves it for `hurt_time`, 0.5 s (its ten ticks of hurt resistance),
  so at most two knocks a second however fast the presses come. An AI, or
  anyone this device moves, is knocked on the spot. Someone online is
  told through the server (`Hit`, `net::relay_hits`, `Ask::Punch { who,
  running }`; the server checks the two are within 6.5 m where each last
  said, `PUNCH_REACH` in `server/src/players.rs`, and tells the other
  device `Tell::Knocked { by, from, running }`), and their own device
  knocks their body, whose moves then show everyone; nothing is predicted
  on yours. A punch on an AI online is this device's own, as the AIs are.
  `Melee::check` refuses a swing of no time, a cone wider than all round,
  or a drag over 1, as `Car::check` does. Seen in the desktop build:
  unit-tested (the knock, its dying away, whom a punch lands on, the fall);
  not yet by hand or on a phone.
- **The punch's range is drawn round you, as Brawl Stars draws an
  attack's** (`src/range.rs`, since 2026-11-07; Hajun: "right now there
  is no hit range indicator for the melee. i want to make it similar to
  brawlstars - a default of 1/8 circular sector hit indicator with white
  outline and less white area that is both semi transparent, projected
  only for the client's view - which revolves around the player depending
  on player facing direction"): a flat band lying on the ground in front
  of you, turned the way you face, from `melee.near` out to `melee.reach`
  (0.45 m, your own body's radius, so that it begins at your edge; and
  2 m: Hajun, late that evening, "make the range 2m instead of 1m"; 1 m
  for an hour, after "decrease the reach to 1m"; 3 m, Minecraft's,
  through the day), `melee.width` across where it begins (1.5 m, my
  number, for "make it much more wider near the player") and opening out
  by `melee.cone` from there (45 degrees, an eighth of a circle; 60 until
  that day): the sector of a circle whose sides meet behind you, where an
  arc that wide at that angle has its middle (`range::Sector::of`, 1.5 m
  behind your middle as the file stands); with a `width` of 0, one coming
  to a point `near` in front of you. It is the very range `punch_lands`
  lands a punch in: a body is hit when any of it is within the band, its
  middle within the cone from where the sides meet and no further than
  its own radius past the far arc or short of the near one
  (`Sector::holds`). For its first hour it was a wedge from a point at
  your middle (Hajun: "its not a pointy corner near the player so the hit
  region need to be in front of the player not connected to it. the round
  edge near the player need to be wider"), then a ring sector about your
  middle from `near`, 0.8 m for a minute ("the gap between player and the
  hit indicator is too much now") and then 0.45. A white outline 0.1 m
  wide runs just inside its edge (`range::WIDTH`) over a fainter white
  fill, both see-through, in `colours.melee` of `assets/ui.ron`
  (`outline`, `fill`; my alphas, 0.6 and 0.17 since Hajun asked for
  "slightly more transparent" late that evening, 0.7 and 0.22 before),
  taken again as the file changes, the shape too. Yours alone, offline and online: nothing of it
  goes over the network, nobody else's is drawn, nor an AI's; put away in
  the car. It lies as high over your feet as a step (`range::HEIGHT`,
  `LAND_STEP_UP`), so that under the camera over you the paving beside a
  road or the strip of grass never hides it; the pond's rim does. Unlit,
  drawn two and a half times its colours (`range::GAIN`, as the
  fountain's water is), blended, so `see_through` never takes it for
  something in the way, and so needing the camera's `NoIndirectDrawing`
  on the Adreno, as the sea does. Seen in the desktop build, scripted,
  from over you at 24 and 10 m, facing three ways, and unit-tested (the
  band is the punch's own, arcs, sides and width, the outline inside it,
  every triangle facing up); not yet by hand or on a phone.
- **The camera is fixed straight down over you, in and out of the car**
  (`OrbitCamera::top_down`, the resource as the app opens; Hajun: "make the
  camera top down for even the player mode"): the file's `car.overhead` up
  (24 m) with the top of the screen north (the game's -Z, Blender's +Y),
  the same wherever you are, so that the map is always the same way up;
  it zooms between `overhead_nearest` and `overhead_furthest`, and nothing
  turns it: not a finger, the mouse, the stick, a double tap, a bus, nor
  getting into or out of the car (`drive::toggle` keeps no view to go back
  to). The stick's up is the top of the screen (`camera_ahead`), and you
  face the way you walk. Your eyes, the orbit behind you and everything in
  "The camera stands where you zoomed it" below are still in the code
  behind `OrbitCamera::overhead`, and come back by not starting it over
  you. On desktop the cursor is free from the start, there being nothing
  to look round with (`lock_cursor`, `grab_cursor`: Escape only ever lets
  it go), for the stick, the buttons and the town; `RT_FREE_CURSOR` is
  moot. Talking to someone still comes in to their face and back.
- **The buses drive the outer half of the ring round the pond, round and
  round** (Hajun: "the bus now just goes around the inner circle"): the
  town's only roads are the ring's two halves, 44 to 56 m out and 59 to
  71, each a ring nothing comes into, and `roads::network` makes such a
  ring one stretch from a join at its first point back to it, with its
  own join, never one place with another's (the two halves' first points
  are 15 m apart on one axis, and as one place the bus crossed between
  them, a figure of eight). Of the two the planner takes the longer, the
  outer half, on its outside lane, 67.9 m out, keeping right, which is
  anticlockwise seen from above with north up: 426 m, 71 s with its stops
  short of two of the four crossings, four buses a quarter apart. A test
  keeps it so
  (`in_the_pvp_town_the_buses_go_round_the_ring_round_the_pond_and_nowhere_else`).
  Seen in the log of the desktop build; not yet watched.
- **No houses, so no House Builder in the town** (`build::town` finds
  none and says so), and nobody to talk to but the AIs. The town's name
  still shows as the app opens.
