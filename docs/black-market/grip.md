# Life Grip (lane `grip`)

## 2026-12-13/14: Life Grip, on both hosts and on every device

Hajun's paragraph (`bridgewarsgameevent.md`, 2026-12-13): "Life Grip: (cost: 1 amethyst, max
stack 2) similar to overwatch lifeweaver's life grip ability, it pulls your teammate through
the air wherever they are to in front of you, on solid land or bridge: not void, no
collision, so even if ur teammate is next to a collision between them and you, it should
still pull them through that thing until they reach where u are so that its glitchless.
pull shouldnt be instant, but like transition time similar to the time it takes for
lifeweaver to pull you, similar visual effects and mechanism. if in front of you is void,
then put ur teammate on nearest ground beside you instead."

**What now happens.** The Life Grip is sold at the black stall (1 amethyst, two to a button:
`bmcore`'s stock) and is pressed, not aimed. Pressed, your teammate (the other seat of your
island), wherever they are on the map, falling into the void too, is lifted and carried
through the air to you, through everything in the way (walls, rocks, the Mars dome, an
island they pass under), and comes down:

- 1.5 m in front of you, if that is ground or a plank of any bridge (the integrator's);
- else on the nearest ground beside you within 3 m, looked for from a body's width out
  (1 m) in rings 0.25 m apart, the point straight ahead first and then those either side
  of it, nearer the front before further round (Hajun: "put ur teammate on nearest ground
  beside you instead"; the rings mine);
- else at your own feet, if they stand on something (since the merge, below).

Ground counts only from 1.5 m over your feet to 3 m under them (mine), so a rock or a roof
high over you, or ground far under you, is never where they come down. They come down facing
as they were.

The pull takes 0.6 s and a second more for every 60 m, never more than 1.6 s (the
integrator's, after Lifeweaver's pull): a pull across the town map's 135 m takes 1.6 s, one
of 20 m 0.93 s. It goes slowly at first and at the end (smoothstep along the straight way)
over a low arc, rising 0.5 m and 0.04 m more for every metre of the way, 2 m at most, at its
middle (mine).

Meanwhile nothing hurts them (a blow, a fireball, dynamite, a sentry, the laser, a unit, a
zombie, a bus), nothing knocks them, nothing lays them down, no trap takes them and no
sentry, laser or unit goes for them, and they do nothing (no stick, no button; the
computer's player thinks nothing). A trap that held them lets go as the pull begins (the
integrator's). Lying flat or asleep goes on, its time running, and they lie where they come
down (the integrator's). Someone falling into the void is dead only at the bottom: a pull
begun before then saves them, online too where their own device found the bottom an instant
after the server began the pull (the server goes by its own clock: the fall is not a death,
and the device, told of the pull, stands them up again with their bridge metres back).

**Refused, and nothing spent**, while your teammate is dead or out (the integrator's),
or their seat is empty, or they have left the game's room, or they are already being
pulled, or you are (mine). The frame refuses it before that to anyone dead, flat or
asleep, or not holding one (`bmcore`'s `Game::use_black`, `black::may_use`, untouched).
You may use it while you fall. If you die while your pull goes on, it goes on (mine);
if the one pulled leaves the game or goes out, it is over where they are (mine); if the
fight ends while they fly, they are down where they were to at once (mine).

**What everyone in the game sees** (the integrator's, after Lifeweaver): a ribbon of light
in the puller's team's colour from the puller's middle to the middle of the one pulled, a
flat strip as the camera overhead sees it best: its glow 0.6 m wide, a bright middle 0.16 m
wide in the team's colour drawn 45% of the way to white (`black.grip.core`), wavering 0.35 m
to either side in waves 7 m long that run from the puller to the one pulled at 2.5 a second,
twisting every 10 m, narrowing to a quarter over the 2.5 m at either end (so that a 140 m
ribbon is as wide by the bodies as a 12 m one); and a bubble round the one pulled, 1 m out,
its middle 0.9 m over their feet, in the team's colour at 28%, with a bright rim, swelling
in over 0.15 s and breathing 5% three times a second. Both stay 0.15 s after the pull's end
(everyone else's copy of the one pulled is two updates behind) and fade over 0.3 s. All of
it unlit and see-through (`AlphaMode::Blend`), drawn as bright as the punch's range is
(`range::bright`), seen from both sides, casting and taking no shadow (all these numbers
mine). The ribbon is hidden where its puller is not seen here (invisible to another team),
the bubble where the one pulled is not. No sound (mine: the game has none that is a pull,
and the lanes play only sounds that exist).

### How it is built

- **The rule**, `shared/src/bridge_wars/black/grip.rs`: `teammate`, `ahead`,
  `standing_on` (the nav's ground or a plank), `landing`, `grip_secs`, `grip_rise`, and
  `Pull` (who, whom, from, to, how long, how far along; `at` the arc, `tick`, `sane`), which
  is what is sent. `Tell::Grip(Pull)` (`shared/src/lib.rs`, directly before `Tell::Lucky`).
  `Squad::carried` (`shared/src/bots.rs`): a computer's player put down where a pull left
  it, its body standing there and everything it was in the middle of forgotten, thinking
  afresh.
- **The server**, `server/src/arena/black/grip.rs`: `Game::use_grip(seat, at)`, reached
  through the frame's `Game::use_black(seat, at, Use::Grip)` for a person's `Ask::Use` and
  a computer's order alike; `Game::gripped(seat)`; `Game::grip_step(dt)`, last in
  `black_step`, flying every pull; `flush`. **The server flies the one pulled itself**
  (mine): as the pull begins a person's body is put back where the server has them
  (`Tell::PutBack`, its arrival bumped, so that anything their device sent from before is
  dropped), then everyone in the game whose device is there is told `Tell::Grip`; each tick
  the server puts their body where the arc has them (`Spot`, written only as it changes,
  `still` on the frame they land), so that everyone else sees them fly as anyone moves.
  The one-line guards in `server/src/arena.rs` (`run_over`, `hurt_by`, `harm`, `wound`,
  `zap`, the away's fall and the computer's turn in `fight`, `snare`, `Ask::Respawn`,
  `Ask::Use`; and `step`, as the fight ends, `Game::grip_over`) and `server/src/arena/units.rs` (`lay_down`, `standing`) say "nor whoever a
  Life Grip is pulling".
- **Offline**, `src/arena/black/grip.rs`: the frame's `BlackUsed` for `Use::Grip`, the
  same refusals by the device's own game, the landing by the offline nav, the grip spent,
  the trap let go of, the one pulled spared every hurt (`Health::spare`, a field added to
  the arena's `Health`); `landed` puts a computer's player down in its brain
  (`Squad::carried`). `drive_bots`, `snares_offline` and `squash::run_over` leave a body
  in flight alone (`Without<Flight>`).
- **Every device**, `src/black/grip.rs`: hears `Tell::Grip` online (the device's own pull
  offline), draws the ribbon and the bubble, and flies the body this device moves (yours
  online, frozen to the stick and telling the server nothing; anyone's offline) along the
  pull's own arc, landing it where it was to, its building put back on if it was. Online,
  should your device have counted a fall dead an instant before the pull came, you are
  stood up again and your bridge metres given back.

### Checked, and where

- Unit tests: roundtown_net 451 (447 at the base: its stub's one test replaced by five),
  the server 233 (226 + 7), the game 788 (785 + 3); none failing. The shared rule's
  tests: the teammate, the arc, the time, the landing (in front, beside, at your feet,
  never high or low), and on both maps the landing never over the void where there is
  ground by you. The server's whole-flow tests: a person's pull (spent, the arc, landed,
  standing); a computer's pull of a person out of their fall (by `use_black` as a bot's
  order is, with the Respawn their device sends during it ignored); every refusal (dead,
  out, gone, vacant, already pulled, the gripper pulled, the gripper flat, none held),
  nothing spent in any; a trap let go of and a flat body flat still where it lands; a pull
  of someone who leaves ended where they are, and the gripper dying stopping nothing; the
  room told (`PutBack` before `Grip`, arrival bumped, `Grip` to every device, the body
  written each frame and still at the end); a fight ending mid-pull setting a person and a
computer's player down where they were to, nobody left being pulled. The device's: what is drawn lasts the pull and
  a moment and fades; the ribbon runs end to end, wavers no further than it may, is as wide
  by the bodies long or short, and is never empty or no number; a body flown along its pull
  comes down where it was to, building let go of and back.
- Hidden runs (`RT_BACKGROUND`, the lane's harness; pictures in
  `scratch-grip/<run>/`, small things enlarged):
  - `off_town` (offline, the town map, by day; `scratch/grip/off.txt`): your pull of the
    computer's teammate in front of you; your teammate dropped over the void 8 m out and
    pulled out of its fall (17.5 m, 0.89 s) to in front of you; you flown over the void,
    let fall, and the computer's teammate, given a grip and using it as its order would,
    pulling you out of your fall (14.9 m, 0.85 s; you flown, frozen, health 100, not dead,
    down on its island).
  - `off_mars_night` (offline, Mars, at night): the same three, 4.7, 19.1 and 16.3 m.
  - `on_town` (online, two copies against a server on this PC, the town map by day;
    `on_a.txt` Mochi, `on_b.txt` Dubu): Mochi buys two grips at the stall; Dubu goes off
    their island over the void and falls; Mochi pulls Dubu 141.7 m across the map to in
    front of them (1.6 s), seen from both copies (Mochi's: the wavy yellow ribbon running
    off the screen to Dubu; Dubu's: themselves in the bubble flying over the roads, the
    ribbon back to Mochi); Dubu then falls again, dies, stands again on their island and
    is pulled 132.6 m to Mochi. Dubu landed 1.5 m in front of Mochi each time.
  - `on_mars_night` (online, Mars at night; `on_a_mars.txt`, `on_b.txt`): Dubu pulled
    108.1 m out of a fall through the dome's walls into its middle, and again 20.0 m
    (0.93 s) across the middle; the green ribbon and the bubble round Dubu seen from both.
- `rtlint` clean.

### Not checked

- On a phone: nothing of it.
- A computer's player choosing to use it: the `bots` lane's (the test and the offline run
  above use it as an order would, given one).
- Offline, whether a sentry or an anchor's laser still shoots at a body in flight (it is
  hurt by nothing there, `Health::spare`, but a shot might be drawn, and damage numbers
  float); not seen in the runs.
- Loot: a body flown over a pad or over things lying about picks them up as anyone walking
  there would, on both hosts; left as it is (mine: harmless, and rare).
- A body lying flat (a bus) or asleep pulled on a device: the server's test has it lying
  on where it lands; on the device, how the flight and the lying look together was neither
  tested nor seen in a run.
- Online, your device counting your fall dead an instant before the server's word of the
  pull (it stands you up again and gives your bridge metres back): the server's side is
  tested (the Respawn ignored), the device's was not met in a run.

### Calls that were mine

The server placing the one pulled itself (above); the landing's rings and heights; the arc;
the refusals while either is being pulled; the gripper's death stopping nothing; a pull
ending where they are if the one pulled leaves or goes out, and everyone set down where
they were to as the fight ends; the online fall counted dead an
instant before; every number of what is drawn; no sound.

## At the merge (the integrator, 2026-12-14)

The grip's checker's report is `specs/1213/reports/grip-check.md` (kept outside git); its
two mends are in (pulled, you use nothing on your buttons offline either; offline no
sentry, laser, unit or zombie goes for a body being pulled). Of what it left, the
integrator did four things, and wrote two more where the grip met the other eight:

- **With no ground by whoever presses it, the grip is refused, nothing spent** (the
  checker's finding 5, seen: a computer's player that was falling pulled its teammate
  to its own feet, 1.8 m under the floor, and both fell). Hajun's "on solid land or
  bridge: not void". `landing` gives none then: in front, else beside within 3 m, else
  your own feet **where a body can stand there** (the end of a bridge one plank wide),
  else nowhere. Tests in `shared/` and the server's.
- **Offline a computer's player being pulled is held still** as yours is (`Frozen`,
  placed), so that nothing steps it on under its old intent while it flies (the
  checker's finding 3).
- **Pulled again while the device still flies the pull before** (finding 4): the second
  gives back what the first set aside, building too. A device test.
- **A pull ends the Ground Slam of whoever is pulled**, which comes down on nobody (the
  server's `Game::slam_cut`; the slam's hold on the body off as the pull's goes on;
  offline the leap dropped). A server test, which fails without it.
- **Whoever drives an RC car and is pulled drives on**: held as a driver again once
  down (`Flight.was`), and free if the car ended while they flew. A device test.
- `Squad::carried`, which this lane and the slam's each wrote, is one function.

Left as the checker found them: two grips on each other in one frame both go through
offline (the server refuses the second); a body pulled off a bus faces as it did on the
bus; the ribbon shows other teams where an unseen teammate is while they are pulled
(they cannot be hurt meanwhile); what lies within 1.5 m under a pulled body is picked
up. **None of the joins above has been seen in a run.**

