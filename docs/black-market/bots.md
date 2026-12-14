# The computer's players and the Black Market (lane `bots`)

**Since the evening of 2026-12-14 what they do with each thing is as Hajun said it for
each** (and the Lucky Box is not sold): the seven files `1214-*.md` beside this one, a file
to each part, and the entry of that evening at the top of `docs/bridge-wars.md` for the
whole. What follows is the brain as it was joined to the stall the night before.

## 2026-12-14, later: the Ground Slam, the Life Grip and the RC Bomb joined (the second session, part B, cut short)

Part B joined the brain to the last three (`c7a1e4f`, the integrator writing this up from
its commit and its notes): the brain fills `Order::rc`, the RC Bomb's own word
(`Order::drive`, `bots::Drive` and `Squad::flown`, carried out by nobody, are gone;
`Squad::carried` is the one); a car is driven at an anchor too, blown up when stuck or at
its clock's end with someone in its blast, and let go of with someone right on its driver;
a slam is never asked from a trap nor counted on whoever is in the air; a grip never for a
driver nor for one near enough to walk over, and for one a bus has laid on the road. Seven
whole-flow tests in the server's `tests/black_bots.rs` (18 there in all), a computer's
seat in a real `Game`. A switch each turns one off: `USES_THE_SLAM`, `USES_THE_GRIP`,
`USES_THE_RC_BOMB` (`shared/src/bots/black.rs`).

**Measured on the town's map, and then the night ended**: 100 games, seeds 100 to 199,
with the stall: over at 728 s on average (728 in part A), none drawn, got nowhere 0.02
times a game (0.01), nobody walking off an edge. 15 slams, every one come down, 2 on
nobody; 13 players laid flat, 11 of them dead flat or within 3 s of being up; no slammer
dead within 2.5 s of coming down. 15 cars out: 2 ran their clock out, 2 went with their
driver dead, 4 caught nobody and no anchor; their blasts caught 10 players, killed 1 and
took 55 off one anchor. **One Life Grip in the hundred games** (come by in 16 of the 38
that sold it): they hardly press it. On Mars: 100 games on the landing commit after the restart, with the stall (the integrator's; the tally there has not the three's own counts): over at 808 s (812 in part A), none drawn, got nowhere 0.03 times a game, nobody walking off an edge; a slam used in 15 of the 28 games that came by one, an RC Bomb in 21 of 28, a Life Grip in 10 of 30; won by island 8, 31, 34 and 27 (9, 27, 40 and 24 in part A). **The PC restarted
itself at 05:23** (Windows, out of Modern Standby) with this session at its next hundred
games, and what was left of the night went to shipping. So, not done: the three's rates
tuned, the levels with them, the same games with the stall shunned again, this file's
sections for the three below, and the watched games: **no computer's seat has been seen
slamming, gripping or driving in a run**; offline `drive_bots`' joins are type-checked,
and ran every frame of the landing build's two hidden games of the computer alone (the town 170 s, Mars 150 s, the three at the stall), without a panic, which nobody looked at.

## 2026-12-14: the six that work, in real games, measured and tuned (the second session, part A)

Hajun, 2026-12-13: "add these items on parallel workflow ... **and also update the bots to
use these accordingly too**". His rule for them stands: nothing is a definite if-then;
every threshold is a spread, thrown again.

**This entry is part A of the second session**, on `bm-all` (`5a2c825`), where six of the
nine are at work (Sleep Dart, EMP, Graveyard, Knight, Giant Potion, Lucky Box) and the
Ground Slam, the RC Bomb and the Life Grip are still refused by their own rules. It
joined what the first session left unjoined, set what a bot asks to what each thing's lane
built, tested each in a real game on the server, and played the whole games. **Part B's**
is the Slam, the Grip, the RC Bomb, and the watched games: "Left for part B", below.
Tonight nothing was built but the two light crates and one type-check of the game: no
game was run, nothing was seen on a screen, nothing on a phone.

### What changed

- **An EMP's rings are what a bot sees** (`View::pulses`), in both hosts: the server's
  `Game::pulses_seen` (beside the EMP's server half, read in `play_bot`), and offline the
  EMP's own `Offline` rings by the town's clock (`seen_by_bots`, read in `drive_bots`).
  So `black::presser` fires in games: whoever carries a ring onto a bot's island is gone
  for by some.
- **A Sleep Dart is flown out before it is thrown**, by the dart's own rule (`Dart::fly`:
  30 m/s, 16 m, 0.9 m of its line, land and a standing anchor stop it), at where its
  target will be at its real speed; one that would not come to them is thrown only as a
  slip. Never at someone above or below its flight, and less readily at whoever its
  teammate is on already (the next blow wakes them).
- **A Graveyard only where its ring has ground**, as the Graveyard's own rule lays it
  (`ring_at`, `has_ground`: one with none is refused), its `far` kept within the throw's
  reach (the offline host does not clamp a bot's, `bmcore-check.md`'s finding: the brain
  does now, a Slam's too).
- **A Knight never with no ground under the bot** (refused over the void), nor while it
  has one.
- **A bot met by a dart in the air over the void falls**, as anyone would. Until now it
  hung where it was until it woke, and fell then: two of 100 games on Mars, where the
  landings are jumped between, and the harness called it walking off an edge.
  `bots.rs`, where a flat bot is stopped; the same brain offline.
- **The rates**, by the whole games (each said where it stands in `black.rs` with what it
  was): a bot means to buy on more buttons (0.5 to 2.5 thrown, 0.3 to 2.2 before); an
  EMP pressed for nothing as a slip a third as often; a Giant Potion drunk readier going
  in and thought of from nearer (8.5 to 15 m, 11 to 20 before; hurt, within 14 m); a
  Knight and a Graveyard in any fight, less readily than for what they were for; and one
  that holds an EMP is the readier to raid a team with something for it to switch off
  (`Squad::emp_pays`, a term of `think`'s score of a raid).

### Checked, and where

**Unit tests, the shared crate** (`test -p roundtown_net`, 507 pass): the lane's 27 of
the first session, the Knight's with a bridge under the raider and the void's case, the
Giant Potion's at its new distances.

**Whole-flow tests, a real `Game` on the server** (`server/src/arena/tests/black_bots.rs`,
eleven; `test -p roundtown_server`, 268 pass): the computer in one seat, a person in every
other, both maps, ten to twenty seeds each.

| What | What the test saw |
|---|---|
| EMP | pressed with another team's sentry 5 m off in 7 games of 10 on each map, after 1.0 to 3.4 s; the ring is there and one is spent; never in 12 s with nothing in its ring |
| Knight | called with two of another team at its anchor in 10 of 10, after 0.1 to 4.4 s; it stands by the bot; never a second while one lives |
| Graveyard | thrown at whoever is at its anchor in 6 (town) and 8 (Mars) of 10, after 0.3 to 11.4 s; four zombies rise and hit them; never with nobody there |
| Sleep Dart | thrown in 6 (town) and 7 (Mars) of 10, and every one thrown put its target to sleep; none at someone lying flat |
| Giant Potion | drunk going in to fight in 10 of 16 on each map, about 2.3 s after; a giant with more than 100 health; never with someone 1.6 m from it |
| Lucky Box | opened after 4.1 to 7.8 s, and one of the other eight held |
| A real Knight, real zombies | a Knight struck in 14 games of 16, broken in 13, run from in 3; zombies struck in 15, one broken in 9, run from in 5 |
| The presser of a real ring | the further of two people hit first in 9 games of 16 with a ring round them, in none without |
| A real sleeper | left asleep in 5 games of 20, woken by a blow in 15 |
| A real giant | someone at its anchor hit within 9 s in 16 games of 16, a giant there in 10 |
| Asleep in the air | on both maps, dead of the fall within 3.5 s, not hanging |

**Whole games of the computer alone** (`many_games_of_bots`, seeds 100 to 199, 100 a map;
"before" is the same seeds with the stall shunned, `RT_STALL=off`). Five rounds were
played; these are the last, the code as committed (the town's was played twice over to
see that it is the same to the number).

| | Town, stall | Town, shunned | Mars, stall | Mars, shunned |
|---|---|---|---|---|
| over at | 728 s | 730 s | 812 s | 815 s |
| over before 14:00 | 64 games | 57 | 29 | 25 |
| drawn | 0 | 0 | 0 | 0 |
| got nowhere, a game | 0.01 | 0.04 | 0.05 | 0.04 |
| killed, fell before 14:00 | 26.0, 15.1 | 26.9, 15.3 | 33.1, 30.6 | 33.7, 32.8 |
| walked off an edge | 0 | 0 | 0 | 0 |
| stepped off, stranded, a game | 0.00 | 0.01 | 0.04 | 0.01 |
| anchors broken before they all break | 2.7 | 2.6 | 1.8 | 1.6 |
| won by island | 24, 26, 30, 20 | 21, 32, 26, 21 | 9, 27, 40, 24 | 17, 24, 31, 28 |
| Aura Swords a game (games with one) | 2.51 (95) | 2.72 (98) | 3.97 (97) | 4.33 (100) |

**The stall**: on the town's new map someone of the computer's stood at it in 100 games
of 100, the first at 168 s at the middling (110 s the soonest), 3.7 of the eight in a
game; something was bought there in 92 games, the first at 278 s at the middling, 3.0
things a game by 1.9 of the eight. On Mars: stood at in 100 of 100, the first at 51 s, 7.0
of the eight; bought at in 100, the first at 234 s, 5.2 things a game by 2.8 of the
eight. So they get there on both; the town's island in the void is got to later and by
fewer.

**Each of the six, in the games whose stall sold it** (in the four of; come by in; used
in; by how many of the sixteen kinds):

| | Town | Mars |
|---|---|---|
| Sleep Dart | 49; 29; 21; used by 12 kinds | 49; 36; 33; 12 kinds |
| EMP | 45; 17; **3**; 4 kinds | 45; 28; 9; 4 kinds |
| Graveyard | 46; 12; 8; 7 kinds | 46; 19; 11; 7 kinds |
| Knight | 43; 23; 19; 11 kinds | 43; 25; 23; 10 kinds |
| Giant Potion | 46; 20; 11; 7 kinds | 46; 33; 25; 10 kinds |
| Lucky Box | 41; 23; 23; 9 kinds | 41; 23; 22; 8 kinds |

**What came of each**, over the 100 games a map (town; Mars):

- Sleep Darts: 40 thrown, 35 met someone, 1 stopped by land or an anchor, 4 flew out; of
  35 put to sleep 11 were woken by a blow, 23 slept it out, 7 died asleep or within 3 s
  of being up; 5 slept while their anchor was hit. Mars: 86 thrown, 73 met someone, 2
  stopped, 11 flew out; 19 woken, 51 slept out, 13 died (5 of them into the void), 2
  slept through their anchor being hit.
- EMPs: 4 rings, 1 switched nothing off; 2 sentries, 2 lasers and 2 blindness traps off,
  26 s each kind. Mars: 12 rings, 2 for nothing; 9 sentries, 8 lasers, 2 traps and 6
  blindness traps off, for 65, 92, 25 and 76 s.
- Graveyards: 10, none without a blow; 44 zombies, 36 broken; 124 blows on players for
  854 damage, 9 killed. Mars: 13, none without a blow; 64 zombies, 62 broken; 227 blows,
  1,533 damage, 6 killed.
- Knights: 40, 7 landed no blow, 33 broken before their minute; 84 blows for 1,870
  damage, 14 killed. Mars: 55, 6 without a blow, 48 broken; 111 blows, 2,425 damage, 17
  killed.
- Giants: 14, 4 landed no blow on anyone; 26 blows, 7 killed, 1 died a giant. Mars: 42,
  15 without a blow; 65 blows, 24 killed, 1 died a giant.
- Anchors broken by punches before they all break, 266 (180 on Mars): with the breakers'
  Knight there 5 (5), a zombie of theirs 1 (2), a giant 1 (0), an EMP at work 0 (2), one
  of the anchor's own team asleep 1 (1).

**Grandmaster against Bronze** (`the_levels_with_the_stall`, 30 games a map, two teams of
each level in every game, turned about game by game):

| | Town, stall | Town, shunned | Mars, stall | Mars, shunned |
|---|---|---|---|---|
| Grandmaster first in | 29 of 30 | 29 of 30 | 30 of 30 | 30 of 30 |
| placed, Grandmaster and Bronze | 1.78, 3.22 | 1.80, 3.20 | 1.75, 3.25 | 1.60, 3.40 |
| came by, used (GM; Bronze) | 50, 21; 17, 4 | none | 154, 86; 8, 0 | none |
| over at | 597 s | 516 s | 696 s | 710 s |

On Mars the Grandmasters pressed 12 EMPs, none for nothing, were giants 12 times (2
without a blow, 5 kills) and their Knights and zombies landed 127 blows and killed 19;
Bronze used none of what it came by. The better are clearly the better with them.

**The game's own crate**: `check --lib --tests` passes (the one heavy build tonight), for
`drive_bots`' join. **Not run**: the game's unit tests, the desktop build, a game offline,
two copies against a server, the VM, a phone.

### The bars, and what is not met

- Games end as they did, no draws, "got nowhere" and falls no worse: **met** on both maps.
  Two things to know: one game in a hundred on the town's map (seed 127, an earlier
  round) had a bot stand three minutes at a quarter-metre sliver of nothing between two
  planks at its own bridge's head, which the map called walkable and no body would step
  over; nothing of the Black Market's was near it, and it is the map's, not this
  lane's to mend (`RT_TRACE_GROUND` shows it). And "stepped off where stranded" is 4 in
  100 games on Mars against 1.
- Amethyst still buys Aura Swords: **met**; a tenth fewer (2.51 for 2.72, 3.97 for 4.33).
- Bought and used in a fair share by several kinds: **met for five; not for the EMP on
  the town's map**, pressed in 3 of the 45 games that sold it (9 of 45 on Mars). It is
  come by often enough (17 and 28 games); its holder is seldom by a sentry, a laser or a
  blindness trap of another team before it dies and loses it. Counting what stands past
  the ring was tried twice and taken out: no more games, and most rings for nothing.
- None used for nothing more than now and then: **met but for the Giant Potion**, a
  third of whose giants land no blow on a player (4 of 14, 15 of 42). Some of that is
  the answer working (the wary keep away from a giant for its ten seconds), and a blow
  on an anchor or a sentry is not counted.
- The better clearly better with them: **met**.

### Left for part B

The Ground Slam, the Life Grip and the RC Bomb: asked for in these games (0.2 to 0.5
times a game each) and refused, as their rules stand in this base.

- **What the brain asks already**: `Use::Slam { heading, far }` (`far` clamped to
  `SLAM_NEAREST..SLAM_FURTHEST` in `mind_black`), `Use::Grip`, `Use::Rc`; and with a car
  out, `Order::drive: Option<bots::Drive { to, blow }>` every frame (`Squad::drive`: the
  next point of the car's way across the ground, and whether it blows up now).
- **To be joined**: `Order::drive` is carried out by neither host (comments mark the
  place in `play_bot` and in `drive_bots`). The rc lane's progress file has its own
  `bots::Order::rc` and a `Steer` for a computer's seat offline: two names for one thing,
  to be made one. `Squad::flown(seat, at, now)` is to be called by whatever flies a
  bot's body (a slam's leap, a grip's pull) each frame of the flight, in both hosts, or
  the brain walks the body back.
- **To be tested**, as the six are here: a whole-flow test each in `black_bots.rs` (a slam
  onto two people lays them flat and one is spent, never onto nothing; a grip pulls a
  teammate out of a fight and never into worse; a car is sent, driven at someone and
  blown up, never with its own team in the blast), and the answers (`Order::unit` on a
  real car; getting up from a slam).
- **To be measured**: `black_told.rs` grown by people laid flat by slams and what came
  of it, kills by `Weapon::RcBomb` and planks taken, cars broken before they blew,
  grips and whether the one pulled lived; then 100 games a map again, and the levels.
- **To be seen** (section 5 of the brief; not allowed tonight): `RT_ARENA_WATCH=1`
  offline, hidden (`RT_BACKGROUND=1`), on both maps (`RT_ARENA_MAP=town|mars`), with
  `RT_ARENA_STOCK` naming the four so that each of the nine is in some run, and
  `RT_ARENA_PURSE` so that they can pay early; a throwaway module for pictures as a
  computer's player buys at the stall and uses each thing, looked at enlarged.

### Calls that were mine

All of the numbers; that a dart which would not reach is still thrown as a slip; that a
bot asleep in the air falls rather than hangs (a person's body is its device's); the
Knight and the Graveyard in any fight; `emp_pays`; taking the EMP's lead out again; what
counts as "for nothing" in the tally (a ring that switched nothing off, a giant, a Knight
or a Graveyard that landed no blow on a player); "at the stall" as within 5 m of it and
"bought there" as within 9; the levels test's two-and-two teams. Beside other lanes'
things, the smallest additions: `Game::pulses_seen` in the EMP's server file, and
`Offline` made visible to `arena` with `seen_by_bots` in the EMP's device file.

## 2026-12-13: they buy at the stall, use each of the nine, and answer other people's (the first session)

Hajun, 2026-12-13: "add these items on parallel workflow ... **and also update the bots to
use these accordingly too**". And his standing rule for them: nothing is a definite
if-then; every threshold is a spread, thrown again.

**This entry is the first of two sessions.** It was built on the Black Market's frame
alone (`bm-spine`, `9e9332d`), where each of the nine things can be bought, held and asked
for and its own rule still says no (the Lucky Box alone was whole, and the Giant Potion's
drink set its seconds). So what is here is what a computer's player *decides*, with a test
of every decision, and twenty whole games a map to see that games play as they did. What
needs the things at work is the second session's: section "Left for the second session".

### Where it is

All of it is `shared/src/bots/black.rs`, a child module of `bots`, with its tests in
`shared/src/bots/black/tests.rs`. `shared/src/bots.rs` has only the hooks: the leanings,
three fields on what a bot sees, two on what it orders, and a line or two in `think`,
`intend`, `act`, `foe`, `stand_for`, `shopping`, `mind_downed`.

**Its dice are its own** (`Squad::black_dice`, seeded from the game's seed): a game in
which the stall sells nothing, or nobody of the computer's wants, holds or meets any of
the nine, throws the game's own dice exactly as before. A test holds that.

### What a decision is made of

Everything in the file is one of three things.

- **A number thrown once a life** (`black::Nerves`: how hurt is hurt, how near is near,
  how much of a dart's range it trusts), or once for one thing it has to make up its mind
  about (a Knight coming at it, someone asleep, a giant, an EMP's ring on its island) and
  kept to for a while.
- **A rate**, so often a second, by who it is and how good the moment is, thrown against
  each frame, as the Sentry's is: the same moment is taken sooner by one bot, later by
  another and not at all by a third.
- **A never**, the few things no bot does at any level: a Ground Slam onto no ground or
  onto planks that are coming down; a Life Grip to where there is nothing to stand on, or
  (but for a teammate who is falling) to where as many of the other teams stand as where
  they are; an RC car blown up with its own team in the blast; a dart at someone already
  lying down; a second Knight while one lives.

What a good player would not do and a poor one might is done at a share of the rate
(`black::slip`: 0.32 at Bronze, 0.03 at Grandmaster): an EMP with nothing in its ring, a
dart at someone a blow from dead, a Graveyard nobody is near, a Knight or a Giant Potion
with nobody about, a slam in among people when it is hurt itself.

### 1. Buying

- **Who leans to what** (`Persona::carries`, the last nine of the eighteen; every number
  mine). No two of the sixteen alike, none to all nine, each of the nine at 0.5 or more
  for at least two kinds. The raiders' Knight and Ground Slam (ESTJ, ENTJ, ISTJ; ISTP's
  and ESTP's slam and Giant Potion), the keepers' Life Grip and Graveyard (ISFJ, ESFJ,
  ENFJ, INFJ), the schemers' RC Bomb and EMP (INTP, INTJ, ENTP), the sneaks' Sleep Dart
  (INFP, INFJ, ISTP, ESFP), the gamblers' Lucky Box (ENFP, ISFP, ENTP, ESFP).
- **What one means to buy** is thrown once a life, the first time it thinks after it is
  told the game's four (`black::wish`): of those four alone, by its leanings, on no more
  than two buttons, none in many a life, and more the better it plays. A test holds,
  over 960 lives of the sixteen kinds, that each of nothing and one thing comes up in a
  hundred or more and two things in a dozen or more; the shares themselves were not
  written down.
- **Amethyst kept back for the Aura Sword** (4): thrown with it, anything from none of
  the sword's price to all of it, a fighter keeping more (`Mind::keeps`); nothing is
  bought at the stall that would leave it with less, until it has the sword.
- **Where it buys**: `black_stand`, the clear ground nearest `Layout::black_market`, a
  step inside the stall's slack; a test finds it on both maps, on the stall's own land
  (`Region::Core` on the town's, the middle on Mars), with a way to it from the middle's
  amethyst pad. **No way of its own is made to the stall**: it needs a way over land and
  planks that are already there.
- **When it goes** (`black_offers`, in `think`): only with something it means to buy and
  can pay for this moment. From near the stall (14 to 30 m, thrown), whatever it is
  about; from further, only as one that goes out for amethyst anyway. And meaning to buy
  something it cannot yet pay for makes it a little keener on the middle's amethyst pad
  (`black_pull`, +0.03 to +0.14 on that errand, about one more piece lying there).
- **Buttons**: one is kept for each thing it means to buy there, while there is a way to
  the stall (`black_room`, `shopping`'s new `room`); with no way, it fills its buttons as
  it always did.
- **A Lucky Box** is opened 1.5 to 9 s after it is bought, thrown for each box, and not
  within 0.8 to 3 s of being hit. What comes out is used as if bought: every use goes by
  what is on the buttons, not by what was meant.

### 2. Using each of the nine (`mind_black`)

One use a frame at the most; a use the game refuses (the thing still on its button a
frame later) is left be for 3 to 8 s.

| Thing | When (each a rate, by who it is) | Never, and the slips |
|---|---|---|
| Ground Slam | onto where two or more of the other teams will stand together as it lands (readier the better it reads a game; half again on a raid for the anchor, or at its own); onto one alone, a fighter's, the more the more hurt they are or with its teammate by; onto an RC car coming; cut off on planks, across the hole to land in reach, home's first | never but onto ground that is staying; hurt itself, only as a slip |
| RC Bomb | standing on land, nobody of another team within 11 to 20 m, ground in front: at someone out on a bridge over the void, at two together, at a sentry, at one alone, whichever the car has a way to within what it trusts of its 20 s. Then it stands and drives (`Order::drive`), the way found again three times a second, and blows it up 0.4 to 0.85 of the blast's reach from its mark, or with the car half broken and someone in the blast | never with its own team in the blast (itself too); hit with the stick in its hand, it blows it where it is or lets it go, thrown once |
| Sleep Dart | at whoever stands by what it came for on a raid (then that, not them); at whoever is after it as it gets away, lays a bridge, or carries a lot; at whoever beats it; at whoever is on its teammate; at its own anchor; a sneak's, at whoever it fights. Ahead of a runner, off by its level | never at someone lying down; at someone a blow from dead and in reach, a slip; mostly not with its teammate in the line |
| EMP | another team's sentry, their anchor's laser, a trap it saw come down, or their blindness trap, within as much of the ring as it counts on: sooner the more of them | with nothing in the ring, a slip, and only in a fight or on a raid |
| Graveyard | beside the anchor or the pad it raids; beside its own anchor toward whoever is at it; at the end of a bridge someone is coming over to its island; between itself and whoever is after it | never but on ground a body can stand on that is staying; with nobody in the zombies' sight, a slip |
| Knight | on a raid, from 4 to 40 m off their shore; outnumbered at home, at once; its own anchor under attack; hunting or seeing someone off; hurt in a fight; the careful, alone far from home | never while one lives; with nobody about, a slip |
| Giant Potion | going in to fight, whoever it goes at between 4.5 to 8 m (room to drink) and 11 to 20 m off, the bolder the readier, half again by an edge or on a bridge; hurt in a fight it stays in | not getting away; alone, a slip |
| Lucky Box | opened as above | |
| Life Grip | its teammate falling past the ground (a rate of 6 a second for the best there is, 2.4 for the worst: the slow are sometimes too late); lying flat or held by a trap with another team on them, or hurt among two | never without staying ground in front of it; never (but for one falling) to where as many of the other teams stand; for a teammate in no trouble, a rare slip |

### 3. Answering other people's

- **Units** (`View::units`). A Knight or a Graveyard's zombie of another team's, seen
  within 7 to 13 m and nearer than whoever it fights: fought, left or run from, thrown
  once for each and kept 4 to 9 s (`mind_units`, `black::Regard`): the bold fight,
  the hurt less, one with its teammate by more; a zombie by what the bot came for is
  fought oftener. One it leaves it still hits back at. **A blow on a unit is a new
  order**, `Order::unit`, landed by both hosts as a person's is (`Game::strike_unit` on
  the server; `Units::strike` in `drive_bots`), at the pace a bot hits an anchor.
- **An RC car** of another team's (`mind_cars`, in `act`): one that does not look about
  it (as with the buses) sees none; of those that do, the bold and the crafty go at it
  and hit it, the rest run from it over ground. Its own team's is let by.
- **Someone asleep** (`mind_others`, `Seen::asleep`): left asleep nine times in ten by a
  bot with something to get past them for (an anchor, a pad, getting away, a bridge), as
  often as not by one with nothing else on, and hit by one whose blow would finish them;
  a poor player's mind is nearer a coin's. Whoever it leaves is nobody to fight until
  they wake (`foe`).
- **Someone slammed** is as someone a bus ran over: stayed over or left, by how long they
  lie yet, which the game now says (`Seen::up_in`, `mind_downed`).
- **A giant** (`mind_giant`): met by the bold; a wary one, where a blow would put it off
  the land or with the giant on it, makes for the middle of the land it is on, round the
  giant if the giant stands between.
- **An EMP's ring on its island** (`View::pulses`, `black::presser`): whoever carries it
  is gone for before anyone else by a bot that is for it (a fighter, one that reads a
  game), until the ring is over.
- Its own things switched off: nothing. Sudden death's zombies: as they were.

### Switches

- `black::BUYS_AT_THE_STALL` (on): off, nobody of the computer's means to buy anything at
  the stall, and they play as before it.
- `Squad::shun_the_stall()`: the same for one game. The whole-games harness has it as
  `RT_STALL=off`, for the same seeds with and without the stall.

### Checked, and where

- **Unit tests** (`cargo test -p roundtown_net bots::black`): 27, each decision's spread
  (the same state over many seeds: not the same answer, nor at the same moment) and its
  good sense (the nevers over every seed; a Grandmaster's slips against a Bronze's).
- `roundtown_net`'s and `roundtown_server`'s suites; the game type-checked with its tests.
- **Whole games** of the computer alone on the server's rules (`many_games_of_bots`),
  twenty a map, seeds 100 to 119, with the stall and with `RT_STALL=off` over the same
  seeds, every use of the nine but the Lucky Box's and the Giant Potion's drink refused:

  | | town, stall | town, none | Mars, stall | Mars, none |
  |---|---|---|---|---|
  | over at, on average | 697 s | 742 s | 814 s | 797 s |
  | over before 14:00 | 13 of 20 | 10 | 6 | 8 |
  | drawn | 0 | 0 | 0 | 0 |
  | got nowhere, a game | 0.05 | 0.05 | 0.00 | 0.00 |
  | anchors broken by punches before 10:00 | 2.40 | 2.25 | 1.35 | 1.25 |
  | fell with a bridge before 10:00 | 0.25 | 0.10 | 0.45 | 0.60 |
  | walked off an edge | 0 | 0 | 0 | 0 |
  | games with nothing bought at the stall | 2 | 20 | 2 | 20 |

  (The base's hundred a map, `reports/bmmaps.md`: 725 s and 815 s, 2.7 and 1.6 anchors,
  0.30 and 0.54 falls, 0.05 and 0.04.) Twenty games do not tell 697 s from 742: the
  hundred are the second session's. Bought at the stall, a game, in the order slam, RC,
  dart, EMP, graveyard, knight, giant, box, grip: 0.35, 0.20, 0.50, 0.20, 0.15, 0.10,
  0.15, 0.40, 0.35 on the town's map and 0.50, 0.15, 0.75, 0.60, 0.15, 0.25, 0.20, 0.25,
  0.65 on Mars; asked for 0.05, 0.15, 1.05, 0.25, 0.10, 0.45, 0.20, 0.40, 0.05 and 0.40,
  0.35, 1.90, 0.35, 0.20, 0.55, 0.20, 0.25, 0.30, every box opened.
- **Not checked**: nothing was run on the desktop or seen on a phone; no game was watched
  (`RT_ARENA_WATCH`); and no use of any of the nine but the Lucky Box and the Giant
  Potion's drink did anything, their rules not being in this tree.

### Left for the second session

1. **The RC Bomb's driving**: `Order::drive` (`bots::Drive { to, blow }`) is carried out
   by neither host. Join it to the `rc` lane's mover in `Game::play_bot` and `drive_bots`.
2. **`View::pulses`**: both hosts hand over none. Join it to the EMP lane's rings.
3. **`Squad::flown(seat, at, now)`** is there for the slam's and the grip's flight to put
   a computer's body; whether those lanes move it some other way is to be read.
4. The hundred games a map before and after, the counts of each thing, Bronze against
   Grandmaster, and the watched games.

### Calls that were mine

Every number above. That the stall takes two buttons at most. That a bot far from the
stall goes there only as one out for amethyst anyway. That being cut off is the only
"across a hole" a slam is used for. That a sleeper is left by most with something better
to do. That a car's driver does not hide. That the dice are apart from the game's.
