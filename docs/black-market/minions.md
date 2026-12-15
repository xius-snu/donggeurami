# The Graveyard and the Knight (lane `minions`)

## Later on 2026-12-15: a Graveyard's zombies last a minute

**Hajun's words** (that afternoon): "do zombies last forever", "so maybe i should make
graveyard a timelimit 60s", "lets just do 60s limit with the timer shown  both as graveyard
itemslot"; and offered a timer over each zombie's head or a flicker, "hmm would 60s timer
above zombie head look not too messy", then "ye just do flicker then". He had thought of
them marching on the anchors before, and chose this instead: nothing marches.

**What it is now** (`bridge_wars::black::graveyard::GHOULS_GO`, on; off, they stand until
they are killed, as from 2026-12-13, and nothing is counted on the button; the tests of
it are written for either):

- **All four of a throw go together a minute after it** (`GHOUL_SECS`, 60): the last to
  rise with the first, each throw on its own clock from its release. Each is told its end as it
  rises (`Units::lasts_until`, `Unit::ends`, by the host's clock: `graveyard::ghouls_end`
  of the ring's moment), and the units' own tick ends it then, by nobody
  (`UnitEnd::Ended`), on the server and offline alike. Killed sooner, they are gone
  sooner; their thrower's death changes nothing; a ninth of one thrower's still ends the
  oldest.
- **They flicker for their last five seconds, on every device** (`FLICKER_SECS`), body,
  bar and shadow together, and nothing is written over their heads: drawn and not, 2.5
  times a second as it begins and 8 at the last, drawn for the first 60% of each
  (`src/black/graveyard.rs`, `drawn`; `island::show_where_i_am` hides the body in those
  moments, `arena::place_tags` its bar). Each device goes by the zombie's end as it is
  sent (`UnitSeen::ends`) against the town's clock, which online is the server's.
- **The Graveyard's button counts them**: `Kit::graveyard_until`, until when the last of
  your zombies stands, in whole seconds into the fight, rounded up as a potion's is
  (`graveyard::graveyard_until`), written by whoever runs the game as they are thrown,
  rise and go, while you are alive (`Game::haunt` on the server; offline at the throw,
  `arena/black/graveyard.rs`, and every frame after, `arena/black/walkers.rs`). The
  button shows those seconds over it as a potion's does (`Kit::lasts_until`) and stays,
  faint, with none left on it while any of yours stand (`Outfits::tick`); with two thrown
  it counts those that go last (mine); it is emptied the moment the last of them goes,
  killed or timed. A death empties your buttons as ever; one bought again while yours
  still stand counts them.
- **The time over a button is lifted clear of the triangle on its top** while what is on
  it is aimed (`hud::timer_bottom`, `hud::UtilityTimerStand`, `utility::timer_lifted`;
  `hud::TIMER_OVER_ARROW`, 0): it stood on it. And with none left the triangles are not
  shown (`utility::ticked`): nothing is dragged off it then. Both mine; the time stays
  lifted as the last is thrown, so that it does not drop.
- **Online**: what a device is sent of a unit has its end (`UnitSeen::ends`, by the
  server's clock) and a kit has `graveyard_until`: both new in protocol 40, unshipped, so
  no number more. A device that comes back in the middle of a game is sent both as they
  stand. A kit is a byte longer: Bridge Race's bar on four kits' size is 68 bytes, where
  it was 64 (`bridge_race/tests.rs`, the reason beside it: 65 now, 61 before).
- **The computer's players**: they throw a Graveyard at a moment (whoever raids their
  base, on a raid, between them and whoever is after them, in a fight), none of which
  counted on zombies that last: unchanged. They spend no fireball on another team's
  zombies in their last five seconds (`blasts::GHOULS_NEARLY_GONE`, mine: a person who
  sees them flicker would not; `Unit::lasts`, the seconds left, is for a mind with no
  clock).

**Checked**: roundtown_net's 620 tests (three new), the server's 344 (two new: a throw's
four going together a minute after it, the button counting them and staying with none
left; killed sooner, gone sooner, two throws, the thrower's death and comeback), each
map's eight fixed games with no bar moved, the game's 824 (one new, the flicker; one
written further, the time lifted). And hidden, the desktop build with a scripted driver
(never committed), offline on the town's map: two Graveyards thrown from my island 3 s
apart; the button's time over its top triangle and clear of it while one was left, and
over the faint button with none, counted to the later throw's; the eight standing until
5 s before each throw's minute and then flickering, body, bar and shadow together, 26
times in the five seconds, quicker toward the end; the first four ended together at
their throw's minute ("Ended, by None"), the last four three seconds later, and the
button gone with them.

**Not checked**: a phone; online with a device (the server's tests and fixed games alone:
no device against a server with zombies flickering, nor one coming back mid-game); the
computer's players' throws looked on at. Whether the flicker reads well on a phone, and
whether five seconds is warning enough, are his to judge.

## 2026-12-15: the Knight guards your anchor

**Hajun's words** (that afternoon, of the Graveyard and the Knight overlapping): "how would
u make it so knight just defends anchor", then "so when u tap knight, it should give u
white text notification, Knight spawned at your anchor, and the knight can just roam around
while staying in ur island or very near like on bridge and fight defenders who come near.
i guess u need to update how the ai uses this item", "i guess the knight should have
infinite lasting until death", "so item should be removed from itemslo right away instead
of 60s timer", "and u cannot buy another knight item while ur knight is still alive".

**What it is now** (`bridge_wars::black::knight::GUARDS`, on; off, the Knight is as it was
from 2026-12-13, its tests kept and passing behind the switch):

- **Pressed anywhere, over the void too, it comes beside your team's anchor**
  (`knight::guard_spot`: 2.05 m from the anchor's middle on the island's own land, on the
  side toward the island's middle or turned from it by twelfths of a turn, facing out; the
  server's spot online, the device's offline). Refused only while one of yours lives, and
  as anything is while you are dead or lying down.
- **"Knight spawned at your anchor"** across your screen in white, as a trap sprung is
  (`words.arena.knight_spawned`; `src/arena/black/knight.rs`, `spawned`): online and off,
  said when your Knight comes within 5 s of your press, nothing for one refused.
- **The button is empty at the press**: `Kit::lasts_until` says nothing for it, so its slot
  is emptied as any spent one is, and `Kit::knight_until` says `knight::GUARDING`
  (u16::MAX) while it lives, nothing while you are dead (your kit goes with a death) and
  `GUARDING` again as you are back, as it said its seconds before.
- **It lasts until it is killed or falls**: no clock; your death, your leaving, your
  anchor broken nothing to it. **A team out keeps its Knight guarding** (mine: a sentry of
  a team that is out stands and shoots on, nothing ends it, and so this).
- **Where it goes** (`walkers::Post`, `guarded`, `roam`; mine but the island and the
  bridge, his): whoever of another team is at its standing anchor first (within the
  anchor's width and a blow's reach and a step), then the nearest who is on the island's
  land or within 4.5 to 7.5 m of it on a bridge (`GUARD_REACH`, thrown each time it looks,
  every 0.2 to 0.45 s), with a way to them; it lets go of whoever goes further, 2 m more
  being kept for one it is after. With nobody there it strolls about the island at half its
  pace, to a place thrown on its land, half the time within 7 m of the anchor and else
  anywhere on it, and stands there 1.5 to 5 s looking out from the anchor; off the island
  with nobody to fight, home at a run, by a jump if there is no way on foot. With the anchor
  broken whoever stands where it was is as anyone on the island (mine: it still guards).
- **Still**: 80 health, the Silver Sword, your potions while you have them (mine to keep,
  his "it should get the same potion effect that u drink" not having been taken back), its
  kills yours ("with a Knight").
- **The stall sells you no other while yours lives** (his): `bridge_wars::price` has no
  price for it then, the server refusing the purchase as any unpriced one, and the card is
  greyed "Max" (`market::offer`). **Its card's line is "Guards anchor"**
  (`black.knight.guards` in `assets/ui.ron`; mine, his to change: "Guards your anchor",
  18 letters, is over the 16 a test holds a card's line to, and "Guards your base" went
  onto two lines of the card in the hidden run, where "Join teammate" goes on one).

**The computer's players** (`shared/src/bots/black/summons.rs`, `Squad::guard_knight`; his
"i guess u need to update how the ai uses this item", the cases mine, each a rate a second
thrown each frame, by Hajun's rule): pressed wherever the bot is for what its island
wants (`GUARD_CASES`, `GUARD_KEEN`): someone of another team's on its island's land or at
its standing anchor, 3 a second; one of theirs coming, on a way over land and planks to
the island and within 35 m of its middle, 2 a second leaned by how well it reads a game;
its island unwatched, it and its teammate both away, 1.2; and nothing pressing, 0.5 leaned
by how well it plays (a Knight held guards nothing); with its anchor broken a tenth of
that, but with someone on the island. Never while one of its lives, and the stall sells it
none meanwhile (`black_room` keeps no button for one). A Knight of its own out is no longer
a reason to go looking for a fight (`summons_offers`). **Another team's Knight**: on a raid
for their anchor, ashore for it or on its way in near as a defender of it is darted, a bot
darts a Knight that guards it, within 10 m of it (`fight::DART_THE_GUARD`, `Why::Guard`,
"their Knight", at the end of the dart's cases), and leaves it asleep there while it is
about the anchor (`fight::LET_THE_GUARD_SLEEP`, `Squad::mind_units`); raiding, it throws a
fireball at one on their island as at a sentry of theirs (`blasts::FIRE_GUARDS`); and it
fights it, leaves it or runs from it by who it is, as any Knight. The old mind for pressing
the Knight is kept behind `GUARDS` (`Squad::knight`), with its tests.

**Protocol 40 still**: nothing new is sent; `knight_until` was a u16 the room is told, and
says `GUARDING` now while a guard lives.

**Measured** by whole games of the computer alone, 40 a map (`many_games_of_bots`, seeds
100 to 139; the summons lane's tally now has each Knight's life, kills and time on its
island): a Knight bought 0.80, 0.80 and 1.25 a game on the town's map, Mars and the volcano
(in 22, 22 and 28 of the 40 games), and pressed 32, 31 and 47 times of the 32, 32 and 50
come by; pressed, by case, raided 0, 0 and 3, a raid coming 2, 0 and 0, unwatched 13,
16 and 25, nothing pressing 17, 15 and 19 (a bot presses it soon after it buys it, mostly
with nothing on: a Knight held guards nothing). **How long one lives**: 169, 184 and 222 s
at the mean (140 at the middling on Mars), 59%, 48% and 40% of them killed or fallen
before the game was over and the rest guarding at its end. **What they did**: 42, 35 and
58 blows landed on players, 885, 808 and 1,187 damage, and 7, 5 and 10 deaths put down to
a Knight (the stall's tally; 3, 3 and 4 of them killed by its blow, the rest knocked off);
on or by their island 98 to 100% of their lives, but the town's two pressed for a raid
coming, 94%. The raiders' dart at a Knight that guards
was asked for in none of the 120 games (its unit test has it; a raid for an anchor with a
guard by it and a dart in hand did not come up). The games over at 795, 786 and 805 s on
average, getting nowhere 0.03, 0.08 and 0.00 times a game. **Each map's eight fixed games
pass, every bar as it was**: the town's, which had tripped at seed 2 ("they got nowhere 2
times") since the Sleep Dart was turned back, does not now, the dice having moved; it is
left per game, as task 3's 60 games (seeds 100 to 159) had it at 0 got-nowhere.

**Checked**: roundtown_net's 617 tests, the server's 342, the game's 822, with new tests of
the rule (`knight::guard_spot` on every map and team; the walkers' guard: strolls, keeps
to its island, the anchor's intruder first, a bridge's reach; the server's four: by the
anchor from anywhere, until killed, a second refused and unsold, kills its owner's with a
Knight, outlives its owner and its anchor, pressed over the void; the bots' pressing by
case and never a second; the raiders' dart and fireball; the stall's card greyed "Max");
the old Knight's tests behind the switch, passing. And hidden (`RT_BACKGROUND=1`), the
desktop build offline on the town's map, red, with a scripted driver appended to
`src/arena.rs` for the run and taken out after it (the file the same by sha256 as before):
the Knight pressed from the middle of the map, 111 m from home, came 2 m from the anchor
at once and "Knight spawned at your anchor" was said in white across the screen; the
kit held none from the press, its button gone from the screen, and its `knight_until`
said `GUARDING`; it strolled
about the island; a player of blue's stood by the anchor was gone for at once and reached
from 6 m in under a second, and the two traded blows of 12 there until the blue player was
taken home, when the Knight walked back about its island, on it all the while; at the stall the Knight's card was greyed,
"Max". The pictures, enlarged, are not kept in the repository. The first run had the blue
player stood by the anchor by its body alone, which its brain walked off again at once,
and the Knight went on strolling: stood there by its brain too, the Knight went for it.
Not checked: a phone, an iPhone, anyone playing with it; online with two copies against a
server on this PC (the server's half is its tests'); a Knight that guards with the anchor
broken, seen; Mars and the volcano but in the tests and the whole games.

## 2026-12-13: the checker's mends

A second session read the lane through and mended five things (each its own commit,
"Checker's finding N"):

1. **A Knight with no way left to the enemy it was after keeps by its owner**
   (`walkers::Minds::step`). It kept them at each look while nobody else in sight was
   reachable, so a Knight whose enemy went out over the void, or whose bridge to them was
   blown, stood at the edge facing them until its owner was 20 m away. A ghoul stands as
   before. A test failed before (10.7 m from its owner) and passes after.
2. **Whenever a ring has ground in it, each zombie finds a place to rise**
   (`graveyard::rising_spot`). A ring out over an edge with a sliver of ground in it was
   spent, and most of its 24 thrown places found nothing; now, should none, one of the
   places `has_ground` finds is thrown among them. A test failed before and passes after.
3. **A giant Knight's sword is left to `gear`** (`knight::grow`, `GEAR_OWN`). Its growing
   scaled every part hung on the body, the sword among them, whose size `gear::hold_swords`
   writes every frame: the two wrote it against each other. The sword and a cut's trail are
   left alone: a giant Knight holds a person's sword in its grown hand, as the pictures
   showed before. A test.
4. **Offline, a Knight's and a zombie's blow is swung** (`walkers::walk`), as every blow
   of the computer's players offline is (`Punching`): it landed with no swing. Online
   nobody else's swing is drawn, anyone's: not this lane's.
5. Words: this entry's date was 2026-12-14; the ring is 3 m round its middle, 6 m across;
   `Graveyards` said a device drew each in its team's colour (it is purple); a test's name
   said it tested a way round.

## 2026-12-13: the Graveyard and the Knight, on one mind for both

**What.** Two of the Black Market's nine. Both bring bodies of their own to fight for you. A
Knight and a Graveyard zombie both walk with the same mind
(`shared/src/bridge_wars/black/walkers.rs`), on the server online and on the device offline.

**Hajun's words** (`bridgewarsgameevent.md`, 2026-12-13):

> "Graveyard: (cost: 3 amethyst, max stack 2), similar drag ui as dynamite, with the arch +
> circular radius, and on release, it will spawn 1 zombie at a time in that area randomly
> location in that spawn region every 0.5s, until 4 total spawn, and the circular radius
> should be purplish design like clash of clans graveyard spell effect that everyone can
> see, that fades a bit after all 4 zombie spawn, and the zombies each have 60 hp, and
> 8attack, and are same speed as a regular player, and autopathfind toward nearest enemy
> only if there is a nearest enemy within view, otherwise they just stand there."

> "Knight: (cost: 3 amethyst, max stack 1), on tap, it summons a copy of your character
> with ur name + 's Knight. and it follows u and has 80hp and iron sword, and attacks
> nearby enemies within its vision radius, and stays alive for 60s (timer on the ui item
> icon like potion's timer) or until it dies. it should get the same potion effect that u
> drink while its active, so if u drink speed potion, it should also get speed effect."

The integrator's calls (`specs/1213/ITEMS.md`) are built as written. The calls below marked
"mine" are this lane's.

### The Graveyard

**Using it**

- You aim it as a stick of dynamite is aimed (`bmcore`'s aim). Let go, and a purple ring
  3 m round its middle, 6 m across (`GRAVEYARD_RADIUS`), lies where it would have landed
  (`graveyard::ring_at`, the dynamite's own throw).
- If none of the ring has ground under it, it is refused and nothing is spent (mine).

**The zombies**

- A zombie rises in the ring at 0.5, 1.0, 1.5 and 2.0 s. Each place is thrown, on ground or
  a bridge only, up to 24 tries (`rising_spot`).
- Each zombie has 60 health and hits for 8 every 0.8 s, standing, with a zombie's small
  knock.
- It runs at 10 m/s, a person's run in Bridge Wars.
- It goes for the nearest enemy character within 14 m that it has a way to: a person, a
  Knight or a zombie of another team, never a car (mine).
- With no enemy, it stands.
- It is drawn as sudden death's zombie is: green, its look painted by `ZOMBIE_PAINT`, a bar
  in its team's colour, no name.
- Each thrower has eight zombies at most. A ninth takes the oldest's place, and the oldest
  ends.
- Zombies stay until killed, through their thrower's death too.
- A kill by one is its thrower's: "Tester killed Tangi with a Graveyard zombie."

**The ring**

- It spreads out over 0.2 s and is whole until the fourth zombie is up (2.0 s).
- It fades to half by 2.3 s, and is gone at 4.0 s, fading out over its last 0.3 s.
- These times are mine, inside the integrator's "half as the fourth is up, gone 2 s later".
- Everyone sees it. The server sends it as `Graveyards` on the game's own entity, the way
  `Jammed` is sent. Offline it is the device's own (`black::graveyard::Rings`).

### The Knight

**Pressing it**

- A press brings your Knight 1.5 m to your right, else to your left, else behind you, on
  ground. Failing all three, it comes at your feet (`knight_spot`, mine).
- It is refused while yours lives, and while nothing is under you (mine).
- It has your look and "{name}'s Knight" over it in your team's colour. Online the name is
  the one the game calls you, so in a rated game it is "Bronze Mochi's Knight".
- It has a bar, 80 health, and the Silver Sword (tier 2) in its hand.
- Its blow is a player's of your team with that sword: 22 through a shield, more with your
  team's Stronger Swords.
- It strikes every 0.8 s, thrown on the run as a computer player's blow is, with a punch's
  knock (mine: the computer's players' pace).
- It lasts 60 s. Its button is faint with the seconds on it ("58s", seen) and comes back
  as the Knight ends or dies.

**What it does**

- It keeps 2 to 3 m from you and steps away under 2 m.
- It goes for the nearest enemy character within 12 m of itself.
- It lets go of a fight beyond 20 m from you, both the foe's distance from you and its own
  (mine, both ways).
- Where there is no way on foot to you, it jumps a gap a computer's player would jump, and
  a longer one while you have the Leap Potion. Failing that, it waits where it is and tries
  again.
- With you dead it fights on where it stands. Your button keeps its seconds again once you
  are back.
- A kill by it is yours ("with a Knight"). It does not show you if you are unseen.

**What you drink, it has** (from your kit, every frame, `knight::Tally`)

- **Speed**: your pace.
- **Leap**: a leap's height.
- **Invisibility.** It is unseen: no sentry, laser, zombie or computer player sees it
  (`Units::foes`), and another team's devices do not draw it. Your team's draw it
  see-through. It is seen again once it attacks or is hit while that drink lasts (mine).
- **Healing**: half its own health, as you drink one (mine: it notices your Healing Potion
  being drunk while you live).
- **Giant**:
  - drawn twice as big, its name and bar higher;
  - 50 more health and room for it, put back at the end;
  - 0.8 of its pace;
  - it knocks units twice as far and is knocked half as far.
  - These are the `giant` lane's numbers, behind `knight_knocks`, `GIANT_*`.
  - Its knock on a person goes through `harm` as its owner's blow, so it is whatever the
    `giant` lane makes of its owner's.
- The computer's players do not use either thing yet: that is the `bots` lane's work.

**For the computer's seat.**

- Online: `Game::use_black(seat, feet, Use::Graveyard { heading, far })` or
  `Use::Knight`. These come to `use_graveyard(seat, at, heading, far)` and
  `use_knight(seat, at)`.
- Offline: `BlackUsed { seat, at, used }`.
- A computer's `Order::black`, once the bots lane sends it, is handled the same way.

### Numbers

| | |
|---|---|
| Graveyard | 3 amethyst, 2 a stack (`bmcore`'s) |
| Ring | 3.0 m; risings 0.5 s apart; whole to 2.0 s, half by 2.3 s, gone at 4.0 s |
| Zombies | four; 60 hp; 8 every 0.8 s; 10 m/s; sees 14 m; 8 per thrower |
| Knight | 3 amethyst, 1 a stack (`bmcore`'s); 60 s; 80 hp; Silver Sword (12 + 10, 22 through a shield) |
| Knight's ways | blow every 0.8 s; keeps 2 to 3 m; sees 12 m; lets go beyond 20 m; comes 1.5 m beside |
| Knight's drinks | Giant +50 hp and room, 0.8 pace, knocks ×2, knocked ×0.5; Healing half of 80 |

### Code and edits

- **Where the code is.**
  - `shared/src/bridge_wars/black/{walkers,graveyard,knight}.rs`: the rules and the mind.
  - `server/src/arena/black/{walkers,graveyard,knight}.rs`: the server.
  - `src/arena/black/{walkers,graveyard,knight}.rs`: offline, the zombies' paint, and the
    Knight's name, sword and size.
  - `src/black/graveyard.rs`: the ring on every device.
- **Edits in others' files**, one line or one arm each:
  - the Knight's and zombie's arms in `server/src/arena/units.rs` and
    `src/arena/units.rs`;
  - `mod walkers;` in both hosts' `black.rs`, and the plugin there on the device;
  - `Graveyards` registered after `Jammed` in `shared/src/lib.rs`;
  - the two `Weapon` arms in `src/arena.rs`'s `feed_line_by`;
  - the words and colours in `assets/ui.ron` and `src/ui.rs`;
  - the two lines out of the Lucky Box test's not-yet-built list.
- **A units-lane edit.** Offline, `units::step_offline` steps a Knight or zombie with no
  walk, which lifts it, drops it and knocks it. Its own legs walk it afterwards
  (`walkers::walk_only`), so nothing is done twice.
- **Units made by hand stand.** A Knight or zombie made by hand (`Try::Unit`, other lanes'
  tests) has no mind and stands still. Only a pressed Knight and a risen zombie walk.
- **No map numbers.** Nothing here goes by a number of a map: every place comes from `nav`,
  so Hajun's re-exported maps need nothing of this lane.

### What was checked, and where

**Tests**

- `roundtown_net` has 11 tests of mine (the mind, the ring, the Knight's tally), and they
  pass.
- The server has 10 tests of whole games. They cover:
  - a person's seat and a computer's;
  - every refusal, with nothing spent;
  - four risings on time;
  - kills fed as the owner's;
  - eight at most, the oldest ended;
  - zombies staying after the thrower's death;
  - the Knight beside, followed, gone at 60 s, and its button again;
  - one at a time;
  - giant, unseen and healing;
  - the owner's death, with the Knight staying;
  - Mars;
  - a closed game, which leaves no zombie or Knight, its rings gone with its entity.
- All three suites pass in the worktree.

**Hidden runs** (`scratch/minions/`, pictures enlarged)

- Offline on the town's map by day (`off_day`), and offline on Mars by night
  (`off_mars_night`).
- Online against the lane's own server with three copies (`on_day2`, `on_night`):
  - A uses both things;
  - B is A's teammate and looks on;
  - C is of the team across the map and is brought over.

| What | Seen |
|---|---|
| Ring | purple and spreading; whole with the four up; fainter; gone. By A, B and C, day and night |
| Zombies | rose 0.5 s apart (the log); stood with nobody near; ran at a foe brought near; hit for 8 (numbers); killed one, "with a Graveyard zombie" in the chat |
| Knight comes and follows | came beside, called and coloured as above, its sword drawn, 80/80; followed a step of 5 to 6 m |
| Knight fights | struck for 22 (Mars) |
| Knight's button | faint with its seconds |
| Giant | grew twice as big, 130/130, on A and B |
| Invisibility | see-through on A's and B's screens. On C's, `Hidden` in the log while unseen, then drawn once it had attacked |
| C attacked | C knocked off the world by them, and the server credited A |

**Not seen in a run, only tested**

- Speed, Leap and Healing on the Knight.
- The 60 s end.
- The ninth zombie taking the oldest's place.
- A bus laying one flat.

**Not checked at all**

- Anything on a phone.
- The computer's players using either thing.
