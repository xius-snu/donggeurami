# Bridge Wars' Black Market (2026-12-13 and 14)

A stall near the middle of both of Bridge Wars' maps that sells, for amethyst, four of
nine things thrown for each game; the town's map as Hajun changed it that night, with
buses that stop for nobody; and the computer's players taught all of it. Protocol 36,
APK 91. **None of it has been seen on a phone, and no person has played with it.**

**Since the afternoon of 2026-12-14 the Lucky Box is not sold** (Hajun, having played the
stall that morning: "remove lucky box item from black market - i think that doesnt add
much content"): the stall's four are thrown out of the other eight, every four as likely
as any other (`bridge_wars::black::LUCKY_SOLD`, off; `black::sold`, `black::stock`). The
box itself is kept behind that switch, as everything he has had removed is: its button,
its words, what opens out of it, its tests, and `RT_ARENA_STOCK=...,lucky` to try it
with. He took its paragraph out of `bridgewarsgameevent.md` himself. Wherever this file
and the ones beside it say "the nine", eight of them are sold. **And that day the
computer's players were taught to go for amethyst, to spend it, to buy at the stall and
to use each of the eight as he said** (seven files here, `1214-*.md`; the account of the
whole is the entry of that day at the top of `docs/bridge-wars.md`).

**Since the night of 2026-12-14 to 15 there is a third map, the volcano, with a stall of
its own** on the island in its lava (`Layout::VOLCANO`'s `black_market`;
`docs/bridge-wars-map.md`, at its top). Wherever this file and the ones beside it say
"both maps" or "the two maps", the third has what they have. What is different there for
the stall's things is in the entry of that night at the top of `docs/bridge-wars.md`: a
Knight, a Graveyard's zombies and an RC car do not cross lava, the computer's players
take no notice of a walker across it, and on every map one that has run from a parked RC
car waits it out.

**Since 2026-12-15 the Life Grip is the Lifeline, and it is you who go** (Hajun: "instead
of making ur teammate teleport to you, you teleport to your teammate, after a shrinking
timer effect like the potion effect"; protocol 39, APK 97): pressed, it is waited for as a
potion is drunk, 1.6 s at half pace, put down by a hit or a press elsewhere with nothing
spent, and then you are carried to in front of your teammate as your teammate was to you;
the computer's players use it the other way round too. `grip.md`, at its top, has all of
it. Wherever this file and the ones beside it say the Life Grip pulls your teammate to
you, that is how it was until then, and how it is with `grip::LIFELINE` off.

**Since later on 2026-12-15 whoever a Sleep Dart has put to sleep is knocked by the blow
that wakes them, as anyone awake is** (Hajun: "hm i guess someone hit by sleep dart should
be able to be knocked back, groundslam is ok."; `bridge_wars::black::dart::SLEEPERS_KNOCKED`;
protocol 39 still): so a sleeper by an edge can be punched off, and the computer's players
fight a sleeper so and follow a dart of their own up with a punch toward the void. Whoever
a Ground Slam or a bus has laid flat is knocked nowhere, as before. `dart.md`, at its top,
has all of it; wherever this file and the ones beside it say a sleeper is knocked nowhere,
that is how it was until then, and how it is with the switch off. **And the switch is off again since later
that day** (Hajun: "sleepdart should be 2 skulls, but it should not allow knockback i guess that makes it more nonop so change it back so it cant be knockback while sleeping"): a sleeper is knocked nowhere, as from 2026-12-13, and the
computer's players do not follow a dart up.

**And since later on 2026-12-15 the stall sells all eight in every game** (Hajun: "ok lets
change it so every game all 8 items are sold."; `bridge_wars::black::ALL_SOLD`; protocol
40, what a game sells being said as a set of the nine, `black::Stock`): its window has two
rows of four, the Ground Slam, the RC Bomb, the Sleep Dart and the EMP over the Graveyard,
the Knight, the Giant Potion and the Lifeline, and the computer's players choose what to
buy out of all eight, as they chose out of four. `bmcore.md`, at its top, has all of it;
wherever this file and the ones beside it say the stall's four, or four thrown for each
game, that is how it was until then, and how it is with the switch off.

**And since later on 2026-12-15 a quick tap of the Ground Slam or the Graveyard puts it
down on ground**, as one of the dynamite, the trap or the sentry does (Hajun, of the
sentry and the trap: "tap shouldnt punish by landing sentry in void, but drag should
permit", and "ye ground slam and dynamite too"; the Graveyard mine, being aimed as they
are; `utility::TAPS_LAND_ON_GROUND`; nothing sent that was not, protocol 40 still):
where a tap would have come down over the void or in lava, it comes down on the nearest
land or bridge within its reach, 2.5 to 10 m off, or is not thrown and costs nothing;
dragged, it goes where it is aimed, the void too. The entry of that day at the top of
`docs/bridge-wars.md` has all of it, the order the ground is looked for in among it.

**And since later on 2026-12-15 the Knight guards your anchor** (Hajun: "how would u make
it so knight just defends anchor", "when u tap knight, it should give u white text
notification, Knight spawned at your anchor, and the knight can just roam around while
staying in ur island or very near like on bridge and fight defenders who come near",
"infinite lasting until death", "removed from itemslo right away", "u cannot buy another
knight item while ur knight is still alive"; `bridge_wars::black::knight::GUARDS`;
nothing new sent, protocol 40 still, the button's `knight_until` saying
`knight::GUARDING` while one lives): pressed anywhere it comes beside your team's anchor,
keeps to your island and a few metres onto its bridges, goes for whoever is at the anchor
first, and lives until it is killed; the computer's players press it for what their island
wants and deal with another team's. `minions.md`, at its top, has all of it; wherever this
file and the ones beside it say a Knight comes beside its owner, follows them and lasts
60 s, that is how it was until then, and how it is with the switch off.

**And since later on 2026-12-15 a Graveyard's zombies go a minute after it is thrown**
(Hajun: "lets just do 60s limit with the timer shown both as graveyard itemslot", and of
a timer over their heads, "ye just do flicker then";
`bridge_wars::black::graveyard::GHOULS_GO`): all four of a throw go together 60 s after
it, flickering their last five seconds on every device, and the Graveyard's button stays
while any of yours stand, the seconds of those that go last over it. Sent: a unit's end
(`UnitSeen::ends`) and the button's `Kit::graveyard_until`, both new in protocol 40,
unshipped. `minions.md`, at its top, has all of it; wherever this file and the ones
beside it say a Graveyard's zombies stand until they are killed, that is how it was until
then, and how it is with the switch off.

**And since later on 2026-12-15 the stall is paid in skulls, not amethyst** (Hajun: "ok go
with the middle skull option, and adjust the black market prices accordingly as well as
bot's brains so they know how to buy it with skull"; `bridge_wars::black::skulls::SKULLS`;
protocol 40 still, a purse five long): a skull for a kill, half of one for an assist, two
for breaking an anchor, kept when you die, spent at the stall alone, the Lifeline 1, the
Sleep Dart, the Ground Slam, the EMP and the RC Bomb 2, the Giant Potion, the Graveyard and
the Knight 3; counted in halves, in a fifth row top left under the amethyst. `skulls.md`
has all of it; wherever this file and the ones beside it say the stall's things cost
amethyst, or what is kept of amethyst for the Aura Sword, that is how it was until then,
and how it is with the switch off.

**All of that of 2026-12-15 is shipped since its evening** (`1a66eee`, and `a9a050c`
putting Bridge Wars' chat under the skull row; protocol 40, APK 99; the server deployed at
13:14:43 UTC: `docs/online.md`, `docs/building.md`). Not seen on a phone; nobody has played
it but the computer's players.

**And since later still on 2026-12-15 what the computer's
players buy at the stall, and how keenly they go there, answers the game as it stands as
well as who they are** (Hajun: "the ai should work with that 8 item version rather than 4
random"; `bots::black::situations`, seven cases and three ways of buying, each behind a
switch of its own; nothing sent, protocol 40 still: `c150d88`, deployed at 15:15:12 UTC
that day, 00:15 on the 16th here, a server deploy alone, and offline since APK 100):
`1215-situations.md` has all of it.

**On 2026-12-16, after Hajun played the volcano with a computer's player on his team**
(nothing sent changed, protocol 40 still; online since the server's deploy at 11:32:07 UTC
that day, offline and on the phone since APK 101):
- **The Sleep Dart costs one skull** ("also make sleepdart cost 1 skull not 2 skull";
  `skulls.md`, at its top). An app of before still shows two.
- **The stall's window shows the cheapest first** ("order the blackmarket shop stall by
  increasing price order"; `market::PRICE_ORDER`; `bmcore.md`, at its top): the Lifeline,
  the Sleep Dart, the EMP and the Ground Slam over the RC Bomb, the Giant Potion, the
  Graveyard and the Knight, A to Z within a price (mine). The device's alone, from APK 102.
- **An RC car the computer's players drive is never left standing** ("his rc car just stood
  still on our own bridge without moving until it exploded"; `car::ROAMS`, `car::DRIVES_ON`;
  `1214-car.md`, at its top). With nobody to chase it goes about whatever it can get to,
  and its driver, hit or pressed, blows it up or drives on, never letting go of the stick.
- **A potion's drink and the Lifeline's wait are put down by a blow and no longer by a
  sentry's shot or an anchor's laser** ("any item like potion drinking kind of thing should
  not be canceled by a sentry attack or anchor laser attack"). Yours and the computer's
  players' alike: the entry of that day at the top of `docs/bridge-wars.md`.
- **The computer's players now and then play two things as one, a combo** ("there should
  be some combo plays as well sometimes, black market + blackmarket, or even regular item +
  black market combos. sometimes."; `bots::black::combos`, a switch to each). The combos are
  mine, five of them on:
  - a Sleep Dart, then a fireball at someone out on a bridge as they sleep;
  - a Sleep Dart, then the RC Bomb;
  - a Giant Potion, then the Ground Slam;
  - the Lifeline, then the Ground Slam;
  - an EMP, then the Graveyard on the island it raids.

  A sixth, a Sleep Dart then a stick of dynamite, is off: it was never played in 200 games.
  How a bot comes to hold both halves, and how often it plays them, are mine too. Over a
  hundred games a map they come 0.37 times a game, in about a third of games, nearly all of
  them the giant's slam. `1216-combos.md` has all of it, and what would make them come
  oftener.

This file is the account of the whole of it. Each part has its own file here, written by
whoever built it and added to by whoever checked it:

| File | What |
|---|---|
| `ITEMS.md` | what was to be built: Hajun's words for the nine, and every call the integrator made where he had not said, as the builders were given it |
| `bmcore.md` | the stall, what it sells (four of nine thrown for each game until 2026-12-15, all eight since), the buttons, the Lucky Box |
| `bmhooks.md` | what the nine share: bodies that are nobody's seat (units), lying down of three kinds, things switched off (jams) |
| `bmmaps.md` | the two maps' stalls, the town's map as re-exported, buses that stop for nobody, the amethyst's rates and dynamite's falling |
| `slam.md`, `rc.md`, `dart.md`, `emp.md`, `minions.md` (the Knight and the Graveyard), `giant.md`, `grip.md` | the things |
| `bots.md` | the computer's players: what they buy, how they use each of the nine, how they answer them |
| `skulls.md` | what the stall is paid in since later on 2026-12-15: skulls, how they are earned, kept, shown and spent |
| `1215-situations.md` | what the computer's players buy at the stall, and how keenly, by the game as it stands as well as by who they are (task 5 of the rework, later on 2026-12-15) |
| `1216-combos.md` | the computer's players' combos, two things played as one, of 2026-12-16: which, how a bot comes to hold both, how often, measured |
| `1214-centre.md`, `1214-purse.md`, `1214-fight.md`, `1214-car.md`, `1214-summons.md`, `1214-blasts.md`, `1214-wards.md` | the computer's players' round of 2026-12-14, a file to each part: amethyst and the middle of the map; what they spend and buy; the Ground Slam, the Sleep Dart and the Giant Potion; the RC Bomb; the EMP, the Graveyard, the Knight and the Life Grip; dynamite and the fireball; where traps and sentries go |

## Hajun's words

2026-12-13, in the evening, with nine paragraphs he had written into
`bridgewarsgameevent.md` under "Black Market Items (choose 4 random items from this list
each game)":

> "first i made some slight adjustment to amethyst generator rates per level. also
> dynamite's bridge breaking speed. both are in bridgewarsgameevent.md. there is also
> modification to the 2 bridgewars map, and it has a black market stall near the center of
> the map. they should contain these items. [the nine] black market item - 4 of these items
> should be chosen at random on each game with no separate anouncement. add these items on
> parallel workflow so u can do it faster, efficiently, and also good quality, and also
> update the bots to use these accordingly too, and then build apk and push to git and
> deploy server when you are done."

And while it was being built:

- 21:59: "groundslam should deal some damage too like maybe 20dmg."
- 23:03: "also i made some change to pvptownmap like moving the islands a bit closer to
  center and also putting a gap between the inner amethyst semicircles. i also want some
  code change for that map - bus will no longer stop even if player is in crossway. adjust
  the bots so the strategy works with the reworked map."
- About 23:10: "also in the pvptownmap, if u bridge from the crosswalk part, it will be
  0.25m lower than the path2 or the center circle, so make it so even if u bridge from
  crosswalk part the bridge will be 0.25m higher so that u still can connect with the
  other parts i guess."
- 23:13 to 00:19, with an export of the town's map each time: "ok i joined them back and
  re-exported", "i made minor modifications to pvptownmap", "i modified pvptownmap a bit
  again adjust everything related to it accordingly too.", "not gonna change pvptownmap
  again", "ok i lied. noww im not gonna change pvptownmap again", "adjust the bots
  strategy and etc accordingly to this modified final map", and of the last, at 00:19 on
  2026-12-14: "oh i didnt mean for the four stone steps to be low, so i moved it up 0.25m
  and reexported it". **That export is the town's map.**
- About 02:08 on 2026-12-14, of the RC Bomb: "ye rc bomb can do some knockback on
  detonation too."

## How it was built

By lanes, each a session in a worktree of its own with a written brief, as he asked ("on
parallel workflow"): first a frame (`bmcore`), the shared hooks (`bmhooks`) and the maps
(`bmmaps`), merged into one base; then the seven lanes of the things on that base, each
followed by a checker that first finds and then mends; the computer's players in two
sessions, the first while the things were still being built; and an integrator, who
wrote the briefs and `ITEMS.md`, merged everything and looked at the whole. What two
lanes' work did to each other, and what the integrator mended at the merge, is under
"The merge" below.

## What there is

**The stall and the four** (`bmcore.md`). Each map has a black stall near its middle
(`Layout::black_market`: on the town's map on the island in the void, on Mars inside the
dome), opened by standing in its outline as the other two shops are. It sells four of the
nine, thrown for each game by the server (offline the device) from the game's seed, the
same four for everyone, said nowhere but on its cards (`bridge_wars::black::stock`,
`Outfits::stock`, told in `Tell::Seated` and `Tell::Back`). All nine cost amethyst and go
on the five buttons; what is aimed has the four ticks on its button's rim.

| Thing | Amethyst | Most held | In a line |
|---|---|---|---|
| Ground Slam | 2 | 2 | aimed as dynamite: you leap to where you aimed and lay every enemy there flat for 2 s, 20 off each |
| RC Bomb | 3 | 1 | a small car you drive with the stick for 20 s and blow up: 55, a knock, a 5 m hole in a bridge |
| Sleep Dart | 1 | 3 | aimed as the fireball, narrower: the first enemy it meets sleeps 5 s, or until hurt |
| EMP | 2 | 3 | a ring 12 m round you for 8 s: every enemy sentry, anchor's laser, trap and blindness trap it reaches is off until 13 s after the press |
| Graveyard | 3 | 2 | aimed as dynamite: four zombies of yours rise in its ring, half a second apart |
| Knight | 3 | 1 | a copy of you, "{name}'s Knight", 80 health and a Silver Sword, for 60 s |
| Giant Potion | 2 | 1 | 10 s twice the size: knocks twice as far, knocked half as far, 50 more health, 0.8 of the pace |
| Lucky Box (not sold since 2026-12-14) | 2 | one to a button | opens into one of the other eight, sold that game or not |
| Lifeline (the Life Grip until 2026-12-15) | 1 | 2 | waited for as a potion is drunk, then carries you through the air to in front of your teammate (until then: pressed, it pulled your teammate to in front of you) |

**What they share** (`bmhooks.md`): a body that is nobody's seat and has health is a
*unit* (a Knight, a Graveyard's zombie, in code a ghoul, an RC car), kept by
`bridge_wars::Units` on both hosts, hit, blasted and shot as an anchor or a sentry is,
its kills its owner's; lying down is of three kinds (`bridge_wars::Down`: run over,
slammed, asleep), one rule for which takes over which and what wakes whom; and a thing
switched off is a *jam* (`bridge_wars::Jams`), which the EMP is made of.

**The town's map** (`bmmaps.md`, `docs/bridge-wars-map.md`): the teams' islands 125 m
out (130 until now); the inner arcs of path with a gap of void on each diagonal; the
island in the void 7.2 m round with the stall on it; four stone steps round it, 9.5 to
14.3 m out on the diagonals, a short jump from it. **Its buses stop for nobody**
(`bridge_wars::STOPS_AT_CROSSINGS`, off). The amethyst's Tier II and III are one every
45 and 30 s; dynamite's falling bridge begins 0.2 s after the blast and runs at 8 m/s
quickening to 16.

**A bridge begun on the road** (his ask of 23:10): nothing had to change. Every plank
lies at the paths' height wherever its bridge begins (`nav::PLANK_TOP`), so one begun on
the low road joins the path, the arcs and the island; a body steps up onto it. Walked on
and off in a hidden run.

**The computer's players** (`bots.md`): they buy at the stall by who they are, use each
of the nine for what it is for, and answer other people's: `shared/src/bots/black.rs`.

## The merge

Each lane was built against the frame and the hooks alone and saw nobody else's thing.
Put together on one branch, in the order the enums and `protocol()`'s registrations
keep, this is what met, and what the integrator did about it. Every line of it is the
integrator's call.

**Two lanes writing one thing**

- The EMP's lane and the Knight's each named a method of the server's game
  `tell_rings`: `tell_emp_rings`, `tell_graveyards`.
- The Ground Slam's lane and the Life Grip's each wrote `Squad::carried` (a computer's
  player's brain told where something else has put its body): one function now, the
  grip's, which lets go of all the slam's let go of.
- `Tell`'s new variants stand before `Tell::Lucky` in the order they were merged
  (`DartThrown`, `DartStopped`, `Slam`, `Slammed`, `Grip`, `Rc`); `Ask::Rc` is the last
  `Ask`; `EmpRings` and then `Graveyards` are registered after `Jammed`.
- A body's `Health` on the device gained a field from the Giant Potion (`room`, the 150
  a giant's bar is drawn out of) and one from the Life Grip (`spared`, nothing taking
  any of it in a pull offline): tests of other lanes that built one by hand were mended
  at each merge.

**Things acting on each other**

- **A giant's blow on a Knight, a Graveyard's zombie or an RC car knocks it twice as
  far**, as it does a person (`Units::strike_hard`, `giant::knock_given`), on the server
  and offline; and **a giant Knight is knocked half as far** by anything
  (`Unit::knocked`, the one place a unit's knock goes through).
- **A giant Knight is twice a person, not four times**: the potion's own growing leaves
  every unit out, the Knight's lane growing its own (found by the checker of the whole
  reading the two together; a device test).
- **Offline a giant Knight's blow on a person is doubled**, as the server's is.
- **An RC Bomb's blast knocks by one rule on both hosts** (`black::rc::knock_of`: one
  and a half times a fireball's), a person, a computer's player and a unit alike, a
  giant's halving after it.
- **A Life Grip ends the Ground Slam of whoever it pulls**, which comes down on nobody
  (the server's `Game::slam_cut`; on the device the slam's hold on the body goes as the
  pull's begins; offline the leap is dropped): the two would have flown one body, and
  the slam still have come down where its slammer no longer was. A server test, which
  fails without it.
- **Whoever drives an RC car and is pulled by a Life Grip drives on**: frozen as a
  driver again once down, and free if the car ended while they flew (the pull took its
  own hold off at its end, and the car's with it). A device test.
- **Nothing is used while a Life Grip pulls you**, offline as the server refuses it
  (the grip's checker and the integrator each wrote it; one guard now).
- **A Life Grip with no ground by whoever presses it is refused, nothing spent**
  (Hajun: "on solid land or bridge: not void"): until the merge the teammate came to
  the presser's own feet whatever was under them, and the grip's checker saw a falling
  computer's player pull its teammate down after it. Tests in `shared/` and the server.
- **The Lucky Box gives all eight**: its test's list of things not built yet emptied
  as each lane merged, and is gone.

**Tests that met the new map**

- A Ground Slam test aimed "into the void" from the island in the void, which the last
  export made 7.2 m round with stone steps beside it: its landing was back on a rim. The
  test now asks for no ground within 2 m of where it comes down. The thing was right.
- The Knight's lane's tests were written on the map of 18:00 and pass on the last.

**Left as they are, to be told**

- **A Sleep Dart flies through what stands on a map** (Mars' rocks and dome walls, a
  tree, a stall) as the fireball does: the server knows the ground the computer's
  players walk and not what stands on it. Only ground it flies into stops one.
- **The EMP's X over an anchor lies under the anchor's bar** from straight overhead:
  its four arms show round the bar.
- A body pulled by a Life Grip over a pad or over what the dead dropped picks it up.

## Calls that were the integrator's

Hajun's nine paragraphs say what each thing is. Everything he had not said was decided
before the lanes began and written down as they were given it: **`ITEMS.md`, beside this
file, is that list, thing by thing**, and each lane's own file says which further calls
were its builder's. The ones most worth his eye:

- **The Knight's "iron sword" is the Silver Sword**, the middle one of the three there
  are: no sword in the game is called iron.
- **A Sleep Dart flies through what stands on a map**, as the fireball does, and is
  stopped only by ground it flies into ("The merge", above).
- **The EMP's ring goes with whoever pressed it** and ends at their death; what it
  reaches is off until 13 s after the press (his 8 s and 5 s) wherever the ring is by
  then; it touches no Knight, zombie or car.
- **The Lucky Box gives any of the other eight**, sold at that game's stall or not.
- **A Graveyard's zombies stay until killed**, eight of one thrower's at most; they are
  sudden death's zombie to look at, with a bar in their team's colour.
- **The Life Grip takes 0.6 s and a second for every 60 m, 1.6 s at most**, nothing
  touching the one pulled meanwhile, out of a fall into the void too; they come down
  1.5 m in front of you, or on ground within 3 m beside you, or at your own feet where
  those stand on something; **with no ground by you at all it is refused, nothing
  spent** ("The merge", above).
- **A Ground Slam lays flat within 3 m of where it comes down**, and is refused,
  nothing spent, from deep under an edge (more than 5 m up to where it would land).
- **An RC car's blast knocks one and a half times as hard as a fireball's** (he said
  "big knockback"; how big is the builder's). Its 12 m/s is half way between a person's
  run and a speed potion's, and its 2.3 m the ring a potion begins with, both as he
  asked.
- **Where the stall stands**: on the town's map on the island in the void; on Mars
  inside the dome (his models have it there; `Layout::black_market` is read off them).
- **A bridge begun on the road needed nothing** ("What there is", above).
- No sound for any of the nine: there is no sound for a blast, a dart or a spell among
  the game's effects yet.

## Switches and knobs

| Name | Where | What |
|---|---|---|
| `bridge_wars::STOPS_AT_CROSSINGS` (off) | `shared/src/lib.rs` | the town's map's buses stopping short of a crossing with a player on it, as they did until now |
| `bots::black::BUYS_AT_THE_STALL` (on) | `shared/src/bots/black.rs` | the computer's players buying at the black stall at all |
| `RT_ARENA_STOCK=slam,dart,emp,knight` | server and offline | every game's stall sells these four. **A release server reads it too: never in the VM's env** |
| `RT_BM_TRY`, `RT_EMP_TRY` | a debug server only | the lanes' try-out lines; compiled out of a release build |
| `RT_STALL=off` | the whole-games test | the same games with nobody buying at the stall, to measure against |
| `RT_ARENA_MAP=town\|mars` | as before | which of the two maps |

The scripts and the driver the lanes looked at their things with (taps and lines read
from a file by a throwaway module, pictures taken hidden), and the pictures, are kept
outside git, beside the checkout: `RoundTown-wt\harness\driver-1213\` and
`RoundTown-wt\scratch-<lane>\`.

## Checked, and where

**Unit tests, on the tree that lands** (the integration worktree beside the checkout, at
the landing commit but for the docs' last numbers; its Knock Off files the commit's own,
not the other session's uncommitted ones): the game's 804 (`cargo test --lib`),
`roundtown_net`'s 521 and the server's 315, none failing. (The server's first run
there had one failing: a test of the RC Bomb's that stood in for a computer's mind, which
since part B of the bots drives its car itself each frame and had it stand; the test now
keeps that mind out, `old_bots`, the mind's own driving being in `tests/black_bots.rs`.) Of them this work's: the rules of each of the nine in
`shared/src/bridge_wars/black/`, whole flows through the server's `Game` for each (a
person's seat and a computer's, every refusal with nothing spent), the hooks (units, lying
down, jams), both maps' `Layout` read off the models, and the device's own pieces.

**Each part, by whoever built it and then by its checker**, in hidden runs of the desktop
build (`RT_BACKGROUND=1`), pictures looked at enlarged. Each part's file says exactly what
was seen and what only tested:

| Part | Offline (the device hosting) | Against a server on this PC |
|---|---|---|
| The stall, the buttons, the Lucky Box | the town by day and by night, Mars by night | one copy, the town by day |
| Units, lying down, jams | the town by day and by night | two copies |
| The maps, the buses, the crosswalk | the town's map, by day and by night; whole games, 100 a map | not run |
| Ground Slam | the town by day and by night, Mars by day, the escape by a Leap Potion; its checker read and tested, no run | two copies, by day and by night (the slammer and its teammate looking on) |
| RC Bomb | the town by day and by night, Mars; a computer's seat; a bridge with a hole | two copies, the teammate watching |
| Sleep Dart | the town by day and by night, Mars | two copies |
| EMP | the town by day, Mars by night; its checker by night | two and three copies, the town by day, Mars by night |
| Knight, Graveyard | the town by day, Mars by night | three copies, by day and by night |
| Giant Potion | the town by day, Mars by night, the pace measured | two copies, the town by day and Mars by night; not run again after its checker's mends |
| Life Grip | the town by day, Mars by night | two copies, across the map and through the dome |

**The whole, by a session that built none of it**: part A read every lane's work against
every other's and found what is under "The merge"; part B ran them together, hidden:
14 runs on the commit that first had all nine (`a0eb648`), offline on both maps by day and
by night and once with two copies against a server on this PC. Seen: a giant Knight twice
a person; a Life Grip on a slammer in the air (the slam coming down on nobody) and on an
RC car's driver (driving on once down, free if the car ended meanwhile), offline and
online; an RC Bomb's blast on a sleeper, a giant (knocked exactly half as far), someone
lying flat, a Graveyard's zombie and a teammate (untouched); twenty Lucky Boxes opened, a
Slam, a Grip and two RC Bombs among what came out, each then used; a slam on sleeping
units; an EMP's ring round a car, a Knight and a zombie (left alone); a grip on a teammate
who was a giant lying flat; a device coming back (`Tell::Back`) to a car, a Knight and a
sleeper; the EMP's X over an anchor by night; and a game of the computer's alone on the
town's map for 230 s. **No new fault found.** Not run: three copies at once, a watched
game on Mars, a game to its scoreboard.

**The computer's players**, by whole games of the server's own harness on both maps, the
same seeds with the stall and with it shunned (`RT_STALL=off`): part A, six of the nine, seeds 100 to 199, 100 games a map each way: games end as they did
(the town 728 s against 730, Mars 812 against 815), none drawn, nobody walking off an
edge, someone at the stall in every game, each of the six bought and used by 4 to 12 of
the sixteen kinds, Grandmaster first over Bronze in 29 of 30 and 30 of 30. Two of its
bars were missed and are as they are: **the EMP is pressed in 3 of the 45 games on the
town's map that sold it** (9 of 45 on Mars), and a third of Giant Potions land no blow on
a player. Part B joined the Ground Slam, the Life Grip and the RC Bomb, with seven
whole-flow tests, and had played its first hundred games (the town, with the stall: 728 s,
none drawn, 15 slams laying 13 players flat, 15 cars catching 10 players, one grip) **when
the PC restarted itself at 05:23** (Windows, out of Modern Standby); what was left of the
night went to shipping, so the three's rates are as first written, a hundred games on Mars with them played on the landing commit after the restart (808 s, none drawn, nobody walking off an edge; a slam in 15 of the 28 games that came by one, a car in 21 of 28, a grip in 10 of 30), and no
computer's seat has been watched slamming, gripping or driving (`bots.md`, at its top).

**The integrator**: every merge type-checked and the three suites run after it; the joins
of "The merge" each with a test, the Life Grip's on a slam shown to fail without it;
and the build that lands, the test driver out of it, run hidden as a game of the computer's alone, offline, on the Intel card: the town's map for 170 s with the Ground Slam, the RC Bomb, the Life Grip and the Lucky Box at the stall, and Mars for 150 s with the RC Bomb, the Ground Slam, the Life Grip and the EMP, neither log with a panic, an error or a warning in it (no pictures taken: nothing of those two runs was looked at).

## Not checked

- **Nothing on a phone**, and nothing on an iPhone's build (no tag; type-checked for it on this PC, `mobile/ios/check_on_windows.sh`'s check, which passes and links and runs nothing).
- **Nobody has played a game with any of it.** Two copies against a server are one PC's
  accounts on one team; a person of another team hit by a person's thing is in the
  server's tests alone.
- No game on the VM: after the deploy, this PC's own account online in the town.
- The frame rate and the heat of a phone with a ring, a Graveyard and a Knight about.
- No sound for any of the nine.
