# Ground Slam (lane `slam`)

## 2026-12-13: Ground Slam, whole

**Hajun's words** (his sheet, `bridgewarsgameevent.md`): "Ground Slam: cost: 2 amethyst,
max stack 2; (similar to brawlstar el primo's flying elbow drop - similar ui to dynamite
where its a arched line + circular radius): - ur player character will jump/lunge toward
the center of where u aimed it at and on landing, it will flatten every enemy character in
that radius for 2 seconds. you cannot escape by jumping, but u can escape if u used leap
potion and jumped." And later that night: "groundslam should deal some damage too like
maybe 20dmg".

### What now happens

- **Bought** at the Black Market's stall for 2 amethyst, two to a button (bmcore's frame).
  **Aimed** as a stick of dynamite is: its arch and its ring, 2.5 to 10 m, a quick tap
  4.5 m.
- **Let go of, you leap.** You leave the ground and come down where you aimed, after 0.45 s
  and 0.035 s more for every metre (0.54 s at 2.5 m, 0.8 s at 10 m). The arc rises 1.5 m and
  a quarter of the distance more over the straight line between the two ends: 4 m at 10 m.
  Seen from overhead it does not slide along a straight line. It goes along the arch you
  aimed with, up the screen and back, as a stick of dynamite does (mine).
- **The flight goes through anything.** You come down onto whatever is there: the ground,
  a bridge, or the void. The void takes you as it takes anyone; over the void you come down
  as high as you left and fall on from there.
- **In the air**, you face the way you go and the stick, the jump, the punch and every
  button are deaf. You can be hurt, but no knock moves you. Online the server refuses
  anything you ask to use.
- **On landing**, every enemy character within 3 m of where you come down (and half a
  body's width more, as a blast counts it) and within 2.5 m over or under it is affected:
  - **players** take 20 through their shields (your kill if it kills them; the chat says
    "{killer} killed {name} with a Ground Slam."), then lie flat for 2 s, on their faces with
    the seconds counted over them (bmhooks' `Down::Slammed`);
  - **someone asleep** is woken by the damage and lies flat instead;
  - **sudden death's zombies** lie flat 2 s, and nothing hurts them;
  - **another team's Knight or Graveyard zombie** takes the 20 and lies flat 2 s.

  Nobody is knocked. Your own team is never touched.
- **Who escapes.** Anyone under a leap potion and 0.5 m or more off the ground under them
  at that moment is neither flat nor hurt. A plain jump saves nobody.
- **The ring.** Where you come down, a ring goes out to 3 m in your team's colour in a
  quarter of a second and fades out by half a second (mine). Your own landing makes the
  punch's sound (mine: those are the sounds there are).
- **When it cannot be begun.** It is refused, with nothing spent, while you lie flat or
  asleep, are held by a trap, drive an RC car, are already in the air on one, or are dead;
  and when it would come down more than 5 m over the feet that leave the ground
  (`SLAM_CLIMB`, `Leap::climbs_too_far`: someone fallen deep past an island's edge aiming
  back onto it; the checker's, below).
  A potion being drunk is put down as the aim is taken up (`utility`'s, as for every aimed
  thing). Offline, drinking refuses it too.
- **Killed or laid down in the air**, the leap is over where you are and lays nobody down.
  One in the air as the game ends is over.

### How it is built

- **The rule** (`shared/src/bridge_wars/black/slam.rs`): `Leap` (`aimed`, `at`, `high`,
  `lean`, `rising`, `heading`), `reaches`, `escapes` and `lands_on`, the one rule both hosts
  ask of every body and walking unit, plus the numbers.
- **The flight belongs to the device that moves the body**, as a walk does. "The body flown
  is a person's own device's" (the brief).
  - A person's device flies its own body. The server says go (`Tell::Slam { to, secs }`, to
    that device alone), and only then does the body leave the ground; an ask it refuses
    does nothing.
  - The body is told to the server fifteen times a second all the way. The server's move
    check (`players::Pace`) lets that through at every reach, onto ground up to 5 m higher,
    twice running (`a_ground_slam_is_a_move_a_body_can_make`): 10 m over 0.8 s is 12.5 m/s
    across, under the check's 52.
  - A seat of the computer's is flown by its host frame by frame, its brain not stepped
    meanwhile, and put down where it lands (`Squad::carried`, new).
- **The landing belongs to the host.** It knows when and where from the ask, and judges
  whoever is there then.
  - Players are hurt through `hurt_by` (`Weapon::Slam`), as every damage is, which wakes,
    reveals, credits the kill and feeds the chat.
  - They are laid down through `lay_down(Down::Slammed, 2.0)`; zombies are laid down alone,
    and units go through `Units::hurt` and `lay`.
  - Everyone else in the game is told it came down (`Tell::Slammed { seat, at }`), for the
    ring.
- **Server** (`server/src/arena/black/slam.rs`): `Game::use_slam`, `slamming`, `slam_step`,
  `slam_down`, `flush`. Outside my files:
  - `Game::fight` skips a seat in the air;
  - `hear`'s `Ask::Use` refuses anyone in the air;
  - the `unbuilt` list in `black.rs`'s Lucky Box test lost its Slam line.
- **Offline** (`src/arena/black/slam.rs`): `used` and `land`, the same rule by this device's
  own game, over the bots' nav.
- **Device** (`src/black/slam.rs`): `hear`, `take_off`, `fly` and `rings`. Outside my files:
  - `crate::Carried`, a marker that keeps a body out of `move_bodies`' query (`lib.rs`);
  - `bridge::lay` lays nothing under a leap;
  - `arena::drive_bots` leaves a carried bot alone;
  - `arena::use_things` uses nothing in the air;
  - `net::BEHIND` is now `pub(crate)`, and `net` has an arm for the two `Tell`s;
  - `feed_line_by` has the word for `Weapon::Slam`, and `ui.rs`/`ui.ron` have
    `black.slam.weapon` ("a Ground Slam").
- **Protocol**: `Tell::Slam` and `Tell::Slammed` go before `Tell::Lucky`, and
  `chat::Weapon::Slam` goes after `RcBomb`. `PROTOCOL_VERSION` stays 36.

### Numbers, and whose

| What | Number | Whose |
|---|---|---|
| Price, stack | 2 amethyst, 2 | Hajun's |
| Flat | 2 s | Hajun's |
| Damage | 20, through the shield | Hajun's ("maybe 20dmg") |
| Reach | 2.5 to 10 m, tap 4.5 m (dynamite's) | the integrator's |
| Ring | 3.0 m | the integrator's |
| Height of the ring's reach | 2.5 m | the integrator's |
| Time in the air | 0.45 s + 0.035 s/m | the integrator's |
| Arc | 1.5 m + 0.25 of the distance | the integrator's |
| Leap potion escape | 0.5 m off the ground | the integrator's |
| Body's half width counted in the ring | 0.45 m (`BODY`, as a blast counts) | mine |
| Path across the ground | along dynamite's arch | mine |
| Ring's look | out in 0.25 s, gone by 0.5 s, 0.9 solid at first, band 22% of its radius, 6 cm up | mine |

### Checked, and where

**Suites**, in the worktree. All three pass:

| Suite | Passed | Ignored | Base (`9e9332d`) |
|---|---|---|---|
| `roundtown_net` | 450 | 17 | 447 |
| `roundtown_server` | 236 | 13 | 226 |
| the game's (`--lib`) | 786 | 8 | 785 |

Of mine:

- **Shared**: the leap's ends, its arc and its lean up the screen, its time, the ring's
  reach and height, own team, a leap potion off the ground and a plain jump, and the void.
- **Server**, whole flows of `Game`:
  - from a person's seat: spent once, their device told, nobody down in the air, a second
    refused while in the air, enemies flat 2 s with 20 off (less through a shield), the
    teammate and anyone beyond the ring as they were, up again after 2 s;
  - from a computer's seat: flown along the leap each frame, its brain's body with it, put
    down exactly where it was aimed, laying down who is there;
  - a kill credited to the slammer and said by the slam;
  - a sleeper woken and flat;
  - a Knight hurt and flat, a Graveyard zombie killed by the slammer, the slammer's own
    team's Knight as it was;
  - sudden death's zombie flat and unhurt;
  - a leap potion 3 m up out of its way, a plain jump and a potion on the ground not;
  - refused with nothing spent while held by a trap, driving an RC car, flat, run over,
    asleep or dead;
  - killed or laid down in the air: over, nobody down;
  - the game's end in the air: nothing left;
  - a computer's slam into the void: comes down as high as it left and falls to its death.
- **The move check**: `players.rs`' `a_ground_slam_is_a_move_a_body_can_make`, fifteen a
  second, at every reach, onto ground 0, 2.5 and 5 m higher, twice running.
- **The game**: the ring goes out to the reach and fades, lying flat face up.
- **Postcard**: `Tell::Slam`, `Tell::Slammed` and `Weapon::Slam` come back as sent.

**Hidden runs**, looked at with the small things enlarged. The pictures are in
`RoundTown-wt/scratch-slam/<run>/`, and the scripts in `scratch/slam/`.

- `off_town_day` (`off_town.txt`, town map, by day):
  - the aim's arch and ring;
  - in the air (the camera rises with you);
  - down, with the ring going out in your team's yellow;
  - the two of the next team held where it came down: "20" each and "2s" over them, flat
    (their health 1.0 to 0.8, `Slammed`, 1.81 s left);
  - your teammate held 1.6 m off, and the team after's held 3.6 m off, untouched;
  - up again 2 s later.
- `off_town_night`: the same at night, on the blue team. The blue ring reads clearly over
  the dark island.
- `off_mars_day` (`off_mars.txt`): the same on Mars, on its red ground, with the yellow
  ring.
- `off_escape` (`off_escape.txt`): of the next team, one held 1.5 m up under a leap potion
  (neither flat nor hurt) and one held 1.2 m up with none (20 off and flat).
- `on_day3` and `on_night` (`on_a.txt`, the slammer; `on_b.txt`, its teammate looking on;
  the lane's own server, town map, 40 of everything):
  - two bought at the stall (amethyst 40 to 36);
  - the server's journal: `seat 0 leapt from [3.0, 0.2, 4.6] to [3.0, 0.2, -2.5], 0.70 s`,
    `used Slam ...: true` and `came down at [3.0, 0.2, -2.5]`;
  - the slammer's device in the air at 3.3 m and down at [3.07, 0.25, -2.31];
  - no put-back: it went on from where it landed;
  - the teammate's device saw the body go up the screen bigger than those on the ground,
    its shadow apart from it, and come down, with the ring in the slammer's colour going
    out as the body lands there (drawn `net::BEHIND` late);
  - the second slam, 4 m to the right into the pond's void, came down as high as it left
    and fell ("seat 0 fell").

  The flight as others draw it from the moves is good enough: it is **not** told to
  everyone (mine; the brief left it to the look).

### Not checked

- **A person laid down online.** Two people are one team, so nobody of another team was
  slammed in an online run. The server's tests lay people down, and how a device draws
  someone laid down online is bmhooks' (`Flattened`, seen in their runs).
- **The leap potion and the plain jump online**: seen offline and in the server's tests.
- **The computer's players using it.** No brain orders a slam yet (the bots lane's).
  `Order::black` with `Use::Slam` is flown and landed by the server's tests alone.
  **Offline, a computer's seat's slam has never run**: no test of the device's covers it
  and every hidden run slams from your own seat (`drive_bots` -> `BlackUsed` -> `used` ->
  `Leapt` -> `take_off` by its `Seat` -> `fly`, `land` with `Squad::carried`). Corrected
  by the checker: this line said offline's tests flew one too.
- **No phone.** The flight's look on a phone and the move check against a real phone over
  a real network are not seen.

### Calls that were mine

- The path across the ground follows the aimed arch, not a straight line.
- The device waits for the server's word before leaving the ground, rather than leaping
  at once and being put back.
- Over the void the leap comes down as high as it left and falls on as fast as it came
  down.
- Landing is on the device's own floor within 0.6 m over the server's.
- A walking unit's own potion: a Knight is out of the way on its owner's leap potion, as
  the integrator has a Knight drink its owner's potions.
- Bridge building lets go of the bridge being laid as you leap.
- `Squad::carried` keeps whatever the bot was about, and finds its way again from where
  it lands.
- The ring's look, and the punch's sound at your own landing.
- In the air you are knocked nowhere: a knock that lands is dropped as you come down.

### The checker's mends (2026-12-13, after midnight)

A second session read the lane's work against Hajun's words and `ITEMS.md` and mended
four things, each a commit of its own:

1. **A slam begun far under where it would come down is refused, nothing spent, on both
   hosts.** Someone knocked off an island and falling 12 m under its top, aiming back onto
   it, was carried up onto the island. A computer's seat, flown by the server, climbed out
   of the void. A person's device could not fly that rise past the server's move check
   (`players::Pace`: 11.05 m/s up, 4 m in hand): it was put back move after move and fell,
   while the server laid down and hurt whoever stood where the slam came down. Now a leap
   that would come down more than `SLAM_CLIMB`, 5 m, over the feet it leaves from is not
   begun (`Leap::climbs_too_far`, asked by `use_slam` and offline's `used` before anything
   is spent). 5 m is what the move check was shown to let through at every reach. Mine:
   `ITEMS.md`'s "You leave the ground at the release" is from the ground. Tests: the shared
   rule; the server's `Game` refusing it for a person's seat and a computer's alike, and a
   slam from 1.5 m under the top still going (it failed before the mend); the move check
   refusing such a leap's flight.
2. **A body that leaps off a bus rides it no longer.** `move_bodies`, which alone says
   what a body rides, leaves a carried body alone, so off a bus's roof yours stayed
   "riding" it all through the leap and was told to the server as a place on the bus,
   which the move check refuses as you leave it (`Tell::PutBack` onto the bus, move after
   move). `take_off` now sets its `Riding` to none. Test: `take_off` on a body riding
   something (it failed before the mend). Not seen in a run: offline nothing is checked,
   and no online run put anyone on a bus.
3. **This account** said offline's tests flew a computer's slam; they do not (above).
4. **The ring's material** is written only as it fades, not every frame of its half
   second (`Assets::get_mut` has it sent again whether or not anything changed).

After the mends, in the worktree: `roundtown_net` 451 passing (17 ignored),
`roundtown_server` 238 (13), the game's 787 (8), none failing; `rtlint` clean. No hidden
run after them (two builds of the game crate at most tonight: one to see finding 2's test
fail, one for the suite); the builder's pictures were looked at, the rings enlarged, by
day, by night and on Mars.

Left, for the integrator: a Life Grip on a slammer in the air (the `grip` lane's) would
have two flights write one body, and the server's slam would still come down at its end;
one has to end the other. On a real network others may see the ring a frame or a few
before the body comes down (it waits `net::BEHIND` from the server's landing; the
slammer's body comes back through the server by their round trip later).
