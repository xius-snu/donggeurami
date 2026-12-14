# The computer's players: the Ground Slam, the Sleep Dart and the Giant Potion used as Hajun says (lane `fight`, 2026-12-14)

Hajun, 2026-12-14, of when the computer's players use three of the Black Market's things:

> - for ground slam: use to engage in a fight, or to engage in a raid, or use like a bait like
>   run away and then turn back and then use it at the chaser and kill them, or use it when there
>   is multiple ppl fighting.
> - for sleep dart: use it to sleep the defender when raiding so that u can break the anchor, or
>   use it when someone is chasing u and ur low hp, or use it when its 1v2 so u sleep one and
>   just focus on one.
> - for giant potion: use it both defensively and offensively, when ur defending ur anchor from
>   an invader, or when ur trying to defend ur position near the center of the map to horde ur
>   amethyst gens or right before u engage in a raid, safe enough time and distance before
>   engaging so u can drink it safely.

And his standing rule for them: "if some thing becomes a definite if-then, then its not a real
human, but a program."

Where it is: the three decisions where they were, in `shared/src/bots/black.rs`
(`Squad::slam`, `Squad::dart`, `Squad::giant`, and the Giant Potion's arm of `mind_black`);
everything this lane added to them in `shared/src/bots/black/fight.rs` (why each use was made,
`Why`, counted in `Counts`; what a bot keeps in mind for it, `State`; the switches and numbers;
the cases as functions: `slam_one`, `slam_sure`, `slam_not_theirs`, `turned_on`,
`dart_for_anchor`, `one_of_two`, `darted`, `mind_darted`, `giant_case`, `nearest_at_hand`,
`fight_stays`, `fight_offers`); the unit tests in `shared/src/bots/black/tests/fight.rs`; the
tally of whole games and the whole-flow tests in `server/src/arena/tests/lane_fight.rs`. Nothing
that is sent changed (protocol 36 still); nothing new on `View`, `Seen`, `Order` or `Use`, so the
device's `drive_bots` has nothing to do for it.

As everything of the Black Market's is, each case is a rate thrown against every frame
(`black_dice`), leaned by who the bot is (its temper: boldness, how much of a fighter, wits,
zeal) and how well it plays (`competence`, and `slip` for a poor player's mistakes), and each
line between "near" and "far" is a bot's own, thrown once a life (`fight::Numbers`, beside the
`Nerves` the first session had).

## What now happens

### The Ground Slam (`Squad::slam`, `Squad::slam_one`)

Whom a slam would catch is counted by where each of them **will be** as it comes down, not
where they stood as it left the ground (`SLAM_WHERE_THEY_WILL_BE`), and it is aimed three
quarters of the way to where the one it goes at will be (`AIM_LEAD`). Only someone up on a Leap
Potion counts as out of its way in the air, as the slam's own rule has it ("A plain jump saves
nobody", `ALOFT_ONLY_ON_A_LEAP`): before, any hop did, and a third of all slams were counted
"at someone aloft", a slip's rate. Ground more than a slam's height under or over where it
comes down catches nobody.

One person where it would come down is one of four cases, the first that fits:

1. **A bait** (`SLAM_AS_A_BAIT`): getting away, with them after it (within 10 m and not going
   off): it turns and slams them, readier the better a fighter or the better it reads a game,
   the more of its own health it has left and the more hurt they are. With anyone else of
   another team up within 12 m, or with less than its own 10% to 20% of its health, only as a
   poor player's slip. Then it **stays in the fight**: for 5 to 10 s after it comes down (thrown, longer for
   the bold) the slow layer offers it the fight over getting away (`fight_stays`, the one line
   in `Squad::think`), and while they lie flat they are its prey and it stays over them
   (`turned_on`: `bot.prey`, `bot.downed`). Its own health low enough still sends it off
   (`think` has `stays` only above 12%).
2. **A raid** (`SLAM_ON_A_RAID`): on a raid, near or on the island it raids, onto whoever
   stands on it or within 8 m of its anchor; the bolder and the keener on a fight or on the
   anchor, the readier, and readier with its teammate by.
3. **Engaging** (`SLAM_ENGAGES`): going at them (its foe, or the nearest while it defends,
   guards or hunts), from further than a punch: the opener, by how much of a fighter it is and
   how bold, not a fighter's alone.
4. Otherwise one alone as the first session had it: now and then, a fighter's.

Two or more where it would come down (**with several fighting**) is readier than before, the
better it reads a game, and more so on a raid or at its own anchor.

Before the throw a good player waits until it can count on finding them there: the rate is
cut by how fast they go and how much they turn in the slam's flight (`slam_sure`,
`SLAM_WHEN_SURE`), the more for a better player; and one its teammate is finishing (less health
than the bot would finish, its teammate on them) is left be but as a slip
(`slam_not_theirs`). Hurt itself, it goes in among them only as a slip, as before (but for a
bait). Never onto a bridge that is coming down or nothing at all, nor from a trap (as before).

### The Sleep Dart (`Squad::dart`)

1. **The defender, on a raid for the anchor** (`DART_THE_DEFENDER`): on their island there for
   the anchor itself, or on its way in within its own 5 to 11 m of their shore with anchors fair
   game to it
   (`dart_for_anchor`), at whoever stands by the anchor, the more readily the better it reads a
   game. Whoever it darts it leaves asleep until the sleep is out (`darted`, `Mind::spares`),
   and, darted on its way in, it is **there for their anchor as it comes ashore** whatever else
   it would have gone for, while they sleep, unless a teammate of its own is at the anchor (one
   at an anchor at a time, as ever) or the anchor is broken; a poor player now and then forgets
   (`DART_THEN_THE_ANCHOR`, `mind_darted`, called from `mind_others`).
2. **Chased and hurt**: getting away, at whoever is after it within 12 m (readier if they are
   truly after it); and hurt (under its own "shy" and a little) with one after it within 9 m
   (6 before, and with nobody needing to be after it).
3. **One against two** (`DART_ONE_OF_TWO`): exactly two of another team up and near (its own
   number, 6 to 11 m), its teammate not, and it not getting away: it darts the one it is not
   fighting (fighting neither, the healthier), leaves them asleep until the sleep is nearly out
   (0.4 to 1.6 s before, thrown), and fights the other; the slow layer keeps it in that fight
   (`fight_stays`); once the other is dead, flat or gone it no longer spares the sleeper.

The first session's other darts stay as they were (at whoever stands by the pad it raids for,
at its own anchor, on its teammate, a sneak's at whoever it fights, laying a bridge or
carrying a lot).

### The Giant Potion (`Squad::giant`, `Squad::giant_case`)

Drunk only with room to drink (everyone of another team further off than its own number, 7
to 12 m, or further than it would drink at anyway and not coming at it), never getting away:

1. **At home against an invader** (`GIANT_AT_HOME`): on its island or within 22 m of its
   anchor, someone of another team on its island or within 10 m of the anchor who is there to
   stay (standing, or coming toward the anchor or toward it, not passing over or on their way
   off), and someone it can get at within its own 10 to 14 m.
2. **Holding the middle's amethyst** (`GIANT_BY_THE_MIDDLE`): within its own "near" and 8 m of
   one of the middle's amethyst pads (on the town's map the four round the void and the one on
   the island in it; on Mars the one under the dome), whatever it is about there but passing
   on a raid or laying a bridge, with someone it can get at by the pad or coming at it.
3. **Right before a raid** (`GIANT_BEFORE_A_RAID`): on its way in, so soon before it comes
   ashore (3 to 6.5 s, its own) that its ten seconds are mostly spent on their island, worked
   out at half pace for the drink and four fifths as a giant; so never from its own end of a
   long bridge.

And as the first session had it, going into a fight with whoever it goes at at the right
distance, now only for someone it can get at on foot (`GIANT_FOR_WHOM_IT_CAN_REACH`), and
readier (3.2, from 2.2); seeing someone off its island from a Defend or a Guard, as readily as
against an invader, and counted as against an invader (`Why::Invaded`), passing over or not:
so the tally's "invaded" is the first case and this one together (the check of 2026-12-14
found that taking the first case out leaves the whole-flow test of it passing, 7 and 9 of
12, on this one alone). With nobody about, a slip, a fiftieth as often as before
(`GIANT_SELDOM_ALONE`). A drink a blow spilt may be tried again once the drink would have been
drunk, not ten seconds later (`GIANT_AGAIN_SOON`).

**A giant goes at someone** (`GIANT_GOES_AT_THEM`, `fight_offers`): while it is a giant the
slow layer offers it the fight with whoever of another team is within its own reach on its own
ground (17 to 23 m, thrown a life, `GIANT_REACH`) while it has more than its
own 35% to 65% of its health (`GIANT_HALE`), over whatever else it was about, at home too, but
on a raid (where it goes at what it came for) or getting away.

## Switches (`shared/src/bots/black/fight.rs`), all on

`SLAM_ENGAGES`, `SLAM_ON_A_RAID`, `SLAM_AS_A_BAIT`, `SLAM_WHEN_SURE`,
`SLAM_WHERE_THEY_WILL_BE`, `ALOFT_ONLY_ON_A_LEAP`, `DART_THE_DEFENDER`,
`DART_THEN_THE_ANCHOR`, `DART_ONE_OF_TWO`, `GIANT_AT_HOME`, `GIANT_BY_THE_MIDDLE`,
`GIANT_BEFORE_A_RAID`, `GIANT_GOES_AT_THEM`, `GIANT_FOR_WHOM_IT_CAN_REACH`,
`GIANT_AGAIN_SOON`, `GIANT_SELDOM_ALONE`. Each off puts back what the first session had.

## Every number, and whose

All mine; Hajun gave the cases, not numbers.

| | |
|---|---|
| a bait's rate / all but dead / the fight stayed in | 9.0 a second before temper; under 10% to 20% of its health, thrown a life, lower the bolder (15% for all until the check); 5 to 10 s after it comes down |
| a raid's / engaging / the first session's one alone / two and more | 2.2 / 0.9 / 0.25 / 5.0 a second before temper (0.35 and 1.6 before) |
| how sure a slam must be | `WEAVE` 0.7 of the way they go in the flight, more with their turning; the cut raised to 0.6 + 0.9 × competence |
| where it aims | `AIM_LEAD` 0.75 of the way to where they will be (half way was tried: whoever ran fast was foreseen out of the ring and never slammed) |
| a defender's dart / on its way in | 2.0 a second before wits; within 5 to 11 m of their shore, thrown a life (`DEFENDER_FROM`; 8 m for all until the check) |
| one against two | both within 6 to 11 m (thrown a life); 2.4 a second before wits and fight; spared until 0.4 to 1.6 s before the sleep is out |
| chased and hurt | within 9 m (6 before) and after it |
| room to drink | 7 to 12 m (thrown a life) |
| an invader | within 10 to 14 m, thrown a life (`INVADER_NEAR`; 12 m for all until the check), 2.4 a second before boldness and wits (`INVADED`) |
| holding the middle | its "near" 6 to 11 m and 8 more, someone coming within 12 to 20 m; pads within 0.6 of `middle_radius`; 6.0 a second |
| before a raid | 3 to 6.5 s before ashore (`LEAD`), 3.0 a second |
| going into a fight | 3.2 a second (2.2 before) |
| a giant goes at | whoever is within its own reach, 17 to 23 m thrown a life, further the more of a fighter (`GIANT_REACH`; 20 m for all until the check), and 3 m of its height, on its own ground, while it has more than 35% to 65% of its health, thrown a life (`GIANT_HALE`; half for all until the check) |
| a spilt drink tried again | 0.25 to 0.75 s after the drink's 1.6 s, thrown each time (`GIANT_AGAIN`; 0.5 s every time until the check) |

## Measured

Whole games of the computer's players alone on the server (`cargo test -p roundtown_server
many_games_of_bots -- --ignored --nocapture`, `RT_MAP=town|mars`), the base (`9f9b78a`, the
tally alone on the lane's base `d05fc3d`) against the last round (`3631cba`). The tally's lines
begin `fight:`; every run's whole log is kept in `RoundTown-wt/scratch-fight/runs/`
(`before-*`, `v1-*` to `v7-*`).

**Gift games** (40 a map, the three always held:
`RT_GAMES=40 RT_ARENA_STOCK=slam,dart,giant,grip RT_BOT_GIFT=slam:2,dart:3,giant:1`):

| | town, base | town, now | Mars, base | Mars, now |
|---|---|---|---|---|
| over at | 674 s | 535 s | 755 s | 627 s |
| slams asked for | 271 | 710 | 496 | 1,219 |
| by case: engage / raid / bait / crowd | 56 / 5 / 0 / 4% | 45 / 40 / 8 / 6% | 53 / 2 / 0 / 10% | 55 / 21 / 5 / 17% |
| at someone "aloft" (a hop counted as out of the way) | 34% | 0% | 31% | 0% |
| come down laying a player flat (anything flat) | 66% (70%) | 79% (84%) | 71% (74%) | 77% (81%) |
| a bait: within 5 s the chaser dead / the slammer dead | none | 32 / 20 | none | 21 / 27 |
| darts by case: defender / chased / one of two | 4 / 30 / 0% | 12 / 25 / 7% | 2 / 29 / 0% | 7 / 27 / 11% |
| a defender put to sleep: their anchor hit while they slept | 22 of 40 | 65 of 91 (71%) | 18 of 37 | 67 of 93 (72%) |
| giants asked for by case: invaded / hold / before a raid | (no such cases) | 16 / 4 / 23% | (no such cases) | 8 / 29 / 13% |
| giants that landed no blow on anyone or anything | 53% | 21% | 43% | 23% |

(The rest of each thing's uses are the cases the first session had: a slam across a hole; a
dart at a pad's defender, at its own anchor, on its teammate, a sneak's, getting away with a
bridge or a load; a giant going into a fight, 55% and 49% of those asked for, 43% and 39% of
those drunk, hurt, alone.)

The rounds between (each a commit, measured on both maps): the bait kept or lost the 5 s race
by a few either way on Mars (41 to 24, 35 to 27, 21 to 27 in the last three rounds) and won it
on the town's map each time (7 to 6, 20 to 17, 32 to 20); giants with no blow 19% to 25%; a
slam laid a player flat 77% to 80% in every round from the third.

**Plain games** (100 a map, as the game is):

| | town, base | town, now | Mars, base | Mars, now |
|---|---|---|---|---|
| over at (a tenth either way of the base) | 743 s | 731 s | 811 s | 812 s |
| got nowhere, a game (0.05 at most) | 0.02 | 0.01 | 0.02 | 0.03 |
| held fast / walked off an edge (0.00 / 0.02) | 0.00 / 0.01 | 0.00 / 0.00 | 0.00 / 0.01 | 0.00 / 0.00 |
| drawn | 0 | 0 | 0 | 0 |
| Ground Slam used in the games it was come by in (3/4) | 20 of 32 | 28 of 31 | 27 of 38 | 27 of 36 |
| Sleep Dart | 19 of 24 | 21 of 28 | 27 of 36 | 33 of 41 |
| Giant Potion | 13 of 21 | 18 of 23 | 20 of 37 | 30 of 38 |
| a slam laid a player flat | 61% | 79% | 62% | 68% |
| giants with no blow | 6 of 16 | 1 of 20 | 16 of 37 | 6 of 63 |
| darts at a defender / their anchor hit while they slept | 0 / 0 | 4 / 3 | 2 / 3 | 11 / 7 |

**Whole-flow tests** (`server/src/arena/tests/lane_fight.rs`, a computer's seat in a real
`Game`, 12 seeds a map): a bot getting away at a fifth of its health, someone running after it
5 m behind, turns and slams them in 10 of 12 on each map, after 0.6 to 5.7 s, and the chaser is
flat 0.2 s after it comes down, the bot does not go back to getting away and hits them within
4 s; a bot at home with someone walking onto its island toward its anchor puts the potion to
its mouth in 7 and 8 of 12, 0.4 to 0.8 s after, with them more than 4 m off, and never with them
already on it; in whole games of the computer's players given three darts every so often, of
22 and 21 darts at a defender 19 and 16 slept, and their anchor was hit while they slept 12 and
13 times (the thrower at it 17 and 16 times).

## Checked

- `cargo test -p roundtown_net` in the worktree: 535 pass, 17 ignored (521 on the base: 14
  new, in `bots::black::tests::fight`).
- `cargo test -p roundtown_server` in the worktree: 317 pass, 14 ignored, and one fails,
  `arena::tests::black_bots::a_bot_throws_its_graveyard_at_whoever_is_at_its_anchor_and_not_with_nobody_there`,
  as it does on the base (the `summons` lane's).
- The unit tests (`shared/src/bots/black/tests/fight.rs`): each case's spread, its good sense
  (a fighter against a keeper, the bold against the wary, a Grandmaster's slips against a
  Bronze's), and the nevers over every kind and several seeds: never a slam onto the void or
  where it would not stand; never a dart at someone lying down; never a potion with them on
  it, nor for someone across the void, nor one passing across its island counted an invader;
  a slam onto one its teammate
  is finishing only as a slip; a defender darted on the way in, then their anchor, and not
  with a teammate at it nor long after.
- The whole-flow tests above, and the whole games, 40 and 100 a map, every round.

## Not checked

- Anything in the game itself: the game crate was not built in this lane, no desktop run, no
  phone, no server but the tests' own; nothing of it against people, all of it the computer's
  players against each other and against the whole-flow tests' standing people.
- That a slam never comes down on planks that are coming down: `Squad::slam`'s `lands` asks
  `Nav::stays_at`, unchanged from the base, and no test of the base's or of this lane's puts a
  doomed bridge under one (the check of 2026-12-14).

## Calls that were mine

Every number (the table above). And:

- A bait is only "sound" with nobody else of another team up within 12 m and the bot over its
  own 10% to 20% of its health (15% for all until the check); otherwise a slip.
- The fight after a bait lasts 5 to 10 s after it comes down, and the slow layer's way of
  keeping it there is one line in `Squad::think` (`stays`), not a new goal.
- A slam is counted by where everyone will be as it comes down, and aimed three quarters of the
  way there; only someone on a Leap Potion is "aloft".
- A good player waits to be sure of a slam, by the target's pace and turning, and leaves one its
  teammate is finishing.
- A defender is darted only by a bot there for the anchor itself or all but ashore, and a bot
  that darted one on its way in is there for the anchor as it comes ashore (a poor player now and
  then forgets).
- "Low hp" for the chased dart is the bot's own "shy" and a little (as the first session had
  it); "near" for one against two 6 to 11 m.
- "Near the center": the middle's amethyst pads only, those within 0.6 of the middle's reach
  (on Mars the dome's alone, not the landings'), and "holding" it is standing within its own
  near and 8 m, whatever it is about there.
- "Safe enough time and distance before engaging": everyone further off than 7 to 12 m or not
  coming at it, and before a raid 3 to 6.5 s before ashore.
- An invader is someone there to stay, within the bot's own 10 to 14 m (12 for all until the
  check), whom the bot can get at on foot.
- A giant goes after whoever is within its own 17 to 23 m (20 for all until the check); the
  going-in drink readier (3.2, from 2.2); the slip of drinking alone a fiftieth as often; a
  spilt drink tried again 0.25 to 0.75 s after the drink, thrown each time (half a second
  every time until the check).

## The check of 2026-12-14

Another session checked the lane (`specs/1214/90-checker.md`), not taking the builder's word:

- **Every run of the last round came out the same, to the line**, both suites and all four
  whole-game measures of `36d007a` run again.
- **Mended, Hajun's rule** ("if some thing becomes a definite if-then, then its not a real
  human, but a program"): every giant went at anyone within 20 m while over half its health,
  offered over everything else; and the lines that decide three of his cases were one number
  for every bot (an invader 12 m, a defender darted from 8 m out, a bait sound over 15%), as was
  the half second before a spilt drink. Each is now the bot's own, thrown a life about the
  builder's number (`fight::Numbers`), the retry thrown each time (`9def728`, `5b9d2d4`). Fixed
  lines are left that only gate a rate, thrown every frame: `after_it`'s 10 m, `fight_stays`'
  14 m, the bait's 12 m, home's 22 m and 10 m, `staying`'s 2 m/s.
- **Mended, a test**: `a_giant_is_drunk_at_home_against_an_invader` stood round the map's very
  middle, 7 m from the middle's amethyst pad, where the holding case took the drinks it said
  were never made at one passing over: on the bot's own island 22 of 40 drank at one going
  across, by the first session's going-in case (counted `Invaded` for a Defend or a Guard).
  It now stands on the island and says only what `giant_case` itself holds: one going across is
  never an invader (0 of 40), one coming at the anchor is (36 or more of 40).
- **Weak, not mended**: the whole-flow test of the potion at home passes with the at-home case
  taken out (7 and 9 of 12), on that going-in case alone, which is counted `Invaded` too; so is
  the tally's "invaded". Taking the bait out fails its tests, and so does leaving the defender
  unspared.
- **Measured after the mends** (`scratch-fight/check/final-*`): gift games, slams flat 77% and
  81%, the bait's race 21 to 16 (town) and 28 to 28 (Mars), a defender's anchor hit while they
  slept 62 of 106 and 72 of 97, giants with no blow 22% and 21%, holding the middle 5% (4.7) of
  potions asked for on the town's map; plain games, 200 a map (seeds 100 to 299), used where
  come by: town slam 47 of 59, dart 44 of 53, giant 31 of 39; Mars 55 of 70, 67 of 80, 51 of 64;
  giants with no blow 10 of 43 and 16 of 109. The lane as built, on seeds 200 to 299: town
  17 of 22, 20 of 27, 16 of 20; Mars 33 of 37, 39 of 42, 24 of 30: a hundred games a map leaves
  each of these a few either side of three quarters, whatever the code.
- **Seen told as they happened** (`RT_FIGHT_SHOW=1`): the bait turns once the chaser is 5 m
  behind it in the open; a thrower comes to the anchor 0 to 0.7 s after a defender sleeps, but
  in about half the stories it is 7 m or more from it, after the pad, as the sleep runs out,
  having hit it: whether a teammate of its own had come to the anchor, or it forgot, those
  lines do not say.

## Known problems, and what is undone

- **A slam lays a player flat 77% to 80% of the time, not nine in ten** (anything flat 81% to
  84%; plain 68% to 79%). Most misses are the one it went at a step or two out of the ring as it
  comes down (36 and 104 of the misses of the last round's engaging slams on the two maps), or
  dead before it lands (18 and 33). Waiting surer (`slam_sure`) and leaving those a teammate is
  finishing moved it a point or two; aiming half way, tried, stopped every slam at anyone
  running. What would help is knowing who is being hit by someone else in the flight (and so
  knocked out of it), which the brain does not track.
- **Giants with no blow are 21% and 23% in gift games, not under a fifth** (5% and 10% in
  plain games, from 38% and 43%). Most are drunk going into a fight or holding the middle
  (90 and 131, 9 and 185 in the last round), where whoever it was for kept away; the
  computer's players keep away from a giant by who they are (`black::mind_giant`), which is not
  this lane's.
- **The bait's 5 s race on Mars** went the chaser's way in two rounds and the bot's in the last
  (21 to 27): it turns on someone who has the better of it as often as not on Mars, where it
  is run down on the narrow landings.
- **Holding the middle is 4% of the potions asked for on the town's map** (6% of those drunk),
  under the 5% bar by the one count and over it by the other; 29% on Mars, where the dome's
  pad is fought over.
- The tally counts a giant's blow on an anchor or a sentry by its being within 4 m or 3.5 m of
  one that lost health that frame.

## For whoever merges

- Edits outside this lane's own functions: `shared/src/bots.rs`, one line in `Squad::think`
  (`stays` also when `fight_stays`); `shared/src/bots/black.rs`, one call at the top of
  `mind_others` (`self.mind_darted(bot, view)`) and the Giant Potion's arm of `mind_black` (a
  spilt drink tried again sooner, `GIANT_AGAIN_SOON`, how much sooner a throw of
  `black_dice` since the check, `fight::GIANT_AGAIN`); `shared/src/bots/black/tests.rs`, the
  first session's `a_giant_potion_is_drunk_going_in_and_not_alone` moved its scene off the
  bot's own island and away from the very middle's pad (there it is now the invaded or the
  holding case), its bars as they were.
- `fight_offers` is called where the first session's hook already called it; nothing new in
  `View`, `Seen`, `Order` or `Use`, so `drive_bots` on the device needs nothing.
- Whole games print `fight:` lines (`Told` in `lane_fight.rs`, folded into `many_games_of_bots`
  by the hook already there).
