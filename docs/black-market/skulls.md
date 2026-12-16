# Skulls: what the Black Market is paid in (2026-12-15)

## 2026-12-16: the Sleep Dart costs one skull

Hajun, 2026-12-16, having played the Black Market against the computer's players on the
volcano: "also make sleepdart cost 1 skull not 2 skull". So `skulls::cost` has the Sleep
Dart at one, with the Lifeline: one the Lifeline and the Sleep Dart; two the Ground Slam,
the EMP and the RC Bomb; three the Giant Potion, the Graveyard and the Knight. His sheet's
line says so (`bridgewarsgameevent.md`, "1 skull since 2026-12-16"). The computer's
players buy by the same `price` and needed nothing else; in whole games they buy the dart
more (on Mars 2.17 a game before, 4.55 after, the same seeds; `1216-combos.md` has the runs).

**Nothing sent is new, protocol 40 still** (mine): the price is worked out on each side from
the same rule, not said, so the server and an app of this build agree. An app of before
(APK 99 or 100) shows the dart at two skulls and greys its card under two; with two or more
it buys, and the server takes one. Nothing breaks, so nobody is told to update for it; the
next APK shows one. Online it is a server deploy.

Checked: roundtown_net's test of the prices (`skulls::tests`, and the stall's in `lib.rs`:
the Lifeline and the Dart one each), the server's test of a purchase with two and a half
skulls (the Lifeline, then not the Ground Slam, where it was the Dart), both whole suites;
not on the VM, not on a phone.

## Later on 2026-12-15: Bridge Wars' chat a row lower, under the skulls

Mine. In the first game on the VM after the deploy of protocol 40 (APK 98's build of
`1a66eee`, hidden, 874 by 402), the chat's first lines, a knock off the world, ran over
the skull and its count: the fifth row ends 43.6 shares of the short side down, and the
chat began 39.5 down, as it had under four rows. The pictures of the skulls had been taken
with nothing yet in the chat. In Bridge Wars it now begins a row lower while skulls are
counted (`chat::UNDER_THE_SKULLS`, 5.5 shares: a row 4.1 tall and the 1.4 between rows),
as far under the skulls as it was under the amethyst, its box of three lines 45.0 to 55.1
down, over the stick's 57.75; not with lines typed (`roundtown_net::chat::TYPED`, off since
2026-11-27), whose box would come down over the stick; Knock Off, Bridge Race and Last
Stand, which count no skulls, as they were. APK 99, protocol 40 still, no deploy.
Checked: the game's 824 tests (the chat's placement test now asks only the lines' box to
clear the stick while nothing is typed, and Bridge Wars' to begin under the skulls), and
hidden, offline at 874 by 402, the desktop build with the scripted driver (never
committed): three lines in the chat, the skull row clear of them, enlarged beside the VM's
picture of before. Not on a phone.

## 2026-12-15: the stall is paid in skulls, earned by kills

Hajun, on 2026-12-15, having watched his girlfriend play the Black Market ("she never even
bothered to buy anything in there, she always just buys aura sword sheild or speed potion
and goes to fight or break anchors"), asked whether its things should be bought "by kills
or just keep as amethyst", liked the idea of skulls kept on death ("i think kept on death is
good"), chose the shorter of three skulls drawn for him ("ok go with the middle skull
option, and adjust the black market prices accordingly as well as bot's brains so they know
how to buy it with skull and adjust the strategies accordingly"), and settled the rest in
the hour after: "ye give skull to assist, and anchor breaks should give 2, and ye only buy
at black stall"; "ur trap that u place should count as an assist if the person dies while
they are trapped maybe"; "i think assist is a bit too op so maybe assist should give 0.5";
the prices, "i would make sleep dart to be 2, giant potion to be 3, rc bomb to be 2, knight
to be 2", and later "knight should be increased the 3 skulls".

Protocol 40 (unshipped: the rework's; a purse is five numbers now, nothing else new is
sent), in no APK yet, not deployed. **Not seen on a phone; nobody has played with it.**

### The rules (`roundtown_net::bridge_wars::black::skulls`; one for the server and offline)

- **Earned** (each paid at once, into the purse):
  - **1 skull for a kill**: a death the chat puts down to you (`count_kill`'s, the
    scoreboard's): your blow, your fireball, dynamite or Ground Slam, your sentry's shot,
    your Knight's or your Graveyard's zombies' blows, your RC car's blast, or a knock into
    the void or the lava within 5 s of your last hit (`CREDIT_SECS`). A death by an anchor's
    laser or a bus is nobody's kill, as the scoreboard has it.
  - **Half a skull for an assist** (his 0.5): to everyone else not of the dead one's team
    who hurt them in the 10 s before (`WITHIN`), or held them then: caught them in a trap
    (his), or put them to sleep with a Sleep Dart (mine, by the genre: a disable counts as
    an assist in League, Dota and Overwatch; `HELD_COUNTS`). Damage by your sentry,
    Knight, zombies or RC car is yours. The team's blindness trap is nobody's assist.
  - **One award per person per death**: the killer has the kill alone, not an assist too.
  - **2 skulls for breaking an anchor** (his), to whoever's blow or RC car breaks it; never
    the 14:00 break of every anchor, which is nobody's hand.
  - **Mine, his word still out, each behind a switch of its own, on**: 1 skull for killing
    another team's Knight (`FOR_A_KNIGHT`; a Graveyard's zombie or an RC car pays
    nothing), and half a skull to everyone else not of an anchor's team who hit it in the
    10 s before it broke (`ANCHOR_ASSISTS`).
- **Kept when you die** (his), gone as the game ends; a seat let go of keeps nothing.
- **Spent at the black stall alone** (his), whole prices (his):

  | Skulls | Things |
  |---|---|
  | 1 | Lifeline |
  | 2 | Sleep Dart, Ground Slam, EMP, RC Bomb (and the Lucky Box, not sold) |
  | 3 | Giant Potion, Graveyard, Knight |

  Buying needs the whole price; a half left over stays. Nothing else is sold for skulls,
  and amethyst buys nothing at the stall: it keeps the red stand's Aura Sword (4), Aura
  Shield (6), Tracker (2), Builder, Speed, Dynamite, Leap and Trap (1) and Invisibility (2).
- **Counted in halves** (mine): an integer of halves in the purse's fifth place
  (`Item::Skull`, `Purse` five long; never in `Item::ALL`, which stays the four the
  generators make, so Last Stand and the pads are as they were), shown "2.5", or "3" when
  whole (`Item::shown`, `skulls::shown`).

### Where it is

- The rules: `shared/src/bridge_wars/black/skulls.rs` (`Skulls`: who had a hand in whose
  harm and when, who hit which anchor and when, what each seat earned by each way and
  spent; `cost`, `kept`, `pay`, `shown`) and `bridge_wars::price`, which prices the stall's
  things in `Item::Skull` while `SKULLS` is on, so that the shared `buy`, the stall's cards
  and the computer's players' checks go by it unchanged.
- The server (`server/src/arena.rs`, `arena/units.rs`, `arena/black/rc.rs`, `dart.rs`):
  `Game::skulls`, a hand recorded in `hurt_by` (every blow, blast and shot of a seat's or
  its units'), in a trap's catch and in a dart's sleep; the kill put down in
  `Game::count_kill` and paid in `Game::die`, which keeps the skulls of the dead;
  `Game::anchor_broken` at each break; a Knight's death in `unit_ended`; what was spent and
  bought in `Game::buy` (`skull_buys`). The journal says each game's skulls as it ends
  ("skulls: earned ... bought ...", beside "swings told").
- Offline (`src/arena.rs`, `src/arena/units.rs`, `src/arena/black/rc.rs`, `dart.rs`): the
  same, `Game::struck` and `fell` putting the kill down and `Game::die` paying; yours into
  what you have won, handed you the moment after (`take_spoils`), the computer's players'
  into their purses at once; your skulls and theirs kept through a death (`lost_on_death`,
  `drive_bots`).
- What is drawn: the fifth row top left, under the amethyst, Bridge Wars only
  (`hud::spawn_arena_bar`): the skull (`hud/black.rs`'s `skull`, the mock-up's distance
  function ported, as the stones are drawn) in `colours.arena.item_skull`, `#e5484d`, the
  red it was shown in; its count; and `src/black/skulls.rs`: "+1", "+0.5" or "+2"
  (`words.arena.skulls_won`) just right of the row as more come in, rising and fading in
  1.4 s (`POPS`, mine), and "Spend skulls at the Black Market" (`words.arena.skulls_hint`)
  across the screen the first time in a game you have a whole one (`HINT`, mine). The
  stall's cards price in skulls, "1.5" where it is so, and a price you cannot pay is written
  in the bag's red on its faded card (`market::SKULLS_SHORT_RED`, mine; the other stands'
  prices as they were).
- The computer's players (`shared/src/bots/black/stall.rs`, `black.rs`, `bots.rs`): what
  they spend at the stall is what it is paid in (`stall::paid_in`, `spare`); nothing is
  kept back from it for the Aura Sword, the two no longer sharing a purse (`keeps_now`
  nothing with skulls); "rich" in skulls is half as many as it was in amethyst, the same
  count of halves (`rich_in_its_coin`, mine). **Only what working with skulls needs**:
  buying by the situation is task 5's.

### Switches (each in `shared/src/bridge_wars/black/skulls.rs` unless said)

`SKULLS` (off: the stall paid in amethyst as it was, nothing earned), `FOR_ASSISTS`,
`HELD_COUNTS`, `FOR_ANCHORS`, `FOR_A_KNIGHT`, `ANCHOR_ASSISTS`; `black::skulls::POPS` and
`HINT` in `src/black/skulls.rs`; `SKULLS_SHORT_RED` in `src/market.rs`.

### Calls that were mine

Halves as the count; the dart's sleep an assist; a Knight's kill 1 and anchor assists 0.5
(both asked of him, unanswered); the "+1" and its look (white as the counts, a little
smaller, just right of the row); the line said once a game at the first whole skull; the
price red when short; "rich" for the computer's players in skulls; `RT_ARENA_PURSE`
giving as many halves of a skull as of everything else.

### Measured: a hundred games of the computer alone on each map

`RT_GAMES=100 RT_MAP=<map> cargo test -p roundtown_server many_games_of_bots -- --ignored
--nocapture`, whose "skulls" lines are this work's (`server/src/arena/tests/skulls.rs`),
with everything else of the rework in the tree as it stood (all eight sold, the Knight
guarding, the Graveyard's minute, the taps, the dart). A player's, a game, in whole skulls:

| | the town's map | Mars | the volcano |
|---|---|---|---|
| earned | 8.01 | 12.86 | 11.19 |
| of it by kills | 6.38 | 9.63 | 9.03 |
| by assists | 1.09 | 2.83 | 1.73 |
| by anchors broken | 0.49 | 0.32 | 0.34 |
| by anchor assists (mine) | 0.00 | 0.00 | 0.01 |
| by Knights killed (mine) | 0.05 | 0.07 | 0.08 |
| spent | 3.28 (41%) | 5.39 (42%) | 5.35 (48%) |
| held as the game ended | 4.73 | 7.47 | 5.84 |
| earned none / under 1 / 1 to 3 / 3 to 6 / 6 and more | 8 / 4 / 18 / 23 / 48% | 4 / 2 / 11 / 19 / 64% | 3 / 2 / 11 / 16 / 67% |
| a whole one by 3:00 / 6:00 / 10:00 / 14:00 | 28 / 68 / 83 / 88% | 39 / 74 / 90 / 94% | 37 / 76 / 90 / 94% |
| the first whole one, at the middling | 245 s | 213 s | 213 s |

Bought at the stall, a game (all eight players), and at what time at the middling:

| | the town's map | Mars | the volcano |
|---|---|---|---|
| all | 13.2, by 5.2 of the eight | 20.8, by 5.9 | 21.5, by 6.4 |
| Ground Slam (2) | 2.72 (512 s) | 4.35 (421 s) | 4.29 (451 s) |
| RC Bomb (2) | 1.30 (501 s) | 2.12 (509 s) | 2.24 (489 s) |
| Sleep Dart (2) | 1.69 (522 s) | 2.73 (502 s) | 2.68 (541 s) |
| EMP (2) | 1.47 (512 s) | 2.12 (475 s) | 2.18 (519 s) |
| Graveyard (3) | 0.78 (562 s) | 1.66 (556 s) | 1.31 (575 s) |
| Knight (3) | 0.82 (507 s) | 1.42 (486 s) | 1.54 (507 s) |
| Giant Potion (3) | 1.36 (517 s) | 2.39 (470 s) | 2.12 (502 s) |
| Lifeline (1) | 3.02 (460 s) | 4.05 (442 s) | 5.09 (473 s) |
| before 5:00 / 5:00 to 10:00 / 10:00 to 14:00 / from 14:00 | 1.8 / 7.3 / 4.0 / 0.0 | 4.2 / 10.8 / 5.9 / 0.0 | 3.7 / 10.8 / 7.0 / 0.0 |
| the first thing bought there, at the middling | 223 s (96 to 517) | 146 s (56 to 270) | 150 s (68 to 317) |
| the games over at, on average (middling) | 811 s (854) | 811 s (857) | 823 s (859) |

None drawn on any map. What it says, as read here (his to judge; his prices are as he set
them, nothing tuned): four skulls in five are kills'; an anchor broken is seldom worth more
than a kill to a player's count, there being some two a game; an anchor's other hitters are
next to never paid, the computer's players seldom hitting one anchor two at a time; the
computer's players spend under half of what they earn, and nothing from 14:00; and a
player's first whole skull is some four minutes in, so that the stall is the game's middle,
where it was its start, which is buying by the situation's to look at (task 5). The games
are over 33 s later on the town's map than with the Lifeline's commit (778 s), 7 s later on
Mars and the volcano (804, 816), with every part of the rework in at once: not the skulls'
alone.

The tally of 2026-12-14 for the purse (`server/src/arena/tests/lane_purse.rs`) counted the
stall's buys by the amethyst spent, and read nothing bought there; it counts them by what
the stall takes now.

### Checked

- `roundtown_net`'s tests (thirteen new of the rules, the stall's and the computer's
  players' turned to skulls), the server's (seven new of the whole flow in
  `arena/tests/skulls.rs`: a kill and its assists, the ten seconds, a teammate, a fall, kept
  through a death and handed to nobody, a trap, an anchor and the 14:00 break, a Knight, the
  stall; and one of the dart's), the game's (the stall's cards in skulls), each map's eight fixed games
  with no bar moved, and the hundred games a map above.
- Hidden, the desktop build offline with a scripted driver (never committed), on the town's
  map by day and by night: the fifth row under the amethyst, "0", "0.5", "1.5", "5"; "+0.5"
  and "+1" rising beside it; "Spend skulls at the Black Market" across the screen as the
  first whole one came; the stall's window with 1.5 (the Lifeline alone to be bought, every
  other card faded and its price red) and with 5 (all eight). The line lay over the stall's
  window's title there, and is taken down now while a shop's window is up (`hint_away`): seen
  so in a third run, by day, the window's title clear.
- Not checked: a phone; a person earning one in a real fight (the driver handed them over);
  online, two copies, the server's journal line; anyone playing with it.
