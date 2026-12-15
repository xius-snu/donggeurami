# The computer's players spend what they hold, buy several at a stand, and buy at the stall (lane `purse`, 2026-12-14)

Hajun, 2026-12-14, of the computer's players in Bridge Wars: "...and use the blackmarket
shop and use their amethyst/sapphire a bit more), use the sapphire/amethyst they get, even
if its from a kill, (right now they sometime dont even buy anything with the amethyst or
sapphire they got, and they could buy multiple if they have enough and its directly useful
to buy rather than saving up), and also make them buy black market items (right now they
rarely do)". "A bit more" was said of Mars (`pvptownmap2`); the rest of both maps.

Built on `lane-purse` from `d05fc3d`, in `shared/src/bots/purse.rs` and
`shared/src/bots/black/stall.rs` (the brain), with the few lines that join them in
`shared/src/bots.rs` (`think`'s offer to shop, `shopping`, `Squad::bought`) and
`shared/src/bots/black.rs` (`wish`, `black_buys`, `black_room`, `black_stand`,
`black_offers`). Measured by the server's `many_games_of_bots` with this lane's own tally
(`server/src/arena/tests/lane_purse.rs`, the lines beginning `purse:`). Nothing of the rules,
nothing a device is told: protocol 36 still, and no new field on `View`, `Seen` or `Order`.
**Not seen in a watched game, not on a phone, and nobody has played against it.**

## What happens now, case by case of his words

- **"use the sapphire/amethyst they get, even if its from a kill"**: whatever way it came
  by them, a bot holding the price of the next thing on its list in sapphire or amethyst
  grows keener to go and buy it, from wherever it is with a way to a stand, over a while
  thrown each time it comes to hold the price (8 to 50 s, shorter the better it plays,
  longer the more it roams, and the faster the more it holds over the price), up to 0.3
  over what going to buy was scored before, never over 0.87, and none of it while its island
  is to be defended or guarded or it is running for its life, a quarter of it with someone
  of another team within 10 m (`purse::Squad::purse_urge`, `spend_score`;
  `SPENDS_WHAT_IT_HOLDS`). So one with a kill's sapphire goes home with it in seconds or in
  most of a minute, each in its own time.
- **"they could buy multiple if they have enough"**: at a stand, what that stand sells comes
  first of what it can pay for (`purse::pick`, `BUYS_ON_AT_THE_STAND`), and staying to buy
  the next scores a little more there (0.12, `STAY`): it buys one thing after another, a
  moment apart as before (`SHOP_SECS`), while each is on its list. Until then the first thing
  of its list it could pay for was what it went for, wherever that was sold, and it walked off
  to the other stand with sapphire in hand.
- **"its directly useful to buy rather than saving up"**: with amethyst to spare (seven
  without the Aura Sword, three with it) a bot carries one more of the dynamite, leap, speed
  and invisibility potions and traps it already carries, and one kind more of those it leans
  to (from a sixth) onto a free button (`purse::spare_amethyst`, `keeps_with_spare`;
  `SPARE_AMETHYST_ON_BUTTONS`). **Never** anything only to empty a purse: no kind it does not
  lean to, no trap by one that never lays them, nothing with no button for it, no more than
  one over what it keeps (a test over the sixteen kinds and many throws).
- **"make them buy black market items (right now they rarely do)"**:
  - more lives mean to buy something there of the four its kind leans to, and more of it:
    one to three buttons kept for them (none in one life in ten of a middling player's and
    one in five of the worst's, where it was a quarter and two in five), a leaning of a third
    taken five times in six where it was a half (`stall::wished_buttons`, `takes_up`;
    `WISHES_MORE`);
  - what it keeps back for the Aura Sword is less (as a share of its price, thrown: none in
    two lives in five where it was one in four, the whole in one in six where it was one in
    four; `stall::SAVES`), and bites the less the more amethyst there is about it
    (its own, half its teammate's and what lies on the five pads), none with 4 to 10 thrown
    over the sword's four (`stall::keeps_now`; `KEEPS_LESS_WITH_PLENTY`);
  - in most lives (three in four of the worst players' to nearly all the best's) the price of
    the next thing it means to buy there is kept from the red stand's things, all but the
    Aura Sword and the Bridge Builder, while it has a way to the stall
    (`Squad::stall_reserve`; `HOLDS_FOR_THE_STALL`): until then the red stand had all its
    amethyst whenever it was home;
  - it goes to the stall from further off than near it when it can pay, whatever it is
    about, a little less keenly than one out for amethyst, and either the keener the longer it
    has held the price (to 0.22 over 10 to 60 s thrown, shorter the better it plays; none of
    that with its island to see to), never over 0.87 (`Squad::stall_urge`, `black_offers`;
    `FROM_FURTHER`); a metre counts a 400th against it, where it was a 300th and from far off
    only for one out for amethyst;
  - with amethyst to spare and nothing left it means to buy there, it thinks again after a
    while thrown each time (10 to 60 s, shorter the more it has to spare), up to three times a
    life: one more of the four it leans to, onto a button it has free (`Squad::think_again`;
    `THINKS_AGAIN`); and as it grows rich (4 to 9 amethyst to spare, thrown a life) it keeps a
    button free of the red stand's things for that (`stall::keeps_a_button`;
    `RICHER_KEEPS`);
  - the stall counts within reach with a jump on the way, as its own stands always have
    (`black_stand`, `BY_A_JUMP`): on the town's map a team whose way in is a bridge to one of
    the stone steps had the stall out of reach, a jump from the end of its bridge;
  - it never goes there for a thing it has no button for (the rules' `price` has no price
    for one, as it had not before this lane; `black_buys` says so again), and never makes a
    way of its own only to shop.
- **Mars, "a bit more"**: the same rules on both maps; Mars has the more amethyst and the
  stall on its middle's own floor, so it buys there the more.

## Measured

100 games a map, seeds 100 to 199, the server's `many_games_of_bots` (`RT_GAMES=100
RT_MAP=town|mars`), before on `d05fc3d` and after on `5955775` (the same games as on
`536b7f2`, line for line). With all ten switches off the hundred games on Mars are the
base's line for line (but 0.1 amethyst a game the tally put down to the ground or to "given"
by a `HashMap`'s order: a `BTreeMap` since, the checker's), so each switch turns its part off
and nothing else. The checker ran both maps' hundred games again on the lane's last commit and
had every line the same to the digit, and Mars's again with the tally's `BTreeMap`, the same.

| | town before | town after | Mars before | Mars after |
|---|---|---|---|---|
| over at (s) | 743 | 760 | 811 | 804 |
| drawn | 0 | 0 | 0 | 0 |
| got nowhere, a game | 0.02 | **0.07** | 0.02 | 0.01 |
| held fast | 0.00 | 0.00 | 0.00 | 0.00 |
| walked off an edge | 0.01 | 0.00 | 0.01 | 0.00 |
| sapphire got / spent, a game | 84.9 / 54.9 (65%) | 76.8 / 57.8 (75%) | 184.1 / 83.3 (45%) | 153.2 / 83.1 (54%) |
| sapphire held at death (a death) | 26.6 (0.63) | 17.3 (0.39) | 92.0 (1.32) | 63.2 (0.91) |
| amethyst got / spent, a game | 88.2 / 40.4 (46%) | 77.2 / 43.4 (56%) | 197.4 / 65.5 (33%) | 166.2 / 70.9 (43%) |
| amethyst held at death (a death) | 40.5 (0.95) | 31.0 (0.71) | 119.7 (1.72) | 86.9 (1.25) |
| team upgrades, steps a game | 25.01 | 26.24 | 34.46 | 34.76 |
| Aura Swords a game | 2.45 | 2.46 | 3.69 | 4.16 |
| stall things a game, by how many of the eight | 2.99, 1.98 | **7.42, 3.52** | 5.92, 2.89 | 11.22, 4.53 |
| a game the stall bought at in | 94 | 100 | 100 | 100 |
| Ground Slam (games bought in / games its four had it) | 67% | 83% | 79% | 92% |
| RC Bomb | 38% | 62% | 48% | 74% |
| Sleep Dart | 47% | 86% | 71% | 94% |
| EMP | 33% | 75% | 56% | 81% |
| Graveyard | 27% | 75% | 41% | **59%** |
| Knight | 38% | 67% | 54% | 71% |
| Giant Potion | 44% | 79% | 77% | 90% |
| Life Grip | 36% | 80% | 61% | 91% |
| stays with the purse for two useful things that bought two or more (the brain's count) | 88% | 80% | 81% | 72% |

Of the eight, bought at the stall in a game, after: on the town's map 2.38 that go out
(runners) and 1.14 that keep their islands; 3.76 and 2.29 ever held two amethyst. On Mars
2.93 and 1.60; 3.90 and 3.20.

What the brain counted of the stall after (thinks a game with something it meant to buy
there and the amethyst for it): on the town's map 23 with no way there, 24 near it, 322 out
for amethyst and 58 from further off; on Mars 11, 180, 259 and 71. Before `BY_A_JUMP`, on the
town's map, 167 with no way there.

**Against the lane's bars.** Met: stall things a game on both maps (town 7.42 for 7, Mars
11.22 for 9); every one of the eight bought in 60% or more of the games whose four had it on
the town's map, and on Mars all but the Graveyard; held at death down for both kinds on both
maps; Aura Swords (100% and 113% of the base); team upgrades not fewer; more than half the
stays with a purse for two buying two or more; over at within 2.3%; none drawn; held fast
none; walking off an edge none. **Not met:**

- **By 4 or more of the eight on the town's map: 3.52.** Of the eight, two to three of the
  four keepers never once hold two amethyst in a game there; and of those that do, half buy
  at the stall. Tried and not kept: the way to the stall counting the less the longer a
  keeper held the price (`f650d2c`), more lives wishing (`18e2601`), the urge at 0.26
  (`b1064cb`): 3.53, 3.51 and 3.60, no better; and the stall's pull at its strongest (urge
  0.35, a metre a 600th, `BY_A_JUMP`) had 3.76, the team's upgrades fewer.
- **The Graveyard on Mars, 30 of its 51 games (59%): one game short**; on Mars 59% to 73%
  over this lane's last four runs as the dice moved, the other seven never under 62%.
- **The amethyst's share spent doubled: 46% to 56% and 33% to 43%.** What is got counts
  the same amethyst again each time it is dropped by the dead and picked up; what is not
  spent is what a bot holds as it dies. Doubling would want what they die holding gone to
  next to nothing, which nothing short of buying what is not useful would do (and that is
  this lane's "never"). Sapphire the same: 65% to 75% (over 70% now) and 45% to 54%.
- **Got nowhere on the town's map 0.07 a game** (the bar 0.05; 0.01 to 0.08 over this lane's
  runs as the dice moved, 0.00 to 0.12 on Mars). Every one of them is a body on a plank or at
  a bench or rock, under whatever goal: none is the lane's own going (one of seven was on its
  way to the stall). See below.

## Tests

- `shared/src/bots/tests/purse.rs` (4): `a_windfall_is_spent_before_long_and_not_at_once_by_everyone`
  (40 seeds each go in the end, more than 15 s apart from first to last, fewer than four within
  3 s, sooner with more; never so keen with someone of another team 5 m off, nor with its
  island to defend, and none for silver), `at_a_stand_what_it_sells_comes_first`,
  `a_bot_buys_one_thing_after_another_at_the_stand_it_stands_at` (the sixteen kinds at the
  upgrade stand with 40 silver, 8 gold, 12 sapphire and 8 amethyst: three or more at one stay
  in 13 or more; all sixteen do, and the base's brain buys nothing there, off to the red stand.
  The checker's purse: with sapphire alone, as it was, it passed on the base),
  `nothing_useless_is_bought_only_to_empty_a_purse` (the sixteen kinds, 12 throws each, rich
  past use: nothing it does not lean to, no trap by one that lays none, nothing with no button,
  no more than one over what it keeps).
- `shared/src/bots/black/tests/stall.rs` (5): `one_with_amethyst_to_spare_thinks_again_in_its_own_time`,
  `what_is_kept_for_the_sword_bites_less_with_amethyst_about`,
  `one_that_can_pay_goes_to_the_stall_from_further_off`,
  `as_it_grows_rich_it_keeps_a_button_for_the_stall`, and the checker's
  `nothing_is_gone_to_the_stall_for_with_no_button_for_it` (the never, 48 throws).
- `server/src/arena/tests/lane_purse.rs` (2, a computer's seat in a real `Game` on both maps):
  `flow::sapphire_from_a_kill_is_spent_before_long_several_things_at_a_visit` (12 sapphire
  handed over as a kill's are, by `hand_spoils`: some of it spent within two minutes in 9 or
  more of ten seeds, and two or more things bought at one stay in 7 or more; **it passes with
  all ten switches off too**, the bot standing on its own island by its stands, and so does
  it stood out on the middle with a bridge home, nobody about: it shows no more than that
  nothing is broken. What the lane changes is shown by `purse`'s unit tests and the whole
  games' counts),
  `flow::a_bot_with_amethyst_goes_and_buys_at_the_stall` (since later on 2026-12-15, the stall paid in skulls, `a_bot_with_what_the_stall_takes_goes_and_buys_there`; on the stall's land, up to 30 m from
  it, with ten amethyst: bought there within the test's time in 6 or more of ten seeds on each
  map).
- One bar of a test there was changed: `bots::black::tests::a_wish_is_of_the_games_four_and_thrown_each_life`,
  three buttons at the most where it was two, and of 960 lives nothing wished in 20 to 319
  where it was 100 or more, two things in 100 or more where it was 12, and three in 12 or more
  (new). `black_offers` takes the bot as `&mut` (its three calls in that file changed with it).
- Passing: roundtown_net 530 (521, these eight and the checker's one); roundtown_server 316 (314 and these two)
  and the one that fails on the base too, the summons lane's
  `black_bots::a_bot_throws_its_graveyard_at_whoever_is_at_its_anchor_and_not_with_nobody_there`.
  No warnings.

## Switches, all on

`shared/src/bots/purse.rs`: `SPENDS_WHAT_IT_HOLDS` (the urge), `BUYS_ON_AT_THE_STAND`
(what the stand it is at sells first), `SPARE_AMETHYST_ON_BUTTONS` (one more, and one kind
more, with amethyst to spare). `shared/src/bots/black/stall.rs`: `WISHES_MORE` (the wish and
what is kept for the sword, `SAVES`), `THINKS_AGAIN`, `KEEPS_LESS_WITH_PLENTY`, `FROM_FURTHER`,
`HOLDS_FOR_THE_STALL` (the reserve from the red stand), `RICHER_KEEPS` (a button kept as it
grows rich), `BY_A_JUMP`. Each off gives back what was before it; all ten off, the base's
games exactly.

## Calls that were mine

Every number of this file's rules, Hajun having said what he wanted and not how much. And:
an urge that grows over a patience thrown each time rather than a purse that sends a bot at
once (his rule, nothing definite); the urge never over 0.87, so under defending, guarding and
running for its life, and a quarter of it within 10 m of a fight; the stand's own wares first
at a stand, and staying scored a little more there; spare amethyst onto potions, dynamite and
traps a bot already carries or leans to from a sixth, not anything; the stall's price kept from
the red stand but for the Aura Sword and the Bridge Builder (the sword the stall waits for, and
the builder's bridges are what upgrades come by: kept from it, the team's upgrades fell on Mars);
in most lives, not all; the stall within reach with one jump as a bot's own stands are (the
walker crosses one gap at a time); less kept for the sword (it stays at 100% and 113% of the
base); the stall's pull from far off trimmed back after it kept the bots from their own
stands (urge 0.35 and a metre a 600th had 11 to 14 things there a game on Mars, and the
team's upgrades fewer on both maps); the four buyers on the town's map left unmet rather than
bought by sending those that keep their islands off them.

## Not done, and known problems

- **A hunting bot under a speed potion jumps into the void by the stone steps** (found here,
  not of this lane): on the town's map, in the server's
  `the_computer_s_players_play_whole_games_sensibly`, seed 4 at 584 s with the dice of
  `b1064cb` (it passes on the last commit), seat 1, hunting, ran along the path at a speed
  potion's pace (some 14 m/s), jumped off its inner edge at (12.9, 25.3) toward the island in the
  void, and came down at (7.7, 12.3), 14.5 m out, just past the step on that diagonal's narrow
  outer point, into the void ("walked off"). The jump judged for a run's pace and taken at a
  potion's, I think (`Nav::crossing`, `reach_of_a_jump`): not looked into further. Any lane's
  dice can bring it back into that test.
- **Got nowhere** (`RT_STALLS=1`): on the last commit, on the town's map, bodies on planks
  by a bridge's mouth ((-1.3, 114.2), seed 121; (0.6, 72.3), 140; (-0.2, -74.7), 151), by the
  benches and planters on the path ((-33.5, -28.3), 132; (21.1, -28.5), 172, under a raid and
  then on its way to the stall), and on a team's island ((115.5, 0.6), 188); on Mars one, on a
  plank by the dome's floor ((-11.1, -11.3), 166). Other runs had a plank row with a cell
  missing (town seed 137 at 687 s on `4c9ecb8`, (0.75, -112)) and bodies by the rocks of
  Mars's landings ((+-17.6, 0)). The base has the same kinds (its two on Mars: by a rock's
  landing and on a team's island). More going to and fro between the middle and the stands is
  more of them; the walker's and the bridges' to look at, not this lane's.
- `Nav::connected` has no jumps in it: on the town's map the island in the void is a jump
  from its steps and each step a jump from the next, so a bot on the path can reach the stall
  only by a bridge to the island or to a step (one jump, `BY_A_JUMP`). Two jumps would need the
  walker to plan them.
- Mars's "a bit more" is not a rule of its own: the same rules buy there twice what they buy
  on the town's map (11.2 to 7.4 a game).
- The tally puts every seat in the lowest band of play (`competence` 0 for every bot in
  `many_games_of_bots`): the "by level" line says nothing.
- Not seen in a watched game, not on a phone, not against people; the server not deployed.
