# Ranks: SR in every game, the selector's cards, the board, the computer's levels

Hajun's plan is `assets/ranks/ranksystem.txt` (his bands, goals and asks, and
between "Claude fill here:" and "[end claude]" the mechanism I wrote for him,
which he has since edited: placements "semi-fast"). The rules both sides go by
are `roundtown_net::rank` (`shared/src/rank.rs`); the server's half is
`server/src/rank.rs`; the device's `src/rank.rs` (where you stand, the badges,
the plate after a game), `src/games.rs` (the selector) and
`src/leaderboard.rs` (the board). Dated entries, newest first.

## Contents

000000000. 2026-12-15: seasons of four weeks from season 4, the one running, which ends 2027-01-12 00:00 in Korea
00000000. Later still on 2026-12-06: a place in the Top 100 is the board's own; "100" as wide as the badge's ring; the gems a season's end gives seen at once; a server that would close the first season late refuses to start
0000000. Later on 2026-12-06: seasons of three days; a title for each game played in a season, given at its end ("S1 Top 2 Bridge Wars", "S1 Grandmaster Bridge Wars"), and no title of your rank as it is now; a soft reset
000000. On 2026-12-06: one size and one place for the number on the Top 100's badge; "110 above Platinum"; "Top 2" and "10 more to Top 1"
000000. On 2026-12-06: a few SR on top of the place for Knock Off's knock offs
00000. On 2026-12-04: Blend In's tab off the board
0000. Later on 2026-12-03: how much more SR the next tier wants on each card; the plate after a game opens the selector; everyone called by their rank in a rated game; your rank in each game a title, on its badge's colour, and what you wear seen under your name in the town
000. On 2026-12-03: where your team came on the plate after a game of Bridge Wars you had left, and such a game rated as it really ends
00. At night on 2026-11-30: twice the SR a game, and a game given up placed as it stood
0. Latest on 2026-11-30: the board's places in a black stroke, and the selector's Top 100 place
1. Later still on 2026-11-30: every row of the board has the Top 100's badge
2. Later on 2026-11-30: everyone begins at Bronze, and there are no placements
3. 2026-11-30: ranks, built: SR in every game, the selector and board as Hajun drew them, the computer at every level

## 2026-12-15: seasons of four weeks from season 4, the one running, which ends 2027-01-12 00:00 in Korea

Hajun, in the evening of 2026-12-15: "also increase the season length to 4
weeks". Seasons 1 to 3 were three days each and stay as they were
(`Calendar::THREE_DAYS`, `rank::THREE_DAYS`): season 3 ended 2026-12-15
00:00 in Korea, as the server closed it. **Season 4, the one running, is
four weeks from its beginning** (mine: rather than ended in two days as it
was to be and the next made four weeks), ending 2027-01-12 00:00 in Korea,
2027-01-11 15:00 UTC (`rank::SEASON_4_ENDS`, 1,799,679,600), and every
season after it is four weeks (`SEASON_LENGTH`, `LONG_FROM`). The game's
calendar (`Calendar::REAL`) is season 4 on, with the seasons of three days
before it (`Calendar::before`), so that a moment of an earlier season is
still in that season (a house's rating, `house_ratings`, by its time) and
an earlier season still ends when it did. The server closes season 4 at
its new end; nothing else changes as it starts (its tables are in season
4, season 3 closed). Deployed with the Black Market's rework, protocol 40:
an app before it is told to update, so none shows season 4 ending in two
days.

What goes by a season goes by four weeks now: a season's title and gems
(`gems_for`, weighed with seasons of two months, then three days: Hajun's
to weigh again), the soft reset, a Top 100 place's five games
(`TOP_GAMES`, mine), and a house's first rating of a season paying its
rater 50 (`house::RATE_REWARD`), once in four weeks for each house.

Checked: the test of the calendar (renamed
`seasons_end_at_a_midnight_in_korea_three_days_apart_until_season_4_and_four_weeks_from_it`):
seasons 2 and 3 three days and from 4 four weeks, each ending at a midnight
in Korea and beginning the second the one before ends, season 4's end four
weeks after season 3's, and the evening it was written in season 4; and
roundtown_net's 634 tests, the server's 352, the game's 824. Not checked:
the selector's words on a phone ("Ends in 27 days").

## Later still on 2026-12-06: a place in the Top 100 is the board's own; "100" as wide as the badge's ring; the gems a season's end gives seen at once; a server that would close the first season late refuses to start

A checker read that day's work on ranks and ran it, its own tables shaped
as production's are and a hundred and one people at Master or over (its
notes, scripts and pictures in the lane's scratch folder, `check/`); the
coordinator decided what was to come of each thing it found. Protocol 29
still, nothing new sent; the server's half needs the deploy with the rest.

- **A place in the Top 100 is the place on the board**
  (`server/src/rank.rs`: `Ranks::placed`, the board's list, and
  `top_place`). The board numbers everyone who has played a game of the
  season; the Top 100's places were counted among those worthy of it
  alone, Master and five games of the season, so that whoever stood under
  someone over Master with four games had a place on their card one higher
  than the board's (the checker's: "Top 3" on the card, 4th on the board),
  and the hundredth of the worthy, a hundred and first on the board, would
  have been given "S1 Top 100" as the season ended. Now the card's place,
  the SR of the places either side of it ("5 more to Top 3", "10 above Top
  2"), the title and the gems a season's end gives all go by the board's
  list, its order and its ties, whoever stands on it: being worthy is only
  whether someone has a place in the Top 100 at all, and it has to be one
  of the board's first hundred. Whoever is not worthy keeps the tier's
  badge on their card and stands on the board where their SR puts them, as
  before. A row's own `top` is false past the hundredth too (your own row
  under the board), which nothing draws while `leaderboard::TIER_BADGES`
  is off.
- **"100" is as wide as the ring round the gem** (`src/rank.rs`,
  `place_on`; `PLACE_DIGITS` 2, `RING`). Three figures were drawn at the
  full size, "100" 0.69 of the badge across, nearly to the laurels' tips
  (the checker's pictures, on the selector and the board, by day and by
  night). A place of three figures or more is drawn as wide as the gold
  ring at its widest, 77 of `top100_blank.png`'s 192 (0.40), as Hajun's own
  "100" is on his `top100.png` (80 of 192): at not quite three fifths of
  the size of one or two figures, which keep theirs ("1" and "25", the
  coordinator's word). The width is Inter's: its figures each 1,328 of
  its 2,048 units apart (`FIGURE`, `tnum`), each drawn about 0.08 of its
  size in from either side (`FIGURE_IN`). **Two figures at their size are
  a little wider than the ring**, 0.43 to 0.46 of the badge ("25" 0.43, as
  measured), as they were: a cap at the ring for them too would have made
  "25" a tenth smaller, which the coordinator ruled out, so it begins at
  three figures, and "99" stands a little wider than "100".
- **The gems a season's end gives are seen at once** (`close`). The
  server's bag had them, but a device is told its bag only as an ask of its
  own is answered, so it showed the gems it had before (205 for 380 in the
  checker's run) until it next bought or sold or came online. Now
  everyone here is told their bag with all their season's gems together,
  as a purchase's answer tells it: `Holds::tell_unasked`
  (`server/src/bag.rs`, beside `gift_gems`, nothing else of the file
  touched) sends the `Tell::Bag(Yours)` that `tell_its_own` sends after a
  purchase and as a device sits down, with the device's count of asks
  answered as it stands, so that a device with an ask of its own on the way
  waits for the answer to it, which has the gems too. In a game of House
  Builder the device puts it to your own bag, set aside, as it does a
  purchase's answer (`bag::own`), the game's bag untouched.
- **A server that would close the first season late refuses to start**
  (`late_first_close`). Nothing else stops a deploy after `SEASON_1_ENDS`
  (2026-12-09 00:00 in Korea) with the number left as it is: such a server
  would close season 1 the moment it started, its titles and gems given by
  everyone's SR as it was then, days after the end maybe, a season nobody
  had been told was over. **With a database in which no season has ever
  been closed, once the clock is past the end of the season its tables are
  in, it logs an error saying why ("ranks: NOT STARTING") and stops.**
  **`RT_LATE_SEASON=1` in its environment** (`/etc/roundtown/env` on the
  VM) says the late close is meant: it starts, says so in its log as a
  warning, and closes the season at once. If it is not meant, build it
  with `SEASON_1_ENDS` a midnight in Korea after the deploy, as the entry
  below has it. On the VM the service starts it again two seconds after
  each stop (`Restart=always`, until systemd gives up), and the journal
  says why each time, as do the last lines `server/deploy.sh` prints.
  Never without a database (tests, a server on this PC without one), nor
  in a run of `RT_SEASON_SECS`'s, whose first season ends after the start,
  nor with a database with nothing in it, whose season is the clock's;
  and not once a season has been closed (a later one closed late as the
  server starts is what it was). **A server on this PC with a database of
  its own of season 1, never closed, refuses too after the 9th**, as
  production's would: the knob, or a season of `RT_SEASON_SECS`'s.
- **A house's Popularity cubes how good it is** (the coordinator's call:
  `docs/house.md`, at its top).
- **Said plainly, and left as it is (the coordinator's)**: **the +50 for a
  house's first rating of a season pays every three days now**, a season
  being three days. It is once a season for each house someone rates, and
  the same stars sent again unchanged are paid as a first rating is
  (`server/src/house.rs`, `Gave::Same`): someone who goes back to ten
  houses they have rated and sends their ratings again is paid 500 coins
  every three days. Hajun's to weigh.
- **Put right in the entry below**: Hajun's way with a rating not played,
  pulled again for each season missed, is not had by taking out `if
  self.games > 0` in `Rating::roll_into` alone, as this work's report said:
  a rating rolled over several seasons in one call (as the server starts,
  `Ranks::of`, one kept as of a season before the tables') would still be
  pulled once. The pull would have to be made once for each season rolled
  over. The call (only a rating played in the season it leaves is pulled)
  stands.

### Checked, and not

**Checked**: 731, 351 and 176 unit tests pass on the tree as committed
(the server's two new: `a_top_100_place_is_the_place_on_the_board_whoever_stands_over_it`,
a non-worthy person over you moving your card's place, its line, your
title and gems as it moves the board, and the hundredth of the worthy,
101st on the board, given the tier's title; and
`a_server_with_nothing_ever_closed_refuses_to_start_past_the_season_s_end_unless_told_it_is_meant`;
the close's own test with a device here, told its gems, 20 + 150 + 150;
`season_one`'s fifth person "Top 3" now, under someone with too few games;
the badge's sizes; Popularity's numbers). Both database tests on the
scratch Postgres, the checker's production-shaped tables closed and the
test's own (its fifth account 3rd now: run first with 2nd still written
in it, it failed on that), and the database put back as it was found
after. Hidden, against a server on this PC with that database
(`DB=1`), the checker's own scripts and tables again
(`scratch-ranks/check/`): **p3** by day, the card "Top 4", "5 more to Top
3" and the board's 4th, under Rank test 1 at 2,400 with four games; Knock
Off's "Top 2", "100 more to Top 1". **p2**, two copies and a season of 90
s: Mochiko's gems 380 before the turn and 555 on her screen five seconds
after it, Dubu's 345 (240 before), neither of them connecting again;
her chooser with "S1 Top 2 Knock Off" and "S1 Platinum Bridge Wars", and
Dubu seeing her wear the first; in the database, Bridge Wars' Top 100
places 2 to 100, 99 of them, and the hundredth of the worthy, 101st on
the board, given Master and 60 gems, not "S1 Top 100". **abc_cards** by
day and by night, enlarged: on the selector "100" 0.39 of the badge
across, inside the ring, where it was 0.69, and "25" 0.43 and "1" and "2"
as they were; on the board "100" inside the ring, about 6 pixels tall at
the board's badge in a window 603 high, and your own row's "1000" inside
it too, about 5: small, legible enlarged (and about 11 and 8 on a phone
1,080 high). **e_board** by day and by night and **e_board_real** out of
the database: `docs/house.md`. The guard never stopped a server in any
run: tables in season 1 with nothing closed and the clock before its
end, a season of 90 s, the tables a season ahead of the clock after that.

Not checked: any of it on a phone; a real Top 100; the guard tripping
in a server that runs (its unit test alone: no server on this PC is past
the first season's end before 2026-12-09, and each run of this pass with
the database started as it always had, with `RT_SEASON_SECS` and
without).

## Later on 2026-12-06: seasons of three days; a title for each game played in a season, given at its end, and no title of your rank as it is now; a soft reset

Hajun, in `todotasks.txt` on 2026-12-05: "also i think for the rank system -
i think each season should be 3 days for now. and at end of season, the top
100 leaderboard ppl get "S1 Top 2 Bridge Wars" and other ppl get sth like
"S1 Grandmaster Bridge Wars" sth like that. so remove the current title
thing where the title is based on the current rank - it should instead
only be given out at the end of season, as the rank that u finished that
season with for each minigame that u atleast played 1 game. also at new
season, sr should be soft reset so lets say ur grandmaster than maybe ur sr
would become diamond, and lets say ur bronze then u stay bronzeish so its
like an overall make the high sr lower so ppl are closer to the starting
amount, including even softer mmr reset as well."

Rules in `shared/src/rank.rs`, the close in `server/src/rank.rs` (both need
the deploy), the device's `src/rank.rs`, `src/profile.rs`, `src/tags.rs`.
Protocol 29, shared with that day's other work; nothing new is sent but
the titles' new meaning (`Title::top` is the place, `Title::tier` the tier
ended on).

### The clock

- **A season is three days** (`SEASON_LENGTH`), each ending at a midnight
  in Korea. **Season 1 is the one that was running**, and ends at
  `SEASON_1_ENDS`: written as 1,796,742,000, 2026-12-09 00:00 in Korea,
  the third midnight there after this was written. **On the day of the
  deploy it is set to the third midnight in Korea after that day**, and
  the app built with the same number (a test keeps it a midnight in Korea,
  and season 2 beginning at it to the second). Season 2 ends 2026-12-12,
  and so on (`season_ends`, `season_at`, one `Calendar` for both sides).
- **The season is the server's word** on the device (`Standings::season`):
  "Play (Season 2)" and "Season ends in 2 days" turn with what it says,
  within a second of its clock (`look_again`). In the moment between, on a
  device whose clock is ahead, the line reads "Season ends soon", never a
  number under nothing.
- **The server closes every season whose end has passed, one after
  another, the oldest first** (`close`, looked at once a second): a server
  started after two ends closes both, the second giving nothing.
- **`RT_SEASON_SECS=<seconds>`** in the server's environment (read once as
  it starts, said in its log as a warning) makes every season that long,
  the one the tables are in ending that many seconds after the start: for
  living through a season's end in a run on this PC. **Never on the VM.**

### A season's end gives a title for each game played in it

- **For each game someone played at least one game of in the season, a
  title of that season** (`close_season`): **in that game's Top 100 at the
  end, "S1 Top 2 Bridge Wars"**, the place itself (its place on the board
  since later that day, the entry above; the bracket 1, 10, 25,
  50 or 100 until now, `top_bracket`, which nothing reads any more);
  **everyone else, "S1 Grandmaster Bridge Wars"**: the tier of the SR they
  ended the season on (shown, decay and all), where it was the tier of the
  season's best. The words are each device's (`words.rank.title_tier`
  "S{season} {tier} {game}", `title_top` "S{season} Top {place} {game}",
  the games by the selector's names). Whoever played nothing of a game in
  a season has no title of it.
- **The Top 100 wants five games of the season** (`TOP_GAMES`, twenty until
  now: a lot in three days; mine) and Master or over, as before.
- **Kept for good** (`rank_seasons`, a row a person, game and season,
  which nothing takes out but the account going). With Newcomer they are
  the titles there are.
- **Gems and the +50 for a house's first rating of a season are as they
  were**, and come every three days now: Hajun's to weigh again (the +50
  said plainly in the entry above).
- **A season's end said across the screen** once you are in the town
  (`rank::say_season`; mine, behind `SAYS_SEASON`): "Season 1 is over!"
  over "New title: S1 Bronze Knock Off", or how many titles, or "Season 2
  has begun" for whoever played nothing of it; in gold with a dark stroke,
  the town's ground being as light as the gold by day.

### No title of your rank as it is now

- **"Gold Bridge Wars", your rank in a game as it is now (since
  2026-12-03), is turned off** (`rank::RANK_TITLES`, off; `rank_title`,
  `Worn::Rank` and its words kept behind it). Whoever chose it is seen in
  Newcomer until they choose again, on both sides (`Worn::allowed`): the
  server keeps them as Newcomer whatever their app says, and a device
  draws anyone told to wear one as Newcomer. Nobody's kept choice breaks
  anything.
- **In a rated game people are still called by their rank** ("Gold
  Hajooon"): that is no title, and stays.

### The plate under a name, the profile's box, the chooser

- A season's title is drawn on its tier's colour, a Top one on the Top
  100's badge's (`colours.rank`), as wide as its words: "S12 Grandmaster
  Home Builders", the longest there will be for years, stands whole under
  a name in the town and on the profile.
- **The box that chooses a title lists the newest season's first and
  scrolls** (`profile::chooser`, `Choices`, flicked as the bag's lists are,
  the wheel on the desktop): every title of yours is in it, ten and a half
  rows in sight past eleven, the half saying there are more. A press that
  has moved further than a tap is a drag of the list and chooses nothing
  (`TAP_SLOP`). The box is as wide as the longest title in it needs, up to
  the window's inside.
- **The title you chose is said to the server again as it comes to be
  yours** (`profile::say`; found in a run on this PC): it was said as the
  device came online and as you chose another, and the server takes only
  a title it has given you. A title kept on the device that the server
  did not have for you then (its tables emptied, as on this PC, and the
  title given again at the next season's end) was refused once and never
  said again: you saw yourself in it on your profile and everyone else saw
  Newcomer.

### The soft reset

As a rating goes into a new season (`Rating::roll_into`):

- **SR 35% of the way back to 600** (`soft_reset`, `SR_KEEPS` 65: `600 +
  (sr - 600) * 0.65`, rounded, a half away from 600). Each tier's line,
  before and after:

  | Tier's line | After | Its tier |
  |---|---|---|
  | Bronze, 1 | 211 | Bronze |
  | (where everyone begins) 600 | 600 | Bronze |
  | Silver, 750 | 698 | Bronze |
  | Gold, 1000 | 860 | Silver |
  | Platinum, 1250 | 1023 | Gold |
  | Diamond, 1500 | 1185 | Gold |
  | Master, 1750 | 1348 | Platinum |
  | Grandmaster, 2000 | 1510 | Diamond |

  So a Grandmaster at the line is a Diamond, as Hajun put it, and a Bronze
  stays a Bronze.
- **MMR a tenth of the way to the game's middle** (`RESET` 0.9; a fifth
  until now: "even softer"), and the rating less sure of them by as far
  as that moved it and no further (the root of the two squared), never
  wider for it than a new season made everyone before (`SEASON_SIGMA`,
  half a band) unless it was wider already. Every three days, the old
  rule (everyone at least half a band unsure) would have had the SR of
  anyone near the middle leaping about for ever.
- **The climb is once in a rating's life** (`climb`, `Rating::placing`):
  a new season no longer begins it again, so someone who has played
  before has calm first games (under their MMR after the pull, a first of
  four is 1.5 times a level game's, not a climb's 160), and a newcomer the
  season's end comes in the middle of goes on climbing.
- **The season's own things begin again**: its games, its best (the SR it
  begins at), and the games a tier is kept for.
- **Only a rating played in the season it leaves is pulled** (mine): one
  that sat out a season, or ten, was pulled as the last season it was
  played in ended, and stays where that left it. Rolled over several
  seasons at once (whoever is offline is rolled as they are next read, as
  before) it comes to what rolling it through each in turn does. The other
  way, pulled again for each season missed, has a Grandmaster away for a
  fortnight (five seasons) back in Silver; decay is the rule for whoever
  is away, from Diamond (`decay`), and is unchanged. (To have the other
  way, taking out `if self.games > 0` is not all: a rating rolled over
  several seasons in one call, as the server starts, would still be
  pulled once; the entry above.)
- **The board lists only whoever has played a game of the season** (mine:
  everyone with a rating was listed, which a new season had at 600 with
  no game played; with SR kept softly, whoever has not played since would
  stand over those who have). The card still shows your SR before your
  first game of the season.

What seasons of three days do to people of known skill, by how many games
a season they play (`seasons_as_they_go`, ignored, `--nocapture`): at three
games a season everyone sinks toward Bronze and Silver over the seasons;
at forty a Master holds Master.

### The server's close

- **What a close gives and what it does to every rating are written
  together, in one transaction** (`Job::Close`'s `rolled`), guarded by
  `rank_closed`: a server stopped between them closes the season again as
  it next starts, out of the ratings as they were, and nobody is given
  anything twice. The gems go with the row that says they were given,
  never without it. Until now each rating was its own job, written before
  the close's, and a stop between them began the new season with the old
  one never closed.
- **A close is tried until the database has it**, everything else waiting
  behind it (a rating, three times as before); the log says so every 120
  tries, and an outright refusal from the database is logged as an error
  that the season was NOT written.
- **As the server starts** (`Ranks::of`): the season the tables are in is
  the one after the last closed, or the one the ratings were last played
  in. **Production's tables today**: every rating of season 1, nothing in
  `rank_seasons` or `rank_closed`. The first start of the new server finds
  season 1, touches nothing, and closes it as `SEASON_1_ENDS` passes: a
  title and gems for each game each person played, every rating softly
  reset into season 2, written whole.

### What no longer matches Hajun's `ranksystem.txt`

Line 26 and line 68 ("every 2 months"); 41 (MMR "moves a lot while unsure
(new account, new season)": a new season hardly widens it now); 56 ("the
climb is once a season"); 64 ("20 games"); 69 ("your title = the best badge
of your latest season": a title for each game, the tier ended on, or the
place in the Top 100); 70 ("MMR pulled 20% ... SR back to 600"). His file
is his: not edited.

### Checked, and not

Unit tests: `roundtown_net` (the clock: season 1's end a midnight in Korea,
2 from it to the second, 199 seasons of three days; a run's own calendar;
the reset's table and every SR from 1 to the most, never past 600 nor out
of order; the roll of someone played, at the middle, far from it, unsure
already, a season sat out, three missed at once equal to each in turn, a
newcomer mid-climb, someone who never played; the calm first games; your
rank no title, its rule kept behind the switch); `roundtown_server` (a
close with five people in two games: the Top's places, a Grandmaster
outside it with four games, a newcomer with one game of each, someone with
none; their titles, gems, ratings after and what each may wear; the same
season closed again changing nothing; a second season with one player;
three empty seasons; a server started after two ends closing both and
writing each whole; the season read as the tables are, from production's
shape, after a close written whole, and after one that was not; what a
device says it wears); `the_database_closes_season_1_whole_and_once_from_tables_as_production_has_them`
against this PC's Postgres (`ranks_scratch`): season 1 open with nothing
closed, closed, written again with nothing changing, read again as the
next start would, and a second season with an account deleted while its
close was on its way; and `the_database_as_it_is_closes_its_season_whole_and_once`
on the same database put by hand into season 1. The game's: what a season
turning says, the chooser's rows and its fit up to 400 titles, the titles'
words and colours, the selector's foot with "Season ends in 23 hours".

Hidden runs (`scratch/ranks/`), the small things cropped and enlarged:
`d_season_a.txt` and `d_season_b.txt`, two copies against a server on
this PC with its database (`RT_SEASON_SECS=120`), by day and by night:
Mochi and Dubu each play a game of Knock Off with the computer in season
1 (673 SR), the season turns, the server gives each "S1 Bronze Knock Off"
(5 gems, in the database: `rank_seasons`, `rank_closed`, `players.gems`
read after) and resets them to 647, "Season 1 is over!" comes up on both,
Mochi wears hers, Dubu sees it under her name, and the selector says
"Play (Season 2)" and "103 more to Silver". The second of these runs
found Dubu never seeing Mochi's title (above, `profile::say`); with that
put right, Mochi's title, kept on her device from the run before, was
under her name on Dubu's the moment the server gave it, before she had
touched anything. `d_chooser.txt`, by day and by night: the chooser with
Newcomer alone, one, three and thirty titles, dragged (nothing chosen),
flicked, wheeled, the longest worn. `d_plate_a.txt` and `d_plate_b.txt`,
by day and by night: the plate under a name with the longest titles,
near and from 15, 35 and 60 m.

Not checked: any of it on a phone; a real season of three days. **Found
and not put right** (since 2026-11-30, and the server's bag is not this
work's): the gems a close gives are in the database and the server's bag
at once, but a device is told its bag only as one of its own asks is
answered, so its count stays as it was (20 for 25 in the run) until it
next buys or sells or comes online again. (Put right later that day: the
entry above.)

### My calls

Five games for the Top 100; only a rating played in the season it leaves
pulled, and the sigma rule; the climb once in a life; the tier of the SR
ended on (as shown, decay and all); the board of whoever has played this
season; a season's end said across the screen, stroked; the chooser's
half row; the gems and the +50 left as they were.

## On 2026-12-06: one size and one place for the number on the Top 100's badge; "110 above Platinum"; "Top 2" and "10 more to Top 1"

Three of the asks Hajun wrote into `todotasks.txt` on 2026-12-05, each in
his words below. The first is the device's alone. The second is a rule in
`shared/` that only the device reads. The third has the server say two
numbers more with where you stand (`Standing::above`, `below`): protocol
29, which every lane of that day's work shares; the server's half needs
the deploy.

### The number on the Top 100's badge

Hajun: "the rank number on top of the top 100 icon need to be same size
and same location regardless of the icon size - i think the small icon in
the minigame leaderboard the text size looks right, just move very
slightly down a bit, and use that scale and position for the minigame
selector top100 icon's rank text as well, cuz rn the minigame selsctor
top100 icon's rank text is bit too up and too small."

- **One rule for every size of the badge** (`rank::place_on`, which
  `rank::stroked_place` draws by): the number is `PLACE_SIZE` of the badge
  tall, the board's 2.2 on its 5.6, and its middle stands `PLACE_LIFT` of
  the badge over the badge's own. Each window had a size of its own until
  now (the board 2.2 on a badge of 5.6, the selector 4.0 on one of 16: 0.39
  and 0.25 of the badge) and a lift of its own; both ask with their badge's
  size and nothing else. The selector's number is 6.3 where it was 4.0.
- **Its middle is the badge's middle** (`PLACE_LIFT` 0). The board's stood
  0.05 of the badge over it and the selector's 0.06. Measured in the
  pictures of a hidden run, the digits' middle is 0.491 of the way down the
  badge and 0.50 across it at both sizes, where the board had 0.45: a pixel
  and a half lower on the board at a phone's size. Hajun's own
  `top100.png` has the middle of its "100" 0.503 down.
- **A place of more than three digits is drawn smaller, to be as wide as
  three** (your own row far down the board, "1000"). (Of more than two,
  as wide as the badge's ring, since later that day: the entry above.)

Mine: the middle, as his own picture has it, for "very slightly down"; the
shrinking past three digits. "100" at the board's size is wider than the
inside of the badge's ring (0.69 of the badge, the ring's inside a third of
it), as it was on the board, whose size he says is right: it stands on the
badge at both sizes, over the ring.

### "110 above Platinum"

Hajun: "in the minigame selector, right now it shows up to 250 more to next
rank, but when that number is big its a bit demotivating cuz long way. so
instead make is so it shows up to 125 more to next rank, and if its more
than that, it will instead show how much you are above previous rank, like
"110 above Platinum""

- **Within 125 of the tier over yours, how much more; further off, how far
  you are above your own tier's line** (`roundtown_net::rank::under_sr`,
  `MORE_WITHIN`, `Under`; `rank::under_words` writes it, `words.rank.more_to`
  and the new `words.rank.above`): 1360 reads "110 above Platinum", 1375
  "125 more to Diamond".
- **Bronze always says what Silver wants**: its line is the bottom of
  everything, and "599 above Bronze" would say nothing. A new account's 600
  reads "150 more to Silver", as it did.
- **A Grandmaster outside the Top 100 reads "140 above Grandmaster"**,
  where the card had no line at all.
- Exactly on a tier's line it reads "0 above Silver".

Mine, his words not reaching them: Bronze always saying what Silver wants;
a Grandmaster's line; the 0 on a line.

### "Top 2", "10 more to Top 1"

Hajun: "right now in the minigame selector, when u are in top 100, instead
of saying Top 100, put ur actual rank like "Top 2", and also the text below
ur sr should say "10 more to Top 1" or if ur top 1, then it should say "10
above Top 2""

- **The card's heading is your place**, "Top 2" (`words.rank.top` is "Top
  {place}" now), and the badge carries the same number as it did.
- **The line under the SR is the place over yours**: "10 more to Top 1" is
  the SR of whoever stands there less your own, **level with them, not one
  past**. Where the two are level already it reads 1: the one over you is
  there only by the board's own order (more games played, then the older
  account), and one more SR is over them by any order.
- **The first reads how far ahead**, "10 above Top 2", the first's SR less
  the second's, 0 where they are level.
- **Alone in the Top 100**, the tier's line above.
- **The server says the two SRs with where you stand**
  (`Standing::above`, `below`: the SR the board shows for the places next
  over and next under yours, none outside the Top 100, at its ends or
  alone), worked out as the Top 100 is (`Ranks::top`; by the board's own
  list since later that day, the entry above). `Standing::under`
  in `shared/` makes the line of them, so the device and any test go by
  one rule. What a device is told is never old by more than a second:
  the server looks every second (`look_again`) and says again to each
  device that asked whatever of it has changed, someone else's game
  included.

Mine: two fields rather than a message of their own; level rather than one
past, and the 1; the first's 0.

### Checked

Unit tests: `roundtown_net` (the line at 126, 125 and 124 to go and one
short of every tier's line, on each line and one over it, a new account's
600, Bronze's bottom, a Grandmaster at 2000, 2140 and 5000, and every SR
from 750 to 2000 by the rule; the Top's lines for the first, the second,
the hundredth, someone level with the one over, alone); `roundtown_server`
(five people in a game, two of them level: everyone's place and
neighbours, the lines they give, another game untouched, and alone after
the rest are gone); the game's (the number a share of the badge at 5.6 and
16 and no wider past three digits; the cards' words at each rule; the
longest line of each kind inside a card). 728 of the game's, and the two
others' rank tests.

The desktop build, hidden, one copy against a server on this PC, by day
and by night (`scratch/ranks/abc_cards.txt`, the driver's `stand` and
`rankboard` writing what the server would say): the cards at 600, 624,
625; 750, 874, 875; 1360, 1999, 2000; 2140, 5000 and 1; Top 2, Top 1 and
Top 100 with their neighbours; Top 25, alone in the Top, and level with
the one over; and the board with rows at 1, 25, 100, 9, 10, 99, 2, 3, 64
and your own at 1000 and at 152; each badge cropped and enlarged, and the
digits measured on the selector's.

Not checked: any of it on a phone; a real Top 100 (nobody in production is
near 1750: the places and their SRs were made up by the driver and by the
server's unit test, never played for against a server).

## On 2026-12-06: a few SR on top of the place for Knock Off's knock offs

Hajun (2026-12-05): "in the knock off minigame results panel, it shows
"turns survived" but instead u should show "knock offs" which is the
amount of ppl u knocked off directly, and that should be considered in ur
sr gain/sr loss slightly too" (the game's side: `docs/knock-off.md`, at
the top).

- **+3 SR for each knock off, +9 at most a game, won or lost**
  (`roundtown_net::knock_off::sr_for`; the integrator's numbers for
  "slightly", a place moving SR by up to `rank::K`, 30): what
  `rank::apply`'s `bonus` adds after the place's change, the SR alone and
  never the MMR, clamped as the SR always is. The server's tables ask
  each game for it as it is over (`tables::Rules::bonus`, nothing in
  every game but Knock Off) and hand it to the ranks in each side
  (`tables::played`, `PlayedSide::bonus`). Nothing else of the ranks was
  changed (this file's and `server/src/rank.rs` are the `ranks` lane's).
- A game given up (`tables::given_up`) gives nothing for its knock offs
  (mine): it rates its people last as a quit. Knock Off is seldom given
  up so: a game whose people are all in the sea and gone is played out
  and finished, and its knock offs count.
- The server's log has the bonus by seat as each game of Knock Off is
  over ("knock offs [..], SR on top of the place [..]"); the line
  "KnockOff rated: ..." has the change with the bonus in it.
- Checked: unit tests on both sides; two copies against a server on this
  PC, hidden: the one who came fourth with a knock off went from 600 to
  633 (+33 with the 3), the plate in the town saying so. Not on a phone.

## On 2026-12-04: Blend In's tab off the board

Hajun: "also the minigame leaderboard, remove Blend In."

- **The board has three tabs**, Bridge Wars, Knock Off and Home Builder
  (`src/leaderboard.rs`): Blend In's, the fourth of his picture
  (`minigameselectordesign_leaderboard.png`), is turned off, its card
  having been off the selector since 2026-11-30. A list of its own,
  `leaderboard::OFF`, as the selector has `games::OFF`: taken out of it,
  the tab stands again. Asked for on a tab it has not, the board opens on
  its first (`leaderboard::tab_for`).
- **Only the tab.** The server keeps Blend In's board and everyone's SR in
  it as it did, an app from before still shows it, and a title of Blend
  In's that someone has is theirs still (`profile`).

Mine: a switch of the board's own rather than the selector's (the two were
decided apart: his picture of the selector left Blend In out and his
picture of the board had it); the titles left alone.

Checked: the game's unit tests (727 pass: three tabs and which; the board
opening on its first for a game with none; every card on the selector has
its tab);
the desktop build, hidden, against a server on this PC and offline: the
board over the selector with three tabs. In APK 83 (`docs/building.md`);
nothing for the server. Not seen on a phone.

## Later on 2026-12-03: how much more SR the next tier wants on each card; the plate after a game opens the selector; everyone called by their rank in a rated game; your rank in each game a title, on its badge's colour, and what you wear seen under your name in the town

Three asks of Hajun's, one after another that day, each in his words
below. Protocol 28 still: one variant more at the end of each of
`rank::Ask` and `rank::Tell` (`docs/online.md`, at the top). The server's
half of the second and third needs a deploy; an app from before plays on
against it, and sees everyone's rank before their name in a game too, the
names being the server's. **Shipped in APK 81, the server's half deployed at 15:25:57 UTC on
2026-12-03** (`docs/online.md`, at the top).

### "50 more to Diamond" under the SR

Hajun: "in the minigame selector, for each minigame, where it says SR.
right below it i want a smaller greyish text that says ("50 more to
Diamond") so it shows how much more sr u need for the next rank."

- **Each card says how much more SR the tier over yours wants**, under its
  SR: "150 more to Silver" (`words.rank.more_to`, "{sr} more to {tier}";
  `rank::more_to` and `Tier::next` in `shared/src/rank.rs`, `Shown::more`
  in `src/rank.rs`, drawn by `games::spawn_card`). In the group line's
  soft white and a little under its size (`colours.rank.soft`;
  `games::MORE_TEXT` 2.3 for 2.5: at 2.5 the longest there is, "250 more
  to Grandmaster", came within a hair of a card's sides, which the
  cards' test said), 0.4 under the SR, the group's average under it when
  you are in a group.
- **Nothing at Grandmaster**, which has no tier over it (a Top 100 place is
  not a tier and wants no SR of its own), **nor offline**, where a card
  says nothing is rated.
- **A card is 2.4 taller** (`CARD_HEIGHT` 46.9, 44.5 as he drew it), the
  window 66.1 for 63.7 and still under the board that opens over it
  (`leaderboard::HEIGHT` 67.7): with the new line and a group's line both,
  the two came down onto the band of the game's colours. Mine.

### The plate after a game opens the selector

Hajun: "the small notification it shows after a minigame that shows u ur
SR loss/gain, when u tap that it should open the minigame selctor."

- **A tap on the plate** (`rank::Toast`, top centre, back in the town)
  **opens the selector**, as the gamepad does: it carries `games::Opens`,
  which `games::choose` takes as it takes the gamepad's button, by the same
  rule (in the town, nothing else up, not while a game found is about to
  begin). The plate is a button now (`hud::TakesPress`); its words still
  take no press of their own.
- The plate stays up its few seconds over the selector's edge and goes as
  it always did (mine: nothing takes it down early).

### Everyone called by their rank in a rated game

Hajun: "make it so that your name, not just the bots name are shown as
"Rank + name" in both chat and as ur nametag in the game, ofc not as the
main nametag in the lobby cuz its minigame specific."

- **It is the server that calls them so**, as it does the computer's
  players since 2026-11-30 ("Gold Ddong"): everything an app draws of
  anyone else is the name the server says, so a person's rank goes where
  the computer's already does, on apps from before too: over their head,
  in the chat's lines and what they say, in the game's news ("Gold Hajun
  knocked Silver Ddong off the world."), on a table's board and results.
  `Ranks::called(own, game, now)` is their account's member with
  `rank::computer_name(tier, name)` for a name, the tier their card of
  that game shows (`Ranks::tier`: Bronze before any game of it this
  season).
- **Where**: `rank::game_at(venue)`, the games with a rank that are played
  under your own name: Bridge Wars, Knock Off, and Home Builder's lobby
  and plots. **Not Blend In**, rated though it is: everyone there passes
  for one of the town's people under a name they chose, and a rank before
  it would tell the seekers who is a person (mine). Bridge Race and Last
  Stand have no rank.
- **When**: as everyone goes in together, each game's `bring_in` writes the
  name on its own list of seats, which is what its room is told and its
  news is written with, and on the body (`server/src/arena.rs`,
  `tables.rs`, `builder.rs`; House Builder's seats are sent again for it,
  which went out only as their number changed). **The tier is the one they
  went in at, the whole game** (mine): nothing renames anyone as the game
  ends and rates them.
- **Back in the town they are who their account is**: `rank::call_by_rank`
  runs each tick before anything is sent, looks only at bodies whose
  venue, account or member changed, puts the account's own member back on
  whoever is no longer in a rated game, whatever way they came out, and
  names by rank whoever is in one with a plain name (a device brought back
  to its seat after its app was closed; a name changed in a game). Never
  whoever a game has passing for someone else (`players::Disguised`). What
  a channel of the town is told of its plots and what a device is welcomed
  with are the account's, as they were (`Account`): nothing of a rank is
  written into `profile.json` or onto a sign.
- **Your own name is your device's**: top left, the plate says "Gold
  Hajooon#5571" while you are in such a game online (`hud::show_name`,
  `Called`), by the tier your card showed as you went in, as the server
  has it; your name alone until the server has said where you stand (the
  app opened again in a game), and everywhere else. No name of your own is
  over your own head, as ever.
- The longest name there is, 16 widths, is 28 behind "Grandmaster": a
  line of the panel that says you are out is as wide as its words now
  (`docs/bridge-wars.md`, at the top).

### Your rank in each game is a title, and what you wear is under your name

Hajun: "in the main lobby, make it so your in-map nametag, right below it
has the same box color as the title box in your profile page, with the
selected title that is visible to other players. and also make it so u
automatically have player titles of the minigame's ranks after you atleast
play 1 game of that like "Bronze Bridge Wars" or "Grandmaster Bridge
Wars". and for each rank title, the color of that box should be similar to
the rank, so "Gold Bridge Wars" should be white text but box color Gold.
its like in a minecraft server, how the premium rank title looks kind of
vibe." And after: "color should make sense and match with the rank image's
main color".

- **A title is a `rank::Worn`** on both sides: `Newcomer`, a season's
  (`Season(Title)`, as before), or **your rank in a game, `Rank { game,
  tier }`**: "Gold Bridge Wars" (`words.rank.title_rank`, "{tier}
  {game}"). `rank::rank_title(game, sr, games)` is the one there is to
  have: from the first game of it this season, at the tier of the SR your
  card shows.
- **It moves with you** (mine): one title to a game, worn at the tier you
  are at now, up and down with it, not one kept for every tier ever
  reached. A season over, nobody has played a game of the next: it is not
  yours again until you have, and whoever wore it wears Newcomer until
  then (their choice kept).
- **The profile** (`src/profile.rs`, `docs/town-hud.md`): the box that
  chooses a title has Newcomer, then your rank in each game played, in the
  selector's order, then the seasons' titles; the plate under your name is
  the one you wear.
- **What you chose is kept on the device** (`title.json`, beside
  `profile.json`) and **said to the server** as the app comes online and
  as you choose another (`rank::Ask::Wear`). The server keeps it on your
  body for as long as that is there (`Body::wears`; nothing in the
  database, mine): only what is yours (`Ranks::may_wear`: a season's title
  given you; your rank in any rated game, whose tier is never the
  device's to say), and says what it comes to as it tells it
  (`Ranks::worn`).
- **Everyone in your channel of the town is told** (`rank::Tell::Wears`,
  by `players::tell_channels`, to each device that has said what its own
  player wears): who wears what, everyone but those in Newcomer, the whole
  channel each time: as someone comes or goes, chooses another, or a game
  is rated that moves the rank someone in the town wears (`rate_games`),
  and every channel as a season closes.
- **Under names in the town** (`src/tags.rs`, `docs/town.md`): the plate
  of the profile, right under the name over everyone else's head. Newcomer
  under whoever has chosen nothing, an app from before among them (mine).
  Nothing under the computer's people, nor in any game, nor over your own
  head.
- **Each tier's plate is the main colour of its badge**
  (`colours.rank`, `rank::plate_colour`; the words on it white,
  `colours.profile.title_words`): measured off `assets/ranks/*.png` and
  taken a little deep, so that white reads on them (mine to the number,
  his to change in `assets/ui.ron`):

  | tier | colour | of its badge |
  |---|---|---|
  | Bronze | `#9a5b2d` | the brown of its drop's rim |
  | Silver | `#6b7079` | its steel |
  | Gold | `#bd8a0c` | its gold |
  | Platinum | `#7691a0` | its pale silver-blue stone and wings |
  | Diamond | `#1c72c4` | its blue stone |
  | Master | `#7a3fb0` | its purple stone |
  | Grandmaster | `#1791a8` | its ice-blue diamond |
  | Top 100 | `#6c0000` | Hajun's dark red, as it was |

  A season's title is on its tier's colour too (they were darker shades
  of each tier's metal, chosen with no picture to go by, `#8a6a12` for
  Gold; nobody has such a title yet, season 1 being still on).

- **Checked**: the unit tests (all 723 of `cargo test --lib`, 345 of `-p
  roundtown_net`, 171 of `-p roundtown_server`). The desktop build,
  hidden, by a throwaway driver against a server on this PC. **One
  copy**, by day:
  the selector fresh ("150 more to Silver" under 600 SR on each card),
  at other tiers ("130 more to Platinum", "20 more to Diamond", nothing
  at Grandmaster) and ten short of the next; the box that chooses a
  title with a rank's title for each game played, one chosen, and the
  profile's plate in its tier's colour, tier by tier; a table of Knock
  Off, everyone called by their rank over their heads and you on your
  plate. **Two copies**, by day: the plate under the other's name in
  every tier's colour and a Top 100's, told as it is chosen; a game of
  Bridge Wars with both called by rank in the waiting room, over heads,
  in the chat and on the panel; the plate after it tapped, which opens
  the selector. **By night**: five of the plates under a name, the
  selector, the profile. With the widest name there can be, sixteen W,
  your plate at a table of Knock Off ends 14 dots short of the board at
  Bronze (a window 1,092 across), with no tag after the name in a rated
  game (`hud::Called`). By the font's own widths such a name would just
  touch the board at Platinum and Diamond and run 46 dots under it at
  Grandmaster; a name of sixteen ordinary letters is three quarters as
  wide there and one of eight Hangul syllables two thirds, so it is left
  (mine).
  **Not checked**: a phone; a season's end, and so a season's title won;
  the Leaderboard with anyone on it but a made-up account.

- **My calls**: the new line's size, colour and place, none at Grandmaster
  or offline, and the card 2.4 taller for it; the plate staying up its
  seconds after a tap, and opening the selector only where the gamepad
  would; the tier in a name the one by SR (a Top 100 player is
  "Grandmaster ..."), taken as they go in and kept the game through;
  Blend In's names left as its players chose them; the rank on your own
  plate top left in a game; titles that move with your tier, one to a game
  played this season; what you wear kept on the device and in the
  server's memory, not its database; Newcomer under whoever chose nothing;
  no title on the computer's people, in a game, or over your own head;
  every tier's colour; the box that chooses a title showing eleven at the
  most (it stands higher past seven, and does not scroll yet).
- **Not done, and seen on the way**: the computer's players at a table may
  be given the same name twice since 2026-11-30 (`tables::Rules::computer`
  looks for names taken by what they begin with, and a name called by a
  level begins with the level); left as it is, unasked.

## On 2026-12-03: where your team came on the plate after a game of Bridge Wars you had left, and such a game rated as it really ends

Part of Hajun's asks of that day for Bridge Wars (`docs/bridge-wars.md`, at
the top: "even if u decide to "Exit", you should get the same coin/sr
reward as the final place that your teammate did").

- **A game of Bridge Wars its people have left is rated as it really
  ends**, not as it stood when the last of them went: it plays on, the
  computer alone, while a team with a person on it is still in the fight
  (`Game::plays_on_for_its_people`, `server/src/arena.rs`), and reaches
  the ranks (`Played`) with the places it ended in. Out before your
  teammate and Exit pressed with all four teams in was last, -30 or a
  last's climb; it is now whatever the teammate comes to. A game given up
  (`given_up_places`, below) is left for a game nobody is connected to
  while someone of it is still in the fight, and for the frame the last
  person leaves with no team of theirs in it.
- **`Played::left`**: the accounts of whoever had left the game for good
  before it was rated, filled by every game. **`rank::Tell::Placed { game,
  place, left }`** tells a device that asked (`rank::Ask::Places`) where
  its side came, just before `Changed` (`rate_games`, `place_of`;
  `docs/online.md`, at the top).
- **The plate after a game** (`src/rank.rs`, `spawn_toast`) has a line
  more for a game of Bridge Wars you had left before its end: the game's
  name, **"Your team placed 3rd!"** in the plate's own white, and the SR
  line under it, the plate 11.6 where it is 8 high (`TOAST_HEIGHT_PLACED`,
  mine). The word waits with the change it came with (`Ranked::placed`,
  `news`), so it is shown when the plate is: back in the town with nothing
  else up. Of a game stayed in to its end the place is the panel's to say
  there, and the plate is as it was.

- **Checked**: the server's unit tests (171:
  `whoever_s_app_asked_is_told_where_their_side_came_just_before_what_the_game_did_to_their_rank`,
  `a_game_its_people_have_left_plays_on_for_their_teammate_and_pays_them_as_the_team_comes`).
  Two copies of the desktop build, hidden, against a server on this PC,
  a group of two in one game of Bridge Wars: the one who pressed Exit
  with the other still fighting was told nothing for 25 s, until the
  team was out, and then both were told the same place and the same
  change, and the plate of each said "Your team placed 4th!" over "630
  SR (+30)". Offline, by day and by night, the plate with the line as a
  server would have it told, the driver saying what a server would.
  **Not checked**: a phone.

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
