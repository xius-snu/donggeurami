//! What the computer's players do on the ice before a game of Knock Off
//! (mine; the spec: "the computer's players ... come in one at a time and
//! stand about (or wander a little)"; given purpose on 2026-12-06, the
//! brief: walk as people do and stand where each kind would, "reacting in
//! the last seconds"): each, as it comes out onto the ice, looks round a
//! moment and walks, at a person's pace, to where its kind would stand
//! ([`Persona::stands`], thrown): the middle of the ice the first break
//! leaves; as far from everyone as there is; beside a person; or the side of
//! the island the first break leaves be (its going ice is drawn while the
//! table counts down). There it stands, looking about, and keeps beside
//! whoever it meant to stand beside as they move. In the last seconds of the
//! countdown it may think again of where it stands, as its kind does: the
//! dodger away from a person come near, the hunter after one, the feinter
//! somewhere else as often as not. Waiting long with nothing counting down,
//! it goes somewhere else now and then. Where each then stands, the game
//! begins (since 2026-11-27, Hajun: "i dont want fixed starting
//! positions"). One piece for the server's computer players online and the
//! device's own offline, as `bots::mingle` is for Bridge Wars' waiting room.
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

use super::computer::{STANDS_AWAY, STANDS_BESIDE, STANDS_MIDDLE, pick};
use super::{BODY, FIRST_TURN, Floe, Persona, STOOD_BACK, persona_for};
use crate::bots::Dice;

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
/// follows, in metres.
const FOLLOWS: f32 = 1.2;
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
/// leaves, as far from everyone as there is, beside the person in a seat,
/// or the side of the island the first break leaves be.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Spot {
    Middle,
    Away,
    Beside(usize),
    KeptSide,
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
}

/// The computer's players on the ice while a table waits, by seat.
#[derive(Clone, Debug)]
pub struct Loiter {
    seed: u64,
    dice: Dice,
    them: Vec<Option<Stroller>>,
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
            // Beside someone who has moved off: after them.
            if let Some(Spot::Beside(person)) = it.spot
                && let Some(there) = everyone.get(person).copied().flatten()
                && (it.goal.distance(there) - it.beside).abs() > FOLLOWS
            {
                self.make_for(seat, &mut it, Spot::Beside(person), everyone, floe);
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
    /// beside a person only with one on the ice, which of them thrown.
    fn choose(&mut self, seat: usize, it: &Stroller, everyone: &[Option<Vec2>], people: &[bool]) -> Spot {
        let mut odds = it.kind.stands;
        let persons = persons(seat, everyone, people);
        if persons.is_empty() {
            odds[STANDS_BESIDE] = 0.0;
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
        let mut odds = it.kind.stands;
        if persons.is_empty() {
            odds[STANDS_BESIDE] = 0.0;
        }
        if near {
            let bold = it.kind.stands[STANDS_BESIDE];
            odds[STANDS_AWAY] *= 1.0 + 4.0 * (0.4 - bold).max(0.0);
            odds[STANDS_BESIDE] *= 1.0 + 2.0 * bold;
        }
        // Somewhere else than it was.
        match spot {
            Spot::Middle => odds[STANDS_MIDDLE] = 0.0,
            Spot::Away => odds[STANDS_AWAY] = 0.0,
            Spot::KeptSide => odds[super::computer::STANDS_KEPT_SIDE] = 0.0,
            Spot::Beside(_) => {}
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
    /// next) at least a thrown way in from its edge and clear of everyone.
    fn place(&mut self, seat: usize, it: &Stroller, spot: Spot, everyone: &[Option<Vec2>], floe: &Floe) -> Option<(Vec2, f32)> {
        let kept = FIRST_TURN + 1;
        let deep = self.dice.around(DEEP.0, DEEP.1).min(0.7 * floe.deepest(kept));
        let others: Vec<Vec2> = everyone
            .iter()
            .enumerate()
            .filter(|&(other, _)| other != seat)
            .filter_map(|(_, at)| *at)
            .collect();
        let clear = ROOM + 0.3;
        let thrown = |dice: &mut Dice, within: f32| Vec2::from_angle(dice.between(0.0, TAU)) * dice.between(0.0, within);
        match spot {
            Spot::Middle => {
                let near = floe.middle(kept) + thrown(&mut self.dice, 1.5);
                Some((floe.free_spot(near, &others, kept, deep, clear), 0.0))
            }
            Spot::Away => {
                let mut best: Option<(f32, Vec2)> = None;
                for _ in 0..40 {
                    let way = Vec2::from_angle(self.dice.between(0.0, TAU));
                    let at = way * floe.reach_in(kept, way) * self.dice.between(0.15, 0.95);
                    if floe.depth(at, kept) < deep {
                        continue;
                    }
                    let room = others.iter().map(|other| other.distance(at)).fold(f32::INFINITY, f32::min);
                    if best.is_none_or(|(most, _)| room > most) {
                        best = Some((room, at));
                    }
                }
                best.map(|(_, at)| (at, 0.0))
            }
            Spot::Beside(person) => {
                let there = everyone.get(person).copied().flatten()?;
                let beside = self.dice.around(BESIDE.0, BESIDE.1);
                let from = (it.at - there).try_normalize().unwrap_or(Vec2::X);
                let way = Vec2::from_angle(self.dice.between(-0.7, 0.7)).rotate(from);
                let at = floe.nearest_inside(there + way * beside, kept, deep.min(1.0));
                Some((at, at.distance(there)))
            }
            Spot::KeptSide => {
                // The side away from where the first break takes the most.
                let (whole, left) = (floe.rim_in(FIRST_TURN), floe.rim_in(kept));
                let bite = whole.iter().zip(left).map(|(whole, left)| (whole.length() - left.length(), *whole)).max_by(|a, b| a.0.total_cmp(&b.0));
                let near = match bite {
                    Some((taken, toward)) if taken >= BITES => {
                        let way = Vec2::from_angle(self.dice.between(-0.6, 0.6)).rotate(-toward.normalize_or(Vec2::X));
                        way * floe.reach_in(kept, way) * self.dice.around(0.4, 0.75)
                    }
                    _ => floe.middle(kept) + thrown(&mut self.dice, 1.5),
                };
                Some((floe.free_spot(near, &others, kept, deep, clear), 0.0))
            }
        }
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

    /// A table of a person in seat 0 standing at `you` and the computer's
    /// three on `floe`, thrown from `seed`, walked through its countdown at
    /// thirty steps a second: where everyone stood at every step.
    fn counted_down(seed: u64, floe: &Floe, you: impl Fn(f32) -> Vec2) -> Vec<Vec<Option<Vec2>>> {
        let mut loiter = Loiter::new(seed);
        let mut everyone: Vec<Option<Vec2>> = (0..4).map(|seat| Some(waiting_spot(seat, floe).0.xz())).collect();
        everyone[0] = Some(you(0.0));
        for seat in 1..4 {
            loiter.enter(seat, everyone[seat].unwrap(), 0.0);
        }
        let people = [true, false, false, false];
        let dt = 1.0 / 30.0;
        let mut steps = Vec::new();
        let mut gone = 0.0;
        while gone < COUNTDOWN {
            gone += dt;
            everyone[0] = Some(you(gone));
            for seat in 1..4 {
                let (at, yaw) = loiter.step(seat, &everyone, &people, floe, Some(COUNTDOWN - gone), dt).expect("on the ice");
                assert!(yaw.is_finite());
                everyone[seat] = Some(at);
            }
            steps.push(everyone.clone());
        }
        steps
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
                by_kind[kind].1 += u32::from(far < 3.2);
                by_kind[kind].2 += 1;
                if seat == 1 {
                    ends.push(at);
                }
            }
        }
        for (kind, (far, beside, games)) in PERSONAS.iter().zip(&by_kind) {
            println!("{:<8} {:.1} m from the person on average, beside them in {beside} of {games}", kind.name, far / *games as f32);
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
