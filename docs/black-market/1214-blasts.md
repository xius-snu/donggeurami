# Dynamite and the fireball, as the computer's players use them (2026-12-14, lane `blasts`)

Hajun, 2026-12-14, on the computer's players:

> "not black market but for dynamite: dont use it on tiny bridges, cuz its so wasteful,
> use it on longer bridges, especially bridges of other ppl's main island to the center
> island or the sapphire to player island bridges, but only when u see an enemy on that
> bridge: dont just use it even when noone is on the bridge."

> "for fireball: u can use it as engagement fight like now, but u could also use it
> defensively when ur low hp and someone is chasing u, and especially more if theyre
> chasing u on a bridge so u can fireball backwards at them so the bridge behind u breaks
> or u can also use it offensively when raiding a base, or use it at rc cars or multiple
> graveyard zombies."

All of it is the brain's, `shared/src/bots/blasts.rs` and `Squad::worth_blowing` and the
two blocks of `Squad::intend` in `shared/src/bots.rs`; nothing of the rules, the server or
the protocol changed (protocol 36 still). **Nobody has played it and it has not been
seen in a watched game**: checked by unit tests, whole-flow tests in a real `Game` and
whole games of the computer alone.

## What a bot does now

**A stick of dynamite** (`Squad::worth_blowing`, the dynamite block of `intend`):

- **Never at a bridge with nobody of another team out on it that the bot sees**
  (`ONLY_AT_SOMEONE`). The three errands that threw at nobody are turned off
  (`UNMANNED_STICKS`): going out to cut another team's way where it leaves the middle
  (`way_to_cut` and its offer in `think`), cutting a bridge come to the end of while
  looking about (`cut_off`), and burning the bridge home of the team whose anchor it is
  at (`burn_behind`). Until now nine sticks in ten went so.
- **Never at a bridge of fewer metres of planks than its own least**, every plank that
  would come down counted, the blast's and the fall's after (`LONG_BRIDGES_ONLY`). The
  least is thrown for each bot each life between 22 and 38 m, mostly about the middle, a
  little less for those who like to see people fall and for schemers, a little more for
  the careful (`LONG_ENOUGH`, `Squad::long_enough`): a stone step's 14 m, the 21.6 m in to
  the island in the void and a mended hole by nobody, a team's way to the middle (44 m on
  the town's map, 48 on Mars) by everyone.
- **His two kinds readier than any other**: another team's island to the middle (on Mars,
  to the landing before it), and a smaller island to another team's island. A bot that
  would throw does so by a throw, at about 0.85 at one of his two kinds and 0.35 at any
  other long bridge, a little more for those who like people to fall, for schemers and the
  better players (`READY`, `Squad::readiness`); its own island's bridge, with someone
  coming over it, at 0.55 of the odds it had (`OWN_ISLAND`). A bridge with an end out over
  the void, still being laid or holed, is the bridge it heads to be: the land ahead of
  that end, within 60 m, counts as where it comes ashore (`Going::lands_of`, `HEADS_FOR`).
  The old rule that kept a bot on a smaller island from any bridge off it now holds only
  where that bridge is its way home (`Going::strands`), or a bot there would never throw at
  his second kind.
- **It waits for whoever is on the bridge to be out on it**: not thrown while everyone of
  another team on it is within 2 to 6.5 m (thrown each look, a metre more for the best
  players) of where the bridge meets land, from where they step ashore and the stick is
  wasted (`WAITS_FOR_THEM`, `FAR_OUT`, `Squad::far_enough_out`).
- What never happened still never does: not the bridge it stands on, nor one its
  teammate stands on, nor stranding a person of its team.

**A fireball** (`Squad::fire_case`, the fireball block of `intend`): engaging as it was,
and four cases more, each a rate thrown every frame the bot is in it, so many a second
times how keen this bot is on it this life (`FIRE_RATES`, `Leanings`, thrown by its
competence, wits, schemes, pvp and boldness), and none within 1 to 2.5 s of its last
fireball (`FIRE_AGAIN`):

1. **Hurt and chased** (`FIRE_CHASED`): under its own share of health (its level's
   `retreat_below` and a little more, less for the bold), someone of another team coming
   at it at 2 m/s or more, 1.5 to 11 m off: back at them.
2. **Chased over a bridge** (`FIRE_BRIDGE`, the readiest): the same with whoever is after
   it out on the planks: back at them, the ball's hole (5 m round where it bursts, worked
   out as the game flies it, `Squad::burst_on`) between it and them.
3. **Raiding** (`FIRE_RAID`): on a raid within 10 m of the shore of the island raided, at
   whoever of that team is on their island, or at a sentry of theirs, 3 to 10.5 m off.
4. **An RC car** (`FIRE_CARS`): another team's, facing within 45 degrees of the bot or its
   teammate within 14 m, 2.5 to 11.5 m off: at where it will be.
5. **Graveyard zombies** (`FIRE_GHOULS`): another team's, the nearest that has another
   within 3.2 m of it.

Whatever the case, **never where the ball's hole would take a plank from under the bot or
its teammate** (`Squad::spares`), and **never the way home of either, unless the bot is
hurt badly (under 0.6 of its own share) and then by a throw**, bolder the likelier
(`Squad::parts_from_home`, worked out on a copy of the map with the hole in it).

## The switches

All in `shared/src/bots/blasts.rs`, each a `const` with its doc comment: `UNMANNED_STICKS`
(off), `ONLY_AT_SOMEONE`, `LONG_BRIDGES_ONLY`, `READIER_FOR_HIS_TWO` (with it the own
island's 0.55 and the smaller island's rule), `WAITS_FOR_THEM`, `FIRE_CHASED`,
`FIRE_BRIDGE`, `FIRE_RAID`, `FIRE_CARS`, `FIRE_GHOULS`. With all of them the other way
the brain plays as before (measured: no case but engaging thrown in 480 games, sticks as
before).

## Measured

Whole games of the computer alone (`many_games_of_bots`), run off copies of the test
binary. "Base" is the base brain (`d05fc3d` and the tally, `f74b1f0`), seeds 100 to 199;
"off" is this brain with every switch of the lane the other way and the lane's own tally,
seeds 100 to 199 and 200 to 299; "now" is `044d24e`, the same seeds. The tally is
`server/src/arena/tests/lane_blasts.rs`; a stick's bridge is judged by where everyone was
as the brain saw them, its kind by the land it comes ashore on or heads for.

Plain games, 100 a map each run:

| | base | off (100-199, 200-299) | now (100-199, 200-299) |
|---|---|---|---|
| town: over at | 743 s | 750, 770 | 708, 738 |
| town: got nowhere / held fast / walked off an edge | 0.02 / 0.00 / 0.01 | 0.03, 0.02 / 0 / 0.00, 0.01 | 0.02, 0.06 / 0 / 0.00, 0.00 |
| town: sticks thrown a game | 1.34 | 1.30, 1.50 | 0.16, 0.22 |
| town: at a bridge nobody of another team was on | 78 of 134 | 79 of 130, 86 of 150 | 0 of 16, 0 of 22 |
| town: at one under 22 m | 1 | 0, 2 | 0, 0 |
| town: of those bringing a bridge down, someone of another team fell with it | 12% | 13%, 15% | 38%, 27% (32% of the two) |
| town: of them, his two kinds | 88% (base's tally) | 88%, 89% | 62%, 73% (68%) |
| town: fireballs used a game | 2.20 | 2.50, 2.37 | 1.95, 2.63 (2.29) |
| Mars: over at | 811 s | 817, 789 | 793, 799 |
| Mars: got nowhere / held fast / walked off an edge | 0.02 / 0.00 / 0.01 | 0.01, 0.07 / 0 / 0, 0 | 0.08, 0.05 / 0 / 0, 0 |
| Mars: sticks thrown a game | 2.65 | 2.88, 2.55 | 0.31, 0.25 |
| Mars: at a bridge nobody of another team was on | 89 of 265 | 93 of 288, 80 of 255 | 0 of 31, 0 of 25 |
| Mars: at one under 22 m | 102 | 119, 102 | 0, 0 |
| Mars: someone of another team fell with it | 10% | 11%, 10% | 37%, 20% (29%) |
| Mars: his two kinds | 51% (base's tally) | 47%, 49% | 87%, 68% (78%) |
| Mars: fireballs used a game | 2.62 | 3.07, 2.59 | 2.83, 2.72 (2.78) |

Fireballs in plain games are thrown for the new cases rarely (in 400 games: 2 hurt and
chased, 5 over a bridge, 22 raiding, 4 at a car): a bot seldom still has one when it is
hurt and chased. The games given things (`RT_BOT_GIFT`, 40 a map) show them:

| | town, off / now | Mars, off / now |
|---|---|---|
| `dynamite:1,fireball:2`: sticks a game | 16.73 / 2.85 | 21.27 / 3.17 |
| someone of another team fell with it | 15% / 32% | 12% / 25% |
| his two kinds | 80% / 56% | 36% / 54% |
| fireballs: hurt and chased, over a bridge, raiding, at a car, at zombies | none / 272, 58, 81, 7, 4 | none / 405, 132, 38, 7, 2 |
| thrown back over a bridge: whoever it was at cut off or fallen; the thrower alive 10 s on | / 93%; 91% | / 82%; 92% |
| got nowhere a game | 0.75 / 3.20 | 0.75 / 0.47 |

With the Black Market's car and Graveyard sold and given
(`RT_ARENA_STOCK=rc,graveyard,knight,slam RT_BOT_GIFT=fireball:2,rc:1,graveyard:1`, 40 a
map, the brain of `d57461b`, whose fireball is this one's): at a car 947 and 760 times, at
zombies 638 and 898, units hurt by fireballs 2,675 and 3,900 (1,082 and 2,102 before).

## Checked, and not

- Unit tests (`shared/src/bots/tests/blasts.rs`, 11): never at a bridge nobody of another
  team is out on (every kind of player, eight seeds each, at home, ashore, unseen, its own
  team on it, unmanned); never at a short bridge, a middling one by some; the least's
  spread; his two kinds readier; a bridge still being laid or holed is what it heads to
  be; the wait; chased over a bridge, the ball's hole between and never under itself,
  not all at one moment; its way home kept unless badly hurt, then by a throw; chased on
  land; an RC car coming and not going; two zombies and not one; a raid's keepers and
  sentries, not off a raid.
- Whole-flow (`server/src/arena/tests/lane_blasts.rs`, 2): a hurt bot chased over a
  bridge in a real game, on both maps: thrown back and the bridge between holed and the
  chaser stopped in 6 or more of ten, at moments of their own, and never a plank from
  under itself, nor with its chaser close.
- Two old tests changed (`shared/src/bots.rs`): the stick at whoever comes over its own
  island's bridge, and the nevers of a stick, both moved from `bridged`'s 18 m bridge to
  one of 44 m (`blasts::bridged_apart`); the first now 2 to 12 throws of sixteen (6 to 15
  before), and never at the 18 m one; the second, the named case 30 to 40 of forty (40
  before), the unmanned 0 (40 before).
- Not: on a phone, a watched game, offline in the game crate (not built here), against a
  person.

## Calls that were mine

The 22 to 38 m (the integrator's proposal); 0.85 and 0.35 readiness; 0.55 for its own
island; a bridge's heading within 60 m; the smaller island's rule; the wait of 2 to 6.5 m
(3 to 9 first: sticks fell to 0.15 a game); the rates 1.5, 3, 1, 3, 1.5 a second and the
leanings; 1 to 2.5 s between fireballs of the cases; chasing at 2 m/s; a car within 45
degrees and 14 m; zombies within 3.2 m; raiding within 10 m of the shore; badly hurt as
0.6 of its own share; the begun count saturating.

## Known

- Sticks are used far less: 0.19 and 0.28 a game, from 1.4 and 2.7. Bots still buy them as
  before (`Persona::loadout`, not this lane's) and many die holding one.
- Fireballs on the town's map: 1.95 a game on seeds 100 to 199 against 2.20 of the base
  there, 2.29 over the 200; the games are 5% shorter, no bridge being cut with nobody on it.
- Got nowhere on Mars 0.08 and 0.05 (the same brain with the switches off 0.01 and 0.07).
  In the games given a stick each on the town's map 3.20 (0.75 off): one bot of seed 127
  stuck on a plank of its own laying for minutes (`Lay(Middle, Team(0))`), bridges no
  longer cut from under it; not looked into.
- The integrator's bar for the backward throw is met; the forward cases of raiding are
  hardly told apart from engaging.

## The checker's look (2026-12-14)

- The plain games of `044d24e`, seeds 100 to 199, run again: the same to the digit on
  both maps.
- Mended: a fireball at an RC car or at a Graveyard's zombies is rolled on the Black
  Market's own dice (`black_dice`), as everything about its things is (`7add224`). Plain
  games after it, seeds 100 to 199: the town's over at 709 s, got nowhere 0.02, sticks
  0.16 (none at a bridge nobody of another team was on, none under 22 m, 62% of his two
  kinds, 38% felling someone), fireballs 1.97; Mars over at 793 s, got nowhere 0.07, sticks
  0.31 (0, 0, 87%, 37%), fireballs 2.80; held fast, walked off an edge and drawn 0 on both.
  Given cars and Graveyards (40 a map): at a car 974 and 749 times, at zombies 693 and 851.
- Mended: the test of a fireball never holing the planks under its thrower had whoever
  chased it keep a steady 4.5 m behind, so that nobody counted as after it and no ball was
  thrown: it held with `Squad::spares` taken out. Now they gain on it, and it is tried
  hurt badly too; it fails with `spares` taken out (`5df4fe5`). The whole-flow test failed
  without `spares` already.
- In the games given a stick each the tally counts 2 sticks of 114 (the town's) and 1 of 127
  (Mars) thrown at a bridge nobody of another team was on. Each had someone of another team
  at the very edge of the bridge, where the brain saw them within the frame and the tally
  takes them as it began: one
  laying it, 0.4 m past its last fixed plank; one jumping onto its loose end, 0.7 m past it;
  one falling off its side, 1.54 m from its middle line where 1.5 counts. Not a stick at an
  empty bridge, but the tally's 0 is not quite a 0 there.
- Got nowhere on Mars, seeds 100 to 199: 7 in 4 games, 4 of them in seed 127 on and by the
  landing with a rock (`Stone(0)`) at the dome's west side, bots walking onto planks there;
  nothing of this lane's in what they were doing.
