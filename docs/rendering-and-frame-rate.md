# Rendering and frame rate

> Moved out of `CLAUDE.md` on 2026-11-14, word for word, to keep that file
> short: `CLAUDE.md` has the rules and how things stand now; this is the full
> account of what was built, why, in whose words, what was tried, and what was
> and was not checked. Dated entries are newest first. Where the text says
> "above" or "below", or names another section in quotes, that section may be
> in another file here: the table in `CLAUDE.md` says which.

## No sea under a pond: the town's pond no longer changes colour (2026-12-17)

Hajun, with APK 106 on his phone, an hour after his new town went into it:
"the pond keeps changing colors back and forth between dark blue and light
blue".

**Why.** In his export of that evening (`docs/maps-and-collision.md`, at
its top) the pond's floor went down from 0.10 m to **-0.50 m**, a deeper
pool to come down into, and -0.5 is the sea's own height (`WATER_Y`). Each
map has a sea of its own, one sheet four kilometres across, under the whole
island, and the sheet bobs 3.5 cm up and down every ten seconds
(`SEA_BOB_AMP`, `SEA_BOB_SPEED`). So for five seconds it lay over the
pond's floor, a second blue under the pond's own water, the dark blue; and
for five under it, the pond as he made it, the light blue. It was on the
PC too: two pictures of the same view from the run of 21:55 that evening
have the pond in the two blues, and nobody looking at them for the rider
saw it.

**What.** A pond has a floor of its own and no sea in it, whatever the
height of its floor: **the sea's sheet has a hole under every pond of its
map** (`sky::no_sea_under`, `sky::sheet_without`). A pond is water of a
map's own (a part whose material is `water`) lying wholly over the sea at
its highest (`sky::pond`): `island::read_island` finds them as it reads a
map, and the sea of that map is given a sheet of its own, as wide as every
sea's and of as many squares, with a line more along each edge of each
pond's box and the squares inside it left out (lines from edge to edge, so
that no corner of one square lies along the side of another). Every other
map's sea is Bevy's plane as it was, the same mesh: of the maps with a
sea, only the town's two have water of their own (read off each: the
pond, and in the first town the fountain's two bowls over it). The hole is
the box round the pond's water, fifty metres square, and the pond is
round: what the box takes besides is under the land round the pond, every
half metre of it (a test).

**Mine**: that it is the sea that gives way (the other ways were his
floor a hand higher, which is his model, or the whole sea a hand lower in
every map); the box rather than the pond's own outline.

**Checked.** A test (`sky::tests::there_is_no_sea_under_the_town_s_pond_
and_land_over_the_rest_of_the_hole`): read off his model, one pond, its
floor under the sea's highest, the sheet facing up, none of it inside the
box, its area the whole sea's less the box, and land over the sea at
every half metre of the box that is not under the pond's water. In the
desktop build, hidden, offline, by a throwaway driver taken out again:
thirteen pictures of the pond a second apart, over more than one bob of
the sea, six from the pond's edge and seven from over it; a patch of open
water in them is the same colour to a tenth of a level of 255 in all of
each view, with the sea at its highest and at its lowest. The game's unit
tests pass in a clean copy of the commit, 842. **Not checked**: on a
phone from here.

## The running water's shader made safe for the phone, and the water slides' water drawn by it (2026-12-16)

The water down the town's new water slides (`slide`, `docs/town.md` at the
top) is the fountain's running water (`fountain.wgsl`,
`FlowingWater::chute`, a bluer look): one sheet a slide, three draws, 968,
2,168 and 1,800 triangles, see-through, its streaks moved by the frame's
time alone, so that nothing of it is worked out or sent from one frame to
the next; marked `sky::DrawnFirst` as every sheet of water is, and casting
no shadow. Hajun asked for the water with "minimal compute resource".

With it the shader was brought to the rules the sky's and the lava's keep
(Hajun's town having had the fountain's alone, which a phone had drawn
since 2026-10):

- **Nothing made a length of one**: the glance (how edge on the water is
  seen) was the dot of two `normalize`d vectors, which a phone makes no
  number of where one has no length; it is the dot over the root of the
  product of their lengths, kept over nothing.
- **The time as its share of the hour**: `globals.time` comes round to
  nothing every hour, and the streaks, moved by it in seconds, jumped then.
  The shader takes it once, as its share of the hour, and moves each look's
  swells a whole number of times an hour (`fract(floor(speed / apart *
  AN_HOUR + 0.5) * hour)`), so the hour's turn is seamless: as fast as
  they were to a part in a thousand.
- A test reads the shader for it, as the sky's and the lava's are read
  (`fountain::tests::the_running_water_s_shader_keeps_to_what_a_phone_draws`):
  no `pow`, `normalize` or `inverseSqrt`; the one root of what is kept over
  nothing; nothing divided but by the swells' spacing, the hour and those
  lengths; the time taken once; and no name WGSL keeps for itself.

**Checked**: the unit tests; hidden on the desktop by day and by night, the
water down all three slides. **Not checked**: a phone.

## The volcano's lava drawn as lava: a shader of its own, its glow on the land by it, lights over it by night (2026-12-15)

Hajun, having played on the volcano: "ok in the volcano map the lava just
looks like a solid rock that just happens to be reddish, rather than
actual melting hot lava visual. try to adjust either the blend file's
lava material or some code graphic to make it look like actual lava with
minimal animation if possible as well as glow/illumination that makes
that region bright, then rebuild apk and push to git."

`src/lava.rs` and `src/lava.wgsl` (both new), `src/lamps.rs`
(`by_night`), `src/lib.rs`, a comment in `src/island.rs`, the list of
shaders in `src/drivers.rs`'s test. The app's own: nothing of the rules'
or the server's. **In APK 96** (`docs/building.md`). **Not seen on a
phone.**

**What it was.** In his model the lava is one part, a solid of sixteen
sides, 29.3 m out at its top and 35 m deep, with a material called
`lava`: a dark red (0.19, 0.02, 0.00, linear), matte. The game drew it as
it draws any rock, lit by the sun and the moon: red rock by day, dark
rock at night.

**In code, his model left as he made it** (mine; he offered either). A
material in Blender can give lava a colour or an even glow, and an even
glow comes into the game as one flat orange: no cracks, nothing moving,
and no light on anything by it. A picture of lava would be somebody
else's art or one more thing baked here, and a tile that shows as one
across 60 m. So the part called `lava` is found as its map loads
(`find_lava`, as `island` finds water) and given a material of the
game's own. **Nothing here knows the volcano**: any map with a part
called `lava` gets all three things below, wherever its lava is.

**1. The lava itself** (`lava::Molten`, `lava.wgsl`, `lava::MOLTEN`; the
look all mine, he having said what it should read as):

- A dark crust (`CRUST`) broken into plates some 2.6 m across (`PLATE`),
  the molten rock in the cracks between them: a deep red at a crack's
  edge (`EMBER`, drawn at 1.5 times its colour), a yellow glow down its
  middle (`GLOW`, at 4.2 times: what is unlit is tonemapped as
  everything is, and only what is drawn well over its own colour reads
  as light). In broad patches that drift across the lava the cracks
  widen from 8% of a plate to 62% (`CRACK`), until the plates are
  islands in it.
- **The "minimal animation"**: each plate's middle wanders a little
  about its place at a pace of its own (`WANDER`), so the cracks slowly
  shift; the hot patches drift (`DRIFT`); and each plate's cracks dim by
  up to 28% and come back to a slow beat of their own (`BEAT`,
  `BEAT_TAKES`). By the frame's time alone: nothing is sent to the GPU
  from one frame to the next.
- **How**: for each dot drawn, the nine plates about it, each plate's
  middle placed by dice made of whole-number arithmetic (the same on
  every GPU, where the sine of a big number is not), and the distance to
  the nearest two: where they are equal is a crack. The heat is four
  sines of where the dot is. No picture is read. By where a dot is in
  the world, so it is one lava whatever shape the part is.
- Unlit, as bright by night as by day, lava being its own light. Solid:
  drawn with the solid things, the phase every phone has always drawn;
  no shadow cast, no prepass, both faces.
- **The frame's time comes round to nothing every hour** (`globals.time`
  is Bevy's `elapsed_secs_wrapped`, its `wrap_period` an hour; read in
  Bevy's source). Written first with the time in seconds, the whole lava
  would have jumped to another pattern once an hour of the app being
  open. So the time is taken once, as its share of the hour, and
  whatever moves turns the whole number of times an hour nearest its
  pace (`turned`): it is where it began as the hour ends. A test holds
  the shader to it. (`fountain.wgsl`'s streaks and the stars' twinkle
  take the time in seconds and do jump once an hour, as they always
  have: small, and not touched here.)
- **For a phone** (`RENDERING.md`): nothing raised to a power, nothing
  `normalize`d, every root that of a sum of squares, the only things
  divided by numbers handed in; a test reads the shader's text for each,
  as the sky's is read.

**2. Its glow on the land** (`lava::SPILL`, `Survey::spill`). Why the
light is not lights alone:

- **Hajun's `basalt`, which all the land of the volcano is, is all but
  black and glossy**: base colour (0.027, 0.020, 0.019), metallic 0.4,
  roughness 0.18. Of the light that falls on it 2% comes back; the rest
  of what shows on it is a mirror's glint (the white patch on the rock
  by day is the sun's own, and was there before this).
- **Tried, lights alone**: 0.9, 1.3, 3 and 6 million lumens each, 2 to 5
  m over the land. At night the rock went from navy to maroon, by day it
  did not change, and at the strengths that began to show on the rock
  the pad, the stall and anyone by them were drawn white.
- So the glow on the rock is drawn: **a sheet laid 4 cm off the land's
  own faces and added to them** (`AlphaMode::Add`, unlit, never hazed,
  no shadow), built once as the map loads out of the map's own
  triangles, each cut into pieces no longer than 1.25 m (`SPILL_CUT`;
  19,681 triangles on the volcano), each corner as see-through as
  the glow is faint there. On the tops of the land: 15% of the glow's
  colour at the lava's edge (`SPILL_TOPS`), fading to nothing 6 m in
  from it (`SPILL_REACH`). On the walls that stand in the lava or within
  2.5 m of open lava (`SPILL_WALLS`): 85% at the lava's top
  (`SPILL_FOOT`), fading up to nothing a metre over the land
  (`SPILL_OVER`). Its colour an orange at 1.6 times itself
  (`SPILL_GLOW`).
- The same by night as by day: by day a warm edge to the rock and a lit
  pit, at night the brightest thing there is but the lava.
- It is an entity of its own with the map's `Venue`, not under the
  model: what is under the model is read for the map's shape
  (`island::read_island`). Drawn before every other see-through thing
  (`sky::DrawnFirst`), so a range, a ghost of a plank or a bubble is
  over it. Nothing of it where no land is lit, and no mesh made with no
  corners.

**3. Lights over it, by night** (`lava::LIGHTS`, `Survey::spots`,
`lamps::by_night`). For what is not basalt: whoever stands by the lava,
a pad, a stall, a bridge over it.

- **Where** (`Survey`): the lava is looked over from above a metre apart
  (`LOOKED`): a point is open lava where no land is over it. Its shore
  is whatever is not open with open lava right by it. A light may hang
  over any open point 0.9 m from land (`CLEAR`); the place that lights
  the most shore not yet lit within 11 m (`REACH`) is taken, or of the
  places that light three quarters as much (`NEARLY`) the most open, so
  that one hangs over the middle of a channel and lights both banks;
  and so on until all the shore is lit, twelve at the most (`MOST`).
  **On the volcano twelve**: four in the crater, 12 to 13 m out, between
  the island in the lava and the land round it, and eight 18 to 27 m
  out, by the channels; 97% of the shore and more has one within 11 m
  (a test, which reads the model).
- **Each**: 2.5 million lumens, half a street lamp's (`LUMENS`),
  reaching 15 m (`RANGE`), an orange (`COLOR`), 5 m over the land
  (`LIFT`: down on the lava one would light the pit's walls and nothing
  seen from overhead), a ball 6 m in radius (`BALL`) so that its shine
  on the glossy rock is a wide sheen and no dot. No shadows.
- **From dusk to dawn, as the street lamps are**: by day, beside the
  sun, a picture with them and a picture without were the same to the
  eye at the four places compared; and lit, they would have had the
  camera sort lights into Bevy's few thousand cells all day, which it is
  spared while no lamp is lit (`lamps::cells`). At night an anchor's
  lamp has that on already. With the four anchors, sixteen lights at
  night of the 24 that light at once (`lamps::MOST_LIT`).

**Two things about his model that this ran into**, for whoever touches
it next: the lava is a solid whose sides flare out below its top, and
its sides are no lava to hang a light over (the first lights hung 29 to
32 m out for it: only what is within half a metre of its top counts,
`LEVEL`); and **Bridge Wars' waiting room, 200 m up, is part of the
map's model and is over the crater**, so that nothing was "open" until
what stands more than 20 m over the lava was left out (`OVERHEAD`).

**Not tried**: bloom (the world is drawn in one pass with no picture of
it kept to blur, `ONE_PASS`, and a blur is a phone's whole screen
again); a glow given in Blender (above).

**What it costs, on this PC** (hidden, at the crater from the island in
the lava, 960 frames each, the game holding 120 a second, so the GPU's
own time is not in these): by day the main world's work 1.69 to 1.72 ms
a frame and the render world's 1.96 to 2.00, no more than the same place
with none of this (1.75 to 1.85 and 2.07, measured at night with the
four anchors' lights). At night, with the twelve lights: 2.10 to 2.11
and 2.24 to 2.27, about 0.3 and 0.2 ms more. **On a phone: not
measured.** If one minds: `lava::LIGHTS` off first (the night's cost),
then `lava::SPILL`; `lava::MOLTEN` off is the red rock again.

**Checked.** The lava's five unit tests (where the lights hang on the
volcano, read from the model; a made-up pool, its one light and its
glow; the glow's sheet on the volcano, on the tops and up the walls; the
shader's text; that it is drawn bright enough), `drivers`' test of the
game's shaders with the lava's in its list, the game's 814. Hidden, the
desktop build with the scripted driver (never committed): the crater
from overhead at nine places by day and four by night and at sunset,
enlarged; with the lights and without, by day and by night; drawn as the
phones draw (`RT_PREPROCESSING=gpu`) and as an Adreno 730 does (`=cpu`)
at night, the same picture; nothing in any run's log but the game's own
lines. The iPhone's type-check.

**Not checked.** A phone: none of it has been drawn by one. The solid
lava is in the phase a phone has always drawn and its shader keeps the
phones' rules, but only a phone shows what a phone draws; the glow's
sheet is in the see-through phase, with the water and the clouds
(`NoIndirectDrawing`). An iPhone. A game with people in it.

**Not done.** The minimap has no colour for lava; a death in it reads as
one in the void does; nothing walks across it that could not before.

**Mine**: doing it in code; the whole look; the glow as a drawn sheet;
the lights by night alone; every number. His: that it should read as
molten, move a little, and light the place.

## Everyone's body drawn on the Galaxy Tab S8 and every GPU of its kind: Bevy's skinning shader mended as it loads; the desktop draws as any phone does when asked (2026-12-10)

Hajun, with APK 86 on his Galaxy Tab S8 Ultra: "i tried downloading the
apk on my samsung galaxy tab s8 ultra, and the game works, but the player
models are invisible (just the face is visible) so ppl look like floating
face. see tabs8playermodelbug.jpg. fix any compabitibility issue across
mobile devices, samsung phones, apple phones, samsung tablets, apple
ipads, etc so this kind of similar error does not happen. then rebuild
apk and push".

`src/drivers.rs` (new), `src/lib.rs`. The app's own, no deploy. **In APK
87** (`docs/building.md`). His picture, `tabs8playermodelbug.jpg`, stays
at the root out of git, as it came.

**What was wrong.**

- The tablet's chip is a Snapdragon 8 Gen 1, its GPU Qualcomm's Adreno
  730. Of every body only what hangs rigid on the head's bone was drawn,
  the two eyes and the mouth (`docs/models.md`), and nothing that the
  bones bend.
- **No fault of the game's, nor one a phone of ours had shown**: Bevy's
  issue 24926 ("Skinned GLB corrupted on Android Vulkan / Adreno when
  using storage-buffer skinning path", opened 2026-07-09 on a Snapdragon
  8 Gen 1's Adreno 730). Qualcomm's Vulkan compiler, on the Adreno 506,
  540, 650 and 730 at least, reads the first column of a matrix right and
  the other three wrong when it comes out of a bare list of matrices in a
  storage buffer, `var<storage> joint_matrices: array<mat4x4<f32>>`,
  which is how Bevy 0.19's skinning shader reads every bone. On a 730
  "only a few stray pixels" of a body are drawn, as here.
- Bevy fixed it on 2026-12-08, two days ago (its pull request 26831,
  "Wrap skinning storage-buffer matrix arrays in a struct", for 0.20 and
  not in 0.19.1): the list wrapped in a struct, `struct Joints { data:
  array<mat4x4<f32>> }`, and read through it, `joint_matrices.data[i]`;
  its author saw the same 730 draw right with it, with the depth and
  motion prepasses too. The layout in memory is the same.
- What naga 29 writes for Vulkan differs, for the two, only in how a
  matrix is reached: out of the bare list in two steps (a pointer to the
  list, then into it), through the struct in one; the strides and the
  column-major layout the same (compiled here and read, 2026-12-10). Which
  of that the compiler gets wrong is Qualcomm's to say.

**What was done.**

- **`drivers::mend_skinning`**: the skinning shader is Bevy's own asset,
  and the frame it loads, the game makes the pull request's four changes
  to its text and puts it back where it was, which Bevy takes as a shader
  edited while a game runs: every pipeline that imports it is made again
  (the bodies', their shadows'), before anything with bones is drawn. Only
  on 0.19.1's text, every line it changes there as often as there
  (`drivers::mended`): anything else is left as it is, with a warning in
  the log. Bevy 0.20's own is left alone, and **a test fails as soon as
  Bevy is not 0.19.1**, to look at it again then (Bevy 0.20 has the fix,
  in `skinning.wesl`). A switch, `drivers::MEND_SKINNING`.
- **The same on every device**, the one rule (`RENDERING.md`): the PC,
  the phones, the iPhone and the iPad draw the struct as they drew the
  list. Metal's code for it, read off naga here, is the struct's own.
- **No shader of the game's own reads a matrix out of a list, nor has a
  storage buffer at all** (a test, which also says the game has those four
  shaders and no other). Nor does any of Bevy 0.19.1's but the skinning
  one: `mesh_types.wgsl`'s matrices are a fixed array in a struct already.

**Bevy draws differently on different GPUs**, and the PC and Hajun's
phone had taken only two of its three ways:

1. the GPU works out where every mesh is and what is in sight, and draws
   from lists it makes itself: the PC;
2. the GPU works out where every mesh is, and each is drawn as asked for:
   every phone and iPad (`NoIndirectDrawing` on the camera, since
   2026-09-21, `RENDERING.md`);
3. the processor works out where every mesh is: Bevy's own choice for the
   GPUs it knows to get the GPU's way wrong
   (`is_non_supported_android_device`): the Adreno 730 and older but the
   720 (the Galaxy S22, the Tab S8, the Snapdragons before them), Malis
   with a driver older than r48, and anything drawn by OpenGL.

The tablet took the third, which nothing here had been looked at in, and
the bodies are drawn the same in all three (not the fault there, but a
way of drawing no device here could show). So:

- **`RT_PREPROCESSING=cpu`** has the desktop draw the third way, and
  **`RT_PREPROCESSING=gpu`** the second, as the phones do (desktop only:
  a phone takes what Bevy gives it). What looks right in both is right in
  all three as far as the game's own code goes.
- **Every device says in its log once how it is drawn**
  (`drivers::say_how_it_is_drawn`), for `adb logcat` or an iPhone's
  `log.txt` to say at once: "drawn by Adreno (TM) 730 (Vulkan, driver
  ...): the processor works out where every mesh is; the bones in a
  storage buffer, read through a struct".

**What else was looked at for other devices** (Hajun's "samsung phones,
apple phones, samsung tablets, apple ipads"):

- Bevy's issues since 0.19.1 that a phone or tablet could meet. **26691**
  (open): an Adreno 830, the Galaxy S25 Ultra's, hanging now and then as
  it draws from the GPU's own lists, 17 launches in 87, and never with
  each mesh drawn as asked for (none in 30) nor in the processor's way
  (none in 87): the phones draw the second way already. **25682**: a
  panic as an app comes back to the front, on a Galaxy Z Flip4's Adreno
  730, from a change Bevy made after 0.19.1: 0.19.1 keeps its windows in
  a map and despawns nothing there (read in its source). **16890**:
  bindless materials on an Adreno 610 and older: 0.19.1 turns them off
  there itself.
- **The screen's shape.** The town's buttons, the game selector and the
  bag at a 16:10 tablet's shape (the Tab S8 Ultra's 2960 x 1848) and a
  4:3 iPad's, run hidden at 1280 x 800 and 1024 x 768: all of each on the
  screen and nothing over what it should not be. The widest window, the
  bag, 130 vmin across, is inside a 4:3 screen's 133.
- The iPad's settings: `TARGETED_DEVICE_FAMILY` 1,2, landscape either
  way, `UIRequiresFullScreen` (as before; `Info.plist`'s note on iPadOS
  26's windows stands). The biggest picture the game loads is 2,048 across
  (the clouds'), under every GPU's limit.

**Checked, and where.** On the PC (an RTX 5070 laptop GPU, Vulkan), run
hidden with throwaway code since taken out: the town by day in each of
the three ways; by night and with shadows on in the third; the log saying
the shader mended and how each was drawn; and **with the mended shader
squashed on purpose, the bodies came out squashed in the third way and
in the phones' alike, the eyes where the head's bone is**: what is drawn
is what was mended. A game of Bridge Wars the computer plays alone, in
the third way, from 15:05 (`RT_ARENA_WATCH`, `RT_ARENA_FROM=905`): the
players, a zombie, a bus, the shops. The screens above. 777 unit tests
of the game's, six new (`drivers::tests`, one of them reading Bevy's own
`skinning.wgsl` where cargo keeps it and mending it), and the iPhone's
type-check. **Not seen on the tablet, nor on any phone**: none was
attached. That the struct draws right on an Adreno 730 is the pull
request's author's report; Hajun's tablet with APK 87 is the test here.

**Mine**: mending the shader as it loads, rather than a copy of Bevy
patched in (`[patch]`, for four lines of one shader); the struct, Bevy's
own, rather than the uniform buffers' way (which the issue says the 730
draws right, but not with morph targets, and Bevy did not take); the log
line; the knob and its name; the phones left in the second way rather
than put in the third, which the 830's numbers would also allow, the
second being what Hajun's own phone has played in since September; and
nothing done for a Mali, an Xclipse or a PowerVR, none of which is here to
look at.

## Soft clouds again, each a baked picture on one card; the sky's colours as they were before the flat clouds (2026-12-04)

Hajun, of the flat clouds of the day before: "idk man. the clouds are so
unaethetic. i think one problem is that u are not connecting some circles
that should be "merged" in the clouds where it should be merged so it just
looks like pokadots in some places, and the shape is too weird. and also
clouds are not that clear edge hape but kind of like smudged(?) with fady
unsharpp edges. also some part of the cloud is way too thin, some shape is
way too irregular and fat and ugly. hmm. i think the problem is ur trying
to design the clouds urself with the tools u got, and i dont think ai is a
good designer for my taste. i think u should try to research online if
there is any some kind of code that someone made for cloud, and try to
find one that is similar to the style i like - like genshin impact style
of fluffy mushy regular sized natural shape clouds." Then, one after
another: "also clouds should not take up too much graphic or computing
power too"; "in fact i actually like the first version of the cloud you
made during the graphic update with the graphic settings the best out of
the ones you tried till now."; "and idk if you changed the sky but i liked
the sky color right before this most recent change so if u changed sth
about that change it back,"; and "after ur done build apk and push to
git".

`src/sky/clouds.rs` and `src/sky/clouds.wgsl` (both written again),
`src/sky/clouds.png` and `src/sky/clouds_bake.py` (new), `src/sky/dome.rs`,
`src/sky.rs`. The app's own, no deploy. **In APK 82** (`docs/building.md`).

**What was looked for, and what was found.**

- **That game's clouds have no code to be had.** They are painted
  pictures, each on a flat card that faces the camera, and a shader lights
  them. There is no program that makes their shapes.
- **The nearest thing a person has made and given away** is a replica of
  them, `votizlov/2d_clouds` on GitHub ("Replica of Genshin Impact clouds
  in URP with Shader Graph", MIT, 2023, Sobolev Vladislav), a Unity
  project. Its way, read out of its shader graph and the names of its
  pictures (a cloud, its edge, its "normals", two "toon" ramps): **a
  picture of a cloud with a soft edge on a card; a second picture that
  says which way the cloud's surface faces at every dot; and the light
  choosing between a few soft tones by that**, the edge toward the light
  shining.
- **Its pictures are not ours to take.** The licence is the code's, and
  nothing in the repository says who made the pictures or out of what.
  Cloud pictures sold or given away in packs are their makers' to license
  too, and this repository is public. **None of anyone's art is in the
  game or in git**: what was downloaded to look at stayed in a scratch
  folder.
- So **the way is theirs and the pictures are ours**, made by a program of
  ours out of the shapes he liked best, the first sky's (2026-12-02,
  APK 76).

**How a cloud's picture is made** (`src/sky/clouds_bake.py`: Python with
numpy, scipy and Pillow, run by hand, about ten minutes; no build runs it,
and the game needs only what it writes, `src/sky/clouds.png`).

- **The first sky's heap**: a row of round puffs along a flat foot, bigger
  toward the peak, more heaped on those, and three to five smaller ones
  budding out of every one.
- **All of them run into one another** (a smooth union: no circle stands
  apart, which is his "pokadots"), pushed about by a slow noise, lumped by
  a billowing one, frayed along the edge by a fine one, and the foot cut
  flat and feathered.
- **Held as a small volume of mist and looked through once**, a heap from
  the side and a puff from underneath. What comes of that, for every dot
  of the picture: how solid the cloud is there, which falls away softly
  round its edge (his "smudged ... fady unsharpp edges"); which way its
  surface faces, across and up; and how much light reaches it from above
  through the cloud. Those are the picture's four numbers: red and green
  the facing (128 of 255 is square to the eye), blue the light from above,
  alpha the solidity.
- **Twelve heaps and eight puffs**, in one picture of 2048 by 1024 dots:
  sixteen slots of 512 by 256, a heap in each of twelve and two puffs in
  each of four, every cloud with clear room round it in its slot. The
  heaps are twelve of twenty-eight that were thrown, chosen by eye: none
  thin, none a tower, none a ball (the seeds are in the file, and tests
  keep each heap widest low down, wide at its foot and between a fifth and
  a half as high as it is wide: "regular sized natural shape").
- 1.9 MB as a PNG, compiled into the library (a `static`); on the GPU,
  with its three smaller sizes, 11 MB.

**How it is drawn** (`clouds.rs`, `clouds.wgsl`, `dome::Clouds`).

- **A cloud is one card, flat to the eye** (the camera is always in the
  middle of the sky, and a cloud only goes round it): eight corners cut
  close round its cloud, worked out from the picture itself as the game
  starts (`Cards::trim`: half of a slot is empty sky, and every dot of a
  card costs what a dot of cloud does). **35 clouds are 280 corners and
  210 faces**, where the flat clouds were 4,968 corners and the balls
  before them 39,100.
- **The shader reads the picture once for each dot it draws, and that is
  all a cloud costs** (a test: one `textureSample`, no loop, nothing read
  of the sky's noise). From the facing and the way to the light, and the
  light from above, a dot is one of **three soft tones** between the
  cloud's colour in shade and its colour lit (`TONES`: a soft step from
  one to the next, not a smooth run, which is how such a cloud is
  painted). The far ones take the low sky's colour, and all of them thin
  away into the haze at the horizon.
- **A cloud is lit from in front as well as from the light's side**
  (`FRONT`, `FRONT_MORE`). Lit only as it truly is, a cloud between the
  eye and the sun was a grey shape with a bright edge, and half the sky's
  clouds were grey at noon; a painted cloud is white on top and shaded
  under wherever in the sky it hangs, and only leans its light to the
  sun's side.
- **The lumps are shaded at a little over half their strength** (`RELIEF`
  0.55): at all of it every hollow between two lumps was a dark dimple,
  and a cloud a cauliflower.
- **The edge toward the sun or the moon glows**, softly, within a hand or
  two's breadth of the light, mostly where the cloud turns away and only
  a little along its thin edge (all along the edge it was a bright line
  drawn round the cloud).
- **Nothing in it is raised to a power, made one long or rooted**, and the
  one thing it divides by is floored (`dome`'s test reads it for that:
  the black line up the phone's sky of 2026-12-02).
- **The picture is opened once, as the game starts**: decoded, the cards
  cut, and its three smaller sizes made here, each dot of a smaller one
  weighed by how solid the four it is made of are, so that the empty sky
  beside an edge does not darken the edge (Bevy makes no smaller sizes of
  a picture itself). No smaller than an eighth: from a sixteenth on, a
  dot at the edge of one slot would be half its neighbour's.
- **Where they hang is the first sky's layout, to the number**
  (`clouds::sky_of_clouds`): nine banks far off along the horizon with
  their feet in the haze, ten heaps over the lower sky, six smaller ones
  higher and nearer; and of what he asked for after it, what still
  stands: every ring drifting twice as fast, and ten puffs high overhead.
  A puff is a picture of a cloud seen from underneath, pale in its middle
  and white round its rim, turned any way round: a heap looked straight
  up at would lie on its side.
- **What it covers**: all of every card together, 7,371 square degrees of
  sky as the eye sees it, and 2,356 in the one look of the camera's with
  the most in it. The first sky's balls covered 7,715 and 2,722, and a
  test keeps the cards under that; the flat clouds covered 5,898 and
  1,961. So: fewer corners than either by far, a quarter more dots
  blended than the flat clouds (whose dots cost no reading of a picture),
  and less than the first sky, whose balls lay several deep over one
  another. **Not measured on a phone**, none being attached.

**The sky's colours are as they were before the flat clouds** (APK 79,
`38c82bf`). `src/sky.rs` is that commit's to the byte, with a note of why:
every look (the sunset orange round the sun's half of the sky and pink
away from it under a deep blue, the clouds peach; the dawn; the looks
either side), the low sun's light the deep orange it was, the fill and
the ambient light as they were. The wisps of high cloud are on again
(`dome::WISPS`: I had turned them off with the flat clouds). The clouds'
own colours at each time of day are that sky's too (`Look::cloud`,
`cloud_shade`, `cloud_rim`). Kept from the day between: a cloud's light
leaning to the sun's or the moon's side by how much light there is
(`dome::LEANS_AT`), so that nothing on a cloud jumps as one light gives
way to the other.

**The heart** was a shape of the balls and then of the lobes, off since
the 3rd at his word, and has gone with them: `38c82bf` has it.

**Tried on the way and changed.** In the baker: a heap cut off square by
the top of its slot (each is fitted into its slot now, with room); puffs
seen from under that were grey blots with a white fringe (softer, and
more light let through them); two clouds so near the edge of their slots
that the edge cut a straight line into them (more room; a test keeps
every slot's own border empty). In the game: the backlit grey clouds and
the cauliflower, above; the bright line round a cloud by the moon.

**Checked**, in the desktop build, hidden, offline, the pictures taken by
throwaway code since taken out: the walking camera's look toward the sun,
across it and away from it, and looks up at 32 and at 70 degrees, at 300,
560, 600, 645, 700, 900, 1140 and 1182 seconds of the day (noon, the
golden hour, the sun going down, the afterglow, nightfall, midnight, the
hour before dawn, sunrise); clouds enlarged, by day, at sunset, at dawn
and by the moon. Soft heaps on flat feet with no circle apart and no hard
edge, white by day, peach at sunset, mauve before dawn, slate blue at
night; puffs overhead; the sky's colours APK 79's. With the throwaway code
out, the game built again and run hidden for 45 seconds: its log has "the
sky is hung: 35 clouds, 884 stars", no warning and nothing from a shader.
The unit tests pass: 727 of the game's (the sky's 30 among them), 345 of
`shared/`'s and 171 of the server's, in the working tree, where another
session's work, not yet shipped, was besides (none of it in the sky's
files); and on a clean copy of exactly what is committed, which APK 82's
library was built from, 723 of the game's. The iPhone's type-check
passes, on the tree and on the copy.

**Not checked.** Any of it on a phone, none being attached: that the
picture is read there as on the PC (it is plain numbers, 8 bits each,
with its smaller sizes made by us; nothing of it is a compressed format);
that nothing is drawn black (the shader has no power, no `normalize` and
no root, and a test keeps it so); what it costs there. The clouds moving
(the pictures are stills, the clouds in another place in each). Bridge
Wars from overhead, where no cloud is seen and the colour under the
islands is `sky.rs`'s, as it was in APK 79. The iPhone.

**Calls that were mine**: taking the replica's way and making the
pictures by a program of our own, where no art that could be found was
ours to put in a public repository; building them out of the first
sky's heaps and hanging them in its layout, he having said he liked that
one best; three tones; the light from in front; how strongly the lumps
are shaded and the edge glows; the puffs overhead seen from under; which
twelve heaps; the heart gone with what it was made of; the wisps on
again, and a cloud's light still leaning by how much light there is; a
picture of 2048 by 1024 (the far banks are a little over one dot of it to
a dot of the phone's screen). A mock-up drawn outside the game was given
him on the way; he has not seen the game's own pictures.

## The clouds flat, as a picture's are; the sunset and the sunrise in its violet and pink; the heart off (2026-12-03)

Hajun: "hm actually i dont like the heart cloud, remove it. also i dont rly
like the sky/cloud design thattt much now, its ok, but not the best it
could be better. check skyclouddesign.jpg. i want the clouds to be this
kind of shape and overall vibe/design and that kind of color scheme during
sunset/sunrise for the sky colors."

`src/sky/clouds.rs` and `src/sky/clouds.wgsl` (both written again),
`src/sky/dome.rs`, `src/sky.rs`. The app's own, no deploy. **In APK 80**
(`docs/building.md`).

**The picture** (`skyclouddesign.jpg`, at the repository's root): an
evening sky drawn flat. A violet blue at its top, (0.39, 0.39, 0.71), going
down through lavender to a pale pink along its foot, (0.96, 0.74, 0.84).
Its clouds are round lobes with a clean edge in a few flat colours: the
body a purple, (0.55, 0.38, 0.74); a darker underside along the foot,
(0.38, 0.23, 0.60), scalloped, with pink shapes cut in it and a pink sliver
along its very edge, (1.0, 0.70, 0.75); a thin darker crescent wherever one
dome stands in front of another; a small lighter oval high on the big
domes; long thin tails drawn out level, coming to a point; and along the
bottom, banks of cloud that are one flat pink. **It is a stock picture, his
to look at: it is out of git by name** (`.gitignore`; the repository is
public and the picture is its maker's to license) **and nothing of it is
in the game**, which draws clouds of its own in that manner.

**The clouds.** Until now a cloud was a heap of soft balls, lit and shaded,
its outline fading into the sky. Now:

- **A cloud is a handful of flat round lobes, drawn one over another**
  (`clouds::Lobe`, `whole`): its tails, then its body from the foot up, so
  that each dome stands in front of the ones under it, then the small ones
  budding out of its shoulders. A lobe is eight corners in the mesh, flat
  to the eye (the camera is always in the middle of the sky, and a cloud
  only goes round it), which hold its round whole.
- **The shader cuts the round out and colours it** (`clouds.wgsl`), in flat
  colours with nothing fading between them: the body's; a thin crescent of
  a darker one along the foot of a lobe that has another behind it (which
  lobe lies behind which corner is worked out as the mesh is made,
  `clouds::hang`); a lighter oval high on the bigger lobes, on the light's
  side; and on a lobe of the cloud's foot the underside, which is the
  lower part of the lobe itself, what of it is outside a bigger round
  standing over it: a band of the colour between, the darkest under that,
  a thin wave of the rim's colour across it and a sliver of it along the
  very edge. A tail is the darkest colour with a sliver of the rim's along
  its foot, or all of the rim's. **Every edge is a dot wide**, by how
  quickly what it is measured in changes from one dot of the screen to the
  next (`fwidth`): no texture is read for a cloud any more, and its
  material is five colours.
- **The kinds are the six there were, made flat**, in the same three rings
  with no two neighbours of a kind: heaps, towers (tier on tier of lobes,
  each narrower), long low banks, tufts, streaks (a small tuft on a long
  tail) and scraps beside the big ones. Two in five have a tail, mostly out
  of one end, begun inside the cloud; a small one may stand on a level
  streak of the rim's colour drawn out past both its ends, as the picture's
  do. **Far off along the horizon they are all but one pale colour**
  (`Look::cloud_far`), the picture's pink banks at sunset and a haze white
  by day, thinning into the haze at their feet.
- **Overhead they are puffs** (`clouds::puff`): one lobe with four to six
  round it and a bud or two, no foot, no underside, no tail. Ten of them,
  where the ten patches were. A flat cloud with a foot, looked straight up
  at, lay round the top of the sky on its side, each a different way up
  (seen in the game, and so changed); a puff is the same cloud whichever
  way the eye is turned.
- **The heart is turned off** (`clouds::HEART`), its shape and its place
  kept behind the switch, and a test says it is off.
- **The wisps of high cloud are turned off** (`dome::WISPS`; mine): soft
  streaks of noise across a sky whose clouds are drawn flat were of another
  picture. `dome.wgsl` still has them, and reads nothing for them while
  there are none.
- **They drift as they did** (2, 4 and 6 times round the sky an hour, the
  puffs 5).
- **What they cost**: 48 clouds in 621 lobes, 4,968 corners and 3,726
  faces, where there were 56 clouds in 425 balls and 39,100 corners. All
  of their eight-cornered lobes together cover 5,898 square degrees of sky
  as the eye sees them, and 1,961 in the one look of the camera's with the
  most in it: the first sky of 2026-12-02 covered 7,715 and 2,722, the one
  before this 7,517 and 2,674, and the test keeps them under the first
  (`the_clouds_cover_no_more_of_the_sky_than_those_before_them`). (The
  underside hung under the body as lobes of its own, two rows of them, as
  it first was here, came to 11,500: so it became part of the foot's own
  lobes.) They are still drawn with the see-through things, for their
  edges, but a dot of a cloud is no longer blended with what is behind it
  except along an edge.

**The colours** (`sky::Look`; `SUNSET`, `DAWN` and the looks either side).

- **The sunset at its height is the picture's, to the number**: overhead
  (0.39, 0.39, 0.71), low (0.96, 0.74, 0.84), a peach on the sun's side,
  (1.0, 0.66, 0.62); the clouds (0.55, 0.38, 0.74), under (0.38, 0.23,
  0.60), their sliver (1.0, 0.70, 0.75), the far banks (1.0, 0.71, 0.76);
  the haze along the horizon a pink, (0.98, 0.74, 0.78) on the screen. It
  was orange round the sun's half of the sky and pink away from it under a
  deeper blue, the clouds orange. **The dawn is the same picture**, a
  little lighter and paler.
- **Either side of them**: the golden hour and the morning stay blue
  overhead and low down away from the sun, with rose in the place of gold
  on the sun's side and in the clouds, which are still white; the
  afterglow is the sunset deeper, a rose along the horizon, the clouds a
  dusky purple with their slivers still pink; dusk and the hour before
  dawn a dark violet. The day goes from each to the next with no jump, as
  before (a test).
- **By day the sky is as it was**, to the number (his plain sky's blue low
  down, a test): the clouds white, their underside a pale blue, (0.72,
  0.81, 0.95), the sliver along it and their tails a deeper one, and the
  far banks the haze's white.
- **By night** the sky is as it was and the clouds a slate blue on it,
  lighter while the moon is high, their sliver their darkest. No star
  shows through a cloud.
- **The light on the world as the sun is low** (mine: he asked for the
  sky's colours): the low sun a coral, (1.0, 0.50, 0.38), for a deep
  orange, (1.0, 0.42, 0.16); the fill a rose, (1.0, 0.72, 0.74), for a warm
  orange; the ambient light's colour a rose at either end of the day, and
  a little more of it (460 and 540 lux for 440 and 480). Under the pink
  sky the town lit orange was of another evening: its sand a dark orange
  brown, the streak under the sun orange. Now the sand is a mauve brown and
  the streak a coral. Looked at side by side, the old light and two new
  ones, at the sunset's beginning and at its height, before choosing. Noon's
  light is untouched, to the number (its test).
- **The lighter oval on a lobe leans toward the light's side by how much
  light there is** (`dome::LEANS_AT`, 400 lux for all of it), so that
  nothing on a cloud jumps as the sun's light gives way to the moon's.

**Tried on the way and changed** (in a preview drawn outside the game, and
then in the game): small lobes standing in front of every dome, which
made bunches of grapes (fewer, and mostly out of the shoulders); tails
hung under the middle of a cloud like a board (begun inside it, out of an
end); the notches between the lobes of a foot showing sky (a level streak
behind them, the keel); towers of one lobe on another, which were snowmen
(tiers of two or three abreast); tufts of a single lobe, which were
plain discs (two lobes at least, and budded); two heaps side by side
across the ring's own join (a test caught it).

**Checked**, in the desktop build, hidden, offline, the pictures taken by
throwaway code since taken out. The game's unit tests pass, 711 of them,
the 30 in the sky's files among them: run in the working tree, with the
sky's files as they are committed, which had another session's unfinished
work in it besides, none of it in the sky's files (as committed the game
has 706, the sky's files as many as they had). Pictures of the game as
the work went, at 300, 560, 600, 632, 645, 665, 680, 900, 1130, 1153 and
1182 seconds of the day, and of the code as it is at 300, 645, 900 and
1153: from the walking camera,
level toward the sun, away from it and across it, up at fifty degrees and
straight up, and from forty metres over the town looking out low; a
watched game of Bridge Wars from its overhead camera by day, at three
times of the sunset, at midnight and at dawn (under the islands the plain
blue it was by day, the sunset's purple then, near black at night;
everything on an island as plain as it was); edges enlarged six times
(a dot wide, no steps, no ring of another colour). With the throwaway
code out, the game run hidden once more, at sunset, for 45 seconds: its
log has "the sky is hung: clouds of 621 lobes, 884 stars", no warning and
nothing from a shader (the working tree's build, the other session's work
in it too). The iPhone's type-check passes, on a copy of what is
committed.

**Not checked**: the unit tests on a copy of exactly what is committed,
which is the working tree less the other session's files: begun, stopped
with the PC out of memory, and not run again (`docs/building.md`, APK 80);
that copy does compile, for Android and for the iPhone. Any of it on a
phone, none being attached. Of the phone
in particular: the dot-wide edges at its three quarter size; that nothing
is drawn black (the new shader raises nothing to a power, makes nothing
one long but by dividing by its length or a little, and takes no root;
`dome`'s test reads it for that, and a divisor that is not floored fails
it); and still, from APK 79, that the black dotted line is gone. The
clouds moving (the pictures are stills). The iPhone.

**Calls that were mine**: the wisps off; the world's light at sunset and
sunrise; the clouds' colours by day and by night (he asked for the
sunset's and the sunrise's; the flat shapes are at every time of day);
puffs overhead and no far cloud pink but at the two ends of the day; that
the golden hour and the morning stay blue, so that the day does not go
violet for longer than a sunset lasts (a minute and a half of twenty);
the haze's glow toward the low sun about half what it was (it was an
orange light over the far world); the picture kept out of git.

## A black dotted line up the sky on the phone; the clouds twice as fast, some overhead, one a heart (2026-12-02, afternoon)

Hajun, with APK 78 on his phone and a picture of it
(`Screenshot_20261202_124603.jpg`): "i just tried teh update, but it seems
to me there is like a black dotted vertical line on the map that goes from
the ground to the sky and it keeps changing its dot frequency so sometime
i cannot see it sometime i can see it very well. on the image u can see it
on the top right corner side, but its not screenlocked but map locked so
if i rotate the camera the position of that vertical line changes on my
screen". And while that was being looked at: "also i want the cloud to
move a bit more. and also it seems there is not much cloud directly above
the sky, so add some cloud above too. also just as a small thing, make
just one of the small cloud to be a cute heart shape cloud."

`src/sky/dome.wgsl`, `src/sky/clouds.wgsl`, `src/sky/clouds.rs`,
`src/sky/dome.rs` (a test). The app's own, no deploy. **In APK 79**
(`docs/building.md`).

**His picture is the first there is of the sky on a phone** (his Samsung,
3120 by 1440, by day, with Shadows on in the settings): the blue down to
the thin line of haze, the clouds with their soft edges, the far sea
going into the sky, the sun's shadows on the ground, all drawn as on the
PC. And the line.

**The line.** One dot wide, black, broken into dots, straight up the sky
from the horizon, at one place round the sky whichever way the camera
turns. `dome.wgsl` works out how far round from the sun's side each dot of
the sky is, `around`, 1 toward the sun and 0 right opposite it, and
raises it to a power for the sun's colours low in the sky. Right opposite
the sun it is nothing but for rounding, and on the phone the rounding put
it a hair under nothing in some dots; and what a power of a number under
nothing comes to is the GPU's own to say (WGSL and GLSL both leave it
so). The PC's makes something harmless of it; the phone's makes no number
at all, which goes through every sum after it and comes out black. Hence
one dot wide (only where the rounding falls so), dotted, changing as the
camera moves, fixed to the world (right opposite the sun, from the horizon
to the top of the sky), and there by night too (the moon's side then).

- **Shown on the PC** by taking 0.00002 off `around` in the shader: a
  black line up the sky from the horizon, right opposite the sun, where
  there was none.
- **Put right**: `around` is kept between a hundred-thousandth and 1, and
  so is everything else in the sky's shaders that is raised to a power
  (how far down from straight up, twice, and the haze's glow, which is
  Bevy's own sum); and in `clouds.wgsl` the two ways that were made one
  long with `normalize` between a mesh's corners are divided by their
  length or a little, `normalize` of what has no length being the same
  kind of thing. A test reads the three shaders for it
  (`nothing_in_the_sky_s_shaders_is_raised_to_a_power_from_under_nothing`).
- **Not seen put right on the phone**: none was attached. It is put right
  by its cause, which was shown on the PC, and not by looking at his
  screen again.

**The clouds, his three asks.**

- **Twice as fast**: the three rings go round the sky 2, 4 and 6 times an
  hour (`clouds::FAR_DRIFT` and the two after it; 1, 2 and 3 until now):
  the far ones cross the screen in eight minutes and the near in under
  three. The wisps slide two sheets an hour for one.
- **Clouds overhead** (`clouds::patch`): ten patches between half way up
  the sky and seven degrees from straight up, where there were none (the
  first clouds, tried up there, were blots: a heap on a flat foot seen
  from under is its foot). A patch is made to be seen from under: low wide
  balls scattered flat, the bigger toward its middle, no foot; lit as its
  top is, the light coming through it, each ball's thick middle a little
  grey and its thin edge light. They go round at five times an hour, and
  none is right overhead, where it would only turn on the spot.
- **One heart** (`clouds::heart`): eight balls, two lobes with the notch
  between them and balls each smaller than the last down to a point,
  thirteen across, seven degrees of the sky; square to the eye, twenty-two
  degrees up in the widest clear stretch of the lower sky's ring, wherever
  that is (found, not written down), its outline firmer than a cloud's
  (a third of the soft edge) so that it stays a heart. It goes pink with
  the rest at sunset.
- **What they cost**: 56 clouds in 425 balls, 39,100 corners (it was
  32,200), covering 7,517 square degrees of sky between them, and 2,674
  in the one look of the camera's with the most in it, which the patches
  are no part of (they hang clear of the towers' side of the sky, and a
  look up has only them in it). The first sky of that morning, by the
  same measure: 7,715 and 2,722 (the 7,975 and 2,747 of the entries below
  were by a rougher sum, a cloud at a time and a look as wide as it was
  high; the test now takes the camera's own 98 degrees by 66 at every
  height, since a look can be up).

**Checked**, in the desktop build, hidden, offline: the game's unit
tests, 704, pass (three new: the heart is a heart, there are clouds
overhead made to be seen from under, and the shaders' powers). Pictures
with the clouds as the game now makes them: the heart close up and from
the ground, at noon, at sunset and at midnight; looks up at 45, 58, 62 and
72 degrees and straight up, at the same three times; the walking camera.
**Not checked**: any of it on a phone; the clouds moving (the pictures
are stills: the pace is a number, twice what it was).

**Calls that were mine**: twice as fast, for "a bit more"; ten patches
and how big; the patches lit as if from above, so that they are white and
not grey from under; the heart's size, where it hangs, and that it is the
cloud's white and not pink.

## The sky blue down to a thin line of haze at the horizon (2026-12-02, later still)

Hajun: "ok so i think the horizon, right now, the sky fades from blue to
whiteish as it approaches the horizon, but i think the blue part could
extend a bit more before it turns to the whiteish horizon? like idk right
now the white part near the horizon is too thick and too early so when im
just walkinga around with my camera only slightly showing the sky, i only
see a white sky so it seems foggy(?) even tho when i look more up then im
like oh the sky is blue, ok. but i dont normally look up too much when im
walking, so i need the blue to extend a bit more before turning white so i
can see the blue part of the sky even when i see only a little bit of the
sky while walking. if that makes sense? if not u can ask again. go and
build apk and push when done".

`src/sky.rs` (three of the looks), `src/sky/dome.rs` (`HAZE_REACH`),
`src/sky/dome.wgsl` (where the wisps begin). The app's own, no deploy.
**In APK 78** (`docs/building.md`). **Not seen on a phone**: the pictures
are the desktop build's.

**What he was looking at.** With the camera as the game has it when you
walk about, the sky is the top fifth of the screen: about thirteen degrees
of it over the horizon and no more. Of those thirteen, as the sky stood:

- the haze along the horizon reached six degrees up (`HAZE_REACH` 0.105),
  half of it still there at three: the lower half of all the sky on the
  screen;
- over that the low sky's own colour was a pale blue, (0.66, 0.86, 0.98),
  paler than the plain sky he chose on 2026-10-13, and paler again on the
  sun's side, (0.80, 0.91, 0.98);
- and the wisps of high cloud, white by day, came in from two degrees up.

So what was on the screen was white, and the blue began about where the
screen ended.

**What it is now.**

- **The haze is a thin line**: three degrees (`HAZE_REACH` 0.05), half
  gone at a degree and a half. It is still the world's fog exactly at the
  horizon itself, so the far sea and the sky still meet without a seam;
  the fog over the world is as it was (`sky::haze`, `HAZE_DENSITY`), and
  the far sea still pales toward it.
- **The low sky by day is the blue he chose**, (0.55, 0.82, 0.97), the
  plain sky's of 2026-10-13 and the colour under the horizon, deepening
  from there to the top of the sky as it did; on the sun's side (0.68,
  0.87, 0.98). A test keeps the low sky that colour
  (`noon_is_the_town_as_hajun_chose_its_light`).
- **At either end of the day the low sky away from the sun is blue too**:
  the morning's (0.62, 0.82, 0.96) where it was (0.76, 0.86, 0.96), and as
  the sunset begins (0.66, 0.76, 0.90) where it was a pale grey, (0.80,
  0.82, 0.88). The sun's side keeps its warmth at both.
- **The wisps begin higher**: none under four degrees, all there at
  twenty-one (they came in from two to seventeen), and by day there is a
  little less of them (0.47 for 0.55). Low in the sky they were a white
  veil over the blue.
- Nothing else: the top of the sky and how quickly the low sky gives way
  to it, the haze's own colours, the sunset, the dusk, the night and the
  dawn are as they were, but that their haze is the thinner line too.

**Tried**: the haze falling away by the square of the way up, a brighter
and thinner line: no better than the smooth fall at three degrees, and
left. A low sky bluer than his own colour, (0.50, 0.78, 0.97): his own
kept, the deeper blue all over having been "too blue" once.

**Checked**, in the desktop build, hidden, offline: first by trying the
numbers in the shader alone (an earlier build that read it from a file),
beside the sky as it stood; then with the numbers in the game, pictures
at noon, late in the day, as the sunset begins, at its height, in the
afterglow, at midnight, at dawn and in the morning, each from the camera
as the game has it and from three more views. At noon, from the camera as
the game has it, the sky is blue down to a thin pale line. The game's unit
tests, 701, pass (one new, `the_haze_is_a_thin_line_along_the_horizon_and_the_wisps_begin_over_it`).
**Not checked**: a phone; his own eye on it.

**Calls that were mine**: how thin the line is (three degrees, where a
harder, thinner one was also tried); his own plain-sky blue as the low
sky; and touching the morning's and the golden hour's low skies and the
wisps, none of which he named, because each made the same white low in
the sky.

## Clouds of six kinds with a soft edge; water drawn before every other see-through thing (2026-12-02, later)

Hajun, of the sky of that morning (the next entry): "i think every cloud
look similar. they should look different. also i think u should make the
cloud's outer edges more soft". And while that was being done: "also i
noticed one small glitch which is the ocean water through the window, it
renders on top of the proximity button of my furniture for some reason.
fix and build apk and push".

`src/sky/clouds.rs` (new: the clouds' shapes, which were in `dome.rs`),
`src/sky/clouds.wgsl`, `src/sky/first.rs` (new), `src/sky.rs`,
`src/sky/dome.rs`, `src/island.rs`. The app's own: nothing in `shared/` or
`server/`, no deploy. **In APK 77** (`docs/building.md`). **None of it
seen on a phone**: every picture and number here is the desktop build's.

**What the clouds were.** Twenty-five heaps, all made one way (a row of
balls, bigger toward the middle, more heaped on them, a top on the
biggest) at three sizes, nine along the horizon, ten over the lower sky,
six higher, spaced evenly round each; every ball with the same hard edge,
the outer fifteenth of it soft. In any one look there were five to eight
of them, each the last one again.

**What they are** (`clouds::sky_of_clouds`): 31 clouds of six kinds and 14
scraps, 350 balls in one mesh of 32,200 corners, still one draw.

- **A heap**: a row of balls bigger toward where it is highest, which is
  seldom its middle, more heaped on those; smooth, or budded all over, as
  it is thrown. Eight.
- **A tower**: rows of balls one on another, each row narrower and a
  little to one side, about as high as it is wide; the biggest stands 24
  degrees up the sky from a foot in the haze. Four.
- **A bank**: a long low row that rises and falls along it, its ends
  tapering away. Six.
- **A tuft**: a ball with a smaller at its side, or three. Eleven, some
  in twos.
- **A streak**: a long thin band, low in the sky, with no foot. Two.
- **Scraps**: shreds of a few small soft balls beside the heaps and the
  towers. Fourteen.

They hang in three rings as before (the horizon's, the lower sky's, and
higher and nearer, drifting once, twice and three times round in an
hour), but each ring's clouds are asked for one after another by name, so
that no two neighbours are of a kind (the tufts apart), with more clear
sky before some than others: one stretch of the sky is crowded and the
next nearly clear. The widest is seven times as wide as the narrowest, the
highest ten times as high as the lowest; each is as often made the other
way round, and turned a little from lying square to the eye. A test
keeps all of that (`no_two_clouds_side_by_side_are_of_a_kind_and_they_are_of_every_size`).

**A cloud is only ever seen from one side**, and the rest follows from
that. The camera is always in the middle of the sky and a cloud only goes
round it, so what the eye sees of each cloud never changes, and whatever
depends on where the eye is can be worked out once, as the game starts,
and told to each corner of the mesh (`clouds::hang`). Three things are:

- **The edge of the whole cloud.** Each ball's outline as the eye sees it
  is worked out (`Outline`), and each corner is told whether there is
  another ball of its cloud behind it there, or only sky. Where only sky,
  the ball's edge is soft a long way in (`clouds.wgsl`, `OUTER_SOFT` 0.75:
  the outer third of it) and more ragged; among the others it is as firm
  as it was (`FIRM` 0.36, the outer fifteenth). So a cloud keeps its
  billows and its outline fades away into the sky, which is what he asked
  for. (The number rides where "how near the outside of the cloud" rode,
  the fourth of the mesh's tangents: that was a guess from how far the
  corner was from the cloud's middle, good for one shape of cloud.)
- **The shade under a billow** (`CREASE`): a ball is darker just outside
  the edge of a nearer ball of its cloud, deep under it and faint over
  and beside it.
- **A billow's own top and underside** (`BILLOW_LIFT`): each ball is a
  little lighter toward its top as the eye sees it, and darker under.

The last two are added to how brightly the corner is lit, the number that
was one brightness for the whole cloud, and cost the shader one sum. The
cloud as a whole is still lit as one long rounded shape for the most part.
The silver lining, the edge shining toward the light, is kept to clouds
near the sun or the moon (the sixteenth power of how nearly the eye looks
at the light, where it was the seventh): with an edge this soft, every
cloud on the sun's side of the sky had a bright shell.

**What they cost.** What is drawn see-through is what the clouds cost,
and how much of the sky their balls cover between them, as the eye sees
them, measures it: 5,887 square degrees, where the morning's covered
7,975; in the widest look, the camera's 98 degrees across, 2,421, where
it was 2,747 (`the_clouds_cover_no_more_of_the_sky_than_those_before_them`
keeps both under what they were). 350 balls for 312, so 3,500 more
corners. The shader reads the noise once, as it did, and has two sums
more. On the laptop (RTX 5070, the dev build, hidden, held to 60 frames a
second that day) the GPU read 13.3% and 13.1% with these in a look full
of them, 10.2% and 12.3% with the morning's, and 11.9% with no clouds at
all: nothing to tell apart at that load, and I would not claim it either
way from those readings. By the count of what is drawn they are no
dearer. **Not measured on a phone.**

**Tried and turned down**, each looked at:

- An edge soft over half the ball (0.9): every cloud a smudge, and blue,
  the sky showing through most of it.
- The noise wearing at the whole ball and not only toward its edge: holes
  in the middle of big balls, and whatever was behind seen through them.
- Each ball lit by the way out of its neighbours as well (a field of
  them, for rounder billows): a ball that stood partly inside another was
  lit from inside that one, and dark; and each ball lit more as a ball
  (a `LIT_AS_ONE` of 0.62) was glass, a bright rim and a dull face.
- The shade of a nearer ball all the way round it: the further balls dark
  all over, holes in the cloud.
- Buds in front of the ball they bud from: spots on its face. They are
  behind it, showing over its edge, and soft all round with no dark
  underside (`Puff::melting`), as a billow lying on a tower's face is.
- A tower as one column of balls, each on the last: a snowman.
- A streak as long flat see-through wisps end to end: a string of beads,
  each seen through the next; as one long ball: a flying saucer; and high
  in the sky, seen from under: a dark stick. They are low, of solid low
  balls with a soft edge, and there are two.
- One dark patch on the biggest tower's top that took an hour: it was a
  tuft of the next ring passing in front of it, its flat foot in shade.
  Nothing was wrong.

**Water is drawn before every other see-through thing**
(`sky::DrawnFirst`, `src/sky/first.rs`). Bevy draws what is see-through
furthest first and takes how far off a thing is from one point of it, the
middle of its mesh. The sea is one sheet four kilometres across whose
middle is the middle of the world: from a house at the town's edge,
looking out, that is behind the camera, so the sea was taken for the
nearest thing there is and drawn last, over the bubble that stood in
front of it (a bubble, being see-through, is not written into the depth
the frame keeps, so nothing stopped it). It was so before the morning's
work, for anything see-through seen against the sea from there: a bubble,
someone's words over their head, a sign's. Now what carries `DrawnFirst`,
the sea and every part of a map whose material is `water` (the pond, the
fountain's bowls), is taken to be further off than anything in the world
(but nearer than the clouds and the stars): a system in the render world,
just before the see-through things are put in order, says so of each of
them every frame (Bevy keeps what it is to draw from frame to frame and
makes it again as a thing changes). **Only the order changes**: the same
material, the same shader, the same depth, so the shore is where it was.

- *Turned down*: the water's own `depth_bias`, which would have been one
  line. A `StandardMaterial`'s is the order and also a push back in the
  frame's depth, by so many of the smallest steps the depth can hold, and
  how far that is across a sheet with triangles 80 m long is the GPU's to
  say: the shore could have moved on a phone and not on this PC. A
  material of its own for the sea, with the push taken out again
  (`ExtendedMaterial`): a pipeline the phone has never built. And the sea
  moved along ahead of the camera, so that its middle is always far off:
  the sea only, not a pond.
- What is under the water and see-through would now be drawn over it.
  There is nothing: Knock Off's ice shrinks to nothing as it sinks, and
  everything else see-through stands over water.

**Checked**, in the desktop build, hidden (`RT_BACKGROUND=1`), offline:

- The game's unit tests, 700, pass: nine of them new, the clouds' own
  (their kinds and sizes, the edge, the billows, what they cover, every
  ball facing out, nothing under the horizon), three that were of the old
  shapes gone with them.
- Pictures of the sky from ten views (the camera as the game has it, four
  from behind you, six round the horizon) at noon, the sunset, midnight
  and dawn, and close-ups of each kind of cloud, each looked at; the
  morning's clouds from the same six views beside them.
- **The bubble**: two bubbles put in the air at the town's edge with the
  camera looking out over the sea past them. Without the fix the sea is
  drawn over both; with it they are drawn whole. The pond and the
  fountain, looked down on from the same build with the fix and without:
  the same picture.
- **Not checked**: anything on a phone. His own bubble through his own
  window (the cause is the same from any place that looks out from the
  town). A frame's cost there. The settings' Clouds switch, not pressed
  again: the clouds are the entity they were, and `dome::cover` is as it
  was.

**Calls that were mine**: which kinds, and how many of each; towers as big
as they are; the sky a quarter less covered than it was, with clear
stretches; how soft the edge is (the outer third; softer was a smudge);
the streaks kept, at two; the lining narrowed; the pond's water in the
fix as well as the sea he named.

## A sky drawn by shaders, haze over the far world, a lighter night, shadows to choose (2026-12-02)

Hajun: "i want graphic update. make the sky more beautiful. make the
lighting more natural, make the sky/clouds better, and right now night
feels too dark and undesirable. try to update graphics as much as possible
while trying to keep the total computing(?) similar so that performance
atleast stays similar on my samsung phone/iphone as the game now. i expect
a very good sky graphic update, almost like a update from a normal
minecraft sky to a shaders pack sky or a sky that looks like playtogther
sky or genshin impact sky while still keeping performance good. then build
apk and push to git when the other claude session finished as well. if
there is something that you think would make graphic rly well but it
slightly impacts performance, then you can still add it but put it as a
on/off option on the graphics setting. keep it at 120fps tho."

`src/sky.rs`, `src/sky/dome.rs`, `dome.wgsl`, `clouds.wgsl`, `stars.wgsl`,
`src/sky/noise.rs`, `src/settings/graphics.rs`, `src/settings.rs`. The
app's own: nothing in `shared/` or `server/`, no deploy. **In APK 76**
(`docs/building.md`). **None of it seen on a phone**: every picture and
number here is the desktop build's. `RENDERING.md` has what to look for on
the device and how to turn each piece off ("The sky's shaders, the haze,
and shadows to choose").

**What the sky was.** One plain colour behind the world (`ClearColor`,
(0.55, 0.82, 0.97) by day), a ball for the sun with two see-through ones
round it for a glow, a ball for the moon with one, 160 small balls for the
stars, and 144 flattened balls for the clouds, in one colour, seen from
both sides, all hung from a `SkyDome` that followed the camera.

**What it is.** Three meshes, a shader each, three draws:

- **The sky itself** (`dome::Dome`, `dome.wgsl`): a box round the camera on
  the far plane, each dot of it coloured by the way it lies from the eye.
  A blue that deepens upward over a paler low sky; on the sun's side, as
  it sets and rises, the sun's colours, reaching round and up the sky as
  far as the time of day says; wisps of high cloud sliding across (one
  reading of a noise picture, `noise.rs`, made as the game starts); by
  night the Milky Way, among the stars and turning with them; the moon, a
  disc with its seas and a glow; the sun, a disc and a glow, white hot
  overhead and a deep gold on the horizon; and along the horizon the haze
  (below). Under the horizon the haze deepens into the void, which at noon
  is the colour the plain sky was, so that Bridge Wars' islands stand over
  what they stood over; a dot of the void, most of that screen, is a few
  sums and reads nothing. The whole is dithered, a grain under what the
  eye sees, so that so smooth a sky has no steps in it.
- **The clouds** (`dome::Clouds`, `clouds.wgsl`): 25 heaps, 312 balls in
  one mesh of 28,704 corners. Nine banks far off along the horizon, their
  feet in the haze; ten heaps over the lower sky; six smaller, higher and
  nearer; each layer drifting the same way round the sky, the nearer the
  quicker, by the frame's time alone. A ball is solid where it faces the
  eye and thins to nothing round its edge, raggedly. A heap is lit as one
  shape for the most part, bright toward the sun or the moon and toward
  its top, in shade under and away; where the eye looks through the thin
  outside of it toward the light, that edge shines. It stands on a flat
  foot (what of a ball would hang under it is pressed flat), which from
  underneath is its dark underside. The balls are in the mesh furthest
  first: the camera is always in the middle of them, so that is the order
  to draw them in from anywhere, and nothing sorts them.
- **The stars** (`dome::Stars`, `stars.wgsl`): 884 small squares in one
  mesh, each flat to the eye, a soft point of light added to the sky;
  more of them along the Milky Way, fourteen great ones with a glint.
  They twinkle each to its own beat, thin out toward the horizon, are put
  out round the moon, and are not drawn by day.

**Nothing of it is moved, placed or sorted from frame to frame.** The
three stand at the middle of the world for all Bevy knows; their shaders
put them round the camera by the camera's own place, and move the clouds
and the wisps by the frame's time (each a whole number of turns or sheets
an hour, the frame's time going back to nothing every hour). What colours
them is written only as the time of day moves on, a quarter of a second at
a time, each material only if what it is handed differs (`dome::paint`).
Until now 24 clusters of cloud were moved every frame, and all of the sky
with the camera.

**What it looks like at each time of day is a `sky::Look`**: seventeen
colours and numbers (the top of the sky, the low sky, the sun's side and
its reach, under the horizon, the haze and its glow, the sun, the clouds'
lit side, shade, lining and how solid, the wisps). Ten of them (`DAY`,
`GOLDEN`, `SUNSET`, `AFTERGLOW`, `DUSK`, `NIGHT`, `MOONLIT`, `PREDAWN`,
`DAWN`, `MORNING`), and the day eases from one to the next
(`sky::look_at`). They are the screen's own colours, drawn as they are,
as the plain sky was: **the sky is not tonemapped**. (Through
TonyMcMapface a sunset cannot be had: the orange (1.0, 0.55, 0.22) comes
out (0.95, 0.53, 0.27) at best.) Noon's under-the-horizon is the plain
sky's colour of 2026-10-13, and a test keeps it; overhead it is deeper
than that, (0.31, 0.60, 0.95), which is seldom on the screen (the deeper
blue he found "too blue" that day was all over the sky); low down, where
the camera looks, it is (0.66, 0.86, 0.98).

**The haze** (`sky::haze`): the camera has Bevy's fog, of the kind that
goes by the square of the way (`HAZE_DENSITY` 0.00045): across the pond a
two-hundredth of what is seen, across the whole town a thirtieth, a
kilometre out to sea a fifth, at the sea's far edge more than half. The
far sea goes into the sky with no hard edge, and the far side of the town
takes a first touch of the sky's colour. **The sky's horizon is that same
fog**: `dome.wgsl` works out what the fog is at the end of sight as Bevy
does, the sun's glow in it and all, and puts it through the camera's
tonemapping, the one thing of the sky that is, so the two are one colour
where they meet. Fog is light, laid in before the tonemapping: the pale
haze (0.83, 0.92, 0.98) on the screen is (1.7, 3.9, 7.0) as light, and
each look's haze is written as light with what it comes out as beside it,
worked out with the tonemapper's own table. The sun's glow in the haze is
on only while the sun is low (`Look::haze_glow`): with any, Bevy's fog
runs a power for each light at every dot of the world.

**The light.**

- **Noon is as Hajun chose it on 2026-10-13**, to the number: the sun
  7,800 lux, the fill 2,000, the ambient 445, their colours; a test keeps
  it (`noon_is_the_town_as_hajun_chose_its_light`).
- **The night is three and a half times as light**: the moon 1,300 lux
  (320), the fill 400 (130), the ambient 190 (55), in the blue they were:
  a fifth of the noon sky's light on the ground, which the screen shows as
  about half as bright, where it was a seventeenth. The lamps' pools still
  stand out, warm on blue. The sky is a deep blue with a lighter horizon,
  where it was all but black.
- **The dusk and the dawn are no darker than the night**: the ambient
  light with the sun gone and the moon not up is 360 (`TWILIGHT_AMBIENT`),
  coming down to the night's over a minute as the moon rises; as the
  sunset begins and as the sun touches the horizon it is 440 and 480
  (320 and 170), under a sky that is at its brightest then. A test keeps
  the ground from the sunset's middle to the sunrise's no darker than
  three quarters of midnight's.
- **The low sun's light is a pale gold, and orange only on the horizon**
  (`WARM_UNDER`): it was all orange under seven degrees and not white
  until twenty-nine, so that the first and last minute of every day, the
  sun sixteen degrees up in a blue sky, lit the town a deep orange.

**Shadows, and clouds, to choose** (`settings::Graphics`, the settings'
Graphics tab, `docs/town-hud.md`; kept on the device in `graphics.json`):

- **Shadows**, off as the game comes, as they have been since 2026-10-03:
  the sun's and the moon's (`sky::cast_shadows`), two shadow maps, one
  for the 28 m round the camera (all of what Bridge Wars' camera sees,
  and the people and houses about you in the town) and one out to 150 m.
  On the phone two maps were the costliest thing the game drew
  (`RENDERING.md`): this is the one that "impacts performance", and not
  slightly. Seen on the desktop in the town by day, at sunset and by
  moonlight, and in a watched game of Bridge Wars from overhead: shadows
  under people, lamps, the shops' stands and the anchors, none from the
  sea, the sky or the punch's range.
- **Clouds**, on as the game comes: off, the sky is its colours, the sun,
  the moon, the wisps and the stars. They are the costliest part of the
  new sky (below), and the switch is there for a phone that runs warm.

**What it costs.** On the laptop (RTX 5070, the dev build, hidden, at 120
frames a second to the frame, 1600 by 900), the GPU's share of its time
and its power, 26 seconds each, at noon:

| what is drawn of the sky | camera level, the sky most of the screen | the game's own view from behind you |
|---|---|---|
| nothing (no sky, no haze) | 15.0%, 22.1 W | 6.2%, 20.1 W |
| the old sky's sun and 144 balls of cloud | 15.6 to 15.9%, 22.4 to 22.9 W | 6.3%, 20.1 W |
| the new sky, clouds and haze | 17.8 to 18.4%, 23.9 to 24.5 W | 7.0%, 20.4 W |

Without its clouds the new sky is about 1.2 points less, without the sky
itself about 0.8, and the haze makes no difference that shows. At
midnight, the same level view toward the moon: nothing 14.8% and 22.6 W,
the new sky 17.1% and 24.4 W, the new sky without its clouds 15.9% and
23.4 W (the old sky's stars and moon were not put back to be measured).
So **it is not free**: with the sky filling the screen it is some 2 to
2.5 points and 1.5 W over the old sky, and in the game's own view under a
point, on a GPU that is idle four fifths of the time either way; about
half of it is the clouds, which is why they have a switch. What it adds
on a phone, whose GPU works a tile at a time, is not known. What it takes
away there: the old clouds were drawn from both sides through Bevy's whole
material shader and its tonemapping, twelve layers deep in the middle of a
cluster; the sun's two glows; and every frame's moving of them.

**Checked** (the desktop build, hidden, offline, a throwaway driver in
`sky.rs` taken out again: the time of day pinned at each of ten, the
camera put level, up, high over the town and left as the game has it, the
game saving its own pictures): the sky, the clouds, the haze and the light
at 300, 600, 645, 665, 679, 705, 900, 1,130, 1,153 and 1,182 seconds of
the day; a watched game of Bridge Wars from overhead by day, at sunset and
at night, with shadows and without; the real opening, black until the
town fades in with no flash of sky; the Graphics tab by scripted taps,
each switch pressed, the shadows and the clouds coming and going at the
press, and what was chosen in `graphics.json` after. Unit tests: the
looks (each a colour the screen can show, lighter low than overhead),
that nothing jumps from one quarter second to the next (the glow changes
sides only while there is none of it), the night's and the dusk's light,
the haze's shares, noon's light as it was, the clouds one mesh furthest
first with every ball facing out, the stars, the noise repeating without
a seam.

**Not checked: anything on a phone.** Not that the three shaders compile
on the Adreno or on an iPhone's GPU (they are plain WGSL; the sky itself
is drawn with the solid things, which the Adreno has always drawn, and if
it is not drawn the sky is `ClearColor`, kept at the low sky's colour for
that), not the frame rate, not the heat.

**Tried and turned down on the way:**

- A haze of a tenth across the town, in numbers before it was drawn: the
  haze is several times as bright as anything lit, and a tenth of it
  turned the far half of the town blue. A thirtieth.
- The fog's sun glow all day: a power for each light at every dot of the
  world. At either end of the day only.
- Clouds lit ball by ball: bunches of grapes. Balls with a soft edge a
  fifth of their width: bubbles, each seen through the next. A shine
  round every ball's edge: outlines. Feet faded out instead of pressed
  flat: hollow from underneath, arcs. A layer of flat clouds high
  overhead: blots, seen from right under; the top of the sky has the
  wisps and the stars instead.
- (The first clouds were not there at all: hung with their three ways as
  a left hand has them, every ball's faces faced in and were not drawn. A
  test keeps them facing out.)
- The night at 1,000, 320 and 150, beside 1,300, 400 and 190: darker for
  nothing. The sunset's ambient at 390 and 360: the town a dark brown
  under a bright sky.
- The sky drawn after every other solid thing (said to be cut-out, which
  Bevy draws last), so that only the dots of it that show are worked out:
  measured the same on the PC, and not worth a phase the phone has not
  been seen to draw.

**Calls that were mine** (he asked for a better sky, more natural light
and a lighter night, and named three looks to aim at): everything above
that is a number or a colour; the clouds as heaps of balls and not a
painted sheet, to go with the town's own low-poly look; the haze at all;
leaving noon's light and the colour under Bridge Wars' islands as he had
chosen them; the low sun's light paler; shadows as the costly thing to
choose, off, and the clouds as a second switch, on, being measurably the
most of the new sky's cost; the sky not tonemapped.

## Nothing see-through in the town (2026-11-25)

Hajun: "turn off autotransparency for everything in the main lobby", the
first step of a rework of the camera in a house. In the town, in one of
the map's own houses or in a house on a plot, nothing between the camera
and you is drawn see-through any more (`see_through::IN_THE_TOWN`, off):
no see-through copies of materials, no alpha to coverage, nothing looked
for along the lines to you. Blend In's venue and House Builder's houses
are as they were. The full account, my calls and what was checked are in
`docs/camera.md` (its bullet of the day). This answers what the entry
below left open: from a house on a plot, the plot's sign no longer fades,
nor anything else of the town.

## Furniture in the way stays as it is (2026-11-24)

Hajun: "i dont think the furnitures need to be turned invisible, like
couch, chair, bed, etc. they can remain solid even if it hides the player
from view. change, but no need to rebuild apk or push".

- **What**: standing in a house, a piece that stands on the floor
  (`build::Mount::Floor`: the two beds, the cafe chair, the circle table,
  the two cafe desks, the soft couch, the street lamp) is no longer looked
  at for being between the camera and you (`see_through::furniture`, in
  `find_what_hides_you`). It is drawn as it is and hides of you what it
  hides. The house opens as it did: its walls in the way, with the doors,
  windows and hangings in them, and its ceiling.
- **Turned off, not taken out**: `see_through::FURNITURE`, false. On,
  furniture fades whole to a quarter, as it did from 2026-10-09 until now.
- **A tap** lands on furniture that is in the way, where it went through
  it for as long as it was see-through (`InTheWay`): what is solid on the
  screen is what a tap takes, and what the brush paints.
- **My calls**: furniture is everything of the shop's that stands on the
  floor, so the tables, the desks and the lamp with the couch, chair and
  bed he named; it is so in House Builder's houses too, the code being
  the one; a door or a window still goes with its wall.
- **Checked**: unit tests, a new one among them that fails with the
  check bypassed
  (`furniture_in_the_way_stays_as_it_is_and_the_wall_behind_it_fades`),
  and the desktop build, hidden and offline, by a throwaway driver taken out
  again: in the furnished house of a made-up plot, behind its couch from
  outside the far wall, and behind its table and chair, each with a
  switch for the old way and without. The old way: the couch, the chair's
  three parts and the table's two see-through, you seen through them.
  Now: none of them, the couch hiding all of you but your head, and the
  house's four parts see-through as before. **Not seen on a phone; no
  APK built** (his word), nothing in `shared/` or `server/` touched.
- **Seen by the way, and left as it is**: from inside a house on a plot,
  the plot's own sign fades when it is between the camera and you (three
  to five of its parts, from one camera angle of the eight tried at 18
  m). Only in one of the map's own houses is the rest of the town left
  alone (`in_town`); in a house that stands on a plot, whatever of the
  town is in the way fades, as it does in House Builder. His to say
  whether signs and the like should stay solid as furniture does.

## Forty-eight people in the town (2026-11-24)

Someone walks every plot nobody real has (`docs/town.md`): 47 bodies of
the computer's with one person in a channel, where there were fifteen the
day before and 31 wanderers until the day before that. **Nothing here was
measured on a phone either.**

- **What there is to draw**, were it all in view: 48 bodies are 183,000
  triangles (sixteen were 61,000), so the town is about 720,000 where it
  was about 600,000 the day before and 225,000 before every plot was
  filled. A body out of view is not drawn; each that is in view is a
  skeleton posed on the processor.
- **What 47 of them cost to mind** was not something this PC could say.
  It was on its battery with its screen at 60 frames a second, so frames
  were held to that; let run as fast as they would (a switch in the
  throwaway driver, the window's `PresentMode::AutoNoVsync`), twenty
  seconds standing on a plot with all 47 about came to 2.97 ms a frame
  (the longest 12.7 ms, none over 20), and the same run with all but
  fifteen taken away, and then all of them, came to 4.69 and 3.90: the
  machine drifting by more than the residents weigh. No sign of a cost on
  the desktop, and no measure of it.
- Nothing new was done about cost. A resident's way is still found within
  the 40 new squares a frame that all of them share, so 47 looking for
  ways take longer to find them, not more of a frame.
- **If a phone does not keep up**, what yesterday's entry lists still
  stands, and its last is the first to try now: fewer bodies than 48
  (walking only the plots near you, or near the pond). It changes what is
  seen, and is Hajun's to say: 47 is his number.

## Forty-eight furnished plots: what was done about their cost (2026-11-23)

With every plot of the town filled (`docs/land.md`), and someone walking
sixteen of them (`docs/town.md`), there is three times as much standing
in the town as the day before, the day a phone ran hot with two plots.
**Nothing here was measured on a phone**; these are what the desktop
showed and what was done about it.

- **What there is to draw**, all of it, were it all in view: the made-up
  land 184,000 triangles (a test holds it under 190,000, and each plot
  under 5,000), 48 signs 309,000 (one is 6,434, nearly all of it chain),
  sixteen bodies 61,000 (32 were 122,000), the map 42,000. About 600,000,
  where the town of the day before was about 225,000. Things that are
  the same model are drawn together; what is not in view is not drawn.
- **A sign's words are hung on it only within 45 m of the camera**
  (`land::word_the_near`): 48 pictures were a megabyte each, kept on both
  sides, and two see-through draws each, for words that are less than a
  dot from across the town. Drawing one takes a third of a millisecond.
- **The town's stood shape is read no oftener than every 0.35 s**
  (`build::RESHAPE_REST`): some 180,000 triangles are gone through each
  time, and as the app opens a piece's model loads nearly every frame.
  The first eight seconds, hidden on the desktop: 35 frames over 20 ms
  before, 8 after, the mean 13.4 ms and then 9.1.
- **A resident's way is found a little each frame** (`resident::Search`,
  `Walkable`): one way over a quarter-metre lattice took up to 157 ms in
  a single frame (timed, with fifteen of them about). It is looked for
  over half-metre squares now, what is found of each square kept until
  the town's shape changes, and no more than 40 new squares looked at a
  frame by all of them together.
- **Settled**, hidden on the desktop at its cap of 120, with that: 8.5 ms
  a frame over thirty seconds standing on a plot, the longest 28 ms, 14
  frames of 3,529 over 20 ms. What the 14 were was not looked for.
- **If a phone does not keep up**, in the order I would try: a plain
  sign from far off (four boxes for 6,434 triangles); nothing drawn of
  what stands inside a house across the town; fewer than sixteen bodies.
  Each changes what is seen, and is Hajun's to say.

## Two furnished plots and a hot phone (2026-11-22)

Hajun, having played twelve minutes with a friend on APK 50: "now the
game is so hot on my phone, my phone becomes so hot - not sure what
changed - maybe its because of the house models? or some optimization
required? it just loads 2 real lands with house designs atm player
"bunnihoho" and "bunnihihi" and it heats up the phone so much. think of a
way to optimize."

**What was looked at**, on the desktop, with the two plots as their
owners have them (39 things and 13, read out of the database into
scratch saves; a temporary driver, taken out again):

- **What a frame costs**, in the processor's cycles (the dev build, 60
  frames a second): an empty plot, 18.3 million, 8.2 of them on the
  world's thread; stood in the house of the 39, 20.4 and 9.5 to 9.7;
  outside it looking at it, 18.6 and 8.4. Two copies online against a
  server on this PC, each with one of the plots, 21.5 and 10.9.
  Run to run these differ by half a million or so.
- **What is drawn**, the phone's way (no indirect draws): 173 kinds of
  thing for 364 meshes on the empty plot; 206 for 514 with the 39 things,
  and 31 see-through things for 24. A sixth more. The two plots are
  31,000 triangles in all, where the town is 42,000 and its 32 people
  120,000.
- **What is written every frame**, counted over 240 of them standing
  still, alone and with the second copy walking about: no part of the
  screen laid out again, no words, no material, mesh or picture sent
  again; 126 limbs and wheels turned, as on the empty plot. Nothing of
  edit mode, paint or the plots runs away.
- **One thing found: the see-through search** (`find_what_hides_you`).
  Standing in a house it went through every drawn part of the town every
  frame: 0.75 to 1.0 million cycles, a tenth of the world's thread. With
  you and the camera where they were it finds what it found, so now it
  looks again only as either moves, as the edit menu opens on something,
  as a mesh changes, and five times a second besides for what moves by
  itself, a door's leaf (`Looked::still_good`, `LOOK_AGAIN`). Standing
  still: 0.08 to 0.12, with the same parts see-through. Walking, as
  before.

**What was not found.** Anything that explains a phone "so hot" by
itself. What a phone's graphics chip does with these scenes cannot be
measured on this PC, nor its heat. Two things that are heavier there
than here and were not touched: walls drawn see-through with alpha to
coverage while you stand in a house, and by night each lamp on a plot,
which lights 40 m round it like the town's own, three more of them on
these two plots.

**Left for Hajun to say**, being things one can see: a choice of 60
frames a second in Settings, Graphics, which is empty, or 60 by itself
while the phone says it is hot (Android's thermal status, which needs
the phone to try); lamps on plots lighting less far. And with a phone
attached, the measuring in `RENDERING.md`, which says where the heat is.

## Two faults of see-through put right (2026-11-22)

Hajun, of his plot's house on the phone: "some objects become unclickable
(like a sofa) or like part of the chair (the seat part of the chair
suddenly disappear + become an unclickale chair until i reopen the app)",
and "when the player is in the house, the eye becomes transparent i think
thats a bug. eyes and mouth shouldnt become transparent". Both are
`src/see_through.rs`; `docs/bag.md`, the entry of that day marked
"night", has the rest of that round.

- **A part in the way for one frame was left see-through for good**
  (`fade_what_hides_you`). It is given its see-through copy the frame it
  is found in the way, as solid as it was; the frame after, in the way no
  more, it was "as much of it as should be drawn" already, and the code
  went on to the next part before it came to giving its own material
  back. So it kept the copy, which is drawn from its front alone
  (`cull_mode` back, not two-sided): a part modelled facing the other
  way, the cafe chair's seat, was not drawn at all, and whatever the part
  belongs to stayed out of a tap's reach (`InTheWay`). Only being in the
  way again, long enough to fade, put it right. Now a part that is all
  there and not in the way has its own material back whether or not it
  had begun to fade.
- **No part of a body is in the way** (`of_a_body`: anything under what
  `lobby` spawns, by its `Seat`). A body's skinned meshes never were; but
  five of the six looks have eyes and a mouth that are meshes of their
  own on the head bone (`Sphere`, `Sphere.001`, `Cylinder`), solid, and
  those were found in the way of the lines from the camera to your head
  and drawn at a quarter whenever you stood in a house facing it. The
  first boy's face is one blended picture (`facemat`), which never was.
- **Seen on the desktop before and after**, by a switch for the old way
  that was taken out again: the girl's eyes and mouth at a quarter in a
  house, and solid, from 42 places of the camera; the chair's three
  parts stuck after you were put beside it, its seat gone from above and
  the chair deaf to a tap, and whole and picked up with the fix.
- **What this says of the phone**: Hajun saw eyes go see-through on his,
  so alpha to coverage is drawn there, which nothing here had shown
  (below, "never drawn alpha to coverage for this game"). Not seen from
  here on a phone, before or after.

## Less work for the same picture: a cooler phone (2026-11-15)

Hajun: "When i play the game for a long time on my phone, my phone becomes
somewhat hot. i dont rly want to downgrade the visual or graphic or
functionality or ntework, but i want to make it so my phone isnt as hot when
i play the game. try to see if there is a way to make it more optimized
overall, without needing to sacrifice as much noticeable graphic or sth. if
u cant find any that wouldnt sacrifice any visual or noticeable changes, then
dont make any and just say so." And, while it was being looked into: "it
should be optimized for both android and iphone."

Nothing that is seen, played or sent was changed. Five things that cost work
and gave nothing were found and taken out, all in code every platform runs.
**No phone was attached: every number here is the desktop build's, and what
a phone's GPU saves is not measured at all.** APK 34, built and not
installed.

**What a frame cost, and how it was measured.** A throwaway module counted
the processor's cycles the whole game used a frame (Windows'
`QueryProcessCycleTime`, and each thread's), over 12 to 20 seconds of a
scripted run offline, in an optimized build (the phone's own profile,
`release-android`, built for Windows), on the laptop, whose screen was at 60
Hz that day. A build with Bevy's `trace_chrome` gave what each system took.
What it showed: no one thing is slow. The game's own 265 systems a frame
are about a fifth of the game world's time, `move_bodies` the largest at a
tenth of a millisecond; the rest is Bevy's, some 500 systems a frame across
the two worlds, each small. So what could be taken out was what did no work:

- **Bevy's own systems handed their loops out to a pool of worker threads**
  (`worker_threads` in `src/lib.rs`). `one_thread_per_world` (2026-09-27)
  stopped the schedules handing out their systems, and said that systems
  which split their own work (`par_iter`) still did: a dozen and more a
  frame do (placing transforms, finding what is in sight, handing meshes to
  the renderer), each waking every worker for a few entities. On the laptop
  its eight workers took 2.5 of the 19.5 million cycles a frame the game
  used, 13%. Bevy's "compute" pool now has one worker (it would start one
  for every core left over: four on the S26, two on an iPhone), and with one
  Bevy runs such a loop on the thread that asks: the one worker takes 0.55,
  the loops costing less where they are asked for than the waking did. Not
  none: Bevy's transform system spawns one task fewer than there are
  workers, and would spawn none fewer than none. The pools for reading
  files and for background work are as Bevy has them, idle once the game
  has loaded.
- **The camera's cells for sorting lights into were made up by day, for no
  light** (`lamps::cells`, `light_the_lamps`). Since the lamps
  (2026-10-16) the camera has Bevy's own few thousand cells, so that a spot
  is lit by the few lamps near it; by day, and wherever no lamp is lit,
  Bevy still made them up, sent them to the render world and to the GPU
  every frame: 0.65 to 0.9 million cycles a frame, a twentieth. The camera
  now has one cell (`ClusterConfig::Single`, what it had before the lamps)
  until a lamp is lit, and Bevy's own from the frame the first is. The
  lamps are the only lights there are to sort. With one cell or many the
  picture is the same; a live dusk was run through to see the change
  happen as the lamps come on (at 0.0001 of their light), with nothing to
  see of it.
- **Sound was sent to the device, of silence** (`plugins` in `src/lib.rs`,
  `sound::plugin`). The music has been off since 2026-11-02
  (`sound::PLAYING`) and it is the game's only sound, but Bevy's audio was
  still in: it opens the device's output as it starts and plays silence
  into it for as long as the app is up, which on a phone keeps a thread of
  the app's and the phone's own sound hardware awake every few
  milliseconds. Bevy's audio is now left out while `PLAYING` is off, and
  comes back with it, as it was left out until the music came
  (2026-10-30: "keeping a stream open playing silence, until there was
  something to hear"). On the laptop its thread was 1% of the cycles; what
  the phone's hardware saves is not measured. **One thing that may be
  noticed on an iPhone, and is not tested:** an app that opens sound output
  can stop music playing from another app; with none opened, someone's own
  music should now play on under the game.
- **The world was drawn in two passes on the GPU** (`src/pass.rs`, new;
  `ONE_PASS` turns it off). Bevy draws everything solid in one render
  pass and everything see-through in a second (the sea, the clouds, the
  fountain's water, the punch's range), both into the same picture at four
  samples a pixel with the same depth. A phone's GPU draws a pass a tile
  at a time in a small memory of its own, so between two passes it writes
  every tile out to the phone's memory and reads it back: at the phone's
  1080x2340 the four samples and the depth come to some 80 MB to write
  and 80 MB to read back each frame, as they lie, and the one-sample
  picture is worked out twice, for nothing that shows. They are now one pass (`world_pass`): the same
  draws in the same order with the same pipelines, and at its end the
  samples and the depth are let go rather than kept, since nothing reads
  them again (the UI is drawn on the one-sample picture, and that goes to
  the screen). Bevy 0.19's camera passes are systems in a schedule
  (`Core3d`), and its own two are taken out of it and this put in where
  they were, on the first frame (`swap`); if they are not both there to
  take out, Bevy's stay. **What needs the two apart gets them back by
  itself** (`apart`): a material light passes through (Blender's
  Transmission, which no model has: every `.glb` was read for it) and
  order-independent transparency. What else would (a second camera on the
  window, depth of field, Bevy's atmosphere, screen-space reflections) is
  not in the game and has to be looked at in `pass.rs` before it is. On
  the desktop it saves next to nothing, a desktop's GPU drawing straight
  into memory: **the saving is a phone's, and unmeasured.** It is what
  every guide to a phone's GPU says to do first, and the commoner way to
  drive one, but `RENDERING.md`'s rule stands: it has to be seen on the
  phone. What to look for there is in `RENDERING.md`, "The world in one
  pass".
- **On an iPhone the whole render world ran on Bevy's own executor**
  (`one_thread_per_world`). Since the black screen (2026-10-08) the render
  world's schedules were left alone on Apple's platforms, because one
  system of one of them has to run on the main thread (`create_surfaces`,
  in `Render`; it is the only system of the render world's that asks for
  it: every `NonSend` in Bevy's render crates was looked for). So an
  iPhone was still paying, for the render world, what the phone paid
  before 2026-09-27. Now only `Render` keeps Bevy's executor there; what
  is taken over from the game world each frame (which runs on the main
  thread) and the camera's passes run on one thread as everywhere else.
  Written so that Windows compiles and tests every line of it
  (`cfg!(target_vendor = "apple")`). **Not run on an iPhone**: the next
  iOS build is the first, and if it opens on a black screen, this is
  where to look, with the phone's `log.txt`.

**What it comes to, on the laptop** (million cycles a frame the whole game
used, before and after, at 60 frames a second; two runs of each):

| | before | after | |
|---|---|---|---|
| the town, by day | 19.5, 20.1 | 16.6, 17.2 | 15% less |
| the town, at night | 19.9, 19.6 | 18.4, 18.3 | 7% less |
| a game of Bridge Wars, by day | 20.6, 19.9 | 17.1, 17.5 | 15% less |
| a game of Bridge Wars, at night | 20.3, 20.2 | 18.7, 18.4 | 8% less |
| as fast as it will go, drawn the phone's way | 12.4 (718 frames a second) | 8.7 (817) | 30% less |
| the town by day, threads as on an iPhone | 28.4, 29.3 | 17.7, 18.3 | 37% less |

"Before" is the same program with the four changes switched off, which
measured as the build before them did (19.5). The night saves less because
the lamps' cells are there for the lamps. "Drawn the phone's way" is with
`NoIndirectDrawing` on the camera and no waiting for the screen; "threads
as on an iPhone" is with `Render` on Bevy's executor, as an iPhone has it,
against every render schedule on it and eight workers, as it had: a
desktop's guess at an iPhone, whose own pool was two. Frames came as evenly
after as before in every one (much the same middle, 95th and 99th in a
hundred frame times). 116,000 frames of a game ran with the memory level and
nothing in the log.

**That the picture is the same**, checked on the desktop build (Vulkan, the
phone's API), by the game saving its own screenshots:

- Nothing moving (Bridge Wars' map from straight overhead, three views, by
  day and by night, in separate runs): the build as it is now against
  everything as it was, and against each change switched off by itself:
  the same to the last pixel, every one.
- The town frozen mid-frame (the clock and the game's time both stopped)
  and drawn in one pass and then in Bevy's two, five views (the pond's
  water, the sea, the clouds, the fountain, people, the HUD), by day and by
  night, the desktop's way and the phone's (`NoIndirectDrawing`): the same
  to the last pixel, all 35 pairs, over three rounds.
- A game of Bridge Wars frozen at five moments (a bridge, a sword mid-cut
  with the range drawn, a potion's sparks, a shop, the middle), by day and
  by night, some 170 pairs in all: the same to the last pixel in all but
  ten. In seven, one or two pixels on the edge of a see-through shape
  differ by 1 to 5 parts in 255 (never between two shots drawn the same
  way, and not at all in a run that went back and forth four times on one
  frame: the GPU's rounding where see-through edges overlap, it seems, and
  nothing an eye could find). In two the computer's players had begun a
  swing between the two shots, until their deciding was stopped for the
  shot as well. And in one, once, the player had moved a metre between the
  two shots, which no pass can do, and which 22 more runs did not show
  again (16 of them with the player's place written down at every shot):
  the freeze, not the drawing; said here because it was seen.
- Unit tests: 308 pass (four new: the pool's one worker, no audio while
  the music is off, the camera's cells, the passes apart only for what
  reads between them). `shared/` and `server/` are untouched: no protocol
  change, no deploy.

**Not checked: anything on a phone.** Not the heat, not the frame rate, not
that the one pass draws as it should on the Adreno or on an iPhone's GPU.
The APK is built and not installed.

**Looked at and left alone**, each because it would be seen, or could not
be tried here:

- 120 frames a second, four samples a pixel, the phone's three-quarter
  size, the lamps' reach: all seen. Half the frames is half the heat, and
  is Hajun's to ask for.
- Leaving out the parts of Bevy the game never uses (sprites, gizmos,
  states, animation: some 160 small systems a frame): a few hundredths of
  the frame between them, and the UI leans on some of them.
- Drawing the UI straight onto the screen's own picture, saving the copy
  Bevy makes at the end of a frame (a third of a millisecond of the
  phone's GPU, measured 2026-09-27): three of Bevy's passes to take over,
  and a format that differs by phone.
- Telling Android what a frame costs so that it clocks the processor to
  suit (its performance hints), and turning the picture the way the screen
  lies so that the phone need not (Vulkan's pre-rotation): both are a
  phone's alone, and want the phone in hand.
- On an iPhone, the render world on the main thread with no thread of its
  own (which would take `Render` off Bevy's executor too): a different way
  of running, for a phone that cannot be tried here.

**Calls that were mine**: all five changes (Hajun asked only that nothing
seen should change); keeping each behind what turns it back
(`pass::ONE_PASS`, `sound::PLAYING`; the pool and the cells are a line
each); shipping the one pass on, unseen on a phone, rather than off;
touching the iPhone's threads at all without one to run it on.

**The harness** (throwaway, taken out again): `scratch_heat.rs` (the
cycles a frame by thread, what is in sight, switches that turn each change
off, `RT_X=pool,clusters,pass,audio`, and try the phone's drawing and the
iPhone's threads, `RT_ON=direct,apple,novsync`), and the scripted-run
harness of 2026-11-14 with `pause` (the game's time, the town's clock and
the computer's players all stopped) and `apart` (Bevy's two passes for the
frames that follow). Kept in the session's scratchpad as `kept_heat/`, with
`scratch_in.py` and `scratch_out.sh` to put it in and take it out, the
step files, `same.py` (two screenshots, pixel for pixel) and
`trace_stats.py`.

## Before touching rendering, read `RENDERING.md`

It documents why the APK used to look different from the Windows build, what was
tested on the actual phone, and what not to try again. The short version:

- **Windows and Android run the same rendering code.** `src/sky.rs` has no
  `#[cfg(target_os = ...)]` in it. Keep it that way — materials, lights and
  geometry are shared, with real `AlphaMode::Blend` and `AlphaMode::Add` on both.
- **`NoIndirectDrawing` on the camera (`setup_world` in `src/lib.rs`) is load-bearing.**
  Without it the Adreno 840 silently drops Bevy's sorted transparent phase and
  the water, clouds and sun glow all disappear — with no error in logcat. Do
  not remove it as a cleanup.
- **A day and a night pass every twenty minutes** (`src/sky.rs`, since
  2026-10-16, Hajun: "re-add daynight cycle"; from 2026-09-23 the sun stood
  still at mid-morning): ten minutes of day, a minute and a half of sunset,
  seven of night and a minute and a half of sunrise. It goes by the town's
  clock (`src/clock.rs`, below, "Playing online"), not the game's time, as
  the fountain's jet and the town's buses do, so every device online shows
  the same sky. Noon is exactly the light Hajun chose on 2026-10-13
  (a test keeps it so); the sun climbs to it quickly and stays near it most
  of the day, then goes down orange into a pink and a deep blue sky, with a
  moon and stars through the night. The sun and the moon are one directional
  light, so the night has no more lights to draw than the day. Only what
  has changed is written, a quarter of a second at a time. `RT_TIME_OF_DAY`
  (seconds into the cycle, or `day`, `sunset`, `night`, `sunrise`) stops it
  at one time, for trying things out. Shadows are still off (`SUN_SHADOWS`).
  **The sky is drawn round the camera** (since 2026-10-30): the sun, the
  moon, the stars and the clouds hang from one `SkyDome`, kept where the
  camera is and three times as big as they are built (`SKY_SCALE`): the sun
  510 m out, the clouds 276 to 414. Drawn as built round the middle of the
  town, they were in the new town, 420 m across: the sun went down among its
  houses, its glow lighting up the road under it (Hajun: "the sun appeared
  through the road"), and the lowest clouds hung over its roofs. The sea is
  4,000 m across (`SEA_SIZE`; 1,200 until then, whose corners bent the
  horizon seen from the edge of the new town).
- **Don't fake transparency with opaque geometry.** An earlier attempt added an
  opaque haze dome and giant "sun wash" spheres; that is what made the sky look
  grey and washed out. `RENDERING.md` has the details and the anti-patterns.
- **Test on the device, don't infer from the engine source.** The adb
  build-install-screenshot loop is in `RENDERING.md` and takes about ten seconds
  per cycle.
- **Lights are sorted into clusters on the CPU, on every platform**
  (`cluster_lights_on_the_cpu` in `src/lib.rs`, since 2026-10-08). Bevy 0.19
  does it on the GPU everywhere but Android and the iOS simulator. The only
  lights it sorts are the street lamps', and only at night (below): by day
  there is nothing to sort, which on the CPU is nothing at all, and every
  platform takes Android's path. It was turned off as the suspect for the
  iPhone's black screen, which it was not (`RENDERING.md`). The camera has
  Bevy's own cluster grid since the lamps came; before them it had one cell
  (`ClusterConfig::Single`).
- **Street lamps light the night** (`src/lamps.rs`, since 2026-10-16): every
  bulb in a model, a part whose material is `lightbulb`, glows from dusk to
  dawn, and each lamp, its bulbs taken together, throws a point light from
  between them (5,000,000 lm, out to 40 m: right under it the ground is lit
  a little more brightly than by the noon sky, and 16 m out as brightly as
  by the moon; 2,000,000 and 16 m until 2026-10-30, when Hajun asked for each
  lamp to light a larger area, "maybe 2~3x": the lit ground round each lamp
  is about three times what it was, and the ring round the pond is lit all
  the way round). The shop's Street Lamp,
  and any in a map: Hajun's new town has 20 since its third version
  (2026-10-30), each an object of its own (12 in one object, `streetlam`,
  in its second version, which is no matter, a lamp being its bulbs
  wherever they are, `lamps_of`); the old town's 23 went with it. By day there are no
  lights at all; at night at most
  24 at once, the nearest the camera on your island. No shadows. On the
  laptop the night cost about a third more GPU than the day (8% to 11%)
  and no more CPU with the lamps reaching 16 m (measured 2026-10-16); at
  40 m each spot is lit by two or three, which costs more, not yet
  measured; not yet seen or measured on a phone, where Bevy's CPU
  clustering has point lights in it for the first time. The night's own light, the moon's, is a twentieth of the noon
  sky's on the ground, enough to find your way on an island with no lamps.
- **Bridge Wars' respawn anchors glow and light their islands by night**
  (`src/lamps.rs`, since 2026-11-11; Hajun, whose map of that day took the
  lamps off the islands: "for now, just make the spawn anchor purple
  crystal thing emit some light so that its not completely dark, while
  still remaining purple"). What gives off light is a list by material
  now (`lamps::SOURCES`): a street lamp's `lightbulb`, as before, and the
  anchors' `spawn`. From dusk to dawn, as the lamps (`Daylight::lamps`),
  each pillar glows in its own purple (`ANCHOR_GLOW`, one and a half times
  its colour: drawn (182, 101, 209), the purple its sunlit faces are by
  day, (200, 117, 213)) and throws a pale purple point light
  (`ANCHOR_COLOR`, 0.78, 0.62, 1.0) of 1,000,000 lm out to 25 m
  (`ANCHOR_LUMENS`, `ANCHOR_RANGE`: a fifth of a street lamp's) from
  inside its tip, 3.5 m up (`ANCHOR_LIFT`): a pool of light round the
  anchor that reaches the island's middle, 6 m away, about twice as
  brightly as the moon, and leaves the far half to the moon. My numbers;
  kept pale and modest so that the island keeps its colours. By day
  nothing glows and there is no light, as with the lamps. A broken
  anchor's pillar is hidden, and its light goes out with it; it comes
  back as the pillar is stood up again. The map has 24 lights with them,
  20 lamps and the four, which is `MOST_LIT`. **Two things found on the
  way**: a light over the pillar's tip lit its faces white, so the light
  is inside it, where no face of it is lit and the glow alone colours it;
  and **Bevy 0.19 does not take the camera's exposure to emitted light**
  unless the material's `emissive_exposure_weight` says so (0 by default;
  the alpha of `emissive` is not read), so a glow is so many times the
  colour, as it is: at 1,500 the pillar was white. The bulbs' 4,000,
  which a comment had as "four times its colour", is far past white and
  left as Hajun has seen it since 2026-10-16. Seen in the desktop build,
  scripted, with `RT_TIME_OF_DAY=night` and `day`, from 10, 24 and 60 m
  over the island, and with the anchor broken; a test keeps one light to
  each anchor, inside it (`each_of_bridge_wars_anchors_is_one_light_inside_its_tip_and_glows_purple`).
  Not on a phone; the APK was not rebuilt. **Since 2026-11-13 each anchor
  is its team's colour, red, blue, green or yellow, and no longer
  purple** (Hajun: "make it so the color is your team's color. so red blue
  green yellow glow"; `arena::paint_anchors`, `colours.arena.anchor_*` in
  `assets/ui.ron`; "Games", below): each team's pillar has a material of
  its own in that colour, glows in it by night as above, and throws a
  pale shade of it where all four threw the pale purple. Nothing in
  `lamps` changed for it: a bulb glows in whatever colour its material
  is, and `ANCHOR_COLOR` is only what a pillar's light is for the frame
  or so before it is painted.
- **The town's fountain has a material and a shader of its own**
  (`src/fountain.rs`, `src/fountain.wgsl`): see-through running water whose
  streaks the GPU moves by the frame's time. It is the one custom shader;
  Bevy compiles it on each platform like its own, built into the binary
  rather than loaded from `assets/`.
- **Standing in a house in House Builder, or in one of the town's houses,
  what of it stands between the camera and you is drawn see-through**
  (`src/see_through.rs`, since 2026-10-09; everywhere until 2026-10-25, only
  in House Builder's houses until 2026-10-30): a copy of its own
  material at a quarter, drawn with alpha to coverage since 2026-10-13 (blended until
  then), so in the opaque phase, writing depth, under the camera's 4x MSAA.
  Not yet seen on a phone, neither way; the Adreno has never drawn alpha to
  coverage for this game. If it looks wrong there, `see_through::see_through`
  is where to go back to `AlphaMode::Blend`, which needs `NoIndirectDrawing`
  as the sea and the clouds do.
- **Unlit things are drawn brighter than their colours** (since 2026-10-13).
  Bevy's tonemapping (TonyMcMapface, its default) runs on unlit materials
  too, and shows white as a light grey: the clouds were grey and the sun a
  dull mustard. The clouds and the sun's disc are drawn at five times their
  colour (`sky::UNLIT_GAIN`), the fountain's running water at two and a half
  (`fountain::WATER_GAIN`). `ClearColor`, the sky, is not tonemapped. The
  same day the light was rebalanced, the blue fill turned down: Hajun found
  the whole world a greyish blue, "like a privacy screen filter".
  `RENDERING.md`, "Colour", has what was tried and what Hajun turned down.
  Since the night came back, the clouds and the sun's disc take the colours
  of the time of day, and the fountain's running water is drawn as brightly
  as the sky lights the ground, never less than 0.3 of noon
  (`sky::Daylight::unlit`): unlit, it would shine through the night.

## It aims for 120 frames a second on Windows and Android

Bevy draws a frame every time the screen refreshes, and every frame is the
whole scene. On the 240 Hz laptop this is built on, that was 240 frames a
second, 168% of a CPU core and 45 W on the GPU, and the machine ran hot
(measured 2026-09-27). 120 is the target on both platforms instead.

- **Desktop: `src/pace.rs`** draws a frame every so many refreshes — every 2nd
  at 240 Hz — so each frame is shown for as long as every other. It uses
  Bevy's `UpdateMode::Reactive` with every wake-up but the clock turned off:
  input is read on the next frame and never starts one of its own. A screen
  at 144 Hz or slower is left alone.
- **Android: `MainActivity`** asks for the screen mode closest to 120 Hz and
  calls `Surface.setFrameRate(120)` on the game's surface, so the phone paces
  the frames itself. Without an explicit request Android decides the rate:
  `adb shell dumpsys display | grep frameRateOverride` shows what it chose.
- **iOS** holds apps to 60, because `Info.plist` does not set
  `CADisableMinimumFrameDurationOnPhone`. Setting it is how iOS would get 120.
- **On the S26 the GPU is what limits 120.** It holds 120 while the phone is
  cool; once it is hot (sooner while charging) Android caps the GPU clock at
  about 750 MHz and frames start arriving late. That is why the sun has two
  shadow maps rather than four (`src/sky.rs`): four cost about 40% of each
  frame's GPU work there. `RENDERING.md` has the measurements and how to take
  them.
- **On trial since 2026-10-03: no shadows, and the phone draws at three
  quarters size.** Hajun's phone ran hot, and they asked to see what taking
  the shadows out and a slightly lower resolution would save. `SUN_SHADOWS`
  in `src/sky.rs` is off (on Windows too, as the rendering code is one), so
  Bevy makes no shadow maps at all. `RENDER_SCALE`, 0.75, in `MainActivity`
  and in `src/lib.rs` (keep the two the same) has the phone draw 1080x2340
  and its display hardware stretch it over the 1440x3120 screen
  (`SurfaceHolder.setFixedSize`), with touches scaled down in
  `processMotionEvent` to match and the UI's scale factor lowered to keep
  every button its size. Neither is measured or tried on the phone yet.
- **There are no real mirrors** (Hajun's call, 2026-10-02). A reflecting
  Mirror was built and worked: a second camera behind the glass, on only
  while the glass was in sight. But every active camera gets its own pair of
  the sun's shadow maps in Bevy 0.19, with no way to turn them off for one
  camera, so a mirror in sight would cost about what going from four maps to
  two saved (estimated, not measured). Hajun had it taken out as too costly.
  The shop's Mirror went back to a shiny pale disc, and since 2026-10-03 the
  shop no longer sells it (it sells only Hajun's pieces). `RENDERING.md` has
  how it was built, should it come back.
- **Every schedule runs its systems on one thread** (`one_thread_per_world` in
  `src/lib.rs`). Handing them to Bevy's worker pool cost more than the work:
  one thread per world took the game from 121% to 87% of a core on the phone
  and from 87% to 46% on the laptop, at 120 frames a second. **Except the
  render world on an iPhone** (and a Mac): there the system that makes the
  window's surface must run on the main thread, which only Bevy's own
  executor arranges. On one thread it ran on the render thread and panicked
  on the first frame ("can only access UIView on the main thread"), and iOS
  1.0.1 to 1.0.3 opened on a black screen and stayed there.
- **The gamepad plugin is off** (`src/lib.rs`). Nothing uses it, and left
  in, it polled for controllers every 8 ms. Turn it back on when there is a
  controller to read. Audio was off as well, keeping a stream open playing
  silence, until there was something to hear (2026-10-30: "The town has
  music", below).
- **Anything that runs every frame writes only what has changed**
  (`set_if_neq`, or compare first). Writing a `Transform` with the value it
  already had still marks it changed, and for a player that means placing
  their whole skeleton again; writing a UI `Node` has the whole screen laid
  out again.
