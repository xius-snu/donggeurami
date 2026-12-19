# Maps: the islands are Blender models

> Moved out of `CLAUDE.md` on 2026-11-14, word for word, to keep that file
> short: `CLAUDE.md` has the rules and how things stand now; this is the full
> account of what was built, why, in whose words, what was tried, and what was
> and was not checked. Dated entries are newest first. Where the text says
> "above" or "below", or names another section in quotes, that section may be
> in another file here: the table in `CLAUDE.md` says which.

## Over the void, a column with nothing in it from the computer's lowest floor up to a metre is nothing: the city's ledges (2026-12-19)

Hajun asked how the lips worked, after APK 114 had the city's roofs flat,
and was told: whoever comes off one of the four cut corners of the middle
roof lands on a ledge two metres down and cannot get back up but by a Leap
Potion, a Ground Slam or the Lifeline, while the computer's players, whose
grid has no floor there, go on down past it as off any edge. Offered his
`.blend`, the code, or leaving it: "ye just fix it in code".

**The ledges.** Past each of the middle roof's four cut corners (|x| + |z|
= 17 in the game) the building under it (`Plane`) is cut less (to 18.02),
and the top of that corner of each storey is a ledge, 3.2 m along the cut
and 0.7 m out: at -1.75 for the top storey, two metres under the roof, and
again five metres lower on each storey under it, each under the one above.

**What it is now** (`src/island.rs`, `src/arena/nav_bake.rs`; nothing of
`shared/` or `server/` changed, no deploy):

- **On a map over the void** (Bridge Wars' five, Bridge Race's), **a
  column with nothing in it from `nav::FLOOR_BASE` up to a metre, and a
  floor lower down, is nothing up to that metre** (`Island::over_the_void`,
  `Island::hollow`, `island::LAND_UNDER`): no floor, no wall, nothing
  anyone is inside of. `FLOOR_BASE` is -0.5, three quarters of a metre
  under the land's top and the lowest floor the computer's grid keeps
  (since the morning of that day, `docs/bridge-wars.md`); the metre is the
  height that grid is read from. What is higher, the waiting room 200 m
  over the middle, is as it was. So a body over one of the ledges falls on
  past it into the void, as off any other edge and as the computer's
  players' bodies did already, and is dead as any fall is. The ledges are
  drawn as they were: a body goes down through them, and through the
  corner of the building under them.
- **Mine**: a rule for every map over the void rather than the city's four
  places, kept by nobody's hand; the metre, the grid's own; and the floor
  wanted lower down. Measured that day on each map over the void, every
  quarter of a metre (the lattice a body is tested on): it makes nothing
  of 152 squares, the four ledges, 38 each, and of nothing else on any
  map. Without the floor wanted it would have made nothing of 17,988
  squares round the volcano's lava (its rock under the lava, all of it
  steep) and of 132 of the town's map's too.
- **What it costs.** On every map over the void but the city no square of
  the 2 m grid the island's triangles are filed under has a floor lower
  than -0.5, and nothing more is looked at. On the city nearly every one
  does, 3,019 of the 3,145 that hold anything, its buildings' storeys
  going on down into the void, with 123 triangles a square on average: so
  each square keeps a list of its own of those that may reach between
  -0.5 and a metre, 11 on average, and of the lower floors
  (`island::Lows`), and a column is looked at through those alone. A
  first way of it, looking through the whole square again, was never
  committed.
- **The computer's grids are read from each map as the game now reads it**
  (`nav_bake::map`), and come out the same.

**Checked.**

- **Tests**: `over_the_void_nothing_lower_than_the_computer_s_grid_holds_a_body`:
  on every map over the void nothing is made nothing but the city's four
  ledges (none elsewhere: a map exported with another such column stops
  it, to be looked at); at each ledge the map read as one solid has its
  floor at -1.75 and as the game reads it none, and nothing walls a body
  falling there down to -29 m; the roof half a metre in is at 0.25; and
  the waiting room over the ledge is as it was.
- **In the game**: the desktop build, hidden, with a throwaway that was
  never in a commit, put your own body on the city's middle roof by its
  north-east corner, at (8.25, 8.25), and two seconds later over the
  ledge, at (8.75, 8.75), with no game running. Built from APK 114's
  sources, it stood on the roof, and then came down onto the ledge at
  -1.75 three tenths of a second later and stood there for the five
  seconds left. Built with this, it stood on the roof, and then fell on
  past the ledge, -2.55 m at the same moment and -30 a second later,
  still going as the run ended.


Hajun, with APK 108 on his phone: "also in the middle of the pond, there
is a invisible, immovable collision thing."

**What it was: two things, with one cause.** The game keeps a body out of
the inside of things by counting, straight up and straight down from where
it would stand, the surfaces over it and under it (`Island::buried`): a
closed thing has as many tops over its inside as it has bottoms under it,
and anywhere the count does not come out even is taken for the inside of
something. The town is read as one thing, all its meshes together, so one
face too many anywhere in a column fills that column from top to bottom.

- **The three pieces of tube he keeps hidden in Blender** (`Circle.008`,
  `.014`, `.018`: the two entries below) came out in his export of the
  evening of 2026-12-17 again, eight metres under the pond's floor. The
  entry below says of them "where nothing sees or reaches them; left
  there". **That was wrong, and mine.** They are open, faces with no other
  side, and counted from the pond's floor down they read as the inside of
  something: a wall nobody could see, a metre wide, across the pond's
  floor 4.8 m west of its middle (in the game, from (-4.9, 0) to (-3.9,
  0), and the ground beside it).
- **The slides' troughs themselves.** Where two lengths of one of his
  troughs meet, faces lie over each other: at one place the floor's top
  is there twice, a millimetre and a half apart; at another two lengths
  share a seam with their faces counted against each other. Under each
  such place everything down to the pond's floor was the inside of
  something: **five patches of the pond's floor, 6 to 12 m out from its
  middle, each a metre or so across to a body**, under troughs 2 to 30 m
  overhead (in the game, about (8.1, -2.9), (-5.2, -2.3), (-10.4, 1.1),
  (4.0, 8.8) and (1.1, 11.6)). Whether his exports before that evening's
  had them too was not looked at.

Counted on the pond's floor every tenth of a metre: 806 spots where a
body had no room and nothing of the map was within its reach, with all of
it read as APK 108 read it; 561 with the sunk pieces left out; none now.
Over all the town's ground within 70 m, every quarter of a metre: 116,
80, none, every one of them in the pond.

**What it is now** (`src/island.rs`, `src/slide.rs`; nothing of `shared/`
or `server/` changed):

- **A mesh that lies wholly more than 2 m under the sea's height is no
  part of its map's shape** (`island::sunk`, `SUNK`), on a map that has a
  sea; over the void (Bridge Wars' maps, Bridge Race's) nothing is left
  out, whatever its height, since there ground far down may be meant. It
  is drawn as it was, which is not at all: it is under the ground. Mine:
  the rule, and its 2 m, deeper than anything of a map with a sea goes
  that a body reaches. Read off each model that day: of the seven maps
  with a sea (the town's two, the lobby's, House Builder's, home, Knock
  Off's ice, Last Stand's) these three pieces are all that is sunk.
- **A water slide's trough is a sheet of the map's shape**
  (`Island::with_sheets`, `slide::trough`: a material called `waterslide`
  and something after it, but the platforms'): a floor and a wall where
  its surfaces are, as anything is, and nothing is ever buried inside
  one. A trough is a shell a hand thick; nobody is inside it. `Islands`
  keeps a model's sheets beside its triangles (`Islands::sheets`), so
  that whatever makes the town's shape again makes it with them
  (`build_on`, with what stands on the plots; `reshape`), and the first
  town's house-raising (`build::town`) leaves troughs and sunk meshes out
  of what it reads back. Mine. **A new kind of thin open thing in a map,
  a net, a sail, a fence of single faces, wants the same**: read as a
  sheet, or closed in Blender.

**Checked.**

- **Tests**: `nothing_is_buried_inside_a_sheet` (a slab with a second face
  a millimetre and a half over its top, ten metres up: read as one solid
  with the ground it fills the ground under it; as a sheet it fills
  nothing, and is still a floor and in the way where it is);
  `nothing_unseen_walls_a_body_under_the_town_s_slides` (the town as the
  game reads it, every quarter of a metre within 30 m of the pond's
  middle, which is all the slides go over: wherever a body has no room,
  some of the map is within its reach at its heights);
  `nothing_under_the_town_s_pond_walls_a_body_wading_across_it` (the sunk
  pieces: with them read in, the walk across the pond's middle is walled
  for a metre of it; `RT_SUNK_SHOW=1` prints which meshes are sunk and
  where the wall was; and nothing is ever sunk over the void).
- **In the game**: the desktop build, hidden, waded the pond's floor
  through each of the five patches and through the sunk pieces' wall at
  two places, 2.5 m in 0.9 s each time, a person's pace: through all
  seven.
- **Blend In's grid is as it was**: its six tests pass against `town.nav`
  as baked on the evening of 2026-12-17 (`blend_in_bake`, whose reader
  leaves the sunk pieces out too; the pond is water, and no square of the
  grid is in it), so no bake and no deploy.

**For his next export of the town**: nothing has to change. The three
hidden pieces are 260 triangles of nothing in every phone's download:
Visible Objects ticked under Include, or the pieces in the
`glTF_not_exported` collection his file has, or deleted, takes them out.
The troughs' doubled faces are his to leave.

## The town's export of the evening of 2026-12-17: the slides changed, the hidden pieces back under the ground

Hajun's `roundtownmapv2.glb` of 20:33 that evening (`docs/town.md`, at its
top, has what the slides are now and what the game does with them). For
whoever reads a map next:

- **The pads to jump up by are of the troughs' own materials now**
  (`waterslideyellow`, `waterslide_red`...), no longer the platforms'. What
  a part of the slides is, is told by its shape (`slide::Piece`): under
  2 m across the ground, a pad to stand on; more than 15 square metres of
  level floor, a whirlpool's bowl; else a trough. A new piece of a slide
  that is small is a pad, whatever it was meant as.
- **The whirlpool's bowl is one object of two materials**
  (`waterslide_red` and `waterslidedarkred` by name, blue and green to
  look at), its floor's parts grouped by where their middles are
  (`slide::Bowl::read`).
- **The three hidden pieces of the entry below are in this export again**
  (`Circle.008`, `.014`, `.018`: Limit to Visible Objects was not ticked,
  or they are shown again), but eight metres or so under the pond's
  floor, where nothing sees or reaches them; left there, and a test of the
  slides counts only what is over the ground. Out of the next export they
  would save nothing worth the asking.
- The plots, the roads and the ground are as they were: `land::HOMES`
  agrees with the model still. **The town's grid for Blend In's crowd was
  baked again** (`RT_BAKE_NAV=1 cargo test --lib blend_in_bake`,
  `shared/src/town.nav`), the pond's pads and troughs having moved, and
  the server deployed with it.

**The pond's floor went down to the sea's height** in the same export
(found an hour later, by Hajun's "the pond keeps changing colors back and
forth between dark blue and light blue"): `outerfountain`'s floor from
0.10 m to -0.50 m, a deeper pool, which is `WATER_Y` to the centimetre, so
the sea's sheet, bobbing, showed in the pond half the time. The sea has a
hole under a pond since (`sky::no_sea_under`;
`docs/rendering-and-frame-rate.md`, at its top). What else goes by that
height: a body in the pond stands on its floor as on any, and **wades
there, at 0.72 of its pace**, as in the sea's shallows (`wading`: feet
lower than a quarter of a metre over the sea's height), which it did not
in the shallower pond; it jumps as anywhere, which is the way out over the
rim. `dry_ground`, which the computer's walkers ask, takes ground at the
sea's height for sea, and none of them goes into the pond.

## Hajun's three hidden pieces out of the town's export (2026-12-17)

Hajun: "also in the map, there is a blue piece that should have been
hidden, but it got in the game. the lone piece. remove that lone water
tube piece." In his `roundtownmapv2.blend` three objects are hidden,
`Circle.008`, `Circle.014` and `Circle.018`: pieces of tube one beside the
other across the pond's middle (in the game x -9 to -2.7 m, 1 to 2 m up),
of `waterslide_red`, which is the blue of the blue and green slide (its
green is `waterslidedarkred`). Hidden in Blender is not left out of an
export unless the exporter is told so (Include, Limit to: Visible
Objects), and his `roundtownmapv2.glb` had all three: the lone blue piece
lying in the pond in APK 103.

- **The town's `.glb` exported again** from his `.blend` (a copy of it;
  his file is as he saved it), by Blender 5.2.2's own glTF exporter, with
  Visible Objects ticked and otherwise as he exports: with it unticked
  and Apply Modifiers on, the same exporter makes his file to the byte.
  The new file is his but for the three pieces: 119 objects to his 122,
  nothing else different (compared by a script of mine, outside the
  repository).
- **When he exports it again**: tick Visible Objects under Include, or put
  such pieces in the `glTF_not_exported` collection his file already has,
  which the exporter never takes; or they come back.
- **Blend In's grid** is as it was: its test passes against the new
  file as `town.nav` was baked (the pieces, over the pond, were never in
  it), so nothing of `shared/` changed and the server is as it was. The
  game's other tests that read the town off its model pass too.

## The town is Hajun's second, `roundtownmapv2.glb` (2026-12-16)

Hajun: "use the new roundtownmapv2 as the default lobby map". His
`roundtownmapv2.glb`, saved from `roundtownmapv2.blend` (both his, both in
the repository since), is the town as `roundtownmap.glb` has it but for
the pond: the fountain gone, and three water slides with their platforms
and pads in its place (`docs/town.md`, at the top).

- **One switch** (`island::TOWN_V2`, on): `island::TOWN_MODEL` is the file
  the town and Blend In load (`island::model`), and what reads the town's
  model outside it does too (`roads::round_town`, the buses' way off the
  road's paint; `blend_in_bake`). Off, it is the old town again.
- **Compared with the old one** before the switch, by each material's
  triangles, the parts' names and the plots' middles (a script of mine,
  outside the repository): the same but for the pond's parts. The game's
  tests that read the town off its model pass against it, `land`'s of the
  plots' middles (`roundtown_net::land::HOMES`) and the roads' among
  them.
- **Blend In's crowd's grid baked again** from it (`RT_BAKE_NAV=1 cargo
  test --lib the_grid_built_in_is_the_town_s_as_it_is`): 83 squares in
  the pond differ, and the server is deployed with it.
- **The slides' troughs are land** as any part is: walked on, bumped
  into, a floor to stand in; the ride itself goes by the slide's own
  reading of them (`slide`), not by the land. The platforms' and the
  pads' tops face up, and a body stands on them.
- **The old town** stays in the repository, out of the APK
  (`mobile/android/app/assets-left-out.txt`); the iPhone's build takes all
  of `assets/`, both.

## Lava is a material: drawn, and nothing to stand on (2026-12-15)

Hajun's third map of Bridge Wars, `pvptownmap3.glb`, has a crater of
lava: one flat part with a material called `lava`, 5.5 m under the tops
of the land round it. A part with that material (`island::LAVA_MATERIAL`,
by `is_material`, so `lava.001` too) is drawn as lava (since later that
day: `src/lava.rs`, a shader of its own whatever the part looked like in
Blender, its glow drawn on the land by it and lights over it by night;
the top entry of `docs/rendering-and-frame-rate.md`) and is
left out of the map's shape, as water is: nothing stands on it, bumps
into it or lands on it. Where it is and how high is the map's own
`roundtown_net::Layout::lava` (a disc: how far round the middle of the
map and its top; a test in the game reads the model against it), and
whoever is a metre under its top is dead, as one who has fallen into the
void is (`bridge_wars::lava_under`, `dead_under`). Mine, Hajun having
said nothing of what lava does: left as ground it was a floor at the
bottom of a pit with sheer walls, somewhere to stand, and to throw
things onto, with no way out. Unlike water it is not see-through and is
not `sky::DrawnFirst`: it is solid, drawn with the solid things (as the
model had it, a dark red lit as anything is, until `lava` drew it).
**Lava that is not one round sheet about the middle of its map wants
`Layout::lava` thought again.** The whole account is at the top of
`docs/bridge-wars-map.md`.

## Under the roof of a shop's stand a body keeps to the ground (2026-12-14)

Hajun: "one quick problem. jumping while inside the black marketstall or
getting hit, it make u stuck there". A map's shape is every triangle of
it, and a stand is a roof over a counter with a strip of open ground in
front, where its shop's outline is: lifted there, a body was pushed over
the counter by the roof's low front and came down standing on it, walled
in. Since then the ground a body is moved over knows the roofs of the
island's stands (`Ground::roofs`, `market::Roof`, read off the map as the
shops are: the parts in a roof's material say which objects are stands),
and under one no jump begins, a blow lifts nobody, nothing of the stand
higher than a step holds a body up, and its legs are stopped by the
counter however high its feet are. The whole account, what was checked
and the calls that were mine: the entry of 2026-12-14 at the top of
`docs/bridge-wars.md`. **A new stand in a map, or anything a body can get
under and be lifted in, is worth the same look**: the tests of
`market::tests` play the scenes at every stand of both of Bridge Wars'
maps, and fail for a stand that leaves anyone on it.

## The town's map has Hajun's plot planes (the evening of 2026-11-18)

Hajun: "also for the map in the main lobby map, use the updated
roundtownmap with the plot planes so i can see the plot planes." Their
export of 2026-11-17 23:54 had sat in the tree uncommitted, and APK 41 was
built with the one before; it is committed now and in APK 42, with its
`.blend` and `.blend1`. What is new in it: 48 flat planes of the material
`plot`, 24 m across, 0.27 m up on the ground, in a tan of their own
choosing, walked on as ground. Checked: the town's grid for Blend In's
crowd (`shared/src/town.nav`) baked again from it came out byte for byte
the same, so the server needs nothing new for it; `cargo test --lib` reads
the map (the arrival ring on dry land, the roads' paint); seen hidden by
day, standing in the middle of one at (-25, 90): a tan square under you.
Nothing in the game knows of the plots: they are Hajun's to use.

## The islands are Blender models

`assets/roundtownmap.glb` is the town (Hajun's, 2026-10-30: "i made a new map
in replace of circlemap"; `circlemap1.glb`, the old town, stays in the repo
and out of the APK), `assets/testhomemap.glb` your home, and
`assets/lobbymap.glb` House Builder's lobby. Each is a Blender model (`.blend`
beside it), not code; `island::Venue` names the files. Since 2026-09-27 your
home is the plain `homemap.glb` with a 3 m high room (a doorway facing where
you arrive) and a 6 m wall to your right, for trying the camera against
ceilings and walls; House Builder's plots are still the plain `homemap.glb`. `src/island.rs` reads
every triangle back out of each spawned scene, and that is what players stand
on and bump into — no bounds are kept by hand anywhere. Reshape the land,
re-export, and the collision follows.

- **All three are loaded at startup and all stand at the origin.** A game of
  House Builder adds eight more, `Venue::Plot(0..8)`, a copy of `homemap.glb`
  for each builder, and takes them away when it ends. What keeps them all apart
  is `island::Venue`, carried by everything that moves or collides — players
  and town objects alike. Bodies only collide with what shares their venue,
  and only the island you are on is drawn (`show_where_i_am`). Anything added
  to the world without a `Venue` is drawn everywhere and left out of collision
  altogether.
- **A shape is read once per model** (`island::Islands`), so the eight plots
  share one.
- **Everyone arrives on a ring round the middle**, seat by seat, facing in
  (`island::arrival`, through `roundtown_net::arrival`, which the server
  goes by too): in the town 31.5 m out (`TOWN_ARRIVAL_RADIUS`), on the path
  round its pond, and 6 m out on the grass of the home, the lobby and the
  plots. 6 m out in the new town is in the pond, 0.4 m deep, inside a rim a
  jump gets out over and the computer's players never would.
- **Someone modelled into a map is not land.** Skinned meshes are left out of
  the shape: they are drawn where their skeleton puts them, not where their
  transform does, so read as land they stood somewhere else entirely. (The
  House Builder read that way was an invisible wall 23 m out from the
  fountain, on the road to them.) Give such a person a collider in code, as
  `builder::settle_house_builder` does.
- **The sea is everywhere the model has nothing underfoot,** at `WATER_Y` — z = -0.5
  in Blender. The land's flat top is z = 0 (`LAND_TOP`); the lowest ground on
  any island, the home's sand, is z = -0.2 (the new town's roads are at 0, its
  paving 0.25 over them), so keep anything walkable above about -0.25 or it
  counts as wading. Each island has
  its own sheet of it drawn (`sky::sea`), hidden and shown along with the island.
- **Water inside a map is a Blender object with a material called `water`**
  (`island::WATER_MATERIAL`), like `Water_fountain_water` in the town's fountain
  basin. The game draws it with the sea's own material, whatever it looks like
  in Blender, and leaves it out of collision, so players stand on the bottom,
  not the surface. The fountain's is 0.45 m up, over a floor at 0.05 and under
  a rim at 0.55: from inside, the rim looks a hand's width over the water, but
  it is half a metre over your feet. Since 2026-10-08 (Hajun asked for water
  in the "second and third smaller circle" too) the tower's two bowls hold
  water as well, `Water_fountain_water_middle` at 0.915 m and
  `Water_fountain_water_top` at 1.44 m, each 1 cm under its brim, with the
  tower's own 32 corners so its edge lies on the bowl's wall. They were added
  to `circlemap1.blend` by script and exported with the exporter's defaults,
  which reproduce Hajun's export of the town byte for byte (checked first);
  nothing else in the file changed. In the new town the fountain stands in
  the middle of a pond 60 m across (`water`, 0.5 m up over a floor at 0.1,
  inside a rim 0.7 m high), and its bowls' water came over from the old
  town as `water.001`, as Blender names a copy: a material called as
  another is, with a dot and a number after, is that one
  (`island::is_material`), for water, road, paint and bulbs alike.
- **Fixed in `roundtownmap.blend` on 2026-10-30** (my doing, before it was
  played): `Road`, the road under all the town's paving, and
  `peoplepathoutsideoffountain`, the path round the pond, were inside out,
  their tops facing down, which the game falls through; their faces were
  turned round (no triangle moved, checked over 3,000 points). The road's
  paint (`Circle.001`-`.004`, `Plane`-`Plane.004`) had no material, which
  glTF draws white and wholly metallic, near black, and the buses' way round
  is read off: it was given `roadwhite`, the old town's (0.86 grey). The
  water tower's legs and the booth under it, on the island east of the town
  (`Cylinder.001`, `Cube.001`), had none either: they were given
  `default_grey`, Blender's own look (0.8 grey, rough 0.5), as they showed in
  Blender. A default export of Hajun's file reproduced their glb byte for
  byte first; the export after differs in those materials and those faces'
  winding alone. Saved without a `.blend1` of mine, so that theirs is theirs.
- **The town's second version, later on 2026-10-30**, is Hajun's
  `roundtownmapbackup.blend` (untracked), the file in which they keep their
  modifiers (Hajun: "i dont want to apply the modifers in that file"):
  roundabouts with 8 m of road round their islands rather than 6, white
  lines down the edges of the roads, 12 street lamps, 10 fewer trees (14),
  and its houses grey with blue or pink roofs. At their asking it was copied
  over `roundtownmap.blend` and every modifier applied there, each object
  checked triangle for triangle against what its modifiers made; the
  boolean cutters (`Road Cutters`) deleted, as Hajun deleted them from the
  first version, or a default export has them as walls; the edge lines down
  the straight roads (`Plane.005`), which had no material, given `roadwhite`
  in `roundtownmap.blend` only (the backup was open in Blender); and a
  linked node group nothing used dropped. A default export of it is the
  backup's export with Apply Modifiers and Visible Objects ticked, node for
  node, but for that material: 49,584 triangles (33,696 before), 20,160 of
  them the lamps. The fixes above came over in the backup.
- **The town's third version, that evening**, made the same way from the
  backup (Hajun saved at 18:14), and the same check passes: 20 street lamps,
  each an object of its own (`streetlam`, `.001` to `.019`): a pair either
  side of each of the four gaps in the ring's strip of grass and of each of
  its corners, 72 m out, and four 43 m out, inside the ring, in line with
  the straight roads; 4 trees
  (14); the strip of grass down the middle of the ring (`Circle`) 0.25 m
  high rather than 0.5, under a bus's underside, and the planters 0.5 rather
  than 0.75; and the road under the town (`Road`) and round the roundabouts'
  islands (`Circle.007`) made slabs 2 m deep by a Solidify, the sides of the
  town's edge going down into the sea. 58,736 triangles, 33,600 of them the
  lamps. Their top and bottom are cut into triangles each its own way, which
  found a flaw in how a vertical line was tried against a triangle: its
  slack was a share of the triangle, and half a millimetre outside the
  road's edge a line met its bottom and missed its top, and was taken for
  inside it (a bus test failed there). The slack is a distance since
  (`island::EDGE`, 0.1 mm). Edge lines `Plane.005` still have no material
  in the backup.
- **What the old town taught, for any town**: a part with no material loads
  near black; keep a lamp an object of its own (the old town's 23 came joined
  three to an object, and were split by script, while whatever hid you faded:
  a lamp in the way faded its whole object; since nothing in the town fades
  (2026-10-25), the new town's 12 are one object as Hajun made them); keep a
  sign's font simple
  (Calibri Bold was 1,500 triangles a letter, Blender's own a few hundred);
  and the exporter leaves modifiers off by default (the old town's outer
  road dashes came as one dash and a Geometry Nodes Array): apply them, or
  tick Apply Modifiers when exporting.
- **Normals must point out of the land** (Mesh > Normals > Recalculate Outside).
  Up and down are read from the winding, so a top turned inside out is fallen
  through, even though the double-sided material hides it on screen.
- Faces steeper than 50° are walls, not floor. Anything thinner than 0.25 m can
  be walked through. Players wait where they arrive until their island has
  loaded.
- **A body steps up anything under 0.5 m** (`LAND_STEP_UP` in `src/lib.rs`,
  0.495; it was 0.75 until 2026-09-30, when Hajun made it 0.5). Half a metre
  itself, and anything higher, is a jump: later that day the fountain's rim,
  exactly 0.5 m over the floor of its basin, could be stepped out of, and
  Hajun wanted a jump. It is also where the band a body is tested against
  walls starts, so what stands between it and the head is in the way.
  Nothing else walkable in any map is exactly 0.5 m up from its
  neighbour (checked: only the fountain tower's tiers and some furniture
  tops, like the bookshelf's rows). An AI cannot jump, so it never steps
  down anything it could not step back up (`strands`, and the walks it
  picks in `ai::dry_all_the_way`): it keeps out of the fountain's basin.
- **A body is the shape of the model** (since 2026-10-08; of the old model,
  `limbperson.glb`: `playercharacter.glb`, since 2026-11-01, is narrower,
  0.35 m across the legs and 0.45 the shoulders, and bumps as wide as
  before): its legs, 0.42 m
  across (`LEG_RADIUS`), up to its hips at 0.65 m, then rounded out to its
  body and arms, 0.9 m across (`PLAYER_RADIUS`), from 0.8 m up to its head
  (`resolve_player_solids`, through `Island::walls_round`, which looks down
  each square of the lattice once for all three widths). Until then it was
  the full width from half a metre up, and the fountain's middle bowl could
  not be stood on: the top bowl, at the thighs of anyone on it, shoved them
  off into the basin.
- **A body stands on whatever is under its legs** (`support`): the ground
  under its middle, unless the ground under its legs, round that, is higher
  by more than a slope makes it (`EDGE_RISE`, 0.15 m), and then it is
  standing on an edge. Until 2026-10-08 only the middle counted: coming down
  with the legs on an edge and the middle just past it, a body sank past
  the edge, half into it, and was shoved out sideways once it reached its
  knees (Hajun: it "glitch steps", "any time" onto an edge). Missing an
  edge by more than the legs, the wider body above them is still eased off
  it, 0.12 m at most in a frame. Standing on the ground under its middle,
  as it nearly always is, a body does not look under its legs at all.
- **A solid has to be a closed shape.** Bodies are tested by dropping a
  vertical line through every triangle (`Island::blocked`), and where the
  surfaces it meets do not add up, the space is taken for the inside of
  something. A part left open — a gable with no bottom over a doorway — fills
  the doorway. Model roofs, gables and posts as closed shells.
  On a plot, each piece down on it is counted on its own, and only at the
  heights it reaches (since 2026-10-03). Before that the whole plot was
  counted as one, and a piece that is not a closed shape (most furniture: a
  blanket that is only a sheet, the cafe chair) threw out the count for
  everything over or under it. A chair downstairs put invisible walls on
  the upper floor over it, and a bed upstairs filled the room under it: in
  Hajun's two floor house the upper floor was sticky to drag pieces over,
  with spots nothing could go and players stuck. The islands themselves are
  still counted whole, but for the walls the game makes again round holes,
  each counted on its own, on a plot and in the town, and the town's window
  panes (since 2026-10-30). Counted with the rest of its house, the wall
  under the Square House's front gable was open to walk through: the gable
  is inside out, its underside facing up at the very height of the top of
  the wall, and two surfaces facing the same way at one height are taken
  for one, met on the seam between two of its triangles. Every town house
  had one wall a body walked out through (Hajun: "make sure player cannot
  go through the transparent house walls"); a test keeps it so
  (`a_wall_counted_on_its_own_is_solid_under_a_gable_inside_out`), and
  walking eight ways out of a town house in the desktop build, only the
  doorway lets you out.
- Anything baked into a map is scenery: the tap menu cannot move it. Only
  objects from the town save below, and House Builder's pieces while you
  build, can be edited.
