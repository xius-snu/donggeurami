# The Black Market's frame (lane `bmcore`)

## 2026-12-16: the cheapest first

Hajun, 2026-12-16, as APK 101 was being shipped: "order the blackmarket shop stall by
increasing price order." The window's cards are the cheapest first (`market::PRICE_ORDER`,
on; `market::shown_order`): by what someone holding none of a thing pays (`rules::price`:
skulls, or amethyst with skulls off), and things of a price A to Z by the names on their
cards (mine, as he has the bag's shop within a rarity since 2026-12-15). Two rows of four:
the Lifeline, the Sleep Dart, the EMP and the Ground Slam over the RC Bomb, the Giant
Potion, the Graveyard and the Knight, at 1, 1, 2 and 2 over 2, 3, 3 and 3 skulls. The order
is the things' own: it does not move as you buy, nor as a card says you hold the most there
is or cannot pay. Off, the nine's order, as until then (the entry below).

The window's alone: what the stall sells, what is sent and the computer's players are as
they were. So it is a device's, from APK 102, no deploy. Checked: the window's test (the
eight in their two rows at the skulls' prices, and pair by pair whatever the stall is paid
in; four, as sold with `black::ALL_SOLD` off; the same order held poor and with a Knight
guarding) and the game's whole suite, its 825, in the tree. Not checked: a game played with it.

## 2026-12-15: all eight sold in every game, two rows of four

**What.** Hajun, on 2026-12-15, after games in which nobody he played with bought
anything at the stall: "ok lets change it so every game all 8 items are sold." The stall
sells every one of its eight things in every game (the Lucky Box still not,
`black::LUCKY_SOLD`), behind a switch of its own, **`bridge_wars::black::ALL_SOLD`, on**.
Off, four of the eight are thrown for each game from its seed, as from 2026-12-13
(`black::thrown`, whose test runs whichever way the switch is).

- **What a game sells is a set** (`black::Stock`; four `Utility`s in a row until now):
  some of the nine, each once, in the nine's order whatever order they were named or
  thrown in, a bit to each of them (`Stock::of`, `contains`, `iter`, `len`).
  `black::stock(dice)` is everything the stall may sell (`black::every`, no die thrown)
  or, the switch off, `black::thrown(dice)`; the server (`arena::black::thrown_stock`)
  and a device offline (its own `thrown_stock`) both go by it, as before, and
  `Outfits::sold` sells what the set has. What a device is told where its game has none
  to tell (never, in a game of Bridge Wars) is `black::unsaid()`: everything, or the first
  four with the switch off (`Utility::BLACK_FIRST`).
- **`RT_ARENA_STOCK` names any of the nine, as many as it names** (`slam,dart,emp,knight`
  as before, `lucky` alone, all nine), whichever way the switch is; nothing for a name
  given twice or not one of the nine (four different names, and only four, until now).
  Still the server's and offline's, never on the VM.
- **The window** (`market::black_stall`): a card to each thing sold, in rows of four at
  the most (`market::BLACK_ROW`; `market::rows`, as few rows as that leaves, as even as
  they come): **two rows of four**, the Ground Slam, the RC Bomb, the Sleep Dart and the
  EMP over the Graveyard, the Knight, the Giant Potion and the Lifeline, each row as wide
  as its one row of four was (68.9 vmin). Where it was on the screen (`TOP_BLACK`, 24% of
  the way down), now 46.2 vmin tall: its foot 70% of the way down, where the item shop's
  three rows end 80% of the way down; the screen's height being its short side, that is
  the same on 16:9, 19.5:9 and 4:3, and its width clears the buttons on the right as the
  item shop's widest row does (a test holds both). With the switch off it is one row of
  four, as it was.
- **The computer's players** choose what to buy out of whatever the stall sells
  (`Squad::wish`, whose one look at the stock by its place, `stock[which]`, is a look at
  a list of what is sold now; the words that said "the four" in `bots/black.rs`,
  `bots/black/stall.rs` and `bots.rs` say what the stall sells). Nothing else of theirs
  is changed: how many buttons they keep for the stall is thrown as it was. Over the 960
  lives of `a_wish_is_of_all_eight_when_the_stall_sells_all_eight` (a middling player's),
  with all eight sold 96 wish nothing, 384 one thing, 290 two and 190 three, 1.60 a life;
  the same lives with four thrown 109, 434, 321 and 96, 1.42 a life. What they buy by the
  situation is Hajun's later ask, a later piece of work.
- **Protocol 40** (`PROTOCOL_VERSION`; mine): what a game sells is told to each device
  with its seat (`Tell::Seated`, `Tell::Back`), never worked out on the device from the
  seed. It was four things in a row; it is the set now, two bytes. An app of 39 reading
  it would take those two bytes for two things and find nothing after them, or misread
  them, so APK 97 and older are to be told to update: an APK and a deploy together, as
  ever. The other way, keeping the four on the wire and having the device show eight by
  a switch of its own, would have had APK 97 show four cards of the eight and buy none of
  the others while the computer's players bought all eight, and two things saying what
  is sold where one says it now. Nothing of it is deployed: the server on the VM is 39.

**Checked.** roundtown_net's 609 tests (three new: the switch both ways, the set and how it
goes over the wire, and the computer's wish over all eight; the knob's written again; the
four-thrown odds kept, on `thrown`), the server's 338 (the stall's test written again for
both ways of the switch), the game's 816 (the window's test written again: two rows of
four in the nine's order, their height and width, rows of any count, one row with four),
each map's eight fixed games (the town's and Mars's as they were; the volcano's below),
and a hundred games of the computer alone on the volcano each way of the switch. And
hidden, the desktop build with the scripted driver (never committed), offline on the
town's map: the window by day and by night at 16:9 and at a phone's 19.5:9, and by day at
4:3, enlarged: every card's words inside its card, nothing of the window under a button
at 16:9 or 19.5:9, at 4:3 its lower left corner just over the edge of the stick's ring
(the item shop's three rows, wider, come further over it); the Knight bought, its card
"Max", the rest dimmed with no amethyst left. Seen there: the island's generator's two
lines ("Amethyst Generator Lvl 1", "Next Amethyst in …") show through the see-through
window, the second between its two rows now (at its foot when it was one row).

**A bar moved, with its reason beside it** (`server/src/arena.rs`, the volcano's eight
fixed games): with all eight sold those games' dice moved, and in seed 7 a team's bridge
came in from the west to the island in the lava right into the black stall, its last
planks under the stand (`Layout::VOLCANO`'s `black_market`, (-3.24, 2.42)): two of the
computer's players that meant to come off it onto the island there got nowhere, at 189 s
and 458 s, and a third jumped from its end into the lava at 629 s. Over a hundred games
on the volcano, seeds 100 to 199, nobody walked off an edge and one got nowhere once,
elsewhere, both with all eight sold and with four thrown (the switch off for the
second hundred; over at 827 s and 819 s on average, 15.7 and 15.1 things a game bought
at the stall, by 5.3 and 5.4 of the eight). So "nobody walks off" and "nobody gets
nowhere more than once" hold the eight together now, one of each at the most, where they
held each game. **A bridge laid into the back of that stall is a hazard of its own**,
seldom met, not mended here.

**Not checked.** A phone or an iPhone (nor the iPhone's type-check); online, two copies
against a server on this PC or the VM; APK 97 against a server of 40 (told to update by
the number, as any app before is; not run); the window on Mars or the volcano (the same
code; their stalls are by a generator too); a person buying there; a game of the
computer's players looked on at.

**Mine.** The switch's name; the set, on the wire as two bytes, and protocol 40; rows of
four at the most, as even as they come, the nine's order, the window where it was; the
knob naming any number of the nine; the volcano's two bars held to the eight together.

## 2026-12-13: nine kinds, the stall, four a game, the buttons, the Lucky Box

**What.** Hajun's Black Market ("Black Market Items (choose 4 random items
from this list each game)" in `bridgewarsgameevent.md`; "it has a black
market stall near the center of the map"; "4 of these items should be chosen
at random on each game with no separate anouncement"), all of it but what
eight of the nine things do, which is seven other lanes' (`specs/1213/`):

- **Nine kinds** after the Sentry: `Utility::{Slam, RcBomb, Dart, Emp,
  Graveyard, Knight, Giant, LuckyBox, Grip}`, `Utility::BLACK` the nine,
  `Utility::ALL` all eighteen. Each is used one of three ways
  (`Utility::handling`, `Handling::{Aimed, Drunk, Pressed}`): the Ground
  Slam and the Graveyard aimed as a stick of dynamite is, an arch and a ring
  (3 m, `SLAM_RADIUS`, `GRAVEYARD_RADIUS`), the Sleep Dart as a fireball is,
  a band (0.9 m by 16 m, `DART_BAND`, `DART_RANGE`), the Giant Potion drunk
  as a potion is, the other five pressed. Prices in amethyst and the most a
  button holds as Hajun's sheet has them (`most_held`, `priced`); a Lucky
  Box takes a button to itself (`Kit::stacks_apart`), so a kit may hold
  several stacks of one kind (`Kit::held` sums them, `slot_for`, `stacks`).
- **The black stall** (`Shop::BlackMarket`, `sold_at`): on the town's map on
  the island in the void at (3.407, 1.564), on Mars under the dome at
  (-6.456, 4.792) (`Layout::black_market`, read off his models'
  `BlackMarketActivation` outlines, a test holding each map and its layout
  together). On the device it is found as the other two stands are, by its
  outline and its black roof (`RoofTiles_Black` on the town's map,
  `BlackMarketBLack` on Mars, both taken), and standing in it opens a window
  of the same pieces, "Black Market" (`words.market.black_market`), one row
  of four cards: each its picture, its name, its line, its price in amethyst,
  red when you cannot pay, "Max" when you hold the most of it, "Slots full"
  when no button is free. Bought only there and only of this game's four
  (`Outfits::buy`, `at_a_shop`): the server's online, the device's own
  offline, the same.
- **Four a game** (`bridge_wars::black::stock`): four different ones of the
  nine, every four as likely as any other, thrown as a game is made (the
  server from the game's seed by dice of their own; offline the device),
  kept in `Outfits::stock`, told to each device with its seat
  (`Tell::Seated`, `Tell::Back`'s `stock`) and nowhere else: no
  announcement. The computer's players see them (`bots::View::stock`) and
  buy none yet (the `bots` lane's). `RT_ARENA_STOCK=slam,dart,emp,knight`
  names the four, the server's and offline's, for trying one out: never on
  the VM.
- **The kit**: `giant_until` (set by drinking the Giant Potion: 1.6 s at
  half pace as any potion, then 10 s, counted on its button; `Wears.giant`
  for the device; what being a giant does is the `giant` lane's) and
  `knight_until` (the `minions` lane sets it; while it is not past, the
  Knight's button is faint, shows its seconds and does nothing). Both are
  sent with the kit and gone at death.
- **Using them** (`Use::{Slam { heading, far }, Rc, Dart { heading }, Emp,
  Graveyard { heading, far }, Knight, LuckyBox { slot }, Grip}`): a pressed
  one asks as it is pressed, an aimed one as it is let go of, with the four
  ticks round its button; on the server (`Game::use_black`) and offline
  (`arena::use_things`, `black::BlackUsed`) each goes to a function of its
  own in a file of its own, which does nothing and spends nothing yet, so
  that a thing not built is never used up. Three folders: the server's
  `server/src/arena/black/`, offline's `src/arena/black/`, and what a device
  draws `src/black/`; the rules' `shared/src/bridge_wars/black/`, a file to
  each with its first numbers from `specs/1213/ITEMS.md`. A block to each in
  `assets/ui.ron` (`black`) and a struct to each in `src/ui.rs`.
- **The Lucky Box, whole** (Hajun: "u get one random black market item from
  the total list ... if u already have that item with max stack of it, then
  choose another item to give"): one of the other eight, each as likely as
  any other of those you do not hold the most of, onto its stack where you
  hold some, else onto a free button, the box's own first
  (`black::lucky::open`); the server's dice online, said to its opener alone
  (`Tell::Lucky`), "You got Sleep Dart x1 from the Lucky Box!" small and
  white across the top of the screen for three seconds (`src/black/lucky.rs`,
  `black.lucky_got`).
- **Nine pictures** (`hud::Picture`, `src/hud/black.rs`, a function each,
  drawn as the others are): a fist coming down on a cracked ring, a small car
  with an aerial, a dart, a pulse ring with a bolt, a gravestone, a knight's
  helmet, a round flask with an arrow up, a box with a question mark, a hand
  reaching out of a spiral; each tinted by its block's `picture` colour.

**Checked.** roundtown_net's 420 tests, the server's 210 and the game's 784
pass (the game's `nav_bake` test fails, `bmmaps`' to mend). Hidden runs
(`scratch/bmcore/`): offline on the town's map by day and by night
(`off_town.txt`) and on Mars by night (`off_mars.txt`); against a server on
this PC on the town's map by day (`on_a.txt`) and on Mars by night
(`on_b.txt`). In each the stall's window opened with the game's four, each
bought for amethyst; the buttons carried their pictures, the ticks on the
aimed three alone; the Ground Slam's and the Graveyard's arch and ring and
the Sleep Dart's band showed; the pressed ones asked (the server's journal:
`used Rc: false`, each refused by its empty function, nothing spent). In
the three runs that sell them (not `on_b.txt`, whose four are the RC Bomb,
the Sleep Dart, the EMP and the Knight), a Lucky Box gave a thing and said
so (online the server's, on the town's map alone) and the Giant Potion was
drunk and counted down from 10 on its button; the Knight's button was
faint with its seconds while knighted (offline, `bm knighted`). The lane's
checker (2026-12-13) ran two copies against a server on this PC on the
town's map, the Lucky Box, the Giant Potion, the Ground Slam and the Life
Grip sold: both copies were told the same four; two boxes on two buttons
both opened, one gift onto its stack and one onto the box's own button,
and the other copy never saw the opener's line. The nine of
before on the buttons were looked at enlarged first, then the nine new, by
day and by night: the fist and the hand were too thin at a button's size and
were drawn bolder.

**Not checked.** Nothing on a phone; nobody else's copy watching (one copy
in each of the lane's online runs; two in its checker's, above); the
computer's players using any of them (they buy none); a bought thing kept
across a reconnect (the kit is the server's, as before).

**Mine.** The stall's four thrown by dice of their own from the seed, so
everything else a game throws is as it was; the four kept in `Outfits`, so
that `buy` refuses the rest on both hosts; `Use::LuckyBox { slot }` (which
box was pressed: what comes out goes onto its button); a gift onto the box's
own button before any other free one; `held` summing every stack of a kind;
`Utility::BLACK_FIRST` as the four said to a returning device whose game is
gone; the cards' lines ("Flattens 2s", "55 damage", "Sleep 5s", "Disables
13s", "4 zombies", "Ally for 60s", "Giant for 10s", "Random item", "Pull
teammate") and every colour of the nine; the Lucky Box's line 8 hundredths
down the screen, 3.2 high, three seconds with the last half fading; a
Knight's button doing nothing while knighted; the shapes of the pictures;
the server saying at `info` what a person's use came to, as it says a
purchase.
