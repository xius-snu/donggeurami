# The Sleep Dart (lane `dart`)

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
