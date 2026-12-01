# Ranks: SR in every game, the selector's cards, the board, the computer's levels

Hajun's plan is `assets/ranks/ranksystem.txt` (his bands, goals and asks, and
between "Claude fill here:" and "[end claude]" the mechanism I wrote for him,
which he has since edited: placements "semi-fast"). The rules both sides go by
are `roundtown_net::rank` (`shared/src/rank.rs`); the server's half is
`server/src/rank.rs`; the device's `src/rank.rs` (where you stand, the badges,
the plate after a game), `src/games.rs` (the selector) and
`src/leaderboard.rs` (the board). Dated entries, newest first.

## Contents

00. At night on 2026-11-30: twice the SR a game, and a game given up placed as it stood
0. Latest on 2026-11-30: the board's places in a black stroke, and the selector's Top 100 place
1. Later still on 2026-11-30: every row of the board has the Top 100's badge
2. Later on 2026-11-30: everyone begins at Bronze, and there are no placements
3. 2026-11-30: ranks, built: SR in every game, the selector and board as Hajun drew them, the computer at every level

## At night on 2026-11-30: twice the SR a game, and a game given up placed as it stood

Hajun: "i think you can boost the amount of SR u gain/lose overall per
match."

- **SR moves twice as far a game** (`rank::K`, 15 to 30): first of four
  equals +30, second +10, third -10, last -30, then half again more or less
  by how far SR is under or over MMR, as before; the top half of a table
  still never loses and the bottom half never gains. Roughly eight firsts
  go up a tier, where it took fifteen to twenty. The climb from Bronze is
  as it was (160 for a first to 30 for a last: Hajun's marks), and so is
  MMR.
- **Measured** (a throwaway test, taken out again): 200 people of each of
  four skills (900, 1125, 1400, 1700) playing 80 games each against the
  computer at their level. Once climbed, SR moves 18 a game on average (9
  before), a first +26 and a last -24 (+13 and -12 before). From the 30th
  game SR is within about 60 of where they belong (50 before), at every
  skill alike. `twelve_people_mostly_against_the_computer_are_ranked_in_order`
  still holds.
- **A game given up was rated as if won.** I found this reading the VM's
  journal for Hajun's games since the reset. Every game's `given_up`
  (Bridge Wars', the tables', House Builder's) gave its people the place
  `1` and the computer `0`, meant as "last, behind the computer". But the
  climb and the step read a place as how many came before it, and `1` of
  four is second: +117 while climbing, and +1 once climbed (the top half
  never losing). Bridge Wars is given up whenever its only person leaves
  before its end, which is what Leave does once your team is out: 4 of
  Hajun's 9 Bridge Wars games, +117, +117, +1, +1. Meanwhile his MMR took
  each as a loss to every team, even those out before his: 1071 against
  his SR of 1184, which shrinks every win he has after it (the pull).
  Knock Off was not hit: its table plays itself out when you leave ("Your
  place is kept and paid either way").
- **Bridge Wars now places a game given up as it stood**
  (`Game::given_up_places`, mine). A team already out keeps its place. A
  team with a person on it that is still in counts as out at that moment,
  behind every team still in and ahead of every team out before it.
  Quitting is never better than losing (with three teams still in, you are
  last), and pressing Leave once your team is out costs nothing.
- **And it pays** that place's prize, as an end does (`prizes`), which it
  never did. `docs/town-hud.md` says "the game goes on without you, and
  pays everyone at its end, you too"; that was not so with nobody else in
  the game, and it is now, at the moment it is given up. The journal says
  "given up, the teams came [..], and are paid [..]".
- **The tables and House Builder** (`given_up` in each): its people last
  as a real last, the game's last place (fourth of four, eighth of eight),
  the computer first, as before; people alone (Blend In) all last together.
- Nothing sent changed: protocol 28 still, no APK. The ratings kept were
  left as they were: Hajun's Bridge Wars MMR comes back as he plays (it is
  still unsure by 161, so each game moves it a lot).

### Checked, and not

- `cargo test -p roundtown_net` (first of four +30, +10, -10, -30; the
  climb's marks; twelve people in order), `cargo test -p roundtown_server`,
  `cargo test --lib`. Two new tests on the server:
  `a_game_given_up_places_each_team_as_it_stood_its_people_s_team_out_then`
  (alone with every team still in: last; two teams out before: second; its
  own team out first: last; rated through the server's `rate`, +30 and
  +117 while climbing) and
  `a_table_given_up_puts_its_people_last_and_the_ranks_read_it_as_last`.
- A little later, Hajun asking "is that bug fixed?":
  `a_game_its_only_person_leaves_is_given_up_by_the_system_rated_as_it_stood_and_paid_so`
  runs Bridge Wars' own system (`arena::run`) in a world of its own, as the
  tables' tests run theirs. Its one person's team out third, two teams
  still in, and Leave pressed: given up, rated `[2, 3, 0, 0]` (third, a
  third's climb of +73), and 150 coins paid, 1,000 to 1,150. Left with every
  team in: `[3, 0, 0, 0]`, a last's +30, nothing paid. With the old placing
  put back for a moment, it fails: `[1, 0, 0, 0]`.
- Deployed at 13:42:40 UTC (22:42 in Korea); nobody had been on since
  Hajun left at 13:08. The binary before is kept as `.prev-2026-11-30d`,
  sha1 `9ee5ebf1` equal on the VM, "2 ratings and 0 season titles kept".
  This PC's account (`똥#3690`) was online hidden for a minute after, its
  clock within 16 ms.
- **Not checked**: a real game given up on the VM (none played there since
  the deploy, as Hajun asked); House Builder's (no test builds one of its
  games); a phone.

### My calls

Twice (30). Bridge Wars' game given up placed as it stood, and paid. The
tables' and House Builder's last as the game's last place. The ratings left
as they were.

## Latest on 2026-11-30: the board's places in a black stroke, and the selector's Top 100 place

Hajun: "also in the minigame leaderboard. the number on top of the top100
icon need a black stroke so that it looks similar to top100.png".

- **A row's place is white in a black stroke** (`leaderboard::stroked_place`),
  where it had a soft shadow under it: eight copies of it round it in the
  stroke's colour, 0.08 of its size off (`PLACE_STROKE`, mine), as the
  coins' "+400" is drawn, Bevy drawing no stroke round words; its colour
  `colours.rank.stroke`, `#000000`, in `ui.ron`. Its size and place on the
  badge as they were.
- **And the selector's card's Top 100 place** (a little later, after APK
  69, Hajun: "put the black stroke on the selector's top 100 number too"):
  the same stroke over its badge's gem, its size and place as they were,
  where it had the shadow. One helper for both, `rank::stroked_place` (the
  board's own until then), given each its size and how far over the
  badge's middle.
- The selector opens while you search since the same evening
  (`docs/minigames.md`, at the top).
- **Checked**: the hidden run of the selector during a search
  (`docs/minigames.md`), the board on it with you first and 152nd, each
  place enlarged beside a small copy of Hajun's `top100.png`: white with a
  black rim, as his is (his digits are heavier: Inter's are as the game
  has them). In APK 69. The selector's card: a hidden run against a server
  on this PC with a made-up standing, a card 7th and one 100th, enlarged:
  the same white in a black rim. `cargo test --lib`. **Not** on a phone.

## Later still on 2026-11-30: every row of the board has the Top 100's badge

Hajun: "in the minigame's season leaderboard. u need to use the
top100_notext icon and put the number on that. the leaderboard should only
have that top100_notext icon with the numer on top. right now, i saw myself
on the leaderboard with silver icon + #1 on it, but it should be
top100_notext icon + 1, even tho on my minigame selector, it says the true
rank (ex: silver). then rebuild apk and push to git."

- **Every row of a game's board has the Top 100's badge** (Hajun's
  `top100_notext.png`, the board's small copy of it
  `assets/badges/small/top100_blank.png`) with its place written over it, as
  the Top 100's rows had: whatever the tier, in the Top 100 or not, and your
  own row past the hundred too (`leaderboard::badge_of`). Until now only
  whoever was in the Top 100 had it and everyone else their tier's badge,
  which was mine (below, "My calls"); that is kept behind
  `leaderboard::TIER_BADGES`, off.
- **As it was**: the selector's cards (your tier over its badge and your SR,
  the Top 100's badge only for a place in it), the plate after a game, the
  profile's titles. Nothing the server sends changed (`Row::top` is still
  sent, and read only with the switch on): no deploy, protocol 28 still.

### Checked, and not

- `cargo test --lib`, all of it (`leaderboard::tests::every_row_has_the_top_100_badge_whatever_its_tier`:
  a Silver first, a Top 100 second, your own row 152nd).
- A hidden run of the desktop build against a server on this PC
  (`RT_BACKGROUND=1`, a throwaway driver, taken out again, that put a
  made-up board into the app and opened it): Bridge Wars' board with you
  first at 880 SR, Silver, and ten under you, each row the Top 100's badge
  with its place; Knock Off's hundred scrolled to its end and your row 152nd
  under the line, "100" and "152" across the badge's width and readable.
  Each looked at enlarged. The selector was not opened in that run (the
  driver's tap missed it); its code is as it was.
- Built into APK 68 (`docs/building.md`). **Not on a phone.**

## Later on 2026-11-30: everyone begins at Bronze, and there are no placements

Hajun: "also i dont like that at first your rank starts at unranked. it
should atleast visually start at bronze, and after like 5 gamesish u would be
gold if u just played avg, so that like lets say a new account, u play
bridgewars and u win 1st place in ur first match, then u promote to silver,
then play again, and u win but stay in silver, and then play again, and maybe
u stay in silver again, and then u win and go to gold, sth like that? so that
u would be gold on ur 5th game if u just play normal and maybe even 3rd game
if u won 1st alot. reset every player's rank right like new account after u
make this change. so there is no more "placement match" concept just everyone
start at bronze".

**Not deployed and in no APK as this is written** (protocol 28 in the tree,
with Bridge Wars' anchors, fireball and bots: `docs/bridge-wars.md`); **the
reset of everyone's ranks is to be done with the deploy**: the server
stopped, the `ranks` table dumped and then emptied (`DELETE FROM ranks`), and
the new server started on it (it reads the table once, as it starts). Nothing
of `rank_seasons` or `rank_closed` to reset: no season has closed.
**Done so** by roundtown-3d with APK 67, at 07:49 UTC on 2026-11-30: three
rows dumped to `/var/backups/roundtown/ranks-before-reset-2026-11-30.dump`
and emptied; the server started on it with "0 ratings and 0 season titles
kept" (`docs/building.md`, APK 67).

### The rules (`roundtown_net::rank`)

- **SR is shown from the first game, at 600** (`START_SR`), near the top of
  Bronze; MMR begins at 1000, very unsure, as before. A card shows Bronze and
  600 SR before any game, and while the server has yet to say.
- **While SR is under where the rating has you, it climbs, by your place
  alone** (`climb`): 160 for first of a table to 30 for last, the places
  between in a straight line (`CLIMB_FIRST`, `CLIMB_LAST`), never down, until
  SR is 40 past your MMR (`CLIMB_PAST`). From 600 at four to a table: a first
  is Silver (760); two are Silver still (920); three are Gold (1080); win,
  win, third, win is Silver, Silver, Silver, Gold; seconds and thirds by
  turns are Gold on the fifth game, either way round, with the computer
  drawn at both levels about you; steadily last climbs 30 a game and stops
  in Bronze. All of it held by `rank::tests::everyone_begins_at_bronze_...`;
  `climbs_as_they_go` (ignored) prints the paths.
- **The climb is once a season** (`Rating::placing` says it, 1 while it
  climbs and 0 once it has caught up: the database's `placements` column, so
  the table is as it was): from then on SR moves as it did (`step`), even
  after it falls under MMR. With the climb able to come back, SR would jump
  by a hundred every time it dipped under.
- **While you climb, the computer's level goes by your MMR**, and by your SR
  once you have caught up (`Rating::standing`, the larger of the two):
  against Bronze's computer an ordinary player's seconds and thirds counted
  as losses to the weakest, their MMR fell under 1000, and their climb ended
  in Silver. The group's line on the selector is everyone's shown SR
  (`Ranks::shown_average`).
- **A new season** puts SR back at 600 to climb again (`Rating::roll_into`;
  five placements again until now); a season's close gives its title and
  gems to everyone who played a game of it (who placed in it, until now).
- The plate after a game says "Promoted to Silver! 760 SR" or "877 SR
  (+117)"; "Placement 3/5", "Placed in Gold!" and "0/5 Placements" are gone
  (their words out of `ui.ron`), and the board's empty line says "Nobody has
  played yet this season".
- My section of `assets/ranks/ranksystem.txt` says the same. Hajun's own line
  at its top ("not visible until you play atleast 5 games, and you are
  unranked") is as he wrote it.

### Checked, and not

- `cargo test -p roundtown_net` (the climb's marks, a season's roll, a climb
  once over staying over), `cargo test -p roundtown_server` (a newcomer shown
  at 600; three firsts against the computer Silver, Silver, Gold; a season's
  close giving only to whoever played and rolling everyone back to 600),
  `cargo test --lib` (the card at Bronze 600 before any game and after a new
  season, the plate's words).
- **Not**: on the server (not deployed), the reset (not done), a phone.

### My calls

600 to begin at; 160 and 30, and 40 past MMR; the climb once a season; MMR
choosing the computer while you climb; a new season back at 600; a title for
anyone who played a game of the season.

## 2026-11-30: ranks, built

Hajun: "ok also implement the minigameselectordesign.png and
minigameselectordesign_leaderboard.png. and implement the rank mechanics
officially using ranksystem.txt, as well as the AIs rank implementation - this
is a rigoruous task, so put a lot of effort to make this good, u dont need to
follow. (btw group queuing would show the avg sr like (Group: 1020 SR) below the
personal SR marking on the minigame selector. also for now, make the name of the
AI bots have their rank first in their name so its like "Gold Ddong" or "Diamond
Ddalgi"." Then: "then push to git, and build apk. if you have a quesion on a
decision, just do what u think is good, and push and build apk, then tell me
what u decided."

### The rules (`roundtown_net::rank`)

- **Four games are rated**, each its own SR, MMR, placements, Top 100 and
  season titles (`rank::GAMES`): Bridge Wars, Knock Off, Home Builder (House
  Builder) and Blend In. Bridge Race and Last Stand are not (their cards are
  off). Offline nothing is rated.
- **Two numbers a game**: MMR, hidden, with how unsure it is (`Rating::mmr`,
  `sigma`), and SR, shown (`Rating::sr`, None while placing).
- **A game** is rated as every pair of sides having played each other (Weng
  and Lin's Bradley-Terry, `rate`): a team is its players' average, the
  computer counts as a player at its level's SR and never moves, and each
  side's pairs are **averaged**, so that a game is worth one head-to-head
  however many sides it has. SR then moves by `step`: about 15 for first of
  four equals (`K`), half again more or less as SR is under or over MMR
  (`PULL` 400), the top half of a table never losing and the bottom half never
  gaining (a point at the least either way).
- **Placements**: five games (`PLACEMENTS`), from MMR 1000 unsure by 300
  (`START_SIGMA`); after the fifth, SR is MMR less half its unsureness, never
  past 1749 the first time (`FIRST_MOST`). Simulated against the computer at
  their level (`rank::tests::placements_as_they_go`, ignored, prints): five
  firsts of four place at 1394 (MMR 1498), five seconds 1073, five thirds 697,
  five lasts 346, first and last by turns 956. **Summing the pairs, as I had
  it first, with 350, was far too fast**: five firsts MMR 2186, five lasts SR 1.
  Hajun had meanwhile written "semi-fast" into the plan over my "fast".
- **Up a tier**: three games it cannot take you out of (`GUARD`). **Decay**:
  from Diamond up, 12 a day after seven days without a game of it, never under
  1500 (`decay`, shown and kept as of the next game).
- **Top 100**: Master and up, placed, 20 games this season (`top_worthy`);
  the hundred by SR. Its badge, with the place written on it, stands for the
  tier's.
- **Seasons** (`season_at`): two months, each ending as a month begins in
  Korea; season 1 ends 2027-02-01 00:00 KST. At the close, for every game
  placed in, gems by the best tier reached (5, 10, 15, 25, 40, 60, 100; a Top
  100 place at the end 150, `gems_for`) and a title ("S1 Bridge Wars Gold",
  "S1 Bridge Wars Top 25", `top_bracket` 1/10/25/50/100); every rating rolled
  into the next season (`Rating::roll_into`): MMR 20% toward the game's middle
  (`RESET`), unsure by 125 at the least, five placements again.

### The server (`server/src/rank.rs`)

- Its own tables, made as it starts (`SCHEMA`): `ranks` (a row per player and
  game), `rank_seasons` (what each season gave), `rank_closed` (seasons given
  out, once). Read at start; written after the fact on a thread of its own
  (`Keeper`), as the houses' are.
- **Every game says how it came out** (`Played`): Bridge Wars by its teams'
  places as it pays them (`arena::played_as`), the tables' games as they
  finish (`tables::played`), House Builder by its stars (`builder::standings_played`,
  equal stars tied). **A game given up while it was played** (everyone left, or
  nobody watching a minute) places its people last, behind the computer
  (`given_up` in each): quitting no longer dodges a loss.
- **The computer's level** (Hajun's own section: "the AI's chosen during each
  game are the difficulty of the avg SR of all the players in that game"): as
  a game is found, the average of its people's standing (SR, or MMR while
  placing, `Ranks::average`), and each computer player's tier thrown about it
  (`rank::pick_tier`: between the two nearest levels by where the average lies
  between their middles, and one time in ten a level further out). **Its name
  is its tier and its own name** ("Gold Ddong", `rank::computer_name`; Hajun's
  "for now").
- Devices that ask (`rank::Ask::Watch`, at the end of `Ask`, protocol 27
  still) are told where their player stands (`Tell::Mine`) as they ask and as
  it changes (a second's look: a group come or gone, decay, a season over);
  what each game did (`Tell::Changed`); a game's board as it is asked
  (`rank::Ask::Board`, `Tell::Board`: everyone placed this season, a hundred at
  most, your own row under them if further down). An app from before asks
  nothing and is told nothing.
- **A season closes** on the first second past its end, once (`close`):
  titles and gems written in one transaction guarded by `rank_closed`, the
  gems added to the database's `players.gems` and to anyone here's bag
  (`Holds::gift_gems`).

### The computer at every level (`Tier::competence`, 0 Bronze to 1 Grandmaster)

Today's bots were "gold (close to silver)" by Hajun's feel: that is
`Tier::BEFORE`, 0.3, and Bridge Wars' and Knock Off's bots play exactly as
before there (House Builder's choose their design by how good it is now, and
at 0.3 one a little under the middle, where it was any).

- **Bridge Wars** (`shared/src/bots.rs`): every number of `Skill` in a straight
  line from `Skill::BRONZE` through `MODERATE` (at 0.3) to
  `Skill::GRANDMASTER` (`Skill::at`); how keen to fight, more with the level;
  and how many kinds of thing it carries (`more_pockets`: one fewer at
  Bronze, one more from Platinum, two at Grandmaster). Measured by 32 games of
  each four levels, every team each level in turn (`arena::tests::
  levels_of_bridge_wars`, ignored): Bronze 2.5, Silver 1.97, Gold 1.22,
  Platinum 0.31 average place (0 first); Gold 2.22, Diamond 1.31, Master
  1.47, Grandmaster 1.0. **Master plays about as Diamond does** (each ahead of
  the other half the time); with two more kinds of thing from Master, Master
  came behind Diamond (31%), so it is one, and two at Grandmaster alone.
- **Knock Off** (`shared/src/knock_off/computer.rs`): how wild its choice
  (`heat`), how far its hand is off (`wobble`, `misjudges`), how many reads of
  the others it weighs, all scaled by its level (`worse_by`: steeply worse
  below the old level, a little better above), and below the old level how
  much it minds going in itself (`care_by`, a third at Bronze). 400 games of
  four levels each (`knock_off::tests::many_games_of_the_computer_s_levels`,
  ignored): Bronze 2.09, Gold 1.33, Diamond 1.20, Grandmaster 1.35 average
  place; Bronze ahead of Gold 31% of the time. **Above Gold, Knock Off is
  chance**: the levels above it hardly differ, there being only so much
  better to aim at a game this much of luck. `the_computer_s_higher_levels_place_better`
  holds Grandmaster ahead of Bronze and the top two ahead of the bottom two.
- **Home Builder** (`roundtown_net::builder`): which of the 64 designs it
  can afford it builds, by how good each looks (`Design::quality`), from the
  worst at Bronze to the best at Grandmaster, a step either way by chance
  (`pick_at`); and how much of a design's furniture it puts in (`furnishes`,
  `Design::kept`: half at Bronze, all from Platinum). Better by
  construction; not measured by whole games.

### The device

- **The selector as Hajun drew it** (`minigameselectordesign.png`,
  `src/games.rs`): "Play (Season 1)", the Leaderboard button and the bare
  cross along the top; three black cards, Bridge Wars, Knock Off and Home
  Builder, each your tier over its badge and your SR, or "Unranked", Bronze's
  badge (his picture's) and "0/5 Placements", or "Top 100" and your place on
  its badge; your group's average under it while you are in one ("(Group: 1020
  SR)", Hajun's; the server's average of everyone's standing in the group,
  the placing by their MMR); along the bottom a band of the game's colours
  (read off his picture) with its name and "TAP TO PLAY"; "Season ends in 62
  days" bottom right.
- **The board** (`minigameselectordesign_leaderboard.png`,
  `src/leaderboard.rs`): over the selector, darker than it as he drew it, the
  four games' tabs, "Leaderboard", and a row for everyone placed: a badge with
  the place on it, the name, SR, "152 Games Played"; your own row lit; scrolled
  as the bag's lists are (`flick`) and by the wheel on desktop.
- **After a game**, back in the town, a plate top centre for five seconds
  (`rank::Toast`): the badge you have now, the game's name over "1641 SR
  (+11)", "Placement 3/5", "Placed in Gold! 1180 SR", "Promoted to Platinum!
  1253 SR" or "Down to Silver. 995 SR", green for better and red for worse.
- **The profile**'s titles (`src/profile.rs`): Newcomer and every season's
  title the server says you have, newest first, each on its tier's plate
  (`colours.rank`), a Top 100's dark red as on Hajun's third picture.
- **The badges** are copies of Hajun's with the black of six cut out
  (`assets/badges`, and 64-pixel copies in `assets/badges/small` for the
  board's rows): what can be reached from a picture's edge through near-black
  is taken away, a glow kept as see-through glow, the rim sealed so the dark
  inside a badge stays (a script kept in the session's scratchpad,
  `kept/cut_badges.py`). The originals and the plan stay in `assets/ranks`,
  out of the APK (`assets-left-out.txt`).

### My calls (Hajun's to change)

- **Three cards, Blend In's turned off** (`games::OFF`): his picture has three;
  its board is still on the Leaderboard, as he drew that. Taking it out of
  `OFF` puts its card back, the cards narrowing to fit four.
- **What a game costs and pays first stays on the selector**, small along its
  bottom left ("Entrance fee: (coin) 100   1st Place Reward: (coin) 400"): his
  picture leaves them out, and they are still taken and paid. A card you cannot
  pay for has its band greyed and "Not enough coins" for "TAP TO PLAY".
- "Home Builders" is called **"Home Builder"** everywhere now, as both his
  pictures have it (`words.games.home_builders`).
- Offline, the cards say "Not rated offline" under a greyed badge, and the
  board "Online only".
- On the board, whoever is not in the Top 100 has their tier's badge with the
  place on it (until later that day: every row the Top 100's since, Hajun's,
  above); yours further down than the hundred is under them past a line.
- The plate after a game waits until you are back in the town.
- The board's own colour (`colours.rank.board`) and the plate's darker than the
  search bar's, for the green and red to read over the sky.
- The computer's levels and every number of them; placements averaged and 300
  (the "semi-fast" above); a season's titles "S1 Bridge Wars Gold".

### Checked, and not

- Unit tests: `cargo test -p roundtown_net` (the rules, placements, the
  computer's levels in Knock Off), `cargo test -p roundtown_server` (a game
  rated and placed, the board and Top 100 in order, a season's close giving
  once and rolling everyone on; every table's computer named by its tier and
  each game said over once, `tables::tests`), `cargo test --lib` (the cards,
  the plate's words, the board's fit).
- Hidden runs of the desktop build against a server on this PC
  (`RT_BACKGROUND=1`, a throwaway driver that put what the server would say
  into the app): the selector by day and by night (Gold, Diamond, Unranked with
  a group's line; Top 100 with its place, Silver, last season's badge greyed),
  the board on each tab (your row lit, your row under the line, nobody placed),
  the plate after a game. And a real game of Knock Off against that server,
  searched for from the town.
- The database: the new server started on the VM against a scratch copy of
  it, every write of the ranks run there word for word out of the source (a
  rating written and written over, one for an account that is not there
  dropped, a season closed twice and given once, gems added), and read back
  by a second start ("1 ratings and 2 season titles kept"). **A trap**: the
  first deploy did not start, a column being called `placing`, which Postgres
  keeps for itself (it is `placements`); put back within the minute. Then
  deployed (18:58:41 UTC on the 29th) and connected to with this PC's own
  account (`docs/building.md`, APK 66).
- **Not on a phone. Not with two real accounts in a group.** A season's close
  has only been run in tests and on the scratch copy (the first is
  2027-02-01).

### Not done

- Offline turned off (Hajun, 2026-11-29: "offline should be disabled
  completely"; agreed, not built).
- Anyone else's profile, where titles were to be seen.
- Matchmaking by MMR, groups held within 500 SR, the dials moved each season
  (the plan's "when the town gets big"); every game's stretch is 125 alike
  (`rank::beta`).
