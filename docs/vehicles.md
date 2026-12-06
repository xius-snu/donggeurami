# The town's buses, and the car you drive

> Moved out of `CLAUDE.md` on 2026-11-14, word for word, to keep that file
> short: `CLAUDE.md` has the rules and how things stand now; this is the full
> account of what was built, why, in whose words, what was tried, and what was
> and was not checked. Dated entries are newest first. Where the text says
> "above" or "below", or names another section in quotes, that section may be
> in another file here: the table in `CLAUDE.md` says which.

## The car's bubble bigger, and offered from further (2026-12-06)

Hajun, 2026-12-05: "make the car riding proximity button slightly bigger
and also the range a bit too, right now it feels a bit small and hard to
press." **Not seen on a phone.**

- **Bigger**: the bubble over a car someone else drives is 1.35 times
  every other bubble (`passenger::BUBBLE_SIZE`), the only one so: a
  bubble has a size of its own now (`bubble::Bubble::size`,
  `Looks::bubble_sized`; every other is 1), and a tap is taken over the
  whole of it as it is drawn. It grows up from its point, which stands
  where it stood, over the names over the car, so that it is no nearer
  them.
- **Further**: offered within 3.5 m of the car's side (`REACH`, 2.5
  until now) and kept to 4.2 (`KEEP_REACH`, 3.2), measured as before from
  the car's outline along the ground.
- **Checked.** Unit tests (735 of the game: the reach and the keeping
  with the new numbers, a seat offered 3 m off and kept at 4). Hidden runs
  with three copies against a server on this PC (`scratch/plot/ride-*.txt`,
  pictures under `RoundTown-wt/scratch-plot/ride-1/` and `ride-2/`): A in
  its car standing still; B 4.8 m off its side has no bubble, 3.4 m off
  has it (beyond the old reach and the old keeping), and gets in from
  there with E; C gets in from 3.45 m off the other side, and over the
  two names, "Kong" over "Mochi", the bubble stands clear of both,
  enlarged in the picture.
- **Not checked**: on a phone, where "hard to press" was felt; three
  names over the car (four copies would be needed).
- **Mine**: 1.35 times and 3.5 m, for "slightly bigger" and "a bit"
  further; keeping it 0.7 m further than it comes, as before.

## Riding in the car someone else drives (2026-12-03)

Hajun: "also make it so anyone can ride the car you are riding with a
proximity indicator so u ride together for the lobby."

`src/passenger.rs` on the device, `server/src/players.rs` (`Ride`,
`mind_passengers`, `may_ride`) and `roundtown_net::cars` for what both go
by. Online only, and in the town only, which is where there are cars.
**Shipped in APK 81, the server's half deployed at 15:25:57 UTC on
2026-12-03** (`docs/online.md`, at the top).

- **The indicator is a bubble over the car** (`passenger::offer`,
  `bubble::Says::Ride`: a small car drawn in it, by distance as every
  bubble's mark is). It is a thing in the world, as the bubble over a seat
  is, not a button on the screen. It comes up while you stand within 2.5 m
  of the side of a car that someone of your channel is driving (`REACH`,
  measured from the nearest edge of the car's outline along the ground,
  not from its middle, a car being 6.5 m long), and stays until 3.2 m
  (`KEEP_REACH`), so that it does not flicker at the edge; only while you
  are on your feet (not in a car, on a bus, sat or lying, in edit mode,
  under a window or talking to someone), about level with the car, and
  only while the car has a seat left. **It stands over the names that
  stand over the car**, as the bubble over someone to talk to stands over
  theirs: half a name's height over the top one, wherever the camera is
  (`passenger::tip`, `tags::Stacks`, `tags::up_the_screen`: so many pixels
  up the screen from where the lowest name stands, found again in the
  world at that distance), and never lower than a little over the car's
  roof (the pack's cars are 1.48 to 2.67 m high and a name stands 1.85 m
  up; each car's own roof is read off its model, `Shape::top`). It stood
  over the edge of the roof nearest you first, for an hour: the driver's
  name was drawn across it, seen in the first run.
- **A tap on it, or E on desktop, asks the server for a seat**
  (`Ask::Ride(Some(driver))`), and **the server says who rides with whom**
  (`Tell::Passengers`, the whole channel's list each time it changes, in
  the order they got in). You are in once it has said so, a moment after
  the tap; never, if the last seat went to someone else meanwhile. **A car
  has three seats beside its driver's** (`cars::PASSENGERS`), whatever the
  car. Nobody is asked: anyone of the channel may get in.
- **In it, you are the car, as its driver is.** Your body is not drawn and
  is carried where the driver's is (`passenger::Aboard`, `carry`), the
  camera stands behind the car and rides round with it as in a car you
  drive (`drive::Lift`, `Driving::in_a_car`, `ride_the_car`: turned to look
  about, zoomed, back behind it 1.5 s after, the way ahead followed round
  at the file's `car.follow` as the driver's is), your bag's button is put
  away and the door stands in its place, and what your own car stops, it
  stops: no punch, no seat, no bag, no edit mode, no steps heard. The
  stick does nothing; the speech bubble still talks.
- **The door gets you out, or the jump button** (or C, or Space;
  `passenger::leave`): at once, without waiting for the server, on your
  feet beside the car, by its right side if there is ground there about
  level with the road and nothing between it and the car's middle, else
  its left, else behind it, else ahead of it, else where its middle is
  (`passenger::out_at`, `Shape::beside`; the town's own shape is asked,
  `Island::floor` and `sweep`), the camera back as you had it. The server
  is told (`Ask::Ride(None)`), and what it says of you until it has heard,
  two seconds at the most, is not gone by (`passenger::Left`). **You are
  out too as the driver gets out**, goes into a game or another channel,
  or goes altogether (the server's `mind_passengers`, each tick, before
  the channel is told), and as you are taken anywhere else yourself (a
  game found, your group moved).
- **Everyone in the channel sees it.** Whoever rides is not drawn
  (`island::show_where_i_am`), and their name stands over the car with its
  driver's, one over another in the order they got in (`tags::stacked`:
  each name, with the title's plate under it, over the driver's and over
  those who got in before, by as much as those are high on the screen).
  Each device puts a passenger where it draws the car itself, facing as it
  does, so that nobody trails behind it by the time an update takes
  (`net::smooth` leaves them be).
- **What the server believes.** That someone may get in: on their feet,
  out of their own car and off any seat, neither they nor the driver on a
  bus, in the driver's channel of the town, the driver driving, within 25
  m of the driver (`cars::BOARD_REACH`: a car is long, moves, and each
  device sees the others a moment late, so this is slack, not the
  bubble's reach), and a seat left (`players::may_ride`,
  `cars::may_board`). That they still ride: each tick, while the driver
  drives in the same channel and the rider has neither got into a car of
  their own nor sat on anything (`still_rides`). **Where a passenger is,
  it takes as their device says while that is within 60 m of the driver**
  (`cars::RIDE_SLACK`, `players::rides_near`), without the check on how
  fast a body may go, which a car's boost would fail on foot; further off
  it is not taken. Getting in and out starts that check afresh.
- **No protocol number of its own**: 28 still. `Ask::Passengers` (said
  once as the app comes online: "tell me who rides in whose car") and
  `Ask::Ride(Option<u64>)` at the end of `Ask`, `Tell::Passengers(Vec<
  Passenger>)` at the end of `Tell`, told only to a device that has said
  `Passengers` (`players::Carpooling`). Nothing is kept: who rides is on
  the bodies in the server's memory. **An app from before** is told
  nothing, cannot get in, and sees a passenger as a body going along in
  the car. **An app with it against a server from before**: the server
  drops both asks unread, never says who rides, and no bubble is offered.
- **Nothing offline**: there is nobody else to drive.
- **Someone in a car who says something** (`speech`) has their bubble
  over all the names over that car, not over their own alone, which
  another name would be standing in: further up the screen by as many
  pixels as the others' names are high there (`tags::Stacks::others`,
  `speech::raised`; a guess at their height in metres put it a few dots
  into the top name, seen in a run). Your own, riding, right over the
  names of the others, there being none of yours for it to be over
  (`speech::own`). **And the car's bubble stands over what is being
  said**, while it is (`speech::Said`, `passenger::clear_of_words`): both
  stand over the names, and the words were drawn across the bubble, seen
  in the same run.
- **The fist is put away for a passenger** (`hud::show_car_buttons`): in
  your own car it backs the car, in someone else's it would do nothing.
- **My calls**, Hajun having said only that anyone can ride with a
  proximity indicator: three passengers a car, whatever the car; nobody
  asked or told, the driver neither (a name over the car is how they
  know); the bubble a car, over the names; 2.5 m from the car's side; the
  door and the jump button both getting you out, at once and beside the
  car; out with the driver, never left sitting in a parked car; a
  passenger not drawn, as a driver is not (no seats are modelled in the
  cars, and a body standing in one looked wrong); names one over another
  in the order they got in; the camera behind the car as when driving;
  the fist put away; nothing of it offline; the server's 25 m, 60 m, 12 m
  and 2 s.
- **Not done**: a passenger's name is not shown to the driver any other
  way than over the car; nobody can be put out by the driver; a group is
  not seated together in one tap; the computer's residents do not ride.
  A car of the pack whose roof is higher than 1.85 m has its names
  drawn in front of its body, as its driver's alone was before (the
  bubble stands over its roof).
- **Checked**: the unit tests (all 723 of `cargo test --lib`, 345 of `-p
  roundtown_net`, 171 of `-p roundtown_server`: `passenger`'s four, the
  order of a car's passengers, a seat offered by its side and kept a little
  further, the bubble over the names and what is said and never under
  the roof, out beside the car where there is ground and nothing in the
  way; `tags::the_names_of_a_car_s_passengers_stand_over_its_driver_s_in_the_order_they_got_in`;
  `speech::what_is_said_stands_over_the_name_and_its_top_is_where_the_sheet_ends`;
  `hud`'s of the buttons in a car you ride in; the server's
  `a_seat_in_a_car_is_for_someone_on_their_feet_near_it_while_there_is_one`
  and `whatever_is_added_to_post_update_is_before_replicon_sends`).
  **Three copies of the desktop build, hidden, against a server on this
  PC**, by a throwaway driver that waits on who rides, by day and by
  night: Mochi in its car on its plot; Dubu walks to its side, the
  bubble comes up over "Mochi" and its plate, E, and it is in the car
  within a tenth of a second, its body not drawn and at the driver's
  place on all three, its camera behind the car where the driver's own is, the
  door in the bag's place and no fist; Mochi drives 22 m and Dubu is
  carried there on all three; Kong, looking on, sees "Dubu" and its
  plate over "Mochi" and its plate over the car; Dubu jumps out (Space)
  and is on its feet the frame after, on the kerb 2.35 m from the car's
  middle, by its right side, the bubble offered again; in again, it says
  "Hi!", which stands over both names on Kong's screen, over the
  driver's on its own, and over its own name on the driver's; Mochi gets
  out, and Dubu is on its feet beside where the car was. With Kong by
  the car while Dubu speaks in it: the names, the words over them and
  the car's bubble over the words, none on another. Nothing but joins
  and leaves in the server's log, no warning in any copy's. The build as
  it is left, the driver out of it, run hidden online and offline with
  nothing in its log; the iPhone's type-check passes on it
  (`mobile/ios/check_on_windows.sh`).
- **Not checked**: a phone, and a finger's tap on the bubble, which the
  desktop has no way to make in a hidden window (E is a tap on the
  nearest bubble; a seat's bubble takes the same tap, `bubble::tap`).
  A real network. Three passengers at once. Any car but the first. An
  app from before against it (nothing registered with replicon has
  changed, so it connects as it did, and it is told none of the new
  things, never having asked). A passenger jumping out of a car going
  fast (the server's `steps_out` has its unit test only). APK 81 has it
  and has been on no phone.

## The camera behind the car, and the stick by the car (2026-11-29)

Hajun: "i dont like how when u ride a car, its top down so u cant see
where ur heading towards. change that camera from top down camera to like
semi front facing natural view and do the smooth camera auto follow thing
that we already have so u dont need to move the cam when rotating, but
allow freecam".

- **The camera** is behind the car and rides round with it, and is turned
  to look about as on foot: the whole of it is in `docs/camera.md`, the
  first bullet. The camera over the car is turned off, not taken out
  (`drive::OVERHEAD`, false; `car.overhead`, `overhead_nearest` and
  `overhead_furthest` stay in the file for it).
- **So the stick goes by the car, not the screen** (`drive::read_stick`).
  Over the car the stick's up was the top of the screen, which nothing
  turned. Behind it, read by the screen, the camera coming round after
  the car would have turned the stick's every way round with it: a look
  about would have steered the car, and the stick held behind the car
  would have turned it round and round for ever, its way round never
  reached. Its up is now **the way ahead** (`Drive::ahead`): the way the
  car faces, followed round at the file's `follow`, which is where the
  camera stands left alone. Left alone, then, the stick is the screen's
  as before; turned to look about, the camera turns nothing of the car.
  Held to one side, the car turns toward it the shorter way as ever, and
  as the way ahead comes round after it, on round: a stick held right is
  a circle to the right at the tightest the speed allows, and nearer its
  up, a gentler one (at 17 m/s, the red sports car's cruise, a tenth of a
  radian off up turns it about 16° a second and straight out to the side
  about 130°). `follow` is the camera's stiffness and the steering's
  quickness at once: more, a camera nearer behind in a turn and a quicker
  car; less, both lazier.
- **Pulled back, the stick backs the car** (`car.backs_from`, 120° round
  from its up, a third of the way down from straight out to the side):
  the car brakes and backs toward where the stick points, its tail toward
  it and its nose the other way, as a car backing with its wheels turned
  that side goes; straight back pulled straight back; as fast as the stick
  pushed up drives it, `cruise` by how far it is pulled, gaining it at
  `accel`; with the jump button held too, as fast as the fist backs it
  (`reverse`), never forward as the jump button alone would take it. The
  fist (F) is as it was, the stick telling the nose where to point; the
  stick pulled back with the fist held goes by the stick's rule.
- **My calls**, all Hajun's to change: the stick pulled back backs the car
  (every driving game seen from behind does; over the car it was a way to
  drive round to); 120°; backing by the stick at the stick's own speed,
  not the fist's 30 m/s (the camera looks the other way); the stick read
  against where the camera would be left alone, not the camera itself, so
  that freecam never steers; `follow` 4 (about 30° of camera behind the
  car in its hardest turn). Nothing new goes over the network: no
  protocol change, no deploy.
- **Checked**: the unit tests
  (`behind_the_car_the_stick_held_to_one_side_turns_it_round_and_round_as_the_camera_comes_after`,
  `behind_the_car_the_stick_pulled_back_backs_it_its_tail_toward_the_stick`,
  the file's new numbers refused when inside out in `the_file_built_in_reads`;
  all 637 of `cargo test --lib`), and the desktop build, hidden and
  offline, by a throwaway driver: the stick held right, a circle at about
  130° a second with the camera 30° behind; pushed up again, straight in
  half a second, about 8° further round than it was heading as the stick
  went up (its wheels coming straight, and the car and the way ahead
  meeting); pulled straight
  back, backing straight at 17 m/s, its heading unchanged; back and to
  the right, its tail round to the right and on round, backing; driven
  with the camera turned 77° away, straight on. **Not checked**: a phone
  (no APK), the keys (they go through the same `read_stick` as the
  stick), online.

## Twenty-three cars to drive, each at its rarity's pace (2026-11-25)

Hajun: "add all the new cars in assets/cars to the itemshop, and use the
assets/cars/previews images as the item shop image - even for the red
sports car (italia) thats already in the game change it to that preview
image."; and "make rare cars be slow and slow accel, epic cars a bit
faster, legendary a bit more faster, mythic more more faster, and yang
even faster. the current car speed is like epic~legendary level i would
say."; and "i updated the tiers of the cars on the itemrarities txt file
if u didnt notice".

- **Every car of the pack is one of the bag's** (`drive::CARS`, in the
  order of `roundtown_net::bag::THINGS`): the red sports car,
  `car1.glb`, and the other 22 as `assets/cars/<name>.glb`, made its
  size the day before (the entry below). Each is sold in the shop
  at its rarity (`docs/bag.md`, at the top) with the pack's own picture
  of it, and **a tap on one you own gets you into that one**
  (`CarPressed(Some(kind))`); C on desktop into the one you were last in,
  or the first you own (`YourCar`). A car this app has no model of is
  drawn as the red sports car (`car_def`).
- **Into another car**, the car you were in goes and one of the other's
  model is made where it stood (`spawn_your_car`), and its shape is read
  off its model as before (`read_my_car`: its wheels, the length between
  them, its box): the Yang is 6.76 m long on 3.96 m between its axles,
  the Gen 6.12 on 3.60. The models of the cars you own are loaded as you
  come to own them (`Garage`), so that the one tapped is there at once.
- **The rarer, the faster** (`assets/ui.ron`, `car.speed` and
  `car.pickup`, each rarity's share of the file's numbers; `Car::of`):
  the top speeds (cruise, boost and reverse) by `speed`, Rare 0.7, Epic
  0.9, Legendary 1.05, Mythic 1.15, Transcendent 1.3, and how quickly it
  gets there (both accelerations) by `pickup`, 0.6, 0.85, 1.05, 1.2,
  1.4; braking and steering as they were. Common and Uncommon, which no
  car is, a little under Rare. **My numbers**, with the file's own as
  they were, 1.0, between Epic and Legendary, as he put it. **So the red
  sports car, Mythic on his list, goes 1.15 times as fast as it did**
  (cruise 17.25 m/s, boost 34.5) and gets there 1.2 times as quickly; the
  Yang boosts at 39 m/s, under the 40 a test holds the file to
  (`DRIVEN_TOP_SPEED`, the server letting a body go 52). Measured on
  the desktop from a standstill, W held a second: the Yang 15.1 m, the
  Gen 7.5.
- **Everyone else in your channel sees the car you are in**: getting in,
  the device says which (`Ask::Car`, before `Ask::Drive`), and a device
  that has said it knows the cars (`Ask::Cars`, as it comes online) is
  told which car each driver is in (`Tell::Cars`, `players::Garaging`)
  whenever that changes, and draws each in it (`TheirCars`,
  `their_cars`, which makes a car again when its driver changes cars).
  All three at the end of what is said: **protocol 25 still**. An app
  before APK 55 says nothing of it and is seen in the red sports car, and
  sees everyone in it. The server lets you drive only a car you own
  (`Body::car`, the red sports car for an app that says none).
- **Checked**: the unit tests (every car one of the bag's with a model
  and a 256 square picture; every model four wheels, two ahead, its front
  Blender's, 5 to 7.2 m long; the rarer the faster; the fastest under the
  server's limit); in the desktop build, hidden: into the Yang and the Gen
  from the bag, each drawn from overhead in its own model, out by the
  door and back in by C; **two copies against a server on this PC**, one
  buying a Gen from the server and driving it and then the red sports
  car, the other drawing it in `cars/gen.glb` and then `car1.glb`. The
  server deployed with it (16:43 UTC, 2026-11-24). **Not checked**: a
  phone (APK 55 built, not installed); two real devices on the VM.
- **The pack as downloaded and its previews stay out of git**
  (`.gitignore`, mine): the repository is public, and the pack's licence
  ("You may modify the assets and integrate them into larger works. You
  may not redistribute, resell, or repackage the assets (or minor
  modifications of them) as standalone content.") lets its cars be built
  into the game, not handed on as they came. The game's 23 cars and
  their pictures are committed, as `car1.glb` always was; the pack and
  its previews are on this PC alone, and `blender/scale_pack_cars.py` and
  `car_pictures.py` need them to run again.

## Twenty-three cars the size of the game's (2026-11-24)

Hajun: "go through each car in assets/cars/lowpoly_cars_premium and i need
you to resize each car to the same size as the car i have ingame and
export each as its own glb so that i can use it in game. the car i have is
a repeat of the car 'italia' in the file probably. so scale each car by
the same amount so that it is same size as how i scaled the italia car
already".

- **The game's car is the pack's `italia`, 1.25 times as big.**
  `assets/car1.glb` has the pack's node and mesh names (`italia`,
  `wheels.022`, `Cube.072`), its 2,258 triangles, its four materials and
  its palette picture, and its box is the pack's `GLTF/italia.glb`'s times
  1.25 on every axis about the middle of the world, to the fourth
  decimal, with every part's place written into its points ("Apply All
  Transforms": no node of `car1.glb` has a place of its own). The pack is
  "Low Poly Cars" by Cosmo: 23 cars, each as `.fbx`, `.obj` and `.glb`,
  and all of them in one `.blend`. Its licence lets them be changed and
  used in a game, and not handed on as they are (`License.txt`).
- **What there is now**: `assets/cars/<name>.glb`, 23 of them, 4 MB in
  all: armor, chiron, cilo, coupe, fenyr, gen, ghini, imola, italia, jeep,
  kamaro, lamb, mobil, police, poly, ponche, rally, sedan, sportrs, suv,
  tronco, van, yang. Each is the pack's own `.glb` made 1.25 times as big
  about the middle of the world with every part's place written in, as
  `car1.glb` is; `cars/italia.glb` is `car1.glb` again (the same nodes,
  materials and picture, its points within a millionth of a metre).
  **Nothing loads them yet**: the game's one car is still `car1.glb`
  (`drive::MODEL`).
- **Made in the files themselves, not through Blender**
  (`blender/scale_pack_cars.py`, kept, run from the repository's root;
  needs numpy). Through Blender was tried first, as Hajun made `car1.glb`,
  and for `italia` it gives `car1.glb` but for float rounding; but
  Blender's importer makes two materials of one wherever only some of a
  car's parts carry colours on their corners (`metallic` and
  `metallic.001`, in seven of the cars) and gives a part that has no
  material one called `DefaultMaterial` (in three). Paint goes by a material's name
  (`docs/bag.md`). In the file, the materials, pictures, normals, UVs and
  triangles are the pack's to the byte.
- **Three things besides the size, each because the game needs it**
  (mine):
  - **Wheels by name.** A wheel is a part with "wheel" in its name
    (`car::is_wheel`). The pack calls tronco's `Cube.001`... and yang's
    `Cylinder.001`...: both have theirs as `wheels.001` to `.004`. Without
    wheels a car has no axles to steer by.
  - **No colours on the corners.** Ten of the cars carry `COLOR_0` (some
    `_1`, `_2`) that no material of the pack's uses; the game multiplies
    the first into the picture, and on yang it is black over part of the
    body. Left out of all of them.
  - **Tronco's tyres.** Their knobs are loose pieces of their own, sixteen
    to a wheel, and the game takes a wheel's pieces in the order their
    triangles come, each to the first lot whose middle it is near
    (`car::split_wheels`, `gather`): with the knobs before the tyre it
    counted 22 wheels, 4.29 m between the axles. Its wheels' triangles are
    in another order, biggest piece first: four wheels, 3.77 m. The same
    triangles. (`gather` taking the biggest first would mend it for any
    model; not done, being the game's code and no build wanted.)
- **Left as the pack has them**: five cars have one small part with no
  material (cilo, mobil, ponche and yang a thin strip across the car a
  metre up, 24 triangles; poly a part 2 m long over its back, 44), which
  loads near black in the game;
  tronco's wheels stand 7 cm lower than its origin, yang's 3 and sedan's
  2, which the game stands a car by (`Shape::lowest`); the heavier ones
  are tronco 5,084 triangles, yang 4,452, ponche 3,614 and cilo 3,542,
  where the rest are 1,900 to 3,000.
- **Checked**: each file against its source (its box 1.25 times the
  source's on every axis, the same triangles, materials and picture, four
  wheels, no place left on a node, every accessor and view read and in
  its place); every one opened in Blender and all 23 rendered from above
  beside `car1.glb`, all facing the one way, Blender's front; and **each
  loaded by the game**, the desktop build already on disk run hidden with
  the car put in `car1.glb`'s place in a scratch copy of `assets/`
  (`BEVY_ASSET_ROOT`), for what `drive::read_my_car` logs: no error or
  warning from any, four wheels each, and its length, width and axles as
  the table has them (italia's line the same as `car1.glb`'s: 4 wheels,
  3.83 m, 6.54 m, 3.13 m). **Not driven, and not seen drawn by the game**:
  that takes the game loading them, which is to come. Not on a phone.

  | car | long | wide | high | axles | | car | long | wide | high | axles |
  |---|---|---|---|---|---|---|---|---|---|---|
  | armor | 6.44 | 3.09 | 2.46 | 3.97 | | mobil | 6.68 | 2.71 | 1.88 | 4.03 |
  | chiron | 6.14 | 2.94 | 1.65 | 3.68 | | police | 7.15 | 2.81 | 2.09 | 3.93 |
  | cilo | 6.76 | 3.18 | 1.88 | 3.83 | | poly | 6.66 | 2.94 | 2.12 | 4.30 |
  | coupe | 6.42 | 2.94 | 2.18 | 3.90 | | ponche | 6.89 | 2.91 | 1.97 | 4.04 |
  | fenyr | 6.10 | 2.78 | 1.63 | 3.62 | | rally | 5.02 | 2.47 | 2.03 | 3.20 |
  | gen | 6.12 | 2.68 | 1.82 | 3.60 | | sedan | 6.26 | 2.81 | 1.96 | 3.73 |
  | ghini | 5.99 | 2.46 | 1.72 | 3.59 | | sportrs | 5.84 | 2.51 | 1.48 | 3.40 |
  | imola | 6.43 | 2.79 | 1.60 | 3.84 | | suv | 6.10 | 2.88 | 2.35 | 3.64 |
  | italia | 6.54 | 3.13 | 1.68 | 3.83 | | tronco | 6.24 | 2.83 | 2.67 | 3.77 |
  | jeep | 5.57 | 2.85 | 2.54 | 3.35 | | van | 6.23 | 2.65 | 2.45 | 3.78 |
  | kamaro | 6.09 | 2.51 | 1.70 | 3.63 | | yang | 6.76 | 3.03 | 1.83 | 3.96 |
  | lamb | 5.77 | 2.58 | 1.66 | 3.03 | | | | | | |

- **The pack itself stays out of the APK** (`<dir>lowpoly_cars_premium`
  in `assets-left-out.txt`, mine: 15 MB the game reads nothing of); the
  23 cars go in, 4 MB, used or not. Nothing is committed: the pack is
  not to be handed on as it is, so whether its folder goes into the
  repository is Hajun's to say.
- **When they are put in the game**, what is there to mind: the car's
  numbers in `ui.ron` (`car`: `end_radius`, `end_back`, the turning) were
  set by italia, and a car's shape is read off its model as it spawns
  (`Shape`), so a shorter or longer one drives by its own axles; the
  server knows a car only as "driving" (`Ask::Drive`), so which car
  someone drives would be something new to say; and each wants a picture
  for the bag, which the pack's `previews/` have.

## The car is in your bag, and a door gets you out of it

2026-11-22, with the bag (`docs/bag.md`). Hajun: "for the vehicle section
in ur inventory, u tap your car and u go in to the car riding mode, and
when ur in the car riding mode, a new ui button around left side center of
your screen that is like a leave door icon and u press that to get off ur
car."

- **The face button no longer puts you in the car**: it is the bag
  (`docs/town-hud.md`). Your car is a thing in the bag
  (`roundtown_net::bag::CAR`, "Red Sports Car", Mythic), which everyone
  begins with one of; a tap on it there shuts the window and puts you in
  it (`drive::CarPressed`, as the face did). The door half way down the
  left edge, there while you drive, gets you out (`hud::ExitButton`). C on
  desktop does both, as it did.
- **Only with one in your bag** (`drive::toggle`, `Bag::has_car`): sold,
  there is no getting in; sold from under you, you are out. The server
  takes `Ask::Drive(true)` only from someone who owns one
  (`players::hear`), which every account does that has not sold it, an app
  from before among them.
- **A tap from the car picks nothing up** off your plot
  (`stand::hands_off_in_the_car`, `build::untappable_from_inside`).
- Everything else of the car is as it was: how it drives, its numbers in
  `ui.ron`, what everyone else sees.
- **Checked**: the hidden desktop build (into it from the bag, the door,
  out; the bag put away meanwhile; a tap on your house from the car), and
  unit tests of the two buttons. **Not on a phone.**

## Everyone else sees the car you drive

Since 2026-11-21 (Hajun, having tried the town with someone else in it: "it seems
like only your sign shows, and you dont see other player's signs. also the
car only shows to yourself, not to other players. fix both, but no need to
rebuild apk or cargo run again"). Until then "Nothing of it goes over the
network", under "The car you drive" below, was so: everyone else saw your
body go where the car went, legs walking. The signs are in `docs/land.md`,
and how the server tells a channel of itself in `docs/online.md`.

- **All that is sent is that you are in the car, or out of it**
  (`roundtown_net::Ask::Drive(bool)`): as you get in or out (`drive::toggle`,
  every way out of it, being sent to another island too), and on coming
  online in it (`say_so_on_coming_online`). The server keeps it on your body
  (`Body::driving`, in the town alone; put out of it as it puts you in any
  room that is not the town) and tells your channel
  (`Tell::Channel`, `Seated::driving`). Your body is sent as it always
  was, where the car is and facing the way it faces.
- **Whoever is said to be in theirs is drawn as the car where their body
  is** (`drive::their_cars`, after the bodies are put where they are this
  frame): a `car1.glb` of their own (`TheirCar`), facing the way their body
  faces, its wheels rolled as far as it has gone along its nose, backwards
  when it backs; and their body is not drawn (`drive::InCar`, which
  `island::show_where_i_am` goes by). Their name stays over it. The car goes
  and the body is back as they get out, go elsewhere or leave. Nothing is
  written on a frame nothing moved in, and nothing is looked at while
  nobody in the channel is in a car.
- **My calls.** The front wheels are not turned: how it steers is not sent.
  Their car is in nobody's way, as their body never was (players walk
  through each other). The car is drawn for your channel of the town only,
  where the car is to be had.
- **A fast car was being snapped from place to place, and is not now**
  (`net::leaps`, my call, and not asked for). A body shown more than 3 m
  from where its last update had it was taken to have been put there
  (`LEAP`: "further than anyone runs between two" updates), its track
  begun again: drawn at once at the new place and held there. The car
  boosts at 30 m/s by `ui.ron`, 2 m between two of the server's fifteen
  updates a second, and whenever one of the driver's own fifteen missed a
  tick and two came in the next, that was 4 m. A leap is now further than
  3 m and further than the fastest the server lets a body go would have
  taken it in the time between the two (`roundtown_net::cars::MOST_SPEED`,
  52 m/s, which is the server's own `MOST_SPEED` moved to `shared/`),
  counting three updates' time at the most: 3.5 m after one update, 6.9
  after two, 10.4 after any longer. Anything put further than that is put
  there as before (an arrival, a respawn). Measured on this PC, the same
  scripted drive watched by a second copy, frame by frame: by the old rule
  three frames in which the car went 1.1, 4.3 and 6.0 m, each with fifteen
  frames standing still beside it; by the new none, the longest step of any
  frame 0.53 m.
- **Protocol 24 still**, and the APKs out play on: the two new things asked
  are at the end of `Ask`, which keeps replicon's hash, and a server from
  before drops what it cannot read. **An app from before (APK 44 and
  older) sees what it saw**, the body alone, and sends nothing of its own
  car, so nobody sees a car for it. Hajun asked for no APK.
- **Checked.** Unit tests (`drive::whoever_the_server_says_is_in_their_car_
  is_drawn_as_it`, `net::a_car_at_its_fastest_is_going_there_and_a_body_put_
  somewhere_is_not`, the server's two of the channel). Two hidden copies of
  the desktop build against a server on this PC: the second got into its
  car and the first saw one car where it stood, its body gone and its name
  over the car (a picture, looked at); drove off, turned, boosted and backed
  away, and the car the first saw went the same way, nose first forward
  (about 16 m/s) and tail first backing (about 30 m/s), and stopped where the driver's
  own copy said it stood, to the centimetre; out of it, the car was gone
  and the body back. The VM after the deploy: this PC's account into the
  car and out, the journal clean.
- **Not checked.** On a phone. Over a real network, where updates come
  less evenly than on one PC. Two real accounts on the VM.

## The town's buses go three quarters as fast

Since 2026-11-21 (Hajun: "also decrease the bus speed to 75% for the main
lobby donnbgeurami town buses").

- **`roundtown_net::cars::TOP_SPEED` is 5.25, from 7**, and everything of
  the town's buses' speed goes by it: 5.25 m/s on the roads in the middle,
  and twice that, 10.5 from 14, on the open road round the edge
  (`roads::OPEN_ROAD`, unchanged). So "7 m/s, as fast as a run" and "14
  m/s", under "The town's buses" below, are how it was. A walk is 7: a bus
  in the middle of the town is now slower than you are.
- **What does not go by it is as it was** (my reading of "speed"): how hard
  it takes a bend (2.5 m/s² sideways: a bend it took at 4.7 m/s it still
  does), how fast it gains and loses speed, how long it waits at a
  crossing.
- **Bridge Wars' buses are not touched**: 14.2 m/s
  (`bridge_wars::BUS_SPEED`). Its test said "twice the town's" by the
  constant, and says 14 now, with the town's own beside it.
- **Each device works out where the buses are** from that number and the
  town's clock, and it is compiled in. **An app built before (APK 44 and
  older) has them at the old speed**, so until the next APK a phone and
  this PC have the buses in different places, and someone riding one is
  drawn, by a device of the other kind, on the bus where that device has
  it. The server has no buses of the town's: it only bounds how fast a
  rider can be taken (`MOST_RIDE`, 58.8 m/s now, ample for either), and
  was deployed with the rest that day.
- **Checked.** Unit tests (the town's real route reaches 10.5 m/s on the
  open road and no more, `roads`; a bus by the clock is never faster,
  `car`). The desktop build, hidden and offline, each of the four buses'
  speed taken every half second for 45 s: 10.5 m/s at the most on the open
  road, 5.25 on the roads in the middle, 4.6 to 4.7 round the bends,
  standing at its stops. **Not checked**: on a phone.

## Two more of the bus drive round Bridge Wars' map, and run people over

Since 2026-11-16 (Hajun: "in the bridge wars minigame map, i want 2 buses to
go 2x normal speed around the road. and when a person is standing in front of
the moving bus, the bus 'squishes' that person"). All of it, with what was
and was not checked, is the first entry of `docs/bridge-wars.md`; what it is
to the cars is this:

- **They are cars like the town's** (`src/car.rs`): the same model,
  `mybuilds/bus.glb` (`car::ARENA_BUS`), read into a `Hull` and stood on,
  bumped into and ridden as the town's are, their wheels turned the same,
  numbered 4 and 5 after the town's four
  (`roundtown_net::bridge_wars::FIRST_BUS`), on `Venue::Arena`. So "Bridge
  Wars' map has none", under "The town's buses" below, is how it was until
  then.
- **Where they go is not read off a road** (`car::Lapping`, `car::drive`):
  it is a ring by the clock, `roundtown_net::bridge_wars::Bus::at`, which the
  server has too, having no map and needing to know where a bus's front is.
  The ring is the lane `roads` itself puts a bus on in that map (a test,
  `bridge_wars_bus_is_as_the_rules_have_it_and_all_of_it_on_the_road_all_the_way_round`,
  holds the two together, the rules' length and width to the model, and
  every part of the bus to the road all the way round): the outside lane of
  the outer half of the ring round the pond, 67.87 m out, anticlockwise.
  14.2 m/s, a lap in 30 s, never slowing nor stopping. `RT_CAR_AT` does not
  stop them. They are moved only while you are on that map.
- **A place on one is a place on a car numbered 4 or 5** (`Spot::aboard`),
  as on the town's; the server turns it into a place in the world by the
  same clock (`Bus::carries`, `server/src/arena.rs`'s `stands`), which it
  cannot do for the town's.
- **Their front runs over whoever it comes to** (`arena::squash`); the
  town's buses still scoop up whoever stands in their way, and run nobody
  over.

## The car's gun is turned off

Since 2026-11-15 (`drive::GUN`, false). The night before, the gift went
from the town's buttons (`hud::GIFT`; "too many lobby ui buttons"), and the
gift, held in the car, was the gun: that left it G on desktop and nothing on
a phone. Told so, Hajun: "ye u can remove the car's gun feature. no need
for rebuild or repush". Turned off, not taken out, as "remove" has meant
before: with the word false the gun's two systems (`drive::shoot`, `fly`)
are not run at all, so neither G nor the gift, were it put back, fires
anything; the gun, its bullets, their four numbers in `assets/ui.ron`
(`car.bullet_*`, which do nothing now) and their two tests are all still
there, and the word set true puts it back as it was ("The car you drive",
below, has it as it was made). **Not in APK 32**, which was built an hour
before and has the gun on G for a keyboard and no button for it; **APK 33
has it off**, built two hours on with the rest of that night's work, at
"build apk and push". Checked: it builds, and the game's tests pass; not
run by hand.

## The town's buses

(For the day of 2026-11-07 the town was the PvP map, whose only roads are
the two halves of the ring round the pond: the buses went round the outer
half, which `roads::network` makes one stretch of a ring nothing comes
into, from a join at its first point back to it, with its own join, never
one place with another's; the two halves' first points are 15 m apart on
one axis, and as one place the bus crossed between them, a figure of
eight. A test keeps it so on that map,
`in_the_pvp_town_the_buses_go_round_the_ring_round_the_pond_and_nowhere_else`,
though no bus drives it now: the buses are the town's, `car`, and Bridge
Wars' map has none.)

Four buses drive round the town's roads by themselves, one behind the other
round the same loop, a quarter of it apart (two, half apart, until
2026-11-01: Hajun, "4 buses in the map rather than 2"), and anyone can get
on any of them and ride it. The cars
came first (Hajun, 2026-10-23: "the car that automatically goes around in
the circlemap1 ... it goes on every part of the road ... both lane 1 and
lane 2"; "dont hardcode the moving logic", as the model is to get seats
and windows; and later that day "put both car and car2 on the road at
different points on the same path"); on 2026-10-24 Hajun had them swapped
for buses ("remove the car and car2 from the circlemap and put 2 bus
instead"). All are their bus, `assets/mybuilds/bus.glb`. **`car::CARS` is
the cars, and each goes by its place in it**, 0 to 3: four of the bus. The
code still calls them cars (`src/car.rs`, `src/roads.rs`, `Spot::aboard`,
`RT_CAR_AT`). The first car, `car.glb`, a red slab with its seats sunk into
it, and the Roadster, `car2.glb`, are still in `assets/mybuilds/` and left
out of the APK (`assets-left-out.txt`); the APK test keeps whatever is in
`CARS` in. Every device online has to have the same cars in the same order,
as a rider is sent as a place on one, by its number. Neither is sold in the
shop. Nothing about the buses is in the code but their speeds: their shape
is their model's, and their way round is the town's roads.

- **The bus** is 12.5 m long, 3.7 m wide (wider than a real bus, 2.55 m)
  and 3.3 m to its roof, 4.1 m with what stands on it: a red coach with a
  windscreen and headlights at the front, windows down both sides, and two
  doorways on its right, the kerb side, each with a step, into a hollow
  inside whose floor is 0.45 to 0.49 m over the road, just under a step
  (0.495), so that you walk in. Its body is one object, `Cube`, a box made
  a shell by a Solidify modifier, its sides about 5 cm thick, and its four
  wheels another, `wheels`, one wheel and a Mirror and an Array. **Since
  Hajun's save of 2026-10-25 every modifier is applied in `bus.blend`**,
  so an export with the defaults has all of it. That night Hajun raised the
  body 0.1 m (its floor was 0.33 m over the road, its sides 1.5 cm thick),
  and three exports came without the Solidify, the first with one wheel
  too: with no Solidify the bus is one surface facing out, its floor facing
  down, nothing stands in it and the bus tests fail. **Its roof is
  two faces 1.6 cm apart**, the top facing up and the ceiling under it
  facing down, and it needs both: later that night the ceiling was deleted,
  and the inside of the bus counted as solid, shoving anyone in it out
  through a doorway; then the top was flipped to face down, and what landed
  on the roof fell through it. Hajun's save of 01:44 is their 01:11 one
  again, which passes every test. Run `cargo test --lib` after exporting it.
- **Fixed in `bus.blend` on 2026-10-24** (my doing, at the swap): Hajun
  modelled it facing Blender's +X, so the game would have driven it
  backwards. It was turned a quarter round about the origin to face -Y,
  the front every model faces, its reference pictures with it; its wheel
  object, `Cylinder`, was named `wheels`, which the game turns; and it was
  exported with Apply Modifiers, as Hajun's export of that day had one
  wheel (3,556 triangles with all four). Nothing else in the file changed,
  and its `.blend1` is Hajun's save from before. Should a modifier come back
  on it, export it with Apply Modifiers ticked, or the game gets one wheel
  again.
- **A bus is the shape of its model**, every triangle of it, read once it
  has spawned (`car::Hull`) and moved about with it as an island of its own:
  bodies stand on it and bump into it as they do the island (`Deck`,
  `Ground` in `src/lib.rs`). **Each object in Blender is one solid, all its
  materials together**: the glTF loader makes a mesh of each material, and
  the first car's red alone, without the dark grey of its seats, was a box
  with no top over them, which `Island::blocked` took for the inside of
  something and shoved everyone out of. Keep each solid a closed shell, as
  anywhere. **The bus's walls are a few centimetres thick, and still keep
  you in and out** (`keep_off_deck_walls`, since 2026-10-24): the lattice that keeps
  bodies out of walls only stops what is 0.25 m thick or more ("The islands
  are Blender models"), and you walked out of the bus through its side, and
  in the same way (Hajun: "i think its cuz the bus's walls are rly thin").
  So a body walking on or near a car has its middle, as wide as it is, at
  waist to head height, swept against every triangle of the car in the
  car's own space, and slides along what it meets, the bus's sides, front
  and back being square to its two ways across the ground. Its doorways,
  about 1.2 m wide on both sides, near the front and in the middle, are the
  way in and out, a step up from the road onto its floor; thickening the
  walls to the lattice's 0.25 m would have left them too narrow for a body
  0.9 m across. Only a body's own walking is swept: standing in the bus's
  way, it scoops you up onto its floor rather than shoving you aside, as
  the cars did with their sides over a step high, and an AI it drives into
  is scooped up the same, and rides until it walks to a doorway. Checked
  on the model in a test that fails without the sweep
  (`the_bus_s_thin_walls_keep_you_in_and_out_but_its_doorways_let_you_through`);
  not yet tried by hand.
- **Its front is along its longer side**, toward Blender's -Y, Blender's
  front, as the bus and the Roadster face and every other model does, or
  toward -X, as the first car's hood is (`car::front`). Its wheels' bottoms
  stand on the road.
- **Its wheels turn**: every part of an object with `wheel` in its name,
  but a steering wheel (`car::is_wheel`), is broken into its loose pieces,
  those about one middle taken as one wheel, and each turned about its own
  middle as far as the bus has gone over its radius (`split_wheels`,
  `turn_wheels`). The wheels as modelled are hidden, and copies of them,
  one to each, turn.
- **Its front wheels keep to the middle of its lane, and its back wheels
  follow them as a car's do** (`roads::trailing`, since 2026-10-30): each
  step the front ones take, the back ones are pulled after them along the
  way the bus faces, and never sideways, so that round a bend they keep
  inside it, and the bus turns about them as a bus does. Its body faces from
  its back wheels to its front ones (`roads::Footprint`, `Route::on_wheels`,
  `car::place_at`); the loop holds where its back wheels are as its front
  ones pass each point, worked out going round it twice. The bus's front
  wheels are 3.8 m ahead of its middle and its back ones 2.8 m behind
  (`axles`, read off where its wheels are). From 2026-10-24 to 2026-10-30
  both keep to the line, as a train's to its rails, and round a tight bend
  the bus slid sideways, up to 17°; Hajun, 2026-10-30, asked for "wide turns
  in tight corner so the turning animation is not weird this time". Before
  that a car turned about its middle.
- **The way round is read off the town** (`roads`): a road is where the top
  of the town is `road`, its middle the dashes painted down it in
  `roadwhite` (`roads::ROAD`, `MARKING`). A dash is a line, no wider than a
  metre: the stripes of the new town's crossings, 1.6 m wide and lying along
  the road like dashes, two of them on the very middle of the ring round the
  pond, are not (`WIDEST_DASH`). Each dash in line with the next, up to 9
  dash lengths on (`GAP`: the ring's dashes stop 12 m either side of each
  crossing), makes a road's middle, round or open, and a gap in it is filled
  round the circle its dashes are on (`roads::bridge`): across a crossing
  the line through the dashes alone sagged 0.4 m. An open middle runs on
  past its last dash for as long as there is road (`ACROSS`, 40 m), across
  any road it meets to the furthest it reaches: the new town's straight
  roads run across the outer half of the ring round the pond, through the
  gap in the strip of grass between its halves, to the inner half. Ends
  that run off the road beside each other round an island meet round it, a
  **roundabout** (`roads::roundabout`: the island's edge felt for all the way
  round and a circle drawn through it, and the road round it as far out as
  it goes in a quarter of the ways round): the new town's four, round
  islands 9.1 m across from their middles, the road round them 8 m wide (6
  m in the town's first version). Each road that runs into one goes on to
  the middle of its island round the bend it is on (`roads::on_to`): the
  road round the edge of the town stops its dashes 23 m short of each
  roundabout's middle since the roundabouts grew, and a straight line on
  from its last dash turned 3.4° off its 194 m bend there, which the bus
  coming onto the roundabout took as a kink, 5.75 m round.
  Joins nearer each other than 20 m are one place (`ONE_PLACE`): the ring's
  two halves meet the straight roads 15 m apart, and turns there go from the
  one half to the other. Each road is as wide as the road is either side of
  its middle at its dashes, and roads are cut into stretches where they
  join. Round Town is 16 stretches between 8 joins: the ring's two halves, 4
  stretches each, the 4 straight roads and the road round the edge of the
  town, 4 stretches between its roundabouts. Repaint or move the roads in
  Blender and the buses drive the new ones; a road with no dashes down it is
  not one to them.
- **A road's dashes are evened out before its middle is drawn through
  them** (`roads::even_out`). Round the old town's rings every other one of
  Hajun's dashes was a few centimetres in from the rest, and a line through
  every dash wove in and out by as much: the car on it turned out and in,
  back and forth, all the way round (Hajun, 2026-10-23: "it shouldnt rotate
  outward ever just constantly rotate inward bit by bit"). Each dash is
  moved halfway to the middle of the two either side of it, and back out by
  a little more (Taubin's smoothing), which takes out what goes from side to
  side from dash to dash and leaves a circle the circle it was. Round a ring
  a bus turns one way (a test keeps it so, over a metre and a half at a
  time: the lanes are drawn through points a metre apart and wave by a
  millimetre). A turn leaves and joins a lane along the bend there
  (`heading_at`).
- **They keep to the right**, as Korea drives: two lanes to a stretch, one
  each way, each halfway out from the middle to its edge (on the new town's
  12 m roads, 3 m out). Every turn at every join is worked out first
  (`Route::read`), and the loop drives **every lane the bus can get onto and
  off gently, from and to lanes it can**: of the lanes it can go round from
  any to any other turning gently, the most road (`round_together`), each
  once if that makes one loop (`roads::plan`), never back the way it came
  but at a dead end. In the new town that is every lane but the inner half
  of the ring's, clockwise: the bus would get onto it and off it only
  turning right through a gap in the strip of grass, which at the town's
  sharp corners and 12 m roads it does only swinging round on its back
  wheels. 28 lanes, 4,851 m, 633 s round, each once (the log says so as the
  town loads, with how far behind the first each bus goes and how long
  working it out took). It is worked out away from the frames
  (`car::Planning`, `AsyncComputeTaskPool`): about 0.8 s on the laptop in a
  debug build, which on a phone would have held up a frame for a second or
  more; the buses come onto the road once it is done.
- **Turning gently, swinging wide at a tight corner, all of a bus on the
  road where it can be, and its wheels where it cannot** (`roads::turning`).
  For the cars, Hajun, 2026-10-23: "when its turning a corner into the inner
  circle, it kind of almost steps onto the rock". Every turn is tried as the
  bus would go round it, its front wheels on the line and its back ones
  following, felt for the road every 0.25 m round its edge at every point
  along it, from the lane before, which brings its back wheels to where
  they would be, to the lane after (`LEAD_IN`, `LEAD_OUT`). At an ordinary
  join, round corners: arcs of 8.5 to 19.6 m between the lanes' lines
  (`fillets`, `ROUNDS`, only where they meet the lanes themselves), or from
  the middle of the road it leaves, or into the middle of the one it joins,
  moving across to its lane over 8 m (`CROSS_OVER`), as a bus turns wide;
  and curves from the room left at each lane's end, nearer the join, and up
  to 15 m further back (`corner_shapes`, `FURTHER`). At a roundabout, round
  its island keeping it on the left, as a roundabout is driven where cars
  keep to the right: off the lane round an arc to the right onto the road
  round the island, round it, and off round another arc to the right, each
  arc running on from the last along it (`round_shapes`, `merge`, `arc`),
  round at a few ways out from the island (`ROUND_AT`), on and off round
  arcs of a few sizes (`MERGES`). Of all of them, the first tried that keeps
  all of the bus 0.25 m inside the road's edge (`KERB`); failing that, the
  first that keeps its wheels so, or failing that on the road, its body
  swinging out over nothing higher than its underside (`UNDERSIDE`, 0.4 m:
  over a kerb or paving, and since the town's third version the strip of
  grass down the middle of the ring, 0.25 m high, but not a wall or a
  lamp); and failing even that, the one that takes the least of
  its wheels off it. **Where the first bends tighter than 10.4 m
  (`RELAXED`), the gentlest that does as well: at a tight corner the bus
  swings wide.** **Never a turn tighter than 8.5 m round (`TIGHTEST`, 1.3
  times how far apart its wheels are)**, if there is another that keeps its
  wheels on the road: its back wheels would swing round rather than roll.
  Round a roundabout only its wheels count, and they may run up onto the
  edge of the island by a metre (`APRON`), as a bus's do round a small
  roundabout. In Round Town all of it stays on the road round the
  roundabouts' islands, since Hajun made them bigger (8 m of road round an
  island 18 m across; with 6, its wheels ran up onto the island and its
  body swung out over the sea on the far side of each, by about a metre).
  Its wheels leave the road only coming onto a roundabout and off it: its
  back wheels cut the square corners where the roads meet the road round
  the island, by a metre at the most (0.85 m; 1.05 m with 6), and its body
  swings out over them, at the two on the edge of the town over the sea;
  never into anything taller than the paving (a test keeps it so,
  `round_town_s_buses_swing_into_nothing_and_never_meet`). A 12.5 m bus
  turning right off a 12 m road round a square corner cuts it: rounding
  those corners off in the town, as a real roundabout's are, is what would
  keep its wheels on. Round the ring round the pond and through its gaps it
  stays on the road. The route waits for both buses' models as well as the town's
  (`plan_the_way`) and is worked out for the longest, and a bus is on the
  town, drawn and met, only once the route has put it on the road
  (`drive`).
- **Their speed is worked out from how sharply the loop turns**: at most
  `roundtown_net::cars::TOP_SPEED`, 7 m/s, as fast as a run, so that you can
  keep up beside a bus and no more; no harder round a bend than 2.5 m/s²
  sideways; speeding up at 1.5 m/s² and slowing at 2.5. All my numbers.
  **On an open road, from one roundabout to the next, twice that**, 14 m/s
  (`roads::OPEN_ROAD`, `Lane::speed`; Hajun, 2026-10-30: "make the bus go
  faster when going around the outer circle (like 2x)"): in Round Town the
  road round its edge, and nowhere else. The server lets a rider off as far
  from where they got on as 18.2 m/s takes them (`MOST_RIDE`), so it needed
  no change. **And it stops short of every other crossing it comes to**, its
  front 1.5 m short, waits 3 s and goes on (`STOP_SHORT`, `PAUSE`,
  `Route::waits`; Hajun, the same day: "when in the inner circle, make it
  pause before some of the crosswalks and then go"): a crossing is read off
  the paint as stripes, pieces as wide all along as no line is, side by side
  (`crossings_painted`), and Round Town's are one at each corner of the ring
  round its pond, across both its halves, so the bus meets one on each of
  the 12 lanes of the ring it drives, and stops at 6. Seen in the desktop
  build the same day: 14.4 m/s on the road round the edge and no more than
  7.2 anywhere else, and standing 3 s, 10° to 14° short of a crossing's
  corner, on three lanes of the ring. The loop, its waits and all, is then
  made to take a whole number of seconds.
- **They go by the town's clock** (`place_at`, the seconds since 1970 into
  the loop, less how far behind the first a bus goes, `Route::behind`), as
  the fountain's jet does, and online the town's clock is the server's
  ("Playing online"), so every device has each in the same place, and
  nothing about them goes over the network but the time. Until 2026-10-24
  they went by each device's own clock, and on Hajun's two phones the cars
  were in different places. The loop being a whole number of seconds is
  what keeps devices from drifting apart over the years since 1970 on
  arithmetic that differs in its last digit. They never stop for anybody,
  as a device could not tell the others it had: only short of crossings,
  where they would on every device alike. **Each goes its share of the
  loop behind the one before**, a quarter with four buses, or as near it,
  a second at a time, as keeps every two a metre apart all the way round,
  where the loop crosses itself and passing each other (`Route::spread`),
  or failing that, out of each other: with two buses in the new town, 317
  s behind (half is 316.5), at which they never touched (checked every
  0.1 s round the loop in the test above, which checks every pair of
  however many there are).
  `RT_CAR_AT=<seconds>` stops both at one point of the loop, the first that
  far into it and the second 317 s behind, for trying things out. Where the
  loop starts goes by the order the town's paint is read in, which every
  device reads alike, but a test reading the file itself starts elsewhere.
- **Riding one**: standing on a bus, or in the air off it, a body is carried
  along with it, turning as it turns (`Riding`, `move_bodies`), until it
  comes down on anything else. So a jump on it comes down where it went up,
  and walking off it, you come down on the road with nothing carrying you
  on. Its floor is a step up from the road, and its roof, at 3.3 m, out of
  a jump's reach. **The camera comes round after it** (since 2026-11-01;
  until then nothing turned it but you, and the bus turned under you as the
  island does): riding one, once your fingers, or the mouse, have been off
  the camera for 1.5 s, it eases round behind the way the bus faces,
  standing still too, so that you look the way the bus goes without turning
  the camera yourself as it goes round ("The camera stands where you zoomed
  it").
- **A bus in the way does not fade** (since 2026-10-25, Hajun: "not on the
  bus"): nothing outside a house in House Builder does ("The camera stands
  where you zoomed it"), so riding one with the camera outside, or behind
  one from the camera, you are hidden. From 2026-10-24 it faded to three
  quarters of itself (Hajun, 2026-10-24: "the bus should become
  transparent just not that much as the other ones so slightly higher
  opacity but still transparent", and
  then of half, "increase the bus opacity slightly more";
  `see_through::BUS_SEEN`, 0.75, against a quarter for everything else,
  still in the code, unused, should the town's fading come back). It
  faded whole, wheels and glass with it, whichever part of it hid any of
  you, as a town object did. **Only a quarter, a
  half and three quarters come out smooth**: with alpha to coverage a pixel
  shows it in one, two or three of its four MSAA samples, and anything
  between a GPU makes up, if at all, by using more samples in some pixels
  than in those beside them. Seen the same day in the desktop build, the bus
  stopped by day with you behind it: at a half and at three quarters
  smooth, at 0.65 a checkerboard, neighbouring pixels 16 levels of red
  apart on average (up to 31). Not yet seen on a phone, whose GPU may not
  make up the steps between at all. From 2026-10-23, at Hajun's asking, the
  car never faded at all ("make it so that the car never become
  transparent even if camera blocks the player through the car"), and the
  bus took that over until the first of these.
- **Online, a rider is a place on their bus** (`Spot::aboard`, the bus's
  number): where you are goes to the server in the bus's own space, and
  standing still on it is standing still, sending nothing. Everyone else
  draws a rider where they were on the bus two updates ago, on the bus as
  it is now (`net::drawn`), so that a rider is never left behind it by the
  time an update takes. Getting on and off is eased over 0.25 s
  (`net::GETTING_ON`). The server checks moves on a bus as anywhere, in its
  space, takes a jump from one bus onto the other as getting on, and
  getting off, no further from where you got on than a bus could have
  taken you (`Pace`, `MOST_RIDE`, `cars::REACH` 15 m): it cannot tell where
  they are. Riding was checked with two copies on this PC and a server on it
  (2026-10-23, one car). **This is `PROTOCOL_VERSION` 4** since 2026-10-30
  (2 from 2026-10-23: riding; 3 from 2026-10-24: the town's clock, and a
  place on car 0 being a place on a bus; 4: the new town, where a place is
  somewhere else entirely, and its arrivals round the pond): an app from
  before it is told to update.
- **Not yet tried**: on a phone, or by hand, or riding the bus, nor the new
  town's way round by Hajun. Seen in the desktop build on 2026-10-30 from
  above: round the east roundabout's island and through a gap in the ring's
  strip of grass, smoothly, its back wheels inside its front ones; and on
  the town's second version, from above the north roundabout, a bus coming
  along the road round the edge of the town and taking the first way off
  it, toward the pond, on its right, its tail swinging over the corner
  there. Dropped
  anywhere over it, a body comes to rest on its roof
  (`a_body_dropped_onto_the_car_anywhere_stays_on_it`), and its wheels keep
  to its way round (`the_cars_stand_on_the_road_facing_the_way_they_go`).
  Seen in the desktop build on 2026-10-24, from beside the road by day and
  from above in two copies at once, in the same place in both. The cost is
  not measured: only bodies within a bus's reach of it test its triangles,
  its 3,604 (3,556 until 2026-10-25).

## The car you drive

Since 2026-11-05 (Hajun: "add this car1.glb model in the asset folder into
the game as a user spawnable. so for now, just make the emote button to be
a toggle on/off switch for car. when on, the player model disappears and u
are suddenly now a 'car'"), in `src/drive.rs`: press the face among the
buttons round the jump button, or C on desktop, and your body is gone and
you are Hajun's `car1.glb` (`drive::MODEL`; a red sports car 6.5 m long,
3.1 m wide, 3.84 m between its axles, 2,258 triangles, three textures),
where you stood and facing the way you faced; press it again and you are
on your feet where the car is. The face is lit while you are in it, as
the jump button is held, and the fist shows the jump button's arrow turned
down (`hud::repicture`).

**Every number of how it goes is in `assets/ui.ron`, under `car`**
(`ui::Car`, since 2026-11-06; above, "The screen's colours and words are
in `assets/ui.ron`"; Hajun: "put all the constants related to the car in
the ron file ... i want to modify the numbers by myself while playing on
pc"). The names below are the file's fields in lower case: `cruise`,
`boost`, `reverse`, `accel`, `boost_accel`, `brake`, `tightest`,
`easy_speed`, `steer_rate` and `full_lock_at` (in degrees, 286 a second
and 14.3, where the code had 5 rad/s and 0.25), `creep`, `overhead`,
`overhead_nearest`, `overhead_furthest`, `end_radius`, `end_back`,
`felt_low`, `felt_high` and `stopped_short`, read every frame, so a save
while driving changes the car at once. The values below are what the
file started with; whatever it says now is what the car does. A phone
drives by what the file said when its app was built. The constants of
2026-11-05 are gone from `src/drive.rs` and `src/lib.rs`.

- **The camera was fixed straight down over the car** until 2026-11-29,
  when it went behind it (at the top; turned off behind `drive::OVERHEAD`)
  (Hajun: "the camera
  gets fixed as top down (can still zoom in/out, but no auto follow
  rotate/direction/ no panning. its fixed just follow the car's plane
  position no rotation.)"): `OrbitCamera::overhead` tips it to straight
  down, `OVERHEAD`, 24 m, up, and from then on a finger or the mouse does
  not turn it, the stick does not bring it round, nor a double tap, nor a
  bus (`assist_camera`); it zooms between `OVERHEAD_NEAREST`, 7 m, and
  `OVERHEAD_FURTHEST`, 60, never into your eyes. The top of the screen
  stays the way it was looking along the ground as you got in, and the
  stick's up is that way (`camera_ahead`). Getting out, it goes back to
  exactly where you had turned and zoomed it (`OrbitCamera::back_to`),
  your eyes included.
- **It drives as a car does** (`Drive::go`): its front wheels steer and
  its back wheels follow them, at the radius the steering gives
  (`TIGHTEST`, 4.5 m round at the back wheels, up to `EASY_SPEED`, 8 m/s,
  and wider in proportion from there, 6.75 m cruising and 11.25 boosting),
  never on the spot. The roads are 12 m wide: a U-turn takes 12 m outside
  to outside, and the corners where the straight roads meet the ring are
  taken at cruising speed; boosting, a corner is taken wide (Hajun: "make
  the car turning angle so that it fits the map roads"). The stick says
  which way to go, across the screen, and how hard; the car steers toward
  it the shorter way round, all the way at `FULL_LOCK_AT`, 0.25 rad, off
  it, so that pushed behind the car it turns round in a circle (Hajun:
  "there is a pivot so when ur going forward and then u turn the joystick
  the other way, you will 'turn' like a real car in the closer direction").
  Let go, it brakes to a stop (`BRAKE`, 12 m/s²). Stopped against a wall
  with the stick pushed, it steers as if creeping at `CREEP`, 3 m/s, so
  that it comes round rather than standing with its wheels turned (the
  first version stood).
- **The fist held, or F, is the reverse** (`hud::Held`, held for as long
  as the finger that pressed it is down, wherever it slides): the car
  slows (`BRAKE`) and backs away as fast as it boosts (`REVERSE`, 40 m/s
  since 2026-11-06 with the boost, 20 until then,
  gaining `BOOST_ACCEL`), straight back with the stick let go or held
  where the nose points, and with the stick to one side its nose comes
  round toward the stick as it backs, the wheels turned the other way for
  the same stick, as a car reversing turns them, until it faces the stick
  and backs straight away from it. Since the evening of 2026-11-05 (Hajun:
  "when u press the reverse button without touching joystick, it should do
  a straight reverse backward. also the reverse button should accelerate
  backward same speed as boost ... when reversing, the direction of the
  joystick should be opposite ... it should just deaccellerate and then
  wheels start towards rotating the other way. so straight back. so its
  like real reverse"); for an hour it backed toward where the stick
  pointed at 6 m/s, so that held where you were driving it swung round
  instead of backing straight. **The jump button held, or Space, is the boost** (Hajun:
  "similar to rocket league's car boosting - it just makes ur car faster,
  but u dont need to press this to move it still goes when u just do the
  joystick"): `BOOST`, 40 m/s since 2026-11-06 (Hajun: "change the max
  speed to 40m/s", once the numbers were in the file; 20 until then), and
  the reverse with it, instead of `CRUISE`, 12 (a run and a bus
  are 7, a bus on the open road 14), gaining `BOOST_ACCEL`, 14 m/s², rather
  than `ACCEL`, 8, so about 3 s from standing to 40; and boost alone
  drives it straight on. At 40 the turning circle is 22.5 m
  (`tightest` times 40 over `easy_speed`), wider than a 12 m road: a
  corner at full boost is not to be had, which `easy_speed` or
  `tightest` in the file would change. No jump, no
  punch, and nobody to talk to from it (`talk::choose`). All the numbers
  but the model's are mine.
- **The car is your own body, moved by the car**: `drive::steer`, between
  `read_player_input` and `move_bodies`, writes your `Intent` with the
  car's move (`Intent::pace`, metres a second in place of a walk's, and
  `Intent::face`, the way the car faces, reversing too), so the body bumps
  into the island, the buses and everyone as you do, steps up what you
  step up (a kerb, the strip of grass), and, as an AI does, never goes
  down anything it could not drive back up, into the pond or off the edge
  of the town (`strands`); and after `move_bodies`, `drive::settle` stops
  it: stopped short by what the body met, it loses its speed, and its
  nose, going forward, or its tail, reversing, each felt as a circle 1.2 m
  across between 0.55 and 1.3 m over your feet (`END_RADIUS`, `FELT_LOW`,
  `FELT_HIGH`: over a kerb or a planter, under its roof), is kept out of
  anything taller as the body is kept out of walls (`resolve_walls`), the
  whole car moving back with it and losing its speed by how squarely it
  went in. Then `drive::place` puts the model at your feet, facing the way
  the car does, its wheels rolled as far as it has gone and the front ones
  turned as it steers (`car::hang_wheels`, which the buses' wheels go
  through too, with `Turns::front`). The body is hidden (`follow_camera`),
  and the car's model, with no `Venue`, is drawn wherever you are. Sent to
  another island, you are out of it. **Out of it, your legs are your own
  again**: `read_player_input` clears the pace and the facing every frame,
  and only `steer`, after it, writes them (since the evening of
  2026-11-07; Hajun: "if you leave the car u glitch": until then they
  stayed as the car last wrote them, so out of a moving car you walked at
  its speed facing its way, and out of one standing still you could not
  walk at all, its pace being 0). A test keeps it so
  (`out_of_the_car_your_legs_are_your_own_again`), and a scripted run
  drove, got out and walked at a walk's pace.
- **The gift button held, or G, is the gun** (`drive::shoot`, `drive::fly`,
  `hud::GunButton`, `hud::Held::gun`, since 2026-11-06; Hajun: "make the
  gift icon, while riding a car, so that it shoots small fast spherical
  bullets out of the front of the car while pressed at semifast intervals
  that disappear after a certain defined distance range from initial
  starting point"): in the car, held, it fires a bullet out of the car's
  nose as it goes down and then one every `bullet_every` seconds (0.12 as
  first written), each a ball of `bullet_radius` (0.12 m), a lit yellow,
  going `bullet_speed` (60 m/s) level the way the car faces, from the
  height the nose is felt at, and gone once `bullet_range` (40 m) from
  where it was fired; the four are in `assets/ui.ron`'s `car` with the
  rest, and `Car::check` refuses a `bullet_every` or `bullet_radius` of 0.
  A bullet hits nothing: no collider, no `Venue` (drawn wherever you are),
  nothing over the network, so nobody else sees it. Out of the car the
  gift takes a press and drops it, as before. Seen in the desktop build
  the same day.
- **Nothing of it goes over the network.** Online everyone else sees your
  body go where the car goes, legs walking; nobody sees the car. **The
  server lets every body go as fast as the car boosts**
  (`server/src/players.rs`, `MOST_SPEED`, `roundtown_net::cars::DRIVEN_TOP_SPEED`
  times 1.3: 52 m/s since 2026-11-06, 26 from 2026-11-05, a run times 1.3
  until then): nothing says a body is in a car, and a server from before
  puts a car faster than its limit back where it was, every second or so
  (`Tell::PutBack`). Deployed with each: the top speed of 40 on
  2026-11-06, the earlier binary kept on the VM as
  `roundtown-server.prev-2026-11-05`.
- Seen in the desktop build on 2026-11-05, scripted: from standing at the
  pond's edge with the stick behind, a U-turn in about 2 s and off across
  the paving at 12 m/s; a right turn at speed; boosted with the stick
  behind, a wide turn to 20 m/s; let go, a stop in 1.7 s; reversing (then
  at 6 m/s toward the stick; the reverse as it is now is unit-tested
  only); out again with the camera back. Stopped nose first
  against the pond's rim, the first version could not turn away (every
  move that left the nose in the rim was undone); the push-out and the
  creep are the fix, unit-tested only. Not yet on a phone.
