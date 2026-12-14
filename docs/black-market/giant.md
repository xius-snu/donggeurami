# The Giant Potion (lane `giant`)

## 2026-12-14: checked by a second session, four things mended

A second session read the whole of the lane's work against Hajun's paragraph and ran it again.

- **Hajun's two sentences on the knock, now seen in a run** (`scratch/giant/check_off.txt`,
  `check_off2.txt`, offline, the town by day; the hardest knock a computer's player of the
  other team carried, from its mind): a person's punch 9.68 m/s; a giant's 19.41 (2.006
  times, "your punches knock 2x as far"); a person's on a giant 4.83 (0.499 times, "you take
  half the knockback"); a giant's on a giant 9.69.
- **Mended: a unit grown by the potion, offline** (`src/arena/units.rs`, `draw_offline`, the
  hooks' file, one line). It wrote the whole of each unit's `Transform` at size 1 whenever it
  differed, and `grow` wrote 2 back: a Knight made a giant was drawn at 1.00 and written in 62
  of 62 frames. It now keeps the size it is drawn at, as `net::smooth` does online. A test,
  `arena::units::giant_tests`.
- **Mended: a giant's punch on a zombie of sudden death, online.** The server knocked the
  zombie as anyone's punch does (`Horde::knock` takes no share); offline it went twice as far.
  `Horde::knock_by` gives the share, and only the giant's: a fireball's knock on a zombie
  online is as it was. A test of the server's `Game`.
- **Mended: the heal pool is tested on a giant** where the server gives it (it keeps 140; at 98
  it is healed to 100 and no further). Before, only the rule itself was tested.
- **Mended: the online scripts** wait a second before `quit`, so their last picture is written
  (`a_end.png` and `b_a_person.png` never were: B watching A shrink was not pictured).
- **Still wanted outside this lane:** `Units::strike` knocks a Knight or a Graveyard zombie as
  anyone's blow for a giant's punch, and knocks a giant Knight in full (below).

Not run again against a server: the mends that touch online play are the server's (a test of
`Game`) and offline drawing (a test and the run). Nothing was seen on a phone.

**At the merge (the integrator, 2026-12-14):** the test `arena::units::giant_tests` was left
out: the entry below found the potion's own system and the Knight's both growing a giant
Knight and left every unit to its own lane to grow, so nothing grows a unit's own body now,
and `draw_offline`'s one line stays, harmless. What was "still wanted" is done:
`Units::strike_hard` knocks a Knight or a Graveyard's zombie twice as far for a giant's blow
on both hosts, offline a giant Knight's blow knocks a person twice as far as the server's
does, and every knock a unit takes goes through `Unit::knocked`, half as far for a giant
Knight, whatever knocked it (tests in `shared/` and the server).

## 2026-12-14: a giant Knight grown once (the whole checker's, part A)

A Knight whose owner is a giant was grown by this lane's `black::giant::grow` (its body's
own scale, from `UnitSeen::giant`) and by the `minions` lane's `arena::black::knight::grow`
(each of its parts): parts at twice the size under a body at twice the size, four times a
person's; and offline its body's place was written twice a frame, `arena::units`'
`draw_offline` setting its scale back to 1 and this lane's to 2. Neither lane could see it
alone. Now `black::giant::grow` leaves every unit to its own lane (a giant Knight is the
`minions` lane's to draw), with a device test,
`a_giant_knight_is_left_to_its_own_lane_to_grow_and_not_grown_here_too`. Found by reading
both systems; type-checked, the test not yet run (part A of the whole checker runs no
`test --lib`), and not seen in a run: part B's.

## 2026-12-13: twice as big, knocks twice and taken half, 50 more health, 0.8 of the pace

**What.** Hajun's paragraph in `bridgewarsgameevent.md`:

> Giant Potion: (cost: 2 amethyst, max stack 1), similar tap/drink ui as potion, when u drink
> it, for 10 second, ur two times as big, your punches knock 2x as far, you take half the
> knockback, and u have 50 extra hp, but ur speed is 0.8x.

The `bmcore` lane already did the buying, the drink and the ten seconds counted on the
button. It sets `Kit::giant_until`, and `Wears.giant` on every device. This lane makes being
a giant do what Hajun's paragraph says, on both hosts. Every number is a question both hosts
ask of `roundtown_net::bridge_wars::black::giant` (`shared/src/bridge_wars/black/giant.rs`).

| What | Number | Where |
|---|---|---|
| How long | 10 s (`GIANT_SECS`, the foundation's) | `Kit::giant_until` |
| How big | 2 times (`GIANT_SCALE`), grown and shrunk over 0.25 s (`GIANT_GROW_SECS`, `size_toward`) | `src/black/giant.rs` (`grow`) |
| Its blows | knock 2 times as far (`GIANT_KNOCKS`, `knock_given`): fists, a sword, a Knight's blow | server `Game::harm`; device `start_punch`, offline bots' punch, `Tell::Knocked.giant` |
| Blows it takes | knock it 0.5 as far (`GIANT_KNOCKED`, `knock_taken`) | `Shove::knock_by` (every knock on a device); server `harm` for the computer's seats |
| Health | +50 at once (`GIANT_HEALTH`, `grown`), up to 150 (`GIANT_MOST`); at its end whatever is over 100 is gone (`shrunk`) | server `giant_step`; offline `src/arena/black/giant.rs` |
| Pace | 0.8 (`GIANT_PACE`, `pace`) | `read_player_input`; the bots' `intend` and their estimates (`shared/src/bots.rs`) |

- **Size.** The body's own scale is 2, so the sword in its hand and the shield's bubble
  round it are twice as big as well. Its name and bar stand higher and are bigger
  (`arena::Bigger`). A tag's size is fixed when the tag is made, so the tag is made again as
  the giant reaches its full size and again as it is a person once more. Someone lying flat
  has the seconds over them by the body's size (`squash::far_end`). What bumps into the world
  and the punch's reach stay a person's, as the brief said. Online, a body drawn from what
  the server sends keeps the scale it is drawn at (`net::smooth`).
- **Health.** A drink gives 50 at once, and a second drink gives 50 more, up to 150. The bar
  has room for 150 while the body is a giant (`Health::room`), so a giant at 150 shows a
  full bar, and a giant at 100 shows two thirds of one. The healing potion, the heal pool and
  regeneration still stop at 100, and they never take away what a giant has over 100
  (`giant::mended`; until now the server's heals were `.min(HEALTH)`, which would have cut a
  giant). Dead, the potion is gone (`Outfits::die`, the foundation's), and a giant who comes
  back comes back at 100. At its end, health over 100 is cut to 100, and no red number is
  shown for that cut (`giant::ended`).
- **Online.** `Tell::Knocked` has `giant: bool`, which says the blow was a giant's, so the
  device pushes itself twice as far. Protocol 36 still, as the brief said: the Black Market's
  number. Nothing new is kept.

**The host's function for a computer's seat.** The drink is the foundation's:
`Outfits::drink(seat, Utility::Giant, elapsed)` takes the seat, the thing and the game's
time. It is refused, returning `None`, when the seat holds no Giant Potion. On the server a
computer drinks through `Order::drink` in `play_bot`; offline it drinks through `drive_bots`.
From then on, everything above is done for that seat with no more calls: the server's
`giant_step` gives the 50 and takes it back; `harm` doubles its blows and halves the blows
it takes; the bots' pace has the 0.8. **What a computer's player should drink it for**
(mine, for the bots' lane): before going hand to hand near an edge, and before a raid on an
anchor, when being knocked into the void is the danger. Its 50 health and its half knock
matter most there. It is the wrong thing to drink for a long run: 0.8 of the pace.

**Checked here.**

- **Unit and whole-flow tests.**
  - `roundtown_net`: `giant` 8, among them the numbers, the size over a quarter second, a
    giant's end being no blow.
  - The server's `Game`, seats of a person and of the computer:
    - a drink at 100, at 60 and at 20 gives 150, 110 and 70;
    - after the ten seconds, 100, 100 and 64;
    - a second drink at 70 gives 120;
    - a death ends it, and the body comes back at 100;
    - a giant's blow knocks a computer's body twice as far, and one knocks a giant half as
      far;
    - a person hit by a giant is told `giant: true`, and by a fireball `giant: false`.
  - The game: a giant's `Shove` is pushed half as far, and the body grows over a quarter
    second.
- **Offline, hidden, the town by day** (`scratch/giant/off.txt`):
  - Your computer teammate, armed and shielded, drank it. It grew to 1.47 after 0.15 s and
    to 2 by 0.7 s, at 150 of 150, knocked half as far.
  - You drank it, and the two of you were giants side by side. Both were laid flat. Each
    was back to 100 and a person after its ten seconds.
  - Enlarged: the body, the sword and the shield's bubble are twice as big; the name and bar
    are higher and wider; "+50" in green at the drink; and the seconds are over a giant
    lying flat.
- **The pace** (`off_speed.txt`, a log every tenth of a second): a person ran 10.0 m/s and a
  giant 8.1 m/s. The intent said 10.00 and 8.00 m/s.
- **Offline on Mars by night** (`off_mars.txt`, `RT_ARENA_MAP=mars`): the same; enlarged
  again.
- **Two copies against my own server** (`on_a.txt`, `on_b.txt`, `on_a_mars.txt`): copy B
  bought one at the stall and drank it, and copy A watched. Then A drank one and B watched.
  This ran on the town by day and on Mars by night, before the two
  fixes below.
  - The drinker was 150 of 150 at size 2, its pace 8 m/s, and back to 100, size 1 and 10
    m/s after ten seconds.
  - The watcher saw the other copy's body at size 2 and 150, with "+50", the name higher,
    the bar bigger, and back again.
  - The first such run showed that the watcher drew the other copy's body at size 1. Its
    `Grown` was 2, but every frame `net::smooth` wrote the whole `Transform` from the
    server's updates. That is mended. In that run the end's cut showed a red "-50", which is
    now left out (`giant::ended`).
- **Two copies on the town by night** (`on_a.txt`, `on_b.txt`), run again after both fixes:
  the same, enlarged; the other copy's body is twice as big, and there is no red number as
  it shrinks.

**Not checked.** Nothing was seen on a phone. Not seen in a picture:
- a giant's blow knocking anyone twice as far in a real fight;
- a giant knocked half as far by a real blow.

Both are covered by the tests on both hosts, and the half knock by the scratch log's "knock
taken 0.5". A Knight whose owner is a giant is drawn as one by the `UnitSeen::giant`
the `minions` lane sets, which this lane did not see working.

**Wanted outside this lane.** `Units::strike` (the hooks', not to be touched here) knocks a
knight or a ghoul as anyone's blow. A giant's punch on one should knock it twice as far
(`giant::knock_given`). (The checker, 2026-12-14: and a Knight that is a giant, `Unit::giant`,
should be knocked half as far. The change: `Units::strike` takes a `back: f32`, and both its
callers, the server's `Game::strike_unit` and the device's offline `units::hit`, pass
`giant::knock_given(hitter_is_a_giant, Weapon::Fists) * giant::knock_taken(unit.giant)`.)

**My calls.**

- A giant's knock scales the push along the ground, not the lift.
- A Knight's blow counts as a giant's blow when the Knight is one.
- A second drink gives another 50, up to 150.
- No red number for the end's cut.
- The offline computer's players see health as left of 100, as the server's do, not as a
  share of the giant's bar.
- Tags are made again at a giant's full size and at a person's.
- The shield's bubble is scaled with the body.
- A re-drink within the same whole second as a drink would not give its 50 (the server keeps
  `giant_until` in whole seconds, and drinking takes 1.6 s, so it cannot happen).
