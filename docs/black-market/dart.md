# The Sleep Dart (lane `dart`)

## 2026-12-16: one skull

Hajun: "also make sleepdart cost 1 skull not 2 skull". One since then (`skulls::cost`);
`skulls.md`, at its top, has it. And the computer's players now and then throw a dart for
the fireball after it, at someone out on a bridge, whose planks the ball takes while they
sleep (`Why::Strand`, "for a fireball"): `1216-combos.md`.

## Later on 2026-12-15: knocked nowhere again

Hajun, the same day, setting the Black Market's prices in skulls (not yet built): "sleepdart should be 2 skulls, but it should not allow knockback i guess that makes it more nonop so change it back so it cant be knockback while sleeping". So
`bridge_wars::black::dart::SLEEPERS_KNOCKED` is off: the blow that wakes a sleeper knocks them
nowhere, as from 2026-12-13 until that morning, and the computer's players' follow-up of a
dart toward the void (`fight::DART_FOLLOW_UP`) is off with it, going by `Down::knocked`. The
entry below is kept as the account of the switch, which keeps all of it. Kept on:
`summons::LIFELINE_RAID_LEFT`, the Lifeline's fix that entry's dice showed. Protocol 40 in the
tree; nothing committed, no APK, no deploy. The tests and the eight fixed games of each map were
run with the switch off by the session that did the taps (`docs/bridge-wars.md`, at its top).

## 2026-12-15: whoever sleeps is knocked by the blow that wakes them

Hajun, on 2026-12-15, talking over how to make the Black Market's things worth buying: "hm
i guess someone hit by sleep dart should be able to be knocked back, groundslam is ok."
Protocol 39 still (below); no APK, no deploy, nothing committed: built in the tree for the
session that asked for it. **Not seen on a phone; nobody has played with it.**

**What now happens.** A sleeper is woken by the first thing that hurts them, as before, and
that same blow now knocks them as it would knock anyone awake: a punch or a sword, standing
or on the run, a Giant's twice as far; a fireball's blast; an RC Bomb's; a Knight's or a
Graveyard zombie's blow; sudden death's zombies' little knock. So a sleeper by an edge or out
on a bridge can be punched into the void, which from 2026-12-13 until now nobody could ("a
sleeper ... is knocked nowhere", the entry below). What hurts and never knocks anyone, awake
or not, only wakes them, as it did: a sentry's shot, an anchor's laser, and a stick of
dynamite's blast, which on both hosts hurts and knocks nobody back. Whoever a Ground Slam or a bus
has laid flat is as before, hit where they lie and knocked nowhere ("groundslam is ok"). A
Knight or a Graveyard zombie asleep is knocked as a sleeping player is (the brief's call).
**One switch**: `bridge_wars::black::dart::SLEEPERS_KNOCKED`, on; off, a sleeper is knocked
nowhere, as from 2026-12-13, and every test goes by it.

**The computer's players** (one brain, the server's and offline):

- They fight a sleeper as anyone they could knock: from the place round them where a punch
  throws them off the land, if there is one, on the run if they would, to the beat of a
  fight. Until now they stood over anyone lying and struck as fast as a blow takes, as they
  still do over whoever a bus or a slam has laid flat (`bots::Squad::fight`'s `pinned`).
- One that has just darted someone of another team where a punch would throw them off the
  land (out on a bridge, or by an edge with a place round them it can walk to that throws
  them into the void) follows it up, going for them before anyone else and over them rather
  than leaving them, and spares them only now and then (`fight::DART_FOLLOW_UP`, the brief's,
  and `FOLLOW_UP_SPARES` 0.12, mine; whoever it leaves is left as any sleeper is). A defender
  it darted to get at their anchor, and one of two it darted to fight the other, it leaves to
  sleep, as Hajun said of those (`fight::darted`, unchanged).
- And one thing the dice showed once they had moved: a wait of the Lifeline begun to be
  carried onto its teammate's raid is let go of, nothing spent, if the teammate has left the
  island raided by the time it runs out (`summons::LIFELINE_RAID_LEFT`, mine; counted as its
  own reason in `Counts::let_go`). In one of `lane_summons`' whole-flow games on Mars the
  teammate walked off onto a bridge in those 1.6 s and the bot was carried to them all the
  same, which that test forbids; nothing of the sleepers was in it.

**Protocol 39 still**: nothing new is sent, and nothing sent means anything new. Online a
blow is the server's to judge, whoever's device threw it: the server of this knocks a
sleeper it wakes, one of the computer's players by its brain and a person by the word it
sends whoever is knocked (`Tell::Knocked`), which their own device carries out on their
body. APK 97 and older go on playing against it, and the one difference there is their own
body, asleep and hit: woken, and knocked on their screen only if the server's word that
they are awake has reached them before its word of the blow (their `Shove` keeps them
pinned while their device has them asleep); everyone else they see as this build does.
This build against the server now deployed sees nothing new: that server knocks no sleeper,
and offline the rules are the device's own.

### How it is built

- **The rule**, `shared/src/bridge_wars/down.rs`: `Down::knocked` (asleep, with the switch
  on; never run over or slammed) and `Lying::knockable`. The units' own blows and blasts
  (`Units::strike_hard`, `Units::blast`, `shared/src/bridge_wars/units.rs`) ask it before the
  blow wakes the unit, as they asked whether it lay at all.
- **The server**: `Game::harm` (`server/src/arena.rs`) wakes the sleeper (`hurt_by`, as
  before) and then knocks them as anyone, by the same branches (a bot's brain, a person's
  device by `Tell::Knocked`, an RC car), where it returned for anyone lying; a walker's blow
  on a unit (`server/src/arena/black/walkers.rs`) asks `knockable`.
- **Every device**: a body's `Shove` keeps whether it lies asleep beside whether it is pinned
  (`src/lib.rs`): a blow that lands on a sleeper unpins them, knocks them as anyone and says
  so (`Shove::woken`), and `squash::lie` stands them up keeping what the blow carries them by
  and their rise, where for anyone else lying it lets go of both. Online, the server's word
  that they lie asleep may come after its word of the blow: a sleep they were knocked out of
  is not taken up again (`squash::follow_flat`). Offline, the computer's player knocked awake
  is up to its brain the same frame (`arena::drive_bots`), which would otherwise have taken
  the knock off it as off anyone flat; the Knight's and zombies' blows on units ask
  `knockable` (`src/arena/black/walkers.rs`).

### Checked, and not

- Unit tests, all of them by the switch: the rule (`down.rs`), the units' blows and blasts on a
  sleeping, a slammed and a standing walker (`units.rs`), on the server a punch, a fireball,
  dynamite, a sentry and a laser on a sleeper and on someone awake, someone slammed or run
  over hit where they lie, a walker asleep and slammed (`server/src/arena/units.rs`), and one
  of the computer's asleep a step in from an island's edge punched out over the void; on the
  device a punch on a sleeper (`src/lib.rs`), and `lie` with a sleeper, a slammed body and a
  sleeper held by a trap (`src/arena/squash.rs`).
- `roundtown_net`'s 606 tests pass (one new here; three of them another session's), the
  server's 338 (two new), the game's 816 (two new); and with the switch off, all three again,
  606, 338 and 816, the fixed games below among them.
- Each map's eight fixed games pass, no bar moved (over at 746, 845 and 783 s on average on
  the town's map, Mars and the volcano; none drawn).
- Hidden, the desktop build offline with the scripted driver (never committed), on the town's
  map: your teammate out of the way, one of the computer's put to sleep by a dart thrown from
  3.5 m, brought to 1.3 m in front of you and punched where it lay, was up at once and
  knocked 1.4 m back and 1.5 m up in 0.3 s, coming down 2.2 m from where it had slept; seen
  in the pictures, enlarged (lying with "5s" over it, then up and off). In a first try with
  your teammate about, the sleeper was woken and in the air before your punch, by a blow of
  someone else's, most likely your teammate's (the computer's, at home); not looked into.
- Not checked: a phone; a person put to sleep online and punched, from either device (the
  server's tests send the knock; the device's own handling is tested in pieces, not run
  against a server); whole games measured a hundred a map for how often the follow-up comes
  and what it does to a game.

## 2026-12-13/14: the Sleep Dart, on both hosts and on every device

Hajun's paragraph (`bridgewarsgameevent.md`, 2026-12-13): "Sleep dart: (cost: 1 amethyst,
max stack 3) A long narrow band similar to fireball, but narrower, the first enemy hit falls
asleep for 5 second (lay flat on the ground but upwards rather than facing downwards, with a
small "zZZ" animated white sleep text effect as well as the timer, and any damage they take
wakes them up. need to make the sleepdart model by urself."

**What now happens.** The dart's button is aimed as the fireball's is: held and dragged, a
narrow band shows the way it goes. Let go, and a dart flies from 0.9 m in front of you at
chest height, 30 m a second, for 16 m. The first character of another team whose middle is
within 0.9 m of its line falls asleep for 5 s: a player of any team but the thrower's, a
Knight or a Graveyard ghoul of another team's. They lie on their back (the foundation's
`Down::Asleep`). Over them, for everyone in the game, a white "zZZ" rises letter by letter,
drifts up and to the right on the screen and fades, again and again, and under them the
seconds left ("5s", "4s"...). A sleeper can do nothing and is knocked nowhere; any damage
wakes them (the foundation's rule: a blow, a fireball, dynamite, a sentry, a knight, a ghoul,
an RC Bomb's blast, an anchor's laser; and, by `ITEMS.md`, the Ground Slam's 20, which is the
`slam` lane's to build and was not tried here); a bus runs them over. A sleeper hit by
another dart sleeps 5 s from then. The dart does no damage.

It flies through teammates, cars (the RC Bomb), sentries, sudden death's zombies and
whatever lies on the ground but is a body (a body lying flat is met: the dart is spent on it
and they stay as they lie, run over or slammed). Land in the way stops it, as does any
anchor still standing; a broken anchor does not. **Land is ground a body can stand on, and
nothing that stands on it**: the rule asks the bots' map (the nav grid), which keeps, under a
rock or a wall, the ground beneath it (the highest floor there no higher than 1.0 m,
`nav_bake`), never its top. So a dart flies through Mars's rocks
(`roche`, 5.6 m high, one on each landing between the middle and a sapphire island) and the
dome's walls (`domewall`, 4 m), and on the town's map through the trees, the lamp posts and
the stalls, as a fireball flies through all of it (found by the lane's checker, reading
`mars.nav` and the model's own bounds; not mended: the grid would have to keep each square's
top, the maps' bake, for the integrator to decide). Where it stops it is gone. It flies on
after its thrower dies. The thrower is seen again if they were unseen (as a fireball reveals
its thrower) once it puts someone to sleep.

**The dart** is made in code (Hajun: "need to make the sleepdart model by urself"): a dark
wooden shaft (`black.dart.shaft`), a point in the dart's green (`point`), three fins in the
thrower's team's colour, and a faint white streak behind it (`streak`). It is a metre and a
third long and thick enough to see from overhead (mine: at a metre long and a tenth wide it
was a hair in the first run). Seen by everyone in the game.

### How it is built

- **The rule**, `shared/src/bridge_wars/black/dart.rs`: `Dart` (where from, which way, how
  far flown), `Dart::fly` sweeping each step from where it was to where it is, so that a
  dart at 30 m/s never steps over anyone, and returning the first thing met on that step:
  someone to sleep, land (the map's nav grid as high as the dart, every 0.25 m), an anchor
  (`ANCHOR_RADIUS` 0.85 m round, 2.5 m tall) or the end of its range. `standing_anchors`
  and `land_in_the_way` are the two hosts' shared questions.
- **The server**, `server/src/arena/black/dart.rs`: `Game::use_dart(seat, at, heading)`,
  reached through the foundation's `use_black` for `Use::Dart { heading }`, for a person's
  ask and a computer's seat alike; `dart_step(dt)` flies every dart each tick; who it meets
  is laid down by the foundation's `lay_down` (players) or `units.lay` (walkers).
- **Offline**, `src/arena/black/dart.rs`: the device's `BlackUsed` for the dart, flown each
  frame by the same `Dart::fly` with the map's own grid, laid down by `squash::lay_down` and
  `game.units.lay`.
- **Every device**, `src/black/dart.rs`: the dart drawn (online from what the server tells,
  offline from the device's own), and the letters and the seconds hung on every sleeper,
  online or offline, a unit too. The letters and the seconds are pictures drawn once with
  the game's font, white in a dark stroke, on cards turned to the camera (as the speech
  bubble's words are), never text over the screen; the seconds' picture is changed only as
  a whole second goes. Every card is brought along the camera's line toward it until it
  hangs 3.2 m over the sleeper's feet (`OVER_ALL`, mine): on the screen just where and as big
  as it would be, but over an anchor or anyone standing (in a run a Knight asleep by its
  anchor had both under the crystal).

### Numbers, and whose

| What | Number | Whose |
|---|---|---|
| Price, most held | 1 amethyst, 3 | Hajun's |
| Sleep | 5 s, from the last dart | Hajun's (from the last: the integrator's) |
| Sets out | 0.9 m ahead, 1.0 m up | the integrator's (`ITEMS.md`) |
| Speed, range | 30 m/s, 16 m | the integrator's |
| Reach | 0.45 m from its line to a body's edge (a body 0.45 m): 0.9 m to a middle | the integrator's (a fireball's 0.75) |
| Band drawn | 16 m by 0.9 m | the integrator's |
| Height it meets a body at | from 0.2 m under the feet to 2.0 m over them | mine |
| Anchor | 0.85 m round (`ANCHOR_RADIUS`), 2.5 m tall | mine |
| Land | the nav grid, looked at every 0.25 m | mine |
| Shaft, point, fins, streak | 0.95 m by 0.075; 0.35 by 0.13; 0.42 by 0.3; 2.0 by 0.2 | mine |
| Letters | 0.55, 0.70, 0.85 m tall, growing by 0.4 as they rise 1.1 m up the screen, 0.7 right, over 2.1 s each, a third apart | mine |
| Seconds | 0.75 m tall, 1.15 m down the screen of the sleeper's middle | mine |
| Cards hang | 3.2 m over the sleeper's feet, along the camera's line | mine |

### Checked, and where

- `roundtown_net`: the rule's five tests (the round trip of the two new `Tell`s and
  `Use::Dart`; setting out and the range; the first enemy met and the reach; anchors
  standing and broken; land on both maps).
- The server's `Game`, eight whole-flow tests: a person's dart through a teammate to an
  enemy, health untouched, where it stopped told exactly; a computer's seat's dart, and a
  sleeper put to sleep again from then; each refusal (run over, asleep, dead, a bad heading,
  the waiting room, none held, a zombie's seat); through a car, its own team's ghoul and a
  sudden-death zombie, an enemy Knight asleep and woken by a blow; land and an anchor on the
  town's map and on Mars; a whole game stepped by `Game::step` with a computer's dart
  putting a person to sleep, who then can use nothing and is up after 5 s; a dart flying on
  after its thrower dies, the darts they held lost; each kind of damage waking a sleeper
  (a wound, a fireball, dynamite, a sentry, a knight, a ghoul, an RC Bomb's blast, a laser)
  and a bus running one over.
- The device's: the letters' timing and the pictures (white, stroked, clear round, mipped,
  "{seconds}s" filled).
- Hidden runs (`scratch/dart/`, pictures in `RoundTown-wt/scratch-dart/<run>/`, small
  things looked at enlarged):
  - `off_town.txt`, offline on the town's map, by day (`off_town`) and by night
    (`off_town_night`): two darts bought at the stall (38 amethyst left of 40), the band
    aimed, a dart in the air (dark shaft, green point, red fins: a hair at first, made bigger
    for it), a foe put to sleep on their back, face up, the "z"s and "5s" over and under
    them, another dart sleeping them again; each time a teammate of the computer's punched
    the sleeper within a second or so and they were up (damage wakes, seen); a dart through
    a teammate; one flying its whole 16 m; an enemy Knight asleep, "5s" under it; a dart at a
    foe behind the anchor stopped 4.2 m out on it.
  - `off_mars.txt`, offline on Mars: an enemy Knight asleep by its anchor, with the letters
    and the seconds first under the crystal and, with `OVER_ALL`, over it; an enemy ghoul
    asleep; a dart through an enemy car, spent at 16 m.
  - `on_a.txt` with `on_b.txt`, against the lane's own server (`RT_BM_TRY=1`), by day
    (`on_day`) and by night (`on_night`): A's dart at a Knight of another team's (the
    server: "seat 3's Sleep Dart met Unit(1) 3.2 m out"), seen in the air by B too, the
    Knight asleep for both with the letters and the seconds (4.7 s left on both devices,
    3.2 s 1.5 s later); a dart at nothing, drawn on both; A put to sleep by the hooks' `Try`,
    the letters and "6s" over A on B's screen; A flown to another team's island and a dart
    at the nearest of the computer's players there, who slept, seen on both devices at night
    ("Gold Jjang", 4.6 s and then 3.3 s left on both).
  - The lane's checker, offline on Mars (scripts and pictures in
    `RoundTown-wt/scratch-dart/check/` and `check_air`, `check_air2`), by night: a dart in
    the air at a Knight of another team's (dark shaft, green point, red fins, clear on the
    red ground), the Knight asleep by an anchor with a "z" and "5s" (the "5s" half under the
    anchor's own health bar there, which is drawn over the world); by day, your own body laid
    asleep 0.9 m up at the top of a jump (the same `squash::lay_down` a dart's hit calls
    offline) was on the floor 0.15 s later, "3s" under it; laid asleep out over the void it
    fell, the letters and "5s" going down with it, and dead ("You died. Respawning in 3...")
    nothing of them was left. The integrator's "a body laid down in the air coming to the
    floor", seen for the dart offline; online the server stops the lift of a computer's seat
    as it lies (`Game::lay_down`, the foundation's), and a person's own device brings them
    down as it does offline (neither looked at online).
- Not checked: on a phone; a dart stopped by a rock or a wall (it is not: above); with two
  people of different teams (the runs' two copies are always teammates), so a person put to
  sleep by a person's dart online is seen only in the server's tests; a device coming back
  mid-sleep (the letters come back with the server's `Flattened`, as any lying down does,
  not looked at).

### Calls that were mine

- A body lying flat (run over, slammed) is met: the dart is spent on it, and it lies on as it
  was (the foundation's rule for one flat put to sleep). A dart is not wasted on a sleeper
  less than on anyone: a sleeper met sleeps 5 s from then.
- The thrower is revealed when their dart puts someone to sleep, as a fireball's thrower is
  when it hits.
- Only the ground of the map stops it (the nav grid), not a bridge's planks nor anything
  standing on the land, thin or not (rocks, walls, trees: above); bridges lie under it at
  chest height anyway.
- It flies on after its thrower dies; nothing of it is kept for a device that comes back
  mid-flight (a dart lasts half a second).
- Your own throw plays the sword's swing sound (`sound::effects`), the nearest the game has
  to a dart; nobody else's makes a sound.
- The seconds under the sleeper on the screen and the letters rising from their head up
  and to the right.
