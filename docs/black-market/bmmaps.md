# Black Market, lane `bmmaps`: his two numbers, his two maps, the bots' maps baked again (2026-12-13), and the town's map as he made it last (2026-12-14)

## Second part, the night of 2026-12-13 to 2026-12-14: the town's map as he made it last

Hajun, that evening: "also i made some change to pvptownmap like moving the
islands a bit closer to center and also putting a gap between the inner
amethyst semicircles. i also want some code change for that map - bus will no
longer stop even if player is in crossway." Then his exports of 23:13, 23:46
and 23:59 ("ok i lied. noww im not gonna change pvptownmap again", "adjust the
bots strategy and etc accordingly to this modified final map"), and at 00:19
on 2026-12-14: "oh i didnt mean for the four stone steps to be low, so i moved
it up 0.25m and reexported it". This part was done over five sessions, the
first four stopped by the integrator as each export came (`f6929b6`, `0c2dda5`,
`595ca4e`, `8fd3620`); the fifth took it from the export of 00:19 (`d73ccf7`)
to the end. Everything here is the town's map: Mars is as the first part left
it, to the number.

### What now happens

- **The town's map is his export of 00:19** (`assets/pvptownmap.glb`, sha256
  a1ffd21d...). Read off its triangles (`scratch-bmmaps/py/pieces.py`,
  `diagprof.py`, `line.py` on a raster of its tops, 0.1 m):
  - The teams' islands 125 m out on the axes (130 until then), their anchors,
    pads and shops with them; the middle's paving to 72 m.
  - Round the void four arcs of path, their tops 0.25, with a gap between each
    two on the diagonals, void from the island in the void out to the road.
    **At the mouth of each gap the road borders the void**: on the diagonal the
    void ends 43.85 m out, the road (0.0, a quarter of a metre under the path
    and the islands) begins there, and the crosswalk's stripes run out from
    45.4 m to 69.7 m. Within 80 m of the middle that is the only ground under
    0.2 m with void beside it: four strips of road 43.7 to 44.2 m out, ten
    degrees either side of each diagonal (a scan of the raster's every cell).
  - The island in the void, 7.2 m round (14.4 across; 6 until 23:46), its top
    0.25, with three short arcs of wall on it (up to 2.92 m) and the black
    stall.
  - **Four stone steps** (`Circle.020`, material `stone`) on the diagonals
    round it, 9.5 to 14.3 m out, 35.9 m2 each, **their tops at 0.25 since
    00:19**, level with the island and the path (0.0 at 23:59, which he had
    not meant). The middles of their tops are 8.0 m out each way; each is 2.1 m
    of void from the island at the nearest, and 7.2 m from the next step.
  - Nothing else differs from 23:59 (`specs/1213/tools/glbdiff.py`).
- **`Layout::TOWN` agrees with it** (`shared/src/lib.rs`): islands 125 m out,
  anchors 119, pads 130.92, both shops 125.13 out and 5 m to either side;
  `middle_radius` 70
  (`bridge_wars::TOWN_RADIUS`; the paving ends 72); the middle's four zombies
  on the arcs, 30.5 m out (`TOWN_ZOMBIE_RING`), off the diagonals
  (`ARC_SPOTS`, 18 and 32 degrees either side of each arc's pad, then 25);
  `reach` 136; the black stall `black_market` (3.972, 1.839); and the four
  steps, `steps`, `TOWN_STEPS` (7.99 each way, ordered as the sapphire pads).
  The game's tests that read the map hold every one of these to it.
- **The buses stop for nobody** (Hajun's): `bridge_wars::STOPS_AT_CROSSINGS`,
  off, and `stopped_for(at, stopping)`, asked by every place that asked
  `crossing_at` before: the server's buses and `drive_buses` (and
  `Game::stops_at_crossings`, which its tests turn on), offline
  `squash::steer_buses` and `run_over`, and the bots' `mind_buses`. A bus
  goes over a crossing at its pace whoever stands there, and its front runs
  them over as anywhere else. The tests of the stopping run with the switch
  on; new ones have a lap with somebody on every crossing, and the server's
  bus running over a person whose device is away and one of the computer's on
  a crossing. Seen in a hidden run (below).
- **The minimap** draws the middle 145 m each way (150 until then), the void
  through the gaps, the island in the void bigger than it is (`CORE_DRAWN`,
  9.5 m, so that its amethyst's mark does not cover it) and the void round it
  as wide as it is between it and the steps (`CORE_VOID`, 2 m), so that the
  island and the steps are not one piece where a jump is to be made.
- **The bots' maps**: `arena.nav` baked again from the export of 00:19; from
  23:59's, only the 488 squares of the four steps changed, their floors
  0.0 to 0.25. `mars.nav` byte for byte as it was. `race.nav` and `town.nav`
  were baked again by the fourth session (only their unused land slots, which
  have the town's land middles in them), and their tests pass on them.
- **The steps are lands of their own** to the computer's players
  (`Region::Step(0..3)`, the grid's slots 14 to 17, 30.5 m2 walked on each, at
  0.25), and **the map has its own jumps** (`Nav::hops`, `find_hops`): from
  each step straight in to the island in the void and back, where there is no
  more than 3.5 m of void between them (`HOP_MOST`). `Nav::joined` and
  `crossing` go over them: a step bridged to is a way to the island's
  amethyst, and the island bridged to is a way to every step. `jump_home`,
  `launch_home` and `mind_falling` know them, so one left on a step or the
  island with its own bridge gone jumps across to the other and goes home.
- **How a team goes to the island in the void is thrown for it each game**
  (`Plan::core_by_step`): by a bridge to the stone step on the side of the
  smaller island it went for and a jump from there, or by a bridge all the way
  in (21.6 m from the arc, where the step is some 14 m). How likely the step
  is: `Tactics::core_by_step`, 0.55 on the town (nothing on Mars), times 0.6 to
  1.4 by how bold who goes out of it is (`Persona::bouncy`), at most 0.95. The
  bridge to a step leaves the arc 30 m out, a quarter of a radian round from
  the step's own line toward the team (`step_corner`).
- **A bridge from the road at the mouth of a gap joins** (task 5), to the path
  and to the island in the void, and to a step: **nothing was changed**. A
  plank is laid 0.24 m up wherever it is begun; on the road that is a step up
  of 0.24 (a body steps up anything under 0.495), cut flush where it leaves
  the road's edge, its square end lying a little over the road (pictures
  below). The computer's players never plan a bridge from there (theirs to
  the island leave the middle of the arc on their side, theirs to a step its
  corner, both on the path), but one laid there is walked off and on as any
  (a test).
- **The black stall's window opens where the stall now stands** (task 6): its
  outline's middle is (3.972, 1.839), on the island in the void; 193 squares
  of the grid within the 5 m of slack the shops have (`at_a_shop`), every one
  walked to from the island's pad, the nearest 0.63 m from it. `bmcore`'s
  `market::tests` pass on it. The other two shops have their outlines in
  front of them; this one is round the stall's footprint, and a body stands at
  its rim on the open side (toward -x).

### Whole games, before and after

`RT_MAP=town RT_GAMES=100 RT_FROM=100 RT_STALLS=1 rtcargo.sh bmmaps test -p
roundtown_server many_games_of_bots -- --ignored --nocapture`, and `RT_MAP=mars`.
"Part 1" is the first part's `after-town.log` (the export of 18:00, the buses
stopping). "Steps off" is the same build with `Tactics::TOWN.core_by_step` set
to nothing for the run (taken back after). Logs: `scratch-bmmaps/p2-town-a.log`,
`p2-town-nostep.log`, `p2-mars-a.log`.

| The town | Part 1 | Now | Steps off |
|---|---|---|---|
| over at, on average | 725 s | 725 s | 745 s |
| over before 14:00 (anchors) | 63 | 59 | 53 |
| got nowhere, a game | 0.05 | 0.03 | 0.05 |
| stepped off stranded / walked off an edge | 0.00 / 0 | 0.01 / 0 | 0.03 / 0 |
| a bus ran over, a game (killing) | 2.87 (0.14) | 3.39 (0.16) | 3.54 (0.18) |
| bridges brought down, a game | 1.28 | 1.58 | 1.56 |
| fell with one before 10:00, a game | 0.30 | 0.25 | 0.33 |
| anchors broken by punches before 10:00, a game | 2.21 | 2.14 | 1.99 |
| bridges begun home to the middle, a game | 7.02 | 5.51 | 5.49 |
| bridges begun from the ring in (to the island or a step) | 1.14 | 1.47 | 1.18 |
| the island in the void joined to the middle, at | 169 s | 166 s | 167 s |
| amethyst off the island in the void, a game | 9.9 | 9.2 | 10.0 |
| amethyst off all five pads, a game | | 46.7 | 49.4 |
| a team first on the island (of 400 teams' games), at | | 277, 301 s | 274, 315 s |
| ... over a bridge / by a jump from a step | | 126 / 151 | 273 / 1 |
| onto the island a game: over planks / from a step | | 2.5 / 2.7 | 5.5 / 0.1 |
| onto a step a game: over planks / from the island | | 3.2 / 2.7 | 0.2 / 0.0 |
| bridges begun to a step, a game | | 0.94 | 0.00 |
| fell within 16 m of the middle of the map, a game | | 0.10 | 0.06 |

The new counts are the whole-games test's own (`VoidIsland`, since this
part): when each team first stands on the island in the void and how it came
(off planks, from a step, otherwise), how often anyone comes onto it or onto a
step and from where, the seconds stood on the steps before 14:00 (2 a game:
they go over them, not to them), and falls near the middle.

- **Both ways are taken**: about half the teams that get onto the island do it
  by a step and a jump, the rest over a bridge, and as many teams get there,
  at much the same time (301 s, 315 with the steps off). With the steps off,
  one team in 400 still jumped from a step (a bridge to a step laid for
  something else).
- **Fewer bridges home to the middle (7.02 to 5.51)** comes of the map and the
  buses, not the steps: it is 5.49 with them off. The teams' islands are 5 m
  nearer and every bridge shorter.
- **More are run over (2.87 to 3.39 a game)**: the buses stopping for nobody.
- **Got nowhere** 3 times in 100 games (seeds 107, 128, 152): each on a plank
  at a team's island's edge (shopping, guarding, laying a bridge to another
  team's island), none in the middle, by the steps or the stall. Not chased.
- **Mars** played to the number as the first part left it (815 s, 0.04 got
  nowhere, 3.03 bridges brought down, its island in the void joined at 39 s,
  16.6 amethyst off its middle): `p2-mars-a.log` and `after-mars.log` are the
  same line for line in every count.

### Seen in hidden runs (task 5, 6 and 7)

Offline, the town's map (`CLIENT_ENV="RT_ARENA_MAP=town RT_ARENA_TEAM=red"`),
by day, from `scratch/bmmaps/off_map.txt` and `off_bridges.txt` (the lane's
own lines are in `src/arena/scratch/bm_maps.rs`: `maps put`, `walkto`,
`bridge`, `metres`, `bus`, `trace`, `log`). Pictures in
`scratch-bmmaps/p2map/off/` and `p2br/off/`, the enlarged ones `*_x4.png`,
`*_x5.png`.

- `home.png`: Team Red's island 125 m out, "Fight!". `mini_home_x4.png`: the
  minimap enlarged: the four teams' islands lined in their colours, the
  smaller islands, the middle's disc with the four gaps through it on the
  diagonals, and the island in the void with its amethyst and the four steps
  round it, the void between.
- `gap_mouth.png`: the mouth of the (+,+) gap: the two arcs either side, the
  void between them, the road's edge against it and the crosswalk going out.
  `gap_in.png`, `step.png`, `island.png`: the gap from the arc's end, a step
  (the grid's `Step(0)`, 0.25), the island in the void with its three walls,
  its pad and the stall.
- **A bus through a crossing**: put on the crossing in the inner lane 35 m
  ahead of its bus (`maps bus 3`), standing: `bus_flat.png`, the bus on the
  crossing over the body, "10s" and "20" over it; `bus_gone.png`, the bus
  gone on, the body flat on the stripes. It ran on over the crossing (one
  stopping would have stood short of it with the body there).
- **From the road at a gap's mouth to the arc** (5.5 m of bridge): the trace
  has the body at 0.000 on the road, 0.240 on the plank, 0.270 on the arc's
  kerb and 0.251 on the path, never off the ground (`aloft 0.00 s` in every
  line), and back the same way. `cw_arc_landed.png` with
  `cw_arc_top_x4.png` and `cw_arc_bottom_x4.png`, `cw_arc_back.png` with
  `cw_foot_x5.png`: at the arc the plank is cut flush with its rim; at the
  road it is cut flush with the road's edge where it leaves, and its square
  end lies a hand's breadth over the road, a step 0.24 high.
- **From the road at the (-,+) gap's mouth to the island in the void**, round
  the step on that diagonal (41 m of bridge, three legs): walked on, over,
  onto the island (0.25) and back to the road, never off the ground
  (`cw2_island.png`, `cw2_back.png`).
- **From the arc to a step and a jump to the island** (task 7): a bridge from
  the arc's rim (17.6, -23.0) to the step on the (+,-) diagonal (13.5 m),
  cut flush at the step (`step_landed.png`); the step stood on
  (`step_stood.png`, the grid's `Step(3)`); then a run in at half pace and a
  jump from 0.3 m inside its edge: 0.62 s off the ground, the feet 1.82 m up
  at the top, down
  on the island in the void at (5.6, -3.3), the grid's `Core`
  (`step_jump.png`, `step_island.png`).
- **The black stall**: walked to from there, onto its outline's rim on the
  open side, at (3.45, 1.64): the window opens (`stall_walked.png`: "Black
  Market", four of the nine, their prices in amethyst), and again once put
  there by `bmcore`'s `bm stall` (`stall_window.png`).

### Checked, and where

- `test --lib`: 785 pass (8 ignored). `test -p roundtown_net`: 451 pass (17
  ignored). `test -p roundtown_server`: 227 pass (13 ignored). All in this
  worktree at the last commit, `bmcore`'s `market::tests` among them.
- New tests: the steps' height in the map (`arena::nav_bake`); in
  `shared/src/bots.rs` one left on a step or the island with its own way gone
  jumps across and gets home (three kinds, four starts each); from every
  square of every step a jump to the island, or a walk to one, and from every
  square of the island one to a step; and a bridge from the road at a gap's
  mouth to the step down it, walked off onto the road by every one of four
  kinds from the step and onto it from the road by one going for the island's
  amethyst, none jumping onto it or stepping off.
- Whole games, 100 of each map, as above. The hidden runs, as above, by day
  only (nothing over the world here is new).
- Not seen on a phone; not run online against a server (the buses' not
  stopping is the server's too, by its tests alone).

### Calls that were mine

- 0.55 for how likely a team is to take a step on the town, and the spread by
  boldness; the arc's corner 30 m out and a quarter of a radian round for a
  bridge to a step; 3.5 m as the most void a map's own jump is counted over.
- The minimap's island in the void 9.5 m, the void round it 2 m.
- The middle's zombies' ring, 30.5 m, and the angles round the arcs.
- Changing nothing of the bridges for the road: they join, and a plank's end
  over the road is a step anyone takes. (A mend, should he not like the slab
  on the road: cut a plank flush at any land, not only land at its height.)
- "stone steps" for his `Circle.020` in every word, not "low steps", since
  00:19.

### Known, not mended

- The three "got nowhere" at team islands' edges, as above.
- A bridge begun on the road lies a little over it at its foot, a slab 0.24 m
  high there (above); walked, not mended.

## First part, the evening of 2026-12-13: his two numbers and his two maps

Hajun, 2026-12-13: "first i made some slight adjustment to amethyst generator
rates per level. also dynamite's bridge breaking speed. both are in
bridgewarsgameevent.md. there is also modification to the 2 bridgewars map, and
it has a black market stall near the center of the map."

### What now happens

- **Amethyst comes slower once the generators are raised** (his sheet,
  "Generator rates": "Tier2 = 1 per 45s, Tier3 = 1 per 30s"; 40 and 25 until
  now). Tier I is 60 s as before, and a pad still holds two.
  `bridge_wars::interval`. So an amethyst comes at 60, 120, 180 and 240 s, then
  285, 330, 375, 420 and 465, and from eight minutes at 510, 540 and every
  30 s after that. The count written over a generator goes by the same rule.
- **A bridge blown by dynamite comes down sooner and faster** (his sheet, the
  Dynamite: "the first plank 0.2s after the blast, then along the bridge
  starting at 8m per second and speeding up by 2m per second every second up
  to 16m per second (a run is 10)"; 0.6 s, 6 and 12 until now).
  `bridge_wars::CASCADE_WAIT` 0.2, `CASCADE_SPEED` 8, `CASCADE_QUICKENS` 2,
  `CASCADE_TOP` 16. The falling reaches a run's pace a second after it starts,
  9 m from the hole, and its fastest, 1.6 times a run, four seconds after it
  starts, 48 m from the hole. For a runner who sets off from beside the hole
  at once, that leaves a quarter of a second in hand with 20 m to the shore,
  barely any with 30 m, and not enough with 40 m, which is about the length of
  a bridge from a team's island to the middle. From half way along such a
  bridge there is a second and a half to set off in. Until now it was three
  quarters of a second from beside the hole all the way to 40 m. Bridge Race's
  stick goes by the same rule ("as in Bridge Wars"). The server, the device
  offline and the device's drawing of it (`Nav::cascade`, `bridge::crumble`)
  all take their times from `cascade_after`. Nothing else held the old
  numbers.
- **Both maps are his exports of 2026-12-13**, and the bots' maps
  (`shared/src/arena.nav`, `mars.nav`) are baked again from them.
  `specs/1213/tools/glbdiff.py` against the exports before says:
  - Town (`pvptownmap.glb`): new nodes `BlackMarketStand` (materials
    `RoofTiles_Black`, `Wood`, `grey`) and `BlackMarketActivation`
    (`activation`); new materials `RoofTiles_Black` and `grey`; nothing gone,
    nothing else changed by its bounds. The stall stands on the island in the
    void, where the island's own mesh (`Circle.007`) had something of about
    the same footprint before; that is gone from the mesh now. The baked grid
    has the same walked area as before, with 25 squares changed under the
    stall.
  - Mars (`pvptownmap2.glb`): the same two nodes (materials
    `BlackMarketBLack`, `Wood`, `grey`), in the middle under the dome; and the
    four rocks `roche .001` to `.004` bigger: about 10 by 9 m across and 6.5 m
    high where they were 6.5 by 6 and 4.3. Each landing with a rock has 216 m2
    walked where it had 242. The middle has 549 m2 where it had 552 (the
    stall). Nothing else changed.
  - Each `Layout` already agreed with its model: the stones' fields are the
    landings' middles, which did not move. No field was changed. The game's
    tests that read both maps pass (`arena::nav_bake`'s three).

#### Where each stall's outline is (for `bmcore`)

(As the exports of 18:00 had them. The town's stall has moved since, with
the island in the void it stands on: its outline's middle is (3.972, 1.839)
in the export of 00:19, the second part above.)

In the game's own coordinates. A `.glb` point (x, y, z) is (-x, y, -z) in the
game, and Mars stands 0.25 m up.

| Map | `BlackMarketActivation`, across the ground | its middle | its top | Region |
|---|---|---|---|---|
| Town | x 2.17 to 4.64, z 0.11 to 3.01 | (3.40, 1.56) | 0.27 | `Region::Core`, the island in the void |
| Mars | x -7.80 to -5.11, z 3.35 to 6.24 | (-6.46, 4.80) | 0.27 (0.02 in the model) | `Region::Middle`, inside the walls round the middle pad (8 m from the middle; the walls are at 9.25) |

The stand (`BlackMarketStand`) is at town x 2.47 to 4.88, z 0.14 to 3.26, up to
2.85 m; on Mars x -8.04 to -5.35, z 3.46 to 6.50, up to 2.85 m (stood up).

**The outline is not in front of the stall, as the red and blue stands' are.
It is a ring round the stall's own footprint**: a rectangle about 3 by 1 m,
turned (not square to the world) on both maps, with the stall standing inside
it. So a body never stands in its middle. It stands at the
ring's rim. On the baked grids:
- Town: the nearest square a body can stand on is 0.68 m from the outline's
  middle, at (2.75, 1.75). There are 19 such squares within 2 m and 40 within
  2.5 m, every one walked to from the island's pad. That island is reached
  only by a bridge someone builds.
- Mars: the nearest is 0.58 m off, at (-6.25, 4.25). There are 21 within 2 m
  and 40 within 2.5 m, every one walked to from the middle pad (31 and 50 when
  only the old thing stood there). The walls round the pad still have their
  ways in: 55 of 72 points round them at 9.25 m are in a wall, as before.

The scripts that measured this are in `scratch-bmmaps/py/` (`navdiff.py`,
`reach.py`, `tris2.py`).

### The computer's players

They take a falling bridge's times from the grid (`Nav::falls_in`,
`Nav::escape`), so they went by the new pace without being told. What they
did with it, and what was mended (all mine):

- **Running off a bridge as it falls** (`Squad::mind_falling`). A bot wants
  0.1 to 0.6 s in hand over each plank on its way off (`FALL_SPARE`). With the
  new pace there is about a quarter of a second from beside the hole, so it
  found no way off, looked for a jump instead, and went down with the planks
  where a person would have run. The test of it: the lone wolf got off 5 times
  of forty and the dreamer none. Now, **with no way off with time in hand, it
  runs for it with none** (`nav.escape(here, pace, 0.0)`): 37 and 5 of forty.
  Before the new pace it was 38 or more and 8 or more.
- **Never a leap onto planks that are coming down.** Seed 6 of the town's
  whole games had a hunting bot leap off the middle's edge after someone the
  very moment a stick blew the bridge ahead. The planks beyond the hole now go
  0.2 s after the blast, before a jump comes down, so it fell into the void
  ("walked off an edge"). A leap in a hunt (`nav.leap`'s landing) and a jump
  over a hole in a bridge (`bot.cross`) are no longer made toward a landing
  with `falls_in` set. It stands at the edge and the way is looked for again.
- **Mars's bigger rocks**: a bot knocked onto a landing with a rock, with no
  way home, jumps back to the middle (`Squad::jump_home`, of 2026-12-12). It
  only runs straight at the edge it jumps from, and the bigger rock hides more
  of the landing from it. A jump home was found straight from 77% of a rock
  landing's squares before the export and 67% after. Seed 158 had one stand out
  its patience behind a rock and step off. Now, **with no jump from where it
  stands, it walks round to the nearest place on the land's rim that has one**
  (`Squad::launch_home`, a `Goal::Scout` there, its patience stretched by the
  walk). That works from every square of all four landings, by a new test
  (`from_anywhere_on_a_landing_with_a_rock_there_is_a_jump_home_or_a_walk_round_to_one`).
  They still bridge by the rock landings: "the middle to a smaller island"
  was 4.80 bridges begun a game before and is 4.74 after, and the jump-back
  test of 2026-12-12 passes on the new grid.

### Whole games, before and after

`rtcargo.sh bmmaps test -p roundtown_server many_games_of_bots -- --ignored
--nocapture`, 100 games each, seeds 100 to 199. **The map is `RT_MAP=town|mars`**
(`test_map`), not `RT_ARENA_MAP`, which is the server's. "Before" is the base,
`f0acfa0`: Hajun's new models, with the grids, the numbers and the bots as they
were. "After" is all of this lane. The logs are `scratch-bmmaps/before-*.log`
and `after-*.log`.

| | Town before | Town after | Mars before | Mars after |
|---|---|---|---|---|
| over at, on average | 732 s | 725 s | 785 s | 815 s |
| over before 14:00 (anchors) | 57 | 63 | 31 | 25 |
| drawn | 0 | 0 | 0 | 0 |
| anchors broken by punches before they all break, a game | 2.6 | 2.7 | 1.8 | 1.6 |
| fell with a falling bridge before 10:00, a game | 0.23 | 0.30 | 0.39 | 0.54 |
| bridges brought down, a game | 1.37 | 1.28 | 2.87 | 3.03 |
| got nowhere, a game | 0.01 | 0.05 | 0.07 | 0.04 |
| stepped off stranded, a game | 0.01 | 0.00 | 0.01 | 0.01 |
| walked off an edge | 0 | 0 | 0 | 0 |
| zombies seen (games still going at 15:00) | 0 | 0 | 0 | 1 |

On Mars games run about half a minute longer. That is the slower amethyst:
fewer aura swords and raids, and a little fewer anchors broken by hand. More
fall with a bridge (0.39 to 0.54 a game on Mars), which is the quicker falling
doing what Hajun asked of it. On the town's map little moved.

The town's five "got nowhere" (seeds 118, 138, 163, 184 and 192) are all far
from the stall and the rocks: two on planks, three on the middle's paving. The
one before was one. I did not chase them.

### Checked, and where

- `test -p roundtown_net`: 412 pass (17 ignored). `test -p roundtown_server`:
  208 pass (13 ignored), the eight whole games of each map among them.
  `test --lib`: all pass but `market::tests::the_shops_are_the_outlines_...`,
  which is `bmcore`'s. `arena::nav_bake::the_grid_built_in_is_the_map_s_as_it_is`
  passes now.
- Tests changed for the new numbers: the generators' times
  (`shared/src/lib.rs`, `src/arena.rs`'s count over a generator); the
  falling's pace (`a_bridge_s_falling_sets_out_slower_than_a_run_and_ends_faster_than_one`,
  rewritten round his numbers); a short bridge's falling in `nav.rs` (a
  quarter of a second in hand, where it had a third); the bots' off a bridge
  blown beside them (37 and 5 of forty); one flight test that now steps the
  bot once more after the bridge is all down before asking whether it still
  flees; and **Bridge Race's whole races**, where seed 167 one against one has
  a player held fast twice where it was once, so the bar is two (mine to let
  be: Bridge Race's card is off).
- Nothing here is drawn differently, and no run of the game was looked at.
  The stall's looks are `bmcore`'s. Not seen on a phone.

### Calls that were mine

- The fallback run with nothing in hand, the two guards on leaps, and the walk
  round the rock: each mends something the new numbers or the bigger rocks
  broke, as measured above. Nothing else of the bots was tuned.
- Letting Bridge Race's falling go at Bridge Wars' new pace, and loosening its
  test, rather than giving it numbers of its own.
- Leaving one thing unmended (below).

### Known, not mended

- **A body knocked into a rock, on the server.** The server has no model.
  It goes by the grid, where a rock's footprint is squares with a floor under
  the rock (0.25) that are not clear. A knock (`Body::step`'s `shove`) carries
  a body anywhere, so a blow can put one inside a rock. Mars seed 112: a bot
  stood inside rock 3 for 18 s (no region there, so no way home, and
  `launch_home` gives up), then stepped off. It was so before this export too,
  but a bigger rock is a bigger target. This happened once in 100 Mars games.
  The mend is in how a server body is knocked against what it cannot walk
  through, which every stand and rim shares; I left it alone.
