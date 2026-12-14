# Where the computer's players lay their traps and set their sentries (lane `wards`, 2026-12-14)

## What Hajun said

Two messages, minutes apart, the afternoon of 2026-12-14, while the six other lanes of that day
were at work:

> oh also for sentry, bots should gravitate toward putting them in their own island like a bit
> near their anchor, and for trap bots should gravitate toward placing the trap on the bridge
> that comes towards their anchor, not directly in front of their anchor cuz enemy can break ur
> anchor even while trapped if u place the trap right next to the anchor.

> so its like enemy can get trapped, and the sentry and anchor laser can tick the enemy away
> while theyre trapped too so it can be a defeensive strategy

So the three are one defence: whoever comes for the anchor is held on the way in, where the
team's sentries and its anchor's laser reach them and they do not reach the anchor.

## What now happens

All of it in `shared/src/bots/wards.rs`, with the call sites in `Squad::snare_spot` and
`Squad::sentry_spot` (`shared/src/bots.rs`). One brain for the server and for a game offline;
nothing that is sent changed (protocol 36 still).

- **The never** (`wards::NO_SNARE_BY_THE_ANCHOR`, `wards::CLEAR`): no trap of the computer's is
  laid with its middle nearer its own team's anchor than 5.6 m, whatever it is laid for. From
  the rules: a blow reaches 2 m from the hitter's middle (`REACH`) and the anchor is 0.85 m
  across its middle (`ANCHOR_RADIUS`); someone a trap holds is held at its middle, or, with that
  over an edge, where they stood, within 1.25 + 0.2 m of it (`SNARE_REACH`, `SNARE_FOOT`); a
  person held may stray 0.3 m before they are put back (`SNARE_SLACK`). That is 4.6 m, and a
  metre in hand (mine) makes 5.6. It is in `snare_spot`'s `fits`, which every use goes through,
  and in `ward_snare` itself.
- **At its anchor** (Hajun's fault): before, someone of another team at the anchor had a trap
  at their feet, or one between them and the anchor 1.2 to 2.4 m from it, where they could hit
  the anchor all ten seconds they were held. Now one slow or still is trapped at their feet only
  if that is clear of the anchor, and one coming at it ahead of them on their way in, 5.9 to 7.4
  m out (thrown), never past them; one already within that gets no trap.
- **Traps gravitate to the bridge that comes toward the anchor** (`SNARES_ON_THE_WAY_IN`,
  `Squad::ward_snare`): at home (on its island's land, or on a plank within 14 m of its anchor),
  with nobody of another team nearer than it counts calm this life (8 to 16 m, thrown), fewer of
  its team's traps on the way in than it would have this life (1.5 to 4 and its wits), and by a
  throw of the dice (`WARD_KEEN` 0.6 a second, leant by wits and zeal), whatever it is about but
  running away. Where: the planks of every bridge that comes within 14 m of its anchor, sampled
  every 0.7 m, and its island's land on the walk from where each comes ashore to the anchor
  (`ways_in`); never nearer the anchor than 5.6 m and a little more (0 to 1.5 m, thrown each
  time); within a throw; not by another of its team's traps. Each spot weighed by what of its
  team reaches it (`cover_at`: 1 for its laser with a metre in hand, 0.8 for each sentry, two at
  most), the planks over the land (0.4), and a spot beyond the laser's reach less; then a throw
  for each, wider the worse it plays (0.5 to 2.0), the best taken, and the trap thrown a hand or
  so off it. With nothing of its team's over any spot, it keeps the trap, by its leaning
  (`Leans::waits`, 0.35 to 0.75 and more with wits and competence), and having chosen to keep it
  keeps it 30 to 70 s (`KEEPS`) unless somewhere is covered meanwhile; a poor player keeps it less
  often (0.35 to 0.75 of the times, against up to 0.95 for the best) and so lays it more. With no bridge onto its island yet, where one would come ashore from the middle of
  the map or the islands either side (`shores`), as far as that is clear of the anchor. This
  takes the place of the old "at the mouth of a bridge now and then with nothing to do".
- **The other uses stay, fewer away from home** (`Leans::abroad`, 0.1 to 0.4 of the keenness,
  and half that again with the best wits): ahead of someone coming over a bridge at it, behind it
  as it is chased. Standing on its own island, or for a spot within 14 m of its anchor, they keep
  all their keenness.
- **Sentries gravitate home** (`SENTRIES_AT_HOME`, `Squad::home_sentry`): at home on its island's
  land, nobody near, fewer of its team's sentries about its anchor than it would have this life
  (1.5 to 3.5 and its wits), by a throw (`HOME_SENTRY_KEEN` 0.45 a second, leant by wits), it sets
  one 2.6 to 6.5 m out from its anchor (`SENTRY_OUT`, never under 2.2 m, `SENTRY_NEAREST`)
  toward where a bridge comes ashore on its island, the one its team's sentries watch least
  first, or with none yet toward the middle of the map; swung up to 0.45 radians (about 26
  degrees) either way. That is a good throw, 0.35 of the times at the least wits and all of them at
  the best; otherwise it sets it anywhere about the anchor, 2.2 to 9 m out. Apart from its team's others as
  before (`SENTRY_APART`), never on a plank. This takes the place of the old idle way (now and
  then with nothing to do, by the anchor, the pad or a bridge's mouth). By its anchor with
  someone at it, it sets one 2.4 to 4.2 m out (`SENTRY_BY_ANCHOR`, 1.8 to 3.6 until now); in a
  fight away from home and on a raid, with `Leans::abroad` of its keenness.
- **A good player's order**: sentries first where they cover the landing, then traps under them.
  The sentry goes toward the landing; the trap waits for cover and is weighed toward it; how
  tightly each keeps to that goes by its wits and competence, so a poor one's are looser.

Every number above is mine, but Hajun's reach of the trap, the blow, the laser and the sentry.

## Measured: whole games of the computer alone, seeds 100 to 199 (plain) and 100 to 139 (gift)

The tally is `server/src/arena/tests/lane_wards.rs` (`wards:` lines of `many_games_of_bots`).
"Before" is the base `eed28a8` with the tally alone; "after" is `43e272c` (the same to the
game as `a209b38`, whose numbers these also are).

| plain games, 100 a map | town before | town after | Mars before | Mars after |
|---|---|---|---|---|
| traps come down a game | 1.26 | 1.73 | 3.03 | 3.80 |
| laid where one held could hit its own anchor | 46% (58 of 126) | **0 of 173** | 40% (122 of 303) | **0 of 380** |
| held within a blow of the trap's team's anchor / that anchor struck then | 29 / 31 | 0 / 0 | 76 / 67 | 0 / 0 |
| of traps of a team with a bridge, on the way in | 59% | 86% | 59% | 85% |
| within reach of a sentry of its team or its laser | 20% | 57% | 27% | 59% |
| of those held, shot while held | 18% | 53% | 25% | 53% |
| died held, a game | 0.26 | 0.34 | 0.74 | 0.91 |
| sentries a game | 4.20 | 5.06 | 4.41 | 5.37 |
| on own island 2 to 14 m from its anchor | 60% | 93% | 62% | 94% |
| under 2 m from its anchor | 10% | 0% | 8% | 0% |
| over at (s) | 743 | 783 (+5.4%) | 811 | 818 (+0.9%) |
| got nowhere / held fast / walked off an edge, a game | 0.02 / 0 / 0.01 | 0.05 / 0 / 0.00 | 0.02 / 0 / 0.01 | 0.03 / 0 / 0.00 |
| anchors broken before they all break | 2.5 | 2.2 | 1.7 | 1.4 |

None drawn in either. On the town's map island 2 won 42 of the 100 (28 before); 100 more on seeds
300 to 399 gave [26, 18, 26, 30], so that was those seeds, not the islands. On those 300 seeds: 45%
of traps covered (under the bar of half), 40% of those held shot, 78% on the way in, over at 754 s,
got nowhere 0.03.

| gift games (`RT_BOT_GIFT=snare:3,sentry:3`), 40 a map | town before | town after | Mars before | Mars after |
|---|---|---|---|---|
| traps come down a game | 41.85 | 44.35 | 53.00 | 45.08 |
| laid where one held could hit its own anchor | 36% | **0 of 1,774** | 22% | **0 of 1,803** |
| of a bridged team's, on the way in | 51% | 70% | 38% | 58% |
| covered | 52% | 69% | 49% | 64% |
| of those held, shot while held | 54% | 64% | 49% | 54% |
| died held, a game | 12.77 | 10.65 | 18.67 | 11.90 |
| sentries on own island 2 to 14 m out | 31% | 60% | 27% | 57% |
| over at (s) | 866 | 867 | 855 | 865 |
| got nowhere, a game | 0.12 | 0.38 | 0.15 | 0.15 |

Unit tests (`shared/src/bots/tests/wards.rs`): the never over both maps, 48 seeds, every kind,
every wits, calm and with someone stood at every distance round the anchor (about 4,700 traps
laid of 21,700 asks, none nearer than 5.6 m); the spread of where a trap goes at home and where a
sentry goes (64 seeds a map: nine in ten on the way in and covered, half on the planks, and
twenty-odd places half a metre apart; sentries on the island 2.2 to 14 m out, nine in ten with a
landing in reach); a good player's order against a poor one's (with nothing over the way in a
good one lays 3 or 4 in 60, a poor one 24 or 25; its sentries 0.23 radians off the line to the
shore, a poor one's 1.07); someone 3 m from the anchor gets no trap, someone 7 m out does.
Whole flow (`lane_wards.rs`): a computer's seat of team 1 with a trap and a sentry by its anchor,
a bridge from the middle onto its island, and a person walking in over it: in 16 of 20 (both
maps, 10 seeds) it set both, the person was held in 15 and shot while held in 14, always held
more than a blow's reach from the anchor.

## Known problems

- **`the_computer_s_players_play_whole_games_sensibly` fails** (the server's, town seeds 1 to 8):
  seed 6 got nowhere twice, one more than it allows. Traced (`RT_TRACE=6,488,500`): someone of
  team 1 was held by team 2's trap on team 2's bridge, 10.3 m from its anchor; seat 6 of team 2
  went out on the planks at them, was hit to 30 health and knocked back to where the bridge comes
  ashore, and stood there 9 s, its fight's stances changing but its feet not moving, with a way
  kept to somewhere 1.3 m off. The fight goes at whoever is held as at anyone (`Seen::held` is
  there; the duel does not read it). It is not this lane's code to change; what would mend it, there: one of a team holding someone of another team by its trap
  keeps out of their reach and lets its sentries and laser have them (Hajun's picture), or a bot
  standing off by choice keeps no way that counts it as getting nowhere.
- The gift games on the town's map got nowhere 0.38 times a game (0.12 before): of 15 there (with
  `RT_STALLS=1`), 12 were on the planks where a bridge comes ashore on the bot's own island, with
  someone of another team 5 to 10 m off, as above.
- Covered traps are under three quarters in the gift games (69% and 64%) and under half on the town's
  seeds 300 to 399 (45%): a team has as much cover as it buys.
- In the gift games fewer died held than before (12.77 to 10.65 a game on the town's map, 18.67 to
  11.90 on Mars; the brief's bar is not fewer): held out on the bridge rather than at the anchor's
  foot, they are likely further from its defenders (not measured), and one sentry's 8 every 1.5 s
  does not kill in ten seconds alone. In the plain games more died held (0.26 to 0.34, 0.74 to 0.91). (The lane's
  checker, 2026-12-14.)

## Not checked

- No game was watched (`watch_a_game_of_bots`) and nothing on the device: the device's offline
  host (`drive_bots` in `src/arena.rs`) needs nothing new (no `View`, `Seen`, `Order` or `Use`
  change), but the game crate was not built here.
- Against people: someone who sees a trap come down still walks round it (`see_snares`); a
  person's own device judges a punch on an anchor with its own range, and the server lets a
  punch through from 6.5 m of where the device last said (`PUNCH_SLACK`): the 5.6 m holds for
  a device that does as the game says.
- What is bought: a team's cover is as many sentries and laser steps as its players buy
  (`Persona::loadout`, the `purse` lane's); this lane changed none of that.

## Calls that were mine

All the numbers above but the rules'; the metre in hand on the never; that "a bridge that comes
toward the anchor" is any bridge within 14 m of it; that a trap with no cover is kept by a good
player and laid by a poor one, and kept 30 to 70 s; that a sentry at home goes toward the
landing least watched; that a trap for someone coming at the anchor goes ahead of them rather
than nowhere.
