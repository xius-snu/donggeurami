# House Builder, and building your house

> Moved out of `CLAUDE.md` on 2026-11-14, word for word, to keep that file
> short: `CLAUDE.md` has the rules and how things stand now; this is the full
> account of what was built, why, in whose words, what was tried, and what was
> and was not checked. Dated entries are newest first. Where the text says
> "above" or "below", or names another section in quotes, that section may be
> in another file here: the table in `CLAUDE.md` says which.

## Nothing to join, last place losing 100, and whoever leaves (later on 2026-12-06)

Hajun, of every game (`docs/minigames.md`): "i want it so it has no
entrance fees, but instead, the last place is -100 coin, but ur balance
cannot become less than 0 ... and adjust the 1st 2nd 3rd price
accordingly so its 100 less than what it was before".

- **Nothing to join** (`builder::ENTRY`, 0), and nothing to play again,
  whose button says "Free".
- **Each place pays 100 less**: as many of the eight-place list as there
  are builders but one, and the last -100 (`builder::PRIZES`, `prize`):
  two, +300 and -100; three, +300, +200 and -100; eight, +300, +200, +100,
  +50, 0, -50, -75 and -100. The top three always come away with
  something; with eight the top four do, and fifth with nothing either way.
- **Whoever leaves** (mine, all of it, the fee being gone, by the rule of
  the morning that quitting never comes out better than losing):
  - from the lobby while two or more stay: nothing either way, as the fee
    was given back until now (`excused`);
  - from the lobby leaving one alone, which calls the game off: the
    leaver loses what last place does, 100, and the one left nothing
    (`forfeit`; until now the leaver lost the fee and the one left had it
    back), so that nobody calls off others' games for nothing;
  - once the build has begun: last, losing 100 (`pay_out`), the one left
    building on to the end;
  - and with fewer than two arriving, called off: nothing either way.
- Taken no further than the account goes, as every game's loss
  (`fees::settle`, `Bank::lose`; `docs/minigames.md`).

Checked: the server's tests, a game of two whose builder left (first's
300 to the one who stayed, 100 off the one who left:
`whoever_leaves_house_builder_while_it_is_built_comes_last_losing_last_s_and_the_one_left_builds_on_to_its_end`),
a lobby left while two stayed (nothing either way) and one left alone
(100 off the leaver, nothing to the one left); the device's board
saying "-100". Not run with copies
this time; seen on no phone.

## People alone, two to eight of them, and a queue nobody can stall (2026-12-06)

Hajun, 2026-12-05: "remove the ai bots in homebuilder minigame, and make
it so the game can only start when there is atleast 2 players, so when it
reaches 2 player, after 15s of noone else joining, and it will start the
game after 10s if it reaches 3 players, and timer reset every time new
person join or leave (also make it so if someone spamming join/leave it
will not reset the timer, so that the troll cannot stall the queue forever
- i guess this applies to other queue system as well for the other
minigames.)"

- **No computer's players**: `roundtown_net::builder::COMPUTER`, off. The
  seats nobody takes stay empty. Their building and rating are kept
  (`build_for_bots`, `tally`, the 64 designs), and the server's tests turn
  them on for a game (`builder::Games::computer`).
- **The queue** (`server/src/builder.rs`, `run_games`'s `Stage::Queue`;
  `rules::people_wait`): with one person searching it never begins
  ("Searching (1/8)" stays up, Cancel gives the fee back) and its wait does
  not count; with exactly two, 15 s after the last time anyone joined or
  left (`rules::PAIR_WAIT`); with three to seven, 10 s (`PEOPLE_WAIT`);
  with all eight, at once (mine). Then "Game Found! (n/n)" and everyone in
  together, as the other games do. A skip (`RT_ALLOW_SKIP`) does nothing
  with one.
- **Nobody holds it up**: an account's first join starts its wait again,
  and so does its first leaving. Coming back and leaving again does
  nothing to the wait, though it still counts toward how many are there
  (`roundtown_net::queue::Restarts`; `docs/minigames.md` has it for every
  queue).
- **Two to eight builders everywhere**: each has the plot of their seat; a
  house is visited by everyone else (with two, one visit each); the
  standings, results, ranks (`standings_played`: one side for each seat
  there was) and prizes are over the seats the game has.
  `roundtown_net::placings` places them, and `rules::prize(place, seats)`
  pays the first places of the eight-seat list (`rules::PRIZES`: Hajun's
  of 2026-10-08 with its top brought down to 400 on 2026-11-29, his bottom
  three kept), as many as there are builders but one, and the last nothing
  (his rule of 2026-11-29: "1st reward is 400 and also 3rd,2nd, 1st should
  all make a positive return, whereas last place will be just maybe 0"):
  of two 400 and nothing, of three 400, 300 and nothing, of four 400, 300,
  200 and nothing, of eight 400, 300, 200, 150, 100, 50, 25 and nothing as
  it was (the table for 2 to 8 is in `homebuildersgameevent.md`; a list of
  my own, every place but the last over the fee, was put back the same
  day by the integrator, the bottom three being his on purpose).
- **Leaving its lobby** (the back button's Leave, in the two seconds
  between going in together and the building): a quit before play, the
  fee back, as Bridge Wars' waiting room and the tables' countdowns have
  it, while the game goes on with two or more; one that the leave calls
  off (a game of two) is not, so that nobody calls off another's games for
  nothing, and the one who stayed has the fee back and goes back to the
  town (mine: the town, not the search again, which the device's "Game
  Found!" and the fee would make more than a small change).
- **Leaving once the building has begun**: they come after everyone who
  stayed and are paid nothing, and for their ranks they all come last, as
  everyone does in a game given up (tied after whoever stayed, two who
  left a game of three would have come second, SR up for leaving). Their
  house is visited no more, and a visit to it under way ends.
  `Stage::Over` says who left (`left`, one bit a seat) so that every
  device places them as the server does. With people alone, someone who
  left can rate nobody, so a house left behind would otherwise come ahead
  of the house of whoever stayed to rate it. **The one left builds on to
  the end**, the visits skipped with nobody else to rate, and the results
  come as ever, so that a game left by all but one pays no sooner than one
  played out (two accounts taking turns to leave had 400 and 160 SR every
  26 s the other way, the checker's run). Everyone gone, it is given up at
  once (until now it waited until nobody had been connected for two
  minutes).
- **Fewer than two in it as the building would begin** (one gone as it
  was found, or one of two leaving its lobby), it is called off, the fee
  back to whoever stayed and to whoever's device had gone as they were
  brought in (`Game::dropped`), but not to whoever chose to leave.
- **A device that only drops** keeps its seat while it is away, and is
  placed and paid as ever if the game is over first. House Builder has no
  way back into a game (the tables and Bridge Wars have `returns`): opened
  again while the game goes on, the app is in the town and has left it,
  as before, and now comes last and unpaid for it (not changed here).
- **A game emptied is closed only once a send of its room has gone out
  since its last person left** (`Game::sent_since_anyone_went`, as Bridge
  Wars' games and the tables have had it since 2026-11-18; found in the fix
  pass's runs, and in the checker's pictures before them): closed in the
  frame they left, as the server did with everyone gone from the results
  and, since this lane, from the building, replicon wrote neither the
  board's going nor its hiding to the device that had just left its room,
  which kept the board for good; the next game of House Builder it played
  had two boards to follow and followed neither, "0/8 Players" and
  "Waiting for players..." in its lobby and nothing of its rounds
  (`follow_round` follows a board only while there is one). Closing it a
  frame later did not do: the server runs 60 frames a second and sends 15
  times. A lobby that is called off waits for the send too.
- **Once found it is final**: the bar's Cancel does nothing while "Game
  Found!" is up (`search::final_once_found`), as it does under the black
  screen after, where a press would have taken the bar away and the game
  been gone into a moment later all the same, with no black screen (with
  the computer, it took the seat). Asked all the same, the server lets a seat
  go, fee back, while two others are left in it, and with only one other
  holds it to the game (mine: nobody told "Game Found!" is left searching
  alone again, which their device would not show).
- **Offline it cannot be played**: the selector's card says "Online only"
  in its band (`games::online_only`, as Blend In's did in its price), and
  the device's own host of a game is behind the same switch.
- The lobby's board says "2/2 Players" while it is found, as many seats as
  there are.

Checked: unit tests of the rules in `roundtown_net` (the waits, the
prizes for two to eight, the placings with whoever left) and the server's
(`house_builder_of_people_alone_never_goes_in_with_one_and_waits_15_s_for_two_and_10_for_three`,
`nobody_holds_house_builder_up_by_joining_and_leaving_over_and_over`,
`whoever_leaves_house_builder_while_it_is_built_comes_last_unpaid_and_the_one_left_builds_on_to_its_end`,
`leaving_house_builder_s_lobby_gives_the_fee_back_unless_it_calls_the_game_off`,
`a_device_gone_as_house_builder_is_found_has_its_fee_back_as_the_game_is_called_off`).
Run hidden on the desktop against a server on this PC, by day: two
copies, the first searching alone for 34 s with nothing begun ("Searching
(1/8)", 0:30), the second coming and both found 15.0 s after it and in
1.5 s later, then a whole game of two: a house each, each house visited
and rated by the other ("1 of 2", "2 of 2"), 5 stars and 4, "You won!"
with +400 and "You came 2nd" with +0 on the results, coins 1,300 and 900,
SR 600 to 760 and to 630 (a newcomer's climb: a last climbs 30). Three
copies coming 10 s apart, found 10.0 s after the third, "3/3 Players"
(two of them then leaving in the building were rated last, 30 each).
Two who stayed while a third came and went
25 times (its fee back each time): in 12.9 s after its first going,
while it kept on, it caught in the game as it was found and let go of,
fee back (a run from before the bar's Cancel did nothing once found:
the server's own rule).
Cancel pressed on "Game Found! (2/2)" did nothing (the bar as it was,
still red), and both went in; both leaving at once, it was given up,
nobody paid, both rated last. Offline the card says "Online only" in a
grey band, and a tap on it starts nothing. After the integrator's
decisions the same day, hidden again against a server on this PC (the
checker's scripts and the lane's): one of two leaving as the building
began, the other built on alone through the five minutes and was paid
400 then, "You won!" over 0 stars each (`hb_farm`; its second round
left the new game's lobby at once, its script taking the last game's
results for the new one's, which is what showed the stale board below);
one of two leaving the lobby, the game called off, the one who stayed
1,000 again and the one who left 900 (`hb_lobby`); one of two whose app
quit on "Game Found!", the game called off and the fee back to both by
the server's log (the run kept no accounts, so the one that quit could
not be looked at again; a unit test has its coins); three, one leaving
the lobby, fee back to 1,000, and the other two building with 110,000
each; a whole game of two as before (`c_two`, its waits skipped); and
House Builder played twice in one session, its first left last from the
results: "0/8 Players" and nothing of the second's rounds before the
emptied game's close waited for a send, "2/2 Players", "Match found!" and
the theme and the clock after it. The server's log says each coming and
going and whether it began the wait again.

Not seen on a phone. Mine: a found search final on the device, and the
server letting one go only with two others left; eight at once; the
prizes the eight-seat list's first places for any count; whoever left
last and unpaid, their house not visited; called off with fewer than two
in the lobby, and its stayer to the town; "Online only" in the band. The
integrator's, after an independent check the same day: the one left
builds on to the end; a lobby leave a quit before play, but not one that
calls the game off; the fee back to a device gone as it was brought in;
the eight-seat list as it was.

## The house chosen, its floors unlocked out of the purse (2026-12-06)

Hajun, 2026-12-05, of the house as a setting of the plot (`docs/bag.md`,
at the top): Home Builder gets the same flow, the house picked as Square
or Flat, floors unlocked out of the game's purse, no houses in the game's
shop. Once the words that open the build have gone from across the screen
(the theme, 4.5 s, then the purse, 3.5 s: `builder::Game::opened`; at
first the window stood over them, until a check later that day), "Choose
your house" comes up over your plot of the game (`build::house::window`,
while `builder::Building` is), the house stands with one floor and is picked up in edit mode; the gear over it
opens its settings, and a floor is unlocked out of the purse, 1,000 the
second and on up to 100,000 the tenth (`Bag::unlock` with the purse),
which leaves the game with it, as everything of a game's bag does. The
bag's window sells no houses there either (`bag::panel::HOUSES`), and the
game's rules refuse to buy or sell one (`roundtown_net::builder`). Nothing
new is sent for it: a change reaches the server as a thing taken and one
put down, and the server counts a house at what its floors cost to
unlock (`floors_worth`). The computer's builders and their 64 houses are
as they were. In a game the "Editing Mode Enabled" plate, which stands
under the game's time and theme, is down while a window of the house is
up, being in its title row there (`customize::plate_up`, mine).
`homebuildersgameevent.md` has the new lines. Checked hidden on the
desktop, offline by day and by night: the fee, a purse of 117,000 and of
150,000, the window, the Flat House chosen and carried, a floor unlocked
(117,000 to 116,000, 150,000 to 149,000), your own coins untouched; and
online with one copy against a server on this PC by day: searched for
from the town, the server's purse of 103,000, the Flat House, its second
floor unlocked (to 102,000) and stood, then a Square House, nothing
refused in the server's log. Never on a phone.

## Everyone in a game is called by their rank (2026-12-03)

Hajun's ask about every rated game (`docs/ranks.md`, at the top): in Home
Builders' lobby and on its plots each person is "Bronze Hajun", as the
computer's builders are "Gold Ddong", over their head, in the visits'
words and on the leaderboard that pays; written by the server as everyone
goes into the lobby together (`builder::bring_in`, by the tier each went
in at), which sends the game's seats again for it (`builder::Seats` went
out only as their number changed), and their own name again back in the
town. Nothing else of the game was touched, and `homebuildersgameevent.md`
is as it was. Checked by a server test alone
(`someone_searching_for_house_builder_stays_in_the_town_and_goes_into_its_lobby_with_the_computer`,
which looks at the seat's name now); never in the desktop build.

## Searched for from the town, and into the lobby together (2026-11-30)

As every game on the selector is since that day (the top entry of
`docs/minigames.md`): choosing Home Builders seats you and leaves you in the
town under the search's bar, "Searching (1/8)". Ten seconds after the last
person joins (since its opening until then), the computer takes every seat
left in the one moment ("Game Found! (8/8)"; one at a time, 5/7 s apart,
until then), and 1.5 s later everyone goes into the lobby together, "8/8"
for its 2 s, and on to the plots. Cancel gives the fee back (a House Builder
refund, `coin_changes.reason` "House Builder refund", where none was ever
given before). Checked by a server test
(`someone_searching_for_house_builder_stays_in_the_town_and_goes_into_its_lobby_with_the_computer`);
not in the desktop build.

## Built as your plot of the town is, with a purse, and the computer's players build (2026-11-29)

Hajun: "i want the housebuilder minigame to use all the assets same as when
ur editing a house in the lobby, as well as the painting feature/house edit
feature - all same, and maybe each round start with random coin amount
between $100k~$150k. so players need to buy with that minigame selected
amount of coin, and can paint too, and also the camera should be similar
camera mechanic as lobby too where the camera stays within the border of the
house and nothing become transparent. and also the interactables all same
too. and make the ai bots also make some kinds of various houses."

- **The purse** (`roundtown_net::builder::budget`): one of sixteen amounts
  from 100,000 to 150,000 coins by even steps, each to the nearest thousand,
  the same for everyone in a game and drawn afresh for each. It is the
  game's lot (`Round::theme`, drawn at random as a game opens), whose low
  half was already the theme: the high half is the purse, so every device
  works it out as the server does and nothing new is sent. Said across the
  screen as the theme goes ("You have {coins} coins to build with",
  `words.house_builder.purse`), and shown on the coin plate top left
  instead of your coins while you build (your coins again for the visits
  and the results, your prize among them).
- **The bag is the game's** (`bag::begin_game`, `end_game`, `Stashed`):
  from the time to build until the game is over, your own bag is put aside
  and one of the game's takes its place, empty, no gems, with the purse
  (`Bag::purse`). Everything that works on a bag works on it as offline,
  on this device alone, whether online or not (`Bag::speaks`): nothing of
  it is asked of the server about your account, nothing of it is written
  to `bag.json`, and whatever the server says of your own bag meanwhile is
  your own bag's, put aside (`bag::hear`). Back in the town, your own bag
  is back (once nothing of the game's is left on its plot, so that nothing
  of one is stood on the other's plot: `stand::find_home`).
- **The shop is the bag's window** (`bag::panel`, `opens_here`), from the
  bag's button round the jump button, shown on your plot while you build:
  every building there is (95: 22 houses, 5 doors, 2 windows, the rest
  furniture and decorations), no cars, each for what it is worth in coins
  (`builder::price`: its rarity's price, the gem houses too), out of the
  purse; Sell gives all of it back (**mine**: the town gives half; in five
  minutes of building a mistake should cost nothing). What you own is what
  you have bought in the game. The hammer and its free shop of House
  Builder's 19 are turned off (`shop::HAMMER_SHOP`).
- **Your plot is a town's plot** (`build::game_yard`): a 24 m square, the
  size of one in the town, in the middle of your island (40 m across), its
  front to -z, everything put down kept inside it, the town's code all the
  way (`build::stand`'s `Home` is your plot of the game while it is on:
  `Home::venue`, `Home::in_game`, `builder::YourPlot`). So: out of the bag
  in front of you, edit mode on, the hand, the brush and the tick by the
  left edge, "Editing Mode Enabled", the plot's edges lit, dragged through
  things with the tick grey where it cannot stand, turned to the plot's
  45°, a house carrying what is in it, painted a floor at a time, binned
  back into the game's bag. Standing within 3 m of it counts as on it
  (**mine**: you arrive 2.5 m in front of it). Changed only while the time
  to build runs; what is in your hand as it runs out is put down where it
  is if it can stand there, and otherwise put back (`stand::leave`; until
  now anything out was put down wherever it was).
- **Where you arrive** (`builder::arrival`, both sides): in a row in front
  of the plot, 2.5 m out from its front edge, 1.6 m apart, facing it
  (**mine**: until now a ring 6 m round the island's middle, where the
  house now stands).
- **What you put down goes to the server as always** (`Ask::Put`, the
  plot's space being the island's), and so does what is painted of it
  (`Ask::HouseBuilder(Paint)`, new at the end of `Ask`); the server keeps
  it and tells every device in the game that asked
  (`Ask::HouseBuilder(Watch)`, sent on `Tell::Joined`;
  `Tell::HouseBuilder(Painted)`, new at the end of `Tell`), the piece known
  by its plot, kind and where it stands, as its `Built` says (`build::
  Coated`). **No new protocol** (27 still): an app from before (APK 62 to
  64) plays on, building the old way and seeing everything unpainted.
  The server lets nothing stand on a plot that is not a building or that
  would take what stands there past the purse (`Game::spent`).
- **The camera** stays in a house with you on a plot of House Builder's,
  as in the town (`indoors::IN_HOUSE_BUILDER`), and nothing goes
  see-through there (`see_through::IN_HOUSE_BUILDER`, off). Blend In's
  houses go see-through as they did.
- **What works**: sitting and lying down, the lamp switched, the sink and
  the bathtub run, storage and the piggy bank (with the game's coins), the
  treadmill and the fan: on a plot of House Builder's as in the town
  (`rest::rests_here`). Everyone's to sit on; what is switched, run or
  kept only on your own plot (the others' are House Builder's pieces,
  `Shadow`, nobody's to use), and only on your device.
- **The computer's players build** (`roundtown_net::builder::designs`,
  laid out by `build::designs`): 64 houses, four for each theme, laid out
  ahead of time by the game's own rules (`premade_check::faults_with`, on a
  builder's plot as the game reads it): a house the theme likes, toward
  the back of the plot, a door in its front wall to one side of the middle,
  windows round it, furniture of the theme against the walls of each
  floor, a table with chairs in the middle, small things on the tables and
  counters, paintings, things on the lawn, and the house painted in one of
  the theme's colours, each floor a shade of its own. Each bot builds one
  for the game's theme that nobody else in the game is building while one
  is left, all of it down as building begins (offline `builder::
  build_for_bots`, `BotBuilt`; online the server's `build_for_bots`).
  Every taste is mine.
- **The computer's players rate what they see**
  (`roundtown_net::builder::quality`, `stars`): a plot with no house about
  1 star, a house 2, up to 5 with a door, sixteen things, ten kinds of thing
  and six painted parts; and a spread of a star and a fifth either way,
  thrown for each (Hajun's rule for bots). Until now they rated at random,
  and built nothing. **Mine.**
- **The made-up lots' checker** (`premade_check`) has become what holds the
  designs too: its limits a parameter (`Rules`), a painting on a wall held
  to its wall as a door is, and a house's parts upstairs painted by the
  names the game gives them (`Model::parts`, `plain_wall@2`).
- **Checked**: `cargo test --lib` (640, among them the 64 designs held
  to the rules again as the file has them, `build::designs::designs_bake`,
  and a game's bag, `bag::tests::a_game_s_bag_is_this_device_s_alone...`),
  `-p roundtown_net` (318, among them `builder`'s seven), `-p
  roundtown_server` (144). In the desktop build, hidden, by a throwaway
  driver taken out again: offline twice (the purse 117,000 and 130,000,
  said across the screen as the theme went; the shop of buildings at their
  coins, no cars; nine things bought, a 10-floor house among them, the
  purse from 117,000 to 13,150; a sale back for all of it; a house, a door
  and a lamp put down, the couch's tick grey against the door and so not
  put down; the door painted with the brush; edit mode's plate, buttons
  and lit edges; the lamp switched on by its bubble, one light lit; the
  camera in the house with you, nothing see-through; a double bed in hand
  as the time ran out put down where it was; all seven bots' houses at the
  visits, 13 to 30 things each, painted; sat on a bot's couch; the results;
  and back in the town your own bag, ten gems and all, and your coins);
  and the plate again, under the game's time and theme. Two copies against
  a server on this PC: the purse 123,000 on both and on the server, the six
  bots' houses down as building began, painted on both; one copy's house,
  its front wall painted blue, seen in that blue by the other at its visit.
- **Deployed** with another session's fees and prizes (`docs/minigames.md`):
  the VM runs sha1 492ec69b since 10:16:30 UTC on 2026-11-29, the one
  before kept as `roundtown-server.prev-2026-11-29`; nobody connected
  before, this PC's account online after, the journal clean. Nothing of
  House Builder has been played on the VM.
- **Not checked**: anything on a phone (in APK 65, built and pushed with
  it at Hajun's ask, `docs/building.md`, and not put on a phone);
  an app from before against the new server (APK 62 to 64 send nothing new,
  and should play the old game, arriving once put back to the new row in
  front of a plot); two people building at once on the VM.
- **Mine, all of it but what Hajun said**: the purse's sixteen steps and
  its thousands; a full refund; no cars in the game's shop; the plot's size
  and where everyone arrives; within 3 m counting as on the plot; what is
  in hand at the end; the purse on the coin plate only while building; the
  plate under the time; every taste and colour of the bots' houses; the
  bots' ratings. Every one is a number or a switch: `builder::{LEAST,
  MOST, budget, sell, arrival, quality, stars}`, `designs::TASTES`,
  `shop::HAMMER_SHOP`, `indoors::IN_HOUSE_BUILDER`,
  `see_through::IN_HOUSE_BUILDER`.
- To lay the bots' houses out again (after a model changes, say):
  `RT_BAKE_DESIGNS=1 cargo test --lib designs_bake -- --nocapture` (about
  six minutes), then build again, and deploy the server, which builds
  them online.

## The 56 downloads three times their size (2026-11-25, afternoon)

Hajun: "i think i told u to scale some of the models in mybuilds/newones by
2.5x, but i meant 3x. check which ones u scaled in that folder"; told which
(all 56 of `mybuilds/newones` but their own `bathtub`, `cabinet` and
`end_table`), "ye do that and adjust the seats and treadmill area".

- **Made 1.2 times as big again** in their own `.blend` files, about the
  middle of the world, which is each one's origin, and exported as before
  (`blender/grow_downloads.py`): as if `scale_downloads.py` had been run
  at 3 in the first place. So what stood on its origin still does, the
  Painting stood up and the Treadmill set on its origin are as they were
  but bigger, and each keeps its object's name, material and picture.
  Their three are untouched.
- **Checked against the files before** (kept in the scratchpad): each new
  `.glb`'s box 1.2 times the old one's on every axis, to a millimetre; the
  same triangles, materials and pictures byte for byte; one node with no
  transform. The shop's pictures are framed to fit the model
  (`render_thing.py`), so they were not rendered again.
- **Sizes now**, some of them: the bed 4.4 by 5.9 m and 2.5 high, the
  couch 5.0 by 3.7, the fridge 3.6 high, the grandfather's clock 4.1, the
  coat rack 3.7, the chair 1.9, the stool 1.1, the table 3.6 by 1.9, the
  round table 3.8 across, the treadmill 1.9 by 3.7; a hamburger 32 cm.
- **The places to rest on them were measured again** (`rest.rs`, and
  `docs/town.md`), and **the treadmill's belt** (`working.rs`).
- **The made-up lots no longer fit** with them, and are turned off the
  same afternoon (`docs/land.md`, at the top).
- **Not checked**: what was put down before on anyone's plot grows where
  it stands, and is not checked again: two things that stood close may
  now overlap, and a tall thing by a wall may reach into it.

## The Square Houses of three to ten floors: an underside turned out (2026-11-25, morning)

Found while the made-up houses were furnished upstairs (`docs/land.md`, at
the top): in each of Hajun's Square Houses of three to ten floors, every
floor over the ground floor (`Floor_2`, `Floor_2.001`, ...) had a piece over
the foot of the stairs, 2 m by 1.25, whose underside looked up. The game
takes the room under a face that looks up for the inside of something solid
(`island::buried`), so that nobody could stand at the foot of either flight
and nobody got upstairs in any of them. The roofless ones of three to ten
floors were right.

- `blender/turn_floors_out.py` turns round, in each `Floor_2*` object, the
  flat faces of its underside that look up and of its top that look down,
  and nothing else, saves the `.blend` without leaving a `.blend1` beside it
  (the repository keeps Hajun's own) and exports the `.glb`. One face a
  floor: 4 triangles in the house of three floors, 18 in the house of ten.
- Each new `.glb` was compared with Hajun's before it took its place (a dry
  run to the scratchpad first): the same JSON but the buffers, the same
  nodes, placements, materials and triangles, the winding of those faces
  alone turned. No object has a modifier.
- Held by `premade_check::no_house_has_a_floor_or_a_ceiling_facing_into_itself`
  (every flat face of every part of every house looks out), which fails on
  the old model of three floors. Seen in the desktop build: walked up both
  flights of the Square House of three floors, and onto its top floor.

## The painting stood up, the treadmill set on its origin (2026-11-25, later)

Two of the downloads changed in their `.blend` files and exported again,
for the town's plots (`docs/bag.md` and `docs/town.md`, at the top of
each): the Painting a quarter turn about X, to hang on a wall facing out
(`blender/stand_painting.py`), and its shop picture rendered again; the
Treadmill lowered 0.109 m, which it stood over its origin by
(`blender/set_on_origin.py`). Their triangles are as they were. The
painting is a `Mount::Hanging` now, and 29 of the 59 are small things that
go on tops (`PieceDef::small`).

## The pieces grow by 76, which House Builder does not sell (2026-11-25)

What Hajun asked for the town's plots that night (`docs/bag.md`, at the
top) made `build::PIECES` 95 where it was 19: the houses of three to ten
floors and the Wide Roof House in `assets/mybuilds/`, and the 59 things
in `assets/mybuilds/newones/` (his downloads, `PieceDef::file` being the
file's name where it is not the kind's). House Builder being stalled, its
shop sells what it sold (`PieceDef::house_builder`, false for all 76;
`shop::offered`, `Tab::sold`), and its made-up lots keep to its pieces.
Two names changed in its shop with the bag's: the Two Floor House is
"Square House 2F" and the Roof Terrace House "Roof Terrace 2F", a test
holding a building's name in the bag to its piece's. What hangs from a
ceiling (`Mount::Ceiling`) is in `docs/bag.md`. The roof terrace of two
floors was exported again by Hajun on 2026-11-24 (22:14): 532 triangles,
where `premade_check::TRIANGLES` had 508; its table has every piece's
count now, and a house holds to four walls a storey but the roof
terrace's two lowest (`the_pieces_are_drawn_with_as_many_triangles_as_counted`).

## Fifty-six downloaded things, two and a half times as big (2026-11-24)

Hajun: "in mybuilds folder, in resizeneeded folder. there are a bunch of
cc0 assets i downloaded. they all need to be scaled 2.5x. make blender
file for each one, name the both the blender and rename the glb files
without the 'by CreativeTrio aodfoskof' in the same folder."

- **What they were**: 56 `.glb` files in `assets/mybuilds/resizeneeded/`,
  each `<name> by CreativeTrio - <id>.glb` as poly.pizza hands them out
  (made by FBX2glTF): one mesh under an empty called `RootNode`, the mesh
  a hundred times too small with a scale of 100 on its node, one material
  called `Material` (metal 0.4, rough 0.27) coloured by one picture, the
  same 128 square palette in all 56 (`House_Props_Diffuse.png`). Real
  sizes: the chair 0.63 m high, the fridge 1.2.
- **What there is now**, in the same folder: `<name>.blend` and
  `<name>.glb` for each, 112 files, the name the download's up to " by
  CreativeTrio" as it was, spaces, capitals and its own spelling
  ("Refrigirator") with it. The downloads under their long names are
  gone, as asked ("rename").
- **In each Blender file**: the one object, out from under `RootNode`,
  2.5 times as big about the middle of the world, **every transform
  applied**: at the origin, unturned, scale 1, a metre a metre. Its
  material and picture as they came, the picture packed into the file.
  Nothing else in the scene. The `.glb` is exported from it with the
  exporter as it comes. Made by `blender/scale_downloads.py`, kept, which
  does a whole folder of such downloads at a scale given.
- **Left as they came** (mine to say, his to change): each object's own
  name, which is not always the file's (`Mouse` in "Computer Mouse",
  `Potted_Plant.000`, `doll`); where each has its origin, which for many
  is not its middle (the bed's is 0.7 m off the middle of its width, the
  desk's and the dresser's near one end) and for the treadmill 11 cm under
  it, where a piece of the shop's has its origin at the ground in its
  middle; which way each faces; and the palette, which is the kind of
  material the Soft Couch had until today (below): paint would tint these
  and not colour them, and each is many colours on one material, so a
  plain material apiece would be several.
- **Checked**: each `.glb` against its download (its box 2.5 times the
  download's on every axis, the same triangles, the material's numbers,
  the picture byte for byte, one node with no transform); every `.blend`
  opened again (one mesh object at rest, one material, the picture in
  it); all 56 rendered on one sheet, each with its colours. **Nothing
  loads them**: not in the shop, not seen in the game. They go into an
  APK as they lie (2 MB of `.glb`; the `.blend` files never do).
- **Sizes now**, some of them: the bed 3.7 by 4.9 m and 2.1 high, the
  couch 4.2 by 3.1, the fridge 3.0 high, the grandfather's clock 3.4, the
  coat rack 3.1, the chair 1.6, the armchair 1.8, the table 3.0 by 1.6
  and 1.2 high, the round table 3.2 across, the toilet 1.4; the small
  ones a mouse 20 cm long, a stapler 29, a wine glass 37 high. The hand
  rake is 3.6 m long.

## The Soft Couch's material is a plain one (2026-11-24)

Hajun: "also the couch model. i think its not a normal material in the
blend file. change it to a normal material with similar blueish color
instead of using whatever its using and reexport that blend model".

- **What it was**: the couch (`assets/mybuilds/softcouch.blend`, one mesh,
  one material, `furniture_texture`) took its colour from a picture, the
  asset pack's 1,024 square palette (`furniturebits_texture`, packed in
  the file), each face a spot on a strip of blues from `#467bbc` at the
  foot to `#7cc3e2` on the cushions' tops. The one piece of the shop's
  with a texture. Paint multiplies a texture ("textured as it was, so
  that a pattern is tinted", `build::paint`), so a couch painted any
  colour came out that colour times these blues, never the colour chosen.
- **What it is**: the same material, its picture taken out, its Base
  Color one blue, `#68a7d4` (linear 0.1381, 0.3864, 0.655): the mean of
  the blues over the faces that can be seen, by area, the undersides left
  out. Roughness 0.5 and no metal, as before; the viewport's colour set to
  it too. The picture is gone from the file. Saved with no `.blend1`.
- **Exported** with the exporter as it comes
  (`export_scene.gltf(export_format='GLB')`): the same node, mesh,
  accessors and 636 triangles to the byte count (the file as it was,
  exported the same way first, came out byte for byte the `.glb` the game
  had), the material a `baseColorFactor` and no texture, image or
  sampler; 23 KB where it was 39.
- **The shop's picture** (`softcouch.png`) rendered again from the file's
  own rig. The old one was rendered under the sky alone (found by trying:
  the rig's sun is in `glTF_not_exported`, which is hidden from renders,
  and with the file's lamp kept out too the old picture comes out pixel
  for pixel); under that a couch of one colour is a flat shape with no
  cushions to be seen, so this one has a little of the rig's sun, 1.2 of
  its 3.5, for the render alone, not saved in the file. **Mine.**
- **My calls**: one blue, where the old couch was a little lighter above
  and darker below (it is lit by the game's own light now, as every other
  piece is); **the material keeps its name**, `furniture_texture`, wrong
  as it now is, because paint is kept by a part's name and a couch
  already painted would lose its paint with another: a painted couch
  now shows the colour that was chosen. Renaming it (`couch`) is one
  word and that loss; his to say. The mesh keeps its UV map, unused.
- **Checked**: the file opened again (a Principled BSDF and its output,
  no image); the `.glb` read back; in the desktop build, hidden and
  offline, by a throwaway driver taken out again: the 64 couches of the
  made-up plots are drawn `#68a7d4`, no texture, opaque, where they were
  white times the picture, and old and new side by side from three places
  in a furnished house are within 9 of 255 in any channel wherever
  measured (the arm, a cushion, the seat, the front, the back). The unit
  tests as built before pass with the new file (the pieces' triangles are
  counted from the files). **Not seen on a phone, no APK built**: APK 54
  and older have the couch with its picture in them, and draw a painted
  couch tinted as before.
- Blender was open the while on another file of his
  (`square_house_roofless.blend`); the couch's was not, checked before
  each write.

## House Builder

One of the two games, in `src/builder.rs` (the other, Bridge Wars, is in
`src/arena.rs`: "Games", above). On screen it is called "Build Your Own
House" (`builder::NAME`), and "Home Builders" on its card in the game
selector, which since the night of 2026-11-07 is the way in
(`builder::Ask::Join`, as the House Builder's Play was); in the code it is
House Builder, after the NPC who offers it. The House Builder stands at
the door of a house in the town, when the town has one: `roundtownmap.glb`
as it is (its fourth version, 2026-10-31) has none, so there is no NPC in
it, and what follows about them holds for a town that has.
Since 2026-10-30 (Hajun: "for now just put the build house batte minigame
battle in front of one house"), the house nearest where the first seat
arrives, 2.5 m out from its door, facing out (`build::town`): in the new town
the first house up the straight road behind where you arrive, on its right
going out, whose door faces the ring round the pond. They are the body
everyone has, in the black top the old town had them in
(`builder::stand_house_builder`: the model's `body` material painted black,
which `playercharacter.glb` has not, so since 2026-11-01 they look like
everyone else), given a collider and their arms hung at
their sides like everyone else's. Until then they were part of the old
town's model, the node called `House Builder NPC` in `circlemap1.glb`, with
"BUILD TO IMPRESS" in raised white letters over their door (`buildtext`); a
node of that name in a town's model still stands where it is put
(`builder::find_house_builder`).

- **Talk to them as to anyone in the town** (above, "You can talk to anyone
  in the town"), and they ask whether you want to play their game for 100
  coins (`builder::pitch`): Play pays, and takes you to the lobby
  (`lobbymap.glb`); Later, or a tap anywhere else, does not. Without 100
  coins, Play is greyed out and does nothing, and they say you need them.
  Since 2026-10-31 (Hajun: "for the build minigame thing, use this same
  style ... play and later"); until then a speech bubble over their head,
  "Want to build a house?", opened a dialog with Cancel and Play, and on
  desktop Space talked to them.
- **The lobby counts players top centre** ("1/8 Players"). There is no server
  and no matchmaking: the computer takes the empty seats one at a time, one
  every 5/7 s, so the room is full 5 s after you arrive (`QUEUE_FILL`), with
  AIs named unlike anyone in the town, each paying its own entry. Until
  2026-10-01 all seven came at once after 5 s; Hajun asked for one at a time
  "just for now", standing in for real players joining. The room shows
  8/8 for 2 s, then everyone goes to a plot of their own (`Venue::Plot(seat)`).
- **Building lasts 5 minutes** (`BUILD_SECS`; 3 until 2026-10-01), with the time top centre, a random theme
  across the screen at the start and under the time throughout. You build with
  the hammer button (below); the computer's players build nothing.
- **Then everyone visits each plot for 15 s**, in seat order, yours first. At
  anyone else's, you give it 1–5 stars along the bottom of the screen (on
  desktop, keys 1–5 as well); nobody rates their own, and the AIs rate at
  random.
- **Then the results, as a leaderboard down the right of the screen**
  (`builder::spawn_results`; Hajun, 2026-10-08, in place of a dialog that
  only named the winner). Every house is placed by its stars, most first,
  a tie settled by lot (`roundtown_net::standings`; the lot for every place
  is my reading, the winner's was before), and everyone stands at the
  winner's plot. All eight rows: the place, the first three on gold, silver
  and bronze medals in bold (the game's font has one weight, Inter's
  Regular since 2026-11-13 as Bevy's own before it: the number
  is drawn twice, a hair apart), the name, the stars, and what the place
  paid. **Every place pays** (`rules::PRIZES`, Hajun's): +500, +400, +300,
  +200, +100, +50, +25 and +0, the computer's players too offline; online
  only people, into their accounts. **It is not a dialog**: you walk and
  jump round the winner's house with it up, and only a press on it is its
  own. Play again (another 100, greyed out without it, and lit up once the
  prize brings it) or Exit; nothing pressed, you are back in the town after
  15 s (`rules::RESULTS_SECS`), counted down on it. On desktop Enter plays
  again, and Escape frees the cursor for clicking it, as anywhere else. It
  slides in from the right, 52 wide and 62 tall in shares of the short side,
  which keeps it above a phone's jump button; online, names over heads that
  would show through it are put away (`tags::HidesNames`).
- **Building and visiting are seen as the town is** (above, "The camera
  stands where you zoomed it"): from behind you, or, zoomed all the way in,
  through your own eyes. From 2026-09-29 to 2026-10-09 a round button over
  the hammer (V on desktop) swapped first person for third while you built
  and visited; Hajun had it taken out when zooming in became the way into
  your eyes.
- **Tapping the time top centre skips to the end of the wait** — the build,
  or a visit. It is for trying the game out, and meant to go.
- **While a dialog is up you stand still, and presses reach only it.** On
  desktop the cursor is let go for as long as it is up and taken back after,
  if it was taken before (`cursor_for_dialogs` in `src/lib.rs`); Enter says
  yes and Escape no.
- **Everything a game spawns carries `builder::InGame`** — plots, AIs, the
  board, the stars, the results — and is despawned when you leave or play
  again. Only your own body comes back.
- **Testing on desktop:** posted clicks are dropped unless the real cursor is
  over the game window, but picking takes a finger's taps from
  `WindowEvent::TouchInput`, so writing those from a throwaway system presses
  any button the way a phone does. (Writing plain `TouchInput` messages does
  nothing: picking does not read them.) For the world, set every field of
  `editor::EditPointer` from the same system, after `read_desktop_pointer`:
  the real mouse over the window adds to its `travel` otherwise, and a tap
  reads as a drag. Bevy's `Screenshot::primary_window()` with `save_to_disk`
  lets the game take its own screenshots on cue.

## Building your house

> **Since 2026-11-22 the same code puts buildings down on your plot of the
> town** (`build::stand`, `docs/bag.md`). What changed here for it, and
> nothing else: where you are building is a `build::Site` (this game's
> plot while its time to build runs, as `builder::Building` says; or, out
> of a game, your plot of the town, a `Yard` that pieces are kept inside);
> a fresh piece is brought out by `build::bring_out`, which `take_chosen`
> calls as it did the same lines itself; and whatever of this game's looks
> for its own pieces looks for those that carry `builder::InGame` (the
> shop's "one house to a plot", the house a door goes in, the pieces told
> to the server, the pieces put down as the time runs out), so that a
> house standing on your plot of the town is no house of the game's. The
> town's own plots are not built on (`Islands::build_on`) but laid over
> (`lay_layer`). The game's tests pass as they did; the game itself was
> not played through that night.

While the time to build runs, a hammer button sits top right, below where a
button that went home sat in the town until 2026-10-31 (`src/shop.rs`). It opens the shop: a window under
the time, 65% of the screen wide, with a tab each for Foundation, Doors &
Windows, Furniture and Decorations, and a grid three across and two down that
scrolls (a finger drags it, a mouse wheel turns it). A tab that sells nothing
is not shown (`Tab::sold`): since 2026-10-03 that is Decorations, as none of
Hajun's pieces is one yet. The cross on its corner, a tap on the dark round
it, or `Escape` shuts it.

- **Tap a piece and it comes up in front of you as a ghost** — in nobody's
  way, with the tap menu open on it (`src/build.rs`). Only a house is drawn
  see-through as a ghost (`GHOST_ALPHA`, 0.65); everything else is drawn just
  as it will be once down (Hajun, 2026-10-01, after finding every ghost too
  see-through). A house comes up 3 m out from your
  edge (`HOUSE_IN_FRONT`), so that you see it whole; before 2026-09-30 it was
  0.6 m, like furniture (`IN_FRONT`), and its front wall filled the view.
  Drag it; the tick puts it down, solid; the bin throws it away. Tap it again
  later and it is picked back up, a ghost until the tick; all but the house
  you are standing in (since 2026-09-30), which from inside nearly every tap
  landed on: a tap goes through it (`build::untappable_from_inside`, which
  reads inside off its `Floor...` objects); and, standing in a house, all
  but what stands between the camera and you, which is see-through there
  and which a tap goes through as well (since 2026-10-09, in a house only
  since 2026-10-25; "The camera stands where you zoomed it"). Only one
  thing is a ghost at a time: the hammer is put away until it is down. On
  desktop the
  cursor is let go for as long as it is (`hud::WantsPointer`).
- **One house to a plot**, and doors, windows and what hangs on walls need
  one: the shop greys out what cannot be chosen, with the reason over the grid.
- **How each piece moves** (`build::Mount`): a house anywhere its whole
  footprint is on level land; a door or window along whichever wall of the
  house is under your finger, cutting its hole in it, a door standing on the
  floor and a window 22% of the way up its storey (`WINDOW_SILL`: 32% until
  2026-09-30, when Hajun asked for lower, first 25%, then 20%; then 22% on
  2026-10-01, "very slightly higher"). A window stays at that height: since
  2026-10-01 (Hajun: "lock the height movement of the window so it can just
  go sideways") it is dragged only along the wall, and up or down only from
  one storey to another, as a door is; a hanging, like the script's painting
  or clock (none is sold since 2026-10-03; `build::my_hanging` is ready for
  one of Hajun's), on either face of a wall; everything else carried over the floor the
  way a body walks — up a small step, through a door, up the stairs, never
  into a wall with any of its footprint. What you grab stays under your
  finger, on a wall as on the floor. A door, window or hanging follows every
  move of the finger, whether or not the finger is over the level it was
  taken hold of at (`editor::Edit::Drag`'s `to` is then `None`), and with
  the finger off every wall it follows along the plane of its own
  (`Wall::across_plane`). Until 2026-10-01 a window stopped dead both ways,
  dragged up past your eyes or over the top of its wall, and Hajun found it
  sticking.
- **Pieces go right up to the edges** (Hajun, 2026-09-30: "dont put too much
  margin"). Anything in or on a wall comes as near its ends, another wall
  meeting it (`Wall::joins`, read off the other `Wall...` boxes, so a window
  reaches the inside corner whichever wall runs on into it), and its storey's
  floor and ceiling as `EDGE`, 6 cm: a little more than the made windows'
  sills stuck out past their frames. Two pieces on one wall still keep
  `APART`, 0.5 m.
  Furniture goes flush against walls and other pieces, touching: it is
  tested at exact points (`Island::blocked`) rather than on the 0.25 m
  lattice bodies use, `TOUCH`, 1 mm, in from its edge, and a drag
  (`editor::carry`) that meets something closes the last step to it before
  sliding along it, across or along the piece's own turn, so that one turned
  45° slides along what it is square to. Before 2026-10-03 it was tested 2 cm
  out from its edge, and two of Hajun's cafe desks pushed together stopped 2
  to 6 cm apart. Before that, the lattice, a 0.125 m margin and the 0.25 m
  steps together left a gap of up to about 0.4 m.
- **Furniture snaps into line** (`build::snaps`; Hajun, 2026-10-03: hard to
  line up, "no snapping at all"). Carried within `SNAP`, 0.2 m, of a wall or
  another piece it is square to (turned the same, or a right angle off), it
  goes flush against it; and flush against another piece, it lines up with
  that one's nearer end, or its middle, within `SNAP` too, so that two desks
  go end to end in one line, or a desk lines up along another's front. Only
  what it could not be carried onto counts (a rug does not), each piece as
  the box round it, and a snap that would put it in something else, or off
  the floor, is not taken. Checked in a scripted run: the Cafe Desk Corner
  dragged toward 12 cm short of the edge's end and 10 cm off its line went
  to exactly flush and in line, and along its front to flush and level with
  its end.
- **Furniture always turns** (`build::turned_clear`; Hajun, 2026-10-09: up
  against a wall or another piece, it would not turn at all). Turned into a
  wall or another piece, it moves out of it as little as it takes, tried 16
  ways round (`ROOM_WAYS`), over the same floor and never through a wall, and
  snaps into line as a drag would leave it; with nowhere clear near enough,
  it turns where it is. Checked in a scripted run: the Cafe Desk Edge, long
  side flush against a wall of the Square House, turned 45° and came straight
  out 0.55 m. A house still turns only where it fits on the land.
- **Every door swings open by itself** (`build::swing_doors`: the Classic
  Door since 2026-09-30, three more since 2026-10-03, the Classic Window Door
  since 2026-10-04). Each is Hajun's, in `assets/mybuilds/`. A leaf, the
  part called `Door` (whatever is on it, a handle, a window's glass and bars,
  a child of it or joined into it), turns about its origin, the hinge, from 0, shut as
  modelled, through 90° (Hajun's call, 2026-10-01, after trying 135°, 180°
  and 170°) out of the house, to stand square to the wall. The Classic
  Double Door and the Glass Double Door have a second leaf, `Door.001`, as
  Blender names a copy, hung on the other side; both leaves swing out
  together. `Swing` in `build::PIECES` names the leaves and the angle, since a
  glTF says neither (`ONE_LEAF`, `TWO_LEAVES`); which way is out, the game
  works out for each leaf from which side of its middle its hinge is
  (`build::outward`), and it turns the leaf in the space the leaf hangs in,
  so a leaf on either side, or one modelled as another's mirror image, swings
  out.
  A door opens for anyone on the plot on its storey, AIs too, within 3 m
  of the middle of the doorway from outside and 1.5 m from inside
  (`SWING_OUTSIDE`, `SWING_INSIDE`: Hajun's rule, nearer from inside, going
  out; outside was 3.5 m until 2026-10-03, when Hajun found it opening too
  far off and asked for a little less, inside as it was); for a double door,
  of the middle of either leaf or anywhere between
  them (`nearest_leaf`), so that it opens for someone going through either
  leaf where a single door would. It stays open 0.5 m further
  (`SWING_HOLD`), swings open in 0.35 s (players run at 7 m/s) and shut in
  0.8 s. A ghost stays shut. Like every door the leaves are not solid: the
  hole is what counts. The single doors are 2 m by 3.35, the double doors
  3.8 m by 3.35: they fit Hajun's 5 m storeys, but a wall lower than 3.35 m
  has nowhere for them, and one would be thrown away there. Checked in a
  scripted run (2026-10-03, with 3.5 m outside): all four began to open
  3.46 m out coming in and 1.45 m in going out, the double doors walked
  through 0.8 m off their middle, and every leaf swung out of the house.
- **A house with a floor over another has a storey to each**
  (`build::Wall::storeys`), read off its `Floor...` objects: a floor with a
  body's height of wall under it splits every wall there. A door, a window or
  a hanging goes in the storey your finger is on (fresh from the shop, the
  one you stand on), as if that storey were a wall of its own, but only
  where it fits: a storey too low for it takes none, and it goes in the
  nearest storey that has room. A floor level with the top of the walls, like
  the Flat House's flat top, closes the storey under it. That is how
  the Roof Terrace House has windows downstairs only: its walls stop at its
  upper floor, and the 1 m parapet round the terrace is not a wall. A window
  asked for on the terrace goes in the ground floor wall you face, and one
  dragged up there stays under the terrace floor.
- **Nothing goes in a wall where the stairs go up it** (Hajun, 2026-10-01).
  Whatever is built into a house besides its `Wall`, `Floor`, `Roof` and
  `Gable` parts (the `Stairs`, or anything else, such as a parapet) counts
  where it stands against a wall, like another wall meeting it
  (`Wall::joins`): no door, window or hanging goes over the box it fills
  there. In the two floor houses the stairs run the length of the right-hand
  wall (Blender +X) up to the upper floor, so that wall takes nothing
  downstairs, and the back wall nothing beside the top of them; over the
  stairwell, upstairs, a window can still go. Fresh from the shop, a piece
  goes on the storey you stand on of the wall you face, or failing that of
  the next nearest wall, and only then on another storey: in a scripted run,
  facing the stairs downstairs, a square window and a classic door both came
  up on the front wall.
- **What is down is part of the plot** (`island::Islands::build_on`): walked
  into and stood on. Houses (walls with their holes cut) and furniture count;
  doors, windows and hangings do not, the hole is what counts; ghosts never
  do. A window's hole, though, is filled with a box the size of it
  (`build::pane`), its glass as far as bodies go: drawn open, shut to them,
  so that a window is never a way in. A door's hole is open to bodies.
  Standing in a house, what stands between the camera and you is
  see-through, and a tap goes through it; outside it, on the plot, nothing
  is (above, "The camera stands where you zoomed it").
- **When the time runs out**, any ghost is put down where it is and nothing
  can be changed any more. Nothing is saved: every piece carries
  `builder::InGame` and goes with the game.
- **The shop sells only Hajun's own pieces, in `assets/mybuilds/`** (their
  call: houses, doors and windows since 2026-09-30, everything since
  2026-10-03, "just keep mybuilds assets"). The Foundation tab is the four
  houses, and Doors & Windows is the Classic Door, the Classic Window Door
  (`classic_door_with_window`, since 2026-10-04; the name is mine, kept as
  short as "Classic Double Door" so that it fits a card on one line), the
  Classic Double Door,
  the Glass Door and the Glass Double Door (since 2026-10-03),
  the Square Window (2 m by 2) and the Wide Window (3 m by 2). Furniture is
  their Single Bed (`singlebed`, since 2026-10-03), 2.3 m wide with a red
  blanket (pink until Hajun recoloured it, 2026-10-04), and Double Bed (`doublebed`, `build::my_floor`, since 2026-10-01),
  3 m by 4.5, 0.95 m high, a jump to get onto, made of stacked boxes whose
  touching faces the game reads correctly; and, since 2026-10-03, their Cafe
  Chair (`cafechair`), a round seat 0.75 m up in a wooden ring, with a curved
  back to 1.375 m, on four splayed legs; their Circle Table
  (`circletable`), a round top 2 m across and 1.2 m high on a pedestal; and
  their Cafe Desk Edge and Cafe Desk Corner (`cafedeskedge`,
  `cafedeskcorner`), counters 1.5 m high, 2 m by 1 and 1 m by 1, one mesh
  each with a wood front, a cream top and a dark plinth, and since
  2026-10-04 a grey strip along the top's edge (`desktopedge`); and, since
  2026-10-13, their Soft Couch (`softcouch`, blue, 3.75 m; the name on the
  card mine), coloured by a palette texture embedded in its glb, the only
  texture in the game (a plain blue since 2026-11-24: the entry of that
  day, at the top); and since 2026-10-16 ("add streetlamp as one of the
  furnitures"), their Street Lamp (`streetlamp`, the name on the card mine),
  the lamp the town's are, 7.4 m tall, lit at night as they are (`lamps`).
  Its `.blend` was a copy of the town's with everything but the lamp taken
  out, all but the House Builder's armature and two road path empties,
  which were then taken out of it too, and it had no picture: it was given
  the thumbnail camera, sun and sky every piece has and its picture
  rendered. Nothing is in Decorations.
  On 2026-10-16 Hajun had ten pieces taken out of the game, their files
  deleted (`.blend`, `.glb`, `.png`): the Three Leg Table
  (`threelegcircletable`, of 2026-10-03) and nine of the ten added on
  2026-10-13, all but the Soft Couch: the Frame Bed (`Bed_Single`),
  Nightstand (`NightStand_2`), Wooden Chair (`wooden_chair`), Cabinet
  (`Cabinet_medium`), Fridge (`Kitchen_Fridge`), Oven (`Kitchen_Oven`),
  Large Oven (`Kitchen_Oven_Large`), Bathtub (`Bathroom_Bathtub`) and
  Bathroom Sink (`Bathroom_Sink`). Pieces go over the network by their kind's
  name, and one this app does not sell is skipped (`build::raise_shadows`),
  so an older app's on a plot does no harm.
  The script's pieces are no longer in `build::PIECES`: its five houses,
  three doors and three windows since 2026-09-30 (Hajun deleted their files
  on 2026-10-03, all but the tall window's), and its furniture and
  decorations since 2026-10-03 (bed, chair, table, sofa, kitchen, bookshelf,
  armchair, wardrobe, nightstand; flower pot, potted plant, rug, floor lamp,
  vase; and the hangings, painting, clock, mirror and wall shelf). Their
  files are still in `assets/build/`, which the APK leaves out
  (`<dir>build` in `assets-left-out.txt`), and the script still makes them
  if run again.
- **The script's pieces are Blender models, made by `blender/make_build_items.py`**
  into `assets/build/` (`.blend`, `.glb`, and the `.png` the shop shows). Run
  it again to remake them. They are drawn at real size, which suits the
  players (1.7 m to the top of the head), and its `SCALE` is 1 since
  2026-09-29. It was 2.5 for a day, to give the third-person camera room
  indoors; Hajun then asked for the pieces to make sense next to the players.
  The cottage is 6 m square with 2.8 m walls, a door is 2.3 m high, and a
  mattress is 0.55 m off the floor: it was low enough to step up onto, until
  the step limit went to 0.5 m (2026-09-30), and now takes a jump. Indoors
  the camera no longer comes in close behind you (since 2026-10-09): zoomed
  out, it stands outside the house, and the walls between fade.
- **`square_house` is Hajun's own model, and is loaded as they made it.**
  `assets/mybuilds/` holds their `.blend`, the `.glb` exported from it and the
  `.png` the shop shows; the piece is `my_house(...)` in `build::PIECES`, and
  `PieceDef::dir` sends the game there rather than to `assets/build/`. It is
  12 m square with 5 m walls (6 m until Hajun reshaped their houses on
  2026-10-01). There is no
  conversion step, and there must not be one: the file itself follows the
  rules. It has four `Wall_` boxes (plain boxes, so no bevels on walls: the
  game remakes every `Wall` as one to cut holes), two closed `Gable_` shells,
  `Floor_1`, `Roof`, the other houses' three materials, and the camera, sun and
  sky the shop picture is rendered with (in the `glTF_not_exported`
  collection, which the exporter skips, with the reference `Icosphere`).
  To change it: edit the `.blend`, export it (File > Export > glTF 2.0, `.glb`,
  defaults, over `square_house.glb`), and render it from the camera (F12) to
  `square_house.png`.
  What went wrong before it followed the rules (2026-09-30): fused walls, so
  every door was thrown away; no materials, so a part loads as glTF's default,
  fully metallic, near-black by the loader's code (not rendered to check); and,
  when the gables were split off as open shells, a doorway that could not be
  walked through (see "A solid has to be a closed shape"). Checked with a
  player walked in through a door and back out, from the file as it is.
  Blender is at `C:\Program Files\Blender Foundation\Blender 5.2`.
- **Three more of Hajun's are built from it, two of them with two floors.**
  As reshaped on 2026-10-01: `square_house_two_floor` ("Two Floor House")
  has 10 m walls and a `Floor_2` 5 m up over all but a 2 m stairwell along
  its right wall (Blender +X), where a solid `Stairs` block climbs from 1.25
  m in from the front to a landing at the back: 25 steps of 0.2 m, under the
  step limit. `square_house_roofless_two_floor` ("Roof Terrace House") is
  the same with no roof or gables: its `Wall_` boxes stop at the upper floor,
  5.1 m, and a `Parapet_` on each, tapering on the outside from 0.5 m thick
  to 0.25, stands 1 m round the terrace. `square_house_roofless` ("Flat
  House", "Roofless House" until 2026-10-01) has one floor, 5 m walls and a flat `Floor_2` on top level with
  them. On 2026-10-01 Hajun had modelled the terrace's walls with the taper
  on them; since the game remakes every `Wall` as a plain box, the tapered
  tops were split off into the `Parapet_` parts, and its stairs, called
  `Cube`, were renamed `Stairs`. The two floor house's `Stairs` has every
  face twice over, all facing the same way: harmless, as the game merges
  surfaces met twice at one height, and left as modelled. Earlier fixes
  (2026-09-30): the stairs had no material, and `Gable_front` was inside
  out, as it still is in `square_house.blend`, where it is buried in the roof
  and harmless. Their thumbnail cameras are fitted to each house.
  The glTF loader turns every model half round: Blender's (x, y, z) is
  (-x, z, y) in a piece's own space in the game, front toward -Z.
- **`classic_door` is Hajun's too** (2026-09-30): `Frame`, and `Door` with
  its origin on the hinge and `Door_handle` its child, on the outside (-Y),
  and since 2026-10-04 `Door_handle.001`, on the inside.
  Fixed in the file: it was modelled with the frame's front at the origin
  (0 to 0.5 m back), so everything moved 0.25 m back to centre the frame on
  it, as a door's origin is the bottom middle of the hole, halfway through
  the wall; `DoorFrame` was renamed `Frame`; and its thumbnail camera, copied
  from the square house with the render path still `square_house.png`, was
  fitted to the door and pointed at `classic_door.png`.
- **So are `square_window` and `wide_window`** (2026-09-30): `Frame`,
  `Glass` (alpha 0.2, blended, so it exports see-through) and bars. Fixed in
  the files the same way as the door: modelled round their middles and from
  the origin backward, they were moved up 1 m and back 0.25 m so the origin
  is the bottom middle of the hole, halfway through the wall; `GlassFrame`
  was renamed `Frame`; the frame and bars, which had no material, were given
  `window_frame`, Blender's own default look (grey 0.8, roughness 0.5), which
  is how they showed in Blender; and the thumbnail camera was fitted and
  pointed at each one's own `.png`. The wide window's left bar is 5 cm nearer
  the middle than its right one (-0.45 against 0.5 m), as modelled.
- **So are `classic_double_door`, `glass_door`, `glass_double_door` and
  `singlebed`** (2026-10-03). They came following the rules: `Frame` parts
  round the hole (split in two halves on the double doors), each leaf's
  origin on its hinge, the origin of the whole the bottom middle of the hole
  halfway through the wall, a material on every part, and the glass blended
  at alpha 0.3. Each `.blend`, copied from an earlier one, still rendered to
  that one's picture (`classic_door.png`, `doublebed.png`), so its thumbnail
  camera was fitted and its own `.png` rendered. The glass door's spare
  handle parts are in `Collection.001` and `.002`, which no scene holds, so
  they are not exported; the handle that shows is joined into the leaf.
  The two cafe desks and the two round tables came the same way
  (2026-10-03), with no picture yet and their render still pointed at
  another piece's (`square_house.png`, and for the Circle Table, copied from
  the other, the Three Leg Table, since removed, `threelegcircletable.png`);
  only the camera and the path were
  changed, and each `.glb` is Hajun's export. A round table's camera is
  fitted to its corners rather than its box, which a disc does not fill: fitted
  to the box, the table came out small in its card. The Circle Table's
  pedestal is open underneath and at its top, under the table top, as
  modelled: harmless there, since the top fills those heights over it.
- **So is `classic_door_with_window`** (2026-10-04): the Classic Door, saved
  as a copy, with a window cut through its leaf, glass (`Cube`) and two bars
  (`Cube.001`, `.002`) across it. **What hangs on a leaf must be its
  child:** the glass and bars came parented to nothing, and would have stood
  in the doorway while the leaf swung away. They were parented to `Door`
  keeping where they are (Ctrl+P > Object), which changed nothing else in
  the export, and the render path, still `classic_door.png`, was pointed at
  its own picture. The same day Hajun recoloured the beds' blankets and the
  Circle Table's top, and their pictures were rendered again.
  **Don't mirror a part with a negative scale; apply it.** The glass double
  door's right-hand leaf and frame half came as the left-hand ones with a
  scale of -1. Blender draws that fine, but Bevy draws a mirrored part of a
  double-sided material lit inside out: in the game that half's frame came
  out about a quarter darker than the other half's. The mirror was applied to
  their meshes, their faces turned back to face out (Object > Apply > Scale
  does both), and the file exported again.
- **Keep a piece's mesh light.** The plot's shape is every triangle of every
  piece down on it, and a body tests every triangle in the 2 m square under
  it several times a frame. A Cloud Sofa made from Hajun's photo
  (`assets/cloudsofaimage.png`) was in the shop for part of 2026-10-03, kept
  to 7,680 triangles for that (a first version had 31,000, and 123,000 with
  its Subdivision modifier applied), and went with the other assets Hajun
  cleared out that day. The glTF exporter's defaults leave modifiers off, so
  the game gets the mesh as it is, not as a Subdivision modifier shows it in
  Blender. That cuts both ways: the Cafe Chair's legs are one leg and an
  Array modifier, and its first export had one leg. It was exported again
  with Apply Modifiers ticked (`export_apply`), which is how to export it
  after changing it. And a pale, matte piece comes out as one flat shape in its shop
  picture: the thumbnail sun sits in `glTF_not_exported`, which is not
  rendered, so only the even sky lights it; the sofa's picture was rendered
  with the sun linked into the scene.
- **Every material has to reach an output set to All, through a Principled
  BSDF**, or the glTF exporter writes it bare (`{"name": ...}`), which glTF
  reads as white and fully metallic. Eight of the ten pieces of 2026-10-13
  (all but the Couch and the Cabinet) came from Blender with two outputs to
  each material, the Principled BSDF on one set to EEVEE and a Diffuse BSDF
  on one set to Cycles, and their exports had no colour at all; and the
  ovens' glass was a Transparent BSDF, which glTF has no way to say. Fixed in
  their `.blend`s: the EEVEE output set to All (the Cycles one left as it
  was), the glass made a Principled BSDF in its own tint at 0.3 alpha,
  blended, as Hajun's windows' glass is; then exported with the defaults,
  which gave the same nodes and vertices byte for byte, and their pictures
  rendered with the thumbnail camera, sun and sky every other piece has,
  added to each file. Those eight were all taken out of the game on
  2026-10-16, but the lesson stands: check a new model's exported materials
  (`pbrMetallicRoughness` in the glb's JSON) before selling it.
- **Nobody gets in through a window** (since 2026-09-30, when Hajun found
  they could). Their windows came up 1.28 m up (in 6 m walls), a jump reaches 1.64 m, and
  at 2 m tall a window is taller than a body, so with the hole open a jump
  onto the sill walked you straight in. Now the hole is filled for bodies
  (`build::pane`): checked in a scripted run, a player running at a square
  window and jumping for 4 s got its feet to 1.61 m and never past the
  outside of the wall. Before that, with the made windows, a jump could get
  a player in even through a small window, when `resolve_circle_aabb` pushed
  a body that landed half inside the wall out on the inside.
- **The game reads every size off the models**, so reshaping one in Blender
  is all it takes: a house's walls are its objects named `Wall...`, each an
  axis-aligned box at least 0.25 m thick, which the game remakes so it can cut
  holes in them; its `Floor...` objects tell inside from out; a door's or
  window's hole is the box round its `Frame...` objects; a hanging takes up
  its whole box. `build::PIECES` only names each kind, its tab and how it
  goes in. The script's docstring has where each model's origin must be.
