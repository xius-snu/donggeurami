# The Black Market's hooks (lane `bmhooks`)

## 2026-12-13: lying down of three kinds, things switched off, units

**What.** These are the three things the Black Market's seven lanes build on. None of them
is an item. What each lane calls is in `specs/1213/CONTRACT-hooks.md`, and the design is in
`specs/1213/hooks-design.md`.

### Lying down

Anyone can now be laid down as one of three kinds, `Down`:

- **Run over**, as a bus has done since 2026-11-16.
- **Slammed**: on the face, the seconds counted over them.
- **Asleep**: on the back, limbs at rest, no seconds.

One rule decides what happens when someone already lying is laid down again (`Lying::lay`):

- The later end wins.
- A sleeper who is run over or slammed lies that way instead.
- Someone flat who is put to sleep stays as they are.

Any damage wakes a sleeper first, and the blow that wakes them knocks them nowhere. A bus
runs a sleeper over, which wakes them, but never runs over anyone already flat. Whoever lies
down in the air comes down to the floor under them (mine). Online, the server sends the kind
along with the time in `Flattened`. Your own device lies down as told when you are slammed
or asleep, and gets up when the server says you are woken.

### Switching things off

A sentry, an anchor's laser, a trap or a blindness trap can be switched off until a time
(`Jams`), and comes back on by itself:

- A sentry or a laser shoots nobody while off, then no sooner than half a second after
  (`JAM_WAKES`, mine).
- A trap or a blindness trap catches nobody while off, and is not used up.
- While a trap is off it is told to every device, not only its own team's.
- Devices are told of every jam but a blindness trap's (`Jammed`).
- `Snare` now carries its `id`.

### Units

A unit is a body or a thing that has no seat (`Units`): the Knight, the Graveyard's ghoul and
the RC car.

- **Made and ended.** It is made, hurt in one place (`Units::hurt`) and ended once, with why
  and by whose doing.
- **Hit.** A unit of another team is hit like a player:
  - a punch;
  - a fireball, which knocks it;
  - dynamite;
  - a sentry, whose kill is its thrower's;
  - a laser;
  - a bus: a walker lies flat with 20 taken off, a car is ended;
  - the void: credited to whoever hit it last.
- **Aimed at.** Sentries and lasers aim at the nearer of a player and a unit, and never at an
  unseen one.
- **Shown.** The room is shown every unit by comparing. A walker is a body dressed as anyone
  is, with an id no seat has; a car is a place for the `rc` lane's model. On a device a unit
  has its bar in its team's colour whoever looks, and no name. A car's bar is low (0.9 m,
  mine).
- **A lane's part.** A lane fills one arm per kind: the walker's mind, what an end does, the
  name and look. Every arm is empty now.
- **Hurting a radius.** A lane's own blast hurts everything in a radius (`Game::blast`; a
  `Blast` message offline).
- **Kills.** `Weapon::{Knight, Ghoul, RcBomb}` name a kill by a lane's unit or blast. The chat
  says a bare kill until each lane adds its word.

### Hajun's words

The brief is the Black Market of 2026-12-13 (`specs/1213/ITEMS.md`); these hooks are what its
items need, not items he named. His words they go by, from `bridgewarsgameevent.md`:

- Lying asleep, the Sleep Dart: "the first enemy hit falls asleep for 5 second (lay flat on the
  ground but upwards rather than facing downwards, with a small "zZZ" animated white sleep text
  effect as well as the timer, and any damage they take wakes them up."
- Lying slammed, the Ground Slam: "on landing, it will flatten every enemy character in that
  radius for 2 seconds."
- Switched off, the EMP: "every enemy sentry, anchor lasers, traps, blindtraps that ever get
  inside the emp radius are disabled until the 8 second timer is up + 5 more second. the traps
  become visible too for the duration".
- Units: the RC Bomb "has 40hp - so it has healthbar - and it is attackable with normal attack,
  fireball, sentry, anchor laser, etc, and it still explodes on death"; the Graveyard's zombies
  "each have 60 hp, and 8attack"; the Knight "has 80hp and iron sword, and attacks nearby
  enemies within its vision radius, and stays alive for 60s".

(The checker, 2026-12-14: this section quoted none of his words until then.)

### Checked

- **Unit tests.**
  - `roundtown_net`: 437 tests pass, 7 of them on lying down, 3 on switching things off, 11 on
    units, and 5 in `lib.rs` (the four switched off, and sentries and lasers aiming at units).
  - The server: 224 tests pass, 16 of them whole flows in `server/src/arena/units.rs`:
    - a unit of each kind punched to nothing, ending once as killed by the hitter;
    - a fireball and dynamite on another team's unit;
    - a laser on a unit, never an unseen one and never its own team's;
    - a sentry's kill credited to its thrower;
    - a bus laying a walker flat and ending a car;
    - the void, and a lane's own end;
    - `Game::blast` and `foes`;
    - a sleeper woken by a punch, a fireball, dynamite, a sentry, a laser and a bus;
    - slammed over asleep, a sleep running out, a zombie laid down;
    - each of the four things switched off and coming back;
    - units shown as they change, and none left after `close`.
  - The game: 781 tests pass. The two that already failed at base still fail.
- **Hidden runs, by day and by night**, with pictures enlarged:
  - Offline: a knight and a car of another team stand with their bars, are punched to nothing
    and are killed by you, as the log says. You were slammed (on your face, "3s") and asleep
    (on your back, no seconds). A walker was asleep, then laid run over (on its face, "4s").
    Another seat was slammed.
  - Online, on a server of the lane's own with `RT_BM_TRY=1` and two copies: the same from A,
    with B seeing the units, A slammed and asleep, and the walker asleep and run over. The
    server's log has each end once, as killed by A's seat, and the clearing.

### Not checked

- Not seen on a phone.
- Not checked in a run:
  - a jam: the server's tests and the rules' cover it;
  - a trap told to the other teams while it is off;
  - you asleep, woken by a bot's blow (it happened once offline, not looked at).
- On Mars: every run was on the town's map.

### Calls that were mine

- Half a second before a jammed thing works again.
- Whoever lies down comes down to the floor, at 20 m/s.
- How a sleeper lies: 0.2 m up and 0.8 m along, arms 0.3 rad out.
- A car's bar 0.9 m up.
- A bus runs over units on crossings too: the buses stop for players alone.
- The server's lay-down is `Game::lay_down`, because `Game::lay` already throws a trap.
- Offline, the scratch line `down other` lays down the nearest other body rather than the
  next seat.
