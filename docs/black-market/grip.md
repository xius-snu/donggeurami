# Lifeline, the Life Grip until 2026-12-15 (lane `grip`)

## 2026-12-16: a shot puts the wait down no longer

Hajun: "also any item like potion drinking kind of thing should not be canceled by a sentry
attack or anchor laser attack". The Lifeline's wait is put down by a blow as a potion's
drink is, and as a potion's drink is, no longer by a sentry's shot or an anchor's laser:
yours (`utility::SHOTS_PUT_NOTHING_DOWN`), and the computer's players'
(`bots::SHOTS_SPILL_NOTHING`). And the computer's players now and then come down from it in
a Ground Slam onto whoever is on their teammate (`1216-combos.md`). The entry of that day
at the top of `docs/bridge-wars.md` has the drinks; protocol 40 still.

## 2026-12-15: the Lifeline: you are carried to your teammate, after the potion's wait

Hajun, on the night of 2026-12-14: "also i kinda wanna change life grip so that instead of
making ur teammate teleport to you, you teleport to your teammate, after a shrinking timer
effect like the potion effect. i guess then i would need to change the item name a bit too so
it makes more sense."

Protocol 39 (what `Use::Grip` and `Tell::Grip` mean is turned round, so an app from before
would fly the wrong body: APK 96 and older are told to update once this is deployed), APK 97.
**Not seen on a phone; nobody has played with it.**

**What now happens.** It is the Life Grip turned round, called the **Lifeline** on its card
(`black.grip.name` in `assets/ui.ron`, and the card's line, "Join teammate"; both mine and
his to change: he said the name would want changing and gave none).
1 amethyst, two to a button, as it was; in the code it is the grip still (`Utility::Grip`,
`Use::Grip`, `Tell::Grip`, the modules called `grip`).

- **A press begins a wait, the potion's own** (`Handling::Waited`, the same `crate::Drinking`
  as a drink): 1.6 s counted in front of you, the ring shrinking to your feet, half your
  pace, no punch, your hand up as for a drink (the hand mine). It is put down, **nothing
  spent**, by whatever puts a drink down: a hit, a press anywhere but on its own button (the
  stick too, as for a potion), dying, a bus; and by your teammate dying or going out
  meanwhile. Its button pressed again while it runs does nothing.
- **Left to run out, you are carried to your teammate**, through the air and everything in
  the way, exactly as your teammate was carried to you: 0.6 s and a second for every 60 m,
  1.6 s at most; the same low arc; the same ribbon from them to you and the same bubble
  round you, in your team's colour; nothing hurting, knocking, holding or aiming at you
  meanwhile; a trap that held you letting go as you leave. You come down 1.5 m in front of
  your teammate as they face, or on the nearest ground within 3 m beside them, or at their
  feet, on ground or on a plank of any bridge: **by where they stand as you leave**, not
  where they have got to by the time you land.
- **Refused, nothing spent**: with your teammate dead or out the button does nothing and no
  wait begins; with nothing to stand on by them (in the air past an edge, falling) the wait
  runs out and nothing happens. No notice says why (mine).
- **Out of a fall, only if its wait runs out first.** A teammate who falls is no longer
  pulled out. Whoever's own wait runs out as they fall is carried all the same (a test of
  the server's), but the wait is 1.6 s, and a fall from an island's top to the death 30 m
  under takes 1.65 s at this game's gravity (22 m/s², no limit to the speed): walked off an
  edge, it wants a press within a twentieth of a second. A blow that knocks you off lifts
  you too (`melee.knock_up`, 8 m/s), as a jump does (8.5): about 2.05 s and 2.1 s in the
  air by the arithmetic, which leaves some 0.4 s to press it in; and the blow puts down a
  wait begun before it. Seen in a run: let go of 2.5 m over an island's top, 1.72 s from
  the death, and pressed 0.15 s later, dead with the wait all but run out. The computer's
  players do not try it. Hajun has not said whether it should save you.

**What is as it was**, with the two of you the other way round (`grip::carried`): the
server flies the body itself and tells every device (`Tell::PutBack` to the one carried,
then `Tell::Grip`), nothing is used while you are carried, a Ground Slam of whoever is
carried ends and comes down on nobody, a fight that ends sets everyone down, and all that
is drawn. `Pull` is as it was on the wire: `seat` is who flies, which is now whoever used
it, and `by` the teammate they come to.

### How it is built

- **One switch**, `bridge_wars::black::grip::LIFELINE` (`shared/src/bridge_wars/black/grip.rs`):
  on, whoever uses it is carried to their teammate after the wait; off, it is the Life Grip
  as it was, pressed, the teammate carried, and its tests in `shared/` (the computer's
  players' old cases) are kept behind it. `grip::carried(seat, mate)` says who flies and to
  whom, and both hosts go by it: `Game::use_grip` on the server
  (`server/src/arena/black/grip.rs`) and `used` offline (`src/arena/black/grip.rs`), each
  finding the landing by the teammate's feet and the teammate's facing.
- **The wait is the device's own**, as a potion's is (`src/utility.rs`):
  `Utility::handling()` is `Handling::Waited` for it; `buttons` begins a drink's wait with
  it in hand; `drink` stops it as it stops a drink, and at its end writes
  `Used::Black(Use::Grip)` where a potion writes `Used::Potion`. Whether there is anyone to
  be carried to is `black::grip::Reach` (`src/black/grip.rs`: your teammate alive and in the
  game), read by both. **The server does not ask whether the wait was waited**, as it does
  not ask whether a potion was drunk for its 1.6 s.
- **`PROTOCOL_VERSION` 39**: nothing new is sent, but what is sent means the other body.

### The computer's players (`shared/src/bots/black.rs`, `bots/black/summons.rs`)

Hajun's cases for the Life Grip (2026-12-14: "use it when ur in a fight and u want teammate
support to fight the battle, or use it when u are the only defender in ur base and there is an
invader and u need help to neutralize the enemy raider and ur in ur base, or use it offensively
too to bring ur teammate to go on the raid with u") are the same three with the bot now the
one that goes; the other four are mine. Each is a rate a second thrown every frame, by how
well it reads a game, behind a switch of its own (`LIFELINE_*`), and each is counted
(`summons::LIFELINE_CASES`):

| Case | When | What it does once there |
|---|---|---|
| to their fight | its teammate has someone of another team within 10 m, away from their island; it is whole (0.45 to 0.75 of its health, thrown a life), has nobody within 8 m of it, is not at an anchor it hits, and they are further off than it would walk (10 to 26 m); readier with its teammate flat, held or hurt, less ready the more of them there are | stays for the fight 8 to 18 s (`LIFELINE_STAYS`: a hunt) |
| home to defend | its teammate is on their island with someone of another team on it or at its anchor, and it is not | fights there |
| to their raid | its teammate is ashore on another team's island and is not getting away; it has a sword and most of its health | raids that island 8 to 18 s |
| out of a trap | held by a trap, nobody within 4.5 m, its teammate with at most one of them by them | |
| away, hurt | hurt (under its nerve and 0.15), someone within 24 m of it, nobody by its teammate | |
| no way home | left with no way home and no jump for it (`Bot::marooned`), its teammate home or with a way there | |
| a slip | a long way off (twice as far as it would walk) with nothing going on: the poorest player 0.008 a second, a good one hardly ever | |

**It waits as a person does**: `mind_black` begins the wait (`Bot::drinking`, half its
pace, the 1.6 s), a blow spills it as it spills a drink, and as it runs out
`Squad::lifeline_due` asks, or lets go of it with nothing asked where its teammate is dead
or out by then, in the air with nothing under them, or beside it by now. **Never** begun
with its teammate under 3 m off or with nothing that stays by them to come down on
(`summons::lands_by`: the thing's own landing, and no plank that is coming down), nor
while it leaps or steps off an edge, nor within its calm after a blow (0.3 to 4 s, thrown a
life), nor off its own island while an invader is on it and its anchor stands, unless its
teammate is home too.

### Measured, by whole games of the computer alone

The server's `many_games_of_bots`, on the code as committed.

**As games are played**, a hundred on each map, the stall selling the Lifeline in 44 of
each hundred:

| | the town's | Mars | the volcano |
|---|---|---|---|
| over at, on average | 778 s | 804 s | 816 s |
| drawn; got nowhere, a game | 0; 0.00 | 0; 0.00 | 0; 0.00 |
| won by each island | 32, 25, 23, 20 | 27, 18, 33, 22 | 33, 32, 19, 16 |
| games in which one of them came by it, and used it | 42, 36 (86%) | 41, 28 (68%) | 42, 32 (76%) |
| come by; waits begun; spilt by a blow; let go of as they ran out; carried | 200; 112; 2; 12; 98 | 211; 100; 2; 7; 90 | 269; 113; 4; 22; 84 |
| of those carried: to their fight | 67% | 62% | 69% |
| away, hurt | 8% | 13% | 13% |
| home to defend | 9% | 10% | 5% |
| to their raid | 8% | 11% | 8% |
| a slip | 6% | 2% | 4% |
| out of a trap; no way home | 1%; none | none; 1% | 1%; none |
| in a blow, given or taken, within 5 s of coming down | 49% | 64% | 64% |
| either of the two dead within 5 s | 11% | 19% | 20% |

The games are as long as they were (in the commits before: the town's 770 to 795 s,
Mars's 799 to 804, the volcano's 808 to 815), none drawn, nobody getting nowhere. (The
volcano's hundred fell 33, 32, 19 and 16 to its four islands, and 32, 28, 20 and 20 in the
hundred before the last change here; its forty at the commit before fell 9, 12, 8 and 11.
Nothing in this knows one island from another; not looked into further.)

**With one handed to every one of them every 20 s** (`RT_BOT_GIFT=grip:1`, a knob of the
tests alone; 24 games a map, some forty uses a game, to count the cases over many): 969,
1,082 and 731 carried on the town's map, Mars and the volcano.

- To their fight 70%, 73% and 73% of them: in a blow within 5 s of coming down 77%, 83%
  and 74%, either of the two dead within 5 s 29%, 32% and 38%.
- Home to defend 6%, 5% and 4% (in a blow within 5 s 84%, 71%, 81%); to their raid 10%,
  8% and 10% (80%, 79%, 82%).
- Away, hurt 6%, 9% and 7%: someone of another team within 10 m of it 0.45 to 0.49 at the
  mean before, and 0.14, 0.02 and 0.09 after.
- A slip 7%, 4% and 5%; out of a trap 1% on each; no way home once on the town's map and
  once on Mars.
- Of the waits begun (1,153, 1,325 and 978), 3%, 2% and 2% were spilt by a blow, and 12%,
  15% and 23% let go of as they ran out: the teammate dead or out by then (57, 62, 54), or
  in the air just then with nothing to come down on (74, 132, 167; on Mars counted apart:
  over nothing 60, more than 2.2 m over the ground 46, under it 26), a fight being mostly
  knocks and the volcano's ways mostly jumps. One that lets go has spent nothing and
  waits again when it would.
- Three times in the town's 24 one got nowhere for three seconds (none in its hundred
  above): looked at one by one, 16.7 s and 23 s after it had last been carried, and one
  that never had been. Not the Lifeline's.

**Two things were changed by these games.** The slip's rate was 0.02 a second for the
poorest player, and 138 of 895 uses in the town's 24 were slips, 15%: it is 0.008. And a
bot asked that its teammate stand where a body's middle may be walked to
(`Nav::stays_at`), which close by a wall, a stall or an island's rim they do not: 187 of
1,511 waits on Mars were let go of for it; it asks what the thing itself asks, and that
no plank it would come down on is coming down.

### Checked, and where

- Unit tests: roundtown_net 602 (593 before, nine new), the server 336 (as many as
  before, twelve of them turned round or written again), the game 814; none failing. New
  in `shared/`: who is carried (`bridge_wars/black/grip.rs`); the computer's players' six
  cases, each with what keeps it from being asked, and nothing asked with nothing going on
  (`bots/black/tests/summons.rs`, seven); a whole wait through the brain's own frames, and
  a blow spilling it (`bots/black/tests.rs`). The server's: eight of the grip's own
  (`arena/black/grip.rs`: whoever uses it carried through everything to in front of their
  teammate and one spent; a seat of the computer's carried walking on from where it is set
  down; a Ground Slam of whoever is carried ended; refused, nothing spent, with no ground
  by the teammate; a person whose wait runs out as they fall carried out to beside their
  teammate; refused while either is dead, out, gone or being carried; a trap letting go;
  the room told and the one carried put back); a bot held by a real trap carried out to
  its teammate, and keeping its Lifeline with nothing going on, on the town's map and
  Mars, and one carried finding its way again (`tests/black_bots.rs`); a bot out on the
  map carried home to a teammate with a raider there, and one carried onto the island its
  teammate raids, on all three maps (`tests/lane_summons.rs`).
- Each map's eight fixed games (the server's suite): no bar moved.
- The iPhone's type-check (`mobile/ios/check_on_windows.sh`): passes, with the eight
  warnings it had at APK 96, in the same files.
- Hidden runs of the desktop build (`RT_BACKGROUND=1`, the scripted driver, never
  committed; the town's map by day; pictures looked at):
  - **Offline**: the wait as a potion's (the ring round you and "0.7" in front of you in
    the picture; 1.25, 0.67 and 0.10 s left by the log); carried 9.6 m to the computer's
    teammate in 0.76 s, the ribbon from them and the bubble round you; from the Black
    Market's island 120.1 m across the map in 1.60 s, down 1.5 m from them; the wait put
    down by a press elsewhere (the jump's key: the driver's taps go to the buttons'
    picking and not to Bevy's `Touches`, which a finger on a phone does) and by a hit, two
    still held after each; put down as the teammate died; no wait begun with the teammate
    dead; the teammate's own (used as its brain's order would) carrying it 6.5 m to you in
    0.71 s; a teammate held out over the void (a mistake of the first script's): the wait
    ran out, nothing happened and nothing was spent; and the fall above.
  - **Online, two copies against a server on this PC**: one buys two at the stall, waits,
    and is carried 124.1 m to the other on their island in 1.60 s, down 1.5 m in front of
    them; again 6.0 m in 0.70 s; seen from both copies (the wavy ribbon in the team's yellow
    running across the island to the one stood there, then the other beside them); no
    warning or error in either copy's log, and in the server's only the three it gives at
    every start on this PC.

### Not checked

- A phone, an iPhone, anyone playing with it, two people.
- A finger put down elsewhere on a touch screen (the driver cannot make one; it is the
  potion's own code, unchanged).
- Hidden runs on Mars or the volcano (the landing is tested on all three; the flight is the
  same code).
- A person's Lifeline to a teammate of the computer's in a fight of a real game, and a
  computer's teammate using one to come to a person, but as the driver had it use one.
- A game of the computer's players looked on at with it in hand: measured by whole games,
  not watched.

### Calls that were mine

The name and the card's line; the hand up while you wait; the wait put down by your
teammate's death; no notice where it is refused; the landing by where the teammate stands as
you leave, in front of them as they face; the wait the potion's 1.6 s whatever is
happening to you, a fall too; the server not checking the wait; a person held by a trap may wait and be carried out; protocol 39 rather
than leaving old apps to fly the wrong body; of the computer's players, the four cases that
are not his, every number, their staying for what they came to, and what they never do.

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

