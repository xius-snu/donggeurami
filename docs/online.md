# Playing online

> Moved out of `CLAUDE.md` on 2026-11-14, word for word, to keep that file
> short: `CLAUDE.md` has the rules and how things stand now; this is the full
> account of what was built, why, in whose words, what was tried, and what was
> and was not checked. Dated entries are newest first. Where the text says
> "above" or "below", or names another section in quotes, that section may be
> in another file here: the table in `CLAUDE.md` says which.

## The server of protocol 45 deployed (08:37:12 UTC on 2026-12-19, 17:37 here)

The city's `Plane.020` on the grid, as Hajun exported it (`919d065`;
`docs/bridge-wars-map.md` and `docs/bridge-wars.md`, at their tops):
the server's own copy of where the city's bare roofs are
(`Layout::CITY`, `CITY_BARS`) and the grid its computer's players walk
(`city.nav`, baked again). An app from before would draw that roof 6.9
m from where they walk it, so **protocol 45**, and APK 115 and older
are told to update (APK 116 the first of 45, `docs/building.md`).

- **Built from a clean copy** of `dbfc7e7` (pushed at 17:31:15 here),
  written out through an index of its own, its 943 files checked
  against the commit by hash; in release `12cb46a3` by sha256
  (15,179,360 bytes), the same on the VM. Tested where the commit was
  made, the worktree: `roundtown_net`'s 676 and the server's 356 pass,
  the eight whole games on the city among them, and eighty more on the
  city (`docs/bridge-wars.md`).
- **Before**: the journal said who had been on it since the deploy
  before: this PC's own account for that deploy's check (below), and
  someone from 07:32 to 07:35 UTC, who played one game of Bridge
  Wars with the computer, voted onto the volcano, and left it before its
  end; nobody after 07:35:03 but two packets the server could not read
  (07:43 and 08:10, neither a connection), so it went at once
  (`ship-1219c/deploy_when_empty.sh`, beside this repository). The
  binary before (`f3099648`, protocol 44's) kept as
  `roundtown-server.prev-2026-12-19b-44`; the database dumped to
  `/var/backups/roundtown/before-45-2026-12-19.dump` (78,554 bytes,
  twelve tables with data); none of the knobs only tests may use in the
  env (its names read before it, no value of it).
- **After**: the usual start-up lines alone, "the tables are in season
  4, the clock in season 4"; this PC's own account (its `device.id`,
  copied, checked by sha1) online from the desktop build of `dbfc7e7`,
  with no throwaway in it, hidden, at 08:40:41 UTC, the town's clock
  the server's to within 15 ms, nothing said of an update, and gone
  again at 08:41:36; no warning, error or panic in the journal from the
  restart on (looked at 08:42, nobody else having joined since).
- **Not done**: a game on the city with people in it since the roofs
  went flat (the one game played since that deploy was voted onto the
  volcano); a phone.
- **To go back**: `roundtown-server.prev-2026-12-19b-44` is protocol 44,
  `Plane.020` where it was, and would tell APK 116 to update.

## The server of protocol 44 deployed (06:54:22 UTC on 2026-12-19, 15:54 here)

The city's roofs flat, as Hajun exported them (`b0af338`;
`docs/bridge-wars-map.md` and `docs/bridge-wars.md`, at their tops):
the server's own copy of the map's shape (`Layout::CITY`, its floor at
every map's land's height now) and the grid its computer's players
walk (`city.nav`, baked again), with a rule of the bake's that keeps
them off a lip under the middle's corners. An app from before would play
the roofs half a metre under where the server and everyone else stand
on them, so **protocol 44**, and APK 113 and older are told to update
(APK 114 the first of 44, `docs/building.md`).

- **Built from a clean copy** of `180b112` (pushed at 15:42:59 here),
  written out through an index of its own, its 943 files checked
  against the commit by hash; in release `f3099648` by sha256
  (15,179,568 bytes), the same on the VM. Tested where the commit was
  made, a worktree of its own: `roundtown_net`'s 676 and the server's
  356 pass, the eight whole games on the city among them, and eighty
  more on the city (`docs/bridge-wars.md`).
- **Before**: the journal said who had been on it since the deploy
  before: on 2026-12-18, from 23:23 UTC on the 17th to 16:37 UTC, one
  or two people at a time opened 22 games of Bridge Wars, 20 of them
  fought, **every one after its map vote** (6 on the atoll, 5 on Mars,
  5 on the city, 4 on the volcano), and sat at one table of Knock Off;
  nobody after 16:37:36 UTC, so it went at once (`ship-1219/
  deploy_when_empty.sh`, beside this repository). The binary before
  (`363f170d`, protocol 43's) kept as
  `roundtown-server.prev-2026-12-19-43`; the database dumped to
  `/var/backups/roundtown/before-44-2026-12-19.dump` (78,533 bytes,
  twelve tables with data); none of the knobs only tests may use in the
  env (its names read at 06:43, no value of it).
- **After**: the usual start-up lines alone, "the tables are in season
  4, the clock in season 4"; this PC's own account (its `device.id`,
  copied, checked by sha1) online from the desktop build of `180b112`,
  with no throwaway in it, hidden, at 06:59:38 UTC, the town's clock the
  server's to within 15 ms, nothing said of an update, and gone again at
  07:00:33; no warning, error or panic in the journal from the restart
  on (looked at 07:02, nobody else having joined since).
- **Not done**: a game on the flat city with people in it; a phone.
- **To go back**: `roundtown-server.prev-2026-12-19-43` is protocol 43,
  the city with its rims, and would tell APK 114 to update.

## The server of protocol 43 deployed (21:49:55 UTC on 2026-12-17, 06:49 on 2026-12-18 here)

Bridge Wars' map vote (`4fe87f8`; `docs/bridge-wars.md`, at its top):
before every game, three of the four maps and Random Map voted for, the
server holding the vote (`roundtown_net::vote::Poll`), told by
`Tell::Ballot` and asked by `Ask::Vote`, and the game set onto the map
drawn (`Game::set_map`). An app from before cannot show the vote, so
**protocol 43**, and APK 110 and older are told to update (APK 111 the
first of 43, `docs/building.md`).

- **Built from a clean copy** of `ebaf565` (pushed at 06:43:47 here),
  written out through an index of its own, its 943 files checked
  against the commit by hash; in release `363f170d` by sha256
  (15,186,080 bytes), the same on the VM. Tested where the commit was
  made, a worktree of its own, on APK 110's commit with the vote on it:
  `roundtown_net`'s 676 and the server's 356 pass (among them a game
  found voting for its map and played on the map drawn, and two people
  searching told the vote, voting and seated on that map, through the
  server's own systems); and before that, against a server of it on
  this PC, a desktop copy voted for the volcano and was played on it.
- **Before**: nobody had been on it since 18:55:21 UTC (this PC's own
  check after the deploy before), so it went at once: the watch's first
  look at the journal found no `stats:` line in the last twenty minutes
  and no join (`ship-1218d/deploy_when_empty.sh`, beside this
  repository). The binary before (`602077bb`, protocol 42's) kept as
  `roundtown-server.prev-2026-12-18-42`; the database dumped to
  `/var/backups/roundtown/before-43-2026-12-18.dump` (78,138 bytes,
  twelve tables with data); none of the knobs only tests may use in the
  env (its names read at 21:43, no value of it).
- **After**: the usual start-up lines alone, "the tables are in season
  4, the clock in season 4"; this PC's own account (its `device.id`,
  copied, checked by sha1) online from the desktop build of `71e4a83`
  (the vote's code as landed; the two commits after it are its entry's
  checks and the APK's number), with no throwaway in it, hidden, at
  21:50:16 UTC, the town's clock the server's to within 15 ms, nothing
  said of an update; no warning, error or panic in the journal from the
  restart on (looked at 21:51, nobody else having joined since).
- **Not done**: a vote with people in it on the VM; a phone.
- **To go back**: `roundtown-server.prev-2026-12-18-42` is protocol 42
  without the vote, and would tell APK 111 to update.

## The server of protocol 42 deployed (18:54:05 UTC on 2026-12-17, 03:54 on 2026-12-18 here)

Bridge Wars' fifth map, the city (`ac072e4`; `docs/bridge-wars.md` and
`docs/bridge-wars-map.md`, each at its top), thrown a quarter of the
games each with Mars, the volcano and the atoll: an app from before has
no word for the map, so **protocol 42**, and APK 108 and older are told
to update (APK 109 the first of 42, `docs/building.md`).

- **Built from a clean copy** of `4a7ca0a` (pushed first, at 03:46:05
  here), written out through an index of its own, its 936 files checked
  against the commit by hash; in release `602077bb` by sha256
  (15,137,632 bytes), the same on the VM; the six grids in it, the
  city's new. Tested where the commit was made, a worktree of its own:
  `roundtown_net`'s 666 and the server's 355 pass (the city's
  whole-games test among them; its bars were then set from what its
  eight games gave, and it has not been run again).
- **Before**: one person was on it from 18:45:12 UTC, in the town (its
  `stats:` lines at 18:45:30 and 18:46:30), so it waited: a watch looked
  at the journal every 20 s and deployed when nobody had been connected
  for more than a minute (the `stats:` line 451 s old, the last join
  529 s; `ship-1218c/deploy_when_empty.sh`, beside this repository);
  they had gone at 18:47:06. The binary before (`6b778375`, protocol
  41's last) kept as `roundtown-server.prev-2026-12-18-41`; the database
  dumped to `/var/backups/roundtown/before-42-2026-12-18.dump` (78,134
  bytes, twelve tables with data); none of the knobs only tests may use
  in the env (its names read at 18:55, no value of it).
- **After**: the usual start-up lines alone, "the tables are in season
  4, the clock in season 4"; this PC's own account (its `device.id`,
  copied, checked by sha1) online from the desktop build of the
  commit's code, with a throwaway in it that does nothing without an
  env var of its own (unset), hidden, at 18:54:24 UTC, the town's clock
  the server's to within 11 ms, nothing said of an update; no warning,
  error or panic in the journal from the restart on (looked at 18:55,
  nobody else having joined since).
- **Not done**: a game on the city online; a phone.
- **To go back**: `roundtown-server.prev-2026-12-18-41` is protocol 41
  without the city, and would tell APK 109 to update.

## The server deployed again at protocol 41 (13:52:30 UTC on 2026-12-17, 22:52 here)

The town's grid for Blend In's crowd, baked again for Hajun's export of
that evening, whose pond's pads and troughs moved (`shared/src/town.nav`;
`docs/town.md` and `docs/maps-and-collision.md`, each at its top).
Deployed by the rule here, a deploy with every change to `shared/`;
nothing sent is changed, **protocol 41 still**, and every app that played
online before it plays on.

- **Built from a clean copy** of `0065d13` (pushed first, at 22:05:52
  here), written out through an index of its own, its 933 files checked
  against the commit by hash. In that copy `roundtown_net`'s 665 pass and
  the server's 354, cargo compiling both crates from that copy for the
  tests and for the VM; in release `6b778375` by sha256 (15,110,688
  bytes), the same on the VM; the five grids in it, the town's as baked
  again and not as it was.
- **Before**: one person was on it from 13:20 UTC, on and off, in the
  town and at a table of Knock Off (Hajun, by the hour, with APK 106), so
  it waited: a watch looked at the journal every 20 s and deployed when
  nobody had been connected for more than a minute (the server's
  `stats:` line, written each minute while anyone is, 86 s old, the last
  join 216 s; `ship-1217c/deploy_when_empty.sh`, beside this
  repository). The first gap, at 13:49, was missed by looking at it by
  hand: he had come back a minute before. The binary before
  (`6f325ce9`, protocol 41's first) kept as
  `roundtown-server.prev-2026-12-17d-41`; the database dumped to
  `/var/backups/roundtown/before-town-grid-2026-12-17.dump` (78,125
  bytes, twelve tables with data); none of the knobs only tests may use
  in the env (its names read at 13:49, no value of it).
- **After**: the usual start-up lines alone, "the tables are in season
  4, the clock in season 4"; this PC's own account (its `device.id`,
  copied, checked by sha1) online from the desktop build of the commit,
  with nothing of a throwaway in it, hidden, at 13:52:48 UTC, the town's
  clock the server's to within 11 ms, nothing said of an update; no
  warning, error or panic in the journal from the restart on (looked at
  14:03, nobody else having joined since).
- **Not done**: a game of Blend In on the new grid (its card is off, and
  it is played by two people or more); a phone.
- **To go back**: `roundtown-server.prev-2026-12-17d-41` is protocol 41
  with the grid of the town before that evening's export.

## The server of protocol 41 deployed (19:23:02 UTC on 2026-12-16, 04:23 on 2026-12-17 here)

Bridge Wars' fourth map, Hajun's atoll, thrown a third of the time with
Mars and the volcano (`docs/bridge-wars-map.md`, `docs/bridge-wars.md`,
each at its top; Hajun: "add pvptownmap4 as the new bridgewars map ...
build apk and push to git when complete"). Deployed by the rule here, a
deploy with every change to `shared/`.

- **Protocol 41**: a game's map is said in `Tell::Seated` and in where
  everyone is (`Venue::Arena`), and an app from before cannot read the
  atoll's, so **APK 104 and older are told to update from now**; APK 105
  is the one that plays online (`docs/building.md`). Every game of Bridge
  Wars is thrown from now on Mars, the volcano or the atoll, a third
  each, by the server (`thrown_map`; its env has no `RT_ARENA_MAP`).
- **Built from a clean copy** of `c6d14a8` (pushed first, at 03:58:13),
  written out through an index of its own, its 933 files checked against
  the commit by hash. In that copy `roundtown_net`'s 665 pass and the
  server's 354, its whole game on the atoll among them, cargo compiling
  both crates from that copy for the tests and for the VM; in release
  `6f325ce9` by sha256 (15,111,024 bytes), the same on the VM, the four
  maps' navs in it byte for byte (`atoll.nav` 22,053 bytes).
- **Before**: nobody connected since 16:58:36 UTC (looked at 19:10 and
  19:22); three packets the server could not read since then
  (`renetcode`, 17:38, 18:05 and 19:19 UTC), a stranger's at the port.
  The binary before (`a3669a00`, the Knock Off walk's) kept as
  `roundtown-server.prev-2026-12-17c-40`; the database dumped to
  `/var/backups/roundtown/before-41-2026-12-17.dump` (77,996 bytes,
  twelve tables with data); none of the knobs only tests may use in the
  env (its names read, no value of it).
- **After**: the usual start-up lines alone, "the tables are in season
  4, the clock in season 4"; this PC's own account (its `device.id`,
  copied, checked by sha1) online from the desktop build of the commit,
  hidden, at 19:30:48 UTC, the town's clock the server's to within 15 ms,
  nothing said of an update (the build had in it the two throwaways of
  the game below, which do nothing without env vars of their own, none
  set); no warning, error or panic in the journal from the restart on
  (looked at 19:31).
- **A game on the atoll, online**: the desktop build of the commit with
  two throwaways in it (never committed, taken out again: the watched
  game's own ask let through online, and a driver taking pictures),
  hidden, against the commit's server run on this PC (no database;
  `RT_ARENA_MAP=atoll`, the server's knob, never on the VM, for the game
  to be on the atoll). Asked for at 19:44:19 UTC, the game opened on the
  atoll at once and was found 10 s after, the computer in the other seven
  seats; in the waiting room in seat 2 at 19:44:30, and "Fight!" at
  19:44:35 on both sides within 50 ms. The first 260 s of the fight
  seen from the seat, which stood at home: fourteen pictures, five of
  them from 120 and 250 m over the middle. The atoll drawn as offline,
  the minimap with it, "You are on Team Green", everyone called by their
  rank; by 200 s the computer's players had bridged from their islands
  over the sandbars to the smaller islands, from two of those in to the
  islands with amethyst pads and on to the middle, and one team
  straight in to the middle; they bought at the shops, laid traps others
  walked into, killed, and one drove an RC Bomb car out of the middle
  and blew it up; the generators' tiers came on time. No warning, error
  or panic on either side.
- **Not done**: a game on the VM (its map is thrown, and the knob that
  names one is a test's); a person playing on the atoll; a phone; an
  iPhone.
- **To go back**: `roundtown-server.prev-2026-12-17c-40` is protocol 40,
  without the atoll: APK 98 to 104 play on it, and APK 105 is told to
  update by it.

## The server deployed again at protocol 40 (15:34:23 UTC on 2026-12-16, 00:34 on 2026-12-17 here)

Knock Off's computer players go out near the edge before the game and
keep apart, as people stand (Hajun, that night: "...humans would try to
maybe position themself near the edges, away from each other a bit
more. make it more humanlike"; `docs/knock-off.md`, at its top). Nothing
sent changed: protocol 40 still. Online the server walks every table's
computer players; offline a device walks its own, as no APK has it yet.

- **Built from a copy** of `f4913e3` (the other session's, pushed: its
  slides, deployed at 15:16:04, and docs), written out through an index
  of its own, its 930 files checked against the commit by hash, and laid
  over it the six files of the Knock Off work, not committed: 2026-12-10's,
  deployed since then, with that night's in four of them (`loiter.rs`,
  `computer.rs`, `knock_off.rs`, `stand_ins.rs`; `hop.rs` and the
  server's `knock_off.rs` the same by sha256 as at the last deploys),
  taken from the tree and each written down by sha256
  (`RoundTown-wt/ship-1217ko/overlay.txt`). In that copy `roundtown_net`'s
  665 pass and the server's 353, cargo compiling both crates from that
  copy for the tests and for the VM; in release `a3669a00` by sha256
  (15,077,728 bytes), the same on the VM, the walk's `own_spot` among its
  symbols.
- **Before**: another account on from 15:30:51 to 15:33:39 UTC, in the
  town alone; nobody after it (looked at 15:29, 15:33 and 15:34). The
  binary before (`c197a251`, the slides') kept as
  `roundtown-server.prev-2026-12-17b-40`; the database dumped to
  `/var/backups/roundtown/before-ko-spread-2026-12-17.dump` (77,939
  bytes, twelve tables with data); none of the knobs only tests may use
  in the env (its names read, no value of it).
- **After**: the usual start-up lines alone, season 4 ending in
  2,244,337 s; no warning, error or panic.
- **A table after**: this PC's own account on the VM (its `device.id`,
  copied, checked by sha1), hidden (`RT_BACKGROUND=1`), the desktop build
  of the deploy's copy with a throwaway module in it, in a copy of its own
  (never committed): online at once, searching for Knock Off as a press
  on its card does, found in 10 s, the computer in the other three seats
  (a dodger, a wildcard and a counter, Gold), at the table at 15:39:57
  UTC. Where everyone stood, logged every quarter second from there and
  drawn over the table's ice: the three came on round the person on the
  island's west lobe; the dodger and the wildcard walked out east, one
  into the east arm and one to the edge of the ice the first break left
  by the south arm, 10.2 and 8.4 m from the person and 5.5 m from each
  other, and stood there by the countdown's end; the counter stood a
  metre from the middle of the ice, 3.2 m in from the person (the middle
  or in from a person, 6 and 8% of its kind's choices). The game's own
  picture at "Starting in 1" shows the same. It ended itself 18 s in,
  the seat left standing, and the game was played out on the server as
  any is (the ice broke under it in turn 4). No warning, error or panic
  in the journal; another account came on at 15:40:24, in the town.
- **Not done**: a person playing against them; a phone; an APK (offline
  still the walk of APK 103, which has neither 2026-12-10's players nor
  these).
- **Committed and pushed after**, on 2026-12-17 (Hajun: "just make it so
  that the other claude session will build it with this change"), with
  2026-12-10's: the six files to the byte as deployed, and the game's
  `src/knock_off.rs`. A server built from git is this one now, not the
  players of before 2026-12-10, and no deploy needs them laid over.
- **To go back**: `roundtown-server.prev-2026-12-17b-40` is the same
  protocol, with the walk of 2026-12-10: every app plays on either.

## The server deployed again at protocol 40 (15:16:04 UTC on 2026-12-16, 00:16 on 2026-12-17 here)

Hajun's second town and its water slides (`ffeaec3`; `docs/town.md` at
the top, and the entry below this one): who rides a slide told to the
channel's devices that asked (`Ask::Slides`, `Ask::Slide`,
`Tell::Sliding`, at the ends), and Blend In's crowd's grid baked from his
second town (`shared/src/town.nav`). Hajun: "use the new roundtownmapv2
as the default lobby map and rebuild apk and push to git". Nothing an
app from before sends or is sent changed: protocol 40 still, so APK 98
to 102 play on, in the old town and seeing no one on a slide.

- **Built from a copy** of `2eb22ff` (pushed first, with `220b14d`, a
  line of `docs/town.md`), written out through an index of its own, its
  930 files checked against the commit by hash, and laid over it the six
  files of another session's Knock Off work of 2026-12-10, deployed since
  then and still not committed, taken from the last deploy's copy (that
  session is changing two of them in the tree) and each the same, by
  sha256, as at the last deploys. In that copy `roundtown_net`'s 663 pass
  and the server's 353, each map's eight fixed games among them, cargo
  compiling both crates from that copy for the tests and for the VM; in
  release `c197a251` by sha256 (15,069,352 bytes), the same on the VM.
- **Before**: nobody connected since a person's games of Knock Off that
  evening (the last `stats:` line at 14:59:08 UTC, the device gone at
  14:59:48; looked at 15:05 and 15:15). The binary before (`92c5931e`)
  kept as `roundtown-server.prev-2026-12-17-40`; the database dumped to
  `/var/backups/roundtown/before-slides-2026-12-17.dump` (77,937 bytes,
  twelve tables with data); none of the knobs only tests may use in the
  env (its names read, no value of it).
- **After**: the usual start-up lines alone, season 4 ending in
  2,245,436 s (00:00 on 2027-01-12 here); no warning, error or panic.
- **The town after**: this PC's own account on the VM (its `device.id`,
  copied, checked by sha1), hidden (`RT_BACKGROUND=1`), the desktop build
  of `2eb22ff` with the slide's driver in it (never committed): online at
  once, its house there (the driver chose none), carried up to the
  yellow slide's platform within the move check's limits (no faster than
  12 m/s across and 6 up), the bubble over the chute's mouth, the tap,
  9.1 s down on its back with the water running, shot into the pond, and
  a second after landing nothing holding it (15:21:50 to 15:22:58 UTC).
  No move of it refused: the server says nothing of one, but puts the
  body back where it last had it (`Tell::PutBack`), and its place,
  logged every half second, never jumped back, and stayed in the pond
  after it landed. The journal had its coming and going and a `stats:`
  line, and nothing else.
- **Not done**: a second device watching on the VM (done on this PC
  against a server of this tree, `docs/town.md`); a phone.
- **To go back**: `roundtown-server.prev-2026-12-17-40` is the same
  protocol, without the slides: an app from APK 103 plays on with it,
  its riders seen standing by the others.

## Who rides the town's water slides, told to the channel (2026-12-16)

Hajun's water slides (`docs/town.md`, at the top): a rider's body goes
down a slide as anyone's moves go, and **everyone else's app in the
channel is told who rides which, to lay their body down in it**.

- **What is said** (`roundtown_net`; variants at the ends, **protocol 40
  still**, as `Ask::Resting` was): `Ask::Slides`, said once by an app that
  knows the slides as it comes online; `Ask::Slide(Option<u8>)`, the slide
  ridden from its number (from the lowest platform up) or off it, and
  said again as an app comes online while riding; `Tell::Sliding(Vec<
  Slider>)`, everyone in the channel riding one (`Slider { who, slide }`,
  who by `Member::id`), to every app of the channel that asked, as the
  channel is told of itself and whenever it changes
  (`players::tell_channels`, `sliding_in`). A test holds their bytes
  after everything an app from before knows
  (`who_slides_goes_over_the_wire_after_everything_an_app_from_before_knows`).
- **The server keeps no more than which** (`Body::slide`): in the town
  alone, a number under `MOST_SLIDES` (8), dropped as the body goes
  anywhere else (`players::place`) and with the body. It checks nothing of
  where the body is: to the move check (`Pace::take`) a ride down is as
  a fall is, which goes no faster across than 52 m/s and down as fast as
  it goes; a ride never goes faster than 16 m/s (24 since 2026-12-17,
  half as fast again, `slide::FASTER`; `docs/town.md`). House Builder's
  server lets both asks by. Since 2026-12-17 an app says it is off the
  slide as its rider gets up in the pond, not as they leave its end, so
  that everyone sees them lie there (`slide::land`).
- **An app from before** never says it, so the server never tells it;
  nothing it sends or is sent reads differently. Its town is the old one.
- **Checked**: the server's test of the channel told
  (`whoever_rides_a_water_slide_is_told_of_to_the_channel_s_devices_that_asked`:
  the devices that asked told, nobody riding at first, a rider, nothing
  while nothing changes, nobody again; the app from before never); and two
  copies against a server of this tree on this PC, hidden: one rode the
  yellow slide, and the other was told it at once, laid that body down in
  it all the way down, and stood it up again as it got off.

## The server deployed again at protocol 40 (11:32:07 UTC on 2026-12-16, 20:32 here)

Hajun's six asks of 2026-12-16, having played the volcano with a
computer's player on his team (`6235445`): the computer's players' RC
car never left standing, their jumps going on through the air, and now
and then two things played as one, a combo; every game of Bridge Wars on
Mars or the volcano, the town's map out of the throw for now; the Sleep
Dart one skull; a potion's drink or the Lifeline's wait put down by a
blow and no longer by a sentry's shot or an anchor's laser
(`docs/black-market/1216-combos.md`, the tops of
`docs/black-market/1214-car.md` and `skulls.md`, `docs/bridge-wars.md`).
Hajun, told it would be committed and pushed, the server deployed and an
APK built: "yep". Nothing sent is new: protocol 40 still, so APK 98 to
100 play on. An app from before APK 101 shows the dart at two skulls
and greys its card under two, while the server sells it for one (mine:
nobody sent to update for that); a person's own drink is the device's,
put down by a shot as before until APK 101.

- **Built from a copy** of `5335c61` (pushed first: `6235445` and the
  APK's number), written out through an index of its own, its 927 files
  checked against the commit by hash, and laid over it the six files of
  another session's Knock Off work of 2026-12-10, deployed since then
  and still not committed (each the same, by sha256, as at the last
  deploys). In that copy `roundtown_net`'s 662 pass and the server's
  352, each map's eight fixed games among them, cargo compiling both
  crates from that copy for the tests and for the VM; in release
  `92c5931e` by sha256 (15,057,208 bytes), the same on the VM.
- **Before**: nobody connected since a person's games of Knock Off
  that morning (the last `stats:` line at 09:26:12 UTC; looked at 11:27
  and 11:31). The binary before (`45abeb88`) kept as
  `roundtown-server.prev-2026-12-16b-40`; the database dumped to
  `/var/backups/roundtown/before-combos-2026-12-16.dump` (77,846 bytes,
  twelve tables with data); none of the knobs only tests may use in the
  env (its names read, no value of it).
- **After**: the usual start-up lines alone, season 4 ending in
  2,258,872 s (00:00 on 2027-01-12 here); no warning, error or panic.
- **The game after**: a game of Bridge Wars on the VM from this PC's
  own account (its `device.id`, copied, checked by sha1), hidden
  (`RT_BACKGROUND=1`), the desktop build of `5335c61` with the scripted
  driver in it (never committed): online at once, on the volcano as the
  server threw it, the stall's eight as the server said them, eight
  minutes stood at home while the computer's seven played, the game
  given up a minute after the device left (11:58:09 UTC) and rated as
  any is. In it the computer's players bought sixteen things at the
  stall with skulls, three Sleep Darts among them, each paid one skull;
  two used the Lifeline, a slam laid two down, a dart put someone to
  sleep, and one of them bought a Giant Potion and a Ground Slam a
  second apart, as a combo's pair is bought, and drank twice, but slammed
  fifty seconds after its second giant had shrunk: no combo in that
  game. No warning, error or panic in the journal.
- **Someone else played it meanwhile**: another device was on from
  11:49 and played a game of Bridge Wars from 11:48:35 to 11:55:15 UTC,
  given up after its team was out, nothing in the journal but the
  game's own lines.
- **Not done**: a game with a person playing against them; a phone.
- **To go back**: `roundtown-server.prev-2026-12-16b-40` is the same
  protocol, without the day's asks: every app plays on either.

## The server deployed again at protocol 40 (15:15:12 UTC on 2026-12-15, 00:15 on 2026-12-16 here)

Hajun's ask of later on 2026-12-15, the last of the Black Market's
rework: "the ai should work with that 8 item version rather than 4
random". What the computer's players buy at the stall, and how keenly
they go there, answers the game as it stands as well as who they are
(`docs/black-market/1215-situations.md`). Nothing sent is new: protocol
40 still, so APK 98 and 99 play on; offline the computer's players buy
so from the next APK. It was among what was to be done when he asked
for the ship of that evening ("ok when ur done, push and build apk,
..."), and he had been told it would go out as a server deploy alone;
the deploy is by the rule here, one with every change to `shared/`.

- **Built from a copy** of `c150d88` (pushed first), written out
  through an index of its own, its 923 files checked against the
  commit by hash, and laid over it the six files of another session's
  Knock Off work of 2026-12-10, deployed since then and still not
  committed (each the same, by sha256, as at the seven deploys before).
  In that copy `roundtown_net`'s 644 pass and the server's 352, each
  map's eight fixed games among them, cargo compiling both crates from
  that copy for the tests and for the VM; in release `45abeb88` by
  sha256 (15,018,552 bytes), the same on the VM.
- **Before**: nobody connected since this PC's own game after the
  deploy before (its last `stats:` line at 13:28:43 UTC; looked at
  15:09, 15:14 and 15:15). The server before had logged one packet it
  could not read (`renetcode`, "invalid version info", 13:52:25 UTC),
  with nobody connected: a stranger's at the port, none of ours. The
  binary before (`d68f1cd7`) kept as
  `roundtown-server.prev-2026-12-16-40`; the database dumped to
  `/var/backups/roundtown/before-situations-2026-12-16.dump` (77,259
  bytes, twelve tables with data); none of the knobs only tests may use
  in the env (its names read, no value of it).
- **After**: the usual start-up lines alone, season 4 ending in
  2,331,888 s; no warning, error or panic.
- **A game played on it**, from this PC, hidden, its own account, the
  desktop build of `a9a050c`'s game with the scripted driver in it
  (never committed): online at once (15:15:28 UTC), Bridge Wars **on
  the town's map as it was thrown** (in the waiting room at 15:15:46, in
  seat 1), the stall's eight as the server said them, and eight minutes
  stood at home while the computer's seven played; the device left at
  15:23:54, and the server gave the game up a minute later (15:24:54),
  rating it as any is. **In those nine minutes the computer's players
  bought five things at the stall with skulls**, as the game's line of
  them says as it is given up: an RC Bomb at 276 s, a Ground Slam at
  362, a Sleep Dart at 400, an RC Bomb at 447 and an EMP at 522 (in
  whole games of the computer alone the first whole skull comes at 245
  s on the town's map, as the middle game has it). What each was bought
  for is counted in the server's tests alone, not in its journal. No
  warning, no error and no panic in the journal from the restart on.
- **Not done**: a game with a person playing against them; a phone.
- **To go back**: `roundtown-server.prev-2026-12-16-40` is the same
  protocol, its computer's players buying by their leanings alone:
  every app plays on either.

## The server of protocol 40 deployed (13:14:43 UTC on 2026-12-15, 22:14 here)

Hajun's asks of 2026-12-15: the Black Market reworked after his
girlfriend never bought at it (all eight sold every game, paid in
skulls, the Knight guarding your anchor, a Graveyard's zombies gone
after a minute, taps landing on ground; `docs/black-market/README.md`,
`skulls.md`), his new prices and rarities, everyone beginning with the
Gen and 3,000 coins (`docs/bag.md`), and seasons of four weeks
(`docs/ranks.md`). He asked for the push and the APK ("ok when ur done,
push and build apk, and include the other sesion iphone 17 fix"); the
deploy is by the rule here, one with every change to `shared/`, which he
was told of before.

- **Protocol 40**: what a game's stall sells is told (`Tell::Seated`,
  `Back`), a purse is five long, and two fields are new
  (`UnitSeen::ends`, `Kit::graveyard_until`). **APK 97 and older are
  told to update from now**; APK 99 is the one that plays online (APK
  98, built an hour before from the same commit, had Bridge Wars' chat
  over the skulls: `docs/building.md`).
- **Built from a copy** of `1a66eee` (pushed first, with the iPhone's
  `6d54979` under it), written out through an index of its own, its 919
  files checked against the commit by hash, and laid over it the six
  files of another session's Knock Off work of 2026-12-10, deployed
  since then and still not committed (each the same, by sha256, as at
  the six deploys before). In that copy `roundtown_net`'s 634 pass and
  the server's 352, cargo compiling both crates from that copy for the
  tests and for the VM; in release `d68f1cd7` by sha256 (14,994,224
  bytes), the same on the VM. (`a9a050c`, the chat moved, after it, is
  the game's alone: nothing of it is the server's.)
- **Before**: someone in and out of the town between 12:07 and 12:39
  UTC, and a search for Bridge Wars given up; nobody connected from
  12:39:11 (looked at some twenty minutes before the restart, and twice
  in the minute before it).
  The binary before (`a56e1a65`) kept as
  `roundtown-server.prev-2026-12-15c-39`; the database dumped to
  `/var/backups/roundtown/before-40-2026-12-15.dump` (77,266 bytes,
  twelve tables with data); none of the knobs only tests may use in the
  env (its names read, no value of it).
- **After**: the usual start-up lines alone: eight accounts, five with
  a bag kept (the other three are read as an account made before
  2026-12-15 began, with the red sports car: `docs/bag.md`), and "the
  tables are in season 4, the clock in season 4 (which ends in 2339117
  s)", 2027-01-11 15:00 UTC, as seasons of four weeks have it. This PC's
  own account online from the desktop build of `1a66eee`, hidden, five
  minutes after the restart, the town's clock the server's to within 7
  ms.
- **A game played on it**, from this PC, hidden, its own account, the
  same build with the scripted driver in it (never committed): Bridge
  Wars, **on the volcano as it was thrown** (in the waiting room at
  13:26:13 UTC, in seat 1); **the stall's eight as the server said
  them**, Ground Slam, RC Bomb, Sleep Dart, EMP, Graveyard, Knight, Giant
  Potion and Lifeline, and season 4 ending at 1,799,679,600 as the
  server has it; three minutes stood at home while the computer's seven
  played (kills, falls, what was taken off whoever fell, two walking
  into a trap); the device left at 13:29:21, and the server gave the
  game up a minute later, rating it as any is ("swings told: seat 1 0
  (0 over seven a second, 0 blows of no swing)"). No one bought at the
  stall in those four minutes (in whole games of the computer alone a
  first whole skull comes at 213 to 245 s as the middle game has it).
  Its pictures showed the chat over the skull row: mended in the game
  (`a9a050c`, APK 99; `docs/black-market/skulls.md`). No warning, no
  error and no panic in the journal from the restart on.
- **Not done**: a person buying with skulls on the VM; a new account
  made there (the bag written as it is made is the server's alone:
  `login::account_of`); a game with two people in it; a phone; an
  iPhone.
- **To go back**: `roundtown-server.prev-2026-12-15c-39` is protocol
  39, the Black Market as it was: APK 97 plays on it, and APK 98 and 99
  are told to update by it. Seasons there are three days again, so
  season 4 would close at 00:00 on 2026-12-18 in Korea.

## The server of protocol 39 deployed (21:26:11 UTC on 2026-12-14, 06:26 on 2026-12-15 here)

Hajun's ask of the night of 2026-12-14: the Black Market's Life Grip
turned round, "instead of making ur teammate teleport to you, you
teleport to your teammate, after a shrinking timer effect like the
potion effect" (the Lifeline: the entry of 2026-12-15 at the top of
`docs/black-market/grip.md`). He had been told it would be an APK of its
own with a protocol of its own and a deploy; going ahead with the deploy
was by the rule here, a deploy with every change to `shared/`.

- **Protocol 39**: nothing is sent that was not sent before, but what
  `Use::Grip` and `Tell::Grip` say means the other body (whoever used it
  is the one carried), so an app from before would fly the wrong one.
  **APK 96 and older are told to update from now**; APK 97 is the one
  that plays online (`docs/building.md`).
- **Built from a copy** of `ec11d04` (pushed first), written out
  through an index of its own, its 914 files checked against the commit
  by hash, and laid over it the six files of another session's Knock
  Off work of 2026-12-10, deployed since then and still not committed
  (each the same, by sha256, as at the five deploys before). In that
  copy `roundtown_net`'s 605 pass and the server's 336, cargo compiling
  both crates from that copy for the tests and for the VM; in release
  `a56e1a65` by sha256 (14,948,704 bytes), the same on the VM.
- **Before**: nobody connected since 18:38 UTC (the last `stats:` line
  at 18:36:24, of this PC's own game after the deploy before; looked at
  20:59, 21:21 and 21:26). The binary before (`9c2ae2db`) kept as
  `roundtown-server.prev-2026-12-15b-38`; the database dumped to
  `/var/backups/roundtown/before-39-2026-12-15.dump` (76,673 bytes,
  twelve tables with data); none of the knobs only tests may use in the
  env (its names read, no value of it). The server before had logged
  three packets it could not read (`renetcode`, 18:45, 19:44 and 21:19
  UTC), with nobody connected: a stranger's at the port, none of ours.
- **After**: the usual start-up lines alone ("the tables are in season
  4, the clock in season 4"); this PC's own account online from the
  desktop build of the commit (the scripted driver in it), hidden, 11 s
  after the restart (21:26:22 UTC), the town's clock the server's to
  within 11 ms.
- **A game played on it**, from this PC, hidden, its own account, the
  desktop build with the scripted driver in it (never committed):
  Bridge Wars, **on Mars as it was thrown** (in the waiting room at
  21:27:31 UTC, in seat 2); the stall's four as the server said them
  the Ground Slam, the EMP, the Graveyard and **the Lifeline**; three
  minutes stood at home while the computer's seven played; then the
  device left (21:30:39), its body standing in its place as a closed
  app's does. **And the computer's teammate used a Lifeline there**, 50
  s after: "seat 6 used the Lifeline: seat 6 carried to seat 2, 33.4 m
  to [65.5, 0.2, 65.5] in 1.16 s" (21:31:29 UTC), home to this PC's
  seat, five seconds before a raider broke the anchor there: bought,
  waited for and carried by the server's own players on the VM, seen by
  no device. The server gave the game up a minute after the device
  left (21:31:41: "the teams came [0, 0, 3, 0]", "swings told: seat 2 0
  (0 over seven a second, 0 blows of no swing)"), rating it as any is.
  No warning, no error and no panic in the journal from the restart on.
- **Not done**: a person's Lifeline on the VM (it wants amethyst from
  the middle of the map, and the knobs that hand things out are tests':
  the whole of it was played by two copies against a server on this PC,
  `docs/black-market/grip.md`); one seen from a device on the VM; a
  game with two people in it; a phone; an iPhone.
- **To go back**: `roundtown-server.prev-2026-12-15b-38` is protocol
  38, the Life Grip as it was: APK 95 and 96 play on it, and APK 97 is
  told to update by it.

## The server deployed again at protocol 38 (18:32:24 UTC on 2026-12-14, 03:32 on 2026-12-15 here)

Hajun's ask of the small hours of 2026-12-15, having been on the
volcano: the computer's players "tend to stand still a lot during
faceoff or pvp in a weird way" (the entry of that day at the top of
`docs/bridge-wars.md`: hurt, one went home only where it could walk the
whole way, and otherwise stood by whoever was on it; now it goes over
the jumps on its way, and with no way home fights on). The players are
the server's online, so the change is nothing there until it is
deployed; he had been told it would be, with the lava. The lava's look,
of the same commit, is the game's alone and not the server's.

- **Protocol 38 still**: nothing sent that was not sent before. **APK
  95 plays on**, against the changed players from now; APK 96 has the
  same players offline.
- **Built from a copy** of `0e0a19a` (pushed first, at 03:11 here),
  written out through an index of its own, its 914 files checked
  against the commit by hash, and laid over it the six files of another
  session's Knock Off work of 2026-12-10, deployed since then and still
  not committed (each the same, by sha256, as at the four deploys
  before). In that copy `roundtown_net`'s 596 pass and the server's 336,
  cargo compiling both crates from that copy for the tests and for the
  VM; in release `9c2ae2db` by sha256 (14,941,736 bytes), the same on
  the VM.
- **Before**: nobody connected since 15:42:07 UTC (no `stats:` line
  after 15:41:34; looked at 18:24 and again at 18:32). One account had
  played on the server of 15:26 meanwhile: games of Bridge Wars found
  and left before the fight, and one played from 15:36 to 15:41 UTC and
  rated. The binary before (`70f02e64`) kept as
  `roundtown-server.prev-2026-12-15-38`; the database dumped to
  `/var/backups/roundtown/before-way-home-2026-12-15.dump` (76,668
  bytes, twelve tables with data); none of the knobs only tests may use
  in the env (its names read, no value of it). The server before had
  logged three packets it could not read (`renetcode`, 17:33, 17:37 and
  18:08 UTC), with nobody connected: a stranger's at the port, none of
  ours.
- **After**: the usual start-up lines alone ("the tables are in season
  4, the clock in season 4"); this PC's own account online from the
  desktop build of the commit, hidden, 11 s after the restart (18:32:35
  UTC), the town's clock the server's to within 11 ms.
- **A game played on it**, from this PC, hidden, its own account, the
  desktop build with the scripted driver in it (never committed):
  Bridge Wars, **on Mars as it was thrown** (in the waiting room at
  18:33:54 UTC); the stall's four as the server said them the Ground
  Slam, the RC Bomb, the Knight and the Giant Potion; three minutes
  stood at home while the computer's seven played (kills, things
  dropped on land, a trap stepped on, amethyst's Tier II 240 s in);
  then the device left (18:37:03) and the server gave the game up a
  minute after ("the teams came [0, 3, 0, 0]", "swings told: seat 1 0
  (0 over seven a second, 0 blows of no swing)"), rating it as any is.
  No warning, no error and no panic in the journal from the restart on.
- **Not done**: a game on the volcano on the VM itself (the throw was
  Mars again, and the knob that says which map is a test's); the
  changed players watched in a game online by anyone; a game with two
  people in it; a phone; an iPhone.
- **To go back**: `roundtown-server.prev-2026-12-15-38` is protocol 38
  with the players as they were: every app of 38 plays on it.

## The server of protocol 38 deployed (15:26:34 UTC on 2026-12-14, 00:26 on 2026-12-15 here)

Hajun's ask of the evening of 2026-12-14: his third map of Bridge Wars,
the volcano, among the maps a game is thrown on, a third of the games on
each (the entry of that night at the top of `docs/bridge-wars.md`), in
APK 95 (`docs/building.md`). Online the map is the server's throw and
the computer's players are the server's, so there is no volcano in a
game online until it is deployed. He had said "then build apk and push
to git once u done with that", and of a deploy nothing: the rule here is
a deploy with every change to `shared/`, and without one APK 95, which
is protocol 38, would be told to update by the server of 37 and play
nothing online. Going ahead was mine.

- **Protocol 38**: `ArenaMap` has a third map, said in `Tell::Seated`
  and `Tell::Back`, and an app from before could not read it. **APK 94
  and older are told to update and stay offline** until APK 95 is on
  the phone.
- **Built from a copy** of `b26d2ff` (pushed first, at 00:06 here),
  written out through an index of its own, its 911 files checked
  against the commit by hash, and laid over it the six files of another
  session's Knock Off work of 2026-12-10, deployed since then and still
  not committed (each the same, by sha256, as at the three deploys
  before). In that copy `roundtown_net`'s 596 pass and the server's 334,
  cargo compiling both crates from that copy for the tests and for the
  VM; in release `70f02e64` by sha256 (14,941,416 bytes), the same on
  the VM.
- **Before**: one account in and out of Knock Off's tables until
  15:08:50 UTC and nobody connected from then (no `stats:` line after
  15:08:27; a look at 15:08, the build still running, had found that
  account there, and the restart waited). Season 3 had closed at
  15:00:00 UTC, by the server before ("season 3 closed, 5 titles given,
  season 4 begins"). The binary before (`659651bb`) kept as
  `roundtown-server.prev-2026-12-15-37`; the database dumped to
  `/var/backups/roundtown/before-38-2026-12-15.dump` (76,677 bytes,
  twelve tables with data); none of the knobs only tests may use in the
  env (its names read, no value of it).
- **After**: the usual start-up lines alone ("the tables are in season
  4, the clock in season 4"); this PC's own account online from the
  desktop build of the commit, hidden, 19 s after the restart (15:26:53
  UTC), the town's clock the server's to within 15 ms.
- **A game played on it**, from this PC, hidden, its own account, the
  desktop build with the scripted driver in it (never committed):
  Bridge Wars, **on Mars as it was thrown** (found at 15:28:23 UTC; the
  knob that says which map is a test's, and never on the VM); the
  stall's four as the server said them the Sleep Dart, the Knight, the
  Giant Potion and the Life Grip; three minutes stood at home while the
  computer's seven played, two of them pulling their teammates across
  the map with a Life Grip (73.1 and 69.4 m, the ribbons drawn on this
  device); then the device left (15:31:32) and the server gave the game
  up a minute after ("the teams came [0, 0, 3, 0]", "swings told: seat
  2 0 (0 over seven a second, 0 blows of no swing)"), rating it as any
  is (this PC's account, 613 to 575 in Bridge Wars). No warning, no
  error and no panic in the journal from the restart on.
- **The volcano online, on this PC** (the VM's game being on Mars): a
  server built from the commit, with `RT_ARENA_MAP=volcano` in its own
  env, and one hidden copy of the desktop build against it, a made-up
  account: "Bridge Wars game 0 opened on Volcano" and, on the device,
  "into the waiting room, in seat 1, on Volcano (online)"; on its
  team's island as the server has it, the stall's four the RC Bomb, the
  Graveyard, the Giant Potion and the Life Grip; walked off the edge,
  "fell into the void" on the device and "seat 1 fell" on the server 9
  ms after, standing again 4 s later, the fall in the chat; its pad's
  silver and gold picked up; the computer's seven falling and standing
  again in the server's log meanwhile. No warning but the two a server
  with no database gives; nothing panicked.
- **Not done**: a game on the volcano on the VM itself; a person in the
  lava online (it is asked as a fall is, `Ask::Respawn`, the device
  alone judging the depth, and the server takes it as it takes a
  fall's; what was run online was a fall); a game with two people in
  it; a phone; an iPhone.
- **To go back**: `roundtown-server.prev-2026-12-15-37` is protocol 37,
  two maps: APK 93 and 94 play on it, and APK 95 is told to update.

## The server deployed again at protocol 37 (12:28:27 UTC on 2026-12-14, 21:28 here)

Hajun's asks of that afternoon, of the computer's players of Bridge
Wars and of the Lucky Box (the entry of the evening of 2026-12-14 at
the top of `docs/bridge-wars.md`): online the computer's players are
the server's, and which four things the black stall sells is the
server's throw, so they are in no game until it is deployed. He said to
("after ur done building apk and pushing to git and deploying server").

- **Protocol 37 still**: nothing is sent that was not sent before, the
  stall's four said as ever (`Tell::Seated`, `Tell::Back`), so APK 93
  plays on, and APK 94 beside it; neither is offered a Lucky Box.
- **Built from a copy** of `ef7b035` (pushed first, at 21:19 here),
  written out through an index of its own, its files checked against
  the commit by hash, and laid over it the six files of another
  session's Knock Off work of 2026-12-10, deployed since then and still
  not committed (each the same, by sha256, as at the deploys of
  protocols 36 and 37). In that copy `roundtown_net`'s 596 pass and the
  server's 333, cargo compiling both crates from that copy for the
  tests and for the VM; in release `659651bb` by sha256 (14,859,688
  bytes), the same on the VM.
- **Before**: nobody connected since 09:43:21 UTC, when the game this
  PC's account played after the deploy before was closed (the journal's
  only lines from then to this deploy two of packets it could not
  read, from no connection); the binary before (`cb41f02d`) kept as
  `roundtown-server.prev-2026-12-14-37`; the database dumped to
  `/var/backups/roundtown/before-bots-2026-12-14.dump` (76,468 bytes,
  twelve tables with data); none of the knobs only tests may use in
  the env.
- **After**: the usual start-up lines alone, season 3 with 9,093 s to
  go; this PC's own account online from the desktop build of the
  commit, hidden, 9 s after the restart (12:28:36 UTC), the town's
  clock the server's to within 15 ms.
- **A game played on it**, from this PC, hidden, its own account, the
  desktop build with the scripted driver in it (never committed):
  Bridge Wars, on Mars as it was thrown, found at 12:29:48 UTC; the
  stall's four as the server said them the RC Bomb, the Sleep Dart, the
  Graveyard and the Knight; four minutes stood at home while the
  computer's seven played, with kills near the middle of the map in
  the journal; then the device left (12:33:58) and the server gave the
  game up a minute after ("the teams came [3, 0, 0, 0]", "swings told:
  seat 0 0 (0 over seven a second, 0 blows of no swing)"), rating it as
  any is (this PC's account, 660 to 620 in Bridge Wars). No warning, no
  error and no panic in the journal from the restart on.
- **Not done**: a game with two people in it; a phone; an iPhone.
  Nobody has played against these players but in that game, where this
  PC's seat stood still.
- **To go back**: `roundtown-server.prev-2026-12-14-37` is protocol 37
  too, the players and the Lucky Box as they were: APK 93 and 94 both
  play on it.

## The server of protocol 37 deployed (09:41:01 UTC on 2026-12-14, 18:41 here)

Hajun's ask of that afternoon: a punch thrown no oftener than seven
times a second however fast its button is pressed, against programs
that tap for you ("put the server attack speed limit ... so u cannot
attack faster than that even if u tap faster", "i think it should be
like 7 a second cap"; the entry of later on 2026-12-14 at the top of
`docs/bridge-wars.md`), in APK 93 (`docs/building.md`). He had not said
to deploy in so many words: the limit he asked for is the server's, and
the rule here is a deploy with every change to `shared/`. Going ahead
was mine.

- **Protocol 37**: APK 92 and older are told to update and stay offline
  until APK 93 is on the phone. `Ask` has a new variant at its end,
  `Swing`, which a device sends for every punch it throws; in a game of
  Bridge Wars the server takes a blow told (`Punch`, `HitAnchor`,
  `HitSentry`, `HitUnit`) only as one of a swing told, so an app from
  before, let in, would land nothing.
- **Built from a copy** of `d42c467` (pushed first, at 18:21 here),
  written out through an index of its own, its 876 files checked against
  the commit by hash, and laid over it the six files of another
  session's Knock Off work of 2026-12-10, deployed since then and still
  not committed (each the same, by sha256, as at the deploy of protocol
  36). In that copy `roundtown_net`'s 529 pass and the server's 316,
  cargo compiling both crates from that copy for the tests and for the
  VM; in release `cb41f02d` by sha256 (14,730,896 bytes), the same on
  the VM.
- **Before**: one account in and out of the town until 08:48:50 UTC and
  nobody connected from then; the binary before (`45cd8f0b`) kept as
  `roundtown-server.prev-2026-12-14-36`; the database dumped to
  `/var/backups/roundtown/before-37-2026-12-14.dump` (76,470 bytes,
  twelve tables with data); none of the knobs only tests may use in the
  env.
- **After**: the usual start-up lines alone, season 3 with 19,139 s to
  go; this PC's own account online from the desktop build of protocol
  37, hidden, 32 s after the restart (09:41:33 UTC), the town's clock
  the server's to within 15 ms.
- **A game played on it**, from this PC, hidden, its own account, the
  desktop build with the scripted driver in it (out of the tree again,
  never committed): Bridge Wars, on Mars as it was thrown, the punch
  pressed fifty times a second for thirty seconds where it stood: 1,500
  presses, 210 swings, 7.00 a second, 8 in any one second at most; and
  the server's own line as it gave the game up, a minute after the
  device left: "swings told: seat 2 210 (0 over seven a second, 0 blows
  of no swing)". So over a real network, this PC to Seoul, none of the
  game's own swings was refused. The game was rated as any is (this
  PC's account, 630 to 660 in Bridge Wars). No warning, no error and no
  panic in the journal from the restart to the end of it.
- **How to read a game back by it**: every game's end, and every
  giving up, has that line for each person in it (`journalctl -u
  roundtown-server | grep "swings told"`). An app of the game's own has
  nothing over seven a second and no blow of no swing. Swings over
  seven a second from someone on a bad connection, more than four held
  up and come at once, would be the first sign that four in hand
  (`swing::IN_HAND`) are too few; blows of no swing, of something that
  tells of a blow before its swing (a new thing to hit not run after
  `net::SwingsTold`), or of an app that is not the game's own.
- **Not done**: APK 93 on Hajun's phone. It was attached for the
  measuring (APK 92 put back on it at 16:52 here) and had been
  unplugged by the time of the deploy: until APK 93 is on it, it is
  told to update. No game with two people in it; no iPhone.
- **To go back**: `roundtown-server.prev-2026-12-14-36` is protocol 36,
  which APK 93 does not play on; APK 92 is `d7b24b5`'s.

## The server of protocol 36 deployed (00:43:46 UTC on 2026-12-14, 09:43 here)

Hajun's ask of the night of 2026-12-13: Bridge Wars' Black Market, the
town's map as he changed it that night and its buses stopping for
nobody, amethyst's and dynamite's numbers of his sheet (the entry of
2026-12-13 at the top of `docs/bridge-wars.md`, `docs/black-market/`),
all of it in APK 91 (`docs/building.md`); his "then build apk and push to
git and deploy server when you are done".

- **Protocol 36**: APK 90 and older are told to update and stay offline
  until APK 91 is on the phone. `Use`, `Utility`, `Tell` and `Ask` have
  new variants and a game's room new replicated things (the stall's
  four, the units, who lies how, what is switched off).
- **Built from a copy** of `6be6d50`, written out through an index of
  its own, its 875 files checked against the commit by hash, and laid
  over it the six files of another session's Knock Off work of
  2026-12-10, deployed since then and still not committed (each the
  same, by sha256, as that session listed them on 2026-12-12): so online
  Knock Off's computer players are those of 2026-12-10, offline (APK 91)
  the committed ones. In that copy `roundtown_net`'s 524 pass (the
  commit's 521 and the 2026-12-10 work's three) and the server's 315.
  Cargo compiled both crates from the copy, for the tests and for the VM
  (its logs say so: the trap of the deploy of protocol 35, below). In
  release for the VM, `45cd8f0b` by sha256. Built and put there by
  `server/deploy.sh`'s own commands run one by one, the binary named by
  its whole path (the script looks under the folder it is run from, and
  the copy's build is in the repository's `target/`).
- **Before**: one account had been in and out of the town since 00:17 UTC and
  left at 00:40:41, and nobody was connected from then (no `stats:` line
  for 150 s, read at 00:43:34 and at 00:43:40); the binary running (`6e5d5b57` by sha256, protocol 35's of 2026-12-12)
  kept as `roundtown-server.prev-2026-12-14-35`; the database dumped to
  `/var/backups/roundtown/before-36-2026-12-14.dump` (76,197 bytes);
  `/etc/roundtown/env` read for the names of the knobs only tests may
  use (`RT_ARENA_STOCK`, which a release server reads too, `RT_STALL`,
  `RT_ARENA_MAP`, `RT_SEASON_SECS`): none.
- **Deployed** at 00:43:46 UTC: "8 accounts", "5 bags kept", "5 of 5 accounts
  with a bag have something standing on their land", "5 ratings and 9
  season titles kept, the last season closed Some(2)", "the tables are in
  season 3, the clock in season 3 (which ends in 51374 s)", at 15:00 UTC
  that day; nothing else in its
  log but its usual lines, no warning and no error.
- **After**: the binary on the VM the one built (`45cd8f0b`); this PC's own
  account online from the desktop build of the landing tree (protocol
  36, its Knock Off files the commit's, as APK 91's are), hidden, on the
  Intel card: "online as 똥", the town's clock the server's to within 15
  ms, and on the VM "똥#3690 joined, in Town(0)" 17 s after the restart;
  and gone again.
- **Not done**: no game played on the VM: no Black Market bought from
  there, neither map of Bridge Wars with it; nothing on a phone.

## The server of protocol 35 deployed (10:45:39 UTC on 2026-12-12, 19:45 here)

Hajun's asks of 2026-12-12: Mars as he changed it (the entries of that
afternoon at the tops of `docs/bridge-wars.md` and
`docs/bridge-wars-map.md`; his "then build apk and push to git and
deploy"), the Sentry, ten traps and the fireball of that evening
(`docs/bridge-wars.md`), and Knock Off's ice of later that evening
(`docs/knock-off.md`), all of it in APK 90 at his word to the other
sessions ("include in the apk 90", "ye include it"; `docs/building.md`).

- **Protocol 35**: APK 89 and older are told to update and stay offline
  until APK 90 is on the phone. 34 (Mars, the Sentry) never ran on the
  VM; 35 is Knock Off's ice, whose every break an app of 34 would draw
  otherwise.
- **Built from a copy** of `a86d664`, written out through an index of
  its own, its 804 files checked against the commit by hash, and laid
  over it the six files of another session's Knock Off work of
  2026-12-10, deployed since then and still not committed, `computer.rs`
  with that session's fix of that evening (each the same, by sha256, as
  that session listed them; `floe.rs` the committed one): so online
  Knock Off's computer players are those of 2026-12-10 with the fix,
  offline (APK 90) the committed ones with it. In that copy
  `roundtown_net`'s 414 pass (the commit's 411 and the 2026-12-10 work's
  three) and the server's 208. In release for the VM, `1f60a0a0`.
- **A trap on the way**: the copy's first run of its tests compiled
  nothing and ran the clean copy's (`docs/building.md`, APK 90): cargo
  names a workspace crate's build by its path within the workspace, so
  that two copies built into one `target/` share it, and judges it by its
  files' times, the overlay's kept from 2026-12-10 by `cp -p` and the
  rest written before that build. Touched and run again: the 414. The
  build for the VM had compiled both crates from the copy (its log says
  so).
- **Before**: nobody connected since 09:27:18 UTC (bunnihihi and helpme
  had played Knock Off; a seat dropped at 05:32 and taken again leaves a
  join with no "left" line, so the joins outnumber the leaves by one);
  the binary running (`1e9507fb`) kept as
  `roundtown-server.prev-2026-12-12-33`; the database dumped to
  `/var/backups/roundtown/before-35-2026-12-12.dump` (72,585 bytes);
  `/etc/roundtown/env` read for the knobs only tests may use and for
  `RT_ARENA_MAP`: none.
- **Deployed** at 10:45:39 UTC: "8 accounts", "4 bags kept", "5 ratings
  and 9 season titles kept, the last season closed Some(2)", "the tables
  are in season 3, the clock in season 3 (which ends in 188061 s)", at
  15:00 UTC on 2026-12-14; nothing else in its log but its usual lines,
  no warning and no error.
- **After**: this PC's own account online from the desktop build of
  protocol 35, hidden: "똥#3690 joined, in Town(0)" 19 s after the
  restart, the town's clock the server's to within 15 ms, standing before
  its plot with its coins and gems; and gone again. No game played on the
  VM yet: neither map of Bridge Wars with the Sentry, nor Knock Off's new
  ice.
- **Rolling back** to `.prev-2026-12-12-33` gives protocol 33, which APK
  90 cannot play: APK 89 would have to go back on the phones with it.

## The server of protocol 33 deployed (17:28:43 UTC on 2026-12-11, 02:28 on the 12th here)

Hajun's asks of the evening of 2026-12-11 (the entry of that night at the
top of `docs/bridge-wars.md`: every game of Bridge Wars thrown half and
half between the town's map and Mars, the minimap's island in the void,
the ring round the void) and of later that night (the tops of
`docs/bag.md` and `docs/town.md`: the bench and the planter in the shop,
Rare, `THINGS` 120, and two sitting on the bench).

- **Protocol 33**: `Tell::Seated` and `Tell::Back` say which of Bridge
  Wars' two maps a game is on, a field more, which an older app cannot
  read: **APK 88 and older are told to update** and stay offline until
  APK 89 is on the phone. The bench and the planter alone would have
  needed no new number: the server prices them by `THINGS`.
- **Pushed first** (`2f6d922`, at 17:04 UTC), at Hajun's word to the
  other session at 01:55 here ("just build apk and puush to git first"):
  two people had been playing Knock Off on the VM since 16:46 UTC, one
  game after another. **Deployed at Hajun's "im off now deploy"**, once
  the journal showed nobody connected: bunnihihi left at 17:25:58 UTC
  and helpme at 17:27:50.
- **Built from the tree**, with everything in `server/` and `shared/`:
  that night's work of both sessions, committed in `2f6d922`, and
  **another session's Knock Off work of 2026-12-10, deployed since then
  and still not committed** (its files unchanged since 22:27 on
  2026-12-10 here, so the VM's Knock Off is as it was); in release for
  the VM, `1e9507fb`. Rebuilding from git as it stands would put Knock
  Off's players of before 2026-12-10 back.
- **Before**: the database dumped to
  `/var/backups/roundtown/before-33-2026-12-12.dump` (71,542 bytes); the
  binary running (`1900b012`) kept as
  `roundtown-server.prev-2026-12-12-32`; `/etc/roundtown/env` read for
  the knobs only tests may use (`RT_SEASON_SECS`, `RT_LAND_GRACE`,
  `RT_LATE_SEASON`) and for `RT_ARENA_MAP`, which would throw one map
  every game: none. The server before had closed season 2 at 15:00:00
  UTC ("season 2 closed, 4 titles given, season 3 begins").
- **Deployed** at 17:28:43 UTC: "the last season closed Some(2)", "the
  tables are in season 3, the clock in season 3 (which ends in 250277
  s)", at 15:00 UTC on 2026-12-14; nothing else in its log but its
  usual lines, no warning and no error.
- **After**: this PC's own account online from the desktop build, hidden
  ("똥#3690 joined, in Town(0)", the town's clock the server's to within
  13 ms), and gone again. **helpme#3901 joined 14 s after the restart**,
  left 4 s later, joined again 2 s after that and stayed: an app of
  protocol 33, the server admitting a device only once replicon has
  found its protocol the same (`players::admit`, `AuthorizedClient`);
  which app, and on what, is not known here. No game of Bridge Wars had
  opened when this was written: the journal says "Bridge Wars game N
  opened on Town" or "on Mars" as each opens, and the first few should
  show both.
- **Rolling back** to `.prev-2026-12-12-32` gives protocol 32, which APK
  89 cannot play: an APK of 32 would have to go back on the phones with
  it; and a bench or a planter bought meanwhile would be a thing that
  server has no price for (what it would do with one, not tried).

## The server of protocol 32 deployed (12:56:00 UTC on 2026-12-11, 21:56 here)

Hajun's ask of 2026-12-11 (the entry of that day at the top of
`docs/bridge-wars.md`): Bridge Wars on his new map, the island in the
void and its fifth generator, the computer's players bridging to it,
Fortify Anchor not sold, the builder's steps for 3, 6 and 10 sapphire.

- **Protocol 32**: APK 87 and older are told to update and stay offline
  until APK 88 is on the phone. With the map before in it, an older app
  would have everyone stood 50 m over its waiting room's floor, and the
  island's generator taken for a team's forge.
- **Built from the tree**, with everything in `server/` and `shared/`:
  this day's work, committed with this entry, and **another session's
  Knock Off work of 2026-12-10, deployed since then and still not
  committed**, so that its computer players are as they were on the VM;
  in release for the VM, `1900b012`. Rebuilding from git as it stands
  would put Knock Off's players of before 2026-12-10 back.
- **Before**: nobody connected since 10:54 UTC (bunnihihi and helpme had
  played Knock Off until then); the database dumped to
  `/var/backups/roundtown/before-32-2026-12-11.dump` (71,488 bytes); the
  binary running (`c279df95`) kept as `roundtown-server.prev-2026-12-11-31`;
  `/etc/roundtown/env` read for the knobs only tests may use
  (`RT_SEASON_SECS`, `RT_LAND_GRACE`, `RT_LATE_SEASON`): none.
- **Deployed** at 12:56:00 UTC, two hours before season 2 closes at 15:00
  UTC (00:00 on the 12th here), so that this server closes it: "the
  tables are in season 2, the clock in season 2 (which ends in 7440 s)",
  "the last season closed Some(1)"; nothing else in its log but its
  usual lines.
- **After**: this PC's own account online from the desktop build, hidden
  ("똥#3690 joined, in Town(0)", the town's clock the server's to within
  6 ms), and gone again.
- **Rolling back** to `.prev-2026-12-11-31` gives protocol 31 and the map
  before, which APK 88 cannot play: an APK of 31 would have to go back on
  the phones with it.

## Knock Off's computer players as bold as before again, deployed (13:26:02 UTC on 2026-12-10, 22:26 here)

Hajun's of that evening (the entry of later on 2026-12-10 at the top of
`docs/knock-off.md`): the night's calming of the computer's players off,
the rest of the night's kept. He asked for no deploy, APK or push; it is
deployed by the rule that a change to `shared/` goes onto the server with
it, and he was trying the players online.

- **Protocol 31 still**: nothing sent changed, and every app of 31 plays
  on; offline a device has the players its APK was built with (APK 87:
  those before the night).
- **Built from the tree, not yet committed**: `5f45751` with the night's
  work and this in `server/` and `shared/`, in release for the VM,
  `c279df95` on both sides. Rebuilding from git as it stands would put
  the players of before the night back, hops after a slide and all.
- **Before**: bunnihihi and helpme were in a game of Bridge Wars from
  13:05:52 UTC; the deploy waited for it to close (13:25) and for both to
  go, and nobody was connected. The database dumped to
  `/var/backups/roundtown/before-ko-bold-again-2026-12-10.dump` (70,352
  bytes); the binary running (`007d0701`, the night's) kept as
  `roundtown-server.prev-2026-12-10b-31`.
- **Deployed** at 13:26:02 UTC: in season 2 on both sides, "which ends in
  92038 s"; nothing else in its log but its usual lines.
- **After**: this PC's own account online from the desktop build, hidden
  ("똥#3690 joined, in Town(0)", the town's clock the server's to within
  16 ms).
- **Rolling back**: to `.prev-2026-12-10b-31` gives the night's calmer
  players, to `.prev-2026-12-10-31` those before the night; nothing else.

## Knock Off's computer players of 2026-12-10 deployed (17:15:37 UTC on 2026-12-09, 02:15 on the 10th here)

Hajun's ask of that night about Knock Off's computer players (the entry
of 2026-12-10 at the top of `docs/knock-off.md`). He asked for no deploy,
and for no APK and no push; it is deployed by the rule that a change to
`shared/` goes onto the server with it, the computer's players being the
server's online.

- **Protocol 31 still**: nothing sent changed. The server thinks for its
  computer players, walks them about before the game and says when they
  hop; a device plays out the launches it is sent by the same slide as
  before. APK 86 and older apps of 31 play on, and against the new
  players; a device's own computer players, at a table it hosts offline,
  stay the old ones until an APK built with this (APK 87, the other
  session's, of a commit without it, is not).
- **Built from the tree, not yet committed**: commit `eef911c` with this
  change alone in `server/` and `shared/` (`server/src/knock_off.rs`,
  `shared/src/knock_off.rs` and its `computer.rs`, `hop.rs`, `loiter.rs`
  and `stand_ins.rs`), in release for the VM, `007d0701` on both sides.
  Rebuilding from git as it stands would put the old players back.
- **Before**: nobody connected (helpme#3901 was on 14 s at 17:10:51 UTC
  and left at 17:11:05, nobody since); the database dumped to
  `/var/backups/roundtown/before-ko-bots-2026-12-10.dump` (70,024 bytes);
  the binary running (`632e5bda`, protocol 31's of 2026-12-08) kept as
  `roundtown-server.prev-2026-12-10-31`; `/etc/roundtown/env` read for the
  knobs only tests may use (`RT_SEASON_SECS`, `RT_LAND_GRACE`,
  `RT_LATE_SEASON`): none.
- **Deployed** at 17:15:37 UTC: in season 2 on both sides, "which ends in
  164663 s", at 15:00 UTC on the 11th (00:00 on the 12th here); nothing
  else in its log but its usual lines.
- **After**: this PC's own account online from the desktop build, hidden
  ("똥#3690 joined, in Town(0)", the town's clock the server's to within 7
  ms), and gone again.
- **Rolling back** to `.prev-2026-12-10-31` gives the old computer
  players, nothing else.

## The server of protocol 31 deployed (12:15:39 UTC on 2026-12-08)

Hajun's asks after APK 85 (the entries of 2026-12-08 at the tops of
`docs/bridge-wars.md`, `docs/minigames.md`, `docs/knock-off.md` and
`docs/bag.md`), at his "then rebuild apk and push".

- **Why a new number**: the end of a game of Bridge Wars says where each
  team came and how many each seat killed (`ArenaStage::Over { winner,
  places, kills }`), which an app of protocol 30 would read wrong. **APK
  85 and older are told to update.** The new prizes are the server's own
  numbers, and would have needed none.
- **Nothing new in the database**, nothing kept that was not: the
  database's tests not run again, nothing of them having changed, and no
  rehearsal on the VM.
- **Before**: nobody connected (two people played Knock Off until 11:42
  UTC, the last leaving at 11:42:29, nobody since); the database dumped
  to `/var/backups/roundtown/before-31-2026-12-08.dump` (68,109 bytes, the
  twelve tables' data the night's dump has); the binary running
  (`8a4fee0c`, protocol 30's) kept as
  `roundtown-server.prev-2026-12-08-30`; `/etc/roundtown/env` read for the
  knobs only tests may use (`RT_SEASON_SECS`, `RT_LAND_GRACE`,
  `RT_LATE_SEASON`): none.
- **Deployed** at 12:15:39 UTC (21:15 here), well before season 1 closes
  at 15:00 UTC (00:00 on the 9th here), so that it closes it on time:
  built here in release for the VM from the tree that is committed
  (`90c980d5`, the same bytes on the VM). Its first start: "6 accounts
  ... 3 bags kept, 1 signs changed", the ranks in season 1 on both sides,
  "which ends in 9861 s", at 15:00:00 UTC; nothing else in its log but
  its usual lines.
- **After**: this PC's own account online from the desktop build, hidden
  ("똥#3690 joined, in Town(0)", the town's clock the server's to within
  13 ms), and gone again ("똥 left"), nothing wrong on either side.
- **Rolling back** to `.prev-2026-12-08-30` would pay the old prizes and
  end Bridge Wars with no places or kills, and APK 86 would be told to
  update.

Then APK 86 (`docs/building.md`).

## The server of protocol 30 deployed (15:00:10 UTC on 2026-12-06)

Hajun's five small asks of that evening (the entries of later on
2026-12-06 at the tops of `docs/bridge-wars.md`, `docs/land.md`,
`docs/knock-off.md`, `docs/bag.md`, `docs/minigames.md` and
`docs/house-builder.md`), at his "then build apk and push to git".

- **Why a new number**: what a game pays may be less than nothing now
  (`Results::prizes` and the rest are `i32`), and a sign says one of nine
  words where it said what was typed (`Deed.sign` a `land::Sign`,
  `Ask::Place`): an app of protocol 29 would read both wrong. **APK 84
  and older are told to update.**
- **Not rehearsed on the VM** this time, as the morning's was: the
  database is changed only by a column added if it is not there
  (`players.place`) and the loss's deal (`Bank::lose`, one transaction);
  the server's five database tests, the loss taking 50 coins to nothing
  with one line of -50 and the sign's word kept among them, passed
  against this PC's Postgres (`RoundTown-wt/pg`).
- **Before**: nobody connected (the last had left at 14:29:54 UTC, and
  nobody had come since); the database dumped to
  `/var/backups/roundtown/before-30-2026-12-06.dump` and compared with
  the morning's, table by table: every row fewer is of the account
  deleted at 07:05 UTC (the journal has it), and every other account's
  are all there with the day's new ones; the binary running,
  the morning's (`c3be2941`), kept as
  `roundtown-server.prev-2026-12-06-29` (`.prev-2026-12-06` being the one
  before it); `/etc/roundtown/env` read for the knobs only tests may use
  (`RT_SEASON_SECS`, `RT_LAND_GRACE`, `RT_LATE_SEASON`): none.
- **Deployed** at 15:00:10 UTC (00:00 on the 7th here): built here in
  release for the VM from Hajun's checkout with this work squashed into
  it, the tree that is committed, `013df272`, the same bytes on the VM.
  Its first start: "6 accounts ... 3 bags kept, 1 signs changed" (one
  account's words of the morning kept and not shown), `players.place`
  added with nobody's word chosen yet, the ranks in season 1 on both
  sides, ending in 172,789 s, at 00:00 on 2026-12-09 here. Nothing else
  in its log but its usual lines and a stray packet renetcode turned
  away (UDP 443 being QUIC's port too).
- **After**: this PC's own account online from the desktop build, hidden
  ("똥#3690 joined, in Town(0)", the town's clock the server's to within
  11 ms), and gone again ("똥 left"), nothing wrong on either side.
- **Rolling back** to `.prev-2026-12-06-29` would charge the games' fees
  again and show no sign's chosen word (it reads only `players.sign`),
  and APK 85 would be told to update.

Then APK 85 (`docs/building.md`).

## The server of protocol 29 deployed (05:45:38 UTC on 2026-12-06)

All of that day's work, Hajun's eighteen asks of 2026-12-05 (the entries
of 2026-12-06 here and at the tops of `docs/bag.md`, `docs/land.md`,
`docs/ranks.md`, `docs/house.md`, `docs/minigames.md`,
`docs/house-builder.md`, `docs/knock-off.md`, `docs/bridge-wars.md` and
`docs/town-hud.md`), at his "ship when everything passes", given before
the work began.

- **Rehearsed first, twice**, as `SERVER.md` has it: the server's tests
  built here for the VM and run there with `RT_TEST_DB`, on copies of the
  live database restored from a dump of it and on empty ones (04:15 UTC
  with four of the day's six parts in, and 05:41 UTC with all of them).
  Every database test passed: the houses settled once and whole, 103,200
  coins; the accounts' tags; season 1 closed whole on a copy, six titles;
  visits, ratings and tokens; the sign's column. The copies and the dump
  were deleted after.
- **Before**: nobody connected (the last two had left at 15:49:40 UTC on
  the 5th, and nobody had come since); the database dumped to
  `/var/backups/roundtown/before-29-2026-12-06.dump`; the binary running,
  the one of 2026-12-03 (`88ce4446`), kept as
  `roundtown-server.prev-2026-12-06`; `/etc/roundtown/env` read for any
  of the knobs only tests may use (`RT_SEASON_SECS`, `RT_LAND_GRACE`,
  `RT_LATE_SEASON`): none.
- **Deployed** at 05:45:38 UTC (14:45 here): the binary built here in
  release for the VM from the tree as committed, `c3be2941`, the same
  bytes on the VM. Its first start **settled the houses of three
  accounts**: 103,200 coins paid back, 550 to one and 102,650 to another,
  whose bag held three Square Houses, the third's Wide Roof House left
  standing; a line each in `coin_changes` ("houses paid back"); every
  bag's document with its `floors`, each owning only the house standing
  on its plot; `players.sign` added, nobody's sign written yet; the ranks
  in season 1 on both sides, ending in 206,062 s, at 00:00 on 2026-12-09
  here. Nothing else in its log but its usual lines.
- **After**: this PC's own account online from the desktop build, hidden
  ("똥#3690 joined, in Town(0)", the town's clock the server's), and gone
  again ("똥 left"), nothing wrong on either side.
- **Rolling back** to `.prev-2026-12-06` would lose every floor unlocked
  beyond the standing house's (the older server keeps no `floors`), and
  APK 84 would be told to update.

Then APK 84 (`docs/building.md`).

## Nobody is left by a plot that is not theirs: a device says which plot it was last stood by (`Ask::Hello::plot`), and whoever is seated afresh is stood in front of their own (2026-12-06, protocol 29)

Hajun, 2026-12-05, as he approved the plan for that day's work: "also
there was a bug where soemtime when i open the app, i would be standing
on a plot that is not my plot, so fix that." (Where you arrive, which is
in front of your plot since the same day, is the top entry of
`docs/land.md`.)

- **What it was.** An app opens offline, by the plot it has thrown for
  itself (`land::thrown`: any of the 48, another each time it is opened),
  and says in its hello where it stands. The server left a device where
  it said it stood, and stood it by the plot it has only when that spot
  was within 2 m of the middle of some plot (`land::just_arrived`: a
  guess at "has not moved since the app opened"; both gone now). So
  whoever had moved more than that by the time the server heard them
  stayed where their device had guessed, by a plot that was nobody's or
  someone else's, with their own somewhere else in the town.
- **Four ways into it, each run before anything of the rule was
  changed**, hidden on this PC against a server on it, and kept as
  scripts (`scratch/plot/bug-*.txt`, on the lanes' branches with the
  driver; `plotlog` is a line of the driver's that writes which plot is
  yours, where you stand and by which plot). Each ended "BY A PLOT THAT
  IS NOT YOURS":
  1. **A slow answer** (`bug-slow-answer-plain.txt`: the stick held from
     the first frame): the server's answer came 0.8 s after the town was
     up, which is 5 m of walking, and with plot 8 theirs they were left
     on plot 41, nobody's, 167 m from their own. No slow network is
     needed for it, only a finger on the stick: 2 m is under a third of
     a second at a walk, and the opening's cover waits for the server no
     more than two seconds. With the connection held back until 8 m had
     been walked (`bug-slow-answer.txt`, by the app being put away and
     brought back as a phone says it, `suspend` and `resume`): plot 24
     theirs, left on plot 42, 274 m away.
  2. **Back after their plot was let go of** (`bug-back-later.txt`; the
     server with `RT_LAND_GRACE=4`, below, the app put away 8 s): plot 9
     before; back, plot 13 was theirs and they stood where they had been,
     on plot 9, nobody's now, 73 m away. On a phone this is the app left
     for more than five minutes and opened again, the commonest way to
     it: Android keeps the app as it was, standing where it stood.
  3. **The app closed and opened again within those five minutes**
     (`bug-reopened-first.txt` and then `bug-reopened-again.txt` as the
     same account 25 s later; mine, not in the brief): the server had
     kept plot 11 for them; the app, opened again, guessed plot 5, they
     walked 8 m, and were left on plot 5, 173 m from their own. **Their
     seat was kept**, so a rule of "left where they say while the seat
     is kept" alone would not have ended it.
  4. By reading: a device whose body the server still had (a connection
     made again before the old one was noticed gone) was left where it
     said with no look at where that was at all.
- **The rule now** (`players::stays`, `room_for`, `admit`). A device is
  left where it says it stands only if all three: it says it is in the
  town; **its plot was being kept for it** as it sat down, held by its
  body still here or in a game, or left no longer ago than `land::GRACE`
  (`Towns::seat` says so now, `Seating::kept`, by whether the channel had
  a plot for it before it sat; `Towns::sit` is that without the answer,
  for its other callers); and **that plot is the one the device says the
  server last stood it by** (`Ask::Hello::plot`, new: `net::Link::plot`
  on the device, set at every `Tell::Arrive` on the town, none in an app
  just opened, forgotten when the account is started over). Anyone else
  is stood in front of the plot they have, facing it, the camera turned
  behind them (`Tell::Arrive` with no spot, as from a game). So: an app
  just opened is always stood by its own plot, however far it walked
  first; whoever comes back after their plot was let go of is stood by
  the one they are given, the same plot or another; whoever only put the
  app away for a moment stays where they were; and whoever comes out of a
  game given up meanwhile is stood by their plot as anyone back from a
  game is. A device never moves itself to "its" plot: it is the server's
  to say.
- **What the server takes on the device's word**: only which of two
  honest things to do. A device that lied about the plot would be left
  where it says it stands in the town, which is where its own walking
  could take it anyway (its place in the town has always been its own to
  say, checked only for how fast it moves).
- **`RT_LAND_GRACE=<seconds>`** in the server's environment: how long a
  plot is kept for whoever has gone, in place of the five minutes
  (`rooms::plugin` reads it once, `Estate::tick_within`; the server warns
  in its log while it is set). For trying this out and nothing else:
  never on the VM.
- **After**, the same scripts, each ending "BY YOUR OWN PLOT", 0.0 m from
  where the plot arrives, facing its middle, the camera behind (0.1 m in
  the first, the stick still held as the answer came): plot 34; plot 35
  from a guess of 41; plot 1, walked 6 m onto, away past the grace, back
  by plot 40; plot 21 kept, a guess of plot 4 walked 8 m from, back by
  plot 21. And with the five minutes as they are, the app put away 8 s
  and brought back was left where it stood, 6 m onto its plot 38, still
  its own. Pictures and logs under `RoundTown-wt/scratch-plot/bug*-before`,
  `bug*-after`, `kept-after`.
- **Unit tests** (the server's, 174 with these three): what `Towns::seat`
  says of someone new, sat again, back from a game, back within the
  five minutes, back after them onto the plot their own land still fills
  (the same plot, and not kept), moved to another channel, and into a
  channel shut and opened again; `stays` over every case; and
  `room_for` driven over a real `Towns` through an app opened, its body
  still here, gone and back in time saying its plot, saying none and
  saying another, back too late, a channel opened again with the same
  plot number, and out of a game.
- **Not checked**: on a phone, and against a network that is slow by
  itself; `admit` as a whole is run by the runs above and not by a unit
  test (its choice is `room_for`'s, which is).
- **Mine**: the plot in the hello, where the brief had the kept seat
  alone (the third way above is why); a seat given afresh onto the very
  plot they stood on (their own land still filling it after the five
  minutes) stood at its front all the same, as the brief has it;
  whoever comes out of a game given up always stood at their plot;
  `Towns::seat` beside `sit` rather than changing what `sit` gives its
  twenty-odd callers; the knob.

## Whatever the server adds to `PostUpdate` runs before replicon sends; who rides in whose car: `Ask::Passengers`, `Ask::Ride`, `Tell::Passengers` at the ends (later on 2026-12-03)

- **A system of the server's in `PostUpdate` that tells anything is
  `.before(ServerSystems::Send)`. All of them are now, and a test reads
  the server's source for it**
  (`whatever_is_added_to_post_update_is_before_replicon_sends`,
  `server/src/players.rs`). Found that day, before anything of it was
  deployed: with one more system added to `PostUpdate` (`rank::
  call_by_rank`, which was ordered before replicon's sending), a device
  was no longer told its channel, its plots, what anyone wears, or what a
  game had done to its rank; nothing failed and nothing was logged, on
  either side. replicon's sending is two systems in its `Send` set:
  `send_or_buffer` reads what has been told (`ToClients<Tell>`), and
  `send_locally` drains it, and a server runs both every frame. A system
  of ours in `PostUpdate` with no order of its own against that set is
  put wherever the schedule comes out, and adding one system moved
  `players::tell_channels` and `rank::rate_games` to between the two:
  what they told was drained unread. It shows in replicon's own log
  (`RUST_LOG=info,bevy_replicon=debug` on the server: "sending message"
  three times, then "writing message locally" twelve times, the twelve
  being what nobody was sent). Until then the order had happened to come
  out right. Ordered now: `players::mind_passengers` and `tell_channels`
  (chained), `bag::seat_news` (after `tell_channels`), `rank::rate_games`,
  `close`, `look_again` (chained) and `call_by_rank`. **Checked** by two
  copies against a server on this PC, each logging what it was told:
  `Channel`, `Plots`, `Wears`, `Placed` and `Changed` all arrive.
- **Who rides in whose car** (what it is for: the top entry of
  `docs/vehicles.md`). `Ask::Passengers`, said once by the app as it
  comes online: "I draw who rides in whose car: tell me". `Ask::Ride(
  Option<u64>)`: into the car of the driver with that `Member::id`, or
  with `None` out of the one you are in. `Tell::Passengers(Vec<
  Passenger>)` (`Passenger { who, with }`, two accounts' ids): everyone
  in the device's channel of the town who rides in someone's car, in the
  order they got in, the whole list each time it changes
  (`players::tell_channels`, with `Tell::Channel`), told **only to a
  device that has said `Passengers`** (`players::Carpooling`). All three
  at the ends of `Ask` and `Tell`: **protocol 28 still**. An app from
  before says neither ask and is told nothing; a server from before drops
  both asks unread and never says `Passengers`, and the app offers no
  seat. Nothing is kept: who rides is on the bodies in the server's
  memory (`Body::rides`).
- **A passenger's place is taken as its device says it**, with no check
  on how fast it went, while that is within 60 m of the driver
  (`players::rides_near`, `cars::RIDE_SLACK`): the device carries its own
  body with the car as it draws the car, and tells the server where that
  is as it does on foot. And **one step out of the car** that no walk
  could make is taken within 2 s of getting out or being put out, if it
  is no further than 12 m (`players::steps_out`): out beside a car that
  had gone on some metres since the device last said where it was, and
  whether the server hears first that it is out or where it stands now is
  as the two happen to come.
- **Deployed** at 15:25:57 UTC on 2026-12-03 (00:25 on the 4th here), at
  Hajun's "deploy, build, and push", from a tree not yet committed, with
  all three of that day's entries here in it. Before: two people had been
  at a table of Knock Off and had both left by 15:22:23, nobody connected
  after; the binary running, the one of 08:51 UTC on the 1st, kept as
  `roundtown-server.prev-2026-12-03` (`8d693377`). After: the VM's binary
  the same bytes as the build here (`88ce4446`); the service up with its
  usual lines and no warning (5 accounts kept in the database, pushes
  going to both kinds of phone, 6 ratings kept); this PC's own account
  online from the desktop build, hidden ("똥#3690 joined, in Town(0)");
  and nine minutes on, people with the apps from before at a table of
  Knock Off on it, called by their rank ("Platinum ..."), nothing wrong
  in the journal. **Nothing of the database changed**: no table, and no
  statement of the server's. Then APK 81 (`docs/building.md`).

## What someone wears: `rank::Ask::Wear` and `rank::Tell::Wears` at the ends; a body's name is the server's to write in a rated game (later on 2026-12-03)

What it is for: the top entry of `docs/ranks.md` (your rank in a game a
title, what you wear under your name in the town, and everyone called by
their rank in a rated game). **Deployed at 15:25:57 UTC on 2026-12-03**
(the entry above has the deploy).

- **What is said.** `rank::Ask::Wear(Worn)` (3 inside `Ask::Rank`, after
  `Places`), said by the app as it comes online and whenever its player
  chooses another title: "this is what I wear; and tell me what everyone
  in my channel does". `Worn` is `Newcomer`, `Season(Title)` or `Rank {
  game, tier }`, two to six bytes. And `rank::Tell::Wears(Vec<Wearing>)`
  (4 inside `Tell::Rank`, after `Placed`; `Wearing { who, title }`, an
  account and what it wears), which the server says **only to a device
  that has said `Wear`** (`Ranks::titled`): everyone in its channel of
  the town who wears anything but Newcomer, the whole channel each time
  it changes (`players::tell_channels`, with `Tell::Channel`), 48 at the
  most (`the_title_someone_wears_goes_over_the_wire_after_where_a_side_
  came`, `a_channel_s_devices_that_said_what_they_wear_are_told_what_
  everyone_in_it_wears`).
- **What the server believes.** Nothing of the tier: `Ranks::may_wear`
  keeps a season's title only if it was given to that account, and of a
  rank only which game, a rated one; `Ranks::worn` works out the tier as
  it tells it, and it is Newcomer until a game of that game has been
  played this season. Anything else said is Newcomer.
- **No protocol number of its own**: 28 still. **An app from before**
  never says `Wear`, is told nothing new, and is seen in Newcomer. **An
  app with it, against a server from before**: the server drops `Wear`
  unread, nobody is ever said to wear anything, and the app draws
  Newcomer under every person's name in the town.
- **Nothing new is kept**: what someone wears is on their body in the
  server's memory (`Body::wears`) and gone with it; the device says it
  again each time it comes online, from `title.json`. No table, no
  column: the website's privacy policy is as it was.
- **A body's `Member` is the server's to write in a rated game.** Until
  now it was the account's own everywhere but in Blend In (`Disguised`).
  In Bridge Wars, Knock Off and Home Builder (`rank::game_at`) it is the
  account's with the tier before the name, written as everyone goes in
  (each game's `bring_in`) and put back by `rank::call_by_rank` (in
  `PostUpdate`, before replicon sends) the tick they are out of it:
  nothing new is sent, the component every app already draws names from
  says more. `Account` is still who they are: what plots, signs,
  friends and `Tell::Welcome` go by. **Anything on the server that needs
  a person's own name reads `Account`, not `Member`.**

## Where your side came: `rank::Ask::Places` and `rank::Tell::Placed` at the ends; who has left a game of Bridge Wars is out; a game played on with nobody connected (2026-12-03)

What it is for: the top entry of `docs/bridge-wars.md` ("Your team placed
3rd!", Spectate, and Exit paid as staying is). **Deployed at 15:25:57
UTC on 2026-12-03** (the entry at the top has the deploy).

- **What is said.** `rank::Ask::Places` (2 on the wire inside `Ask::Rank`,
  after `Board`), said once by the app as it comes online, after `Watch`:
  "tell me too where my side came in each game rated". And
  `rank::Tell::Placed(Placed { game, place, left })` (3 inside
  `Tell::Rank`, after `Board`; four bytes), which the server says **only
  to a device that asked** (`Ranks::placers`), just before the `Changed` of
  the same game (`rate_games`): `place` from 0, sides that tied sharing
  one, as the game placed them for its prizes; `left`, whoever is told had
  left that game for good before its end (`Played::left`, which every game
  fills: Bridge Wars', the tables', House Builder's), so that the word is
  of a game they are no longer in, whatever they are in now. A device takes
  the first for the game on its screen (`arena::hear`) and keeps the second
  for the plate in the town (`rank::hear`); only Bridge Wars shows either
  (`where_a_side_came_goes_over_the_wire_after_everything_an_app_from_
  before_knows_of_ranks`, `whoever_s_app_asked_is_told_where_their_side_
  came_just_before_what_the_game_did_to_their_rank`).
- **No protocol number of its own**: 28 still. **An app from before** never
  asks and is told nothing new. **An app with it, against a server from
  before**: the server drops `Places` unread; the app says its own count of
  the place on the panel of the game it is in, and nothing of a place on
  the town's plate.
- **One bit means a little more.** `ArenaRound::out` is set for a seat
  whose person has left the game for good, where it was set only for the
  dead whose anchor is gone (`Game::round`). No new number for that either
  (mine): all an app does with the bit is take that seat to be out of the
  fight, which it is; an app from before draws a teammate who has gone as
  out, where it drew them as still playing.
- **A game of Bridge Wars is played on with nobody connected to it**, the
  computer alone, while a team with a person on it is still in the fight
  and every person of it is out of the fight or gone
  (`Game::plays_on_for_its_people`, `run`): to its end at 20:00 at the
  latest, when it pays and rates them as their team came. Until now a game
  was closed as its last person left, and after a minute with nobody
  connected; the minute is still the rule while someone of it is still in
  the fight with their device gone. So the server may be stepping games
  nobody sees: each is one game's work, as any is, and it logs the end as
  any does ("Bridge Wars game N: ... the teams came ...").
- **Nothing new is kept**: no table, no column, nothing written that was
  not; the website's privacy policy is as it was.

## Protocol 28 out, with APK 67; a house's first rating of a season paid (2026-11-30)

- **The server deployed at 07:49:24 UTC** (16:49 in Korea; `docs/building.md`,
  APK 67, has the deploy and the check after it) with everything in the tree
  that day, at Hajun's "build apk and push": protocol 28 (Bridge Wars' anchors, laser,
  fortifying, fireball, the computer's players by level:
  `docs/bridge-wars.md`; everyone's rank from Bronze: `docs/ranks.md`), your
  rating shown and changed (`house::Ask::Mine`, `Tell::Offer`, below), the
  first rating of each house in a season paid 50 (`docs/house.md`, at the
  top), and Knock Off's ice and computer (`docs/knock-off.md`). **APK 66 and
  older are told to update**; APK 67 plays.
- **What is kept, new**: `house_ratings.rewarded`, the season each rater was
  last paid for rating each house, added as the server first starts with
  it, every rating there then counting as paid in season 1; and a line of
  `coin_changes` saying "house rated" for each 50 paid. Nothing new is sent:
  the device sees its balance rise just after its Submit.
- **Tried first on a copy of the live database** on the VM (`copy_scratch`,
  SERVER.md's recipe): the ignored `house::tests::the_database_keeps_visits_
  ratings_and_tokens` through it, writing and reading back a rating's paid
  season (the column added, `integer`, default 1; the copy's ratings all 1
  after); then its `ranks` emptied and the new server started on it: "4
  ratings ... kept", "0 ratings and 0 season titles kept", listening. Dropped
  after.
- **The website's privacy policy** (`../donggeurami-town/privacy.html`,
  dated 30 November already): the season in which rating a house last gave
  you coins, and coins for rating a house among the coins' history. Pushed
  as `d51064b` there, with the game's `b7faf5e`.

## Your rating shown: `house::Ask::Mine` and `house::Tell::Offer` at the ends (2026-11-30)

What it is: the top entry of `docs/house.md`. What is said:
`house::Ask::Mine` (5 on the wire inside `Ask::House`, after `Board`), said
once by the app as it comes online, after `Watch`: "show me the rating I
gave a house, and let me change it"; and `house::Tell::Offer(Option<Offer>)`
(6 inside `Tell::House`, after `Board`), `Offer { owner, name, yours:
Option<Yours> }`, `Yours { halves, words }`, which the server says **only to
a device that asked** (`Houses::minders`), in place of `MayRate`
(`your_rating_goes_over_the_wire_after_everything_an_app_from_before_knows`).
**No protocol number of its own**: protocol 27 when it was written (a peer's
Bridge Wars work in the same tree has 28 for its own reasons). **An app from
before** never asks, and is offered, told and refused as it always was.
**An app with it, against a server from before**: the server drops `Mine`
unread, and the app, told `MayRate`, shows the blank stars as before and
nothing on land it rated as it stands. So it shows once both are out, the
server deployed and an app built with it, and either alone changes nothing
for anyone.

## Searching from the town: `Ask::Searching` and `Tell::Search` at the ends (2026-11-30)

What it is: the top entry of `docs/minigames.md`. What is said:
`roundtown_net::search::Search` (`Looking { game, people, seats }`, `Found {
game, seats }`, `Over`), told by the server as you are seated and as the
people found change, as every seat is taken, and as a search ends without
going in; only to a device that said `Ask::Searching`, which the app says
with Hello, as it says `Ask::Channel`. A search is given up with `Ask::Leave`,
as a game is left. Both at the very ends of `Ask` and `Tell`, after House
Builder's paint (`a_search_goes_over_the_wire_after_everything_an_app_from_
before_knows`): **no protocol bump**, 27 still. The server keeps who is
searching on the body (`Body::searching`), and a body searching is free to
go into no other game. **An app from before** is seated the same and moved
in with everyone else when the game is found; it is told nothing of the
search, so its black screen lifts on the town after 3 s and it cannot cancel.
**Not deployed yet**: the server on the VM seats and moves people at once,
as before.

## Piggy banks: three more asks and two more tells at the end of the bag's, and `players.banked`; the bathtub's tap (2026-11-27, late)

What it is: `docs/town.md`, at the top (the bathtub's tap, the piggy
bank). **Protocol 27 still. Deployed at 15:44:21 UTC on 2026-11-27**
(sha1 `ffadb090`, the same on the VM; the binary before it, the 13:40
one, kept as `roundtown-server.prev-2026-11-27c`), the server adding
`players.banked` to the live database as it started; uncommitted when
deployed; in APK 63.

- **`bag::Ask`** gets `Banked` (13 on the wire: tell me of piggy banks),
  `Deposit { who, id, coins }` (14) and `Withdraw { who, id, coins }`
  (15); **`bag::Tell`** gets `Banked { who, banked }` (6: the coins in each
  piggy bank on that plot, `bag::Banked`) and `Coins(i64)` (7: by how much
  your balance went up out of a piggy bank, less than none into one,
  after `Balance`). A test of the rules holds the numbers.
- **Only to a device that asked**, as what works is: a device says
  `Banked` once as it comes online, after `Workings`, and is told the coins
  in the piggy banks of each plot it is told of, and the channel is told
  whenever they change (`Workers::banks`). An app from before never asks
  and is told nothing of it.
- **Deploy the server before an app built from a tree with these asks goes
  online**, as was done here: a server from before them drops `Banked`
  unread (replicon ignores a message that will not deserialize, at debug),
  and the app, which counts it among its asks about its bag, is then one
  ahead of the server's count and takes none of its answers about the bag
  for that connection.
- **A deposit or a withdrawal is a deal**, as a purchase is: the server
  checks the piggy bank stands on a plot of the asker's channel and that
  the coins are there by its own copies, then sends the database one
  transaction (`accounts::Job::Piggy`): the owner's `players.banked` read
  `FOR UPDATE`, the piggy bank's coins changed (refused under nothing or
  past `bag::PIGGY_MOST`), the asker's coins changed with `coins - $2 >= 0`
  in the `UPDATE`, `banked` written, and a line of `coin_changes` ("put
  coins in a piggy bank", "took coins out of a piggy bank"); answered as
  `Dealt` with what is in the piggy bank after, which the server's copy
  (`Workshop`) takes. So two people at one piggy bank at once are both
  counted, and the asker's other asks about their bag wait behind it as
  behind a purchase. Without a database it is done at once. A piggy bank
  with coins in it, or a deal with it on its way, is not taken back into
  the bag (`bag::take_back`, `No::Banked`).
- **`players.banked`** (`ALTER TABLE ... ADD COLUMN IF NOT EXISTS banked
  TEXT`): the plot's piggy banks' coins, JSON, `[[id, coins], ...]`; read
  with everyone's land as the server starts, put right by what stands
  (`Banked::sane`). A column of its own, and not in `players.workings`, so
  that the binary before this one, rolled back to, leaves it be.
- **The bathtub's tap**: `Ask::Run` as the sink's, the server waiting
  `bag::runs` between runs (12 s for the sink, 20 for the tub).
- **The website's privacy policy** (`../donggeurami-town/privacy.html`) is
  changed for it, dated 28 November: what is kept in the things on a plot
  that hold things, such as a cabinet or a piggy bank, which other players
  in the town can open, put things and coins in and take them out of, and
  coins into or out of a piggy bank among the lines of the coins' history
  (what is kept in cabinets had gone out unmentioned with APK 62). Pushed
  with APK 63 (`a199170`), at Hajun's "buuild apk and push".
- **Checked.** The server's unit tests (144), among them a deposit and a
  withdrawal with a database answered and refused (a channel standing in
  for its thread). **The transaction itself on Postgres**, on scratch
  databases on the VM (SERVER.md's recipe, `empty_piggy_scratch` and
  `copy_piggy_scratch`, dropped after): the database test through
  deposits by the owner and by someone else, a withdrawal, and refusals
  (more than is in it, more than they have, a piggy bank of nobody), with
  their lines and none for a refusal; and a copy of the live database
  through starting up, which added the column and changed nothing else.
  Two copies against a server on this PC with no database
  (`docs/town.md`). **Before the deploy** nobody had been on since
  14:22:19 (`bunnihajun`). **After**: "3 accounts ... 3 bags kept", the
  column there; this PC's own account (`똥#3690`, a scratch `APPDATA` with
  copies of `device.id` and `profile.json`, the same by sha1) online
  hidden 60 s, the clock the server's within 7 ms, joined 15:49:59 and
  left 15:51:11, the journal clean.

## Protocol 27: what is said is a number; houses; pushes (2026-11-27)

- **`PROTOCOL_VERSION` 27**: `Tell::Said` carries a `chat::Said` (a line
  typed, or `chat::Quick`, which list and which of it) where it carried
  the words, and the server passes on no typed line (`chat::TYPED`);
  `Ask::Quick` says one of the speech bubble's (`docs/chat-and-text.md`).
  **APK 61 and older are told to update**: deployed at 13:40:57 UTC on
  2026-11-27 with APK 62, at Hajun's "build apk and push", a peer
  session's storage work in `shared/` and `server/` going with it
  (`docs/building.md`, APK 62).
- **Houses**: `Ask::House(house::Ask)` and `Tell::House(house::Tell)`, last
  of each; the server tells only a device that has asked
  (`house::Ask::Watch`, said on coming online). `docs/house.md`.
- **Pushes**: the server's own (`server/src/push.rs`), by the VM's curl,
  with keys of Hajun's that are not there yet; `SERVER.md`, "Pushes".
- **The website's privacy policy** (`../donggeurami-town/privacy.html`) is
  changed for all of it, dated 27 November: visits and ratings, the
  notification token, Firebase in the Android app, Apple and Google
  delivering, quick chat only. Pushed with APK 62, at Hajun's "build apk
  and push".

## What works on a plot: five more asks and three more tells at the end of the bag's (2026-11-27)

What it is: `docs/town.md`, at the top (what keeps things, the lights
switched by hand, the sink). Nothing of it needs a protocol of its own;
it went out with protocol 27, above: **deployed at 13:40:57 UTC on
2026-11-27**, the server making `players.workings` on the live database as
it started; in APK 62.

- **`bag::Ask`** gets `Workings` (8 on the wire: tell me what works),
  `Stow { who, id, slot, kind, count }` (9), `Unstow { who, id, slot }`
  (10), `Switch { who, id, on }` (11) and `Run { who, id }` (12), `who`
  being whose plot, the asker's own or anyone's in their channel;
  **`bag::Tell`** gets `Workings { who, workings }` (3: what is kept in
  each thing there and which lights are on, `bag::Workings`), `Got(Stack)`
  (4: what came into your bag, after the `Yours` that has it) and
  `Ran { who, id }` (5). A test of the rules holds the numbers. `Bag` and
  `Paints` are as they were on the wire.
- **Only to a device that asked.** A device says `Workings` once as it
  comes online, after `Watch` and `Colours` (`bag::come_and_go`), and is
  told what works on its own plot after each answer about its bag, on
  each plot it is told of, and to everyone of the channel whenever anyone
  changes it (`server/src/bag.rs`, `Workers`). An app from before never
  asks and is told nothing of it; binning a thing with something kept in
  it from such an app brings what was in it into its bag all the same
  (the server's `take_back`).
- **The server's own** (`Workshop`, by whose plot): read with everyone's
  land as it starts, and written by it for an owner who is not here, in a
  column of its own, **`players.workings`** (`ALTER TABLE ... ADD COLUMN
  IF NOT EXISTS workings TEXT`, beside `bag`): what is kept and which
  lights are on, JSON. Something put in or taken out writes the plot's
  workings and the bag of whoever did it in one transaction
  (`accounts::Job::Workings`); a light, the workings alone. Each ask is
  answered as a bag's are (`Yours`), in its turn behind a purchase at the
  database. The server checks the thing is there and of the kind, and that
  whoever asks is in the town in a channel the plot is in; not how near.
- **A sink run** is told to the channel and kept by nobody; one run is
  told once until it has filled and drained (`bag::SINK_SECS`, 12 s, by
  the server's clock).
- Checked against a server on this PC with no database (`docs/town.md`).
  The column was made first on a copy of the live database on the VM
  (with the house tables, by the session that deployed, the database's
  own tests passing there), then on the live one by the deploy. **The
  transaction that writes it with a bag has run against no Postgres in a
  test**: the first time is someone's, live. The binary before this one
  (`roundtown-server.prev-2026-11-27b`), rolled back to, would read
  `players.workings` as nothing and leave it.

## The website: a support page and a privacy policy, on GitHub Pages

2026-11-24. Hajun's: "i need a quick privacy policy and or support page
maybe i can use github pages. guide me through how to setup the page on
github, and make a simple site for it while i setitup".

- **Where**: a repository of its own, `xius-snu/donggeurami-town`, which
  Hajun made (public), in a folder beside this one,
  `Desktop\donggeurami-town`; pushed there as `d201f07`. Served, since
  he turned Pages on in its settings that day (the `main` branch, its
  root), at `https://xius-snu.github.io/donggeurami-town/`:
  `support.html`, `privacy.html`, and `support.html#delete-account`, the
  link Google Play asks for. Not this repository's `docs/`, which is this
  log.
- **What it is**: three plain pages and one stylesheet with the app's
  icon, nothing fetched from anywhere else, light or dark as the device
  is set. English only.
- **The policy is written from the code as it stood that day**: the
  tables (`accounts::SCHEMA`), only a hash of a device's secret kept
  (`server/src/login.rs`), chat kept nowhere, the journal with names and
  what happened in games, Caddy writing no requests down
  (`server/ops/Caddyfile`), fourteen nightly dumps, `INTERNET` the app's
  one permission, no advertising, analytics or purchase code anywhere in
  the tree (searched), an account deleted in the app (`/delete`), a plot
  standing in the town under its owner's name while they are away.
- **A rule from it: change `privacy.html`, and the date at its top, with
  anything the server newly keeps, writes down or hands to anyone**: a
  sign-in, anything sold for money, analytics, a report or a block.
- **Hajun's answers**: the address the pages give, and that the policy
  names him as who makes and runs the game.
- **My calls, for him to change**: "gone from the backups within 30
  days" (the dumps are fourteen nights; whether Vultr's own backups are
  on, and how long they keep, is not known here); the promises made in
  his name (a question about someone's data answered within 30 days, an
  account deleted by mail within 30 days, "We look into every report");
  what is said of children, nothing here saying who the game is for (it
  asks anyone under 14 to ask a parent first); Vultr named, and Seoul;
  where he lives not said. `MULTIPLAYER.md`'s list still wants a policy
  in Korean that names a privacy officer before a release in Korea, and
  a report and a block.
- **Checked**: drawn by Chrome with no window, 1100 wide and 390 wide,
  light and dark; and, once Pages was on, every page and file fetched
  from GitHub, each answering 200 and the four text files the bytes that
  were pushed. Not looked at on a phone.

## Still protocol 25: 48 to a channel, an order thrown as it opens, nobody's land in two

2026-11-24 (`docs/land.md`'s first entry has the rules). **`PROTOCOL_VERSION`
is 25 still**: nothing that is sent is anything else, and APK 52 plays on.

- **What changed is the server's alone, and which numbers it says.** A
  seat in `Tell::Arrive` and `Seated` was already any of the 48 plots to
  an app; it is any of them now for whoever comes, where it was one of
  the first sixteen. A `Deed`'s `Holder` was already `Minded` or
  `Nobody`; it is `Minded` of every filled plot now. A channel holds 48
  (`TOWN_SEATS`, which nothing sent is sized by: `Tell::Channel` is a
  list).
- **What APK 52 makes of it**: it is given a plot anywhere in the town and
  stands on it; it walks someone on every plot nobody has (it walks
  whatever is `Minded`), 47 with one person in the channel, under the
  owners' plain names, not "X's bot" (the name is the device's to make,
  `words.land.bot`), and visiting as often as fifteen did; what its
  residents are about is no longer what a newer app's are at the same
  moment, each device walking its own. Nothing else differs. Reasoned
  from what is sent; not run.
- **Where a channel's people sit** (`rooms::Towns::sit`): the channel they
  have a plot in already; their group's, with room; the one keeping
  their plot for them; **the one their land fills a plot of**; the
  fullest with room; a new one. And whoever sits has nothing of theirs
  left in any other channel: that channel is stirred, and told what
  stands on the plot instead.
- **A second channel** now opens only with 48 in the first, or for a
  group moved from a full one.
- **The opening's cover waits for the server's word on the town**, since
  APK 54 later that day (Hajun: "yeah hold black cover until the server
  answers"; `docs/town-hud.md`'s first entry): while the server is being
  tried for the first time or is connected (`Link::hopeful`), and no
  longer than two seconds once everything else is there. The one place
  the app waits for the network; with none it opens as it did.
- **Deployed** at 06:07:22 UTC on 2026-11-24, nobody having been
  connected since 04:23:56 (`bunnihoho`, on APK 52); the binary before it
  kept as `roundtown-server.prev-2026-11-24` (`1b7e5524`: plots in his
  order, sixteen to a channel). After: the VM's binary the one built here
  (`d6f499a8`), "2 of 3 accounts with a bag have something standing on
  their land", this PC's own account in, hidden, three times some minutes
  apart, on another plot each time with the two real accounts' land on
  other plots each time and their bots under "bunnihihi's bot" and
  "bunnihoho's bot", and out; the journal clean.

## Protocol 25: a seat of the town is a plot, and whose every plot is

2026-11-23 (`docs/land.md` has what the plots are). **`PROTOCOL_VERSION`
is 25**: APK 51 and older, and the iPhone's build, are told to update and
stay offline; APK 52 is the first that plays online.

- **Why a new number, where the last four changes had none.** A seat of
  the town meant one of sixteen, for which each device worked a plot out;
  it is the plot's own number now, 0 to 47 in Hajun's order
  (`land::HOMES`), in `Tell::Arrive` and in `Seated`. An app from before
  would stand everyone's land on another plot than the server has them
  on. Something that means something else is a new number, as the rule
  has it.
- **`Tell::Plots(Vec<land::Deed>)`**, the last of `Tell` (number 21; a
  test holds it): whose each of the 48 plots of your channel is, its
  number, the owner's id (an account's, or a made-up owner's,
  `land::PREMADE` and the plot's number), the name on its sign, the look
  of whoever walks it, and who is on it (`Holder`: here, away, minded by
  the computer, nobody). All 48 each time, about a kilobyte and a half,
  to everyone in the town of a channel that asked of its channel
  (`Ask::Channel`), with `Tell::Channel` and on the same stir: someone
  comes or goes, into a game or back, takes another name, or a plot is
  filled with something else. `Tell::Channel` is as it was, of whoever is
  in the town now, each seat a plot.
- **What stands on each plot** comes as it did for anyone's
  (`bag::Tell::Theirs`, `Painted`, by `who`), after the deeds: to whoever
  sits down, of all 47 others, land that fills a plot and the land of
  someone away in a game among them, each whether or not anything stands
  on it (a device may have been told otherwise of the same owner); and
  to everyone in the town as a plot is filled with something else.
- **`social::Outcome::Gathered`**, the last of its kind (17): you have
  been moved to your group's channel (`docs/friends.md`).
- **The server keeps everyone's land** with anything standing on it in
  memory (`rooms::Towns::lots`), read as it starts
  (`SELECT id, name, look, bag FROM players WHERE bag IS NOT NULL`) and
  kept up from the bags of whoever is here. No table changed.
- **Who is in a channel** is whoever has a plot of it: in the town, in a
  game, at home, or gone within five minutes. The line of numbers the
  server logs each minute counts them so.
- **Deployed** at 13:55:16 UTC on 2026-11-23, nobody having been
  connected since 09:29:51; the binary before it kept as
  `roundtown-server.prev-2026-11-23` (`b4f39103`: who rests, protocol
  24). Before: the database's new reading run on scratch copies on the
  VM, dropped after. After: the VM's binary the one built here
  (`1b7e5524`), "2 of 3 accounts with a bag have something standing on
  their land", this PC's own account in, hidden, on plot 1 with the two
  real accounts' land on plots 2 and 3 and made-up land on the rest, and
  out, the journal clean.

## Who sits and who lies: three more at the end

2026-11-22, late (`docs/town.md` has what sitting and lying are).
`PROTOCOL_VERSION` is 24 still, and APK 45 to 50 play on, and see
everyone on their feet.

- **`Ask::Resting`** (number 29) and **`Ask::Rest(Option<Pose>)`** (30)
  at the end of `Ask`, after `Bag`; **`Tell::Resting(Vec<Posed>)`** at
  the end of `Tell`; and the two things they carry, `Pose` (`Sit`,
  `Lounge`, `Lie`) and `Posed { who, pose }`. A test of the rules holds
  the numbers.
- **The server** (`players`): a body has its pose (`Body::pose`), set by
  `Rest` in the town alone and let go of as it changes room. A device
  that says `Resting` is told from then on (`Posing`), with the channel
  as that is told (`tell_channels`, on the same stir): everyone in it
  who rests, all of them each time, usually nobody.
- **Where someone rests is where their body is**, said by their moves as
  ever; nothing of the chair is said. Sitting down puts a body up to 3.7
  m across and a metre up in one move, inside what the server lets one
  be (`BURST`, 4 m).
- A device says `Resting` once as it comes online, and `Rest` again then
  if it is resting (`rest::say_so_on_coming_online`), a phone's
  connection going whenever its app is put away.
- **Deployed** at 13:09:04 UTC on 2026-11-22, nobody having been
  connected since 10:39; the binary before it kept as
  `roundtown-server.prev-2026-11-22d` (paint taken off, nobody resting).
  After: the VM's binary the one built here (`b4f39103`), this PC's own
  account in, hidden, and out, the journal clean. It owns no chair: who
  rests was seen told between two copies on this PC.

## Paint taken off: one more variant at the end

2026-11-22, night (`docs/bag.md`, the entry marked "night").
`PROTOCOL_VERSION` is 24 still, and APK 45 to 49 play on.

- **`bag::Ask::Unpaint { id, part }`** at the end of `bag::Ask`, after
  `Paint` (the eighth, number 7 on the wire; a test of the rules holds
  the order). The server takes that part's paint off
  (`bag::Paints::clear`), keeps the document, and tells `Painted` to the
  device and to everyone in its channel who asked for colours, as it does
  of paint; of a part that had none it says nothing.
- An app from before never says it. APK 50 against the server from
  before would have had it passed over: the server was deployed first.
- **Deployed** at 09:37:47 UTC on 2026-11-22, nobody being connected (the
  last had left at 08:03:58); the binary before it kept as
  `roundtown-server.prev-2026-11-22c`, which is the one with paint and
  without this. Checked after with this PC's own account, hidden: a lamp
  stood, painted, cleared and taken back, and its bag in the database as
  it was.

## Paint: three more variants at the end, told only to who asked

2026-11-22, evening (`docs/bag.md` has what paint is). `PROTOCOL_VERSION`
is 24 still, and APK 45 to 48 play on.

- **`bag::Ask::Colours`** and **`bag::Ask::Paint { id, part, colour }`**
  at the end of `bag::Ask`, and **`bag::Tell::Painted { who, asked,
  paints }`** at the end of `bag::Tell`. `bag::Bag` and `bag::Standing`
  are as they were on the wire: what is painted is kept beside the bag
  (`bag::Paints`) and said in a message of its own, because a field
  added to either would be read wrongly by an app from before.
- **Only to a device that asked.** A device that knows of colours says
  `Colours` once, after `Watch`, as it comes online (`server/src/bag.rs`,
  `Colourers`). It is then told `Painted` after each `Yours` (its own
  plot, with the same `asked`: it passes over one that answers fewer of
  its asks than it has sent, as it does a bag) and after each `Theirs`,
  and whenever someone in its channel paints. An app from before never
  asks and is told what it always was.
- **Kept** in `players.bag`, the bag's own document, as one more list in
  it (`Kept::paints`, read as empty where there is none): no change to
  the table. The binary before this one reads such a document and keeps
  no colours: rolled back, it would write them away.
- **Deployed** at 07:08:18 UTC on 2026-11-22, nobody being connected; the
  binary before it is `roundtown-server.prev-2026-11-22b`. This PC's own
  account connected after, and its bag was read.

## Bags: asked and told with no new protocol, and kept with the account

2026-11-22 (`docs/bag.md` has what a bag is). What goes over the wire for
it, and why `PROTOCOL_VERSION` is 24 still.

- **`Ask::Bag(bag::Ask)` and `Tell::Bag(bag::Tell)`**, one new variant at
  the END of each, as `Ask::Channel` and `Tell::Channel` were the day
  before (the entry below says why that keeps the apps out playing: a
  variant is written as its number, and a side sent one it does not know
  drops that one message). A device says `bag::Ask::Watch` as it comes
  online, and the server speaks of bags only to a device that has
  (`bag::Watchers`). A test of the rules holds both to being the last
  variant on the wire.
- **What a device asks**: `Buy(kind)`, `Sell(kind)`, `Put { id, kind, at }`
  (stand this on my plot, or move what stands under that number),
  `Take { id }`. A kind is its name (`bag::Thing::kind`), never a number
  that a thing added later could shift.
- **Every answer is the whole bag** (`bag::Tell::Yours { asked, bag }`):
  once for each thing asked, done or not, in order, with how many of the
  connection's asks have been answered by then. The device counts what it
  has sent, and passes over a bag that answers fewer (`bag::Bag::heard`):
  it has done something since, and the answer to that is coming. Standing
  and taking back are done on the device at once; a purchase or a sale
  waits for its answer.
- **What stands on a plot** goes to the channel as
  `bag::Tell::Theirs { who, stands }`, the whole plot each time, 100
  things at the most, a few kilobytes: to whoever sits down in the channel
  of everyone there with anything standing, and to everyone there of the
  newcomer's and of every change (`server/src/bag.rs`, `seat_news`;
  `Towns::take_sat` says who has just sat down). Whoever has nothing
  standing is not spoken of, and a device lets go of what it was told of
  anyone no longer in its channel.
- **Kept with the account**: `players.gems` and `players.bag`
  (`SERVER.md`, "The database"); a purchase or a sale is one transaction
  with the coins (`Bank::deal`, answered as `accounts::Dealt`), and a
  person's asks wait behind one that is at the database
  (`bag::Holds::waiting`).
- **Deployed** at 15:59 UTC on 2026-11-21 (00:59 on the 22nd here), from a
  tree not yet committed, after the new statements had been run on scratch
  databases on the VM. Before: nobody connected since 14:20 UTC; the
  database dumped (`before-bags-2026-11-22.dump`); the binary running kept
  as `roundtown-server.prev-2026-11-22` (the one of 17:15 UTC on the
  20th). After: the VM's binary the same bytes as the build here, and this
  PC's own account online on it, hidden, its bag told, a lamp stood on its
  plot and taken back, both kept in the database, the journal clean.

## A channel of the town is told who is in it, with no new protocol

Since 2026-11-21, for the signs on everyone's plots (`docs/land.md`) and the
car everyone else now sees (`docs/vehicles.md`): until then the server told
a device its own seat in the town and nobody else's, and nothing of anyone's
car.

- **What is said.** `Ask::Channel`: "tell me of my channel", sent once with
  the hello. `Ask::Drive(bool)`: into your own car, or out. `Tell::Channel`:
  everyone seated in your channel of the town, each `Seated { who, seat,
  driving }`, the whole of it each time (sixteen at the most), sent to
  every device in a channel that has asked, at the end of any tick in
  which someone sat down in it, stood up, or got into or out of their car
  (`Towns::stir`, `players::tell_channels`, in `PostUpdate`, after the
  games' own seating). On a device it is `lobby::Channel`, emptied
  offline.
- **Why `PROTOCOL_VERSION` is still 24**, and APK 43 and 44 play on. The
  three are new variants at the END of `Ask` and of `Tell`. replicon's hash
  is the names and order of the types registered, which are as they were;
  postcard writes a variant as its number, so every variant from before
  reads as it did; and a side sent a variant it does not know fails to read
  that one message and drops it (read in bevy_replicon 0.44.3's source that
  day: `client_message.rs`, "ignoring message ... from client ... that
  failed to deserialize", at debug, on the server; `server_message.rs`,
  the same as an error in the log, on a device). So a server from before
  ignores the two asks, and **the server speaks of the channel only to a
  device that asked** (`players::Watching`), so an app from before is
  never sent what it cannot read.
- **When that may be done again**: for something new that either side can
  do without, added at the end, the server saying it only to those who
  asked. Never for a field added to something already sent, nor for
  anything that now means something else: those are a new protocol
  number, as the rule has it.
- **A leap is by how fast, not only how far** (`net::leaps`; the account is
  in `docs/vehicles.md`): a body is taken to have been put somewhere,
  rather than to have gone there, when it is shown further off than 3 m
  and than the fastest the server lets a body go would have taken it
  since its last update. That bound is one number now on both sides,
  `roundtown_net::cars::MOST_SPEED` (52 m/s; the server's own until then).
- **Deployed** at 17:15 UTC on 2026-11-20 (02:15 on the 21st here), from a
  tree not yet committed, with the town's buses' new speed in `shared/`
  too. Before: nobody connected since 16:20 UTC; the binary running kept
  as `roundtown-server.prev-2026-11-21` (the one of 13:31 UTC that day).
  After: the VM's binary the same bytes as the build here, and this PC's
  own account online on it, hidden, on its plot with its sign, into its
  car and out, the journal clean, three accounts as before.
- **Checked** with two hidden copies of the desktop build against a server
  on this PC, and by the three suites (490, 252, 108). **Not checked**: an
  app from before against this server on a phone (APK 44 sends neither
  ask, and what the server does for it is what it did); two real accounts
  on the VM.

## Playing online

Since 2026-10-08 the game plays online, against a server in Seoul (a $10
Vultr VM). `MULTIPLAYER.md` is the plan and the why, `SERVER.md` how the
server is run. The rest of this file holds online too: being online changes
where things come from, not what they are.

- **The app never waits for the network.** It opens on the offline town as
  it always has; `src/net.rs` connects in the background, IPv6 first, then
  IPv4. Once the server has let you in, whoever else is in your channel of
  the town (16 to a channel) walks into it, and one of this device's AIs
  leaves for each, keeping the town at 32 bodies
  (`lobby::fill_the_town`; Hajun's choice, 2026-10-08; eight until
  2026-11-01). Each device runs its
  own AIs, so two players see them in different places. With no server to be
  had it is the offline game exactly, and `net` keeps trying, less and less
  often. Never mid-game offline: a game of House Builder started offline is
  finished offline.
- **Three crates.** The game is the root; `shared/` (`roundtown_net`) is
  everything the two sides say, registered in one order by
  `roundtown_net::protocol`; `server/` is the server, a headless Bevy app
  with replicon and renet over UDP 443. **Deploy the server with every change
  to `shared/`**: an app whose protocol differs from the server's is told "A
  new version is out" and stays offline. replicon's protocol hash is only the
  names of the types registered and their order (read in its source,
  2026-10-08), so it misses a field added to one or a field meaning
  something new: bump `PROTOCOL_VERSION` for those, or an old app connects
  and breaks. A change that leaves what is sent as it was keeps the apps
  already on phones playing online, as the prizes did.
- **Your body is yours.** It is moved here, at once, as offline; where it is
  goes to the server 15 times a second while it moves and not at all while
  it stands (`net::tell_where_i_am`). The server checks a move could have been
  made (no faster than a run, no higher than a jump) and passes it on.
  Everyone else is drawn two updates behind, smoothed between them
  (`net::smooth`). **Players walk through each other** (Hajun's choice): a
  remote body has no collider; AIs and walls still bump. Riding one of the
  town's buses, where you are goes as a place on the bus, in its own space
  (`Spot::aboard`, since `PROTOCOL_VERSION` 2), and everyone else draws you
  on the bus as they see it (below, "The town's buses").
- **One clock for the whole town** (`src/clock.rs`, since 2026-10-24,
  `PROTOCOL_VERSION` 3). Everything that goes by the clock goes by the
  town's clock: the buses round the roads, the fountain's jet and the day.
  Offline it is the device's own time of day; online it is the server's.
  Until then each device went by its own, and phones keep theirs to the
  network's only roughly: on Hajun's two phones the cars were in different
  places, and a rider, drawn on the car as each phone had it, jumped onto it
  on the other phone and back off it (Hajun: "i want the car location to be
  synced too as well as the fountain ... in a very network cost efficient
  way"). As a device comes online it asks the server the time eight times,
  0.1 s apart, and then once a minute (`net::ask_the_time`, `WhatTime`); the
  server answers at once (`server/src/clock.rs`, `TheTime`, sent
  independent of replication, which would hold it to the next tick); and
  the answer that came back quickest sets the clock, put forward by half
  the time it took (`TownClock::heard`). Between answers it counts on the
  device's steady clock (`Instant`), which nothing puts forward or back; the
  app going to the background goes back to the time of day, put out by as
  much as the server's was ahead of it, until it is heard again. That is
  one number, and 8 bytes there and 16 back an answer. The first answer
  logs how far the device's own clock was out. Checked with two
  copies on this PC and a server on it, one copy's clock put 5 s out
  (`RT_CLOCK_OFF=5`): it logged "-5.000 s on from this device's time of day,
  to within 8 ms", and both copies' town clocks were within 3.2 ms of the
  machine's, their buses within a centimetre of each other. Not yet tried on
  phones.
- **Getting in.** The device makes up a secret the first time it runs
  (`device.id`, beside `town.json`), sends it over HTTPS to the login on the
  VM (`src/login.rs`, TCP 443, the server's own certificate pinned by its
  SHA-256, `login::PINNED`: no domain), and gets a signed connect token. A new
  device is a new guest account in Postgres with a generated name ("Mochi
  482"), since 2026-11-13 a tag after it that nobody of that name has
  ("Friends, groups and messages", above), 1,000 coins, and the blue look;
  the name and the character chosen
  on signing up replace those as soon as it is let in ("The first time, you
  sign up"). **The VM's addresses and certificate are compiled into the app**
  (`net::SERVERS`, `login::PINNED`): a new VM means a new app.
- **House Builder online is the server's** (`server/src/builder.rs`): the
  queue (10 s for people, then the computer one seat at a time; Hajun's
  choice), the stages and their clock, the fee and every prize (each in a
  Postgres transaction, with its line in `coin_changes`), the stars, the
  places, and the results' 15 s, after which it sends whoever is left back
  to the town. The device follows its `Round` and `Seats`
  (`builder::follow_round`) and is moved by it. The places are not sent:
  both sides work them out from the stars with `roundtown_net::standings`,
  the lot being the game's `Round::theme`, so that the apps already out
  could keep playing online when the prizes came in. Pieces put down go to the
  server as they are (`build::report_pieces`), and everyone else's are built
  from what it says (`build::raise_shadows`, `build::Shadow`), on their plots,
  for the visits. The computer's players stand where they arrive: the server
  has no islands to walk them on. A dropped connection mid-game waits 15 s to
  come back (`builder::RECONNECT_WAIT`) before the game is given up.
- **Names over heads** (`src/tags.rs`): everyone else's online, AIs
  included, and never your own (since the evening of 2026-10-31, Hajun:
  "remove the in world player name for the player's own character"; until
  then yours was always over you, online or not: it is on its plate top
  left). Each is a line of UI text laid out once (3.6% of the short side
  of the screen; 6% for an hour, which Hajun found "too big, especially
  your own name": "reduce by more than 50%", so 2.8, then, with their own
  gone, "slightly bigger", 3.2, and on 2026-11-01 "slightly increase"
  again), and scaled down by
  how far its head is from the camera, as words standing in the world would
  be: full size 8 m off and nearer, half at 16, a tenth at 80 (Hajun,
  2026-10-31: "like a in the world text rather than a on screen text so
  further away the text look small naturally and closer look larger"; until
  then one size, 3.2%, at every distance). Read
  out to 75 m (25 until then; Hajun: "like 3x"), which is further than the
  scaling leaves one readable. **Town
  editing is off** while online (`map::hands_off_online`): nobody else would
  see it. **Your account** is under Settings (below, "Settings"), where
  Delete account is, which Apple asks for even for accounts nobody signed
  up for. Until 2026-10-31 it was a round button beside the balance, online
  only (`src/account.rs`, now `src/settings.rs`).
- **Testing on desktop.** Two copies side by side need their own `APPDATA`
  (their own `device.id`, so their own accounts) and `RT_FREE_CURSOR=1`, so
  that neither takes the mouse. `RT_SERVER=<address>[,<address>]` points a
  desktop build at another server, `RT_SERVER=off` keeps it offline, and in a
  debug build `RT_UNSECURE=1` skips the login, for a server run without
  `RT_KEY`. `RT_TIME_OF_DAY=night` (or `day`, `sunset`, `sunrise`, or
  seconds into the twenty minutes) stops the day at one time, and
  `RT_CAR_AT=<seconds>` the town's buses at one point of their loop.
  `RT_ARENA_FROM=<seconds>` begins a game of Bridge Wars' fight that far
  into its timetable (the server for its games, a desktop build for one
  played offline), and `RT_ARENA_PURSE=<count>` with that many of each
  thing in every person's purse, for trying the shops out.
  `RT_CLOCK_OFF=<seconds>` puts a copy's own clock that far out, for
  trying the town's clock out on one machine, whose clock both copies
  share. `RT_INTRO=off` leaves out the opening's cover, which otherwise
  holds every press for the first second or two of a run (above, "The app
  opens under a cover"). A
  server on this PC for two copies to meet on: `cargo build -p
  roundtown_server`, then `target/debug/roundtown-server.exe` with
  `RT_PORT=5443` and no `RT_KEY`, and the copies with
  `RT_SERVER=127.0.0.1:5443 RT_UNSECURE=1`. The VM allows
  the tap on the time that skips House Builder's waits
  (`RT_ALLOW_SKIP=1`): take that out of `/etc/roundtown/env` before real
  players come.
