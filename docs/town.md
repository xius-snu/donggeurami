# The town: fountain, music, houses, objects, AIs, talking

> Moved out of `CLAUDE.md` on 2026-11-14, word for word, to keep that file
> short: `CLAUDE.md` has the rules and how things stand now; this is the full
> account of what was built, why, in whose words, what was tried, and what was
> and was not checked. Dated entries are newest first. Where the text says
> "above" or "below", or names another section in quotes, that section may be
> in another file here: the table in `CLAUDE.md` says which.

## Sunk at the end of a ride: no floating up in the pond (the morning of 2026-12-18)

Hajun, having ridden APK 110's (to the session at work on the map vote,
which passed it on): "also for the slide ending, rn the body floats up in
the pond at finish, dont make it float up. just stay sunk until animation
end."

**What it was.** Come down in the pond, a body lay on its floor, a metre
under, and then came up to lie in the water's top while it lay there:
three quarters of a metre, most of it in the first half second, its limbs
floating up with it. Both were mine, added with his longer lie (the entry
below, APK 110; in 111 and 112 too): he had asked for the lie, not for
the float.

**What it is.** A body stays where it came down, on the pond's floor,
until it gets up (`slide::AFLOAT`, off: `floats` gives nothing, and
`Lying::afloat` stays nothing). Its limbs no longer float up either: in
the pond a limb is held up by nine tenths of its weight (`limp::SINKS`;
`FLOATS`, one and a quarter, while its body floated), a little heavier
than the water it is in, as an arm or a leg is, so that it is left
behind, up, by a body going down through the water, and then sinks,
slowly, to lie on the floor by it. The lie is as long as it was
(`LIES_AFTER`, 1.5 s), you get up from the floor, as before, and every
other device draws you so too, by the same code: nothing sent has
changed. "Remove" being "turn off", the float is kept behind its switch,
with its test.

**Mine**: that the limbs sink rather than float, and by how much (`SINKS`
0.9); that the lie stays as long.

**Checked.** The game's unit tests, 879 (three of them this: a body in
the pond has its model where lying on any floor has it, all the while it
lies and a second more; sunk on the pond's floor no limb rises, and each
comes to lie on it; the float kept behind its switch is whole). The
desktop build (dev, 08:48), hidden and offline, the throwaway driver in
it and out again, a picture every 0.12 s from the trough's end until
after getting up, looked down into the pond at: the yellow slide four
times, once each of the four ways to lie; the red once, head first on
the back; the blue once, head first on the front, down the whirlpool's
hole. Every ride came down on the pond's floor (y -0.50) 0.33 to 0.39 s
after the trough's end, lay sunk and still in every picture from then,
its limbs by it, and got up where it lay 1.82 to 1.88 s after the end.
The iPhone's type-check passes. **Not checked**: from a second copy
looking on (one function lays every body, yours and theirs); on a phone.
No deploy: nothing of `shared/` or `server/` changed.

## A ride left to the water: limp limbs, a body the water turns and rocks, a start the stream carries, and a longer float at the end (2026-12-18)

Hajun, with APK 108 on his phone, from about 00:45, one after another:
"the arm flap animation in the start of the slide is unnecessary and looks
preanimated. remove that animation, just make it lie down and the water
should move them naturally, no need for the character to arm flap to try
to move forward."; "i dont want arm flapping back and forth during the
slide too, it looks sooo preanimated rather than a real simulation"; "also
leg flapp back and forth looks like baby whining or sth. not realistic";
"instead of trying to make the limb simulation manually, try to make the
physics/watereffect so that the limbs/body rotation/position naturally
move around more and vary more rather than trying to hardcode it"; "just
look at how waterpark simulator game does the simulation as reference. the
limbs are very free moving."; "also in the middle of the pond, there is a
invisible, immovable collision thing." (`docs/maps-and-collision.md`, at
its top); "if youre ever curious how to do it, use the laws of physics on
earth. and for the beginning part of the simulation, the player just gona
lie down, and the water slowly gona push him naturally without him having
to like get moving by himself, he just needs to lie down, and water should
start pushing him right away as soon as he lie down so it doesnt feel like
hes lying on solid ground but a moving water stream"; and "also make the
ending slightly longer so the player stays in rig mode(?) lying down
mode(?) after the landing a bit longer".

**What APK 108 did** (the entry below): a ride was worked out as it went,
but what made one ride differ from the next was thrown as it began and
then played: a start of two to four pushes along with the arms, one of
nine kinds of limbs, each a wave or a kick of its own, where to weave,
where to roll over, how fast to turn round the bowl. Keyed, and it looked
it.

**What it is now** (`src/slide.rs`, `src/slide/limp.rs`; nothing of
`shared/` or `server/` changed, no deploy of its own). **Nothing a rider
does is posed, and nothing of a ride is thrown ahead but how you lie
down.** All of APK 108's ride is kept behind one switch, off
(`slide::KEYED`: `Start`, `Limbs`, `Style::side`, `Thrown::of`,
`Ride::keyed`), and each ride and each body lying carries which it is, so
that the tests of both run.

- **The body** (`Ride::left_to_the_water`): each frame it is moved by what
  moves a body lying in a trough of running water. Along: the slope's
  pull, the stream carrying whoever goes slower than it (`STREAM`), the
  water's push at speed (`PUSH`, his of the night before), and drag, more
  lying across the trough than along it. Across: up the outer wall of a
  curve and back, pushed about by the water, and off a wall it comes up
  against. Off the floor where that falls away faster than it falls.
  Round: brought to lie along the trough by its walls, whichever end is
  nearer first, going on turning as it turned while the trough turns
  under it. Over: it lies flat, on its back or its front, is tripped
  sliding across the floor and where it meets a wall, and rocked. And the
  water is rough, in gusts and surges of each ride's own (`Ride::blow`),
  the rougher the faster it goes. All that is thrown as a ride begins is
  how you lie down (`Thrown::left_to_the_water`): head or feet first, on
  the front or the back (never as the ride before, as since APK 108),
  askew as you stood, and how hard its water pushes. By 200 rides of each
  slide (`rides_by_the_hundred`): turned right round on about one ride in
  six (14 to 18 in a hundred), rolled over on about one in fourteen (6 to
  8); a ride of the yellow slide 6.6 to 7.1 s, the red 10.6 to 11.5, the
  blue with its whirlpool 14.2 to 15.4; into a wall 3 to 9 times a ride;
  the red slide's rise come to at 21.8 to 23.0 m/s and topped at 9.8 to
  12.9.
- **The limbs** (`slide::limp`): each arm and each leg is two points, its
  middle joint and its end, hung from the shoulder or the hip the model
  has (`Skeleton`, read as the limbs are bound, `crate::bind_limbs`), a
  bone's length apart, and moved in the body's own frame, as a rider
  feels it, by its weight, which is Earth's (`WEIGHS` 9.8; his "use the
  laws of physics on earth"), by how its body is carried and turned
  (thrown to the outside of a curve, heavy through a dip, weightless as
  the body falls, left behind as it turns or rolls), by the water running
  past it in the film on the floor and holding it up in the pond, by the
  air, by a joint's friction and a limp limb's little tone; kept out of
  the floor, the way the floor faces, and out of the trunk and the head,
  a hip turning as far as a hip does and a knee bending back only.
  Nothing says what a limb does. Eight points a rider, moved twice a
  frame or so. How each bone is turned is worked out from its points and
  carried on from the frame before (`limp::carried`).
- **The start**: you lie down, over half a second, going at the pace you
  stepped in at, never still, and the stream carries you from that moment
  (`STREAM`, `STEPPED_IN`), slowly, a trough's top being all but level,
  until the drop takes you: two metres down after 1.4 to 2.0 s, four
  after 1.9 to 3.0. No pushing along. Lying down, the body holds its
  limbs as it stood and lets go of them over six tenths of a second once
  it is down (`LETS_GO`, `limp::HOLDS`): let go of from the first, its
  legs were flung up over it as its hips came down.
- **The end**: a second and a half lying where you came down
  (`LIES_AFTER`; 0.6 s in APK 108), and in the pond you come up to float
  in the water's top meanwhile, limbs afloat (`AFLOAT_UNDER`, `COMES_UP`),
  where you lay on its floor a metre under.
- **Everyone else's body** (`their_rides`): tipped and pitched as the
  floor under it is, eased as your own are, and its limbs limp by the
  same code, worked out on each device from how that body goes on its
  screen: as free as yours, and not yours to the point. Nothing new is
  sent.

**What was found on the way, each by rides played off the game's own code
frame by frame** (`limbs_by_the_ride`, a test to tune by: how fast each
bone turns, how often it swings back, how often it is jerked, the most it
turns in a frame; `RT_LIMBS_DUMP` writes each frame for a film strip). At
the first, with limbs moved in the world under the game's own pull of 22,
some bone of a rider was jerked 22 to 31 times a second down the yellow
slide, 85 to 96 the red and 81 to 88 the blue, and an arm swung back five
to eight times a second: a shiver. What took it out, in the order found:

- **Earth's weight, in the body's frame.** A limb that fell and swung by
  the game's 22 swung half as fast again as a limb does. Now it weighs
  9.8, and of however its body is carried it feels Earth's share of that
  (`FELT`), the turning taken as slow as the rest (`SLOWED`).
- **The line evened out.** A ride's line is a mark every quarter of a
  metre read off the model, and a body at twenty metres a second is a few
  millimetres off a smooth line here and there: nothing to see, and
  twenty metres a second squared to a limb. How the body is carried and
  turned is evened over 0.06 s for the limbs (`TAKEN_OVER`), and the
  trough's width and its lowest line are steadied from mark to mark
  (`WIDTH_EVEN`, `steadied`).
- **Out of a floor the way it faces**, not straight up: a limb thrown
  sideways against a wall was thrown up it faster than it came, fell back
  and was thrown again.
- **A trough's wall is part of its floor** (`limp::across`, `WALL_RISES`):
  a wall of its own, straight up, gave an arm between the body and the
  wall a slot a finger wide, and folded a leg in the air over a drop to
  fit between walls a metre under it.
- **Put right, not thrown** (`MOST_KICK`): what holds a limb together and
  out of things moves it and gives it little speed for it.
- **A body off the floor keeps the way it lies** (`TURNS_ALOFT`,
  `MOST_PITCHING`, `Slide::lies_at`), and lying down is by how high its
  middle is over the floor (`Ground::holds_up`): over the blue slide's
  two corkscrew drops the body was laid as the floor under it lay
  whatever it was off it by, tipped a radian and back in a quarter of a
  second.
- **A bone's twist is carried on** (`limp::carried`): the least turn from
  its rest spins a bone right round about its own length as it passes
  straight away from how it rests, which for an arm is up over the head,
  where arms trail.
- **A whirlpool's floor is under the body as the body lies**
  (`Slide::ground`), **and a rider comes onto its line from where they
  were across the trough** (`EASES_ONTO`, `Ride::under`): they were put
  on the line in the frame they left the trough, up to a third of a
  metre sideways, and the wall tipped under them twice as fast as a body
  is tipped; an arm turned up to a radian and two thirds in that frame.
- **A body lies on its floor, not in it** (`Ride::lift`): coming down
  after a drop steeper than the floor, its lower end is on the floor and
  its middle comes down as it is turned flat.

**As it stands**, eight rides of each slide at sixty frames a second: on
the slide some bone of a rider is jerked 0.2 to 2.3 times a second on the
yellow, 2.9 to 7.0 on the red, 3.9 to 6.6 on the blue; upper arms turn at
1.9 to 3.5 radians a second and legs at 0.7 to 2.4; at the start nothing
is jerked and arms turn at about one; no frame of the yellow slide's has a
bone turn half a radian, one of the red's, twelve of the blue's, at the
landings after its drops, which are impacts. An arm under a body that
rolls back onto it is still put out from under it in a frame or two (one
ride of the blue's eight; and in the game on one of its eight, at the
whirlpool's entry, as the body was rolled onto the bowl's wall).

**Checked.** Unit tests: the game's 872 pass, the slides' 38 and the
limbs' among them (two more of the slides' to tune by, ignored). **The
desktop build of 06:07 on 2026-12-18, hidden, scripted**
(`harness/town-v2`; the driver was never in a commit): the yellow and the
red slide ridden twice each from the mouth to the pond, feet first and
head first on the back, and the blue eight times, each of the four ways
among them, once head first on the front with a picture every tenth of a
second (the start, its two drops, the whirlpool's entry, its wall and
the hole looked at). Every ride to its end; down in the pond 0.32 to
0.37 s after leaving the end and up again 1.81 to 1.87 s after it. The
fastest any bone turned from one frame to the next, as a rate: 11.5 and
11.8 radians a second on the yellow slide, 26.7 and 34.7 on the red, 26
to 52 on the blue, where it was 76 to 118 before the last three of the
fixes above. In the build of 05:30, whose start and end are this one's:
lying down 0.4 s, and afloat with the head out of the water 1.2 s after
coming down. **Two copies against a server on this PC** (the main
tree's, protocol 42): one rode the blue slide head first on its back and
the other watched from beside it, and saw it lie down in the trough's
mouth, its limbs limp all the way down, up on the wall round the bowl,
down the hole, on the pond's floor, up to float and then standing.

**Mine**: all of how. Of how Waterpark Simulator does it, its shops'
pages say only that its guests are ragdolls. The second and a half at the
end (his "slightly longer"); the float; that everyone else's limbs are
their device's own and not the rider's to the point.

## Each ride its own: a slow start, four ways to lie, the water's push, and limbs that are sometimes absurd (the night of 2026-12-17)

Hajun, with APK 106 on his phone, from about 22:50, one after another:
"also i think u need to make the start of the slide animation much slower
more animated like how waterpark simulator game does it. rn when u get on
the slide it starts right away, which is fine if u jumped in like the
middle or from the bottom of the slide, but if its near the beginning of
the slide, it should be animated like even going down on ur back
forward/background/front/back (randomly each time), but increase the
acceleration of the water power so u become faster, especially for the red
slide it needs more momentum near that trough for it to go up that slope
again in a natural way - rn that red slide trough -> local peak part is a
bit fakelike cuz it doesnt look like enough speed for it to be able to go
up like that"; "the goal of the slower animated start is to build
anticipation, like usually rollercoaster is sooo slow at the top/start cuz
the anticipation is the fun part too"; "also. is the slide animation like
premade? so its doing the same sliding down animation each time? or is it
like real simulation each time?"; "if its too hard to do real simulation i
understand its ok, but still each time ur ride it, it needs some variation
so it doesnt feel like ur just watching a recording"; "yeah so the
limbs/body rotation/etc could be more different each time. the goal is
reridability, which requires a reason to ride it over and over again"; "ye
the limb animation could even be a bit like absurd sometimes."; and "also
are other ppl able to see u riding the slide?".

**What it was** (told him then): each slide's ride was worked out once, as
the town loaded, and played back, the same to the hundredth of a second
every time; only the limbs' swing was worked out as you went. And yes,
everyone in your channel sees you ride.

**What it is now** (`src/slide.rs`; nothing of `shared/` or `server/`
changed, protocol 41 still, no deploy):

- **Each ride is worked out as it goes** (`Ride::step`, in steps no longer
  than a ninetieth of a second, so that a long frame is the ride a short
  one would be). How fast: the slope's pull (`PULL`, 22 m/s², the world's
  two and a quarter times over, which is that morning's "1.5x"), less a
  twentieth to the wet plastic and a share of the speed's square to the
  water and the air (`FRICTION`, `DRAG`), **and the water's push, 4 m/s²
  down, along the level and up** (`PUSH`; his "increase the acceleration
  of the water power"), each ride's its own by an eighth either way
  (`PUSH_VARIES`). Never over 30 m/s (`FASTEST`).
- **The red slide's rise is topped by the speed its dip gave**: through
  the dip at 23 m/s, 16.6 half way up, 12.5 over the top, slowing all the
  way up as anything thrown up a slope does, and off the floor a little
  over the crest. Until now a rider ran out of speed two thirds of the way
  up and was carried over at 6 m/s. `CARRIED_UP` (5 m/s on a rise) is kept
  for whoever is set down on a rise, so that nobody stops there or slides
  back; no ride from the top comes near it.
- **A ride from a trough's mouth begins slowly** (`Start`, within `TOP`, 4
  m, of the mouth; how, mine): you lie down over half a second, drifting at
  a quarter of a metre a second, wait a moment, then **push yourself along
  two, three or four times** (35, 45 and 20 rides of a hundred), each push
  0.42 s and 1.5 to 2 m/s at its middle with a rest of a seventh to a third
  of a second after it; from the middle of the last push the water has you,
  its own push coming on over 1.4 s from a fifth of itself, so that the
  first metres are slow and the drop takes you as the trough steepens. One
  and a half to three and a third seconds before the water has you, thrown
  for each ride. The limbs are the start's own that long (`pushing`): feet
  first the hands sweep back and the heels pull; head first the arms pull
  from over the head and the legs kick. **Set down on a trough anywhere
  further along you go at once**, at the speed a ride comes there with
  (his: "which is fine if u jumped in like the middle or from the bottom").
- **Head or feet first, on your front or your back** (`POSES`, thrown for
  each ride, **never as the ride before**, `Before`). Stepping in, your
  body is turned at once to the way it will lie and your model goes down
  from how it stood (`Lying::stands`): turning it round as it lay down
  looked like a pirouette.
- **Three rides in ten roll over once on the way**, onto the front or the
  back, somewhere between a fifth and seven tenths of the way down the
  trough, and one in twelve of those again (`Thrown::rolls`).
- **Across the trough**: drawn up the outer wall of a curve by the speed
  you go and back across out of it, as on a spring (`ACROSS_SPRING`), and
  weaving a little besides, each ride its own (up to 0.2 m either way,
  over 9 to 17 m).
- **Off the floor** where it falls away under you faster than you fall
  (`HOP`, half a metre at the most): over the red slide's crest and the
  blue's second rise; coming down jolts the limbs (`JOLT`).
- **Round**: you lie along the trough, turned a little as you cross it;
  **in the whirlpool's bowl seven rides in ten turn freely**, either way,
  at 1.2 to 4.2 radians a second, and three lie still
  (`Thrown::whirls`).
- **What the limbs do is thrown for each ride** (`Limbs`, nine kinds, each
  with three numbers of its own, how wide, how high and how quick, and
  which arm): loose, as they were (26 of a hundred); a pencil, arms by the
  sides and legs together (10); a starfish (10); both arms over the head,
  waving (12); one arm waving (10); and **the absurd ones, a third of the
  rides** (his: "could even be a bit like absurd sometimes"): arms stiff
  at the sky, a zombie's (8), swimming down it (9), the legs going round as
  on a bicycle (8), everything thrashing (7). **A pencil goes faster and a
  starfish slower** (`Limbs::drag`: three quarters and 1.3 of the drag;
  arms up or thrashing 1.1). The springs that throw the limbs out in a
  curve and up as the slope changes are as they were, over whatever the
  kind does.
- **Out of a trough's end no faster than 18 m/s** (`MOST_SHOT`): a ride
  ends faster now than the pond is wide for, and at that you come down
  22.5 and 23.1 m out, a metre and a half short of the pond's rim.
- How long a ride is: the yellow 6.2 to 7.7 s (5.6 until now), the red 9.7
  to 12.3 (11.8), the blue 14.1 to 17.1 (16.2); the fastest 22, 26 and 28
  m/s.

**What everyone else sees.** Where you are and which way you are turned
come as anyone's do, 15 times a second, so the ride they see is the one
you have: its slow start, its pace, where you are across the trough, how
you turn round the bowl. Their device reads the rest off that
(`their_rides`): tipped to the floor where you are across it, the pushes
of a start by your pace near the mouth. **Whether you are on your front
goes in the slide's number**, four more for it (`ON_THE_FRONT`,
`Ride::told`; told again as you roll over), and **what your limbs do is
thrown from a number their device comes to as yours does** (`Style::seed`:
your account's number and the town's clock in eights of seconds), so
nothing new is sent and the server is as it was. Two things follow, both
mine: an app from before this, APK 107 or older, knows no slide of that
number and draws someone on their front standing as they go down; and a
ride begun within a moment of the clock's eight seconds coming round, one
in forty or so, has other limbs for the others than for its rider.

**Checked.** The game's 848 unit tests in the tree, eighteen of them the
slides': each slide's reckoned ride and the red's dip and crest; a ride
from the mouth slow and one from further down at once; thirty-two thrown
rides of each slide, every one staying in its trough, coming to its end,
no further off the floor than half a metre, and never moving as the
server would not take a body to move; the shot coming down in the pond; the four ways to lie and never the last; no limb of any kind
into the floor, lying either way, through a start too; a ride's limbs its
rider's and everyone else's by the same number; the camera swung no
faster round the bowl than down a trough. It type-checks for the iPhone.
**In the desktop build, hidden, offline, by a throwaway driver, taken out
again**: the yellow slide three times, the red twice, the blue twice into
the whirlpool, each from its platform, the pictures looked at one by one
and the rider enlarged; the yellow nine times from the side, one for each
kind of limbs with the four ways to lie in turn; and set down on the red
slide's rise (swept on at once at 13.4 m/s, up and over) and in the bowl.
In those: lying down in 0.6 s, two to four surges to 1.2 to 1.7 m/s, let
go of after 2.5 s or so and then 2 m/s to 20; the red at 22.3 m/s through
its dip, 18.6 on the steep of the rise and 11.1 over the crest; the blue
into the bowl at 24.6 m/s, five and a half seconds round it slowing to
4.6, one rider turning at 2.2 radians a second as it went round; down in
the pond a third of a second after each end and up 0.6 s later. **Two
copies against a server on this PC** (hidden; the server as built here on
the morning of the 17th, protocol 41: the deployed one but for the town's
grid, baked since): one rode the yellow slide head first on
its front, and then the blue feet first on its back with a zombie's arms
into the whirlpool, and the other watched from three metres off: seen
lying as its rider lay, the limbs' kind and three numbers the same on
both, round the bowl, down the hole and up in the pond.

**Seen and put right on the way**: head first, the body turned round as
it lay down; the start's limbs pushing the wrong way; a wobble from side
to side through the slow start (the spring across the trough, damped
three times over while a start lasts); the limbs' sway by the slide's
side and not the body's.

**Not checked**: a phone, an iPhone; by night. As the rider drops through
the bowl's hole the camera, 7 m out, has the bowl's wall across it for a
moment, as it had in APK 106: the camera's rule, nothing in the world
moving it.

**Mine**: every number here; the start by pushes; rolling over; the hop;
the limbs' kinds, their shares and their drag; `MOST_SHOT`; lying down
from how you stood; the front in the slide's number and the limbs by the
clock, and so no deploy and no new protocol number. **Not built, his to
ask for**: nothing you do on the way changes the ride yet (a lean to take
a curve higher, a tuck for speed), which would give riding again a reason
beyond its being different.

## The slides as Hajun changed them: rises, pads in the slides' colours, and a whirlpool (the evening of 2026-12-17)

Hajun, at about 20:33: "i updated roundtownmapv2 the waterslides. make the
slides work well (including the whirlpool), to the same quality (better)
as before, within 30minutes without losing quality. and build apk and
push." **It took longer than his thirty minutes**: the first ride of all
three in the game was at 21:25, the last look at 21:55. His new troughs go
up as well as down, which nothing here had allowed for, and the camera
could not see into the bowl.

**His export** (`assets/roundtownmapv2.glb`, 20:33 that evening, and its
`.blend`), read off the model:

- The three platforms as they were (`waterslideplatform`, 8 m across, 11,
  21 and 31 m up). **The pads are of the troughs' own materials now**, the
  slides' colours, a metre across: the nineteen where they stood, and one
  more, lower, between the pond and the first (0.65 m up).
- **The yellow slide** (11 m) much as it was: 59 m, 5.6 s.
- **The red slide** (21 m) goes down to 8.9 m, **up seven and a half
  metres** to 16.5, and down to the pond; its end is closed by a rounded
  cap. 137 m, 11.8 s.
- **The blue and green slide** (31 m) has two rises of three metres or so
  and a drop of sixty degrees, and **ends in the whirlpool**: a bowl
  eleven metres across over the pond, its floor nearly level, 5 m up, with
  a hole 0.8 m in radius in the middle, a short pipe under the hole, and a
  wall round it three metres high. The trough comes in through the wall,
  4.3 m from the middle.
- **His three hidden pieces are in the export again**
  (`docs/maps-and-collision.md`), this time eight metres under the pond's
  floor, where nobody sees or reaches them. Left where they are.

**What the game does with it** (`src/slide.rs`; nothing of where anything
goes is kept by hand, as before):

- **A pad is told by its size** (`slide::Piece`): a part of a slide's
  material less than 2 m across is a pad to stand on, as a platform is;
  one with more than 15 square metres of level floor is a bowl; the rest
  are troughs. By material, a pad would have swept you down the nearest
  slide.
- **A trough is followed up its rises** (`MOST_RISE` 0.6 a step, 0.25
  until now, which stopped the red slide's line at 41 m and the blue's at
  51): to its true end, the cap at the red's end not climbed (`END_STEPS`,
  `END_RISE`), the last steps where a wall is missing cut, and two floors
  lying a third of a metre apart on the steep drop taken as one
  (`SEEN_OVER` 0.45).
- **Up a rise the water carries you** (`CARRIED_UP`: never slower than
  4 m/s where the trough climbs, 6 with `FASTER`; mine): by sliding alone
  a rider would crawl over the red slide's crest at 2 m/s. Down, as
  before.
- **The whirlpool is ridden as a water park's bowl is** (`Slide::whirl`,
  `Bowl`; how, mine): out of the trough's end you go straight on across
  the bowl to its wall, round the bowl **two and a half times**, up the
  wall at first and then in across the floor, slowing all the way, to
  4.5 m/s at the hole, down it feet first, and **fall out of the bowl
  into the pond under it**, where you lie the moment every slide ends
  with, and get up. Just under six seconds round the bowl; the whole
  slide 16.2 s.
- **The bowl has water of its own** (`slide::pool`): a sheet over its
  floor, twelve streaks winding in to the hole, each going six tenths of
  the way round on its way in, the swells of `fountain.wgsl` running down
  them into the hole; and a column falling out of the hole to the pond. A
  strip of the sheet to each streak, so that no seam crosses one. The
  troughs' water runs up their rises and ends, unfaded, where the bowl's
  begins.
- **Round the bowl the camera looks down into it** (`crate::look_down`,
  `slide::LOOKED_DOWN_ON`, 63 degrees; mine): riding behind you at the
  tilt the game opens with, as it does down a trough, the bowl's wall was
  between it and you all the way round, and the first look showed nothing
  but the wall. It tips from half a second before you come in, and comes
  back to the tilt it had as you sink into the hole, by which time you are
  falling out under the bowl. A finger on the camera has it from then;
  from your eyes it does not tip. And the way it looks is held for your
  last turn round the hole (`HELD_BY_THE_HOLE`), which is quicker than a
  camera should be swung.
- **Standing in the bowl sweeps you round it** from where you stand, as a
  trough does down it (`slide::SWEPT`): the bowl is nobody's place to
  stand.
- Everyone else sees you by the mark of the ride you are nearest, as
  before, and the bowl's marks are the slide's: nothing sent is changed,
  protocol 41 still. The server's check of how a body moves passes the
  rises (a test: no faster up than it allows, 35 m/s at the most against
  its 52).
- **The town's grid is baked again** (`shared/src/town.nav`, Blend In's
  crowd's, 28,561 bytes): the pond's pads and troughs moved. It is in
  `shared/`, so the server is deployed with it (`docs/online.md`).

**Checked.** The game's unit tests, 841 with five of the slides' new or
rewritten for his model (the three rides and their rises, the whirlpool's
ride, its water, the camera's hints, what sweeps you and what does not,
the twenty pads among it), and one of the camera's tip. **In the desktop
build, hidden, offline, by a throwaway driver, taken out again**, three
runs: walked into each slide from its platform and ridden to the pond;
dropped onto the red slide's rise and into the bowl and swept from there;
each time down in the pond a third of a second after the end, lying, up
0.6 s later and nothing left on you; the pictures looked at one by one,
the bowl's water enlarged. **The way up, read off the model**: the
nineteen pads and the three platforms stand to the centimetre where they
stood when a body climbed them in the game (the entry below), the new pad
makes the first step lower, and nothing of a trough or the bowl is within
a body's reach over any pad or in the way of any of the 22 hops. Not
climbed again in the game.

**Not checked**: two copies against a server (what others see of you in
the bowl), a phone, an iPhone.

**Mine**: how the bowl is ridden and every number of it; the water
carrying you up a rise; the camera's tip; the bowl's water; pads told by
size; leaving his three hidden pieces under the ground.

## The slides half as fast again, stepped into and never climbed, a moment's lie at the bottom, and the lone piece out of the pond (2026-12-17)

Hajun, in the small hours, APK 103 shipped, one after another: "make the
water slide 1.5x stronger(?) so its faster."; "also in the map, there is
a blue piece that should have been hidden, but it got in the game. the
lone piece. remove that lone water tube piece."; "also, the slide tubes
shouldnt be able to be climbed so make it so as soon as u try to stand on
the water slide tube, u instantly go into the ragdoll mode thing so u
slide back down. the goal is so the only way to ride the slide is to go up
on the small circular pad parkour, not go up the slides that would be
cheating"; "oh also i guess that change would make it so proximity button
is not even necessary, u just need to go stand on the water tube at the
top and u automatically go into the ragdoll mode naturally."; "oh and by
1.5x i dont mean the water animation, i just mean the effect it has on
player speed during the waterslide"; and "and make it slightttyly longer
the ending time when the player reach the bottom of the slide, before
going to upright position".

- **Half as fast again** (`slide::FASTER`, 1.5): the speed a body sliding
  down the wet trough would have at each point, worked out as before, is
  ridden one and a half times over, and shot out of the end at that. A
  ride takes two thirds of the time it did: 6.1, 11.1 and 7.4 s down the
  yellow, the red and the blue and green (9.1, 16.6 and 11.1 until now),
  24 m/s at the most (16), well under the 52 m/s the server takes a body
  to move at. A curve carries a rider further up its outer wall at the
  speed, as far as it ever did at the most (`MOST_ROLL`). The water's
  streaks run as they did, 4 m/s (Hajun's second word: I had made them
  half as fast again too, for a few minutes, in nothing built). Shot out
  faster, riders come down 22 to 23.5 m from the pond's middle, in the
  water still, its rim about 25 m out.
- **Standing on a trough sweeps you down it** (`slide::SWEPT`, on;
  `Tubes`, `sweep`): what holds your feet up, found as a body's footing is
  (`crate::support`: a floor at their height, within 0.1 m, under the
  middle of them, or with none there one under the legs, so that a rim
  perched on counts too), is of the slides' parts a trough's and not a
  platform's or a pad's, which win at a height they share with one; then
  you are on your back at once at the point of that slide nearest you,
  within 2.5 m of its line, and carried down from there as a ride that
  had come down to it would be, the server told as for a ride from the
  top. So nothing of a trough can be walked or jumped up: the pads are
  the only way to the platforms. In the town, out of your car, sitting
  on nothing, riding and shot out of nothing already. The numbers are
  mine.
- **No bubble** (`slide::OFFERED`, off; Hajun's): a ride begins as you
  walk off a platform into its chute's mouth (the highest's trough is
  sunk a metre: you drop into it). The bubble (`bubble::Says::Slide`) and
  its tap (`board`) are kept behind the switch.
- **A moment's lie at the bottom** (`slide::LIES_AFTER`, 0.6 s, mine):
  come down in the pond out of the shot, you lie there on your back,
  straightening out and drifting with what is left of it, the stick and
  the jump deaf, and then get up over a fifth of a second as before. You
  begin to get up 0.8 s or so after leaving the end (0.2 to 0.3 until
  now, as you came down). Everyone else sees it too: the server is told
  you are off the slide as you get up, not as you leave its end, and a
  phone draws someone further than 1.5 m from their slide's line lying
  flat (`ON_THE_SLIDE`, mine); until now they saw you get up as you left
  its end. The limbs settle as the body straightens (`Lying::straighten`).
- **A landing made in the shot's first frame counts** (`land`; found by
  the hidden run of these): a landing is counted only of a body that began
  its frame in the air, so one shot out low and fast enough to reach the
  water in that first frame never had one, and lay in the pond until the
  3 s a shot may last (3.6 s with the lie), as it could before. From the
  frame after the shot, standing on anything is being down.
- **The lone piece** is out of the town (`assets/roundtownmapv2.glb`):
  `docs/maps-and-collision.md`, at the top.

Checked, here:

- **Unit tests**, the game's (`cargo test --lib`): the rides' times and
  top speed at 1.5 times; the sweep on the town's model (each slide at
  seven points down it swept from that point, half a metre over it not,
  on each platform one to three metres back from its mouth and on all
  nineteen pads not, in the pond not); the footing on made-up shapes
  (perched on a trough's edge swept; at a pad's edge over a gap, on a pad
  over a trough, in the air, not); the lie (stood on the trough's last
  bit frame after frame not down, off it into the water in one long
  frame down, up `LIES_AFTER` later, in the air down only by landing).
  Blend In's grid's test passes against the new town as it was baked
  (`town.nav`): nothing of `shared/` changed, and the server neither.
- **Hidden runs offline** (`RT_BACKGROUND=1`, a throwaway driver, taken
  out again): stood on each platform 2 m back from its mouth, no bubble
  anywhere, and walked forward: swept in at the mouth (the highest,
  dropped into, from 0.38 s in), down in 6.07, 11.05 and 7.37 s, shot,
  down in the pond 0.20 to 0.27 s after leaving the end, and up 0.6 s
  later; dropped from 0.8 m onto the middle of the red, the yellow's last
  metres and a third of the way down the blue and green, each swept at
  once from the point it came down on, and down. Of four runs, one found
  the first-frame landing above, and one that a body shot out stands on
  the trough's last bit for a frame (which my first mending of that took
  for coming down); the last had neither. Pictures: the platform with no
  bubble, a body swept in the frame it came down on the red, on its back
  down it, lying in the pond, and the pond from its edge without the
  piece.
- **Two copies against a server on this PC** (made-up accounts): one
  walked into the yellow and rode it, the other watched from by its end,
  and saw the rider riding 38 ms after they set off, lying all the way
  down and in the pond, and up 26 ms after they got up, where they did.
- **The pads climbed**, the troughs climbed no longer and the pads the
  only way up (after APK 104 was built; a throwaway driver, hidden,
  offline, in the build of `94fcdaa`): a body walked at each pad and
  jumped a metre short of its rim, as a person would, from the pond up
  all nineteen and onto the three platforms, and landed on every one the
  first time, 21 s from the pond to the top; on the two 1.65 m steps its
  feet rose 1.64 m and the pad's top was taken under them at the jump's
  height, by the half metre a body is held up by. Nobody was swept on
  the way. Read off the model: the pads are 0.3 to 1.6 m apart where a
  jump reaches 4.6 m; no trough is at a pad's height just past its rim
  (a body landing half off a pad is never swept); and at a platform's
  only its own mouth is.
- Not on a phone.

## Hajun's second town, and its water slides ridden (2026-12-16)

Hajun, that evening, as APK 102 was being shipped: "use the new
roundtownmapv2 as the default lobby map and rebuild apk and push to git";
and then: "oh also try to make the waterslides actually work with minimal
compute resource grabbing water effect. look at how waterpark simulator
game does it. so u press a proximity button when ur near the start of the
waterslide, and then ur character is like a ragdoll physics and it goes
down the water slide, until it reaches the bottom, and then u can control
ur character agian."

**The town is `roundtownmapv2.glb`** (`island::TOWN_V2`, on;
`island::TOWN_MODEL`, which the town, Blend In, the roads' reading of the
paint and Blend In's bake all load): Hajun's own, saved from his
`roundtownmapv2.blend`, the same town as `roundtownmap.glb` but for its
pond, where the fountain stood: three water slides, each an open trough
off a round platform (`waterslideplatform`, 8 m across) 11, 21 and 31 m
up, and one climb of round pads of the platforms' material up to them
from the pond, nineteen, seven to the lowest platform and six on to each
of the others, each 1.40 m over the last and a short jump from it; the
step from the lowest and the middle platform onto the next pad is 1.65 m
(a jump rises 1.64 m, and a body coming down is held up by a floor up to
half a metre over its feet: climbable, by the movement code's reading,
never climbed here). **The fountain is gone with it**: its code
finds no fountain in the model (`fountain::find_fountain`, by its parts'
names) and draws and throws nothing, kept, and back with the switch. Blend
In's crowd's grid is baked again from it (`shared/src/town.nav`: 83 squares
in the pond changed); the old town stays in the repository, left out of
the APK (`assets-left-out.txt`).

**The slides** (`src/slide.rs`; all of it mine but his words above):

- **Read off the model** as the town spawns, nothing kept by hand: each
  trough (a material called `waterslide` and something after it) followed
  down from its platform's rim a quarter of a metre at a time along the
  middle between its walls (where the floor rises 0.3 m over its lowest),
  to where a wall goes missing or the floor rises; numbered from the
  lowest platform up. The yellow off the 11 m platform is 61 m long, the
  red off the 21 m one 136 m, and the blue and green off the 31 m one
  (its material `waterslide_red`; its trough sunk a metre, its walls'
  tops level with its platform) 113 m; each ends in the pond, about 20 m
  from its middle.
- **The ride is worked out once, the same on every device** (`Slide`):
  how fast at each point as a body sliding down a wet slope (pulled by
  gravity, 5% of the pull lost to friction, 0.6% of its speed's square a
  metre to drag, set off at 2.5 m/s, never slower than 1.5 nor faster than
  16); how far up the outer wall each curve carries the rider at that
  speed, as a ball in a round trough of 0.8 m would be; and lying on the
  trough's own floor there, how they are tipped. 9.1, 16.6 and 11.1 s
  down, leaving the end at 10.4, 11.7 and 15.7 m/s. Each frame a rider is
  where the ride says at that time: no physics is run.
- **The proximity button is a bubble** (`bubble::Says::Slide`, a thing
  in the world, as every bubble since 2026-11-22: someone on their back
  going down a slide, an arm up, and a splash), 1.5 m over the platform at
  the chute's mouth, while you stand on its platform within 2.5 m of the
  mouth (kept to 3.2 m), on your feet, out of your car, out of edit mode
  and with nothing else up; a tap, or E on desktop.
- **Then you ride**: on your back at the mouth, feet first, your stick and
  jump deaf (`Frozen`) and nothing else moving you (`Carried`), the camera
  coming round behind you as it does behind your car (`ride_the_car`).
  **"Like a ragdoll", cheaply**: the body laid along the chute about its
  middle, 0.2 m off the floor, tipped down the slope and up the wall in
  the curves; its arms out and up, its legs a little apart, its knees a
  little bent, each limb on a spring of its own, swung out by the curve
  (0.35 radians a g) and up as the slope steepens, and fluttering a
  little.
- **At the bottom** you are shot out of the end at the speed you came
  down at, as a knock carries a body (`Shove`), into the pond, and as you
  come down (or after three seconds whatever happens) you get up and are
  yours again.
- **The water** (`fountain::FlowingWater::chute`, a bluer look of the
  fountain's): one sheet down each trough, 4 cm over its floor, as wide as
  the trough short of its walls (at most 1.24 m), five points across and
  a row every half metre, fading in over its first metre and out over its
  last 1.5; four white streaks running down it at 4 m/s, moved by the
  frame's time in the shader alone. Nothing of it is worked out or sent
  from frame to frame: three draws, 968, 2,168 and 1,800 triangles. This
  is how most games' slides are watered; how Waterpark Simulator's are
  done in particular I found nothing written about.
  **Where Hajun's pieces of a trough overlap** one floor lies about 0.2 m
  over the other, hidden under it, and the first sheet laid on the lowest
  floor had the seen one poking through it, a yellow patch in a picture:
  the water and the rider lie on the floor as it is seen, the highest
  within 0.3 m of the lowest (`Floors::seen`). Measured by a probe test
  (taken out), the yellow and the blue and green have the floor nowhere
  over the water by more than a centimetre; on two of the red's curves its
  wall is over the water's very edge by up to 0.1 m.
- **Online, everyone in your channel sees you lying in it** (`Ask::Slides`
  said once by an app that knows the slides, `Ask::Slide(Option<u8>)` as
  you get on and off, `Tell::Sliding(Vec<Slider>)` to every app that
  asked; variants at the ends, protocol 40 still: `docs/online.md`). Where
  you are goes as anyone's does; their app lays your body down at the
  point of the slide nearest it. An app from before APK 103 neither says
  nor is told it, and has the old town, its fountain and no slides: there
  a rider is someone standing who glides down through the air over the
  pond.
- **No sound**: there is no water's sound among Hajun's files.

**Checked**: the game's unit tests (six of the slides': the three read
off the model, their lengths, times, ends and speeds; the ride from mark to
mark; the water on each floor; lying back; the limbs swung; the bubble
where it is offered); hidden on the desktop, offline, by day and by night:
on each platform the bubble over the mouth (looked at enlarged), the tap,
the whole ride down (the body on its back in the trough, up the wall in
the curves, the water's streaks running), the shot into the pond, landing
0.18 to 0.26 s after leaving the end, and a second later nothing holding
you; and two copies against a server on this PC: as one rode the yellow,
the other was told so at once and had its body lying in it, the point it
was laid at going on down the slide (marks 5 to 219), and standing again
as it got off. **Not checked**: a phone; the pads climbed; how a rider
looks on another device (it was logged, not pictured); the rider's limbs
on a body of the girl's model.

Mine: everything but his words: the bubble and its picture, feet first on
the back, the ride's numbers, how far up the wall a curve throws, the
camera behind, the water's look and how wide it is, no splash, the old
town left out of the APK.

## Two sit on Hajun's bench (2026-12-12)

Hajun, with the bench and planter put in the shop (`docs/bag.md`, at the
top): "bench should be 2 seat sittable".

- **Two places to sit** (`rest::BENCH`, `rest::spots`), as on a chair
  (`Pose::Sit`), side by side: 0.7 m either side of its middle, each
  about the middle of its half. Each is on its seat 0.875 m up, measured
  off the model at both places (0.872 to 0.879), and 0.35 m in from its
  front, as the chairs are, the knees over the edge. A bubble stands over
  each, 2.1 m up, in front of the back, which rises behind the seat to
  1.99 m. Its seat is three slats, 3 m long, from 0.57 m in front of its
  middle to 0.36 behind it, on legs at its two ends 2.7 m apart.
- **Everything else is as it is for every place to rest**: one person to
  a place, the jump to get up where you stood, everyone in your channel
  seeing it, and the computer's people on whatever plot has a bench
  (`resident` asks `rest::spots`).
- Held by the test of every place (`every_place_to_rest_is_on_its_piece_as_its_model_is`,
  which reads the model) and by `RESTED_ON`, which counts each piece's
  places and their pose (12 pieces, the bench's two).

- **Checked**: the unit tests, and hidden on the desktop, offline, by day:
  a bubble over each half of a bench on your plot, 1.4 m apart; a tap on
  each sat you there, the body put on its place to the millimetre, in
  the pose, the hips on the front half of the seat, the knees over its
  edge and the back clear of its back, seen from in front and from its
  end; and the jump got you up where you had stood. **Not checked**: a
  phone; someone else in the channel seeing it (the same message as every
  place to rest); the computer's people sitting on it.

Mine: 0.7 m either side, 0.35 m in, the bubble at 2.1 m; sat upright as
on a chair, not sat back as on a sofa, its back leaning only a little.

## A plate under everyone's name in the town, with the title they wear (2026-12-03)

Hajun: "in the main lobby, make it so your in-map nametag, right below it
has the same box color as the title box in your profile page, with the
selected title that is visible to other players ... its like in a
minecraft server, how the premium rank title looks kind of vibe."
(`docs/ranks.md`, at the top, has the whole ask, what a title is and how
the server tells who wears what.)

- **A name over a head is two things now, one under the other**
  (`src/tags.rs`): the name, as it was, and under it **the plate of the
  title that person wears**, the profile's plate made small: its colour
  (`profile::colour`: Newcomer's grey, a tier's the colour of its badge, a
  Top 100's dark red), its words white (`profile::words`), as wide as its
  words, corners rounded as the profile's are. The tag is a column
  (`Nametag`) holding the name's words (`TagName`) and the plate
  (`TitlePlate`), placed and scaled as one: the plate's foot stands on
  the point over the head where the name's did, the name over it, and the
  two shrink together with distance.
- **Whose**: every other person in the town, while you are in the town
  and online (`tags::title_of`): what the server said they wear
  (`profile::Wearers`), and **Newcomer for anyone it has said nothing
  of**. Not the computer's people (a plot's resident, the town's own),
  not in any game, not offline, and never over your own head, where no
  name is either (Hajun, 2026-10-31): your own is on your profile.
- **Sizes** (mine): the plate's words 2.3 where a name's are 3.6
  (`PLATE_TEXT`), 1 by 0.3 of room round them, 0.3 under the name; so a
  name stands about a quarter of a metre higher over a head than it did,
  seen from 8 m (`tags::PLATE_RISE`), and **the speech bubble** stands
  that much higher over whoever has a plate (`tags::Plated`, a marker on
  the body, which `speech::hang` reads through `tags::Stacks::named`), so
  that it points at the name and does not cover it.
- **Only what has changed is written**: the plate is made again only as
  the title under it changes (`tags::Titled`), or as `assets/ui.ron`
  does on desktop; nothing of it is touched from frame to frame but the
  tag's place, as before.

- **Checked**: the unit tests (`tags`' and `profile`'s, 723 of `cargo
  test --lib`). Two copies of the desktop build, hidden, against a
  server on this PC, by day and by night: the plate under the other's
  name, Newcomer's grey, each tier's colour and a Top 100's dark red,
  looked at enlarged, white on every one; what the other says over it,
  the bubble's point just over the name; a title chosen on one seen
  under its name on the other a moment later. Three copies: two people
  in one car, their names and plates one over the other
  (`docs/vehicles.md`, at the top). **Not checked**: a phone; a crowd,
  whose plates run into each other as their names always have.

## The iPhone silent: its app had no sounds in it, and the phone was told nothing of the game's sound (2026-12-02)

Hajun: "the sound effects and the music too, they work perfectly on
android, but not on iphone - i dont hear the music or the sfx at all. fix
and push to git". **Committed and pushed; no APK, no deploy, no `ios-*`
tag** (the tag is his to ask for; a build started by hand in Codemagic,
as his last were, takes it up). **Nothing of it has run on an iPhone**:
there is none here and no Mac. `IOS.md`, "The sounds", is the short of it
for whoever builds.

- **Why, the certain part.** The music and the sound effects are out of
  git since 2026-12-01 (his "Keep it out of git", of the first piece; the
  repository is public), the APK is built on this PC, which has them, and
  the iPhone's app is built by Codemagic from the repository, which had
  none. `assets/` goes into the app as a folder, whatever is in it, so
  every iPhone build since the music came back was built without
  complaint and had nothing to play: Bevy says `Path not found` in the
  log for each piece, and an effect whose file never loads is never
  decoded. Read off the repository; his phone's `log.txt` was not asked
  for, there being nothing in it this does not already say.
- **Why, the likely part.** An iPhone plays an app's sound as the app's
  audio session says, and one that names none has Apple's "solo ambient",
  silent while the switch on the phone's side is at silent. cpal 0.17.3,
  which opens both of the game's outputs there (under Bevy's audio and
  under the effects' own), names no category and never asks for the
  session (`cpal/src/host/coreaudio/ios/mod.rs`: it reads the session's
  rate and channels, sets its buffer, and no more). So with its files in
  it the app would still have been silent on a phone carried at silent,
  as most are. Whether his was is not known.
- **The sounds, locked in the repository** (mine; below). Each of the nine
  files under `assets/sounds/` (the two pieces of music, the six effects
  the game plays, and `walking.wav`, which nothing plays since
  `walking_2.mp3` and which the APK has too) is in `mobile/ios/sounds/`
  locked: AES-256-CBC under a key and first block of its own, 48 bytes
  from the system's dice kept nowhere, and those locked (RSA, OAEP) to the
  public half of the key the app is signed with, which Codemagic has had
  as `CERTIFICATE_PRIVATE_KEY` since 2026-10-08 and which is on this PC as
  `ios_distribution_private_key`. 20 files, 7.3 MB: a `.locked` and a
  `.key` for each sound, named by the first 24 letters of its SHA-256,
  `list` (each sound's SHA-256 and where it goes) and `key.pub.pem` (the
  public half, no secret). Nobody without the private half opens one.
  - `mobile/ios/lock_sounds.sh`, run on this PC after a sound is put in or
    changed: locks what has changed and leaves the rest as it was locked,
    so that a new effect adds only itself to the repository; takes out
    what is no longer a sound. `--all` locks every one afresh (after
    another key).
  - `mobile/ios/unlock_sounds.sh`, which `codemagic.yaml`'s TestFlight
    workflow runs as its second step, "Open the game's sounds", after the
    signing and before anything is compiled: is the build's key the one
    they were locked to (its public half, letter for letter); each opened
    and its SHA-256 held against the list; into `assets/sounds/`. **It
    stops the build** with no key, another key, or a sound that does not
    come out as it went in. `RT_SOUNDS_KEY`, if the build has one, is
    looked at before `CERTIFICATE_PRIVATE_KEY`: the way out should
    Codemagic's key turn out not to be the PC's (`IOS.md`, "When it
    breaks"). Written for what a Mac has of itself (bash 3.2, LibreSSL).
  - `sound::tests::the_sounds_locked_for_the_iphone_are_the_ones_here`:
    every sound the game plays is on the list by the SHA-256 of the file
    here, with its two files of the right lengths. It fails when a sound
    is changed and not locked again, and says what to run.
  - `.gitattributes`: the locked files binary, the list and the key's
    public half LF.
- **The phone told** (`src/sound/session.rs`, new; the iPhone alone,
  nothing anywhere else): **playback, mixed with others**, said and asked
  for by a plugin put just before Bevy's audio (`sound::session::Ready`,
  `plugins` in `lib.rs`), so before anything opens the device, and after
  Bevy's log, so that the phone's answer is in `log.txt`: "the iPhone's
  sound: AVAudioSessionCategoryPlayback (options 0x1), 48000 Hz, ..., the
  phone's volume at 60%, nothing else playing, out by Speaker" (the kind
  of output only, never the name of anyone's headphones). Heard whatever
  the switch says, as loud as the phone's buttons have it, and other
  apps' sound plays on under it: as on Android, where the game's sound is
  the media's and takes nobody's away. `session::HEARD_ON_SILENT`, off,
  is "ambient", which the switch silences. Asked for again
  (`session::wake`) each time the app comes to the front and before the
  effects' output is opened again. Through `objc2-avf-audio`, the crate
  cpal reaches the session by, with three more of its parts turned on;
  `Cargo.lock` gains only that line and its `bitflags`.
- **An output that has stopped is not played into** (`effects::Pulse`;
  every platform). A call, an alarm or Siri stops an iPhone app's outputs
  and the phone does not start them again; cpal's stream there goes on
  saying it plays. So the device's askings are counted (`Mixer::asked`, in
  `Sounding::fill`), and an output that runs and has not been asked for a
  second (`STALLED_AFTER`; it is asked every 5 ms) is let go of and
  another opened, at once, then every two seconds, then every half minute
  for as long as it takes; until the new one is asked, the effects go by
  Bevy's audio, late and heard, where they went unheard into nothing. One
  asleep (the app put away, the bar at nothing) is asked for nothing and
  is not found stopped, nor is one woken after an hour away.
- **"the music is taken up to play: Milk Tea (Town)"** in the log, each
  time a piece is (`sound::say_it_plays`): with the two lines above it,
  how far a silent phone's sound got.
- **Checked.** The scripts on this PC: the nine sounds locked and opened
  again with the key's own file, as a file and as the variable Codemagic
  has it in, into a scratch folder, each byte for byte as in
  `assets/sounds/`, which was hashed before and after and not touched;
  another key, no key, what is no key, a locked file with four bytes
  changed, each stopping it with its reason; and on made-up files with a
  throwaway key, a sound changed, one added and one gone (only those
  locked again), an empty one, a name with a space, the list with
  Windows' line endings. With OpenSSL 3.5.6 alone. The iPhone's
  type-check passes (`check_on_windows.sh`: the session's code against
  the bindings). The game's unit tests, 706, pass (two new: the pulse,
  the locked sounds). The desktop build run hidden with its sound probed
  (`RT_SOUND_PROBE`), twice: 24 s as it is, the output opened once and
  never found stopped; and with the device made to seem to stop asking
  from the 8th second to the 20th by a line since taken out, said once,
  another opened at once and then every three seconds (one unasked, two
  waited), and "the device asks the sound effects' output for sound
  again" the moment it did.
- **Not checked.** Anything on an iPhone: that the build opens the sounds
  on Codemagic's Mac (its LibreSSL; and that its key is this PC's, which
  is only likely: the file is dated the day signing was set up); that the
  phone takes the session as asked and plays with its switch at silent;
  that two outputs live side by side there; that the effects' output
  comes back after a call. On Android nothing changes but the pulse, which
  no phone has run; it is in no APK yet.
- **Not done: the music after a call.** Its output is Bevy's
  (`bevy_audio::AudioOutput`, kept to itself), which nothing here can
  start again, so the music may stay silent after a call or an alarm
  until the app is opened afresh, while the effects come back. The mend
  is the music going out by the game's own output, as the effects do.
- **Mine**: the sounds in the public repository at all, locked, rather
  than fetched from somewhere private as the build begins (which wants a
  place and a secret set up in Codemagic by hand) or put in as they are
  (his to allow, by whose the music is): "Keep it out of git" is kept in
  what it was for, nobody getting the music out of the repository, and
  not to the letter; the signing key as the key, rather than one of their
  own, so that nothing had to be set up; heard with the switch at silent,
  and mixing with other apps' sound rather than stopping it; no tag
  pushed; the pulse, its second and its waits; `walking.wav` locked with
  the rest.

## The sound effects out by a way of their own, heard as they are asked for; your steps your legs', and every landing (2026-12-02)

Hajun, having played APK 75: "make the sound system more robust - all the
sounds seem very slightly delayed compared to when i want them started -
it need to be exact timing and instant. also i want the footstep sound
effect to match exactly with the footstep animation. so that each foot
cycle peak(?) swing is the time when the footstep is played, so that the
sfx matches the animation no matter what speed u walking. also when ur jump
running, it should play the sfx each time u touch the floor - right now
jump walknig barely produces any sfx. also the sfx that related to ur
punchinig/fireball they all have delay compared to the input. like it plays
after a certain delay after input. make that instant." **In APK 76**
(`docs/building.md`), built by the session that drew the sky that day; no
change to `shared/` or `server/`.

- **Where the delay was** (read out of the libraries' source, not measured
  on a phone). The game's part was small: a play was a `PlaySfx` message
  read at the end of the frame, made an entity of, taken up by Bevy's audio
  after that, and its file decoded again. The device's part was not:
  Bevy's audio is rodio, which opens the device asking for "50ms of audio"
  at a time (`DeviceSinkBuilder::from_device`: 2,048 frames, 43 to 46 ms),
  and on Android cpal 0.17.3 opens its AAudio stream with that as the
  frames of a callback and twice it kept in hand (`build_output_stream`:
  `buffer_capacity_in_frames(size * 2)`, 93 ms), and **asks for no
  performance mode at all** (nothing in `cpal/src/host/aaudio` sets one),
  so the stream is the phone's ordinary mixer's and not its fast one. A
  sound handed to it is heard a tenth of a second and more on, whatever the
  game does first: his "plays after a certain delay after input". Nothing
  of Bevy's opens it otherwise (`open_default_sink`).
- **So the effects have an output of their own**, and the music alone is
  Bevy's audio's, as it was.
  - `src/sound/mixer.rs` (new): a `Sound` is an effect decoded once, as the
    app opens, every frame of it left and right at the rate it was made at;
    playing it is `Mixer::start`, a `Voice` of it pushed for the output,
    which takes it up the next time the device asks for sound
    (`Sounding::fill`) and plays it from its first sample. The voices are
    summed, each resampled to the device's rate and its own pitch by the
    way; more than eight of one effect fade the oldest out over 4 ms
    (`MOST_AT_ONCE`, where it was stopped dead), more than 48 at all drop
    it. Nothing there waits or allocates on the device's thread: the lock
    on what was asked for is only tried, and a sound's samples are shared.
  - `src/sound/out.rs` (new): the output. **On Android, AAudio itself**
    (`ndk::audio`, the crate cpal is built on): `LowLatency`, shared,
    floats, stereo, no rate asked for (the device's own, nothing resampled
    on the way, which the fast mixer wants), two bursts in hand (what
    Google's Oboe keeps), one more each time it runs dry (`tend`, as Oboe
    does). **Everywhere else, cpal**, the device's own format, 256 frames
    at a time (5 ms), or as the device likes should it refuse that. Gone
    from under it (headphones, another device), it is opened again, tried
    every second and then every five; asleep while the app is put away or
    the sound effects' bar is at nothing.
  - `src/sound/effects.rs`, written again: **`sound::effects::play(&EFFECT)`
    is a plain function**, called where the thing happens, by the system
    that makes it happen; `PlaySfx` is gone. A new effect is a `static` of
    its own there, a line in `EFFECTS`, and that call. With no output of
    their own (it would not open; or `STRAIGHT_OUT`, off) the effects go
    through Bevy's audio as they did (`play_late`), late, and are heard.
- **Never late** (mine): a sound the device has not taken up within a
  quarter of a second of being asked for is not played at all
  (`mixer::STALE_SECS`), and what was sounding when the device stopped
  asking is over, not gone on with when it asks again.
- **The quiet at the head of a file is left out by itself**
  (`Sound::decoded`): a sound is played from a thousandth of a second
  before its first sample that is a twentieth of its loudest, coming up
  over that. `Effect::skip`, set by hand for each file until now, is gone.
  Of Hajun's files that is 165 ms of the splat and 20 ms of a step
  (`walking_2.mp3`: 16.5 ms of nothing, then 4.5 ms of hiss under a
  hundredth of the step); the punch, the sword and the pick-up begin at
  once. **The fireball's swells**: a tenth of its loudest 8 ms in, half 47
  ms in, its loudest 0.4 s in. Played as it is; a file with a sharper
  start would feel prompter. `cargo test --lib
  where_each_effect_s_sound_comes -- --ignored --nocapture` says it of
  every file in `sfx/`.
- **Stacked sounds are bent under what a device can play** (mine,
  `mixer::tame`): up to 0.7 of it a sample is as it was, past that it goes
  on rising more and more slowly and never reaches all of it. Until now
  what was over was cut off flat, which crackles.
- **Where each is played from**, your own alone as before: a punch or a
  sword's swing in `start_punch`, the frame the fist goes down
  (`effects::swing`, by `arena::Wears`); a fireball in `utility::throw`,
  the frame you let go; the splat in `arena::squash::run_over`; what you
  pick up at the end of the frame it is taken in (`hear_what_you_pick_up`,
  as it was, one a frame).
- **Your steps are your legs'** (`effects::Steps`, `footfalls`,
  `hear_your_steps`, after `animate_walk`): one as your stride comes to
  each of its furthest, which is where the forward foot is set down, off
  the very number the legs are posed by (`WalkCycle::phase`, each thigh
  the sine of it: a step at every half turn from a quarter). So 4.2 a
  second at a walk with the stick all the way, 6.1 at Bridge Wars' run,
  1.5 with the stick barely pushed, and whatever a potion makes it. The
  beat of their own that they went by for a day (`STEP_EVERY`, 0.26 s,
  `step_due`) is gone. None in the air (mine: the legs go on swinging
  there, and no foot is set down), nor in your car.
- **Every coming down is heard** (`PlayerJump::aloft`, `landings`,
  `up_for`, `touch_down`; a step's sound, there being no other). **Why
  hopping along was all but silent**: a body is on the ground, to
  `Motion::step`, within 0.22 m of it (`WATER_JUMP_SLOP`), and a jump
  pressed up to 0.12 s before that (`JUMP_BUFFER`) goes off from there, so
  the feet of someone hopping along never settle on the ground at all; the
  old sound waited for the jump's grace to be whole (`coyote`), which is a
  frame on the ground with no jump in it. A landing now is the feet
  settling, or a jump going off from within that hair of the ground,
  after at least 0.09 s up (`LANDED_AFTER`, mine: a jump is 0.7 s up, a
  step off a half metre 0.17; the frames after a jump, still within the
  hair, are not one). A foot set down within 0.085 s of a step heard is
  that step (`STEP_GAP`, mine).
- **Checked.** Unit tests, the game's 680 with these: the mixer's six (a
  sound in the very next buffer from its first sample; summed, none cut
  short; the oldest of nine faded, another effect's let be; another rate
  and pitch; the head's quiet left out; never late), the steps' (every foot at its
  furthest at four paces and two frame rates; every landing, feet settled
  or not; none in the air), `Motion::step`'s landings (hopping along with
  the jump pressed on the way down: every hop counted, the feet never
  settled; a walk off a block), and that a punch, a sword and a fireball
  are heard in the very run of the system that throws them. **The desktop
  build, hidden and at nothing** (`RT_BACKGROUND=1 RT_SOUND_PROBE=1`, a
  throwaway module walking, hopping and punching by itself, taken out
  again), twice: the output opened ("cpal, 48000 Hz, 2 channels, F32,
  Fixed(256) frames at a time"); 17 feet at their furthest and 8 landings,
  25 steps asked for, each within a tenth of a millisecond of its foot;
  15 presses of F, 15 punches, each asked for 0.4 ms after its press; all
  40 taken up by the device 4 to 5.5 ms after they were asked for, 9.9 at
  the worst (WASAPI asks every 10 ms). **Android: compiled and linked**
  (`cargo ndk`, the APK's own command), the library importing
  `AAudioStreamBuilder_setPerformanceMode` and the rest. **Not on a
  phone**: whether Hajun's grants the fast mixer, how late a sound is
  there, whether it ever runs dry. The log says as it opens: "the sound
  effects play straight out: AAudio, LowLatency, ..." (`None` there in
  place of `LowLatency` is the phone refusing; "have no output of their
  own" is the old way). **Not heard by me at all**: a hidden run plays at
  nothing. iPhone: type-checked only (`check_on_windows.sh`, which passed
  once its folder in `%TEMP%` was emptied, Windows having cleared half of
  it), where cpal sets the session's buffer to those 256 frames, the
  music's with it.
- **`RT_SOUND_PROBE=1`** (new, desktop): in a hidden run, which plays
  nothing, the effects' output is opened all the same and every effect
  played at nothing, each said in the log as it is asked for, and every
  five seconds how long the device took to take them up.
- **Mine, besides**: shared and not exclusive (a few thousandths more,
  and nothing of another phone's quirks to find blind); the music left on
  Bevy's audio, and whether that comes back after headphones are put in
  is not looked at; `cpal` and `ndk` named in `Cargo.toml`, the versions
  Bevy's audio builds already, nothing new built.
- **Not done**: a sound of its own for a landing or a jump (no file); the
  steps of anyone else.

## Sound effects, each play a sound of its own over the music (2026-12-01)

Hajun, that evening: "ok now im gonna add sound effects like for sword
swing and walking. i need you to first make the system so that the sound
effect can be stacked on top of the music without interference, and also
sound effect to be repeated very fast at every click like for sword so that
each sword swing sound effect will just play independently without pausing
the previous sword swing sound effect. do that while i prepare the sfx".
`src/sound/effects.rs` (new). Then, the files in (`assets/sounds/sfx/`):
"ok use punch for when ur punching/swinging sword, use splat when u get
squashed by bus, use walking everytime ur walking. use fireball for when u
use fireball. these sound effect should be used everywhere its fit not just
in bridgewars. then rebuild apk and push". **In APK 73**
(`docs/building.md`), committed and pushed with it.

- **How one is played**: `MessageWriter<sound::PlaySfx>`, `PlaySfx(&SOME)`,
  from anywhere, as often as wanted, where `SOME` is a `sound::Effect`
  (its file under `assets/`, how loud it plays with the sound effects' bar
  all the way along, how far its pitch is thrown each play) and listed in
  `sound::effects::EFFECTS`, which loads every one as the app opens.
- **Each play is a player of its own** (`PlaybackSettings::DESPAWN`), taken
  away once it has played through: ten swings in a second are ten sounds
  over each other, none stopped or paused by the next.
- **Over the music, not in its way**: the music is its own two players,
  which nothing of the effects touches, and Bevy mixes every player into
  what is heard; the music's bar is the music's, the sound effects' bar
  (`Audio::effects`, as loud as its square) the effects', and at nothing
  no effect plays.
- **Mine**: each play's pitch, and its pace with it, up or down by up to
  its effect's `vary` (0.05: a twentieth), so that a sound heard over and
  over is not the same twice; **no more than eight of one effect at once**
  (`MOST_AT_ONCE`), another stopping the oldest of it, so that a finger
  held on a button cannot pile sounds up on a phone; none in a hidden run
  (`RT_BACKGROUND`). Bevy's audio is in while there is music or any effect
  (`sound::any`, `plugins` in `lib.rs`), where it went with the music
  alone.
- **The four, your own alone** (Hajun's "ur" and "u" throughout; others'
  not heard): **`PUNCH`** (`punch.wav`) at every punch thrown, a fist's or
  a sword's, in the town and every game, as `start_punch` says it
  (`Swung`); **`STEP`** (`walking.wav`) at every foot of yours coming
  down, twice a stride, at its furthest out and back
  (`effects::footfalls`, in `animate_walk`), on the ground and not in
  your car, so faster the faster you go, anywhere; **`FIREBALL`**
  (`fireball.wav`) at every fireball thrown off a button, Bridge Wars' and
  Last Stand's (`arena::Used::Fireball`), as it is thrown, not when the
  server has it; **`SPLAT`** (`splat.wav`) as a bus runs you over, which
  is Bridge Wars alone (`arena::squash::run_over`), whether it kills you or
  lays you flat.
- **How loud each is** (mine, against the music's -33 dBFS on average and
  about -15 at its loudest; each file measured by
  `sound::tests::how_loud_each_piece_of_music_is`, which takes in `sfx/`
  now): the punch is a seventh of a second as loud as a file can be all
  through (-4.5 on average), so at a quarter (its loudest -12); a step is
  quiet already (-15 at its loudest), at 0.55 (-20, under the music's
  loudest); the fireball at a third (-10); the splat at 0.47 (-8), the
  loudest of them. Each one's pitch thrown: the punch by 6%, a step 8%,
  the fireball 3%, the splat not at all.
- **Out of git** (`assets/sounds/sfx/`, `.gitignore`), as the music is:
  Hajun said nothing of whose the files are.
- **Checked**: unit tests (669; five new: five swings over two frames are
  five players, each as loud as its bar and its pitch within its `vary`,
  another effect meanwhile stopping none of them; twenty swings a frame
  apart leave the eight newest, exactly the last eight begun, another
  effect's untouched; the bar half way plays a quarter as loud, and at
  nothing none plays; a foot down twice a stride, never twice in a frame;
  every effect decodes, short). **Not**: heard (a hidden run plays
  nothing), a phone.
- **Later that night, after APK 73, by Hajun's ear** ("for the sfx, u need
  to start the sound a bit faster? or start the sound at a bit later? it
  feels a bit late. also walking sfx should be consistent rhythm and faster
  rhythm"; then "add sword_swing.mp3 for when ur holding a sword and
  swinging, rather than punch sfx"). **In APK 74** (`docs/building.md`),
  committed and pushed with it.
  - **Started in the frame asked for**: the effects are played in
    `PostUpdate` before the transforms are propagated, which Bevy's audio
    comes after, where they were played in `Update` and taken up by Bevy a
    frame later. What Bevy's output and the phone add after that is not
    the game's to change (`DeviceSinkBuilder::open_default_sink`).
  - **From where each sound begins**, past the quiet at the head of its
    file (`Effect::skip`, Bevy's `start_position`): a step's 37 ms, the
    splat's 165 ms; the punch, the sword and the fireball begin at once.
    The measuring test says where each begins now.
  - **Your steps on a beat of their own**, every 0.26 s, about four a
    second, from the moment you set off (`effects::STEP_EVERY`,
    `step_due`, mine), whatever the stick, held in the air: by the stride
    until then, 2.4 a second at a walk with the stick all the way, fewer
    with it less, 3.5 at Bridge Wars' run.
  - **A sword's swing** (`SWORD`, `sword_swing.mp3`, at 0.7, about as loud
    as the punch at its loudest) with a sword in your hand
    (`arena::Wears::sword`: Bridge Wars', Blend In's aura sword, Last
    Stand's), the punch with a bare fist.
  - **What you pick up** (Hajun: "also use item_collect when ur
    collecting item like silver/gold/sapphire/amethyst"): `COLLECT`
    (`item_collect.mp3`, a tenth of a second, at a fifth, -14 at its
    loudest, the quietest of the loud ones, being heard the oftenest) as
    a thing flies to you (`loot::take`, which everything picked up goes
    by: Bridge Wars' pads and what the dead drop, online and off, and Last
    Stand's), once a frame however many fly to you in it (a pad's worth
    taken at once is one pick-up, mine), and nothing for what flies to
    anyone else.
  - **A step is `walking_2.mp3`** ("instead of walking.wav lets try
    walking_2.mp3"): 0.27 s, louder at its loudest (-8.6 against -15), so
    at 0.27 where the other was at 0.55, as loud as a step was (-20); from
    16.5 ms in, where its sound begins. `walking.wav` stays in
    `assets/sounds/sfx/`, played no more.
  - Told Hajun: WAV for effects (an MP3 carries a little quiet at its
    head, which is what made two of these late), MP3 for music.
  - **Checked**: unit tests (671: what you pick up heard once a frame
    for twelve at once, and nothing for a bot's or nobody's; the beat to the frame at 120 and 30
    frames a second, at once on setting off, held in the air, one in a
    long frame; a sword's swing or a punch by what is in your hand; every
    effect played from short of where its sound begins). **Not**: heard,
    a phone.

## The town's music on again: Cafe Bossa, in the town alone (2026-12-01)

Hajun, having put `assets/sounds/Cafe Bossa.mp3` in and taken Pelican
Breeze and the buses' engine loop out, while APK 71 was being built: "ok
first add cafe bossa music as the background music for the lobby" (an
Audio tab in the settings, with a choice of music and two volumes, music
and sound effects, asked for just before, comes after this, with more
music).

- **`sound::PLAYING` on, `sound::MUSIC` Cafe Bossa** (187.5 s, two
  channels at 48 kHz): played once and started over as it ends
  (`play_again`, as Pelican Breeze was), Bevy's audio back with it
  (`plugins`, in `lib.rs`).
- **In the town alone** (mine, of "for the lobby"): heard in the town and
  at home (`sound::heard_in`: `Venue::Town`, `Venue::Home`), and paused
  anywhere else, in a game or in House Builder's own lobby
  (`Venue::Lobby`), to go on from where it was once you are back; paused
  in the background, as before.
- **As loud as Hajun had Pelican Breeze**, -30 dBFS on average: Cafe
  Bossa's own is -15.7 (Pelican Breeze's -17.9), so it plays at 0.19 of
  itself (`MUSIC_VOLUME`; 0.25 for Pelican Breeze).
- **Silent in a hidden run** (`RT_BACKGROUND`, mine): a copy being tried
  out where nobody sees it plays nothing on the speakers of whoever is at
  work on the PC.
- `bus_engine_loop.wav` off `assets-left-out.txt`, the file being gone.
- **Later that day, which music and how loud are yours** (the settings'
  Audio tab, `docs/town-hud.md`, at the top): `sound::TRACKS` lists the
  music there is to choose, each with how loud it plays for -30 dBFS on
  average; the one chosen and the bar's loudness follow `sound::Audio`
  (`sound::follow`), and at 0% it is paused.
- **And Milk Tea first, with Old Bike** (Hajun, as APK 72 was about to be
  built: "also add the music Milk Tea, make it the default music", then
  "ok add Old Bike music as well. when u switch music, the old one should
  stop btw, and it should loop"; both files his, put into `assets/sounds/`
  that afternoon): three pieces, the arrows going through them by name,
  Cafe Bossa, Milk Tea, Old Bike, and **Milk Tea played until another is
  chosen** (`sound::FIRST`). Each as loud as the rest, -30 dBFS on average:
  Milk Tea's own is -21.4 (0.37 of it), Old Bike's -17.3 (0.23), measured
  by `tests::how_loud_each_piece_of_music_is` (ignored; it says the
  `volume` for any file put in). **The one switched from stops at once**:
  the music is taken away and the other started from its beginning, and a
  sound taken away is stopped (Bevy never lets one play on unowned; read in
  `bevy_audio` and `rodio`'s `Player`, not heard). **Each loops**, started
  over as it ends (`play_again`, as before). All three files are out of git
  (`assets/sounds/*.mp3`, `.gitignore`), as Cafe Bossa was at Hajun's word.
- **That evening, the town's music and the games' apart, and quieter**
  (Hajun, after APK 72: "overall make the music a bit quieter, also only
  use old bike and milk tea as the music option in the lobby, and use cafe
  bossa music for the bgm in the minigames"). In APK 73, with the sound
  effects (the entry above).
  - **The town's**, chosen in the settings: Milk Tea (first) and Old Bike
    alone (`sound::TRACKS`); Cafe Bossa chosen in APK 72 reads as Milk Tea.
  - **The games'**: Cafe Bossa (`sound::GAME_MUSIC`), and later that
    night Old Bike instead ("actually remove cafe bokka music, instead just
    use old bike music for the minigames"; its file gone from
    `assets/sounds/` with it), everywhere that is not the town or home
    (`sound::place_of`): Bridge Wars and its waiting
    room, Knock Off, Blend In, Bridge Race, Last Stand, House Builder's
    lobby and plots. Two players, the town's and the games', each paused
    where it is while you are where the other plays (`hush`), so each goes
    on from where it was; both begin paused, so the two are never heard
    together. The music's bar is both's.
  - **Quieter**: every piece at -33 dBFS on average, from -30 (`LEVEL`;
    "a bit", mine: about seven tenths as loud). Each piece's line has its
    own loudness now (`Track::average`), its volume worked out from that,
    and a test holds every line to its file (within 0.1 dB): Cafe Bossa
    plays at 0.137 of itself (0.19 before), Milk Tea 0.264 (0.37), Old Bike
    0.164 (0.23).
  - **Checked**: unit tests (664: the town's two and the games' one; every
    venue's music; the arrows round the two, from a Cafe Bossa chosen
    before too; -33 for every piece; each line's loudness its file's).
    **Not**: heard, a phone, a desktop run.
- **Checked**: unit tests (660: the music decodes, 187 s; heard in the town
  and at home and nowhere else; Bevy's audio in exactly while the music
  is); in APK 71 (`docs/building.md`). **Not heard**: no desktop run (a
  hidden one is silent, above), not on a phone.

## The how-many bar dragged, and "Current Amount:" in the piggy bank (2026-11-28)

Hajun, after APK 63: "also the slider in the piggy bank should be
draggable. right now it just accepts tap"; and "also that piggy bank
pannel, under "Piggy Bank" it should say "Current Amount:" and decrease
thge size of the coin icon and the coin text slightly".

- **The bar is dragged** (`storage`): the box that asks how many, the
  piggy bank's and what keeps things' alike, drew its whole window again
  each time the number changed (`Shown`, which held the number), and the
  bar a finger was dragging went with it: the drag moved it once. Now the
  window is drawn again for another box, not another number in it
  (`frame`), and as the number changes its text, the bar's fill and knob
  and the minus and the plus follow in place (`follow_the_count`), only
  what differs written.
- **"Current Amount:"** (`words.storage.current`) under the piggy bank's
  name, over the coin and the number, which are smaller: the coin 9 and
  the number 5.8 of the short side of the screen, from 11 and 7 (mine,
  "slightly").
- **Checked**: unit tests (634, one new: another number is the same frame,
  another box is not); in the desktop build, hidden, by the throwaway
  driver put back and taken out again: the bar pressed at a tenth of its
  length and dragged by the mouse to nine tenths, in the piggy bank (900
  of 1,000 coins went in, the number and the knob following the drag) and
  in a cabinet (18 of 20 hamburgers), and the window with its new line
  pictured. **Not checked**: a finger on a phone. In APK 64.

## The chandelier always on, the bathtub's tap, and the piggy bank (2026-11-27, late, into the 28th)

Hajun, in three messages, while the round below was being built and after
it had gone out:

> double tapping on the proximity icon button should not make ur camera
> do the autoalign thingy. also remove the chandelier interactivity and
> just make chandelier always on.

> also also for the bathtub, instead of being a lie down proximity
> button, make it similar to the sink -> it poors water until the tub is
> full, and it stops pooring when its full, and then it drains after a
> while.

> also for the piggybank, make a proximity thing similar to the
> cabinet/storage, but this time instead of items its coin. so u choose
> how much coin to put in the piggy bank and anyone can take it out or put
> more.

**In APK 63** (built early on the 28th, not put on a phone), **and on
the server deployed at 15:44:21 UTC on the 27th**, which added
`players.banked` to the live database as it started (tried first on
scratch copies on the VM, `docs/online.md`, at the top). Nothing sent
changed for anyone else: no new protocol number.

**The double tap** (`docs/camera.md`, "In edit mode a double tap..."): a
double tap whose taps land on a bubble no longer swings the camera behind
you.

**The chandelier is always on** (`working::SWITCH_CHANDELIER`, off; the
switch kept behind it). It has no bubble, and is lit by day and by night
(`lamps::When::Always`); the lamp with shade is switched by hand as before.
An app from before (APK 62) still shows a bulb over it and can switch it,
and the server still keeps that (`bag::SWITCHED`): this app pays it no
heed.

**The bathtub's tap** (`working::BATH`, a `Tap` as the sink's now is). It
is no longer lain in (`rest::LIE_IN_THE_BATH`, off), by you or by anyone of
the computer's. A drop of water in its bubble; a tap runs its tap: water
falls from the end of the spout, 2.14 m up at the middle of its back, and
the tub fills from its floor, 0.17 m up, to 1.28 m, 30 cm under its rim,
in eight seconds, the water rising more slowly as the tub widens
(`tub_volume`); full, the tap is off, and it stands full eight seconds and
drains in four, and only then can it be run again. Everyone in the
channel sees it (`bag::Ask::Run`, the server waiting `bag::runs` between
runs: the sink's 12 s, the tub's 20). **Its water is narrower the lower it
stands** (`Tap::widths`): the tub's walls slope in toward its foot, outside
as well as in, and the water drawn as wide as the tub full showed through
its sides low down (seen in the first pictures). At each level it reaches
from a quarter to nearly half way into the wall round it, measured off the
model, between its inner face and its outer one; a test reads the model
at 57 levels and finds the water's edge inside the wall at every one,
and fails with the water drawn full size.

**The piggy bank** (`roundtown_net::bag::Banked`, `deposit`, `withdraw`;
`storage`, `working::Use::Bank`).

- **A piggy bank in its bubble**, with a coin over its slot (a coin alone,
  this small, read as a sign saying no entry); a tap opens the window
  every window is: "Piggy Bank" top left, the cross top right, and under
  them the coin and how many coins are in it, large, and two buttons, Put
  in (green) and Take out, each greyed while there is nothing to put in or
  take out.
- **Either asks how many**, in the box things are counted in ("How many
  coins?": the coin, "Coins", the minus, the number and the plus, the bar
  from one to all of your balance or all that is in it), and OK does it
  and goes back to the window, saying across the screen "501 coins have
  been put in the piggy bank" or "488 coins have been added to your
  balance".
- **Anyone's, by anyone in the channel**, its owner here or not: the coins
  in it belong to nobody until someone takes them. Online the server's, as
  a purchase is, one transaction with the database that reads and writes
  the piggy bank's coins with whoever's balance (`docs/bag.md`); offline
  your own plot's alone, kept in `bag.json` beside what is kept in your
  cabinets (and the balance offline, as ever, is 1,000 each time the app
  opens).
- **A piggy bank with coins in it is not taken back into the bag**, nor a
  house with one in it: "Take the coins out of the piggy bank first."
  (`rules::No::Banked`, `stand::note_edits`); it is stood again where it
  was.

**Checked.** Unit tests: `cargo test --lib` (633), `-p roundtown_net`
(311), `-p roundtown_server` (144), among them the tub's water against
its model, the coins conserved through every refusal, the server's deal
with a database and without, and the bag file read back with and without
coins. The two database tests on scratch databases on the VM (SERVER.md's
recipe): an empty one, through deposits, withdrawals and refusals with
their lines of `coin_changes`; and a copy of the live database through
starting up, which added the column and changed nothing else (3 accounts
with a bag). Clippy on the three crates: nothing new but constant
assertions in tests. In the desktop build, hidden, offline, by a
throwaway driver taken out again: a bathtub run through its twenty
seconds, pictured from over it, low at its side and from its end, at
1, 9 and 17 s; a piggy bank opened, 501 put in, 488 taken out, 3 put in,
its window and the box pictured, the balance and what was in it adding up
to 1,000 throughout, and its binning refused. Two copies against a server
on this PC with no database: a guest put 250 coins into the owner's piggy
bank and took 100 out, seen as it happened in the owner's open window
(250, then 150), the guest's balance 1,000, 750, 850 with both lines said
across their screen, the owner's untouched; the guest ran the owner's
bathtub and both saw it fill; the owner's binning was refused.

**Not checked**: a phone; the live server (not deployed); a piggy bank on
an upper floor or on a table (it is one of the small things that go onto
tops, and works wherever it stands, by the code).

**Seen, not changed**: a Knock Off test of another session's
(`a_hop_is_the_town_s_jump_where_hops_are_and_never_in_a_slide`) failed
once in a full run and passed alone three times: its computer players'
hops are thrown from `fastrand`, so now and then none hops in its two
minutes.

**Calls that were mine.** The bathtub's eight seconds filling, eight full
and four draining, and how full it gets; nobody lying in it any more,
the computer's people either; the piggy bank in the cabinet's window, the
coin and the number, and the two buttons and their colours; taking out
chosen by how many too, from one; the most a piggy bank keeps (a billion);
a piggy bank with coins in it refused at the bin rather than its coins
going into the balance of whoever binned it (which would be another
transaction); the piggy bank drawn in its bubble; the chandelier's switch
kept behind a switch of its own.

## What keeps things, the lights switched by hand, the toilet, the sink, and walking on the spot on the treadmill (2026-11-27)

Hajun, in one message:

> i want some updates to the proximity interactables in the
> lobby/house/furnitures. first, cabinets can have storage inventory
> that is like a chest - u can put items in there, any anyone can open it
> and take it out or put sth there. cabinet = 8 square slots (4 on left,
> 4 on right) barbeque = 3 square slots but food only (1 row of 3) end
> table = 3 square slots (1 row of 3) safe = 9 square slots (3 rows of 3,
> like a 3x3 square) dresser = 12 square slots (6 on left, 6 on right).
> so when u click the proximity bubble, it just opens a closable small
> popup that just shows text like "Cabinet" at top left, close button on
> top right, and the square slots with small white plus icon in the
> middle if theyre empty or the item + quantity on bottom right corner of
> that square if there is an item and u press the plus and it brings up
> another small popup on top where u can select which item from ur
> inventory to add it, and then after u select it it shows another popup
> for quantity and the when u press ok ur back to the first popup with
> the Cabinet and when u click on an item, u get that item added to ur
> inventory, and shows quick message like "_____ x1 has been added to
> your inventory" sth like that. also i want updates on these
> items/interactables: lamp with shade (toggle light on off rather than
> day/night) chandelier (toggle light on off rather than day/night)
> toilet = sit on toilet like a chair sink = (turn faucet on for 5
> second, water comes down the faucet, and water in the sink goes up and
> up until its full, and then the faucet turns off automatically)
> running machine = (just fix - right now when ur walking on the running
> machine and u reach the front, its like glitchy and u get glitched
> backward constantly make it more natural)

In APK 62 (built that evening, not put on a phone), and on the server
deployed at 13:40:57 UTC that day with protocol 27, which made
`players.workings` on the live database as it started (`docs/online.md`,
at the top); committed with the two other sessions' work of that day.

**What keeps things** (`roundtown_net::bag::keeps`, `stow`, `unstow`,
`take_back`; the window `src/storage.rs`).

- **Five things, each with its slots**, a slot so many of one kind of
  thing: the cabinet 8, laid out as two rows of two on each side of a
  gap, as its two doors are; the dresser 12, three rows of two on each
  side, as its six drawers are; the safe 9, three rows of three; the end
  table and the barbecue 3, one row (`storage::layout`, a test holds each
  layout to its count). The barbecue takes food alone
  (`bag::FOOD`: the hamburger, the fruit bowl, the cup of tea and the wine
  glass).
- **A bubble with a chest in it** stands over each within 1.5 m, as over
  somewhere to sit, a thing in the world (`working::offer`, `bubble`); a
  tap on it, or E on desktop, opens it.
- **The window** is every window's (`window`): its name top left
  ("Cabinet", the bag's name for it), the bare cross top right, the
  slots under it, square cards: an empty one with a white plus, a full one
  with the thing's picture and how many in its lower right corner. The
  cross, a tap off it or Escape shuts it; so does its owner taking it
  back, leaving the town, the car, and edit mode.
- **The plus** puts up "Choose an item" over the window, the window
  darkened behind it: what is in your bag, four to a row, in the order the
  bag's window has it, each with how many and its name in its rarity's
  colour (food alone for the barbecue; "Only food goes in here." with
  none); a list that scrolls and is flicked as the bag's are. A thing
  chosen puts up "How many?" over that: its picture and name, a minus and
  a plus either side of the number, a bar under them to drag or press
  along, from one to all you have of it, and OK, which puts them in and
  goes back to the window. A tap on the dark round a box, or Escape, goes
  back a box.
- **A full slot tapped** puts all of it into your bag, as much as the bag
  has room for (99 of a kind), and says so under the window: "Hamburger x3
  has been added to your inventory" (`words.storage.added`); with no room
  for more, "You can't carry any more Hamburger."
- **Anyone's, by anyone in the channel**, on any plot there, its owner
  here or not. What is put in comes out of your bag and belongs to nobody
  while it is kept; whoever takes it out has it.
- **Taken back into the bag** (the bin in edit mode), a thing brings what
  was kept in it with it, and a house what was kept in what stood in it;
  with too much of a kind in it for the bag, it is not binned: "Your bag
  has no room for what is in it." (`stand::note_edits`; it goes out of the
  world and is stood again where it was, the bag still having it there).
  Moved, it keeps what is in it.
- **Online it is the server's** (`server/src/bag.rs`, `Workshop`): the
  window shows what the server says is in there, whoever put it there,
  and a slot pressed waits for its answer (1.5 s at most). Offline there
  is only your own plot, done on the device and kept in `bag.json`.

**The two lights** (`lamps`, `working::Lit`, `keep_switches`). The lamp
with shade and the chandelier have a bulb in their bubble; a tap switches
the light on or off, by day or by night, for everyone in the channel, and
it stays as it was left, its owner here or not. Off until someone switches
it on, so the ones that were lit by night are dark until then. The
chandelier's bubble hangs under it, 0.85 m under its foot, and comes up
from the floor under it, within 2.2 m of its edge. A lamp switched on by
day is the one light there is then (`lamps::cells`: the camera's cells
are Bevy's own only while some light is on). Nothing of either model
glows; the light is all of it.

**The toilet** (`rest::spots`): one place to sit, on its lid, 0.35 m in
from its front, as a chair is; its bubble the chair's. Nobody of the
computer's sits there (`rest::residents_sit_on`).

**The sink** (`working::fill_sinks`, `sink_at`). A drop of water in its
bubble; a tap runs its tap, five seconds: water falls from the spout,
reaches the basin in three tenths of a second, and the basin fills,
quickly in the hollow round the drain, then over the back of its floor,
up its slope and over all of it, as a basin with that floor fills at one
rate (`volume`, `level_at`, its floor read off the model); full, the
last of the water falls from the spout and the tap is off. It stands full
four seconds and drains in three, and only then can it be run again. The
water is a sheet over the whole basin at its height, the basin's own
floor and walls hiding what of it is under them, and a stick from the
spout, each see-through, each its own thing in the world and no part of
the plot's shape. Everyone in the channel sees it run (`bag::Tell::Ran`);
nothing of it is kept.

**The treadmill** (`working::walk_on_the_spot`). Walking toward its
handles, a body went at 2 m/s over the belt until, 1.07 m along, the top
of it (1.6 m over a belt that rises toward the handles) met the underside
of the console, and was put out of that wall a quarter of a metre square
at a time (`island::LATTICE`): back to 0.78 and sideways, eight times a
second, which was the glitch (seen in a trace of every frame). Now anyone
on the belt goes no further along it than 0.75 m, where the body's front
is 0.4 m short of the console: walking on, you walk on the spot there, the
belt carrying you back as far as you go, and standing still it still
carries you off. Seen by anyone else, someone on a belt walks by how they
go over the belt (`working::belt_under`, `lobby::walk_from_motion`): on
the spot, walking.

**E on desktop** is now a tap on whichever bubble is nearest you
(`bubble::tap`): `rest` and `talk` each answered E for itself, and a chair
by a cabinet by someone to talk to would have had all three.

**Calls that were mine.** The layouts' rows (Hajun said how many on each
side and in rows for the others); which four things are food; that
anything in the bag can be put in, houses and cars too; all of a slot at
a tap, not one; a slot up to 99, the most of a kind; the minus, the plus
and the bar to say how many, from one; the safe open to anyone like the
rest; a binned thing bringing what is in it, and refused rather than
anything lost; the line under the window, 2.6 s; the lights off until
switched, kept as left, anyone switching; the chandelier's bubble under
it; four seconds full and three draining, and the sink's look; the toilet
nobody of the computer's; walking on the spot at 0.75; E for the nearest;
no check by the server of how near someone is, only that they are in the
town in a channel the plot is in.

**Checked.** Tests: `cargo test -p roundtown_net` (310), `-p
roundtown_server` (142), `--lib` (630), new ones among them for the
slots, food, putting in and taking out, binning with and without room,
the switches, what is kept read back and put right, the wire's numbers,
the server telling the channel, the layouts, the bar, the lights going
by their switches, the sink's fill and its basin read off the model, the
belt's front, the toilet's place on its model, the new bubble pictures;
clippy, nothing new. The desktop build, hidden, offline: a cabinet, a
dresser, a barbecue and a safe on my plot, each window as above (the
dresser three rows of two and two, the safe three by three, the barbecue
offering the fruit bowl and the hamburger alone); three hamburgers put
in with the plus twice, a doll, the three taken out with the line said;
E opening the safe; a cabinet binned with a doll in it, the doll back in
the bag; a safe with three hamburgers binned with 99 in the bag, refused
and standing; the lamp with shade switched on by day, lit (250,000 lm)
and off and on again; a chandelier in a Square House 2F by night, dark,
then lighting the room; the sink's whole run in pictures; sat on the
toilet at 1.14 m and up by Space where I stood; the street lamps by
night as they were; a trace of a walk on the treadmill, at 0.76 m and
still from there, legs walking. Two copies against a server on this PC
with no database: the one's sink running and lamp lit seen on the
other's screen; the other putting a doll into the first one's cabinet,
switching its lamp off and taking the doll back, each seen on both; the
first one's window putting a hamburger in and taking it out through the
server, "Hamburger x1 has been added to your inventory" said from its
answer.

**Not checked.** A phone. A database: `players.workings` was made on a
copy of the live database on the VM, and then on the live one by the
deploy, but the transaction that writes it with a bag
(`accounts::Job::Workings`) has run against no Postgres in a test: the
first time will be someone's, live. Using what is on the plot of someone who is not here:
the server reads such a plot as it reads one whose owner is here, out of
the land it keeps (`Towns::land_of`), but only the second was in the
tests and the runs. Binning a house with something kept in what stood in
it (the same check as for one thing). Flicking a long "Choose an item".

## The places to rest and the treadmill's belt measured again, three times as big; only real people's bots (2026-11-25, afternoon)

Hajun, having had the 56 downloads made three times their size, not two
and a half (`docs/house-builder.md`, at the top): "ye do that and adjust
the seats and treadmill area"; and the made-up land turned off
(`docs/land.md`, at the top): "remove all npc plots and their npcs. keep
the ai bots for the offline players tho".

- **Places to rest** (`rest::spots`), each read again off its model. A
  body is the size it was, so each place keeps the body where it was on
  its seat, not 1.2 times as far out (mine): sat on 0.35 m in from the
  front of the wooden chair (now 0.8 m high), the rocking chair (0.9) and
  in the middle of the bar stool (1.09); sat back in 0.2 m out from the
  back of the armchair (0.93) and the L shaped couch (0.87), its three
  places spread along it as before, 1.2 times as far apart; lying on the
  big bed (1.52, its blanket 1.56 under the pillows' end) with the head at
  the foot of the pillows, which rise from 1.82 m behind its origin. Each
  bubble 1.2 times as high. The bathtub is Hajun's and did not change.
  Held by the same test (`every_place_to_rest_is_on_its_piece_as_its_model_is`).
- **The treadmill's belt** (`working.rs`) is 1.2 times what it was, every
  number: 0.66 m each side of the middle, from its open end to its
  handles at 1.27 m, feet 0.18 to 0.72 m over its origin. **And a fault
  found as it was looked at**: carried to the open end, a body stood on
  the lip by the edge of its legs, just past the belt, and stayed there.
  The belt now reaches a leg's width past the lip (`BELT_FROM`, -1.84 m
  less `LEG_RADIUS`), so whoever it carries goes down to the floor;
  nobody on the floor in front stands at the belt's height.
- **The residents**: with no made-up land there are no made-up owners to
  walk it. On the plots of real people who are not here their bots walk
  as before ("{name}'s bot"); a bare plot has nobody. Offline there are
  none. `resident.rs` did not change.
- **Checked**: unit tests; the desktop build, hidden, offline, on your own
  plot: sat on the wooden chair (body at 1.07 m on ground 0.27), the
  rocking chair and the stool, sat back on the L shaped couch and the
  armchair, lay on the big bed (2.09), each in its pose in the picture;
  stood on the treadmill and carried off its open end to the floor in
  under half a second. On the VM: the two real players' bots there,
  nobody else.
- **Not checked**: a phone; a bot sitting on the new sizes (they use the
  same places).

## Sitting on what came on 2026-11-25, lying in the bath, and things that work (2026-11-25)

Hajun, that night: "also the bed, chair, sofas, couch need the
interactability with the sitting/lying down. also the bathtub could be
lyind down animation, and the l shaped couch can have maybe 3 seating
places"; "and make the npc bots to work with the new models too"; "oh and
also make some of the assets "functional" for the ones u can for example
the treadmill could actually move the player backward when they get on it
like a real treadmill so that they need to keep walking forward to stay on
it".

- **Places to rest** (`rest::spots`), measured off each model as the game
  has it: the wooden chair, the rocking chair and the bar stool one each
  to sit on, the armchair one to sit back in, the L shaped couch three
  (two along it and one on the end that comes forward, all facing its
  front), the big bed two to lie on, the head against its pillows, and
  the bathtub one, **lying along it**, the head toward its left end: a
  place may be turned from the way its piece faces (`Spot::turn`, the
  bathtub's a quarter). A test reads each model and holds every place to
  its top there, to a few centimetres, its bubble over it, and someone
  lying to have their heels on what they lie on. The toilet has none
  (mine: not asked for).
- **The residents** go by the same places (`resident` asks `rest::spots`
  and `rests_at`): they sit on the new chairs, sit back on the couches and
  lie on the big bed, and in the bath, on whatever plot has them. They do
  not use the treadmill: one that stood on it would be carried off its
  end, there being no walking on the spot yet for them (mine, left out).
- **The treadmill's belt carries whoever stands on it** toward its open
  end at 5 m/s, under a walk's 7 (`working::run_belts`, my number):
  walking toward its handles keeps you on it, standing still takes you
  off in half a second. Its model was 11 cm over its origin, and so stood
  in the air, its belt's far end more than a step up: set on its origin
  (`blender/set_on_origin.py`). **The ceiling fan turns** about its rod,
  once in two seconds (`working::turn_fans`), its model turned under the
  piece. Nothing else of what came that day can move by itself: each is one
  mesh (the desk fan's blades are its stand).
- **Checked**: tests; in the desktop build, hidden: sat on the L shaped
  couch, the armchair, the rocking chair and the stool, lain on the big
  bed and in the bath, each at the height its place says (the wooden
  chair by the test alone); stood on a treadmill's belt, on my plot and on
  a made-up one, and carried off its open end in under a second. **Not checked**: a phone; walking on
  the belt (a body walks faster than it, by the numbers); the fan turning
  (a picture is still).

## Residents: one on every plot, and "X's bot" on a real person's land (2026-11-24)

Hajun, the day after the entry below:

> i think if the npc is named after a real person, it should say like
> "bunnihihi's bot". but if its a fake house owner's npc then just keep
> their name like "Sagwa" like now. also i think there should be a
> character for all 48 plot not just the first 16, and channel size for
> real players should be increased from 16 to 48, so if theres just 1 real
> player online in a channel, then there should be 47 npcs, each on their
> plot

Where each plot is, and whose, is `docs/land.md`'s first entry: thrown
afresh as a channel opens.

**What there is** (`src/resident.rs`).

- **One on every plot nobody of your channel has**: 47 with you alone,
  none with 48 people (`roundtown_net::TOWN_BODIES` is 48). The server
  says `Holder::Minded` of every filled plot, and offline every plot but
  yours has one. The town has 48 people in it, where it had sixteen for a
  day and 32 before that.
- **Named for what they are** (`resident::called`): someone on a made-up
  owner's land goes by that owner's name, as before; someone on the land
  of a real person who is not here goes by "{name}'s bot"
  (`words.land.bot` in `ui.ron`, his to change), over their head and when
  talked to. The sign still says whose the land is, "{name}'s land". A
  resident whose words change (the file read again on the desktop) is
  made again under the new ones.
- **A visit is as rare a thing at your plot as it was**
  (`resident::CALLERS`, 15): with more residents to each real person than
  fifteen, each visits that much less often, so that someone alone with
  47 of them has one or so at theirs at a time, as with fifteen, and not
  three times as many. With sixteen people about and 32 residents,
  everyone visits as often as they lean to. A test holds both.

**Calls that were mine.** Thinning the visits; that the sign keeps the
owner's plain name; that the name is a word of `ui.ron`.

**Checked.** The game's tests (a day of 47 residents about one person:
between 0.3 and 1.3 guests at a time, seldom more than three; sixteen
people and 32 residents: a guest at each some of the time). The desktop
build, hidden: 47 residents offline, about twenty of them sat or lying
at any moment, one of them over at my plot; two copies against a server
on this PC with all 46 about the same thing within a metre on both. On
the VM with this PC's own account: "bunnihihi's bot" over the girl who
walks bunnihihi's land, in her house, "bunnihoho's bot" over the one on
bunnihoho's, and "Sagwa" plain over a made-up owner's, each stood beside
under the game's own camera and looked at in a picture. Frame times are
`docs/rendering-and-frame-rate.md`'s first entry.

**Not checked.** On a phone. An app from before this (APK 52) beside a
new one: it walks 47 too, under plain names, visiting three times as
often, and what its residents are about at a moment is no longer what a
newer app's are.

## Residents: someone of the computer's on each plot nobody here has (2026-11-23)

Hajun, with the 48 plots always filled (`docs/land.md`):

> if >= 16 players are online in a channel, then no NPCs. if < 16
> players. for example, 3 players -> the 13 next plots will have an AI
> NPC spawn in each plot with that plot owner's name, and they should
> just stay on their plot/house and do random things to make them seem
> like a real person, and maybe sometime go over to the plot of the real
> player and go inside and do random things again like sit/sleep and
> leave and go back to their own plot, etc. random based on random
> personality/mbti assigned to each bot, kind of like bridge wars bots.

**What there is** (`src/resident.rs`).

- **One on each of the first sixteen plots that nobody of your channel
  has** (`land::Deeds`, `Holder::Minded`: the server says which; offline
  all but yours), under the plot's owner's name and in their look, a real
  person's or a made-up one's. **They take the place of the wanderers
  round the pond**: the town has sixteen people in it now, not 32
  (`roundtown_net::TOWN_BODIES`), and `lobby::fill_the_town` is gone. One
  goes as someone real comes to that plot, and comes as they go for good.
- **Each device walks its own**, as it always has the town's people
  (Hajun's choice of 2026-10-08), and nothing of them is sent. **But
  what each is doing is worked out from the town's clock and from who
  they are** (`resident::plan`, a sum with no chance in it but dice made
  of those two, `dice`), so that every device has the resident of a plot
  about the same thing at the same place: on the sofa, or on the way to
  the same neighbour's. Two copies on one server had all fourteen about
  the same thing, each at the same point to the centimetre.
- **Who one is** (`Persona`): four leanings, each one of two ways and
  then by how much within it: out among people or at home (a visit in 7
  to 13 sessions of a hundred, or 2 to 5; how much of the time on their
  feet is out of doors), on their feet or settled, a napper or a sitter,
  steady or changeable (how often two blocks running are one thing; how
  fast they walk, 45 to 75 parts in a hundred of a body's pace). Every
  one a share the dice are thrown against, as his rule for Bridge Wars'
  bots has it.
- **The day**: blocks of 30 s, each resident's begun at its own moment,
  and sessions of eight. At home a block is one thing: out on the lawn,
  at the front of the plot looking out, about the house, sat on a chair
  or a sofa, lying on a bed (`What`); where there is none of it, the
  next best (no bed, a seat; no seat, about the house; no house, the
  lawn). **A visit** is a session at the plot of someone real in your
  channel, you among them: six blocks there, about their house and on
  their chairs and beds as at home, and two for the way back and home.
  Of fifteen residents about one person alone, one or so is at theirs at
  a time (a test holds it between 0.3 and 1.3, and to seldom more than
  three).
- **Getting there** (`Search`, `Walkable`): over the town's own shape,
  what stands on its plots with it, half a metre to a square, as a body
  could walk it, through a door and round a table; found a little each
  frame (40 squares nobody has looked at before, among all of them), and
  what is found of a square kept until the town's shape changes. Between
  plots: out by the plot's front, along the pavement 75 m out from the
  middle, clear of the street lamps and the plots, the shorter way round,
  and in by the other's front (`stages`). One that gets no nearer for 1.6
  s looks for another way, and after two of those is put where it was
  going.
- **Sitting and lying are `rest`'s**, as yours are: a resident is put on
  the place from beside it, within sight of it and 3.4 m (`beside`; a
  bed's middle is further than a step from anywhere beside a bed), in
  its pose; a place someone is on is left to them, and one who finds
  theirs taken looks for another. Up again when it is time for something
  else, or the thing is moved from under them.
- **To be talked to** as the town's people were (`talk`), but not while
  sitting or lying; **their names over them online or not**
  (`tags::Named`: it is who the plot's sign says). Standing about, one
  looks another way now and then, and the restless hop: those small
  things are each device's own.
- **While you are anywhere but the town they stand where they are.**

**Calls that were mine.** That they take the wanderers' place. Worked out
from the clock rather than sent or left to chance on each device. The
four leanings and every number in them; 30 s and eight; how often a
visit. That a visitor keeps to the house more than its owner does. No
visiting each other, only someone real. The pavement ring for the way.
Putting one that is stuck where it was going. Not to be talked to lying
down.

**Checked.** The tests (who one is, the same everywhere and no two
alike; a day mostly at home, a visit one stretch at one plot, the same
asked twice; a way round a wall and through a doorway, found a little a
frame and the same way, nothing looked at twice; beside a bed and never
through a wall; between plots by the gates and the ring). The desktop
build, hidden: fifteen of them about their plots offline, several sat
and lying in their own houses; four sent to a furnished plot of mine by a
switch since taken out, one on the chair at the table, one on the sofa,
two on the two places of the double bed, seen from in the house and from
over it; frame times with way-finding as it is now (a way took up to 157
ms in one frame before it was shared out; since, the longest frame of
thirty seconds was 28 ms, `docs/rendering-and-frame-rate.md`). Two hidden copies on a server on this PC: the same plans
and places on both.

**Not checked.** On a phone, where looking for a way costs more. A
resident through a real person's house upstairs (a place more than 2.2 m
over the plot is left alone). By night. A resident and a bus.

## Sitting and lying down, and the bubble a thing in the world (2026-11-22)

Hajun, after APK 50:

> i want players to be able to sit, and lie down on chairs, sofas, and
> beds. i think the proximitybubble thing can work here, but reduce the
> activation distance so u need to go closer to the chairs/sofas and make
> the icon instead of ... to be a chair_sit icon, and lie_down icon and i
> dont want proximity bubbles in general to scale when u zoom the camera
> out, the scale should stay the same, so instead of a screen based ui
> button, make it a in-world ui button that just rotates according to
> camera viewing angle, similar to how the text in the "player's land"
> sign is made, and make the sitting animation and the lying down
> animation&pose, so for the sofa there should be 2 places u can sit so 2
> proximity bubbles, chair just 1, and single bed just 1, and double bed
> 2. and it will do a very quick animation to get to that pose and stay
> that pose and both animation + the pose should be visible to other
> players. and jump to leave that pose and go back to normal.

**The bubble** (`src/bubble.rs`; `talk`'s was a button on the screen
since 2026-10-31, below, "You can talk to anyone").

- It is a flat sheet in the world with its picture on it, as the words on
  a plot's sign are (`docs/land.md`): its circle 0.62 m across wherever
  the camera is, the point of its tail on a point of the world
  (`Bubble::tip`), turned every frame to face the camera squarely
  (`face_the_camera`); unlit, blended, behind whatever stands in front of
  it. It pops up as it comes, as it did. So zoomed out it is small, as a
  head is, and no longer grows over the town.
- **A tap on it** (`bubble::tap`): a tap on the world, read from the
  editor's pointer, that lands on it, or within 5 of the screen's short
  side of its middle where it is smaller than that; the nearest, with
  two in reach. It is told to whoever put the bubble up (`Tapped`), and
  nothing else answers that tap (`EditMenu::swallow`, `TookTap`).
- **What is in it** (`Says`): three dots, someone sat on a chair, or
  someone lying on a bed, drawn in code as the dots always were, and
  drawn again at each smaller size the picture is kept at.
- **Talking** (`talk::show_bubble`, `tapped`) is as it was but for that:
  over the nearest within 4.5 m, one at a time, E on desktop. Over
  someone with a name it is still a name and a half's height over the
  name's foot as the screen has it, so further over their head the
  further out the camera is (`over_a_name`). Last Stand's chests have the
  same bubble.

**Sitting and lying** (`src/rest.rs`).

- **Where** (`rest::spots`, by a piece's name): the cafe chair, one place
  to sit; the soft couch, two to sit back on; the single bed, one to lie
  on; the double bed, two. Measured off Hajun's models: the chair's seat
  0.77 m up, the couch's cushion 0.62, the beds 0.95 with a pillow 0.22
  over that. In the town alone, on anyone's plot.
- **The bubbles** (`rest::offer`): within 1.5 m of the edge of such a
  thing (to 1.9 once up), on its floor, a bubble over each of its places
  that is free, in sight of your eyes, and no further than 3.7 m (a body
  is put no further in one go than the server lets one move, 4 m). Not
  in edit mode, nor in your car, nor with anything else up.
- **Down** (`rest::sit`): a tap on one, or E on desktop for the nearest,
  puts your body on the place, facing as the thing does, and in a fifth
  of a second it is in the pose (`roundtown_net::Pose`): **sat**, the
  hips on the seat and the knees bent over its front (the chair); **sat
  back**, leant a little, the legs out along the cushion (the couch,
  which is deep for a body this size); **lying**, on the back with the
  head on the pillow and the body a little up toward it. The model is
  moved under the body (`rest::settle`, as `arena::squash` lays one
  flat) and the limbs turned by `animate_walk` (`rest::limb`).
- **Up** (`rest::leave`): the jump button, or Space, and you are on your
  feet where you stood before, jumping. By itself, with no jump, as what
  you rest on is picked up, moved or taken away, and as you get into
  your car or leave the town.
- Meanwhile nothing moves you and you are in nobody's way
  (`move_bodies`), you throw no punch, nobody is talked to, and what you
  rest on does not fade from under you (`see_through`).
- **Everyone sees it**: your body is where it rests, which your moves say
  as ever, and how you rest is said to the server (`Ask::Rest`) and told
  to everyone in your channel whose app asked (`Ask::Resting`,
  `Tell::Resting`; `docs/online.md`). Who rests is drawn so
  (`rest::their_poses`), getting into the pose as you do, their name
  lower over them (`rest::lower`).

**Calls that were mine.** The bubble's size (a little more than a head
across) and the tap's least reach. A sofa is sat back on with the legs
out, a chair with the knees bent: the couch's cushion is 1.2 m deep, and
sat on its front edge a body is a metre from its back. Up where you
stood before, not on the seat: got up on the seat and gone forward, a
body sat at a table landed on the table. A second place of a bed too far
to be put on in one go has no bubble until you come round to it. No sit
or lie pictures were in `assets/icons`: both are drawn in code. In first
person the camera is still where your eyes would be standing. The town's
people do not sit.

**Checked.** The three crates' tests (555, 260, 118). The desktop build
run hidden at 874 by 402 by day, on a copy of a real plot (39 things, its
owner's): the two bubbles over a sofa from a metre off and none from
1.7; a tap, sat back, seen from the front and the side, the sofa solid
under you; Space, back on the floor where you stood; the one bubble of
the double bed's nearer place, a tap, lying with the head on the pillow,
seen from the side and from over it; a chair at a table, sat, from the
front and from behind, and up again to the floor and not the table; the
bubble over one of the town's people near the pond, small from far off,
and a tap on it starting the talk. Two copies against a server on this
PC, each with one of two real plots: one sat on its sofa and got up, and
the other had it sat back there and on its feet again.

**Not checked.** On a phone: APK 51 was built and not installed, none
being attached. How someone else looks sat, from their side (the same
code draws them; only that they were so was read off the second copy).
By night. The single bed. First person.

## The fountain runs

Water wells out of the top of the fountain's tower into its top bowl, spills
over each bowl's brim into the one below and into the basin, with foam where
it lands; and every 4 s a jet shoots 6 m up out of the top, for a second and
a half (`src/fountain.rs`; Hajun, 2026-10-08; every 8 s until Hajun asked
for 4 on 2026-10-10).

- **Stand in the top bowl when the jet comes up and it throws you** 9 m up
  over the bowl, out of the top of the jet (`THROW_HEIGHT`; Hajun asked for
  more than the jet's own 4.5 m it was at first), with `throw`, which sets
  your jump's speed: it is a jump, as far as everything else is concerned,
  and so does standing on its
  brim or on its edge with the legs. Getting up there takes a running jump
  from the basin's rim, or one from the middle bowl, which can be stood on
  between 0.7 and 0.95 m out from the middle: any nearer and the legs are on
  the top bowl's rim, and stand there. Only while the jet goes up and stays
  up, less time than a throw takes to come down, so nobody is thrown twice
  by one jet. AIs never get up there.
- **The jet goes by the town's clock** (`jet_phase`, the seconds since 1970
  modulo 4 s, the server's online: "Playing online"), not by the game's
  time, so every device's goes up together and everyone online sees the
  same jet throw the same player. Until 2026-10-24 it went by each device's
  own clock, and two phones whose clocks were out went up at different
  moments. A throw is the thrower's
  own device's, like a jump, and the server takes it as one: it rises over
  twice as fast as a jump, inside the server's slack for one, which allows
  a throw up to about 13 m (`MOST_RISE` and `BURST` in
  `server/src/players.rs`, which a test there keeps in step).
- **Everything is read off the model** once the town has spawned
  (`Fountain::read`): the tower, by its name `Water_fountain_tower`, for its
  axis and its top; every piece of `water` on its axis for the pools (in the
  new town the bowls' `water.001` and, lowest, the whole pond); and for
  each bowl, the widest the tower is within 12 cm of its water for the brim
  the water spills over. Move or reshape the fountain in Blender, and the
  water follows; take its water out, and nothing runs.
- **The running water is see-through sheets turned round the axis** (`lathe`),
  a few thousand triangles in eight draws, drawn with `FlowingWater`: unlit,
  a few broad, soft white streaks on pale blue, a gentle swell passing down
  each, which the GPU moves along by the frame's time, so nothing about them
  is written from one frame to the next. A sheet has as many streaks as fit
  round it 0.28 m apart (`STREAK`; the foam's patches 0.45 m): until Hajun
  found them "tooooo detailed" for the rest of the town (2026-10-08), every
  sheet had 40 fine ones, and the foam was a ring of dots. Only the jet's
  two parts are, while it is up (`spout`). See-through things are drawn
  furthest first by the middle of their bounds, which is why foam floats 6 mm
  over its pool: so that it comes after it.

## The town has music

Since 2026-10-30 (Hajun: "add the background music loop Pelican Breeze in
the sounds folder"), in `src/sound.rs`, from `assets/sounds/`. Bevy's `mp3`
feature decodes it (`Cargo.toml`); it decodes only Ogg Vorbis by default.
Off from 2026-11-02 (Hajun: "just disable the music from playing
temporarily", `sound::PLAYING`) until 2026-12-01, when it came back as Cafe
Bossa, in the town alone (the entry at the top).

- **The music played everywhere** (in the town alone since 2026-12-01),
  **and again from the start whenever it ends.** It is played once and started over (`play_again`), not looped:
  Bevy loops a sound by keeping every sample of it as it plays, 56 MB for
  this one's 158 s.
- **It is paused while the app is in the background** (`AppLifecycle`), as
  a phone would play it on otherwise.
- At -30 dBFS on average (`MUSIC_VOLUME`, 0.25): at first -24, my guess,
  and Hajun found it too loud. `cargo test` decodes it, as the game does,
  and fails if the APK would leave it out.
- **The buses had an engine for an evening**, the same day (Hajun: "add
  bus_engine_loop sound effect on the bus"), heard from the camera (a
  `SpatialListener` on it), from the side of you each bus was on, louder
  the nearer, and paused anywhere but the town, where every island stands
  at the origin. Hajun found it too quiet, then had it taken out: "remove
  engine sound just keep music". `assets/sounds/bus_engine_loop.wav` stays,
  left out of the APK; Bevy's `wav` feature is still on, decoding nothing.

## The town's houses have doors that open, and windows

Every house in the new town is Hajun's Square House, House Builder's own
(`mybuilds/square_house.glb`), put down whole in Blender: 64 as it is and 32
with a pink roof (`plain_*_2`), a few to an object (`House`, `House.001` to
`.004`), and none with a way in. In the game, not the model (Hajun,
2026-10-30: "put doors that open and a few windows in each house in the game
(not in the blend) using the various door models"), each has a door that
swings open and five windows (`src/build/town.rs`).

- **Nothing about where they are is in the code.** Once the town has spawned
  and the Square House has, each house is found by its floor, a box the size
  of the Square House's `Floor_1` (`floors`), and turned the way its roof's
  ridge runs. The Square House's `Wall...` boxes, read off its own model,
  stand on it. The town's own walls there are taken out of what is drawn and
  what is stood on (`walled`: every triangle of the town inside one of a
  house's wall boxes, but a gable's underside on top of it and the floor
  under it), and each is made again as House Builder makes a wall, the boxes
  left round the holes in it (`build::Wall`, `wall_mesh`), in the material
  most of its own walls were. A house that is not a Square House is left
  as it is.
- **The door is in the wall nearest a road** (felt for out from the middle
  of each wall, 60 m at the most), one of Hajun's five (Classic, Classic
  Window, Classic Double, Glass, Glass Double), with a square window either
  side of it; the wall opposite has a wide window, and the other two a
  square one each or a wide one each. Which door, and which windows on the
  sides, goes by a mix of where the house stands, the same on every device
  (`mix`). Each is fitted to its wall as
  House Builder fits one (`Wall::fit`): a door on the floor, a window 22% up
  its storey. The houses beside the straight roads face them; the eight
  nearest the ring round the pond face it.
- **The doors swing open for anyone who comes up to them**, as House
  Builder's do (`build::swing_doors`, the leaves found as House Builder
  finds them, `build::doorway`), and a window's hole is shut to bodies by its
  pane (`build::pane`), as House Builder's are: walk in through a door, never
  a window. Each wall and pane is solid on its own ("A solid has to be a
  closed shape").
- **Standing in one, what of it is between the camera and you goes
  see-through, as in a house in House Builder** (Hajun, 2026-10-30: "when
  the player goes inside one of the houses in roundtownmap it does the
  similar transparent thing as in the build minigame"): a wall in the way,
  with its window frames, glass and door, and the roof and gables with it;
  the roof in the way of a camera looking down at a slant, with the walls on
  the camera's side; from straight above, the roof alone. Only that house:
  the town round it, its other houses, trees and lamps, stays as it is. A
  bus never fades.
- **Each house is its own, as a house in House Builder is**
  (`build::TownHouse`, since 2026-10-30): a root with the town's `Venue`,
  `Rooms` (its floor) and `Bounds`, which `untappable_from_inside` marks
  `YouAreIn` as for a plot's house; its four walls (`Wall`, `TownWall`,
  which `carve_walls` leaves as cut); each wall's window frames under one
  `OnWall`; its door, `OnWall` on its wall; its glass, as one, but wall by
  wall while you are in it (`open_the_house`), to fade with its wall; and
  its roof and gables, the Square House's meshes in the town's own colours
  there, which are taken out of what of the town is drawn, though still
  stood on. The floor stays the town's. A wall, a wall's frames or a
  house's glass the same in many houses is one mesh, drawn together: 148
  meshes for 96 houses; raising them takes about 100 ms on the laptop,
  once. Until then the walls and frames of all the houses were one mesh to
  each material and the roofs the town's own, so one wall faded would have
  faded every house's. About a thousand entities more than then, not
  measured on a phone.
- Seen in the desktop build on 2026-10-30, from the road and inside a house:
  the doors, the windows, the House Builder at theirs; and standing in the
  House Builder's house, from the side, at a slant and from straight above,
  the walls and the roof going see-through as above. Not yet on a phone.

## The town is data, not code

Nothing that stands on the town is spawned by hand. `src/map.rs` holds a
catalogue of kinds — model, collision, tap volume, whether the player may pick
it up — and a save file listing what is placed where. `src/editor.rs` is the
tap-to-edit menu that writes to it.

- **Tap something and four buttons come up round it**: a bin above, a green
  tick below, and a 45° turn either side. To move it, drag the thing itself
  with your finger (a press on it is the editor's, not a look round). The tick
  says it is where you want it; in the town it only shuts the menu. The same
  menu puts House Builder's pieces down (below): it works on anything
  `editor::Editable`, and only says what was asked (`editor::Edit`), which
  `editor::edit_town` does for the town and `build` for a house.
- **The four buttons stay on the thing, not on the screen**
  (`EditMenu::follow`). They ring a point on it — its middle, no more than 1 m
  up — wherever that lands, so turn the camera away and they slide off the
  screen with it; once none of them could be seen, or it is behind the camera,
  they are put away and cannot be pressed (`EditMenu::shown`). Until 2026-09-29
  they were pulled in to the screen and down clear of the time and the theme,
  so with the thing out of view they sat pinned at the edge, and Hajun asked
  for that to go. **Keep it that way:** never clamp the anchor to the screen.
  The one pull is down, clear of the time along the top — a tap on it skips the
  wait, so the bin must not be over it — and only as far down as the thing
  itself goes on the screen (`clear_of_the_top` in `follow`): a house up the
  screen is ringed lower down its front, a small or far thing keeps them on
  it, and one that has gone up off the screen takes them with it. Only with its
  middle behind the camera (in your eyes, in a house) are they round the part
  of it that is on the screen.
  The turn buttons' circular arrows are drawn in code (`editor::turn_image`),
  the way the rating star is.

- **Adding an object to the world means adding a `CATALOGUE` entry and a record
  to `default_town`,** not a `commands.spawn` in `setup_world`. The default
  town is empty for now; the catalogue's one kind, the tree, no longer gives
  off light. A save written before 2026-09-26 could still hold the two trees
  the default town used to start with, and on 2026-11-01 one of them stood
  in Hajun's new town on their phone (Hajun: "remove that tree in the map i
  dont know why it spawned cuz its not part of the map"): `SAVE_VERSION`
  is 2 since, and a save of an older version is started over from
  `default_town` and written over (`map::read_save`), on every device.
- **A save is one JSON document per player**, so it can become one row in a
  server table later without reshaping. It records a *kind*, never an asset
  path. Bump `SAVE_VERSION` if that shape changes, or to throw every
  device's save away, as above.
- It lives outside the repo, so a rebuild never wipes a town:
  `%APPDATA%\donggeurami_town\town.json` on Windows, the app's internal
  storage on Android, `Library/Application Support` in the sandbox on iOS
  (`Documents` until 1.0.2, when the Files app was given Documents for the
  log; what 1.0.1 left there is moved). Delete it to start over from
  `default_town`.
- **Editing only reaches the town, and only while you are in it.** Going home,
  or into a game, puts away whatever was being edited.
- **Editing on desktop needs the cursor free — press `Escape`.** While it is
  grabbed for looking around it sits hidden in the middle of the screen, where
  only the player's own back is ever under it. On a phone you just tap.

## The town holds 32 players; offline, 31 of them are AI

(Until 2026-11-23: sixteen since, a resident to each plot nobody here
has, the first entry of this file.)

(For the day of 2026-11-07 the 32 arrived on the four islands of the PvP
map, eight to each, by seat; since that night that is Bridge Wars'
arrival, four to a game, and whoever falls off there is put back where
their seat arrives, `lobby::respawn_the_fallen`, "Games", above.)

`src/lobby.rs` holds the room: seats, each a flat `Member` record — an
id, a name, a look and an `ai` flag — the very record the server sends
(`roundtown_net::Member`). Offline you are seat 0 and every other seat is an
AI, walked by `src/ai.rs`: eight seats as the app opens (`lobby::SEATS`,
which is also a game of House Builder's) and then as many as fill the town
to `roundtown_net::TOWN_BODIES`, 32 since 2026-11-01 (Hajun: "a total of 32
ppl in the map including ai, so each new player join replaces a ai"; 8
until then), on arrival spots round the pond (`lobby::TOWN_SPOTS`, 32: the
sixteen on the path and sixteen more on a ring 2 m further out,
`roundtown_net::arrival`), under 48 names, 24 for the boys and 24 for the
girls since 2026-11-02 (`roundtown_net::BOY_NAMES`, `GIRL_NAMES`, which the
server's bots go by too; Hajun: "use the more manly ai names for the boy
ais and girly cute ai names for the girl ais from the names you already
made"; `lobby::AI_NAMES`, one list, until then, and 20 until 2026-11-01;
past a side's names an AI is "Bot"). Online, the server sends whoever else is in
your channel of the town, and this device keeps the town at 32 bodies with
AIs of its own (below, "Playing online"). The cost of 32 bodies is not
measured on a phone.

- **Players come from a roster**, the way objects come from the town save:
  the town's (`lobby::Lobby`), or a game of House Builder's (`builder::Game`).
  All eight of the town's are spawned there when the app opens; a game's AIs
  are spawned when it fills and go when it ends. Either way through
  `lobby::spawn_player`, and nothing else spawns a player, yours included.
- **To move a body to another island, `lobby::send` it.** It drops the jump it
  was in, stops an AI's walk, keeps the move from being read as a stride, and
  swings the camera behind you if it is yours.
- **An AI is a player.** Same body, same collider, moved by the same
  `move_bodies`; only its `Intent` comes from `ai::Steering` (walk this far
  that way, then stop) instead of a stick. Players on the same island collide
  with each other.
- **Only your own legs follow your stick.** Everyone else's walk is read off
  how their body moved (`walk_from_motion`), so walking never has to go over
  the network: a position is enough.
- There are five looks and eight seats: you are the boy or the girl you chose
  on signing up (the boy until then), and the AIs a boy or a girl at random
  in one of three colourings each (since 2026-11-02, "The first time, you
  sign up"; red, yellow and purple in turn until then); the boy and the
  three old looks drawn as `lobby::MODEL` and the girl as
  `lobby::GIRL_MODEL` since the night of 2026-11-01 ("Models").

## You can talk to anyone in the town

Since 2026-10-31 (Hajun: "add a proximity prompt chat bubble ... add it for
every ai character in the map for now"), in `src/talk.rs`: the town's AIs
(`talk::Speaker::Townsfolk`, this device's own online) and the House Builder
(`Speaker::HouseBuilder`). People online are not spoken to.

- **One bubble at a time, over the nearest to you** (`talk::choose`;
  Hajun: "at most one prompt active at a time (nearest in front of you). No
  choosing between prompts, so no precision needed"): a small white circle
  with a black outline, its tail down and to the left, three black dots in it
  (`bubble_image`, drawn in code as the rating star is; 10% of the short
  side of the screen wide, 8 until Hajun asked for bigger that evening, and
  what is said and the replies a tenth bigger than first drawn the same
  evening: "very slightly increase the size of both the text box and the
  font size and the button"), its point over the
  head of the nearest of them within 4.5 m along the ground, whichever way
  you face (since 2026-11-02, Hajun: "it should be irrelevant where the
  player is facing, just their xy location"; within 70° of the way you
  face as well until then),
  1.85 m over their feet, where their name's foot is (`tags::OVER_HEAD`;
  1.95 until 2026-11-01, Hajun: "move its z slightly lower so its slightly
  more closer to the nametag"),
  and in sight of your eyes, no wall between. Once it is over someone it stays
  out to 5 m (and 80° round, while facing counted), unless someone else is
  half a metre nearer, so that it does not flicker between two. Being the
  only one, it takes a tap 3
  vmin wide of it. Only in the town, and never while anything else is up or
  the camera is on its way back from a face. Online it sits over a name:
  its point a name and a half's height (`tags::TAG_TEXT`) over the name's
  foot, the same way over the name however near the camera is, since the
  two stand on one point of the world; with its point 0.1 m higher the gap
  grew as the camera came in, about 1% of the screen's height at 8 m and
  3% at 3.5 m.
- **Tap it, or on desktop press E, and you talk to them** (Hajun: "zoom in
  first person view to show that ai character's front face (ai character
  pause until dismiss)"). They stop where they stand, the two of you turn to
  face each other, and the camera comes in over 0.45 s to your eyes, turned to
  their face (`CloseUp`, `close_up_view` in `src/lib.rs`), from no further than
  1.3 m from them: further off, it comes forward between you, at the height of
  your eyes. On a phone the stick and the jump button are put away. What they
  say is along the bottom of the screen, black on white inside a black
  outline, with their name on a black tab over it; what you can say back is
  over it on the right, white pills outlined in black, as the bubble is
  ("response/action dialog on right side of screen above chat dialog"). A tap
  anywhere, or on a reply, and you are done (a press is the conversation's
  wherever it lands): the camera goes back out over 0.35 s to exactly where you
  had it, they carry on, and the House Builder turns back to face out. On
  desktop the cursor is let go meanwhile, Enter says the first reply, and
  Escape or E says goodbye.
- **An AI says one of `SMALL_TALK`**, at random, never the same twice running,
  and you answer in a word, which is goodbye. The lines are mine, about the
  town (its fountain, buses, lamps, sunset, music), in plain ASCII for the
  built-in font.
- **The House Builder asks whether you want to play** (`builder::pitch`):
  Play, with its 100 coins beside it, or Later. Play goes to House Builder as
  the old dialog's Play did (`builder::Ask::Join`), and the camera cuts back
  to you rather than easing out from a face left in the town.
- Seen in the desktop build on 2026-10-31, scripted, with real touches through
  picking: the bubble over an AI and over the House Builder, both
  conversations, a tap on the world ending one, Later, and Play paying 100 and
  going to the lobby. Not yet on a phone, nor online.
