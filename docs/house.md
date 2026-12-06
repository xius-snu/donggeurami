# Houses: visits, ratings, the board, and pushes

> The account of houses being visited and rated, the House tab of the
> friends' panel, and the pushes to phones that go with them (since
> 2026-11-27). Dated entries, newest first. `CLAUDE.md` has the rules and
> how things stand; the quick chat's half of the same day is in
> `docs/chat-and-text.md`.

## Popularity: the board in its order, a card for it on a house's page; no cards for how many things and how many ratings (2026-12-06)

Hajun, in `todotasks.txt` on 2026-12-05: "also in ur profile page, for the
house stats, i think the number of objects and number of rating stat box
is unnecessary. instead, on the right side of the star avg box, put a
Popularity box, which is a complex calculation that takes the avg rating
and number of ratings ur house received to make some number. and make that
number be the way u sort from greatest to lowest in the leaderboard. and
in the social-> leaderboard panel, instead of the number like 5.0(2) like
avg rating and njmber of rating text, put the complex calculated integer
score number instead". **The board's order is the server's: it changes
with the deploy.** Protocol 29, that day's, as it was.

- **A house's Popularity** (`roundtown_net::house::popularity`, one
  function the server orders the board by and the device shows): its
  stars on average weighted toward three as the board had them (`score`:
  as though it had three more ratings of three stars, so that one rating
  of five is not the best house there is); as a share of the way from the
  worst rating, half a star, to the best, five; **that share cubed**, so
  that how good a house is counts for more than how many said so; **times
  the root of how many ratings it has**, which grows with every one and
  ever more slowly; a hundred times that, rounded. **0 with no ratings,
  never under nothing, and a rating of five added never brings it down**
  (a test goes through every house of up to 400 ratings). The shape and
  its numbers are mine but the cube: **squared until later that day**,
  which had a hundred ratings of two (115) over two of five (76); cubed
  since, the coordinator's call (39 and 56).
- **The board goes by it**, the greatest first (`house::ranked`: by the
  number before it is rounded, then by more ratings, then by the older
  account), and "your own place" with it.
- **Twenty examples** (stars on average, how many ratings, Popularity):

  | Stars | Ratings | Popularity | Squared, until then |
  |---|---|---|---|
  | 5.0 | 1 | 30 | 44 |
  | 0.5 | 1 | 7 | 17 |
  | 3.0 | 1 | 17 | 31 |
  | 5.0 | 2 | 56 | 76 |
  | 4.0 | 3 | 51 | 77 |
  | 4.5 | 5 | 100 | 130 |
  | 3.0 | 10 | 54 | 98 |
  | 4.0 | 10 | 121 | 167 |
  | 5.0 | 10 | 229 | 255 |
  | 4.5 | 20 | 270 | 320 |
  | 2.0 | 100 | 39 | 115 |
  | 3.0 | 100 | 171 | 309 |
  | 4.6 | 50 | 500 | 561 |
  | 4.8 | 50 | 574 | 615 |
  | 4.8 | 100 | 841 | 891 |
  | 5.0 | 100 | 962 | 974 |
  | 1.0 | 200 | 2 | 20 |
  | 4.2 | 300 | 954 | 1,163 |
  | 4.8 | 1,000 | 2,749 | 2,880 |
  | 5.0 | 1,000 | 3,150 | 3,154 |

  Two of five are under fifty of 4.6, a hundred of two under twenty of
  4.5, fifty of 4.8 under a hundred, and those under a hundred of five,
  ten of three under ten of four, and a hundred of two under two of five:
  each a test, as are fifteen of the numbers. A hundred ratings of three
  (171) are under ten of five (229) since the cube, where they were over
  (309 and 255); three hundred of 4.2 (954) under a hundred of five (962).
- **A house's page has five cards** (`friends::house::cards`, on your
  profile and on a house pressed on the board): what stands on it is
  worth, its visitors ever and in the past week, its stars on average,
  and to the right of that its Popularity, no picture on it (mine; the
  worth has the coin, the stars the star). **How many things and how many
  ratings are off** (`friends::house::COUNT_CARDS`): the server sends both
  still, and how many ratings is over the list of them ("Ratings (12)").
- **A row of the board shows the Popularity** where it showed "5.0 (2)",
  in white where that was grey, the number the board goes by; **its small
  stars stay** beside it (mine: they say how good a house is, which the
  number alone hides, a hundred of two and three of five being nearly the
  same number).
- **Nothing new is sent**: each device works the number out of how many
  ratings and their sum, which the board and a house's stats carried
  already, by the same function the server orders by.
- **Checked, cubed** (later that day): `roundtown_net`'s tests (the four
  orders, a hundred of two under two of five, fifteen of the numbers, 0 for
  none, never under nothing, never down for a five, a million fives
  100,000), `roundtown_server`'s board (24 and 23) and the game's card
  ("500"); hidden, against a server on this PC: `e_board.txt` by day and by
  night, 3,150, 2,749, 962 and 954 at the top, and the board of thirty
  773, 760, 747, 520 and your 36 at the 140th, as the cube works them out
  by hand from the driver's rows; `e_board_real.txt` out of the database
  by day, Haru 962, Podo 574, Choco 500, Nabi 270, Dalgi 121, then Hodu
  39, Gomi 30, Dubu 26, Kongi 17 and Mochiko 15, lit as yours, in the order
  the cube gives the database's ratings by hand (Bunni 56 and Sseul 54
  between); your profile's Popularity 15 for one rating of 2.5, and 83
  for the driver's twelve averaging 3.4. Not on a phone.
- **Checked, squared** (the numbers in what follows are the square's):
  `roundtown_net`'s tests (the four orders above, eleven of the
  examples to the number, 0 for none, never under nothing and never down for
  a five over every house of up to 400 ratings, a million ratings; the
  board's order), `roundtown_server`'s (the board as the server orders it),
  the game's (the five cards, their order, pictures and numbers). Hidden
  runs against a server on this PC (`scratch/ranks/`), the pictures
  enlarged: `e_board.txt`, by day and by night, the twenty examples as the
  server would order them, each row its Popularity (3,154, 2,880, 1,163, 974
  at the top), thirty rows and your own place past them, the list dragged,
  and your house with no ratings (a dash and 0), one of five (5.0 and 44)
  and twelve (3.4 and 134); `e_profile_a.txt`, the same cards on the profile
  with the database; `e_rate_a.txt` and `e_rate_b.txt` by day and by night
  (the two ratings taken out of the database between), two copies with the
  server's database, ten made-up rated houses written into it first: Dubu
  rated Mochiko's house 2.5 and Mochiko Dubu's 4.5 (the driver asking as the
  stars' window does; both in `house_ratings` after), both copies' boards in
  the server's new order (Haru 974, Podo 615, Choco 561, Nabi 320, Dalgi 167
  at the top: by the stars weighted toward three, a house of two fives would
  have been fifth), each one's profile its own (2.5 and 28; 4.5 and 41); and
  `e_board_real.txt`, by day and by night, that board out of the database
  flicked to its end: Bunni 76, Gomi 44, Dubu 41, Kongi 31, Mochiko 28, lit
  as yours. **Not checked**: a phone; a board of real houses in production.
- **Mine**: the shape and its numbers but the cube (the coordinator's);
  three ratings of three to weigh the stars with, as the board had them; the
  stars kept on a row, the number white; no picture on the card; one switch
  for both cards; the board's ties by the number before it is rounded, then
  by more ratings.

## Your own house's page on your profile; the friends' third tab the board alone (2026-12-04)

Hajun: "move the social->home->personal my house info page from there to
under the balance in your profile page and in the social->home, instead of
home, put the leaderboard directly with no separate 2 innertab just house
leaderboard right away and make that icon the leaderboard icon instead of
house icon." **In APK 83 (`docs/building.md`). Nothing for the server:
every ask and answer is one there was, and nothing was deployed.**

- **The friends' panel's third tab is the houses' board**
  (`src/friends/house.rs`): its picture along the panel's top is the
  leaderboard's (`icons/leaderboard.png`, the one its own second tab had),
  it opens on "Top 100 houses" at once, and the two tabs it had under the
  panel's own, the person and the leaderboard, are gone from it. Behind a
  switch, `friends::house::INNER_TABS`, off: with it on the tab is as it
  was from 2026-11-27, the house's picture and the person's page first.
- **The board is as it was**: a row to a house, its place, whose, its stars
  and how many ratings, yours lit with "(You)"; further down than the
  hundred, your own row under the list for you alone, or "Your house has
  not been rated yet."; and **a row pressed still shows that house**, its
  name over its cards and ratings and a chevron back (his of 2026-11-27:
  "u can scroll and click each one and u can see the stat & rating of that
  persons house"), your own row too. Gone to again, the tab is the board
  from its top, looking at nobody's (`HouseView::reset`).
- **Your own house's page is on your profile**, under your coins: "My
  House:", the six cards, "Ratings (n)" and the ratings
  (`profile::my_house`; `docs/town-hud.md`, at the top, has it). It is
  drawn with this file's own pieces, which the profile is given
  (`friends::house::cards`, `rating_rows`, `ratings_heading`, each told
  which star to draw with, where they read the friends' panel's view
  before), so a card or a rating changed here is changed in both.

Mine: a house on the board still opened by a press, yours among them; the
tab's two tabs kept behind a switch; the tab still called `Tab::House` in
the code.

Checked: the game's unit tests (727 pass: the tab opening on the board,
and back on it from its top each time it is gone to; `friends`,
`friends::house`); the
desktop build, hidden, against a server on this PC by day and by night:
the tab under the leaderboard's picture, the server's own empty board
("No house has been rated yet.", "Your house has not been rated yet."
under it), and boards written into the device's messages by a throwaway
driver as the server would say them: thirty rows with your own third and
lit, a hundred with your own, the 152nd, under them past the line; your
own row pressed, the server's own answer for it ("Mochi's house", every
card nought) and a made-up one of five ratings, and the chevron back to
the board. Offline, "You are offline. Friends need a connection." under
the three tabs. **Not checked**: a phone; a board of real ratings (the
server's half is untouched).

## +50 coins for the first rating of each house in a season (2026-11-30)

Hajun: "i also want +50 coin for the first time you rate a person's house,
so similar coin animation, except the center should be towards the submit
button when u press submit. only one time for each person's house per
season, so no additional coin reward for rating modification even after
person changed their house."

- **The server pays it** (`server/src/house.rs`): a rating kept, or the
  same as kept, pays its rater `house::RATE_REWARD` (50) if they have not
  been paid for that house this season (`Houses::reward`; the season is
  ranks', `rank::season_at`), and never again that season, changed or not,
  the house changed or not; the next season the first rating, or the same
  rating sent again, pays once more. Paid into the account in the database
  with a line of the coins' history ("house rated", `Bank::credit`, whose
  answer tells the device its balance), or with no database onto the body
  (`pay_rewards`). An app from before, which cannot change a rating, is paid
  for its first as anyone is.
- **What is kept**: the season the rater was last paid for each house, with
  the rating (`house_ratings.rewarded`, added as the server first starts
  with it). The ratings already there count as paid in season 1, when they
  were given: whoever rated a house before there was any pay is paid again
  only from season 2. Nothing new is said: the app sees its balance rise
  by 50 just after its Submit.
- **On the screen** (`src/rating.rs`, `src/coins.rs`; `docs/town-hud.md`,
  at the top): every Submit says the 50 may come, from where Submit is; the
  rise, when it comes within eight seconds, bursts out of there as six
  coins, "+50" over them, and they fly into the coin top left as the number
  counts up.
- `privacy.html` (the website's repository) says it, of the same day: the
  season a rating last paid, and coins for rating a house among the coins'
  history.

My calls: the ratings from before counting as paid this season (so that
nobody changing an old rating is paid for a change); a Submit that changes
nothing paying in a new season as a changed one does; the line of history
"house rated".

**Checked**: the server's tests: `Houses::reward` by seasons and raters;
the database's start reading back the season paid
(`what_was_kept_is_held_again_as_the_server_starts`, and the ignored
database test written for it); and a town of two on the server's own
systems, a first rating paid onto the body and told, a change, the same
again, and a rating of the owner's house changed by a lamp all paid
nothing more. **Two copies against a server on this PC** (hidden, no
database, a throwaway driver taken out again): Dubu on Mochi's plot was
offered the stars at fifteen seconds, gave four, and pressed Submit: the
server "is paid 50 for rating ...'s house, the first time in season 1",
the balance went 1,000 to 1,050, the number top left stayed 1,000 while
six coins burst out of where Submit had been with "+50" over them (below
"Thanks for rating!", clear of it), and counted to 1,026 and 1,050 as they
flew in; Dubu then changed the rating to one and a half: kept, nothing
paid, nothing flown. **Not checked**: a phone.

## Your rating shown on a house you rated, and changed from there (2026-11-30)

Hajun: "right now, when u visit a house u already rated, u dont see any
rating bar. so if u visit a house u already rated, it should show like "You
rated this house:" and the star rating u gave in the same bottom middle
part. and a pencil icon on the right and if u press it or the star it
brings the rating panel so u can modify ur rating. also this should be the
same way u rate a house that has been changed, so instead of a blank rating
panel for a house u rated before but changed, it should show like u already
rated this house, and u can edit ur rating."

- **On a house you have rated**, fifteen seconds on its plot, as for one
  you have not: the same plate at the bottom middle says **"You rated this
  house:"** (`words.house.you_rated`), your stars under it as you gave
  them, by halves, and **a pencil on their right** (`colours.house.pencil`,
  white; drawn as solid as the one beside your title in your profile).
- **A press anywhere on the plate**, the pencil or the stars, opens the
  rating's window as it was, **with your stars and your words already in
  it**, to change; Submit keeps the change ("Thanks for rating!"), and
  Cancel, or a press off the window, leaves your rating as it was. Once you
  have rated, the plate stays, with your rating as it is now (it used to
  go).
- **A house changed since you rated it** is shown the same way, with the
  rating you gave it before, instead of five blank stars. Submit, changed
  or not, keeps it for the land as it stands now.
- **The server** (`server/src/house.rs`): such an app is offered every
  house it stays on long enough, its rating with it (`house::Tell::Offer`),
  and may rate again whenever it is offered, as often as it likes
  (`Houses::give`); the same stars and words for the same land are nothing
  to keep. **The owner is told** of a rating as before ("Someone just rated
  your house", across the screen or pushed), but of the same person's again
  only five minutes after they were last told of it (`house::RATED_AGAIN`);
  every change is kept, and the House tab shows the latest, newest first.
- What is said, and why old apps are untouched: `docs/online.md`, at the
  top. An app from before (APK 66 and older) goes on as it was: nothing on
  land it rated as it stands, blank stars on land changed since.

Calls that were mine: the same fifteen seconds for the plate as for the
stars; the whole plate one press, rather than the pencil and each star
apart (Hajun's "press it or the star" read as either opening the window,
and a star pressed does not set the stars, which would change your rating
by opening it); your words in the window too, not only the stars; the
plate staying after Submit, with the new rating; no word on the plate that
the house has changed since (he asked for it to look the same); the
owner told again after five minutes, the number his for visits, so that a
rating changed back and forth cannot buzz a phone; the pencil's size and
colour; a Submit with nothing changed thanked and kept as nothing; and the
line across the screen ("Thanks for rating!") taken down as the window
opens, which it covered when the plate, staying, was pressed again at once.

Checked: the tests. `roundtown_net`: the two new variants on the wire after
everything an app from before knows, and back. The server's: `Houses::give`
(kept, the same, refused to an app from before, the owner told again only
five minutes on, the same stars for changed land kept with it); and a town
of three on the server's own systems, `track` and `hear` run as the server
runs them: an app that shows its rating and one from before, both having
rated the land as it stands, at fifteen seconds the first offered its
rating and the other nothing; the first changing it twice, the owner told
once; the other refused; off the plot, the first's plate taken away; the
owner putting a lamp down, and both back: the first shown its rating for
the changed land, the other the blank stars, as it always was, and its
rating of the changed land kept. The game's: the window opened from the
plate with the rating in it, words and all, and on a house not rated by a
star's half alone. Whole suites: `roundtown_net` 335, the server's 153,
the game's 649, all passing. Clippy has nothing in the new code (the
game's `--tests` stops on errors in `hud.rs` and `settings.rs` tests from
before).

**Two copies against a server on this PC** (hidden, no database, a
throwaway driver taken out again), twice: Dubu on Mochi's plot had, at
fifteen seconds, the blank stars ("Rate Mochi's house"), and gave 3.5 with
Cute and Cozy; the plate then said "You rated this house:" over three and a
half stars and the pencil (enlarged: the pencil whole, leaning up to the
right, white on the plate); a press on its stars opened the window at 3.5,
Cute and Cozy lit; 4.5 and Cozy let go, Submit: the plate at 4.5, the server
kept 9 halves, and Mochi had "Someone just rated your house!" once, not for
the change. Off the plot, the plate went; Mochi put a lamp down; back on, at
fifteen seconds the plate again, 4.5, for the changed land; a press on the
pencil itself opened the window at 4.5 with Cute; Cancel left it as it was.

**Not checked**: anything on a phone; the server on the VM (**not
deployed**: the same tree has another session's Bridge Wars work, protocol
28, in `shared/`, so a server built from it now would turn away APK 66 and
older; it goes with an APK, at Hajun's word); **in no APK**; an app from
before against the new server other than in the server's tests; a push of
a changed rating arriving on a phone. **Since: deployed at 07:49 UTC on
2026-11-30 and in APK 67**, with protocol 28 (`docs/building.md`).

## A visit tells again after five minutes, and every visit is pushed (2026-11-28)

Hajun, told the rules (a visit counted and told once an hour for each
visitor and house, an owner's phone pushed about visits at most every two
minutes): "The once an hour rule and 2 minute limit is too much i think,
what would be the minimum"; offered both off (a push every time someone
steps off and on again, and the visitor counts with it) or five minutes and
no limit to an owner, "yep do that 5 minutes instead of an hour."

- **The same visitor counts, and tells, again on the same house five
  minutes on** (`house::VISIT_AGAIN` 300, from 3,600): a friend who goes
  and comes back is told of again; someone stepping on and off the plot's
  edge is not, nor counted again in the visitors.
- **No least time between pushes to one owner** (`house::VISIT_PUSH_GAP`
  0, from 120; the mechanism kept behind it): three friends arriving
  together are three pushes, each with its name.
- Unchanged: ten seconds on foot together is a visit; nothing pushed to an
  app that is open (told across the screen instead); ratings as they were.
  The visitor counts stay one number with the pushes (mine: offered keeping
  the stats to once an hour apart from the pushes, not asked for).

Checked: `cargo test -p roundtown_net` (311) and `-p roundtown_server`
(144; the test of what is kept read back as the server starts now has its
visitor a minute back, not ten). **The server's alone**: nothing sent
changed, protocol 27 still, no APK. Deployed at 05:37:38 UTC (sha1
1c8cf09d, the same on the VM; the one before, ffadb090, kept as
`roundtown-server.prev-2026-11-28`; nobody connected, Hajun's two test
accounts having left at 05:25; "pushes go to iPhones and Android phones"
as it started; this PC's own account came online after, journal clean).
Seen in the journal before it: his two accounts' visits to each other
logged, a token each in `push_tokens` (one Android, one iPhone), and no
push refused by Apple or Google. Not checked: a push seen arriving.

## "My House:" over your stats, and net worth as 28.2K (later on 2026-11-27)

Hajun, after APK 62: "in the house page, in my house stat page, i need text
above the stat boxes "My House:" and also for the numbe rin" ... "number in
the net worth thing, make it like 28.2K or 29.3M".

- **"My House:"** (`words.house.my_house`) stands over the six cards on
  the person's tab, in the panel's heading style, as "Ratings (n)" stands
  over the ratings; someone else's house from the board keeps its name and
  the chevron instead (mine: he asked of his own page).
- **Net worth** (`friends::house::worth`): as it is under a thousand, and
  past that in thousands, millions or billions to a tenth, in whichever
  keeps it under a thousand once rounded: 28.2K, 29.3M, 1.0K, and 1.0M
  where 999.95 thousand would round to 1000.0K. Always the tenth, as his
  examples have it (mine: "1.0K" rather than "1K"). The other cards are as
  they were.

Checked: the game's tests (`friends::house`, the numbers' cases); the
desktop build, hidden, against a server on this PC: the heading over the
cards (a new account's, all nought). **Not in an APK; nothing for the
server.**

## Visits, ratings, the House tab and pushes (2026-11-27)

In APK 62, and on the server deployed at 13:40:57 UTC that day (protocol
27; `docs/building.md`), at Hajun's "build apk and push". Pushes wait for
his keys (below).

Hajun, in one message with the quick chat's changes:

> add push notification for both android and ios - whenever someone visits
> your plot (stay for more than 10 seconds) it will send a push
> notification to you like "username is visiting your house. Go say hi!"
> after 15 seconds of staying on the plot, if you've never rated that
> persons plot's version before (if theyve modified the house after uve
> rated it, u can rate it again) u will get 5 stars at the bottom middle of
> ur screen, and when u tap it/select ur star, it will bring up a popup
> menu, with the star count that u tapped on the top (u can tap again to
> modify ur star betwen 0.5~5star with 0.5 increment) and also a list of
> rating adjectives that u can choose like "cute" "cool" "interesting"
> "pretty" "fancy" "good view" "amazing" "ugly" etc. and u can choose 0~ or
> up to 3 adjectives, and then at the bottom left u have cancel button in
> red and submit button in greeen on right. and that will give push
> notification to the owner like "Someone just rated your house. Open the
> app to see what rating they gave you!" and in the social tab, as the 3rd
> tab after the messages tab, it can be a house tab with a house icon and
> it has basic info about your house at the top like your house net worth,
> how many objects you have in your house, how many total visitors you got
> till now, how many visitors you got in the past 7 days, total amount of
> ratings you got, your total average rating, and then below it it can be a
> list of the ratings that ppl gave you where u can see their username and
> the star rating they gave u and the adjectives they chose.
>
> in the social popup, in the home tab, at the top i actually want another
> tab selector with 2 tabs (user icon on left, which is the thing i said
> before of stats and ratings of your own house, and leader board icon on
> the right). and in the leaderboard icon tab, u can see a global
> leaderboard of the best rated house that shows the top 100, and if you
> are in the top 100 ur name is on there, but if ur like top 101+ then it
> just shows u that ur place is top 101 on your side at the bottom, but not
> to anyone else, only the top 100 is shown to everyone. and for the top
> 100, u can scroll and click each one and u can see the stat & rating of
> that persons house, similar to how u see your own stat.
>
> keep the style of these new ui's as similar to the existing style as
> possible like the social panel and the inventory panel.

### What it does

- **Who is on whose plot is the server's to say** (`server/src/house.rs`,
  `track`, twice a second). Every plot is a 24 m square, turned as the map
  has it: their turns are written in `roundtown_net::house::TURNS` beside
  `land::HOMES`, and a test of the game's holds both to the map
  (`land::tests::the_square_the_server_takes_for_each_plot_is_the_map_s`).
  Whoever is online, in the town, on foot (not in a car nor on a bus) and
  inside the square of a plot whose land is someone else's
  (`Estate::owner`: whoever of the channel has it, here or away, or had it
  a moment ago, or whose real land fills it; never a made-up lot, never a
  bare plot) is staying there.
- **Ten seconds there is a visit** (`house::VISIT_SECS`): counted, and its
  owner told, "{name} is visiting your house. Go say hi!": across their
  screen if their app is open, pushed to their phone if not. **The same
  visitor counts again on the same house only an hour on**
  (`VISIT_AGAIN`), and **an owner's phone is pushed about visits at most
  once every two minutes** (`VISIT_PUSH_GAP`; every visit still counts).
  (Five minutes and no limit since 2026-11-28, above.)
- **Fifteen seconds there offers the stars** (`RATE_SECS`, `Tell::House
  (MayRate)`), unless the visitor has rated that land as it stands: the
  server keeps with every rating a print of what stands on the plot and
  its paint (`house::land_print`, FNV-1a over it all), and offers again
  once anything is put down, moved, turned, taken back or painted. Walking
  off takes the offer back; a rating sent up to two minutes after still
  counts (`OFFER_STANDS`).
- **The stars** (`src/rating.rs`) stand at the bottom middle of the
  screen on a plate of the buttons' grey, "Rate {name}'s house" over them.
  Each star is two halves to press: the left half is that star less a
  half. A press opens **the window**: the five stars along its top, big,
  pressed again by halves to change them, the number beside them; "Pick up
  to 3 words"; sixteen words in four rows of four, a press choosing one
  (gold) and another letting it go, a fourth doing nothing; Cancel (the
  window's dark red) bottom left and Submit (its green) bottom right. A
  press outside the window, or Escape, is Cancel. While it is up you stand
  still (`hud::DialogUp`). Submit sends `house::Ask::Rate`; the server
  keeps it, takes the stars away, says "Thanks for rating!", and tells the
  owner "Someone just rated your house!" across their screen, or pushes
  "Someone just rated your house. Open the app to see what rating they
  gave you!" to their phone.
- **One rating to a rater and a house**: a rating given again, for land
  changed since, takes the place of the one before.
- **The House tab** (`src/friends/house.rs`) is the third along the
  panel's top, Material's house. Under the panel's own tabs, two more,
  each half the width: the person and the leaderboard. **The person**: six
  cards in a row (net worth with the coin, objects, visitors, past 7 days,
  ratings, average with the star), and under them "Ratings (n)", the
  newest first: who (name and tag), their words under their name, five
  small stars and the number. **The leaderboard**: "Top 100 houses", a row
  to each, its place, whose, five small stars by the average rounded to a
  half, the average and how many ratings; your own row lit (the window's
  `row_mine`) with "(You)". A press on a row shows that house as yours is
  shown, its name over it and a chevron back. **Further down than a
  hundred**, your own row stands under the list, apart from it, for you
  alone (the server sends it only to you, `Board::mine`); with your house
  not rated at all, "Your house has not been rated yet." there instead.
  Everything in the tab is asked for as it is shown, and nothing is kept
  offline ("You are offline. Friends need a connection.").
- **The board's order** (`house::score`, `ranked`): the average weighted
  toward three stars as though every house had three more ratings of
  three, so that one five-star rating is not the best house in the game;
  then more ratings first; then the older account. Accounts deleted are
  left out of everything at once (by `social`'s own copy), and their rows
  go with them in the database (`ON DELETE CASCADE`).
- **What is kept**: three tables made by the server as it starts
  (`house::SCHEMA`, after the accounts'), written by a thread of the
  module's own with its own connection: `house_visits (owner, visitor,
  at)`, `house_ratings (rater, owner, halves, words, land, at)` (words as a
  bit to each, `words_to_bits`), `push_tokens (player, platform, token,
  at)`, a token being one account's at a time. All of it is read as the
  server starts; without a database it lasts as long as the server runs.
  None of it touches `accounts.rs`.

### Pushes

- **The server sends them** (`server/src/push.rs`), only to an owner whose
  app is not open (connected means open: a phone drops its connection as
  its app goes to the background); with it open, the same words go across
  their screen instead. **By curl**, the VM's own (Ubuntu's speaks HTTP/2,
  which Apple's service asks for), on a thread of its own; what curl is
  told, bearers among it, goes on its standard input, never its command
  line. The bearers are signed in plain Rust (`p256` for Apple's ES256,
  `rsa` for Google's RS256, `base64`), because the server is built for the
  VM with no C compiler (`deploy.sh`): it still cross-compiles, checked.
  A later push of the same kind replaces the one before on the phone
  (APNs' collapse id, FCM's tag: "visit", "rated"). A token a service says
  is nobody's (APNs 410 or BadDeviceToken, FCM 404 or UNREGISTERED) is
  forgotten. **Without the keys nothing is pushed**, and the server logs
  each push it would have sent ("a push to … with nothing set up to send
  it").
- **Android** (`MainActivity`, `src/push.rs`): Firebase Cloud Messaging
  24.0.0. As the app opens it makes the channel "Your house" and asks
  Firebase for the phone's token, which it hands to the game a byte at a
  time (`pushTokenBegin`, `pushTokenByte`, `pushTokenEnd`); the game tells
  the server as it comes online. The first time you stand in the town
  online after the app opens, the game has the activity ask Android 13 and
  later whether word may be shown (`pushWanted`, `POST_NOTIFICATIONS`).
  The small icon is Material's house, white (`res/drawable/
  ic_notification.xml`), tinted the stars' gold. **The Gradle plugin is
  applied only if `mobile/android/app/google-services.json` is there**, so
  the app builds and plays without it, just never given a token.
- **iPhone** (`src/push.rs`, `mod ios`; `mobile/ios/RoundTown.entitlements`,
  `aps-environment` production, named in `project.yml`): winit gives UIKit
  no app delegate, so the game sets one of its own (`PushDelegate`, an
  Objective-C class declared with `objc2` 0.5, the version winit already
  builds there) that hears the token and nothing else, at the same moment
  Android's question is asked; and asks `UNUserNotificationCenter` for
  alerts, sounds and badges. **Type-checked only, never run**: if it goes
  wrong, the phone's `log.txt` says so first ("Apple has given this phone
  its token", "no push token from Apple: …").
- On desktop `RT_PUSH_TOKEN=android:<token>` or `ios:<token>` makes up a
  token, for trying the server's side.

### Setting the pushes up (Hajun's, once)

**Done on 2026-11-28**, all but the builds of step 4, by an agent of
Hajun's from instructions written here. Apple: Push Notifications on, the
App Store profile removed, a key "RoundTown APNs" (Sandbox & Production,
team scoped). Firebase, on Hajun's Google account for the cloud: the
project `donggeurami-town` on the free plan, Gemini and Analytics off, the
Android app `town.donggeurami.app` with no SHA-1, FCM's API (V1) on and
the old one off, `google-services.json` and the Admin SDK's key. Here:
`google-services.json` put in `mobile/android/app/` (git-ignored; Gradle's
`processReleaseGoogleServices` reads it, project `donggeurami-town`); both
keys put on the VM, which was restarted at 16:49 and again at 16:53 UTC on
the 27th, nobody on: "pushes go to iPhones and Android phones", this PC's
account online after each; and each key tried by a request signed on the
VM to a made-up device (Apple `BadDeviceToken`, FCM `INVALID_ARGUMENT`:
both accepted the key). APK 64 is the first built with the file; left:
the iPhone's next build. To see that a phone has its token, look in the
database (`push_tokens`, against its account): the server logs nothing
when one comes or a push goes through, only a failure ("Firebase said
... to a push", "Google's sign-in said ...").

None of this could be done from here: each needs Hajun's own accounts.

1. **Firebase** (Android): at console.firebase.google.com, a project
   (any name), and in it an Android app with the package name
   `town.donggeurami.app`. Download its `google-services.json` into
   `mobile/android/app/` (it is in `.gitignore`: the repository is
   public). Then, in the project's settings, Service accounts, "Generate
   new private key": a JSON file that is the server's key. **Never put it
   in the repository.**
2. **Apple** (iPhone), at developer.apple.com, Certificates, Identifiers
   & Profiles: under Identifiers, `town.donggeurami.app`, tick **Push
   Notifications** and save; under Profiles, delete the App Store profile
   of `town.donggeurami.app`, so that Codemagic makes a new one with push in
   it at the next build (**until both are done, the next `ios-*` tag fails
   at signing**, the app now asking for `aps-environment`); under Keys, a
   new key with **Apple Push Notifications service (APNs)**, its `.p8`
   downloaded (once only), its Key ID, and the Team ID (Membership).
3. **The VM**: the two files in `/etc/roundtown/` (`fcm.json`,
   `AuthKey_XXXXXXXXXX.p8`), owned by root and readable by the group
   `roundtown` (`chmod 640`), and in `/etc/roundtown/env`:
   `RT_FCM=/etc/roundtown/fcm.json`, `RT_APNS_KEY=/etc/roundtown/
   AuthKey_XXXXXXXXXX.p8`, `RT_APNS_KEY_ID=XXXXXXXXXX`,
   `RT_APNS_TEAM=YYYYYYYYYY`; then a restart (`systemctl restart
   roundtown-server`). The log says "pushes go to iPhones and Android
   phones" as it starts. `curl -V` on the VM has to list HTTP2.
4. A new APK, built with the `google-services.json` in place; and the
   `ios-*` tag, after step 2.

### Calls that were mine

- **One rating to a rater and a house**, the latest; ratings ranked by an
  average weighted toward three stars over three ratings; ties by more
  ratings, then the older account.
- **A visit counts once an hour** for the same visitor and house; pushes
  about visits at most every two minutes to one owner (five minutes and
  none since 2026-11-28, Hajun's); nothing pushed to
  an owner whose app is open (told across the screen instead), and the
  same words across the screen ("Someone just rated your house!" there,
  the push's second sentence being about opening the app).
- "Thanks for rating!" across the rater's screen; "Rate {name}'s house"
  over the stars; the number beside the window's stars; a press outside
  the window is Cancel; a fourth word does nothing.
- **The words**: Hajun's eight first, in his order (Cute, Cool,
  Interesting, Pretty, Fancy, Good view, Amazing, Ugly), then eight of
  mine: Cozy, Creative, Unique, Spacious, Colorful, Relaxing, Messy,
  Boring. Four rows of four.
- Visits are counted as visits, not as people: a friend coming back the
  next day counts again.
- The plot is its own 24 m square, not the 17 m circle the server used
  for taking plots; in a car or on a bus nothing counts.
- When the phone is asked whether word may be shown: the first time you
  stand in the town online after the app opens. The channel's name, "Your
  house". The icon, Material's house, and the gold.
- Firebase Messaging 24.0.0, the last for compileSdk 34; no analytics.
- Push by the VM's curl rather than TLS in the server: no C compiler.

### Checked

Unit tests: `roundtown_net` (the squares against each other and the old
circle, words, the board's order, the land's print, tokens; `Estate::owner`),
the server's (visits once an hour and the week, a rating replaced and the
deleted left out, a token one account's, what is kept read back; the
bearers for Apple and Google signed and verified with keys made in the
test), the game's (the stars by halves, three words, the file's sixteen
words; the House tab's numbers and its back and forth; the squares against
the map). The server cross-compiles for the VM. Android's Java compiles
against Firebase (`gradlew :app:compileReleaseJavaWithJavac`). The
iPhone's build type-checks (`mobile/ios/check_on_windows.sh`). Clippy has
nothing in the new code. Whole suites: `roundtown_net` 310, the server 142,
the game 630.

**Three copies against a server on this PC** (no database, hidden, a
throwaway driver taken out again, `RT_PUSH_TOKEN` made up for the owner):
Mochi said "Hi!" (the fan in two columns; the bubble over her head and
"Mochi: Hi!" in both copies' chat); Dubu walked onto Mochi's plot; ten
seconds on, the server counted the visit and Mochi, online, had "Dubu is
visiting your house. Go say hi!" across her screen and no push; at 15.3 s
Dubu had the stars ("Rate Mochi's house"); a press on the fourth star's
right half opened the window at 4.0, Cute and Cozy were chosen, the fourth
star's left half made it 3.5, Submit: the server kept 7 halves, Dubu's
stars went with "Thanks for rating!", and Mochi had "Someone just rated
your house!"; Dubu said "Nice house!", over his head for Mochi too. Mochi's
House tab: 0 coins, 0 objects, 1 visitor, 1 in the week, 1 rating, 3.5,
and Dubu#… with "Cute · Cozy" and three and a half stars; the board, "#1
Mochi (You) 3.5 (1)" lit; a press on it, "Mochi's house" with a chevron
back. Mochi then quit, and a third copy, Bori, stood on her plot (kept for
her a while, `land::GRACE`): the visit counted and the server pushed, as
far as it can without keys ("a push to test-tok (Android), with nothing set
up to send it: Bori is visiting your house. Go say hi!"), and Bori had the
stars for Mochi's land. Seen in the pictures and put right: the words three
to a row (now four), and the bubble's words smaller than the names over
heads (now half as big again as a name, and never bigger on the screen
than from 8 m, as a name).

**Not checked**: anything on a phone; a push actually delivered (no
Firebase project, no APNs key yet); the iPhone's code, which is only
type-checked; real accounts and the database on the VM (the tables have
not been made against Postgres yet); more than a hundred houses on the
board.
