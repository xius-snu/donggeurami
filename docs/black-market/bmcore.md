# The Black Market's frame (lane `bmcore`)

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
