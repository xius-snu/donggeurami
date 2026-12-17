//! The map vote before a game of Bridge Wars (since 2026-12-18; Hajun:
//! "before each game starts, so right before everyone is in the waiting
//! room of that map, there should be a map vote selection, very similar to
//! how overwatch 2 does the map vote selection ... gona be 10second timer
//! to choose unless everyone chose (ai's will just all vote only after
//! every player voted, on the same/similar distribution as what the real
//! players chose, so if real players chose 100% mars base, then ai's will
//! all choose mars base a bit after the last real player to choose the
//! map, if one real player chose mars base and another chose cityscape,
//! then half the ais will vote mars base and half will choose cityscape.
//! once everyone voted or the timer is up, it will make the small white
//! rectangle boxes have the small stroke as it "ticks(?)" each one like it
//! does in overwatch map random selection until it stops on one, and that
//! stopped one will be the chosen map ... also choosing random map should
//! choose a random map that is not one of those 3 options.").
//!
//! As a game is found (`search`), three of the maps a game is thrown on
//! are shown, each a card ([`ArenaMap::thrown_among`]: three of the four,
//! the one left out thrown for the game), and under them a fourth choice,
//! Random Map. Each of the people has [`VOTE_SECS`] to vote, once. As the
//! last of them has, the computer's players vote, one after another, in the
//! same shares as the people did ([`computer_votes`]); or, the people not
//! all done, as the time is nearly up ([`COMPUTER_BY`]). The vote closes
//! once everyone has voted, or as its time is up, and one of the votes is
//! drawn, each as likely as another ([`Poll::step`]): the map it is for is
//! the game's, Random Map's being one of the maps not shown, thrown as the
//! vote opened. Every device ticks over the votes one by one, slowing, and
//! stops on the one drawn ([`roulette`]), the same on every device; and
//! [`SETTLE_SECS`] after that everyone goes into the waiting room of the
//! map.
//!
//! The server holds the vote online, a device its own offline, by the same
//! [`Poll`]. What a device is told of it is a [`Ballot`]
//! (`crate::Tell::Ballot`); a vote is asked (`crate::Ask::Vote`).
//!
//! Mine: three shown of the four, which left out thrown, in the order of
//! Hajun's files; a vote final once cast; the computer's players voting
//! from 2.5 s before the end if the people have not all voted, in the
//! shares of those who have, and at random if nobody has; nobody voting at
//! all, one of the three shown thrown; and every time here.

use serde::{Deserialize, Serialize};

use crate::bots::Dice;
use crate::{ARENA_SEATS, ArenaMap};

/// How many maps the vote shows, each a card (Hajun's design: three, and
/// Random Map under them).
pub const SHOWN: usize = 3;
/// How long the vote is open, in seconds, unless everyone votes sooner
/// (Hajun's "10second timer to choose unless everyone chose").
pub const VOTE_SECS: f32 = 10.0;
/// How long after the last of the people votes the first of the
/// computer's players does, at the least and at the most, in seconds
/// (Hajun's "a bit after the last real player to choose the map"), and how
/// long after one of them the next does.
pub const COMPUTER_AFTER: (f32, f32) = (0.4, 0.9);
pub const COMPUTER_BETWEEN: (f32, f32) = (0.1, 0.35);
/// With this many seconds of the vote left and the people not all voted,
/// the computer's players vote anyway, in the shares of those who have; all
/// of them in before [`VOTE_SECS`], however close to it.
pub const COMPUTER_BY: f32 = 2.5;
/// How long the last vote is seen before the vote closes, everyone having
/// voted, in seconds.
pub const LAST_SEEN: f32 = 0.6;
/// How long the tick goes over the votes before it stops on the one drawn,
/// in seconds ([`roulette`]).
pub const ROULETTE_SECS: f32 = 3.0;
/// How long it rests on the one drawn before the winner glides to the
/// middle ([`LANDED_SECS`]); how long the glide takes, the rest fading
/// ([`GLIDE_SECS`], Hajun's "the mars base box glides over to the center,
/// like a transition while the other ones disappear"); and how long the
/// result stands before everyone goes into the waiting room
/// ([`RESULT_SECS`], his "then goes to the waiting room of that map
/// shortly after").
pub const LANDED_SECS: f32 = 0.6;
pub const GLIDE_SECS: f32 = 0.7;
pub const RESULT_SECS: f32 = 1.5;
/// From a vote drawn to everyone going in, in seconds.
pub const SETTLE_SECS: f32 = LANDED_SECS + GLIDE_SECS + RESULT_SECS;
/// About how many steps the tick takes before it stops, at the fewest.
const TICKS: usize = 18;
/// How much of the tick's pace is even, the rest slowing as it goes
/// ([`roulette`]).
const EVEN: f32 = 0.35;

/// A vote: one of the maps shown, by its place on the screen from the
/// left, or Random Map.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Choice {
    Shown(u8),
    Random,
}

impl Choice {
    /// Every choice, in the order they stand on the screen: the cards from
    /// the left, and Random Map under them.
    pub const ALL: [Choice; SHOWN + 1] = [Choice::Shown(0), Choice::Shown(1), Choice::Shown(2), Choice::Random];

    /// Its place in [`Choice::ALL`].
    pub fn index(self) -> usize {
        match self {
            Choice::Shown(at) => usize::from(at).min(SHOWN - 1),
            Choice::Random => SHOWN,
        }
    }
}

/// The vote as it closed: which of its votes was drawn, by its place in
/// the order they were cast ([`Ballot::cast`]; none if nobody voted), and
/// the map it comes to.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Drawn {
    pub ticket: Option<u8>,
    pub map: ArenaMap,
}

impl Drawn {
    /// How long the tick goes round before it stops: [`ROULETTE_SECS`],
    /// or, nobody having voted, nothing, there being no votes to go over.
    pub fn rolls(&self) -> f32 {
        if self.ticket.is_some() { ROULETTE_SECS } else { 0.0 }
    }

    /// From the vote closing to everyone going in, in seconds.
    pub fn settles(&self) -> f32 {
        self.rolls() + SETTLE_SECS
    }
}

/// What a device is told of the vote, as it opens and whenever it changes:
/// the maps shown, from the left; every vote cast, in the order cast; its
/// own person's, if they have voted; how many seconds it has left as it is
/// told (nothing once it has closed); and, once it has, what was drawn.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Ballot {
    pub shown: [ArenaMap; SHOWN],
    pub cast: Vec<Choice>,
    pub mine: Option<Choice>,
    pub left: f32,
    pub drawn: Option<Drawn>,
}

impl Ballot {
    /// How many votes `choice` has.
    pub fn votes_for(&self, choice: Choice) -> usize {
        self.cast.iter().filter(|cast| **cast == choice).count()
    }

    /// The votes as they stand on the screen, one bar each: the first card's,
    /// then the second's and the third's, then Random Map's; each choice's
    /// in the order cast. What the tick goes over ([`roulette`]).
    pub fn in_order(&self) -> Vec<Choice> {
        let mut bars: Vec<Choice> = self.cast.clone();
        bars.sort_by_key(|choice| choice.index());
        bars
    }

    /// Where among [`Ballot::in_order`] the vote drawn stands: the bar the
    /// tick stops on. None while it is open, or if nobody voted.
    pub fn landing(&self) -> Option<usize> {
        let ticket = usize::from(self.drawn?.ticket?);
        let choice = *self.cast.get(ticket)?;
        let before = self.cast.iter().filter(|cast| cast.index() < choice.index()).count();
        let same = self.cast[..ticket].iter().filter(|cast| **cast == choice).count();
        Some(before + same)
    }

    /// The choice the map drawn was voted for: the card it is, or Random
    /// Map; or, nobody having voted, the card thrown.
    pub fn won(&self) -> Option<Choice> {
        let drawn = self.drawn?;
        match drawn.ticket {
            Some(ticket) => self.cast.get(usize::from(ticket)).copied(),
            None => self.shown.iter().position(|map| *map == drawn.map).map(|at| Choice::Shown(at as u8)),
        }
    }
}

/// Who votes in a seat: nobody, one of the people, or the computer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Voter {
    Nobody,
    Person,
    Computer,
}

/// What a step of the vote came to ([`Poll::step`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// Nothing new to tell.
    Same,
    /// A vote cast, or the vote closed and drawn: everyone is told.
    Changed,
    /// Its result has been shown its while: everyone goes into the waiting
    /// room of this map.
    Over(ArenaMap),
}

/// A vote, as the server holds it for a game online, or a device offline.
#[derive(Clone, Debug)]
pub struct Poll {
    shown: [ArenaMap; SHOWN],
    /// What Random Map comes to, if it is drawn: one of the maps not shown,
    /// thrown as the vote opens.
    random: ArenaMap,
    voters: [Voter; ARENA_SEATS],
    ballots: [Option<Choice>; ARENA_SEATS],
    /// Every vote cast, by its seat, in the order cast.
    cast: Vec<(u8, Choice)>,
    /// The computer's votes to come: its seat, its choice and when, by
    /// [`Poll::clock`].
    coming: Vec<(u8, Choice, f32)>,
    computer_thrown: bool,
    /// How long it has been open, in seconds.
    clock: f32,
    last_cast: f32,
    /// What was drawn, and when.
    drawn: Option<(Drawn, f32)>,
    dice: Dice,
}

impl Poll {
    /// A vote thrown from `seed` (its own dice, taking no throw from the
    /// game's), `voters` voting in its seats.
    pub fn open(seed: u64, voters: [Voter; ARENA_SEATS]) -> Self {
        let mut dice = Dice::new(seed ^ 0x0B07_E0F0_A3A7_0018);
        let (shown, random) = shown_of(ArenaMap::thrown_among(), &mut dice);
        Self {
            shown,
            random,
            voters,
            ballots: [None; ARENA_SEATS],
            cast: Vec::new(),
            coming: Vec::new(),
            computer_thrown: false,
            clock: 0.0,
            last_cast: 0.0,
            drawn: None,
            dice,
        }
    }

    /// The maps shown, from the left.
    pub fn shown(&self) -> [ArenaMap; SHOWN] {
        self.shown
    }

    /// What Random Map comes to, should it be drawn.
    pub fn random(&self) -> ArenaMap {
        self.random
    }

    /// Whether it has closed, a vote drawn.
    pub fn drawn(&self) -> Option<Drawn> {
        self.drawn.map(|(drawn, _)| drawn)
    }

    /// The vote of the person in `seat`, if it may be taken: theirs, the
    /// first, and while it is open. Whether it was.
    pub fn cast(&mut self, seat: usize, choice: Choice) -> bool {
        if self.drawn.is_some() || seat >= ARENA_SEATS || self.voters[seat] != Voter::Person || self.ballots[seat].is_some() {
            return false;
        }
        if let Choice::Shown(at) = choice
            && usize::from(at) >= SHOWN
        {
            return false;
        }
        self.take(seat, choice);
        true
    }

    fn take(&mut self, seat: usize, choice: Choice) {
        self.ballots[seat] = Some(choice);
        self.cast.push((seat as u8, choice));
        self.last_cast = self.clock;
    }

    /// `seat` no longer one of the people's: they have gone. A vote they
    /// cast stays cast; the vote waits for them no longer.
    pub fn forget(&mut self, seat: usize) {
        if seat < ARENA_SEATS && self.voters[seat] == Voter::Person {
            self.voters[seat] = Voter::Nobody;
        }
    }

    /// The vote `dt` seconds on: the computer's players voting as they are
    /// due, the vote closing and one of its votes drawn, and the result
    /// shown its while.
    pub fn step(&mut self, dt: f32) -> Step {
        self.clock += dt;
        if let Some((drawn, at)) = self.drawn {
            return if self.clock >= at + drawn.settles() { Step::Over(drawn.map) } else { Step::Same };
        }
        let mut changed = false;
        let people_done = (0..ARENA_SEATS).all(|seat| self.voters[seat] != Voter::Person || self.ballots[seat].is_some());
        if !self.computer_thrown && (people_done || self.clock >= VOTE_SECS - COMPUTER_BY) {
            self.computer_thrown = true;
            self.throw_computer();
        }
        let mut due: Vec<(u8, Choice, f32)> = Vec::new();
        self.coming.retain(|vote| {
            let now = vote.2 <= self.clock;
            if now {
                due.push(*vote);
            }
            !now
        });
        for (seat, choice, _) in due {
            let seat = usize::from(seat);
            if self.ballots[seat].is_none() && self.voters[seat] == Voter::Computer {
                self.take(seat, choice);
                changed = true;
            }
        }
        let everyone = (0..ARENA_SEATS).all(|seat| self.voters[seat] == Voter::Nobody || self.ballots[seat].is_some());
        if (everyone && self.coming.is_empty() && self.clock >= self.last_cast + LAST_SEEN) || self.clock >= VOTE_SECS {
            let drawn = self.draw();
            self.drawn = Some((drawn, self.clock));
            changed = true;
        }
        if changed { Step::Changed } else { Step::Same }
    }

    /// The computer's votes, each at its time: in the shares of the
    /// people's votes so far, a bit after the last of them, one after
    /// another; all in before the vote's time is up.
    fn throw_computer(&mut self) {
        let seats: Vec<u8> = (0..ARENA_SEATS)
            .filter(|&seat| self.voters[seat] == Voter::Computer && self.ballots[seat].is_none())
            .map(|seat| seat as u8)
            .collect();
        let people: Vec<Choice> = self
            .cast
            .iter()
            .filter(|(seat, _)| self.voters[usize::from(*seat)] != Voter::Computer)
            .map(|(_, choice)| *choice)
            .collect();
        let choices = computer_votes(&people, seats.len(), &mut self.dice);
        let mut at = self.clock + self.dice.between(COMPUTER_AFTER.0, COMPUTER_AFTER.1);
        let mut times = Vec::with_capacity(seats.len());
        for _ in &seats {
            times.push(at);
            at += self.dice.between(COMPUTER_BETWEEN.0, COMPUTER_BETWEEN.1);
        }
        // Squeezed into what is left of the vote, should they not fit.
        let last = VOTE_SECS - 0.2;
        if let Some(&end) = times.last()
            && end > last
        {
            let from = self.clock;
            let span = (end - from).max(1e-3);
            for time in &mut times {
                *time = from + (*time - from) * ((last - from).max(0.0) / span);
            }
        }
        self.coming = seats.into_iter().zip(choices).zip(times).map(|((seat, choice), at)| (seat, choice, at)).collect();
    }

    /// One of the votes, each as likely as another; nobody having voted,
    /// one of the maps shown.
    fn draw(&mut self) -> Drawn {
        if self.cast.is_empty() {
            let which = ((self.dice.roll() * SHOWN as f32) as usize).min(SHOWN - 1);
            return Drawn {
                ticket: None,
                map: self.shown[which],
            };
        }
        let ticket = ((self.dice.roll() * self.cast.len() as f32) as usize).min(self.cast.len() - 1);
        let map = match self.cast[ticket].1 {
            Choice::Shown(at) => self.shown[usize::from(at).min(SHOWN - 1)],
            Choice::Random => self.random,
        };
        Drawn {
            ticket: Some(ticket as u8),
            map,
        }
    }

    /// What the person in `seat` is told of it.
    pub fn ballot(&self, seat: usize) -> Ballot {
        Ballot {
            shown: self.shown,
            cast: self.cast.iter().map(|(_, choice)| *choice).collect(),
            mine: self.ballots.get(seat).copied().flatten(),
            left: if self.drawn.is_some() { 0.0 } else { (VOTE_SECS - self.clock).max(0.0) },
            drawn: self.drawn(),
        }
    }
}

/// The maps shown out of `among`, in its order, the ones left out thrown;
/// and what Random Map comes to, one of those left out (or, were none, of
/// all of them).
fn shown_of(among: &[ArenaMap], dice: &mut Dice) -> ([ArenaMap; SHOWN], ArenaMap) {
    let mut left: Vec<ArenaMap> = among.to_vec();
    let mut out = Vec::new();
    while left.len() > SHOWN {
        let which = ((dice.roll() * left.len() as f32) as usize).min(left.len() - 1);
        out.push(left.remove(which));
    }
    let shown = std::array::from_fn(|at| left[at % left.len().max(1)]);
    let pool = if out.is_empty() { among } else { &out[..] };
    let random = pool[((dice.roll() * pool.len() as f32) as usize).min(pool.len() - 1)];
    (shown, random)
}

/// How `count` of the computer's players vote, as many as the people voted
/// for each choice, in proportion, each share rounded to the nearest that
/// still makes `count` (the largest remainders first, ties thrown); in an
/// order thrown, so that they come mixed. Nobody having voted, each at
/// random.
pub fn computer_votes(people: &[Choice], count: usize, dice: &mut Dice) -> Vec<Choice> {
    let mut votes = Vec::with_capacity(count);
    if people.is_empty() {
        for _ in 0..count {
            let which = ((dice.roll() * Choice::ALL.len() as f32) as usize).min(Choice::ALL.len() - 1);
            votes.push(Choice::ALL[which]);
        }
        return votes;
    }
    let total = people.len() as f32;
    let shares: Vec<f32> = Choice::ALL
        .iter()
        .map(|choice| count as f32 * people.iter().filter(|vote| *vote == choice).count() as f32 / total)
        .collect();
    let mut whole: Vec<usize> = shares.iter().map(|share| share.floor() as usize).collect();
    let mut by_remainder: Vec<(usize, f32, f32)> = shares
        .iter()
        .enumerate()
        .filter(|(_, share)| **share > 0.0)
        .map(|(at, share)| (at, share - share.floor(), dice.roll()))
        .collect();
    by_remainder.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.2.total_cmp(&a.2)));
    let mut short = count - whole.iter().sum::<usize>();
    for (at, _, _) in by_remainder {
        if short == 0 {
            break;
        }
        whole[at] += 1;
        short -= 1;
    }
    for (at, many) in whole.into_iter().enumerate() {
        votes.extend(std::iter::repeat_n(Choice::ALL[at], many));
    }
    // Mixed, a throw at a time.
    for at in (1..votes.len()).rev() {
        let other = ((dice.roll() * (at + 1) as f32) as usize).min(at);
        votes.swap(at, other);
    }
    votes
}

/// When the tick moves on, in seconds from the vote closing, over `bars`
/// votes as they stand on the screen ([`Ballot::in_order`]) to stop on the
/// one at `landing`: the `k`th time is the tick on bar `k % bars`, the
/// last at [`ROULETTE_SECS`] on `landing`. Round them all once at least,
/// [`TICKS`] steps or so, slowing as it goes (Hajun's "like it does in
/// overwatch map random selection until it stops on one").
pub fn roulette(bars: usize, landing: usize) -> Vec<f32> {
    if bars == 0 {
        return Vec::new();
    }
    let landing = landing % bars;
    let laps = TICKS.saturating_sub(landing + 1).div_ceil(bars).max(1);
    let steps = laps * bars + landing + 1;
    let last = (steps - 1).max(1) as f32;
    (0..steps)
        .map(|step| {
            let along = step as f32 / last;
            ROULETTE_SECS * (EVEN * along + (1.0 - EVEN) * along * along * along)
        })
        .collect()
}

/// Which bar the tick is on, `since` seconds after the vote closed, by
/// [`roulette`]'s times: the last whose time has come.
pub fn ticked(times: &[f32], bars: usize, since: f32) -> Option<usize> {
    if bars == 0 || times.is_empty() {
        return None;
    }
    let step = times.iter().rposition(|time| *time <= since).unwrap_or(0);
    Some(step % bars)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn people_and_computer(people: usize) -> [Voter; ARENA_SEATS] {
        std::array::from_fn(|seat| if seat < people { Voter::Person } else { Voter::Computer })
    }

    fn run(poll: &mut Poll, dt: f32, until: f32) -> Option<ArenaMap> {
        let mut clock = 0.0;
        while clock < until {
            clock += dt;
            if let Step::Over(map) = poll.step(dt) {
                return Some(map);
            }
        }
        None
    }

    #[test]
    fn three_of_the_four_maps_are_shown_and_random_map_is_the_fourth() {
        assert_eq!(ArenaMap::thrown_among().len(), SHOWN + 1, "change the vote's showing with the maps thrown");
        let mut left_out = std::collections::HashMap::new();
        for seed in 0..400 {
            let poll = Poll::open(seed, people_and_computer(1));
            let shown = poll.shown();
            // In the order of Hajun's files, none twice.
            for pair in shown.windows(2) {
                let place = |map: ArenaMap| ArenaMap::thrown_among().iter().position(|m| *m == map).unwrap();
                assert!(place(pair[0]) < place(pair[1]), "{shown:?}");
            }
            assert!(!shown.contains(&poll.random()), "{seed}: random {:?} among {shown:?}", poll.random());
            *left_out.entry(poll.random()).or_insert(0) += 1;
        }
        // Each left out about a quarter of the time.
        assert_eq!(left_out.len(), 4);
        for (map, times) in left_out {
            assert!((70..=130).contains(&times), "{map:?} left out {times} times of 400");
        }
    }

    #[test]
    fn the_computer_votes_as_the_people_did_in_the_same_shares() {
        let mut dice = Dice::new(5);
        let mars = Choice::Shown(0);
        let city = Choice::Shown(2);
        // Hajun's two cases: all of the people for one, all of the
        // computer's too; one for Mars and one for the city, half each.
        let all = computer_votes(&[mars], 7, &mut dice);
        assert_eq!(all, vec![mars; 7]);
        let half = computer_votes(&[mars, city], 6, &mut dice);
        assert_eq!(half.iter().filter(|vote| **vote == mars).count(), 3);
        assert_eq!(half.iter().filter(|vote| **vote == city).count(), 3);
        // Five after two for Mars and one for Random Map: three and two
        // (3.33 and 1.67, the larger remainder Random Map's).
        let five = computer_votes(&[mars, mars, Choice::Random], 5, &mut dice);
        assert_eq!(five.iter().filter(|vote| **vote == mars).count(), 3);
        assert_eq!(five.iter().filter(|vote| **vote == Choice::Random).count(), 2);
        // Always as many as asked, whatever the shares.
        for count in 0..=7 {
            for people in [vec![mars], vec![mars, city, Choice::Random], vec![Choice::Shown(1); 4]] {
                assert_eq!(computer_votes(&people, count, &mut dice).len(), count);
            }
            assert_eq!(computer_votes(&[], count, &mut dice).len(), count);
        }
    }

    #[test]
    fn the_computer_votes_a_bit_after_the_last_person_and_the_vote_closes_once_everyone_has() {
        let dt = 1.0 / 60.0;
        let mut poll = Poll::open(9, people_and_computer(2));
        // Nobody of the computer's votes while a person has not.
        assert_eq!(run(&mut poll, dt, 3.0), None);
        assert!(poll.ballot(0).cast.is_empty());
        assert!(poll.cast(0, Choice::Shown(1)));
        // Once each, and only while it is open; never in a seat not theirs.
        assert!(!poll.cast(0, Choice::Shown(2)));
        assert!(!poll.cast(5, Choice::Shown(2)));
        assert!(!poll.cast(1, Choice::Shown(3)));
        run(&mut poll, dt, 1.0);
        assert_eq!(poll.ballot(1).cast.len(), 1, "the computer voted before the last person");
        assert!(poll.cast(1, Choice::Random));
        let cast_at = poll.clock;
        let mut first = None;
        let mut all_in = None;
        while poll.drawn().is_none() {
            poll.step(dt);
            let cast = poll.ballot(0).cast.len();
            if cast > 2 && first.is_none() {
                first = Some(poll.clock - cast_at);
            }
            if cast == ARENA_SEATS && all_in.is_none() {
                all_in = Some(poll.clock);
            }
            assert!(poll.clock < VOTE_SECS + dt);
        }
        let first = first.unwrap();
        assert!(first >= COMPUTER_AFTER.0 - dt && first <= COMPUTER_AFTER.1 + dt, "{first}");
        // Half of them each way, and it closes a moment after the last.
        let ballot = poll.ballot(0);
        assert_eq!(ballot.votes_for(Choice::Shown(1)), 4);
        assert_eq!(ballot.votes_for(Choice::Random), 4);
        assert!(poll.clock - all_in.unwrap() >= LAST_SEEN - dt);
        assert!(poll.clock < VOTE_SECS, "everyone voted: closed before its time");
        // The map is the vote drawn's, Random Map's one not shown; and
        // everyone goes in once the tick has stopped and the result stood.
        let drawn = ballot.drawn.unwrap();
        let won = ballot.cast[usize::from(drawn.ticket.unwrap())];
        assert_eq!(drawn.map, if won == Choice::Random { poll.random() } else { poll.shown()[1] });
        let closed = poll.clock;
        let over = run(&mut poll, dt, ROULETTE_SECS + SETTLE_SECS + 0.1);
        assert_eq!(over, Some(drawn.map));
        assert!((poll.clock - closed - ROULETTE_SECS - SETTLE_SECS).abs() < 2.0 * dt);
    }

    #[test]
    fn the_people_not_all_voted_the_computer_votes_before_the_time_is_up_and_it_closes_on_time() {
        let dt = 1.0 / 60.0;
        for seed in 0..20 {
            let mut poll = Poll::open(seed, people_and_computer(3));
            run(&mut poll, dt, 4.0);
            assert!(poll.cast(2, Choice::Shown(0)));
            while poll.drawn().is_none() {
                poll.step(dt);
            }
            let ballot = poll.ballot(2);
            assert!((poll.clock - VOTE_SECS).abs() < 2.0 * dt, "{seed}: closed at {}", poll.clock);
            // All five of the computer's in, for the one map voted for.
            assert_eq!(ballot.cast.len(), 6, "{seed}");
            assert_eq!(ballot.votes_for(Choice::Shown(0)), 6, "{seed}");
            assert_eq!(ballot.mine, Some(Choice::Shown(0)));
            assert_eq!(poll.ballot(0).mine, None);
            assert_eq!(ballot.drawn.unwrap().map, poll.shown()[0]);
        }
        // Nobody voting at all: the computer at random, and a map drawn.
        let mut poll = Poll::open(3, people_and_computer(1));
        run(&mut poll, dt, VOTE_SECS + dt);
        assert_eq!(poll.ballot(0).cast.len(), ARENA_SEATS - 1);
        assert!(poll.drawn().is_some());
        // Eight people and none voting: one of the three shown.
        let mut poll = Poll::open(4, [Voter::Person; ARENA_SEATS]);
        run(&mut poll, dt, VOTE_SECS + dt);
        let drawn = poll.drawn().unwrap();
        assert_eq!(drawn.ticket, None);
        assert!(poll.shown().contains(&drawn.map));
        assert_eq!(poll.ballot(0).won(), poll.shown().iter().position(|map| *map == drawn.map).map(|at| Choice::Shown(at as u8)));
    }

    #[test]
    fn someone_gone_holds_nobody_up_and_their_vote_stays() {
        let dt = 1.0 / 60.0;
        let mut poll = Poll::open(11, people_and_computer(2));
        assert!(poll.cast(0, Choice::Shown(2)));
        run(&mut poll, dt, 1.0);
        poll.forget(1);
        assert!(!poll.cast(1, Choice::Shown(0)));
        while poll.drawn().is_none() {
            poll.step(dt);
        }
        assert!(poll.clock < 4.0, "closed at {}", poll.clock);
        assert_eq!(poll.ballot(0).votes_for(Choice::Shown(2)), 7);
    }

    #[test]
    fn every_vote_is_as_likely_to_be_drawn_as_another() {
        let dt = 1.0 / 30.0;
        let mut wins = [0u32; SHOWN + 1];
        for seed in 0..600 {
            let mut poll = Poll::open(seed, [Voter::Person; ARENA_SEATS]);
            // Five for the first card, two for the third, one for Random.
            for (seat, choice) in [0, 0, 0, 0, 0, 2, 2, 3].into_iter().enumerate() {
                assert!(poll.cast(seat, Choice::ALL[choice]));
            }
            while poll.drawn().is_none() {
                poll.step(dt);
            }
            wins[poll.ballot(0).won().unwrap().index()] += 1;
        }
        let share = |at: usize| wins[at] as f32 / 600.0;
        assert!((share(0) - 5.0 / 8.0).abs() < 0.07, "{wins:?}");
        assert_eq!(wins[1], 0);
        assert!((share(2) - 2.0 / 8.0).abs() < 0.06, "{wins:?}");
        assert!((share(3) - 1.0 / 8.0).abs() < 0.05, "{wins:?}");
    }

    #[test]
    fn the_tick_goes_round_slowing_and_stops_on_the_vote_drawn() {
        for bars in 1..=8 {
            for landing in 0..bars {
                let times = roulette(bars, landing);
                assert!(times.len() >= TICKS && times.len() >= bars + 1, "{bars} {landing}: {}", times.len());
                assert_eq!(times[0], 0.0);
                assert!((times.last().unwrap() - ROULETTE_SECS).abs() < 1e-4);
                // Slower and slower, and never quicker than a frame or so.
                for pair in times.windows(3) {
                    assert!(pair[2] - pair[1] >= pair[1] - pair[0] - 1e-5, "{bars} {landing}: {pair:?}");
                }
                assert!(times[1] - times[0] > 0.03, "{bars} {landing}: {:?}", &times[..2]);
                assert!(times[times.len() - 1] - times[times.len() - 2] > 0.2);
                assert_eq!(ticked(&times, bars, ROULETTE_SECS + 1.0), Some(landing));
                assert_eq!(ticked(&times, bars, 0.0), Some(0));
            }
        }
        assert_eq!(ticked(&roulette(0, 0), 0, 1.0), None);
    }

    #[test]
    fn the_bars_stand_card_by_card_and_the_one_drawn_is_found_among_them() {
        let ballot = Ballot {
            shown: [ArenaMap::Mars, ArenaMap::Volcano, ArenaMap::City],
            cast: vec![Choice::Random, Choice::Shown(2), Choice::Shown(0), Choice::Shown(2), Choice::Shown(0)],
            mine: None,
            left: 0.0,
            drawn: Some(Drawn {
                ticket: Some(3),
                map: ArenaMap::City,
            }),
        };
        assert_eq!(ballot.in_order(), vec![Choice::Shown(0), Choice::Shown(0), Choice::Shown(2), Choice::Shown(2), Choice::Random]);
        // The fourth cast, the city's second: the fourth bar.
        assert_eq!(ballot.landing(), Some(3));
        assert_eq!(ballot.won(), Some(Choice::Shown(2)));
        let first = Ballot {
            drawn: Some(Drawn {
                ticket: Some(0),
                map: ArenaMap::Atoll,
            }),
            ..ballot.clone()
        };
        assert_eq!(first.landing(), Some(4));
        assert_eq!(first.won(), Some(Choice::Random));
    }

    #[test]
    fn a_ballot_goes_over_the_wire_in_a_few_bytes() {
        let mut poll = Poll::open(2, people_and_computer(1));
        assert!(poll.cast(0, Choice::Shown(1)));
        while poll.drawn().is_none() {
            poll.step(0.05);
        }
        let ballot = poll.ballot(0);
        let bytes = postcard::to_allocvec(&ballot).unwrap();
        assert!(bytes.len() <= 32, "{}", bytes.len());
        assert_eq!(postcard::from_bytes::<Ballot>(&bytes).unwrap(), ballot);
    }

    #[test]
    fn nobody_having_voted_the_result_stands_without_the_tick_going_round() {
        let dt = 1.0 / 60.0;
        let mut poll = Poll::open(4, [Voter::Person; ARENA_SEATS]);
        run(&mut poll, dt, VOTE_SECS + dt);
        let closed = poll.clock;
        let drawn = poll.drawn().unwrap();
        assert_eq!(drawn.rolls(), 0.0);
        assert_eq!(run(&mut poll, dt, SETTLE_SECS + 0.1), Some(drawn.map));
        assert!((poll.clock - closed - SETTLE_SECS).abs() < 2.0 * dt);
    }
}
