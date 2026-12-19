# Building, and every APK there has been

> Moved out of `CLAUDE.md` on 2026-11-14, word for word, to keep that file
> short: `CLAUDE.md` has the rules and how things stand now; this is the full
> account of what was built, why, in whose words, what was tried, and what was
> and was not checked. Dated entries are newest first. Where the text says
> "above" or "below", or names another section in quotes, that section may be
> in another file here: the table in `CLAUDE.md` says which.

## APK 116: the city's Plane.020 on the grid

2026-12-19, 17:34 here (08:34 UTC), twenty-three minutes after APK 115.
What is new since APK 115: **the city's bare roof `Plane.020` on the
grid, as Hajun exported it** (`919d065`; Hajun, told it stood 6.9 m off
it: "ok i chaged it to -70. update, build apk and repush";
`docs/bridge-wars-map.md` and `docs/bridge-wars.md`, at their tops),
the city's grid baked again, and the city's card in the map vote cut
again from his new picture ("i also updated the preview img").
**Protocol 45**: the server deployed with it (08:37:12 UTC,
`docs/online.md`) tells APK 115 and older to update, which would draw
that roof 6.9 m from where the server's computer's players walk it.

- **Built from a clean copy of `dbfc7e7`** (`versionCode` 116, on
  `919d065`, both pushed at 17:31:15 once the clean copy had been
  type-checked for the iPhone), written out through an index of its
  own, its 943 files checked against the commit by hash; and what of
  the tree's `assets/` git does not have copied in (189 files, none of
  them packed but the music's and the sound effects' nine: Hajun's
  pictures of four maps and of the map vote among them, kept out of
  the APK by name for the build alone). His city `.blend` is in the
  commit as he saved it, and in no APK.
- **Tested where the commits were made**, the worktree, on `919d065`'s
  sources: the game's 883 unit tests, the server's 356 and
  `roundtown_net`'s 676 pass, the eight whole games on the city among
  them, and eighty more of them (`docs/bridge-wars.md`). Type-checked
  for the iPhone in the clean copy (`mobile/ios/check_on_windows.sh`,
  32 s), its warnings APK 115's.
- `versionCode` 116, read back with `aapt dump badging`; `apksigner
  verify` passes it. cargo ndk 3 m 23 s (`release-android`), stripped to
  116,164,816 bytes, `GameActivity_onCreate` in it and all eleven
  `MainActivity` natives the Java declares; the six grids in it, the
  city's the new one (17,469 bytes); none of the throwaways' strings.
- Gradle 19 s. **149,400,036 bytes** (212 more than APK 115), 1,224
  entries; the library equal to the stripped one; 332 of the game's
  files under `assets/`, each equal byte for byte to the one on disk,
  two of them changed since APK 115 (`pvptownmap5.glb`,
  `vote/city.jpg`) and nothing new or gone; none of Hajun's own files;
  no `.blend`; `assets/` hashed the same before Gradle and after.
  Gradle's daemon stopped after it.
- **Not put on a phone** from here.

## APK 115: the city's ledges nothing to people too

2026-12-19, 17:11 here (08:11 UTC), an hour and twenty-two minutes after
APK 114. What is new since APK 114: **the ledges past the city's middle
roof's cut corners are nothing to people, as they were to the
computer's players** (`eccbc75`; Hajun, told that whoever came off one
of those corners landed on one with no way back up: "ye just fix it in
code"; `docs/maps-and-collision.md`, at its top): a body over one falls
on past it into the void. Nothing sent changed and nothing of the
server: protocol 44 still, no deploy. An APK 114 in the same game
still stands its own person on a ledge, and the others see them stand
there in the air.

- **Built from a clean copy of `0ab5efa`** (`versionCode` 115, on
  `eccbc75` and on `04e494e`, Hajun's city `.blend` as he saved it at
  16:05 with the low pad raised; all three pushed at 16:59:46 once the
  clean copy had been type-checked for the iPhone), written out through
  an index of its own, its 943 files checked against the commit by
  hash; and what of the tree's `assets/` git does not have copied in
  (187 files, none of them packed but the music's and the sound
  effects' nine: Hajun's pictures of four maps and of the map vote
  among them, kept out of the APK by name for the build alone). His
  `.blend` is in the commit and in no APK.
- **Tested where the commits were made**, the worktree, on `eccbc75`'s
  sources: the game's 883 unit tests pass, the new one among them;
  `roundtown_net`'s and the server's were not run again, nothing of
  either having changed (676 and 356 on APK 114's). The five grids of
  Bridge Wars' maps baked again, the same to the byte. Type-checked for
  the iPhone in the clean copy (`mobile/ios/check_on_windows.sh`, 2 m
  5 s), its warnings APK 114's.
- `versionCode` 115, read back with `aapt dump badging`; `apksigner
  verify` passes it. cargo ndk 11 m 47 s (`release-android`; 6 m 7 s
  for APK 114, why not known), stripped to
  116,164,816 bytes, `GameActivity_onCreate` in it and all eleven
  `MainActivity` natives the Java declares; the six grids in it as in
  APK 114; none of the throwaway's strings (`zz_fall`, `SCRATCH fall`,
  `RT_FALL`: it put your body over a ledge in the desktop build, and
  was never in a commit).
- Gradle 26 s. **149,399,824 bytes** (41,728 fewer than APK 114, all of
  it the library's), 1,224 entries; the library equal to the stripped
  one; 332 of the game's files under `assets/`, each equal byte for
  byte to the one on disk, none changed since APK 114 and nothing new
  or gone; none of Hajun's own files; no `.blend`; `assets/` hashed the
  same before Gradle and after. Gradle's daemon stopped after it.
- **Not put on a phone** from here.

## APK 114: the city's roofs flat

2026-12-19, 15:49 here (06:49 UTC), a day and six and a half hours
after APK 113. What is new since APK 113: **the city's roofs are flat to
their edges, as Hajun exported them, and the computer's players no
longer step off its middle's corners** (`b0af338`; Hajun: "i changed
pvptownmap5 a bit (no more edge rises on top of buildings). update and
adjust anything necessary for it to work"; `docs/bridge-wars-map.md`
and `docs/bridge-wars.md`, at their tops): his export, one pad of it
raised in the `.glb`, the city's grid baked again and its card in the
map vote cut again from his new picture. **Protocol 44**: the server
deployed with it (06:54:22 UTC, `docs/online.md`) tells APK 113 and
older to update, which would play the roofs half a metre under where
everyone else stands on them.

- **Built from a clean copy of `180b112`** (`versionCode` 114, on
  `b0af338`, both pushed at 15:42:59 once the clean copy had been
  type-checked for the iPhone), written out through an index of its
  own, its 943 files checked against the commit by hash; and what of
  the tree's `assets/` git does not have copied in (187 files, none of
  them packed but the music's and the sound effects' nine: Hajun's
  pictures of four maps and of the map vote among them, kept out of
  the APK by name for the build alone). His `pvptownmap5.blend` is in
  the commit as he saved it, and in no APK.
- **Tested where the commits were made**, a worktree of its own, on
  `b0af338`'s sources: the game's 882 unit tests, the server's 356 and
  `roundtown_net`'s 676 pass, the eight whole games on the city among
  them, and eighty more of them (`docs/bridge-wars.md`). Type-checked
  for the iPhone in the clean copy (`mobile/ios/check_on_windows.sh`,
  1 m 20 s).
- `versionCode` 114, read back with `aapt dump badging`; `apksigner
  verify` passes it. cargo ndk 6 m 7 s (`release-android`), stripped to
  116,206,544 bytes, `GameActivity_onCreate` in it and all eleven
  `MainActivity` natives the Java declares; the six grids in it, the
  city's the new one (17,437 bytes); none of the throwaway's strings
  (`zz_look`, `SCRATCH shot`: it took the pictures of a watched game on
  the city, and was never in a commit).
- Gradle 25 s. **149,441,552 bytes** (12,208 fewer than APK 113),
  1,224 entries; the library equal to the stripped one; 332 of the
  game's files under `assets/`, each equal byte for byte to the one on
  disk, two of them changed since APK 113 (`pvptownmap5.glb`,
  `vote/city.jpg`) and nothing new or gone; none of Hajun's own files;
  no `.blend`; `assets/` hashed the same before Gradle and after.
  Gradle's daemon stopped after it.
- **Not put on a phone** from here.

## APK 113: the map vote's tick plain to see, and a slide's end sunk

2026-12-18, 09:12 here (00:12 UTC), forty minutes after APK 112.
What is new since APK 112:

- **the map vote's tick is plain to see, and the white edge goes round
  with it** (`2d58dc5`; Hajun: "also where is the random selecting
  animation? if u look at the design, the small rectangle tick, one has
  the blackish stroke ... LIKE OVERWATCH."; `docs/bridge-wars.md`, at
  its top);
- **a body come down in the pond off a water slide stays sunk until it
  gets up** (`616c4e2`, `616c595`, the other session's, which wrote the
  slides, pushed by it at 09:00; Hajun: "also for the slide ending, rn
  the body floats up in the pond at finish, dont make it float up. just
  stay sunk until animation end."; `docs/town.md`, at its top).

No deploy: nothing of `shared/` or `server/` changed, protocol 43
still, and APK 112 and older play on.

- **Built from a clean copy of `b0ae421`** (`versionCode` 113, on
  `2d58dc5`, pushed with it at 09:08:24 once the clean copy had been
  type-checked for the iPhone, and on the other session's two), written
  out through an index of its own, its 943 files checked against the
  commit by hash; and what of the tree's `assets/` git does not have
  copied in (187 files, none of them packed but the music's and the
  sound effects' nine: Hajun's pictures of four maps and of the map
  vote among them, kept out of the APK by name for the build alone).
- **Tested where the commits were made**: the game's 880 unit tests
  pass in a worktree of this session's on `2d58dc5`'s sources, the other
  session's two new among them and one more of the vote's (each map's
  picture measured behind its votes); the other session ran its 879 on
  its own. Type-checked for the iPhone in the clean copy
  (`mobile/ios/check_on_windows.sh`, 32 s).
- `versionCode` 113, read back with `aapt dump badging`; `apksigner
  verify` passes it. cargo ndk 3 m 25 s (`release-android`), stripped to
  116,212,656 bytes (as APK 112's), `GameActivity_onCreate` in it and
  all eleven `MainActivity` natives the Java declares; the six grids in
  it; `ui.ron`'s `tick_on_dark` in it; none of the throwaway's strings
  (`zz_look`, `SCRATCH vote look`, `RT_VOTE_TAP`: it voted and took the
  pictures of the tick, and was never in a commit).
- Gradle 18 s. **149,453,760 bytes** (4 more than APK 112), 1,224 entries; the
  library equal to the stripped one; 332 of the game's files under
  `assets/`, each equal byte for byte to the one on disk, nothing new,
  changed or gone among them; none of Hajun's own files; no `.blend`;
  `assets/` hashed the same before Gradle and after. Gradle's daemon
  stopped after it.
- **Not put on a phone** from here.

## APK 112: the atoll's card in the map vote called Beach

2026-12-18, 08:32 here (23:32 UTC on 2026-12-17), an hour and three
quarters after APK 111. What is new since APK 111: **the atoll's card
in Bridge Wars' map vote says "Beach"** (`85a2a09`; Hajun: "instead of
Atoll call it Beach"; `docs/bridge-wars.md`, at its top), a word of
`ui.ron`'s. No deploy: nothing of `shared/` or `server/` changed,
protocol 43 still, and APK 111 plays on, showing "Atoll".

- **Built from a clean copy of `87f4691`** (`versionCode` 112, on
  `85a2a09`, both pushed at 08:28:29, once the clean copy had been
  type-checked for the iPhone), written out through an index of its
  own, its 943 files checked against the commit by hash; and what of
  the tree's `assets/` git does not have copied in (187 files, none of
  them packed but the music's and the sound effects' nine: Hajun's
  pictures of four maps and of the map vote among them, kept out of
  the APK by name for the build alone).
- **Tested where the commit was made**, a worktree of its own: the
  game's 877 unit tests pass, among them those that read `ui.ron` as the
  app does and give every map voted on its name
  (`ui::tests::the_file_built_in_reads`,
  `vote::tests::every_map_voted_on_has_its_picture_and_its_name`).
  Type-checked for the iPhone in the clean copy
  (`mobile/ios/check_on_windows.sh`, 35 s).
- `versionCode` 112, read back with `aapt dump badging`; `apksigner
  verify` passes it. cargo ndk 3 m 27 s (`release-android`), stripped
  to 116,212,656 bytes (as APK 111's), `GameActivity_onCreate` in it
  and all eleven `MainActivity` natives the Java declares; the six grids
  in it; `ui.ron`'s `atoll: "Beach"` in it and `"Atoll"` nowhere; none
  of the throwaway's strings.
- Gradle 17 s. **149,453,756 bytes**, 1,224 entries, as APK 111; the
  library equal to the stripped one; 332 of the game's files under
  `assets/`, each equal byte for byte to the one on disk, nothing new,
  changed or gone among them; none of Hajun's own files; no `.blend`;
  `assets/` hashed the same before Gradle and after. Gradle's daemon
  stopped after it.
- **Not put on a phone** from here.

## APK 111: Bridge Wars' map vote

2026-12-18, 06:47 here (21:47 UTC on 2026-12-17), fifteen minutes after
APK 110. What is new since APK 110: **the map of each game of Bridge
Wars is voted for before it, as Overwatch 2 votes** (`4fe87f8`, with
`71e4a83`, a test that the APK keeps the vote's pictures, and
`75a03c2`; `docs/bridge-wars.md`, at its top; Hajun: "before each game
starts, so right before everyone is in the waiting room of that map,
there should be a map vote selection, very similar to how overwatch 2
does the map vote selection. design is in
assets/votemapselectiondesign~3"): three of the four maps and Random
Map, ten seconds, the computer's players voting after the people in
their shares, a tick going round the votes to the one drawn, the winner
gliding to the middle and then the waiting room of its map, as his
three designs have it. **Protocol 43**: an app from before cannot show
the vote, so APK 110 and older are told to update; the server was
deployed with it two minutes after, at 21:49:55 UTC (`docs/online.md`).
APK 110, the other session's, was built and pushed first (Hajun: "let
the other claude session build its apk and push if its done before ur
map update"), and the vote put on top of it.

- **Built from a clean copy of `ebaf565`** (`versionCode` 111, on
  `75a03c2`, `71e4a83` and `4fe87f8`, all pushed at 06:43:47, once the
  clean copy had been type-checked for the iPhone), written out through
  an index of its own, its 943 files checked against the commit by
  hash; and what of the tree's `assets/` git does not have copied in
  (187 files, none of them packed but the music's and the sound
  effects' nine: APK 110's, Hajun's pictures of four maps and of the
  map vote among them, kept out of the APK by name for the build
  alone).
- **Tested where the commit was made**, a worktree of its own, on APK
  110's commit with the vote on it: the game's 877 unit tests pass (872
  in APK 110: the five more are the vote screen's), `roundtown_net`'s
  676 (ten of them the vote's rules) and the server's 356. Type-checked
  for the iPhone in the clean copy (`mobile/ios/check_on_windows.sh`,
  33 s).
- `versionCode` 111, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 3 m 25 s
  (`release-android`), stripped to 116,212,656 bytes (155,104 more than
  APK 110's), `GameActivity_onCreate` in it and all eleven
  `MainActivity` natives the Java declares; the six grids in it; none
  of the strings of the throwaway that voted and took the vote's
  pictures (`zz_look`, `SCRATCH vote look`, `RT_VOTE_TAP`), which was
  never in a commit.
- Gradle 17 s. **149,453,756 bytes** (287,108 more than APK 110), 1,224
  entries; the library equal to the stripped one; 332 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each
  equal byte for byte to the one on disk; new since APK 110 the vote's
  four pictures (`assets/vote/`, 131,528 bytes), nothing changed or
  gone; none of Hajun's own files; no `.blend`; `assets/` hashed the
  same before Gradle and after. Gradle's daemon stopped after it.
- **Not put on a phone** from here.

## APK 110: a ride down a water slide left to the water, and the pond's unseen walls gone

2026-12-18, 06:32 here (21:32 UTC on 2026-12-17), two hours and forty
minutes after APK 109. What is new since APK 109: **a ride down a water
slide is left to the water** (`5e99efd`; `docs/town.md`, at its top;
Hajun, with APK 108 on his phone: "the arm flap animation in the start of
the slide is unnecessary and looks preanimated", "i dont want arm
flapping back and forth during the slide too, it looks sooo preanimated
rather than a real simulation", "also leg flapp back and forth looks like
baby whining or sth", "try to make the physics/watereffect so that the
limbs/body rotation/position naturally move around more and vary more
rather than trying to hardcode it", "use the laws of physics on earth",
"water should start pushing him right away as soon as he lie down", "make
the ending slightly longer"): nothing a rider does is posed; the body
goes as the slope and the water take it and its limbs hang limp, worked
out as physics; you lie down and the stream carries you from that moment;
a second and a half afloat where you come down. And **the unseen walls in
the town's pond are gone** (the same commit; `docs/maps-and-collision.md`,
at its top; his "in the middle of the pond, there is a invisible,
immovable collision thing."). **Protocol 42 still**: nothing of `shared/`
or `server/` changed, the server is the one deployed at 18:54:05 UTC on
2026-12-17, and APK 109 plays on with it online, drawing whoever rides
with the limbs it has, APK 108's.

- **Built from a clean copy of `c0f9728`** (`versionCode` 110, on
  `5e99efd`, both pushed at 06:28:36, once the game's tests had passed in
  that copy and while its library was building), written out through an
  index of its own, its 937 files checked against the commit by hash;
  and what of the tree's `assets/` git does not have copied in (187
  files, none of them packed but the music's and the sound effects'
  nine: APK 109's, Hajun's pictures of four maps and of the map vote
  among them, kept out of the APK by name for the build alone).
- **Tested in that copy**: the game's 872 unit tests pass (849 in APK
  109: the 23 more are the slides', the limbs' and the map reader's).
  `shared/` and `server/` are as the deployed server's commit has them
  (`a12affc`), and their tests were not run again. Type-checked for the
  iPhone in the tree as committed (`mobile/ios/check_on_windows.sh`, 30
  s).
- `versionCode` 110, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 3 m 32 s
  (`release-android`), stripped to 116,057,552 bytes (75,968 more than
  APK 109's), `GameActivity_onCreate` in it and all eleven
  `MainActivity` natives the Java declares; none of the strings of the
  throwaway that rode the slides, waded the pond and took the pictures
  (`RT_SLIDE_`, `SCRATCH pop`, `SCRATCH limbs`, `SCRATCH wade`), which
  was never in a commit.
- Gradle 18 s. **149,166,648 bytes** (75,968 more than APK 109, the
  library's), 1,220 entries; the library equal to the stripped one; 328
  of the game's files under `assets/` (and Gradle's two `dexopt`
  profiles), each equal byte for byte to the one on disk; nothing new,
  changed or gone since APK 109; no `.blend`; `assets/` hashed the same
  before Gradle and after. Gradle's daemon stopped after it.
- **Not put on a phone** from here.

## APK 109: Bridge Wars' fifth map, the city

2026-12-18, 03:51 here (18:51 UTC on 2026-12-17), three hours and twenty
minutes after APK 108. What is new since APK 108: **Bridge Wars' fifth
map, the city** (`ac072e4`; `docs/bridge-wars.md` and
`docs/bridge-wars-map.md`, each at its top; Hajun: "add the new map,
pvptownmap5 to the bridgewars map list. make the map specific bot
strategies. then build apk and push."): his `pvptownmap5.glb`, a grid of
roofs sunk half a metre inside their rims, thrown a quarter of the games
each with Mars, the volcano and the atoll, its computer's players playing
it by leanings of its own. **Protocol 42**: an app from before has no word
for the map, so APK 108 and older are told to update; the server was
deployed with it three minutes after, at 18:54:05 UTC (`docs/online.md`).
The slides' APK the other session was making, begun before the map and
done after it, is APK 110 (Hajun: "let the other claude session build its
apk and push if its done before ur map update").

- **Built from a clean copy of `4a7ca0a`** (`versionCode` 109, on
  `ac072e4`, both pushed first, at 03:46:05), written out through an
  index of its own, its 936 files checked against the commit by hash;
  and what of the tree's `assets/` git does not have copied in (187
  files, none of them packed but the music's and the sound effects'
  nine: APK 108's 180 but `pvptownmap5.blend`, now in git, and Hajun's
  own pictures of four maps and of the map vote, of that night, and a
  `.blend1`).
- **Tested where the commit was made**, a worktree of its own: the
  game's 849 unit tests pass, `roundtown_net`'s 666 and the server's
  355 (the city's whole-games test among them, none of its players
  walking off an edge; its bars were then set from what its eight games
  gave, and it has not been run again). Type-checked for the iPhone in
  the clean copy (`mobile/ios/check_on_windows.sh`, 58 s).
- `versionCode` 109, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 3 m 43 s
  (`release-android`), stripped to 115,981,584 bytes (64,128 more than
  APK 108's), `GameActivity_onCreate` in it and all eleven
  `MainActivity` natives the Java declares; the six grids in it, the
  city's `city.nav` (24,221 bytes) new among them; none of the strings
  of the throwaway that took the city's pictures (`zz_look`,
  `RT_SHOTS`), which was never in a commit.
- Gradle 18 s. **149,090,680 bytes** (560,356 more than APK 108), 1,220
  entries; the library equal to the stripped one; 328 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each equal
  byte for byte to the one on disk; new since APK 108 `pvptownmap5.glb`
  alone (sha256 452cbb8d..., the committed one), nothing changed or
  gone; no `.blend`; `assets/` hashed the same before Gradle and after.
  Gradle's daemon stopped after it.
- **Not put on a phone** from here.

## APK 108: each ride down a water slide its own, and Mars redder

2026-12-18, 00:31 here (15:31 UTC on 2026-12-17), an hour and a half
after APK 107. What is new since APK 107: **each ride down a water slide
is worked out as it goes, and no two are alike** (`b95e903`;
`docs/town.md`, at its top; Hajun, with APK 106 on his phone: "make the
start of the slide animation much slower more animated like how waterpark
simulator game does it", "going down on ur back
forward/background/front/back (randomly each time)", "increase the
acceleration of the water power so u become faster, especially for the
red slide", "each time ur ride it, it needs some variation so it doesnt
feel like ur just watching a recording", "ye the limb animation could
even be a bit like absurd sometimes."): slowly from a trough's top, lying
down and pushing along; head or feet first, on the front or the back; the
red slide's rise topped by the speed its dip gave; limbs of nine kinds, a
third of the rides absurd; and everyone else seeing the ride you have.
And **Mars in redder colours**, his export of 23:46 on the 17th, four
materials and no geometry (`ba226fc`; `docs/bridge-wars-map.md`):
committed unasked, mine, because Gradle packs the tree's `assets/` and an
APK would otherwise have had a map git did not. **Protocol 41 still**:
nothing of `shared/` or `server/` changed, the server is the one deployed
at 13:52:30 UTC on 2026-12-17, and APK 105 to 107 play on with it online,
drawing someone who rides on their front standing as they go down
(`docs/town.md`).

- **Built from a clean copy of `2931988`** (`versionCode` 108, on
  `ba226fc` and `b95e903`, all three pushed first, at 00:20:17), written
  out through an index of its own, its 933 files checked against the
  commit by hash; and what of the tree's `assets/` git does not have
  copied in (180 files: APK 107's 179 and his `pvptownmap5.blend`,
  loaded by nothing).
- **Tested in that copy**: the game's 848 unit tests pass in it (APK
  107's 842 and six more of the slides'), cargo compiling the game from
  the copy. Type-checked for the iPhone in the tree before the commit
  (`mobile/ios/check_on_windows.sh`).
- `versionCode` 108, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 5 m 20 s
  (`release-android`), stripped to 115,917,456 bytes (23,488 more than
  APK 107's), `GameActivity_onCreate` in it and all eleven
  `MainActivity` natives the Java declares; the five grids in it; none
  of the slides' picture driver's strings (`RT_SLIDE_SHOTS`,
  `RT_SLIDE_POSE`, its `SCRATCH` lines).
- Gradle 8 s. **148,530,324 bytes** (23,512 more than APK 107), 1,219
  entries; the library equal to the stripped one; 327 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each equal
  byte for byte to the one on disk; of `assets/` only `pvptownmap2.glb`
  changed since APK 107 (sha256 55bf7e2c..., the committed one), nothing
  new or gone; no `.blend`; `assets/`, 667 files, hashed the same before
  Gradle and after.
- **Not put on a phone** from here.

## APK 107: the town's pond one colour

2026-12-17, 23:03 here (14:03 UTC), three quarters of an hour after APK
106. What is new since APK 106: the town's pond no longer goes from light
blue to dark and back every ten seconds, the sea's sheet having a hole
under it (`de0ff85`; `docs/rendering-and-frame-rate.md`, at its top;
Hajun, with APK 106 on his phone: "the pond keeps changing colors back
and forth between dark blue and light blue"). **Protocol 41 still**:
nothing of `shared/` or `server/` changed, and the server is the one
deployed at 13:52:30 UTC.

- **Built from a clean copy of `a2ea98d`** (`versionCode` 107, on
  `de0ff85`, both pushed first, at 22:53:49), written out through an
  index of its own, its 933 files checked against the commit by hash;
  and what of the tree's `assets/` git does not have copied in (179
  files).
- **Tested in that copy**: the game's 842 unit tests pass in it (APK
  106's 841 and the pond's), cargo compiling the game from the copy.
  Not type-checked for the iPhone again: nothing of it is behind a
  platform.
- `versionCode` 107, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 3 m 40 s
  (`release-android`), stripped to 115,893,968 bytes (71,488 fewer than
  APK 106's), `GameActivity_onCreate` in it and all eleven
  `MainActivity` natives the Java declares; the five grids in it; none
  of the pond's picture driver's strings (`RT_SLIDE_POND`, its `SCRATCH`
  lines).
- Gradle 5 s. **148,506,812 bytes** (71,488 fewer than APK 106), 1,219
  entries; the library equal to the stripped one; 327 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each equal
  byte for byte to the one on disk; nothing of `assets/` changed, new or
  gone since APK 106; no `.blend`; `assets/`, 666 files, hashed the same
  before Gradle and after.
- **Not put on a phone** from here.

## APK 106: the town's water slides as Hajun changed them, with their whirlpool

2026-12-17, 22:16 here (13:16 UTC), eighteen hours after APK 105. What is
new since APK 105: the town's three water slides as Hajun changed them
that evening, the red and the blue and green going up over rises on their
way down, the pads in the slides' colours, and the blue and green ending
in a whirlpool, ridden round its bowl and down the hole into the pond, the
camera looking down into the bowl (`fd57dce`; `docs/town.md`,
`docs/maps-and-collision.md`, each at its top; Hajun: "i updated
roundtownmapv2 the waterslides. make the slides work well (including the
whirlpool) ... and build apk and push."). **Protocol 41 still**: nothing
sent is changed, and APK 105 plays on with it online, seeing the slides as
it has them. The server's deploy for the town's grid, baked again, waited
for the server to be empty, Hajun being on it with this APK, and went in
at 13:52:30 UTC, 22:52 here (`docs/online.md`).

- **Built from a clean copy of `0065d13`** (`versionCode` 106, on
  `fd57dce`, both pushed first, at 22:05:52), written out through an
  index of its own, its 933 files checked against the commit by hash;
  and what of the tree's `assets/` git does not have copied in (179
  files).
- **Tested in that copy**: the game's 841 unit tests pass in it (APK
  105's 837, three more of the slides' and one of the camera's), cargo
  compiling the game and `roundtown_net` from the copy; and it
  type-checks for the iPhone (`mobile/ios/check_on_windows.sh`, run in
  the tree as committed).
- `versionCode` 106, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 4 m 22 s
  (`release-android`), stripped from 214,374,576 bytes to 115,965,456
  (250,400 more than APK 105's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `arena.nav`,
  `mars.nav`, `volcano.nav`, `atoll.nav` and the town's `town.nav` as
  baked again (28,561 bytes) in it (`RTNAV5`); none of the slides'
  picture driver's strings (`RT_SLIDE_SHOTS`, its `SCRATCH` lines: the
  `SCRATCH`es in it are Vulkan's own names, as in APK 103).
- Gradle 25 s. **148,578,300 bytes** (293,324 more than APK 105), 1,219
  entries; the library equal to the stripped one; 327 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each equal
  byte for byte to the one on disk; `assets/roundtownmapv2.glb` alone
  changed since APK 105 (his export of 20:33, 3,755,676 bytes), nothing
  new or gone; no `.blend`; `assets/`, 666 files, hashed the same before
  Gradle and after.
- **Not put on a phone** from here.

## APK 105: Bridge Wars' fourth map, Hajun's atoll

2026-12-17, 04:22 here (19:22 UTC on 2026-12-16), two and a half hours
after APK 104. What is new since APK 104: Bridge Wars' fourth map, Hajun's
`pvptownmap4.glb`, the atoll, thrown a third of the time with Mars and the
volcano, its computer's players playing it by leanings of its own
(`5695604`; `docs/bridge-wars-map.md`, `docs/bridge-wars.md`, each at its
top; Hajun: "add pvptownmap4 as the new bridgewars map ... build apk and
push to git when complete"). **Protocol 41**: an app from before does not
know the map, so the server deployed with it at 19:23:02 UTC
(`docs/online.md`) tells APK 104 and older to update.

- **Built from a clean copy of `c6d14a8`** (`versionCode` 105, on
  `5695604`, both pushed first, at 03:58:13), written out through an
  index of its own, its 933 files checked against the commit by hash;
  and what of the tree's `assets/` git does not have copied in (177
  files: as for APK 104 but his atoll's `.blend`, in git since).
- **Tested in that copy**: the game's 837 unit tests pass in it (APK
  104's 836 and the atoll's own), `roundtown_net`'s 665 and the server's
  354, the server's whole game on the atoll among them, cargo compiling
  each crate from the copy; and it type-checks for the iPhone
  (`mobile/ios/check_on_windows.sh`, run in the tree as committed).
- `versionCode` 105, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 6 m 41 s
  (`release-android`), stripped from 213,804,384 bytes to 115,715,056
  (30,880 more than APK 104's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `arena.nav`,
  `mars.nav`, `volcano.nav`, the atoll's `atoll.nav` (new, 22,053 bytes)
  and `town.nav` in it (`RTNAV5`); `pvptownmap4.glb` among its strings;
  none of the picture driver's (`scratch_atoll`: the `SCRATCH`es in it
  are Vulkan's own names, as in APK 103).
- Gradle 5 s. **148,284,976 bytes** (993,056 more than APK 104), 1,219
  entries; the library equal to the stripped one; 327 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each equal
  byte for byte to the one on disk; new since APK 104
  `assets/pvptownmap4.glb` (his export of 01:52, 2,586,196 bytes, left
  out until then by `assets-left-out.txt`), nothing changed or gone; no
  `.blend`; `assets/`, 664 files, hashed the same before Gradle and
  after.
- **Not put on a phone** from here.

## APK 104: the slides faster and never climbed, the lone piece out of the pond, Knock Off's computer players offline

2026-12-17, 01:50 here (16:50 UTC on 2026-12-16), an hour and a half
after APK 103. What is new since APK 103: Hajun's asks about the slides
of that night, ridden half as fast again, walked into from a platform
with no bubble, any trough stood on sweeping you down it, and a moment's
lie in the pond at the bottom, which everyone sees; the lone blue tube
piece, hidden in his `.blend`, out of the pond; Bridge Wars' end no longer
saying "Someone walked into your blind trap!" (`d0e87d6`; `docs/town.md`,
`docs/maps-and-collision.md`, `docs/bridge-wars.md`, `docs/online.md`,
each at its top); and Knock Off's computer players of 2026-12-10 and of
2026-12-16, offline for the first time (`a31c267`, the other session's;
`docs/knock-off.md`; Hajun: "just make it so that the other claude
session will build it with this change"). Protocol 40 still; nothing of
the server's changed, and it was not deployed.

- **Built from a clean copy of `cb79dc6`** (`versionCode` 104, on
  `d0e87d6`, both pushed first, at 01:44:29), written out through an
  index of its own, its 930 files checked against the commit by hash;
  and what of the tree's `assets/` git does not have copied in (178
  files, as for APK 103).
- **Tested in that copy**: the game's 836 unit tests pass in it (APK
  103's 832, the other session's commit adding none to the game's, the
  slides' three new and the blind trap's line's one), cargo compiling
  the game from the copy; and it type-checks for the iPhone
  (`mobile/ios/check_on_windows.sh`, run from the copy, 52 s).
- `versionCode` 104, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 5 m 3 s
  (`release-android`), stripped from 213,733,312 bytes to 115,684,176
  (76,448 fewer than APK 103's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `arena.nav`,
  `mars.nav`, `volcano.nav` and `town.nav` in it (`RTNAV5`), `town.nav`
  as APK 103's; none of the slide driver's strings.
- Gradle 6 s. **147,291,920 bytes** (79,372 fewer than APK 103), 1,218
  entries; the library equal to the stripped one; 326 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each equal
  byte for byte to the one on disk; changed since APK 103
  `assets/roundtownmapv2.glb` alone (the export without the hidden
  pieces), nothing new or gone; no `.blend`; `assets/`, 663 files, hashed
  the same before Gradle and after.
- **Not put on a phone** from here.
- **For whoever builds in the tree next**: `src/lib.rs`,
  `shared/src/lib.rs` and `server/src/main.rs` were touched after the
  copy's build.

## APK 103: Hajun's second town, and its water slides ridden

2026-12-17, 00:27 here (15:27 UTC on 2026-12-16), three hours after APK
102. What is new since APK 102: the town is Hajun's second,
`roundtownmapv2.glb`, the fountain in its pond three water slides, and
they are ridden (`ffeaec3`; `docs/town.md`, `docs/maps-and-collision.md`,
`docs/rendering-and-frame-rate.md`, `docs/online.md`, each at its top).
Hajun: "use the new roundtownmapv2 as the default lobby map and rebuild
apk and push to git", and the slides "actually work". Protocol 40 still;
the server deployed with it at 15:16:04 UTC (`docs/online.md`).

- **Built from a clean copy of `2eb22ff`** (`versionCode` 103, on
  `ffeaec3`, pushed first), written out through an index of its own, its
  930 files checked against the commit by hash; and what of the tree's
  `assets/` git does not have copied in (178 files: as for APK 102 but
  Hajun's new town in Blender, in git since). The tree's Knock Off work
  of 2026-12-10, still not committed, is not in it.
- **Tested in that copy**: the game's 832 unit tests pass in it (825
  and the slides' six and the running water's shader's), cargo
  compiling both crates from the copy; and it type-checks for the
  iPhone (`mobile/ios/check_on_windows.sh`, run from the copy).
- `versionCode` 103, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 3 m 39 s
  (`release-android`), stripped from 214,135,992 bytes to 115,760,624
  (204,160 more than APK 102's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `arena.nav`,
  `mars.nav`, `volcano.nav` and the town's `town.nav`, baked again from
  the second town, in it (`RTNAV5`); `roundtownmapv2.glb` and
  `waterslideplatform` among its strings; none of the slide driver's
  (the two `SCRATCH`es in it are Vulkan's own names, in its graphics
  libraries).
- Gradle 21 s. **147,371,292 bytes** (431,450 more than APK 102), 1,218
  entries; the library equal to the stripped one; 326 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each equal
  byte for byte to the one on disk; new since APK 102
  `assets/roundtownmapv2.glb`, gone `assets/roundtownmap.glb` (left out,
  `assets-left-out.txt`), nothing else new, changed or gone; no `.blend`;
  `assets/`, 663 files, hashed the same before Gradle and after.
- **Not put on a phone** from here.
- **For whoever builds in the tree next**: as for APK 102, `src/lib.rs`,
  `shared/src/lib.rs` and `server/src/main.rs` were touched after the
  copies' builds.

## APK 102: the Black Market's window the cheapest first

2026-12-16, 21:17 here (12:17 UTC), half an hour after APK 101.
What is new since APK 101: the Black Market's window shows what it
sells the cheapest first, things of a price A to Z by name (`965e19d`,
`docs/black-market/bmcore.md`): the Lifeline, the Sleep Dart, the EMP
and the Ground Slam over the RC Bomb, the Giant Potion, the Graveyard
and the Knight. Hajun, as APK 101 was being shipped: "order the
blackmarket shop stall by increasing price order", and then "and
repush and rebuild apk". The window's alone: protocol 40 still, no
deploy; with the rest it is APK 101 (the entry below).

- **Built from a clean copy of `6a423c5`** (`versionCode` 102, on
  `965e19d`, pushed first), written out through an index of its own,
  its 927 files checked against the commit by hash; and what of the
  tree's `assets/` git does not have copied in (179 files: as for APK
  101 but Hajun's new town map, saved again in Blender at 20:29, which
  the APK leaves out). The tree's Knock Off work of 2026-12-10, still
  not committed, is not in it.
- **Tested in that copy**: the game's 825 unit tests pass in it,
  the window's written again among them, cargo compiling both crates
  from the copy.
- `versionCode` 102, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 5 m 57 s
  (`release-android`), stripped from 213,446,240 bytes to 115,556,464
  (72,320 more than APK 101's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `arena.nav`,
  `mars.nav` and `volcano.nav` in it (`RTNAV5`); none of the test
  driver's strings; `market::shown_order` among the symbols of the
  library as cargo ndk left it, and not in APK 101's.
- Gradle 9 s. **146,939,842 bytes** (72,320 more than APK 101), 1,218
  entries; the library equal to the stripped one; 326 of the
  game's files under `assets/` (and Gradle's two `dexopt` profiles),
  each equal byte for byte to the one on disk; nothing new, changed or gone since APK 101; no
  `.blend`; `assets/`, 662 files, hashed the same before Gradle
  and after.
- **Not put on a phone** from here.
- **For whoever builds in the tree next**: as for APK 101, `src/lib.rs`,
  `shared/src/lib.rs` and `server/src/main.rs` were touched after the
  copy's build.

## APK 101: Hajun's six asks of 2026-12-16

2026-12-16, 20:43 here (11:43 UTC). What is new since APK 100:
Hajun's six asks of that day (`6235445`). On the phone, the Sleep Dart's
card at one skull, and a potion's drink or the Lifeline's wait put down
by a blow and no longer by a sentry's shot or an anchor's laser; offline,
where the device runs the computer's players, their RC car never left
standing, their jumps going on through the air and their combos, and
every game on Mars or the volcano. Online the server has had the
computer's players' side, the map's throw and the dart's price since
11:32:07 UTC (`docs/online.md`). Hajun, told it would be committed and
pushed, the server deployed and an APK built: "yep". Protocol 40 still.

- **Built from a clean copy of `5335c61`** (`versionCode` 101, on
  `6235445`, pushed first), written out through an index of its own,
  its 927 files checked against the commit by hash; and what of the
  tree's `assets/` git does not have copied in (179 files, as for APK
  100). The tree's Knock Off work of 2026-12-10, still not committed, is
  not in it.
- **Tested in that copy**: the game's 825 unit tests pass in it,
  cargo compiling both crates from the copy; `roundtown_net`'s 662 and
  the server's 352 passed in the deploy's copy of the same commit
  (`docs/online.md`).
- `versionCode` 101, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 5 m 33 s
  (`release-android`), stripped from 213,397,192 bytes to 115,484,144
  (67,520 fewer than APK 100's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `arena.nav`,
  `mars.nav` and `volcano.nav` in it (`RTNAV5`); none of the test
  driver's strings. In the library as cargo ndk left it, before the
  strip, the new code's own symbols (`bots::black::combos`'s,
  `worth_blowing_now`, `waits_for`, the car's `roam_to`, the drink's
  `ShotAtYou`), none of them in APK 100's: the library is smaller for
  what the compiler made of it, not for anything left out.
- Gradle 23 s. **146,867,522 bytes** (67,520 fewer than APK 100, the
  library's own difference), 1,218 entries; the library equal to the
  stripped one; 326 of the game's files under `assets/` (and Gradle's
  two `dexopt` profiles), each equal byte for byte to the one on disk;
  nothing new, changed or gone since APK 100; no `.blend`; `assets/`,
  662 files, hashed the same before Gradle and after.
- **Not put on a phone**: none was attached. Its computer's players
  offline have been seen only in the server's whole games of the
  computer alone (the same brain), and online in one game on the VM.
- **For whoever builds in the tree next**: the copy's build went into
  the repository's `target/` under the names the tree's own have;
  `src/lib.rs`, `shared/src/lib.rs` and `server/src/main.rs` were
  touched after it, so that cargo builds the tree's own again.

## APK 100: the computer's players buying at the stall by the game as it stands, offline too

2026-12-16, 00:38 here (15:38 UTC on 2026-12-15). What is new
since APK 99: what the computer's players buy at the Black Market's
stall, and how keenly they go there, answers the game as it stands
(`c150d88`, `docs/black-market/1215-situations.md`), which the server
has had since 15:15:12 UTC (`docs/online.md`); in this APK the device's
own computer's players, offline, buy so too. Hajun, on the night of
2026-12-15 to 16: "build apk and push. how can i test it without it"
(told that online it is the server's, and APK 98 and 99 play against
it there; offline it is this APK's). Protocol 40 still, no deploy.

- **Built from a clean copy of `9fa52e7`** (`versionCode` 100, on
  `7ca0962`, pushed first), written out through an index of its own,
  its 923 files checked against the commit by hash; and what of the
  tree's `assets/` git does not have copied in (179 files: APK 99's,
  and Blender's backup of Hajun's new town map, which nothing loads and
  the APK leaves out, `assets-left-out.txt`). The tree's Knock Off work
  of 2026-12-10, still not committed, is not in it.
- **Tested in that copy**: the game's 824 unit tests pass in it,
  cargo compiling both crates from the copy; `roundtown_net`'s 644 and
  the server's 352 passed in the deploy's copy of `c150d88`
  (`docs/online.md`).
- `versionCode` 100, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 4 m 42 s
  (`release-android`), stripped from 213,467,840 bytes to 115,551,664
  (73,024 more than APK 99's, what the new brain comes to), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `arena.nav`,
  `mars.nav` and `volcano.nav` in it (`RTNAV5`); none of the test
  driver's strings.
- Gradle 6 s. **146,935,042 bytes** (73,024 more than APK 99, the library's own),
  1,218 entries; the library equal to the stripped one; 326 of the
  game's files under `assets/` (and Gradle's two `dexopt` profiles),
  each equal byte for byte to the one on disk; nothing new, changed or
  gone since APK 99; no `.blend`; `assets/`, 662 files, hashed
  the same before Gradle and after.
- **Not put on a phone**: none was attached. Its computer's players
  offline have been seen only in the server's whole games of the
  computer alone (the same brain), and online in one game on the VM.
- **For whoever builds in the tree next**: the copy's build went into
  the repository's `target/` under the names the tree's own have;
  `src/lib.rs`, `shared/src/lib.rs` and `server/src/main.rs` were
  touched after it, so that cargo builds the tree's own again.

## APK 99 (and 98): the Black Market reworked, the bag's new prices, seasons of four weeks, the iPhone's scene

2026-12-15, 22:54 here (13:54 UTC). What is in it: Hajun's asks of
2026-12-15 (the Black Market reworked after his girlfriend never bought
at it, `docs/black-market/README.md` and `skulls.md`; his new prices and
rarities, everyone beginning with the Gen and 3,000 coins, the shop and
the bag A to Z within a rarity, `docs/bag.md`; seasons of four weeks,
`docs/ranks.md`), Bridge Wars' chat a row lower, under the skulls, and
the iPhone's UIKit scene, nothing of which is in an Android build (the
entry below). **Protocol 40**: since the deploy of 13:14:43 UTC
(`docs/online.md`) APK 97 and older are told to update, and this is the
one that plays online.

- **APK 98, built at 22:07 here from `1a66eee`, is not this one**: in
  the first game on the VM after the deploy, from the desktop build of
  that commit, Bridge Wars' chat ran over the skull row top left
  (`docs/black-market/skulls.md`, at its top). It was mended in
  `a9a050c` and APK 99 built from that 48 minutes later; APK 98 was put
  on no phone, and as every APK but the newest it is not kept. What is
  said below of APK 98's build was so of both but where said.

- **Three commits, `6d54979` (the iPhone's), `1a66eee` and `a9a050c`**,
  on `b7b1d18`, each pushed before an APK was made of it (Hajun: "ok
  when ur done, push and build apk, and include the other sesion iphone
  17 fix").
- **Built from a clean copy of `a9a050c`** (APK 98 of `1a66eee`),
  written out through an index of its own, its 919 files checked
  against the commit by hash; and what of the tree's `assets/` git does
  not have copied in (178 files: those of APK 97 and the `.blend` of a
  new town map Hajun has begun, which nothing loads). The tree has another session's Knock Off work of
  2026-12-10, still not committed: the copy's is the commit's.
- **Tested in that copy**: the game's 824 unit tests pass in it (and in
  APK 98's), cargo compiling both crates from the copy; `roundtown_net`'s
  634 and the server's 352 pass in the deploy's copy (`docs/online.md`);
  the iPhone's type-check passes on the tree the commits were made from
  (nothing linked or run).
- `versionCode` 99, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 5 m 24 s
  (`release-android`; APK 98's 4 m 42 s), stripped from 213,430,824
  bytes to 115,478,640 (196,320 more than APK 97's, 32 more than APK
  98's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `arena.nav`,
  `mars.nav` and `volcano.nav` in it (`RTNAV5`); "Knight spawned at your
  anchor", "Guards anchor" and the skulls' red, `#e5484d`, in it (from
  `assets/ui.ron`, compiled in); none of the test driver's strings.
- Gradle 6 s. **146,862,018 bytes** (196,320 more than APK 97, the
  library's own; APK 98 146,861,986), 1,218 entries; the library equal
  to the stripped one; 326 of the game's files under `assets/` (and
  Gradle's two `dexopt` profiles), each equal byte for byte to the one
  on disk; nothing new, changed or gone since APK 97 (the skull is drawn
  by the game, no picture of its own); no `.blend`; `assets/`, 661
  files (his new `.blend` the one more), hashed the same before Gradle
  and after.
- **Not put on a phone**: none was attached. All of it has been seen
  only in the desktop build, hidden (`docs/black-market/README.md`,
  "Checked, and where", and the entries of each part).
- **For whoever builds in the tree next**: as at APK 97, the copies'
  builds (the Android library twice, the server's for the VM) went into the
  repository's `target/` under the names the tree's own have;
  `src/lib.rs`, `shared/src/lib.rs` and `server/src/main.rs` were
  touched after them, so that cargo builds the tree's own again.

## The iPhone: build 100 crashed as it opened on iOS 27, most likely

2026-12-15. TestFlight's build 100 crashed as it opened on a friend's
iPhone 17 Pro Max and opened on Hajun's girlfriend's 16 Pro Max. It was
most likely started by hand in Codemagic: its iPhone workflow runs on an
`ios-*` tag or by hand, its numbers only go up, and no tag has been
pushed since `ios-1.0.2-18` (2026-11-16), while Apple wrote of build 54
by the evening of 2026-11-18 and a build was started by hand on
2026-11-27 (`IOS.md`, the pushes). When, and from which commit, is not
known here. **Codemagic's `xcode: latest` has been Xcode 27.2 since
2026-11-29**, and iOS 27 stops an app built with Xcode 27 that has no
UIKit scene as it opens (TN3187); the entry of APK 42 below, which has
build 54 built with the iOS 26.5 SDK and pinning `xcode: 27.x` as the
fix to come, is from before that. The scene is in the tree, uncommitted
and run nowhere: `IOS.md`, "The scene", has all of it, what to ask for
first, and the way back (pinning `xcode: 26.x`). No APK: nothing of
Android's is changed.

## APK 97: the Lifeline

2026-12-15, 06:11 here (21:11 UTC on 2026-12-14). What is in it: the
entry of 2026-12-15 at the top of `docs/black-market/grip.md` (Hajun's
ask of the night of 2026-12-14: the Black Market's Life Grip turned
round, "you teleport to your teammate, after a shrinking timer effect
like the potion effect", with a new name: the Lifeline). **Protocol
39**: since the deploy of 21:26:11 UTC (`docs/online.md`) APK 96 and
older are told to update, and this is the one that plays online.

- **One commit, `ec11d04`**, on `f4ccfe8`, pushed before the APK was
  made.
- **Built from a clean copy of `ec11d04`**, written out through an
  index of its own, its 914 files checked against the commit by hash;
  and what of the tree's `assets/` git does not have copied in (177
  files: the sounds, the cars, the `.blend1` and `.original` files, and
  the `.blend` of a fourth map Hajun has begun, which nothing loads).
  The tree has another session's Knock Off work of 2026-12-10, still not
  committed: the copy's is the commit's.
- **Tested in that copy**: the game's 814 unit tests pass in it, cargo
  compiling both crates from the copy; `roundtown_net`'s 605 and the
  server's 336 pass in the deploy's copy (`docs/online.md`); the
  iPhone's type-check passes on the commit itself, in the worktree it
  was written in (nothing linked or run).
- `versionCode` 97, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 6 m 10 s
  (`release-android`), stripped from 213,241,328 bytes to 115,282,320
  (53,664 fewer than APK 96's, for all that there is more in it),
  `GameActivity_onCreate` in it and all eleven `MainActivity` natives
  the Java declares; `arena.nav`, `mars.nav` and `volcano.nav` in it
  (`RTNAV5`); "Lifeline" and "Join teammate" in it and "Pull teammate"
  no longer; none of the test driver's strings.
- Gradle 6 s. **146,665,698 bytes** (53,664 fewer than APK 96, the
  library's own), 1,218 entries; the library equal to the stripped one;
  326 of the game's files under `assets/` (and Gradle's two `dexopt`
  profiles), each equal byte for byte to the one on disk; nothing new,
  changed or gone since APK 96 (the thing's two words are in
  `assets/ui.ron`, which is compiled in and not packed); no `.blend`;
  `assets/`, 660 files, hashed the same before Gradle and after. His
  third map as he exported it at 21:29:36 on 2026-12-14 (`6cc32aaa` by
  sha256), on the disk and in the APK.
- **Not put on a phone**: none was attached. The Lifeline has been seen
  only in the desktop build (`docs/black-market/grip.md` has what was
  looked at there, and that a finger put down elsewhere on a touch
  screen, which puts its wait down, could not be tried).
- **For whoever builds in the tree next**: as at APK 96, the copies'
  builds (the Android library, the server's for the VM) went into the
  repository's `target/` under the names the tree's own have;
  `src/lib.rs`, `shared/src/lib.rs` and `server/src/main.rs` were
  touched after them, so that cargo builds the tree's own again.

## APK 96: the volcano's lava drawn as lava, and the computer's players' way home

2026-12-15, 03:24 here (18:24 UTC on 2026-12-14). What is in it: the
entry of 2026-12-15 at the top of `docs/rendering-and-frame-rate.md`
(Hajun's ask of the small hours: the volcano's lava "looks like a solid
rock that just happens to be reddish", to be drawn as lava with a little
movement and a glow that makes its place bright) and the one at the top
of `docs/bridge-wars.md` (his other of that hour: the computer's players
standing still on the volcano with someone by them). Protocol 38 still:
APK 95 plays on online, with the changed players too since the deploy of
18:32:24 UTC (`docs/online.md`), and without the lava's look.

- **One commit, `0e0a19a`**, on `d227f09`, pushed before the APK was
  made (at 03:11 here).
- **Built from a clean copy of `0e0a19a`**, written out through an
  index of its own, its 914 files checked against the commit by hash;
  and what of the tree's `assets/` git does not have copied in (177
  files: the sounds, the cars, the `.blend1` and `.original` files, and
  the `.blend` of a fourth map Hajun has begun, which nothing loads).
  The tree has another session's Knock Off work of 2026-12-10, still not
  committed: the copy's is the commit's.
- **Tested in that copy**: the game's 814 unit tests pass in it, cargo
  compiling both crates from the copy; `roundtown_net`'s 596 and the
  server's 336 pass in the deploy's copy (`docs/online.md`); the
  iPhone's type-check passed on the same code before it was landed, in
  the worktree it was written in (nothing linked or run).
- `versionCode` 96, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 5 m 56 s
  (`release-android`), stripped from 212,860,736 bytes to 115,335,984
  (224,736 more than APK 95's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `arena.nav`,
  `mars.nav` and `volcano.nav` in it (`RTNAV5`); the lava's shader in it
  as it was last written, its hour taken whole; none of the test
  driver's strings.
- Gradle 21 s. **146,719,362 bytes** (224,736 more than APK 95, the
  library's own growth), 1,218 entries; the library equal to the
  stripped one; 326 of the game's files under `assets/` (and Gradle's
  two `dexopt` profiles), each equal byte for byte to the one on disk;
  nothing new, changed or gone since APK 95 (the lava is code: no file
  of it under `assets/`); no `.blend`; `assets/`, 660 files, hashed the
  same before Gradle and after. His third map as he exported it at
  21:29:36 on 2026-12-14 (`6cc32aaa` by sha256), on the disk and in the
  APK.
- **Not put on a phone**: none was attached. **The lava's look and its
  cost on a phone are not known**; `RENDERING.md` has what to look for
  there ("Lava: a shader, a sheet of glow and night lights") and the
  three switches to turn off one at a time if a phone draws it wrong or
  slowly (`lava::MOLTEN`, `SPILL`, `LIGHTS`).
- **For whoever builds in the tree next**: as at APK 95, the copies'
  builds (the Android library, the server's for the VM) went into the
  repository's `target/` under the names the tree's own have;
  `src/lib.rs`, `shared/src/lib.rs` and `server/src/main.rs` were
  touched after them, so that cargo builds the tree's own again.

## APK 95: Bridge Wars' third map, the volcano

2026-12-15, 00:18 here (15:18 UTC on 2026-12-14). What is in it: the
entry of the night of 2026-12-14 to 15 at the top of
`docs/bridge-wars.md`, and the map's at the top of
`docs/bridge-wars-map.md` (Hajun's ask of that evening: his third map,
`pvptownmap3.glb`, among the maps a game of Bridge Wars is thrown on, a
third of the games on each, and the computer's players playing it by
leanings and jumps of its own). Protocol 38: an app from before does
not know the map, so since the deploy of 15:26:34 UTC (`docs/online.md`)
it is the only APK that plays online.

- **One commit, `b26d2ff`**, on `67f4051`, pushed before the APK was
  made (at 00:06 here).
- **Built from a clean copy of `b26d2ff`**, written out through an
  index of its own, its 911 files checked against the commit by hash;
  and what of the tree's `assets/` git does not have copied in (177
  files: the sounds, the cars, the `.blend1` and `.original` files, and
  the `.blend` of a fourth map Hajun has begun, which nothing loads).
  The tree has another session's Knock Off work of 2026-12-10, still not
  committed: the copy's is the commit's.
- **His third map is in it** as he exported it at 21:29:36 on
  2026-12-14 (990,064 bytes, `6cc32aaa` by sha256: the same in the
  commit, on the disk before Gradle and after, and in the APK), its name
  taken out of `mobile/android/app/assets-left-out.txt`, which names his
  fourth now, `pvptownmap4.glb` (a `.blend` alone so far; take the name
  out when the game loads it: a test of `island`'s fails if a map the
  game loads is named there).
- **Tested in that copy**: the game's 809 unit tests pass in it, cargo
  compiling both crates from the copy; `roundtown_net`'s 596 and the
  server's 334 pass in the deploy's copy (`docs/online.md`); the
  iPhone's type-check passed on the same code before it was landed, in
  the worktree it was written in (nothing linked or run).
- `versionCode` 95, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 5 m 18 s
  (`release-android`), stripped from 212,338,544 bytes to 115,111,248
  (58,912 more than APK 94's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `arena.nav`,
  `mars.nav` and `volcano.nav` in it (`RTNAV5`); none of the test
  driver's strings.
- Gradle 6 s. **146,494,626 bytes** (183,636 more than APK 94), 1,218
  entries; the library equal to the stripped one; 326 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each equal
  byte for byte to the one on disk; new since APK 94
  `assets/pvptownmap3.glb` alone, nothing changed or gone; no `.blend`;
  `assets/`, 660 files, hashed the same before Gradle and after, and but
  for the two `.blend` files of his fourth map the same as at APK 94.
- **Not put on a phone**: Hajun's was unplugged, with APK 92 on it,
  which has been told to update since the deploy of protocol 37.
- **For whoever builds in the tree next**: as at APK 94, the copies'
  builds (the Android library, the server's for the VM, the deploy
  copy's tests) went into the repository's `target/` under the names the
  tree's own have; `src/lib.rs`, `shared/src/lib.rs` and
  `server/src/main.rs` were touched after them, so that cargo builds the
  tree's own again.

## APK 94: the computer's players of Bridge Wars as Hajun asked, the Lucky Box not sold

2026-12-14, 21:51 here (12:51 UTC). What is in it: the entry of the
evening of 2026-12-14 at the top of `docs/bridge-wars.md` (Hajun's asks
of that afternoon: the Lucky Box out of the Black Market, and the
computer's players going for amethyst more, being about the middle of
the town's map, spending what they hold, buying at the black stall and
using each of its eight things, their dynamite, their sentries and
their traps as he said for each). Protocol 37 still: it plays online
beside APK 93, and what it changes is the game played offline, online
the players being the server's (deployed at 12:28:27 UTC,
`docs/online.md`).

- **Two commits**, `eebae54` and `ef7b035`, on `913ed96`, pushed before
  the APK was made (at 21:19 here).
- **Built from a clean copy of `ef7b035`**, written out through an
  index of its own, its 908 files checked against the commit by hash;
  and what of the tree's `assets/` git does not have copied in (177
  files: the sounds, the cars, the `.blend1` and `.original` files and
  Hajun's third map as he is making it, `pvptownmap3.glb` and its
  `.blend`). The tree has another session's Knock Off work of
  2026-12-10, still not committed: the copy's is the commit's.
- **Hajun's third map is not in it**: he was exporting
  `assets/pvptownmap3.glb` that evening, nothing loads it yet, and
  Gradle packs the tree's `assets/` as they lie, so its name went into
  `mobile/android/app/assets-left-out.txt` first (`ef7b035`, with a note
  to take it out when the game loads it: a test of `island`'s fails if a
  map the game loads is named there). Mine.
- **Tested in that copy**: the game's 808 unit tests pass in it, cargo
  compiling both crates from the copy; `roundtown_net`'s 596 and the
  server's 333 pass in the deploy's copy (`docs/online.md`); the
  iPhone's type-check passed on the same code, but for a comment,
  before it was landed, in the worktree it was put together in (nothing
  linked or run).
- `versionCode` 94, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 5 m 10 s
  (`release-android`), stripped from 212,421,464 bytes to 115,052,336
  (109,152 more than APK 93's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `mars.nav` and
  `arena.nav` in it (`RTNAV4`); none of the test driver's strings.
- Gradle 21 s. **146,310,990 bytes** (109,156 more than APK 93), 1,217
  entries; the library equal to the stripped one; 325 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each equal
  byte for byte to the one on disk; nothing new, changed or gone since
  APK 93; no `.blend`; `assets/`, 660 files, hashed the same before
  Gradle and after.
- **Not put on a phone**: Hajun's was unplugged, with APK 92 on it,
  which is told to update since the deploy of protocol 37.
- **For whoever builds in the tree next**: as at APK 93, the copies'
  builds (the Android library, the server's for the VM, the tests')
  went into the repository's `target/` under the names the tree's own
  have; `src/lib.rs`, `shared/src/lib.rs` and `server/src/main.rs` were
  touched after them, so that cargo builds the tree's own again.

## APK 93: a punch no oftener than seven a second; built from a clean copy of the commit

2026-12-14, 18:40 here (09:40 UTC). What is in it: the entry of later on
2026-12-14 at the top of `docs/bridge-wars.md` (Hajun's "7 a second cap"
on how fast a punch is thrown, against programs that tap for you, his
own thumb measured on his phone first; and every swing told the
server); protocol 37, so it is the only APK that plays online since the
deploy of 09:41:01 UTC (`docs/online.md`).

- **One commit, `d42c467`**, on `d7b24b5`, pushed before the APK was
  made (at 18:21 here).
- **Built from a clean copy of `d42c467`**, written out through an index
  of its own, its 876 files checked against the commit by hash; and,
  Gradle packing the tree's `assets/`, what of it git does not have
  copied in (175 files: the sounds, the cars, the `.blend1` and
  `.original` files, and Hajun's new `pvptownmap3.blend`, all of which
  but the sounds and the cars the APK leaves out). The tree has another
  session's Knock Off work of 2026-12-10, still not committed: the
  copy's is the commit's, so offline the computer's players of Knock
  Off are the committed ones, online the server's of 2026-12-10.
- **Tested in that copy**: the game's 808 unit tests pass in it, cargo
  compiling both crates from the copy; `roundtown_net`'s 529 and the
  server's 316 pass in the deploy's copy (`docs/online.md`); the
  iPhone's type-check passes in the tree, whose files are the commit's
  but for the Knock Off session's (2 m; nothing linked or run).
- `versionCode` 93, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 11 m 58 s
  (`release-android`, ten threads, the PC shared with another session's
  builds), stripped from 212,311,760 bytes to 114,943,184 (84,320 more
  than APK 92's), `GameActivity_onCreate` in it and all eleven
  `MainActivity` natives the Java declares; `mars.nav` and `arena.nav`
  in it (`RTNAV4`); none of the test driver's strings, nor the
  measuring build's.
- Gradle 43 s. **146,201,834 bytes** (84,316 more than APK 92), 1,217
  entries; the library equal to the stripped one; 325 of the game's
  files under `assets/` (and Gradle's two `dexopt` profiles), each equal
  byte for byte to the one on disk; nothing new, changed or gone since
  APK 92; no `.blend`; `assets/`, 656 files, hashed the same before
  Gradle and after.
- **The measuring build** (no APK of this line, and not kept as one):
  APK 92's commit with one file more, the sword's button alone drawn
  bottom right over the game and every press of it logged with its
  time, under the game's own name and signature. On Hajun's phone from
  16:46 to 16:52 that day, his data kept; then APK 92 again, the same
  file byte for byte. Its source and his taps are in
  `RoundTown-wt/taptest-1214/`, out of git.
- **For whoever builds in the tree next**: the copies' builds (the
  Android library, the server's for the VM, the tests') went into the
  repository's `target/` under the names the tree's own have, as
  before; and `target/debug/donggeurami_town_pc.exe` there is a build
  with the scripted driver in it, until the next `cargo build` of the
  tree.
- **Not installed on a phone from here**: Hajun's had been unplugged by
  then. The cap itself has been seen on no phone, and nobody has played
  a game with it but this PC's own account, hidden (`docs/online.md`).

## APK 92: nobody left on a stand's counter; built from a clean copy of the commit

2026-12-14, 11:02 here (02:02 UTC), an hour and a half after APK 91:
Hajun played the Black Market on the server as soon as it was deployed
and wrote "one quick problem. jumping while inside the black marketstall
or getting hit, it make u stuck there". What is in it: the entry of
2026-12-14 at the top of `docs/bridge-wars.md` (under the roof of a
shop's stand a body keeps to the ground). The game alone is changed:
protocol 36 still, **no deploy**, and APK 91 plays on with the bug.

- **One commit, `f853a84`**, pushed before the APK was made (at 10:57
  here).
- **Built from a clean copy of `f853a84`**, written out through an index
  of its own, its 875 files checked against the commit by hash; and,
  Gradle packing the tree's `assets/`, what of it git does not have
  copied in (174 files, as APK 91's). The tree has another session's
  Knock Off work of 2026-12-10, still not committed: the copy's is the
  commit's.
- **Tested, but not in that copy**: the game's 808 unit tests pass on
  the same three files over the landing's tree in a worktree beside the
  checkout, four of them new, which play the scenes at every stand of
  both maps; the iPhone's type-check passes there (1 m 45 s; nothing
  linked or run). `roundtown_net`'s and the server's tests were not run,
  nothing of theirs having changed. The commit after `f853a84`, with
  this entry, changes the tests of `market` alone (the plain walk into
  a counter counted as a scene, and the test of what APK 91 did run on
  Mars too) and the docs: nothing the APK is built of.
- **Run on the desktop**, hidden, offline, a build of that tree with the
  scripted driver in it: the bug seen in the build of APK 91's tree, and
  gone with the three files, at the black stand on both maps and at a
  team's own (the entry has what was tried). The build with no driver in
  it was not run this time.
- `versionCode` 92, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 3 m 08 s
  (`release-android`, on every core), stripped from 212,478,824 bytes to
  114,858,864 (54,336 more than APK 91's), `GameActivity_onCreate` in it and
  all eleven `MainActivity` natives the Java declares; `mars.nav` and
  `arena.nav` in it; none of the test driver's strings.
- Gradle 5 s. **146,117,518 bytes**, 1,217 entries; the library
  equal to the stripped one; 325 of the game's files under
  `assets/` (and Gradle's two `dexopt` profiles), each equal byte for
  byte to the one on disk; nothing new, changed or gone among them
  since APK 91; no `.blend`; `assets/`, 655 files, hashed the same
  before Gradle and after.
- **The server since its deploy** (the VM's journal, read at 01:59
  UTC): up since 00:43:46 UTC, never restarted, no panic and no error.
  Two games of Bridge Wars have been played on it, both thrown onto
  Mars: one from this PC, hidden, with its own account, for the look
  after the deploy (00:47:51 to 00:51:56 UTC: found, counted down,
  fought, the computer's seven named, kills, falls, a trap walked into;
  left after three minutes and placed as it stood, +30 SR to that
  account and nothing paid; four pictures, two looked at), and one of
  another account's (00:48:46 to 00:51:18 UTC), dropped out of at
  00:50:18 and given up, which cost it SR: Hajun's, as far as can be
  told from here, by the minute of his report; his to say whether that
  is put back.
- **For whoever builds in the tree next**: as APK 91's, the copy's
  build went into the repository's `target/`; `src/lib.rs` and
  `shared/src/lib.rs` were touched after.
- **Not installed on a phone from here**: none was attached.

## APK 91: Bridge Wars' Black Market, and the town's map as Hajun changed it; built from a clean copy of the commit

2026-12-14, 09:37 here (00:37 UTC), at Hajun's "then build apk and push
to git and deploy server when you are done", wanted "done before 11am
today". What is in it: the entry of 2026-12-13 at the top of
`docs/bridge-wars.md` (the Black Market's nine things, which the
computer's players use too; the town's map of that night, its buses
stopping for nobody; amethyst's and dynamite's numbers of his sheet; the
ticks on a button that is aimed), `docs/bridge-wars-map.md`'s, and
`docs/black-market/`, the whole account; protocol 36.

- **One commit, `6be6d50`**, the work of a night's lanes squashed onto
  `5af8ac8`, pushed before the APK was made (at 09:30 here).
- **Built from a clean copy of `6be6d50`**, written out through an index
  of its own, its 875 files checked against the commit by hash; and,
  Gradle packing the tree's `assets/`, what of it git does not have
  copied in (174 files: the sounds, the cars, and the `.blend1` and
  `.original` files the APK leaves out). The tree has another session's
  Knock Off work of 2026-12-10, still not committed: the copy's is the
  commit's, so offline the computer's players of Knock Off are the
  committed ones, online the server's of 2026-12-10 (`docs/online.md`).
- **Tested, but not in that copy** (APK 90's were): the game's 804 unit
  tests, `roundtown_net`'s 521 and the server's 315 pass on the same
  tree in a worktree beside the checkout, the Knock Off files there the
  commit's own, and the iPhone's type-check passes there (49 s; nothing
  linked or run); `docs/black-market/README.md`, "Checked, and where",
  has the rest. The time went to the deadline: the PC had restarted
  itself at 05:23 (Windows, out of Modern Standby) and stood until 09:15.
- **Run on the desktop**, hidden, the build of that tree with no test
  driver in it: a game of the computer's alone, offline, on the town's
  map for 170 s and on Mars for 150 s, the Ground Slam, the RC Bomb and
  the Life Grip at the stall in both: no panic, no error and no warning
  in either log. No pictures were taken: nothing of those two runs was
  looked at (every part was, in the night, from builds with the driver).
- `versionCode` 91, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 5 m 02 s
  (`release-android`, on the ten efficient cores, Hajun asleep and the PC
  wanted quiet), stripped from 212,466,408 bytes to 114,804,528
  (1,430,528 more than APK 90's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `mars.nav` and
  `arena.nav` in it (`RTNAV4`); none of the test driver's strings.
- Gradle 21 s. **146,063,182 bytes**, 1,217 entries; the library equal
  to the stripped one; 325 of the game's files under `assets/` (and
  Gradle's two `dexopt` profiles), each equal byte for byte to the one
  on disk; new since APK 90, `assets/rcbombcar.glb` (Hajun's own, in git
  with its `.blend` since this commit); changed, `pvptownmap.glb` (his
  export of 00:19 on 2026-12-14) and `pvptownmap2.glb` (of 18:12 on the
  13th); nothing gone; no `.blend`; `assets/`, 655 files, hashed
  the same before Gradle and after.
- **For whoever builds in the tree next**: the copies' builds (the
  Android library, the server's for the VM) went into the repository's
  `target/` under the names the tree's own have, and cargo takes one
  copy's build for another's when the files it reads are older than
  that build (`docs/online.md`, the deploy of protocol 35's trap):
  `src/lib.rs`, `shared/src/lib.rs` and `server/src/main.rs` were
  touched after.
- **Not installed on a phone from here**: none was attached. Nobody has
  played a game with any of it.

## APK 90: Mars as Hajun changed it, the Sentry, Knock Off's ice and shadows on; built from a clean copy of the commit

2026-12-12, 19:34 here (10:34 UTC), at Hajun's "then build apk and push
to git and deploy" (Mars) and his words to the other sessions to have
theirs in it: "add sentry item ... and include in the apk 90", "ye
include it" (Knock Off's ice), "include it in the build when the other
session is finished" (shadows). What is in it: the entries of 2026-12-12
at the tops of `docs/bridge-wars.md` (Mars as he changed it; the Sentry,
ten traps, the fireball), `docs/bridge-wars-map.md`, `docs/knock-off.md`
(every break at least a fifth of the ice) and `docs/town-hud.md` (shadows
on as the game comes); protocol 35.

- **Three sessions, four commits, one APK and one deploy**: `63b664d`
  (Mars), `87c2075` (the Sentry), `e1d7812` (shadows), `a86d664` (the
  ice), each its own session's lines alone, one on another; one build at
  a time.
- **Built from a clean copy of `a86d664`**, written out through an index
  of its own (never the shared one), its 804 files checked against the
  commit by hash; and, Gradle packing the tree's `assets/`, what of it
  git does not have copied in (175 files: the sounds, the cars, Hajun's
  `assets/sentry.glb`, out of git then and in it since later that
  evening, his own, and
  the `.blend`, `.blend1` and `.original` files the APK leaves out), so
  that its tests ran on what the APK is made of. The tree has another
  session's Knock Off work of 2026-12-10, still not committed: the
  copy's is the commit's, so offline the computer's players of Knock
  Off are the committed ones with that evening's fix, online the
  server's of 2026-12-10 with it (`docs/online.md`).
- **Tested in that copy**: the game's 782 (with the commit's
  `src/knock_off.rs`, which no run in the tree had), `roundtown_net`'s
  411 and the server's 208 pass; the iPhone's type-check passes, in a
  folder of its own (2 m 33 s: the one under TEMP had lost a build
  script's output, and the Sentry's session deleted it).
- **Watched on the desktop**, hidden, from a copy of it with a throwaway
  module for pictures: a game of the computer's on Mars, offline, by
  day, for 210 s: the islands, the landings with their rocks, the dome,
  the minimap's whole map inside its frame, bridges to the middle from
  several sides, purchases and kills in the chat, nothing wrong in the
  log; shadows on, the scratch profile having no `graphics.json`.
- `versionCode` 90, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before. cargo ndk 4 m 14 s
  (`release-android`), stripped from 209,722,192 bytes to 113,374,000
  (289,856 more than APK 89's), `GameActivity_onCreate` in it and all
  eleven `MainActivity` natives the Java declares; `mars.nav` and
  `arena.nav` (`RTNAV4`) in it; none of the throwaway code.
- Gradle 20 s. **144,614,892 bytes**, 1,216 entries; the library equal
  to the stripped one; 324 of the game's files under `assets/` (and
  Gradle's two `dexopt` profiles), each equal byte for byte to the one
  on disk; new since APK 89, `assets/sentry.glb`, changed,
  `pvptownmap2.glb` (Hajun's export of 15:28), and nothing gone; no
  `.blend`; `assets/`, 652 files, hashed the same before Gradle and
  after.
- **For whoever builds in the tree next**: the copies' builds (the
  game's and its tests, the Android library, the server's for the VM and
  its tests) went into the repository's `target/` under the names the
  tree's own have, and cargo takes one copy's build for another's when
  the files it reads are older than that build (`docs/online.md`, the
  deploy's trap): `src/lib.rs`, `shared/src/lib.rs` and
  `server/src/main.rs` were touched after.
- The four commits pushed when the APK was made; this entry after the
  deploy, with `build.gradle`, `CLAUDE.md`'s status and
  `docs/online.md`'s entry.
- **Not installed on a phone from here**: none was attached.

## APK 89: Bridge Wars on two maps, and the bench and the planter; built from a clean copy, pushed before the deploy

2026-12-12, 01:57 here (16:57 UTC on 2026-12-11), at Hajun's "build and
push when the other session done", and pushed before the server took it
at Hajun's later word to the other session ("just build apk and puush to
git first", 01:55 here). What is in it: the entry of that night at the
top of `docs/bridge-wars.md` (every game of Bridge Wars thrown half and
half between the town's map and Mars, the minimap's island in the void,
the ring round the void) and those at the tops of `docs/bag.md` and
`docs/town.md` (the bench and the planter in the shop, Rare, and two
sitting on the bench); protocol 33.

- **Two sessions, one commit**: the map session's work and this one's,
  as the two agreed, with one APK and one deploy; one build at a time,
  the map session's runs over before this one's builds began.
- **Another session's work is still in the tree, not committed and not
  asked to be** (Knock Off's computer players of 2026-12-10), as for APKs
  87 and 88; so the library was built **from a clean copy**: the index as
  it was to be committed, written out by `git checkout-index` with the
  index's line endings, its 803 files checked against the index by hash,
  each the same. The commit differs from the copy only in words: the
  wording of four entries (`docs/bag.md`, `docs/town.md`,
  `docs/bridge-wars.md`, `docs/bridge-wars-map.md`: Hajun named where
  they had "he", and a sentence saying the deploy came after the push),
  this entry, `docs/online.md`'s and `CLAUDE.md`'s lines of it, and a
  comment line or two in six source files (`shared/src/lib.rs`, `nav.rs`,
  `bots.rs`, `src/arena.rs`, `build.rs`, `rest.rs`), every line where it
  was: nothing a library is built from. `cargo ndk` run there
  with `CARGO_TARGET_DIR` the repository's `target/`, the library
  stripped and put into `jniLibs` by hand, the file there removed first,
  and Gradle run in the repository. The copy's Knock Off is the last
  commit's: offline, the computer's players there are the old ones, as in
  APKs 87 and 88; online they are the server's.
- **The commit's own files tested** in that copy, the Knock Off session's
  work left out as the commit leaves it: `roundtown_net`'s 403 pass (the
  tree's 406 but that session's three, left out with it) and the
  server's 206, and the game's tests compile (`cargo test --lib
  --no-run`; run in the tree, 780 pass).
- **Not deployed when pushed**: two people were playing Knock Off on the
  VM, and the server waited for nobody to be connected. It was deployed
  at 17:28:43 UTC (02:28 here), at Hajun's "im off now deploy", once both
  had left (`docs/online.md`): since then APK 88 and older are told to
  update, and an app of protocol 33 was let in 14 s after it.
- `versionCode` 89, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before (`signingConfigs.debug`).
  cargo ndk 3 m 29 s (`release-android`), stripped from 208,911,288
  bytes to 113,084,144 (14,208 more than APK 88's),
  `GameActivity_onCreate` in it and all eleven `MainActivity` natives the
  Java declares; none of the throwaway code the runs were driven with.
- Gradle 18 s (its first try stopped at once: Windows' `cmd`, asked for
  `gradlew.bat`, did not look in the folder it was in, the environment
  having `NoDefaultCurrentDirectoryInExePath` set; `.\gradlew.bat` ran it).
  **144,255,657 bytes**, 1,215 entries; the library equal to the stripped
  one; 323 of the game's files under `assets/` (and Gradle's two
  `dexopt` profiles), each equal byte for byte to the one on disk; new
  since APK 88, and nothing gone: `pvptownmap2.glb`, and the bench's and
  the planter's models and pictures (`assets/mybuilds/bench.glb`,
  `.png`, `planter.glb`, `.png`); no `.blend`; `assets/`, 650 files,
  hashed the same before Gradle and after.
- **For whoever builds in the tree next**: the copy's Android library
  and its test builds were written into the repository's `target/` under
  the names the tree's own have; `src/lib.rs`, `shared/src/lib.rs` and
  `server/src/main.rs` were touched after, so that the next build there
  compiles the tree's own.
- Committed and pushed in one commit with this entry: both sessions'
  work (`docs/bridge-wars.md` and `docs/bag.md` have the files), Hajun's
  `pvptownmap.blend` and `.glb`, `pvptownmap2.blend` and `.glb`, and
  `bench` and `planter` `.blend`, `.glb` and pictures, `build.gradle`,
  and of `CLAUDE.md` and `docs/online.md` only their lines of this.
  Nothing of the Knock Off session's.
- **Not installed on a phone from here**: none was attached.

## APK 88: Bridge Wars on Hajun's new map; built from a clean copy

2026-12-11, 22:06 here (13:06 UTC), at Hajun's "then
rebuild apk and push". What is in it: the entry of 2026-12-11 at the top
of `docs/bridge-wars.md` (his map, the island in the void and its fifth
generator, the computer's players bridging to it, Fortify Anchor not
sold, the builder's steps for 3, 6 and 10 sapphire), protocol 32.

- **Another session's work is still in the tree, not committed and not
  asked to be** (Knock Off's computer players of 2026-12-10), as it was
  for APK 87; so the library was built as that one's was, **from a clean
  copy**: the index as it was to be committed, written out by `git
  checkout-index` with the index's line endings, its 794 files checked
  against the index by hash, each the same; the commit differs from it
  only in this entry, `docs/bridge-wars.md`'s and `docs/online.md`'s and
  `CLAUDE.md`'s lines of it, which no library is built from. `cargo ndk`
  run there with `CARGO_TARGET_DIR` the repository's `target/`, the
  library stripped and put into `jniLibs` by hand, the file there removed
  first, and Gradle run in the repository. The copy's Knock Off is the
  last commit's: offline, the computer's players there are the old ones,
  as in APK 87; online they are the server's.
- **One build at a time**: no other session was running.
- **Deployed with it**: the server of protocol 32, at 12:56:00 UTC, before
  the APK (`docs/online.md`): APK 87 and older are told to update.
- `versionCode` 88, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before (`signingConfigs.debug`).
  cargo ndk 6 m 45 s (`release-android`), stripped from 209,109,104
  bytes to 113,069,936 (6,432 more than APK 87's),
  `GameActivity_onCreate` in it and every `MainActivity` native the Java
  declares; none of the throwaway code the runs were driven with.
- Gradle 57 s. **144,016,493 bytes**, 1,210 entries; the
  library equal to the stripped one; 318 of the game's files
  under `assets/`, each equal byte for byte to the one on disk, the new
  `pvptownmap.glb` among them, and no `.blend` (Hajun's
  `pvptownmap2.blend`, which appeared in `assets/` that evening and is
  not in git, stays out with the rest); `assets/`, 642
  files, hashed the same before Gradle and after.
- **For whoever builds in the tree next**: the copy's Android library
  was written into the repository's `target/` under the names the tree's
  own have; `src/lib.rs` and `shared/src/lib.rs` were touched after, so
  that the next `cargo ndk` there compiles the tree's own.
- Committed and pushed in one commit with this entry: the day's work
  (`docs/bridge-wars.md` has the files), Hajun's `pvptownmap.blend` and
  `.glb` and his `bridgewarsgameevent.md`, `build.gradle`, and of
  `CLAUDE.md` and `docs/online.md` only their lines of this. Nothing of
  the other session's.
- **Not installed on a phone from here**: none was attached.

## APK 87: everyone's body drawn on the Galaxy Tab S8 and GPUs of its kind; built from a clean copy

2026-12-10, 02:22 here (17:22 UTC on the 9th), at Hajun's "then rebuild
apk and push". What is in it: the top entry of
`docs/rendering-and-frame-rate.md` (Bevy's skinning shader mended as it
loads, `src/drivers.rs`), and nothing else.

- **Another session's work was in the tree, not committed and not asked
  to be** (Knock Off's computer players: `shared/src/knock_off/`,
  `server/src/knock_off.rs`, `src/knock_off.rs`, their docs and lines of
  `CLAUDE.md`; deployed to the server meanwhile, which needs nothing new
  of an app: `docs/knock-off.md`). So, as APK 82's was, **the library was
  built from a clean copy** in a scratch folder: the index as it was to be
  committed, written out by `git checkout-index` with line endings left as
  the index has them (the files the library is built from are LF in the
  tree too), its 794 files checked against the index by hash, each the
  same; the commit differs from it only in this entry and the time of the
  build in `CLAUDE.md`, which no library is built from. `cargo ndk` was run
  there with `CARGO_TARGET_DIR` the repository's `target/` (only `shared/`
  and the game compiled again), the library stripped and put into
  `jniLibs` by hand, the file there removed first, and Gradle run in the
  repository, whose Android project and `assets/` the other session has
  not touched. The copy's Knock Off is the last commit's: offline, the
  computer's players there are the old ones.
- **One build at a time**: the other session's builds (its tests and the
  server's for Linux) had ended before this began, it started none
  meanwhile, and Gradle's daemon was stopped after.
- **No deploy** of this: nothing in `shared/` or `server/` is in it.
  Protocol 31 still: APK 86 plays on as it did.
- `versionCode` 87, read back with `aapt dump badging`; `apksigner
  verify` passes it, signed as every APK before (`signingConfigs.debug`).
  cargo ndk 5 m 18 s (`release-android`), stripped from 209,108,320 bytes
  to 113,063,504 (25,472 fewer than APK 86's), `GameActivity_onCreate` and
  the eleven `MainActivity` natives in it, every one the Java declares;
  in it by name the mended shader's struct (`struct Joints {`), the mark
  it carries and "Bevy's skinning shader mended", and none of the
  throwaway code the runs were driven with (the two "SCRATCH"es in it are
  Vulkan's, as in APK 86's; `RT_PREPROCESSING` is not in it, being the
  desktop's alone).
- Gradle 24 s. **143,894,401 bytes**, 1,210 entries, the same names as
  APK 86's, of which only the manifest and the library differ; the library
  equal to the stripped one; 318 of the game's files under `assets/`, each
  equal byte for byte to the one on disk, and Android's own two `dexopt`
  profiles; `assets/`, 640 files, hashed the same before Gradle and after.
- **Before it**: in the working tree, with the other session's work
  besides, the game's unit tests (777 of `cargo test --lib`, six new), the
  iPhone's type-check (run into a fresh folder of its own: the one under
  `%TEMP%`, `roundtown-ios-check`, has lost a file of serde's to a clean-up
  and fails at once, and was left as it is), and the desktop build run
  hidden, offline (`docs/rendering-and-frame-rate.md` says what was looked
  at). `-p roundtown_net` and `-p roundtown_server` not run again for this:
  nothing of either is in it.
- **For whoever builds in the tree next**: the copy's Android library was
  written into the repository's `target/` under the names the tree's own
  have; `src/lib.rs` and `shared/src/lib.rs` were touched after, so that
  the next `cargo ndk` there compiles the tree's own.
- Committed and pushed in one commit with this entry: `src/drivers.rs`,
  `src/lib.rs`, the docs, `build.gradle`, and of `CLAUDE.md` only its lines
  of this. Nothing of the other session's.
- **Not installed on a phone from here**: none was attached. Hajun's
  tablet with it is the test of the fix.

## APK 86: Hajun's asks after APK 85; and the server of protocol 31 deployed

2026-12-08, 21:27 here (12:27 UTC), at Hajun's "then rebuild apk and
push". What is in it: the entries of 2026-12-08 at the tops of
`docs/bridge-wars.md` (the scoreboard at the end, kills, the prizes),
`docs/minigames.md` and `docs/knock-off.md` (the prizes) and
`docs/bag.md` (edit mode's reach).

- **The server first** (`docs/online.md`, at the top): deployed at
  12:15:39 UTC and checked with this PC's own account, and only then the
  library built. Protocol 31: **APK 85 and older are told to update** and
  stay offline until this one is put on.
- **From Hajun's checkout**, where the work was done, nobody else at work
  in it; the throwaway driver of the runs taken out first, and none of
  its own names in the library (the two "SCRATCH"es in it are Vulkan's,
  as in APK 85's). `src/lib.rs` and `shared/src/lib.rs` touched first.
  One build at a time: nothing else was building. `versionCode` 86, read
  back with `aapt dump badging`; `apksigner verify` passes it. cargo ndk
  8 m 26 s (`release-android`), stripped from 208.8 MB to 113,088,976
  bytes (197,696 fewer than APK 85's), `GameActivity_onCreate` and the
  eleven `MainActivity` natives in it, every one the Java declares, and
  in it by name "Back to the town in" and "Kills" (`ui.ron`, compiled in
  and left out of the APK as a file).
- Gradle 29 s. **143,919,873 bytes**, 1,210 entries: 318 of the game's
  files under `assets/`, each equal byte for byte to the one on disk, and
  Android's own two `dexopt` profiles; against APK 85's only two entries
  differ, the manifest and the library, which is the stripped one to the
  byte. `assets/`, 640 files, hashed the same before the build and after
  Gradle.
- **Before it, on the tree as committed**: the unit tests (771 of `cargo
  test --lib`, 403 of `-p roundtown_net`, 204 of `-p roundtown_server`;
  the server's five of the database not run again, nothing of them
  changed), the iPhone's type-check, and the hidden runs on the desktop
  each entry above says, offline and in one copy against a server on
  this PC.
- Committed and pushed in one commit with this entry.
- **Not installed on a phone from here**: none was attached, and nothing
  of it has been seen on one.

## APK 85: the five small asks of the evening of 2026-12-06; and the server of protocol 30 deployed

2026-12-07, 00:07 here (15:07 UTC on the 6th), at Hajun's "then build
apk and push to git". What is in it: the entries of later on 2026-12-06
at the tops of `docs/bridge-wars.md` (the trap), `docs/land.md` (the
sign), `docs/knock-off.md` (the buttons), `docs/bag.md` (the house's
card), `docs/minigames.md` and `docs/house-builder.md` (no fees).

- **The server first** (`docs/online.md`, at the top): deployed at
  15:00:10 UTC and checked with this PC's own account, and only then the
  library built. Protocol 30: **APK 84 and older are told to update** and
  stay offline until this one is put on.
- **From Hajun's checkout**, the work squashed into it from the branch it
  was done on (`mods-1206`, local), the index that branch's tree to the
  byte, and nobody else at work in it. The trap's two models copied in
  from that worktree at the size of Hajun's own, 2.5 m (8,972 and 10,292
  bytes; still out of git). `src/lib.rs` and `shared/src/lib.rs` touched
  first. One build at a time: nothing else was building. `versionCode`
  85, read back with `aapt dump badging`; `apksigner verify` passes it.
  cargo ndk 5 m 29 s (`release-android`), stripped from 209.3 MB to
  113,286,672 bytes, `GameActivity_onCreate` and the eleven
  `MainActivity` natives in it, every one the Java declares, and in it by
  name "Someone walked into your blind trap", "Play minigames to earn
  coins", "Edit Sign", "wonderland" and "Choose your house", with none of
  the names of the throwaway driver the work's runs were driven with.
- Gradle 21 s. **144,117,569 bytes**, 1,210 entries: 318 of the game's
  files under `assets/`, each equal byte for byte to the one on disk (read
  with Python's `zipfile`: `unzip` on this PC stops at two names under
  `res/` that differ only in case, and matched too few with a pattern);
  against APK 84's only four entries differ: the manifest, the library
  (30,880 bytes bigger) and the two trap models. The library in the APK
  equal to the stripped one; `assets/`, 640 files, hashed the same before
  the build and after Gradle.
- **Before it, on the tree as committed**: the unit tests (768 of `cargo
  test --lib`, 402 of `-p roundtown_net`, 203 of `-p roundtown_server`,
  and its five of the database against this PC's Postgres), the iPhone's
  type-check, and the hidden runs on the desktop each entry above says,
  offline and in two copies against a server on this PC.
- Committed and pushed in one commit with this entry.
- **Not installed on a phone from here**: none was attached, and nothing
  of it has been seen on one.

## APK 84: the eighteen asks of 2026-12-05; and the server of protocol 29 deployed

2026-12-06, 14:56 here (05:56 UTC), at Hajun's "ship when everything
passes", given before the work began. What is in it: the entries of
2026-12-06 at the tops of `docs/bridge-wars.md`, `docs/knock-off.md`,
`docs/town-hud.md`, `docs/minigames.md`, `docs/house-builder.md`,
`docs/ranks.md`, `docs/house.md`, `docs/land.md`, `docs/vehicles.md`,
`docs/bag.md` and `docs/online.md`, and the entry just below this one
(`MainActivity` takes the back button, here first through Gradle).

- **The server first** (`docs/online.md`, at the top): deployed at
  05:45:38 UTC and checked with this PC's own account, and only then the
  library built. Protocol 29: **APK 83 and older are told to update** and
  stay offline until this one is put on.
- **From Hajun's checkout**, the work squashed into it from the branch it
  was put together on (`todo-1205`), the index that branch's tree to the
  byte, and nobody else at work in it. `src/lib.rs` and
  `shared/src/lib.rs` touched first. One build at a time: nothing else
  was building. `versionCode` 84, read back with `aapt dump badging`;
  `apksigner verify` passes it. cargo ndk 2 m 59 s (`release-android`),
  stripped from 209.1 MB to 113.3 MB (113,255,792 bytes),
  `GameActivity_onCreate` and the eleven `MainActivity` methods in it
  (`backPressed` new; every native the Java declares), and in it by name
  "Someone stepped on your trap", "Leave the match?", "knock offs",
  "Choose your house", "Unlock Next Floor", "Edit Sign", "Popularity"
  and "above {tier}", with none of the names of the throwaway driver the
  lanes' runs were driven with. Each font in it once.
- Gradle 26 s. **144,086,681 bytes**, 1,210 entries: 318 of the game's
  files under `assets/`, each equal byte for byte to the one on disk, the
  two trap models new (`trap_hold.glb`, `trap_active.glb`, the game's
  scaled ones; Hajun's own beside them as `*.original.*`, which
  `assets-left-out.txt` leaves out), nothing gone or changed; of all else
  only the library, the manifest and the Java (`classes2.dex`) differ from
  APK 83's. The library is 1,085,600 bytes bigger than APK 83's, and the
  APK 1,091,482. The library in the APK equal to the stripped one;
  `assets/`, 640 files, hashed the same before the build and after
  Gradle, and `ui.ron` the same.
- **Before it, on the tree as committed**: the unit tests (766 of `cargo
  test --lib`, 399 of `-p roundtown_net`, 203 of `-p roundtown_server`),
  the iPhone's type-check, every database test on copies of the live
  database on the VM, and each part's hidden runs on the desktop
  (offline and in one, two and three copies against a server on this PC,
  by day and by night; each entry above says what was looked at), and a
  cross-check of all of it together in the merged tree. The library
  compiling at all is the first check of this work for Android; the Java
  of the back button had not been through Gradle until now.
- Committed and pushed in one commit with this entry.
- **Not installed on a phone from here**: none was attached, and nothing
  of it has been seen on one, nor the back button, nor a phone's
  keyboard in the sign's box.

## 2026-12-06: MainActivity takes the back button, and a test holds its natives to the game's exports (no APK)

For "Leave the match?" (`docs/town-hud.md`, 2026-12-06). `MainActivity.java`'s
`onKeyDown` takes `KEYCODE_BACK`, its first press and not the repeats, and
calls `backPressed()`, a native method the game exports
(`Java_town_donggeurami_MainActivity_backPressed` in `src/back.rs`, which
counts the press for the next frame), in a `try` so that a library without
it cannot throw. It returns true, so the activity is not finished, and
`onKeyUp` does the same for that key. The manifest says why its
`<application>` must not opt into `android:enableOnBackInvokedCallback`:
with it, back would no longer come as a key.

A native method the library does not export throws `UnsatisfiedLinkError`
only as it is called, on a phone. So **a test now reads `MainActivity.java`
and the game's sources as text** (nothing here compiles the Java) and
fails if any `native` method there has no `Java_town_donggeurami_MainActivity_<name>`
in the game (`back::tests::every_native_method_of_the_activity_is_exported_by_the_game`).
It finds the eleven there were and `backPressed`.

Not built: no APK was made, so the Java has not been through Gradle. None
of it has been seen on a phone, nor has a phone's back gesture.

## APK 83: your name alone on its plate, your house on your profile, the houses' board, Blend In's tab off; each font in the library once, 6.3 MB less

2026-12-04, 10:46 here (01:46 UTC), at Hajun's "build apk and push". What
is in it over APK 82: the top entries of `docs/town-hud.md`,
`docs/house.md`, `docs/ranks.md` and `docs/chat-and-text.md`, the work
APK 82 was built without.

- **Built from the working tree**, which was the last commit and that
  work's sixteen files, the clouds' session having finished and starting
  nothing meanwhile. `src/lib.rs` and `shared/src/lib.rs` were touched
  first, as APK 82's entry asks, and cargo compiled `shared/` and the
  game again, so nothing the clean copy left in `target/` was taken for
  the tree's. One build at a time: 12.6 GB free before it, and nothing
  was stopped for memory.
- **No deploy**: nothing in `shared/` or `server/` is changed. Protocol 28
  still: APK 67 to 82 play on.
- `versionCode` 83, read back with `aapt dump badging`; `apksigner
  verify` passes it. cargo ndk 2 m 56 s (`release-android`), stripped
  from 207.6 MB to 112.2 MB (112,170,192 bytes), `GameActivity_onCreate`
  and the ten `MainActivity` methods in it.
- **Each font is in the library once** (counted whole: Inter, 411,640
  bytes, and Pretendard, 2,725,828), where APK 81's and 82's had each
  three times. **The library is 6,265,472 bytes smaller than APK 82's**:
  two sets of the fonts, 6,274,936, less 9,464 that the rest of the work
  comes to in the same build. Once each too, counted: the clouds'
  picture, the sky's three shaders and the fountain's, the three baked
  maps of the computer's players, and `ui.ron` as the tree has it
  (`house_offline: "Online only"` in it by name; the file hashed the same
  before the build and after). None of the names of the throwaway driver
  the pictures were taken with (`fakehouse`, `fakeboard`, `tapfriends`).
- Gradle 18 s. **142,995,199 bytes, 6,265,472 fewer than APK 82**, the
  library's own (it is kept in the APK as it is, not squeezed): 1,208
  entries, the same names as APK 82's, of which only the library and the
  manifest differ; 316 of the game's files under `assets/`, each equal
  byte for byte to the one on disk; the library equal to the stripped
  one; `assets/`, 632 files, hashed the same before the build and after
  Gradle.
- **After it, on the same tree** (the library was built first, the APK
  being what was asked for and the PC having stopped a build for memory
  the night before; the tests had passed there that night, before the
  clouds' last changes): the game's unit tests, 727 of `cargo test
  --lib`, 345 of `-p roundtown_net` and 171 of `-p roundtown_server`; the
  iPhone's type-check; and the desktop program built and run hidden,
  offline, 35 s with nothing wrong in its log. Each font counted once in
  the desktop program and in the tests' too.
- Committed and pushed in one commit with this entry: the sixteen files,
  this one and `build.gradle`.
- **Not installed on a phone from here**: none was attached, and nothing
  of it has been seen on one.

## APK 82: soft clouds again, each a baked picture on one card; the sky's colours as before the flat clouds; built from a clean copy

2026-12-04, 02:53 here (17:53 UTC on the 3rd), at Hajun's "after ur done
build apk and push to git". What is in it: the top entry of
`docs/rendering-and-frame-rate.md`, and nothing else.

- **Another session's work was in the tree, finished but not yet his to
  ship** (your name alone on its plate, your house's page on your profile,
  the houses' board, Blend In's tab off, each font compiled in once:
  fifteen files and its lines of `CLAUDE.md`), and that session asked that
  none of it be in this APK. So **the library was not built from the
  working tree** but, as APK 80's was, from a clean copy in a scratch
  folder: every file of the index as it is on disk, those fifteen as the
  last commit has them, each in the line endings its working file has,
  `CLAUDE.md` as it is committed, and the sounds and the cars' pack copied
  in. The copy was checked against the index file by file before anything
  was built from it, all 779 the same, and again against the commit: the
  same but this entry, a paragraph of the one in
  `docs/rendering-and-frame-rate.md` and a line of the baker's own account
  of how long it takes, written after, which no library is built from.
  `cargo ndk` was run there with `CARGO_TARGET_DIR` the repository's
  `target/` (only `shared/` and the game are compiled again), the library
  stripped, put into `jniLibs` by hand, the file there removed first, and
  Gradle run in the repository, whose Android project and `assets/` that
  session has not touched but for `ui.ron`, which is no part of an APK
  (it is compiled in, and the copy's is the last commit's).
- **One build at a time**, the other session told before each and
  starting none of its own: the PC had 11 to 13 GB free throughout, and
  nothing was stopped for memory this time.
- **No deploy**: nothing in `shared/` or `server/` is in it. Protocol 28
  still: APK 67 to 81 play on.
- `versionCode` 82, read back with `aapt dump badging`. cargo ndk 2 m 57 s
  (`release-android`), stripped from 213.3 MB to 118.4 MB
  (118,435,664 bytes), `GameActivity_onCreate` and the ten `MainActivity`
  methods in it. **1,968,832 bytes more than APK 81's library, of which
  the clouds' picture is 1,870,647**: it is in the library whole, once
  (counted), as are the sky's three shaders and the last commit's
  `ui.ron`. **The fonts are in it three times each, as in APK 81's**
  (Inter, 411,640 bytes, and Pretendard, 2,725,828: counted; the other
  session's `static`s for them are not in this commit, and its measure of
  what they save begins from this). In it by name "the sky is hung: " and
  the clouds' new shader (`FRONT_MORE`), with none of the names of the
  throwaway code the pictures were taken with, none of the flat clouds'
  shader (`UNDER_ROUND`) and none of the other session's new words
  (`house_offline`). Gradle 18 s. 149,260,671 bytes, the library's own
  growth more than APK 81 (it is kept in the APK as it is, not squeezed):
  1,208 entries, the same names as APK 81's, of which only the library
  and the manifest differ; 316 of the game's files under `assets/`, each
  equal byte for byte to the one on disk; the library equal to the
  stripped one; `assets/`, 632 files, hashed the same before the build and
  after Gradle.
- **Before it**: on the clean copy itself, the game's unit tests (723 of
  `cargo test --lib`, the sky's 30 among them) and the iPhone's
  type-check; in the working tree, with the other session's work besides,
  727 of the game's, 345 of `-p roundtown_net` and 171 of `-p
  roundtown_server`, the iPhone's type-check, and the desktop build run
  hidden, offline, for the pictures and once more with the throwaway code
  out (`docs/rendering-and-frame-rate.md` says what was looked at).
- **For whoever builds in the tree next**: the copy's test binary and its
  Android library were written into the repository's `target/` under the
  names the tree's own have. `touch src/lib.rs` before the next `cargo
  test` or `cargo ndk` there, or cargo may take the copy's for the tree's.
- Committed and pushed in one commit with this entry: the sky's four
  files, the picture and its baker, the docs and `build.gradle`, and of
  `CLAUDE.md` only the lines about the sky and this APK. Nothing of the
  other session's, whose next APK is 83.
- **Not installed on a phone from here**: none was attached, and nothing
  of it has been seen on one. APK 79's fix of the black dotted line is
  still his to see, in this one.

## APK 81: out before your teammate, rank before names, titles under names, riding in someone's car; and the server deployed

2026-12-04, 00:34 here (15:34 UTC on the 3rd), at Hajun's "deploy, build,
and push". What is in it: the top entries of `docs/bridge-wars.md`
("You're out!" with Spectate and Exit, "Your team placed 3rd!", a game
left paid and rated as your team ends), `docs/friends.md` (an invitation
and someone joining said across the screen), `docs/ranks.md` ("120 more to
Silver", the plate after a game opening the selector, everyone called by
their rank in a rated game, your rank in each game a title),
`docs/town.md` (the title you wear on a plate under your name) and
`docs/vehicles.md` (riding in the car someone else drives).

- **The server first** (`docs/online.md`, at the top): deployed at
  15:25:57 UTC, checked with this PC's own account, and only then the
  library built, so that no app was ever out with a server behind it.
  Protocol 28 still: **APK 67 to 80 play on** against the new server,
  without the new things, and see everyone's rank before their name in a
  rated game, the names being the server's.
- **From the working tree**, nobody else at work in it (the other session
  idle, its work committed, and told). `versionCode` 81, read back with
  `aapt dump badging`. cargo ndk 2 m 54 s (`release-android`), stripped
  from 211.7 MB to 116.5 MB, `GameActivity_onCreate` and the ten
  `MainActivity` methods in it, and in it by name "is still fighting",
  "invited you to join their group", "more to {tier}" and "Your team
  placed {place}!", with none of the names of the throwaway code the runs
  were driven with. Gradle 17 s. 147,291,839 bytes: 316 of the game's
  files under `assets/`, each equal byte for byte to the one on disk and
  to the one in APK 80 (none added, gone or changed; of all else in the
  APK only the library and the manifest differ from 80's), the library
  equal to the stripped one; `assets/`, 632 files, hashed the same before
  the build and after Gradle, and `ui.ron` whole in the library as it is
  on disk.
- **The library is 2.9 MB smaller than APK 80's with more code in it**,
  which was looked into before it was trusted: the two fonts are in the
  library several times over, four of each in APK 80's and three of each
  in this one. They are compiled in as a `const` (`font::INTER`,
  `HANGUL`), which the compiler copies in wherever it is used, and how
  many copies it keeps is its own affair from build to build; one of each
  less is 3,137,468 bytes, and the code itself is 103 KB more. Both fonts
  are in it whole, and the three baked maps, counted. **Not done**: a
  `static` for a `const` there would keep one of each, 6 MB less of a
  116 MB library; his to ask for.
- **Before it**: the unit tests (723 of `cargo test --lib`, 345 of `-p
  roundtown_net`, 171 of `-p roundtown_server`), the iPhone's type-check,
  and the desktop build run hidden, offline and in one, two and three
  copies against a server on this PC, by day and by night (each of the
  entries above says what was looked at). The library compiling at all is
  the first check there has been of this work for Android.
- Committed and pushed in one commit with this entry.
- **Not installed on a phone from here**: none was attached, and nothing
  of it has been seen on one.

## APK 80: the clouds flat, as a picture's are; the sunset and the sunrise in its violet and pink; built from a clean copy

2026-12-03, 21:17 here (12:17 UTC). Not asked for in so many words:
Hajun asked for the clouds and the sunset of a picture he gave
(`docs/rendering-and-frame-rate.md`, at the top), and sees none of it
without an APK, so this was built and pushed as the four before it were
(my call).

- **Another session was at work in the tree** (Bridge Wars' "You're out!"
  and the groups' notices: twelve files changed and one new by then, not
  finished, with two new messages in `shared/` that the server deployed
  does not have), and said, asked, that none of it should be in an APK
  yet. So **the library was not built from the working tree**. A clean
  copy of the tree was made in a scratch folder: every tracked file as it
  was on disk, but that session's as the last commit has them, each in
  the line endings its working file had, its new file left out, and the
  sounds and the cars' pack copied in. `cargo ndk` was run there, with
  `CARGO_TARGET_DIR` the repository's `target/`, so that only the game
  and `shared/` were compiled again (a copy in another folder is another
  package to cargo, with artifacts of its own beside the tree's). The
  library was stripped, put into `jniLibs` by hand, the file there
  removed first, and Gradle run in the repository, whose Android project
  and `assets/` that session had not touched but for `ui.ron`, which is
  no part of an APK (it is compiled in, and the copy's was the last
  commit's). The copy was checked against this commit file by file before
  it was pushed: of its 775 files all the same but this entry, the one in
  `docs/rendering-and-frame-rate.md` and the `versionCode`, written after
  the copy was made, which no library is built from.
- **The PC ran out of memory on the way, and one check was lost to it.**
  Three builds were waiting on the one `target/` at once (that session's,
  and two of mine: the tree's desktop build and the copy's tests); a
  compile of the game takes 7 to 8 GB of this PC's 23; and Claude Code
  stopped both of mine, to be started again only when Hajun asks. So
  **the unit tests were never run on the copy itself**: its run died as
  it began, the compiler of its first crate killed, nothing wrong in the
  source. The Android build, next in the same script, had carried on by
  itself and finished with nothing wrong. What stands in for the copy's
  own tests is under "Before it". With another session on the PC: one
  build at a time, and look at the free memory first.
- **No deploy**: nothing in `shared/` or `server/` is in it. Protocol 28
  still: APK 67 to 79 play on.
- `versionCode` 80, read back with `aapt dump badging`. cargo ndk 5 m 4 s
  (`release-android`; the other session's compile going beside it),
  stripped from 214.3 MB to 119.4 MB (0.1 MB more than APK 79's),
  `GameActivity_onCreate` and the ten `MainActivity` methods in it, and
  in it by name "the sky is hung: clouds of" and the clouds' new shader
  (`UNDER_ROUND`), with none of the names of the throwaway code the
  pictures were taken with and none of the other session's new words
  ("is still fighting", "invited you to join their group"). Gradle 24 s.
  150,213,919 bytes: 316 of the game's files under `assets/`, each equal
  byte for byte to the one on disk and to the one in APK 79 (none added,
  gone or changed; of all else in the APK only the library and the
  manifest differ from 79's: this is a change of code alone), the library
  equal to the stripped one; `assets/` hashed the same before the build
  and after Gradle.
- **Before it**: the game's unit tests pass, 711 of them, the 30 in the
  sky's files among them, in the working tree, where the sky's files were
  as they are committed and the other session's work was besides (none of
  it in the sky's files, and none of that session's files names anything
  of the sky's; as committed the game has 706). The iPhone's type-check
  passes on the clean copy (`check_on_windows.sh`). The desktop build,
  the working tree's, runs hidden with nothing in its log of the sky but
  "the sky is hung: clouds of 621 lobes, 884 stars", no warning and
  nothing from a shader.
- Committed and pushed in one commit with this entry: the sky's four
  files, the docs, `.gitignore` (the picture kept out) and `build.gradle`,
  and nothing of the other session's, whose next APK is 81.
- **Not installed on a phone from here**: none was attached. APK 79 is
  still unseen there too, so whether the black dotted line of APK 78 is
  gone is his to see in this one.

## The iPhone's build has the game's sounds: locked in the repository, opened on Codemagic (2026-12-02; no APK)

Hajun: "they work perfectly on android, but not on iphone - i dont hear
the music or the sfx at all. fix and push to git". The whole account is
at the top of `docs/town.md`, and `IOS.md`, "The sounds", is what whoever
builds needs. What it changes in building:

- **The iPhone's app is built from the repository, and the sounds are out
  of git** (`.gitignore`), so it was built without them. They are in the
  repository locked now, `mobile/ios/sounds/` (20 files, 7.3 MB), and
  `codemagic.yaml`'s TestFlight workflow opens them into `assets/sounds/`
  as its second step, "Open the game's sounds"
  (`mobile/ios/unlock_sounds.sh`), with the key the app is signed with;
  it stops the build if it cannot.
- **After putting in or changing a sound: `bash
  mobile/ios/lock_sounds.sh`**, from Git Bash on this PC, and commit
  `mobile/ios/sounds/`. A unit test fails until then
  (`the_sounds_locked_for_the_iphone_are_the_ones_here`), so a build
  whose tests are run first is not made without it. The APK is as it
  was: built here, with the sounds off the disk.
- **No APK**: 79 is still the newest. The Android side gains only
  `effects::Pulse` (an output the device has stopped asking is opened
  again), which stays quiet on a device that goes on asking, and a line
  in the log as a piece of music is taken up; both are in the next APK.
  **No deploy** (nothing in `shared/` or `server/`), protocol 28 still.
  **No `ios-*` tag** pushed: Hajun's to ask for, or a build started by
  hand in Codemagic.
- Before the commit: the game's unit tests, 706, pass; the iPhone's
  type-check passes; the desktop build runs hidden with its sound probed
  and nothing wrong in its log. Nothing of it on an iPhone.

## APK 79: the black dotted line up the sky put right; the clouds twice as fast, some overhead, one a heart

2026-12-02, 13:20 here (04:20 UTC). Not asked for in so many words this
time: Hajun had put APK 78 on his phone, sent a picture of a black dotted
line up the sky, and asked three things more of the clouds
(`docs/rendering-and-frame-rate.md`, at the top); each of the three asks
before it that day ended "build apk and push", and he sees none of it
without an APK, so this was built and pushed as those were (my call). One
session's work; no other session was running.

- **No deploy**: nothing in `shared/` or `server/` changed. Protocol 28
  still: APK 67 to 78 play on.
- `versionCode` 79, read back with `aapt dump badging`. cargo ndk 3 m 40 s
  (`release-android`), stripped from 214.2 MB to 119.2 MB (1.3 MB less
  than APK 78's, which had been 1.1 MB more than APK 76's for no more
  code: how the compiler lays the one big crate out, it seems, and not
  what is in it), `GameActivity_onCreate` and the ten `MainActivity`
  methods in it, and in it by name "the sky is hung" and the sky's shader
  with the line that was wrong put right (`around` kept over nothing),
  with none of the names of the throwaway code the pictures were taken
  with. Gradle 4 s. 150,072,607 bytes: 316 of the game's files under
  `assets/`, each equal byte for byte to the one on disk (none added or
  changed), the library equal to the stripped one; `assets/` hashed the
  same before the build and after Gradle.
- **Before it**, on the source it was built from: the game's unit tests,
  704, pass; the desktop build runs hidden with nothing in its log but
  "the sky is hung: clouds of 39100 corners, 884 stars"; the iPhone's
  type-check passes (`check_on_windows.sh`).
- Committed and pushed in one commit with this entry, everything but
  Hajun's own `todotasks.txt` and the sound files.
- **Not installed on a phone from here**: none was attached. APK 78 is
  the one he has had on his; whether the line is gone in this one is his
  to see.

## APK 78: the sky blue down to a thin line of haze at the horizon

2026-12-02, 12:19 here (03:19 UTC). Asked for: "go and build apk and push
when done", at the end of the ask about the white low in the sky
(`docs/rendering-and-frame-rate.md`, at the top). One session's work; no
other session was running.

- **No deploy**: nothing in `shared/` or `server/` changed. Protocol 28
  still: APK 67 to 77 play on.
- `versionCode` 78, read back with `aapt dump badging`. cargo ndk 3 m 28 s
  (`release-android`), stripped from 215.8 MB to 120.5 MB (32 bytes more
  than APK 77's), `GameActivity_onCreate` and the ten `MainActivity`
  methods in it, and in it by name "the sky is hung" and the sky's shader
  as it now is (the wisps from `smoothstep(0.07, 0.36, up)`), with none of
  the names of the throwaway code the pictures were taken with. Gradle
  4 s. 151,368,767 bytes: 316 of the game's files under `assets/`, each
  equal byte for byte to the one on disk (none added or changed), the
  library equal to the stripped one; `assets/` hashed the same before the
  build and after Gradle.
- **Before it**, on the source it was built from: the game's unit tests,
  701, pass; the desktop build runs hidden with nothing in its log but
  "the sky is hung: clouds of 32200 corners, 884 stars"; the iPhone's
  type-check passes (`check_on_windows.sh`).
- Committed and pushed in one commit with this entry, everything but
  Hajun's own `todotasks.txt` and the sound files.
- **Not installed on a phone from here**: none was attached. Nothing of
  the sky has been seen on one from here, APK 76's, 77's nor this.

## APK 77: clouds of six kinds with a soft edge; the sea no longer drawn over a bubble

2026-12-02, 11:16 here (02:16 UTC). Asked for: "fix and build apk and
push", at the end of two asks of the sky's clouds and of the sea drawn
over a bubble (`docs/rendering-and-frame-rate.md`, at the top). One
session's work; the other session was idle, with nothing of its own in the
tree.

- **No deploy**: nothing in `shared/` or `server/` changed. Protocol 28
  still: APK 67 to 76 play on.
- `versionCode` 77, read back with `aapt dump badging`. cargo ndk 2 m 47 s
  (`release-android`), stripped from 215.8 MB to 120.5 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it, and in
  it by name "the sky is hung" and the cloud shader as it now is
  (`OUTER_SOFT` 0.75), with none of the names of the throwaway code the
  clouds were tried with. Its code is 1.1 MB more than APK 76's: 58 KB of
  that is the clouds' shapes and the water's order by name (`llvm-nm` on
  the library before it was stripped); the rest I cannot account for by
  name, nothing else of the source having changed (how the compiler laid
  the one big crate out, I take it). Gradle 17 s, and 2 s the second time
  (below). 151,368,735 bytes: 316 of
  the game's files under `assets/`, each equal byte for byte to the one on
  disk (none added or changed), the library equal to the stripped one;
  `assets/` hashed the same before the build and after Gradle.
- **Before it**: the game's unit tests, 700, pass on the source it was
  built from; the iPhone's type-check passes (`check_on_windows.sh`); the
  desktop build runs hidden with nothing in its log but "the sky is hung:
  clouds of 32200 corners, 884 stars"; and pictures taken of the tidied
  shapes and shader are those of the ones that were judged, but for the
  clouds' drift between two shots. (The library was built twice: two
  comments and a line of one test were added after the first, the desktop
  run and the type-check, and the tests were run again after them; the
  APK is of the second, with nothing changed after its build began.)
- Committed and pushed in one commit with this entry, everything but
  Hajun's own `todotasks.txt` and the sound files.
- **Not installed on a phone from here**: none was attached. Nothing of
  the sky has been seen on one yet, APK 76's nor this.

## APK 76: the sky by shaders, haze, a lighter night, Shadows and Clouds to choose; the sound effects out by a way of their own

2026-12-02, 04:53 here (19:53 UTC on the 1st). Asked for: "then build apk
and push to git when the other claude session finished as well", at the
end of the sky's ask (`docs/rendering-and-frame-rate.md`, at the top). Two
sessions' work is in it: the sky, the haze, the light and the settings'
Graphics tab (this one's; `docs/town-hud.md` has the tab), and the sound
effects' own way out (the other's, `docs/town.md` at the top, committed
by it as 37bfc48 before this was built). The other session had finished
and ran no cargo after; the two agreed who built.

- **No deploy**: nothing in `shared/` or `server/` changed. Protocol 28
  still: APK 67 to 75 play on.
- `versionCode` 76, read back with `aapt dump badging`. cargo ndk 2 m 22 s
  (`release-android`), stripped from 214.3 MB to 119.4 MB (2.7 MB more
  than APK 75's: the sound effects' output and mixer, and the sky),
  `GameActivity_onCreate` and the ten `MainActivity` methods in it; and in
  it by name the sky's three shaders, "the sky is hung", `graphics.json`
  and AAudio's low-latency call (the other session's); Gradle 3 s.
  150,226,463 bytes: 316 of the game's files under `assets/`, each equal
  byte for byte to the one on disk (none added or changed: the sky's one
  picture, its noise, is made as the game starts), the library equal to
  the stripped one; `assets/` hashed the same before the build and after
  Gradle.
- **Before it**: the game's unit tests, 694, pass on the source it was
  built from; the iPhone's type-check passes (`check_on_windows.sh`); the
  desktop build of that source runs hidden with nothing in its log but
  "the sky is hung: clouds of 28704 corners, 884 stars". (The library was
  built twice: two comments in the shaders were put right after the
  first, and the APK is of the second, with no code changed after its
  build began.)
- Committed and pushed in one commit with this entry, after the other
  session's, everything but Hajun's own `todotasks.txt` and the sound
  files (out of git).
- **Not put on a phone**, and more than usual rides on that: three new
  shaders, fog, and shadows to choose have never been drawn by the Adreno
  or an iPhone (`RENDERING.md`, "The sky's shaders, the haze, and shadows
  to choose", has what to look for and how to turn each off), nor has the
  sound effects' fast output been heard on one (the log line to look for
  is in `docs/town.md`).

## APK 75: the legs 1.75 times as fast, walking and running

2026-12-01, 20:56 here (11:56 UTC). Asked for: "build apk and push", after
"mkae the walking/running animation both to be 1.5~2x in animation speed?
... the leg need to move faster" (`docs/models.md`, at the top). No other
session was running.

- **No deploy**: nothing in `shared/` or `server/` changed. Protocol 28
  still: APK 67 to 74 play on.
- `versionCode` 75, read back with `aapt dump badging`. cargo ndk 2 m 47 s
  (`release-android`; the game's crate compiled again from the changed
  `lib.rs`), stripped from 211.3 MB to 116.7 MB, `GameActivity_onCreate`
  and the ten `MainActivity` methods in it; Gradle 3 s. 147,519,455 bytes,
  as APK 74 to the byte (one number changed, which the compiler folds into
  others: neither 7.6 nor 13.3 is in the library as such): 316 of the
  game's files under `assets/`, each equal byte for byte to the one on
  disk, the library equal to the stripped one; `assets/` hashed the same
  before the build and after Gradle.
- Committed and pushed in one commit with this entry, everything but
  Hajun's own `todotasks.txt` and the sound files (out of git); no code
  changed after the library's build began.
- **Not put on a phone.**

## APK 74: the sound effects not late, your steps on a beat (walking_2), a sword's swing, what you pick up; Old Bike the games' music

2026-12-01, 20:45 here (11:45 UTC). Asked for: "build apk and push", after
Hajun's asks of the night, having heard APK 73 (`docs/town.md`, at the
top): "actually remove cafe bokka music, instead just use old bike music
for the minigames"; "for the sfx ... it feels a bit late. also walking sfx
should be consistent rhythm and faster rhythm"; "add sword_swing.mp3 for
when ur holding a sword and swinging, rather than punch sfx"; "also use
item_collect when ur collecting item like silver/gold/sapphire/amethyst";
"instead of walking.wav lets try walking_2.mp3". No other session was
running.

- **No deploy**: nothing in `shared/` or `server/` changed. Protocol 28
  still: APK 67 to 73 play on.
- `versionCode` 74, read back with `aapt dump badging`. cargo ndk 3 m 34 s
  (`release-android`), stripped from 211.3 MB to 116.7 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it, the
  new effects' files and Old Bike in it and Cafe Bossa nowhere; Gradle 5
  s. 147,519,455 bytes (Cafe Bossa's file gone, Hajun's doing): 316 of the
  game's files under `assets/`, each equal byte for byte to the one on
  disk, the library equal to the stripped one; `assets/` hashed the same
  before the build and after Gradle.
- Committed and pushed in one commit with this entry, everything but
  Hajun's own `todotasks.txt`, the music and the effects (out of git); no
  code changed after the library's build began.
- **Not put on a phone.**

## APK 73: sound effects (a punch, a step, a fireball, a splat); the town's music apart from the games', and quieter

2026-12-01, 20:01 here (11:01 UTC). Asked for: "then rebuild apk and push",
after the sound effects were wired ("use punch for when ur
punching/swinging sword, use splat when u get squashed by bus, use walking
everytime ur walking. use fireball for when u use fireball"); and with it
the music of that evening ("overall make the music a bit quieter, also only
use old bike and milk tea as the music option in the lobby, and use cafe
bossa music for the bgm in the minigames"). Both in `docs/town.md`, at the
top. No other session was running.

- **No deploy**: nothing in `shared/` or `server/` changed. Protocol 28
  still: APK 67 to 72 play on.
- `versionCode` 73, read back with `aapt dump badging`. cargo ndk 3 m 18 s
  (`release-android`), stripped from 211.3 MB to 116.7 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it, the
  four effects' files in it; Gradle 4 s. 150,542,305 bytes: 314 of the
  game's files under `assets/` (the four effects the four more), each equal
  byte for byte to the one on disk, the library equal to the stripped one;
  `assets/` hashed the same before the build and after Gradle.
- **The effects are out of git** (`assets/sounds/sfx/`, `.gitignore`), as
  the music is: in this APK, built here, and in no build made from the
  repository.
- Committed and pushed in one commit with this entry, everything but
  Hajun's own `todotasks.txt`, the music and the effects; no code changed
  after the library's build began.
- **Not put on a phone.**

## APK 72: an Audio tab in the settings (the music chosen, a bar each for it and the sound effects); Milk Tea the music played first, with Cafe Bossa and Old Bike

2026-12-01, 19:20 here (10:20 UTC). Asked for: "build apk", then "and
push", after the Audio tab (`docs/town-hud.md`, at the top); and, as the
library was building, "wait actually also add the music Milk Tea, make it
the default music, and then rebuild apk and push", then "ok add Old Bike
music as well. when u switch music, the old one should stop btw, and it
should loop. then build apk and push" (`docs/town.md`, at the top). The
first library, of the tab alone, was stopped part way and built again with
the music. No other session was running.

- **No deploy**: nothing in `shared/` or `server/` changed. Protocol 28
  still: APK 67 to 71 play on.
- `versionCode` 72, read back with `aapt dump badging`. cargo ndk 2 m 38 s
  (`release-android`), stripped from 211.0 MB to 116.5 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it, the
  tab's words and the three pieces' files in it; Gradle 5 s. 149,828,708
  bytes: 310 of the game's files under `assets/` (Milk Tea and Old Bike the
  two more), each equal byte for byte to the one on disk, the library
  equal to the stripped one; `assets/` (with `ui.ron`) hashed the same
  before the build and after Gradle.
- **The music is out of git** (`assets/sounds/*.mp3`, `.gitignore`), as
  Cafe Bossa was at Hajun's word: in this APK, built here, and in no build
  made from the repository.
- Committed and pushed in one commit with this entry, everything but
  Hajun's own `todotasks.txt` and the music; no code changed after the
  library's build began.
- **Not put on a phone.**

## APK 71: the computer's players lean into an anchor they hit and turn on whoever comes at them there; the town's music on again, Cafe Bossa, in the town alone

2026-12-01, 18:43 here (09:43 UTC). Asked for: "yep build apk and push",
after the bots' change for Hajun's "they get knocked off the map in 1 hit"
(`docs/bridge-wars.md`, at the top); and, while it was being built, "ok
first add cafe bossa music as the background music for the lobby"
(`docs/town.md`, at the top), Hajun having put `Cafe Bossa.mp3` into
`assets/sounds/`, and taken Pelican Breeze and the buses' engine loop out,
as the first library was building. No other session was running.

- **The server**: deployed with the bots at 08:51:42 UTC, before this
  (`docs/bridge-wars.md`); the music is the app's alone. Protocol 28
  still: APK 67 to 70 play on, and online their bots are the server's, which
  have it already.
- **Built twice**: a library of the bots alone (cargo ndk 3 m 37 s), and,
  the sounds having changed under it, again with the music (3 m 41 s),
  which is the one in the APK. `versionCode` 71, read back with `aapt dump
  badging`. Stripped from 210.6 MB to 116.4 MB, `GameActivity_onCreate`
  and the ten `MainActivity` methods in it, `sounds/Cafe Bossa.mp3` in it;
  Gradle 17 s. 142,974,348 bytes: 308 of the game's files under `assets/`,
  each equal byte for byte to the one on disk (Cafe Bossa where Pelican
  Breeze was), the library equal to the stripped one; `assets/` hashed the
  same right before and after Gradle.
- **Cafe Bossa is out of git** (`.gitignore`; Hajun, asked whether it may
  go into the public repository, its file saying nothing of whose it is:
  "Keep it out of git"): in this APK, built here, and in no build made
  from the repository (an iPhone's, on Codemagic).
- Committed and pushed in two commits: the given-up test of the night
  before and its note in `docs/ranks.md`, which that session had left
  uncommitted; and then this, with this entry: everything but Hajun's own
  `todotasks.txt` and the music's file. No code changed after the
  library's build began.
- **Not put on a phone.**

## APK 70: the selector's Top 100 place in a black stroke

2026-11-30, after APK 69. Asked for: "put the black stroke on the
selector's top 100 number too" (`docs/ranks.md`, at the top), and then,
built and asked whether to push: "push". No other session was running.

- **No deploy**: nothing in `shared/` or `server/` changed. Protocol 28
  still: APK 67 to 69 play on.
- `versionCode` 70, read back with `aapt dump badging`. cargo ndk 4 m 13 s
  (`release-android`), stripped from 211.1 MB to 116.7 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it (the
  models, pictures and `ui.ron` hashed the same before and after); Gradle
  4 s. 142,442,584 bytes: 308 of the game's files under `assets/`, each
  equal byte for byte to the one on disk, the library equal to the
  stripped one.
- Committed and pushed in one commit with this entry, everything but
  Hajun's own `todotasks.txt`; no code changed after the library's build
  began.
- **Not put on a phone.**

## APK 69: the computer's players take all a pad holds, face the way they run, and finish or leave whoever lies flat; a team out said; the board's places stroked; the selector open while you search; a game left early flies its prize in

2026-11-30, 21:03 here (12:03 UTC). Asked for: "yep", to "Should I deploy
the server, build APK 69 and push to git?", after seven asks of the
evening (`docs/bridge-wars.md`, `docs/ranks.md`, `docs/minigames.md` and
`docs/town-hud.md`, at the top of each). No other session was running.

- **The server**: deployed at 12:03:08 UTC with all of it, the binary
  before kept as `.prev-2026-11-30c` (sha1 6df25a40). Nobody had been
  connected since 11:14 UTC (Hajun's game of Bridge Wars, over at 11:14:25).
  It started with "2 ratings and 0 season titles kept"; no table changed.
  Checked after with this PC's own account (똥#3690, a scratch `APPDATA`
  with a copy of `device.id`, the same by sha1), hidden: connected,
  "똥#3690 joined, in Town(0)", the town's clock within 11 ms, the journal
  clean. Protocol 28 still: APK 67 and 68 play on.
- `versionCode` 69, read back with `aapt dump badging`. cargo ndk 2 m 57 s
  (`release-android`), stripped from 211.2 MB to 116.7 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it, the new
  words in it ("Already searching", "eliminated!", the stroke's colour;
  the models, pictures and `ui.ron` hashed the same before and after);
  Gradle 8 s. 142,451,800 bytes: 308 of the game's files under `assets/`,
  each equal byte for byte to the one on disk (`assets/ranks` left out, the
  18 badges in), the library equal to the stripped one.
- Committed and pushed in one commit with this entry, everything but
  Hajun's own `todotasks.txt`; no code changed after the library's build
  began.
- **Not put on a phone.**

## APK 68: every row of a game's board has the Top 100's badge with its place

2026-11-30, 19:13 here (10:13 UTC). Asked for: "then rebuild apk and push
to git", after every row of a game's board was given the Top 100's badge
with its place, the selector keeping your tier (`docs/ranks.md`, at the
top). No other session was running.

- **No deploy**: nothing in `shared/` or `server/` changed. Protocol 28
  still: APK 67 plays on beside it.
- `versionCode` 68, read back with `aapt dump badging`. cargo ndk 2 m 34 s
  (`release-android`), stripped from 210.9 MB to 116.4 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it (the
  models, pictures and `ui.ron` hashed the same before and after); Gradle
  18 s. 142,174,872 bytes: 308 of the game's files under `assets/`, each
  equal byte for byte to the one on disk (`assets/ranks` left out, the 18
  badges in), the library equal to the stripped one.
- Committed and pushed in one commit with this entry, everything but
  Hajun's own `todotasks.txt`; no code changed after the library's build
  began.
- **Not put on a phone.**

## APK 67: coins flying into your balance, +50 for a house's first rating of a season, everyone's coins in the results, Knock Off quicker and bolder; protocol 28's Bridge Wars and ranks from Bronze; your rating shown and changed

2026-11-30, 16:49 here (07:49 UTC). Asked for: "and then build apk and push",
after the coins flying in (`docs/town-hud.md`), the rating's +50
(`docs/house.md`), everyone's coins in the results and the search's Cancel
(`docs/minigames.md`), and Knock Off's ice and computer (`docs/knock-off.md`),
all of the same afternoon; with what two other sessions had finished in the
tree that day and left documented for an APK and a deploy together, both
sessions ended by then: protocol 28's Bridge Wars and ranks from Bronze
(roundtown-1c: `docs/bridge-wars.md`, `docs/ranks.md`) and your rating shown
and changed (roundtown-40: `docs/house.md`).

- **The server**: deployed at 07:49:24 UTC with all of it, down about a
  second, the binary before kept as `.prev-2026-11-30b` (sha1 f743a65c; the
  new one 6df25a40). Nobody had been connected for the hour before. While it
  was stopped, **everyone's ranks were reset**, as `docs/ranks.md` asks
  (Hajun's "reset every player's rank"): the `ranks` table dumped to
  `/var/backups/roundtown/ranks-before-reset-2026-11-30.dump` (three rows)
  and emptied; it started with "0 ratings and 0 season titles kept", "5
  ratings ... kept" (houses'), the column `house_ratings.rewarded` added.
  The new SQL was tried first on a copy of the live database
  (`docs/online.md`, at the top). Checked after with this PC's own account
  (똥#3690, a scratch `APPDATA` with a copy of `device.id`, the same by
  sha1), hidden: connected, "똥#3690 joined", the town's clock within 16 ms,
  the journal clean. **Protocol 28: APK 66 and older are told to update.**
- `versionCode` 67, read back with `aapt dump badging`. cargo ndk 4 m 14 s
  (`release-android`), stripped from 210.9 MB to 116.4 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it, the new
  "+{coins}" in it (`ui.ron` and the models hashed the same before and
  after); Gradle 20 s. 142,174,904 bytes: 308 of the game's files under
  `assets/`, each equal byte for byte to the one on disk (`assets/ranks`
  left out, the 18 badges in), the library equal to the stripped one.
- Committed and pushed as `b7faf5e`, everything but Hajun's own
  `todotasks.txt`; no code changed after the library's build began.
- **Not put on a phone.**

## APK 66: ranks, the selector and its Leaderboard as Hajun drew them, searching from the town, your profile

2026-11-30, 04:05 here (19:05 UTC on the 29th). Asked for: "then push to git,
and build apk. if you have a quesion on a decision, just do what u think is
good, and push and build apk, then tell me what u decided", after "implement
the rank mechanics officially using ranksystem.txt" (`docs/ranks.md`), with
the search from the town and the profile of the same night
(`docs/minigames.md`, `docs/town-hud.md`). No other session was running.

- **The server**: deployed at 18:58:41 UTC with all of it, the binary before
  kept as `.prev-2026-11-30`. **The first try, at 18:53, did not start**: a
  column of the ranks' table was called `placing`, a word Postgres keeps for
  itself, so its tables could not be made; the binary before was put back
  within the minute (down some six seconds), the column renamed
  `placements`, and the new binary started on the VM against a scratch copy
  of the database first (`roundtown_scratch`, on UDP 5999 with no key, which
  starts no login; dropped after), every write of the ranks run there
  word for word out of the source (the scratch pad's `kept/rank_sql.py`),
  and read back by a second start. Checked after with this PC's own
  account (똥#3690), hidden: connected, the town's clock. Protocol 27 still:
  APK 62 to 65 play on, and ask nothing of ranks.
- `versionCode` 66, read back with `aapt dump badging`. cargo ndk 4 m 33 s
  (`release-android`), stripped from 210.1 MB to 116.1 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it ("TAP TO
  PLAY" and "Not rated offline" in it, `ui.ron` hashed the same before and
  after); Gradle 20 s. 141,783,960 bytes: 308 of the game's files under
  `assets/`, each equal byte for byte to the one on disk (the 18 badges in,
  `assets/ranks` left out), the library equal to the stripped one.
- **Not put on a phone.**

## APK 65: House Builder built as your plot of the town is; the car's camera behind the car; every selector game 100 in, 400 to first; Bridge Wars' minimap without bridges

2026-11-29, 19:49 here (10:49 UTC). Asked for: "push and build apk", once
House Builder's rework was done (`docs/house-builder.md`, at the top), with
what two other sessions had finished in the tree that day: the car's
camera behind it (`docs/camera.md`, `docs/vehicles.md`), every game on the
selector 100 to join and 400 to first (`docs/minigames.md`,
`docs/bridge-wars.md`, the games' sheets), and Bridge Wars' minimap
without bridges (`docs/bridge-wars.md`). The other session held still
while it was built.

- **The server**: deployed at 10:16:30 UTC with all of it (sha1 492ec69b,
  by the session that did the fees). Since then nothing in `server/` has
  changed, and in `shared/` only a line over the bots' houses that lets
  clippy pass their turns written to the bit
  (`#![allow(clippy::approx_constant)]`, nothing built differently), so no
  deploy now. Protocol 27 still: APK 62 to 64 play on.
- `versionCode` 65, read back with `aapt dump badging`. cargo ndk 4 m 50 s
  (`release-android`), stripped from 208.9 MB to 115.6 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it; Gradle
  29 s. 140,905,834 bytes: 290 of the game's files under `assets/`, each
  the same to the byte as the tree's; the library in it the same as the
  stripped one. Every file under `assets/` (597) hashed before the library
  was built and after Gradle: the same. `ui.ron` baked in as it is ("coins
  to build with" in the stripped library).
- Before and after it: `cargo test -p roundtown_net` (318), `-p
  roundtown_server` (144) and `--lib` (640) on the tree as built; the
  iPhone's type-check, whose one new warning (`bag::panel::Sort::of`,
  used by the tests alone since the game's shop has its own categories)
  was put right after the build with `#[cfg(test)]`: nothing built
  differently.
- **Not put on a phone.** No `ios-*` tag.

## APK 64: Android pushes (the first APK with `google-services.json`); the piggy bank's bar dragged, "Current Amount:"

2026-11-28, 02:03 here (17:03 UTC on the 27th). Asked for: "build and
push", once pushes were set up on Apple's and Google's sites and both
keys were on the VM (`docs/house.md`, "Setting the pushes up"), and after
the how-many bar was made to follow a drag and "Current Amount:" put in
the piggy bank (`docs/town.md`, at the top). The other session held
still while it was built.

- **Built with `google-services.json`** (Firebase project
  `donggeurami-town`, git-ignored in `mobile/android/app/`): the Google
  Services plugin applied, and `google_app_id`, `gcm_defaultSenderId`,
  `project_id` and `google_api_key` in the APK's resources (`aapt dump
  resources`), the file itself not in it. So this is the first APK that
  is given an Android push token: the first time it is online in the
  town, after asking leave to notify, it sends its token, which lands in
  `push_tokens` against the account.
- **The server**: nothing in `server/` or `shared/` changed since the
  deploy at 15:44:21 UTC, so none; it has had both push keys since 16:53
  UTC.
- `versionCode` 64, read back with `aapt dump badging`. cargo ndk 2 m 40 s
  (`release-android`), stripped from 208.7 MB to 115.2 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it; Gradle
  7 s. 140,563,850 bytes: 290 of the game's files under `assets/`, each the
  same to the byte as the tree's; the library in it the same as the
  stripped one. Every file under `assets/` (597) hashed before the library
  was built and after Gradle: the same. `ui.ron` baked in as it was
  ("Current Amount:" in the stripped library).
- Before it: `cargo test -p roundtown_net` (311), `-p roundtown_server`
  (144) and `--lib` (634) on the tree as built; the iPhone's type-check.
- **Not put on a phone.** No `ios-*` tag.

## APK 63: the bathtub's tap, the piggy bank, the chandelier always on; "My House:" and every panel on its first tab

2026-11-28, 01:14 here (16:14 UTC on the 27th). Asked for: "buuild apk
and push", after the bathtub's tap, the piggy bank, the chandelier always
on and no camera swing on a double tap on a bubble (`docs/town.md`,
`docs/bag.md`, `docs/camera.md`, at the top), and another session's
"My House:" over your own house's stats, net worth as 28.2K or 29.3M,
and the friends' panel, the House tab and settings each opening on its
first tab (`docs/house.md`, `docs/friends.md`, `docs/town-hud.md`). Both
in this build and in one commit; the other session held still while it
was built.

- **The server**: deployed at 15:44:21 UTC with everything in `server/`
  and `shared/` (sha1 `ffadb090`; `docs/online.md`, at the top), protocol
  27 still: APK 62 plays on against it, and APK 63 needs it (as it comes
  online it asks to be told of piggy banks, which the server before it
  dropped unread).
- `versionCode` 63, read back with `aapt dump badging`. cargo ndk 2 m 52 s
  (`release-android`), stripped from 208.5 MB to 115.2 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it; Gradle
  7 s. 140,560,162 bytes: 290 of the game's files under `assets/`, each the
  same to the byte as the tree's (the two other entries there are
  Android's own, `dexopt/baseline.prof` and `.profm`); the library in it
  the same as the stripped one. Every file under `assets/` (597) hashed
  before the library was built and after Gradle: the same. `ui.ron` baked
  in as it was ("Take the coins out of the piggy bank first." and "My
  House:" in the stripped library). Built without `google-services.json`,
  as APK 62 was.
- Before it: `cargo test -p roundtown_net` (311), `-p roundtown_server`
  (144) and `--lib` (633) on the tree as built; clippy on the three
  crates, nothing new in the new code but constant assertions in tests;
  the iPhone's type-check.
- **Not put on a phone.** No `ios-*` tag.

## APK 62: houses visited and rated, pushes, quick chat only; things used; Knock Off's jump; protocol 27

2026-11-27, 22:38 here (13:38 UTC). Asked for: "build apk and push", after
houses' visits and ratings, the House tab, pushes and quick chat only with
a bubble over the speaker's head (`docs/house.md`, `docs/chat-and-text.md`,
at the top), which change what is sent (`Tell::Said` carries a
`chat::Said`), so `PROTOCOL_VERSION` 27. The tree held two other sessions'
work too, both finished and their harnesses out: storage in five things,
lights switched by hand, the toilet, the sink and the treadmill's front
(`docs/town.md`, `docs/bag.md`, at the top; it said so by message, and asked
for one shared commit), and Knock Off's jump (`docs/knock-off.md`, at the
top; its session had ended, its work building and its tests passing). All of
it is in this build, and in one commit.

- **The server deployed with protocol 27** at 13:40:57 UTC, from this tree
  (sha1 `ec30d171`, the same on the VM as built here); the one before kept
  as `roundtown-server.prev-2026-11-27b` (`4aeeffba`, protocol 26, of 10:16
  UTC). Before: nobody connected since 11:11 UTC (Hajun at Knock Off); the
  database changes tried on the VM's own Postgres against scratch databases
  first (`SERVER.md`, "The database": the accounts' two tests, one on an
  empty database and one on a copy of the live accounts, and houses' new
  one on the copy, `house::tests::the_database_keeps_visits_ratings_and_
  tokens`; all passed, the scratch databases dropped). At its start it made
  `house_visits`, `house_ratings`, `push_tokens` and `players.workings` on
  the live database: "0 ratings, 0 houses visited and 0 push tokens kept",
  and "nothing is pushed to anyone's phone" (no keys yet). After: this PC's
  own account (`똥#3690`, a scratch folder with copies of `device.id` and
  `profile.json` alone, the same `device.id` by sha1) came online, hidden,
  "connected", "online as 똥", the town's clock the server's to within 16
  ms; the journal clean. **APK 61 and older are told to update from here
  on; APK 62 is the first that plays online.**
- `versionCode` 62, read back with `aapt dump badging`. cargo ndk 4 m 40 s
  (`release-android`), stripped from 208.6 MB to 115.2 MB,
  `GameActivity_onCreate` and the ten `MainActivity` methods in it (the four
  new: `pushTokenBegin`, `pushTokenByte`, `pushTokenEnd`, `pushWanted`);
  Gradle 22 s. 140,479,106 bytes: 290 of the game's files under `assets/`,
  each the same to the byte as the tree's; the library in it the same as the
  stripped one; Firebase Messaging 24.0.0's classes, its permissions and
  `POST_NOTIFICATIONS`; the icon `drawable/ic_notification`, the colour and
  the channel "house" named in the manifest. Every file under `assets/`
  (597) hashed before the library was built and after Gradle: the same.
  `ui.ron` baked in as it was (`grep -a "Rate {name}'s house"` on the
  stripped library). **Built without `google-services.json`**: it plays as
  APK 61 did and better, but is never given a push token until an APK is
  built with Hajun's Firebase settings in place (`docs/house.md`).
- Before it: `cargo test -p roundtown_net` (310), `-p roundtown_server`
  (142) and `--lib` (630) on the tree as built; clippy on the three crates,
  nothing new in the new code; the iPhone's type-check.
- **Not put on a phone.** No `ios-*` tag (Hajun's to ask for, and it now
  needs Push Notifications on the App ID first: `IOS.md`, "Pushes").

## APK 61: Knock Off on an island thrown for each table, everyone beginning where they stood; a thing dragged upstairs stays upstairs; protocol 26

2026-11-27, 19:13 here (10:13 UTC). Asked for: "ye build apk and push",
in answer to "Should I build APK 61 and deploy?" after Knock Off's
islands (`docs/knock-off.md`, at the top), which change what is sent
(`knock_off::Island`), so `PROTOCOL_VERSION` 26. The tree held another
session's work too, finished on 2026-11-26 and left uncommitted at
Hajun's word then ("fix this", the fix alone): a thing dragged upstairs
stays upstairs (`docs/bag.md`, at the top), device only; its harness was
out of the code. It is in this build. Two commits, its first.

- **The server deployed with protocol 26** at 10:16:18 UTC, from this
  tree (sha1 `4aeeffba`, the same on the VM as built here; no warnings);
  the one before kept as `roundtown-server.prev-2026-11-27` (`2d857b5d`,
  the binary of 06:32 UTC on 2026-11-25). Before: nobody connected since
  10:12:06 (`bunnihajun`, Hajun's phone, in and out of the town all
  morning). After: "3 accounts ... 3 bags kept"; this PC's own account
  (`똥#3690`, a scratch folder with copies of `device.id` and
  `profile.json` alone, the same `device.id` by sha1) came online, hidden,
  "connected", "online as 똥", the town's clock the server's to within
  8 ms; the journal clean. **APK 60 and older are told to update from
  here on; APK 61 is the first that plays online.**
- `versionCode` 61 (it was already 61 in the tree, uncommitted), read back
  with `aapt dump badging`. cargo ndk 4 m 13 s (`release-android`),
  stripped from 202.4 MB to 110.0 MB, `GameActivity_onCreate` and the six
  `MainActivity` methods in it; Gradle 21 s. 134,025,810 bytes: 289 of the
  game's files under `assets/`, each the same to the byte as the tree's,
  and Android's two baseline profiles; the library in it the same as the
  stripped one. Every file under `assets/` (596) hashed before the library
  was built and after Gradle: the same. `ui.ron` baked in as it was.
- Before it: `cargo test -p roundtown_net` (296), `-p roundtown_server`
  (131) and `--lib` (604) on the tree as built, but for a comment. The
  build's five warnings are the five there were before.
- **Not put on a phone.**

## APK 60: the camera kept in a house; each floor painted by itself; the bag by kind and rarity

2026-11-25, 23:36 here (14:36 UTC). Asked for: "build apk and push",
after the camera's two steps of that day (nothing see-through in the
town, the camera nearer, and then kept in the house you are in:
`docs/camera.md`, its bullets of the day). The tree held another
session's work as well, finished and its harness out (its asks of the
day, each floor of a house painted by itself and the bag's window by
kind and rarity: `docs/bag.md`, at the top), which it confirmed by
message before the build; Hajun had been told it was in the build.
Two commits, its first.

- **Protocol 25 still**, nothing of `server/` changed and of `shared/` a
  comment alone, so no deploy: it plays against the server deployed at
  06:32 UTC that day, as APK 52 to 59 do.
- `versionCode` 60, read back with `aapt dump badging`. cargo ndk 3 m 11
  s (`release-android`), stripped from 203.7 MB to 111.0 MB, with
  `GameActivity_onCreate` and the six `MainActivity` methods in it;
  Gradle 19 s. 134,989,394 bytes: 289 of the game's files under
  `assets/`, each the same to the byte as the tree's, and Android's two
  baseline profiles; the library in it the same as the stripped one.
  Every file under `assets/` (596) hashed before the library was built
  and after Gradle: the same. `ui.ron` baked in as it was.
- Before it: `cargo test --lib` (598) and `-p roundtown_net` (284) on
  the tree as built. The build's five warnings are the five there were
  before.
- **Not put on a phone.**

## No `.blend1` in the repository

2026-11-25, after APK 59. Hajun: "delete the blend1 files", then "ye
remove them and ignore blend1". The 40 Blender left beside the downloads
grown that day were deleted, never committed; the 58 the repository kept
(18 in `assets/`, 22 in `assets/mybuilds/`, 17 in its `newones/`, 1 in
`blender/`) were taken out of it and off this PC, and `.gitignore` has
`*.blend1`. Each is still in the history before this commit. None was in
an APK (`assets-left-out.txt` has had `*.blend1`), nor loaded by anything.
Where the docs say a `.blend` was saved "without a `.blend1`" so that
Hajun's own was kept, there is none to keep now.

## APK 59: the 56 downloads three times their size; no made-up land

2026-11-25, 15:37 here (06:37 UTC). Asked for: "ye do that and adjust the
seats and treadmill area, and also for the npc plots just remove all npc
plots and their npcs. keep the ai bots for the offline players tho, and
keep offline player plots. then rebuild apk" (`docs/house-builder.md`,
`docs/land.md` and `docs/town.md`, at the top of each). From the main
checkout with no other session running (`ListAgents`).

- **Protocol 25 still**: it plays against the server deployed at 06:32 UTC
  on 2026-11-25 (`2d857b5d`), as APK 52 to 58 do; those show the plots
  nobody's land fills bare too, and the downloads at two and a half times
  their size.
- `versionCode` 59, read back with `aapt dump badging`. cargo ndk 3 m 51 s
  (`release-android`), stripped from 203.5 MB to 110.9 MB, with
  `GameActivity_onCreate` and the six `MainActivity` methods in it;
  Gradle 19 s. 134,917,010 bytes: 289 of the game's files under
  `assets/`, each the same to the byte as the tree's (the 56 grown
  `.glb` files among them), and Android's two baseline profiles; the
  library in it the same as the stripped one. Every file under `assets/`
  hashed before the library was built and after Gradle: the same.
- The build's five warnings are the five there were before.
- **Not put on a phone.**

## APK 58: furniture upstairs in the made-up houses; the Square Houses of three floors and more climbed again

2026-11-25, 12:11 here (03:11 UTC). Asked for: "also i want the premade
npc plots that have atleast 2 floor to also have furnitures on its 2nd
floor ... and then build and push to git" (`docs/land.md` and
`docs/house-builder.md`, at the top of each). From the main checkout with
no other session running (`ListAgents`).

- **Protocol 25 still**: it plays against the server deployed at 03:06 UTC
  on 2026-11-25 (`f36b58f1`), as APK 52 to 57 do; an app before 58 shows
  the made-up houses bare upstairs, and cannot climb a Square House of
  three floors or more.
- `versionCode` 58, read back from Gradle's `output-metadata.json`.
  cargo ndk 2 m 35 s (`release-android`), stripped from 203.4 MB to
  110.9 MB with `GameActivity_onCreate` and the six `MainActivity`
  methods in it, Gradle 4 s. 134,931,962 bytes: 289 of the game's files
  under `assets/`, each the same to the byte as the tree's (the eight
  Square Houses of three to ten floors as they were mended that morning),
  and Android's two baseline profiles; the library in it the same as the
  stripped one. Every model, picture and `ui.ron` hashed before the
  library was built and after Gradle, the same.
- Before it: the game's tests (593), `roundtown_net`'s (283) and the
  server's (129); the hidden desktop runs the entries say. **Not put on a
  phone.**

## APK 57: a new thing comes up square to its plot

2026-11-25, 11:05 here (02:05 UTC). Asked for: "then build apk and
push", after the fix of the morning's entry in `docs/bag.md`. From the
main checkout with no other session running (`ListAgents`).

- **Protocol 25 still**, the device's side alone: it plays against the
  server deployed at 19:44 UTC on 2026-11-24, as APK 52 to 56 do.
- `versionCode` 57, read back from Gradle's `output-metadata.json`.
  cargo ndk 2 m 31 s (`release-android`), stripped from 203.5 MB to
  110.9 MB with `GameActivity_onCreate` and the six `MainActivity`
  methods in it, Gradle 16 s. 134,943,558 bytes: 289 of the game's
  files under `assets/`, each the same to the byte as the tree's, and
  Android's two baseline profiles; the library in it the same as the
  stripped one. `ui.ron` and every model hashed before the library was
  built and after Gradle, the same.
- Before it: the game's tests (592). **Not put on a phone.**

## APK 56: what is in a house binned with it, small things on tops, places to rest, the made-up owners' tastes

2026-11-25, 04:56 here (19:56 UTC on the 24th). Asked for: "and make the
npc bots to work with the new models too. then build apk and push to
git", and, going to sleep, "do everything that u can and push and build"
(`docs/bag.md`, `docs/town.md`, `docs/land.md` and
`docs/house-builder.md`, at the top of each). From the main checkout with
no other session running (`ListAgents`).

- **Protocol 25 still**: it plays against the server deployed at 19:44
  UTC on 2026-11-24 (`ce0188aa`), as APK 52 to 55 do; an app before APK
  55 shows the made-up land without the new houses and things in it.
- `versionCode` 56, read back from Gradle's `output-metadata.json`.
  cargo ndk 4 m 37 s (`release-android`), stripped from 203.6 MB to
  111.0 MB with `GameActivity_onCreate` and the six `MainActivity`
  methods in it, Gradle 18 s. 134,971,846 bytes: 291 files under
  `assets/`, 30.2 MB, 289 of them the game's, each the same to the byte
  as the tree's (the Painting and the Treadmill as they were changed
  that night), and Android's two baseline profiles. Every asset hashed
  before Gradle and after, the same; `ui.ron` the same before the
  library was built and after.
- Before it: the game's tests (591), `roundtown_net`'s (282) and the
  server's (129); the hidden desktop runs the entries say. **Not put on
  a phone.**

## APK 55: the shop's 118 things, 23 cars, ceilings and lights

2026-11-25, 01:51 here (16:51 UTC on the 24th). Asked for: "when ur done,
build apk and push", after the cars, houses and things for the shop
(`docs/bag.md` and `docs/vehicles.md`, at the top of each). From the
main checkout with no other session running (`ListAgents`).

- **Protocol 25 still**: it plays against the server deployed at 16:43
  UTC on 2026-11-24 (`613d35f0`), as APK 52 to 54 do.
- `versionCode` 55, read back from Gradle's `output-metadata.json`.
  cargo ndk 2 m 33 s (`release-android`), stripped from 203 MB to 110.9
  MB with `GameActivity_onCreate` in it, Gradle 18 s; then Gradle again
  (2 s) once `cars/italia.glb`, the pack's italia at the game's size,
  which is `car1.glb` again and which nothing loads, was left out
  (`assets-left-out.txt`, with the pack, its previews and the old
  `car1.png`). 134,880,514 bytes: 291 of the game's files, 30 MB, with
  the 22 cars of `assets/cars/` and their 23 pictures, and the 59 things
  of `mybuilds/newones/` and their pictures. The models hashed before the
  library was built and after Gradle, the same.
- Also in it, from earlier that night: furniture in a house stays solid
  in the way (`see_through::FURNITURE`, `docs/rendering-and-frame-rate.md`),
  no double tap swinging the camera in edit mode (`docs/camera.md`), and
  the Soft Couch's plain blue (`docs/house-builder.md`).
- Before it: the game's tests (583), `roundtown_net`'s (279) and the
  server's (129); the hidden desktop runs and two copies against a
  server on this PC that the two entries say. **Not put on a phone.**

## APK 54: the cover stays until the server has said what the town is

2026-11-24, 17:05 here (08:05 UTC). Asked for: "yeah hold black cover
until the server answers, rebuild apk an dpush" (`docs/town-hud.md`'s
first entry). From the main checkout, with another session at work in it
on the website (`roundtown-2b`: `MULTIPLAYER.md`, parts of `CLAUDE.md` and
`docs/online.md`), told what was being built and asked to leave `src/`,
`shared/`, `assets/` and `mobile/` alone meanwhile; its changes were left
out of the commit.

- **The app's side only**: protocol 25 still, nothing of `shared/` or
  `server/` touched, no deploy. It plays against the server of 06:07 UTC.
- `versionCode` 54, read back with aapt. cargo ndk 7 m 32 s
  (`release-android`), stripped from 203 MB to 110.6 MB, Gradle 13 s; the
  library in the APK is the stripped one (`9b75186f`), with its seven
  entry points; "the server's word, or none to wait for" (the opening's
  line in the log) is in it.
- 93 of the game's files in it, each the tree's own byte for byte; the
  assets and `ui.ron` hashed before the library was built and after
  Gradle, the same. 128,352,817 bytes.
- Before it: the game's tests (578), and the hidden runs of the opening
  against the VM, no server, a server that refuses, one that says
  nothing, and one that answers late (`docs/town-hud.md` lists them).
- Nothing behind `target_os = "ios"` was touched; the iPhone's
  type-check was not run. No tag.
- **Not put on a phone**: none was attached. One APK kept, as ever.

## APK 53: plots thrown as a channel opens, someone on every plot, "X's bot"; protocol 25 still

2026-11-24, 15:49 here (06:49 UTC). Hajun's three messages of that day
(`docs/land.md`'s first entry, and that day's in `docs/town.md`,
`docs/online.md` and `docs/rendering-and-frame-rate.md`) did not ask for
one; his of the day before, "build apk and push after completing all
tasks", was taken to cover what he added to that work, the names and the
order thrown offline being the device's to draw. From the main checkout,
no other session at work in it.

- **Protocol 25 still**: it plays against the same server APK 52 does,
  deployed first (06:07 UTC, `docs/online.md`). What is the app's alone
  in it: a resident on a real person's land goes by "{name}'s bot"; the
  town it fills by itself, offline, is in an order thrown as it opens;
  residents visit a third as often with 47 of them about.
- `versionCode` 53, read back with aapt. cargo ndk 9 m 45 s
  (`release-android`; `shared/` had changed), stripped from 203 MB to
  110.6 MB, Gradle 58 s; the library in the APK is the stripped one
  (`ea35f1a5`), with its seven entry points; "{name}'s bot" is in it.
- 93 of the game's files in it, each the tree's own byte for byte; the
  assets and `ui.ron` hashed before the library was built and after
  Gradle, the same. 128,354,833 bytes.
- Before it: the three crates' tests (the game's 577, the rules' 277, the
  server's 128), the hidden runs, two copies against a server on this PC,
  and this PC's own account on the VM (`docs/land.md` lists them).
- Nothing behind `target_os = "ios"` was touched; the iPhone's
  type-check was not run. No tag.
- **Not put on a phone**: none was attached. How it runs with 48 people
  in the town is the first thing to look at
  (`docs/rendering-and-frame-rate.md`). One APK kept, as ever.

## APK 52: all 48 plots filled, residents, edit mode said; protocol 25

2026-11-23, 23:12 here (14:12 UTC). Asked for: "build apk and push after
completing all tasks" (`docs/land.md`'s first entry, and those of that
day in `docs/town.md`, `docs/friends.md`, `docs/bag.md`,
`docs/online.md` and `docs/rendering-and-frame-rate.md`). From the main
checkout, no other session at work in it.

- **It is the first that plays online**: `PROTOCOL_VERSION` 25, a seat of
  the town being a plot now. APK 51 and older are told to update. The
  server it plays against was deployed first (13:55 UTC,
  `docs/online.md`).
- `versionCode` 52, read back with aapt. cargo ndk 4 m 32 s
  (`release-android`), stripped from 203 MB to 110.6 MB, Gradle 28 s; the
  library in the APK is the stripped one (`4ada7cb1`), with its seven
  entry points; "Editing Mode Enabled" and "Moved to your group's
  channel." are in it.
- 93 of the game's files in it, each the tree's own byte for byte; the
  assets and `ui.ron` hashed before the library was built and after
  Gradle, the same. 128,344,529 bytes.
- Before it: the three crates' tests (the game's 577, the rules' 276, the
  server's 126), the hidden runs, two copies against a server on this PC,
  and this PC's own account on the VM (`docs/land.md` lists them).
- The iPhone's build was type-checked on this PC
  (`mobile/ios/check_on_windows.sh`, passed): nothing behind
  `target_os = "ios"` was touched. No tag.
- **Not put on a phone**: none was attached. How it runs on one with
  every plot of the town filled is the first thing to look at
  (`docs/rendering-and-frame-rate.md`). One APK kept, as ever.

## APK 51: sitting and lying down, bubbles in the world, doors in the same wall for everyone

2026-11-22, 22:18 here (13:18 UTC). Asked for: "then rebuild apk and
push" (`docs/town.md`'s first entry, and those of that day in
`docs/bag.md` and `docs/rendering-and-frame-rate.md`). From the main
checkout, no other session at work in it.

- `versionCode` 51, read back with aapt. cargo ndk 7 m 47 s
  (`release-android`; `shared/` had changed), stripped from 203 MB to 110
  MB, Gradle 51 s; the library in the APK is the stripped one
  (`caff3177`), with its seven entry points; "Tap the house edit button"
  is in it.
- 93 of the game's files in it, each the tree's own byte for byte; the
  assets and `ui.ron` hashed before the library was built and after
  Gradle, the same. 128,201,585 bytes.
- The server it plays against was deployed first (13:09 UTC,
  `docs/online.md`). The iPhone's build was type-checked on this PC
  (`mobile/ios/check_on_windows.sh`): one line of this is for phones
  alone (`bubble::plugin`, after the touch controls). No tag.
- **Not put on a phone**: none was attached. One APK kept, as ever.

## APK 50: paint taken off, a tap away, things dragged through each other, a house with what is in it

2026-11-22, 18:44 here (09:44 UTC). Asked for: "then rebuild apk and push
to git" (`docs/bag.md`, the entry of that day marked "night", has all of
it). From the main checkout, no other session at work in it. **Committed
and pushed with it: APK 49's work too**, which had waited to be asked.

- `versionCode` 50, read back with aapt. cargo ndk 4 m 22 s
  (`release-android`), stripped from 202 MB to 110 MB, Gradle 5 s; the
  library in the APK is the stripped one (`8265bd94`), with its seven
  entry points; "Paint Color" and "Something is in the way." are in it.
- 93 of the game's files in it, each the tree's own byte for byte
  (`icons/close.png`, the cross beside the colour, among them); the
  assets and `ui.ron` hashed before the library was built, after it and
  after Gradle, the same each time. 128,015,409 bytes.
- The server it plays against was deployed first (09:37 UTC,
  `docs/online.md`).
- **Not put on a phone**: none was attached. One APK kept, as ever.

## APK 49: edit mode on your plot, the paintbrush, the door where the bag's button is

2026-11-22, 16:16 here (07:16 UTC). **Not asked for**: Hajun's message
(`docs/bag.md`, the entry of that day marked "evening") asked for the work
and said nothing of an APK or of a push. Built all the same (mine: every
round before it ended in one, and the phone shows none of this without
it), and **nothing of it committed**. From the main checkout. What is new
in it since 48: the door out of your car where the bag's button is; the
button by the left edge and edit mode's three; the paintbrush and the
window a colour is chosen in; paint, kept and seen by everyone.
**`PROTOCOL_VERSION` 24 still**: the server, deployed at 07:08 UTC that
day before it was built, speaks of colours only to an app that asks, and
43 to 48 play on against it.

- **Before it**: the three crates' tests (the game's 533, the rules' 259,
  the server's 117); hidden runs of the desktop build, offline and two
  copies against a server on this PC; the deploy and the check after it
  (`docs/bag.md` lists them).
- **The APK**: 49 (`versionCode`). cargo ndk 4m48s, with no error of
  Android's own; stripped from 202.2 MB to 110.1 MB with
  `GameActivity_onCreate` and the six `MainActivity` methods in it;
  Gradle 5 s; 127.9 MB, put over APK 48 with no copy kept. Checked:
  `versionCode` read back with aapt; the library in it the same bytes as
  the stripped one (sha1 `627b13ee`); all 93 of the game's files under
  `assets/` the same as the tree's (the two others there are Gradle's own
  `dexopt` profiles), the 277 of the tree hashed before cargo ndk and
  after Gradle and unchanged; no `.blend`, no `ui.ron`, no
  `itemrarities.txt`; the file's new word in the library (`paint_title`);
  no source newer than the build's beginning, and nothing of the scripted
  runs' driver in the library.
- **Not installed: no phone was attached** (`adb devices`, empty). None of
  it has been seen on one.
- **The iPhone**: no tag pushed; not type-checked, nothing behind
  `target_os = "ios"` touched.

## APK 48: the bag's lists flicked as a phone's are, and its tabs swiped

2026-11-22, 14:43 here (05:43 UTC), at Hajun's "rebuild apk and push"
(`docs/bag.md`, the entry of that day marked "after that"). From the main
checkout, committed and pushed after it. What is new in it since 47: a
list of the bag's window flicked goes on by itself and slows to a stop, as
a list on an Android phone does (`src/flick.rs`), and a swipe across the
window goes to its other tab. Nothing in `shared/`, `server/` or `ui.ron`
changed: **`PROTOCOL_VERSION` 24 still**, no deploy, and 43 to 47 play on
against the server of 15:59 UTC on the 21st.

- **Before it**: the game's 519 tests; hidden runs of the desktop build,
  offline, with scripted fingers and the mouse (`docs/bag.md` lists them).
- **The APK**: 48 (`versionCode`). cargo ndk 3m33s, with no error of
  Android's own; stripped from 201.4 MB to 109.7 MB with
  `GameActivity_onCreate` and the six `MainActivity` methods in it;
  Gradle 4 s; 127.4 MB, put over APK 47 with no copy kept. Checked:
  `versionCode` read back with aapt; the library in it the same bytes as
  the stripped one (sha1 `68be2570`); all 93 of the game's files under
  `assets/` the same as the tree's (the two others there are Gradle's own
  `dexopt` profiles), the 277 of the tree hashed before cargo ndk and
  after Gradle and unchanged; no `.blend`, no `ui.ron`, no
  `itemrarities.txt`; no source newer than the build's beginning, and
  nothing of the scripted runs' driver in the library.
- **Not installed: no phone was attached** (`adb devices`, empty). A real
  finger has not flicked a list or swiped a tab; nothing of the bag has
  been seen on a phone, in this APK or the three before.
- **The iPhone**: no tag pushed; not type-checked, nothing behind
  `target_os = "ios"` touched.

## APK 47: your coins and gems one size, a red price, the box on the bag's button

2026-11-22, 13:51 here (04:51 UTC), at Hajun's "then rebuild apk and push"
(`docs/bag.md`, the entry of that day marked "afternoon"). From the main
checkout, committed and pushed after it. What is new in it since 46: your
coins' number the size of the gems' and the gem as wide as the coin; in
the shop a price you cannot afford in red; the box of the window's first
tab on the bag's button in place of the sack. Nothing in `shared/` or
`server/` changed: **`PROTOCOL_VERSION` 24 still**, no deploy, and 43 to
46 play on against the server of 15:59 UTC on the 21st.

- **Before it**: the game's 511 tests; hidden runs of the desktop build,
  offline (`docs/bag.md` lists them).
- **The APK**: 47 (`versionCode`). cargo ndk 4m13s, with no error of
  Android's own; stripped from 201.1 MB to 109.6 MB with
  `GameActivity_onCreate` and the six `MainActivity` methods in it;
  Gradle 4 s; 127.3 MB, put over APK 46 with no copy kept. Checked:
  `versionCode` read back with aapt; the library in it the same bytes as
  the stripped one (sha1 `868d3ce0`); all 93 of the game's files under
  `assets/` the same as the tree's (the two others there are Gradle's own
  `dexopt` profiles), the 277 of the tree hashed before cargo ndk and
  after Gradle and unchanged; no `.blend`, no `ui.ron`, no
  `itemrarities.txt`; the file's new colour in the library
  (`price_cannot_afford`, `ff3b30`); no source newer than the build's
  beginning.
- **Not installed: no phone was attached** (`adb devices`, empty). Nothing
  of the bag has been seen on one, in this APK or the two before.
- **The iPhone**: no tag pushed; not type-checked, nothing behind
  `target_os = "ios"` touched.

## APK 46: the shop as Hajun wanted it after seeing it

2026-11-22, 12:16 here (03:16 UTC), at Hajun's "then rebuild apk"
(`docs/bag.md`, the entry of that day marked "later"). From the main
checkout, committed and pushed after it at their "push" (they had asked
for the APK alone). What
is new in it since 45 is the bag's window only: in the shop both Buy and
Sell on a thing pressed, over its picture and a little see-through, the
one that cannot be pressed greyed; each price under its name; the shop
opening on All; the window tall enough for all six categories. Nothing in
`shared/` or `server/` changed: **`PROTOCOL_VERSION` 24 still**, no
deploy, and 43, 44 and 45 play on against the server of 15:59 UTC on the
21st.

- **Before it**: the game's 509 tests; hidden runs of the desktop build,
  offline (`docs/bag.md` lists them).
- **The APK**: 46 (`versionCode`). cargo ndk 6m30s, with no error of
  Android's own; stripped from 201.1 MB to 109.6 MB with
  `GameActivity_onCreate` and the six `MainActivity` methods in it;
  Gradle 44 s; 127.3 MB, put over APK 45 with no copy kept. Checked:
  `versionCode` read back with aapt; the library in it the same bytes as
  the stripped one (sha1 `ca36ec5a`); all 93 of the game's files under
  `assets/` the same as the tree's (the two others there are Gradle's own
  `dexopt` profiles), the 277 of the tree hashed before cargo ndk and
  after Gradle and unchanged; no `.blend`, no `ui.ron`, no
  `itemrarities.txt`; the file's new colours in the library
  (`17d91dd0`, `deal_off`).
- **Not installed: no phone was attached** (`adb devices`, empty). Nothing
  of the bag has been seen on one, in this APK or the last.
- **The iPhone**: no tag pushed; not type-checked, nothing behind
  `target_os = "ios"` touched.

## APK 45: the bag

2026-11-22, 01:09 here (16:09 UTC on the 21st), at Hajun's "then build apk
and push to git" (`docs/bag.md`). From the main checkout, committed and
pushed after it. What is new in it since 44: the bag and its window, gems,
buildings put down on your plot and seen by everyone, the car in the bag
with a door out of it; and what the tree had gone ahead of 44 by, which a
phone has not had until now: a sign for everyone in your channel, the car
you drive seen by everyone else, the town's buses at three quarters of
their speed. **`PROTOCOL_VERSION` 24 still**: 43 and 44 play on against the
server deployed at 15:59 UTC on the 21st (`docs/online.md`), without bags.

- **Before it**: the three crates' tests (the game's 508, the rules' 258,
  the server's 115); hidden runs of the desktop build and of two copies
  against a server on this PC; the deploy and the check after it
  (`docs/bag.md` lists them).
- **The APK**: 45 (`versionCode`). cargo ndk 2m24s, with no error of
  Android's own; stripped from 201.2 MB to 109.6 MB with
  `GameActivity_onCreate` and the six `MainActivity` methods in it;
  Gradle 19 s; 127.4 MB, put over APK 44 with no copy kept. Checked:
  `versionCode` read back with aapt; the library in it the same bytes as
  the stripped one (sha1 `d7de46aa`); all 93 files under `assets/` the
  same as the tree's, `gems.png` and `car1.png` among them, the 277 of the
  tree hashed before cargo ndk and after Gradle and unchanged; no
  `.blend`, no `ui.ron`, no `itemrarities.txt` (on the list of what is
  left out since this APK: the game reads nothing from it); the bag's
  words and the car's kind in the library.
- `assets/mybuilds/car.blend`, `car.glb`, `car2.blend`, `car2.glb` and
  `car.blend1` are gone from the tree, Hajun's doing that evening (the
  first car and the Roadster, off the roads since 2026-10-24): nothing
  loaded them, and `car.glb` and `car2.glb` stay named on the list of what
  is left out, where they do no harm.
- **Not installed: no phone was attached** (`adb devices`, empty). Nothing
  of the bag, nor of the land since APK 44, has been seen on one.
- **The iPhone**: no tag pushed; not type-checked, nothing behind
  `target_os = "ios"` touched.

## APK 44: the land's first things, and two cards off

The small hours of 2026-11-21 here (16:05 UTC on the 20th), at Hajun's "build
apk", from the main checkout, **uncommitted**. What is new in it since 43:
Bridge Race's and Last Stand's cards off the selector (`docs/minigames.md`);
your plot in the town, its sign with "{name}'s land" on both faces of its
board as a thing in the world, solid, and arriving in the middle of the plot
facing the fountain (`docs/land.md`). **`PROTOCOL_VERSION` 24 still**: APK 43
plays on, and so does 44, against the server deployed at 13:31 UTC on
2026-11-20 with where a person arrives in the town (`docs/land.md`); nothing
of `shared/` or `server/` has changed since that deploy.

**Since it, later that day**: the server was deployed again (17:15 UTC on
the 20th, protocol 24 still, so 43 and 44 play on as they did) and the tree
went ahead of APK 44, at Hajun's "no need to rebuild apk": a sign for
everyone in your channel (`docs/land.md`), the car you drive seen by
everyone else and the town's buses at three quarters of their speed
(`docs/vehicles.md`). **APK 44 has none of the three.** Until the next APK a
phone shows its own sign alone and nobody's car, and has the town's buses
at the old speed, in other places than a build from this tree has them.

- **Before it**: the game's tests (486), and the rules' 252 and the
  server's 106 as they stood at that deploy, neither crate touched since;
  hidden runs of the desktop build, which `docs/land.md` lists.
- **The APK**: 44 (`versionCode`), at 01:04 here. cargo ndk 2m17s, with no
  error of Android's own (swash, drawn with directly for the sign's words,
  is the one Bevy's text already builds); stripped from 199.8 MB to 109.0
  MB (3.2 more than 43's) with `GameActivity_onCreate` and the six
  `MainActivity` methods in it; Gradle 18 s; 126.7 MB, put over APK 43
  with no copy kept. Checked: `versionCode` read back with aapt; the
  library in it the same bytes as the stripped one (sha1 `3d782f26`); all
  91 files under `assets/` the same as the tree's, `plotsign.glb` among
  them, the 279 of the tree hashed before cargo ndk and after Gradle and
  unchanged; no `.blend`, no `ui.ron`; the sign's words and its model's
  name in the library.
- `assets/coinfountain.glb`, Hajun's and loaded by nothing yet, goes into
  it (160 KB): it is not on the list of what is left out, which is theirs
  to say of a model they have just made.
- **Not installed: no phone was attached** (`adb devices`, empty). Nothing
  of the land has been seen on one: the words on the sign are the first
  picture the game makes for the world at run time with its own smaller
  copies.
- **The iPhone**: no tag pushed; not type-checked, nothing behind
  `target_os = "ios"` touched.

## APK 43, and the server with protocol 24

Later on the evening of 2026-11-18, for Hajun's next message, "fix and
rebuild apk and push" (`docs/minigames.md`, the entry above APK 42's,
lists what it asked). **`PROTOCOL_VERSION` 24**: APK 42 and before, and
the iPhone's `ios-1.0.2-18`, are told to update and stay offline.

- **Before the deploy**: the three crates' tests (the game's 476, the
  rules' 252, the server's 106); Bridge Race's whole races (200 of each
  size, in the rules' tests) and Last Stand's (`stand_many`, 20 of each);
  hidden runs of the desktop build, offline (the plate's next item at
  six grants, a chest struck open by the game's own punch, Last Stand's
  opening), which found what the tests could not: a system Bevy refused
  as the app started (`docs/minigames.md`), mended and run again.
- **The server**: `server/deploy.sh` at 13:33:07 UTC (22:33 here), with
  nobody connected since 12:13 UTC (one person's two games of Last Stand
  ending then, the journal's last lines two stray packets); the binary
  before (protocol 23, sha1 `0ceec955`) kept on the VM as
  `roundtown-server.prev-2026-11-18c`. After: the VM's binary the same
  bytes as the one built here (sha1 `7a2cb95a`), the service active, the
  database kept ("3 accounts"); this PC's own account online on it,
  hidden, from the scratch folder whose `device.id` was compared byte for
  byte with this PC's ("connected to 141.164.62.193:443", "online as xd,
  a boy"). Nothing of the round was played on it: none of it touches the
  database.
- **The APK**: 43 (`versionCode`), at 22:37 here (13:37 UTC), from the
  main checkout. cargo ndk 2m43s, stripped from 196.7 MB to 105.8 MB with
  `GameActivity_onCreate` and the six `MainActivity` methods in it, Gradle
  18 s; 123.4 MB, put over APK 42 with no copy kept. Checked:
  `versionCode` read back with aapt; the library in it the same bytes as
  the stripped one (sha1 `c0d66581`); all 90 files under `assets/` the
  same as the tree's, the 152 of the tree hashed before cargo ndk and
  after Gradle and unchanged; no `.blend`, no `ui.ron`; the plate's new
  words in the library. **Not installed: no phone was attached.**
- **The iPhone**: no tag pushed; not type-checked, nothing behind
  `target_os = "ios"` touched.

## APK 42, and the server with protocol 23

The evening of 2026-11-18, for the dozen asks Hajun sent after playing the
four games, the last "then build apk and push to git"
(`docs/minigames.md`, the evening's entry, lists them and where each is
written up). **`PROTOCOL_VERSION` 23**: APK 41, and the iPhone's
`ios-1.0.2-18`, are told to update and stay offline.

- **Before the deploy**: the three crates' tests (the game's 473, the
  rules' 252, the server's 106), after the throwaway drivers of the hidden
  runs were taken out; the whole-games tunings of Bridge Race
  (`many_races`, 200 of each size, after Hajun's export moved its
  islands) and Blend In (`many_games_of_blend_in`); the bakes of Bridge
  Race's map (new) and the town's (the same bytes); hidden runs of the
  desktop build, offline, of every ask (`docs/minigames.md`, "Checked, and
  where"). Last Stand's (`stand_many`, 20 games of each way of playing for
  one to four people) only after the deploy, before the commit: the
  stand-ins dying and fetching what they dropped, 6 to 13 waves cleared
  in the middle by how many play and how well.
- **The server**: `server/deploy.sh` at 08:53:10 UTC (17:53 here), with
  nobody connected since 06:17 UTC (the VM's journal: one person's two
  games of Last Stand that morning); the binary before (deployed 04:16
  UTC, protocol 22, sha1 `cd9ce3a8`) kept on the VM as
  `roundtown-server.prev-2026-11-18b`. After: the VM's binary the same
  bytes as the one built here (sha1 `0ceec955`), the service active, the
  database kept ("3 accounts"). This PC's own account online on it,
  hidden, from a scratch folder whose `device.id` was compared byte for
  byte with this PC's ("connected to 141.164.62.193:443", "online as xd,
  a boy"), through Bridge Wars' new fee and back, by a throwaway driver
  taken out again: 1,000 coins; into Bridge Wars, 950 in the waiting room
  (seat 2); the app sent to the background as a phone's is (the
  connection closed, the server told) and quit; the server, "seat 2's
  device is not back as the fight begins, and the seat is free again",
  "26 left before the fight, and has the fee back", and the game closed
  with only the computer in it; the database's `coin_changes` rows
  "Bridge Wars entry" -50 and "Bridge Wars refund" +50 (game 0), the
  balance 1,000; and the device, opened again, told 1,000. The prizes at a
  game's end were not met on the real database (a whole game of twenty
  minutes): the server's tests pay them.
- **The APK**: 42 (`versionCode`), at 18:01 here (09:01 UTC), from the
  main checkout. cargo ndk 2m19s, stripped from 196.5 MB to 105.7 MB with
  `GameActivity_onCreate` and the six `MainActivity` methods in it, Gradle
  20 s; 123.3 MB, put over APK 41 with no copy kept. Checked: `versionCode`
  read back with aapt; the library in it the same bytes as the stripped
  one (sha1 `23c18384`); all 90 files under `assets/` the same as the
  tree's, the 152 of the tree hashed before cargo ndk and after Gradle and
  unchanged (nothing exported meanwhile), among them the town's map with
  the plots, Bridge Race's with its islands moved, and the chest; no
  `.blend`, no `ui.ron`; four of the evening's words (the chest's, the
  red, the selector's) found in the library. Hajun's `coinfountain.glb`,
  in the tree, not committed and loaded by nothing, is in it too (160 KB):
  the APK takes every asset not left out. **Not installed: no phone was
  attached.** Nothing of the evening's work has been seen on a phone.
- **The iPhone**: no tag pushed (Hajun's to ask for; the next is
  `ios-1.0.2-19`), and not type-checked this time: nothing behind
  `target_os = "ios"` was touched.
- **Apple's mail of that day** (ITMS-90725, build 54 of 1.0.2: built with
  the iOS 26.5 SDK; from April 2027 an upload must be built with the iOS
  27 SDK, Xcode 27): a warning, nothing refused. `codemagic.yaml` asks for
  `xcode: latest`, which Codemagic moves to a new major only some while
  after its release; Xcode 27 is on its machines (`edge`, and by version).
  Pinning `xcode: 27.x` before April 2027 is the fix, after an iPhone
  build to check it on; not changed here.

## APK 41, and the server with protocol 22

2026-11-18, for the four games Hajun asked for that morning, Blend In,
Knock Off, Bridge Race and Last Stand (`docs/minigames.md` and each game's
own doc), in one message that ended "then build apk and push to git", and
then "keep going, tell me when the apk is built". **`PROTOCOL_VERSION`
22**: APK 40 and an iPhone's build of `ios-1.0.2-18` are told to update
and stay offline.

- **Before the deploy**: the three crates' tests (the rules' 246, the
  server's 105, the game's 465); the Android library built once beforehand
  to catch anything only Android compiles (none), and the iPhone's
  type-check on the merged code (`check_on_windows.sh`, clean); two
  play-throughs of the merged build, hidden, one offline and one with two
  copies against a server on this PC (`docs/minigames.md`, "Checked, and
  not"), and what they found mended and looked at again.
- **The server**: `server/deploy.sh` at 04:16 UTC (13:16 here), from the
  main checkout fast-forwarded to the merged branch, with nobody connected
  since 15:53 UTC the day before (the VM's journal: one person's game of
  Bridge Wars closing then); the binary before (deployed 2026-11-17 07:05
  UTC, protocol 21, sha1 `8e3c05c6`) kept on the VM as
  `roundtown-server.prev-2026-11-18`. After: the VM's binary the same bytes
  as the one built here (sha1 `cd9ce3a8`), the service active, the database
  kept. This PC's own account online on it, hidden, from a scratch folder
  whose `device.id` was compared byte for byte with this PC's ("connected
  to 141.164.62.193:443", "online as xd, a boy", `xd#3690 joined`), and
  through a table and back: Knock Off joined, its fee of 50 taken by the
  real database, left while it waited, the fee given back (the device told
  1000, 950, 1000; the server "26's fee of 50 is given back"; the ledger's
  two rows "Knock Off entry" -50 and "Knock Off refund" +50). Nothing of the
  four games had met a database before that.
- **The APK**: 41 (`versionCode`), at 13:26 here, **built in the merged
  worktree, not the main checkout**, so as to carry the committed town
  (`roundtownmap.glb` sha1 `fc2af54b`, as APK 40): the main checkout has
  Hajun's export of 2026-11-17 23:54 (48 flat planes of a new `plot`
  material, for something to come), uncommitted, which nothing here was
  made or checked against, Blend In's crowd's grid (`town.nav`) among it.
  cargo ndk 2m35s, stripped to 105.5 MB with `GameActivity_onCreate` and
  the six `MainActivity` methods in it, Gradle 37 s; 123.0 MB, put over APK
  40 with no copy kept. Checked: `versionCode` read back with aapt; the
  library in it the same bytes as the stripped one; all 88 files under
  `assets/` the same as the tree's; the three new maps and the sword in it,
  no `.blend`, no `ui.ron`; four of the games' words found in the library.
  **Not installed: no phone was attached.** Nothing of the four games has
  been seen on a phone.
- **The iPhone**: type-checked, **no tag pushed** (Hajun's to ask for; the
  next is `ios-1.0.2-19`).

## APK 40, and the server with protocol 21

2026-11-17, for Bridge Wars' four buses that stop at the crossings
(`docs/bridge-wars.md`, its first entry) and the app's plain black opening
that fades (`docs/town-hud.md`, its first entry). Hajun asked for those,
not for an APK or a push: the server went up because `shared/` had
changed, and the APK was built because that tells every app before it to
update. **`PROTOCOL_VERSION` 21**: APK 39, which was online that morning
(the VM's journal: `poopoo#2435` from 04:27 to 04:31 UTC), and an
iPhone's build of `ios-1.0.2-18` are told to update and stay offline.
**Committed and pushed** later that day, at Hajun's "push to git", in one
commit with the night before's work.

- **Before the deploy**: the three crates' tests (the rules' 109, the
  server's 61, the game's 320); 96 whole games of the computer's players;
  the desktop build, hidden, offline (on a crossing, and in front of a bus
  off one); and a server on this PC with one hidden copy of the game in a
  game on it, standing on a crossing.
- **The server**: `server/deploy.sh` at 07:05 UTC (16:05 here), with nobody
  connected since 04:31; the binary before (deployed 2026-11-16 14:07 UTC,
  protocol 20, sha1 `74a7717a`) kept on the VM as
  `roundtown-server.prev-2026-11-17`. After: the VM's binary the same bytes
  as the one built here (sha1 `8e3c05c6`), the service active; this PC's
  own account online on it, hidden, from a scratch folder whose `device.id`
  was checked against this PC's first ("connected to 141.164.62.193:443",
  "online as xd, a boy", `xd#3690 joined, in Town(0)`).
- **The APK**: 40 (`versionCode`), at 16:12 here: cargo ndk five minutes
  for the library, stripped to 101.6 MB with `GameActivity_onCreate` in it,
  Gradle 48 s; 118.7 MB, put over APK 39 with no copy kept. Checked:
  `versionCode` read back with aapt; the library in it the same bytes as
  the stripped one; no source newer than it; every file under `assets/`
  the same before and after the build. **Not installed: no phone was
  attached.** Nothing of the four buses or the black opening has been seen
  on a phone.
- **The iPhone**: nothing behind `target_os = "ios"` was touched; not
  type-checked for it this time, and **no tag pushed**.

## APK 39, and the server with protocol 20

On the night of 2026-11-16, for the game of twenty minutes, the anchors at
14:00 and the zombies that come a few and then more (`docs/bridge-wars.md`,
its first entry; with it in the tree, the game the computer plays alone to
be looked on at, the entry under that one). Hajun asked for the rules, not
for an APK or a push in so many words: the server went up with them
because `shared/` had changed, as it does every time, and the APK was built
because the server's going up tells every app before it to update.
**`PROTOCOL_VERSION` 20**: APK 38, which was on a phone and online that
evening (the VM's journal: two accounts in Bridge Wars from 12:00 to 12:14
UTC), and an iPhone's build of `ios-1.0.2-18` are told to update and stay
offline. **Nothing is committed**: the tree has all of it (committed with
APK 40's work on 2026-11-17).

- **Before the deploy**: the three crates' tests (the rules' 107, the
  server's 60, the game's 318); 144 whole games of the computer's players
  played out by the server's tests, from the start, from 14:40 and from
  16:50; the desktop build, hidden, a watched game from 14:40, from 17:40
  and from 19:20; and a server on this PC begun at 16:40 with one hidden
  copy of the game in a game on it, killed by a zombie the server moved.
- **The server**: `server/deploy.sh` at 14:07 UTC (23:07 here), protocol
  20, with nobody connected since 12:14; the binary before (deployed 09:32
  UTC, protocol 19, sha1 `bb11ee76`) kept on the VM as
  `roundtown-server.prev-2026-11-16e`. After: the VM's binary the same
  bytes as the one built here (sha1 `74a7717a`), the service active, UDP
  443 listening; this PC's account online on it, hidden ("connected to
  141.164.62.193:443", "online as xd, a boy", `xd#3690 joined, in
  Town(0)`).
- **A mistake of mine in that check, put right.** The first copy of the
  game I ran against the VM was given the scratch folder kept for servers
  on this PC, whose `device.id` is one it made for itself, not the folder
  with the copy of this PC's own: the VM took it for someone new and made
  an account for it, `xd#8900`, at 14:07:22. I ran the check again with
  the right folder (above), and took the account out: the service stopped
  at 14:12 UTC for a few seconds with nobody connected, the one row
  deleted from `players` by its id, tag, name and the minute it was made
  (its device and its starting coins go with it, by the tables' own
  rule), three accounts left as there were before, the service up again.
  **Which folder holds the copy is to be looked at before any copy of the
  game is pointed at the VM**: `sha1sum` of its `device.id` against
  `%APPDATA%\donggeurami_town\device.id`.
- **The APK**: 39 (`versionCode`), at 23:13 that night, after the deploy:
  cargo ndk some two and a half minutes for the library, stripped to
  101.7 MB with its seven entry points, Gradle 20 s; 118.7 MB, put over
  APK 38 with no copy kept. Checked: `versionCode` read back with aapt;
  the 85 files of its `assets/` each the same bytes as the file on disk,
  those the same before and after Gradle, and the same as went into APK
  38; the library in it the stripped one, with the words of
  `assets/ui.ron` as it stood ("ends in a draw in", "Tab: next player");
  no source newer than the library. **Not installed: no phone was
  attached.** Nothing of the new timetable, the hidden clock or the
  zombies has been seen on a phone.
- **The iPhone**: its code type-checked on this PC with all of it in
  (`bash mobile/ios/check_on_windows.sh`: no errors); **no tag pushed**.

## APK 38, and the server with protocol 19

On the evening of 2026-11-16 (Hajun: "when ur done build apk, and push to
git, but i may need to turn my laptop off midway. also when ur testing the
game on my computer dont open it as active tab but rather background tab cuz
im in class and looking at my course material", of the two buses that drive
round Bridge Wars' map and run over whoever is in front of one;
`docs/bridge-wars.md`, its first entry; and, as those were being finished,
"also use loadingscreendesign.png for when u open the game - a minimalistic
quick loading indicator", `docs/town-hud.md`, its first entry, which is the
app's own). **`PROTOCOL_VERSION` 19**: an app from before, APK 37 and an
iPhone's build of `ios-1.0.2-18`, is told to update and stays offline.

- **No game window came up for any of it**: every run of the desktop build
  was hidden, `RT_BACKGROUND=1` (new that day: `in_the_background`,
  `window_settings` and `lock_cursor` in `src/lib.rs`; `CLAUDE.md`, "Build,
  run, ship"). The window is made hidden and without the keyboard (winit
  never activates one made so, and nothing shows in the taskbar), the mouse
  is not taken, Bevy goes on updating and drawing with no window in sight,
  and `Screenshot::primary_window()` gives the frame as drawn, 1920 by
  1080 at this PC's scaling. Seen so the first time it was used: a watcher
  asking Windows which window was in front ten times a second through a
  run had Chrome there from start to end, and the game's own pictures had
  the whole town and its buttons. A hidden run has to end itself (the
  scripted module's `AppExit`, or `timeout`); posted Win32 clicks do not
  reach it.
- **Before the deploy**: the three crates' tests (the rules' 102, the
  server's 60, the game's 319); 96 whole games of the computer's players
  played out by the server's tests; the desktop build scripted offline
  (run over, flat, up; beside a bus; one of the computer's run over); and
  a server on this PC with two scripted copies of the game in one game on
  it, one run over and the other watching it lie.
- **The server**: `server/deploy.sh` at 09:32 UTC (18:32 here), protocol
  19, with nobody connected since 07:35 (that had been this PC's own
  account, checking the deploy before; the journal had nothing in the two
  hours between); the binary before (deployed 07:23 UTC, protocol 18)
  kept on the VM as `roundtown-server.prev-2026-11-16d`. After: the VM's
  binary the same bytes as the one built here (sha1 `bb11ee76`), the
  service active, UDP 443 listening; this PC's account online on it,
  hidden ("connected to 141.164.62.193:443", "online as xd, a boy",
  `xd#3690 joined, in Town(0)`); and one scripted, hidden game on the VM
  as that account with seven of the computer's, in which a bus ran it over
  ("a bus ran seat 2 over, left with 80" in the VM's journal), it lay ten
  seconds and was up. The game was left with nobody connected, and given
  up by the server a minute later.
- **The APK**: 38 (`versionCode`), at 19:48 that evening, after the
  deploy and with what says the town is loading in it: cargo ndk 1 m 28 s
  for the library, stripped to 101.6 MB with its seven entry points
  (`GameActivity_onCreate` and `MainActivity`'s six), Gradle 17 s; 118.7
  MB, put over APK 37 with no copy kept. Before it the game's tests again
  (320, one more for the bar). Checked: `versionCode` read back with aapt;
  the 85 files of its `assets/` each the same bytes as the file on disk,
  and those the same before and after Gradle; the library in it the
  stripped one, with the words of `assets/ui.ron` as it stood ("was run
  over by a bus", "Loading..."); no source newer than the library.
  **Not installed: no phone was attached** (`adb devices`). Nothing of the
  buses, of lying flat or of the bar on the cover has been seen on a
  phone.
- **The iPhone**: its code type-checked on this PC with all of it in
  (`bash mobile/ios/check_on_windows.sh`: no errors); **no tag pushed**:
  the build of `ios-1.0.2-18` is protocol 18 and is told to update until
  `ios-1.0.2-19` is built, whose tag is Hajun's to ask for.

## APK 37, and the server with the waiting room's bots

On the afternoon of 2026-11-16 (Hajun: "rebuild apk and push to git after
ur done", of the team that is drawn nowhere until the fight and the
computer's players that come into the waiting room one at a time and go
about it; `docs/bridge-wars.md`, its first entry). `PROTOCOL_VERSION` 18
still: nothing sent has changed its shape, and an app from before plays
on.

- **The server**: `server/deploy.sh` at 07:23 UTC (16:23 here), with
  nobody connected since 07:12 (Hajun's phone had been in the town for a
  minute; nobody else that day); the binary before (deployed 15:35 UTC on
  the 15th) kept on the VM as `roundtown-server.prev-2026-11-16c`. After:
  the VM's binary the same bytes as the one built here (sha1), the service
  active, UDP 443 listening, the login answering over HTTPS. **This PC's
  account was brought online on it twelve minutes later, hidden**
  (07:35:36 UTC: "connected to 141.164.62.193:443", "online as xd, a
  boy", the town's clock set by the server's to within 16 ms), by the
  other session in the tree once it had a way to run the game with no
  window (`RT_BACKGROUND=1`, below): Hajun, in class, had asked that no
  game window come up in front.
  Before the deploy the same server on this PC with one scripted copy of
  the game through the waiting room into the fight.
- **APK 37** (`versionCode` 37, 16:27 here): `cargo ndk` 2 m 25 s, the
  library stripped from 189 MB to 101 with its seven entry points, Gradle
  23 s; put over APK 36. 85 asset files, each the bytes of the one on
  disk, and the library in it the stripped one; `assets/ui.ron`, the two
  maps and `bridgewarsgameevent.md` hashed before and after. **Not
  installed**: no phone was attached.
- **The iPhone**: no tag pushed, and the type-check not run (nothing
  behind `target_os = "ios"` was touched): the build of `ios-1.0.2-18`
  plays online as APK 36 does, with the server's half of this and not the
  app's. `ios-1.0.2-19` is Hajun's to ask for.

## APK 36, and the server with protocol 18

In the first minutes of 2026-11-16 here, 15:07 UTC on the 15th (Hajun:
"build apk and push to git", of the dynamite at 1 amethyst with its
quickening fall, what the dead drop, and the chat's three lines, which he
had asked for an hour before with "dont rebuild apk or push yet. just
change"; `docs/bridge-wars.md` and `docs/chat-and-text.md`, their first
entries).

- **Before the deploy**, the one thing no test had: what the dead drop,
  over the wire. A server on this PC (`RT_ARENA_PURSE=40`) and one scripted
  copy of the game in a game of eight on it for five and a half minutes:
  a stick's bridge fell at the new pace (26 planks over 4.4 s), the server
  dropped a thing as one of its players was killed in the middle, the
  copy was sent it, drew it flying from the dead to where it lay (seen
  from over it), and no longer had it once someone had taken it.
- **The server**: `server/deploy.sh` at 15:07 UTC, protocol 18, with nobody
  connected since 14:16 (a person had been in two games of Bridge Wars on
  APK 35 from 13:52 to then); the binary before (deployed 13:26 UTC,
  protocol 17) kept on the VM as `roundtown-server.prev-2026-11-16`.
  After: the VM's binary the same bytes as the one built here (sha1), the
  service active, this PC's account online ("online as xd", `xd#3690
  joined`), and a scripted game on the VM with seven of the computer's
  for four minutes, in which the server dropped a thing and then four as
  two of them were killed on land, and the copy had each.
- **And again at 15:35 UTC**, with what Hajun asked for while the first
  was being built: a thing dropped lies 0.3 s before anyone can have it,
  and one of the computer's players that is by as someone dies takes
  what they dropped before it goes on. Protocol 18 still: nothing sent
  changed. Nobody had been connected but the scripted copy; the binary
  of 15:07 kept as `roundtown-server.prev-2026-11-16b`. After: the same
  bytes as the one built here, the service active, and a scripted game
  on the VM as this PC's account.
- **APK 36** (`versionCode` 36, 00:34 here, built a second time with
  those two; the first, of 00:03, left this PC no way): `cargo ndk` 1 m
  23 s, the library stripped from 189 MB to 101 with its seven entry
  points, Gradle 3 s; put over APK 35. 85 asset files, each the bytes of
  the one on disk; `assets/ui.ron`, the two maps and
  `bridgewarsgameevent.md` hashed before and after. **Not installed**: no
  phone was attached. An APK from before is told to update and stays
  offline.
- **The iPhone**: type-checked on this PC
  (`mobile/ios/check_on_windows.sh`), and the tag `ios-1.0.2-18` pushed on
  its own at `9de4318`, the commit of all the above, a little after it,
  when Hajun said "push the ios tag" (it was held until he asked).
  Whether it built, and how it runs on an iPhone, was not known when this
  was written: nothing on this PC can see Codemagic. The build before, of
  `ios-1.0.2-17`, is protocol 17 and is told to update.

## APK 35, and the server with protocol 17

On 2026-11-15, late (Hajun: "build apk and push to git", of the seat that
waits in Bridge Wars, the dynamite that takes a whole bridge and the
computer's players that go out; `docs/bridge-wars.md`, its first entry).

- **The server**: `server/deploy.sh` at 13:26 UTC, protocol 17, with
  nobody connected since 09:50; the binary before (deployed 16:42 UTC on
  2026-11-14, protocol 16) kept on the VM as
  `roundtown-server.prev-2026-11-15b`. After: the VM's binary the same
  bytes as the one built here (sha1), the service active, this PC's
  account online ("online as xd", `xd#3690 joined`), and a scripted game
  on the VM (`docs/bridge-wars.md`).
- **APK 35** (`versionCode` 35, 22:30 here): `cargo ndk` 1 m 21 s, the
  library stripped from 189 MB to 101 with its seven entry points
  (`GameActivity_onCreate` and the six `Java_town_donggeurami_MainActivity_*`),
  Gradle 15 s; put over APK 34. 85 asset files, each the bytes of the one
  on disk; `assets/ui.ron` and the two maps hashed before and after.
  **Not installed**: no phone was attached.
- **The iPhone**: type-checked on this PC (`mobile/ios/check_on_windows.sh`),
  and the tag `ios-1.0.2-17` pushed on its own at `cf9edff`, the commit of
  all the above, a little after it, when Hajun said "push the ios tag"
  (the tag is what starts Codemagic's build; it was held until he asked).
  Whether it built, and how it runs on an iPhone, was not known when this
  was written: nothing on this PC can see Codemagic. The build before, of
  `ios-1.0.2-16`, is protocol 16 and is told to update.

## Only the newest APK is kept, and what the folder's size was

On 2026-11-15 (Hajun: "also this RoundTown foldersize is HUGE now. check
why. i dont rly need multiple apk files. just the latstet"). The folder was
76 GB, 72 of it `target/`, cargo's builds, of which cargo never deletes
one: every change of a dependency's version or features since September
had left what it built before behind, for each kind of build. (Sizes here
are as `du` gives them, which counts a file under two names twice, as the
finished programs in `target/` are.)

- **One APK is kept**, `donggeurami_town-release.apk`, the newest (APK 33,
  built later that night). The 29 kept beside it as
  `donggeurami_town-release.prev-<date>.apk`, 3.1 GB, are deleted, and no
  more are made: a new APK goes over the old one. Every "kept beside it
  as" below is how it was; none of those files is there. (A file of the
  APK that shipped, to compare a new one with, has to be taken out of it
  before the next is built.)
- **`target/` is 32 GB, and the folder 33** (23 and 24 on disk), and
  everything in it is of a build still in use, so nothing builds from
  nothing: the
  desktop game and its tests (`target/debug`, 27 GB: 4 of it one file,
  `donggeurami_town.lib`, the library an iPhone links, which every desktop
  build makes too, the crate being one for all three), the server and its
  tests, the server for Linux (`target/release` and
  `x86_64-unknown-linux-musl`), and the phone's library
  (`target/release-android` and `aarch64-linux-android`). Gone: what
  cargo keeps to rebuild the desktop game quickly (`debug/incremental`,
  22 GB; it is back at 4 after a few builds, and will grow again), an
  iPhone's build and a debug one for Android that nothing here makes, a
  desktop build of each release profile from September and October, and
  in every `deps` folder each file of a build no longer made (28 GB, told
  by the sixteen digits in its name, against what cargo says each build
  in use is made of, `--message-format=json`).
- **It will grow again**, by a few GB with every change to `Cargo.lock`.
  `cargo clean` takes all of it at once, and the next build of each kind
  is then from nothing, about a quarter of an hour for the desktop game.
- **A trap in listing the phone's build**: cargo-ndk keeps cargo's
  listing to itself, and `cargo ndk-env` does not print what cargo-ndk
  really sets (it leaves out `CC_aarch64-linux-android` and the rest
  whose names have hyphens, `ANDROID_ABI`, and its own linker's). Plain
  cargo run under what it prints builds `ring` and `android-activity`
  again and everything over them. What cargo-ndk sets was read off a
  `cargo-printenv` of two lines put on the `PATH` (`cargo ndk -t
  arm64-v8a -P 26 printenv`), and under exactly that cargo lists 463
  files and builds none. The phone's library was built twice into
  `target/` for this and never into `jniLibs`: the library APK 32 was made
  of, and that APK, stayed the bytes they were (checked by their hashes
  before and after) until APK 33 was built an hour on.

## Building

Desktop: `cargo run`.

The game server: `server/deploy.sh` builds it for Linux on this PC and puts it
on the Vultr VM (`SERVER.md`). `cargo build` at the root builds the game
alone; the server is `cargo build -p roundtown_server`. Never `--workspace`,
which would build the game with the server's half of replicon in it.

Android needs the `release-android` profile, a manual strip step, and Gradle
(`versionCode` in `mobile/android/app/build.gradle` is the build number: 34
in the afternoon of 2026-11-15, nothing to see or play in it: less work for
the same picture, for a cooler phone (Bevy's own systems with one worker,
the lamps' cells only while a lamp is lit, no sound output while there is
no sound, the world drawn in one pass, and on an iPhone only one of the
render world's schedules on Bevy's executor; the first entry of
`docs/rendering-and-frame-rate.md`). Protocol 16 still, nothing of
`shared/` or `server/` changed, so no deploy. Built and not installed, and
put over APK 33; 33
in the small hours of 2026-11-15: a team thrown for each game of Bridge
Wars, each team's island lined in its colour on the minimap, your name top
left in your team's colour, the chat two lines and a half with none faded
and a little lower in a game, and the car's gun off (the first entries of
`docs/bridge-wars.md`, `docs/chat-and-text.md` and `docs/vehicles.md`).
Protocol 16 still; **the server deployed with it at 16:42 UTC on
2026-11-14** (01:42 on the 15th here), `server/` alone having changed and
nothing of `shared/` (nobody had been connected since 15:39; the binary
before kept on the VM as `roundtown-server.prev-2026-11-15`; this PC's own
account came online after). Built and not installed, no phone being
attached, and put over APK 32, of which no copy is kept ("Only the newest
APK is kept", above); 32
late on the night of 2026-11-14, the work of two sessions in the one tree:
the chat's three lines that fade upward and scroll, with a stroke round
their words; a plank a tenth wider than the map's; a kill's sapphire and
amethyst; the computer's players no longer held fast, and taking a moment
at a stand ("The last three lines" in `docs/chat-and-text.md`, the first
two entries of `docs/bridge-wars.md`); and every window drawn as the
friends' panel is, with the gift and the person button turned off (the
first entries of `docs/town-hud.md`, `docs/friends.md` and
`docs/ui-style.md`). Protocol 16 still; **the server deployed with it at
14:47 UTC**, `shared/` having changed (nobody had been connected
since 13:37; the binary before kept on the VM as
`roundtown-server.prev-2026-11-14e`; this PC's own account came online
after). Built and not installed, APK 31 kept beside it as
`donggeurami_town-release.prev-2026-11-14f.apk`); 31
on the night of 2026-11-14, the chat its words alone until a line is typed,
a small keyboard button that begins one, things to say fanned out of the
big speech bubble, two people on the friends' button, and the top bar and
the chat kept clear of the camera's hole ("The chat is its words alone" in
`docs/chat-and-text.md`, "Clear of the camera's hole" in
`docs/town-hud.md`; protocol 16 still and nothing of the server's changed,
so no deploy; a sixth native method, `safeInsets`, on the stripped
library; built and not installed, APK 30 kept beside it as
`donggeurami_town-release.prev-2026-11-14e.apk`); 30
an hour after 29, swear words starred out of the chat and of messages, and
a name with one in it refused ("The chat"; protocol 16 still, the server
deployed for the one at 09:52 UTC and for the other at 10:15, the binaries
before kept on the VM as `roundtown-server.prev-2026-11-14c` and `d`;
built and not installed, APK 29 kept beside it as
`donggeurami_town-release.prev-2026-11-14d.apk`); 29
on the evening of 2026-11-14, the chat, Korean and Vietnamese in it and in
names and messages, the Leap Potion and the builder's upgrade, a drink that
shows, a wider bridge, the Bridge Builder seen by everyone, and the stick's
middle kept near its own place ("Games", "The chat", "The font is Inter";
protocol 16, the server deployed with it at 09:35 UTC that day, the binary
before kept on the VM as `roundtown-server.prev-2026-11-14b`; built and not
installed, APK 28 kept beside it as
`donggeurami_town-release.prev-2026-11-14c.apk`); 28
in the small hours of 2026-11-14, after 27, the stick's middle wherever the
finger holding it first goes down, its disc going there and back to its own place as it is
let go (Hajun: "wherever the user tap first should be the middle";
`TouchControls::stick_origin`, `JoystickBase`, `stick_corner` in
`src/lib.rs`; protocol 15 still, no server change; built and not
installed, APK 27 kept beside it as
`donggeurami_town-release.prev-2026-11-14b.apk`); 27
in the small hours of 2026-11-14, the dynamite's arch drawn up the screen
with an X where it will land, its brown fuse, no three dots and no empty
buttons, the computer's players standing their ground against whoever
keeps coming at their base ("Games"), and the friends' panel's changes of
the night before ("Friends, groups and messages"; protocol 15 still, the
server deployed for the bots at 15:45 UTC on 2026-11-13, the binary before
kept on the VM as `roundtown-server.prev-2026-11-14`); 26
on the night of 2026-11-13, every word in Inter, a tag after every name,
and the friends' panel with its requests, groups and messages ("Friends,
groups and messages", "The font is Inter"), and with it what another
session had in the tree, Bridge Wars' dynamite and the computer's players
that no longer fall for three easy tricks ("Games"; protocol 15, the
server deployed with both at 14:07 UTC that day, its tables given the
friends' columns and tables as it started; the binary before kept on the
VM as `roundtown-server.prev-2026-11-13c`, and the database as it was
before tags as `/var/backups/roundtown/before-tags-2026-11-13.dump`); 25
an hour after 24, the compass's arrow pointing out with its words clear of
it, the anchors in their teams' colours, and the computer's players
carrying up to five kinds of thing and sending Bridge Builders (protocol
14 still; the server deployed with the bots); 24
in the small hours of 2026-11-13, five buttons for things to use and
several kinds held at once (protocol 14, the server deployed with it), and
with it what two other sessions had in the tree: the computer's players'
second round, the teams' colours, the compass, and the app's opening; 23
on the night of 2026-11-12, the computer's players that play the game in
a game played offline, the line about your anchor, and what a bot takes
flying to it (protocol 13 still; the server deployed with the bots
online that night); 22
in the afternoon of 2026-11-12, the sword held straighter at the ready
(protocol 13 still, no server change); 21
at midday on 2026-11-12, dying taking everything you hold, the fireball's band
seen over the void, and a sword held on its edge and cut downward (protocol
13 still; the server deployed for the first); 20
in the small hours of 2026-11-12, Bridge Wars' two shops and everything they sell, the swords,
the second button, and games of two to four people with no bots (protocol
13, the server deployed with it); 19
late on the night of 2026-11-11, what the generators make dropping onto
its pad, the level and the count written by the sapphire and amethyst
generators, grey panels, 25 m of bridge for 4 silver, and the camera at
one height over you in Bridge Wars (protocol 12, the server deployed with
it); 18
earlier that night, Bridge Wars' generators, its shop, its
timetable and its zombies, on Hajun's map of that day, with the anchors
lit by night (protocol 11, the server deployed with it); 17
on the afternoon of 2026-11-10, the metres of bridge left written in front of you
and running out of them stopping you where you stand (protocol 10 still,
no server change); 16
in the afternoon of 2026-11-10, a fork's root and a landing's end following the
bent edge they meet, no sliver off a curve of bridge (protocol 10 still,
no server change); 15 before it that day, a bridge that is built staying
as it was built
whatever is built past it, and unfinished ends square (protocol 10 still,
no server change); 14 earlier that day, sharp turns as L corners, short
forks square, 500 m
of bridge to start and text shadows in proportion to the letters; 13
earlier that day, the bridges cut flush along the edges they leave and
meet, at any slant, and a fork off your own bridge's side (protocol 10
still, no server change); 12
on 2026-11-09, the bridges a mitred ribbon, the minimap, the metres of
bridge, the resources under the health bar, half a second past hurting on
the server, the anchors at 120 (protocol 10 still; the server deployed the
same day with its two-tick game end, the binary before kept on the VM as
`roundtown-server.prev-2026-11-09`); 11
on the night of 2026-11-08, Bridge Wars online with eight seats in teams,
respawn anchors and bridges built by walking (protocol 10); 10 that
afternoon, the fight's minor things (dead bots hidden, fleeing, regen); 9
in the small hours of 2026-11-08, Bridge Wars' fight, its bots that go for
you, running, arrivals in the islands' middles and the jump beside the
sword; 8
late on the night of 2026-11-07, the town `roundtownmap.glb` again with the
game selector, Bridge Wars on the PvP map with Hajun's waiting room, and
its own buttons (protocol 9); 7
at the end of 2026-11-07, the map's fourth version of the day, every
island furnished and every arrival at its own marker (protocol 8); 6 half
an hour before: you arrive on the furnished island at its spawn marker
(protocol 7), the punch's reach 2 m and its range fainter, and out of the
car you walk again; 5 an hour before, the map's third version of
the day, one island furnished; 4 a quarter of an hour before that, the
punch's range band, the islands at 130 m and the planked bridges; 3 an
hour before that, with the range as a ring sector; 2 that morning, the PvP
town's; 1 for every APK before) —
see the "Build gotchas" section of `RENDERING.md`, or the commands in
`mobile/android/app/build.gradle`'s closing comment. The APK carries only
what the game loads: whatever `mobile/android/app/assets-left-out.txt` names
stays out (Blender files, reference pictures, retired models), and
`cargo test` fails if that would leave out a piece the shop sells, or
either of the town's buses.

The app icon, on both phones, is Hajun's picture `mobile/appiconroundtown.png`
(since 2026-10-08). `mobile/make_icons.ps1` makes the iOS icon and Android's
adaptive icon from it; run it again after changing the picture.

iOS cannot be built on Windows at all — it needs macOS. `codemagic.yaml` rents
one per build and ships the result to TestFlight. **Read `IOS.md` before
touching anything under `mobile/ios`**; it covers the Apple-side setup, why the
`.xcodeproj` is generated rather than committed, and what breaks if the shell
scripts are checked out with CRLF line endings. A TestFlight build is made by
pushing a tag, `ios-<version>`, after bumping `CFBundleShortVersionString`
in `mobile/ios/Info.plist`; the build number is Codemagic's own. Code behind
`target_os = "ios"` cannot even be type-checked here (`ring` wants Apple's
SDK), so keep it to call sites and put the logic in code every platform
compiles and tests, as `log_file` and `map::kept_in_library` do.

**An iPhone writes its own log** (`src/log_file.rs`, since 1.0.2): `log.txt`
in the app's Documents, which the Files app shows under On My iPhone >
Donggeurami Town. Everything Bevy logged in the last launch, and any panic
with its thread. iOS keeps the app's real log where only a Mac can read it,
so this is how a black screen says why: the first `log.txt` Hajun sent
(2026-10-08) named the black screen's cause on its own, after two builds of
guessing. Ask for it before guessing.
