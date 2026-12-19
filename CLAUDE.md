# 동그라미타운 (RoundTown)

A third-person 3D world in Bevy 0.19, zoomed into first person all the way
in: a lobby town everyone walks about in, and minigames entered from it. One
codebase, three targets: Windows (`src/main.rs`), Android (`mobile/android`,
a cdylib built with cargo-ndk), iOS (`mobile/ios`, a Rust binary Xcode
bundles). It plays online against a server in Seoul (`server/`; `shared/` is
`roundtown_net`, what the two sides say and the rules both go by).

**What matters now** (Hajun, 2026-11-14): the main lobby, Round Town, and
Bridge Wars. House Builder, the build-battle game, is stalled but for what
Hajun asks (on 2026-11-29: built as your plot of the town is; on
2026-12-05: people alone, the town's house; "House Builder" below): keep
it working, and spend nothing on it unasked. Since 2026-11-18 the selector has
the four games Hajun asked for that day, each played at a table: Blend In,
Knock Off, Bridge Race, Last Stand (`docs/minigames.md`). Having played
them (2026-11-19), Hajun likes Bridge Wars and Knock Off and had Bridge
Race's and Last Stand's cards turned off (`games::OFF`, since APK 44):
spend nothing on those two unasked. Since 2026-11-30 the selector is his
picture's three cards, Blend In's off too.

As of 2026-12-19: `PROTOCOL_VERSION` 45 (since later that afternoon:
the city's `Plane.020` on the grid, below; so **APK 115 and older are
told to update**), **APK 116** (`versionCode`, built 17:34 on
2026-12-19 here, `docs/building.md`: the city's roofs flat as Hajun
exported them, the ledges under its middle's corners nothing to
people, and `Plane.020` on the grid, its card in the map vote cut from
his new picture), and
the server deployed at 08:37:12 UTC on 2026-12-19 (17:37 here, nobody
on it) with everything in `server/` and `shared/`
(`docs/online.md`; the binary before kept as `.prev-2026-12-19b-44`,
the database dumped to `before-45-2026-12-19.dump`); before it at
06:54:22 UTC on 2026-12-19 (15:54 here, the city's roofs flat;
`.prev-2026-12-19-43`, `before-44-2026-12-19.dump`), at
21:49:55 UTC on 2026-12-17 (06:49 on 2026-12-18 here, the map vote;
`.prev-2026-12-18-42`, `before-43-2026-12-18.dump`), at
18:54:05 UTC on 2026-12-17 (03:54 on 2026-12-18 here, the city;
`.prev-2026-12-18-41`, `before-42-2026-12-18.dump`), at 13:52:30 UTC
on 2026-12-17 (22:52 here, the town's grid baked again; `.prev-2026-12-17d-41`,
`before-town-grid-2026-12-17.dump`), at 19:23:02 UTC on
2026-12-16 (04:23 on 2026-12-17 here; `.prev-2026-12-17c-40`,
`before-41-2026-12-17.dump`), at
15:34:23 UTC on 2026-12-16 (00:34 on 2026-12-17 here, the Knock Off
work of 2026-12-10 and of the night of 2026-12-16;
`.prev-2026-12-17b-40`, `before-ko-spread-2026-12-17.dump`), at
15:16:04 UTC on
2026-12-16 (00:16 on 2026-12-17 here; `.prev-2026-12-17-40`,
`before-slides-2026-12-17.dump`), at 11:32:07 UTC on
2026-12-16 (20:32 here; `.prev-2026-12-16b-40`,
`before-combos-2026-12-16.dump`), at 15:15:12 UTC on
2026-12-15 (00:15 on 2026-12-16 here; `.prev-2026-12-16-40`,
`before-situations-2026-12-16.dump`), at 13:14:43 UTC on
2026-12-15 (22:14 here; `.prev-2026-12-15c-39`,
`before-40-2026-12-15.dump`), at 21:26:11 UTC on 2026-12-14
(06:26 on 2026-12-15 here; `.prev-2026-12-15b-38`,
`before-39-2026-12-15.dump`), at 18:32:24 UTC on 2026-12-14
(03:32 on 2026-12-15 here; `.prev-2026-12-15-38`,
`before-way-home-2026-12-15.dump`), at 15:26:34 UTC on
2026-12-14 (00:26 on 2026-12-15 here; `.prev-2026-12-15-37`,
`before-38-2026-12-15.dump`), at 12:28:27 UTC on 2026-12-14
(21:28 here; `.prev-2026-12-14-37`, `before-bots-2026-12-14.dump`), at
09:41:01 UTC on 2026-12-14
(18:41 here; `.prev-2026-12-14-36`, `before-37-2026-12-14.dump`), at
00:43:46 UTC on 2026-12-14
(09:43 here; `.prev-2026-12-14-35`, `before-36-2026-12-14.dump`), at
10:45:39 UTC on 2026-12-12
(19:45 here; `.prev-2026-12-12-33`, `before-35-2026-12-12.dump`), at 17:28:43 UTC on 2026-12-11
(02:28 on 2026-12-12 here; `.prev-2026-12-12-32`,
`before-33-2026-12-12.dump`), at 12:56:00
UTC on 2026-12-11 (21:56 here, before season 2 closed at 15:00 UTC;
`.prev-2026-12-11-31`, `before-32-2026-12-11.dump`) and at 12:15:39 UTC
on 2026-12-08
(21:15 in Korea, before season 1 closed at 15:00 UTC) with
everything in `server/` and `shared/` (`docs/online.md`), the binary
before kept as `.prev-2026-12-08-30` and the database dumped before it
(`/var/backups/roundtown/before-31-2026-12-08.dump`); and again at
17:15:37 UTC on 2026-12-09 (02:15 here) with Knock Off's computer players
of 2026-12-10, below (`.prev-2026-12-10-31`,
`before-ko-bots-2026-12-10.dump`), and at 13:26:02 UTC on 2026-12-10
(22:26 here) with their calming off (`.prev-2026-12-10b-31`,
`before-ko-bold-again-2026-12-10.dump`). **All of it
committed and pushed, up to APK 116**, those players and those of
2026-12-16 among it, but
the music's and the sound effects' files (`assets/sounds/`,
kept out of git, `.gitignore`; **in the repository locked, for the
iPhone's build**, since 2026-12-02, `mobile/ios/sounds/`):
**Hajun's city of the afternoon of 2026-12-19** (protocols 44 and 45,
APKs 114 to 116, deployed; **nobody has played the flat roofs**): his `pvptownmap5.glb`
with no rims, every roof flat to its edge at the land's height and all
on it half a metre higher, `Layout::CITY.sunk` nothing; one sapphire
pad he left half a metre low raised in the `.glb`, and by him in his
`.blend` at 16:05, which exported as he exports is that `.glb` to the
byte; and a lip under each of the middle
roof's cut corners, two metres down, nothing to anyone since APK 115, a
body over one falling on past it (his "ye just fix it in code";
`docs/maps-and-collision.md`, `docs/bridge-wars-map.md`); and
`Plane.020`, a bare roof he had 6.9 m off the grid, on it as he
exported it at 17:18, the city's card cut again from his new picture.
**Hajun's bug of the afternoon of 2026-12-18**, the skulls and the chat
under the island on his friends' iPhone 16 and 17 Pro Max (no APK, no
deploy; **not run on an iPhone**): the safe area asked of UIKit itself,
and an iPhone with Face ID held to 68 points a side whatever it says
(`safe::IPHONE_SIDES`); House Builder's results kept clear too
(`docs/town-hud.md`).
**Hajun's map vote of the small hours of 2026-12-18** (protocol 43, APK
111, deployed; the atoll's card "Beach" since APK 112, his word; the
tick plain to see, the white edge going round with it, since APK 113;
twenty games fought after it on the VM on 2026-12-18, one or two
people in each): before every game of
Bridge Wars, as Overwatch 2 votes and as his three designs have it,
three of the four maps and Random Map, ten seconds, the computer's
players voting after the people in their shares, a tick going round
the votes to the one drawn, the winner gliding to the middle and then
its waiting room (`docs/bridge-wars.md`).
**Hajun's asks about the slides of the small hours of 2026-12-18**, APK
108 on his phone (APK 110, no deploy: nothing of `shared/` or `server/`
changed; **not seen on a phone**): nothing a rider does posed, the body
going as the slope and the water take it and its limbs limp, by Earth's
physics; lying down, and carried by the stream from that moment; a
second and a half's lie where you come down, sunk there since later
that morning (his: "dont make it float up. just stay sunk until
animation end"; afloat in APKs 110 to 112, mine) (`docs/town.md`); and
**his bug in the pond**, its unseen walls gone
(`docs/maps-and-collision.md`).
**Hajun's ask of the small hours of 2026-12-18, a fifth map** (protocol
42, APK 109, deployed; played by people in five games on the VM on
2026-12-18, with the rims; flat since APK 114, above):
Bridge Wars on his `pvptownmap5.glb`, the city, a quarter of the games
each with Mars, the volcano and the atoll, its computer's players
playing it by leanings of its own (`docs/bridge-wars-map.md`,
`docs/bridge-wars.md`).
**Hajun's asks about the slides of the night of 2026-12-17**, APK 106
on his phone (APK 108, no deploy: nothing of `shared/` or `server/`
changed; ridden on his phone): each ride worked out as it goes and
no two alike, slowly from a trough's top, lying down and pushing along;
head or feet first, on the front or the back; the water's push, so that
the red slide's rise is topped by its dip's speed; limbs of nine kinds,
a third of the rides absurd (the pushing along and the kinds of limbs
off since APK 110, above); everyone else seeing the ride you have
(`docs/town.md`). With it **Mars in his redder colours**, his export of
23:46 that night, four materials and no geometry, committed unasked,
mine (`docs/bridge-wars-map.md`). **His bug of that evening** (APK 107,
no deploy): the town's pond one colour, no sea under it
(`docs/rendering-and-frame-rate.md`). **His ask of that evening** (APK
106, deployed for the town's grid; ridden on his phone): the slides as
he changed them, the two taller over rises, the pads in the slides'
colours, the highest ending in a whirlpool, ridden round its bowl and
down the hole (`docs/town.md`, `docs/maps-and-collision.md`).
**Hajun's ask of the small hours of 2026-12-17, a fourth map** (protocol
41, APK 105, deployed; played by people in six games on the VM on
2026-12-18): Bridge Wars on his `pvptownmap4.glb`, the atoll, a third of the games
each with Mars and the volcano, its computer's players playing it by
leanings of its own ("make it the available map" taken as one of those
thrown, mine; `docs/bridge-wars-map.md`, `docs/bridge-wars.md`).
**Hajun's asks about the slides of the small hours of 2026-12-17**
(APK 104, no deploy: nothing of `shared/` or `server/` changed; **not
seen on a phone**): ridden half as fast again; walked into from a
platform, the bubble off; any trough stood on sweeping you down it, so
that the pads are the only way up; a moment's lie in the pond at the
bottom, which everyone sees; the lone blue piece, hidden in his
`.blend`, out of the pond (`docs/town.md`, `docs/maps-and-collision.md`);
and Bridge Wars' end no longer saying "Someone walked into your blind
trap!" (`docs/bridge-wars.md`).
**Hajun's ask about Knock Off of the night of 2026-12-16** (deployed,
committed and pushed, APK 104; **nobody has played it**): its computer
players, who had clumped in the middle before the game, go out near the
edge and keep apart, as people stand (`loiter::SPREADS`;
`docs/knock-off.md`).
**Hajun's second town, asked for on the night of 2026-12-16** (APK 103,
deployed, protocol 40 still; **not seen on a phone**): the town his
`roundtownmapv2.glb`, its pond's fountain three water slides, ridden: a
bubble at a chute's mouth, then on your back down it, limbs loose, shot
into the pond and yours again as you land, everyone in your channel
seeing you in it (`docs/town.md`). Before it,
**Hajun's six asks of 2026-12-16, having played the volcano** (protocol
40 still, nothing sent changed, APK 101, deployed; an app before it
shows the dart at 2 skulls; **not seen on a phone, nobody has played
them**): Bridge Wars on Mars and the volcano alone, for now; the Sleep
Dart 1 skull; a potion's drink or the Lifeline's wait no longer put down
by a sentry's shot or an anchor's laser; and the computer's players'
RC car never left standing, their going on through the air as they jump
a gap, and now and then their playing two things as one, a combo
(`docs/black-market/1216-combos.md`, `docs/bridge-wars.md`); and,
later, the Black Market's window the cheapest first (APK 102). Before
them, **Hajun's asks of 2026-12-15, after his girlfriend never bought at the
Black Market** (protocol 40, APK 99, deployed; **not seen on a phone,
nobody has played it**): all eight of its things sold every game, **paid
in skulls** (1 a kill, 0.5 an assist, 2 an anchor broken, kept on death;
his prices, 1 to 3), the Knight guarding your anchor until it is killed,
a Graveyard's zombies gone a minute after the throw, a tap of what is
thrown to land landing on ground, the aim's four ticks four small
triangles, and the computer's players buying and using it all so, and
since that night buying by the game as it stands too (deployed, offline
since APK 100; `docs/black-market/README.md`, `skulls.md`,
`1215-situations.md`); his new prices and
rarities in the shop, everyone beginning with the Gen and 3,000 coins,
the shop and the bag A to Z within a rarity (`docs/bag.md`); seasons of
four weeks, season 4 ending 2027-01-12 in Korea (`docs/ranks.md`).
Before them, **Hajun's ask of the night of 2026-12-14** (done on 2026-12-15;
protocol 39, APK 97, deployed; **not seen on a phone, nobody has
played with it**): the Black Market's Life Grip turned round and called the
Lifeline: pressed, it is waited for as a potion is drunk, and then you
are carried to your teammate, where it pulled your teammate to you; the
computer's players use it so too (`docs/black-market/grip.md`). Before
it, **Hajun's asks of the small hours of 2026-12-15** (APK 96, deployed,
protocol 38 still; **not seen on a phone**): the volcano's lava drawn as
lava, a dark crust in plates with glowing cracks that shift slowly, its
glow on the rock by it and lights over it by night
(`docs/rendering-and-frame-rate.md`); and the computer's players, hurt,
getting away over a map's jumps and no longer standing still by whoever
is on them, which he saw on the volcano (`docs/bridge-wars.md`). Before
them, **Hajun's ask of the evening of 2026-12-14** (done in the night to
the 15th; protocol 38, APK 95, deployed; **not seen on a phone from
here**): every game
of Bridge Wars on one of three maps, a third each, his third among
them, a volcano (`pvptownmap3.glb`), whose lava kills and which the
computer's players play by leanings and jumps of its own
(`docs/bridge-wars-map.md`, `docs/bridge-wars.md`). Before it,
**Hajun's asks of later that afternoon** (APK 94, deployed, protocol 37
still; **not seen on a phone, nobody has played against them**): the
Lucky Box out of the Black Market, and the computer's players of Bridge
Wars after amethyst more, about the middle of the town's map, spending
what they hold, buying at the black stall and using each of its things,
their dynamite, sentries and traps as he said for each
(`docs/bridge-wars.md`). Before them,
**Hajun's ask of the afternoon of 2026-12-14** (protocol 37, APK 93,
deployed; **the cap itself not seen on a phone**): a punch thrown no
oftener than seven times a second however fast its button is pressed,
against programs that tap for you, his own thumb measured on his phone
first (6 to 6.7 a second kept up, 9 in his fastest second), and online
every swing told the server, which in Bridge Wars takes no blow that is
not of one (`docs/bridge-wars.md`). Before it,
**Hajun's bug of the morning of 2026-12-14**, found playing the Black
Market (APK 92, no deploy; **not seen on a phone**): a jump or a blow
under a shop's stand left you on its counter with no way off, and under
a stand's roof a body keeps to the ground now (`docs/bridge-wars.md`).
Before it, **Hajun's ask of the night of 2026-12-13** (protocol 36, APK 91,
deployed; **not seen on a phone from here**): Bridge Wars' Black Market,
a black stall near the middle of both maps selling four of nine new
things for amethyst, thrown for each game (Ground Slam, RC Bomb, Sleep
Dart, EMP, Graveyard, Knight, Giant Potion, Lucky Box, Life Grip), which
the computer's players buy, use and answer; the town's map as he changed
it that night, its islands 125 m out, a gap of void in each inner arc of
path, four stone steps round the island in the void, and its buses
stopping for nobody; amethyst's Tier II and III every 45 and 30 s, and
dynamite's falling bridge begun 0.2 s after the blast at 8 m/s, to 16
(`docs/black-market/README.md`, `docs/bridge-wars.md`,
`docs/bridge-wars-map.md`). Before it,
**Hajun's asks of later on the evening of 2026-12-12** (protocol 35, APK 90, deployed,
**not seen on a phone**): every break of Knock Off's
ice at least a fifth of it, and its computer's players judging a move as
they mean it too (`docs/knock-off.md`); shadows on as the game comes
(`docs/town-hud.md`). Before them, **Hajun's asks of the evening of 2026-12-12** (APK 90, deployed,
**not seen on a phone**): Bridge Wars' sentry,
thrown and standing until broken, shooting whoever of another team
comes near, used by the computer's players too; ten of one person's
traps at once; a fireball 50 silver, its blast 4 m and its hole in a
bridge 5 m round (`docs/bridge-wars.md`). Before them, **Hajun's ask of
the afternoon of 2026-12-12** (APK 90, deployed, **not seen on a
phone**): Mars as he changed it, its teams' islands
and the smaller ones 10 m further out, the middle a tenth bigger, and a
landing with a rock on it between the middle and each smaller island,
which the computer's players go over and jump back from rather than step
off (`docs/bridge-wars-map.md`, `docs/bridge-wars.md`). Before it,
**Hajun's asks of the evening of 2026-12-11** (protocol 33, APK 89,
deployed, **not seen on a phone**): the
minimap's island in the void drawn round its amethyst, the town's map
with Hajun's dark ring round the void, and every game of Bridge Wars
thrown half and half between that map and Hajun's second, Mars
(`pvptownmap2.glb`), which the computer's players play by leanings of
its own (`docs/bridge-wars.md`, `docs/bridge-wars-map.md`); and
**Hajun's ask of later that night** (APK 89, deployed, **not seen on a
phone**): the bench and the
planter in the bag's shop, Rare, and two sitting side by side on the
bench (`docs/bag.md`, `docs/town.md`). Before them, **Hajun's ask of
2026-12-11** (APK 88, deployed, **not seen on a
phone**): Bridge Wars on his new map, the waiting room 200 m up, the pond
a void with an island in it whose amethyst pad is a fifth generator,
bridged to (by the computer's players too), benches and planters about
the path; Fortify Anchor not sold; the builder's steps 3, 6 and 10
sapphire (`docs/bridge-wars.md`, `docs/bridge-wars-map.md`).
**Hajun's ask about Knock Off of 2026-12-10** (deployed, committed on
2026-12-17, APK 104, **not seen on a phone**): its computer
players hop only before the game, throw a full charge ahead of whoever
is not right by them, and look for a good spot before the game rather
than follow a person about; a little calmer that night too, which he
had turned off again that evening, finding them too safe
(`docs/knock-off.md`). **Hajun's ask of 2026-12-10** (APK 87, no
deploy, **not seen on a
phone**): everyone's body drawn on his Galaxy Tab S8 Ultra, whose Adreno
730 drew only their faces, Bevy's skinning shader mended as it loads,
and the desktop drawn as any phone is when asked (`RT_PREPROCESSING`;
`src/drivers.rs`, `docs/rendering-and-frame-rate.md`). Before it,
**Hajun's asks after APK 85** (APK 86, deployed, **none of it seen on a
phone**): Bridge Wars' end a scoreboard nothing closes, everyone by their
team's place and then their kills, Exit and Play again and the town
after 15 s, kills counted, and its places 1,000, 500, 250 and nothing
(`docs/bridge-wars.md`); Knock Off's 400, 200, 100 and nothing
(`docs/minigames.md`); the edit button within 10 m of your plot
(`docs/bag.md`). Before them, **the five small asks of the evening of
2026-12-06** (APK 85, deployed, **none of it seen on a phone**): the trap at 1 amethyst, 2.5 m across as his models
are, plainer to its team and unknown to the other teams' computer
players, and the blind trap's notice its own (`docs/bridge-wars.md`); a
sign's word chosen out of nine, nothing typed (`docs/land.md`); Knock
Off's four buttons bigger (`docs/knock-off.md`); a house's whole card
pressed (`docs/bag.md`); nothing to join any game, the last place -100
with no balance below nothing and every other place 100 less, "Play
minigames to earn coins!" on the selector (`docs/minigames.md`,
`docs/house-builder.md`). Before them, **the eighteen asks of
2026-12-05** (all 2026-12-06, APK 84, deployed at 05:45:38 UTC, which
paid back every house that lay in a bag, 103,200 coins to two accounts,
`docs/bag.md`; **none of it seen on a phone**): Bridge Wars' trap
(`docs/bridge-wars.md`); Knock Off's ice broken differently every turn,
knock offs counted and worth a little SR, its computer's players
thinking each turn out with their boldness thrown for every decision,
and its buttons moved (`docs/knock-off.md`); the back button's "Leave
the match?" in every game, House Builder of people alone, two to eight,
and no queue's wait restarted twice by one account (`docs/town-hud.md`,
`docs/house-builder.md`, `docs/minigames.md`); seasons of three days,
Season 1 ending at 00:00 on 2026-12-09 in Korea, titles by where a season
ended, "110 above Platinum" and "Top 2" on the selector, the badge's
number, your name and title changed on your profile, and Popularity
(`docs/ranks.md`, `docs/house.md`); arriving in front of your plot and
nobody left by a plot not theirs, your sign's words, the car's bubble
bigger, 300 things on a plot (`docs/land.md`, `docs/online.md`,
`docs/vehicles.md`); the house of your plot a setting of it, Square or
Flat, its floors unlocked, no houses in the shop and doors and windows
among the furniture (`docs/bag.md`). Before them: **your name
alone on its plate top left, your house's page under your coins on your
profile, and the friends' third tab the houses' board alone**
(`docs/town-hud.md`, `docs/house.md`), Blend In's tab off the minigames'
board (`docs/ranks.md`), and each font compiled in once, the APK 6.3 MB
smaller for it (`docs/chat-and-text.md`; all of these 2026-12-04, APK 83,
no deploy, **none of it seen on a phone**); **soft
clouds again, each a picture of a whole cloud on one card, baked ahead of
time, and the sky's colours as they were before the flat ones**
(`docs/rendering-and-frame-rate.md`, 2026-12-04, APK 82, no deploy, **none
of it seen on a phone**); **Bridge
Wars' "You're out!" with Spectate and Exit, "Your team placed 3rd!", and
a game left paid and rated as your team ends** (`docs/bridge-wars.md`);
an invitation to a group and someone joining yours said across the screen
(`docs/friends.md`); "120 more to Silver" on the selector's cards, the
plate after a game opening the selector, everyone called by their rank in
a rated game, and the title you wear on a plate under your name in the
town, your rank in each game among your titles (`docs/ranks.md`,
`docs/town.md`); riding in the car someone else drives
(`docs/vehicles.md`; all of these 2026-12-03, APK 81, deployed, protocol
28 still with variants at the ends, **none of it seen on a phone**); for
a day, in APK 80 and 81, the clouds drawn flat, as a picture's are, and
the sunset and the sunrise in its violet and pink, the heart off (Hajun's
`skyclouddesign.jpg`, a stock picture, out of git;
`docs/rendering-and-frame-rate.md`; he did not care for those clouds and
wanted the sky's colours back: both gone since APK 82); the iPhone,
silent until then, given its sounds and told to play the game whatever its
switch says (`sound::session`), and an output the device has stopped
asking let go of (`effects::Pulse`; `docs/town.md`, `IOS.md` "The sounds";
no APK, no tag, **none of it run on an iPhone**); the black dotted line up the sky on the
phone put right (a power of a number a hair under nothing; APK 78 was the
first of the sky Hajun put on his phone, and but for that line it drew as
on the PC), the clouds twice as fast, ten patches of them overhead and
one a heart (`docs/rendering-and-frame-rate.md`, APK 79, no deploy, the
fix not yet seen on the phone); the sky blue down to a thin line of haze
at the horizon, which is all of it there is on the screen as you walk
(`docs/rendering-and-frame-rate.md`, APK 78, no deploy, not seen on a
phone); the clouds of six kinds and every size,
their outlines fading into the sky, and water drawn before every other
see-through thing, so that the sea is not over a bubble in front of it
(`docs/rendering-and-frame-rate.md`, APK 77, no deploy, not seen on a
phone); **the sky drawn by shaders of its own**
(a blue deepening upward, lit clouds, wisps, sunsets round the sun's
side, a moon, stars and the Milky Way), haze over the far world, the
night three and a half times as light and the low sun a paler gold, and
Shadows (off) and Clouds (on) to choose in the settings' Graphics tab
(`docs/rendering-and-frame-rate.md`, APK 76, no deploy, **none of it seen
on a phone**); the sound effects out by a way of their
own, heard as they are asked for, your steps your legs' and every landing
heard (`docs/town.md`, 2026-12-02, APK 76, no deploy); the legs going 1.75 times as fast walking
and running (`docs/models.md`, APK 75); the sound effects started the frame they
are asked for and from where each begins, your steps on a beat of their
own (`walking_2.mp3`), a sword's swing, what you pick up, and Old Bike the
games' music (`docs/town.md`, APK 74); the sound effects, a punch, a step, a
fireball, a splat, yours alone, and the town's music apart from the games'
(Milk Tea or Old Bike; Cafe Bossa), quieter (`docs/town.md`, APK 73); the
settings' Audio tab, the music
chosen and a bar each for it and the sound effects (`docs/town-hud.md`,
APK 72, no deploy); the computer's players leaning into an
anchor they hit and turning on whoever comes at them there
(`docs/bridge-wars.md`, deployed, APK 71); the town's music on again,
Cafe Bossa, in the town alone (`docs/town.md`, APK 71); twice the SR a game (`rank::K` 30) and a game given up placed as
it stood, Bridge Wars' paid so (`docs/ranks.md`, deployed, no APK);
the selector's Top 100 place in a black stroke too (`docs/ranks.md`, APK
70, no deploy);
the computer's players taking all a pad holds, facing the way they run,
finishing or leaving whoever a bus has flattened, and a team out said
(`docs/bridge-wars.md`); the board's places stroked and the selector open
while you search (`docs/ranks.md`, `docs/minigames.md`); a game left
before its end flying its prize in (`docs/town-hud.md`);
every row of a game's board the Top 100's badge with its place, your tier
on the selector still (`docs/ranks.md`, APK 68, no deploy);
what a game pays you flying into your coins back in the town, and +50 for
the first rating of each house in a season (`src/coins.rs`;
`docs/town-hud.md`, `docs/house.md`); everyone's coins in a table's
results, the search's Cancel redder (`docs/minigames.md`); Knock Off's ice
breaking most at first, its computer bolder (`docs/knock-off.md`); your
rating of a house shown and changed (`docs/house.md`); **ranks** (Hajun's
`assets/ranks/ranksystem.txt`; `docs/ranks.md`): SR in Bridge Wars, Knock
Off, Home Builder and Blend In, the computer seated at every level about
its people's and named by it ("Gold Ddong"), seasons, the selector and its
Leaderboard as he drew them, the plate after a game; a game chosen online
searched for from the town, everyone going in together (`src/search.rs`;
top of `docs/minigames.md`); your profile, a tap on your name
(`src/profile.rs`, `docs/town-hud.md`); House Builder built as
your plot of the town is, with a purse, and the computer's players
building (`docs/house-builder.md`); the car's camera behind it
(`docs/camera.md`); every game on the selector 100 to join and 400 to
first (`docs/minigames.md`); Bridge Wars' minimap without bridges
(`docs/bridge-wars.md`); a visit counts and tells again after five
minutes, not an hour, and every visit is pushed (`docs/house.md`);
pushes set up, Apple's
and Google's (below); the piggy bank's bar dragged and "Current Amount:";
the bathtub's tap, the
piggy bank and the chandelier always on (`docs/town.md`); "My House:", net
worth as 28.2K, and every panel opening on its first tab
(`docs/house.md`); houses visited, rated
and ranked, with pushes to phones (`docs/house.md`); quick chat only, with
a bubble over the speaker's head (`docs/chat-and-text.md`); things used,
storage, lights switched by hand, the sink (`docs/town.md`); Knock Off's
jump; Knock Off on an island
thrown for each table, everyone beginning where they stood
(`docs/knock-off.md`); a thing dragged upstairs stays upstairs
(`docs/bag.md`); the camera kept in a
house in the town with you, nothing see-through there, and nearer
(`docs/camera.md`); each floor of a house painted by itself, and the bag
by kind and rarity (`docs/bag.md`); the land (`docs/land.md`: whoever is here and real people's
land on the plots, where each is thrown afresh as a channel opens, a bot
walking the land of each who is not here, every other plot bare since
APK 59), everyone's
signs and cars, the town's slower buses, the bag (`docs/bag.md`) with its
window, its button and how it is scrolled and its 118 things, small
things on tops, the 23 cars (`docs/vehicles.md`), edit mode on your plot
and paint, sitting and lying down, the plots' residents and the things
that work (`docs/town.md`). **The iPhone is built by Hajun on Codemagic's
website, from what is pushed** (his word, 2026-12-15: a tag starts
nothing, so none is pushed; the last was `ios-1.0.2-18`, 2026-11-16);
TestFlight had build 100 by 2026-12-15, from a commit not known here. Apple warns that from April 2027 an upload needs Xcode 27
(`docs/building.md`, APK 42). **TestFlight's build 100 crashed as it
opened** on a friend's iPhone 17 Pro Max and opened on Hajun's
girlfriend's 16 Pro Max (2026-12-15): most likely iOS 27 stopping an app
built with Xcode 27, Codemagic's `latest` since 2026-11-29, that has no
UIKit scene. **Mended and pushed on the evening of 2026-12-15, run
nowhere** (`src/scene.rs`, `Info.plist`; `IOS.md`, "The scene"):
Codemagic's simulator workflow, then a build for TestFlight, are his to
start.
**Pushes are set up since 2026-11-28** (`docs/house.md`, "Setting the
pushes up"): the App ID has Push Notifications, so the next iPhone build
signs with push; `mobile/android/app/google-services.json` is in place
(git-ignored), so APK 64 is the first to get Android push tokens (62 and
63 have none); and the VM has both keys ("pushes go to iPhones and Android
phones"), each accepted by Apple and Google in a send to a made-up device.
A phone's token shows in the database's `push_tokens`; the journal says
only what fails.

## This file, and where the rest is

This file is the rules and how things stand. The full account of everything
(what was built, why, in Hajun's words, what was tried and turned down, what
was and was not checked) was moved out of it, word for word, into `docs/` on
2026-11-14, because it had grown to 6,700 lines read by every session.

**Read the file for an area before changing that area. Do not read them
otherwise.** A section named in quotes anywhere ("Games", "The chat") is a
heading in one of these:

| Before touching | Read | Old sections in it |
|---|---|---|
| rendering, sky, lights, see-through, lava (`lava`), frame rate, what a GPU's driver gets wrong (`drivers`) | `RENDERING.md`, `docs/rendering-and-frame-rate.md` | "Before touching rendering", "It aims for 120 frames a second" |
| colours and words on the screen, how a window looks | `docs/ui-style.md` | "Every window is drawn as the friends' panel is", "The screen's colours and words are in `assets/ui.ron`" |
| building, packaging, APK numbers | `docs/building.md` | "Building" |
| the players' models, walk and punch | `docs/models.md` | "Models" |
| the sign-up's pages, anything typed into | `docs/signup.md` | "The first time, you sign up" |
| **Bridge Wars** | `docs/bridge-wars.md`, `bridgewarsgameevent.md` | "Games" |
| Bridge Wars' map | `docs/bridge-wars-map.md` | "The PvP map itself" |
| Bridge Wars' Black Market: its stall, the nine things, bodies that are nobody's seat (units), lying down, things switched off (`bridge_wars::black`, `units`, `jams`; `src/black/`, `src/arena/black/`, `server/src/arena/black/`, `shared/src/bots/black.rs`) | `docs/black-market/README.md`, then the file beside it for the part | |
| the four games' tables (joining, waiting, fees, prizes, results), the fight kit they share with Bridge Wars | `docs/minigames.md` | |
| **Blend In** | `docs/blend-in.md`, `blendingameevent.md` | |
| **Knock Off** | `docs/knock-off.md`, `knockoffgameevent.md` | |
| **Bridge Race** | `docs/bridge-race.md`, `bridgeracegameevent.md` | |
| **Last Stand** | `docs/last-stand.md`, `laststandgameevent.md` | |
| the opening, the buttons round the screen, the camera's hole, settings, your profile | `docs/town-hud.md` | "The app opens under a cover", "The app opens in Round Town", "Settings" |
| friends, groups, messages | `docs/friends.md` | "Friends, groups and messages" |
| the chat, the quick chat, fonts, Korean and Vietnamese, the word filter | `docs/chat-and-text.md` | "The chat", "The font is Inter" |
| netcode, the login, the town's clock | `docs/online.md`, `SERVER.md`, `MULTIPLAYER.md` | "Playing online" |
| a map's model, collision | `docs/maps-and-collision.md` | "The islands are Blender models" |
| the town's 48 plots, whose each is and what fills the rest (`land`, `roundtown_net::land`, `premade`, `server/src/rooms.rs`), the signs | `docs/land.md` | |
| the bag: what you own, the shop, gems, buildings put down on your plot, a list flicked, edit mode and paint (`bag`, `build::stand`, `build::paint`, `customize`, `flick`, `server/src/bag.rs`) | `docs/bag.md` | |
| fountain, the water slides (`slide`), music, town houses, town objects and their editor, the plots' residents (`resident`), talking, the bubble in the world (`bubble`), sitting and lying down (`rest`), what works and what keeps things (`working`, `storage`) | `docs/town.md` | "The fountain runs", "The town has music", "The town's houses", "The town is data", "The town holds 32 players", "You can talk to anyone" |
| the buses, the car you drive | `docs/vehicles.md` | "The town's buses", "The car you drive" |
| the camera | `docs/camera.md` | "The camera stands where you zoomed it" |
| House Builder, the shop's pieces, `assets/mybuilds/` | `docs/house-builder.md`, `homebuildersgameevent.md` | "House Builder", "Building your house" |
| houses visited and rated, the House tab, its board, pushes to phones (`house`, `rating`, `push`, `speech`'s neighbours; `server/src/house.rs`, `push.rs`) | `docs/house.md` | |
| ranks: SR in each game, the selector's cards, the board, the computer's levels and ranked names, seasons (`rank`, `leaderboard`, `games`, `roundtown_net::rank`, `server/src/rank.rs`) | `docs/ranks.md`, `assets/ranks/ranksystem.txt` | |
| anything under `mobile/ios` | `IOS.md` | |

`docs/bridge-wars.md` is long, a log with the newest work first: read its
contents list, then only the entries to do with what you are changing.

**Keep this file short.** When work is done, write it up as a dated entry at
the top of the right `docs/` file: what, why, Hajun's words, what was checked
and where, what was not, which calls were yours. Change this file only when a
rule or how things stand has changed, and then in a line or two. No logs here.

## Working with Hajun

- Their words decide. Where they have not said, decide as the genre would
  (Bridge Wars is Minecraft Bedwars seen from above), and say which calls
  were yours.
- They edit `assets/ui.ron` (colours, words, the car's numbers) and
  `bridgewarsgameevent.md` (Bridge Wars' items, prices and timetable) by
  hand, sometimes while you work: read them again before changing a number.
- Every other game has a short sheet like it at the root
  (`<game>gameevent.md`, since 2026-11-19: its events in order, items,
  prices, coins), written from the code: change a number in a game and its
  line there with it.
- Say what was checked where: unit tests, the desktop build (scripted), two
  copies against a server on this PC, the VM, a phone. A phone is rarely
  attached; never let "built" read as "seen on the phone".
- "Remove" usually means turn off: keep the mechanism behind a switch
  (`sound::PLAYING`, `hud::DOTS`, `hud::GIFT`, `drive::GUN`,
  `utility::SECOND_ALWAYS`, `customize::HINTS`, `see_through::FURNITURE`).
- **Every window looks as the friends' panel does** (Hajun, 2026-11-14: "I
  want to use this same design style throughout the project"): friends,
  settings, the game selector, Bridge Wars' shops and its "You're out!" are
  made of `src/window.rs`'s pieces in `colours.window`, and a new one is
  too: dark and see-through, nothing dimmed round it, tabs or a title
  along the top, a bare white cross inside the corner, green for yes and
  dark red for no. "Too dark" has meant more see-through, not greyer.
- What stands over the world and is no window (your name's plate, the
  time, the minimap) is the plate's grey, `#666666`; no blue tint anywhere.
  Sizes and layout stay in code; colours and words in `ui.ron`.
- In Bridge Wars the camera is straight overhead: judge every visual from
  there, and look at small things enlarged before calling them right.

## Rendering: hard rules

Read `RENDERING.md` first. It has what was tested on the phone and what not
to try again.

- **Windows and Android run the same rendering code.** `src/sky.rs` and
  `src/sky/` have no `#[cfg(target_os = ...)]`. Materials, lights, shaders
  and geometry are shared, with real `AlphaMode::Blend` and
  `AlphaMode::Add` on both.
- **`NoIndirectDrawing` on the camera (`setup_world`, `src/lib.rs`) is
  load-bearing.** Without it the Adreno 840 silently drops the sorted
  transparent phase: water, clouds, sun glow gone, no error. Never remove it.
- **Bevy draws different GPUs different ways** (since 2026-12-10,
  `src/drivers.rs`, `RENDERING.md`): the PC from lists the GPU makes, the
  phones and iPads each mesh as asked for, and an Adreno 730 or older, an
  old Mali or OpenGL with the processor working out where each mesh is.
  `RT_PREPROCESSING=cpu` draws the desktop that last way, `=gpu` the
  phones'. **Nothing reads a matrix out of a bare list of them in a
  storage buffer** (Adrenos read it wrong; a test): Bevy 0.19.1's skinning
  shader did, so the Galaxy Tab S8 drew only faces, and it is mended as it
  loads (`drivers::mend_skinning`; Bevy 0.20 has the fix, and a test fails
  on any upgrade, to look at it again).
- **Do not fake transparency with opaque geometry** (it made the sky grey).
- **Test on the device, do not infer from the engine's source** (the adb
  build-install-screenshot loop is in `RENDERING.md`).
- Unlit things are tonemapped too (TonyMcMapface, kept): drawn brighter than
  their colours (`fountain::WATER_GAIN` 2.5, `range::GAIN` 2.5). The sky is
  not (nor `ClearColor`): its looks are the screen's own colours
  (`sky::Look`), but the haze's, which is light. Bevy 0.19 does not
  apply exposure to `emissive`: a glow is so many times its colour.
- Lights are clustered on the CPU on every platform
  (`cluster_lights_on_the_cpu`), into one cell while no lamp is lit and
  Bevy's own grid while any is (`lamps::cells`). Shadows are on unless
  the settings' Graphics tab has them off (`settings::Graphics`,
  `sky::cast_shadows`; on as the game comes since 2026-12-12, Hajun's,
  and off from 2026-10-03, his phone running hot, until then). No real
  mirrors: every camera gets its own shadow maps.
- **The world is drawn in one pass** (`src/pass.rs`, `ONE_PASS`; since
  2026-11-15, not yet seen on a phone): the solid things, then the
  see-through, and neither the four samples nor the depth is kept after
  it. Anything that reads either once the world is drawn (a second camera
  on the window, depth of field, a prepass read back) has to be looked at
  there first.
- A day and a night pass every 20 minutes by the town's clock (`sky.rs`;
  `RT_TIME_OF_DAY=day|sunset|night|sunrise|<seconds>` stops it). One
  directional light is sun and moon. **Noon's light is Hajun's of
  2026-10-13, to the number** (a test keeps it), and the colour under the
  horizon then is his plain sky's, which Bridge Wars' islands stand over.
- **The sky is three meshes with a shader each** (since 2026-12-02,
  `src/sky/dome.rs`: the sky itself, the clouds, the stars), put round the
  camera by their shaders and moved by the frame's time: nothing of it is
  moved or sorted from frame to frame, and its materials are written only
  as the time of day moves on. What it looks like at a time of day is a
  `sky::Look`. **The camera has Bevy's fog, thin** (`sky::haze`,
  `HAZE_DENSITY`: a thirtieth across the town), and the sky's horizon is
  drawn as that fog, in a thin line (`dome::HAZE_REACH`, three degrees:
  walking about, only the lowest thirteen degrees of the sky are on the
  screen, and Hajun wants them blue, not white); a fog's colour is light,
  several times brighter than what it shows as (`RENDERING.md`). **A
  cloud is one flat card facing the eye with a picture of a whole cloud
  on it** (since 2026-12-04, Hajun wanting them soft, merged and fluffy
  as Genshin Impact's are, cheap to draw, and liking the first sky's
  best; `src/sky/clouds.rs`, `clouds.wgsl`): the picture,
  `src/sky/clouds.png`, twelve heaps on flat feet and eight puffs for
  overhead, says at each dot which way the cloud faces, how much light
  reaches it from above and how solid it is; **it is baked by
  `src/sky/clouds_bake.py`, run by hand, out of the first sky's own
  heaps, and nobody else's art goes into it** (the repository is
  public); the shader reads it once for each dot drawn and shades in
  three soft tones; a card is eight corners cut close round its cloud;
  they hang as the first sky's did, with puffs overhead; a test keeps
  them covering no more of the sky than the first did. **The sky's
  colours and the low sun's light are APK 79's** (`38c82bf`), which
  Hajun wants: a day's violet and pink (APK 80 and 81) are gone. The
  wisps of high cloud are on (`dome::WISPS`); the cloud that was a
  heart went with the balls it was made of.
- **Water is drawn before every other see-through thing** (since
  2026-12-02, `sky::DrawnFirst`, `src/sky/first.rs`: the sea and every part
  of a map that is water). Bevy orders the see-through by the middle of
  each mesh, and a big sheet's middle may be behind the camera. Give
  anything new that is a wide sheet of water the marker; never a
  `StandardMaterial`'s `depth_bias` for the order, which moves its depth
  too.
- What gives off light at night is a list by material (`lamps::SOURCES`):
  street lamps' `lightbulb`, Bridge Wars' anchors' `spawn`; and two of the
  shop's things by kind, the Chandelier and the Lamp With Shade
  (`lamps::BY_KIND`, since 2026-11-25): the lamp switched on and off by
  hand since 2026-11-27, by day too (`working::Lit`), and the chandelier
  always on since that night (`working::SWITCH_CHANDELIER`, off). At
  most 24 point lights (`MOST_LIT`), none by day but those switched on.
- **Lava is drawn by `src/lava.rs`** (since 2026-12-15, Hajun's: the
  volcano's read as red rock; not seen on a phone): a part called `lava`
  has a shader of its own (`lava.wgsl`: a dark crust in plates, glowing
  cracks that shift slowly; unlit, solid), **its glow on the land by it
  is a sheet added over the land's own faces** (`lava::SPILL`, built once
  from the map's triangles: his basalt gives back 2% of the light on it,
  and no light shows on it), and lights hang over it from dusk to dawn
  (`lava::LIGHTS`, `lamps::by_night`: twelve on the volcano). Each is
  behind its own switch.
- See-through walls (`see_through.rs`) happen only inside a house, and
  never in the town since 2026-11-25 (Hajun's, `see_through::IN_THE_TOWN`,
  off: Blend In only; nor in House Builder since 2026-11-29,
  `see_through::IN_HOUSE_BUILDER`, off), with
  alpha to coverage; never seen on a phone from here. Nothing of a body
  fades (`of_a_body`: five looks have eyes and a mouth that are meshes of
  their own), nor furniture (Hajun's, 2026-11-24: a bed, a chair or the
  couch in the way stays solid and hides you; `see_through::FURNITURE`,
  off), and a part no longer in the way
  has its own material back the frame after. What is in the way is looked
  for again only as you or the camera move, and five times a second
  (`Looked`): every frame, it was a tenth of the world's thread.
- The custom shaders are the running water's (`fountain.wgsl`: the
  fountain's, and since 2026-12-16 the water slides'), the
  sky's three (`src/sky/*.wgsl`) and the lava's (`lava.wgsl`), all built
  in. **In a shader, nothing is
  raised to a power that may be nothing or less, and nothing
  `normalize`d that may have no length**: the phone makes no number of
  either and draws it black, and the PC shows nothing wrong (the dotted
  line up the sky, 2026-12-02; `RENDERING.md`; a test reads the sky's
  shaders and the lava's for it). **And the frame's time is taken as its
  share of the hour**: `globals.time` comes round to nothing every hour,
  and what moves by it in seconds jumps then (`lava.wgsl`'s `turned`).
- A mesh with no vertices must not go into `Assets<Mesh>` (Bevy logs a
  use-after-free for each).

## Frame rate: hard rules

- The target is 120 frames a second on Windows (`src/pace.rs`) and Android
  (`MainActivity` asks the surface for 120). iOS is held to 60.
- **Anything that runs every frame writes only what has changed**
  (`set_if_neq`, or compare first). Writing a `Transform` re-poses a
  skeleton; writing a UI `Node` lays the whole screen out again.
- Every schedule runs on one thread (`one_thread_per_world`), except the
  render world's `Render` schedule on iPhone and Mac; and Bevy's own
  systems have one worker to split their loops over (`worker_threads`).
  The gamepad plugin is off; Bevy's audio is in only while there is music
  or a sound effect (`sound::any`; music on since 2026-12-01).
- The phone draws at three quarters size: `RENDER_SCALE` 0.75 is in both
  `MainActivity` and `src/lib.rs`; keep the two the same.

## The UI's colours and words: `assets/ui.ron`

- Every colour and every word drawn over the world is in `assets/ui.ron`,
  for Hajun to edit by hand; so are the numbers of the car (`car`), of the
  punch (`melee`) and of Bridge Wars offline (`arena`). `src/ui.rs` reads
  it; `ui()` is a global handle; `ui::fill` fills a word's `{something}`.
- It is compiled in (`include_str!`): a phone shows what it said when its
  app was built. On Windows it is read again as it changes on disk, and
  what is on the screen is drawn again (`ui::UiChanged`).
- A colour is `"#rrggbb"` or `"#rrggbbaa"`. Unknown or missing fields are
  errors (`deny_unknown_fields`); a number the game would break on is
  refused (`Car::check`, `Arena::check`, `Melee::check`).
- **Adding one**: a field on the struct in `src/ui.rs` and the line in the
  file; read it with `ui()` where the node is spawned. A screen that stays
  up needs a system that redraws on `Res<UiChanged>`. A bundle returned
  from a function must own its strings (`.clone()`, edition 2024).
- A press on a button is the button's alone: every button over the world
  carries `hud::TakesPress` and is pressed through `bevy_picking`. While a
  dialog is up it holds `hud::DialogUp`: you stand still and every press is
  its own.

## Build, run, ship

- Desktop: `cargo run`. Tests: `cargo test --lib`, `cargo test -p
  roundtown_net`, `cargo test -p roundtown_server`.
- Server: `cargo build -p roundtown_server`; `server/deploy.sh` builds it
  for Linux here and puts it on the VM (`SERVER.md`). **Never
  `--workspace`**: it would build the game with the server's half of
  replicon.
- **Deploy the server with every change to `shared/`.** Before: read the
  VM's journal for anyone connected, and keep the running binary as
  `roundtown-server.prev-<date>`. After: connect with this PC's own account.
- Android: the `release-android` profile, a manual strip, then Gradle; the
  commands are in `mobile/android/app/build.gradle`'s closing comment and
  `RENDERING.md` ("Build gotchas"). `versionCode` there is the APK's
  number. What `mobile/android/app/assets-left-out.txt` names stays out of
  the APK; tests fail if that leaves out something the game loads. One APK
  is kept, the newest, `donggeurami_town-release.apk`: no `prev-` copies.
- iOS cannot be built here: Codemagic builds it when Hajun starts a build
  on its website, from what is pushed (his word, 2026-12-15: a pushed
  `ios-*` tag starts nothing, so none is pushed; the last was
  `ios-1.0.2-18`). It can be type-checked here, and is before every push
  meant for the iPhone:
  `bash mobile/ios/check_on_windows.sh` (`IOS.md`; nothing is linked or
  run). Keep code behind `target_os = "ios"` to call sites all the same.
  An iPhone writes `log.txt` to its Documents (`src/log_file.rs`): ask
  for it before guessing at a failure. **The game is shown in a UIKit
  scene** (since 2026-12-15, `src/scene.rs`): iOS 27 stops an app built
  with Xcode 27 that has none as it opens, so never take
  `UIApplicationSceneManifest` out of `Info.plist`; winit makes its window
  in no scene, the scene's delegate puts it there on a timer of its own,
  and Bevy runs no frame on an iPhone until the window is drawn (`IOS.md`,
  "The scene"). **Its build has the sounds only
  as they are locked in `mobile/ios/sounds/`: after putting in or
  changing anything under `assets/sounds/`, `bash
  mobile/ios/lock_sounds.sh` and commit that folder** (a test fails
  until then; `IOS.md`, "The sounds").
- Desktop testing knobs: `RT_SERVER=<addr>|off`, `RT_UNSECURE=1` (debug
  build, a server with no key), `RT_FREE_CURSOR=1`, `RT_INTRO=off`,
  `RT_SIGNUP=1`, `RT_TIME_OF_DAY`, `RT_SHADOWS=1|0`, `RT_CAR_AT`, `RT_CLOCK_OFF`,
  `RT_ARENA_FROM=<seconds>`, `RT_ARENA_PURSE=<count>`,
  `RT_ARENA_TEAM=red|blue|green|yellow` (offline),
  `RT_ARENA_STOCK=slam,dart,emp,knight` (what the Black Market sells,
  any number of its nine, not thrown nor all eight; offline, and the
  server's own: **never on the VM**),
  `RT_ARENA_WATCH=1` (offline: a game of Bridge Wars begun by itself and
  played by the computer alone, your seat too, to look on at; Tab is the
  next player's view; `src/arena/watch.rs`), `RT_UNFOCUSED=1` (the
  window shown but not made the active one),
  `RT_SAFE_AREA=<left>,<right>` (a camera's hole made up),
  `RT_STAND_WAVE=<n>`, `RT_STAND_PURSE=<count>` (Last Stand from a later
  wave, with coins to spend; offline, and the server's own),
  `RT_LAND_SIGNS=all` (a sign on every plot of the town, to look at),
  `RT_LAND_ORDER=numbered` (offline: you on Hajun's plot 1, not thrown),
  `RT_LAND_GRACE=<seconds>` (the server's: a plot let go of that much
  after its owner's connection goes, not five minutes; never on the VM),
  `RT_BACKGROUND=1` (below), `RT_SOUND_PROBE=1` (in such a hidden run:
  the sound effects played at nothing and timed in the log),
  `RT_PREPROCESSING=cpu|gpu` (drawn as an Adreno 730 or older draws, or
  as the phones do; `src/drivers.rs`). Two copies need
  their own `APPDATA`. A server on this PC: `RT_PORT=5443
  RT_ALLOW_SKIP=1 target/debug/roundtown-server.exe`, and the copies with
  `RT_SERVER=127.0.0.1:5443 RT_UNSECURE=1`.
- To see a change in the running game, script the desktop build with a
  throwaway module (taps as `WindowEvent::TouchInput`, which picking takes;
  `Screenshot::primary_window()` for pictures) and take it out again before
  finishing. Posted mouse clicks do not reach the world.
- **Every such run, and the check after a deploy, is hidden:
  `RT_BACKGROUND=1`** (Hajun, 2026-11-16, at work on this PC while the game
  was being tried: "dont open it as active tab but rather background
  tab"). The window is made hidden and without the keyboard, takes no
  mouse, and the game runs, draws and takes its pictures all the same
  (`in_the_background`, `src/lib.rs`); the run has to end itself.

## Playing online

- **The app never waits for the network.** It opens offline and connects
  in the background (`src/net.rs`, `src/login.rs`); with no server it is
  the offline game exactly. **But the opening's cover** (Hajun's,
  2026-11-24, since APK 54): it stays until the server has said what the
  town is, while there is one that may answer (`Link::hopeful`) and no
  longer than two seconds once all else is there (`intro::SERVER_WAIT`).
- Three crates: the game (root), `shared/` (`roundtown_net`: every message,
  registered in one order by `protocol`, and every rule both sides go by),
  `server/` (headless Bevy, replicon and renet over UDP 443; its
  channels hold 32 MiB each, `CHANNEL_BYTES`, a channel's 48 plots at
  the worst twice over, by a test; a device's 5).
- **replicon's protocol hash is only the names and order of the types.** A
  field added, or one meaning something new, needs `PROTOCOL_VERSION`
  bumped, or an old app connects and breaks. An app whose version differs
  is told to update and stays offline; a change that leaves what is sent as
  it was keeps the apps already out playing. Something new that either
  side can do without may be a variant added at the END of `Ask` or
  `Tell`, with no new number, if the server says it only to a device that
  asked (`Ask::Channel`, `players::Watching`; `docs/online.md`).
- Your body is yours: moved here at once, told to the server 15 times a
  second while it moves, which checks the move could have been made (no
  faster than 52 m/s, the car's boost with slack; a rise no faster than a
  jump with 4 m in hand, which the fountain's throw and a leap potion
  pass). Everyone else is drawn two updates behind. Players walk through
  each other.
- Everything that goes by the clock goes by the town's clock, the server's
  online (`src/clock.rs`): buses, the fountain's jet, the day.
- The login: the device's secret (`device.id`) over HTTPS to the VM, the
  server's certificate pinned (`login::PINNED`); the VM's addresses are
  compiled in (`net::SERVERS`). A new VM means a new app.
- A game ends over two ticks on the server (`close`, then `end`): replicon
  writes a despawn only to a device the entity is still shown to.
- **Whatever the server adds to `PostUpdate` is `.before(ServerSystems::
  Send)`** (since 2026-12-03; a test reads the server's source for it):
  replicon sends in two systems, and one of ours that lands between them
  has what it tells drained unread, nothing logged on either side
  (`docs/online.md`, at the top).
- A phone closes its connection whenever its app leaves the foreground
  (`net::lifecycle`). **A seat in a game of Bridge Wars waits for it**
  (`Arenas::keeps`, `returns`): the body stands in the game, to be hit; an
  app only put away carries on; one closed and opened again is put back
  (`Tell::Back`) while someone else of the people in the game is
  connected; with nobody connected a game goes on a minute.
- The VM allows the tap that skips waits (`RT_ALLOW_SKIP=1`): take it out
  before real players come.
- **The website** is a repository of its own, `xius-snu/donggeurami-town`
  (GitHub Pages, since 2026-11-24; a folder beside this one): the support
  page and the privacy policy, which lists what the server keeps. **Change
  `privacy.html`, and its date, with anything newly kept, written down or
  handed to anyone** (a sign-in, anything sold, a report): `docs/online.md`,
  "The website".

## Maps and models

- Maps are Blender models (`assets/*.glb`, `island::Venue` names them):
  `roundtownmapv2.glb` the town (since 2026-12-16, Hajun's second, its
  pond's fountain three water slides, `island::TOWN_V2`;
  `roundtownmap.glb` until then, kept, out of the APK), `pvptownmap.glb`,
  `pvptownmap2.glb`, `pvptownmap3.glb`, `pvptownmap4.glb` and
  `pvptownmap5.glb` Bridge Wars' five (`Venue::Arena(ArenaMap)`),
  `lobbymap.glb`
  and `homemap.glb` House Builder's, `testhomemap.glb` home, `iceisland.glb`
  Knock Off, `bridgeracemap.glb` Bridge Race, `laststandmap.glb` Last Stand
  (these two, Mars, the volcano, the atoll and the city stood 0.25 m up
  as they load, to Bridge Wars' heights: `island::lift`); Blend In is played on the town's
  (`island::Scenery`).
  `src/island.rs`
  reads every triangle of each; nothing is kept by hand. All are loaded at
  startup and stand at the origin: **`Venue` keeps them apart**, and
  anything spawned without one is drawn everywhere and collides with
  nothing.
- A metre in Blender is a metre in the world: resize in Blender, never at
  spawn. Models face Blender's -Y. The loader turns every model half round:
  a point (x, y, z) read out of a `.glb` is (-x, y, -z) in the game.
- **A solid has to be a closed shape**, with normals pointing out; a walkable
  top must face up. Faces steeper than 50 degrees are walls; anything
  thinner than 0.25 m can be walked through. A body steps up anything
  under half a metre (`LAND_STEP_UP` 0.495); half a metre takes a jump.
  **A map is read as one solid, and a face too many anywhere in a column
  walls that column from top to bottom, unseen** (Hajun's bug of
  2026-12-18 in the town's pond): so what lies wholly more than 2 m
  under the sea is no part of a map's shape (`island::sunk`), and a
  water slide's trough, a shell whose lengths overlap, is a sheet of
  it, a floor and a wall where it is and never the inside of anything
  (`Island::with_sheets`, `slide::trough`); a new thin open thing in a
  map wants the same, or closing in Blender
  (`docs/maps-and-collision.md`). **Over the void, a column with nothing
  in it from `nav::FLOOR_BASE` up to a metre, and a floor lower down, is
  nothing** (since 2026-12-19, Hajun's: the ledges past the city's middle
  roof's cut corners; `Island::over_the_void`, a test that it makes
  nothing of anything else on any map).
- Water is a part whose material is called `water`; a material named with
  `.001` after it is the same material. **Lava is one called `lava`**
  (since 2026-12-15, Bridge Wars' volcano; `island::LAVA_MATERIAL`):
  drawn as lava whatever it looked like in Blender (`src/lava.rs`), and
  nothing to stand on or bump into, as water; where it is and
  how high is the map's `Layout::lava`, and whoever is a metre under its
  top is dead. A part with no material loads near
  black. Skinned meshes are not land. Where a map has nothing underfoot
  there is sea (`WATER_Y`), but under Bridge Wars' and Bridge Race's,
  which have the void (`island::bottomless`); **and no sea under a
  pond**, water of a map's own lying wholly over the sea (since
  2026-12-17, `sky::no_sea_under`: the town's pond, its floor at the
  sea's height, changed colour as the sea bobbed through it).
- Export with Apply Modifiers (arrays and mirrors come out as one piece
  otherwise), and Limit to Visible Objects: what is hidden in Blender is
  exported otherwise (the lone tube piece in the town's pond, APK 103;
  `docs/maps-and-collision.md`). A texture in a `.glb` needs Bevy's
  feature for its format (`jpeg` is on).
- After a new export of any of Bridge Wars' five maps: its `Layout` in
  `shared/` has to agree with it (tests read each map), the bots' maps
  have to be baked again (`RT_BAKE_NAV=1 cargo test --lib nav_bake`:
  `arena.nav`, `mars.nav`, `volcano.nav`, `atoll.nav` and `city.nav`),
  and the server deployed. So too Bridge
  Race's (`race_bake`) and the town's, whose grid is Blend In's crowd's
  (`blend_in_bake`), and the middles of whose plots
  are written for the server (`roundtown_net::land::HOMES`; a test of
  `land`'s says when they no longer agree).
- Every body is Hajun's `playercharacter.glb` or `playercharactergirl.glb`
  and their two recolourings each (`lobby::LOOKS`; the same list is
  `roundtown_net::BOY_LOOKS`, `GIRL_LOOKS`, which the server checks: deploy
  it with any new look). Limbs are bound by bone name (`walk_bone_kind`)
  and turned about the body's own axes.
- A body walks at 7 m/s (runs at 10 in Bridge Wars), jumps 1.64 m, and
  bumps as the old model's shape: 0.42 m across the legs, 0.9 the body
  (`LEG_RADIUS`, `PLAYER_RADIUS`). Every body is moved by `move_bodies`
  from its `Intent` (`src/lib.rs`): yours from the stick
  (`read_player_input`), an AI's from its steering, a bot's from the
  brain; everyone else's walk is read off how they moved. To put a body on
  another island, `lobby::send` it.

## Names, typing, chat, friends

- **What may be written** is one rule for names, chat and messages, on both
  sides (`roundtown_net::text`): English, Korean, Vietnamese, and nothing
  the fonts cannot draw. Lengths are in widths, a Hangul syllable two: a
  name is 2 to 16 (so up to 8 syllables), a line of chat and a message 80.
  A letter typed in pieces is put together (NFC, `text::clean`).
- The font is Inter (`src/font.rs`, compiled in), and Pretendard for
  Hangul as a per-script fallback (Bevy 0.19's text is parley and
  fontique). Every text asks for fixed-width digits (`font::sized`).
  **Each font is a `static`, never a `const`** (since 2026-12-04; a test),
  and so is anything big compiled in: a `const` of a file's bytes is
  written into the phone's library again by every part of it that names
  it, three copies of each font in APKs 81 and 82, one since 83.
- Common swear words are starred out of chat and messages by the server
  (`text::masked`), and a name with one in it is refused ("Pick another
  name.", `profile::name`, `profile::rude`). A basic filter, by its lists.
- One box is typed into everywhere (`signup::NameBox`): desktop keys and
  the input method through one ordered stream (`WindowEvent`); Android
  reads the activity's own text each frame; iOS gets keys. **Android is
  reached only through native methods `MainActivity` calls** (`imeInset`,
  `imeAction`, `safeInsets`, `clipLength`...): calling GameActivity's C API on
  `AndroidApp::activity_as_ptr()` crashed the app at launch.
- The first run shows three pages: Start, a name, a character
  (`src/signup.rs`); kept in `profile.json` beside `town.json`, and online
  it is the account's (`Ask::Profile`, Postgres `players`).
- The chat (`src/chat.rs`, `server/src/chat.rs`), down the left in the
  town and in Bridge Wars: its words alone with a thin stroke, three
  lines in sight, none faded (`colours.chat.strengths`, all 1; other
  numbers fade them by place), scrolled by a drag. **Nothing is typed
  since 2026-11-27** (Hajun's; `chat::TYPED`, off on both sides, the box
  and the keyboard kept behind it): only the speech bubble's lines
  (`src/quick.rs`: the town's eleven, Hajun's, and the games'), sent by
  number and written in each phone's own words, in the chat and over the
  speaker's head (`src/speech.rs`, a thing in the world, 5 s, within 30
  m). A line goes to everyone in the room; nothing is kept or logged. No
  block and no report yet for friends' messages: wanted before a release
  to the shops (`MULTIPLAYER.md`).
- Friends (`src/friends.rs`, `server/src/social.rs`) are the server's
  alone, none offline: a `#1000`-`#9999` tag after every name, requests,
  groups of up to four whose leader alone starts a game, messages that wait
  in an inbox (a reply sent sees the one it answers off). Whoever comes
  into a group is moved to its leader's channel of the town, or the whole
  group to one with room (`players::gather`). The server reads the
  database once and goes by its own copy. An invitation to a group and
  someone joining yours are said across the screen (since 2026-12-03,
  `friends::hear`: the device's own, from what the server says anyway).

## The lobby, Round Town, as it stands

- The app opens under a plain black cover that fades once the town is
  loaded (`src/intro.rs`, since 2026-11-17) and the server has said whose
  the plots are and what stands on them (since APK 54: you are on your
  plot and the town is the server's before any of it is seen; "Playing
  online" has the limits); the "Loading..." bar and the
  drop through a circle are turned off (`SAYS_LOADING`, `DROPS_IN`). No
  menu. **You arrive two metres out from the middle of your plot's
  front edge, facing it, the camera behind you** (since 2026-12-06,
  Hajun's: `roundtown_net::land::arrival`, `FRONTS`, the server too; in
  the middle facing the fountain until then), and **online nobody is
  left by a plot not theirs** (his bug: a device is left where it says
  it stands only while the server kept its plot and it names the plot
  the server last stood it by, `Ask::Hello::plot`, `players::stays`;
  anyone else is stood in front of their own; `docs/online.md`).
- **The town's people** (since 2026-11-24, Hajun's: "there should be a
  character for all 48 plot"; 32 wanderers round the pond until the 23rd):
  whoever is in your channel (48 people to one), each on their plot, and
  **a resident** of the computer's on the land of every real person who
  is not here, in their look, "{name}'s bot" (`words.land.bot`;
  `src/resident.rs`, `docs/town.md`). Made-up owners walked the rest
  under their own names until the made-up land was turned off (Hajun,
  2026-11-25: "remove all npc plots and their npcs. keep the ai bots for
  the offline players tho"): a bare plot has nobody.
  Each device walks its own, and what each is about is worked out from
  the town's clock and who they are (`resident::plan`), the same on
  every device: about its plot, sat or lying in its house (`rest`), and
  now and then over at the plot of someone real. Its way is found over
  the town's shape a little each frame (`resident::Search`). Bodies are
  spawned only by `lobby`'s own functions (`spawn_player` and its kin,
  `spawn_resident`). Names over heads (`src/tags.rs`) are everyone's but
  your own. **Under a person's name in the town is the plate of the
  title they wear** (since 2026-12-03, Hajun's: Newcomer, or, since
  2026-12-06, a season's title given as the season ends for each game
  played in it, "S1 Gold Bridge Wars", or "S1 Top 2 Bridge Wars" in the
  Top 100, on its badge's colour, `colours.rank`; your rank as it is now
  no title since then, `rank::RANK_TITLES`, off; `profile::Wearers`,
  `rank::Ask::Wear` at the end; `docs/town.md`, `docs/ranks.md`), and
  **in a rated game everyone is called
  by their rank**, "Gold Hajooon", over heads, in the chat and on your
  own plate top left (the server writes it into `Member`: whatever of
  the server's needs a person's own name reads `Account`;
  `docs/ranks.md`).
- **The buttons** (`src/hud.rs`, as Hajun sketched them): top left your
  name on a plate (alone since 2026-12-04, Hajun's, the tag being your
  profile's: `hud::TAG_ON_THE_PLATE`, off; a tap on it opens your profile
  since 2026-11-30, `src/profile.rs`, Hajun's `profiletabdesign1.png` to
  `3`: your name and tag, changed by the pencil beside it or a tap on it
  since 2026-12-06, Newcomer, everyone's title, chosen by the pencil or,
  since then, a tap on its plate, your coins, and since 2026-12-04 your
  house's stats and its ratings under them, `profile::my_house`: worth,
  visitors, the past 7 days, the average and since 2026-12-06 its
  Popularity, the counts' cards off, `friends::house::COUNT_CARDS`), the
  gear (settings), and your
  balance under them; down the right edge two people (friends, with the
  inbox's count in gold) and a gamepad (the game selector). The person
  button that stood by the gear and the gift over the two people (the
  car's gun, itself off since, `drive::GUN`) are turned off since
  2026-11-14, "too many lobby ui buttons" (`hud::PERSON`, `hud::GIFT`).
  Round the jump button a
  box (your bag's button, since 2026-11-22, with the box of its window's
  first tab on it since APK 47, Hajun not liking the sack, `hud::SACK`;
  a face until then, which put you in
  the car), a speech bubble (a fan of things to say
  at a press, two columns, `src/quick.rs`, `words.chat.quick`; the small
  keyboard over it is away since 2026-11-27, `chat::TYPED`) and a fist (a
  punch; the car's reverse); the stick,
  whose middle is set where the finger first goes down, within half its
  radius. In your car the bag's button is put away and a door stands in
  its place, which gets you out (`hud::ExitButton`; half way down the
  left edge until APK 49). By the left edge, just above half way
  down, where the chat's lines begin, which step aside of it: a house and
  pencil while you are on your plot or within 10 m of it (since
  2026-12-08, Hajun's: `customize::REACH`), which begins changing it, and in
  edit mode three, the house and pencil over that place, the brush in it
  and the tick under it (`hud::LeftEdge`, `src/customize.rs`, below). Under
  your balance, your gems, the two numbers one size and the gem as wide
  as the coin (Hajun's, APK 47). On Windows the stick and the jump button
  take the mouse. **What a game pays you flies in** (since 2026-11-30,
  Hajun's, like Brawl Stars' trophies; `src/coins.rs`, `docs/town-hud.md`):
  held off the number top left until you are back in the town, then coins
  burst out of the middle of the screen, "+400" over them in white with a
  black stroke, and fly one by one into the coin top left as the number
  counts up; a house's first rating of a season bursts out of Submit; and
  a game left before its end, as the server rates it (since later that
  day, `Coins::game_rated`).
- **The bag** (`src/bag.rs`, `src/bag/panel.rs`, since 2026-11-22, APK
  45; not seen on a phone; drawn from Hajun's `bagandinventorypanel1.png`
  and `2`): a window of two tabs, what you own and the shop, categories
  down the left, all of them in sight with none scrolled to, cards three
  to a row, each thing's name in its rarity's colour (`colours.bag`),
  kind by kind (furniture, houses, doors and windows, cars), the shop's
  commonest first and yours rarest first (`panel::shown`, Hajun's,
  2026-11-25, APK 60), and since 2026-12-15 by name among things as rare
  as each other (his: "within each rarity, order by name alphabetical"). The
  shop opens on All, has each thing's price under its name, red when you
  cannot afford it (APK 47), and a thing
  pressed there has Buy and Sell over its picture, a little see-through,
  both always there and the one that cannot be pressed greyed (Hajun's,
  later that day, APK 46). Its lists are scrolled as a phone's are: a
  flick goes on and slows to a stop, by Android's own arithmetic
  (`src/flick.rs`; the bag's lists alone so far), and a swipe across the
  window changes its tab (Hajun's, APK 48). **120 things** (since
  2026-12-12, APK 89, Hajun's bench and planter, Rare; 118 since
  2026-11-25, APK 55): every line of Hajun's `assets/itemrarities.txt`,
  97 buildings (House Builder's hammer sold only nineteen,
  `PieceDef::house_builder`; it sells all of them out of the bag's
  window since 2026-11-29) and 23 cars, each at its rarity's price, of
  seven rarities, Transcendent the highest, sold back for half; **his
  prices and rarities since 2026-12-15** (Common 400 to Transcendent
  100,000, no price in gems, `Rarity::price`), and **the houses out of his
  list**, kept at what they were sold for, to be paid back for it
  (`Rarity::was`, `Rarity::gems`; `roundtown_net::bag`: **a test holds the
  file, its prices and `THINGS` together: change both, and deploy the
  server**). **The house of your
  plot is a setting of it** (since 2026-12-06, Hajun's; `docs/bag.md`;
  not seen on a phone): a Square or a Flat House, chosen out of a window
  that cannot be closed as you first come into the town (a press anywhere
  on a house's card, since that evening), changed behind
  the gear on it in edit mode, floors 2 to 10 unlocked for 1,000 to
  100,000 coins, each shape's by itself (`roundtown_net::bag::UNLOCKS`);
  no houses in the shop (`bag::panel::HOUSES`, off; their kinds stay in
  `THINGS`), a house never binned (`stand::BIN_A_HOUSE`, off), doors and
  windows among the furniture; every house that lay in a bag paid back in
  full as the server starts, the standing one kept with its floors (a
  Wide Roof House until it is changed, paid back then). **300 things
  stand on a plot at most** (`bag::MOST_STANDING`, since 2026-12-06;
  `MOST_PAINTED` 1,200). Everyone begins with ten gems, a car
  and a street lamp, **the car the Gen and 3,000 coins since 2026-12-15**
  (Hajun's; the red sports car and 1,000 until then, which an account made
  before keeps: `bag::FIRST_CAR`, `Bag::of_an_old_account`,
  `rules::STARTING_BALANCE`; an account's bag is written as it is made).
  Online it is the account's (Postgres, `players.gems`
  and `.bag`): buying and selling are the server's; offline the device's
  own, kept in `bag.json`. A tap on a car in it drives that one; a tap on a
  building, standing on your plot, puts it down, turned to the nearest
  45° of its plot's own edges, not the world's (`build::facing`, APK 57:
  sixteen plots are crooked to the world). The Chandelier and the
  Ceiling Fan hang only from a ceiling (`build::Mount::Ceiling`), the
  Painting on a wall (since APK 56). **Small things** (`PieceDef::small`,
  29: what goes on a desk or a table) dragged over a top go up onto it
  (`build::top_under`), and ride what they stand on (`stand::Rides`).
- The top bar and the chat keep clear of the camera's hole and an
  iPhone's island (`src/safe.rs`: Android's cutout, by `MainActivity`,
  seen working on Hajun's phone; an iPhone's safe area on both sides,
  asked of UIKit since 2026-12-18 (winit's window from 2026-11-15, which
  said nothing on two Pro Maxes), **and an iPhone with Face ID never
  under 68 points a side, whatever UIKit says** (`safe::IPHONE_SIDES`;
  not yet seen on one). The right end of the bar is moved no further
  than the fan of things to say leaves room, the chat's small button
  steps in from an island, and House Builder's results keep clear too.
  **Anything new by a side of the screen, half way down, is
  `safe::KeepsClear`** (an island lies there).
- The gamepad opens the selector (`src/games.rs`), **as Hajun drew it
  since 2026-11-30** (`minigameselectordesign.png`; `docs/ranks.md`): "Play
  (Season N)", three black cards, Bridge Wars, Knock Off and Home Builder,
  each your rank in it (tier over its badge and SR, Bronze's 600 before
  any game since later that day, no placements; how much more the next
  tier wants, "120 more to Silver", since 2026-12-03, and since
  2026-12-06 "110 above Platinum" further off, and in the Top 100 "Top 2"
  and "10 more to Top 1", the badge's number one size and place
  everywhere, `rank::place_on`; your group's average under it) over a
  band of the
  game's colours, "TAP TO PLAY"; along its bottom "Play minigames to earn
  coins!" (since 2026-12-06, Hajun's; the costs that stood there off,
  `games::COSTS_IN_THE_FOOT`); its Leaderboard button opens the
  board (`src/leaderboard.rs`; three tabs, Blend In's off since
  2026-12-04, `leaderboard::OFF`), every row of it the Top 100's badge with
  its place, whatever the tier (Hajun's, since later on 2026-11-30;
  `leaderboard::TIER_BADGES`, off), its place white in a black stroke, as
  a card's Top 100 place is (`rank::stroked_place`). A tap on the plate
  that says what a game did to your SR opens it too (since 2026-12-03).
  **A season is four weeks** (since 2026-12-15, Hajun's: "also increase
  the season length to 4 weeks"; three days from 2026-12-06, seasons 1 to
  3, `rank::SEASON_1_ENDS`, 00:00 on 2026-12-09 in Korea, then every three
  days, `Calendar::THREE_DAYS`): season 4, the one running then, ends
  00:00 on 2027-01-12 in Korea (`rank::SEASON_4_ENDS`; mine, it made four
  weeks long), then every `SEASON_LENGTH` (`Calendar::REAL`). As it ends each game played in it gives its title by
  the tier or the Top place it ended on, gems as before, SR is pulled 35%
  of the way back to 600 (`rank::soft_reset`; MMR a tenth to the middle),
  and a Top place wants 5 games a season (`TOP_GAMES`). **A server that
  would close the first season late refuses to start**, unless
  `RT_LATE_SEASON=1` in its env says that is meant; `RT_SEASON_SECS`
  (seasons of so many seconds) is for tests, **never on the VM**.
  Blend In's card is off since then (`games::OFF`; his picture has
  three). It opens while you search too, every card blocked out
  ("Searching...", "Already searching"), and goes as the game found is
  gone into (since later on 2026-11-30, `games::make_way`).
  **A card pressed online leaves you in the town, searching** (since
  2026-11-30, Hajun's `matchmakingdesign.png`, `src/search.rs`): a bar top
  centre, the game's name, "Searching (1/8)" over "Time Elapsed", a red
  Cancel; found ("Game Found! (8/8)"), the black screen, and in
  with everyone at once (`roundtown_net::search::FOUND_SECS`).
  Bridge Race's and
  Last Stand's cards are turned off since 2026-11-19 (`games::OFF`: the
  cards alone, the games and their tables are as they were).
- **The plots** (`docs/land.md`, since 2026-11-23, Hajun's; not seen on a
  phone). The plots are the map's `plot` planes,
  read as it spawns, **numbered as Hajun numbered them** (`plotorder.png`,
  `roundtown_net::land::HOMES`: his plot 1 is at (-90, 25) in the game),
  and **a seat of the town is a plot**. **A number only says which plot**
  (his, 2026-11-24, to point at one by): **where anything is, is thrown
  as a channel opens** (`land::Order`, since APK 53), you and real
  people's land on another plot every time, and as it is
  until the channel has been empty five minutes. The server says whose
  each is (`land::Estate`, `rooms::Towns`, `Tell::Plots`, `land::Deeds`
  on a device): whoever is in your channel has a plot, the one their own
  land fills or else a bare one, one nobody stands on first, and
  keeps it in a game and for five minutes after their connection goes
  (`land::GRACE`); the rest are filled with real people's land that has
  anything on it, the worthiest first by the shop's prices. **Every other
  plot is bare** (since APK 59, Hajun: "remove all npc plots ... empty
  plots shouldnt have signs on them either"): nobody's, no sign, nothing
  on it, nobody walking it, offline every plot but yours. The made-up land
  that filled them (`roundtown_net::premade`, 48 furnished lots, each
  owner of one of sixteen tastes) is turned off, not deleted
  (`premade::FILLS`); laid out for the downloads at two and a half times
  their size, it no longer fits, and its checker's tests are ignored
  (`build::premade_check`): lay it out again before turning it on. **Nobody's
  land is in two channels at once**: whoever comes goes to the channel
  their land fills a plot of (after their group's), and has nothing left
  in any other. **Change `HOMES` or the made-up land and deploy the
  server.**
- **Your plot** (`src/land.rs`, since 2026-11-20): a sign
  (`plotsign.glb`) stands on every plot that is someone's, a metre and a half in
  from the right hand end of its front, the side with a street along it
  or toward the pond, saying "{name}'s land" (`words.land.sign`) on both
  faces of its board, **or another of nine words its owner chose for
  it**, "{name}'s shop" (since later on 2026-12-06, Hajun's: out of a list
  dropped down in a box by the pencil bubble over your own sign within 2
  m, `src/land/sign.rs`, `roundtown_net::land::Place`; kept as
  `players.place`, offline `sign.json`; one change a second,
  `players::SIGN_AGAIN`; nothing typed on it since then,
  `land::WORDS`, off, and what was that morning kept and not shown), the words hung on it only within 45 m of the
  camera (`land::word_the_near`). **The words are a thing in the world**, a picture
  of them drawn once with the game's fonts and hung on the board (since
  2026-11-21): never text on the screen laid over it, which Hajun turned
  down. The sign is solid, a box laid over the town's shape
  (`Islands::lay_over`). **What you own
  stands on it** (`src/build/stand.rs`, since 2026-11-22): a building out
  of your bag is put down as a piece is in House Builder, by the same
  code (`build::Site`, `Yard`: the same ghost and menu, nothing of it off
  the plot, one house to a plot), is out of your bag until it is tapped
  and binned, is kept by the server in the plot's own space, so that it
  stands the same on whichever plot your seat has, and is seen and bumped
  into by everyone in your channel (`bag::Tell::Theirs`). A house binned
  takes what is in it into the bag, and what is in the way is the
  shapes of things, not the boxes round them (`build::in_anything`;
  both since APK 56, Hajun's). **Nothing of
  yours answers a tap but in edit mode** (`src/customize.rs`, since APK
  49, Hajun's; not seen on a phone): on by the button by the left edge,
  or by bringing a thing out of your bag, and off by its tick, or by
  going more than 13 m off your plot (3 m until 2026-12-08,
  `customize::NEAR`), into your car or out of the town.
  **While it is on** (since APK 52, Hajun's) "Editing Mode Enabled"
  stands on a plate top centre and the edges of your plot are lit; with
  it off, a tap on a thing of yours makes the edit button beat
  (`customize::Pointed`), and the words that hinted at it are turned off
  (`customize::HINTS`).
  Its three buttons are the hand (a tap picks a thing up, as before), the
  paintbrush, and the tick. **With the hand** (since APK 50, Hajun's) a
  thing goes where the finger takes it, through whatever stands there,
  and the tick of its menu is grey where it cannot stand
  (`build::drag_freely`, `mark_misfits`; House Builder's pieces are
  carried as they were); on an upper floor of a house it is kept over
  that floor, sliding along its walls, and never goes down off it
  (Hajun's), nor does a small thing go onto a top on another floor
  (mine; `build::upstairs`, since 2026-11-26); a tap anywhere else lets
  go of it, put down if
  it can stand there and put back where it stood if not
  (`editor::Edit::Away`, `stand::PutBack`); and a house picked up takes
  what stands in it along (`stand::Rides`). **With the brush a tap paints
  the part under it** (`src/build/paint.rs`): a part is a material of
  Hajun's model, by its name in Blender (a bed's `blanket`, a house's
  `plain_wall`), and in a house a material on one floor, `plain_wall@2`
  over the lowest (Hajun's, 2026-11-25, APK 60; the Square
  House 2F's whole walls drawn in two bands, `build::Banded`), the colour chosen in a window behind the round button
  beside the brush ("Paint Color", `customize::picker`: a wheel, white in
  its middle, a bar for how bright, and a row of the last seven colours
  painted with, kept on the device in `paint.json`); with the cross
  beside that button in hand, a tap takes the paint off. What is painted
  is kept beside the bag (`roundtown_net::bag::Paints`), by the server in
  the bag's own document, is let go of when the thing is taken back into
  the bag, and is told to everyone in your channel whose app asked for
  colours (`bag::Ask::Colours`, `Paint`, `Unpaint`, `Tell::Painted`:
  variants at the end, protocol 24 still, so an older app plays on and
  sees none). **A new
  material name in a model is a new part; one renamed loses its paint.**
  **A door or a window is kept as its wall's number**, the walls of its
  house ordered by their corners to the millimetre, measured in the
  house's own space (`build::wall_order`, `within`, since APK 51): never
  work a model's parts out through the world, where the last bits of a
  number differ by where it stands, which had a door in one wall on one
  phone and in another on the next.
  Where the land is going is Hajun's to say (`docs/land.md`).
- **You can sit and lie down** on a chair, a sofa or a bed on anyone's
  plot, two side by side on a bench (since 2026-12-12, `rest::BENCH`),
  and sit on the toilet (`src/rest.rs`, since APK 51, Hajun's; the
  bath no longer, `rest::LIE_IN_THE_BATH`; the
  things of 2026-11-25 since APK 56; not seen on a phone): a
  bubble over each place of one you stand within 1.5 m of, a tap, and you
  are there in its pose in a fifth of a second (`roundtown_net::Pose`:
  sat on a chair, sat back on a sofa, lying on a bed); the jump button
  gets you up, where you stood before. Everyone in your channel sees it
  (`Ask::Resting`, `Ask::Rest`, `Tell::Resting`, at the end, protocol 24
  still). **Every such bubble is a thing in the world** (`src/bubble.rs`:
  the one over someone to talk to as well): a sheet 0.62 m across turned
  to the camera, not a button on the screen, which Hajun turned down.
- **Some things work** (`src/working.rs`, since APK 56, Hajun's ask, my
  numbers): a treadmill's belt carries whoever stands on it toward its
  open end at 5 m/s, and the ceiling fan turns. Walked up to the belt's
  front you walk on the spot there (since 2026-11-27).
- **Things are used** (since 2026-11-27, Hajun's; APK 62, server deployed
  13:40 UTC; not seen on a phone; `docs/town.md`): a bubble over the cabinet, the dresser, the
  safe, the end table and the barbecue opens a window of slots, anyone's,
  by anyone in the channel, the barbecue food alone (`src/storage.rs`,
  `roundtown_net::bag::Workings`, the server's `players.workings`); over
  the lamp with shade it switches it; over the sink and the bathtub it
  runs the tap for everyone to see (`working::TAPS`; the tub since that
  night); the toilet is sat on. **The piggy bank** (since that night, APK
  63) keeps coins anyone in the channel puts in and takes out, a
  deal with the database as a purchase is (`bag::Banked`, the server's
  `players.banked`). E on desktop is a tap on the nearest bubble.
- **Houses are visited and rated** (since 2026-11-27, Hajun's; APK 62,
  deployed; not seen on a phone; `docs/house.md`): ten seconds on the plot of
  someone else's land is a visit, told to its owner across their screen
  or pushed to their phone ("{name} is visiting your house. Go say hi!");
  fifteen offers five stars at the bottom middle (`src/rating.rs`); a
  press opens the window (stars by halves, up to 3 of 16 words, Cancel red
  left, Submit green right). **On a house you have rated, changed since
  or not** (Hajun's, 2026-11-30; APK 67, deployed): "You rated this
  house:" over your stars and a pencil, which open the window with your
  rating in it to change (`house::Ask::Mine`, `Tell::Offer`, at the ends;
  an app from before still sees nothing on land it rated as it stands).
  **The first rating of each house in a season pays its rater 50 coins**
  (`house::RATE_REWARD`, Hajun's, since 2026-11-30), never again that
  season however it is changed (`house_ratings.rewarded`).
  The friends' panel's third tab (`src/friends/house.rs`) is the board of
  the best hundred by Popularity (since 2026-12-06, `house::popularity`:
  the stars weighted toward three, as a share of half a star to five,
  cubed, times the root of how many ratings, times a hundred; each row its
  number, its stars kept), under the leaderboard's picture, your own place under
  it for you alone, a row pressed showing that house (the board alone
  since 2026-12-04, Hajun's; its two tabs of its own off,
  `friends::house::INNER_TABS`); your own house's six stats and its
  ratings are on your profile, drawn with the same pieces. All of it the
  server's (`server/src/house.rs`, its own tables; pushes
  `server/src/push.rs`).
- You can talk to any AI (`src/talk.rs`), ride the four buses that go
  round the roads by the clock (`car.rs`, `roads.rs`: the way is read off
  the road's paint; 5.25 m/s, 10.5 on the open road, three quarters of
  what they were, since 2026-11-21), drive a car of your own (`drive.rs`,
  out of your bag, its numbers in `ui.ron`; everyone else in your channel
  sees the car since 2026-11-21, `Ask::Drive`, and which since 2026-11-25,
  `Ask::Car`, `Tell::Cars`), **ride in the car someone else drives**
  (since 2026-12-03, Hajun's; `src/passenger.rs`, `docs/vehicles.md`: a
  bubble over the car, over its names, 1.35 times the others and within
  3.5 m of its side since 2026-12-06 (2.5 until then); three
  passengers; the door or the jump button gets you out; the server says
  who rides, `Ask::Ride`, `Tell::Passengers` at the ends; online only),
  and **ride the three water slides in the pond** (since 2026-12-16,
  Hajun's; `src/slide.rs`, `docs/town.md`; the fountain's jet threw you
  until then, the fountain gone with his second town; as he changed
  them on the evening of 2026-12-17, the two taller going up over rises
  and the highest ending in a whirlpool, a bowl ridden round and down
  the hole in its floor, `Slide::whirl`, the camera looking down into
  it, `crate::look_down`): walked into from a platform at a chute's
  mouth (since 2026-12-17, Hajun's; a bubble there until then,
  `slide::OFFERED`, off), then lying down it, the camera behind, shot
  into the pond, a second and a half's lie there, sunk on its floor
  where you came down (`LIES_AFTER`; 0.6 s until 2026-12-18; afloat in
  APKs 110 to 112, which Hajun had turned off, `slide::AFLOAT`) and
  yours again;
  **each ride is worked out as it goes and no two are alike** (since
  the night of 2026-12-17, Hajun's, for riding again; `Ride::step`,
  `Thrown`; played back from one worked out as the town loaded until
  then), **and nothing a rider does is posed** (since 2026-12-18,
  Hajun's: "it looks sooo preanimated rather than a real simulation",
  "use the laws of physics on earth"; `Ride::left_to_the_water`; the
  pushing along at the top and the nine kinds of limbs of APK 108 kept
  behind `slide::KEYED`, off): you lie down, head or feet first on the
  front or the back, never as the ride before, and the stream carries
  you from that moment, slowly from a trough's top (`STREAM`); the body
  goes by the slope's pull and the water's push (`PULL`, his "1.5x" of
  that morning; `PUSH`, his "increase the acceleration of the water
  power"), brought round, rocked and now and then rolled over by the
  trough and its water; **its limbs hang limp** (`src/slide/limp.rs`:
  each two points hung from the model's own joints, moved by Earth's
  weight, by how the body is carried and turned, by the water and the
  floor; **never pose a limb on a slide or key how it moves**, his
  "rather than trying to hardcode it"); **a trough stood on anywhere
  sweeps you down it from
  there** (since 2026-12-17, Hajun's: "the slide tubes shouldnt be able
  to be climbed", `slide::SWEPT`), so the pads are the only way up; the
  slides' lines read off the model, the water `fountain.wgsl`'s
  streaks; everyone in your channel sees the ride you have, lying as
  you lie, until you get up (`Ask::Slide`, `Tell::Sliding` at the ends;
  on your front in the slide's number, `ON_THE_FRONT`; your limbs on
  their screen limp by the same code, their device's own and not yours
  to the point: nothing new sent). **There
  are 23 cars** (`drive::CARS`, since 2026-11-25): `car1.glb`, the
  `italia` of a pack made 1.25 times as big, and the pack's other 22 in
  `assets/cars/` at that size, each as fast as its rarity (`car.speed`,
  `car.pickup`). The pack as downloaded and its previews stay out of git
  (`.gitignore`: the repository is public and its licence forbids handing
  it on; `docs/vehicles.md`).
- The camera orbits you 0.85 to 18 m out (1.5 until 2026-11-25, Hajun
  wanting it nearer), and zoomed all the way in is your eyes. **Nothing in the world moves it**: walls never bring it nearer,
  but for **a house in the town you are in, which keeps it in there with
  you** (since 2026-11-25, Hajun's, to be tried; `src/indoors.rs`,
  `indoors::STAYS_IN`: in front of the house's walls, whole, and under its
  ceilings, your eyes where there is no room; `docs/camera.md`; and in
  House Builder's since 2026-11-29, `indoors::IN_HOUSE_BUILDER`). On
  a phone the stick brings it round behind you after 1.5 s, and a double
  tap swings it there (not in edit mode, Hajun's, 2026-11-24). In Bridge
  Wars it is fixed straight overhead. **In the car it is behind the car**
  (since 2026-11-29, Hajun's; over it until then, `drive::OVERHEAD`, off),
  riding round with it, turned to look about as on foot and back behind
  it 1.5 s after; so the stick goes by the car, not the screen, and pulled
  back backs it (`drive::read_stick`; numbers `car.behind*`, `follow`,
  `backs_from`; `docs/camera.md`, `docs/vehicles.md`). Not seen on a phone.
- Town objects are data (`src/map.rs`, a catalogue and `town.json`), edited
  by tapping (`src/editor.rs`), offline only. The edit menu's buttons stay
  on the object, each just clear of it as it is drawn (`editor::Reach`):
  never clamp them to the screen.
- The balance is the server's online (Postgres); the games' prizes and
  losses change it, and the bag's shop. The music is Milk Tea in the town
  until Old Bike is chosen (the settings' Audio tab), and Old Bike in
  every game, each looping, -33 dBFS on average, the other paused where it
  is (`src/sound.rs`, since 2026-12-01; `docs/town.md`); its files out of
  git (`.gitignore`); none in a hidden run (`RT_BACKGROUND`). **Sound
  effects** are `sound::effects::play(&EFFECT)`, called where the thing
  happens, each play a sound of its own over the music, eight of one at
  most, and **go out by a way of their own, not Bevy's audio** (since
  2026-12-02, Hajun wanting them "instant"; `src/sound/effects.rs`,
  `mixer.rs`, `out.rs`: AAudio in its low latency mode on Android, cpal
  everywhere else, through Bevy's only should that not open;
  `docs/town.md`; never run on a phone): yours alone, a punch (bare fist)
  or a sword's swing, a step as each leg comes to its furthest
  (`WalkCycle::phase`) and as you come down out of the air, what you pick
  up, a fireball thrown, a bus running you over; their files out of git too.
- Settings (`src/settings.rs`): Graphics (since 2026-12-02) has Shadows
  and Clouds, both on as the game comes (Shadows since 2026-12-12,
  Hajun's; off until then) (`settings::Graphics`, kept in
  `graphics.json` once either is pressed; `docs/town-hud.md`); Controls is empty; Audio
  (since 2026-12-01) chooses the music by arrows either side of its name
  (the file's, `sound::TRACKS`) and has a bar each, dragged 0 to 100%, for
  the music and the sound effects (`sound::Audio`, kept in `audio.json`;
  `docs/town-hud.md`); Accounts
  has sign-in buttons that do nothing yet, and Delete account, which asks
  once more in a box over the window (your name's row, with its pencil,
  off since 2026-12-06, `settings::EDIT_NAME`: a name is changed on your
  profile).

## Bridge Wars, as it stands

Hajun's `bridgewarsgameevent.md` has the items, prices, rates and timetable,
and the game is as that file has it. The rules both sides play by are
`roundtown_net::bridge_wars` (`shared/src/lib.rs`).

- **A game**: nothing to join (since 2026-12-06), each person paid by
  their team's place, 1,000, 500, 250 and nothing (since 2026-12-08,
  Hajun's; 300, 100, 50 and -100 from 2026-12-06; `PRIZES`, `places`),
  and so too in a game all its
  people have left before its end, placed as it stood
  (`Game::given_up_places`, since 2026-11-30); the selector, searching from the
  town (since 2026-11-30); ten seconds after the last person joins the
  computer takes every seat left at once ("Game Found!"), and, the map
  voted for (below), everyone goes into a glass waiting room 200 m over the map
  together (`arena::bring_in`), the computer's players going about it each
  as who it is (`bots::mingle`); a countdown; 20 minutes, with no clock on the screen until the last ten
  seconds (`show_board`). **Which team anyone is on is drawn nowhere until
  "Fight!"** (`Fighting::teams_out`: names in the colour of words, no bar
  over a head, no teammate on the minimap, and where anyone stands in the
  room thrown, not their seat's). **Always 2v2v2v2**: eight
  seats, four teams, a team to an island (seat modulo four); people are
  teamed with each other first, and a group is seated together; which team
  they begin on is thrown for each game (`seat_order` on the server,
  `thrown_seat` offline). Online the
  server runs it (`server/src/arena.rs`); offline the device does, with
  seven bots (`src/arena.rs`).
- **The map** (`pvptownmap.glb`): the town's middle, four team islands 125
  m out on the axes (130 until 2026-12-13), red, blue, green, yellow, four smaller islands on the
  diagonals, and the void: fall 30 m and you are dead. Bridges are not in
  the map, they are built. **Since 2026-12-11 (Hajun's export) the pond
  is void**, with a small island in it, 6 m out, whose amethyst pad is a
  fifth, to be bridged to (`MIDDLE_PAD`, `Region::Core`), and benches and
  planters stand about the path (`docs/bridge-wars-map.md`). **Since
  2026-12-13 (his exports of that night, the last at 00:19 on the 14th)**
  each inner arc of path is cut by a gap of void on its diagonal, the
  island in the void is 7.2 m out with the black stall on it, and **four
  stone steps** stand round it on the diagonals, a short jump from it and
  from each other (`Layout::steps`, `Region::Step`, `Nav::hops`): the
  computer's players reach the island by a step or by a bridge
  (`Plan::core_by_step`).
- **Since later on 2026-12-11 every game is on one of two maps, thrown
  half and half** (Hajun's; `ArenaMap`, the server's or offline the device's
  `thrown_map`, said in `Tell::Seated`; `RT_ARENA_MAP=town|mars`): that
  one, or **Mars** (Hajun's `pvptownmap2.glb`, as he changed it on
  2026-12-12): the teams' islands 94 m out on the diagonals, a landing
  with an amethyst pad before each, the sapphire islands on the axes,
  **a landing with a rock on it (`Region::Stone`) between each and the
  middle**, a jump from it and from the landings either side, the
  middle's amethyst under a see-through dome behind walls with five ways
  in, no buses. What each map
  has where is its `roundtown_net::Layout` (`TOWN`, `MARS`), and how the
  computer's players play each its `bots::Tactics`
  (`docs/bridge-wars-map.md`, `docs/bridge-wars.md`).
- **Since the night of 2026-12-14 to 15 there are three, a third of the
  games on each** (Hajun's: "adding pvptownmap3.glb to the bridgewars
  random map selection, and making this map specific bot tweaks";
  `RT_ARENA_MAP=town|mars|volcano`): **the volcano** (his
  `pvptownmap3.glb`; `ArenaMap::Volcano`, `Layout::VOLCANO`, the name
  mine; "Volcano Island" on the map vote's card, his): the teams' islands 94 m out on
  the axes, an island half way in from each, beside each a smaller
  island with its sapphire and from that a row of three small islands
  curving in; the middle a crater of lava with land round it, cut by
  eight channels of lava into eight pieces, four of them with an
  amethyst pad; in the lava eight pillars and an island with the fifth
  pad and the black stall; no buses. **Since 2026-12-16 the town's map is
  out of the throw, for now** (Hajun: "for now, disable the pvptownmap
  from the bridgewars map list, only pvptownmap2 and 3"; `ArenaMap::
  TOWN_THROWN`, off): Mars and the volcano, half and half;
  `RT_ARENA_MAP=town` still plays it. **Lava is no ground and kills**, a
  metre under its top, as the void does (`Layout::lava`,
  `bridge_wars::lava_under`; mine). **The channels and the pillars are
  jumps the map has of its own** (`Layout::leaps`, `Nav::hops`): the
  computer's players jump them, and bridge the void and, half the
  teams, the way in to the island in the lava (`Tactics::VOLCANO`,
  `Plan::middle_by_chain`); zombies, a Knight, a Graveyard's zombies and
  an RC car do not cross lava. Hajun has been on it since (2026-12-15);
  not seen on a phone from here.
- **Since 2026-12-17 the atoll is thrown with them, a third of the games
  each with Mars and the volcano** (Hajun: "add pvptownmap4 as the new
  bridgewars map ... so it needs tailored ai strategies for this map
  specifically"; `RT_ARENA_MAP=atoll`, or `4`; "make it the available
  map" taken as one of those thrown, mine): **the atoll** (his
  `pvptownmap4.glb`, after his sketch `mapideas/Atoll@1x.png`;
  `ArenaMap::Atoll`, `Layout::ATOLL`; "Beach" on the map vote's
  card, his word of 2026-12-18): the
  teams' islands the volcano's, two sandbars off each (`Layout::bars`,
  `Region::Bar`), a smaller island with its sapphire on each diagonal
  between two teams' sandbars, an island with an amethyst pad in from
  each, the middle an island with the fifth pad and the black stall,
  four stepping stones a jump off it, and 72 islets about it all, each a
  jump off what it lies by; no buses. The computer's players go out over
  a sandbar to a smaller island first, most of them, bridge in to the
  island with an amethyst pad, reach
  the next team over the sandbar on the far side of a smaller island,
  and rush that way (`Tactics::ATOLL`; `docs/bridge-wars.md`,
  `docs/bridge-wars-map.md`). Not seen on a phone.
- **Since 2026-12-18 the city is thrown with them, a quarter of the games
  each with Mars, the volcano and the atoll** (Hajun: "add the new map,
  pvptownmap5 to the bridgewars map list. make the map specific bot
  strategies."; `RT_ARENA_MAP=city`, or `5`; the even odds mine): **the
  city** (his `pvptownmap5.glb`, after his sketch `mapideas/Canal
  City@1x.png`; `ArenaMap::City`, `Layout::CITY`; "Cityscape" on the
  map vote's card, his): a grid of roofs five by five, 35 m apart with 15 m of void
  between, the teams' round towers on the corners where Mars has its
  islands, a roof with a sapphire pad on each axis between two teams,
  two bare roofs beside each tower (`Region::Bar`), a roof with an
  amethyst pad in from each (`Region::Landing`), a bare red roof between
  the middle and each roof with a sapphire pad (`Region::Stone`), the
  middle with the fifth pad and the black stall; no jumps, no buses.
  **Every roof is flat to its edge, at every other map's land's
  height** (since his export of 2026-12-19: "no more edge rises on top
  of buildings"; sunk half a metre inside rims until then,
  `Layout::sunk`, nothing on every map now, the mechanism kept; one
  sapphire pad he left half a metre low raised in the `.glb`, and by him
  in his `.blend` since). The computer's players go
  out to a smaller island first more than on Mars and mostly from home,
  two teams in five go on in to the middle from it, the rest straight in
  over their roof with an amethyst pad, which the others bridge to
  later, and they reach the next team by the side door over the bare
  roof beyond a smaller island (`Tactics::CITY`; `docs/bridge-wars.md`,
  `docs/bridge-wars-map.md`). Not seen on a phone.
- **Since 2026-12-18 the map of every game is voted for** (Hajun's:
  "very similar to how overwatch 2 does the map vote selection", his
  `votemapselectiondesign.png` to `3`, untracked; `roundtown_net::vote`,
  `src/vote.rs`; `docs/bridge-wars.md`): under the black screen, as
  "Game Found!" has stood its moment, three of the four maps thrown, a
  card each with his picture of it (`assets/vote/`, the volcano's
  rendered with its lava), and Random Map, one of those not shown; ten
  seconds, or less once every person has voted, each vote final; the
  computer's players after the last person, in the people's shares
  (`vote::computer_votes`); then a tick going round the votes, slowing,
  to the one drawn, every vote as likely (`vote::Drawn`, `roulette`),
  the white edge going with it from card to card, and its stroke light
  where a dark one would not be seen (since later that morning, Hajun
  not having seen it: `vote::EDGE_FOLLOWS_TICK`, `dark_under_the_votes`),
  the winner gliding to the middle, and everyone into the waiting room
  of its map, the game set onto it (`Game::set_map`). The server holds
  it online (`Ask::Vote`, `Tell::Ballot`), the device offline
  (`vote::Local`); a map given (`RT_ARENA_MAP`) or a game watched has
  none (`vote::BEFORE_THE_GAME`, the server's `VOTES`). Not seen on a
  phone.
- **Winning**: each island has its team's anchor. With it standing, the dead
  come back in 4 s; with it broken, they are out. Left alone 10 s it mends
  to whole over 5 s (`bridge_wars::Wards`, since later on 2026-11-30). The last team with anyone
  in play wins; a team out is said across the screen and in the chat
  ("Team Green eliminated!", `arena::eliminate`, since later that day).
  **Out before your teammate** (since 2026-12-03, Hajun's;
  `src/arena/out.rs`), "You're out!" has **Spectate**, the camera
  following your teammate, and **Exit**; as your team goes out it says
  "Your team placed 3rd!"; and whoever has left is paid and rated as
  their team ends, the server playing the game on for them
  (`Game::plays_on_for_its_people`), the place said on the plate back in
  the town (`rank::Tell::Placed`). At 14:00 every anchor breaks; from 15:00 zombies come, two
  and then twice as many every 36 s, to fifty, all over the map
  (`zombies_at`, `zombie_spot`); at 19:30 everyone is told the end is
  coming, and at 20:00 it is a draw; the generators quicken on the way
  (`TIMETABLE`). **The end is a scoreboard** (since 2026-12-08, Hajun's;
  `src/arena/scores.rs`; not seen on a phone): two seconds after it, for
  everyone still there, out or not, a window nothing closes, "#1" to
  "#8" by their team's place and then their kills (`bridge_wars::
  count_kill`: a death the chat puts down to someone of another team;
  `ArenaStage::Over`'s `places` and `kills`), each its kills and what
  its place pays, Exit and Play again, and the town after 15 s
  (`RESULTS_SECS`); you walk, jump and press whatever it does not cover,
  and the panel of whoever is out goes as the game ends.
- **Zombies** (`roundtown_net::horde`, one mind for the server and for
  offline): each goes for whoever of the players is nearest that it can
  see, at 6 m/s, over anything that can be walked, a bridge too, and hits
  for 20. **Nothing hurts one**: a blow or a blast only knocks it a
  little, a bus lays it flat, and the void alone takes it, for 12 s. No
  bar over its head.
- **Dying** takes all you hold (the four resources, your sword, what is on
  your buttons, your metres of bridge) and leaves your shield and team's
  upgrades. Killed on land, your sapphire and amethyst are thrown out
  round you, onto ground only, for whoever walks into them once they
  have lain a moment (`bridge_wars::Mint::spill`, `SPILL_WAIT`; a bot
  that is by takes them before it goes on, `Squad::mind_spoils`);
  knocked off the world, or killed with no land under you or on a
  bridge that is coming down, they go to whoever did it
  (`bridge_wars::spoils`).
- **Generators** (`bridge_wars::Mint`) make silver and gold on each team's
  pad, sapphire on the smaller islands, amethyst in the middle (five pads
  since 2026-12-11, the fifth on the island in the void; its Tier II and
  III one every 45 and 30 s since 2026-12-13, Hajun's sheet, 40 and 25
  until then); you pick up what you walk into (`src/loot.rs`).
- **Two shops**, each opened by standing in its outline (`src/market.rs`):
  the red stand sells bridge by the metre, a Bridge Builder, three swords,
  three shields, a tracker, and what goes on a button (fireball, dynamite,
  the trap, speed, leap, invisibility and healing potions); the blue stand sells the
  team's upgrades (generator, swords, shields, heal pool, blindness trap,
  builder's speed, 3, 6 and 10 sapphire since 2026-12-11, and since later
  on 2026-11-30 the anchor's laser, two rows; its fortifying not sold
  since 2026-12-11, Hajun's, `bridge_wars::FORTIFY_SOLD`, off). What
  everyone has is `Outfits` (`Kit`, `Upgrades`). A fireball (50 silver
  since 2026-12-12) hurts within 4 m of its burst and takes the planks
  within 5 m, no more. **Under a stand's roof a body keeps to the
  ground** (since 2026-12-14, Hajun's bug: a jump or a blow at a counter
  left you standing on it with no way off; `market::Roof`,
  `Ground::roofs`, every stand of every map): no jump begins there, a
  blow lifts nobody, and nothing of the stand higher than a step holds a
  body up.
- **The trap** (since 2026-12-06, Hajun's, "kind of like overwatch junkrat
  trap", his models; `Utility::Snare`, `src/snare.rs`,
  `docs/bridge-wars.md`; not seen on a phone): 1 amethyst (since that
  evening; 2 until then), 2.5 m across as his models are, three held,
  thrown as the dynamite is; armed half a second after it lands, then
  drawn at 70% for its team and not at all for anyone else, and told by
  the server only to its team's devices (in the air, to them and whoever
  is near enough to see it come down; `OnlyFor`); an enemy who walks onto
  it is held there 10 s, turning and hitting but not walking, jumping or
  building, its thrower told "Someone stepped on your trap!"; never its
  own team or a zombie; a blast takes it, it falls with its plank, ten
  of yours lie at most since 2026-12-12 (three until then; Hajun's,
  `bridge_wars::SNARES_EACH`), an eleventh taking the oldest's place
  (`bridge_wars::Snares`); the computer's players
  carry it by persona and, since that evening, know of no other team's
  (`bots::SEES_SNARES`, off).
  **Its two models are Hajun's own**, made in Blender (his word,
  2026-12-07): in git with their `.blend`s since then, so the next
  iPhone build has them too.
- **The sentry** (since 2026-12-12, Hajun's; `Utility::Sentry`,
  `bridge_wars::Sentries`, `src/sentry.rs`, `docs/bridge-wars.md`; not
  seen on a phone): 6 gold, three held, thrown as the trap is; it stands
  where it lands, a bridge too, always seen, in its team's two colours
  of Hajun's (`colours.arena.sentry_*`), and shoots the nearest of
  another team within an anchor laser's reach every 1.5 s, 8 through
  the shield, nobody unseen, no zombie, no knock; 50 hp with a bar over
  it, hit, blasted and fallen with its plank as an anchor is hit; ten of
  each person's at most; its kills its thrower's. The computer's players
  carry it by persona, set it by their anchor, in a fight and on a raid,
  and go and break another team's (`Squad::sentry_spot`,
  `mind_sentries`). **Its model, `assets/sentry.glb`, is Hajun's own**
  (his word, later on 2026-12-12: "its mine put it"), in git with its
  `.blend` since then, so an iPhone's build has it too.
- **Buttons** (`hud::Layout::Arena`): the sword where the jump button was,
  jump beside it, the plank (building on and off), a small speech bubble
  where the chat's keyboard was (since 2026-11-27, `hud::chat_spot`), and
  up to five for things to use, shown only when filled (`src/utility.rs`).
  What is aimed is held and dragged, its button marked by four small
  triangles outside its rim, pointing out, in the rim's colour (since
  2026-12-15, Hajun's, `hud::aim_arrow`, `colours.arena.slot_arrow`;
  four short ticks on its rim from 2026-12-13, `hud::AIM_TICKS`, off),
  and a quick tap of what is thrown to land (the sentry, the trap, the
  dynamite, the Ground Slam, the Graveyard) puts it down on ground, never
  in the void or lava, while a drag goes where it is aimed (since
  2026-12-15, Hajun's: "easy first press, deeper second one";
  `utility::TAPS_LAND_ON_GROUND`); a potion is a press, its button plain, drunk for 1.6 s at half pace, put
  down by a press anywhere else or a blow, but since 2026-12-16 not by a
  sentry's shot or an anchor's laser (Hajun's; `utility::SHOTS_PUT_NOTHING_DOWN`,
  the computer's players' `bots::SHOTS_SPILL_NOTHING`; the Lifeline's wait
  so too).
- **Bridges** (`src/bridge.rs`): with building on you carry a plank at the
  builder's pace and planks are laid under your walk, each costing its
  length in metres; mitred, cut flush where they leave and meet land or
  another bridge. **A bridge that is built stays as it was built.** Its
  geometry was hard won: read its entries in the log before touching it.
  Planks go to the server as they are fixed (`Ask::Rung`). A stick of
  dynamite takes the planks its blast reaches at once and the rest of the
  connected bridge plank by plank from the hole, from 0.2 s after the
  blast at 8 m a second and quickening to 16 (since 2026-12-13, Hajun's
  sheet; 0.6 s, 6 and 12 until then; `Nav::cascade`,
  `bridge_wars::cascade_after`, `bridge::crumble`, `CASCADE_*`), each drawn in
  `colours.arena.plank_doomed` until it falls.
- **The computer's players** (`shared/src/bots.rs`, one brain for the
  server and for offline, over a map baked from the model,
  `shared/src/nav.rs`, `arena.nav`): each is one of sixteen kinds
  (`PERSONAS`) and plays the whole game: visits its pad and does not stand
  on it, taking all within its reach as people do (`Squad::takes`, since
  later on 2026-11-30; but its own pad's while a person of its team is at
  it), facing the way it runs (`TURNED_UNDER`), staying over whoever a bus
  has flattened to finish them or leaving them be (`Squad::mind_downed`), stands at its shops or goes out to look about with nothing to do
  (`Goal::Scout`), bridges in to the island in the void once it has its
  sapphire, from a time thrown for each team (`Plan::core_from`, since
  2026-12-11), throws what a raid is for as it lands (`Aim`: the
  anchor, the people, the pad), at an anchor leans into it as people hold
  the stick, and turns on whoever comes at it there or keeps at it, by who
  it is (since 2026-12-01; `LEANS_IN`, `TURNS_ON_COMERS`,
  `Squad::mind_comers`), may build a way its team could do without
  (`Squad::scheme`), runs off a bridge that is coming down
  (`Squad::mind_falling`), left with no way home jumps for ground a
  jump off that has one before it would step off (`Squad::jump_home`,
  since 2026-12-12), hurt, gets away home over a map's jumps as on foot,
  and with no way home fights whoever is on it rather than stand there
  (since 2026-12-15, Hajun's bug on the volcano; `RETREATS_BY_JUMPS`),
  jumps a gap going on its way through the air, not hanging over where
  it comes down (since 2026-12-16, Hajun's; `KEEPS_ON_IN_THE_AIR`),
  and never fights a zombie but runs from one
  that comes near, hitting whoever of the players it passes
  (`Squad::mind_zombies`). **Hajun's rule for them: nothing
  is a definite if-then; every threshold is a spread, thrown again.** How
  hard they play is `Skill::MODERATE`, and by level `Skill::at`; since
  later on 2026-11-30 game sense from Platinum (`Temper::wits`) and
  hand-to-hand craft from Diamond (`Temper::craft`), measured by
  `duels_by_level` (ignored), and rushes, sneaks and hunts by persona. Tune by whole games: `cargo test -p
  roundtown_server many -- --ignored --nocapture` (`RT_GAMES`, `RT_SEED`,
  `RT_STALLS=1|2` for where one got nowhere). Online, tuning them is a
  server deploy alone; `RT_ARENA_BOTS=old` in the VM's env goes back to
  bots that keep to their islands. **Since 2026-12-14** (Hajun's, by
  his cases for each thing; a file to each part,
  `docs/black-market/1214-*.md`, each part behind switches of its own;
  **nobody has played against them**): they go for amethyst more, wait
  by the pads of the ring and the island in the void and raid by the
  middle on the town's map (`bots/centre.rs`), spend what they hold,
  from a kill too, and buy at the black stall (`bots/purse.rs`,
  `bots/black/stall.rs`; what, and how keenly, by the game as it stands
  too since later on 2026-12-15, `bots/black/situations.rs`,
  `docs/black-market/1215-situations.md`), use each of the stall's eight things
  (`bots/black/fight.rs`, `car.rs`, `summons.rs`), their RC car never left
  standing (since 2026-12-16, Hajun's; `car::ROAMS`, `car::DRIVES_ON`),
  now and then two things as one, a combo (since 2026-12-16, Hajun's
  "sometimes", the combos mine; `bots/black/combos.rs`,
  `docs/black-market/1216-combos.md`), throw a stick of
  dynamite **only at someone of another team on a long bridge**
  (`bots/blasts.rs`), stand a sentry by their own anchor and lay a trap
  on the bridge in, **never where someone held could hit the anchor**
  (`bots/wards.rs`). **The server's whole-game tests play eight fixed
  games each, and any change to the players moves their dice: a bar that
  trips is judged by many more games before it is moved, and the reason
  written beside it.**
- **A punch** lands on whoever is in the range drawn in front of you
  (`src/range.rs`) and knocks them back, which is how people go into the
  void (`start_punch`, `Shove::knock`; the numbers are `ui.ron`'s `melee`,
  Minecraft 1.8.9's). Never a teammate. **No oftener than seven a
  second, however fast its button is pressed** (since 2026-12-14,
  Hajun's "7 a second cap" against programs that tap for you, his own
  thumb measured on his phone that day; `roundtown_net::swing`,
  `SwingPace`; everywhere, offline too): a press that comes too soon
  waits and is thrown as soon as it may be. Online every swing is told,
  landed or not (`Ask::Swing`), and **in Bridge Wars the server takes no
  blow that is not of a swing told, those seven a second with four in
  hand** (`Game::swings`; its journal says of each person as a game
  ends how many came over that). **Whatever tells the server of a blow
  runs after `net::SwingsTold`**, and the server takes it by
  `swings[..].lands(..)`. It does not yet judge a blow's range or
  facing by what its thrower saw: a deploy alone now (a swing says
  where, which way and what moment was seen), and Hajun's to ask for.
- **Health, what is held and what is bought are the server's online**:
  a punch is asked (`Ask::Punch`), a purchase is asked within 5 m of a shop
  (`Ask::Buy`), a fall is a death (`Ask::Respawn`). What happens is said in
  the chat by the game (`chat::Feed`), names in their teams' colours.
- The camera is fixed straight overhead, 15.5 m up, and nothing zooms it
  (`arena.camera_height`). Top right a minimap (`src/minimap.rs`), each
  team's island lined in its colour, and no bridges on it since 2026-11-29
  (Hajun's; `minimap::BRIDGES`, off); top left your name in your team's.
- **Four buses**, the town's bus, one to each lane of the ring road round
  the pond, the outer half anticlockwise and the inner clockwise, at 14.2
  m/s (twice the 7 the town's went at then), each thrown round its lane
  every game
  (`bridge_wars::LANES`, `Buses`). **Since 2026-12-13 they stop for
  nobody** (Hajun's: "bus will no longer stop even if player is in
  crossway"; `bridge_wars::STOPS_AT_CROSSINGS`, off: until then each
  stopped short of a crossing while anyone of the players was on it, the
  four `CROSSINGS`, `Buses::drive`); the server runs them and sends how they go
  as that changes (`Leg`), offline the device does (`car::ArenaBuses`,
  `squash::steer_buses`). **A bus's front runs over whoever it comes to**
  off a crossing, never anyone at its side or riding it: 20 off their
  health and flat on the road for 10 s (`arena::squash`, `crate::Squashed`, `Game::run_over`),
  unable to do anything, hit as anyone is but knocked nowhere, and not run
  over again until they are up. Your own device says it of you
  (`Ask::RunOver`), the server of the computer's players, zombies and
  whoever's device has gone; who lies flat is sent (`Flattened`). The
  computer's players mind the buses, or do not, and some go for whoever
  lies flat (`Squad::mind_buses`, `spot_prey`).
- **The Black Market** (since 2026-12-13, Hajun's;
  `docs/black-market/README.md` and the files beside it; **not seen on a
  phone, nobody has played it**): a third stand, black, near the middle
  of each map (on the island in the void; on Mars under the dome; on
  the volcano on the island in the lava; on the atoll on the island in
  its middle; on the city on its middle roof;
  `Layout::black_market`), opened as the other two are, selling **all eight
  of its things in every game** (since 2026-12-15, Hajun's: "ok lets
  change it so every game all 8 items are sold."; `black::ALL_SOLD`,
  protocol 40, its window two rows of four, the cheapest first since
  2026-12-16, Hajun's, `market::PRICE_ORDER`; until then four of the eight
  thrown for each game from its seed, and of nine until 2026-12-14,
  when Hajun had the Lucky Box taken out, "i think that doesnt add much
  content": `black::LUCKY_SOLD`, off), the same for
  everyone and said nowhere but on its cards (`bridge_wars::black::stock`,
  `Outfits::stock`), each for **skulls** (since later on 2026-12-15,
  Hajun's; amethyst until then; `black::skulls`, `docs/black-market/
  skulls.md`: 1 for a kill, 0.5 an assist, 2 an anchor broken, kept on
  death, counted in halves in a fifth row top left) and on the five
  buttons, the prices in skulls:
  **Ground Slam** (2, two held; aimed as dynamite: you leap there, and
  everyone of another team in its ring lies flat 2 s, 20 off each),
  **RC Bomb** (2, one; a small car you drive with the stick for 20 s, the
  camera on it, blown up by its button, its clock or its 40 health gone:
  55, a knock one and a half times a fireball's, a 5 m hole in a bridge), **Sleep Dart** (1 since 2026-12-16, Hajun's, 2 until then and in an app before APK 101; three; aimed as the
  fireball, narrower: the first of another team it meets sleeps 5 s, face
  up, "zZZ" and the seconds over them, woken by any damage and knocked
  nowhere: knocked as anyone is for some hours of 2026-12-15, off again,
  Hajun's, `dart::SLEEPERS_KNOCKED`), **EMP** (2,
  three; a ring 12 m round you, going with you, for 8 s: every sentry,
  anchor's laser, trap and blindness trap of another team's it reaches
  is off, a red X over it, until 13 s after the press), **Graveyard** (3, two; aimed as
  dynamite: four zombies of yours rise in its ring half a second apart,
  60 health, 8 a blow, a player's pace; **since later on 2026-12-15
  gone a minute after the throw**, Hajun's "60s limit", flickering
  their last 5 s, your button kept with the seconds of those that go
  last over it, `graveyard::GHOULS_GO`), **Knight** (3, one; a copy of
  you, "{name}'s Knight", 80 health and a Silver Sword, sharing your
  potions; **since later on 2026-12-15 it guards your anchor**, Hajun's:
  pressed anywhere it comes beside your anchor, "Knight spawned at your
  anchor", keeps to your island and a little way onto its bridges, lives
  until it is killed, your button empty at once and no other sold you
  while it lives, `black::knight::GUARDS`; 60 s by your side until
  then), **Giant Potion** (3, one; 10 s twice the
  size, knocking twice as far and knocked half as far, 50 more health,
  0.8 of the pace), **Lucky Box** (not sold since 2026-12-14; 2, one to a
  button; opens into one of the other eight), **Lifeline** (the Life
  Grip until 2026-12-15, when Hajun had it turned round: "you teleport
  to your teammate, after a shrinking timer effect like the potion
  effect"; 1, two; pressed, it is waited for as a potion is drunk,
  1.6 s at half pace, put down with nothing spent by a hit or a press
  elsewhere; then you are carried through the air and everything in
  the way to in front of your teammate, nothing touching you
  meanwhile; refused, nothing spent, with your teammate dead or out or
  no ground by them; in the code the grip still,
  `black::grip::LIFELINE`).
  What they share (`docs/black-market/bmhooks.md`): a body that is
  nobody's seat and has health is a **unit** (`bridge_wars::Units`: a
  Knight, a Graveyard's zombie, in code a ghoul, an RC car), hit,
  blasted and shot as a sentry is, its kills its owner's; lying down is
  of three kinds (`bridge_wars::Down`: run over, slammed, asleep); and a
  thing switched off is a jam (`bridge_wars::Jams`). The rules are in
  `shared/src/bridge_wars/black/`, the server's half in
  `server/src/arena/black/`, offline's in `src/arena/black/`, what is
  drawn in `src/black/`; the computer's players buy at the stall by who
  they are, use each of them and answer them
  (`shared/src/bots/black.rs` and the files under `bots/black/`). **Its
  RC car's model,
  `assets/rcbombcar.glb`, is Hajun's own**, in git with its `.blend`.
- Also: `src/gear.rs` (swords, shields, the blindfold), `src/fire.rs`,
  `src/dynamite.rs`, `src/compass.rs`, `src/range.rs` (the punch's range),
  `src/trail.rs` (sparks behind a potion), `src/bridge/builder_bot.rs`.
- Nearly all of it since 2026-11-07 was checked in the desktop build and
  against servers on this PC, and built into APKs that were not installed:
  the log says of each thing whether it has been seen on a phone.

## The four games of 2026-11-18, as they stand

Each is played at a **table** (`server/src/tables.rs`, a `Rules` per game;
`src/table.rs` on the device, which hosts it offline; `roundtown_net::table`):
nothing to join (since 2026-12-06), searching from the town until it is found, the
computer in every seat left at once and everyone to it together (since
2026-11-30, `search`), a board top centre with Leave, a 5 s countdown, the
game, then the results in a window (places, scores, everyone's coins, the
computer's as its place pays a person since 2026-11-30; Leave, Play
again) and back to the town. Leaving before play costs nothing; a
device that goes keeps its seat, as in Bridge Wars. **The phone's back
button, and Escape on the desktop, open "Leave the match?" in every game
at any time** (since 2026-12-06, Hajun's; Bridge Wars and House Builder
too; `src/back.rs`, `MainActivity` taking `KEYCODE_BACK` to the native
`backPressed`; not seen on a phone): a window up is closed first, Cancel
quiet and Leave dark red as Delete account's, nothing in the town;
leaving while playing is quitting, Bridge Wars' body standing in your
place as a closed app's does; Knock Off has a Leave on its screen while
you watch, an iPhone having no back button. **An account restarts a
queue's wait at most once a game** (since 2026-12-06,
`roundtown_net::queue::Restarts`): by its first join, and in House
Builder's by its first leave too. Prizes are in `docs/minigames.md`:
since 2026-12-06 (Hajun's) nothing to join, 300 to first, every place but
the last something and the last -100, a loss taking no balance below
nothing (`table::LAST`, `table::after`, the server's `Bank::lose`; Bridge
Race and Last Stand, their cards off, -50); Knock Off 400, 200, 100 and
nothing since 2026-12-08 (Hajun's, `knock_off::PRIZES`). Each game's rules are one `Game` in `shared/`, stepped by the
server online and by the device offline.

- **Blend In** (online only; 2 to 4 people, no computer): on the town's map
  inside a 70 m ring, among 28 of the town's people. Everyone picks a name
  and a look (30 s, sooner once all have); each round one person hides (15
  s, the seekers' screens black) and the rest seek for 150 s with an aura
  sword, the speed potion's effect and the town's free camera; a wrong
  strike blinds, 4 s and 3 more
  each time. A point for finding, one for staying hidden; everyone hides
  once.
- **Knock Off** (four seats, the computer filling them): an island of ice
  in the sea thrown afresh for every table (since 2026-11-27, Hajun's:
  blobmaker.app's way with both its sliders right, `knock_off::Floe`, as
  much ice as a disc 10 m out), its seed sent the table's room
  (`knock_off::Island`). Through the countdown (everyone arriving at
  once) nobody walks through anybody, and everyone begins where they
  stood as the countdown ended
  (in the sea, on the nearest ice: `knock_off::settle`). Everyone aims at
  once in secret (12 s, then 10: the stick
  for the way, taken anywhere on the screen but round the buttons
  (`stick_anywhere`), up and down for power 1 to 10, from 1 each turn),
  then all slide at once, the same to the bit on every device and the
  server; **the ice breaks differently every game and every turn** (since
  2026-12-06, Hajun's; `Floe::thrown`, `Floe::rim_in`): how much (since
  2026-12-12, Hajun's, **never less than a fifth of the ice**, whatever
  the shape, `floe::LEAST_TAKEN`: 20 to 70% of it, 26 a middling break)
  and where (all round, one bite, two, a straight cut, a mix) thrown for
  each turn from the table's seed, the first break mild, the going ice drawn cracked from the start of each
  turn and through the countdown (`ice::SHOWN_BEFORE`), gone after turn
  13. The last on it wins; the rest watch or leave. **The results count
  knock offs** (since 2026-12-06): yours when you were the one going
  into someone, last, in the slide that put them in the sea or onto ice
  that then broke ("{by} knocked {name} onto breaking ice" in the chat),
  +3 SR each and 9 at most a game (`knock_off::sr_for`, `Rules::bonus`).
  **The computer's players** (since 2026-12-06,
  `shared/src/knock_off/computer.rs`): six kinds dealt by the seed, each
  turn playing out dozens of its moves against guesses at everyone
  else's, **how much risk for how much reward thrown afresh for every
  decision** (Hajun's: "sometime more risky, sometime less risky"), never
  into the sea or onto breaking ice for nothing; the aim never ends
  before they have thought, Ready pressed or not (`Mind::through_at`);
  before the game they walk at a person's pace to where their kind would
  stand (`Loiter`), since 2026-12-10 following nobody about and looking
  for a good spot, and since 2026-12-16 most out near the edge and apart,
  as people stand, one walked up to moving off or holding its ground
  (Hajun's; `loiter::SPREADS`, `computer::Patch`); a full charge at
  anyone not close mostly thrown ahead of them, at an angle (since
  2026-12-10, Hajun's; `computer::lead`, `THROWN_AHEAD`), a little
  calmer that night alone (`A_LITTLE_CALMER`, off since the evening,
  his); a level is how well they see. **Its buttons** (since 2026-12-06,
  Hajun's): Ready's check where the town's jump button is,
  the jump just left of it, the chat's bubble over the jump, the jump,
  the check and the two arrows 15 vmin across (since that evening), the
  charge meter a fifth bigger (`KNOCK_OFF_JUMP`). The
  jump (since 2026-11-27, APK 62 and deployed, never seen running): the town's jump while
  the table waits, a hop on the spot once it is played, never from the
  aim's end to the slide's end (`knock_off::may_hop`), seen by everyone,
  the computer's players now and then while the table counts down, never
  in play since 2026-12-10 (`knock_off::Hops`, `computer_may_hop`).
- **Bridge Race** (the computer filling; one person is one against one,
  two or more two against two, people on one team first): two islands and
  the golden one. 10 m of bridge each to begin, 8 to 16 m to each team
  every 12 s shared between its players, and a stick of dynamite three
  grants in ten, each grant thrown ahead and said on the plate ("Next
  Item: 14m", `RaceRound::next`); a stick brings the whole connected
  bridge down after its blast, as in Bridge Wars; a punch only knocks, and the fallen are back on their island in 2 s. A team wins
  standing all together on the golden island for 3 s, a bridge to it or
  not; at 6 minutes, the team with more on it or nearer, or a draw. Two
  people are on one team, on each, or one against one, a third of the time
  each (`bridge_race::pairing`). Always noon (`sky::ALWAYS_DAY`). Bridge
  Wars' camera and buttons.
- **Last Stand** (1 to 4 people together, no computer): endless waves of
  zombies at the anchor crystal (1,500); two generators raised from silver
  and gold to sapphire and amethyst; loot off zombies, luckier as you
  upgrade; an item shop and an upgrade shop, endless levels. The sea round
  the sand, nobody past a ring 41.5 m out (`last_stand::SHORE`). The dead
  drop all four things and their sword for anyone to take, a sword only by
  one holding a lesser, five minutes (`drop_all`, `LIES_FOR`); now and then
  an unannounced treasure chest, broken open by one blow of the aura
  sword, two of another, three of a fist (`Game::hit_chest`, `CHEST_HP`),
  its contents thrown out round it to lie as the dead's do; a zombie a
  blow does not kill shows red. Over when the
  crystal is broken and nobody stands; everyone's score and the team's,
  10 coins a wave cleared, to 400. Bridge Wars' camera and buttons.
- Tuned by whole games, as Bridge Wars' bots are (`cargo test -p
  roundtown_net <name> -- --ignored --nocapture`): `many_games_of_blend_in`,
  `many_games_of_the_computer` (Knock Off), `many_races`, `stand_many`;
  and Knock Off's computer against stand-ins of how people play,
  `stand_ins` (`RT_GAMES`, `RT_WHO`, `RT_LEVEL`, `RT_READY`, `RT_SHOW`).

## House Builder (stalled but for Hajun's asks)

"Build Your Own House", "Home Builders" on its card: a lobby, two to
eight builders each on a plot of their own, five minutes to build, 15 s
visits giving 1 to 5 stars, and a leaderboard that pays the first places
by how many play, 300 first and the last -100, nothing to join
(`rules::prize`, since 2026-12-06). **Since
2026-12-06 it is people alone** (Hajun's; `roundtown_net::builder::COMPUTER`,
off): never one alone, found 15 s after the last join or leave with two,
10 s with three to seven, at once with eight, and final once found; a
leaver comes last, -100 (a lobby left while two others stay costs
nothing), one left alone builds out the five minutes and wins, and
offline the card says "Online only". Online it is
the server's (`server/src/builder.rs`). Hajun's models are loaded as they
made them (`assets/mybuilds/`, `build::PIECES`): fix a model in its
`.blend`, never convert it. `src/builder.rs`, `src/build.rs`. All of it is
in `docs/house-builder.md`.

- **Since 2026-11-29 it is built as your plot of the town is** (Hajun:
  "use all the assets same as when ur editing a house in the lobby ... all
  same"; not seen on a phone): out of the bag's window, every building
  there is but the houses (since 2026-12-06: the house chosen and its
  floors unlocked as in the town, out of the purse), bought with **the
  game's purse**, 100,000 to 150,000 coins,
  the same for everyone in a game (`roundtown_net::builder::budget`: the
  lot's high half, nothing new sent), sold back for all of it; your own
  bag set aside meanwhile (`bag::begin_game`, `Stashed`: **a game's bag
  never speaks to the server of your account, nor is kept in
  `bag.json`**); a plot of a town plot's size in the middle of your island
  (`build::game_yard`), edit mode, paint, sitting, lamps, taps, storage as
  in the town (`build::stand`'s `Home` is the game's plot meanwhile); the
  camera kept in the house, nothing see-through. Paint goes to the server
  and to everyone in the game whose app asked (`Ask`/`Tell::HouseBuilder`,
  at the ends; protocol 27 still). The hammer's free shop is turned off
  (`shop::HAMMER_SHOP`).
- **The computer's players built** (off since 2026-12-06,
  `builder::COMPUTER`; the server's tests turn them on) one of 64 houses laid out ahead of time
  by the game's own rules, four to a theme
  (`roundtown_net::builder::designs`, baked by `RT_BAKE_DESIGNS=1 cargo
  test --lib designs_bake`: **bake again after a model changes, and deploy
  the server**), and rate what they see (`builder::quality`, `stars`).
