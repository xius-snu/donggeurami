# The Black Market's EMP (lane `emp`)

## 2026-12-14: the checker's

Three things were found, and all three are mended:

1. **A laser bought in the 13 s after a ring reached its anchor fired at once.** A ring
   switched off an anchor's laser only if its team had bought one by then, against Hajun's
   "ever get inside ... disabled until" and `ITEMS.md`'s "(the anchor within the ring)". A
   server test written first failed on it (82 health where 100 was wanted). Now every
   standing anchor's laser in reach is off, bought or not, and its X shows once it is
   bought. Commit `41bee25`.
2. **The X's sizes here were half the code's** (now under "Numbers").
3. **This entry said more was seen than was:** the sentry's X staying after the ring went
   (`off_town_day`), the trap on Mars (`off_mars_night`), "armed" traps alone, and the
   count of whole-flow tests. Each is put right below.

**The checker's hidden runs**, by night on the town's map (`check_off.txt` here; the online
scripts in `RoundTown-wt/scratch-emp/check/scripts/`):

- **`chk_off_night`** (offline, with the scratch line `emp laser <n> on|off`):
  - a press while lying flat was refused and spent nothing;
  - after a press, walked onto the foe's trap while it was off: not held, and it was drawn
    with its X;
  - at 13 s the trap came back on under you and held you ("You're trapped! 10s");
  - a press while held worked;
  - by the next team's anchor with no laser bought: its laser was off and had no X; as the
    laser was bought, its X showed, and the laser did not fire;
  - dying in the void ended the ring and left the X's.
- **`chk_on_night` and `chk_on2_night`** (online, three copies, against a server on this PC):
  - the presser's ring and four X's online;
  - the presser knocked off the world at 6.8 s: the ring went and the X's stayed (its log);
  - a copy of a third team had the ring, the X's and another team's two off traps drawn
    (its log), and hid the traps again at 13 s;
  - that copy, on an off trap from 12.5 s after the press, was held at 13.0 s (the server's
    log).

  The enemy copy was on another island each time, so no picture shows what it saw.

## 2026-12-13: the EMP

**Hajun's words** (`bridgewarsgameevent.md`): "EMP: (cost: 2 amethyst, max stack 3) on tap, a
faint purpleish 12m radius circle around you forms that everyone can see for 8 seconds, and
every enemy sentry, anchor lasers, traps, blindtraps that ever get inside the emp radius are
disabled until the 8 second timer is up + 5 more second. the traps become visible too for the
duration, and just can put a red "X" text above each trap and sentry and anchor laser location
to indicate its disabledness, and become enabled again after the 8second timer + 5 more second
is up. so if the player activate emp, and then walk toward the sentry and trap, and then walk
away, the sentry and trap still remain disabled until the emp timer is up + 5 more second
after it."

### What now happens

- **A press.** The EMP is pressed on its button, as a potion is: there is no aim. One is spent
  and a ring 12 m round forms about whoever pressed it. Everyone sees the ring, every team,
  even when its presser is invisible. It is faint purple: a see-through fill, a light purple
  line 0.35 m wide at its edge, and a dark rim under that.
- **The ring rides its presser for 8 s.** Whatever of another team it reaches in that time is
  switched off until 13 s after the press (8 + 5), however soon the ring moves on:
  - each sentry;
  - each anchor's laser, while the anchor stands, whether or not its team has bought the
    laser yet: one bought in the 13 s is off too, and its X shows as it is bought (the
    checker's, 2026-12-14: `ITEMS.md`'s "anchors' lasers (the anchor within the ring)");
  - each trap that lies on the ground, armed or not yet (one still in the air is not);
  - each island's blindness trap, when the ring reaches into that island's disc.
- **"Reaches"** counts the thing's own width: the ring's edge touching a sentry's body, a
  trap's reach (1.25 m) or an anchor's foot is enough.
- **What is off does nothing.** An off sentry does not shoot. An off laser does not fire. An
  off trap holds nobody who steps on it. An off blindness trap blinds nobody who comes onto
  its island. At 13 s each comes back on and acts as before, at once. This is the jams of the
  `bmhooks` lane, so a hit and a break are as they were.
- **A red "X" hangs over each sentry, trap and anchor that is off, for everyone,** until it
  is on again: a flat cross with a dark rim, lying face up to the camera above, as a thing in
  the world.
- **An off trap is drawn for every team meanwhile.** It is faint, as its own team sees it.
- **The ring ends early with its presser's death,** and what it had already switched off
  stays off its time.
- **A second EMP pressed while your ring still runs puts a new ring in its place,** 8 s from
  then. What the first switched off keeps its own time, or the second's if that is later.

### Numbers

| Number | Whose |
|---|---|
| 2 amethyst, three held | Hajun's (the frame's `black::Use::Emp`) |
| 12 m (`EMP_RADIUS`) | Hajun's |
| 8 s (`EMP_SECS`) | Hajun's |
| 5 s more (`EMP_AFTER`) | Hajun's |

Mine: the X's sizes. Each X's two strokes are 1.6, 2.0 and 2.6 m long over a sentry, a trap
and an anchor (`OFF_REACH_*`, 0.8, 1.0 and 1.3 m each way from its middle), and 0.32 m wide
(`OFF_THICK`, 0.16 m either side of a stroke's middle). It hangs 1.3 m over a sentry, 0.7 m over a trap, and at
3.6 m over an anchor (the laser's eye is at 3.3). The ring's outline is 0.35 m wide. The
colours are mine too, and are in `ui.ron` for him: `black.emp.ring_fill`, `ring_outline`,
`ring_rim`, `off`, `off_rim`. The shop's card still says "Disables 13s": the frame's words,
filled with 8 + 5.

### Where it is

- **The rule:** `shared/src/bridge_wars/black/emp.rs`. It holds `Emps` (who has a ring and
  since when), `reached` (what a ring at a point reaches of the things of other teams),
  `off_until`, and `EmpRings`, which is what the room is told. Both hosts go by it.
- **Online:** `server/src/arena/black/emp.rs`. `use_emp` is reached through the frame's
  `Game::use_black(seat, at, Use::Emp)`, by a person's seat and by a computer's alike.
  `emp_step` sweeps every tick: a ring follows its presser, goes with their death or its 8 s,
  and jams what it reaches through `Game::jam`. Who has a ring is told as `EmpRings` on the
  game's shown entity.
- **Offline:** `src/arena/black/emp.rs` runs the same rule on the device's own `Game`. It
  also writes, online and off, what the device sees (`black::emp::Seen`).
- **The drawing:** `src/black/emp.rs`. It draws the rings and the X's. Nothing of them casts
  a shadow: at first the ring's sheet, 24 m across, darkened a whole island grey under the
  sun.
- **The trap drawn when off:** `src/snare.rs`'s `dress`.

### Checked, and where

- **Suites, in the worktree:** `roundtown_net` 452 passed; `roundtown_server` 233 passed;
  the game's 786 passed. `rtlint.sh emp` is clean. After the checker's mend (2026-12-14):
  452, 234 (finding 1's test) and 786, and the lint clean.
- **The rule's own tests (shared):** what a ring reaches, on both maps; a laser only while
  the anchor stands; how the sweep keeps and drops rings.
- **Whole-flow tests of the server's `Game` (eight, in `server/src/arena/black/emp.rs`;
  `cargo test -p roundtown_server emp` runs them and two others with "empty" in their names):**
  - On Town and Mars: a press switches off another team's sentry, its trap and the blindness
    trap, and spends one.
  - What is off does nothing until 13 s after the press (a laser that does not fire, a
    blindness trap that does not blind), then acts again.
  - The ring rides its presser, and what it ever reached stays off after they have walked
    away.
  - The ring ends with its presser's death, and what it had switched off stays off.
  - A laser bought 9 s after the ring reached its anchor does not fire until 13 s (the
    checker's, 2026-12-14; it fired at once before).
  - A computer's seat presses one as a person's does.
  - Each refusal spends nothing: none held, lying flat, dead, a point that is no point.
  - Its own team's things, and other teams' things out of reach, are left on.
  - A closed game leaves no ring.
- **Hidden runs** (`scratch/emp/*.txt`; pictures under `RoundTown-wt/scratch-emp/`, looked at
  with the X's and the ring's edge enlarged):
  - **`off_town_day`** (offline, the town's map, day). A foe's sentry and trap and a
    teammate's sentry were put about you. The sentry was shooting before the press. After
    the press:
    - the ring was there, over grass and over the void;
    - an X was over the sentry and over the trap, and the trap was drawn;
    - the teammate's sentry was left on, with no X.
    - The ring went at 8 s and the trap's X stayed. The sentry's could not be seen staying:
      the teammate bot Kimbap broke that sentry before the ring went (its jam stayed in the
      log, with nothing to draw it over). At 13 s all was on again, and the trap was hidden
      again.
    - Put by the next team's anchor while a second ring ran, its laser had an X.
  - **`off_mars_night`** (offline, Mars, night). The ring and the sentry's X read well
    against the night and the void. No trap was switched off there: the foe's trap had
    already caught the teammate Ggul before the press, so the trap's X was not seen on Mars.
  - **`on_town_day`** (online against my own server, copy A pressing and copy B, A's
    teammate, watching; the town's map, day). The EMPs were bought at the black stall.
    - B saw A's ring and every X, and saw team 1's off traps drawn although they are not
      B's team's. Neither copy drew them once they were on again.
    - At 13 s A, still on team 1's island, was blinded by its blindness trap: "A trap has
      blinded you!".
  - **`on_mars_night`** (online, Mars, night; `on_a_mars.txt`). The same, but A had its EMPs
    from the debug knob, Mars's stall being behind the dome's walls. At the next team's
    anchor its laser was off with its X, for both copies.

  For these runs a debug server knob, `RT_EMP_TRY=<seconds>`, puts things round each person
  that many seconds into the fight:
  - a sentry and a trap of the next team's;
  - a sentry of the teammate's;
  - for every team, a laser and a blindness trap;
  - two EMPs for the person.

  It is compiled only into a debug build, so never into the VM's.
- **Each sentence of his paragraph:**
  - **Cost and stack.** The frame's card and stall sold two; three held is the frame's, and
    was not tried in a run.
  - **"On tap".** Seen.
  - **"Faint purpleish 12m circle everyone can see for 8 seconds".** Seen, on both copies.
  - **"Every enemy sentry, anchor lasers, traps, blindtraps ... disabled until 8 + 5".** Seen
    in the logs and the pictures for all four. "Does nothing" is in the server's tests: the
    sentry did not shoot, the laser did not fire, the trap did not hold, and the blindness
    trap did not blind.
  - **"The traps become visible too".** Seen.
  - **"Red X above each trap and sentry and anchor laser".** Seen.
  - **"Enabled again after".** Seen in the logs and pictures. Online, A was blinded by the
    blindness trap that had come back on.
  - **"Walk toward ... and then walk away".** In the server's tests. In the runs, the
    second ring was taken from A's own island to the next team's anchor while it ran, and
    the first ring's things stayed off.

### Not checked

- On a phone.
- A computer's player using it in a whole game: teaching them is the bots lane's.
- The enemy's own picture of the ring and of an X over its own team's things: the checker's
  online runs had the enemy copy's device say it had them (its log), but that copy was on
  another island, so no picture shows them (below).
- Three held at once.

### Calls that were mine

- Only one ring at a time per person: a second press restarts it.
- "Reaches" counts the thing's own width.
- An anchor's laser is switched off only while the anchor stands. (Until the checker,
  2026-12-14, also only once its team had bought one, so that a laser bought in the 13 s
  fired at once; now only its X waits for the laser.)
- An island's blindness trap is switched off whether or not one is waiting there, so that
  one bought meanwhile is off too.
- The X is a flat mark lying face up (`range::cross`'s shape), not a letter in a font.
- The off trap is drawn faint, as its own team sees it.
- The X's sizes and heights; the ring's outline width; the colours.
- The ring is shown even round an invisible presser: Hajun said everyone can see it.
- The ring is drawn only once the server says so online, with no guess ahead of it.
- Nothing of the ring or the X casts or takes a shadow.
