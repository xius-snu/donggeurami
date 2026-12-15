# What the computer's players buy at the stall answers the game (task 5, later on 2026-12-15)

Hajun, later on 2026-12-15, with every one of the stall's eight sold in every game: "i
guess u need to update how the ai uses this item, same for the 8 item always shop - the ai
should work with that 8 item version rather than 4 random." The plan told him: the
computer's players buy from all eight **by the situation**, measured by a hundred games a
map. Until then a bot threw once a life what it meant to buy (`Squad::wish`) out of its
kind's leanings alone (`Persona::carries[9..]`), thought again when rich out of the same
(`stall::think_again`), and went for the first of its wish it could pay for in skulls:
nothing of that looked at the game as it stood.

Built in the main tree by the background session given task 5, committed as `c150d88` and
deployed at 15:15:12 UTC on 2026-12-15 (00:15 on the 16th here; offline since APK 100, built 00:38;
`docs/online.md`): the brain in
`shared/src/bots/black/situations.rs`, joined in `black.rs` (`wish`, `black_offers`),
`stall.rs` (`think_again`), `bots.rs` (`Squad::watch`, `Squad::bought`, the shop goal at
the stand) and `nav.rs` (`Nav::bridges`: each bridge's seat, standing metres and middle).
Nothing of the rules and nothing a device is told: **protocol 40 still; online it is a
server deploy alone.** **Not seen in a watched game, not on a phone, and nobody has played
against it.** In a game on the VM after the deploy, on the town's map, the computer's seven
bought five things at the stall in its first nine minutes (`docs/online.md`).

## What happens now, case by case

**Its kind's leanings stay the base.** What the game as it stands comes to is a weight on
each of the eight (`Squad::reading`, no dice): one as before; more where a case calls for
the thing, by one and a number thrown for each case (0.8 to 2.5) times how strongly it
calls; less where there is nothing for it, down to a share thrown (0.25 to 0.65); nothing
where the game would refuse it.
Each case is behind a switch of its own; off, the thing is wanted by its leaning alone, as
until now, and with every case off no die is thrown that was not (the old test of the
wish's sizes gives its old numbers to the life, 96, 384, 290 and 190). **Its dice are its own** (`Squad::situation_dice`, as the stall's
and the middle's are): its bars, and a mind changed at the stall, are thrown from them, so
that where the game calls for nothing a bot's wish is thrown from the stall's dice as it
was. (On the stall's own dice at first, they moved every game's: three of the server's
tests of a bot at home with someone on its island failed by that alone, one of them
because the bot's own fists killed the person before its Graveyard's zombies reached them.
They pass as they were since.)

- **A guarded island: the EMP** (`EMP_FOR_A_GUARDED_ISLAND`). Another team's island it may
  raid (the one it is raiding, else the most guarded of those still in the game), counting
  their sentries on it, their anchor's laser while it stands and their blindness trap, and
  half each of their sentries anywhere else: the more of them against a number thrown (1.5
  to 3.5), the more the EMP is weighed up, half as much for one that keeps home. Nothing of
  the kind anywhere, it is weighed down.
- **Its island threatened: the Knight** (`KNIGHT_FOR_A_THREATENED_HOME`). Someone of
  another team on its island or at its standing anchor, all of it; one coming within a
  distance thrown (20 to 45 m) of its island with a way there, most; its anchor hit lately
  (a share thrown, 4 to 25% of its health gone), the more the more; someone it keeps watch
  on (`Vigil`); its island watched by neither it nor its teammate while it goes out, a
  little. Its anchor broken with nobody on its island, weighed down. **Never while its own
  Knight guards**, which the stall would refuse.
- **Its teammate far off in a fight: the Lifeline** (`LIFELINE_TO_A_FAR_FIGHT`). Its
  teammate fighting (someone of another team within 12 m, or within 25 m with them hurt),
  raiding (on another team's island, or a bot of the computer's on a raid) or seeing
  someone off their own island while it is away: the further off past half a distance
  thrown (25 to 60 m), the more. **Never with its teammate out of the game** (the Lifeline
  is refused then). Weighed down with them near and at peace for the first hundred games a
  map, and off since (`LIFELINE_DOWN_AT_PEACE`): on Mars it was bought half as often and
  used in the same share of those.
- **A game of fights: the Sleep Dart, the Ground Slam and the Giant Potion**
  (`FIGHTS_FOR_THE_FIGHT_KEEN`). How keen the kind is on a fight (by its hand-to-hand
  temper, how much it hunts and how bold it is: the fight-loving kinds most, the careful
  not at all) times how many have died in the game lately against a rate thrown (2.5 to 6
  deaths a minute: nothing at half of it, all of it at it; the last two minutes counting
  most, `Fights`, watched with everything else in `Squad::watch`).
- **Bridges and anchors: the RC Bomb** (`RC_FOR_BRIDGES_AND_ANCHORS`). Bridges of other
  teams' longer than a length thrown (20 to 40 m) with their middles within 80 m of it, the
  more the more of them; or, a little, another team's standing anchor joined by what can
  be driven to it or to its own island. Neither, weighed down.
- **A raid wanting company: the Graveyard** (`GRAVEYARD_FOR_COMPANY`). On a raid, or one
  that goes out with its raids due within a lead thrown (0 to 90 s), the more with its
  teammate dead or not coming along, and more with both of the island's people home; not
  with no anchor of another team's standing.
- **The end coming: the fight's three more, the Knight less** (`FIGHTS_AS_THE_END_COMES`;
  mine, from what the code showed: nothing was bought at the stall from 14:00 on any map,
  and five to seven skulls a player were held as games ended). From a time thrown (10:00
  to 13:00) to the anchors' break at 14:00, more and more.

**Where the weights tell.**

- **What it means to buy this life** (`Squad::wish`): each of the eight is drawn by its
  leaning times its weight, taken up by that, and how many by it, never more than a whole
  leaning's. Its bars are thrown first. A weight under one counts only once the game has
  gone on a while thrown (1:00 to 4:00): no island has a laser in the first minutes, nor
  anyone a bridge, which says nothing of what will be.
- **What it thinks again of when rich** (`stall::think_again`): the same weights, its bars
  thrown again, and nothing ruled out.
- **At the stall, once a visit** (`Squad::at_the_stall`, `CHANGES_ITS_MIND_AT_THE_STALL`;
  in the shop goal, at the stand before it looks the stall over): its bars thrown again,
  what it came for held to by a throw of its own (1.2 to 2.2 times its leaning) against
  anything else the game calls for there and then that it can pay for and has a button
  for, never anything the game does not call for. What it picks it buys first, in the place
  in its wish of what it came for, which goes after it if it meant to buy it too and is put
  out of mind if not. A visit ends 20 m from the stall.
- **How keen it is to go** (`Squad::situation_urge`): for a thing the game calls for, up to
  a share thrown (0.04 to 0.14) by how strongly (`KEENER_WHEN_CALLED_FOR`); and as the end
  comes, from its own time, up to a share thrown (0.05 to 0.2) whatever it goes for
  (`SPENDS_BEFORE_THE_END`). None while its island is to be defended or guarded or it runs
  for its life, never over 0.87, as before.

**Hajun's rule.** Every distance, count, rate, time and weight above is thrown, with the
wish (once a life), each time it thinks again, and at the stall: none is a definite
if-then. The two nevers are of what the game would refuse: a Lifeline with the teammate
out, a Knight while its own guards.

## Measured: a hundred games a map, the computer alone, before and after

`cargo test -p roundtown_server many -- --ignored --nocapture`, `RT_MAP` each map, seeds
100 to 199 both times: before, the tree as it was (the build of `fd9d883` with the Knock Off
session's work); after, with everything here (`RT_STALLS=1` the second time, which only
says where). The lines beginning `situations:` are this part's own
(`server/src/arena/tests/situations.rs`). A game, before and after:

| | town | Mars | volcano |
|---|---|---|---|
| over at (s) | 811, 820 | 811, 810 | 823, 824 |
| drawn | 0, 0 | 0, 0 | 0, 0 |
| got nowhere | 0.01, 0.02 | 0.10, 0.04 | 0.03, 0.01 |
| anchors broken before 14:00 | 2.0, 1.7 | 1.3, 1.3 | 1.4, 1.3 |
| bought at the stall | 13.2, 15.6 | 20.8, 21.4 | 21.5, 23.6 |
| the first thing bought (s) | 223, 217 | 146, 151 | 150, 157 |
| skulls a player: earned | 8.01, 8.29 | 12.86, 13.09 | 11.19, 11.46 |
| spent | 3.28, 3.99 (41%, 48%) | 5.39, 5.64 (42%, 43%) | 5.35, 6.01 (48%, 52%) |
| held at the end | 4.73, 4.30 | 7.47, 7.45 | 5.84, 5.45 |
| spent from 14:00 | 0.00, 0.11 | 0.02, 0.05 | 0.00, 0.24 |

Each of the eight bought a game (the Lucky Box is not sold), before and after:

| | town | Mars | volcano |
|---|---|---|---|
| Ground Slam | 2.72, 3.30 | 4.35, 4.79 | 4.29, 5.43 |
| RC Bomb | 1.30, 1.91 | 2.12, 3.60 | 2.24, 2.20 |
| Sleep Dart | 1.69, 1.69 | 2.73, 2.17 | 2.68, 3.05 |
| EMP | 1.47, 2.58 | 2.12, 3.15 | 2.18, 3.71 |
| Graveyard | 0.78, 0.74 | 1.66, 1.42 | 1.31, 1.26 |
| Knight | 0.82, 1.10 | 1.42, 1.27 | 1.54, 1.27 |
| Giant Potion | 1.36, 1.61 | 2.39, 2.30 | 2.12, 2.51 |
| Lifeline | 3.02, 2.64 | 4.05, 2.70 | 5.09, 4.20 |

And after, a game, for what it was bought (the case that weighed it most, if any did, else
its leanings alone):

| | town | Mars | volcano |
|---|---|---|---|
| Ground Slam | fights 2.81, the end 0.19, alone 0.30 | 4.31, 0.14, 0.34 | 4.86, 0.17, 0.40 |
| RC Bomb | bridges and anchors 1.85, alone 0.06 | 3.47, 0.13 | 1.99, 0.21 |
| Sleep Dart | fights 1.24, the end 0.20, alone 0.25 | 1.83, 0.14, 0.20 | 2.26, 0.35, 0.44 |
| EMP | a guarded island 2.51, alone 0.07 | 3.07, 0.08 | 3.66, 0.05 |
| Graveyard | company 0.68, alone 0.06 | 1.24, 0.18 | 1.13, 0.13 |
| Knight | its island threatened 0.95, alone 0.15 | 1.08, 0.19 | 1.04, 0.23 |
| Giant Potion | fights 1.24, the end 0.15, alone 0.22 | 2.07, 0.09, 0.14 | 2.11, 0.14, 0.26 |
| Lifeline | its teammate far off 1.15, alone 1.49 | 1.17, 1.53 | 1.17, 3.03 |

What came of them in the hundred games, before and after:

| | town | Mars | volcano |
|---|---|---|---|
| EMP rings (for nothing) | 74 (17), 108 (25) | 70 (15), 101 (15) | 66 (13), 115 (21) |
| EMPs died holding | 70, 147 | 137, 200 | 149, 244 |
| Sleep Darts thrown (met someone) | 115 (97), 120 (104) | 192 (156), 167 (133) | 150 (120), 155 (125) |
| Ground Slams (someone flat) | 167 (121), 204 (143) | 279 (207), 288 (199) | 203 (157), 239 (180) |
| Giant Potions drunk | 91, 107 | 160, 160 | 101, 126 |
| RC cars blown (caught nobody) | 107 (50), 154 (81) | 150 (30), 272 (70) | 152 (84), 146 (65) |
| Graveyards thrown | 56, 58 | 122, 120 | 93, 79 |
| Knights called | 80, 110 | 136, 125 | 146, 122 |
| Lifelines carried | 127, 127 | 204, 129 | 199, 166 |
| Lifelines died holding | 174, 134 | 195, 137 | 306, 251 |

At the stall it thought again in 13.0, 20.3 and 21.5 visits a game and changed its mind in
about half of them (53, 55 and 50%), most to the EMP, the Ground Slam and the RC Bomb. A
Knight was ruled out, its own guarding, 2.4, 4.3 and 4.3 times a game.

**What it came to** (mine): what is bought now follows the game. The EMP is bought half as
often again or more, nearly all of it for a guarded island, and pressed about as often for
each one bought as before on Mars and the volcano (a third), less on the town's map (half
before, two fifths now): as many again die holding one, its use (before a raid) being as it
was. The RC Bomb is bought half as often again on the town's map and 70% more on Mars, for
bridges and anchors, and more of its cars catch nobody. The Lifeline is bought a sixth to a
third less and fewer die holding one; the fight's three more on the town's map and the
volcano, on Mars the Ground Slam more and the Sleep Dart less. The Knight is bought more on
the town's map and less elsewhere; the Graveyard about as before. A little more of the
skulls is spent, a little sooner. The games are as long as they were, none drawn.

## The tests

- **The cases'**, `shared/src/bots/black/tests/situations.rs` (ten; a bot of each kind on
  the town's map at home, its teammate beside it, the same seeds each way; the numbers as
  this tree has them): the EMP wished in 105 of 390 lives with an island guarded, 27 with
  none; the Knight in 182 of 420 with its island raided, 96 quiet, none with its own
  guarding; the Lifeline in 184 of 390 with the teammate far off in a fight, 103 with them
  beside it, none with them out; the fight's three first in 205 of 270 lives of the kinds
  keen on a fight (ENTJ, ESTJ, ENFP, ENTP, ESFP) in a game of fights and 158 in a quiet one
  (the two keenest, ESTP and ISTP, put one of them first in four lives of five, quiet or
  not); the RC Bomb in 136 of 390 with long bridges about, 39 with none; the Graveyard in
  175 of 450 on a raid alone, 98 at home; the fight's three wished 279 times late and 201 at
  5:00, the Knight 21 and 66; at the stall an EMP taken in place of a Ground Slam in 141 of
  270 visits with an island guarded, none with none, never twice a visit; the urge, and
  that every case has a name.
- **Three of the stall's tests** (`shared/src/bots/black/tests.rs`) have the teammate stood
  in play, as in a game: with them out of it the Lifeline is never wished, and an island
  nobody watches calls for a Knight. **The test of all eight wished**
  (`a_wish_is_of_all_eight_when_the_stall_sells_all_eight`) throws each kind its own seeds,
  and its bar of three things wished in 100 lives of 960 or more is **50 since** (the reason
  beside it: over 9,600 lives three things are wished in 97 of each 960 as the stall was
  and 89 since; the same sixty throws for all sixteen kinds had given 190 by their luck).
- **The server's**: each map's eight fixed games pass as they were; three tests of a bot at
  home with someone on its island pass as they were since the situations' dice are their
  own; and in `a_bot_is_carried_onto_the_island_its_teammate_raids` the share of those
  carried onto a raid that stay for it is **a half since, two thirds until then** (the
  reason beside it: the first six on Mars stayed in three, the three of thirty that did not
  over forty games, seeds 1 to 40, 27 staying; one to the red stand for a trap, one getting
  away hurt, one after someone off the island: none to the stall).
- `cargo test -p roundtown_net`, `cargo test -p roundtown_server` and `cargo test --lib`
  pass; with every case off the stall's tests give their numbers of before to the life.

## My calls

Every case past the six of the brief (the end coming), every bar and weight above, that a
weight down counts only once the game has gone on a while, that the mind is changed at the
stall at most once a visit and only to something the game calls for, the urges, the dice of
their own, the Lifeline's weighing down at peace turned off after the first hundred games a
map, `Nav::bridges` (each bridge's seat, standing metres and middle), and the two bars
moved, each with its reason. Hajun said only that the computer's players should buy from
the eight as the game goes, and his rule: nothing a definite if-then.

## Not checked

No game watched, on the desktop build or anywhere; no phone; nobody has played against
it; not deployed. Measured with the computer alone in every seat.

## Known, not mended

- **The EMP is bought for a guarded island more than it is used**: as many again die
  holding one. Its use is `summons`' (before a raid, mostly), unchanged here.
- **More RC cars catch nobody** on the town's map and Mars (81 of 154, 70 of 272), the car's
  driving unchanged here.
- **On the volcano a bot may get nowhere coming onto the island of its stall over a plank**
  (known since `1a66eee`: a bridge laid into the back of the stall): going to the stall more
  often, they meet it more often. In a build of this work with its bars on the stall's dice
  it came to 0.12 a game, four of seven at that island; 0.01 in the final hundred.
- The Graveyard's case did not raise its buying: what it took from its leanings alone the
  case gave back.
