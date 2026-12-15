//! Sleep Dart (since 2026-12-13; Hajun's sheet: "Sleep dart: (cost: 1
//! amethyst, max stack 3) A long narrow band similar to fireball, but
//! narrower, the first enemy hit falls asleep for 5 second (lay flat on the
//! ground but upwards rather than facing downwards, with a small "zZZ"
//! animated white sleep text effect as well as the timer, and any damage
//! they take wakes them up. need to make the sleepdart model by
//! urself.").
//!
//! It is [`crate::Utility::Dart`], sold at the black stall for 1 amethyst,
//! three to a button, aimed as a fireball is (its band [`DART_BAND`] wide
//! and [`DART_AHEAD`] and [`DART_RANGE`] long), and used as
//! `Use::Dart { heading }`.
//!
//! **What it does** (the integrator's calls, `specs/1213/ITEMS.md`, where
//! Hajun has not said): it sets out [`DART_AHEAD`] in front of its thrower
//! at their chest ([`DART_HEIGHT`]) and flies straight and level at
//! [`DART_SPEED`] for [`DART_RANGE`] ([`Dart::fly`]); the first enemy
//! character on its line, a player of another team or a walking unit of
//! another team's (a Knight, a Graveyard's zombie), lies asleep on their
//! back for [`DART_SLEEP`] (`Down::Asleep`, `Lying::lay`: asleep again,
//! five seconds from then; lying flat already, as they were), and nothing
//! else happens to them: no damage, no knock. (Asleep, the first blow that
//! lands on them wakes them and knocks them as anyone, since 2026-12-15:
//! [`SLEEPERS_KNOCKED`].) Land in its way stops it, as
//! does an anchor still standing, whoever's; it flies through cars,
//! sentries, sudden death's zombies and its own team. One rule, stepped by
//! the server online and by the device offline, with the same numbers in
//! the same order, so that the two cannot disagree.
//!
//! Unlike a fireball, which is looked at where it is each frame, a dart is
//! swept along the whole of the way it flew in a frame (it goes half a
//! metre a frame at sixty frames a second, more than its reach either side
//! of a narrow body), and what it meets first along that way is what it
//! meets. Mine.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use crate::nav::Grid;

/// How far in front of you it sets out, in metres, and how high, at your
/// chest (the integrator's: "From 0.9 m ahead at chest height"; a
/// fireball's height, [`crate::bridge_wars::FIREBALL_HEIGHT`]).
pub const DART_AHEAD: f32 = 0.9;
pub const DART_HEIGHT: f32 = 1.0;
/// How fast it flies, in metres a second, and how far (the integrator's:
/// "30 m/s, 16 m"; a fireball's 22 and 12).
pub const DART_SPEED: f32 = 30.0;
pub const DART_RANGE: f32 = 16.0;
/// How near its line the first enemy character it meets has to be, in
/// metres (a fireball's reach is 0.75), from its line to the edge of the
/// body ([`DART_BODY`]), as a fireball's is.
pub const DART_REACH: f32 = 0.45;
/// How wide the band it is aimed with is drawn, in metres: either side of
/// its line as far as it reaches.
pub const DART_BAND: f32 = 2.0 * DART_REACH;
/// How long whoever it meets sleeps, in seconds (Hajun: "for 5 second").
pub const DART_SLEEP: f32 = 5.0;
/// **Whether a sleeper is knocked as anyone is** (since 2026-12-15;
/// Hajun, that day: "hm i guess someone hit by sleep dart should be able
/// to be knocked back, groundslam is ok."): the blow or the blast that
/// wakes whoever sleeps knocks them as it would have knocked them awake,
/// so that one asleep by the edge goes off it
/// ([`crate::bridge_wars::Down::knocked`], which both hosts and every
/// device ask). What hurts and never knocks (a sentry's shot, an anchor's
/// laser) wakes them where they lie, as before. Off, as from 2026-12-13
/// until then: the blow that wakes a sleeper knocks them nowhere. Whoever
/// a bus has run over or a Ground Slam has laid flat is knocked nowhere
/// either way. **Off again since later that day** (Hajun, the dart to cost
/// 2 skulls: "but it should not allow knockback i guess that makes it more
/// nonop so change it back so it cant be knockback while sleeping"): the
/// computer's players' follow-up goes by it too (`bots::black::fight::
/// DART_FOLLOW_UP`, `Down::knocked`).
pub const SLEEPERS_KNOCKED: bool = false;
/// How wide a body is to a dart, in metres from its middle: the game's
/// bodies', at the shoulders, as a fireball has it. With [`DART_REACH`],
/// anyone whose middle is within 0.9 m of its line is met (a fireball:
/// 1.2 m).
pub const DART_BODY: f32 = 0.45;
/// How far under and over a body's feet the dart may fly and still meet
/// it, in metres: a body's height, as a fireball's.
pub const DART_UNDER: f32 = 0.2;
pub const DART_OVER: f32 = 2.0;
/// How far out from its middle an anchor stops a dart, in metres: the
/// pillar's own width ([`crate::ANCHOR_RADIUS`]), and how
/// tall it stands over the ground under it (mine: the pillar and the
/// crystal over it, about the height of a body).
pub const DART_ANCHOR_WIDE: f32 = crate::ANCHOR_RADIUS;
pub const DART_ANCHOR_TALL: f32 = 2.5;
/// How far apart along its way the land under a dart is looked at, in
/// metres: half the squares of the map's grid ([`crate::nav::CELL`]), so
/// that none is stepped over.
const LAND_STEP: f32 = crate::nav::CELL * 0.5;

/// What stopped a dart.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stop<T> {
    /// It met `T`, an enemy character, who sleeps.
    Slept(T),
    /// Land rose into its way.
    Land,
    /// A standing anchor was in its way.
    Anchor,
    /// It flew its whole range.
    Spent,
}

/// A dart on its way: where it set out from, which way it flies, as a
/// `Plank` heads (radians from the game's -Z, about the upright), and how
/// far it has flown, in metres.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Dart {
    pub from: Vec3,
    pub heading: f32,
    pub flown: f32,
}

impl Dart {
    /// One thrown by someone whose feet are at `feet`, that way: from
    /// [`DART_AHEAD`] in front of them at [`DART_HEIGHT`].
    pub fn thrown(feet: Vec3, heading: f32) -> Self {
        let mut dart = Self {
            from: feet + Vec3::Y * DART_HEIGHT,
            heading,
            flown: 0.0,
        };
        dart.from += dart.way() * DART_AHEAD;
        dart
    }

    /// Which way it flies, across the ground.
    pub fn way(&self) -> Vec3 {
        Vec3::new(-self.heading.sin(), 0.0, -self.heading.cos())
    }

    /// Where it is.
    pub fn at(&self) -> Vec3 {
        self.from + self.way() * self.flown
    }

    /// Where it is once it has flown `flown` metres.
    pub fn at_flown(&self, flown: f32) -> Vec3 {
        self.from + self.way() * flown.clamp(0.0, DART_RANGE)
    }

    /// Whether it has flown its whole range.
    pub fn spent(&self) -> bool {
        self.flown >= DART_RANGE
    }

    /// Flies it on for `dt` seconds over `land` (the map's own grid: land
    /// alone, never a bridge), past the anchors standing at `anchors`
    /// (where their feet are) and the enemy characters at `characters`
    /// (each something to name it by and where its feet are). What stopped
    /// it, if anything did: the first of them along the way it flew, it
    /// having flown to there and no further ([`Dart::flown`]); or its
    /// range's end. Nothing, and it flies on.
    pub fn fly<T: Copy>(&mut self, dt: f32, land: Option<&Grid>, anchors: &[Vec3], characters: &[(T, Vec3)]) -> Option<Stop<T>> {
        let (from, to) = (self.flown, (self.flown + DART_SPEED * dt.max(0.0)).min(DART_RANGE));
        let mut first: Option<(f32, Stop<T>)> = None;
        let mut sooner = |along: Option<f32>, stop: Stop<T>| {
            if let Some(along) = along
                && first.as_ref().is_none_or(|(was, _)| along < *was)
            {
                first = Some((along, stop));
            }
        };
        // Whoever it meets first along the way; and land or an anchor only
        // if before them.
        for &(who, feet) in characters {
            sooner(self.meets_between(feet, from, to), Stop::Slept(who));
        }
        for &foot in anchors {
            sooner(self.anchor_between(foot, from, to), Stop::Anchor);
        }
        if let Some(grid) = land {
            sooner(self.land_between(grid, from, to), Stop::Land);
        }
        match first {
            Some((along, stop)) => {
                self.flown = along;
                Some(stop)
            }
            None => {
                self.flown = to;
                self.spent().then_some(Stop::Spent)
            }
        }
    }

    /// How far along its way, between `from` and `to` metres, it first
    /// comes within its reach of a body whose feet are at `feet`, if it
    /// does: within [`DART_REACH`] and [`DART_BODY`] of the body's middle
    /// across the ground, at a body's height.
    pub fn meets_between(&self, feet: Vec3, from: f32, to: f32) -> Option<f32> {
        let y = self.from.y;
        if y < feet.y - DART_UNDER || y > feet.y + DART_OVER {
            return None;
        }
        self.within_between(feet.xz(), DART_REACH + DART_BODY, from, to)
    }

    /// How far along its way, between `from` and `to` metres, it first
    /// comes to an anchor whose foot is at `foot`, if it does.
    fn anchor_between(&self, foot: Vec3, from: f32, to: f32) -> Option<f32> {
        let y = self.from.y;
        if y < foot.y || y > foot.y + DART_ANCHOR_TALL {
            return None;
        }
        self.within_between(foot.xz(), DART_ANCHOR_WIDE, from, to)
    }

    /// How far along its way, between `from` and `to` metres, its line
    /// first comes within `reach` of `point` across the ground, if it does.
    fn within_between(&self, point: Vec2, reach: f32, from: f32, to: f32) -> Option<f32> {
        let way = self.way().xz();
        let off = point - self.from.xz();
        let along = off.dot(way);
        let aside = off.length_squared() - along * along;
        if aside > reach * reach {
            return None;
        }
        let half = (reach * reach - aside).max(0.0).sqrt();
        let (enters, leaves) = (along - half, along + half);
        (leaves >= from && enters <= to).then_some(enters.max(from))
    }

    /// How far along its way, between `from` and `to` metres, land on
    /// `grid` first rises to its height, if it does: looked at every
    /// [`LAND_STEP`], and at `to`.
    fn land_between(&self, grid: &Grid, from: f32, to: f32) -> Option<f32> {
        let mut along = from;
        loop {
            if land_in_the_way(grid, self.at_flown(along)) {
                return Some(along);
            }
            if along >= to {
                return None;
            }
            along = (along + LAND_STEP).min(to);
        }
    }
}

/// Whether land on `grid` stands at `at` as high as `at` is or higher: in
/// a dart's way.
pub fn land_in_the_way(grid: &Grid, at: Vec3) -> bool {
    grid.height(at.xz()).is_some_and(|floor| floor >= at.y)
}

/// Where the feet of each anchor still standing are, of those whose
/// middles are `anchors` (`Layout::anchors`) and whose health is `left` (0:
/// broken, and no longer in a dart's way), on the ground `land` has under
/// it, or at `level` with none there.
pub fn standing_anchors(anchors: &[Vec2], left: &[f32], land: Option<&Grid>, level: f32) -> Vec<Vec3> {
    anchors
        .iter()
        .zip(left)
        .filter(|(_, left)| **left > 0.0)
        .map(|(middle, _)| middle.extend(land.and_then(|grid| grid.height(*middle)).unwrap_or(level)).xzy())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ArenaMap;

    /// A dart thrown from the middle of nowhere up the screen, flown in
    /// frames of a sixtieth of a second until something stops it.
    fn flown<T: Copy>(dart: &mut Dart, land: Option<&Grid>, anchors: &[Vec3], characters: &[(T, Vec3)]) -> (Stop<T>, f32) {
        let mut seconds = 0.0;
        loop {
            seconds += 1.0 / 60.0;
            if let Some(stop) = dart.fly(1.0 / 60.0, land, anchors, characters) {
                return (stop, seconds);
            }
            assert!(seconds < 5.0, "it never stopped");
        }
    }

    #[test]
    fn what_the_room_is_told_of_a_dart_goes_and_comes_back_whole() {
        use crate::{Tell, Use};
        let thrown = Tell::DartThrown { dart: 70_000, seat: 5, x: 1.0, y: 1.25, z: -3.0, heading: 2.5 };
        assert!(matches!(
            postcard::from_bytes::<Tell>(&postcard::to_allocvec(&thrown).unwrap()).unwrap(),
            Tell::DartThrown { dart: 70_000, seat: 5, x: 1.0, y: 1.25, z: -3.0, heading: 2.5 }
        ));
        let stopped = Tell::DartStopped { dart: 70_000, flown: 7.5 };
        assert!(matches!(
            postcard::from_bytes::<Tell>(&postcard::to_allocvec(&stopped).unwrap()).unwrap(),
            Tell::DartStopped { dart: 70_000, flown: 7.5 }
        ));
        let used = Use::Dart { heading: -1.0 };
        assert_eq!(postcard::from_bytes::<Use>(&postcard::to_allocvec(&used).unwrap()).unwrap(), used);
    }

    #[test]
    fn it_sets_out_ahead_at_the_chest_and_flies_its_range_in_about_half_a_second() {
        let feet = Vec3::new(3.0, 0.5, -2.0);
        let mut dart = Dart::thrown(feet, 0.0);
        assert!(dart.at().distance(feet + Vec3::new(0.0, DART_HEIGHT, -DART_AHEAD)) < 1e-5);
        // Heading a quarter turn: to the left, -X, as every throw's.
        assert!(Dart::thrown(feet, std::f32::consts::FRAC_PI_2).way().distance(Vec3::NEG_X) < 1e-5);
        let nobody: [(u8, Vec3); 0] = [];
        let (stop, seconds) = flown(&mut dart, None, &[], &nobody);
        assert_eq!(stop, Stop::Spent);
        assert_eq!(dart.flown, DART_RANGE);
        assert!((seconds - DART_RANGE / DART_SPEED).abs() < 0.03, "{seconds}");
        assert!(dart.at().distance(feet + Vec3::new(0.0, DART_HEIGHT, -DART_AHEAD - DART_RANGE)) < 1e-3);
        // Spent, it goes no further.
        assert_eq!(dart.fly(0.1, None, &[], &nobody), Some(Stop::Spent));
        assert_eq!(dart.flown, DART_RANGE);
    }

    #[test]
    fn it_meets_the_first_enemy_on_its_line_and_no_wider_than_its_reach() {
        let feet = Vec3::ZERO;
        // Three up the screen: one 0.95 m aside (out of reach), one 0.85 m
        // aside further on, and one right on the line further still.
        let characters = [(1u8, Vec3::new(0.95, 0.0, -4.0)), (2, Vec3::new(-0.85, 0.0, -8.0)), (3, Vec3::new(0.0, 0.0, -6.0) - Vec3::Z * 5.0)];
        let mut dart = Dart::thrown(feet, 0.0);
        let (stop, _) = flown(&mut dart, None, &[], &characters);
        assert_eq!(stop, Stop::Slept(2));
        // Stopped where it came within reach of them, not past them.
        assert!(dart.at().z > -8.0 && dart.at().z < -7.0, "{}", dart.at());
        // In the order of its way, whichever comes first in a frame,
        // however they are listed: a long frame takes in both.
        let mut dart = Dart::thrown(feet, 0.0);
        let both = [(9u8, Vec3::new(0.0, 0.0, -5.0)), (8, Vec3::new(0.2, 0.0, -3.0))];
        assert_eq!(dart.fly(0.5, None, &[], &both), Some(Stop::Slept(8)));
        // Over a body's head, or under its feet, it meets nobody.
        let mut dart = Dart::thrown(Vec3::new(0.0, 3.0, 0.0), 0.0);
        assert_eq!(flown(&mut dart, None, &[], &[(1u8, Vec3::new(0.0, 0.0, -5.0))]).0, Stop::Spent);
        let mut dart = Dart::thrown(Vec3::new(0.0, -2.5, 0.0), 0.0);
        assert_eq!(flown(&mut dart, None, &[], &[(1u8, Vec3::new(0.0, 0.0, -5.0))]).0, Stop::Spent);
        // Nor anyone behind it, nor past its range.
        let mut dart = Dart::thrown(feet, 0.0);
        let behind = [(1u8, Vec3::new(0.0, 0.0, 3.0)), (2, Vec3::new(0.0, 0.0, -(DART_AHEAD + DART_RANGE + DART_REACH + DART_BODY + 0.1)))];
        assert_eq!(flown(&mut dart, None, &[], &behind).0, Stop::Spent);
        // Someone right by the thrower, where it sets out, is met at once.
        let mut dart = Dart::thrown(feet, 0.0);
        assert_eq!(dart.fly(1.0 / 60.0, None, &[], &[(5u8, Vec3::new(0.3, 0.0, -1.0))]), Some(Stop::Slept(5)));
        assert_eq!(dart.flown, 0.0);
    }

    #[test]
    fn a_standing_anchor_stops_it_and_a_broken_one_does_not() {
        let middles = [Vec2::new(0.0, -6.0), Vec2::new(50.0, 0.0), Vec2::new(-50.0, 0.0), Vec2::new(0.0, 50.0)];
        let standing = standing_anchors(&middles, &[100.0, 100.0, 0.0, 100.0], None, 0.0);
        assert_eq!(standing.len(), 3);
        // Someone behind the anchor is safe.
        let behind = [(1u8, Vec3::new(0.0, 0.0, -8.0))];
        let mut dart = Dart::thrown(Vec3::ZERO, 0.0);
        assert_eq!(flown(&mut dart, None, &standing, &behind).0, Stop::Anchor);
        assert!((dart.at().z - (-6.0 + DART_ANCHOR_WIDE)).abs() < 0.01, "{}", dart.at());
        // Broken, it is no longer in the way.
        let broken = standing_anchors(&middles, &[0.0, 100.0, 0.0, 100.0], None, 0.0);
        let mut dart = Dart::thrown(Vec3::ZERO, 0.0);
        assert_eq!(flown(&mut dart, None, &broken, &behind).0, Stop::Slept(1));
    }

    #[test]
    fn land_rising_into_its_way_stops_it_on_both_maps_and_the_void_does_not() {
        for map in [ArenaMap::Town, ArenaMap::Mars] {
            let grid = Grid::arena(map);
            let layout = map.layout();
            // Thrown from a team's island, at its own anchor's height, out
            // toward the middle of the map: over the void between and on,
            // nothing in its range rises over a body's chest there.
            let island = layout.islands[0];
            let floor = grid.height(island).expect("an island is land");
            let feet = island.extend(floor).xzy();
            let toward = -island.normalize();
            let heading = (-toward.x).atan2(-toward.y);
            let mut dart = Dart::thrown(feet, heading);
            let nobody: [(u8, Vec3); 0] = [];
            assert_eq!(flown(&mut dart, Some(&grid), &[], &nobody).0, Stop::Spent, "{map:?}");
            // From under the island's edge, in the void, it goes into the
            // land at once.
            let mut dart = Dart::thrown(feet - Vec3::Y * 5.0, heading + std::f32::consts::PI);
            assert_eq!(flown(&mut dart, Some(&grid), &[], &nobody).0, Stop::Land, "{map:?}");
            assert!(dart.flown < DART_RANGE, "{map:?}");
            // Thrown along the ground at the island's own height, it stops
            // at land as high as the dart is.
            let mut low = Dart::thrown(feet - Vec3::Y * DART_HEIGHT, heading + std::f32::consts::PI);
            assert_eq!(low.fly(0.1, Some(&grid), &[], &nobody), Some(Stop::Land), "{map:?}");
        }
        // Land in the way is land as high as it, or higher, and no lower.
        let grid = Grid::arena(ArenaMap::Town);
        let somewhere = ArenaMap::Town.layout().islands[1];
        let floor = grid.height(somewhere).unwrap();
        assert!(land_in_the_way(&grid, somewhere.extend(floor).xzy()));
        assert!(!land_in_the_way(&grid, somewhere.extend(floor + 0.1).xzy()));
    }
}
