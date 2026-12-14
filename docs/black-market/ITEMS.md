# The Black Market: what Hajun asked for, and the calls already made

**His words** for the nine things are in your worktree's `bridgewarsgameevent.md`, the
section "Black Market Items (choose 4 random items from this list each game)", which he
wrote himself on 2026-12-13. Read the paragraph of every thing you build, whole, before
anything else: **his words decide**, and are quoted in your doc comments. His message with
them:

> "first i made some slight adjustment to amethyst generator rates per level. also
> dynamite's bridge breaking speed. both are in bridgewarsgameevent.md. there is also
> modification to the 2 bridgewars map, and it has a black market stall near the center of
> the map. they should contain these items. [the nine] black market item - 4 of these items
> should be chosen at random on each game with no separate anouncement. add these items on
> parallel workflow so u can do it faster, efficiently, and also good quality, and also
> update the bots to use these accordingly too"

Below is everything he has **not** said, decided by the integrator (Bridge Wars is Minecraft
Bedwars seen from above; where a thing is borrowed from another game, as that game has it).
**Build these as written**; argue in your report if one is wrong. Each is "mine" in a doc
comment (the integrator's), his words "Hajun's". A number not here is yours to choose, and
to say.

## Words used below

- A **player**: one of the eight seats. A **character**: a player, a Knight or a Graveyard
  zombie. A **unit**: a body that is nobody's seat and has health: a Knight, a Graveyard
  zombie (in code a *ghoul*, to keep it apart from sudden death's zombies, which nothing
  hurts), an RC car. **Enemy**: of another team. Sudden death's zombies are nobody's team
  and are named when they are meant.
- A thing is **aimed** (held and dragged, four ticks on its button), **drunk** (pressed,
  1.6 s at half pace) or **pressed** (used at the press; a plain button).

## All nine

| Thing | `Utility` | Costs (amethyst) | Most held | How |
|---|---|---|---|---|
| Ground Slam | `Slam` | 2 | 2 | aimed, as dynamite (arch and ring) |
| RC Bomb | `RcBomb` | 3 | 1 | pressed |
| Sleep Dart | `Dart` | 1 | 3 | aimed, as the fireball (a band, narrower) |
| EMP | `Emp` | 2 | 3 | pressed |
| Graveyard | `Graveyard` | 3 | 2 | aimed, as dynamite |
| Knight | `Knight` | 3 | 1 | pressed |
| Giant Potion | `Giant` | 2 | 1 | drunk |
| Lucky Box (not sold since 2026-12-14, `black::LUCKY_SOLD`) | `LuckyBox` | 2 | one to a button, any number | pressed |
| Lifeline (the Life Grip until 2026-12-15) | `Grip` | 1 | 2 | waited for, as a potion is drunk (pressed, while it was the Life Grip) |

- Sold only at the black stall, for amethyst, and only the four thrown for that game: the
  same four for everyone, thrown by the server as it makes the game (offline: the device),
  every four of the nine as likely as any other, never said anywhere but on the stall's own
  cards. The Lucky Box may be one of the four. (Since 2026-12-14 it is not: Hajun had it
  taken out of the stall, and the four are thrown from the other eight.)
- Like everything on the buttons, all of it is lost on death.
- A kill by a unit, by a car's blast or by anything else of someone's is its owner's (as a
  sentry's is its thrower's): counted for them, theirs the spoils, and said in the chat by
  what did it.
- A blast of any of these treats its own team, its thrower, anchors, sentries, traps and
  planks as the fireball's blast does, with its own numbers.

## Ground Slam

- Aimed as dynamite is: 2.5 to 10 m (`DYNAMITE_NEAREST`, `DYNAMITE_FURTHEST`), a quick tap
  4.5 m ahead. The ring shown is the landing's, 3.0 m.
- You leave the ground at the release and come down on the point aimed at after 0.45 s and
  0.035 s more for every metre (0.54 s at 2.5 m, 0.8 s at 10 m), over an arc 1.5 m and a
  quarter of the way high; through anything, onto whatever is there: ground, a bridge, or
  the void, which takes you as it takes anyone.
- On landing every enemy character within 3.0 m of that point across the ground and 2.5 m
  of it in height lies flat for 2 s, as a bus leaves someone (unable to do anything, hit
  as anyone is, knocked nowhere), **and takes 20** (Hajun, later that night: "groundslam
  should deal some damage too like maybe 20dmg"): through a shield as any damage goes,
  the slammer's kill if it kills, said in the chat by the slam. Sudden death's zombies are
  laid flat too, and nothing hurts them. No knock. Someone asleep there is woken by the
  20 and lies flat instead.
- Not whoever is under a leap potion and off the ground (0.5 m or more) at that moment
  (Hajun: "you cannot escape by jumping, but u can escape if u used leap potion and
  jumped"): neither flat nor hurt. A plain jump saves nobody.
- In the air you can be hurt and are knocked nowhere, and can use nothing. It cannot be
  begun while you lie flat, sleep, are held by a trap, drink or drive.
- Everyone sees the landing: a ring going out to 3 m in the slammer's team's colour.

## RC Bomb

- The car comes 1.5 m in front of you on ground (no ground there: at your feet). It is
  `assets/rcbombcar.glb`, Hajun's own model: its `carbody` material in the team's colour
  (his four, in the sheet), its `antennaballlight` a red light that blinks.
- It goes at 12 m/s (a run is 10, a run on the speed potion 14), turned as a body is, and
  jumps as a body does (he lists the jump button among what stays on the screen). Off the
  world it is gone without a blast.
- Its ring, red, seen by everyone, is 2.3 m (`utility::DRINK_RING_FROM`, "the initial
  potion drinking radius"), and that is the blast's reach.
- 20 s. The blast, at the press of the bomb button, at the clock's end or as its 40 hp go:
  55 to every enemy character in reach (through a shield as a fireball's damage goes), a
  knock one and a half times the fireball's (the knock is Hajun's since about 02:08 on
  2026-12-14: "ye rc bomb can do some knockback on detonation too"; how hard is the
  integrator's), 55 off an enemy anchor in reach, the planks
  within 5 m as a fireball takes them, and sentries, traps and other units as a fireball's
  blast does with 55.
- It is hurt by a hand or a sword (as a sentry is), a fireball's and dynamite's blast, a
  sentry, an anchor's laser, another car's blast; a bus ends it (it blows up). Sudden
  death's zombies, traps and the blindness trap do not mind it. A bar over it.
- You stand where you were, and can be hurt. Killed or out, your car blows up at once.
  Lying flat or asleep, it stands still, its clock running. Held by a trap, you drive.
- While you drive: the stick, the bomb button where the sword's was, the jump button, and
  nothing else on the screen but the car's clock. The camera over the car; 0.6 s after
  the end it goes back to you and everything is as before.
- Online the car is its driver's device's, as a body is: moved there at once and told to
  the server while it moves, which checks it went no faster than it can; the blast is the
  server's.

## Sleep Dart

- From 0.9 m ahead at chest height, 30 m/s, 16 m, and the first enemy character within
  0.45 m of its line sleeps (the fireball's reach is 0.75); land in the way stops it, as
  it stops a fireball. Its band is drawn 16 m long and 0.9 m wide. No damage.
- Asleep 5 s: on the back, a white "zZZ" rising over them and the seconds left, seen by
  everyone; unable to do anything, knocked nowhere. Any damage wakes them at once.
  Someone asleep hit by another dart sleeps 5 s from then.
- Knights and Graveyard zombies sleep too. It flies through cars, sentries and sudden
  death's zombies, none of which sleep; an anchor stops it, as land does.
- The dart's model is made in code (a shaft, a point, three fins in the thrower's team's
  colour): no file.

## EMP

- The ring is 12 m, on you, moving with you, 8 s, faint purple, seen by everyone. It ends
  early if you die.
- Whatever of another team is inside it at any moment of those 8 s is off until 13 s after
  the press (his "8 second timer + 5 more second"), in or out of the ring after: sentries
  (shoot nobody), anchors' lasers (the anchor within the ring), traps (hold nobody, and are
  drawn for everyone meanwhile), and an island's blindness trap, off when the ring reaches
  into its island's disc (it blinds nobody and is not used up).
- A red "X" over each sentry, trap and anchor that is off, for everyone, until it is on.
- Nothing else minds it: not cars, units, potions or people.

## Graveyard

- Aimed as dynamite; nothing flies: at the release a purple ring 3.0 m lies there, seen by
  everyone (Clash of Clans' graveyard spell), and a zombie rises in it at a place thrown
  for each, on ground or a bridge only, at 0.5, 1.0, 1.5 and 2.0 s; the ring fades to
  half as the fourth is up and is gone 2 s later. Where the ring has no ground under it,
  nothing rises.
- A zombie: 60 hp, a bar in its team's colour, no name; sudden death's zombie's look.
  It hits for 8 every 0.8 s with a zombie's small knock, runs at 10 m/s, and goes for
  the nearest enemy character it can find a way to within 14 m; with none it stands.
- They stay until killed; eight of one thrower's at most, a ninth taking the oldest's
  place. They are hurt by everything that hurts a player, a bus lays them flat with its
  20, the void takes them.

## Knight

- A copy of you (your look), "{name}'s Knight" over it in your team's colour, a bar, 80 hp,
  the Silver Sword (his "iron sword": Bedwars' iron sword is the sword his shop sells for
  7 gold; tier 2), hitting as a player of your team with that sword does, knock and all.
- It keeps 2 to 3 m from you, goes for the nearest enemy character within 12 m of itself,
  and lets go beyond 20 m from you. Where it cannot follow, it waits and tries again.
- 60 s, or until it dies; the seconds left on its button, as a potion's. One at a time:
  the button does nothing while yours lives. With you dead it fights on where it is.
- What you drink while it lives, it has for as long: speed, invisibility (a sentry and a
  laser do not see it either), leap, healing (half its own health), and the Giant Potion.

## Giant Potion

- Drunk as a potion is. 10 s, the seconds on its button: twice as big (what bumps into
  things stays a person's size, and so does the reach of a punch), your punches knock
  twice as far, you are knocked half as far, 50 more health at once and room for it (150
  at most while it lasts; at its end whatever is over 100 is gone), 0.8 of your speed.

## Lucky Box

- Each on a button of its own. Pressed, it is gone and you have one of the other eight
  (never a Lucky Box), each as likely as any other of those you do not hold the most of;
  onto its stack where you hold some, else onto a free button (the box's own is free by
  then). "You got Giant Potion x1 from the Lucky Box!" in small white words top middle.

## Life Grip

**Since 2026-12-15 it is the Lifeline, and whoever uses it is the one carried**, to their
teammate, after a potion's wait (Hajun's; `grip.md`, at its top). What follows is the Life
Grip as it was given to its builders, and as it is with `grip::LIFELINE` off.

- Pressed. Your teammate, wherever they are, falling too, comes through the air and
  through everything to 1.5 m in front of you if that is ground or a bridge, else to the
  nearest ground within 3 m of you, else to your own feet where they stand on something (the end of a bridge one plank wide); **with no ground by you at all it is refused, nothing spent** (added at the merge, 2026-12-14: Hajun's "not void"; the grip's checker saw a falling bot pull its teammate down after it). It takes 0.6 s and a second for
  every 60 m, 1.6 s at most. Meanwhile they can be hurt by nothing and do nothing; a trap
  lets go of them; lying flat or asleep goes on where they land.
- A ribbon of light between you in the team's colour and a bubble round them, seen by
  everyone (Overwatch's Lifeweaver).
- Nothing happens, and nothing is spent, while your teammate is dead or out.

## The computer's players

The `bots` lane, after the things are in: they buy at the stall by who they are, what is
sold and what they hold, and use each as it is for; and they meet all of it from others
(a knight, zombies, a car, sleeping, an EMP on their sentries). **Every lane leaves its
thing usable by a seat of the computer's** through the same function a person's ask goes
through, on the server and offline, and says in its report how.
