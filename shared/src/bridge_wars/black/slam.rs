//! Ground Slam (since 2026-12-13; Hajun's sheet: "Ground Slam: cost: 2
//! amethyst, max stack 2; (similar to brawlstar el primo's flying elbow
//! drop - similar ui to dynamite where its a arched line + circular
//! radius): - ur player character will jump/lunge toward the center of
//! where u aimed it at and on landing, it will flatten every enemy
//! character in that radius for 2 seconds. you cannot escape by jumping,
//! but u can escape if u used leap potion and jumped."; and later that
//! night: "groundslam should deal some damage too like maybe 20dmg").
//!
//! It is [`crate::Utility::Slam`], sold at the black stall for 2 amethyst,
//! two to a button, aimed as a stick of dynamite is (its ring
//! [`SLAM_RADIUS`]), and used as `Use::Slam { heading, far }` (the frame,
//! `bmcore`'s).
//!
//! **The leap** ([`Leap`]): you leave the ground as you let go of the aim
//! and come down on the point aimed at after [`slam_secs`], over an arc
//! [`SLAM_ARC`] and [`SLAM_ARC_SHARE`] of the way high, through anything,
//! onto whatever is there, ground, a bridge, or the void, which takes you
//! as it takes anyone (the integrator's, `specs/1213/ITEMS.md`). Seen from
//! straight overhead a leap that only rose and fell would be a slide along
//! a straight line: it goes along the arch it was aimed with instead, up
//! the screen as it rises and back down it as it falls, as a stick of
//! dynamite does ([`crate::bridge_wars::lob_track`]; mine). The body is
//! its own device's to fly, a person's, and the host's for a seat of the
//! computer's; both by this one rule. None is begun that would come down
//! more than [`SLAM_CLIMB`] over the feet it leaves from
//! ([`Leap::climbs_too_far`]: someone fallen deep past an edge; the slam
//! checker's, 2026-12-13).
//!
//! **The landing** is the host's ([`lands_on`]): every enemy character
//! within [`SLAM_RADIUS`] of where it comes down across the ground (and a
//! body's half width, as a blast counts it) and [`SLAM_HIGH`] of it in
//! height takes [`SLAM_DAMAGE`] through their shield, the slammer's kill
//! if it kills, and lies flat [`SLAM_FLAT`] as a bus leaves someone;
//! sudden death's zombies lie flat too and are hurt by nothing; whoever
//! sleeps is woken by the damage and lies flat instead. Nobody is knocked.
//! But whoever is under a leap potion and [`SLAM_ESCAPE_HIGH`] or more off
//! the ground under them at that moment is out of its way ([`escapes`]):
//! neither flat nor hurt. A plain jump saves nobody.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use crate::bridge_wars::{BODY, DYNAMITE_FURTHEST, DYNAMITE_NEAREST, DYNAMITE_TAP, Lob, UP_THE_MAP, lob_track};

/// How far the ring shown where you will land reaches, in metres, which is
/// how far round it whoever lies flat is (the integrator's: "The ring shown
/// is the landing's, 3.0 m").
pub const SLAM_RADIUS: f32 = 3.0;
/// How far over or under the landing someone's feet may be and still be
/// flattened, in metres (the integrator's).
pub const SLAM_HIGH: f32 = 2.5;
/// How long whoever it lands on lies flat, in seconds (Hajun: "for 2
/// seconds").
pub const SLAM_FLAT: f32 = 2.0;
/// What it takes off each player and walker it lays down, through a
/// shield as any damage goes (Hajun, later on 2026-12-13: "groundslam
/// should deal some damage too like maybe 20dmg").
pub const SLAM_DAMAGE: f32 = 20.0;
/// How near and how far it is aimed, in metres, and how far a quick tap
/// goes: as a stick of dynamite is thrown.
pub const SLAM_NEAREST: f32 = DYNAMITE_NEAREST;
pub const SLAM_FURTHEST: f32 = DYNAMITE_FURTHEST;
pub const SLAM_TAP: f32 = DYNAMITE_TAP;
/// How long you are in the air, in seconds: so long, and so much more for
/// every metre (0.54 s at 2.5 m, 0.8 s at 10 m).
pub const SLAM_AIR: f32 = 0.45;
pub const SLAM_AIR_PER_METRE: f32 = 0.035;
/// How high the arc goes, in metres: so high, and this share of how far it
/// goes, over the straight line from where you leave the ground to where
/// you come down.
pub const SLAM_ARC: f32 = 1.5;
pub const SLAM_ARC_SHARE: f32 = 0.25;
/// How far off the ground someone under a leap potion is out of its way,
/// in metres (the integrator's: "off the ground (0.5 m or more)").
pub const SLAM_ESCAPE_HIGH: f32 = 0.5;
/// How far over the feet that leave the ground a leap may come down, in
/// metres: one aimed onto ground higher than that is not begun
/// ([`Leap::climbs_too_far`]; the slam checker's, 2026-12-13). The
/// integrator's "You leave the ground at the release" is from the ground;
/// someone falling past an island's edge deep into the void who aims back
/// onto it is not on it, and a person's device could not fly that rise
/// past the server's move check (`players::Pace`) while the server laid
/// down whoever stood where it would have come down. 5 m is what that
/// check was shown to let through at every reach, onto ground 5 m higher,
/// twice running (`a_ground_slam_is_a_move_a_body_can_make`). Mine.
pub const SLAM_CLIMB: f32 = 5.0;

/// How long a slam `far` metres off is in the air, in seconds.
pub fn slam_secs(far: f32) -> f32 {
    SLAM_AIR + SLAM_AIR_PER_METRE * far.max(0.0)
}

/// A Ground Slam's way through the air: from the feet that left the
/// ground to where they come down, and how long it takes. Through
/// anything: nothing on its way stops it or turns it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Leap {
    pub from: Vec3,
    pub to: Vec3,
    pub secs: f32,
}

impl Leap {
    /// The leap of someone whose feet are at `feet`, aimed the way
    /// `heading` says, as a `Plank` heads (`(-sin h, 0, -cos h)`), to come
    /// down `far` from them, as near and as far as one can be aimed
    /// ([`SLAM_NEAREST`], [`SLAM_FURTHEST`]): onto the ground there as
    /// `ground` has it (a plank's top or the land's floor), or, with none
    /// there, the void, as high as the feet that left. As long in the air
    /// as [`slam_secs`] has it for how far it was aimed.
    pub fn aimed(feet: Vec3, heading: f32, far: f32, ground: impl Fn(Vec2) -> Option<f32>) -> Self {
        let far = if far.is_finite() { far.clamp(SLAM_NEAREST, SLAM_FURTHEST) } else { SLAM_TAP };
        let way = Vec3::new(-heading.sin(), 0.0, -heading.cos());
        let down = feet + way * far;
        let floor = ground(down.xz()).unwrap_or(feet.y);
        Self {
            from: feet,
            to: Vec3::new(down.x, floor, down.z),
            secs: slam_secs(far),
        }
    }

    /// How far it goes across the ground, in metres.
    pub fn chord(&self) -> f32 {
        self.from.xz().distance(self.to.xz())
    }

    /// How high it rises over the straight line from where it left the
    /// ground to where it comes down, at the middle, in metres
    /// ([`SLAM_ARC`], [`SLAM_ARC_SHARE`]).
    pub fn high(&self) -> f32 {
        SLAM_ARC + SLAM_ARC_SHARE * self.chord()
    }

    /// How far up the map it goes at the middle, in metres, off the
    /// straight line across the ground: as far as the arch it was aimed
    /// with does (`utility::lob_arch`, a stick of dynamite's thrown as far),
    /// so that from over the fight it goes along the arch that was shown.
    pub fn lean(&self) -> f32 {
        Lob::thrown(Vec3::ZERO, 0.0, self.chord(), 0.0).apex()
    }

    /// How far through it is `age` seconds after it left the ground, from
    /// 0 to 1.
    fn share(&self, age: f32) -> f32 {
        if self.secs > 0.0 { (age / self.secs).clamp(0.0, 1.0) } else { 1.0 }
    }

    /// Where the feet are `age` seconds after they left the ground: across
    /// the ground along the arch up the map ([`lob_track`]), and up by as
    /// much as anything thrown that high for that long; where they came
    /// down from then on.
    pub fn at(&self, age: f32) -> Vec3 {
        let share = self.share(age);
        let across = lob_track(self.from.xz(), self.to.xz(), self.lean(), UP_THE_MAP, share);
        let height = self.from.y + (self.to.y - self.from.y) * share + 4.0 * self.high() * share * (1.0 - share);
        Vec3::new(across.x, height, across.y)
    }

    /// How fast the feet go up `age` seconds after they left the ground,
    /// in metres a second (less than nothing coming down): what carries
    /// on a fall into the void once it is over.
    pub fn rising(&self, age: f32) -> f32 {
        if self.secs <= 0.0 {
            return 0.0;
        }
        let share = self.share(age);
        ((self.to.y - self.from.y) + 4.0 * self.high() * (1.0 - 2.0 * share)) / self.secs
    }

    /// Whether it has come down, `age` seconds after it left the ground.
    pub fn down(&self, age: f32) -> bool {
        age >= self.secs
    }

    /// Whether it would come down more than [`SLAM_CLIMB`] over the feet
    /// that left the ground: begun so far under where it was aimed, as by
    /// someone fallen deep past an island's edge, it is refused, nothing
    /// spent, on both hosts alike.
    pub fn climbs_too_far(&self) -> bool {
        self.to.y - self.from.y > SLAM_CLIMB
    }

    /// Which way it goes across the ground, as a `Plank` heads: the way to
    /// face all the way.
    pub fn heading(&self) -> f32 {
        let way = self.to.xz() - self.from.xz();
        if way.length_squared() < 1e-6 { 0.0 } else { (-way.x).atan2(-way.y) }
    }
}

/// Whether a slam coming down at `centre` reaches feet at `feet`: within
/// [`SLAM_RADIUS`] of it across the ground, and a body's half width more,
/// as a blast counts it (mine), and [`SLAM_HIGH`] over or under it.
pub fn reaches(centre: Vec3, feet: Vec3) -> bool {
    centre.xz().distance(feet.xz()) <= SLAM_RADIUS + BODY && (feet.y - centre.y).abs() <= SLAM_HIGH
}

/// Whether someone whose feet are at `feet_y` is out of a slam's way: under
/// a leap potion (`leaping`) and [`SLAM_ESCAPE_HIGH`] or more off the
/// ground under them, `ground` as the host has it (none over the void,
/// which is as far off the ground as can be). Hajun: "you cannot escape
/// by jumping, but u can escape if u used leap potion and jumped".
pub fn escapes(leaping: bool, feet_y: f32, ground: Option<f32>) -> bool {
    leaping && ground.is_none_or(|ground| feet_y - ground >= SLAM_ESCAPE_HIGH)
}

/// Whether a slam by someone of `team` coming down at `centre` lays down,
/// and hurts if it can be hurt, whoever has their feet at `feet`, of
/// `their` team (none for sudden death's zombies, nobody's), `leaping` if
/// under a leap potion, with the ground under them at `ground` as the host
/// has it: an enemy character in its reach ([`reaches`]) who has not
/// leapt out of its way ([`escapes`]). The one rule both hosts ask of
/// every body, and of every walking unit (a Knight, a Graveyard's
/// zombie); a car lies down for nothing.
pub fn lands_on(team: u8, centre: Vec3, their: Option<u8>, feet: Vec3, leaping: bool, ground: Option<f32>) -> bool {
    their != Some(team) && reaches(centre, feet) && !escapes(leaping, feet.y, ground)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn a_slam_is_in_the_air_as_long_as_its_reach_has_it() {
        assert!((slam_secs(SLAM_NEAREST) - 0.5375).abs() < 1e-4);
        assert!((slam_secs(SLAM_FURTHEST) - 0.8).abs() < 1e-4);
    }

    #[test]
    fn a_leap_comes_down_where_it_was_aimed_on_the_ground_there_or_as_high_as_it_left_over_the_void() {
        let feet = Vec3::new(10.0, 0.25, -4.0);
        // Up the screen (-Z), 6 m, onto a plank 0.3 m up.
        let leap = Leap::aimed(feet, 0.0, 6.0, |_| Some(0.3));
        assert!(leap.to.distance(Vec3::new(10.0, 0.3, -10.0)) < 1e-4, "{leap:?}");
        assert!((leap.secs - slam_secs(6.0)).abs() < 1e-6);
        // To the left (+pi/2 is -X), over the void.
        let leap = Leap::aimed(feet, FRAC_PI_2, 4.0, |_| None);
        assert!(leap.to.distance(Vec3::new(6.0, 0.25, -4.0)) < 1e-4, "{leap:?}");
        // No nearer and no further than one can be aimed; a tap's way for
        // a number that is none.
        assert!((Leap::aimed(feet, 0.0, 0.5, |_| Some(0.25)).chord() - SLAM_NEAREST).abs() < 1e-4);
        assert!((Leap::aimed(feet, 0.0, 40.0, |_| Some(0.25)).chord() - SLAM_FURTHEST).abs() < 1e-4);
        assert!((Leap::aimed(feet, 0.0, f32::NAN, |_| Some(0.25)).chord() - SLAM_TAP).abs() < 1e-4);
        assert!((Leap::aimed(feet, 1.0, 7.0, |_| Some(0.25)).heading() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn a_leap_rises_its_arc_at_the_middle_up_the_screen_as_its_arch_was_drawn() {
        let feet = Vec3::new(0.0, 0.25, 0.0);
        // Aimed 10 m to the right (-pi/2 is +X).
        let leap = Leap::aimed(feet, -FRAC_PI_2, 10.0, |_| Some(0.25));
        assert_eq!(leap.at(0.0), feet);
        assert!(leap.at(leap.secs).distance(leap.to) < 1e-4);
        assert!(leap.at(leap.secs + 1.0).distance(leap.to) < 1e-4, "where it came down from then on");
        let middle = leap.at(leap.secs / 2.0);
        // 1.5 m and a quarter of the 10 m high, over the ground at both ends.
        assert!((middle.y - 0.25 - 4.0).abs() < 1e-3, "{middle}");
        assert!((middle.x - 5.0).abs() < 1e-3, "{middle}");
        // Up the screen (-Z) by as much as the arch it was aimed with, a
        // stick of dynamite's thrown as far, and never to either side of
        // it thrown up the screen.
        let arch = Lob::thrown(Vec3::ZERO, 0.0, 10.0, 0.0).apex();
        assert!((middle.z + arch).abs() < 1e-3 && arch > 1.5, "{middle}, {arch}");
        let up = Leap::aimed(feet, 0.0, 10.0, |_| Some(0.25));
        assert!(up.at(up.secs / 2.0).x.abs() < 1e-4);
        // Up fast at first, still at the top, down as fast at the end.
        assert!(leap.rising(0.0) > 15.0 && leap.rising(leap.secs / 2.0).abs() < 1e-3);
        assert!((leap.rising(leap.secs) + leap.rising(0.0)).abs() < 1e-3);
        // Onto ground 1 m higher: there at the end all the same, over the
        // straight line between by its arc.
        let onto = Leap::aimed(feet, 0.0, 5.0, |_| Some(1.25));
        assert!((onto.at(onto.secs).y - 1.25).abs() < 1e-4);
        assert!((onto.at(onto.secs / 2.0).y - (0.75 + onto.high())).abs() < 1e-3);
    }

    #[test]
    fn a_slam_lays_down_enemies_in_its_ring_and_height_but_not_its_own_team_nor_a_leap_potion_off_the_ground() {
        let centre = Vec3::new(0.0, 0.25, 0.0);
        let ground = Some(0.25);
        // Another team's, on the ground in the ring, by its edge and its
        // half width, and a sudden death's zombie: down.
        assert!(lands_on(0, centre, Some(1), Vec3::new(2.0, 0.25, 1.0), false, ground));
        assert!(lands_on(0, centre, Some(2), Vec3::new(SLAM_RADIUS + 0.4, 0.25, 0.0), false, ground));
        assert!(lands_on(0, centre, None, Vec3::new(0.0, 0.25, -1.0), false, ground));
        // Not its own team; not beyond the ring; not too far over or under.
        assert!(!lands_on(0, centre, Some(0), Vec3::new(1.0, 0.25, 0.0), false, ground));
        assert!(!lands_on(0, centre, Some(1), Vec3::new(SLAM_RADIUS + 0.5, 0.25, 0.0), false, ground));
        assert!(!lands_on(0, centre, Some(1), Vec3::new(1.0, 0.25 + SLAM_HIGH + 0.1, 0.0), false, ground));
        assert!(!lands_on(0, centre, Some(1), Vec3::new(1.0, 0.25 - SLAM_HIGH - 0.1, 0.0), false, ground));
        // A plain jump saves nobody: 1.6 m up, no potion, down.
        assert!(lands_on(0, centre, Some(1), Vec3::new(1.0, 1.85, 0.0), false, ground));
        // A leap potion and a jump off the ground: out of its way; the
        // potion with the feet on the ground, or nearly, not.
        assert!(!lands_on(0, centre, Some(1), Vec3::new(1.0, 1.85, 0.0), true, ground));
        assert!(!lands_on(0, centre, Some(1), Vec3::new(1.0, 0.25 + SLAM_ESCAPE_HIGH, 0.0), true, ground));
        assert!(lands_on(0, centre, Some(1), Vec3::new(1.0, 0.25 + SLAM_ESCAPE_HIGH - 0.05, 0.0), true, ground));
        assert!(lands_on(0, centre, Some(1), Vec3::new(1.0, 0.25, 0.0), true, ground));
        // Over the void on a leap potion: off the ground.
        assert!(escapes(true, 0.25, None) && !escapes(false, 3.0, None));
    }

    #[test]
    fn a_leap_climbs_too_far_only_onto_ground_more_than_its_climb_over_the_feet() {
        // The slam checker's finding 1 (2026-12-13).
        let feet = Vec3::new(0.0, 0.25, 0.0);
        assert!(!Leap::aimed(feet, 0.0, 6.0, |_| Some(0.25)).climbs_too_far());
        assert!(!Leap::aimed(feet, 0.0, 6.0, |_| Some(0.25 + SLAM_CLIMB)).climbs_too_far());
        assert!(Leap::aimed(feet, 0.0, 6.0, |_| Some(0.35 + SLAM_CLIMB)).climbs_too_far());
        // Fallen 12 m past an edge and aimed back onto the island: too far.
        assert!(Leap::aimed(feet - Vec3::Y * 12.0, 0.0, 4.0, |_| Some(0.25)).climbs_too_far());
        // Down onto lower ground, or the void, never.
        assert!(!Leap::aimed(feet, 0.0, 6.0, |_| Some(-20.0)).climbs_too_far());
        assert!(!Leap::aimed(feet, 0.0, 6.0, |_| None).climbs_too_far());
    }
}
