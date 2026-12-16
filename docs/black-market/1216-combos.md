# The computer's players' combos (2026-12-16)

Hajun, 2026-12-16, having played the volcano with a computer's player on his team: "and i
think i only ever saw ai using 1 black market item at a time, there should be some combo
plays as well sometimes, black market + blackmarket, or even regular item + black market
combos. sometimes."

Which combos there are, when one is played, how often, and every number here are mine: he
said "sometimes", and both kinds. All of it is in `shared/src/bots/black/combos.rs`, one
brain for the server and offline, each part behind a switch of its own. Nothing of the
rules and nothing sent: protocol 40 still, online a server deploy, offline the next APK.
**Shipped that day: online since the server's deploy at 11:32:07 UTC, offline since APK 101
(`docs/online.md`, `docs/building.md`). Not seen on a phone, and nobody has played against it.**

## The six

Each is a first thing whose use makes the moment for a second, already held.

| Combo | Switch | The moment, and the second |
|---|---|---|
| a Sleep Dart, then a fireball | `DART_THEN_FIRE` (on) | someone of another team out on a bridge in a fireball's reach is darted, and the ball is thrown at them as they sleep: its hole takes the planks from under them. Three ways in: the moment it would throw the ball at someone on a bridge with a dart in hand, it now and then darts them first and holds the ball (`Squad::dart_before_fire`); holding a ball, it now and then darts someone out on a bridge for it (`fight::Why::Strand`, "for a fireball"); and a dart thrown for its own reasons at someone the ball can take is now and then followed up so |
| a Sleep Dart, then the RC Bomb | `DART_THEN_CAR` (on) | whoever sleeps: the car is sent and driven at them, where it can get to them |
| a Giant Potion, then the Ground Slam | `GIANT_THEN_SLAM`, `GIANT_FOR_THE_SLAM` (on) | going in at someone of another team in the slam's reach with both in hand, the potion is drunk for the slam (`fight::Why::ForTheSlam`, "for a slam"), and the giant leaps in |
| the Lifeline, then the Ground Slam | `LIFELINE_THEN_SLAM` (on) | carried to its teammate's fight, home to defend, or to their raid: a slam onto whoever is within 8 m of the teammate, from the moment it lands to 2.5 to 5 s after |
| an EMP, then the Graveyard | `EMP_THEN_GRAVEYARD` (on) | pressed coming up to the island it raids: the zombies are raised at what it raids for while the sentries and the laser are off |
| a Sleep Dart, then a stick of dynamite | `DART_THEN_DYNAMITE` (**off**) | the moment it would throw a stick at someone out on a long bridge, or would wait for them to be further out, it darts them first and throws the stick at them as they sleep, every one of Hajun's nevers for a stick kept (`Squad::dart_before_stick`, `stick_for_a_sleeper`, `worth_blowing_now`; `fight::Why::ForAStick`). Off: never played in 200 games (below) |

Two pair one of the red stand's things with one of the stall's (the fireball, dynamite), and four
pair two of the stall's.

## How often: "sometimes"

- **How keen a bot is on combos** is thrown once a game (`KEEN`, between -0.4 and 1.6, held
  between none and one), so that one bot in five is not keen at all and three in ten are fully
  keen. That is then multiplied by 0.6 to 1 for how well it reads a game and by 0.8 to 1.16
  for how much it likes schemes (`Squad::combo_keen`).
- **Each first use with the second in hand** is thrown for whether it is meant as a combo
  (`MEANS`, 1.1 to 1.3 times the keenness).
- **While the first's moment lasts**, the second is 3 to 7 times readier (`BOOST`, thrown for
  each combo), never where its own rules forbid it. With a combo of the slam's under way, the
  slam goes at whoever it would catch, whatever its own cases say of them (`SLAMS_AFTER`,
  `SLAM_AFTER` 1.5 a second before the boost). Even then, the slam's own judgement of how sure
  it is, and of whose fight it is, still applies.
- **With the first in hand and ready, the second waits for it.** It is used 0.6 to 0.85 less
  readily, times the keenness (`WAITS`, thrown each life), but never while the bot sees to its
  own island:
  - the slam waits for the Giant Potion (`GIANT_FOR_THE_SLAM`);
  - the slam waits for the Lifeline, while the teammate is up (`SECONDS_WAIT`);
  - the car waits for a dart (`SECONDS_WAIT`);
  - the Graveyard waits for an EMP (`SECONDS_WAIT`).
- **Every throw here is on dice of its own** (`Squad::combo_dice`), so with every combo off
  the game is thrown as it was.

## How a bot comes to hold both

- **A life that means to hold one half now and then means the other too** (`BUYS_BOTH`,
  `PAIRS`: 0.5 to 0.8 times the keenness). It only adds what its kind leans to at all, and of
  the stall's things only what the game as it stands does not rule out (`situations`). It
  never wants more than three of the stall's things.
- **It buys both halves of a pair of the stall's on one visit** (`BUYS_TOGETHER`). It keeps
  back the second's price until it can pay for both.
- **It saves for the pair over its deaths** (`SAVES_FOR_A_PAIR`). The pair stays first in its
  wish for 0 to 2 more lives (`SAVED_LIVES`), and the skulls for what it still lacks of the
  pair are kept from anything else. It is also keener to go to the stall once it can pay for
  both (`SAVED_URGE` 0.2, against a stall offer of about half a point).

## Measured

These are whole games of the computer alone, a hundred a map, seeds 100 to 199. Each step adds
to the one before:

`RT_MAP=mars|volcano RT_GAMES=100 RT_FROM=100 cargo test -p roundtown_server many_games_of_bots -- --ignored --nocapture`

Its lines that begin "combos:" are the server's `arena::tests::combos`. In the table, each pair
of numbers is Mars, then the volcano:

| Build | Combos a game | Games with one | The giant's slam a game | The stall's buys a game | Knights bought |
|---|---|---|---|---|---|
| before any (the dart at two skulls) | none | none | none | 21.4 / 23.6 | 1.27 / 1.27 |
| the five, now and then meant, the second readier | 0.09 / 0.07 | 9% / 7% | 0.09 / 0.05 | 24.6 / 25.6 | 1.39 / 1.19 |
| + the dart before the ball, both of the stall's on one visit, the pairing likelier | 0.24 / 0.09 | 21% / 9% | 0.23 / 0.07 | 24.0 / 25.6 | 1.50 / 1.22 |
| + a pair saved for until it is got, the giant drunk for the slam | 0.46 / 0.41 | 32% / 36% | 0.43 / 0.37 | 21.9 / 24.6 | 1.14 / 1.32 |
| + its skulls kept back for it, and keener to go for it | 0.50 / 0.40 | 34% / 34% | 0.48 / 0.37 | 22.1 / 22.3 | 0.92 / 0.88 |
| saved for 0 to 2 lives more, the second waiting for the first | 0.41 / 0.31 | 30% / 27% | 0.36 / 0.29 | 21.6 / 24.3 | 1.13 / 1.15 |
| + a dart, then a stick | 0.42 / 0.33 | 36% / 30% | 0.40 / 0.30 | 22.0 / 24.0 | 1.05 / 1.14 |
| **as it is**: a dart then a stick off, the slam after a combo whatever its cases | **0.37 / 0.37** | **32% / 31%** | 0.33 / 0.35 | 21.8 / 24.3 | 1.17 / 1.18 |

From the second row on, the Sleep Dart costs one skull (Hajun's change of the same day,
`skulls.md`). That alone took darts bought on Mars from 2.2 to 4.7 a game.

As it is, over a hundred games on each map:

- **Combos played, a game:**
  - the giant's slam: 0.33 and 0.35. Of those, 0.19 and 0.24 killed whoever it was on within
    6 s;
  - a dart then the RC Bomb: 0.03 and 0.01;
  - the Lifeline then the slam: 0.00 and 0.01;
  - an EMP then the Graveyard: 0.01 and 0.00;
  - a dart then a fireball: none on either map.

  At most two in one game on Mars, three on the volcano.
- **Seconds a game the two halves are held at once**, by all seven bots together:

  | Pair | Mars | Volcano |
  |---|---|---|
  | the giant and the slam | 17 | 34 |
  | a dart and a stick | 18 | 28 |
  | a dart and a fireball | 6 | 18 |
  | a dart and a car | 7 | 10 |
  | an EMP and the Graveyard | 6 | 5 |
  | the Lifeline and the slam | 3 | 4 |
- **A pair saved for was got** 1.15 times a game on both maps.
- **The stall's buys, a game:** 21.8 on Mars and 24.3 on the volcano. The row before saving
  had 24.0 and 25.6, with the Knight at 1.50 and 1.22; it is now 1.17 and 1.18. Skulls spent
  were 40% and 53% of what came in, against 43% and 52% before the day.
- **The rest of the game is as it was:**

  | | Before this day | Now |
  |---|---|---|
  | games over at | 810 s / 824 s | 810 s / 817 s |
  | got nowhere, a game | 0.04 / 0.01 | 0.03 / 0.03 |
  | stepped off where stranded, a game | 0.05 / 0.01 | 0.02 / 0.01 |
  | walked off an edge, a game | 0.00 / 0.01 | 0.00 / 0.00 |
  | anchors broken before they all break, a game | 1.3 / 1.3 | 1.2 / 1.5 |

## Why no more than that

- **A bot seldom holds both halves at once.** It dies some nine times a game, buys at the stall
  late (at eight minutes, at the median), and uses what it buys soon. Of the pairs, the giant's
  and the slam's are held together most, 17 to 34 s a game among all seven bots.
- **About two giants in five that are asked for are spilt by a blow before they are drunk**
  (3.49 asked for a game on Mars and 2.12 drunk; 2.91 and 1.40 on the volcano). Their 1.6 s at
  half pace comes in a fight. Since that day a sentry's shot or a laser no longer spills a
  drink, but a blow still does.
- **A dart and a stick are held together longest after the giant's pair**, but the stick's moment by Hajun's
  rules came 0.38 and 0.15 times a game in all, and never with a dart ready in hand: someone
  of another team out on a bridge of 22 to 38 m or more, within the stick's 10 m. In
  200 games no dart was ever thrown for a stick, so the combo is off, its code and tests kept.
- **A fireball is thrown almost as soon as it is bought**, at whoever it engages (216 of the
  223 on Mars), so a dart and a ball are seldom held together.

## What it costs

The saving: the stall's other things are bought some 9% less on Mars and 5% less on the
volcano, and the Knight about a fifth less on Mars. While a pair was saved for until it was
got, it took the first two places of some 37 lives' wishes a game on Mars, and the Knight was
bought 0.92 times a game. So the saving lasts at most three lives.

## If Hajun wants them oftener

- The pair saved for until it is got: about 0.5 combos a game, at the cost of the Knight and
  the rest above.
- The giant drunk for the slam from further off, so that fewer are spilt.
- A sleeper's bridge needing to be no longer than any other bridge. A dart then a stick would
  then come, but against his rule for dynamite ("dont use it on tiny bridges, cuz its so
  wasteful").

## Checked

- **roundtown_net's 14 tests of combos** (`shared/src/bots/black/tests/combos.rs`):
  - each combo meant now and then, and never without its second in hand or out of its moment;
  - the second readier through the moment and no readier after;
  - the slam of a combo going at whoever it catches, and at nobody away from it;
  - both halves bought together, and saved for over a death for so many lives;
  - the second half waiting for the first, but not at home, nor for a Lifeline to nobody;
  - a dart for a stick, and the stick for whoever it put to sleep, with the combo on (it was
    run on), and never with it off.
- **Every suite passes:**
  - roundtown_net's 662;
  - the server's 352. One bar of Mars's eight fixed games was moved, anchors broken by
    punches from at least 6 to at least 4, its reason beside it: 1.3 a game before and 1.2
    after over a hundred games;
  - the game's 825.
- **Not checked:** a game watched, a phone, or anyone playing against them.
