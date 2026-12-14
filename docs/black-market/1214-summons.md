# The computer's players: the EMP, the Graveyard, the Knight and the Life Grip used as Hajun says (lane `summons`, 2026-12-14)

> **Since 2026-12-15 the Life Grip is the Lifeline**, which carries whoever uses it to their
> teammate after a potion's wait (Hajun's; `grip.md`, at its top). The computer's players'
> three cases for it below are played the other way round since then, the bot the one that
> goes, with four more beside them (`Squad::lifeline`, `summons::LIFELINE_*`); what this file
> says of `Squad::grip`, its switches and its numbers is as it was until then, kept for
> `grip::LIFELINE` off, and its measurements are the Life Grip's.

Hajun, 2026-12-14, of when the computer's players use four of the Black Market's things:

> - for emp: use it before raiding someones base to disable their sentries/anchor lasers, or
>   where there is a lot of sentries anywhere on the map like more than 2, and u are
>   unavailable to break them directly cuz of another person in the area.
> - for graveyard: use it both defensively and offensively, defensively when someone raiding
>   ur base or they chasing u when ur low hp, or offensively when u raid a base u can summon it
>   at the center of their island, or even offensively just anywhere in the map when ur
>   fighting and ur mid to high hp.
> - for knight: use it both defensively and offensively, usually before u fight or during the
>   fight, not before u go to a sapphire island to just collect resource, use both in raids or
>   just normal pvp, or even defensively when someone raid u, but u should try to not waste it
>   once u activated it so engage in fight while its active, unless ur low hp.
> - for life grip: use it when ur in a fight and u want teammate support to fight the battle,
>   or use it when u are the only defender in ur base and there is an invader and u need help
>   to neutralize the enemy raider and ur in ur base, or use it offensively too to bring ur
>   teammate to go on the raid with u.

Where it is: the numbers, the switches, the helpers and the Knight's "not wasted" offer in
`shared/src/bots/black/summons.rs`; the four decisions where they were, in
`shared/src/bots/black.rs` (`Squad::emp`, `graveyard`, `knight`, `grip`, and `emp_pays`);
the unit tests in `shared/src/bots/black/tests/summons.rs`; the tally of whole games and the
whole-flow tests in `server/src/arena/tests/lane_summons.rs`. Nothing that is sent changed
(protocol 36 still); nothing new on `View`, `Seen`, `Order` or `Use`, so the device's
`drive_bots` has nothing to do for it.

As everything of the Black Market's is, each case is a rate thrown against every frame
(`black_dice`), leaned by who the bot is and how well it plays, and each line between "near"
and "far", "a lot" and "a few", "whole" and "hurt" is a number of the bot's own, thrown once a
life (`summons::Numbers`): one bot's "a lot of sentries" is another's "a few".

## What now happens

### The EMP (`Squad::emp`)

- **Before a raid** ("use it before raiding someones base to disable their sentries/anchor
  lasers"): on a raid, coming up to the island it raids, where it is going there (their
  anchor, or their pad on a raid for what lies on it) guarded by their anchor's laser or a
  sentry of theirs within the ring's reach of it, it presses from no further off than its
  ring and so much more as this bot leaves itself (5 to 22 m, thrown a life): the ring goes
  with it 8 s and what it reaches is off 13 s from the press, so it reaches them a moment
  later, before their laser's 10 m reaches it. And
  their blindness trap (mine, by the ring's own rule, which switches it off too): pressed
  short of their island, before it sets foot there.
- **Among a lot of sentries** ("where there is a lot of sentries anywhere on the map like more
  than 2, and u are unavailable to break them directly cuz of another person in the area"):
  as many sentries of other teams' as it counts "a lot" (2.2 to 3.4, thrown a life: three for
  about five bots in six, four for the rest; 2.4 to 3.6 until the checker's mend, which had
  half of them want four) within its ring or a few steps further, with someone of theirs within 16 m of it or of
  a sentry in its ring.
- What was there before stays, less ready: anything else of another team's in its ring (a
  sentry, a laser, a trap it saw, their blindness trap under it), at its old rate; but a
  sentry or two with nobody about, which it could break by hand, at 0.35 of it (0.45 before
  today), and a sentry or two with someone about, off a raid, at 0.5 (mine: not one of his
  two, and one more coming into the ring as it goes may make it his).
- **Never pressed again over its own ring** (mine): not while its own ring has more than 0.3
  to 2.5 s left (thrown a life), nor in the five seconds after it, while what it reached is
  off still (13 s from its last press, less that much). And what a ring of its teammate's
  reaches is not counted as something for its own.
- A bot holding an EMP is the readier to raid a team with something for its ring: 0.15 a
  thing up to three, by its wits (`emp_pays`; 0.07 before).

### The Graveyard (`Squad::graveyard`)

- **Its base raided** ("defensively when someone raiding ur base"): at whoever of another team
  is on its island's land or at its standing anchor, the one nearest the anchor: on them, or
  just past them on the same line where they are nearer than a throw comes down. The
  readiest (1.6 a second by its wits). Before, it went beside its own anchor, on its side.
- **Chased and hurt** ("or they chasing u when ur low hp"): between itself and whoever is after
  it within 9 m as it gets away (as before), and now too with someone on it within 9 m and
  its health under its "mid" (mine: someone on it is chasing it, whether or not it has turned
  to run yet); ahead of the raider case.
- **Raiding** ("offensively when u raid a base u can summon it at the center of their
  island"): on a raid, ashore or within 8 m of their island's edge: at whoever of theirs is by
  what it came for (their anchor, their pad, or the middle of their island) or within 9 m of
  it, or at that; with nobody there to see its zombies rise, only as a slip.
- **In a fight anywhere** ("anywhere in the map when ur fighting and ur mid to high hp"): at
  whoever it fights within 9 m, **only with as much of its health as it counts "mid"** (0.35
  to 0.55, thrown a life); 0.8 a second by how much it is one for a fight.
- Never where its ring has no ground for a zombie to rise on (as before).

### The Knight (`Squad::knight`, `Squad::summons_offers`)

- **On a raid**, as it comes up to their island, **only with someone of another team's within
  40 m that it can get at**; **going to a fight** (hunting, seeing someone off, someone within
  20 m: "usually before u fight"; 14 m before today) **or in one** (someone on it within 8 m,
  the less ready the nearer it is to its nerve, mine: a Knight is little use to one that is
  gone); **at home with a raider** (someone of another team's on its island's land
  within 20 m); **hurt**, someone within 6 m. Of the other teams, only whoever its Knight can
  get at counts (over ground and bridges, and within 2.5 m up or down, as a Knight goes for
  nobody else and sees 3 m up and down): someone across a hole is no fight for a Knight
  (mine). With nobody about and nothing to do, only as a slip, half as often
  as before.
- **Never on its way to a pad, a shop or a bridge to lay with nobody to fight** ("not before u go
  to a sapphire island to just collect resource"): the careful one's Knight "far from home,
  alone" is gone, and so is the slip on its way to its pad.
- **Not wasted** ("u should try to not waste it once u activated it so engage in fight while
  its active, unless ur low hp"): while its Knight lives and it is not hurt (over its nerve
  and a tenth), it goes after whoever of another team it sees and can get at within how far
  it would go (28 to 55 m, the bolder the further), over a pad, a shop or a bridge to lay and
  under getting away hurt (0.8 to 0.94 against the rest of `think`'s offers), not called off
  after a while as a hunt before the anchors are gone is. (A hunt barred already stays
  barred: lifting the bar too, as I first did, had bots at a bridge's broken end on the
  town's map try again and again, "got nowhere" 0.19 a game.)

### The Life Grip (`Squad::grip`)

- **To its fight** ("use it when ur in a fight and u want teammate support"): someone of
  another team within 8 m of it, its teammate whole (0.45 to 0.75 of their health, thrown a
  life) and further off than they would come of themselves (10 to 26 m).
- **Home to defend** ("when u are the only defender in ur base and there is an invader ... and
  ur in ur base"): it on its island's land, someone of another team's on it or at its
  anchor, its teammate away from the island; the readiest (2.0 a second by its wits).
- **To a raid** ("to bring ur teammate to go on the raid with u"): on a raid, ashore on their
  island, a moment after (0.3 to 4 s, thrown a life, and for 12 s from then), a teammate that
  is whole, away, and not seeing someone off at home.
- In none of the three a teammate in a fight of their own (someone within 10 m of them), at
  another team's standing anchor, lying down or held (mine: for a person as for one of the
  computer's, never pulled out of a fight they are in or away from an anchor they hit).
- Where they would come down among the other teams is a leaning for the three (each more of
  them there, the less ready, a wit the less again), and still a never for a teammate that
  is hurt. The saves of before stay as they were (falling, lying flat or held among them, on
  the road), and the never with no ground in front of it.

## Switches (`shared/src/bots/black/summons.rs`)

Each `true`; off, that case is as it was before today, or not there:
`EMP_BEFORE_A_RAID`, `EMP_AMONG_SENTRIES`, `GRAVEYARD_AT_RAIDERS`, `GRAVEYARD_WHOLE_IN_A_FIGHT`,
`KNIGHT_NOT_FOR_RESOURCES`, `KNIGHT_NOT_WASTED`, `GRIP_TO_ITS_FIGHT`, `GRIP_HOME`,
`GRIP_TO_A_RAID`.

## Every number, and whose

All mine, Hajun having said when and not how much:

| Number | Value | What |
|---|---|---|
| `EMP_LEAD` | 5 to 22 m | how much further than its ring it presses coming up to a raid |
| `EMP_MANY` | 2.2 to 3.4 (2.4 to 3.6 before the checker's mend) | "a lot" of sentries ("like more than 2") |
| `EMP_AREA` | 16 m | someone of theirs "in the area" |
| `EMP_BY_HAND` | 0.35 | a sentry or two, nobody about (0.45 that morning) |
| `EMP_A_FEW` | 0.5 | a sentry or two, someone about, off a raid |
| `EMP_AGAIN` | 0.3 to 2.5 s | its own ring left, under which it may press again |
| `EMP_KEEN` | 2.5, 3.0 a second | before a raid, among many sentries |
| `EMP_PAYS` | 0.15 a thing | readier to raid a team with something for the ring (0.07) |
| `GRAVEYARD_MID` | 0.35 to 0.55 | "mid to high hp" |
| `GRAVEYARD_KEEN` | 1.6, 1.0, 0.8 a second | base raided, raiding, in a fight |
| `KNIGHT_CHASE` | 28 to 55 m | how far a bot with its Knight out goes after someone |
| `KNIGHT_KEEN` | 0.8, 0.9, 0.8, 0.6 a second | on a raid, at home with a raider, going to a fight, in one |
| `GRIP_FAR` | 10 to 26 m | how far off its teammate is to be pulled to its fight |
| `GRIP_HALE` | 0.45 to 0.75 | how whole a teammate is to be pulled to a fight or a raid |
| `GRIP_RAID_AFTER`, `GRIP_RAID_FOR` | 0.3 to 4 s, 12 s | when after coming ashore |
| `GRIP_KEEN` | 0.8, 2.0, 1.6 a second | to its fight, home, to a raid |

## Measured

Whole games of the computer alone (`many_games_of_bots`, seeds 100 to 199, 100 a map), the
lane's own tally (`server/src/arena/tests/lane_summons.rs`, its lines begin `summons:`):
"before" is the base's brain with the tally alone (`cecfa40`), "after" the last commit's.
The logs are in `scratch-summons/` (`before-*.log`, `a5-*.log`; the gift games'
`beforegift-*`, `a5gift-*`).

| Plain games | town before | town after | Mars before | Mars after | bar |
|---|---|---|---|---|---|
| EMP used, of games it was come by in | 4 of 16 (25%) | 5 of 15 (33%) | 10 of 27 (37%) | 14 of 28 (50%) | half |
| rings that switched nothing off | 1 of 4 | 2 of 6 (both slips) | 2 of 14 | 2 of 18 (11%) | a quarter |
| Graveyard used | 8 of 14 (57%) | 5 of 11 (45%) | 11 of 21 (52%) | 12 of 17 (71%) | 7 in 10 |
| Life Grip used | 5 of 16 (31%) | 10 of 16 (62%) | 11 of 27 (41%) | 20 of 26 (77%) | 6 in 10 |
| Knight used | 20 of 20 | 23 of 24 | 23 of 28 (82%) | 21 of 28 (75%) | as before |
| Knights that landed no blow | 4 of 30 (13%) | 6 of 36 (17%) | 7 of 49 (14%) | 12 of 41 (29%) | 1 in 10 |
| owner within 15 m of another team, of the Knight's life | 21% | 29% | 37% | 55% | half |
| Knights called with nobody within 40 m | 12 of 30 | 0 of 36 | 9 of 49 | 0 of 41 | 1 in 10 |
| pulls with the pulled or the puller dead within 5 s | 0 of 6 | 5 of 16 (31%) | 3 of 17 (18%) | 9 of 40 (22%) | a quarter |
| over at, on average | 743 s | 748 s | 811 s | 805 s | a tenth |
| drawn | 0 | 0 | 0 | 0 | none |
| got nowhere, a game | 0.02 | **0.19** | 0.02 | 0.01 | 0.05 |
| held fast, a game | 0.00 | **0.01** | 0.00 | 0.00 | 0.00 |
| walked off an edge, a game | 0.01 | 0.01 | 0.01 | 0.00 | 0.02 |

Why each is what it is, as far as the tally says:

- **Most of all four are lost with their holder's death before a moment for them comes**: of
  the 26 EMPs come by on the town's map 20 went so, of the Graveyards 5 of 13, the Life Grips
  19 of 37; on Mars 38 of 58 EMPs. Of 15 raids set out on holding an EMP on the town's map, 10
  were on a team with something for its ring, and it was pressed on two of them. Pressing one
  otherwise would be against "use it before raiding someones base ... or where there is a lot
  of sentries": the town's EMP bar is not met, nor the town's Graveyard's (11 games; its "mid"
  keeps it in hand in a fight its thrower is losing, and since round three a thrower under its
  mid with someone on it throws it as one chased).
- **Knights that land no blow**: their owner was dead within 10 s of the call in only one of
  the six on the town's map and one of the twelve on Mars; three in four were called in a fight
  (someone of another team within 8 m that the Knight could walk to). So a Knight in a fight
  that ends at once, or whose fight goes on out of its sight (3 m up or down, 12 m) or its
  leash, lands nothing; the base's Knights "far from home, alone", gone by Hajun's word, had
  their minute to meet someone, and met them. Not met.
- **Got nowhere 0.19 on the town's map** is two games (seeds 135 and 188, 16 of the 19): in
  each, after 780 s, one of the computer's players hunting on the plank of a bridge that leaves
  its island on the axis is stopped at x = -111.15 (and +111.2), the plank's end at the island,
  no unit, no sentry within 6 m of it (looked at frame by frame in seed 135,
  `RT_PROBE`, taken out again), and turns between hunting and its shop, unable to step on. It
  is a place on the map, not one of the four; the games came to it because what they did
  differs from the base's. Mars, 0.01. Not mended here.

Gift games (`RT_ARENA_STOCK=emp,graveyard,knight,grip RT_BOT_GIFT=emp:1,graveyard:1,knight:1,
grip:1,sentry:1`, 40 a map), every case of his, as a share of that thing's uses:

| Gift games | town before | town after | Mars before | Mars after |
|---|---|---|---|---|
| EMP: before a raid / among many sentries | 38% / 0% | 39% / **1%** | 24% / 0% | 15% / 12% |
| EMP: rings that switched nothing off | 27% | 29% | 32% | 28% |
| Graveyard: base raided / chased and hurt / raiding / in a fight | 19 / 27 / 2 / 52% | 17 / 17 / 7 / 57% | 14 / 31 / 1 / 54% | 13 / 20 / **3** / 62% |
| Knight: on a raid / in a fight / home with a raider / hurt | 14 / 31 / 15 / 13% | 11 / 51 / 20 / 13% | 7 / 38 / 15 / 20% | 5 / 57 / 16 / 19% |
| Knight: "alone far from home" / with nobody within 40 m | 17% / 612 of 2264 | 0 / 95 of 1939 | 11% / 462 of 2811 | 0 / 96 of 2922 |
| Knight: owner within 15 m of another team | 19% | 32% | 28% | 42% |
| Life Grip: to its fight / home / to a raid | 0 / 0 / 0 | 58 / 7 / 7% | 0 / 0 / 0 | 61 / **3** / **2%** |
| Life Grip pulls, with a death within 5 s | 344, 15% | 1193, 19% | 604, 14% | 1797, 23% |

Under 5%: the EMP among many sentries on the town's map (where there are many, they stand at
someone's base, and the bot coming up to it has pressed already as one raiding), the
Graveyard on a raid on Mars, the Life Grip home and to a raid on Mars (raiders there go
together more, and a teammate near enough is not pulled). "Got nowhere" in the gift games:
0.20 a game on the town's map (0.30 before), 0.40 on Mars (0.17 before), with every one of
them carrying all four the whole game.

**The checker's run of 2026-12-14** (another session, the same seeds): the plain games of the
last commit again, digit for digit the same on both maps, before and after its mend of
`EMP_MANY` (2.4 to 3.6 had half the bots want four sentries; 2.2 to 3.4 now, three for about
five in six, Hajun's "like more than 2"); the gift games after it, twice on the town's map and
digit for digit the same (before the mend the tally put what two rings switched off down to
either by a hash map's order, and a few of the "for nothing" counts moved from run to run):
the EMP among many sentries 24 of 1,134 presses on the town's map (2%, 15 before the mend)
and 256 of 1,833 on Mars (14%, 229); every other line within a few uses of the table's. And 100
plain games on the town's map from seed 200: got nowhere 0.03 a game, three single stalls and
none at x = 111; the EMP used in 9 of 20 games, the Graveyard 16 of 17, the Knight 13 of 15,
the Life Grip 19 of 25; 4 of the 9 rings were slips, and for nothing.

## Checked

- `test -p roundtown_net`: 531 pass (521 on the base, and my ten), none fail, no warnings.
- `test -p roundtown_server`: 319 pass (the base's 314, the one that failed there,
  `black_bots::a_bot_throws_its_graveyard_at_whoever_is_at_its_anchor_and_not_with_nobody_there`,
  now 10 of 10 on both maps where it wants 6, and my four), none fail, no warnings.
- Unit tests (`shared/src/bots/black/tests/summons.rs`):
  `an_emp_is_pressed_coming_up_to_an_island_it_raids_with_their_laser_or_a_sentry`,
  `an_emp_is_pressed_among_many_sentries_with_someone_about_and_later_by_one_it_could_break`,
  `a_graveyard_is_thrown_in_a_fight_whole_and_not_as_one_hurt`,
  `a_graveyard_on_a_raid_goes_at_whoever_is_by_their_anchor`,
  `a_knight_is_never_called_on_the_way_for_resources` (every kind, every level, 20 seeds),
  `a_knight_is_called_at_home_with_a_raider_on_its_island`,
  `a_bot_with_its_knight_out_goes_after_whoever_it_sees`,
  `a_grip_pulls_a_whole_teammate_to_its_fight_and_none_from_a_fight_of_their_own`,
  `a_grip_brings_a_teammate_home_to_a_lone_defender`,
  `a_grip_brings_a_teammate_to_a_raid_as_it_comes_ashore`.
- Whole-flow tests, a computer's seat in a real game (`server/src/arena/tests/lane_summons.rs`):
  `a_bot_coming_up_to_an_island_it_raids_presses_its_emp_and_switches_off_their_laser_or_sentry`
  (every team with its laser and a sentry, every bot an EMP; the first such press in each of
  six games a map: their laser or sentry switched off by 6 of 6 on the town's map and 5 of 6
  on Mars, from 2.5 to 27 m off their anchor, four in six outside their laser's reach),
  `a_bot_calls_its_knight_at_a_raider_and_goes_at_them_with_it` (10 of 10 on each map, the
  owner within 3.5 m of the raider and the Knight's blow on them in 10 of 10),
  `a_bot_alone_at_home_with_a_raider_pulls_its_teammate_home` (10 of 10 on each map, put down
  at home in front of it), `a_bot_come_ashore_on_a_raid_pulls_its_teammate_onto_the_island_with_it`
  (six a map, each put down 1.5 m in front of where it pulled, on the island raided, alive).
- Two existing unit tests' bars moved to his cases (`shared/src/bots/black/tests.rs`):
  `a_graveyard_goes_by_the_anchor_or_between_it_and_its_chaser` wanted the ring within 3.5 m
  of its own anchor and now wants it on the raider (within the Graveyard's ring of them):
  "defensively when someone raiding ur base", at them; and
  `a_knight_is_called_for_a_raid_or_when_outnumbered`'s raid now has someone of theirs at
  home (with their island empty it is a minute of a Knight for nothing). Both pass.

## Not checked

- Nothing of the device: `drive_bots` has nothing new to carry out (no `View`, `Seen`, `Order`
  or `Use` changed), and the game crate was not built.
- Levels apart: the whole games are at the computer's own levels; nothing was measured level
  by level.
- With people: no person has played against any of it.

## Calls that were mine

Every number in the table above; that a Knight is called only for someone its Knight can
walk to and see; that an EMP is never pressed over its own ring or what its ring switched off,
and a teammate's ring counts; their blindness trap as something to press for before a raid;
"a few" sentries with someone about the less ready; a pull never for a teammate in a fight of
their own or at an anchor, the crowd where they would come down a leaning and still a never
for one that is hurt; a raider for the Graveyard being on its island's land or within 12 m of
its standing anchor, and "chased" anyone within 9 m with it under its mid; on a raid, at
whoever of theirs is by what it came for, or the middle of their island when it came for
people; a Knight's hunt not called off after a while, but a hunt barred for getting nowhere
left barred.
