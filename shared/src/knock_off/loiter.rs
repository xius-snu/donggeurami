//! What the computer's players do on the ice before a game of Knock Off
//! (mine; the spec: "the computer's players ... come in one at a time and
//! stand about (or wander a little)"; given purpose on 2026-12-06, the
//! brief: walk as people do and stand where each kind would, "reacting in
//! the last seconds"): each, as it comes out onto the ice, looks round a
//! moment and walks, at a person's pace, to where its kind would stand
//! ([`Persona::stands`], thrown): the middle of the ice the first break
//! leaves; as far from everyone as there is; beside a person; or the side of
//! the island the first break leaves be (its going ice is drawn while the
//! table counts down). There it stands, looking about. In the last seconds of the
//! countdown it may think again of where it stands, as its kind does: the
//! dodger away from a person come near, the hunter after one, the feinter
//! somewhere else as often as not. Waiting long with nothing counting down,
//! it goes somewhere else now and then. Where each then stands, the game
//! begins (since 2026-11-27, Hajun: "i dont want fixed starting
//! positions"). One piece for the server's computer players online and the
//! device's own offline, as `bots::mingle` is for Bridge Wars' waiting room.
//!
//! **Since 2026-12-10 it chases nobody, and looks for a good spot** (Hajun:
//! "in the initial stage, i think the ai's, too often, just chase. but make
//! it so they not just chase but more try to find a good position in the
//! map too"). Until then whoever meant to stand beside a person kept beside
//! them at every step they took, and half the hunters and nearly half the
//! feinters meant to. Now fewer mean to stand by a person at all, and one
//! that does stands in from them, between them and the middle of what the
//! first break leaves, as far off as a charge (so that it is they who stand
//! nearer the edge), and stays there: only once they have gone well off
//! from where they stood does it think again, a moment later, and then it
//! goes after them as often as its kind does ([`Persona::follows`]), and
//! otherwise somewhere else to be. And a spot of its own, chosen as the
//! best to its kind's taste of a few dozen ([`super::Taste`]): deep in what
//! the first break leaves, not crowded, deeper than whoever is near it, on
//! the side the first break leaves be; as far from everyone as there is
//! not at the edge, but deep too. [`super::as_before`] has it walk as it
//! did, for the stand-ins to measure by.
//!
//! **Since 2026-12-16 most go out near the edge, away from everyone, as
//! people do** (Hajun: "in knock off, the ai's tend to choose the starting
//! position near the center, usually all clumped up together. but humans
//! would try to maybe position themself near the edges, away from each
//! other a bit more. make it more humanlike"). Until then most went to the
//! middle, or to the best spot to their taste, which was deep in the ice,
//! walking in from where they came out on their own sides, and each chose
//! clear only of where the others stood then, not of where they were going.
//! Now most go to a patch of their own ([`Spot::Own`], [`super::Patch`]): of
//! a few dozen spots thrown, and where it stands, one of the best by chance,
//! as far in from the edge of what the first break leaves as it likes
//! (between one and three metres or so, thrown, and never on the ice that
//! goes), the nearest of the others as far off as there is, without walking
//! across the island for it; whatever it chooses, it chooses clear of where
//! the others are going as well as of where they stand; and standing, if
//! someone comes up close, a moment later it moves off to another patch,
//! or, as its kind is, holds its ground and faces them. A few still go to
//! the middle, deep in, or by a person, by chance. [`SPREADS`] switches it,
//! the old way kept behind it.
//!
//! **Nobody walks through anybody while the table waits** (Hajun: "collision
//! matters during waiting period too so u cant start on top of each other"):
//! one of them walking goes round whoever is in its way, or stops short of
//! them; one someone walks into steps back out of their way, onto the ice,
//! never off it, so that nobody begins on top of anyone. A person's own
//! device keeps their body clear of everyone's, theirs among them. Never
//! across a bay of the sea: by the island's own middle, which its outline
//! is drawn round, where the straight way would cross it.
//!
//! **Nothing here is a rule** (Hajun: "if some thing becomes a definite
//! if-then, then its not a real human, but a program"): where each means to
//! stand, how far in and how far beside, how fast it walks, how long it
//! looks round, whether it thinks again and of what are each thrown.
//!
//! Only where each stands and which way it faces comes of it, which is all
//! anyone is sent of a body.

use std::f32::consts::{PI, TAU};

use bevy::math::Vec2;

use super::computer::{STANDS_AWAY, STANDS_BESIDE, STANDS_GOOD, STANDS_KEPT_SIDE, STANDS_MIDDLE, STANDS_OWN, pick, switched};
use super::{BODY, FIRST_TURN, Floe, Persona, STOOD_BACK, as_before, persona_for};
use crate::bots::Dice;

/// Whether most of them go out to a patch of their own near the edge, away
/// from everyone, as people do, and choose where to stand clear of where
/// the others are going ([`Spot::Own`]; since 2026-12-16, Hajun's): off,
/// each chooses as from 2026-12-10 until then, the middle or deep in the
/// ice the likeliest.
pub const SPREADS: bool = true;

/// Whether they spread out ([`SPREADS`]): as the game has it, or as a test
/// run's `RT_KO_SPREAD` says (1 or 0), for the stand-ins to measure by; and
/// never as they walked until 2026-12-10 ([`as_before`]).
fn spreads() -> bool {
    !as_before() && switched("RT_KO_SPREAD", SPREADS)
}

/// How much room every body keeps from every other while the table waits,
/// middle to middle, in metres: two bodies as the slide has them
/// ([`BODY`]), so that wherever anyone begins, nobody begins on anyone.
pub const ROOM: f32 = 2.0 * BODY;
/// How fast it walks, in metres a second: as fast as a person walks (7),
/// now and then a little slower, down to the first (half of them faster
/// than 6.85, one in eight slower than 6.2).
const WALK: (f32, f32) = (5.8, 7.0);
/// How fast it steps back out of the way of someone who has walked into
/// it, in metres a second at the most: a quick step, slower than they walk.
const GIVE_WAY: f32 = 3.0;
/// How long it looks round as it comes out before it sets off, and how long
/// it stands before it looks round again, in seconds, at the least and at
/// the most.
const SETS_OFF: (f32, f32) = (0.15, 0.9);
const STAND: (f32, f32) = (0.8, 3.0);
/// How long before the game begins it may think again of where it stands,
/// in seconds.
const LAST_SECONDS: (f32, f32) = (0.9, 2.2);
/// How long it waits, with nothing counting down, before it goes somewhere
/// else, in seconds.
const RESETTLE: (f32, f32) = (5.0, 11.0);
/// How far in from the edge of the ice the first break leaves it means to
/// stand, in metres (no further in than most of the way to its deepest
/// spot); and how far from a person it stands beside, middle to middle.
const DEEP: (f32, f32) = (1.2, 2.6);
const BESIDE: (f32, f32) = (1.7, 2.6);
/// How far a person may go from where it stands beside them before it
/// follows, in metres: until 2026-12-10, at every step they took.
const FOLLOWS: f32 = 1.2;
/// Since 2026-12-10, standing by a person: how far in from them it stands,
/// as far as a charge (middle to middle, in metres); how far they may go
/// from where they stood as it chose before it thinks again, thrown between
/// these each time; and how long it takes to, in seconds.
const STRIKE: (f32, f32) = (2.6, 4.2);
const MOVED_OFF: (f32, f32) = (2.5, 4.0);
const REACTS: (f32, f32) = (0.35, 0.9);
/// How many spots it weighs for the best to its taste ([`super::Taste`]);
/// how near another body is crowding it, in metres; and how far off
/// whoever is deeper or shallower than it counts for half, in metres.
const GOOD_TRIES: usize = 36;
const CROWDED: f32 = 4.5;
const HALF_AS_NEAR: f32 = 4.0;
/// As far from everyone as there is (since 2026-12-10): further off than
/// this counts no more, and every metre deeper counts as much as one
/// further off, so that it is not at the edge.
const AWAY_ENOUGH: f32 = 7.0;
/// A patch of its own (since 2026-12-16, [`SPREADS`]): how many spots it
/// weighs besides where it stands, thrown on the ice the first break leaves
/// between these shares of the way out from the island's middle to its
/// edge; no nearer that edge than this, in metres (half as deep as the ice
/// is at its deepest, on ice no deeper than twice that), nor further in
/// than this share of how deep the ice is at its deepest, however far in
/// its kind likes to stand ([`super::Patch::edge`]).
const OWN_TRIES: usize = 48;
const OWN_OUT: (f32, f32) = (0.35, 0.98);
const EDGE_LEAST: f32 = 0.9;
const EDGE_SHARE: f32 = 0.45;
/// How far off the nearest of the others is far enough, in metres, thrown
/// between these each time it chooses (four spread round ice nine metres
/// out stand about eight apart); and out to how far, in metres, another
/// still crowds a spot a little.
const ENOUGH: (f32, f32) = (6.5, 9.0);
const CROWDS: f32 = 6.0;
/// How far off standing as far in as it likes a spot has to be, in metres,
/// to be worth a whole [`super::Patch::fit`] less; and how far it has to
/// walk to it, for a whole [`super::Patch::walk`].
const FIT_BY: f32 = 2.0;
const WALK_BY: f32 = 10.0;
/// How much more it makes of the side the first break leaves be than its
/// kind does, there being where it means to stand ([`Spot::KeptSide`],
/// with [`SPREADS`]).
const KEPT_SIDE_MORE: f32 = 1.2;
/// Standing (since 2026-12-16, [`SPREADS`]): how near someone has to come
/// for it to mind, in metres middle to middle, thrown between these each
/// time it chooses where to stand; how many times before a game it moves
/// off for it at the most; and how long, once it has done something about
/// it, before it minds anyone again, in seconds.
const TOO_CLOSE: (f32, f32) = (2.6, 3.8);
const MOVES_OFF: u8 = 2;
const MINDS_AGAIN: (f32, f32) = (1.2, 2.5);
/// How much of the island the first break must take on one side, in
/// metres, for that side to be one to keep away from.
const BITES: f32 = 0.8;
/// How near a person, in metres, is near, in the last seconds.
const NEAR: f32 = 3.0;
/// How fast it turns, in radians a second.
const TURN: f32 = 6.0;
/// This near where it was going, it is there, in metres.
const THERE: f32 = 0.1;
/// How far apart along a way it looks that the ice is under it, in metres.
const LOOK_ALONG: f32 = 0.4;
/// How long it waits for whoever stands in its way before it stands where
/// it is, in seconds.
const STUCK: f32 = 1.0;

/// Where one of them means to stand: the middle of the ice the first break
/// leaves, as far from everyone as there is, by the person in a seat
/// (beside them until 2026-12-10, in from them since), the side of the
/// island the first break leaves be, the best spot to its taste, or (since
/// 2026-12-16) a patch of its own near the edge, away from everyone.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Spot {
    Middle,
    Away,
    Beside(usize),
    KeptSide,
    Good,
    Own,
}

/// One of them on the ice.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Stroller {
    at: Vec2,
    /// Its turn about the upright, in radians (-Z turned by it is ahead).
    yaw: f32,
    kind: &'static Persona,
    /// Where it means to stand, where that is, and how far beside a person
    /// it is; whether it is walking there, and by where first (the
    /// island's middle, where the straight way crosses the sea), how fast,
    /// and how long it has been held up.
    spot: Option<Spot>,
    goal: Vec2,
    beside: f32,
    walking: bool,
    via: Option<Vec2>,
    pace: f32,
    stuck: f32,
    /// Which way it is turning to face, standing, and how long before it
    /// looks round again (or, not yet set off, before it does).
    face: f32,
    wait: f32,
    /// How long since it chose where to stand, and how long it waits with
    /// nothing counting down before it chooses again.
    since: f32,
    resettle: f32,
    /// How long before the game it thinks again, if it will.
    again: Option<f32>,
    /// By a person (since 2026-12-10): where they stood as it chose, how
    /// far from there they may go before it thinks again, and, once they
    /// have, how long before it does.
    person_was: Vec2,
    moved_off: f32,
    noticed: Option<f32>,
    /// Standing (since 2026-12-16, [`SPREADS`]): how near someone has to
    /// come for it to mind; once someone has, how long before it does
    /// something about it; how long before it minds anyone again; and how
    /// many times it has moved off for someone.
    close_in: f32,
    minding: Option<f32>,
    calm: f32,
    moved: u8,
}

/// The computer's players on the ice while a table waits, by seat.
#[derive(Clone, Debug)]
pub struct Loiter {
    seed: u64,
    dice: Dice,
    them: Vec<Option<Stroller>>,
    /// Whether they walk as they did until 2026-12-10 ([`as_before`]: never
    /// in the game).
    before: bool,
    /// Whether they spread out near the edge ([`SPREADS`]).
    spread: bool,
}

impl Loiter {
    /// Nobody yet, at a table whose game will be thrown from `seed` (the
    /// very seed its [`super::Game`] is made with, so that each of the
    /// computer's players is the kind here that it will be in the game,
    /// [`persona_for`]); its own dice thrown from it too.
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            dice: Dice::new(seed ^ 0x6B6E_6F63_6B5F_6F66),
            them: Vec::new(),
            before: as_before(),
            spread: spreads(),
        }
    }

    /// The computer's player in `seat` has come out onto the ice, standing
    /// at `at` (across the ground: x, z) and facing `yaw`: it looks round a
    /// moment first.
    pub fn enter(&mut self, seat: usize, at: Vec2, yaw: f32) {
        if self.them.len() <= seat {
            self.them.resize(seat + 1, None);
        }
        let kind = persona_for(self.seed, seat);
        let wait = self.dice.around(SETS_OFF.0, SETS_OFF.1);
        let again = (self.dice.roll() < kind.thinks_again).then(|| self.dice.around(LAST_SECONDS.0, LAST_SECONDS.1));
        let resettle = self.dice.around(RESETTLE.0, RESETTLE.1);
        self.them[seat] = Some(Stroller {
            at,
            yaw,
            kind,
            spot: None,
            goal: at,
            beside: BESIDE.0,
            walking: false,
            via: None,
            pace: 0.0,
            stuck: 0.0,
            face: yaw,
            wait,
            since: 0.0,
            resettle,
            again,
            person_was: at,
            moved_off: MOVED_OFF.1,
            noticed: None,
            close_in: TOO_CLOSE.0,
            minding: None,
            calm: 0.0,
            moved: 0,
        });
    }

    /// Whether the player in `seat` is on the ice here.
    pub fn has(&self, seat: usize) -> bool {
        self.them.get(seat).is_some_and(Option::is_some)
    }

    /// The player in `seat` is here no more.
    pub fn leave(&mut self, seat: usize) {
        if let Some(it) = self.them.get_mut(seat) {
            *it = None;
        }
    }

    /// Everyone has gone: the game has begun, and places them itself.
    pub fn clear(&mut self) {
        self.them.clear();
    }

    /// The player in `seat`, `dt` seconds on, on `floe` (whole: nothing
    /// breaks while a table waits), with everyone on the ice where
    /// `everyone` has them (by seat, it too; none for nobody), `people`
    /// saying whose seats are people's, and `left` seconds before the game
    /// begins if it counts down: where it stands now (x, z) and which way it
    /// faces. None for a seat it does not have.
    pub fn step(&mut self, seat: usize, everyone: &[Option<Vec2>], people: &[bool], floe: &Floe, left: Option<f32>, dt: f32) -> Option<(Vec2, f32)> {
        let mut it = (*self.them.get(seat)?)?;
        let dt = dt.clamp(0.0, 0.25);
        let others: Vec<Vec2> = everyone
            .iter()
            .enumerate()
            .filter(|&(other, _)| other != seat)
            .filter_map(|(_, at)| *at)
            .collect();
        it.since += dt;
        if it.spot.is_some() {
            // In the last seconds, it may think again.
            if let (Some(left), Some(again)) = (left, it.again)
                && left <= again
            {
                it.again = None;
                let spot = self.again(seat, &it, everyone, people);
                self.make_for(seat, &mut it, spot, everyone, floe);
            }
            // A long wait with nothing counting down: somewhere else.
            if left.is_none() && !it.walking && it.since >= it.resettle {
                it.resettle = self.dice.around(RESETTLE.0, RESETTLE.1);
                let spot = self.choose(seat, &it, everyone, people);
                self.make_for(seat, &mut it, spot, everyone, floe);
            }
            // By someone who has moved off: until 2026-12-10 after them at
            // every step they took; since, only once they have gone well off
            // from where they stood as it chose, and a moment after that, as
            // often as its kind goes after anyone, and otherwise somewhere
            // else to be (Hajun: "too often, just chase").
            if let Some(Spot::Beside(person)) = it.spot
                && let Some(there) = everyone.get(person).copied().flatten()
            {
                if self.before {
                    if (it.goal.distance(there) - it.beside).abs() > FOLLOWS {
                        self.make_for(seat, &mut it, Spot::Beside(person), everyone, floe);
                    }
                } else {
                    if it.noticed.is_none() && there.distance(it.person_was) > it.moved_off {
                        it.noticed = Some(self.dice.around(REACTS.0, REACTS.1));
                    }
                    if let Some(wait) = it.noticed {
                        it.noticed = Some(wait - dt);
                        if wait - dt <= 0.0 {
                            let spot = if self.dice.roll() < it.kind.follows {
                                Spot::Beside(person)
                            } else {
                                self.choose_but(seat, &it, everyone, people, Some(STANDS_BESIDE))
                            };
                            self.make_for(seat, &mut it, spot, everyone, floe);
                        }
                    }
                }
            }
            // Someone come up close to where it stands (since 2026-12-16):
            // a moment later it moves off to another patch of its own, or,
            // as its kind is, holds its ground and faces them; not by a
            // person it means to stand by, and twice before a game at the
            // most.
            if self.spread && !matches!(it.spot, Some(Spot::Beside(_))) {
                it.calm = (it.calm - dt).max(0.0);
                let close = if it.walking {
                    None
                } else {
                    self.claimed(seat, everyone)
                        .into_iter()
                        .filter(|there| there.distance(it.at) < it.close_in)
                        .min_by(|a, b| a.distance_squared(it.at).total_cmp(&b.distance_squared(it.at)))
                };
                if it.minding.is_none() && close.is_some() && it.calm <= 0.0 && it.moved < MOVES_OFF {
                    it.minding = Some(self.dice.around(REACTS.0, REACTS.1));
                }
                if let Some(wait) = it.minding {
                    if wait > dt {
                        it.minding = Some(wait - dt);
                    } else {
                        it.minding = None;
                        it.calm = self.dice.around(MINDS_AGAIN.0, MINDS_AGAIN.1);
                        if let Some(there) = close {
                            if self.dice.roll() < it.kind.patch.gives_way {
                                it.moved += 1;
                                self.make_for(seat, &mut it, Spot::Own, everyone, floe);
                            } else if there.distance(it.at) > 0.3 {
                                it.face = facing(there - it.at);
                                it.wait = self.dice.around(STAND.0, STAND.1);
                            }
                        }
                    }
                }
            }
        }
        if it.walking {
            self.walk(&mut it, &others, everyone, floe, dt);
        } else {
            it.yaw = turned(it.yaw, it.face, TURN * dt);
            it.wait -= dt;
            if it.wait <= 0.0 {
                if it.spot.is_none() {
                    let spot = self.choose(seat, &it, everyone, people);
                    self.make_for(seat, &mut it, spot, everyone, floe);
                } else {
                    it.face = self.look_round(&it, &others, everyone, floe);
                    it.wait = self.dice.around(STAND.0, STAND.1);
                }
            }
        }
        // Whoever has walked into it: it steps back out of their way, on
        // the ice.
        let mut away = Vec2::ZERO;
        for &other in &others {
            let apart = it.at - other;
            let far = apart.length();
            if far < ROOM {
                let way = apart.try_normalize().unwrap_or_else(|| (it.at - floe.middle(FIRST_TURN)).normalize_or(Vec2::X));
                away += way * (ROOM - far);
            }
        }
        if away.length_squared() > 1e-10 {
            let step = away.clamp_length_max(GIVE_WAY * dt);
            it.at = floe.nearest_inside(it.at + step, FIRST_TURN, STOOD_BACK);
        }
        self.them[seat] = Some(it);
        Some((it.at, it.yaw))
    }

    /// Where the player in `seat` means to stand, thrown as its kind leans:
    /// by a person only with one on the ice, which of them thrown.
    fn choose(&mut self, seat: usize, it: &Stroller, everyone: &[Option<Vec2>], people: &[bool]) -> Spot {
        self.choose_but(seat, it, everyone, people, None)
    }

    /// The same, but never `but` of [`Persona::stands`] (none, any of them).
    fn choose_but(&mut self, seat: usize, it: &Stroller, everyone: &[Option<Vec2>], people: &[bool], but: Option<usize>) -> Spot {
        let mut odds = stands(it.kind, self.before, self.spread);
        let persons = persons(seat, everyone, people);
        if persons.is_empty() {
            odds[STANDS_BESIDE] = 0.0;
        }
        if let Some(but) = but {
            odds[but] = 0.0;
        }
        let which = pick(&mut self.dice, &odds);
        self.spot_of(which, &persons)
    }

    /// What the player in `seat` makes of where it stands in the last
    /// seconds: it stays as often as its kind does; otherwise it throws again
    /// for somewhere else, a person near it sending the kinds that seldom
    /// stand beside one away and drawing those that do.
    fn again(&mut self, seat: usize, it: &Stroller, everyone: &[Option<Vec2>], people: &[bool]) -> Spot {
        let Some(spot) = it.spot else {
            return self.choose(seat, it, everyone, people);
        };
        if self.dice.roll() < it.kind.stays {
            return spot;
        }
        let persons = persons(seat, everyone, people);
        let near = persons.iter().any(|&person| everyone[person].is_some_and(|there| there.distance(it.at) < NEAR));
        let mut odds = stands(it.kind, self.before, self.spread);
        if persons.is_empty() {
            odds[STANDS_BESIDE] = 0.0;
        }
        if near {
            // How drawn to people its kind is: how often it went to stand
            // beside one until 2026-12-10, and since how often it goes after
            // one who has gone off. Those that seldom do go away from them:
            // since 2026-12-16, to a patch of their own.
            let bold = if self.before { odds[STANDS_BESIDE] } else { it.kind.follows };
            let away = if self.spread { STANDS_OWN } else { STANDS_AWAY };
            odds[away] *= 1.0 + 4.0 * (0.4 - bold).max(0.0);
            odds[STANDS_BESIDE] *= 1.0 + 2.0 * bold;
        }
        // Somewhere else than it was (the best spot to its taste, or a patch
        // of its own, may be another now, everyone having moved).
        match spot {
            Spot::Middle => odds[STANDS_MIDDLE] = 0.0,
            Spot::Away => odds[STANDS_AWAY] = 0.0,
            Spot::KeptSide => odds[STANDS_KEPT_SIDE] = 0.0,
            Spot::Beside(_) | Spot::Good | Spot::Own => {}
        }
        if odds.iter().sum::<f32>() <= 0.0 {
            return spot;
        }
        let which = pick(&mut self.dice, &odds);
        self.spot_of(which, &persons)
    }

    /// The spot of `which` of [`Persona::stands`]: beside one of `persons`,
    /// thrown.
    fn spot_of(&mut self, which: usize, persons: &[usize]) -> Spot {
        match which {
            STANDS_MIDDLE => Spot::Middle,
            STANDS_AWAY => Spot::Away,
            STANDS_BESIDE if !persons.is_empty() => Spot::Beside(persons[((self.dice.roll() * persons.len() as f32) as usize).min(persons.len() - 1)]),
            STANDS_BESIDE => Spot::Middle,
            STANDS_GOOD => Spot::Good,
            STANDS_OWN => Spot::Own,
            _ => Spot::KeptSide,
        }
    }

    /// Sets the player in `seat` off for `spot`: where that is, thrown (on
    /// the ice the first break leaves, well in from its edge, clear of
    /// everyone), and the way there, by the island's middle where the
    /// straight way crosses the sea; where there is no such place or way,
    /// it stands where it is.
    fn make_for(&mut self, seat: usize, it: &mut Stroller, spot: Spot, everyone: &[Option<Vec2>], floe: &Floe) {
        it.spot = Some(spot);
        it.since = 0.0;
        it.noticed = None;
        if self.spread {
            it.close_in = self.dice.around(TOO_CLOSE.0, TOO_CLOSE.1);
            it.minding = None;
        }
        if let Spot::Beside(person) = spot
            && !self.before
        {
            it.person_was = everyone.get(person).copied().flatten().unwrap_or(it.at);
            it.moved_off = self.dice.around(MOVED_OFF.0, MOVED_OFF.1);
        }
        let Some((goal, beside)) = self.place(seat, it, spot, everyone, floe) else {
            it.walking = false;
            it.wait = self.dice.around(STAND.0, STAND.1);
            return;
        };
        let via = if ice_all_the_way(floe, it.at, goal) {
            None
        } else if ice_all_the_way(floe, it.at, Vec2::ZERO) && ice_all_the_way(floe, Vec2::ZERO, goal) {
            Some(Vec2::ZERO)
        } else {
            it.walking = false;
            it.wait = self.dice.around(STAND.0, STAND.1);
            return;
        };
        it.goal = goal;
        it.beside = beside;
        it.via = via;
        it.walking = it.at.distance(goal) > THERE;
        it.pace = WALK.1 - (WALK.1 - WALK.0) * self.dice.roll().powi(3);
        it.stuck = 0.0;
    }

    /// Where `spot` is for the player in `seat`, now, and how far beside a
    /// person that is: the ice the first break leaves ([`FIRST_TURN`]'s
    /// next) at least a thrown way in from its edge (a patch of its own, as
    /// far in as it likes) and clear of everyone: of where they stand, and
    /// since 2026-12-16 ([`SPREADS`]) of where the others of the computer's
    /// are going.
    fn place(&mut self, seat: usize, it: &Stroller, spot: Spot, everyone: &[Option<Vec2>], floe: &Floe) -> Option<(Vec2, f32)> {
        let kept = FIRST_TURN + 1;
        let deep = self.dice.around(DEEP.0, DEEP.1).min(0.7 * floe.deepest(kept));
        let others: Vec<Vec2> = if self.spread {
            self.claimed(seat, everyone)
        } else {
            everyone
                .iter()
                .enumerate()
                .filter(|&(other, _)| other != seat)
                .filter_map(|(_, at)| *at)
                .collect()
        };
        // Clear of everyone by a body and a bit; since 2026-12-16 by as near
        // as it minds anyone coming, so that two going for the middle, or in
        // from the same person, do not stand there shoulder to shoulder.
        let clear = if self.spread { it.close_in.max(ROOM + 0.3) } else { ROOM + 0.3 };
        let thrown = |dice: &mut Dice, within: f32| Vec2::from_angle(dice.between(0.0, TAU)) * dice.between(0.0, within);
        match spot {
            Spot::Middle => {
                let near = floe.middle(kept) + thrown(&mut self.dice, 1.5);
                Some((floe.free_spot(near, &others, kept, deep, clear), 0.0))
            }
            Spot::Away => {
                // As far from everyone as there is: until 2026-12-10 at the
                // edge or not, a body's reach or two in; since, deep too.
                let mut best: Option<(f32, Vec2)> = None;
                for _ in 0..40 {
                    let way = Vec2::from_angle(self.dice.between(0.0, TAU));
                    let at = way * floe.reach_in(kept, way) * self.dice.between(0.15, 0.95);
                    let depth = floe.depth(at, kept);
                    if depth < deep {
                        continue;
                    }
                    let room = others.iter().map(|other| other.distance(at)).fold(f32::INFINITY, f32::min);
                    let score = if self.before { room } else { room.min(AWAY_ENOUGH) + depth };
                    if best.is_none_or(|(most, _)| score > most) {
                        best = Some((score, at));
                    }
                }
                best.map(|(_, at)| (at, 0.0))
            }
            Spot::Beside(person) if self.before => {
                let there = everyone.get(person).copied().flatten()?;
                let beside = self.dice.around(BESIDE.0, BESIDE.1);
                let from = (it.at - there).try_normalize().unwrap_or(Vec2::X);
                let way = Vec2::from_angle(self.dice.between(-0.7, 0.7)).rotate(from);
                let at = floe.nearest_inside(there + way * beside, kept, deep.min(1.0));
                Some((at, at.distance(there)))
            }
            Spot::Beside(person) => {
                // In from them, toward the middle of what the first break
                // leaves, as far off as a charge: so that it is they who
                // stand nearer the edge (since 2026-12-10).
                let there = everyone.get(person).copied().flatten()?;
                let inward = (floe.middle(kept) - there).try_normalize().unwrap_or_else(|| (it.at - there).normalize_or(Vec2::X));
                let way = Vec2::from_angle(self.dice.between(-0.8, 0.8)).rotate(inward);
                let at = floe.free_spot(there + way * self.dice.around(STRIKE.0, STRIKE.1), &others, kept, deep.min(1.0), clear);
                Some((at, at.distance(there)))
            }
            Spot::Own => {
                let at = self.own_spot(it, &others, floe, 0.0);
                Some((floe.free_spot(at, &others, kept, least_in(floe), clear), 0.0))
            }
            Spot::KeptSide if self.spread => {
                // A patch of its own, the more on the side the first break
                // leaves be (since 2026-12-16): until then, the middle if no
                // side of the island goes much more than the rest.
                let at = self.own_spot(it, &others, floe, KEPT_SIDE_MORE);
                Some((floe.free_spot(at, &others, kept, least_in(floe), clear), 0.0))
            }
            Spot::KeptSide => {
                // The side away from where the first break takes the most.
                let near = match bite(floe) {
                    Some(toward) => {
                        let way = Vec2::from_angle(self.dice.between(-0.6, 0.6)).rotate(-toward);
                        way * floe.reach_in(kept, way) * self.dice.around(0.4, 0.75)
                    }
                    None => floe.middle(kept) + thrown(&mut self.dice, 1.5),
                };
                Some((floe.free_spot(near, &others, kept, deep, clear), 0.0))
            }
            Spot::Good => {
                let at = self.good_spot(it.kind, &others, floe, deep);
                Some((floe.free_spot(at, &others, kept, deep, clear), 0.0))
            }
        }
    }

    /// The best spot on the ice the first break leaves to the taste of one
    /// of `kind` ([`super::Taste`], since 2026-12-10), of [`GOOD_TRIES`]
    /// thrown at least `deep` in from its edge, `others` standing where they
    /// are: one of the best by chance, the better likelier, as hot as its
    /// kind's choosing is; the middle of it, if none is that deep.
    fn good_spot(&mut self, kind: &Persona, others: &[Vec2], floe: &Floe, deep: f32) -> Vec2 {
        let kept = FIRST_TURN + 1;
        let taste = kind.taste;
        let deepest = floe.deepest(kept).max(0.1);
        let away = bite(floe).map(|toward| -toward);
        let mut spots: Vec<(f32, Vec2)> = Vec::with_capacity(GOOD_TRIES);
        for _ in 0..GOOD_TRIES {
            let way = Vec2::from_angle(self.dice.between(0.0, TAU));
            let at = way * floe.reach_in(kept, way) * self.dice.between(0.05, 0.95);
            let depth = floe.depth(at, kept);
            if depth < deep {
                continue;
            }
            let mut crowded = 0.0;
            let mut inside = 0.0;
            for &other in others {
                let far = other.distance(at);
                let near = (1.0 - far / CROWDED).max(0.0);
                crowded += near * near;
                let deeper = ((depth - floe.depth(other, kept)) / deepest).clamp(-1.0, 1.0);
                inside += deeper / (1.0 + (far / HALF_AS_NEAR) * (far / HALF_AS_NEAR));
            }
            let kept_side = away.map_or(0.0, |away| at.normalize_or_zero().dot(away));
            let score = taste.deep * depth / deepest - taste.room * crowded + taste.inside * inside + taste.kept * kept_side;
            spots.push((score, at));
        }
        let best = spots.iter().map(|(score, _)| *score).fold(f32::MIN, f32::max);
        if spots.is_empty() {
            return floe.middle(kept);
        }
        let heat = taste.heat.max(0.02);
        let odds: Vec<f32> = spots.iter().map(|(score, _)| ((score - best) / heat).exp()).collect();
        spots[pick(&mut self.dice, &odds)].1
    }

    /// A patch of its own (since 2026-12-16, [`SPREADS`]), `others` standing
    /// or going where they are: of where it stands and [`OWN_TRIES`] spots
    /// thrown on the ice the first break leaves, no nearer its edge than
    /// [`least_in`], one of the best to its kind's liking ([`super::Patch`])
    /// by chance, the better likelier: as far in from the edge as it likes,
    /// thrown this time; the nearest of the others as far off as is enough,
    /// thrown this time, and nobody else near either; not far to walk; and
    /// on the side the first break leaves be, as much more as `kept_more`.
    /// The middle of the ice, if nowhere is that far in.
    fn own_spot(&mut self, it: &Stroller, others: &[Vec2], floe: &Floe, kept_more: f32) -> Vec2 {
        let kept = FIRST_TURN + 1;
        let patch = it.kind.patch;
        let least = least_in(floe);
        let want = self.dice.around(patch.edge.0, patch.edge.1).min(EDGE_SHARE * floe.deepest(kept)).max(least);
        let enough = self.dice.around(ENOUGH.0, ENOUGH.1);
        let away = bite(floe).map(|toward| -toward);
        let mut spots: Vec<(f32, Vec2)> = Vec::with_capacity(OWN_TRIES + 1);
        for tried in 0..=OWN_TRIES {
            let at = if tried == 0 {
                it.at
            } else {
                let way = Vec2::from_angle(self.dice.between(0.0, TAU));
                way * floe.reach_in(kept, way) * self.dice.between(OWN_OUT.0, OWN_OUT.1)
            };
            let depth = floe.depth(at, kept);
            if depth < least {
                continue;
            }
            let nearest = others.iter().map(|other| other.distance(at)).fold(enough, f32::min);
            let crowded: f32 = others
                .iter()
                .map(|other| {
                    let near = (1.0 - other.distance(at) / CROWDS).max(0.0);
                    near * near
                })
                .sum();
            let side = away.map_or(0.0, |away| at.normalize_or_zero().dot(away));
            let score = patch.room * (nearest / enough - 0.5 * crowded) - patch.fit * (depth - want).abs() / FIT_BY - patch.walk * it.at.distance(at) / WALK_BY
                + (patch.kept + kept_more) * side;
            spots.push((score, at));
        }
        if spots.is_empty() {
            return floe.middle(kept);
        }
        let best = spots.iter().map(|(score, _)| *score).fold(f32::MIN, f32::max);
        let heat = patch.heat.max(0.02);
        let odds: Vec<f32> = spots.iter().map(|(score, _)| ((score - best) / heat).exp()).collect();
        spots[pick(&mut self.dice, &odds)].1
    }

    /// Where everyone but the player in `seat` is, or is going: one of the
    /// computer's walking somewhere, where it is going (as anyone watching
    /// it walk would take it); anyone else, where they stand.
    fn claimed(&self, seat: usize, everyone: &[Option<Vec2>]) -> Vec<Vec2> {
        everyone
            .iter()
            .enumerate()
            .filter(|&(other, _)| other != seat)
            .filter_map(|(other, at)| {
                let at = (*at)?;
                Some(match self.them.get(other).copied().flatten() {
                    Some(it) if it.walking => it.goal,
                    _ => at,
                })
            })
            .collect()
    }

    /// A step of its walk: on toward where it is going, round whoever is in
    /// its way (straight on, or a little either side, whichever keeps clear
    /// and on the ice), held up by them a moment at the most; there, it
    /// stands, facing whoever it stands beside, or someone, or the middle.
    fn walk(&mut self, it: &mut Stroller, others: &[Vec2], everyone: &[Option<Vec2>], floe: &Floe, dt: f32) {
        let to = it.via.unwrap_or(it.goal);
        let off = to - it.at;
        let far = off.length();
        let step = it.pace * dt;
        if far <= step.max(THERE) {
            if it.via.take().is_some() {
                return;
            }
            if others.iter().all(|other| other.distance(to) >= ROOM) {
                it.at = to;
            }
            it.walking = false;
            it.face = self.look_round(it, others, everyone, floe);
            it.wait = self.dice.around(STAND.0, STAND.1);
            return;
        }
        let ahead = off / far;
        // Round whoever is nearest in its way, on the side away from them
        // first.
        let side = others
            .iter()
            .filter(|other| other.distance(it.at) < ROOM + 1.0)
            .min_by(|a, b| a.distance_squared(it.at).total_cmp(&b.distance_squared(it.at)))
            .map_or(1.0, |&other| if ahead.perp_dot(other - it.at) > 0.0 { -1.0 } else { 1.0 });
        for by in [0.0, 0.6, -0.6, 1.2, -1.2, 1.6, -1.6, 2.0] {
            let way = Vec2::from_angle(by * side).rotate(ahead);
            let next = it.at + way * step;
            let blocked = others.iter().any(|&other| next.distance(other) < ROOM && next.distance(other) < it.at.distance(other));
            if !blocked && floe.depth(next, FIRST_TURN) >= 0.5 * BODY {
                it.at = next;
                it.yaw = turned(it.yaw, facing(way), TURN * dt);
                it.stuck = 0.0;
                return;
            }
        }
        // Nowhere to go: it waits a moment, then stands where it is.
        it.stuck += dt;
        if it.stuck >= STUCK {
            it.walking = false;
            it.via = None;
            it.goal = it.at;
            it.wait = self.dice.around(STAND.0, STAND.1);
        }
    }

    /// Which way it faces, standing: whoever it stands beside, or, thrown,
    /// one of the others or the middle of the ice.
    fn look_round(&mut self, it: &Stroller, others: &[Vec2], everyone: &[Option<Vec2>], floe: &Floe) -> f32 {
        let toward = match it.spot {
            Some(Spot::Beside(person)) if self.dice.roll() < 0.7 => everyone.get(person).copied().flatten(),
            _ => None,
        }
        .or_else(|| {
            let near: Vec<Vec2> = others.iter().copied().filter(|at| at.distance(it.at) > 0.5).collect();
            let pick = (self.dice.roll() * (near.len() + 1) as f32) as usize;
            near.get(pick).copied()
        })
        .unwrap_or_else(|| floe.middle(FIRST_TURN));
        let way = toward - it.at;
        if way.length() > 0.3 { facing(way) } else { it.face }
    }
}

/// The seats of the people on the ice but `seat`.
fn persons(seat: usize, everyone: &[Option<Vec2>], people: &[bool]) -> Vec<usize> {
    (0..everyone.len())
        .filter(|&other| other != seat && people.get(other).copied().unwrap_or(false) && everyone[other].is_some())
        .collect()
}

/// Which way from the middle of the island (of length one) the first break
/// takes the most of it, if it takes at least [`BITES`] there.
fn bite(floe: &Floe) -> Option<Vec2> {
    let (whole, left) = (floe.rim_in(FIRST_TURN), floe.rim_in(FIRST_TURN + 1));
    whole
        .iter()
        .zip(left)
        .map(|(whole, left)| (whole.length() - left.length(), *whole))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .filter(|(taken, _)| *taken >= BITES)
        .map(|(_, toward)| toward.normalize_or(Vec2::X))
}

/// How near the edge of the ice the first break leaves a patch of its own
/// may be, in metres ([`EDGE_LEAST`]; on ice no more than twice as deep as
/// that at its deepest, half as deep as it is there).
fn least_in(floe: &Floe) -> f32 {
    EDGE_LEAST.min(0.5 * floe.deepest(FIRST_TURN + 1))
}

/// How likely one of `kind` is to mean to stand where, as so many chances
/// ([`Persona::stands`]); `before`, as it was until 2026-12-10, to measure
/// by ([`as_before`]); and not `spread`, as from then until 2026-12-16
/// ([`SPREADS`]).
fn stands(kind: &Persona, before: bool, spread: bool) -> [f32; 6] {
    #[cfg(test)]
    {
        if before {
            return as_it_was::stands(kind);
        }
    }
    #[cfg(not(test))]
    let _ = before;
    if spread { kind.stands } else { until_spreading::stands(kind) }
}

/// Where each kind meant to stand from 2026-12-10 until 2026-12-16, when
/// none had a patch of its own: for [`SPREADS`] off.
mod until_spreading {
    use super::Persona;

    /// Each kind's chances of the middle, away from everyone, by a person,
    /// the side the first break leaves be and the best spot to its taste,
    /// as they were then; and never a patch of its own.
    pub(super) fn stands(kind: &Persona) -> [f32; 6] {
        let [middle, away, beside, kept, good] = match kind.name {
            "hunter" => [0.15, 0.05, 0.3, 0.1, 0.4],
            "sniper" => [0.25, 0.15, 0.05, 0.2, 0.35],
            "dodger" => [0.15, 0.3, 0.0, 0.25, 0.3],
            "counter" => [0.25, 0.1, 0.15, 0.1, 0.4],
            "feinter" => [0.1, 0.15, 0.25, 0.15, 0.35],
            _ => [0.2, 0.2, 0.15, 0.2, 0.25],
        };
        [middle, away, beside, kept, good, 0.0]
    }
}

/// How it was until 2026-12-10, for the stand-ins to measure by.
#[cfg(test)]
mod as_it_was {
    use super::Persona;

    /// Each kind's chances of the middle, away from everyone, beside a
    /// person and the side the first break leaves be, as they were; and
    /// never the best spot to its taste nor a patch of its own, which were
    /// not.
    pub(super) fn stands(kind: &Persona) -> [f32; 6] {
        let [middle, away, beside, kept] = match kind.name {
            "hunter" => [0.25, 0.1, 0.5, 0.15],
            "sniper" => [0.35, 0.25, 0.1, 0.3],
            "dodger" => [0.2, 0.4, 0.0, 0.4],
            "counter" => [0.4, 0.2, 0.25, 0.15],
            "feinter" => [0.15, 0.2, 0.45, 0.2],
            _ => [0.25, 0.25, 0.25, 0.25],
        };
        [middle, away, beside, kept, 0.0, 0.0]
    }
}

/// Whether there is ice under a body all the way from `from` to `to`, its
/// middle never nearer the edge than half a body.
fn ice_all_the_way(floe: &Floe, from: Vec2, to: Vec2) -> bool {
    let steps = (from.distance(to) / LOOK_ALONG).ceil().max(1.0) as usize;
    (1..=steps).all(|k| floe.depth(from.lerp(to, k as f32 / steps as f32), FIRST_TURN) >= 0.5 * BODY)
}

/// Which way something faces that looks along `way` across the ground (x,
/// z): its turn about the upright from -Z.
fn facing(way: Vec2) -> f32 {
    (-way.x).atan2(-way.y)
}

/// `from` turned toward `to` by no more than `most`, the short way round.
fn turned(from: f32, to: f32, most: f32) -> f32 {
    let off = (to - from + PI).rem_euclid(TAU) - PI;
    from + off.clamp(-most, most)
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3Swizzles;

    use super::*;
    use crate::knock_off::{PERSONAS, waiting_spot};

    /// The table's countdown, in seconds.
    const COUNTDOWN: f32 = 5.0;
    /// Near a person, in metres: within a charge of them.
    const BY_A_PERSON: f32 = 4.5;

    /// How the computer's players walk before the game: as until
    /// 2026-12-10; as from then until 2026-12-16, none going out to a patch
    /// of its own ([`SPREADS`] off); or as now.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Way {
        Before,
        Until,
        Now,
    }

    /// A table of a person in seat 0 standing at `you` and the computer's
    /// three on `floe`, thrown from `seed`, walked through its countdown at
    /// thirty steps a second: where everyone stood at every step.
    fn counted_down(seed: u64, floe: &Floe, you: impl Fn(f32) -> Vec2) -> Vec<Vec<Option<Vec2>>> {
        counted_down_as(seed, floe, you, Way::Now).0
    }

    /// The same, the computer's three walking the `way` they did; and how
    /// long, all told, any of them walked to stand by the person, in
    /// seconds.
    fn counted_down_as(seed: u64, floe: &Floe, you: impl Fn(f32) -> Vec2, way: Way) -> (Vec<Vec<Option<Vec2>>>, f32) {
        let mut loiter = Loiter::new(seed);
        loiter.before = way == Way::Before;
        loiter.spread = way == Way::Now;
        let mut everyone: Vec<Option<Vec2>> = (0..4).map(|seat| Some(waiting_spot(seat, floe).0.xz())).collect();
        everyone[0] = Some(you(0.0));
        for seat in 1..4 {
            loiter.enter(seat, everyone[seat].unwrap(), 0.0);
        }
        let people = [true, false, false, false];
        let dt = 1.0 / 30.0;
        let mut steps = Vec::new();
        let mut gone = 0.0;
        let mut chased = 0.0;
        while gone < COUNTDOWN {
            gone += dt;
            everyone[0] = Some(you(gone));
            for seat in 1..4 {
                let (at, yaw) = loiter.step(seat, &everyone, &people, floe, Some(COUNTDOWN - gone), dt).expect("on the ice");
                assert!(yaw.is_finite());
                everyone[seat] = Some(at);
                if let Some(it) = &loiter.them[seat]
                    && it.walking
                    && it.spot == Some(Spot::Beside(0))
                {
                    chased += dt;
                }
            }
            steps.push(everyone.clone());
        }
        (steps, chased)
    }

    #[test]
    fn they_walk_as_people_do_to_where_they_mean_to_stand_on_the_ice_and_apart() {
        let mut walked_far = 0;
        for seed in 0..40 {
            let floe = Floe::thrown(seed + 500);
            let you = waiting_spot(0, &floe).0.xz();
            let steps = counted_down(seed, &floe, |_| you);
            for seat in 1..4 {
                let mut fastest = 0.0f32;
                for pair in steps.windows(2) {
                    let (was, at) = (pair[0][seat].unwrap(), pair[1][seat].unwrap());
                    fastest = fastest.max(was.distance(at) * 30.0);
                    // Never off the ice.
                    assert!(floe.depth(at, FIRST_TURN) >= 0.0, "seed {seed} seat {seat} at {at}");
                }
                // As fast as a person walks, and no faster (a step back out
                // of someone's way on top, at the most).
                assert!(fastest <= WALK.1 + GIVE_WAY + 0.1, "seed {seed} seat {seat}: {fastest} m/s");
                let (first, last) = (steps[0][seat].unwrap(), steps[steps.len() - 1][seat].unwrap());
                if first.distance(last) > 3.0 {
                    walked_far += 1;
                    // And no slower, on the way: not a stroll.
                    assert!(fastest >= WALK.0 - 0.1, "seed {seed} seat {seat}: {fastest} m/s at the most");
                }
            }
            // Nobody on anybody as the game begins.
            let last = &steps[steps.len() - 1];
            for one in 0..4 {
                for other in one + 1..4 {
                    let apart = last[one].unwrap().distance(last[other].unwrap());
                    assert!(apart > ROOM - 0.1, "seed {seed}: {one} and {other} {apart} apart");
                }
            }
        }
        // Most of them go somewhere, a good way off.
        assert!(walked_far >= 60, "{walked_far} of 120 walked far");
    }

    #[test]
    fn where_they_stand_differs_game_to_game_and_by_kind() {
        // At the end of the countdown: how far each kind stands from the
        // person, and how often within a few metres of them; and over the
        // games, where each seat ends up is all over the ice.
        let mut by_kind: Vec<(f32, u32, u32)> = vec![(0.0, 0, 0); PERSONAS.len()];
        let floe = Floe::thrown(77);
        let you = waiting_spot(0, &floe).0.xz();
        let mut ends: Vec<Vec2> = Vec::new();
        for seed in 0..200 {
            let steps = counted_down(seed, &floe, |_| you);
            let last = &steps[steps.len() - 1];
            for seat in 1..4 {
                let at = last[seat].unwrap();
                let kind = PERSONAS.iter().position(|kind| kind == persona_for(seed, seat)).unwrap();
                let far = at.distance(you);
                by_kind[kind].0 += far;
                // Within a charge of them (beside them, 3.2 m, until
                // 2026-12-10: since, in from them as far as a charge).
                by_kind[kind].1 += u32::from(far < BY_A_PERSON);
                by_kind[kind].2 += 1;
                if seat == 1 {
                    ends.push(at);
                }
            }
        }
        for (kind, (far, beside, games)) in PERSONAS.iter().zip(&by_kind) {
            println!("{:<8} {:.1} m from the person on average, within {BY_A_PERSON} m of them in {beside} of {games}", kind.name, far / *games as f32);
        }
        let share = |name: &str| {
            let (_, beside, games) = by_kind[PERSONAS.iter().position(|kind| kind.name == name).unwrap()];
            beside as f32 / games as f32
        };
        assert!(share("hunter") > share("dodger") + 0.2, "hunter {}, dodger {}", share("hunter"), share("dodger"));
        // Seat 1's spot, game to game: spread over the island.
        let middle = ends.iter().copied().sum::<Vec2>() / ends.len() as f32;
        let spread = ends.iter().map(|at| at.distance(middle)).sum::<f32>() / ends.len() as f32;
        assert!(spread > 2.5, "{spread}");
        let same = ends.windows(2).filter(|pair| pair[0].distance(pair[1]) < 0.5).count();
        assert!(same * 10 < ends.len(), "{same} of {} where the game before had it", ends.len());
    }

    #[test]
    fn in_the_last_seconds_some_think_again() {
        // The person walks up to whoever is nearest them in the last two
        // seconds: some of those walked up to move again, not all.
        let (mut moved, mut stayed) = (0, 0);
        for seed in 0..120 {
            let floe = Floe::thrown(seed + 900);
            let start = waiting_spot(0, &floe).0.xz();
            let quiet = counted_down(seed, &floe, |_| start);
            let settled = quiet[(3.0 * 30.0) as usize].clone();
            let (seat, there) = (1..4).map(|seat| (seat, settled[seat].unwrap())).min_by(|a, b| a.1.distance(start).total_cmp(&b.1.distance(start))).unwrap();
            let to = there + (start - there).normalize_or(Vec2::X) * 1.6;
            let walked = counted_down(seed, &floe, |gone| if gone < 3.0 { start } else { start.lerp(to, ((gone - 3.0) / 0.5).min(1.0)) });
            let (before, after) = (walked[(3.0 * 30.0) as usize][seat].unwrap(), walked[walked.len() - 1][seat].unwrap());
            if before.distance(after) > 1.5 {
                moved += 1;
            } else {
                stayed += 1;
            }
        }
        println!("walked up to: {moved} moved again, {stayed} stayed");
        assert!(moved >= 12 && stayed >= 12, "{moved} moved, {stayed} stayed");
    }

    #[test]
    fn they_chase_a_person_walking_about_far_less_than_they_did_and_stand_deeper() {
        // Hajun, 2026-12-10: "in the initial stage, i think the ai's, too
        // often, just chase. but make it so they not just chase but more try
        // to find a good position in the map too". A person walks round and
        // round the middle of the ice all through the countdown, as fast as
        // a person walks when looking about: how long the computer's three
        // spend walking after them, and how deep in what the first break
        // leaves they stand as the game begins, against how they walked
        // until then (the same seeds, the same islands); and as they walk
        // since 2026-12-16, out near the edge (`they_spread_out_near_the_
        // edges_and_apart_as_people_do`), chasing no more.
        let ways = [Way::Before, Way::Until, Way::Now];
        let (mut chased, mut deep, mut by_them) = ([0.0f32; 3], [0.0f32; 3], [0u32; 3]);
        let mut them = 0;
        for seed in 0..150 {
            let floe = Floe::thrown(seed + 300);
            let middle = floe.middle(FIRST_TURN + 1);
            let you = move |gone: f32| middle + Vec2::from_angle(1.2 * gone) * 3.0;
            for (at, way) in ways.into_iter().enumerate() {
                let (steps, chasing) = counted_down_as(seed, &floe, you, way);
                chased[at] += chasing;
                let last = &steps[steps.len() - 1];
                let person = last[0].unwrap();
                for seat in 1..4 {
                    let here = last[seat].unwrap();
                    deep[at] += floe.depth(here, FIRST_TURN + 1);
                    by_them[at] += u32::from(here.distance(person) < BY_A_PERSON);
                    if way == Way::Before {
                        them += 1;
                    }
                }
            }
        }
        let them = them as f32;
        for (at, way) in ways.into_iter().enumerate() {
            println!(
                "after a person walking about, {way:?}: {:.2} s of the countdown each walking after them; {:.2} m deep; within {BY_A_PERSON} m of them as it ends {:.0}%",
                chased[at] / them,
                deep[at] / them,
                100.0 * by_them[at] as f32 / them,
            );
        }
        assert!(chased[1] < 0.4 * chased[0], "{chased:?}");
        assert!(deep[1] > deep[0], "{deep:?}");
        assert!(chased[2] < 0.4 * chased[0], "{chased:?}");
        // And some still go and stand by them: not never.
        assert!(chased[1] > 0.0 && by_them[1] > 0, "{chased:?} {by_them:?}");
        assert!(chased[2] > 0.0 && by_them[2] > 0, "{chased:?} {by_them:?}");
    }

    /// Where the computer's three stand as the game begins, over a number of
    /// tables, as the `way` they walk has them: how far in from the edge of
    /// what the first break leaves, as a share of how deep the ice is at
    /// its deepest, how many within 3 m of its deepest spot, how far off the
    /// nearest of the others each is, how many tables had all three within
    /// 6 m of one another, how many stood where the first break goes, and
    /// how far each walked; by the person `you` (of the island, and of how
    /// far into the countdown).
    #[derive(Clone, Copy, Default, Debug)]
    struct Stood {
        them: u32,
        tables: u32,
        deep: f32,
        share: f32,
        middle: u32,
        nearest: f32,
        clumped: u32,
        going: u32,
        walked: f32,
    }

    impl Stood {
        fn of(tables: u64, way: Way, you: impl Fn(&Floe, f32) -> Vec2) -> Stood {
            let mut stood = Stood::default();
            for seed in 0..tables {
                let floe = Floe::thrown(seed * 7 + 4000);
                let kept = FIRST_TURN + 1;
                let (steps, _) = counted_down_as(seed, &floe, |gone| you(&floe, gone), way);
                let (first, last) = (&steps[0], &steps[steps.len() - 1]);
                stood.tables += 1;
                for seat in 1..4 {
                    let here = last[seat].unwrap();
                    let depth = floe.depth(here, kept);
                    stood.them += 1;
                    stood.deep += depth;
                    stood.share += depth / floe.deepest(kept);
                    stood.middle += u32::from(here.distance(floe.middle(kept)) < 3.0);
                    stood.going += u32::from(depth < 0.0);
                    stood.walked += here.distance(first[seat].unwrap());
                    stood.nearest += (0..4).filter(|&other| other != seat).map(|other| last[other].unwrap().distance(here)).fold(f32::INFINITY, f32::min);
                }
                // All three within 6 m of one another.
                let all_near = (1..4).all(|one| (1..4).all(|other| last[one].unwrap().distance(last[other].unwrap()) < 6.0));
                stood.clumped += u32::from(all_near);
            }
            stood
        }

        fn show(&self, what: &str) {
            let them = self.them as f32;
            println!(
                "{what:<34} {:.2} m in ({:.2} of the deepest), {:>3.0}% within 3 m of the middle, {:.2} m to the nearest, {:>3.0}% of tables all three within 6 m, {} on going ice, {:.2} m walked",
                self.deep / them,
                self.share / them,
                100.0 * self.middle as f32 / them,
                self.nearest / them,
                100.0 * self.clumped as f32 / self.tables as f32,
                self.going,
                self.walked / them,
            );
        }
    }

    #[test]
    fn they_spread_out_near_the_edges_and_apart_as_people_do() {
        // Hajun, 2026-12-16: "in knock off, the ai's tend to choose the
        // starting position near the center, usually all clumped up
        // together. but humans would try to maybe position themself near the
        // edges, away from each other a bit more. make it more humanlike."
        // The same tables walked as from 2026-12-10 and as now, with the
        // person standing where they came out, gone out near the edge on
        // their own side, or gone to the middle.
        let kept = FIRST_TURN + 1;
        let stays = |floe: &Floe, _: f32| waiting_spot(0, floe).0.xz();
        let out = |floe: &Floe, gone: f32| {
            let from = waiting_spot(0, floe).0.xz();
            let way = (from - floe.middle(kept)).normalize_or(Vec2::X);
            let to = floe.nearest_inside(floe.middle(kept) + way * floe.reach_in(kept, way), kept, 1.5);
            from.lerp(to, (gone / 1.0).min(1.0))
        };
        let middle = |floe: &Floe, gone: f32| waiting_spot(0, floe).0.xz().lerp(floe.middle(kept), (gone / 1.0).min(1.0));
        let mut seen = Vec::new();
        for (name, you) in [("stays where they came out", &stays as &dyn Fn(&Floe, f32) -> Vec2), ("goes out near the edge", &out), ("goes to the middle", &middle)] {
            let until = Stood::of(300, Way::Until, you);
            let now = Stood::of(300, Way::Now, you);
            println!("the person {name}:");
            until.show("  as from 2026-12-10:");
            now.show("  as now:");
            seen.push((until, now));
        }
        for (until, now) in seen {
            let them = now.them as f32;
            // Nearer the edge, by a good way, and not at it: a metre or more
            // in, three or so at the most, on the middling island.
            assert!(now.deep / them < until.deep / them - 0.8, "{until:?} {now:?}");
            assert!((1.0..3.3).contains(&(now.deep / them)), "{now:?}");
            // In the middle seldom (within 3 m of it is a quarter of the ice
            // the middling island's first break leaves: the few there go to
            // the middle, deep in, or in from a person to go at them, by
            // chance), and seldom all three near one another.
            assert!(now.middle * 2 < until.middle, "{until:?} {now:?}");
            assert!(now.middle as f32 / them < 0.2, "{now:?}");
            assert!(now.clumped * 2 < until.clumped.max(1), "{until:?} {now:?}");
            // Further from whoever is nearest.
            assert!(now.nearest / them > until.nearest / them + 1.0, "{until:?} {now:?}");
            // Never where the first break goes.
            assert_eq!(now.going, 0, "{now:?}");
        }
    }

    #[test]
    fn someone_walking_up_close_sends_most_of_them_off_and_some_hold_their_ground() {
        // Each table's person walks up to whichever of the computer's three
        // is nearest them two seconds into the countdown, to two metres off
        // it, and stands there: by the end, whether it has moved off, by
        // kind.
        let mut by_kind: Vec<(u32, u32)> = vec![(0, 0); PERSONAS.len()];
        for seed in 0..300 {
            let floe = Floe::thrown(seed * 11 + 7000);
            let start = waiting_spot(0, &floe).0.xz();
            let quiet = counted_down(seed, &floe, |_| start);
            let settled = quiet[(2.0 * 30.0) as usize].clone();
            let (seat, there) = (1..4).map(|seat| (seat, settled[seat].unwrap())).min_by(|a, b| a.1.distance(start).total_cmp(&b.1.distance(start))).unwrap();
            let to = there + (start - there).normalize_or(Vec2::X) * 2.0;
            let walked = counted_down(seed, &floe, |gone| if gone < 2.0 { start } else { start.lerp(to, ((gone - 2.0) / 0.6).min(1.0)) });
            let (before, after) = (walked[(2.0 * 30.0) as usize][seat].unwrap(), walked[walked.len() - 1][seat].unwrap());
            // Only those that stood still until then.
            if quiet[(1.7 * 30.0) as usize][seat].unwrap().distance(before) > 0.05 {
                continue;
            }
            let kind = PERSONAS.iter().position(|kind| kind == persona_for(seed, seat)).unwrap();
            by_kind[kind].1 += 1;
            by_kind[kind].0 += u32::from(before.distance(after) > 1.5);
        }
        let share = |name: &str| {
            let (moved, of) = by_kind[PERSONAS.iter().position(|kind| kind.name == name).unwrap()];
            moved as f32 / of.max(1) as f32
        };
        for (kind, (moved, of)) in PERSONAS.iter().zip(&by_kind) {
            println!("{:<8} walked up to: moved off {moved} of {of}", kind.name);
        }
        let (moved, of) = by_kind.iter().fold((0, 0), |(moved, of), (one, two)| (moved + one, of + two));
        assert!(of >= 150, "{of}");
        assert!((0.3..0.9).contains(&(moved as f32 / of as f32)), "{moved} of {of}");
        assert!(share("dodger") > share("hunter") + 0.25, "dodger {}, hunter {}", share("dodger"), share("hunter"));
    }

    #[test]
    fn one_walked_into_steps_out_of_the_way_and_one_walking_goes_round() {
        let floe = Floe::round(12.0);
        let mut loiter = Loiter::new(3);
        loiter.enter(1, Vec2::ZERO, 0.0);
        // Someone walks right up to it, and stands there: it steps back out
        // of their way, as quickly as a step, and no further than room.
        let you = Vec2::new(0.5, 0.0);
        if let Some(it) = &mut loiter.them[1] {
            it.wait = 100.0;
        }
        let (first, _) = loiter.step(1, &[Some(you), Some(Vec2::ZERO)], &[true, false], &floe, None, 0.1).unwrap();
        assert!(first.x < 0.0 && first.distance(Vec2::ZERO) <= GIVE_WAY * 0.1 + 1e-4, "{first}");
        let mut at = first;
        for _ in 0..30 {
            at = loiter.step(1, &[Some(you), Some(at)], &[true, false], &floe, None, 0.1).unwrap().0;
        }
        assert!((at.distance(you) - ROOM).abs() < 0.05, "{at}, {} from you", at.distance(you));
        // One walking goes round whoever stands in its way, never through.
        let mut loiter = Loiter::new(5);
        loiter.enter(1, Vec2::new(-4.0, 0.0), 0.0);
        if let Some(it) = &mut loiter.them[1] {
            it.spot = Some(Spot::Middle);
            it.goal = Vec2::new(4.0, 0.0);
            it.walking = true;
            it.pace = 6.0;
        }
        let blocker = Vec2::new(0.0, 0.0);
        let mut at = Vec2::new(-4.0, 0.0);
        for _ in 0..90 {
            at = loiter.step(1, &[Some(blocker), Some(at)], &[false, false], &floe, Some(10.0), 1.0 / 30.0).unwrap().0;
            assert!(at.distance(blocker) >= ROOM - 0.05, "{at}");
        }
        assert!(at.x > 2.0, "it never got round: {at}");
    }

    #[test]
    fn a_walk_never_crosses_the_sea() {
        for seed in 0..60 {
            let floe = Floe::thrown(seed * 13 + 1);
            let you = waiting_spot(0, &floe).0.xz();
            let steps = counted_down(seed, &floe, |_| you);
            for seat in 1..4 {
                for pair in steps.windows(2) {
                    let (was, at) = (pair[0][seat].unwrap(), pair[1][seat].unwrap());
                    assert!(floe.depth(at, FIRST_TURN) >= 0.0 && floe.depth(was.lerp(at, 0.5), FIRST_TURN) >= 0.0, "seed {seed} seat {seat}: {was} to {at}");
                }
            }
        }
    }

    #[test]
    fn whoever_has_gone_is_not_stepped_and_the_same_seed_walks_the_same() {
        let floe = Floe::thrown(9);
        let run = |seed: u64| {
            let mut loiter = Loiter::new(seed);
            let from = floe.middle(FIRST_TURN);
            loiter.enter(2, from, 1.0);
            let everyone = vec![Some(Vec2::new(3.0, 0.0)), None, Some(from)];
            (0..600).filter_map(|_| loiter.step(2, &everyone, &[true, false, false], &floe, None, 1.0 / 60.0)).last()
        };
        assert_eq!(run(4), run(4));
        let mut loiter = Loiter::new(1);
        loiter.enter(1, Vec2::ZERO, 0.0);
        loiter.leave(1);
        assert_eq!(loiter.step(1, &[], &[], &floe, None, 0.1), None);
        assert_eq!(loiter.step(7, &[], &[], &floe, None, 0.1), None);
        loiter.enter(3, Vec2::ONE, 0.0);
        loiter.clear();
        assert!(!loiter.has(3));
    }
}
