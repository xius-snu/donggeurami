# Knock Off

> The full account of Knock Off: what was built, why, in whose words, what
> was tried, and what was and was not checked. `CLAUDE.md` has the rules
> and how things stand now. Dated entries are newest first.

## Contents

000000000000. The night of 2026-12-16: the computer's players go out near the edge before the game and keep apart, as people do
00000000000. 2026-12-12: every break takes at least a fifth of the ice, whatever its shape; the computer's players judge a move as they mean it too
0000000000. Later on 2026-12-10, the evening: the computer's players as bold as before again, the rest of the night's kept
000000000. 2026-12-10: the computer's players hop only before the game, are a little calmer, throw a full charge ahead of whoever is not right by them, and look for a good spot before the game rather than follow a person about
00000000. 2026-12-08: first 400, second 200, third 100 and last nothing (`docs/minigames.md`)
0000000. Later on 2026-12-06, the evening: the jump, the check and the two arrows a little bigger again
000000. The fix pass of 2026-12-06: the aim waits for the computer's thinking, knock offs go to whoever went into them, and who knocked whom onto breaking ice is said
00000. Later still on 2026-12-06: the computer's players see the turn, take what is there, and each plays as its kind, by chance; they walk to their places before the game
0000. Later on 2026-12-06: knock offs in the results where the turns survived were, and a few SR for them (`docs/ranks.md`)
000. 2026-12-06: the ice breaks differently every game and every turn, how much and where thrown
000. 2026-12-06: the buttons: the check where the jump button was, the jump button to its left and the chat's over that, the three round buttons one size, the meter a fifth bigger
00. 2026-12-03: everyone at the table is called by their rank (`docs/ranks.md`)
0. 2026-11-30: the ice breaks most at first and less and less after, and the computer's players are bolder; games over a turn shorter
1. Later on 2026-11-27: a jump button, and the power column and Ready over it; everyone hops, the computer's players now and then; APK 62, deployed, never seen running
2. 2026-11-27: every table its own island, thrown as blobmaker.app throws its blobs, and everyone begins where they stood; protocol 26, the server deployed, APK 61
3. Later on the evening of 2026-11-18: the stick is taken anywhere on the screen but round the buttons
4. The evening of 2026-11-18: every turn begins at power 1
5. At the merge, 2026-11-18: the far player clear of the table's board, the game's name said low, the out panel clear of the chat's button
6. Later still on 2026-11-18, after a play-test: the camera comes in as the ice breaks, a hit is felt, nothing stands over the play, the ice breaks into pieces, and whoever wins has a moment
7. Later on 2026-11-18, after a check of it: the last person to leave is paid for their place online too, where you came is the game's own word for it, a device that comes back is held ready if it was, and every slide begins on every device the moment it begins
8. Since 2026-11-18 Knock Off is a game people play, online and offline: four on a disc of ice in the sea, everyone aiming at once in secret and sliding at once, the ice breaking a metre a turn

## The night of 2026-12-16: the computer's players go out near the edge before the game and keep apart, as people do

Hajun: "i noticed that in knock off, the ai's tend to choose the starting
position near the center, usually all clumped up together. but humans
would try to maybe position themself near the edges, away from each other
a bit more. make it more humanlike."

**What he saw.** Everyone comes onto the ice on their own diagonal, seven
twelfths of the way out from its middle (`waiting_spot`), well apart: it
was the computer's walk through the countdown (`Loiter`) that brought its
three in together. Every place a kind could mean to stand lay inward: the
middle; the best spot to its taste, weighed for being deep in the ice and
deeper than whoever is near; as far from everyone as there is, each metre
deeper counting as much as one further off; the side the first break
leaves be, or the middle when no side goes much more than the rest; and
in from a person, toward the middle. And each chose clear only of where
the others stood as it chose, by a body and a bit (1.5 m), not of where
they were going: two that set off for the middle, or for one deep spot,
stood there side by side. With a person standing where they came on, as
the game began the three stood 4.05 m deep in the ice the first break
leaves, 0.69 of the deepest there is, 53% of them within 3 m of its
middle, 3.20 m from whoever was nearest, and at 37% of tables all three
within 6 m of one another.

**Now** (`loiter::SPREADS`, on; `Spot::Own`, `computer::Patch`):

- **Most go to a patch of their own near the edge**, 67% of the hunter's
  choices to 83% of the dodger's (`Persona::stands`): of 48 spots thrown
  over the ice the first break leaves, and where it stands, one of the
  best to its kind's liking, by chance, the better likelier. About as far
  in from that ice's edge as its kind likes, thrown each time between, by
  kind, 0.9 to 1.8 m and 2.6 to 3.6 m, never nearer it than 0.9 m (on
  small ice half its depth) nor further in than 0.45 of the deepest, and
  so never on the ice that goes; the nearest of everyone else as far off
  as is enough (6.5 to 9 m, thrown), and nobody else within 6 m either;
  not far to walk, so that each keeps to its own side of the island; and a
  little more on the side the first break leaves be.
- **The rest, by chance**: the middle (2 to 7%), in from a person, a
  charge away (the hunter 18%, the feinter 12%, the others less, the
  dodger never), the side the first break leaves be (5 to 12%: a patch of
  its own on that side now), the best spot to its taste (3 to 6%), and as
  far from everyone as there is (the wildcard alone, 3%).
- **Clear of where the others are going**: wherever it chooses, it
  chooses clear of where the others of the computer's are walking to as
  well as of where everyone stands (`Loiter::claimed`), and by 2.6 to 3.8
  m, thrown, where it was 1.5.
- **Someone come up close**: standing, when anyone, a person or another
  of them, comes within that 2.6 to 3.8 m, 0.35 to 0.9 s later it moves
  off to another patch, or holds its ground and turns to face them, as
  its kind is (`Patch::gives_way`: the dodger 85% of the time, the sniper
  60, the feinter 55, the counter and the wildcard 50, the hunter 25);
  twice before a game at the most, and not again for 1.2 to 2.5 s. Never
  one that means to stand by that person.
- In the last seconds a person come near sends the kinds that seldom go
  after people to a patch of their own, where it sent them as far from
  everyone as there is.

Off, every kind chooses as from 2026-12-10 until now, and the
stand-ins' games come out as the program deployed plays them, to the
last move (`RT_KO_SPREAD=0` in a test run's environment: all five at all
four levels, checked).

**Measured where they stand as the game begins**, the same 300 tables as
from 2026-12-10 and now
(`they_spread_out_near_the_edges_and_apart_as_people_do`):

| the person | deep in what the first break leaves | of the deepest | within 3 m of its middle | to whoever is nearest | tables with all three within 6 m | walked |
|---|---|---|---|---|---|---|
| stays where they came on | 4.05 → 2.48 m | 0.69 → 0.43 | 53 → 15% | 3.20 → 5.87 m | 37 → 3% | 6.07 → 6.17 m |
| goes out near the edge | 3.99 → 2.43 m | 0.68 → 0.42 | 49 → 13% | 3.32 → 6.01 m | 40 → 4% | 6.14 → 6.11 m |
| goes to the middle | 3.77 → 2.28 m | 0.64 → 0.39 | 41 → 6% | 2.97 → 5.46 m | 33 → 3% | 6.19 → 6.81 m |

None on the ice that goes, then or now. With a person standing where
they came on, within a charge of them (4.5 m) as the game begins: the
hunter 34% of the time where it was 74%, the sniper 16% (65%), the
dodger 3% (34%), the counter 16% (66%), the feinter 30% (59%), the
wildcard 22% (56%) (`where_they_stand_differs_game_to_game_and_by_kind`,
the program deployed for then). A person walking up to 2 m from the
nearest of them two seconds into the countdown sends it off at 61% of
227 tables (`someone_walking_up_close_sends_most_of_them_off_and_some_hold_their_ground`):
the dodger 20 of 20, the feinter 29 of 35, the sniper 26 of 42, the
counter 26 of 44, the wildcard 19 of 30, the hunter 18 of 56. With a
person walking round the middle all through the countdown, each walks
after them 0.11 s of the five (0.19 from 2026-12-10, 0.53 before), and
stands 2.41 m deep (4.16, 3.86) and within 4.5 m of them as the game
begins at 24% (60%, 62%).

**Whole games**, the stand-ins (all five, 200 games a level each: 1,000
games a level), the program deployed and now:

| | Bronze | Gold | Diamond | Grandmaster |
|---|---|---|---|---|
| the stand-ins' wins | 20.8 → 18.8% | 15.9 → 13.4% | 14.3 → 9.2% | 12.5 → 8.7% |
| the one that plays as Hajun describes | 21.9 → 18.8% | 14.0 → 18.8% | 13.5 → 6.2% | 10.0 → 9.8% |
| the one that charges the nearest at full power, every turn | 15.2 → 8.8% | 9.2 → 2.8% | 8.8 → 1.5% | 9.0 → 0.5% |
| the stand-ins out by sliding off alone | 13.6 → 20.8% | 17.8 → 26.4% | 17.0 → 31.6% | 19.4 → 31.4% |
| turns a game | 3.34 → 3.76 | 3.60 → 4.24 | 3.74 → 4.54 | 3.76 → 4.46 |
| the computer's moves that left it in the sea or on ice that went | 32.8 → 27.9% | 29.5 → 23.6% | 27.5 → 21.4% | 27.0 → 21.1% |

So **the game is harder for whoever goes at them as the stand-ins do**:
out near the edge and apart, one of them steps aside of a charge that
would have met someone in the crowd in the middle, and whoever charged
goes on into the sea, as against people who stand so; and they knock
each other in less, so games are longer. The one that plays as Hajun
describes wins about as often as before at Bronze, Gold and Grandmaster,
and less at Diamond.

Mine: all but what he asked. Reading "near the edges" as a metre to three
and a half or so in from the edge of the ice the first break leaves (not
on the cracked ice, which goes, nor on the brink, where any knock puts
them in), and "away from each other" as from everyone, people too; every
number (48 spots, 0.35 to 0.98 of the way out, 0.9 m, 0.45 of the
deepest, each kind's range in from the edge and how much it makes of
room, depth, the walk and the kept side, 6.5 to 9 m, 6 m, 2.6 to 3.8 m,
0.35 to 0.9 s, twice, 1.2 to 2.5 s, each kind's chances and how often it
gives way); a few of every kind still going to the middle, deep in or by
a person, by chance (his rule: nothing a definite if-then); some holding
their ground when walked up to, as people do; leaving the game harder for
a charger, as above, being what standing so does; and the careful
stand-in's test played over 120 games where it was 60: its bar, one
knock off by its own move in twenty games, kept, its own moves putting
one off a little more often with the computer's players out near the
edge (26 games in 1,500 at Gold, 17 before), and its first 60 holding 4.

Checked: the shared crate's tests, 665 (`cargo test -p roundtown_net`;
new, the two above, and
`they_chase_a_person_walking_about_far_less_than_they_did_and_stand_deeper`
over the three ways); the stand-ins and the walks above, and pictures of
twelve tables drawn from the walks then and now (not kept); in the
deploy's copy the shared crate's again and the server's, 353; the game
built with these files (the look below), its own tests not run, none of
its Knock Off ones walking a countdown. **Deployed** at 15:34:23 UTC on
2026-12-16, 00:34 on the 17th here (`docs/online.md`, at its top), with
nobody connected: online every table has them. A table there after, as
this PC's own account, standing where it came on, logged every quarter
second and drawn over its ice: the dodger and the wildcard walked out
east near the edge, 10.2 and 8.4 m from the person and 5.5 m apart, and
the counter stood a metre from the middle, 3.2 m in from the person (6
and 8% of its choices). **Committed and pushed** on 2026-12-17 with
2026-12-10's, which this is built on (Hajun: "just make it so that the
other claude session will build it with this change", the session
building APK 104), the game's 832 tests passing first in the tree, and
its check for the iPhone; until the next APK a table played offline
walks as APK 103 does (as before 2026-12-10). Nobody has played against
them yet. **In APK 104** (built at 01:50 on 2026-12-17 here, from
`cb79dc6`, on `a31c267`, this work's commit; `docs/building.md`):
offline as online since then.

## 2026-12-12: every break takes at least a fifth of the ice, whatever its shape; the computer's players judge a move as they mean it too

Hajun: "in knock off, when the island shrinks, sometime the total shrink
amount after a round is soo little. i think even tho its random like which
side or shape it shrinks from like it is now, it should still be above a
minimum total threshold for the amount of shrink, so that it doesnt do a
small total amount shrink, so it will always shrink above a minimum amount
totally."

- **Every break takes a fifth of the ice or more** (`floe::LEAST_TAKEN`,
  0.2, mine), the first too, whatever its shape (all round, a bite, two, a
  straight cut, some of each) and whichever side it takes: no break keeps
  more than 0.894 of the ice's size (`floe::gentlest`, the root of four
  fifths). Until now two breaks in five took less than a fifth, one in nine
  less than a tenth, and the gentlest 6%: the throws began at 0.95 of the
  size (`GENTLEST`), and after harsh breaks the pull back toward the old
  sizes made a break gentler still, up to 0.97 (`MOST_KEPT`). That is what
  he saw.
- **How much more than that is still thrown**, between the least and 0.55
  of the size (`HARSHEST`, 70% of the ice, as it was), the gentler more
  often (two throws multiplied, as before). Over 2,000 islands
  (`how_the_ice_breaks`, before and after): a break takes 20 to 70% of the
  ice (5.9 to 72.7% before), 26% the middling break (24%), 20.6% or less
  one break in ten (9.6%), and over 44%, "a bunch", one in eleven (one in
  seven: 8.9% of the breaks, 13.8% before). One break with another the ice
  keeps 0.837 of its size (0.848 before, the old even break 0.85,
  `KEEPS`), so in the middle of a game there is a little less of it: the
  middling island's ice is 0.99, 0.93, 0.88 and 0.86 of the old even sizes
  in turns 3 to 6, where it was 1.03, 1.02, 1.01 and 0.99.
- **The first break** is thrown between the least and 0.8 of the size
  (`FIRST_KEEPS`, 36% of the ice), the gentler more often, as every other
  is between the least and the harshest (mine): it takes 20 to 36% of the
  ice, 23% the middling first break (9.8 to 36% and 24% before, a quarter
  of all first breaks held at 36%). Its bite and its cut go no deeper than
  they did, and the deepest spot left is 0.88 of as deep as the whole
  island's for the middling island (0.87 before), 0.65 at the least
  (0.62).
- **Drawn back toward the old sizes, never past the least** (`PULL`,
  mine): how much a break takes beyond the least is made more by three
  times how much bigger the ice is than the old even size, and less by
  three times how much smaller, no less than nothing and no more than the
  harshest takes. Until now a quarter of how much bigger came off what a
  break kept, which could take a break past the most it might keep; with
  that and the least, a quarter of all breaks would have been held at the
  least, every one alike.
- **Where and in what shape: as before, to the dice.** How much a break
  takes is thrown by the same two throws as before, and where and in what
  shape after them by the same ones in the same order: an island breaks
  on the same sides and in the same shapes as it did, by other amounts
  (seed 23's fourth and fifth breaks took 7 and 13% of the ice, and take
  21 and 22%; four islands' first five breaks drawn before and after).
- **The computer's players no longer trust a heavy hand to carry them off
  going ice** (mine; `computer::Alone::Heavy`), found by
  `nobody_slides_off_for_nothing`, whose islands' ice is new. Each judges
  a move alone, everyone else standing, with its hand as heavy as it is
  apt to be, so that a shaky hand keeps a step of power in hand by the
  edge; standing on going ice, that made a step inward too short to get
  off it (power 1) look as though it did, as power 2 does, and four kinds
  at Bronze meant it, 4 of the 756 moves the test weighs (none on the old
  ice). A move is now played out as it is meant too, where the heavy hand
  makes it another power, and is never made for nothing if either leaves
  it in the sea or on going ice: 0 of 756 on the ice of both. Where the
  hand is steady (Diamond and up, mostly) nothing changes; the game's own
  numbers hardly move (below), its hand shaking as it did.
- **The same on every machine, and a new protocol**: the ice of every turn
  after the first is new on every island (the breaks' goldens pinned
  again, `GOLDEN_BREAKS`; the islands themselves and a round island's
  breaks are as they were, their goldens untouched), so an app from before
  would play every slide after the first break on other ice than the
  server's. Still `+ - * /`, the square root and `min` and `max` alone.
  `PROTOCOL_VERSION` 35, for APK 90 and the server deployed with it
  (Hajun, asked that evening whether it should go in with the shadows of
  `docs/town-hud.md`: "ye include it"): an app of 34 or before is told to
  update.
- **Whose players**: an app's offline are those of before 2026-12-10 with
  the fix, as APK 89's were those of before (the work of 2026-12-10 is in
  the tree, uncommitted, in no APK); the server's, online, are 2026-12-10's
  with it, as the VM has had them since. The games and the stand-ins
  measured below were played by 2026-12-10's, the tree's.
- **To measure by**: a test run with `RT_KO_BREAKS=before` throws how much
  each break takes as it was thrown until now, to the bit (the old goldens
  come out with it), so that one test program says both
  (`floe::as_before`; never outside a test).

**Measured**: 1,000 games of the computer alone at its level offline
(`many_games_of_the_computer`, `RT_GAMES=1000`), and the stand-in who plays
as Hajun describes against three of the computer's, 200 games a level
(`stand_ins_against_the_computer`, `RT_WHO=hajun`), before and now, each
pair out of one test program (`RT_KO_BREAKS=before`):

| | before | now |
|---|---|---|
| the computer alone: turns a game, on average, and the middling game's | 4.6, the 5th | 4.4, the 4th |
| over by the 4th turn, and in the 7th or later, of 1,000 | 496, 147 | 536, 94 |
| in the sea by the ice breaking, and by a slide | 588, 2,676 | 653, 2,621 |
| the stand-in's wins, Bronze, Gold, Diamond, Grandmaster | 24.5, 17.5, 13.8, 12.8% | 21.9, 14.0, 13.5, 10.0% |
| the stand-in's games, turns | 3.5, 3.8, 3.9, 3.9 | 3.3, 3.5, 3.8, 4.1 |
| the computer's moves thrown away there, as its hand threw them | 1.09, 0.98, 0.79, 0.44% | 2.08, 1.16, 0.68, 0.21% |

The ice alone (the computer as it was) comes to the same game lengths
and 22.9, 14.0, 13.5 and 10.0% for the stand-in, 2.14, 1.22, 0.68 and
0.21% thrown away; the computer's fix alone (the ice as it was) to 4.6
turns and 1.03, 0.98, 0.79 and 0.44%. So: games a fifth of a turn
shorter, by the ice; a person, as the stand-in plays, winning a little
less often (200 games a level, each by itself within chance, the four
going the same way); and at Bronze the computer throwing a move away
twice as often as it did, two in a hundred, as shaky a hand on less
room, which the fix hardly touches, the shake being in the throw, not in
what it means.

Mine: a fifth; the first break thrown between the least and its most
rather than held at its most; the pull's new form and its 3; the harshest
kept where it was, the bunches the fewer for it (as many as before would
have made games shorter still); the tests' bars; the computer's players
judging a move as meant as well as heavy, and leaving their hands as
shaky as they were.

Checked: the shared crate's tests in the tree, 409 (`cargo test -p
roundtown_net`; with the new ice and before the computer's fix 408,
`nobody_slides_off_for_nothing` failing); the server's, 206, and the
game's, 781, in the tree with the new ice and the fix, run by another
session that evening, and the game's again, 782, with the shadows' change
in it; in a clean copy of 63b664d and this change's three files alone, the
computer's players of before 2026-12-10 with the fix, as APK 90 has them,
and protocol 35, the shared crate's, 406 (63b664d's 405 and this
change's own); `how_the_ice_breaks`
over 2,000 islands both ways; the old goldens out of
`RT_KO_BREAKS=before`; four islands' first five breaks drawn before and
after and looked at; the games and the stand-ins above. Committed for APK
90 and its deploy (`docs/building.md`, `docs/online.md`). Seen on no
phone, and nobody has played on it.

## Later on 2026-12-10, the evening: the computer's players as bold as before again, the rest of the night's kept

Hajun, having played the night's players (16 games at Grandmaster tables
that day, by the server's log): "actually, now, i feel i dont like the
bots because they play so safe so now i need to play safe too. i like it
better when they more aggresive like before. update it kinda back to what
it was before." And as I set about putting the night's changes back: "the
bot less chasing change at the start that you chagned is ok, and the no
jumping thing is fine", and "just change it so its a bit more aggressive
like before".

So the night's calming alone is off (`computer::A_LITTLE_CALMER`, off;
`CALMER` and `CALM` kept behind it): how bold each is, thrown every turn,
is what it was before the night, and nothing leans it away from power 9
and 10. The rest of the night's stays: a full charge at anyone not close
mostly thrown ahead of them (`THROWN_AHEAD`, a switch now, on), the walk
before the game, and the hops only before it. `RT_KO_CALMER` and
`RT_KO_AHEAD` (1 or 0) in a test run's environment turn either on or off
for the stand-ins to measure by: with `RT_KO_CALMER=1` the stand-ins'
games come out as the night's did, to the last move.

**Measured**, the stand-ins (all five, 200 games a level each: 1,000 games
a level), before the night, the night's, and now:

| | Bronze | Gold | Diamond | Grandmaster |
|---|---|---|---|---|
| full charges (power 9 or 10), of all its moves | 9.0, 9.3, 12.6% | 9.4, 8.9, 11.9% | 9.9, 9.1, 11.9% | 9.2, 8.7, 13.8% |
| of those at someone, head on | 65, 53, 50% | 93, 57, 56% | 99, 60, 59% | 99, 55, 57% |
| at someone, of all its moves | 55.9, 56.8, 58.3% | 50.2, 48.3, 50.8% | 44.3, 44.1, 44.7% | 42.2, 41.9, 45.1% |
| its moves that left it in | 31.4, 30.7, 32.8% | 27.1, 26.8, 28.4% | 25.8, 24.2, 26.0% | 23.6, 23.6, 26.1% |
| the stand-ins' wins | 21.2, 21.7, 23.2% | 14.7, 16.2, 17.7% | 12.9, 13.4, 12.5% | 11.0, 11.9, 11.2% |

Within 4 m of the stand-in that plays as Hajun describes, a full charge
at it was 11, 13, 15 and 17% of what they did there by level before the
night, 12, 13, 14 and 13% in the night's, and is 14, 15, 16 and 19%; of
their moves aimed at it there, power 8 to 10 were 36, 40, 51 and 54%,
then 34, 38, 42 and 42%, and are 45, 50, 47 and 55%. At Grandmaster it
went out knocked in 62% of the time, then 56%, and now 64%, and its games
are 3.9 turns where they were 4.3. So near a person, at his level, they go
about as hard as before the night, or a little harder; and more full
charges in all than before, the charges thrown ahead coming beside the
straight ones, between the computer's own players too, which the calming
had held to before's number. With the old brain and the new walk
(`RT_KO_AHEAD=0`) the full charges are 8.5, 8.8, 9.0 and 8.2%: the walk
alone takes a little off.

His games, by the server's log (his account `bunnihihi`'s): 16 against
the night's players, all at Grandmaster tables (03:42 to 13:00 UTC), and
123 at Grandmaster tables against those before (his and others'). The computer's players knocked people in 0.22 times
a person a turn where those before did 0.17, the first knock off came in a
game's first turn in 56% where 59%, and games went 4.25 turns where 3.99:
too few to tell the two apart by what came of them. The stand-ins say
what changed: the night's went at a person beside them less hard, and the
one who charges and the one who sits still both did better against them.

Mine: reading "just change it so its a bit more aggressive like before"
as the calming off and nothing else, the charges thrown ahead kept (he had
said nothing of them since asking for them); and leaving all the full
charges where that puts them, 12 to 14% of the moves where before the
night's 9 to 10% was what he had called "full charge too much", since by
a person it is about what it was.

Checked: the shared crate's tests, 406, the boldness test's margin a
twentieth again (`cargo test -p roundtown_net`, its binary run as built);
the server's, 204; the game's Knock Off ones, 30 (`cargo test --lib
knock_off`); the stand-ins above, and with `RT_KO_CALMER=1` the night's
games again, the same to the last move. **Deployed** at 13:26:02 UTC on
2026-12-10, 22:26 here (`docs/online.md`, at its top), once a game of
Bridge Wars two people were in had closed and they had gone: online every
table has them. Not committed, and no APK: a table played offline has the
players of before the night (APK 87). Seen on no phone, and nobody has
played against them yet. (Committed on 2026-12-17, with the entry of the
night of 2026-12-16, above.)

## 2026-12-10: the computer's players hop only before the game, are a little calmer, throw a full charge ahead of whoever is not right by them, and look for a good spot before the game rather than follow a person about

Hajun: "right now in knock off, the ai tend to jump after they survive. i
think they should only be jumping around during the initial stage where
the intiial position is decided, but not jump anymore during game. also, i
think the ai's tend to generally be a bit too violent(?) and full charge
too much so tone the aggressive probability down very slightly. also, when
it does decide to be violent and full charge, they tend to full charge
toward heads on direction at the opposing player's initial spot, but i
think it should try to more do it at a angle rather than head on, as if
its like predicting a player to go a certain direction, so that it will
collide at the mutual angular distance at full charge, rather than
expecting the opposing player to also go head on at them, especially if
they are not super close to each other. also in the initial stage, i think
the ai's, too often, just chase. but make it so they not just chase but
more try to find a good position in the map too. if that makese sense."

**Hops.** They hopped after surviving because a computer player's wait
for its next hop went on counting through the aim and the slide, where it
may not hop, and the hop it had waited for came the moment the slide was
over, as the ice broke (`Hops`, since 2026-11-27). Now they hop only while
the table counts down (`knock_off::computer_may_hop`; the hops in play
kept behind `COMPUTER_HOPS_IN_PLAY`, off), on the server
(`server/src/knock_off.rs`, `step`) and offline on the device
(`src/knock_off.rs`, `hops`); the countdown's hops are as they were, and
so is people's jump.

**A little calmer.** How bold each is, thrown every turn, is 85% of what
it was (`computer::CALMER`): going in costs it more, and it wants a better
chance of a knock off before it risks going in for one. And it leans a
little away from power 9 and 10, by 0.06 to 0.11 of a knock off thrown
for each decision (`CALM`, `Temper::calm`).

**A full charge thrown ahead of whoever is not right by it.** A full
charge straight at where someone stands is weighed always when they stand
within a distance thrown for each of them between 2.4 and 3.8 m, middle
to middle (`CLOSE_ENOUGH`; bodies touch at 1.2), and further off only a
quarter of the time (`STRAIGHT_FAR`), more the likelier it reckons they
stand still by what it has seen of them this game (`Habits::odds`): a
person who never moves is still gone straight at. So too its other moves
of power 9 or 10 straight at them (the least that knocks them off if they
stand, and a step or two more). Beside those it weighs a full charge
thrown ahead of them (`computer::lead`): of the things it reckons they may
do but stand still, one is thrown by how likely it reckons each, as if it
guessed which way they will go, and the charge is aimed at where they will
be at the first moment it has slid as far as they then are, less the
reach of the two bodies, the ice slowing the two alike (one within 3
degrees of straight is the straight one again). It is weighed as every
move is, played out against its guesses at everyone, and so taken where it
pays. A test plays four out: each meets its target, and straight each
would have missed (`a_full_charge_thrown_ahead_of_someone_meets_them_as_they_go`).

**Before the game.** Until now whoever meant to stand beside a person
kept beside them at every step they took (a metre and a fifth off, and it
set off again), and half the hunters and nearly half the feinters meant
to. Now:

- Fewer of every kind mean to stand by a person (the hunter 30% of its
  choices where it was 50%, the feinter 25% where 45%), and one that does
  stands in from them, toward the middle of what the first break leaves,
  about a charge off (2.6 to 4.2 m, thrown), so that it is they who stand
  nearer the edge. And it stays: only once they have gone 2.5 to 4 m
  (thrown) from where they stood as it chose does it think again, 0.35 to
  0.9 s later, and then it goes after them as often as its kind does
  (`Persona::follows`: the hunter half the time, the counter 30%, the
  feinter and the wildcard 35%, the sniper a quarter, the dodger never),
  and otherwise goes somewhere else, not by a person.
- A spot of its own, the best to its kind's taste of 36 thrown on the ice
  the first break leaves (`STANDS_GOOD`, `computer::Taste`): deep in it,
  not crowded (anyone within 4.5 m), deeper than whoever is near it, on
  the side the first break leaves be, each weighed as its kind does (the
  hunter most for being deeper than those near it, the dodger for room),
  one of the best taken by chance; a quarter to two fifths of each kind's
  choices.
- As far from everyone as there is is no longer at the edge: further off
  than 7 m counts no more, and each metre deeper counts as much as one
  further off.

In the last seconds a person come near draws the kinds that go after
people and sends the others off as before, by how often each goes after
someone (`follows`) where it was how often it stood beside one.

Every old way is kept for the tests to measure by, and for nothing else
(`knock_off::as_before`, by `RT_KO_BEFORE=1` in a test run's environment;
`Loiter`'s own `before`).

**Measured**, the old against the new on the same seeds. The stand-ins
(`stand_ins`, all five, 200 games a level each: 1,000 games a level):

| | Bronze | Gold | Diamond | Grandmaster |
|---|---|---|---|---|
| full charges (power 9 or 10), of all its moves | 9.0 → 9.3% | 9.4 → 8.9% | 9.9 → 9.1% | 9.2 → 8.7% |
| of those at someone, head on (within 5°) | 65 → 53% | 93 → 57% | 99 → 60% | 99 → 55% |
| at someone, of all its moves | 55.9 → 56.8% | 50.2 → 48.3% | 44.3 → 44.1% | 42.2 → 41.9% |
| its moves that left it in | 31.4 → 30.7% | 27.1 → 26.8% | 25.8 → 24.2% | 23.6 → 23.6% |
| the stand-ins' wins | 21.2 → 21.7% | 14.7 → 16.2% | 12.9 → 13.4% | 11.0 → 11.9% |

At the stand-in that plays as Hajun describes, standing within 4 m of
it, a full charge was 11, 13, 15 and 17% of what it did by level, and is
12, 13, 14 and 13%. A full charge thrown ahead knocks someone off 70 to
76% of the time, one head on 66 to 72%; head on close by stays (of those
within 3 m, 47 to 65% are). The corner-sitter, who stands still, gains
most (at Diamond it wins 18% where it won 11.5%), and the charger at
Grandmaster (8% where 4%); against the sensible one and the careful one
little changed. On the way there, each full charge ahead given as an
extra move without the rest had full charges at 15 to 18% of the moves:
those weighed straight at anyone further off and the lean away from them
are what brought them back down.

Before the game (`loiter`'s tests): with a person walking round the middle
of the ice all through the countdown at 3.6 m/s, each of the computer's
three walks after them 0.19 s of the five where it walked 0.55, stands
4.18 m deep in what the first break leaves where it stood 3.87, and is
within 4.5 m of them as the game begins as often as before (61%, 62%),
but in from them; with a person standing, the hunter ends within 4.5 m of
them in 79% of games, the dodger in 38%.

Mine: every number (85%; 0.06 to 0.11; 2.4 to 3.8 m; a quarter; one
charge ahead for each person, thrown by odds; 3 degrees; 2.6 to 4.2 m; 2.5
to 4 m; 0.35 to 0.9 s; each kind's chances, `follows` and taste; 36
spots; 4.5 m; 7 m), and reading "too violent" as full charges too
often, which is what came down, with how often they go at anyone left
about as it was.

Checked: the shared crate's tests, 406 (`cargo test -p roundtown_net`;
new, `the_computer_s_players_hop_only_before_the_game`,
`a_full_charge_thrown_ahead_of_someone_meets_them_as_they_go` and
`they_chase_a_person_walking_about_far_less_than_they_did_and_stand_deeper`;
the boldness test's margin a thirtieth where it was a twentieth, the
boldest being calmer: they go in 0.19 of the time to the most careful's
0.14, where it was 0.20 to 0.13); the server's, 204, its Knock Off
table's computer players on the ice once play has begun; the game's,
777, by the other session's `cargo test --lib` of the tree at 02:02 (the
brain's last change after that in tests and the old ways alone), its
Knock Off ones run again here, offline nobody of the computer's hopping
in two minutes of aiming; the stand-ins and the walks above. **Deployed**
at 17:15:37 UTC on 2026-12-09, 02:15 here (`docs/online.md`, at its top):
online every table has them. Not committed, and no APK: APK 87, the other
session's, built from a commit of its own, has none of it, so a table
played offline has the old players until the next. Seen on no phone, and
nobody has played against them. (Committed on 2026-12-17, with the entry
of the night of 2026-12-16, above.)

## 2026-12-08: first 400, second 200, third 100 and last nothing

Hajun, with APK 85 out: "for knock off make it so its: 1st: 400 coins,
2nd: 200 coins, 3rd: 100 coins, 4th: 0 coins." `knock_off::PRIZES`; all
four out at once, 175 each; `knockoffgameevent.md`. The rest, with
Bridge Wars' new prizes, is in `docs/minigames.md`. Nothing else of the
game changed. By the tests alone; seen on no phone.

## Later on 2026-12-06, the evening: the jump, the check and the two arrows a little bigger again

Hajun, with APK 84 out: "in the knock off minigame, i think u can increase
the size of all these buttons slightly: jump/check/arrowup/arrowdown."

The four round buttons are 15 vmin across where they were 13 (mine: the
15, about a sixth more), Ready's check with its middle still on the town's
jump button's; the jump to its left, the down arrow over the check, the
meter and its number over that, the up arrow over them and the chat's
bubble over the jump each moved out by as much as the buttons grew, the
gaps between them as they were (`knock_off::screen`'s `READY`, `DOWN`,
`BAR`, `NUMBER`, `UP`, `CHAT`; `KNOCK_OFF_JUMP`, `src/lib.rs`). The fan
of things to say that the bubble opens now stands over the jump button's
left half, above it, where it was all to its left; its test says either
will do (mine).

Checked: the screen's tests; run hidden on the desktop, offline, a table
of Knock Off joined and its aim drawn with the four at their new size.
Seen on no phone.

## 2026-12-06, the fix pass: the aim waits for the computer's thinking, knock offs go to whoever went into them, and who knocked whom onto breaking ice is said

An independent check of the two entries below (the knock offs and the
computer's players) read the change and ran it; its findings and the
coordinator's decisions on them, with what came of each:

- **Pressing Ready early cut the computer's thinking short**, most of
  all at Grandmaster (readying at half a second left it about 300 slides,
  fewer guesses than Bronze's). **The aim now ends, once every person is
  ready, no sooner than every one of the computer's players still on the
  ice has thought the turn through** (`Game::aim_may_end`'s person branch,
  `Mind::through_at`: when it began plus all it weighs over
  `THINK_A_SECOND`; the server and every device the same, the game's own
  rules). The one Hajun describes, readying 0.3 s into every aim
  (`RT_READY=0.3`, new, in the stand-ins), 300 games a level: wins 20.5 /
  18.3 / 18.3 / 15.3 % (Bronze / Gold / Diamond / Grandmaster) before,
  21.3 / 17.3 / 11.3 / 11.0 % after, as it does readying 1.5 to 4 s in
  (21.0 / 17.3 / 11.0 / 11.3 %); readying early no longer pays. Those
  aims went on to 0.30 s at Bronze (half of them; all by 0.43), 0.68 at
  Gold (0.97), 1.35 at Diamond (1.83) and 2.07 at Grandmaster (2.52).
- **Someone knocked onto ice that breaks is said to be by whom**: "Latte
  knocked Tester onto breaking ice" (`words.knock_off.knocked_onto_breaking`
  in `ui.ron`), where it read "The ice broke under Tester" while the
  results counted it as Latte's (13% of falls); two who knocked each other
  there, one line (`knocked_each_other_onto_breaking`, mine, as for the
  sea), from this device's own play of the slide (`screen::what_is_said`,
  `Said::KnockedOnto`, `EachOtherOnto`).
- **A knock off goes only to whoever went into them**: a body is credited
  to the other only if the other was going into it faster than
  `slide::FELT` (0.3 m/s) along the line between them, measured before
  the hit (`Slide::bounce`). Two going at each other are still each
  other's, and down a line (A into B into C) C is still B's; but **one who
  runs into someone standing and bounces into the sea is nobody's** (it
  was the one run into's: my call of the entry below, reversed), and one
  only in the way of someone knocked flying knocks nobody off. Where
  everyone ends is as it was, to the bit (the slide's golden stands). The
  careful stand-in, which stands still three turns in four and otherwise
  makes the smallest move well inside, was credited 0.29 / 0.19 / 0.23 /
  0.22 knock offs a game; now 0.15 / 0.16 / 0.12 / 0.17. Not near
  nothing: of its 46 to 52 a level, 1 to 3 come of its own moves and 28
  to 40 of its being knocked into someone as it stood (A into B into C,
  which the decision kept), the rest of its moving and being hit as well
  (the stand-ins' new column). The full-charger's falls with nobody to
  blame went from 45 to 55% of its games at Grandmaster, its rams that
  bounce back. The computer's players weigh "knocked off by me" by the
  same rule (`judge`), which only sharpens what they call a shove.
- **Small moves on small ice: kept.** Power 1 to 3 is 43 / 54 / 56 / 63 %
  of the computer's moves at someone on small ice (the check's 66% at
  Grandmaster), nearly all of them the knock off at the least power that
  does it. Hajun's complaint was that a small charge made a player of the
  computer's an easy win for a full charger; the full-charger stand-in
  wins 4.8% of its games at Grandmaster (5.2% in the entry below; a fair
  share is 25%). His to judge when he plays.
- **"All but certain" knock offs, counted strictly**: taken 24 / 25 / 28
  / 27 % of the time (the entry below led with the lenient count, 37 to
  44%). **The measure is unsound in principle**, and was not made sounder:
  everyone moves at once, so a target who sidesteps escapes nearly any
  charge, and a test against every reply would call next to nothing
  certain; of those taken, only 39 / 36 / 33 / 31 % knocked the target off
  and left the taker on, and going for those passed up would have worked
  36 / 29 / 25 / 25 % of the time and put it in 39 / 40 / 41 / 40 %. The
  clean position (at the edge, nobody near) is the measure to lean on:
  taken 88 times in 100 at Grandmaster and 70 at Bronze on the test's 40
  seeds (95 and 66 in the entry below: the dice have moved), 89 to 91 and
  70 to 72 over 300 seeds.
- **Every threshold a spread**: what is small ice (a disc 4.6 m out) is
  thrown for each decision from 4.0 to 5.2 m (`computer::SMALL`,
  `Temper::small`), and how near the line of a move someone has to be for
  it to be at them (a metre past touching) from 0.6 to 1.4 m (`AIMED`,
  `Temper::aimed`), as the rest of a turn's temper is.
- **The spread test counts the moves chosen**: in one position, 120
  decisions of each kind at Grandmaster, which way (of sixteen) and how
  hard each went; no one move more than four times in five and four
  powers or more, or it fails. It finds the commonest move chosen 30 to
  50 times in 120, 19 to 29 moves and 5 to 7 powers a kind.
- **The sheet's break**: a break keeps about 51 to 97% of the ice's size
  (thrown from 55 to 95%, then drawn back toward what the ice used to be
  in that turn, and never over 97%: `PULL`, `MOST_KEPT`), not 55 to 95%.

**Found on the way**: the test that nobody shoves on small ice
(`on_small_ice_nobody_shoves`, 9 in 360 on its seeds) had been passing by
luck: drawing the two thresholds above moved every dice after them, and
it found 21; over ten times its seeds, 4 to 5% of the decisions were
shoves, every one of them a Bronze player's at power 1. Its hand is
shaky, and it weighed a move's push with its hand as heavy as it is apt
to be (a step of power in hand by the edge), sure of a knock off it had
a step more for. On small ice it now weighs the push as light as its
hand is apt to be too (`Alone::Light`, a last guess of everyone
standing, played if the aim leaves time): 0 shoves in 3,600, and in the
stand-ins' whole games 6 / 5 / 3 / 1 % of its moves at someone there
leave them on (14 / 7 / 2 / 1 % in the entry below), its hand's misses.
The server's test of an aim both people end by Ready waits for the
computer's thinking now (`nobody_s_aim_is_sent_before_the_reveal...`).
With the aim waiting for them, the higher levels think every turn
through, and play harder: the sensible stand-in wins 31.5 / 29.3 / 27.0
/ 20.8 % (39.5 / 29.3 / 28.2 / 26.0 % in the entry below).

**Stand-ins**, 300 games a level, seeds 5000 on, wins (after C, in the
entry below / now): the one Hajun describes 21.7 / 21.0, 15.5 / 17.3,
14.0 / 11.0, 13.6 / 11.3; the careful one 15.3 / 11.6, 3.5 / 7.4, 2.7 /
4.0, 3.9 / 2.0; the corner-sitter 25.5 / 20.2, 18.7 / 14.5, 13.2 / 11.0,
11.3 / 12.0; the full-charger 12.0 / 10.7, 5.8 / 8.0, 7.3 / 5.8, 5.2 /
4.8; sensible 39.5 / 31.5, 29.3 / 29.3, 28.2 / 27.0, 26.0 / 20.8.

**Checked**: the three suites (728, 361 and 171 unit tests), among them
`a_person_ready_at_once_does_not_cut_the_computer_s_thinking_short`,
`whoever_is_only_in_the_way_knocks_nobody_off` and the bystander and the
glancing ram in `a_knock_off_is_whoever_hit_them_last`,
`whoever_runs_into_the_careful_one_standing_and_goes_off_is_not_its` (60
games: 12 knock offs, none of its own move, 8 of its being knocked into
someone; 4 ran into it standing and went off, none of them its),
`whoever_is_knocked_onto_ice_that_breaks_is_said_to_be_by_whom`; the
stand-ins above. A hidden run offline, three games with a picture at
every break (`scratch-knockoff/scripts/chat-offline.txt`, pictures in
`scratch-knockoff/fixchat/off/`): in the third, "Jjang slid into the
sea", "Latte knocked Tester onto breaking ice", "Latte knocked Cookie
onto breaking ice", and Latte's two knock offs in the results; every aim
the person readied at once ending a fraction of a second later.
Not on a phone; online not run.

**Mine**: the second line for two who knock each other onto breaking
ice; the light guess only on small ice, played last; the spreads of the
two thresholds; sixteen directions in the spread test.

## 2026-12-06, later still: the computer's players see the turn, take what is there, and each plays as its kind, by chance

Hajun (2026-12-05): "i tried playing knockoff with various bots and i
think the knock off's bots are very unskilled throughout the tiers. this
is a game of prediction, risk/reward management. u can also see where u
will land so it makes no sense to go off the map or go on the breaking
ice portion when there is no visible reward for it - unless there is a
chance for some reward like knocking off a player through prediction, and
also there is not much variance in playstyle - like if im right next to a
bot, it will almost 100% full charge at me, and also there are some bots
that always just plays safe and move slightly. ... at like turn 6 or 7
when the map is so small where it doesnt make sense to just do a small
charge but rather full charge, it sometime just do a small charge so its
like guaranteed win for me against the bots in the shrunk map. also the
bots dont rly reactively and strategically and varyingly choose their
start position and seem to walk slowly. and in general, i dont find them
challenging so me and my friend both reached grandmaster in short time.
upgrade their intelligence, similar to how i architected the bridge wars
AI bots, but targeted at this specific type of game." And on approving
the plan: "even tho im making them better, it should still be a bit
random and probabilities rather than deterministic, especially regarding
risk/reward ratio, for each decision, so that it isnt always going for
the middle risk/reward ratio but somtime more risky, sometime less
risky."

`shared/src/knock_off/computer.rs` and `loiter.rs` written again; the
module docs have the whole of it.

- **Six kinds** (`computer::PERSONAS`): the hunter, the sniper, the
  dodger, the counter, the feinter and the wildcard, dealt to a table's
  seats by its seed, no two alike (`persona_for`; the device and the
  server alike). Each has its own range of boldness, the chance of a knock
  off it wants before it risks itself, how much it goes at people and at
  whoever is near the edge, keeps in, steps aside, stands, expects to be
  gone at, does what it did not do last time, and how shaky its hand is.
- **It weighs some dozens of moves a turn** (`Mind::plan`): standing; at
  each of the others at the least power that knocks them off if they
  stand, a step or two more, and as hard as there is, and a shove on ice
  that is not small; at where it guesses each will go; for the middle of
  what will be left; aside or back from the two nearest; and eight ways
  all round at three powers. **Against guesses at the whole turn**
  (`reckon`): what each of the others may do, each as likely as where
  they stand and what they have done this game make it (`Habits`): stand,
  make for the middle (the likelier the nearer the edge), get out of the
  way, go at someone (whoever is near them and near the edge, the further
  the less likely; as hard as they have been seen to, or now and then as
  hard as there is), or anything; seldom anything that would put them in
  the sea by themselves; and what they did after what they did last time.
  Each move is played out against each guess by the game's own slide.
- **How a slide is scored** (`judge`): a knock off is one; going in costs
  two, times how careful it is this turn (2.2 at its most careful, 0.45
  at its boldest), and whoever it takes with it then counts for nothing;
  standing well inside what will be left and clear of the others, leaving
  them near its edge, and being the one left, a little. (Counting the
  knock offs made while going in, as it did at first, had them throw
  themselves at each other and lose to any careful person.)
- **Never off for nothing**: a move that would leave it in the sea or on
  ice that goes, everyone else standing, it never makes unless it is aimed
  at someone with the chance of a knock off it wants this turn (thrown by
  its kind and how bold it is), and a shaky hand counts its overshoot.
  **On small ice it never shoves**: at someone it goes hard enough to
  knock them off, or not at all.
- **Risk and reward are thrown for every decision** (Hajun's note): how
  bold it is, within its kind's range and one time in eight anywhere at
  all, and with it what going in costs it and the chance it wants; it
  takes one of its good moves by chance, the better likelier; and it
  misses as its hand does.
- **Its level is how well it sees** (`Sight`), not how much of a machine
  it is: from Bronze to Grandmaster, from half the moves to all of them,
  the knock off that is there six times in ten to always, four guesses at
  the turn to twenty, nothing to all of what each has done this game, and
  a hand near three times as shaky as its kind's to a third of it.
- **It thinks while everyone aims**, 600 slides a second of the game's
  clock (`Mind::ponder`, `decides_at`), and makes up its mind at a moment
  thrown for it once it has thought it through, or with what it has as
  the aim ends; someone leaving, it thinks again without them. Whatever
  the steps of the game, it has got as far at each moment of the clock.
- **Before the game it walks as people do** (`Loiter`, by the game's
  seed: the server's and the device's own), from the moment it is on the
  ice: as fast as a person, now and then a little slower, to where its
  kind would stand, thrown: the middle;
  away from everyone; beside a person, to go at them in the first turn;
  or on the side away from the first bite (the going ice is drawn while
  the table counts down). In the last one to two seconds some think
  again: whoever has walked up to a dodger finds it gone, and a hunter
  comes to whoever has come near. It steps out of the way of whoever walks
  into it, goes round whoever is in its way, and never across the sea.

**Stand-ins for people** (`shared/src/knock_off/stand_ins.rs`, `cargo
test -p roundtown_net stand_ins -- --ignored --nocapture`; the brief's
four, scripted, and a fifth of mine, "sensible", who looks one move
ahead over six things the others may do): each one's share of wins
against three of the computer's players, 300 games a level, seeds 5000
on:

| stand-in: wins, before / after A / after C | Bronze | Gold | Diamond | Grandmaster |
|---|---|---|---|---|
| the one Hajun describes | 39.3 / 40.1 / **21.7** | 27.9 / 23.0 / **15.5** | 18.2 / 20.8 / **14.0** | 18.2 / 17.7 / **13.6** |
| the careful one | 32.0 / 40.5 / **15.3** | 11.7 / 14.5 / **3.5** | 4.3 / 6.3 / **2.7** | 7.0 / 8.0 / **3.9** |
| the corner-sitter | 63.3 / 51.8 / **25.5** | 33.2 / 27.3 / **18.7** | 20.3 / 17.9 / **13.2** | 24.7 / 18.5 / **11.3** |
| the full-charger | 12.3 / 12.0 / **12.0** | 4.2 / 3.0 / **5.8** | 4.7 / 3.3 / **7.3** | 2.3 / 2.7 / **5.2** |
| sensible (mine) | 41.0 / 40.7 / **39.5** | 37.3 / 38.5 / **29.3** | 39.2 / 41.9 / **28.2** | 40.2 / 33.0 / **26.0** |

The computer's players in those games, by level (Bronze / Gold / Diamond / Grandmaster), before (the base) and after:

- moves that end its own turn off the ice that stays (knocked off too, which they are the more for going at each other more): 38.7 / 23.3 / 20.2 / 19.7 % before, 31.0 / 27.2 / 24.9 / 23.8 % after; aimed there by itself: 21.3 / 5.2 / 2.8 / 1.9 %, now 6.4 / 3.1 / 2.1 / 1.3 %; **for nothing** (aimed off, touching nobody, nobody near its line): 11.7 / 2.9 / 1.7 / 1.1 %, now 1.98 / 1.03 / 0.85 / 0.16 %
- all but certain knock offs (a move straight at someone that knocks them off whatever of six simple things they do but one, everyone else standing), counted strictly (gone at with a move that does it, not merely left standing on ice that goes), taken 24 / 25 / 27 / 27 % (as the base's were counted, leniently: 33 / 40 / 40 / 42 % before, 37 / 40 / 44 / 44 % after; the fix pass, above, has why the measure is unsound). **In a whole game they are far from certain**: of those passed up, going all the same, everyone else doing what they did, would have knocked them off and left it on 36 / 30 / 26 / 24 % of the time, and put it in 38 / 40 / 39 / 40 %; so it passes most of them up, rightly. In the unit test's clean position, at the edge with nobody near, Grandmaster takes it 95 times in 100 and Bronze 66
- on small ice, its moves at someone that leave them on it (shoves, a hand's miss): 14 / 7 / 2 / 1 % of those at someone; power 1 to 3 is 51 / 52 / 60 / 60 % of its moves at someone there, which on ice that small (a power-3 slide is 6.6 m, the ice as much as a disc 9.2 m across or less) is the knock off, at the least power that does it
- beside a person (within 4 m), full charges at them: 5 to 6 % of its moves before, 11 / 12 / 14 / 15 % after, its powers there spread from 1 to 10

**Checked**: the game's own tests in `computer.rs` and `loiter.rs`:
a knock off all but certain, at the edge with nobody near, taken 95
times in 100 at Grandmaster and 66 at Bronze
(`a_knock_off_all_but_certain_is_taken_by_the_strong_nearly_always_and_by_the_weak_often`);
nobody sliding off for nothing in 756 decisions over sixty positions
(`nobody_slides_off_for_nothing`); on small ice 9 shoves in 360 moves,
each a shaky hand's (`on_small_ice_nobody_shoves`); every kind's
boldness thrown from nearly nothing to nearly all, and its risk spread
decision by decision, the boldest third of decisions going in 0.21 of
the time and knocking someone off 0.76, the most careful third 0.14 and
0.45 (`how_bold_is_thrown_for_every_decision_and_the_choices_spread`);
with one other left, the hunter going at them 34 times in 100 and the
dodger never; the levels differing in the moves and guesses they see and
in their hands, at the same heat; a turn laid out in 0.5 ms, its longest
step of thinking 0.2 ms and the whole of it 13 ms, thought through 2.2 s
into the aim (on this PC's test build); four of the computer's own over
400 whole games, over in 4.8 turns, the median 5 (4.9 and 5 before), the
higher levels placing better, 1.92, 1.52, 1.40 and 1.08 from Bronze up;
the walk as fast as a person's and no faster, every one that walked far
at a walking pace on the way, on the ice and apart, the kinds standing
differently (the hunter beside the person in 48 games of 95, the dodger
13 of 110, and no seat on the same spot game after game), 26 in 120
moving again in the last seconds; on the server, nobody walking while
the table searches and all three as it counts down. The stand-ins above. The three suites (727, 358 and 171 unit
tests). Hidden runs of the walk before a game: offline (`scratch/knockoff/walk-offline.txt`, pictures in
`scratch-knockoff/walk/off/`), the three coming out one after another
and walking off, one to stand beside the person and two to the end of
the island away from the first bite, one of those moving on again in
the last seconds; with one copy against a server on this PC
(`walk-online.txt`, `walkon/a/`), all three crossing from their seats'
sides in the first second of the countdown, two to stand beside the
person and one by the middle; and positions logged offline as often as
a hidden run logs them (`walk-pace-offline.txt`, `pace/off/`), up to
6.5 m a second between two lines. **Found on the way**: online they had
set off while the table searched, from where nobody was yet, and been
put back where they begin as everyone went in, so that through the
countdown they all but stood (the base's did too); the server's walk
begins as the countdown does now (`KnockOff::idle`). And the driver's
`ko walk` lets go of the stick as it arrives (its `stick off` leaves the
stick held). Not on a phone; and
how they feel to play against, not known until Hajun plays them.

**Mine**: the six kinds and every number of theirs; the score's units
(a knock off one, going in two times a thrown care, nothing for what is
taken along); the chance of a knock off wanted, by kind and boldness;
boldness from anywhere one time in eight; choosing among the moves within
four heats of the best, at half the kinds' heats; what anyone is guessed
to do before they are seen (going at someone the likeliest, the further
the less, a third of it as hard as there is); how a level sees; 600
slides a second; the walk's pace and spots and the last seconds' second
thoughts; the stand-ins' scripts and the sensible one.

## 2026-12-06, later: knock offs in the results, and a few SR for them

Hajun (2026-12-05): "in the knock off minigame results panel, it shows
"turns survived" but instead u should show "knock offs" which is the amount
of ppl u knocked off directly, and that should be considered in ur sr
gain/sr loss slightly too".

- **A knock off** is a fall whose `by` is you (`Event::Fell`): you were
  the last to hit them in the slide in which they went into the sea, or
  onto ice that broke at that turn's end. A hit, not a brush
  (`slide::FELT`); nobody's for someone who slid off alone; down a line,
  A into B into C, C's fall is B's. A hit is both bodies', so two who hit
  each other and both go in are each other's (the chat says "knocked each
  other into the sea"), and whoever rams someone and bounces back into
  the sea is the one they rammed's (reversed in the fix pass that day,
  above: only whoever went into them). Counted for every seat, the
  computer's too (`Game::knock_offs`).
- **The results' score is the knock offs** (`Game::outcome`), with
  "knock offs" over the column (`words.knock_off.score` in `ui.ron`, its
  value alone changed); the turns survived are no longer counted. The
  places go as they did, by who lasted longest; nothing splits equal
  places by the score (the rows are ordered by place and then seat, and
  the prizes are shared by place).
- **+3 SR for each knock off, +9 at most a game** (`knock_off::sr_for`,
  `SR_A_KNOCK_OFF`, `SR_FOR_KNOCK_OFFS_MOST`; the integrator's numbers for
  "slightly", when a place moves SR by up to 30), on top of what the
  place does, won or lost, the SR alone and never the MMR: `rank::apply`'s
  `bonus`, which the tables' `Rules::bonus` gives `tables::played` as a
  game is over (Knock Off's from its game; every other game's nothing).
  **A game given up gives nothing for its knock offs** (mine:
  `tables::given_up`, a table closed while it was played, rates its people
  last as a quit, and is left as it was; a game of Knock Off nobody is
  connected to is played out after ten seconds and finished, not given up,
  so its knock offs count).
- The server's log says, as a game is over, "knock offs [..], SR on top
  of the place [..]" by seat, and who knocked whom onto ice that broke.
  Nothing new is sent (the results' scores were sent already, and the SR
  change is the plate's as before) and nothing new is kept.
- **Not done here** (the `controls` lane's file): the chat's line for
  someone knocked onto ice that then breaks still says "The ice broke
  under X" (`src/knock_off/screen.rs`), though the fall is the knocker's
  knock off and the results count it.

- **Checked**: the game's own tests (`a_knock_off_is_whoever_hit_them_last`:
  into the sea, down a line, onto ice that breaks, and sliding off alone;
  `knock_offs_give_a_little_sr_and_no_more_than_nine`; and every whole
  game of the computer's checks each seat's count against the falls it
  told); the server's (a table played to its end: the score is each
  one's knock offs, `Rules::bonus` is `sr_for` of them, and
  `tables::played` hands the ranks that bonus). Two copies against a
  server on this PC, hidden (`scratch/knockoff/two-a.txt`, `two-b.txt`;
  pictures in `scratch-knockoff/ab-on/`): the two people walked up to each
  other and knocked each other in, the chat saying "knocked each other
  into the sea", the server's log "knock offs [1, 1, 0, 0], SR on top of
  the place [3, 3, 0, 0]", the results window "knock offs" over 0, 0, 1,
  1, and back in the town the plate "633 SR (+33)" for the one who came
  fourth. Offline by night (`ice-offline.txt`): the results read "knock
  offs", the computer's two who had knocked someone in at 1. Not on a
  phone.

## 2026-12-06: the ice breaks differently every game and every turn

Hajun (2026-12-05): "also right now, the knock off map becomes smaller at
the same rate each game, but i think it should be random, so sometimes it
shrinks a bunch, sometimes it shrinks normal, and also the center of the
region it shrinks can also be random each time so sometimes just the top
region shrinks, somtime right, sometime center/all equally, etc, rly
randomly."

- **Every break is thrown, turn by turn** (`shared/src/knock_off/floe.rs`;
  per turn and not once a game, the integrator's, so that nobody can plan
  a game from its first turn): an island (`Floe::thrown`) holds the
  outline of its ice in each of its thirteen turns, made with the island
  (`Floe::rim_in`, `across`, `middle`, `holds`, by turn). Each outline is
  the one before with every point of its rim brought in along its own ray
  from the island's middle by a share of its own. **How much**: what a
  break keeps of the ice's size is thrown between 0.95 and 0.55
  (`GENTLEST`, `HARSHEST`), most often nearer the gentle end, drawn a
  quarter of the way back toward what the ice was in that turn until now
  (`PULL`, `size_in`), held between 0.72 and 1.3 times that (`BAND`), and
  never over 0.97 (`MOST_KEPT`). **Where**: so much of what goes goes
  evenly all round (`EVENLY`: about one break in six all even, one in five
  all bite, the rest some of each), the rest as a bite out of one side, a
  way thrown, from a fifth of the way round to a whole side wide
  (`BITE_WIDE`), 40 to 80% of the way in at its middle and fading to
  nothing at its ends (`BITE_DEEP`); now and then two bites (`TWO_BITES`)
  or a straight cut (`CUTS`); never nearer the middle than about a third
  of the way (`CORE`, `CUT_LEAVES`). All the numbers mine.
- **The first turn is the whole island, and its break is mild** (mine,
  for "never an island so thin somewhere in turn 1 or 2 that someone
  begins on ice already going"): it keeps at least 0.8 of the size
  (`FIRST_KEEPS`), with one bite no more than half way in or a cut no
  nearer than half way (`FIRST_DEEP`, `FIRST_CUT_LEAVES`); and the spots
  everyone arrives at are on what that break leaves (`waiting_spot`).
- **The same everywhere, nothing sent**: the breaks are thrown from the
  island's own seed by dice of their own (`seed ^ BREAKS`), so the island
  a seed throws is to the bit the one it threw before (its goldens
  untouched), with integer dice and nothing but `+ - * /` and the square
  root (no `sin`, `cos`, `powf`: a phone's maths library differs from a
  PC's). The server, the PC and the phones make the same outlines;
  `KnockRound` is as it was, its `size` and `next_size` now the turn's
  and the next turn's `across`. New goldens hold the breaks to the bit
  (`GOLDEN_BREAKS`, `GOLDEN_ROUND_BREAKS`). A round island (`Floe::round`,
  the tests' disc) breaks evenly at 85% as before. There was no golden of
  a whole game to pin again: the only goldens are the island's and one
  slide's, both untouched.
- **Every outline lies inside the one before, in one piece, round its own
  middle**, the rim never crossing itself, each point only coming in
  along its own ray (a test over thousands of islands and every turn).
- **Everything that asked how big the ice was asks the turn's own
  outline**: the slide, the game's break (`Game::slide_over`), the
  computer's players (`computer.rs`), the stroll before the game
  (`loiter.rs`), the server's free spots, the device's camera, and the
  cracks, the thin ice and the pieces that break off (`ice.rs`): **the
  island is drawn again at each break as its true outline**, where it was
  scaled. What goes at the turn's end is drawn thin and cracked from the
  turn's beginning, whatever its shape, and **the first turn's going ice
  is drawn while the table waits and counts down** (`ice::SHOWN_BEFORE`,
  mine, on), so that where to begin is chosen by what is seen.
- **As long a game as before**: four of the computer's, 400 games (`the_computer_plays_whole_games_that_end_close_and_varied`):
  over in 5.1 turns on average, the median 5 (4.9 and 5 before), ending
  in each turn [4, 59, 65, 52, 63, 50, 45, 29, 13, 7, 5, 3, 5] (before
  [3, 64, 65, 63, 60, 51, 32, 26, 17, 12, 4, 3, 0]), a first shared in 4
  of them (5 before).
- **Checked**: the game's tests (the island's goldens untouched, the
  breaks' goldens, every outline inside the last in one piece over
  thousands of islands, the first break mild); hidden runs of the
  desktop build (`scratch/knockoff/ice-offline.txt`, a game watched turn
  by turn from the aim to the break): offline by day
  (`scratch-knockoff/ice-day/`) and by night (`ice-night/`), the thin,
  cracked ice by the true outline before it goes, a bite one turn and an
  even break the next, the pieces breaking off, and the island after it
  the ice that was left, looked at enlarged by night; and two copies
  against a server on this PC (`ab-on/`): both devices' logs give the
  same ice for every turn, and their pictures of a turn show one outline,
  turned as each one's camera looks from where they stand. Not on a
  phone: that a phone makes the very same outlines rests on the
  arithmetic being `+ - * /` and the square root, as the slide's always
  has.

## 2026-12-06: the buttons: the check where the jump button was, the jump button to its left and the chat's over that, the three round buttons one size, the meter a fifth bigger

Hajun, 2026-12-05 (`todotasks.txt`): "in knock off minigame, for the ui
buttons, i want the check button to be the default size for all these
other buttons: jump, up, down. and move the jump button directly left side
of the check button, put chat button above the jump button, and slightly
scale the  charge meter and also move all of it down a bit so that the
check button sits where the current jump button is sitting."

- **Where each is** (`knock_off::screen`'s constants, `spawn_bar`; shares
  of the screen's short side, in the box round the town's jump button):
  the check (13 across, as it was) with its middle on the middle of where
  the jump button stood; the jump button 13 across, where it was the
  town's 22, directly to the check's left and level with it, 2.5 apart;
  the chat's speech bubble (9, as it was) over the middle of the jump
  button, 2 above it; and over the check, in this order, the down arrow
  (13, where it was 10), the bar of ten steps, its number, and the up
  arrow (13, where it was 10). The top of the up arrow is 81 parts in a
  hundred up the screen, where it was 89.5.
- **The meter is a fifth bigger**: 7.8 by 18 where it was 6.5 by 15, its
  number 4.8 where it was 4, the gaps between its steps and the roundness
  of its corners with it.
- **The press on the jump button** is looked for where the button is
  drawn: `KNOCK_OFF_JUMP` in `src/lib.rs` is the one number the button's
  place and `hud_layout`'s circle both go by (a finger within a fifth more
  than its radius, as every jump button's). The places round the buttons
  where a finger takes no stick are the buttons' own boxes as they are
  laid out (`hud::Presses::near`), so they went with them.
- **The safe area**: these buttons are not moved for a camera's hole or an
  island, and were not before (`src/safe.rs`: "What does not: the stick
  and the buttons round the jump button"): on a screen 874 across the
  check's right edge is 70 points in, and an island's safe area ends 62
  in. Looked at with `RT_SAFE_AREA=0,40` and `62,62`: in the same places,
  clear of both.

Calls that were mine: the fifth; the gaps (2.5 between the jump button and
the check, as between Bridge Wars' jump and its sword; 2 over a round
button; 1.5 between the down arrow and the bar, where 1 looked cramped
under a bigger arrow); the chat's bubble left at its size.

Checked: `the_buttons_on_the_right_are_clear_of_each_other`, which now
also holds the three sizes, the check on the old jump button's middle, the
order up the column, the fifth, and on screens of 874 by 402, 1280 by 540
and 1024 by 768 that all of it is on the screen, no higher than nine
tenths of the way up, clear of the stick, and that the circle a finger is
looked for in is the disc drawn; 727 of the game's unit tests pass. Seen
in hidden runs of the desktop build, offline, a table of the computer's
(`scratch/controls/a_aim.txt`), the aim with every button up, by day and
by night at 874 by 402, at 1040 by 432 and at 1024 by 768, the corner
enlarged beside the same corner before the change. One test in
`src/knock_off.rs` said the jump button was the town's, in the town's
place: it says now that it is smaller and to the left of there. Not
checked: a finger on any of it, a phone.

## 2026-12-03: everyone at the table is called by their rank

Hajun: "make it so that your name, not just the bots name are shown as
"Rank + name" in both chat and as ur nametag in the game" (all of it:
`docs/ranks.md`, at the top). At a table of Knock Off online, each person
is "Bronze Hajun" as the computer's are "Gold Ddong": over their head, on
the board, in "X knocked Y into the sea", in the results' rows; written by
the server as everyone goes to the table (`tables::bring_in`), by the tier
each went in at, and their own name again the moment they are back in the
town. Your own is on the plate top left. Nothing of the game changed, and
`knockoffgameevent.md` is as it was.

## 2026-11-30: the ice breaks most at first and less and less after, and the computer's players are bolder; games over a turn shorter

Hajun: "also, in knock off minigame, make it so the size of the island
becomes smaller much quicker initially, and then slows as it becomes
smaller. i want the game to end a bit quicker than now. also make the ai's
play more active in general rather than safe."

- **The ice keeps 85% of its size each turn** (`knock_off::KEEPS`,
  `size_in`), its outline made smaller toward its middle as before: on the
  old 12 m disc, 1.8 m off its edge after the first turn, then 1.5, 1.3,
  1.1 and less every turn, 1.7 m out in the thirteenth, after which it is
  gone as before. Until now it lost a twelfth of the whole island every
  turn (a metre of the disc), the same at the last as at the first. It is
  multiplied out a turn at a time, which comes to the same on every
  machine.
- **The computer's players are bolder**, every kind alike, its own
  leanings on top as before (`knock_off/computer.rs`): putting someone in
  the sea counts half as much again (`KO` 2 to 3); ending the turn deep in
  the ice and keeping clear of the others count less (`SAFE` 4 to 2.5,
  `CROWD` 1.5 to 0.8); leaving the others near the edge a little more
  (`HEM` 0.6 to 0.8); and standing still and stepping out of someone's way
  are leaned to less (`IDLE` 0.6, `DODGE` 0.2 off their scores). Going into
  the sea itself costs what it did.
- **What came of it**, 200 whole games of the computer alone
  (`many_games_of_the_computer`, from seed 1000): over in **4.8 turns** on
  average, **4 the median**, where it was 6.0 and 6 (the ice alone made it
  5.3 and 5); 339 of the 626 who went in went in the first two turns (266
  of 619 before); every kind still wins some, the careful ones no longer
  far ahead; going in by its own move alone is still rare, the wildcard's
  12% of its turns the most (the test allows under 15), and with two left
  7% (3.9 before). The levels still order, Bronze clearly last
  (`many_games_of_the_computer_s_levels`).
- The tests: the sizes turn by turn; two that counted on the ice taking
  whoever stands 7 m out at the end of the sixth turn take them at the end
  of the fourth now; the whole-games test wants a median of 3 to 6 turns
  (5 to 9 before). `knockoffgameevent.md` says the new sizes.

Calls that were mine: 85% a turn, which keeps the thirteen turns and the
end after them; how much bolder, by the numbers above, tuned by whole
games of the computer alone. Nothing new is said: the server and every
device work the sizes out from the turn, so the server is deployed with it.
Seen once, hidden, against a server on this PC: someone who never aimed,
among three of the computer: one knocked in in the first turn, the ice
taking two at the end of the second, over. Not checked: a game played by
a person against them, on a phone or here.

## Later on 2026-11-27: a jump button, and the power column and Ready over it; everyone hops, the computer's players now and then; APK 62, deployed, never seen running

(Shipped by another session, roundtown-46, at Hajun's "build apk and push"
that evening, after this one had ended: in APK 62 and on the server
deployed at 13:40:57 UTC, protocol 27 being that session's; built and its
tests passing, but **never seen running**, as below: `docs/building.md`,
APK 62.)

Hajun, after APK 61: "oh also i want to be able to jump in the knock off
games. move the check and the strength thingy upwards, and put jump button
below the check button, jump button should be same size as jump button in
the lobby."; then "u should be able to jump all the time, but jump will
not go through during the time when the timer is up and u are launched,
but unblocked after again during any other time including choosing the
direction stage. jump is just for fun not rly for changing the game
mechanics."; and "and jump should be seen by other players too. and also
some bots can jump somtimes". Everything not in his words is mine.

- **The buttons** (`screen::spawn_bar`): the jump button in the town's own
  place and as big (22 vmin, `hud::jump_button`), its touch the town's
  (`hud_layout`, `Layout::KnockOff`, which had no jump); a finger on it
  takes no stick (`hud::KeepsTheStickOff`). Ready over it, then the down
  arrow, the bar and its number, and the up arrow, each a little smaller
  (Ready 13, the arrows 10, the bar 15 tall) so that the top of the column
  stands at nine tenths of the screen's short side at the most; the chat's
  bubble to Ready's left. The jump's arrow is faint once the aim's time is
  up and while everyone slides, and the button goes with the column once
  you are out.
- **While the table waits** a jump is the town's own (the body is free).
  **Once the game is played** every body is the game's, so a jump is a hop
  on the spot drawn over where the game has you, as high and as long as
  the town's jump (1.64 m, 0.7 s; `roundtown_net::knock_off::hop_height`,
  a test holds its numbers the game's), while everyone aims, as the ice
  breaks and once it is over; **not** from the moment the aim's time is up
  until the slide is over (`may_hop`): a press then is nothing, and a hop
  under way lands as it would but is never drawn in a slide. Nothing of the
  game goes by it.
- **Seen by everyone**: your device says where you are while you hop and a
  moment after (`knock_off::Hopping`, `net::tell_where_i_am`), as ordinary
  moves; everyone else's draws the whole hop from the moment the server has
  your body leave the ice (`HOP_SEEN`, 0.2 m). So that a hop is a move from
  where you stand, the server keeps each person's body where the game has
  them as every stage but a slide begins (`KnockOff::step`): after a slide
  it had them where the last turn began, and would have taken a hop for a
  leap across the ice and put the device back. Nothing new is sent, so no
  protocol number for it.
- **The computer's players hop now and then** (`knock_off::Hops`, one piece
  for the server online and the device offline): four in ten never do; the
  rest wait 3 to 14 s between hops on the whole, each wait thrown about
  that, and now and then hop twice; while the table waits too (offline as a
  jump of the body's own, online sent as their bodies are), never where a
  person may not.
- **Checked**: the rules' tests (50 of Knock Off's: a hop is the town's
  jump; some of the computer's hop and some never, none where they may
  not, one under way landing), the server's (11: the computer's bodies
  sent where the game has them with a hop over it at the most, and the
  person's body kept where the game has them), the game's (Knock Off's 29:
  your hop at a press while you aim and down again a hop later, someone
  else's seen as they leave the ice and drawn whole, nothing at a press once
  the time is up, nothing in a slide, the computer's offline; the jump
  button the town's; the buttons on the right clear of each other, the
  column under nine tenths). The desktop build compiles.
- **Not checked**: it running at all, hidden or otherwise: the build for
  the scripted check was stopped by Claude Code, the PC being short of
  memory, and not started again; nor online, nor on a phone. The server's
  side needs a deploy and the app an APK; neither done.

## 2026-11-27: every table its own island, thrown as blobmaker.app throws its blobs, and everyone begins where they stood; protocol 26, the server deployed, APK 61

Hajun: "in the knock off minigame. right now, it always forms the same
shape of island (circle). i want it to be so that each game, a truly
random shape of island forms. check out blobmaker.app, and set both the
two sliders all the way to the right side and click random generate, i
want that kind of style of shape to be generated each game (truly random
based on code, not just selecting from a pre-generateed random array).
also i dont want fixed starting positions. i want it so that in the
"waiting phase" right now where u can move around freely - that is when u
choose ur starting position, and when the game start, wherever ur last
position was (or nearest surface position before falling into the water
if u fell into the water at the start time) is your starting position, so
collision matters during waiting period too so u cant start on top of
each other." Then, asked "Should I build APK 61 and deploy?": "ye build
apk and push". `PROTOCOL_VERSION` 26: **the server deployed at 10:16 UTC
on 2026-11-27, and APK 60 and older are told to update; APK 61 is the
first that plays online** (`docs/building.md`). Everything below not in
his words is mine.

- **Blobmaker's own way, read off its page.** The fetching tool could not
  reach blobmaker.app (refused), but this PC could: its page's script
  (`component---src-pages-index-js-*.js`, read on 2026-11-27) makes a blob
  of `complexity` points (its first slider, 3 to 12) a whole turn apart,
  each as far out as `100 - (12.5 * contrast - 0.01)` to `100` of 100 at
  random (`Math.random()`, its second slider, 1 to 8), and draws the
  closed curve d3's `curveBasisClosed` pulls through them (a closed cubic
  B-spline, near each point, never through it). Both sliders right: twelve
  points, each anywhere from 0.01 to 100 of 100 out. The island is that,
  to the letter (`roundtown_net::knock_off::Floe`, `shared/src/knock_off/floe.rs`):
  twelve points, each `0.0001` to `1` of the most out, the same curve, 16
  points of outline to a span (192 round it), every shape a new throw
  from a seed, never one of a list.
- **As much ice every game** (mine): blobmaker's blobs come any size in
  its box; every island is made as big as the disc 10 m out
  (`AREA_RADIUS`, 314 m², the disc of 12 m was 452). An island of
  blobmaker's reaches about 1.5 times further from its middle than the
  disc as big as it, and the camera fits it by how far it reaches: as big
  as the disc of 12, it would have stood everyone half as far again off.
  Over 200 whole games of the computer's players on thrown islands, a game
  lasts 5.8 turns on average, 6 the median (6.7 and 6 on the disc), every
  kind wins 10 to 38% of its games (12 to 36%), and with two left 5.0% of
  turns end in the sea by one's own move alone (4.0%).
- **Thrown for its table, the same everywhere.** The server throws the
  seed as the table opens, from the table's own (`fastrand`, from
  nothing anyone chose), and sends it to the table's room from the first
  frame, before anyone has sat down (`knock_off::Island`, a component on
  the table's entity, registered after `KnockRound`: hence protocol 26).
  Every device makes the very outline from it, to the bit: it is made by
  `+ - * /` and the square root alone, the points' ways out written down
  rather than worked out with `cos` and `sin`, and whether a body is on it
  is asked by `+ - * /` alone (`Floe::holds`, a side of the outline found
  by a number that rises with the angle, `turn_of`, in buckets). A test
  pins three thrown islands' bits and the round one's
  (`an_island_is_made_alike_to_the_bit_on_every_machine`). Offline, the
  device throws its own as you sit down. Every outline is checked to be
  seen whole from its middle (star-shaped), and thrown again if not: of
  4,000 thrown in a simulation of the page's own sums, none was not.
- **The ice breaks toward the middle it was thrown round** (mine): the
  same outline made smaller, a twelfth of the island a turn, as the disc
  broke (12, 11 ... 3, 2.25, 1.5, 0.75 m and none, now as shares:
  `size_in`, `size_after`; the round's `radius`/`next_radius` are
  `size`/`next_size`). What is left always lies within what was, and the
  game still ends by the thirteenth turn. (Eroding the edge a metre a turn
  instead would cut arms off into islands of their own and leave the
  middle round by the fifth turn.)
- **What is drawn**: the island's model (`iceisland.glb`) is kept for its
  ice material, its disc put away; the outline, 3 m deep, is drawn under
  it in that material (`ice::shape_the_island`, `island_mesh`), and is
  what everyone walks on while the table waits (`Islands::reshape`, a
  closed solid, its top a fan from its middle). The cracks, the darker
  band of ice that will break, the moon's sheen by night, and the pieces
  the band breaks into go round the outline, each piece as long as the
  outline is there; an arrow is dashed past where the slide would first
  leave the ice, a bay of sea crossed included (`Floe::leaves`).
- **The camera** (mine): from your seat's side as before, as steep, fitted
  to the outline (every other point of it, 2 m of sea out) where it was
  fitted to a circle, centred across the screen on the island, and coming
  in as it breaks to what is left (never round less than 3.5 m of ice).
  An island lying across the screen is fitted from nearer than one lying
  along it: of the three the test tries, the last turns are 1.9 to 3.1
  times nearer than the first (2.5 on the round island).
- **Arriving** (mine): round the island's deepest spot
  (`Floe::middle`), out from it toward your seat's side 7/12 of how deep
  that spot is (`waiting_spot`; on the round island 7 m out, where the
  disc stood everyone), and clear of anyone there already. Along the
  seat's side from the island's own middle, as on the disc, put someone
  in a bay 0.6 m from the sea in the first run.
- **While the table waits, nobody walks through anybody**: your device
  keeps your body 1.2 m from every other at the table (`keep_apart`, two of
  the slide's bodies, `ROOM`, so that wherever you stop you can begin; a
  0.3 m gap between two bodies standing as close as can be); the
  computer's players stop short of whoever is in their way, step back out
  of the way of whoever walks into them, never off the ice, and stroll
  only where there is ice all the way (`Loiter`, its throws as before).
  Walked off into the sea, you are stood back on the ice at the nearest
  spot to where you went in, half a body in (0.3 m, `STOOD_BACK`), clear
  of everyone (it was your seat's spot): offline by the device, online by
  the server from where your device last said you were (`Ask::Respawn` as
  before). While a device has not yet been sent its table's island, its
  body is held where the server stood it (`find_the_island`).
- **Where everyone begins** (Hajun's words above): where they stood as the
  countdown ended (`Game::begin(clock, standing)`, `settle`): a person
  where their device last said (the server's copy, `Table::at`), the
  computer's players where they strolled to; in the sea, or on the way
  into it, the nearest spot on the ice 0.3 m in; on top of someone (two
  devices can each have its own body clear of where it last saw the
  other's), pushed apart half each and kept on the ice; nobody anywhere,
  on their arrival spot. Offline the device does it, online the server,
  and the round says where everyone begins, as it always did.
- **The computer's players** weigh how deep in from the next turn's edge
  a slide leaves each (`Floe::depth`) where they weighed how far in from a
  circle; "whoever stands nearest the edge" is by that; "the middle" is the
  ice's deepest spot.
- **Checked**: the rules' tests (296, 48 of Knock Off's: every island as
  big as the disc and seen whole from its middle, no two seeds alike, one
  seed one island to the bit, whether a spot is on it is what its outline
  says at every size, what is left within what was, someone off it stood
  back near where they went in, a free spot, a slide leaving it where its
  steps would, the round island the disc; the stroll never crossing the
  sea, a body walked into stepping aside and one strolling stopping short;
  everyone beginning where they stood, in the sea on the ice, on top of
  each other apart; nobody setting out for the sea on purpose on thrown
  islands); the server's (131: the island sent before the first round,
  the begin from where everyone stood and each person told where, one
  walked into the sea stood back where they went in; the stroll on the
  ice and apart); the game's (604: the camera on the whole of any island
  between what stands at the edges, coming in as it breaks; the island a
  closed solid 3 m deep, walkable to its outline; the band between the two
  outlines; cracks and pieces round any outline). **In the desktop build,
  hidden** (`RT_BACKGROUND=1`), by a throwaway driver taken out again,
  offline three times (16:9 by day twice, a phone's 852 by 393 with a
  59-point hole each side by night): three islands drawn, the cracks, the
  band, the pieces and the sheen round each; put in the sea and stood back
  0.30 to 0.46 m in; put 0.3 m from one of the computer's, 1.20 apart 0.6 s
  later; a whole game begun exactly where I stood (0.0 m off). **Two hidden
  copies against a server on this PC** (port 5491): the same island on
  both; each walked off the edge at a walk and was stood back 0.2 to 0.4 m
  in, 0.7 m from where it went in; each walked into the body nearest it for
  four seconds and was never nearer than 1.20 m; each began within 5 mm of
  where it last stood (a spot goes to the centimetre); every slide of an
  eight-turn game the same to the bit on both devices as the server played
  it; the same results on both. Pictures and logs in that session's
  scratchpad (`runs/`).
- **Not checked**: a phone (Android or iPhone; nothing behind `target_os`
  was touched); the VM; real accounts; walking by the stick (the driver
  moved the body at a walking pace itself); the frame rate on a phone (the
  island is built once a table; a computer player's whole turn of thinking
  is 1.4 ms in a release build on this PC).
- **Seen, not changed**: the stick's disc, bottom left, can stand over the
  tip of a long island (the camera keeps the top, the bottom and the sides
  clear, not the stick's corner); and in one run at 16:9 the out panel's
  line ran under its Leave button.

## Later on the evening of 2026-11-18: the stick is taken anywhere on the screen but round the buttons

Hajun: "for the knock off game, you know how the joystick is a semi-free
joystick so wherever u touch within a certain radius becomes the new
"origin" of that joystick until u let go. i want that radius/area to be
the whole screen for that mode, so anywhere u touch on the screen become
the new origin of the joystick. but ofc this might make it accidentally
when ur trying to press the up/down/check/chat button it might register
as the josytick if u slightly mispress it so make it so the area around
those buttons dont get registered as a joystick tap, but everywhere else,
it can be the new origin of the joystick." With the evening's other asks
(`docs/minigames.md`); in APK 43. The device's alone: nothing sent
changed for it.

- **In Knock Off a finger takes the stick wherever it goes down**, its
  middle right there (not pulled toward the stick's own place, as
  elsewhere, by half its radius at the most, `stick_origin`), and the
  stick's disc drawn round it until it is let go, as it is drawn round
  the finger anywhere (`stick_anywhere`, `takes_the_stick`, in
  `src/lib.rs`, for a phone's touches and the desktop's mouse alike).
- **But not on or round a button**: a press on a button is the button's,
  as ever, and one within 4% of the screen's short side round it (mine,
  `STICK_CLEAR_VMIN`) presses nothing and takes no stick, the finger
  having meant the button and missed it by a little
  (`hud::Presses::near`, `within_box`: each button's laid-out box grown by
  the margin). The power column's bar and its number take no press, and
  keep the stick off too (`hud::KeepsTheStickOff`), so the whole column
  from the tick to the up arrow is the buttons'; so are the chat's
  keyboard button and the table's board, with its Leave. Everywhere else,
  the name plate top left among it, takes the stick.
- **Elsewhere as it was**: the town, Bridge Wars and the other games keep
  the stick on its own disc.
- **Checked**: a test of the choice
  (`in_knock_off_the_stick_is_taken_anywhere_but_round_a_button_its_middle_where_the_finger_went_down`:
  Knock Off's alone; anywhere, right where the finger went down; not round
  a button; a box grown by its margin) and the game's tests. **Not seen
  running**: a hidden desktop run presses with the mouse, and the mouse
  cannot be pressed for it without moving yours; nor on a phone.

## The evening of 2026-11-18: every turn begins at power 1

Hajun, after playing it: "for the knock off minigame, make the default
strength to be 1 rather than 0 every round." Every turn's aim now begins at
power 1 (`START_POWER`, `src/knock_off.rs`), the power column lit at its
first step and "1" over it; until now it began at 0, and the stick alone,
pushed, did nothing until the up arrow was pressed too. **Which way is
still nothing until the stick is touched** (mine): power with no way is
standing still, as the rules have always had it, so that whoever does
nothing this turn still stays where they are (the arrow toward the middle
that a step of power with no way gives is given only for a step pressed by
hand now, not for the 1 a turn begins at). A device sends the server its
aim as it begins, power 1 and no way, which the server plays as standing
still. Device only: nothing of the rules or the server changed.

Checked: a test of the turn's beginning (`take_aim` on a world of its own:
1 and no way at the turn's start, still no way doing nothing, a step up by
hand toward the middle, the next turn at 1 again); hidden, offline, the
first turn's aim (`knock_turn_one`, below in `docs/minigames.md`'s
evening entry). Not on a phone.

## At the merge, 2026-11-18: the far player clear of the table's board, the game's name said low, the out panel clear of the chat's button

Two play-throughs of the merged build (`docs/minigames.md`, "At the merge")
found the table's board, "Starting in 4" and Leave under it, reaching nearly
a quarter of the way down the screen, and Leave standing on the head of the
player at the far edge of the ice; the gold "Knock Off" the table says
across the screen as you sit down running into the names of the two at the
sides; and the "You're out!" panel's end over the chat's keyboard button at
16:9. Mended (mine): while the table waits and counts down the camera is
fitted with `CLEAR_TOP_WAITING` (0.26 of the screen) kept clear at the top,
and eases to `CLEAR_TOP` as play begins (`view_of` takes it; a test has the
far edge and the far player under it on three shapes of screen); the table's
headline is put low over the near sea, as this game's own are
(`knock_off::lower_headline`, from `table`); the panel's line is held to
`PANEL_SAID` (40 vmin) and goes on two lines. Seen hidden afterwards, by
day at 16:9: the wait and the countdown with three of the computer's
players; not the panel (code alone).

## Later still on 2026-11-18, after a play-test: the camera comes in as the ice breaks, a hit is felt, nothing stands over the play, the ice breaks into pieces, and whoever wins has a moment

A play-tester played the game as the entry below left it, hidden, at a
desktop's size and at a phone's (852 by 393 points, a 59-point camera's
hole each side) by day and by night, and listed sixteen things a player
would find wrong, most of them how it looks: the late fight too small to
see, hits with no impact, headlines and panels over the play. All of them
are mended here, or said below why not. **Every call here is mine** (the
session that mended them; Hajun asked for the game, not for how it looks:
"the details i didn't mention are yours to decide to make each game
polished and fun"). The entries below are corrected where they said
otherwise. Nothing sent changed: no new message, no field, so no
protocol bump (22, not out yet).

- **The camera comes in as the ice breaks** (`camera_target`,
  `view_of`, `Eased`): it had stayed as far out as the whole island all
  game, and by the eighth turn the last two were figures of five pixels
  on a phone. Now, while the edge breaks off, it is brought in over 0.9 s
  (`CAMERA_EASE`, inside the break's 1.2) to fit the ice that will be
  left and 2 m of sea, never less than 3.5 m of ice (`FEWEST`), so that
  the ice keeps its size on the screen and everyone on it grows: 18.7 m up
  at the first turn, 8.0 m by the ninth, the two left there 2.3 times as
  big. It is still while anyone aims or slides, from your own side and as
  steep (55 degrees) as before, the stick's up as before. The island is
  lifted between the plate (`CLEAR_TOP`, 16.5% of the screen) and a band
  kept along the bottom (`CLEAR_BOTTOM`, 10%) for the headlines and the
  panel, the camera looking at a point a little nearer than the middle (it
  had looked at the middle, the island low, with room over it nothing
  used): at the first turn the island is as big as it was. The camera's
  ease and its shake go by the time that passes (`Time<Real>`), not the
  engine's time of the frames, which it holds to a quarter of a second
  each. **Declined**: less sea round the ice on wide phones; the fit is by
  the screen's height on any landscape screen, and the 2 m keep whoever
  goes over seen into the sea.
- **A hit is felt** (`ice::burst`, `ice::shake_for`, `ice::trails`): a
  white flash spreading on the ice, 0.7 to 2.4 m as hard as they met, and
  a spray of motes in the dust's white and the two players' own colours,
  6 to 20 of them (a few grey motes had read as dirt); the camera shakes
  by a share of how far it is from the ice, a fifth of a per cent to a
  little over one (a third of a metre from 30 m off, a dozen pixels on a
  desktop's screen, for the hardest; the few centimetres before were not
  a pixel on a phone), for 0.28 s, and is pushed in toward the ice a
  little with it. Behind whoever slides, a streak in their colour, 0.4 s
  long, narrowing and fading, so that who went where can be followed.
  **Declined**: a pause as two meet. Every device plays the slide by the
  town's clock, to the bit, as the server did; holding the drawing still
  would put it behind and then jump.
- **Nothing stands over the play.** The headlines (`screen::low`) are low
  over the near sea, between the stick and the buttons: "Go!" over its
  how-to, each turn's, "Last turn!", who won (centred, as the town's are,
  they had stood on the far side's heads and names every turn). The panel
  for whoever is out is one row along the bottom ("You're out! 3rd", its
  line, now "Watch the rest, or go back. Your place is kept.", Leave and
  Watch): across the top of the island, where Bridge Wars has it, it had
  stood over the very ice it asks you to watch. The names over the end of
  your arrow go faint while you aim (`NAME_FAINT`, a fifth), the name of
  whoever you aim at had stood on your arrow's head and ring. Names that
  would run into each other are moved apart, the higher one up (they had
  run together, "MaruBbori"); and over your own head a small mark in your
  colour (`chevron`), so that you find yourself after a slide (never your
  name, Hajun, 2026-10-31). The tick and the mark are out of the layout
  while not shown: hidden only, they had stood a name higher, under the
  plate, which put it away.
- **No panel once one or nobody is left**: out second as the ice took the
  third, the panel had come up for a second and gone as who won was said.
- **The buttons on the right look off when they are**: their pictures
  faint too (35%: only the discs had changed, by ten in 255), and the
  whole column (the arrows, the bar, its number, Ready) put away once you
  are out and under the results.
- **The ice breaks into pieces** (`piece_mesh`, `pieces_round`): the band
  that breaks, in pieces of every size, 1.1 to 3.4 m round the rim, their
  broken insides wandering, with a crack between each two; the crack runs
  round the rim both ways from a point thrown each turn, in 0.42 s, and
  each piece tips out and drops as it reaches it, shrinking away under the
  sea (which is see-through). Boxes all alike, all at once, had read as
  the teeth of a cog. A fifth of them splash, small and quick (0.4 s): a
  ring of splashes had stood round the island into the next aim, the
  brightest thing on the screen by night. The pieces go by the town's
  clock, as the break does, and the splashes by the time that passes: in
  a build of a few frames a second they had still been sinking as the
  next aim began.
- **The ice that will break is marked**: the band from the cracks to the
  edge darker, as thin ice is (`colours.knock_off.thin_ice`), while
  everyone aims, looks and slides; a line of cracks alone had not said at
  a glance who stood on it.
- **By night**: the moon on the ice that will stay (`sheen`, as strong as
  the street lamps are on, `Daylight::lamps`), so that everyone on it
  reads as a figure on lit ice and the band that will break stands out
  dark; the splashes and the dust 55% dimmer all night; the second seat's
  blue lighter, `#58a2ff` (it was `#3f8cff`, dark on dark ice).
- **An aim that ends in the sea says so**: past the edge the shaft is in
  dashes, and a cross stands where the ring would (`leaves_the_ice`), on
  your own arrow and on everyone's at the reveal. A slide straight across
  into the sea had been drawn as a safe one, and was taken.
- **Whoever wins has a moment**: the camera comes in to them (5.5 m round,
  `WINNER_VIEW`); they turn to the camera and hop with their arms up (the
  intro's landing pose); a gold ring beats at their feet and every seat's
  colours and gold are thrown over them. Their headline is up 2 s, gone as
  the results come up (it had shown through the results' window).
- **Out, the plate keeps the clock**: "Aiming · 7", "Set...", "Slide!",
  "The ice breaks" (`watch_aim`); where you came is under your name top
  left ("You're out · 3rd", `out_tag`). It had said "You're out · 4th" for
  the rest of the game.
- **The chat**: two who knock each other in are one line, "Gamja and Maru
  knocked each other into the sea" (`knocked_each_other`, said as the
  second goes; two lines blaming each other had read as a quarrel).
- **The reveal says "Set..."** (`set`; it had said "Slide!" with nobody
  moving).
- **The computer's players mind going in more the fewer are left**
  (`computer::STAKES`: going in costs 0.6 to 1.2 times more for each one
  fewer on the ice than four, thrown each turn, as Hajun's rule for them
  has it: "if some thing becomes a definite if-then, then its not a real
  human, but a program"). A final decided by one of them sliding off on
  its own, its target having moved, felt cheap, and a quarter of finals
  were. Over a thousand games of them (seeds 1000 to 1999), with two left
  a turn ends in the sea by one's own move 4.0% of the time (6.4% before),
  222 finals so decided (277); 6.7 turns a game on average (6.0), the
  median still 6; every kind wins 12 to 36%. The whole-games test prints
  the count with two left (`two_left`).
- **Not mended here, not this game's files** (said to the orchestrator):
  the results' "1 turns survived" (the table writes one word for any
  number, `table::score_word`); offline, the board's "Waiting for players
  2/4" while only the computer comes; the selector's card says the fee
  but not the prizes; and offline the computer's players are sometimes
  "Bot", two at a table: the offline table counts the whole town's 32 as
  names taken (`table.rs`, `lobby::ai_member(.., &others)`), and a side's
  names run out. **Left as it is**: the ice's flat look and the facets of
  its outline are Hajun's model's.
- **Checked**: the game's tests, 388 (new: the camera comes in turn by
  turn and to whoever won, who cheers; an arrow into the sea is dashed and
  crossed, and where a slide leaves the ice; the pieces go all the way
  round, of every size, each solid; a streak fades behind; a shake is
  felt; two names are moved apart; your mark; two who knock each other in
  are one line said as the second goes); the rules', 156 and 3 ignored;
  the server's, 92 and 4 ignored. **In the desktop build, hidden**
  (`RT_BACKGROUND=1`), by a throwaway taken out again, from the town's
  gamepad to the town: at a desktop's size by day twice (out in the first
  turn, the panel low, Watch, the camera in turn by turn to the ninth,
  three names apart, the winner, the results with no headline through
  them, 950 after: 4th), at a phone's size with a 59-point hole each side
  by night (the sheen and the band, the burst and the streaks, out third,
  Leave, the rest played at once, 960 after) and by day (watched to the
  end, the ninth turn's two big on a phone, the dashes past the edge at a
  reveal, the winner). **Against a server on this PC, two hidden copies**
  (port 5482): each copy's own arrow only while aiming, all four at the
  reveal, one of them crossed past the edge (and that one slid in alone),
  the same slide on both, both people under the ice as it broke, no panel
  (one left), the same winner's moment and results on both, 35 each, 985
  after. Pictures: `RoundTown-wt/scratch-knockoff/shots/polish_*.png`; the
  runs, `scratch-knockoff/polish/`.
- **Not checked**: anything on a phone (Android or iPhone; nothing behind
  `target_os` was touched); the frame rate on one (each streak's mesh is
  built again each frame while anyone slides, and a break makes 20 to 40
  meshes, gone within it); the shake, which a still picture does not show
  (by its unit test and its numbers); two who knock each other in, in a
  run (by a unit test); night at a desktop's size; the VM; a database.

## Later on 2026-11-18, after a check of it: the last person to leave is paid for their place online too, and eight smaller things

A check of the game as first built (the entry below) found nine things;
all are mended, the first of them a loss of coins. Every call here is mine
(the session that mended them) but where Hajun's words are quoted. The
entry below is corrected where it said otherwise.

- **The last person to leave a table is paid for their place, online
  too.** Out third with two of the computer's players still on the ice,
  Leave (or another game, or a device given up) left the table with
  nobody at it, and the tables close such a table as it is, paying nobody:
  the panel's "Your place is kept" was untrue online (offline, Leave
  played the rest out first and paid). Now, as the last person goes, the
  computer's players play the rest at once (`KnockOff::play_out`: the
  rules step a day on by the clock, which they pass through in one step
  to the end of any game, as the device does offline), and the table is
  told how everyone came before it closes, and pays. **Mine, found while
  mending it**: the same loss came another way, an app put away once you
  are in the sea (a phone closes its connection as its app leaves the
  foreground): the tables give up a table nobody has been connected to for
  a minute, unpaid. With every person at the table in the sea and nobody
  connected for 10 s (`UNWATCHED_PLAY_OUT`), the rest is played at once
  too. With a person still on the ice it plays on as before (they may be
  back, and the minute is theirs).
- **Where you came is the game's own word for it.** "You're out! 3rd" and
  the plate's place were worked out on each device by a rule of its own,
  which could differ from the results' (someone leaving in the slide you
  went in by; a device back in the middle of a game, which has none of the
  slide that put anyone in). The round now carries each seat's place
  (`KnockRound::places`, from `Game::places`, the results' own rule) from
  the moment they go in, and the device shows it once the slide they went
  in by is over (until then, whoever goes in at the very same moment of it
  would share it). The round is 120 bytes at the most now, 80 while
  everyone aims (110 and 76 before); protocol 22 is not out yet, so no bump.
- **A device that comes back while everyone aims is held ready if you had
  pressed Ready** (the round says so; the game hears no more of your aim
  that turn): it had shown "Aim!", a live arrow and a live Ready under a
  tick, and the aims it sent were never played. Begun afresh at the same
  table once out, Watch stays pressed; and a turn's headline is said only
  while it is news, within its own seconds of the turn's beginning, not to
  a device that comes back in the middle of an aim.
- **Every slide begins on every device the moment it begins.** The device
  began it only when the slide's own round came, a server's tick and the
  network after the reveal was over, and everyone jumped forward as it
  began (as far as a metre at the hardest). The reveal's round already
  says all a slide begins from (where everyone stands, how each sets off)
  and when (its end): the slide is begun from it as the town's clock comes
  to that, and the slide's round, once here, is only checked against it
  (begun again only if it says otherwise: someone who left in the
  reveal's last moment).
- **The computer's bodies are not sent while everyone slides.** The server
  wrote them where the game had them every frame of every slide, sent to
  every device, which places every body itself then (`Frozen`) and threw it
  away. Now they are sent where each stands as a turn begins, turns to the
  way it will go, and comes to rest as the ice breaks.
- **A skip in play does nothing** (`RT_ALLOW_SKIP`, the VM's): it had
  every person ready, so that a tap on the board meant to skip the
  countdown that landed as play began ended everyone's first aim. The
  table's skips (the wait, the countdown) are as they were; in play,
  Ready is the game's own skip.
- **A sliding body turns to face the way it slides** (the spec's "turned
  to face the way it slides"): it kept the way it set off, so that one
  knocked sideways or back slid on facing elsewhere. It swings round to
  its way at 12 radians a second (half round in a quarter of a second),
  and keeps facing so as it slows.
- **Words and a colour into the file**: "Mochi & Dubu wins!" for a shared
  first is "Mochi & Dubu win!" (`win_together`, and `won_together` for the
  chat's one line, every name in its colour; `and`, " & ", what joins the
  names), and the slabs' colour until the island's own ice is found
  (`colours.knock_off.slab`, `#d9edff`, as it was in code).
- **"Get ready" is gone**: it was never shown (the plate comes up with the
  first turn's round, which comes with the play's first moment), and over
  the countdown the table's board says "Starting in 3" in the same place.
  **The computer's strolls while a table waits** went by two lines drawn
  on the ice (how far in a stroll may end, 8.5 m; how clear of everyone,
  1.6 m and three quarters of it); each is now thrown for every stroll (7
  to 9.5 m in; 1.2 to 2.2 m clear, settling for 55 to 95% of that), as
  Hajun's rule for the computer's players has it: "if some thing becomes a
  definite if-then, then its not a real human, but a program".
- **Checked**: the rules' tests, 156 and 3 ignored (new: whole games of
  two people and the computer, the people aiming anywhere and leaving at
  any moment, in which a seat's place in the round, once the slide it went
  in by is over, never changes and is the one the game ends with); the
  server's, 92 and 4 ignored (new: out third with two of the computer's
  players on the ice, the last person to leave has the rest played at once
  and is paid 10; every person in the sea and nobody connected 10 s, the
  same, but not with a person still on the ice; a skip in play ends
  nobody's aim; the computer's bodies stay put while everyone slides); the
  game's, 381 (new: the slide begun by the reveal's round and kept by its
  own, a body facing the way it slides and swung round to it the short
  way, Ready held from the round, Watch kept at the same table, the place
  from the round, who won as one or several, every Knock Off word one the
  fonts draw with what it is filled with). **In the desktop build,
  hidden** (`RT_BACKGROUND=1`, by day), by a throwaway taken out again:
  offline, a whole game from the join to the town, out on purpose in the
  second turn: the panel and the plate said 4th, and so did the results; a
  body knocked by the person's slide faced the way it slid (0 degrees off,
  measured 0.3 s after the hit; the picture enlarged). **Against a server
  on this PC, two hidden copies** (port 5482, `RT_ALLOW_SKIP`): a skip
  sent as the first aim began left it on, nobody ready; one copy pressed
  Ready in the first turn and quit, and, opened again, was put back in its
  seat half a second after it started, held ready ("Ready · 6", Ready
  green, the arrows on the right faint, its arrow where it left it, no
  "Go!" said again); on both copies every slide had begun from the
  reveal's round, one to three steps in, before its own round came (42 to
  66 ms into the slide on this PC's network), and was found the same
  slide; after a head-on hit at 18.6 m/s each body sliding faced its own
  way, one knocked back toward its edge (0 degrees off); both went into
  the sea on purpose in the second turn, the panels said 3rd and 4th as
  the server's results did; both pressed Leave, and as the second went,
  two of the computer's players still on the ice, the server played the
  rest at once ("nobody is left to play it for", six turns in a step) and
  paid 10 for third: the first copy's coins went from 950 to 960 in the
  town. Pictures: `RoundTown-wt/scratch-knockoff/shots/fix_*.png`.
- **Not checked**: anything on a phone; the VM; a database (the coins
  were the server's own, in memory); a device begun afresh in the same app
  (rather than opened again), where Watch is kept (unit test only); a
  first shared at the end on the screen (the words by a unit test); the
  play-out of a table nobody is connected to, in a run (unit tests only);
  by night (no colour drawn changed but the slabs' before the island's own
  ice is found, which is at once).

## Since 2026-11-18 Knock Off is a game people play, online and offline

Hajun, 2026-11-18, among the four new games: "You spawn on a tiny icy
circular island with 2~4 other ppl (fill with ai like bridgewars and its
deathmatch so 1v1v1v1). Controls (left side is joystick for direction,
right side is a up down arrow for controlling intensity). Everyone is
frozen in place, and before every certain time interval like 10 second,
you choose the direction and intensity that you wanna slide. Then after
the interval, everyone goes toward that direction and intensity and
collide, some ppl will be knocked off. You keep going until last player
surviving is the winner. If you are out, you can spectate or exit. Map =
iceisland (not sure what camera is good for this one, you choose)". And of
all four: "each of these games have a coin entrance fee and payout.
Generally should be above 50% to win net positive coin, and if not, net
negative coin", and "the details i didn't mention are yours to decide to
make each game polished and fun". **Everything below not in his words is
mine** (the session that built it, and the ones before it that built its
rules and its table), and is said so.

`PROTOCOL_VERSION` 22 for all four games (bumped once, for all of them).
**Nothing of it has been deployed, built into an APK or seen on a phone.**

Files: `shared/src/knock_off.rs` and `shared/src/knock_off/` (`slide.rs`,
`computer.rs`, `loiter.rs`): the rules, one piece for the server and the
device; `server/src/knock_off.rs`: the game at its server table;
`src/knock_off.rs` and `src/knock_off/` (`ice.rs`, `screen.rs`): the
device's side; `assets/ui.ron` `colours.knock_off`, `words.knock_off`
(and their structs in `src/ui.rs`). The table round it (seats, fee,
countdown, results, prizes) is `server/src/tables.rs` and `src/table.rs`
(`docs/minigames.md`).

- **The table** (`knock_off::SHAPE`): four seats, every one for themselves.
  People first; 10 s after the last person joined, the computer takes the
  seats left, one at a time, as in Bridge Wars ("fill with ai like
  bridgewars"); a group is in the same game, on no team. A 5 s countdown;
  the results up 15 s. **50 coins to join; paid by place 130, 60, 10 and
  nothing** (net +80, +10, -40, -50: the first two of four come out ahead),
  those who went in at the very same moment sharing the places they cover;
  the computer is paid nothing. Leaving before the game is the fee back;
  after, your place is kept and paid.
- **The island**: Hajun's `iceisland.glb`, a disc of ice 24 m across (12 m
  out, `RADIUS`, a test reading it off the map), its top at 0, in the sea.
  Waiting, everyone walks about on it with the town's controls under the
  game's camera; **someone who walks off into the sea is stood back on
  their spot** (mine: nobody jumps in Knock Off, and the ice's rim is more
  than a step out of the water; offline here, online by the server, asked
  as Bridge Wars' fall is). **The computer's players**, as each comes out
  onto the ice, stand about on it and now and then stroll a few metres
  somewhere else, well in from the edge and clear of everyone
  (`knock_off::Loiter`, mine, the server's online and the device's
  offline: a stroll ends 7 to 9.5 m of the middle at the furthest, 1.2 to
  5 m off, at 1.4 to 2.8 m/s; it stands 1 to 4.5 s first; then strolls,
  looks round at someone or at the middle, or stands on, each thrown
  afresh, as Hajun's rule for the computer's players has it: "if some
  thing becomes a definite if-then, then its not a real human, but a
  program"; how far in and how clear were fixed until the entry above).
  **At "Go!"**
  everyone is stood on four spots 7 m out on the diagonals, facing the
  middle (`START_RING`).
- **A turn** (the rules' module has every number; the G1 report of
  2026-11-18 has why):
  1. **Aim**, 12 s the first turn (mine: the game being new) and 10 after
     (Hajun: "like 10 second"). Nobody moves (`Frozen`). Your aim is yours
     alone until the reveal: the server is sent it as it changes, at most
     ten times a second and always the last of it, and nobody else is sent
     anything of it. **Ready** ends the aim for you and keeps your aim as
     it is; once every person still on the ice is ready the aim is over for
     everyone (the computer's players make up their minds each at a moment
     of its own, a tick over their heads as they do). **A turn begins with
     no aim at all** (mine): standing still is what not aiming is, so that
     someone who does nothing is not thrown off the ice by last turn's.
  2. **Reveal**, 0.8 s: everyone's arrow is shown, each in its owner's
     colour, and everyone turns to the way they will go.
  3. **Slide**, until everything on the ice has stopped, at the most 6 s:
     everyone sets off at once; bodies are discs 0.6 m out; they bounce off
     each other (0.9 of the speed kept along the line between them, equal
     weights: one sliding into another standing hands it nearly all its
     speed); the ice slows everyone evenly, 5 m/s each second. **Power is
     distance**: power p slides p x 2.2 m on its own (`reach`), so that the
     arrow is as long as the slide; 10 all but crosses the island (2.6 m a
     step was tried, and whole games were over in two or three turns). A
     body whose middle passes the edge goes over, out, and into the sea.
     **The same to the bit on every machine**: the slide goes by `+ - * /`
     and the square root alone, a fixed step of 1/120 s and the pairs in
     one order (`slide.rs`); the server plays it out and sends where
     everyone began and how each set off, and every device plays it again
     from there by the town's clock.
  4. **The ice breaks**, 1.2 s (mine: "the island's edge cracks and breaks
     off"): a metre a turn, 12, 11 ... 3, then 2.25, 1.5, 0.75 and none, so
     that every game ends, and ends with everyone close together; whoever
     stands on what breaks goes in with it.
  - **Places** go by when you went in, the last first: by the turn, and in
    a turn by the moment, to the step of the slide (of two who knock each
    other in, whoever stayed on longer comes first); those the ice broke
    under after the slide's; whoever went in at the very same moment
    sharing a place. Whoever is left alone on the ice wins; with nobody
    left, whoever went in last. The results' score is **the turns each was
    still on the ice at the end of** ("turns survived", mine: the place has
    its own column there).
  - **The computer's players**, each one of six kinds (bully, sniper,
    turtle, wildcard, counter, brawler), weigh a few dozen moves each turn
    by playing each slide out against guesses of what the others will do,
    and pick one by how it scored, thrown off by their kind's error. A
    thousand games of them: 6 turns on the median.
- **The camera** (Hajun: "you choose"; mine): **fixed over the island from
  your own spot's side, looking down at its middle at 55 degrees**, as far
  out as keeps the whole island and 2 m of sea round it on the screen,
  clear of the plate at the top (11% of the screen) and a little of the
  other edges, fitted to whatever shape the screen is (16:9, 19.5:9 and
  4:3 tested). Your spot is toward the bottom of the screen, and **the
  stick's up is away from the camera**, across the ice toward the middle,
  so that aiming is pushing yourself across it. It stays put from the
  moment you sit down to the end: waiting, aiming, sliding and watching once
  you are out (`HeldCamera`). Where two meet in a slide it shakes a few
  centimetres for a tenth of a second (1.5 to 6 cm, by how hard they met).
  (Since the entry at the top it comes in as the ice breaks, the island
  lifted between the plate and a band along the bottom, and shakes by a
  share of how far off it is.)
- **The buttons** (Hajun: "left side is joystick for direction, right side
  is a up down arrow for controlling intensity"): the stick on the left is
  the town's own, read for which way, camera-relative; let go, the arrow
  keeps the last way. On the right, where the jump button would be: an up
  arrow and a down arrow (the jump button's arrow, the down one turned),
  between them a bar of ten steps filled in `power` over the plate's grey
  and the number over it, stroked dark; a press is a step, and held, after
  0.35 s, a step every 0.08 s, however few frames that is in; under them
  **Ready**, a round button with a tick, green once pressed; and the chat's
  keyboard to its left. The arrows and Ready are faint while there is no
  aiming to do. **Desktop**: W, A, S, D or the arrow keys turn the way,
  eight ways, as the camera looks; Q and E, Page Up and Page Down, and the
  mouse's wheel set the power, E and Page Up up; Space is Ready. While a
  line is typed into the chat every key is the box's.
- **What is drawn on the ice** (mine, all of it; `ice.rs`):
  - **Your arrow**, while you aim: from 0.75 m out from your feet (just
    outside a body), as long as your slide would go on an empty island, a
    flat shaft and head lying on the ice in your colour, with a ring where
    you would stop (as wide as a body), and a dark rim round all of it so
    that it reads on the ice's white by day and its dark by night. Built
    again only as its length changes; turned and moved, not built, as its
    way does. Nobody else's is drawn until the reveal, when everyone's is.
    With no power there is no arrow.
  - **A ring at everyone's feet** in their colour, so that who is who is
    plain from over the ice.
  - **The cracks**: while everyone aims, looks and slides, a thin dark ring
    of cracks where the ice will break at the end of the turn, wandering a
    little either side of its line, with short cracks running out from it
    toward the edge; on the last turn, cracks running out from the middle.
    Unlit, they come out lighter than the darkened ice by night.
  - **The ice breaking**: the island's model narrowed across the ground to
    the ice that is left (its land's `Transform.scale`, x and z: whole again
    away from the game), while a ring of slabs in the ice's own material,
    where the edge was, lies a moment as the edge in pieces, then tips
    outward and drops into the sea, some with a splash. (Since the entry at
    the top, pieces of every size, going in a run round the rim.)
  - **A splash** where anyone goes into the sea, the moment they reach the
    water (a ring spreading 2.3 m on it and a dozen drops thrown up), a
    smaller one where a slab does. Whoever goes over slides on off the
    edge, drops in, and is gone once under (`Dead`, drawn nowhere).
  - **A puff of ice dust** where two meet hard enough to count as a hit
    (since the entry at the top, a burst, and a streak behind whoever
    slides).
  - **Sliding, a body is posed for it**: knees half bent, arms out to the
    sides (the intro's landing pose, `Landing`), turned to face the way it
    slides (since the entry above; it kept the way it set off before);
    and settled onto where the server says the slide left it over 0.2 s,
    if it is anywhere else (it has not been, in every slide checked).
  - **Each seat's colour** is its own in the file (`colours.knock_off`,
    mine: Bridge Wars' red, blue, green and yellow, as bright as they read
    on white ice): drawn unlit and 1.6 times as bright, so that the
    tonemapping leaves a red red and not a coral (2.5 times, the punch's
    range's, made them pale).
- **Over the world** (`screen.rs`):
  - **The plate top centre**, the table's board's look: "Turn 3" over
    "Aim! 7" (whole seconds), "Ready · 7" once you are, "Slide!", "The ice
    breaks"; "Last turn" on the last; out, "You're out · 3rd" (since the
    entry at the top, out, how it is going, "Aiming · 7", and where you
    came under your name). (Over the countdown the table's board is there,
    "Starting in 3".)
  - **Names over heads**, each in its seat's colour with a dark stroke,
    **as big wherever they are**, as Bridge Wars' are, and a green tick over
    whoever is ready; never your name over you (Hajun, 2026-10-31), but
    your tick, once you are ready. **Why not the town's names** (`tags`):
    sized by how far off a head is, from a camera far enough out to see
    the whole island they were a centimetre high on a phone, white on white
    ice. `tags` leaves Knock Off's ice to these (one condition there).
    Under a window (the results, the panel), a name is put away, as the
    town's are.
  - **Headlines** (low over the near sea since the entry at the top):
    "Go!" as the first turn begins, with "Aim with the stick, set how
    hard, then Ready" over it; each turn after, "Turn 4",
    and "Last turn!", to whoever is still on the ice; at the end, "Mochi
    wins!", "Mochi & Dubu win!" for a shared first, or "You win!".
  - **The chat**: a line for each who goes into the sea, as they do, names
    in their colours: "Mochi slid into the sea", "Dubu knocked Mochi into
    the sea" (whoever last hit them, which every device's own play of the
    slide says), "The ice broke under Mochi", "Mochi left the game", and
    "Mochi wins!" (or "Mochi & Dubu win!").
  - **Out** (along the bottom of the screen since the entry at the top,
    and none once one or nobody is left): once your turn's slide is over,
    a panel as Bridge Wars' "You're out!" is: "You're out! 3rd" (the place the server sends,
    `KnockRound::places`, the results' own), "Stay and watch, or go back
    to the town. Your place is kept.", **Leave** (to the town, your place
    kept and paid: offline, mine, the rest of the game is played out at
    once, a day on by its clock, which the rules pass through in one step,
    the place paid, and then the town; online the server plays on, and
    pays at the end, or, as the last person goes, plays the rest at once
    and pays) and **Watch** (it goes, the camera as it is). Not once the
    game is over: its results say it.
  - **The results**: the table's window, "turns survived" by each score.
- **Online and offline it is the same game**: online the server steps it
  by its clock (`server/src/knock_off.rs`), which every device has for the
  town's, and sends the room the round whenever any of it changes (at most
  120 bytes); offline the device steps the very same game by its own time
  of day. **Every body is placed by the device itself** while the game is
  played, people's too (`Frozen { placed: true }`: neither the stick nor the
  server's updates move one), from the round and its own play of the
  slide, begun the moment the reveal is over, so that nothing of where
  anyone is goes over the network while everyone slides (the computer's
  bodies are sent where each stands between slides). A device that comes
  back to the game while everyone aims is told its own aim (`Tell::Aimed`)
  and draws it where it left it, held ready if you had said so. Whoever
  leaves while it is played is out in the turn they leave in. With
  `RT_ALLOW_SKIP` the board's skip skips the wait and the countdown; in
  play a skip does nothing (Ready is the game's own).
- **Outside this game's files**, two changes, each to be looked at at the
  merge:
  - `src/tags.rs`, `place_tags`: the town's names are not shown on Knock
    Off's ice (`here != Venue::KnockOff`), whose own are drawn as big
    wherever they are (above). Bridge Wars and the town are as they were.
  - `server/src/tables.rs`, the test
    `someone_alone_plays_knock_off_with_the_computer_from_the_join_to_the_town`:
    it waited for the stand-in's twenty-second game to end; the tables'
    test harness steps a game by the wall clock, which hardly moves in a
    test, so it now has the game say it is over (`Table::finish`, as the
    other tables tests do) where it waited. The game itself is played
    whole through the table's rules by Knock Off's own server tests.
- **Checked**: the rules' tests (155 and 3 ignored; Knock Off's own 34 and 1
  ignored, the stroll's 2 among them), the server's (90 and 4 ignored; Knock Off's own
  5, a table played from "Go!" to its end through the `Rules`, the aims
  secret and a device coming back told its own, a leaver out and placed
  last, a skip and a fall before the game, the computer's players strolling
  and staying on the ice), the game's (376; Knock Off's own 10: the camera
  for every seat on three shapes of screen, who faces which way, a slide
  drawn here the game's and settled onto the server's, the arrows' and the
  cracks' meshes, the buttons clear of each other, where each came, the
  tick, the repeat of a held arrow). **In the desktop build, hidden**
  (`RT_BACKGROUND=1`), offline, by a throwaway taken out again: by day a
  whole game from the join to the town, the arrow at powers 3, 7, 10 and 6
  (the 10 by three real taps on the up arrow, Ready by a real tap), turn
  two's aim by the keys (E held, Space), the reveal, slides with a hit and
  with people going over with a splash, breaks, going out on purpose, the
  panel, Watch by a real tap, the game watched to its end, the winner's
  headline, the results and 950 coins after (4th: the fee, nothing back);
  the computer's players strolling about the ice in the countdown; by
  night the same first turn, out on purpose in the second, the panel, and
  Leave by a real tap, the rest of the game played out at once and the
  place paid (4th: 950) before the town. **Against a server on this PC,
  two hidden copies** (port 5482, `RT_ALLOW_SKIP`): a whole game of two
  people and the computer; while both aimed, each copy's picture had its
  own arrow and nobody else's; at the reveal both had all four; **every
  slide each copy played came out where the server's had, to the bit, on
  both** (logged at every break: the same `start` and `out` on both and
  the same as each copy's own ending); both said the same who went in and
  how; the out panels said 4th and 3rd, the results were the same on both
  with each one's own row picked out, and the coins came out 950 and 960
  (4th and 3rd: 0 and 10 back); afterwards nothing of the table was left on
  either device (no body on the ice, nothing held where the game put it).
  The pictures: `RoundTown-wt/scratch-knockoff/shots/`.
- **Not checked**: anything on a phone, Android or iPhone (nothing behind
  `target_os` was touched, and the iOS type-check was not run); the frame
  rate on a phone; the VM; real accounts or a database; two people
  pressing by hand; a power arrow held down on the screen (taps and a held
  key were); a device coming back to the game in the middle of it (by unit
  tests and the server's own test only); the slide's bit-for-bit agreement
  between the server's x86
  and a phone's ARM (`slide.rs` keeps to what IEEE rounds alike; the test
  pinning it runs on this PC only).
- **Rough, for Hajun to say**: the results' word follows every count, "1
  turns survived" (the table writes one word for any number); names over
  two who stand close overlap, as in Bridge Wars; "Go!" and its line stand
  over the far side's name for their three seconds; a break throws up a
  ring of splashes, some may find it busy. (All but the first mended in
  the entry at the top.)
