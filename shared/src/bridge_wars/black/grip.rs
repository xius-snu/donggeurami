//! **The Lifeline** (since 2026-12-15; the Life Grip until then, below).
//! Hajun, on the night of 2026-12-14: "i kinda wanna change life grip so
//! that instead of making ur teammate teleport to you, you teleport to
//! your teammate, after a shrinking timer effect like the potion effect.
//! i guess then i would need to change the item name a bit too so it
//! makes more sense." So ([`LIFELINE`]): pressed, it is waited for as a
//! potion is drunk ([`crate::Handling::Waited`]: the potion's 1.6 s at
//! half your pace, its time written in front of you and its ring
//! shrinking to your feet, stopped by a hit or a press anywhere else
//! with nothing spent), and then **you are carried to your teammate** as
//! your teammate was to you: through the air and everything in the way,
//! to in front of them or beside them, on ground or a bridge
//! ([`landing`], by where they stand as you leave); refused, nothing
//! spent, while they are dead or out or have no ground by them.
//! Everything else of it is as it was with the two of you the other way
//! round ([`carried`]): the time and the arc, nothing touching whoever
//! flies, the ribbon and the bubble. Its name on the screen is the
//! file's (`black.grip.name`: "Lifeline", mine until he names it); in
//! the code it is the grip still.
//!
//! As it was until then, and is with [`LIFELINE`] off:
//!
//! Life Grip (since 2026-12-13; Hajun's sheet: "Life Grip: (cost: 1
//! amethyst, max stack 2) similar to overwatch lifeweaver's life grip
//! ability, it pulls your teammate through the air wherever they are to in
//! front of you, on solid land or bridge: not void, no collision, so even
//! if ur teammate is next to a collision between them and you, it should
//! still pull them through that thing until they reach where u are so that
//! its glitchless. pull shouldnt be instant, but like transition time
//! similar to the time it takes for lifeweaver to pull you, similar visual
//! effects and mechanism. if in front of you is void, then put ur teammate
//! on nearest ground beside you instead.").
//!
//! It is [`crate::Utility::Grip`], sold at the black stall for 1 amethyst,
//! two to a button, pressed, and used as `Use::Grip` (`bmcore`'s frame).
//!
//! **What it does**, both hosts by these rules (the server's
//! `arena/black/grip.rs`, a device's own game offline its
//! `arena/black/grip.rs`): pressed, your teammate ([`teammate`]), wherever
//! they are, falling into the void too, is pulled to where [`landing`]
//! says, in front of you or beside you, along a low arc ([`Pull::at`])
//! through everything, taking [`grip_secs`]. Meanwhile nothing hurts them,
//! nothing knocks them, nothing lays them down, no trap takes them, and
//! they do nothing; a trap that held them has let go as the pull began;
//! lying flat or asleep goes on where they land. Someone falling into the
//! void is dead only at the bottom, and a pull begun before then saves
//! them. Nothing happens, and nothing is spent, while your teammate is dead
//! or out, or already being pulled, or while you are.
//!
//! What everyone sees (a device's `black/grip.rs`): a ribbon of light in
//! the team's colour from you to them and a bubble round them, until they
//! land (the integrator's, after Lifeweaver).

use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};

use crate::nav::Nav;
use crate::{ARENA_SEATS, ARENA_TEAMS};

/// **You go to your teammate** (since 2026-12-15, Hajun's: the top of
/// this file): on, whoever uses it is the one carried, to their teammate,
/// after the potion's wait ([`crate::Handling::Waited`]); off, it is the
/// Life Grip as it was, the teammate carried to whoever pressed it, at
/// the press. The hosts' tests and the computer's players' are written
/// for it on.
pub const LIFELINE: bool = true;

/// Who is carried and to whom, `seat` having used it and `mate` being
/// their teammate: you to them ([`LIFELINE`]), or, as the Life Grip had
/// it, them to you. The first is [`Pull::seat`], the second [`Pull::by`].
pub fn carried(seat: usize, mate: usize) -> (usize, usize) {
    if LIFELINE { (seat, mate) } else { (mate, seat) }
}

/// Where whoever is carried comes to, in metres: so far in front of the
/// one they come to, or else the nearest ground within so far of them
/// (the integrator's).
pub const GRIP_AHEAD: f32 = 1.5;
pub const GRIP_NEAR: f32 = 3.0;
/// How long the pull takes, in seconds: so long, and a second for every
/// so many metres, and never longer than the most (the integrator's).
pub const GRIP_SECS: f32 = 0.6;
pub const GRIP_METRES_A_SECOND: f32 = 60.0;
pub const GRIP_MOST: f32 = 1.6;

/// How near you the ground beside you is looked for first, in metres, with
/// nothing in front of you to stand on: a body's width out from your middle,
/// so that your teammate comes down beside you and not on top of you
/// (Hajun: "put ur teammate on nearest ground beside you"). Mine.
pub const GRIP_BESIDE: f32 = 1.0;
/// How the ground beside you is looked over, between [`GRIP_BESIDE`] and
/// [`GRIP_NEAR`]: rings this far apart, nearest first, each at so many
/// points round, the one straight ahead first and then those either side
/// of it, nearer the front before further round. Mine.
pub const GRIP_RING_STEP: f32 = 0.25;
pub const GRIP_RING_POINTS: usize = 24;
/// How far over your feet, and how far under them, ground may be and
/// still be where your teammate comes down, in metres: a step up and a
/// jump's height, and a fall's worth under (you may be in the air), so
/// that nothing high over you (a rock, a roof) nor far under is taken.
/// Mine.
pub const GRIP_OVER: f32 = 1.5;
pub const GRIP_UNDER: f32 = 3.0;
/// How high the arc rises over the straight way from where they were to
/// where they come, in metres, at its middle: so much, and so much more for
/// every metre of the way, and never more than the most; a low arc, as
/// Lifeweaver's pull draws one nearly straight. Mine.
pub const GRIP_RISE: f32 = 0.5;
pub const GRIP_RISE_PER_METRE: f32 = 0.04;
pub const GRIP_RISE_MOST: f32 = 2.0;

/// How long a pull of `far` metres takes, in seconds.
pub fn grip_secs(far: f32) -> f32 {
    (GRIP_SECS + far.max(0.0) / GRIP_METRES_A_SECOND).min(GRIP_MOST)
}

/// How high the arc of a pull of `far` metres rises over its straight way,
/// at its middle, in metres ([`GRIP_RISE`]).
pub fn grip_rise(far: f32) -> f32 {
    (GRIP_RISE + far.max(0.0) * GRIP_RISE_PER_METRE).min(GRIP_RISE_MOST)
}

/// The teammate of whoever is in `seat`: the other seat of their island
/// (2v2v2v2, a team to an island, seat modulo four). None for a seat past
/// the players' eight (sudden death's zombies).
pub fn teammate(seat: usize) -> Option<usize> {
    (seat < ARENA_SEATS).then(|| (seat + ARENA_TEAMS) % ARENA_SEATS)
}

/// Which way is ahead of a body facing `yaw`, across the ground: -Z turned
/// by it, as every body faces (`bots::Body::yaw`).
pub fn ahead(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}

/// How high the floor is at `at` on `nav`'s map, if a body can stand there:
/// on land it can walk (clear of what stands on it) or on a plank of a
/// bridge (Hajun: "on solid land or bridge: not void").
pub fn standing_on(nav: &Nav, at: Vec2) -> Option<f32> {
    if nav.on_plank(at) || nav.walkable_at(at) { nav.ground(at) } else { None }
}

/// Where whoever is carried to someone standing with their feet at `at`,
/// facing `yaw`, comes down (you to your teammate, [`LIFELINE`]; as the
/// Life Grip, they to you), `stands` saying how high the floor is where a body
/// can stand ([`standing_on`]): [`GRIP_AHEAD`] in front of them if a body
/// can stand there; else the nearest ground beside them, between
/// [`GRIP_BESIDE`] and [`GRIP_NEAR`] out, the nearer the front the sooner
/// of two as near; else at their own feet, if a body can stand there (the
/// end of a bridge one plank wide, void all round). Never ground much over
/// or under their feet ([`GRIP_OVER`], [`GRIP_UNDER`]). **None where there
/// is none of these**, whoever pressed it being in the air or falling
/// with nothing by them: the grip is refused then, nothing spent (Hajun:
/// "on solid land or bridge: not void"; until the merge it was their own
/// feet whatever was under them, and the grip's checker saw a computer's
/// player that was falling pull its teammate down after it: the
/// integrator's, 2026-12-14).
pub fn landing(at: Vec3, yaw: f32, stands: &dyn Fn(Vec2) -> Option<f32>) -> Option<Vec3> {
    let fits = |spot: Vec2| {
        stands(spot)
            .filter(|floor| *floor <= at.y + GRIP_OVER && *floor >= at.y - GRIP_UNDER)
            .map(|floor| Vec3::new(spot.x, floor, spot.y))
    };
    let ahead = ahead(yaw);
    if let Some(there) = fits(at.xz() + ahead * GRIP_AHEAD) {
        return Some(there);
    }
    let rings = ((GRIP_NEAR - GRIP_BESIDE) / GRIP_RING_STEP).round() as usize;
    for ring in 0..=rings {
        let out = GRIP_BESIDE + ring as f32 * GRIP_RING_STEP;
        for point in 0..GRIP_RING_POINTS {
            // 0, then one either side, then two either side...
            let round = point.div_ceil(2) as f32 * if point % 2 == 1 { 1.0 } else { -1.0 };
            let way = Vec2::from_angle(round * std::f32::consts::TAU / GRIP_RING_POINTS as f32).rotate(ahead);
            if let Some(there) = fits(at.xz() + way * out) {
                return Some(there);
            }
        }
    }
    fits(at.xz())
}

/// A pull under way: whoever is in `seat` is carried to their teammate in
/// `by`, from `from` to `to` in `secs`, and is `age` seconds along. Since
/// 2026-12-15 it is `seat` who used it ([`LIFELINE`], [`carried`]); as the
/// Life Grip, `by` did. What both hosts step, and what everyone in the
/// game is told (`Tell::Grip`), as it begins: a device flies `seat` and
/// draws the ribbon from `by` to them, whichever of them asked.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Pull {
    pub by: u8,
    pub seat: u8,
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub secs: f32,
    pub age: f32,
}

impl Pull {
    /// A pull of whoever is in `seat` to whoever is in `by`, from `from` to
    /// `to`, just begun: as long as its way is far ([`grip_secs`]).
    pub fn new(by: usize, seat: usize, from: Vec3, to: Vec3) -> Self {
        Self {
            by: by as u8,
            seat: seat as u8,
            from: from.to_array(),
            to: to.to_array(),
            secs: grip_secs(from.distance(to)),
            age: 0.0,
        }
    }

    pub fn from(&self) -> Vec3 {
        Vec3::from_array(self.from)
    }

    pub fn to(&self) -> Vec3 {
        Vec3::from_array(self.to)
    }

    /// Whether every number in it is one, and its seats are players': what
    /// a device asks of one it is told before it flies anyone by it.
    pub fn sane(&self) -> bool {
        self.from.iter().chain(&self.to).all(|number| number.is_finite())
            && self.secs.is_finite()
            && self.secs > 0.0
            && self.secs <= GRIP_MOST
            && self.age.is_finite()
            && usize::from(self.by) < ARENA_SEATS
            && usize::from(self.seat) < ARENA_SEATS
    }

    /// Where the one pulled is now, their feet: [`Pull::at_age`] of its age.
    pub fn at(&self) -> Vec3 {
        self.at_age(self.age)
    }

    /// Where the one pulled is `age` seconds along, their feet: along the
    /// straight way from `from` to `to`, slow to leave and slow to come
    /// (smoothstep), and over it by an arc that is [`grip_rise`] high at
    /// its middle. Through anything (Hajun: "no collision").
    pub fn at_age(&self, age: f32) -> Vec3 {
        let (from, to) = (self.from(), self.to());
        let share = (age / self.secs.max(1e-3)).clamp(0.0, 1.0);
        let along = share * share * (3.0 - 2.0 * share);
        let rise = grip_rise(from.distance(to)) * 4.0 * along * (1.0 - along);
        from.lerp(to, along) + Vec3::Y * rise
    }

    /// Seconds of it left.
    pub fn left(&self) -> f32 {
        (self.secs - self.age).max(0.0)
    }

    /// Whether they have come down where they were pulled to.
    pub fn done(&self) -> bool {
        self.age >= self.secs
    }

    /// Moves it on by `dt` seconds: whether they have come down.
    pub fn tick(&mut self, dt: f32) -> bool {
        self.age = (self.age + dt.max(0.0)).min(self.secs);
        self.done()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ArenaMap;

    #[test]
    fn a_pull_takes_longer_the_further_and_never_long() {
        assert!((grip_secs(0.0) - 0.6).abs() < 1e-5);
        assert!((grip_secs(60.0) - 1.6).abs() < 1e-5);
        assert!((grip_secs(500.0) - GRIP_MOST).abs() < 1e-5);
    }

    #[test]
    fn it_is_you_who_are_carried_to_your_teammate() {
        // Hajun's, 2026-12-15: "instead of making ur teammate teleport to
        // you, you teleport to your teammate".
        assert!(LIFELINE);
        for seat in 0..ARENA_SEATS {
            let mate = teammate(seat).expect("a player's");
            assert_eq!(carried(seat, mate), (seat, mate));
            let pull = Pull::new(carried(seat, mate).1, carried(seat, mate).0, Vec3::ZERO, Vec3::X);
            assert_eq!((usize::from(pull.seat), usize::from(pull.by)), (seat, mate), "the one who used it flies, to their teammate");
        }
        // And it is waited for as a potion is drunk, not used at the press.
        assert!(crate::Utility::Grip.waited() && !crate::Utility::Grip.pressed() && !crate::Utility::Grip.drunk());
    }

    #[test]
    fn your_teammate_is_the_other_seat_of_your_island() {
        for seat in 0..ARENA_SEATS {
            let mate = teammate(seat).expect("a player's");
            assert_ne!(mate, seat);
            assert_eq!(crate::arena_team(mate), crate::arena_team(seat));
            assert_eq!(teammate(mate), Some(seat));
        }
        assert_eq!(teammate(ARENA_SEATS), None, "a zombie has none");
    }

    /// Land where x is under 10 at height 0.25, and nothing past it: the
    /// edge of an island, its void to the +X side.
    fn shore(at: Vec2) -> Option<f32> {
        (at.x < 10.0).then_some(0.25)
    }

    #[test]
    fn your_teammate_comes_down_in_front_of_you_on_ground_and_else_beside_you_and_else_at_your_feet_and_never_over_nothing() {
        // Facing up the screen (-Z) on land: 1.5 m in front.
        let feet = Vec3::new(0.0, 0.25, 0.0);
        let there = landing(feet, 0.0, &shore).expect("ground in front");
        assert!(there.distance(Vec3::new(0.0, 0.25, -GRIP_AHEAD)) < 1e-4, "{there}");
        // Facing the void (+X, a yaw of -pi/2) at its edge: beside you, on
        // land, as near as there is, and never under your feet.
        let edge = Vec3::new(9.5, 0.25, 0.0);
        let there = landing(edge, -std::f32::consts::FRAC_PI_2, &shore).expect("ground beside");
        assert!(shore(there.xz()).is_some(), "{there}");
        let out = there.xz().distance(edge.xz());
        assert!((GRIP_BESIDE - 1e-3..=GRIP_BESIDE + GRIP_RING_STEP).contains(&out), "{out}");
        // ...and of two as near, the nearer the front: nearer +X than -X.
        assert!(there.x > 9.0, "{there}");
        // Out over the void with ground within 3 m: onto it.
        let over = Vec3::new(12.0, 0.25, 0.0);
        let there = landing(over, -std::f32::consts::FRAC_PI_2, &shore).expect("ground within reach");
        assert!(shore(there.xz()).is_some() && there.xz().distance(over.xz()) <= GRIP_NEAR + 1e-3, "{there}");
        // Further out than that, over nothing: nowhere, and the grip is
        // refused (nobody is pulled into the void).
        let far = Vec3::new(14.0, 0.25, 0.0);
        assert_eq!(landing(far, 0.0, &shore), None);
        // On the end of a bridge one plank wide, void in front and all
        // round: at your own feet, which stand on something.
        let plank = |at: Vec2| (at.length() < 0.5).then_some(0.25);
        assert_eq!(landing(feet, 0.0, &plank), Some(feet));
        // ...and a jump above it, onto the plank under you.
        let there = landing(feet + Vec3::Y * 1.2, 0.0, &plank).expect("the plank under a jump");
        assert!(there.distance(feet) < 1e-4, "{there}");
        // Ground far over or under your feet is none: falling 5 m under
        // the island's edge, nowhere; standing under a roof, not onto it.
        let under = Vec3::new(9.5, -5.0, 0.0);
        assert_eq!(landing(under, 0.0, &shore), None);
        let roof = |at: Vec2| (at.y < -1.0).then_some(4.0).or_else(|| shore(at));
        let there = landing(feet, 0.0, &roof).expect("the ground under the roof's edge");
        assert!((there.y - 0.25).abs() < 1e-4 && there.z >= -1.0 - 1e-4, "a roof 4 m up in front is not where they come: {there}");
    }

    #[test]
    fn the_pull_goes_from_where_they_were_to_where_they_come_over_a_low_arc_slow_at_its_ends() {
        let (from, to) = (Vec3::new(30.0, -12.0, 4.0), Vec3::new(0.0, 0.25, -1.5));
        let mut pull = Pull::new(1, 5, from, to);
        let far = from.distance(to);
        assert!((pull.secs - grip_secs(far)).abs() < 1e-5);
        assert_eq!(pull.at(), from);
        let rise = grip_rise(far);
        let mut last = from;
        let mut steps = 0;
        while !pull.tick(1.0 / 60.0) {
            let at = pull.at();
            let share = pull.age / pull.secs;
            let along = share * share * (3.0 - 2.0 * share);
            let straight = from.lerp(to, along);
            assert!(at.y >= straight.y - 1e-4 && at.y <= straight.y + rise + 1e-4, "{at} at {share}");
            assert!(at.xz().distance(straight.xz()) < 1e-4, "straight across the ground");
            last = at;
            steps += 1;
        }
        assert!(pull.done() && pull.left() == 0.0);
        assert!(pull.at().distance(to) < 1e-5, "down where it was to");
        assert!(last.distance(to) < 1.5, "{last}");
        assert!((steps as f32 / 60.0 - pull.secs).abs() < 0.05);
        // At its middle, as high as it rises over the straight way.
        let middle = pull.at_age(pull.secs * 0.5);
        assert!((middle.y - (from.lerp(to, 0.5).y + rise)).abs() < 1e-4);
        // Slow to leave and slow to come.
        let first = pull.at_age(0.05 * pull.secs).xz().distance(from.xz());
        let halfway = pull.at_age(0.55 * pull.secs).xz().distance(pull.at_age(0.5 * pull.secs).xz());
        assert!(first < halfway, "{first} {halfway}");
        assert!(rise <= GRIP_RISE_MOST && grip_rise(0.0) == GRIP_RISE);
        // Told, and read back the same.
        let told = postcard::to_allocvec(&pull).unwrap();
        assert_eq!(postcard::from_bytes::<Pull>(&told).unwrap(), pull);
        let told = postcard::to_allocvec(&crate::Tell::Grip(pull)).unwrap();
        assert!(matches!(postcard::from_bytes::<crate::Tell>(&told).unwrap(), crate::Tell::Grip(back) if back == pull));
        assert!(pull.sane());
        assert!(!Pull { secs: f32::NAN, ..pull }.sane() && !Pull { seat: 9, ..pull }.sane() && !Pull { secs: 0.0, ..pull }.sane());
    }

    #[test]
    fn on_both_maps_a_teammate_never_comes_down_over_the_void_where_there_is_ground_by_you() {
        for map in [ArenaMap::Town, ArenaMap::Mars, ArenaMap::Volcano] {
            let nav = Nav::arena(map);
            let layout = map.layout();
            let stands = |at: Vec2| standing_on(&nav, at);
            let mut ahead_count = 0;
            let mut beside_count = 0;
            // From each team's island's middle out to past its edge, facing
            // out, every half metre.
            for island in layout.islands {
                let out = island.normalize_or(Vec2::X);
                let yaw = (-out.x).atan2(-out.y);
                assert!((ahead(yaw) - out).length() < 1e-4);
                for step in 0..((layout.island_radius + 6.0) * 2.0) as usize {
                    let spot = island + out * (step as f32 * 0.5);
                    let Some(floor) = stands(spot) else {
                        continue;
                    };
                    let feet = Vec3::new(spot.x, floor, spot.y);
                    let there = landing(feet, yaw, &stands).expect("whoever stands on ground has their own feet at the least");
                    assert!(stands(there.xz()).is_some(), "{map:?}: from {feet} to {there}, over nothing");
                    assert!(there.xz().distance(spot) <= GRIP_NEAR + 1e-3, "{map:?}: {there} from {feet}");
                    if there.xz().distance(spot + out * GRIP_AHEAD) < 1e-3 {
                        ahead_count += 1;
                    } else {
                        beside_count += 1;
                    }
                }
            }
            assert!(ahead_count > 20 && beside_count >= 4, "{map:?}: {ahead_count} in front, {beside_count} beside");
        }
    }
}
