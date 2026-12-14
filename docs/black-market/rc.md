# The Black Market's RC Bomb (lane `rc`)

## 2026-12-13: the RC Bomb, driven, blown up, and a computer's seat's way to drive it

**What.** Hajun's (2026-12-13): "RC Bomb: cost: 3 amethyst, max stack 1; see rcbombcar.blend
- you tap it and it spawns the rcbombcar in front of you on a ground, and the camera is now
centered toward that rcbombcar - it only moves when u move it with joystick so if u dont
move joystick it stays still, and it can fall off map, but instead of rotating wide like
car, it should be very similar to player rotation like almost instant so make it same as
player movement rotation style. there is a 20s timer that counts down, and the antenna
blinks red light. your ui attack/sword button is now a bomb button, and you control the
rcbombcar with a joystick. it is faster than a person, but slower than a person with speed
boost - in the middle. the car has a small red radius blast circle around it that everyone
can see, this blast circle radius is similar radius as the initial potion drinking radius,
and that is the explosion radius. the car explodes like a fireball either when the timer
is up or you press the bomb button - during this time, you should only see the joystick,
the bomb button, and jump button, nothing else. after u detonate it, it deals 55dmg to
players in the radius, big knockback, a 5m hole in the bridge, 55 off an anchor, it has
40hp - so it has healthbar - and it is attackable with normal attack, fireball, sentry,
anchor laser, etc, and it still explodes on death. after explosion, u stay for a bit to
see the explosion and the effects like 0.6s, and then the camera goes back to where u are
and ur ui and movement is restored. for the design, just the carbody material should change
according to team color: yellow = #99890DFF, blue: #2B1F99FF, red: #99211FFF, green:
#249900FF, and the antennaballlight material should be the illuminating blinking red light
like a rc car". Since 02:08 that night, after midnight, the blast knocks too: "ye rc bomb can do some
knockback on detonation too".

**What a player sees.** A press of the RC Bomb's button (bought at the Black Market's stall,
3 amethyst, one at a time: `bmcore`'s) puts Hajun's car (`assets/rcbombcar.glb`) 1.5 m in
front of you on the ground, facing your way, its body in your team's colour, a red ring of
2.3 m round it for everyone. The camera goes over the car (as Spectate's goes over your
teammate). Your body stands where it was, and can be hurt. Everything on the screen is put
away but the stick, the jump button and the sword's button, which is now the bomb (the
dynamite's picture on it in red), with the seconds left over it as a potion's are (20s,
19s ...). The stick drives the car as it would walk you: the same mover, the same near
instant turn, at 12 m/s (a run is 10, a run on the speed potion 14); left alone it stands;
the jump button jumps it as a body jumps; it falls off what it is driven off. Its light,
on the aerial, blinks red every second, every half second under 10 s, every quarter under
5 and every eighth under 2. It blows up at the press of the bomb, at the end of its 20 s,
or as its 40 hp go: a fireball's burst; 55 off every player of another team within the
ring, through a shield, knocked 1.5 times as hard as a fireball knocks; 55 off another
team's anchor in reach; the planks within 5 m taken as a fireball takes them, no more (no
dynamite's cascade); traps there taken; units and sentries of another
team 55 the less. A kill is its driver's, said in the chat "by an RC Bomb". The camera
stays over the blast 0.6 s, and then everything comes back as it was. Driven off the
world it is gone with no blast. Your death, or your team out, blows it up at once; lying
flat or asleep it stands with its clock running and its bomb does nothing; held by a trap
you drive. A hand, a sword, a fireball, dynamite, a sentry, an anchor's laser and another
car's blast hurt it and a bus ends it (the hooks' units); a bar over it. A game that ends
while you drive gives you everything back at once.

### The numbers, and whose

| what | number | whose |
|---|---|---|
| price, stack | 3 amethyst, 1 | Hajun's (`bmcore`'s stall) |
| ahead of you | 1.5 m (`RC_AHEAD`) | ITEMS.md's |
| ground under that spot | within 2 m below or 0.5 m above your feet, else at your feet (`OUT_DROP`, `OUT_RISE`) | mine |
| speed | 12 m/s (`RC_SPEED`) | ITEMS.md's, between Hajun's two |
| turn, jump | a body's (`crate::Motion`, TURN_SPEED 22, the body's jump) | Hajun's ("same as player") |
| clock | 20 s (`RC_SECS`) | Hajun's |
| ring and reach | 2.3 m (`RC_RADIUS`, `utility::DRINK_RING_FROM`'s) | Hajun's ("the initial potion drinking radius") |
| damage | 55 to players, to an anchor, to units and sentries (`RC_DAMAGE`) | Hajun's (55 to units and sentries ITEMS.md's) |
| knock | 1.5 times a fireball's, 2.7 back and 2.1 up of a punch's (`RC_KNOCK`) | Hajun's that it knocks; how hard ITEMS.md's |
| planks | within 5 m (`RC_PLANKS`) | Hajun's |
| health | 40 (`RC_HEALTH`) | Hajun's |
| looked on at | 0.6 s (`RC_BACK`) | Hajun's |
| the server's check of a move | no faster than 15.6 m/s across and 11 m/s up, with 4 m in hand (`MOST_SPEED`, `MOST_RISE`, `BURST`) | mine |
| a computer's car arrives | within 0.3 m of its point (`ARRIVED`) | mine |
| the light | blinks 1, 0.5, 0.25, 0.125 s by the seconds left; glows 3 times `black.rc.light` | mine |
| colours | Hajun's four in `ui.ron` (`black.rc.body_*`); the light `#ff2010`, the ring's fill, outline and rim | his four; the rest mine |

### Where it is

- `shared/src/bridge_wars/black/rc.rs`: the numbers; where the car comes out
  (`comes_out`); the knock (`knock_of`); whether an anchor is reached (`reaches_anchor`);
  which ends blow up (`blows`); the server's check of a car's moves (`Pace`); a computer's
  seat's driving (`Drive`, `steer`); what is asked and told (`Asked`, `Told`). `Ask::Rc` (the
  last `Ask`), `Tell::Rc` (before `Tell::Lucky`), `bots::Order::rc`.
- `server/src/arena/black/rc.rs`: the server's half. `Game::use_rc` (from `bmcore`'s
  `use_black`), `rc_asked` (a person's drive and bomb), `steer_rc` (a computer's seat's),
  `rc_step` (the clock, the driver's death, a computer's car stepped), `rc_ended` (from the
  hooks' `unit_ended`), `rc_blast`, `rc_knock`, `rc_knocked`.
- `src/arena/black/rc.rs`: the device's own game's half, offline (the same, by messages:
  `BlackUsed`, `Steer`, `units::Gone`, `units::Blast`), and `rc/drive.rs`: your car (the
  stick, the camera, the bomb, the screen put away and given back, telling the server).
- `src/black/rc.rs`: what every device draws (the model, the team's paint, the blinking
  light, the ring) and hears (`Tell::Rc`).

### Online

The device moves its car and tells the server where it is 15 times a second while it moves
(`Asked::Drive`), as it does your body; the server takes a move it could have made (`Pace`)
and otherwise puts it back (`Told::PutBack`, to that device alone). The car is the hooks'
unit, replicated as `UnitSeen` to everyone; the driver's device holds its own copy where it
drives it (`Frozen { placed: true }`, which `net::smooth` leaves be). The bomb is asked
(`Asked::Bomb`, the place sent just before it); the blast is the server's. Everyone is told
a car is out (`Told::Out`, its seconds by the town's clock) and over (`Told::Over`, where,
and whether it blew up). A person the blast knocks is told it by `Told::Knocked`, to their
device alone (a body is moved by its own device), harder than `Tell::Knocked`'s.

### A computer's seat

`Game::steer_rc(seat, Drive) -> bool` on the server, called from `play_bot` with
`Order::rc` (offline the same through `arena::black::rc::Steer` from `drive_bots`). It keeps
the `Drive { to, jump, leap, blow }` until it is told another, and returns false if the seat
has no car out. Every frame `rc_step` steps the car toward `to` at 12 m/s over the map as a
body is moved (`Units::step`), standing within 0.3 m of it or with no `to`; `jump` is taken
once, `leap` walks it off an edge as a bot's body does. `blow: true` blows it up then,
unless the driver lies flat or asleep (refused, as a person's press is). A seat first uses
the thing (`Order::black = Some(Use::Rc)`), refused while its car is out, dead or flat, or
with none held. Its car is a unit of kind `Car` whose `owner` is the seat (`View::units`).
What it is for: drive it into a knot of another team's players (55 each and a big knock,
off a bridge or an island's edge best), up to another team's anchor (55 off it: two and a
broken ward's mending put back), or onto a bridge someone is on or needs (a hole 5 m round it);
blow it within 2.3 m. The brain should stand its body while it drives
(Hajun: you stand where you were): nothing in the host stands a computer's body.

### Checked

- `roundtown_net`: 6 tests of the rule (`black::rc`), the wire round trip of `Ask::Rc` and
  `Tell::Rc`.
- The server: 14 whole-flow tests of `Game` (`arena::black::rc`): out, driven, put back,
  refused with one out, its drive and bomb refused while its driver lies flat, the game over
  (the builder's); the use refused and nothing spent with none held, its user dead, run
  over, asleep or before the fight, and a driver held by a trap using, driving and blowing
  it up (the checker's: the builder's twelve tested none of the use's own refusals, finding
  3); the press through shields,
  never its own team, the kill its driver's, a computer's knocked harder than a fireball's
  knock; the clock; its health; its driver killed, and a bus; off the world, no blast; lying
  flat; anchors, its own spared, out of reach spared; planks 5 m round as a fireball's and a
  trap there taken; a computer's seat steered, arriving and blowing, refused while flat.
- Hidden runs (`scratch/rc/`, pictures in `RoundTown-wt/scratch-rc/<run>/`):
  - offline on the town's map by day (`off4`) and by night (`off5n`), and on Mars (`off6m`):
    the car out in front, the camera over it, 11 things of the screen put away, the stick,
    jump and bomb alone, the seconds over the bomb (20s ... 6s); driven 4.2 m in 0.35 s; a
    jump; a foe brought beside it and blown up, 100 to 45 and knocked, a teammate unhurt; a
    foe's anchor 120 to 65; driven off the island, gone with no blast; left alone, blown up
    by its clock; everything back after 0.6 s. Hajun's red, blue, green and yellow seen,
    enlarged, and the light blinking (five pictures 0.07 s apart).
  - offline, a seat of the computer's (`bot1`, `scratch/rc/bot.txt`): an RC Bomb used by it
    as its mind would, its car steered to where you stand and stopping 0.3 m off, its bomb:
    you 100 to 45; its second car blown up as its driver died.
  - online against the lane's own server with a teammate watching, by day (`on2`) and by
    night (`on3n`): bought at the stall, one at a time; the car out, the bomb: a Knight of
    another seat's 80 to 25 and knocked off the island, the teammate unhurt, the teammate's
    screen whole and the car, its colour, ring and blast seen on it; driven, a jump, off the
    edge gone with no blast (by day; by night it stuck on a bench and the clock blew it up);
    a car of another seat's punched to nothing blew up on the driver, who was knocked off
    the world by the server's `Told::Knocked`, put down to its owner in the chat.
  - offline, a bridge (`bridge1`, `scratch/rc/bridge.txt`): after 100 s of the computer's
    players building, the car put on the plank furthest from the team islands (the end of
    a bridge at a sapphire island) and blown up: 201 planks to 197, a gap where it stood.
- Not seen running: the car hurt by a fireball, dynamite, a
  sentry or a laser, or run over by a bus (the hooks' units, their tests), the bomb refused
  while lying, a team out with a car about, the knock of a player of another team online
  (a teammate's device and the driver's own were seen). Nothing on a phone.

### Calls that were mine

- Where the car comes out when the ground ahead is far below or above you: at your feet.
- The server's check of a car's moves (a body's numbers scaled by the car's speed), and a
  car put back where it was last taken rather than ended.
- The bomb button shows the dynamite's picture tinted `black.rc.picture`; the seconds over
  it, as a potion's seconds are.
- The light's blinks and how bright it glows (at 8 times its colour it drew a pale peach
  from overhead; 3 times reads red); the ring's colours; the burst is `fire::burst`; no
  sound (there is none for a blast yet).
- While driving, the alerts across the screen are put away with the rest. (The compass,
  the tracker's arrow, was left showing until the checker put it away with the rest, Hajun
  having said "nothing else": finding 1 of the check, below.)
- The car bumps the map and what stands fixed, not bodies (units are in nobody's way).
- A person knocked by the blast is told by `Told::Knocked`, not `Tell::Knocked`, the knock
  being harder than any `Tell::Knocked` carries.
- A computer's car stops 0.3 m off its point, and its bomb is refused while its driver lies.
- A game that ends while you drive gives you back everything at once (the scoreboard).

### Outside what is mine

- `src/chat.rs`: `ChatRoot` `pub(crate)`; `src/market.rs`: `ShopWindow` `pub(crate)` (both
  put away while driving).
- `src/arena/black.rs` (`bmcore`'s): `mod rc` is `pub(super)`; `server/src/arena/black.rs`:
  `Use::Rc` off the test's list of the unbuilt.
- The hooks' `server/src/arena/units.rs`: `unit_ended`'s `Car` arm calls `rc_ended`;
  `Game::blast`'s knock of units is `rc_knock()` for the RC Bomb. `src/arena/units.rs`:
  `blasts_offline` knocks players and units by `knock_of` for it.
- `server/src/arena.rs`: `harm()`'s knock for the RC Bomb and its `Told::Knocked`;
  `play_bot` passes `order.rc` to `steer_rc`; the `Ask::Rc` arm. `server/src/builder.rs`
  passes `Ask::Rc` by. `src/arena.rs`: `drive_bots` writes `Steer`; `feed_line_by` names
  the RC Bomb. `src/net.rs` passes `Tell::Rc` by.

### The check (2026-12-13, after midnight)

A second pair of eyes read the lane's whole diff against Hajun's words and mended what it
found, each its own commit (`RoundTown-wt/scratch-rc/check/FINDINGS.md` has them whole):

1. The compass (the tracker's arrow and its words) stayed on the screen while you drove,
   where Hajun said "nothing else": put away with the rest (`compass::Needle`, `Words`).
2. The punch's range was drawn by your standing body while you drove: not while a body is
   held by `Frozen` (`range::follow`), Blend In's marked seeker's kept.
3. The use's own refusals were not tested (above): tested.
4. On the desktop the things' keys (Q, 1 to 5) used what was on the buttons from your
   standing body while you drove: not while `Frozen` (`utility::buttons`), as the punch.
5. This entry was dated 2026-12-14: 2026-12-13, as the night's work is.

Seen in a hidden run offline on the town's map (`chk1`, `scratch/rc/check.txt`): with the
compass and a fireball held, the RC Bomb pressed: 13 things of the screen put away (11
before the mend), no arrow, no words and no range by the body; key 1 pressed while
driving left the fireball on its button; after the bomb, the compass and the range back,
and key 1 threw the fireball. Not on a phone.
