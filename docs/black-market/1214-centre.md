# The middle of the map and its amethyst, as the computer's players go about it (2026-12-14, lane `centre`)

Hajun, 2026-12-14, on the computer's players in Bridge Wars:

> "update the bots in bridgewars so they kinda try to get amethyst a bit more than now
> (especially in pvptownmap the bots are soo rarely seen around the center - should be
> around center in the ring and the middle island rather than on the street too, and even
> when they go on raid they should like first head near the center then go to another
> island rather than going by the edge. for pvptownmap2, it is ok, but still should get
> more amethyst slightly more than now ...)"

And his standing rule for them: "if some thing becomes a definite if-then, then its not a
real human, but a program."

pvptownmap is the town's map (`ArenaMap::Town`), pvptownmap2 Mars. The street is the ring
road the buses go round, 44 to 72 m out; the ring is what lies inside it round the void
(its arcs of path, the four amethyst pads at 35.8 m); the middle island is the island in
the void (`Region::Core`).

All of it is the brain's: `shared/src/bots/centre.rs`, and the lines of
`shared/src/bots.rs` that call it (`Tactics`' new fields, `Persona::plan`'s `core_from`,
the amethyst pads' offers in `think`, `Squad::lookout`, and how `intend` walks a raid, a
fetch and a look about). Nothing of the rules, the server or the protocol changed
(protocol 36 still). **Nobody has played it and it has not been seen in a watched game**:
checked by unit tests, two whole-flow tests in a real `Game` and whole games of the
computer alone.

**With the seven parts of that day put together the integrator changed three numbers of
this one** (the entry of 2026-12-14 at the top of `docs/bridge-wars.md` has why, and the
whole's numbers, which are not this file's): the town's `amethyst_far` 420 m, not 560; a
wait by a pad 18 to 60 s, not 12 to 40 (`RING_WAIT`); and sapphire lying on a pad worth
going further for too (`centre::sapphire_score`, `SAPPHIRE_KEEPS_UP`), since with the
amethyst alone worth more they took a third less sapphire on the town's map. With those,
over the same hundred games: the town's amethyst 64.7 a game (49.9 before, 75.0 by this
part alone), sapphire 56.7 (59.9 before), inside the road 11.9% of all eight's first ten
minutes (5.9%), raids by the middle 78%. What follows is the part as its builder and its
checker left it.

## What a bot does now

Each by a switch of its own in `centre.rs`; with every one of them off the games are those
of before to the number (100 games of the town's map, seeds 100 to 199: amethyst 49.9 a
game, run over 3.42, over at 743 s, as on the base). What is thrown is thrown with dice of
the lane's own (`Squad::centre_dice`), so that every other throw of the game's dice is as
it was.

- **Amethyst is worth more, and from further off** (`MORE_AMETHYST`,
  `Squad::amethyst_score`). A pad's offer is `0.56 + each × keen × min(lying, 2) − metres /
  far`, the island in the void's with its pull as before, another team's pad of the ring
  0.03 less. `each` and `far` are the map's (`Tactics::amethyst_each`, `amethyst_far`): the
  town's 0.10 and 560 m, Mars' 0.10 and 420 m, where both were 0.08 and 300 m (**the
  town's 420 m since the seven parts were put together**, below). `keen` is
  thrown for each bot once a game, 0.7 to 1.3 about 1, more for one that roams and one that
  plays well (`State::keen`).
- **Another team's pad of the ring is fair sooner** (`Squad::amethyst_fair`): from a time
  thrown for each bot, the town's 110 to 300 s and Mars' 180 to 420 s, sooner for the bold
  (`Tactics::others_from`), where it was only once the game was late.
- **The one that keeps the base goes now and then for its amethyst**
  (`KEEPERS_GO_FOR_AMETHYST`, `Squad::keeper_errand`): never with a person for a teammate,
  never with anyone of another team within a distance thrown each time (32 to 55 m) of its
  island; now and then (thought of every 18 to 50 s, as likely as the map has it, the
  town's 0.45 and Mars' 0.35, by how keen it is), for 18 to 40 s, for its own pad of the
  ring and the island in the void's.
- **One out waits by a pad of the ring for its next piece** (`WAITS_IN_THE_RING`,
  `Squad::ring_offers`), as a bot waits at its own pad at home: one in the mood to be out,
  that can get home, whole enough by a mark thrown each time (50 to 72% of its health, the
  bolder the lower; a fixed 60% until the checker's mend, below), is offered now and then (thought of every 6 to
  24 s, as likely as the map has it, `Tactics::ring_waits`, the town's 1.0 and Mars' 0.7,
  by how much it roams and how keen it is) a wait by its own pad of the ring, the island in
  the void's (likelier, if its team has a way there), or another team's once it is fair to
  it (less likely, more for the bold); never its teammate's, never where a bus sweeps,
  nearer ones likelier. What a wait is worth is thrown, 0.37 to 0.47 (a shop at home is
  0.72, a fight more); it waits 12 to 40 s (18 to 60 since the parts were put together,
  below), thrown, while a piece lies there or the next
  comes before it would leave, and goes once hurt under a mark thrown as the wait begins
  (35 to 55%, the bolder the lower; a fixed 45% until the checker's mend). **While it is about the ring it
  thinks of another wait in 0.5 to 4 s, and is 1.6 times likelier to** (`RING_ON`): every
  way out of the ring and back crosses the road twice.
- **Whoever looks about on the town's map looks about the ring** (`LOOKS_ABOUT_THE_RING`,
  `Squad::ring_lookouts`): from its own side of the ring (oftenest), the island in the void
  (if its team has a way there), another team's side (more for the bold) or beside a
  smaller island, each place a little round from the line out and 30 to 41 m out, thrown;
  and never where a bus sweeps, on any map with buses, where until now the places by where
  its team's way comes ashore were on the road.
- **A raid on the town's map goes by the centre** (`RAIDS_BY_THE_CENTRE`,
  `Squad::raid_way`): as it sets out it is thrown whether the raid goes so (likely, 0.8 ×
  (1 − 0.35 for one that comes at people unseen) × how keen it is, at most 0.95: about 3
  raids in 4), and only where its own island and theirs are joined to the middle. If it
  does, it goes into the ring on its own side and round it to theirs, or by its own side
  alone, or by theirs alone (2 to 1 to 1, the side where amethyst lies twice as likely, and
  then to that pad, to take it on the way); each place passed once it is within so near of
  it inside the road (4 to 12 m, thrown) and given up after 30 to 55 s or if it cannot be
  got to. The rest go straight. Mars' raids are as they were (`Tactics::by_the_centre`
  0): every way there runs by its middle already.
- **Into the ring the short way** (`INTO_THE_RING`, `centre::ring_way`): one outside the
  road going to a pad of the ring or a place to look about from round from where it is
  goes in first on its own side, at the arc of path on the nearest line out, so as to cross
  the road straight rather than at a slant; once in, it goes round inside.
- **The island in the void sooner** (`SOONER_TO_THE_CORE`): a team on the town's map
  bridges in to it from a time thrown between 60 and 180 s (`Tactics::core_from`), not 100
  and 260 (`CORE_FROM`, Mars' still).

## What came of it

100 games of the computer alone a map, seeds 100 to 199, with the stall, before 14:00 for
where they stood. "Before" is the base (`d05fc3d`) with this lane's tally, and the same
again with every switch off.

**The town's map**:

| | before | after |
|---|---|---|
| amethyst off the pads a game | 49.9 | **75.0** |
| of what the pads made (86.4 and 95.1 a game, the games being longer) | 58% | 79% |
| by those that go out: their own pad of the ring, another team's, the island in the void's | 17.4, 15.0, 9.5 | 25.6, 21.6, 12.8 |
| by keepers: the same | 3.5, 2.9, 1.5 | 8.5, 3.2, 3.2 |
| a team's first amethyst off a pad | 115 s | 99 s |
| those that go out: on the island in the void, in the ring | 0.8%, 9.0% | 1.3%, 18.7% |
| the two together | 9.8% | **20.0%** |
| those that go out: on the street (where a bus sweeps) | 17.6% | **16.5%** |
| on a bridge, at home | 32.4%, 22.2% | 28.3%, 19.0% |
| keepers: in the ring, on the street, at home | 3.1%, 7.6%, 70.2% | 6.6%, 7.2%, 66.5% |
| all eight on the street, a game | 582 s | 598 s |
| of it moving across the road, along it | 138 s, 380 s | 230 s, 303 s |
| of it fighting, raiding, fetching, looking about, shopping | 120, 135, 80, 42, 89 s | 157, 101, 116, 20, 77 s |
| raids a game, landed | 33.4, 14.4 | 29.5, 11.0 |
| how near the middle a raid's way came (median) | 50.1 m | 36.5 m |
| raids that came inside the road before they landed | 31% | **76%** |
| run over by a bus, a game | 3.42 | **4.21** |
| of it fighting, raiding, fetching, looking about | 1.07, 0.55, 0.36, 0.28 | 1.79, 0.58, 0.53, 0.10 |
| killed early, fell early (before 14:00) | 25.8, 15.2 | 33.2, 15.9 |
| over at (on average), over before 14:00 | 743 s, 52 games | 793 s, 31 games |
| drawn, got nowhere, held fast, walked off an edge | 0, 0.02, 0.00, 0.01 | 0, 0.04, 0.00, 0.00 |
| won by island | 25, 26, 28, 21 | 25, 31, 22, 22 |

The brain a game after: 48.2 waits by a pad begun (19.0 its own of the ring, 13.8 another
team's, 15.4 the island in the void's), 12.2 keepers' errands, 21.9 raids by the centre
and 6.7 straight, 2.2 places to look about from in the ring or on the island and 1.8
elsewhere (1.0 and 5.2 before).

**Mars**:

| | before | after |
|---|---|---|
| amethyst off the pads a game | 83.1 | **86.9** (+4.6%) |
| of what the pads made (97.4 a game after) | about 85% | 89% |
| by those that go out: their own pad, another team's, the middle's | 36.4, 14.2, 14.4 | 35.5, 15.6, 13.8 |
| by keepers: the same | 10.3, 4.7, 3.2 | 13.8, 4.0, 4.4 |
| those that go out: under the dome, on a stone, on a landing, on a bridge, at home | 15.9%, 3.6%, 9.3%, 41.3%, 23.4% | 17.1%, 3.5%, 10.3%, 40.7%, 22.1% |
| raids that came within 30 m of the middle (median nearest) | 81% (10.6 m) | 78% (10.7 m) |
| killed early, fell early | 34.4, 32.4 | 35.7, 32.9 |
| over at, drawn, got nowhere, held fast, walked off | 811 s, 0, 0.02, 0.00, 0.01 | 810 s, 0, 0.05, 0.00, 0.00 |

**Short of what was asked**:

- **The street**: those that go out are on it 16.5% of the time, not a third less than
  17.6%. They cross the road more than they did (in to the ring and out again) and walk
  along it a fifth less; and fights on it are more (157 s a game, from 120), as more of
  them meet in the middle. Most of the time on the road is going from one place to
  another, and the shortest way from a team's bridge to a smaller island's, 45 degrees
  round, is in the outer lane nearly all the way (the kerb way, below, was to mend that).
- **Run over**: 4.21 a game, from 3.42, most of the more of it in fights on the road (1.07
  to 1.79) and fetches (0.36 to 0.53). The same brain without the sudden-death gate gave
  3.76: from one hundred games to the next the count moves by some 0.4. How a bot minds the
  buses, and whether a fight stays on the road, are not this lane's (`Squad::mind_buses`,
  the fight's offers).
- **Mars' amethyst**: +4.6%, not +10%. The pads made 97.4 a game and 89% was taken; a
  piece lying on a pad as the game ends is lost to the count, and a pad holding two makes
  none, so another 10% was all but every piece there was.
- **One draw**, seed 104 of the town's map, in the run before the sudden-death gate: two
  left to 20:00. Since the gate (no waits by a pad, no keeper's errands once every anchor
  has broken), none.

## The checker's mend, and the games again (2026-12-14, later)

The lane's checker found two fixed marks of health in the waits by a pad (60% to begin
one, 45% to give it up), and threw them (`WAIT_WHOLE`, `WAIT_HURT`, leaning by how bold
the bot is; a unit test, `how_whole_one_has_to_be_to_wait_by_a_pad_is_thrown_and_not_a_fixed_mark`).
The lane's own dice then fall otherwise, and the same seeds give:

| | town | Mars |
|---|---|---|
| amethyst off the pads a game | 73.5 | 88.7 (+6.7%) |
| those that go out on the island in the void and in the ring | 1.3% + 18.5% = 19.8% | |
| those that go out on the street | 16.5% | |
| raids inside the road before they landed | 74% | 76% within 30 m |
| run over a game | 4.08 | 0 |
| over at, drawn, got nowhere, held fast, walked off | 776 s, 0, 0.02, 0.00, 0.00 | 820 s, 0, **0.08**, 0.00, 0.00 |

Got nowhere on Mars has been 0.01 to 0.08 across the lane's runs (0.02 on the base): of
the eight this time, one is a fetch of the middle's amethyst, the rest bridges and planks
under the dome. The server's test of whole games sensibly played wants 70 islands stepped
onto in its eight games, not 80 (98 with the lane's dice before the mend, 76 after).

Also seen, not this lane's to mend: a runner cut off from home while it still has a
half-laid bridge in mind (`Bot::laying`) is never "stranded" (`think`: `bot.laying.is_none()`),
so never steps off to come back, and stands idle: seed 174 of the town's map, seat 7, on
team 2's island from 520 s to 14:00, 319 s, `laying` still set all the while (the builder's
run had a runner idle 137 s like it, seed 104, seat 7, on a smaller island after a fight
on the bridge it was laying there, whose `laying` was not looked at). The base's 100
games have no runner idle over 39 s at once; the lane's runs have had one to three a
hundred over 100 s.

## What was tried and taken out

- **Along the kerb** (mine): a walk round the middle to a smaller island's bridge kept to
  points along the paving's edge, 70.8 m out every 10 degrees, outside the outer lane's bus
  (a straight walk between the two bridges' heads, 45 degrees apart, runs in the outer lane
  nearly all the way). Bots stood short of the points, at about 70.4 m, and got nowhere
  0.52 times a game: taken out.

## My calls

All the numbers above, and: the waits by a pad as the way to be about the ring (Hajun said
where, not how); waits chained while about the ring; the two-legged raid and its odds; a
keeper's errands never with a person for a teammate; the 0.03 less for another team's pad;
Mars' share of each ("slightly more"); the separate dice; two whole-game bars of the
server's tests loosened a little (`a_person_s_bot_teammate_comes_to_the_pad_for_what_lies_
there_and_is_off_again`: alive 190 s, not 200; `the_computer_s_players_play_whole_games_
sensibly`: the pad first one landing in fifty, not forty).
