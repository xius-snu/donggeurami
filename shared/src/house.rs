//! Houses (since 2026-11-27; Hajun: "whenever someone visits your plot (stay
//! for more than 10 seconds) it will send a push notification to you like
//! "username is visiting your house. Go say hi!" after 15 seconds of
//! staying on the plot, if you've never rated that persons plot's version
//! before (if theyve modified the house after uve rated it, u can rate it
//! again) u will get 5 stars at the bottom middle of ur screen ... and in
//! the social tab ... a house tab ... a global leaderboard of the best rated
//! house that shows the top 100").
//!
//! **A visit** is someone standing on the plot of someone else's land in
//! the town ([`on_plot`]: the plot's own square, which the server goes by,
//! having no map) for [`VISIT_SECS`] together: its owner is told so, by a
//! push to their phone while they are away from the game and across their
//! screen while they are in it ([`VISITING`]), and it counts toward their
//! visitors. The same visitor counts again, and tells again, once
//! [`VISIT_AGAIN`] has gone by since they last did (mine).
//!
//! **A rating** is half a star to five, by halves ([`HALVES_MOST`]), and up
//! to [`WORDS_MOST`] of the [`WORDS`] words there are to say what the land
//! is like, each by its number (the game's `assets/ui.ron` has the words,
//! `words.house.adjectives`, in this order). Someone who has stood on
//! someone's plot [`RATE_SECS`] may rate their land **as it stands**: the
//! server keeps with each rating a print of the land it was given for
//! ([`land_print`]), and offers the stars again once what stands there, or
//! its paint, is no longer what was rated. **One rating to a rater and a
//! house**: a rating given again takes the place of the one before (mine),
//! so that someone who rates every change counts once. **The first in a
//! season pays its rater** [`RATE_REWARD`] coins (since 2026-11-30).
//!
//! **Your rating, shown and changed** (since 2026-11-30; Hajun: "if u visit
//! a house u already rated, it should show like "You rated this house:" and
//! the star rating u gave in the same bottom middle part. and a pencil icon
//! on the right and if u press it or the star it brings the rating panel so
//! u can modify ur rating. also this should be the same way u rate a house
//! that has been changed, so instead of a blank rating panel for a house u
//! rated before but changed, it should show like u already rated this
//! house, and u can edit ur rating"): an app that asks ([`Ask::Mine`]) is
//! offered the stars on every house it stands on long enough, with the
//! rating it gave it, if it gave one ([`Tell::Offer`], [`Offer::yours`]),
//! the land as it stands or not; and may change that rating whenever it is
//! offered it. Its owner is told again of a rating changed no sooner than
//! [`RATED_AGAIN`] after they were last told of that rater's (mine). An app
//! from before goes on as it always did.
//!
//! **The board** ranks every house that has been rated by its
//! **Popularity** (since 2026-12-06, Hajun's; by its stars until then,
//! [`score`]): one whole number of its stars on average and how many
//! ratings it has ([`popularity`]), the greatest first, the top [`BOARD`]
//! shown to everyone, and to whoever is further down, their own place as
//! well. The device works the number out of what the board and a house's
//! stats say already, by the same function: nothing new is sent.
//!
//! What is asked and told is [`Ask`] and [`Tell`], inside
//! [`super::Ask::House`] and [`super::Tell::House`]: only to a device that
//! has asked to be told ([`Ask::Watch`]).

use bevy::math::Vec2;
use serde::{Deserialize, Serialize};

use crate::At;
use crate::bag::{Paint, Standing};

/// How long someone has to stand on the plot of someone else's land, all
/// together, for it to be a visit, and for them to be offered to rate it, in
/// seconds: Hajun's numbers.
pub const VISIT_SECS: f32 = 10.0;
pub const RATE_SECS: f32 = 15.0;

/// How long after a visit that counted the same visitor counts again on the
/// same house, and its owner is told again, in seconds: five minutes, so
/// that a friend come back is told of again and someone stepping on and off
/// the edge is not (Hajun, 2026-11-28, of the hour it was: "too much"; "5
/// minutes instead of an hour").
pub const VISIT_AGAIN: f64 = 300.0;

/// The least time between two pushes to one owner about visits, in seconds.
/// None since 2026-11-28 (it was two minutes, which Hajun found "too much"):
/// three friends arriving together are three pushes, each with its name.
/// Each visit counts all the same.
pub const VISIT_PUSH_GAP: f64 = 0.0;

/// How long after the owner of a house was told of someone's rating of it
/// (across their screen, or pushed) they are told of that someone's again,
/// changed, in seconds: five minutes, as a visit tells again
/// ([`VISIT_AGAIN`]), so that nobody can buzz someone's phone by changing
/// their stars back and forth (since 2026-11-30, when a rating could first
/// be changed whenever its rater is offered it; mine). Each change is kept
/// all the same.
pub const RATED_AGAIN: f64 = 300.0;

/// How long an offer to rate stands once its visitor has walked off the
/// plot, in seconds: a rating sent just as they went, or as the plot was
/// given to someone else, still counts.
pub const OFFER_STANDS: f64 = 120.0;

/// What the first rating someone gives a house in a season pays them, in
/// coins: once a season for each house, however often the rating is changed
/// after and whatever is done to the house meanwhile (Hajun, 2026-11-30: "i
/// also want +50 coin for the first time you rate a person's house ... only
/// one time for each person's house per season, so no additional coin
/// reward for rating modification even after person changed their house").
/// The season is ranks' ([`crate::rank::season_at`]). Paid by the server,
/// with a line of the coins' history; nothing new is said for it: the
/// device sees its balance go up by this much just after a Submit.
pub const RATE_REWARD: u32 = 50;

/// A rating's stars, in halves of a star: half a star at the least, five at
/// the most (Hajun: "u can tap again to modify ur star betwen 0.5~5star
/// with 0.5 increment").
pub const HALVES_LEAST: u8 = 1;
pub const HALVES_MOST: u8 = 10;

/// How many words there are to choose from, and how many one rating may
/// have ("u can choose 0~ or up to 3 adjectives").
pub const WORDS: usize = 16;
pub const WORDS_MOST: usize = 3;

/// How many houses the board shows everyone ("shows the top 100").
pub const BOARD: usize = 100;

/// The most ratings sent with a house's stats, the newest first. Mine.
pub const LISTED_MOST: usize = 100;

/// A week, in seconds: what "the past 7 days" of visitors goes back.
pub const WEEK: f64 = 7.0 * 86_400.0;

/// How a house's stars are weighted ([`score`]): as though it had
/// [`PRIOR`] more ratings of [`PRIOR_STARS`]. Mine.
pub const PRIOR: f64 = 3.0;
pub const PRIOR_STARS: f64 = 3.0;
/// What [`popularity`] is scaled by, so that its numbers read as tens for
/// a house rated once or twice and as thousands for one rated a thousand
/// times. Mine.
pub const POPULARITY_SCALE: f64 = 100.0;

/// How far a plot reaches each way from its middle, along its own sides, in
/// metres: every plot of the town is 24 m square.
pub const PLOT_HALF: f32 = 12.0;

/// How far each plot is turned about the upright, in degrees, by Hajun's
/// numbers for them ([`crate::land::HOMES`]): its sides run along the
/// game's x and z axes turned this much. The twelve round the pond and the
/// plots along the streets are square to the world; the corners of each
/// ring are not. A test of the game's holds these to the map.
pub const TURNS: [f32; crate::land::PLOTS] = [
    // 1 to 12: round the pond, the four corner ones on the diagonals.
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 45.0, 45.0, 45.0, 45.0, //
    // 13 to 28.
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 55.0, 55.0, 55.0, 55.0, 35.0, 35.0, 35.0, 35.0, //
    // 29 to 48: the outer ring.
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 60.0, 60.0, 60.0, 60.0, 30.0, 30.0, 30.0, 30.0, 45.0, 45.0, 45.0, 45.0,
];

/// Whether someone standing `at`, across the ground (x and z), is on the
/// plot numbered `plot` ([`crate::land::HOMES`]): within its square, its
/// edges too. Nowhere is on two plots.
pub fn on_plot(plot: usize, at: Vec2) -> bool {
    let (Some(&home), Some(&turn)) = (crate::land::HOMES.get(plot), TURNS.get(plot)) else {
        return false;
    };
    let from = at - Vec2::from(home);
    let (sin, cos) = turn.to_radians().sin_cos();
    // Into the plot's own axes: turned back by its turn.
    let along = Vec2::new(from.x * cos + from.y * sin, -from.x * sin + from.y * cos);
    along.x.abs() <= PLOT_HALF && along.y.abs() <= PLOT_HALF
}

/// The plot someone standing `at` is on, if any ([`on_plot`]).
pub fn plot_under(at: Vec2) -> Option<usize> {
    (0..crate::land::PLOTS).find(|&plot| on_plot(plot, at))
}

/// Whether `halves` is a rating's stars: half a star to five.
pub fn halves_ok(halves: u8) -> bool {
    (HALVES_LEAST..=HALVES_MOST).contains(&halves)
}

/// The words chosen for a rating as they are kept, if they are some: each a
/// word there is, none twice, and no more than [`WORDS_MOST`]; in order.
pub fn chosen(words: &[u8]) -> Option<Vec<u8>> {
    let mut kept: Vec<u8> = words.to_vec();
    kept.sort_unstable();
    kept.dedup();
    (kept.len() == words.len() && kept.len() <= WORDS_MOST && kept.iter().all(|&word| usize::from(word) < WORDS))
        .then_some(kept)
}

/// The words `chosen` as one number, a bit to each: how they are kept in
/// the database.
pub fn words_to_bits(chosen: &[u8]) -> u32 {
    chosen.iter().filter(|&&word| usize::from(word) < WORDS).fold(0, |bits, &word| bits | 1 << word)
}

/// The words a number kept in the database stands for ([`words_to_bits`]),
/// in order.
pub fn bits_to_words(bits: u32) -> Vec<u8> {
    (0..WORDS as u8).filter(|&word| bits & 1 << word != 0).take(WORDS_MOST).collect()
}

/// The stars of `count` ratings whose halves come to `sum`, on average: 0
/// with none.
pub fn average(count: u32, sum: u32) -> f32 {
    if count == 0 { 0.0 } else { sum as f32 / count as f32 / 2.0 }
}

/// A house's stars, of `count` ratings whose halves come to `sum`, on
/// average as though it had [`PRIOR`] more ratings of [`PRIOR_STARS`] (the
/// "Bayesian average" of the stores' charts), so that a house rated once,
/// five stars, is not above one rated forty times, four and a half. What
/// ranked the board until 2026-12-06, and what [`popularity`] is made of.
pub fn score(count: u32, sum: u32) -> f64 {
    let stars = f64::from(sum) / 2.0;
    (stars + PRIOR * PRIOR_STARS) / (f64::from(count) + PRIOR)
}

/// **A house's Popularity**, of `count` ratings whose halves come to `sum`
/// (since 2026-12-06; Hajun, 2026-12-05: "on the right side of the star avg
/// box, put a Popularity box, which is a complex calculation that takes
/// the avg rating and number of ratings ur house received to make some
/// number. and make that number be the way u sort from greatest to lowest
/// in the leaderboard"): its stars on average as [`score`] weighs them,
/// as a share of the way from the worst a rating can be, half a star, to
/// the best, five; **that share cubed**, so that how good it is counts for
/// more than how many said so (squared until later on 2026-12-06, which had
/// a hundred ratings of two over two of five; cubed, the coordinator's
/// call); **times the root of how many ratings it has**, which grows with
/// every one and ever more slowly; and [`POPULARITY_SCALE`] times that,
/// rounded ([`popular`]). The rest of the shape is mine. Two ratings of
/// five come to 56 and fifty of 4.6 to 500; a hundred of two to 39 and
/// twenty of 4.5 to 270; fifty of 4.8 to 574, a hundred to 841, and a
/// hundred of five to 962; ten of three to 54 and ten of four to 121.
/// **None, 0**; never under nothing; and a rating of five added never
/// brings it down, the weighted stars being under five whatever they are.
pub fn popularity(count: u32, sum: u32) -> u32 {
    popular(count, sum).round() as u32
}

/// [`popularity`] before it is rounded: what the board is ordered by, so
/// that houses of the same whole number stand in the order of what each
/// was rounded from.
pub fn popular(count: u32, sum: u32) -> f64 {
    if count == 0 {
        return 0.0;
    }
    let (worst, best) = (f64::from(HALVES_LEAST) / 2.0, f64::from(HALVES_MOST) / 2.0);
    let good = ((score(count, sum) - worst) / (best - worst)).clamp(0.0, 1.0);
    POPULARITY_SCALE * good.powi(3) * f64::from(count).sqrt()
}

/// `houses`, each an account and the count and sum of its ratings, in the
/// board's order: the most popular first ([`popular`]; the best [`score`]
/// first, until 2026-12-06), then the most ratings, then the oldest
/// account. Those never rated are left out.
pub fn ranked(mut houses: Vec<(u64, u32, u32)>) -> Vec<(u64, u32, u32)> {
    houses.retain(|&(_, count, _)| count > 0);
    houses.sort_by(|a, b| {
        popular(b.1, b.2)
            .total_cmp(&popular(a.1, a.2))
            .then(b.1.cmp(&a.1))
            .then(a.0.cmp(&b.0))
    });
    houses
}

/// A print of what stands on a plot, and its paint: the same for land that
/// is the same, and another, nearly always, for land any of which has been
/// put down, moved, turned, taken back or painted. FNV-1a over everything
/// of it, in order, so that the server finds the same print for the same
/// land from one run to the next.
pub fn land_print(stands: &[Standing], paints: &[Paint]) -> u64 {
    let mut print = Fnv::new();
    print.number(stands.len() as u64);
    for stood in stands {
        print.number(u64::from(stood.id));
        print.bytes(stood.kind.as_bytes());
        match stood.at {
            At::Ground { x, y, z, yaw } => {
                print.number(0);
                for n in [x, y, z, yaw] {
                    print.number(u64::from(n.to_bits()));
                }
            }
            At::Wall { wall, along, up, face } => {
                print.number(1);
                print.number(u64::from(wall));
                print.number(u64::from(along.to_bits()));
                print.number(u64::from(up.to_bits()));
                print.number(face as u8 as u64);
            }
        }
    }
    print.number(paints.len() as u64);
    for paint in paints {
        print.number(u64::from(paint.id));
        print.bytes(paint.part.as_bytes());
        print.bytes(&paint.colour);
    }
    print.0
}

/// FNV-1a, 64 bits.
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn byte(&mut self, byte: u8) {
        self.0 ^= u64::from(byte);
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
    }

    fn number(&mut self, n: u64) {
        for byte in n.to_le_bytes() {
            self.byte(byte);
        }
    }

    /// Bytes, and how many, so that two strings one after the other are
    /// never taken for another two.
    fn bytes(&mut self, bytes: &[u8]) {
        self.number(bytes.len() as u64);
        for &byte in bytes {
            self.byte(byte);
        }
    }
}

/// What the words of a push say ([`VISITING`], [`RATED`]), the server's to
/// send, which has no `assets/ui.ron`: Hajun's words. `{name}` is the
/// visitor's.
pub const VISITING: &str = "{name} is visiting your house. Go say hi!";
pub const RATED: &str = "Someone just rated your house. Open the app to see what rating they gave you!";

/// A phone's maker, whose service a push to it goes by: Google's Firebase
/// Cloud Messaging for an Android phone, Apple's Push Notification service
/// for an iPhone.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Platform {
    Android,
    Ios,
}

/// The longest token a device's push service gives it, in bytes: an FCM
/// token is about 160, an APNs one 64 hex digits.
pub const TOKEN_LONGEST: usize = 4_096;

/// Whether `token` could be one a push service gave: something, not too
/// long, and of what such tokens are written in.
pub fn token_ok(token: &str) -> bool {
    !token.is_empty()
        && token.len() <= TOKEN_LONGEST
        && token.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':' | b'.'))
}

/// Something asked of the server about houses.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Ask {
    /// Tell me about houses: that I may rate the one I am visiting, and
    /// that someone visits mine or has rated it. Said once, on coming
    /// online, by an app that knows how to show it.
    Watch,
    /// This device's push token, from its maker's service, for word of my
    /// house while the app is away; said whenever the app has one, as it
    /// comes online. With none ever said, nothing is pushed.
    Push { platform: Platform, token: String },
    /// My rating of the house of the account `owner` I am visiting, as it
    /// stands: `halves` of a star ([`halves_ok`]) and the words chosen by
    /// their numbers ([`chosen`]). Taken only from someone offered to rate
    /// it ([`Tell::MayRate`]) a moment ago at the most ([`OFFER_STANDS`]).
    Rate { owner: u64, halves: u8, words: Vec<u8> },
    /// The stats and the ratings of the house of the account `who`, mine
    /// with none ([`Tell::Stats`] answers).
    Stats(Option<u64>),
    /// The board ([`Tell::Board`] answers).
    Board,
    /// Show me the rating I gave a house as I stand on it again, and let me
    /// change it ([`Tell::Offer`], in place of [`Tell::MayRate`]): said
    /// once on coming online, after [`Ask::Watch`], by an app that knows
    /// how (since 2026-11-30). At the end, so that nothing sent before
    /// reads as anything else; a server from before drops it unread, and
    /// goes on telling such an app [`Tell::MayRate`].
    Mine,
}

/// What the server tells a device about houses, only one that has asked
/// ([`Ask::Watch`]).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Tell {
    /// You may rate this house now, having stood on its plot a while, and
    /// not having rated it as it stands; or, with none, no longer: you have
    /// rated it, walked off, or it is someone else's plot now.
    MayRate(Option<Rateable>),
    /// Someone, by the name they go by, is visiting your house: said while
    /// you are in the game, where a push would not show.
    Visiting { name: String },
    /// Someone has rated your house: said while you are in the game.
    Rated,
    /// Your rating is kept.
    Thanks,
    /// A house's stats and its ratings ([`Ask::Stats`]).
    Stats(Stats),
    /// The board ([`Ask::Board`]).
    Board(Board),
    /// In place of [`Tell::MayRate`], to a device that asked ([`Ask::Mine`];
    /// since 2026-11-30): you may rate this house now, having stood on its
    /// plot a while, or change the rating you gave it, which comes with it
    /// ([`Offer::yours`]), whether or not the land is as it was when you
    /// gave it; said again with your rating as it is kept once you have
    /// rated it. Or, with none, no longer: you have walked off, or it is
    /// someone else's plot now. At the end, and only to a device that
    /// asked: an app from before cannot read it.
    Offer(Option<Offer>),
}

/// A house you may rate: whose, and the name on its sign.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Rateable {
    pub owner: u64,
    pub name: String,
}

/// A house you may rate, as [`Tell::Offer`] says it: whose, the name on its
/// sign, and the rating you gave it, if you have, of the land as it stood
/// then.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Offer {
    pub owner: u64,
    pub name: String,
    pub yours: Option<Yours>,
}

/// The rating someone gave a house, as they are shown it: its halves of a
/// star ([`halves_ok`]) and its words by their numbers, in order
/// ([`chosen`]).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Yours {
    pub halves: u8,
    pub words: Vec<u8>,
}

/// A house as its stats show it: whose, by their account, name and tag;
/// what stands on it is worth at the shop's prices, in coins
/// ([`crate::land::worth`]), and how many things that is; how many visits
/// it has had, ever and in the past [`WEEK`]; its ratings, how many and
/// their halves together; and the ratings themselves, the newest first, up
/// to [`LISTED_MOST`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct Stats {
    pub who: u64,
    pub name: String,
    pub tag: u16,
    pub worth: u32,
    pub things: u32,
    pub visits: u32,
    pub visits_week: u32,
    pub count: u32,
    pub sum: u32,
    pub ratings: Vec<Rating>,
}

/// One rating, as a house's stats list it: who gave it, by their account,
/// name and tag; its halves of a star; and its words, by their numbers.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Rating {
    pub who: u64,
    pub name: String,
    pub tag: u16,
    pub halves: u8,
    pub words: Vec<u8>,
}

/// The board: the top [`BOARD`] houses, the best first; and, for whoever
/// asked, their own house's place, if it is rated and further down than
/// those (Hajun: "if ur like top 101+ then it just shows u that ur place is
/// top 101 on your side at the bottom, but not to anyone else").
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct Board {
    pub top: Vec<Ranked>,
    pub mine: Option<Ranked>,
}

/// One house on the board: its place, from 1; whose; and its ratings, how
/// many and their halves together.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Ranked {
    pub place: u32,
    pub who: u64,
    pub name: String,
    pub tag: u16,
    pub count: u32,
    pub sum: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plot_is_its_own_square_however_it_is_turned_and_nowhere_is_on_two() {
        for (plot, (&home, turn)) in crate::land::HOMES.iter().zip(TURNS).enumerate() {
            let middle = Vec2::from(home);
            let (sin, cos) = turn.to_radians().sin_cos();
            // Its own axes in the world's.
            let (across, down) = (Vec2::new(cos, sin), Vec2::new(-sin, cos));
            for (a, b) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                let corner = middle + (across * a + down * b) * PLOT_HALF;
                assert!(on_plot(plot, corner.lerp(middle, 0.01)), "{plot}: inside its corner");
                assert!(!on_plot(plot, middle + (corner - middle) * 1.03), "{plot}: past its corner");
                assert_eq!(plot_under(corner.lerp(middle, 0.01)), Some(plot));
            }
            assert!(on_plot(plot, middle));
            assert!(!on_plot(plot, middle + across * (PLOT_HALF + 0.5)));
        }
        // The pond and the path round it are nobody's.
        assert_eq!(plot_under(Vec2::ZERO), None);
        assert_eq!(plot_under(Vec2::new(40.0, 0.0)), None);
        // And every square lies within what the server took for a plot
        // before ([`crate::land::ON_A_PLOT`]).
        for plot in 0..crate::land::PLOTS {
            assert_eq!(crate::land::plot_at(Vec2::from(crate::land::HOMES[plot])), Some(plot));
        }
    }

    #[test]
    fn words_are_a_few_of_those_there_are_none_twice() {
        assert_eq!(chosen(&[]), Some(vec![]));
        assert_eq!(chosen(&[5, 1]), Some(vec![1, 5]));
        assert_eq!(chosen(&[1, 2, 15]), Some(vec![1, 2, 15]));
        assert_eq!(chosen(&[1, 2, 3, 4]), None, "four");
        assert_eq!(chosen(&[2, 2]), None, "twice");
        assert_eq!(chosen(&[16]), None, "no such word");
        for words in [vec![], vec![0], vec![3, 9, 15]] {
            assert_eq!(bits_to_words(words_to_bits(&words)), words);
        }
        assert!(halves_ok(1) && halves_ok(10));
        assert!(!halves_ok(0) && !halves_ok(11));
    }

    #[test]
    fn the_board_goes_by_popularity() {
        // One rating of five is no match for forty of four and a half.
        let once = (1, 1, 10);
        let often = (2, 40, 40 * 9);
        let ranked = ranked(vec![once, often, (3, 0, 0)]);
        assert_eq!(ranked, vec![often, once], "the unrated left out");
        assert!((average(40, 360) - 4.5).abs() < 1e-6);
        assert_eq!(average(0, 0), 0.0);
        // As popular as each other: the more ratings first, then the older.
        let ranked = super::ranked(vec![(9, 2, 16), (8, 2, 16), (7, 4, 32)]);
        assert_eq!(ranked.iter().map(|house| house.0).collect::<Vec<_>>(), vec![7, 8, 9]);
        // In the order of the number each shows, greatest first; and two of
        // one whole number in the order of what each was rounded from.
        let houses: Vec<(u64, u32, u32)> = (1..=60).map(|n| (u64::from(n), n % 13 + 1, (n % 13 + 1) * (n % 10 + 1))).collect();
        let ranked = super::ranked(houses);
        for pair in ranked.windows(2) {
            assert!(popular(pair[0].1, pair[0].2) >= popular(pair[1].1, pair[1].2), "{pair:?}");
            assert!(popularity(pair[0].1, pair[0].2) >= popularity(pair[1].1, pair[1].2), "{pair:?}");
        }
        // The weighted stars, as they were: more ratings of the same stars
        // count for more the better they are.
        assert!(score(10, 100) > score(1, 10));
        assert!(score(10, 20) < score(1, 2));
    }

    /// `count` ratings of `stars` on average, to the nearest half-star of
    /// all of them together, as [`popularity`] takes them.
    fn popularity_of(stars: f64, count: u32) -> u32 {
        popularity(count, (stars * 2.0 * f64::from(count)).round() as u32)
    }

    #[test]
    fn popularity_weighs_how_good_a_house_is_over_how_many_said_so() {
        // Hajun, 2026-12-05: "a Popularity box, which is a complex
        // calculation that takes the avg rating and number of ratings ur
        // house received to make some number". As the plan for it has it:
        // two of five under fifty of 4.6; a hundred of two under twenty of
        // 4.5; fifty of 4.8 under a hundred, and those under a hundred of
        // five; ten of three under ten of four.
        assert!(popularity_of(5.0, 2) < popularity_of(4.6, 50));
        assert!(popularity_of(2.0, 100) < popularity_of(4.5, 20));
        assert!(popularity_of(4.8, 50) < popularity_of(4.8, 100));
        assert!(popularity_of(4.8, 100) < popularity_of(5.0, 100));
        assert!(popularity_of(3.0, 10) < popularity_of(4.0, 10));
        // And, the share cubed (the coordinator's call, later on
        // 2026-12-06), a hundred of two under two of five, where squared
        // it was over them (115 and 76).
        assert!(popularity_of(2.0, 100) < popularity_of(5.0, 2));
        // The numbers themselves, as the docs give them.
        let shown: Vec<u32> = [(5.0, 1), (5.0, 2), (4.6, 50), (2.0, 100), (4.5, 20), (4.8, 50), (4.8, 100), (5.0, 100), (3.0, 10), (4.0, 10), (5.0, 1000)]
            .iter()
            .map(|&(stars, count)| popularity_of(stars, count))
            .collect();
        assert_eq!(shown, [30, 56, 500, 39, 270, 574, 841, 962, 54, 121, 3150]);
        // The coordinator's figures.
        let more: Vec<u32> = [(5.0, 10), (3.0, 100), (4.2, 300), (4.8, 1000)].iter().map(|&(stars, count)| popularity_of(stars, count)).collect();
        assert_eq!(more, [229, 171, 954, 2749]);
        // None: 0. Never under nothing, whatever the stars, nor past the
        // most a whole number holds; and a rating of five added never
        // brings it down, whatever there was before.
        assert_eq!((popularity(0, 0), popular(0, 0)), (0, 0.0));
        for count in 0..400u32 {
            for sum in (count * u32::from(HALVES_LEAST))..=(count * u32::from(HALVES_MOST)) {
                let now = popular(count, sum);
                assert!(now >= 0.0, "{count} {sum}");
                let five = popular(count + 1, sum + u32::from(HALVES_MOST));
                assert!(five > now, "{count} {sum}: {now} then {five}");
                assert!(popularity(count + 1, sum + u32::from(HALVES_MOST)) >= popularity(count, sum));
            }
        }
        // A million ratings of five, far past any house: a hundred
        // thousand, and nothing overflows.
        assert_eq!(popularity(1_000_000, 10_000_000), 100_000);
    }

    #[test]
    fn a_land_s_print_changes_with_anything_of_it() {
        let chair = |x: f32| Standing {
            id: 3,
            kind: "Chair".into(),
            at: At::Ground { x, y: 0.0, z: 1.0, yaw: 0.5 },
        };
        let paint = Paint {
            id: 3,
            part: "seat".into(),
            colour: [10, 20, 30],
        };
        let print = land_print(&[chair(1.0)], &[]);
        assert_eq!(print, land_print(&[chair(1.0)], &[]), "the same land, the same print");
        assert_ne!(print, land_print(&[chair(1.001)], &[]), "moved");
        assert_ne!(print, land_print(&[], &[]), "taken back");
        assert_ne!(print, land_print(&[chair(1.0)], std::slice::from_ref(&paint)), "painted");
        let repainted = Paint { colour: [10, 20, 31], ..paint.clone() };
        assert_ne!(land_print(&[chair(1.0)], &[paint]), land_print(&[chair(1.0)], &[repainted]));
        // The same on every run: a number fixed here.
        assert_eq!(land_print(&[], &[]), land_print(&[], &[]));
    }

    #[test]
    fn your_rating_goes_over_the_wire_after_everything_an_app_from_before_knows() {
        // Appended to the ends of both (since 2026-11-30): a variant's
        // number is all postcard writes of which it is, so nothing an app
        // from before sends or is sent reads as anything else.
        let board = postcard::to_allocvec(&Ask::Board).unwrap();
        assert_eq!(postcard::to_allocvec(&Ask::Mine).unwrap(), [board[0] + 1]);
        let told = postcard::to_allocvec(&Tell::Board(Board::default())).unwrap()[0];
        let offer = Offer {
            owner: 7,
            name: "Mochi".into(),
            yours: Some(Yours {
                halves: 7,
                words: vec![0, 8],
            }),
        };
        for offered in [Some(offer), None] {
            let bytes = postcard::to_allocvec(&crate::Tell::House(Tell::Offer(offered.clone()))).unwrap();
            let inside = postcard::to_allocvec(&Tell::Offer(offered.clone())).unwrap();
            assert_eq!(inside[0], told + 1, "after the board, the last an app from before is told");
            assert!(bytes.ends_with(&inside), "inside the game's own, as the others are");
            let crate::Tell::House(Tell::Offer(back)) = postcard::from_bytes(&bytes).unwrap() else {
                panic!("an offer came back as something else");
            };
            assert_eq!(back, offered);
        }
        // What an app from before is told reads as it did.
        let may = Tell::MayRate(Some(Rateable {
            owner: 7,
            name: "Mochi".into(),
        }));
        assert_eq!(postcard::to_allocvec(&may).unwrap()[0], 0);
    }

    #[test]
    fn a_token_is_what_push_services_write() {
        assert!(token_ok("dGVzdA:APA91bH-x_y.z"));
        assert!(token_ok(&"ab12".repeat(16)));
        assert!(!token_ok(""));
        assert!(!token_ok("has space"));
        assert!(!token_ok(&"a".repeat(TOKEN_LONGEST + 1)));
    }
}
