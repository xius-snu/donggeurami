//! The limbs of a body lying on a water slide, hanging limp (since
//! 2026-12-18; Hajun, with APK 108 on his phone, whose limbs were posed by
//! the ride, each kind of them a wave or a kick of its own: "i dont want arm
//! flapping back and forth during the slide too, it looks sooo preanimated
//! rather than a real simulation", "also leg flapp back and forth looks like
//! baby whining or sth. not realistic", "instead of trying to make the limb
//! simulation manually, try to make the physics/watereffect so that the
//! limbs/body rotation/position naturally move around more and vary more
//! rather than trying to hardcode it", "just look at how waterpark simulator
//! game does the simulation as reference. the limbs are very free moving.",
//! "if youre ever curious how to do it, use the laws of physics on earth.";
//! of how that game does it, its shops' pages say only that its guests are
//! ragdolls; how it is done here is mine).
//!
//! Nothing here says what a limb does. Each arm and each leg is two points,
//! its middle joint and its end, hung from where the body's trunk has its
//! shoulder or its hip ([`Skeleton`], read off the model as its limbs are
//! bound, `crate::bind_limbs`), each a bone's length from the last, and
//! moved **in its body's own frame, as a rider feels it**, by what moves a
//! limp limb ([`Limp::step`]):
//!
//! - **its weight**, Earth's ([`WEIGHS`]), whichever way its body lies;
//! - **how its body is carried and turned**: round a curve a limb is thrown
//!   to the outside, through a dip it is heavy, as its body falls it weighs
//!   nothing, and as its body turns or rolls it is left behind and swings
//!   after it ([`FELT`], [`SLOWED`]). Nothing is worked out of how a curve
//!   throws a limb: how the body went this frame is all a curve's throw is;
//! - **the water**: lying in the film on a trough's floor ([`FILM`]) a limb
//!   is dragged the way the water runs past it ([`GRIP`], no harder than
//!   [`MOST_GRIP`]), on down the trough while its body is slower than the
//!   stream, as it is at a ride's start, and back up it once the rider has
//!   outrun the water; and is buffeted by it, the more the faster it runs
//!   past ([`ROUGH`]). In the pond it is slowed and all but weightless,
//!   and sinks to the floor by its body, which stays sunk there (it
//!   floated up while its body did: `super::AFLOAT`, off);
//! - **the air**, by the square of its speed ([`AIR`]);
//! - **the floor** of the trough, the bowl's and the pond's, which it lies
//!   on and does not go through, pushed out of it the way it faces; a
//!   trough's walls are part of its floor ([`Ground`], [`across`]);
//! - **the body itself**: an arm does not go through the trunk or the head,
//!   the legs do not cross, a hip turns as far as a hip does and a knee
//!   bends back only, as a hinge ([`hip`], [`leg`]); a joint has a little friction
//!   ([`JOINT`]), and a limp limb a little tone, drawing it to where it
//!   hangs as its body stands ([`TONE`]).
//!
//! So each ride's limbs are its own, and no two alike: where they are
//! depends on everything that has happened to them. They are worked out on
//! each device for every body it draws lying on a slide, the rider's own
//! and everyone else's, from where that body is and how it is turned, and
//! nothing of them is sent. How each bone is turned is worked out from
//! where its points are, carried on from how it was turned the frame
//! before ([`carried`]).
//!
//! Cheap: eight points a rider, each moved twice a frame or so.

use bevy::prelude::*;

use super::{ACROSS, AFLOAT, Bowl, Mark, POND, PULL, stream};
use crate::WalkBoneKind;

/// How many times a second the limbs are moved on at least, and how many
/// times a frame at most, however long the frame; and how many times over
/// what holds a limb together is put right each time.
const STEPS_A_SECOND: f32 = 120.0;
const MOST_STEPS: f32 = 8.0;
const ROUNDS: usize = 3;
/// Of what the lower bone of a limb is out by, how much its middle joint
/// gives and how much its end: the end is the lighter.
const MID_GIVES: f32 = 0.35;
/// A body that has gone further than this in a frame, in metres and metres
/// for each second of the frame, was put somewhere else, not carried there:
/// its limbs are put with it as they hung.
const LEAPT: f32 = 1.5;
const LEAPT_A_SECOND: f32 = 60.0;

/// **A limb's weight is Earth's**, in m/s² (Hajun: "use the laws of physics
/// on earth"; how, mine), **and it is worked out in its body's own frame, as
/// a rider feels it**. The game's own pull, on a jump and on a ride, is 22
/// ([`PULL`], `crate::GRAVITY`), which is what makes a jump quick; and a limb
/// that fell and swung by it swung half as fast again as a limb does, arms
/// as short as these ones three times a second, which read as a shiver and
/// not as a limb (measured, 2026-12-18: an arm turned back five to eight
/// times a second all the way down a slide). So a limb weighs what a rider's
/// limb weighs, and of however its body is carried, round a curve, over a
/// crest, into a dip, slowed, dropped, it feels [`FELT`], which is Earth's
/// share of the game's pull: nothing as its body falls, twice itself through
/// a dip, and thrown to the outside of a curve; by no more than
/// [`MOST_TAKEN`], in m/s², in all. And as its body turns, about its middle
/// ([`HUB`], in the body's space), a limb is left behind and thrown outward
/// as anything turned is, the turning taken as slow as the rest of it
/// ([`SLOWED`], the root of that share) and no faster than [`MOST_SPUN`], in
/// radians a second.
///
/// **How the body is carried and turned is evened out**, over
/// [`TAKEN_OVER`] seconds: a ride's line is a mark every quarter of a metre
/// read off a model, and a body going twenty metres a second down it is a
/// few millimetres off a smooth line here and there, which is nothing to
/// see and, taken as it comes, twenty metres a second squared to a limb. (Until 2026-12-18 a limb's points were
/// moved in the world and held to its shoulder or its hip there, and every
/// such millimetre shook them: twenty to ninety times a second some bone of
/// a rider was jerked, by rides played off the game that day.)
const WEIGHS: f32 = 9.8;
const FELT: f32 = WEIGHS / PULL;
const SLOWED: f32 = 0.667;
const TAKEN_OVER: f32 = 0.06;
const MOST_TAKEN: f32 = 22.0;
const MOST_SPUN: f32 = 9.0;
const HUB: Vec3 = Vec3::new(0.0, 0.85, 0.0);

/// What a limp limb has of its own (mine): how hard it is drawn to where it
/// hangs as its body stands, in m/s² for each metre off it, an arm and a
/// leg (a leg's hip is the stiffer: legs lie along the body, and an arm
/// lies anywhere); how quickly a shoulder's or a hip's friction brings a
/// limb to go as the body goes, a second, an arm's and a leg's; and an
/// elbow's or a knee's its lower bone to turn as its upper does. A limb
/// let swing from level swings past twice or three times, each time less,
/// as a limp arm does.
const TONE: [f32; 2] = [2.5, 12.0];
const JOINT: [f32; 2] = [4.5, 7.0];
const HINGE: [f32; 2] = [6.0, 6.0];
/// A body that has only just lain down still holds its limbs as it stood
/// (mine): as far as it holds them ([`Limp::step`]'s `held`, all the way as
/// it goes down and not at all a moment after), they are drawn to where
/// they hang as it stands this hard, and its joints are this stiff. So it
/// lies down as a person does, and is not dropped as a doll is: let go of
/// from the first, its legs were flung up over it as its hips came down
/// (seen in a hidden run, 2026-12-18).
const HOLDS: f32 = 160.0;
const HELD_JOINT: f32 = 22.0;
/// What holds a limb together and out of things moves it, each time, and
/// gives it no more speed than this for it, in metres a second (mine): a
/// limb put right by a long way, something having come round into it, is
/// put there and not thrown from there. (Thrown, an arm was whipped right
/// round in a frame or two: 45 to 120 times a second some bone of a rider
/// was jerked so, by rides played off the game, 2026-12-18.)
const MOST_KICK: f32 = 3.0;

/// How far either side of a point a floor is looked at for which way it
/// faces there, in metres ([`Ground::over`]); and where a trough's wall
/// begins, short of its side, and how steeply it rises ([`across`]).
const FACES_OVER: f32 = 0.05;
const WALL_FROM: f32 = 0.05;
const WALL_RISES: f32 = 2.0;
/// The water on a trough's floor (mine): a limb nearer the floor than this,
/// in metres, is in it; it is dragged toward the water's speed, by this
/// much of the difference a second and no harder than the next, in m/s²,
/// a quarter of its weight, which is what a wet floor holds of what slides
/// on it; and buffeted by up to this, in m/s², where the water runs past
/// it as fast as the next, in metres a second, each gust lasting about so
/// long: little and slowly, a limb drifting in it. (Buffeted as hard as it
/// was dragged, every fifth of a second, until 2026-12-18, a limb was
/// shaken and not carried.)
const FILM: f32 = 0.12;
const GRIP: f32 = 3.0;
const MOST_GRIP: f32 = 2.5;
const ROUGH: f32 = 1.5;
const ROUGH_AT: f32 = 6.0;
const GUST_SECS: f32 = 0.6;
/// How fast the water goes round a whirlpool's bowl, in metres a second.
const BOWL_STREAM: f32 = 5.0;
/// The air: this share of a limb's speed's square a metre; and a leg, the
/// heavier, is moved by the water and the air this much as an arm is.
const AIR: f32 = 0.006;
const LEG_WEIGHS: f32 = 0.5;
/// In the pond: slowed by [`POND_DRAG`] of its speed a second, and held up
/// by a share of its weight; at the water's top by as much of both as it
/// is under, which is all of them [`UNDER_BY`] down, in metres. **Its body
/// kept sunk there** (`super::AFLOAT`, off since later on 2026-12-18,
/// Hajun's: "dont make it float up. just stay sunk until animation end"),
/// **the share is [`SINKS`]** (mine): a little less than all of it, an arm
/// or a leg being a little heavier than the water it is in, so that it is
/// left behind, up, by a body going down through the pond, and then sinks,
/// slowly, to lie on the floor by it. With its body afloat it is
/// [`FLOATS`], a little more, so that it floated up slowly and came to lie
/// in the surface.
const FLOATS: f32 = 1.25;
const SINKS: f32 = 0.9;
const POND_DRAG: f32 = 5.0;
const UNDER_BY: f32 = 0.1;

/// The share of a limb's weight the pond holds it up by, its body `afloat`
/// there or kept sunk.
const fn held_up(afloat: bool) -> f32 {
    if afloat { FLOATS } else { SINKS }
}

/// How far a hip turns, in radians from how the thigh hangs: forward, back,
/// out to its side and in across the other leg; and how far a knee and an
/// elbow bend at most, as the cosine of it. Legs keep this far from the
/// middle of the body, in metres. A knee is a hinge: its shin goes to the
/// side of straight back only as its hip rolls about its thigh, by this
/// much of how far back it is bent.
const HIP_FORWARD: f32 = 1.9;
const HIP_BACK: f32 = 0.5;
const HIP_OUT: f32 = 0.85;
const HIP_IN: f32 = 0.14;
const MOST_BENT: f32 = -0.8;
const APART: f32 = 0.045;
const HIP_ROLLS: f32 = 0.7;

/// Hajun's two characters, measured off `playercharacter.glb` with every
/// vertex where its bones have it (the girl's bones are the same), in the
/// body's space, in metres: its trunk from this high to this, this wide
/// and this deep either side of its middle; its head, a ball; how far a
/// hand reaches beyond its wrist; and how thick a limb is at its middle
/// joint and at its end, an arm's and then a leg's.
const TRUNK_FROM: f32 = 0.62;
const TRUNK_TO: f32 = 1.08;
const TRUNK_HALF: Vec2 = Vec2::new(0.115, 0.08);
const HEAD: Vec3 = Vec3::new(0.0, 1.38, 0.0);
const HEAD_RADIUS: f32 = 0.27;
const HAND: f32 = 0.06;
const THICK: [[f32; 2]; 2] = [[0.035, 0.035], [0.05, 0.06]];
/// A body is lying down, for what its arms are kept out of ([`clear`]),
/// as the way up comes to be this far from the way its length goes, as a
/// sine: not at all at the first, and wholly at the second. Its trunk ends
/// rounded off over this far, in metres, beyond where it is measured to.
/// And how long it takes for a body come down onto something, or gone up
/// off it, to be lying on it or not, for the same, in seconds; which it is
/// by how high its middle is over what is under it ([`Ground::holds_up`]:
/// until 2026-12-18 a body over a trough lay on it however high, and where
/// the floor fell away under one, an arm hanging down under it in the air
/// was thrown out from under it sideways).
const LYING: [f32; 2] = [0.3, 0.5];
const ROUNDED: f32 = 0.1;
const UNDER_OVER: f32 = 0.12;
const LIES_AT: f32 = 0.3;
const OFF_BY: f32 = 0.25;

/// One limb of a body, as it is bound: where its shoulder or hip is, in the
/// body's space; the ways its two bones lie as the model rests, which its
/// turns are from; where its middle joint and its end are as the body
/// stands (`crate::stood`); how long each bone is; whether it is a leg;
/// and which side of the body it is on, -1 or 1.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Limb {
    root: Vec3,
    rest: [Vec3; 2],
    stood: [Vec3; 2],
    long: [f32; 2],
    leg: bool,
    side: f32,
}

/// A body's limbs as its model has them: the left arm, the right, the left
/// leg, the right. On every body whose limbs are bound.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Skeleton {
    limbs: [Limb; 4],
}

/// A forearm of a body: its bone is turned by nothing but a slide, on which
/// the arm bends at the elbow ([`Limp::turns`]), and rests as the model has
/// it otherwise. Which arm of whose body, how the bone rests and how it
/// lies in its body's space (as `crate::WalkBone` has them).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Fore {
    pub(super) owner: Entity,
    pub(super) arm: usize,
    rest: Quat,
    frame: Quat,
}

impl Fore {
    /// What to write to the bone for `turn`, a turn in its body's space on
    /// top of how its upper arm has it: its rest itself for none.
    pub(super) fn turned(&self, turn: Quat) -> Quat {
        if turn == Quat::IDENTITY { self.rest } else { self.rest * self.frame.inverse() * turn * self.frame }
    }
}

/// A joint of a limb as it is found, binding: its bone, where its head is
/// in the body's space, how it lies there and how it rests.
#[derive(Clone, Copy)]
struct Joint {
    bone: Entity,
    at: Vec3,
    frame: Quat,
    rest: Quat,
}

/// The joints of a body's limbs, noted as its model is gone through
/// (`crate::bind_limbs`): of each limb its root, its middle and its end,
/// the bones of a Rigify metarig, Hajun's `playercharacter.glb`.
#[derive(Default)]
pub(crate) struct Joints {
    found: [[Option<Joint>; 3]; 4],
}

impl Joints {
    /// Notes the bone called `name`, if it is a joint of a limb: its head
    /// `at` in the body's space, lying there as `frame`, resting as `rest`.
    pub(crate) fn note(&mut self, name: &str, bone: Entity, at: Vec3, frame: Quat, rest: Quat) {
        let (limb, joint) = match name {
            "upper_arm.L" => (0, 0),
            "forearm.L" => (0, 1),
            "hand.L" => (0, 2),
            "upper_arm.R" => (1, 0),
            "forearm.R" => (1, 1),
            "hand.R" => (1, 2),
            "thigh.L" => (2, 0),
            "shin.L" => (2, 1),
            "foot.L" => (2, 2),
            "thigh.R" => (3, 0),
            "shin.R" => (3, 1),
            "foot.R" => (3, 2),
            _ => return,
        };
        self.found[limb][joint] = Some(Joint { bone, at, frame, rest });
    }

    /// Gives `owner` its skeleton, and its forearms their bones' rest, if
    /// every joint was found: a body whose model has them otherwise lies on
    /// a slide with its limbs as it stands.
    pub(crate) fn bind(&self, owner: Entity, commands: &mut Commands) {
        let Some(skeleton) = self.skeleton() else {
            return;
        };
        commands.entity(owner).insert(skeleton);
        for arm in 0..2 {
            if let Some(joint) = self.found[arm][1] {
                commands.entity(joint.bone).insert(Fore { owner, arm, rest: joint.rest, frame: joint.frame });
            }
        }
    }

    fn skeleton(&self) -> Option<Skeleton> {
        let mut limbs = [None; 4];
        for (index, found) in self.found.iter().enumerate() {
            let [Some(root), Some(mid), Some(end)] = *found else {
                return None;
            };
            let leg = index >= 2;
            let kind = [WalkBoneKind::ArmL, WalkBoneKind::ArmR, WalkBoneKind::ThighL, WalkBoneKind::ThighR][index];
            limbs[index] = Some(Limb::of(root.at, mid.at, end.at, leg, crate::stance_from_rest(kind, root.frame)));
        }
        Some(Skeleton { limbs: limbs.map(|limb| limb.expect("every limb")) })
    }
}

impl Limb {
    /// A limb whose root, middle joint and wrist or ankle are at these, in
    /// the body's space as the model rests, and which stands turned
    /// `stance` from that (`crate::stance_from_rest`).
    fn of(root: Vec3, mid: Vec3, end: Vec3, leg: bool, stance: f32) -> Self {
        let tip = if leg { end } else { end + (end - mid).normalize_or_zero() * HAND };
        let stand = crate::stood(stance);
        Self {
            root,
            rest: [(mid - root).normalize_or(Vec3::NEG_Y), (tip - mid).normalize_or(Vec3::NEG_Y)],
            stood: [root + stand * (mid - root), root + stand * (tip - root)],
            long: [mid.distance(root).max(0.01), tip.distance(mid).max(0.01)],
            leg,
            side: if root.x < 0.0 { -1.0 } else { 1.0 },
        }
    }
}

#[cfg(test)]
impl Skeleton {
    /// Where each limb's shoulder or hip is, in the body's space.
    pub(super) fn roots(&self) -> [Vec3; 4] {
        self.limbs.map(|limb| limb.root)
    }

    /// `playercharacter.glb`'s, as it is bound: its joints where the model
    /// has them, in the game's space (a model's x and z are turned round as
    /// it loads), its arms 60 degrees under level at rest and its legs 7
    /// out.
    pub(super) fn of_the_character() -> Self {
        let limb = |side: f32, leg: bool| {
            let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, -z);
            let (root, mid, end) = if leg {
                (at(0.060, 0.684, -0.008), at(0.100, 0.357, 0.018), at(0.134, 0.081, -0.010))
            } else {
                (at(0.120, 1.000, -0.016), at(0.200, 0.845, -0.054), at(0.235, 0.689, -0.030))
            };
            let kind = match (leg, side < 0.0) {
                (false, true) => WalkBoneKind::ArmL,
                (false, false) => WalkBoneKind::ArmR,
                (true, true) => WalkBoneKind::ThighL,
                (true, false) => WalkBoneKind::ThighR,
            };
            let frame = Quat::from_rotation_arc(Vec3::Y, (mid - root).normalize());
            Limb::of(root, mid, end, leg, crate::stance_from_rest(kind, frame))
        };
        Self { limbs: [limb(-1.0, false), limb(1.0, false), limb(-1.0, true), limb(1.0, true)] }
    }
}

/// Where a body's trunk is in the world: where the point its limbs' joints
/// are measured from is, and how it is turned.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Trunk {
    at: Vec3,
    turn: Quat,
}

impl Trunk {
    /// The trunk of a body placed as `body`, whose model, standing in it as
    /// `rest`, is laid as `laid` now.
    pub(super) fn of(body: &Transform, laid: &Transform, rest: &Transform) -> Self {
        let turn = laid.rotation * rest.rotation.inverse();
        let at = laid.translation - turn * rest.translation;
        Self {
            at: body.translation + body.rotation * (body.scale * at),
            turn: (body.rotation * turn).normalize(),
        }
    }

    /// A point of the body's space, in the world; and one of the world's in
    /// the body's.
    pub(super) fn out(&self, point: Vec3) -> Vec3 {
        self.at + self.turn * point
    }

    pub(super) fn inside(&self, point: Vec3) -> Vec3 {
        self.turn.inverse() * (point - self.at)
    }

    /// Where the middle of its head is, in the world.
    #[cfg(test)]
    pub(super) fn head(&self) -> Vec3 {
        self.out(HEAD)
    }

    /// `share` of the way from this to `other`.
    fn toward(&self, other: &Trunk, share: f32) -> Trunk {
        Trunk { at: self.at.lerp(other.at, share), turn: self.turn.slerp(other.turn, share) }
    }
}

/// What is under a body lying on a slide or by it, for its limbs: a trough,
/// as its line has it where the body is; a whirlpool's bowl, and the line
/// round it there; or neither, off the slide: the pond's floor or level
/// ground this high, or nothing, in the air.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Ground {
    Trough(Mark),
    Bowl(Bowl, Mark),
    Off { floor: f32 },
}

/// The water a point of a limb is in: none; the film on a slide's floor,
/// how far into it from 0 to 1 and how the water goes, in metres a second;
/// or the pond, and how far under its top, from 0 to 1.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Water {
    None,
    Film { wet: f32, runs: Vec3 },
    Deep { under: f32 },
}

impl Ground {
    /// Nothing under: in the air.
    pub(super) const AIR: Ground = Ground::Off { floor: f32::NEG_INFINITY };

    /// How high the floor is under `at`: the trough's, across it where
    /// `at` is and on down or up it as it slopes; the bowl's, level with
    /// the line where the body is and tipped as it is there, and none over
    /// its hole; nothing in the air.
    fn floor(&self, at: Vec3) -> f32 {
        match self {
            Ground::Trough(mark) => {
                let off = at.xz() - mark.middle.xz();
                across(mark, off.dot(mark.right())) - off.dot(mark.ahead()) * slope(mark.pitch)
            }
            Ground::Bowl(bowl, mark) => {
                if at.xz().distance_squared(bowl.middle) < bowl.inner * bowl.inner {
                    return f32::NEG_INFINITY;
                }
                let off = at.xz() - mark.at.xz();
                mark.at.y + off.dot(mark.right()) * slope(mark.roll) - off.dot(mark.ahead()) * slope(mark.pitch)
            }
            Ground::Off { floor } => *floor,
        }
    }

    /// The same, for whoever tests a ride.
    #[cfg(test)]
    pub(super) fn floor_under(&self, at: Vec3) -> f32 {
        self.floor(at)
    }

    /// How far a body whose middle is at `at` lies on this, from 0 to 1:
    /// all the way with its middle no higher over the floor than a body's
    /// lies ([`LIES_AT`]), and not at all [`OFF_BY`] higher than that, off a
    /// floor that has fallen away under it, with its ends up a trough's
    /// walls, or afloat in the pond; and not at all in the air.
    fn holds_up(&self, at: Vec3) -> f32 {
        let over = at.y - self.floor(at);
        if !over.is_finite() {
            return 0.0;
        }
        let off = ((over - LIES_AT) / OFF_BY).clamp(0.0, 1.0);
        1.0 - off * off * (3.0 - 2.0 * off)
    }

    /// `at`, something this `thick`, kept up off the floor: pushed out of it
    /// **the way the floor faces there**, which up a trough's wall is mostly
    /// back toward its middle. (Straight up, until 2026-12-18, a limb
    /// thrown sideways against a wall kept all its speed across and was
    /// given as much again upward, by how steep the wall is: thrown up the
    /// wall faster than it came, to fall back and be thrown up again, which
    /// showed as a limb jerked many times a second all the way down a
    /// curve, by a ride played off the game.)
    fn over(&self, at: Vec3, thick: f32) -> Vec3 {
        let floor = self.floor(at);
        let under = floor + thick - at.y;
        if !(under > 0.0) {
            return at;
        }
        if matches!(self, Ground::Off { .. }) {
            return at.with_y(floor + thick);
        }
        let rise = |way: Vec3| (self.floor(at + way * FACES_OVER) - self.floor(at - way * FACES_OVER)) / (2.0 * FACES_OVER);
        let (east, south) = (rise(Vec3::X), rise(Vec3::Z));
        if !(east.is_finite() && south.is_finite()) {
            // By a bowl's hole.
            return at.with_y(floor + thick);
        }
        let faces = Vec3::new(-east, 1.0, -south).normalize();
        at + faces * (under * faces.y)
    }

    /// The water `at` is in, the floor under it being this high.
    fn water(&self, at: Vec3, floor: f32) -> Water {
        match self {
            Ground::Trough(mark) | Ground::Bowl(_, mark) => {
                let over = at.y - floor;
                if !(over < FILM) {
                    return Water::None;
                }
                let (sin, cos) = mark.pitch.clamp(-1.2, 1.2).sin_cos();
                let ahead = mark.ahead();
                let fast = if matches!(self, Ground::Bowl(..)) { BOWL_STREAM } else { stream(mark.pitch) };
                Water::Film {
                    wet: ((FILM - over) / FILM).clamp(0.0, 1.0),
                    runs: Vec3::new(ahead.x * cos, -sin, ahead.y * cos) * fast,
                }
            }
            Ground::Off { .. } if at.y < POND => Water::Deep { under: ((POND - at.y) / UNDER_BY).min(1.0) },
            Ground::Off { .. } => Water::None,
        }
    }
}

/// How much a floor tipped `angle` rises a metre, no steeper than a wall.
fn slope(angle: f32) -> f32 {
    angle.clamp(-1.2, 1.2).tan()
}

/// How high a trough's floor is `out` to the right of its middle at
/// `mark`: between the points its line has it at (`Mark::floor`), and
/// beyond the last of them as it goes on rising to the wall. **The wall is
/// part of that floor**: from [`WALL_FROM`] metres short of where the
/// trough's side is, it rises [`WALL_RISES`] metres a metre as well, on and
/// on, so that a limb pushed out against it goes up it, the way it faces
/// ([`Ground::over`]), and there is nowhere it comes to an edge. (A wall of
/// its own, straight up, until 2026-12-18: an arm between a body and the
/// wall it slid along had a slot a finger wide to lie in, was pushed into
/// the body by the wall and into the wall by the body step after step, and
/// was thrown about by it; and a leg over it, in the air over a drop, was
/// folded to fit between walls a metre under it.)
fn across(mark: &Mark, out: f32) -> f32 {
    if mark.room < 0.01 {
        return mark.middle.y;
    }
    let gap = 2.0 * mark.room / (ACROSS - 1) as f32;
    let spot = (out + mark.room) / gap;
    let before = (spot.floor().max(0.0) as usize).min(ACROSS - 2);
    let share = (spot - before as f32).clamp(-3.0, 4.0);
    let wall = (out.abs() - (mark.half - WALL_FROM)).max(0.0) * WALL_RISES;
    mark.floor[before] + (mark.floor[before + 1] - mark.floor[before]) * share + wall
}

/// A thigh's way `way`, in the body's space, kept within its hip's reach:
/// no further from how it hangs than a hip turns that way ([`HIP_FORWARD`]
/// and the three after it, and between them as round an egg).
fn hip(way: Vec3, limb: &Limb) -> Vec3 {
    let axis = limb.rest[0];
    let front = (Vec3::NEG_Z - axis * Vec3::NEG_Z.dot(axis)).normalize_or(Vec3::NEG_Z);
    let out = axis.cross(front) * limb.side;
    let (forward, outward, down) = (way.dot(front), way.dot(out), way.dot(axis));
    let off = forward.hypot(outward);
    if off < 1e-5 {
        return way;
    }
    let (cos, sin) = (forward / off, outward / off);
    let (fore, aside) = (if cos >= 0.0 { HIP_FORWARD } else { HIP_BACK }, if sin >= 0.0 { HIP_OUT } else { HIP_IN });
    let most = 1.0 / ((cos / fore).powi(2) + (sin / aside).powi(2)).sqrt();
    if off.atan2(down) <= most {
        return way;
    }
    let (reach, along) = most.sin_cos();
    axis * along + (front * cos + out * sin) * reach
}

/// A leg's two bones' ways, `thigh` and `shin`, in the body's space, as a
/// hip and a knee let them lie: the thigh within its hip's reach ([`hip`]);
/// and the shin under it bent back, as a hinge bends, no further than
/// [`MOST_BENT`] and to the side only as the hip rolls ([`HIP_ROLLS`]).
/// Which way is back goes round with the thigh. **What a shin is to the
/// side of that is its hip's**: the whole leg is turned at the hip so that
/// the foot is as far to the side as it was, which is how a leg pushed
/// sideways at the foot goes. **A knee does not bend forward**: a leg that
/// would is straight instead, toward where its foot is, which is how a leg
/// lies whose heel is on the floor: held up at the hip and the heel, its
/// knee locked. (Nothing here jumps as a knee comes straight: a leg lying
/// straight is at its lock all the time, and until 2026-12-18 the play a
/// knee had to the side was there bent and gone straight, a centimetre of
/// the knee back and forth.)
fn leg(thigh: Vec3, shin: Vec3, limb: &Limb) -> (Vec3, Vec3) {
    let axis = limb.rest[0];
    let behind = (Vec3::Z - axis * Vec3::Z.dot(axis)).normalize_or(Vec3::Z);
    // Which way a knee bends under a thigh, and the way across its hinge.
    let hinge = |thigh: Vec3| {
        let back = Quat::from_rotation_arc(axis, thigh) * behind;
        (back, thigh.cross(back))
    };
    let (upper, lower) = (limb.long[0], limb.long[1]);
    let thigh = hip(thigh, limb);
    let (back, aside) = hinge(thigh);
    let (along, bends, sideways) = (shin.dot(thigh), shin.dot(back), shin.dot(aside));
    let most = bends.max(0.0) * HIP_ROLLS;
    let kept = sideways.clamp(-most, most);
    // The rest of it, at the hip.
    let turn = lower * (sideways - kept) / (upper + along.max(0.0) * lower);
    let thigh = hip((thigh + aside * turn).normalize_or(thigh), limb);
    let (back, aside) = hinge(thigh);
    let shin = (thigh * along + back * bends + aside * kept).normalize_or(thigh);
    if bends < 0.0 {
        let straight = hip((thigh * upper + shin * lower).normalize_or(thigh), limb);
        return (straight, straight);
    }
    (thigh, bent(shin, thigh, back))
}

/// `lower`, the way the lower bone of a limb lies under an upper that lies
/// `upper`, bent no further than a joint bends ([`MOST_BENT`]); toward
/// `else_to`, bent right back on itself.
fn bent(lower: Vec3, upper: Vec3, else_to: Vec3) -> Vec3 {
    let along = lower.dot(upper);
    if along >= MOST_BENT {
        return lower;
    }
    let aside = (lower - upper * along).normalize_or(else_to);
    upper * MOST_BENT + aside * (1.0 - MOST_BENT * MOST_BENT).sqrt()
}

/// A point of an arm this `thick`, in the body's space, pushed out of the
/// trunk and the head: to the `side` its arm is on, from the very middle.
/// `up` is the way up, in the body's space: **lying down, the trunk and the
/// head reach down to what the body lies on**, and a point under either is
/// pushed out along the floor, to the side, never down. (Pushed the
/// shortest way out, until 2026-12-18, an arm under a body that rolled onto
/// it was pushed down into the floor, which pushed it up into the body
/// again, back and forth every step; and an arm slid in under a body's
/// back, which lies a hand's breadth off the floor, and lay there unseen.)
///
/// `lies` is how far the body is lying on something, from 0 to 1
/// ([`lying_on`]): not at all on its feet or in the air, where an arm may
/// hang under it, and it comes and goes little by little, so that nothing
/// is thrown out from under a body the moment it is down. The trunk's ends
/// are rounded off ([`ROUNDED`]), so that nothing sliding up along a body
/// comes against the end of it all at once.
fn clear(point: Vec3, thick: f32, side: f32, up: Vec3, lies: f32) -> Vec3 {
    let mut point = point;
    // The way up across the body's length, and the way along the floor
    // across it.
    let above = up.xz().normalize_or(Vec2::NEG_Y);
    let along = Vec2::new(-above.y, above.x);
    let fits = ((point.y - TRUNK_FROM) / ROUNDED + 1.0).min((TRUNK_TO - point.y) / ROUNDED + 1.0).clamp(0.0, 1.0);
    if fits > 0.0 {
        let half = (TRUNK_HALF + Vec2::splat(thick)) * (fits * (2.0 - fits)).sqrt();
        let at = point.xz();
        // The shortest way out of the trunk itself.
        let within = at / half;
        let mut to = if within.length_squared() < 1.0 { within.normalize_or(Vec2::X * side) * half } else { at };
        if lies > 0.0 && at.dot(above) < 0.0 {
            // Under it, lying: out to the side along the floor.
            let reach = (half * along).length();
            let out = at.dot(along);
            if out.abs() < reach {
                let way = if out.abs() > 1e-4 { out.signum() } else if (side * along.x).abs() > 0.3 { (side * along.x).signum() } else { 1.0 };
                to = to.lerp(at + along * (way * reach - out), lies);
            }
        }
        point = Vec3::new(to.x, point.y, to.y);
    }
    let (off, reach) = (point - HEAD, HEAD_RADIUS + thick);
    let plain = if off.length_squared() < reach * reach { HEAD + off.normalize_or(Vec3::X * side) * reach } else { point };
    if lies > 0.0 && off.dot(up) < 0.0 {
        // Under the head's middle, lying: out from the line down through it.
        let level = off - up * off.dot(up);
        if level.length_squared() < reach * reach {
            return plain.lerp(HEAD + up * off.dot(up) + level.normalize_or(Vec3::X * side) * reach, lies);
        }
    }
    plain
}

/// How far a body whose way up is `up`, in its own space, is lying on
/// something, for [`clear`]: as far as it is on anything at all (`under`,
/// from 0 to 1) and tipped over ([`LYING`]).
fn lying_on(up: Vec3, under: f32) -> f32 {
    let tipped = ((up.xz().length() - LYING[0]) / (LYING[1] - LYING[0])).clamp(0.0, 1.0);
    under.clamp(0.0, 1.0) * tipped * tipped * (3.0 - 2.0 * tipped)
}

/// How far a body's limbs are into hanging limp: not yet begun; put where
/// they hang as it stands, a frame ago; or going.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Unbegun,
    Placed,
    Going,
}

/// The limbs of a body lying on a slide, hanging limp: where its trunk was
/// a frame ago; where the middle joint and the end of each limb are, **in
/// the body's own space**, and how fast each goes there, past the body; how
/// the body goes: how fast its middle went over the last frame, in the
/// world, and how that changes, evened out ([`TAKEN_OVER`]), and how fast it
/// turns, evened out, and how that changes, in its own space; how far the body is lying on something, from
/// 0 to 1 ([`UNDER_OVER`]); the water's gust on each limb now, and the dice
/// the gusts are thrown with; and how each limb's two bones are turned from
/// how the model rests them, in the body's space, for whoever draws them
/// ([`Limp::turns`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Limp {
    stage: Stage,
    trunk: Trunk,
    at: [[Vec3; 2]; 4],
    going: [[Vec3; 2]; 4],
    goes: Vec3,
    taken: Vec3,
    spins: Vec3,
    quickens: Vec3,
    under: f32,
    gusts: [Vec3; 4],
    dice: u32,
    turns: [[Quat; 2]; 4],
}

impl Limp {
    /// Limbs not yet begun, their gusts thrown from `dice`.
    pub(super) fn new(dice: u32) -> Self {
        Self {
            stage: Stage::Unbegun,
            trunk: Trunk { at: Vec3::ZERO, turn: Quat::IDENTITY },
            at: [[Vec3::ZERO; 2]; 4],
            going: [[Vec3::ZERO; 2]; 4],
            goes: Vec3::ZERO,
            taken: Vec3::ZERO,
            spins: Vec3::ZERO,
            quickens: Vec3::ZERO,
            under: 0.0,
            gusts: [Vec3::ZERO; 4],
            dice: dice | 1,
            turns: [[Quat::IDENTITY; 2]; 4],
        }
    }

    /// How a limb's bone is turned from how the model rests it, in the
    /// body's space: its upper bone, and its lower on top of that
    /// (`crate::WalkBone::turned`). Nothing until the limbs have begun.
    pub(super) fn turns(&self, kind: WalkBoneKind) -> Option<Quat> {
        let (limb, lower) = match kind {
            WalkBoneKind::ArmL => (0, 0),
            WalkBoneKind::ArmR => (1, 0),
            WalkBoneKind::ThighL => (2, 0),
            WalkBoneKind::ThighR => (3, 0),
            WalkBoneKind::ShinL => (2, 1),
            WalkBoneKind::ShinR => (3, 1),
        };
        (self.stage != Stage::Unbegun).then_some(self.turns[limb][lower])
    }

    /// Where each limb's middle joint and its end are, in the world.
    #[cfg(test)]
    pub(super) fn points(&self) -> [[Vec3; 2]; 4] {
        self.at.map(|limb| limb.map(|point| self.trunk.out(point)))
    }

    /// How an arm's forearm is turned on top of its upper arm ([`Fore`]).
    pub(super) fn fore(&self, arm: usize) -> Quat {
        if self.stage == Stage::Unbegun { Quat::IDENTITY } else { self.turns[arm.min(1)][1] }
    }

    /// `dt` seconds on: the limbs of a body with these `bones`, whose trunk
    /// is at `now`, over `ground`, and which holds them as it stood as far
    /// as `held`, from 0, limp, to 1 ([`HOLDS`]). Begun as they hang with
    /// the body standing; and a body put somewhere else has them as they
    /// hung, still.
    pub(super) fn step(&mut self, bones: &Skeleton, now: Trunk, ground: &Ground, held: f32, dt: f32) {
        let leapt = now.at.distance(self.trunk.at) > LEAPT + LEAPT_A_SECOND * dt.max(0.0);
        if self.stage == Stage::Unbegun || leapt {
            if self.stage == Stage::Unbegun {
                for (index, limb) in bones.limbs.iter().enumerate() {
                    self.at[index] = limb.stood;
                }
            }
            self.going = [[Vec3::ZERO; 2]; 4];
            (self.goes, self.taken, self.spins, self.quickens) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
            self.stage = Stage::Placed;
            self.trunk = now;
            self.under = ground.holds_up(now.out(HUB));
            self.turn(bones, None);
            return;
        }
        if dt <= 0.0 {
            return;
        }
        let was = self.trunk;
        // How the body went this frame: its middle, in the world, and its
        // turning, in its own space (the short way round).
        let goes = (now.out(HUB) - was.out(HUB)) / dt;
        let turned = was.turn.inverse() * now.turn;
        let spins = (if turned.w < 0.0 { -turned } else { turned }).to_scaled_axis() / dt;
        let spins = spins.clamp_length_max(MOST_SPUN);
        if self.stage == Stage::Placed {
            // Going as the body goes, from the first.
            (self.goes, self.spins) = (goes, spins);
            self.stage = Stage::Going;
        }
        // How it is carried and how it turns, evened out; and how far the
        // body is lying on something.
        let evens = 1.0 - (-dt / TAKEN_OVER).exp();
        self.taken += ((goes - self.goes) / dt - self.taken) * evens;
        self.goes = goes;
        let evened = self.spins + (spins - self.spins) * evens;
        self.quickens = (evened - self.spins) / dt;
        self.spins = evened;
        self.under += (ground.holds_up(now.out(HUB)) - self.under) * (1.0 - (-dt / UNDER_OVER).exp());
        let steps = (dt * STEPS_A_SECOND).ceil().clamp(1.0, MOST_STEPS);
        let h = dt / steps;
        for step in 1..=steps as u32 {
            let trunk = was.toward(&now, step as f32 / steps);
            self.blow(h);
            for (index, limb) in bones.limbs.iter().enumerate() {
                self.swing(index, limb, &trunk, ground, held, h);
            }
        }
        self.trunk = now;
        self.turn(bones, Some(dt));
    }

    /// The water's gusts `h` seconds on: each limb's its own, coming and
    /// going over [`GUST_SECS`], about as strong as 1 either way.
    fn blow(&mut self, h: f32) {
        let (keep, more) = (1.0 - h / GUST_SECS, (2.0 * h / GUST_SECS).sqrt());
        for index in 0..4 {
            let thrown = Vec3::new(toss(&mut self.dice), toss(&mut self.dice), toss(&mut self.dice));
            self.gusts[index] = self.gusts[index] * keep.max(0.0) + thrown * more;
        }
    }

    /// One limb `h` seconds on, in its body's own space, the body's trunk
    /// at `trunk` in the world: each of its two points by what pulls it
    /// there, and then the limb put right, each bone its length, its joints
    /// turned no further than they turn, out of the body and off the floor.
    fn swing(&mut self, index: usize, limb: &Limb, trunk: &Trunk, ground: &Ground, held: f32, h: f32) {
        let kind = usize::from(limb.leg);
        let thick = THICK[kind];
        let light = if limb.leg { LEG_WEIGHS } else { 1.0 };
        let held = held.clamp(0.0, 1.0);
        let (tone, stiff) = (TONE[kind] + (HOLDS - TONE[kind]) * held, JOINT[kind] + (HELD_JOINT - JOINT[kind]) * held);
        let was = self.at[index];
        let mut going = self.going[index];
        let inverse = trunk.turn.inverse();
        let up = inverse * Vec3::Y;
        // What a limb feels in its body's frame: its weight, and its body
        // being carried, as far as it feels that; and the body's turning.
        let weight = inverse * (Vec3::NEG_Y * WEIGHS - (self.taken * FELT).clamp_length_max(MOST_TAKEN));
        let (spins, quickens) = (self.spins * SLOWED, self.quickens * FELT);
        let keeps = (-stiff * h).exp();
        for joint in 0..2 {
            let here = was[joint];
            let out = here - HUB;
            // Where it is in the world, and how fast it goes there.
            let place = trunk.out(here);
            let speed = self.goes + trunk.turn * (self.spins.cross(out) + going[joint]);
            let water = ground.water(place, ground.floor(place));
            if let Water::Deep { under } = water {
                going[joint] -= inverse * (speed * (1.0 - (-POND_DRAG * under * h).exp()));
            }
            let gust = self.gusts[index] * if joint == 0 { 0.5 } else { 1.0 };
            // Left behind as the body's turning quickens, and thrown out
            // from what it turns about.
            let thrown = -quickens.cross(out) - spins.cross(spins.cross(out));
            let pull = weight + thrown + (limb.stood[joint] - here) * tone + inverse * wash(water, speed, gust, light);
            going[joint] += pull * h;
            // Going on as it went while the body turns under it.
            going[joint] = Quat::from_scaled_axis(spins * (-2.0 * h)) * going[joint];
            // A shoulder's or a hip's friction: toward going as the body
            // does.
            going[joint] *= keeps;
        }
        // An elbow's or a knee's: the lower bone toward turning as the
        // upper does.
        let (upper, lower) = (was[0] - limb.root, was[1] - was[0]);
        let turning = |bone: Vec3, goes: Vec3| bone.cross(goes) / bone.length_squared().max(1e-6);
        let bending = turning(lower, going[1] - going[0]) - turning(upper, going[0]);
        going[1] -= bending.cross(lower) * (1.0 - (-HINGE[kind] * h).exp());
        let free = [was[0] + going[0] * h, was[1] + going[1] * h];
        let lies = lying_on(up, self.under);
        let [mut joint, mut tip] = free;
        for _ in 0..ROUNDS {
            // Each bone its length: the upper from its root, and the lower
            // given by both its ends.
            joint = limb.root + (joint - limb.root).normalize_or(limb.rest[0]) * limb.long[0];
            let gap = tip - joint;
            let far = gap.length();
            if far > 1e-6 {
                let fix = gap * ((far - limb.long[1]) / far);
                joint += fix * MID_GIVES;
                tip -= fix * (1.0 - MID_GIVES);
            }
            // The joints.
            let upper = (joint - limb.root).normalize_or(limb.rest[0]);
            let lower = (tip - joint).normalize_or(upper);
            let (upper, lower) = if limb.leg { leg(upper, lower, limb) } else { (upper, bent(lower, upper, Vec3::NEG_Z)) };
            joint = limb.root + upper * limb.long[0];
            tip = joint + lower * limb.long[1];
            if limb.leg {
                // The legs do not cross.
                joint.x = limb.side * (limb.side * joint.x).max(APART);
                tip.x = limb.side * (limb.side * tip.x).max(APART);
            } else {
                // Nor an arm go through the trunk or the head: its joint,
                // its hand, and the middle of its forearm.
                joint = clear(joint, thick[0], limb.side, up, lies);
                tip = clear(tip, thick[1], limb.side, up, lies);
                let middle = (joint + tip) * 0.5;
                let push = clear(middle, thick[1], limb.side, up, lies) - middle;
                joint += push;
                tip += push;
            }
            // The walls and the floor, where they are in the world.
            for (point, wide) in [(&mut joint, thick[0]), (&mut tip, thick[1])] {
                let place = trunk.out(*point);
                let put = ground.over(place, wide);
                if put != place {
                    *point = trunk.inside(put);
                }
            }
        }
        // Put right, and going no faster for it than `MOST_KICK`.
        self.at[index] = [joint, tip];
        self.going[index] = [going[0] + ((joint - free[0]) / h).clamp_length_max(MOST_KICK), going[1] + ((tip - free[1]) / h).clamp_length_max(MOST_KICK)];
    }

    /// Works out how each limb's bones are turned, from where its points
    /// are: the upper bone from how it rests to the way its middle joint
    /// is, and the lower from how it rests under the upper to the way its
    /// end is; each carried on from how it was turned `dt` seconds ago
    /// ([`carried`]), or with no time gone by, turned the least way.
    fn turn(&mut self, bones: &Skeleton, dt: Option<f32>) {
        for (index, limb) in bones.limbs.iter().enumerate() {
            let [mid, end] = self.at[index];
            let [was_first, was_second] = self.turns[index];
            let upper = (mid - limb.root).normalize_or(limb.rest[0]);
            let lower = (end - mid).normalize_or(upper);
            let first = carried(dt.map(|dt| (was_first, dt)), limb.rest[0], upper);
            let second = carried(dt.map(|dt| (was_second, dt)), limb.rest[1], (first.inverse() * lower).normalize_or(limb.rest[1]));
            self.turns[index] = [first, second];
        }
    }
}

/// How fast a bone twisted about its own length comes untwisted, to the
/// least turn that points it the way it points: this share of the twist a
/// second ([`carried`]).
const UNTWISTS: f32 = 3.0;
/// Pointing nearer than this to straight away from how it rests (as
/// `(1 + cos) / 2` of the angle between the two: about half a radian), a
/// bone is untwisted less, and not at all pointing right away, where the
/// least turn is any turn.
const UNTWISTS_PAST: f32 = 0.06;

/// How a bone that rests pointing `rest` is turned to point `way`: carried
/// on from how it `was` turned so many seconds ago, by the least turn from
/// the way it pointed then, and from there untwisted toward the least turn
/// from its rest ([`UNTWISTS`]); with no `was`, that least turn.
///
/// **Never the least turn from its rest by itself, frame after frame**: a
/// point has no twist about a bone's length, and the least turn's swings
/// right round as a bone passes straight away from how it rests, which for
/// an arm is up over the head and a little across it, where arms trail on
/// a slide. The arm spun about its own length there, a half turn in a
/// frame.
fn carried(was: Option<(Quat, f32)>, rest: Vec3, way: Vec3) -> Quat {
    use std::f32::consts::{PI, TAU};
    let least = Quat::from_rotation_arc(rest, way);
    let Some((was, dt)) = was else {
        return least;
    };
    let on = (Quat::from_rotation_arc((was * rest).normalize_or(rest), way) * was).normalize();
    // Its twist over the least turn: a turn about `rest`.
    let twist = least.inverse() * on;
    let twisted = 2.0 * twist.xyz().dot(rest).atan2(twist.w);
    let twisted = if twisted > PI {
        twisted - TAU
    } else if twisted < -PI {
        twisted + TAU
    } else {
        twisted
    };
    let near = ((1.0 + way.dot(rest)) / 2.0 / UNTWISTS_PAST).clamp(0.0, 1.0);
    let near = near * near * (3.0 - 2.0 * near);
    let left = twisted * (-UNTWISTS * near * dt.max(0.0)).exp();
    (least * Quat::from_axis_angle(rest, left)).normalize()
}

/// What the water a point of a limb is in, and the air, do to it going at
/// `going`, in m/s²: in a slide's film, dragged toward the water's speed
/// ([`GRIP`], [`MOST_GRIP`]) and buffeted by `gust` ([`ROUGH`]); in the
/// pond, held up ([`held_up`]); and slowed by the air out of the pond
/// ([`AIR`]). All of it by `light`, which is how much of it a limb as
/// heavy as this one feels ([`LEG_WEIGHS`]).
fn wash(water: Water, going: Vec3, gust: Vec3, light: f32) -> Vec3 {
    let air = going * (-going.length() * AIR * light);
    match water {
        Water::Film { wet, runs } => {
            let past = runs - going;
            let rough = (past.length() / ROUGH_AT).min(1.0);
            ((past * GRIP).clamp_length_max(MOST_GRIP) + gust * (ROUGH * rough)) * (wet * light) + air
        }
        Water::Deep { under } => Vec3::Y * (WEIGHS * held_up(AFLOAT) * under),
        Water::None => air,
    }
}

/// A number about as likely to be anywhere from -1.7 to 1.7 as a bell has
/// it, 1 either way on average, from `dice`, which it moves on.
pub(super) fn toss(dice: &mut u32) -> f32 {
    let mut roll = || {
        *dice ^= *dice << 13;
        *dice ^= *dice >> 17;
        *dice ^= *dice << 5;
        (*dice >> 8) as f32 / 16_777_216.0
    };
    (roll() + roll() + roll() - 1.5) * 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The trunk of a body lying flat on its back with its middle at
    /// `middle`, as `laid` would have it: its feet toward -Z, and turned
    /// `yaw` from that.
    fn lying(middle: Vec3, yaw: f32) -> Trunk {
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        Trunk { at: middle - turn * (Vec3::Y * 0.82), turn }
    }

    fn settle(limp: &mut Limp, bones: &Skeleton, trunk: Trunk, ground: &Ground, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            limp.step(bones, trunk, ground, 0.0, 1.0 / 60.0);
        }
    }

    /// Where each point of each limb is, in the body's space.
    fn points(limp: &Limp, _trunk: &Trunk) -> [[Vec3; 2]; 4] {
        limp.at
    }

    #[test]
    fn the_character_s_limbs_are_as_long_as_its_model_has_them() {
        let bones = Skeleton::of_the_character();
        for (index, limb) in bones.limbs.iter().enumerate() {
            let whole = limb.long[0] + limb.long[1];
            if limb.leg {
                assert!((0.55..0.66).contains(&whole), "{index}: {whole}");
            } else {
                assert!((0.36..0.44).contains(&whole), "{index}: {whole}");
            }
            assert!(limb.rest.iter().all(|way| way.is_normalized()) && limb.side == if index % 2 == 0 { -1.0 } else { 1.0 });
            // Standing, a limb hangs down from its root, the arms a little
            // out; and nowhere in the trunk or the head.
            for (joint, point) in limb.stood.iter().enumerate() {
                assert!(point.y < limb.root.y && (point.x * limb.side) >= limb.root.x * limb.side - 0.02, "{index}: {point}");
                if !limb.leg {
                    assert!(clear(*point, THICK[0][joint], limb.side, Vec3::Y, 0.0).distance(*point) < 0.02, "{index} {joint}: {point}");
                }
            }
        }
    }

    /// Left alone, lying on level ground, every limb comes to lie on it:
    /// none through it, none through the body, each bone its length, and
    /// still.
    #[test]
    fn left_alone_the_limbs_come_to_lie_on_the_floor_and_through_nothing() {
        let bones = Skeleton::of_the_character();
        for front in [false, true] {
            let mut trunk = lying(Vec3::new(3.0, 5.2, -7.0), 0.4);
            if front {
                // Over onto its front, about its own length.
                let about = trunk.out(Vec3::Y * 0.82);
                let over = Quat::from_axis_angle(trunk.turn * Vec3::Y, std::f32::consts::PI);
                trunk = Trunk { at: about + over * (trunk.at - about), turn: over * trunk.turn };
            }
            let ground = Ground::Off { floor: 5.0 };
            let mut limp = Limp::new(7);
            settle(&mut limp, &bones, trunk, &ground, 4.0);
            for (index, limb) in bones.limbs.iter().enumerate() {
                let thick = THICK[usize::from(limb.leg)];
                let [mid, end] = limp.points()[index];
                assert!(mid.y >= 5.0 + thick[0] - 1e-3 && end.y >= 5.0 + thick[1] - 1e-3, "{front} {index}: {mid} {end}");
                let root = trunk.out(limb.root);
                assert!((mid.distance(root) - limb.long[0]).abs() < 0.01 && (end.distance(mid) - limb.long[1]).abs() < 0.02, "{front} {index}");
                assert!(limp.going[index].iter().all(|going| going.length() < 0.3), "{front} {index}: {:?}", limp.going[index]);
                // Its end has come down to the floor, or all but.
                assert!(end.y < 5.0 + thick[1] + 0.08, "{front} {index}: {end}");
                let [joint, tip] = points(&limp, &trunk)[index];
                if limb.leg {
                    assert!(joint.x * limb.side >= APART - 1e-3 && tip.x * limb.side >= APART - 1e-3);
                    // The feet toward where the feet are: no leg folded up.
                    assert!(tip.y < 0.25, "{front} {index}: {tip}");
                } else {
                    assert!(clear(tip, thick[1], limb.side, trunk.turn.inverse() * Vec3::Y, 1.0).distance(tip) < 0.02, "{front} {index}: {tip}");
                }
                for bone in 0..2 {
                    assert!(limp.turns[index][bone].is_normalized());
                }
            }
        }
    }

    /// Its body lying sunk on the pond's floor (Hajun, 2026-12-18: "dont
    /// make it float up. just stay sunk until animation end"), no limb
    /// floats up off it: from as they hang with the body standing, none
    /// goes higher than it began, but for what room the floor and the body
    /// take, and each comes down to lie on the pond's floor, under water.
    #[test]
    fn sunk_in_the_pond_no_limb_floats_up_and_each_comes_to_lie_on_its_floor() {
        let bones = Skeleton::of_the_character();
        let floor = -0.5;
        let ground = Ground::Off { floor };
        for front in [false, true] {
            let mut trunk = lying(Vec3::new(3.0, floor + 0.2, -7.0), 0.4);
            if front {
                // Over onto its front, about its own length.
                let about = trunk.out(Vec3::Y * 0.82);
                let over = Quat::from_axis_angle(trunk.turn * Vec3::Y, std::f32::consts::PI);
                trunk = Trunk { at: about + over * (trunk.at - about), turn: over * trunk.turn };
            }
            let mut limp = Limp::new(11);
            limp.step(&bones, trunk, &ground, 0.0, 1.0 / 60.0);
            let began = limp.points();
            let mut rose: f32 = 0.0;
            for _ in 0..4 * 60 {
                limp.step(&bones, trunk, &ground, 0.0, 1.0 / 60.0);
                for (index, limb) in limp.points().iter().enumerate() {
                    for joint in 0..2 {
                        assert!(limb[joint].y < POND - UNDER_BY, "{front} {index} {joint}: {}", limb[joint]);
                        // Kept off the floor, a limb that began in it.
                        let from = began[index][joint].y.max(floor + THICK[usize::from(bones.limbs[index].leg)][joint]);
                        rose = rose.max(limb[joint].y - from);
                    }
                }
            }
            assert!(rose < 0.06, "{front}: a limb rose {rose} m");
            for (index, limb) in bones.limbs.iter().enumerate() {
                let thick = THICK[usize::from(limb.leg)];
                let [_, end] = limp.points()[index];
                assert!(end.y < floor + thick[1] + 0.08, "{front} {index}: {end}");
                assert!(limp.going[index].iter().all(|going| going.length() < 0.3), "{front} {index}: {:?}", limp.going[index]);
            }
        }
    }

    /// The turns say what the points say: the upper bone turned from its
    /// rest lies the way its joint is, and the lower, turned on top of it,
    /// the way its end is.
    #[test]
    fn the_turns_lay_each_bone_where_its_points_are() {
        let bones = Skeleton::of_the_character();
        let trunk = lying(Vec3::new(0.0, 0.3, 0.0), 0.0);
        let mut limp = Limp::new(3);
        assert_eq!(limp.turns(WalkBoneKind::ArmL), None);
        settle(&mut limp, &bones, trunk, &Ground::Off { floor: 0.0 }, 1.5);
        for (index, limb) in bones.limbs.iter().enumerate() {
            let [joint, tip] = points(&limp, &trunk)[index];
            let [first, second] = limp.turns[index];
            let upper = first * limb.rest[0];
            let lower = first * second * limb.rest[1];
            assert!(upper.distance((joint - limb.root).normalize()) < 1e-3, "{index}");
            assert!(lower.distance((tip - joint).normalize()) < 1e-3, "{index}");
        }
        assert_eq!(limp.turns(WalkBoneKind::ShinR), Some(limp.turns[3][1]));
        assert_eq!(limp.fore(1), limp.turns[1][1]);
    }

    /// Nothing is said of what a curve does to a limb: carried round one,
    /// the limbs go on as they went, and so lie out to the outside of it;
    /// carried straight, they do not.
    /// A bone swung past straight away from how it rests is turned no
    /// faster than it swings, where the least turn from its rest spins it
    /// right round about its own length in a few frames; it always points
    /// where its points are; and twisted, it comes untwisted left alone.
    #[test]
    fn a_bone_is_carried_past_straight_away_from_its_rest_with_no_spin_about_its_length() {
        let rest = Vec3::new(0.45, -0.87, 0.2).normalize();
        let (aside, other) = rest.any_orthonormal_pair();
        let dt = 1.0 / 60.0;
        // Swung along a great circle that passes two hundredths of a radian
        // by the point straight away from its rest, at 3 rad/s.
        let way = |secs: f32| {
            let along = -1.0 + 3.0 * secs;
            ((-rest) * along.cos() + aside * along.sin() + other * 0.02).normalize()
        };
        let turned = |from: Quat, to: Quat| {
            let between = to * from.inverse();
            2.0 * between.xyz().length().atan2(between.w.abs())
        };
        let (mut least_most, mut carried_most) = (0.0_f32, 0.0_f32);
        let mut turn = carried(None, rest, way(0.0));
        let mut least = turn;
        for frame in 1..=40 {
            let now = way(frame as f32 * dt);
            let next = carried(Some((turn, dt)), rest, now);
            let next_least = carried(None, rest, now);
            assert!((next * rest).distance(now) < 1e-4, "points {:?}, not {now:?}", next * rest);
            carried_most = carried_most.max(turned(turn, next));
            least_most = least_most.max(turned(least, next_least));
            (turn, least) = (next, next_least);
        }
        // Three radians a second is a twentieth of a radian a frame.
        assert!(least_most > 1.0, "the least turn spun it {least_most} in a frame");
        assert!(carried_most < 0.12, "carried, it turned {carried_most} in a frame");
        // Twisted two radians about its length and held well clear of
        // straight away, it untwists: a hundredth left after two seconds.
        let held = way(40.0 * dt);
        let twist = |turn: Quat| turned(carried(None, rest, held), turn);
        turn = carried(None, rest, held) * Quat::from_axis_angle(rest, 2.0);
        assert!((twist(turn) - 2.0).abs() < 1e-3, "{}", twist(turn));
        for _ in 0..120 {
            turn = carried(Some((turn, dt)), rest, held);
        }
        assert!(twist(turn) < 0.02, "{} left after two seconds", twist(turn));
        assert!((turn * rest).distance(held) < 1e-4);
        // And pointing right away from its rest, it is left as it is.
        let away = carried(None, rest, -rest) * Quat::from_axis_angle(rest, 2.0);
        let left = carried(Some((away, 1.0)), rest, -rest);
        assert!(turned(away, left) < 1e-3, "{}", turned(away, left));
    }

    #[test]
    fn carried_round_a_curve_the_limbs_swing_to_its_outside() {
        let bones = Skeleton::of_the_character();
        let out_at = |radius: Option<f32>| {
            let mut limp = Limp::new(11);
            let ground = Ground::AIR;
            let speed = 12.0_f32;
            let mut outward = 0.0;
            for step in 0..90 {
                let secs = step as f32 / 60.0;
                // Feet first along -Z, and on round to the left (toward -X)
                // on a circle whose middle is `radius` to the left.
                let (at, yaw) = match radius {
                    Some(radius) => {
                        let round = speed * secs / radius;
                        (Vec3::new(-radius + radius * round.cos(), 3.0, -radius * round.sin()), round)
                    }
                    None => (Vec3::new(0.0, 3.0, -speed * secs), 0.0),
                };
                let trunk = lying(at, yaw);
                limp.step(&bones, trunk, &ground, 0.0, 1.0 / 60.0);
                // How far to the body's own left its hands and feet are:
                // the body's -x, which is the outside's opposite here.
                outward = -points(&limp, &trunk).iter().map(|limb| limb[1].x).sum::<f32>() / 4.0;
            }
            outward
        };
        let (straight, curved) = (out_at(None), out_at(Some(6.0)));
        assert!(straight.abs() < 0.03, "{straight}");
        // Round to the left, they are thrown to the right: less to the left.
        assert!(curved < straight - 0.08, "{curved} against {straight}");
    }

    /// Dropped with its body, a limb neither lags nor leads; and the body
    /// stopped short under it, the limbs go on down.
    #[test]
    fn falling_the_limbs_fall_with_the_body_and_go_on_when_it_stops() {
        let bones = Skeleton::of_the_character();
        let mut limp = Limp::new(5);
        let (mut high, mut falling) = (40.0_f32, 0.0_f32);
        let mut trunk = lying(Vec3::Y * high, 0.0);
        for _ in 0..40 {
            falling -= PULL / 60.0;
            high += falling / 60.0;
            trunk = lying(Vec3::Y * high, 0.0);
            limp.step(&bones, trunk, &Ground::AIR, 0.0, 1.0 / 60.0);
        }
        // In the air nothing holds a limb down against its body's fall: it
        // weighs nothing there, and hangs about where it hung, a hand's
        // breadth or two behind at the most (how its body is carried is
        // evened out, and it is that much late in knowing it falls).
        let before = points(&limp, &trunk);
        for (index, limb) in before.iter().enumerate() {
            assert!(limb[1].z < 0.2, "{index}: {}", limb[1]);
        }
        // Stopped: the hands go on down, past the body's back.
        for _ in 0..12 {
            limp.step(&bones, trunk, &Ground::AIR, 0.0, 1.0 / 60.0);
        }
        let after = points(&limp, &trunk);
        assert!(after[0][1].z > before[0][1].z + 0.1 && after[1][1].z > before[1][1].z + 0.1, "{:?} {:?}", before[0][1], after[0][1]);
    }

    /// In a trough's water a limb is dragged the way the water runs past
    /// it, no harder than a wet floor holds what slides on it: down the
    /// trough lying still in the stream, and back up it going faster than
    /// the water; less the less of it is in the water, and not at all over
    /// it. In the pond it is held up by a little less than its weight, its
    /// body kept sunk there, and by a little more with it afloat.
    #[test]
    fn the_water_drags_a_limb_the_way_it_runs_past() {
        // The trough goes toward -Z, its floor's lowest at 0.
        let ground = Ground::Trough(Mark::level_for_tests());
        let on_the_floor = Vec3::new(0.1, ground.floor(Vec3::new(0.1, 0.0, -2.0)) + 0.03, -2.0);
        let water = ground.water(on_the_floor, ground.floor(on_the_floor));
        let Water::Film { wet, runs } = water else {
            panic!("{water:?}");
        };
        assert!(wet > 0.7 && runs.z < -1.0 && runs.x.abs() < 1e-5 && runs.y.abs() < 1e-5, "{wet} {runs}");
        let still = wash(water, Vec3::ZERO, Vec3::ZERO, 1.0);
        let fast = wash(water, Vec3::NEG_Z * 14.0, Vec3::ZERO, 1.0);
        assert!(still.z < -1.0 && fast.z > 1.0, "{still} {fast}");
        assert!(still.length() <= MOST_GRIP + 1e-4 && fast.length() <= MOST_GRIP + 14.0 * 14.0 * AIR + 1e-4);
        // Going as the water goes, nothing but the air.
        assert!(wash(water, runs, Vec3::ZERO, 1.0).length() < runs.length_squared() * AIR + 1e-5);
        // A leg, the heavier, by half; and a gust only where the water
        // runs past.
        assert!((wash(water, Vec3::ZERO, Vec3::ZERO, LEG_WEIGHS) - still * LEG_WEIGHS).length() < 1e-5);
        assert!((wash(water, runs, Vec3::X, 1.0).x).abs() < 1e-5 && wash(water, Vec3::NEG_Z * 14.0, Vec3::X, 1.0).x > 0.5 * ROUGH);
        // Half out of it, half as much; over it, the air alone.
        let half = ground.water(on_the_floor + Vec3::Y * (FILM * 0.5 - 0.03), ground.floor(on_the_floor));
        assert!((wash(half, Vec3::ZERO, Vec3::ZERO, 1.0).z / still.z - 0.5 / wet).abs() < 0.02);
        let over = ground.water(on_the_floor + Vec3::Y * FILM, ground.floor(on_the_floor));
        assert_eq!(over, Water::None);
        assert_eq!(wash(over, Vec3::ZERO, Vec3::X, 1.0), Vec3::ZERO);
        // In the pond: up, by a little less than it weighs, its body kept
        // sunk there (by more than it weighs, afloat), and less at the top.
        let pond = Ground::Off { floor: -0.5 };
        let deep = wash(pond.water(Vec3::new(0.0, POND - 0.4, 0.0), -0.5), Vec3::ZERO, Vec3::X, 1.0);
        let top = wash(pond.water(Vec3::new(0.0, POND - UNDER_BY * 0.5, 0.0), -0.5), Vec3::ZERO, Vec3::X, 1.0);
        assert!((deep.y - WEIGHS * held_up(AFLOAT)).abs() < 1e-4 && deep.x == 0.0 && (top.y / deep.y - 0.5).abs() < 0.01, "{deep} {top}");
        assert!(!AFLOAT && deep.y < WEIGHS && deep.y > 0.75 * WEIGHS, "{deep}");
        assert!(held_up(true) > 1.0 && held_up(false) < 1.0);
        assert_eq!(pond.water(Vec3::new(0.0, POND + 0.01, 0.0), -0.5), Water::None);
        // And lying still in the stream, feet first, the arms are drawn out
        // down the trough, toward the feet.
        let bones = Skeleton::of_the_character();
        let mut limp = Limp::new(21);
        let trunk = lying(Vec3::new(0.0, 0.2, 0.0), 0.0);
        settle(&mut limp, &bones, trunk, &ground, 3.0);
        for arm in 0..2 {
            let down = trunk.out(bones.limbs[arm].root).z - limp.points()[arm][1].z;
            assert!(down > 0.2, "{arm}: {down}");
        }
    }

    /// A limb is pushed out of a floor the way the floor faces: straight up
    /// off level ground and a trough's middle, and up a trough's wall
    /// mostly back toward its middle, so that a limb thrown against a wall
    /// is not thrown up it.
    #[test]
    fn a_limb_is_pushed_out_of_a_floor_the_way_the_floor_faces() {
        assert_eq!(Ground::Off { floor: 2.0 }.over(Vec3::new(1.0, 1.9, 3.0), 0.05), Vec3::new(1.0, 2.05, 3.0));
        assert_eq!(Ground::Off { floor: 2.0 }.over(Vec3::new(1.0, 2.2, 3.0), 0.05), Vec3::new(1.0, 2.2, 3.0));
        assert_eq!(Ground::AIR.over(Vec3::new(1.0, -40.0, 3.0), 0.05), Vec3::new(1.0, -40.0, 3.0));
        // The trough goes toward -Z, its right is +X, its lowest at 0.
        let ground = Ground::Trough(Mark::level_for_tests());
        let low = ground.over(Vec3::new(0.0, -0.1, -1.0), 0.05);
        assert!(low.x.abs() < 1e-3 && (low.y - 0.05).abs() < 0.01 && low.z == -1.0, "{low}");
        for side in [-1.0, 1.0] {
            let x = 0.55 * side;
            let at = Vec3::new(x, ground.floor(Vec3::new(x, 0.0, 0.0)) - 0.1, 0.0);
            let out = ground.over(at, 0.0);
            // Back toward the middle, and up by less than it was under.
            assert!((out.x - at.x) * side < -0.02 && out.y > at.y + 0.02 && out.y - at.y < 0.09, "{at} to {out}");
            assert!((out.y - ground.floor(out)).abs() < 0.02, "{out} over {}", ground.floor(out));
            // Over the floor, let be.
            let clear = at + Vec3::Y * 0.2;
            assert_eq!(ground.over(clear, 0.05), clear);
        }
    }

    /// Lying down, an arm is never pressed between its body and what the
    /// body lies on: a point of it under the trunk or the head goes out to
    /// the side along the floor, to its own side from the very middle, and
    /// never down; standing, the shortest way out, as before.
    #[test]
    fn under_a_body_lying_down_an_arm_goes_out_to_the_side_and_never_down() {
        let thick = 0.035;
        let half = TRUNK_HALF + Vec2::splat(thick);
        // On its back the body's front, -Z, is up; on its front, its back.
        for up in [Vec3::NEG_Z, Vec3::Z] {
            let lies = lying_on(up, 1.0);
            assert_eq!(lies, 1.0);
            for (x, side) in [(0.05, 1.0), (-0.05, -1.0), (0.0, 1.0), (0.0, -1.0), (0.1, -1.0)] {
                let under = Vec3::new(x, 0.85, -0.15 * up.z);
                let out = clear(under, thick, side, up, lies);
                let to = if x == 0.0 { side } else { f32::signum(x) };
                assert!((out.x - to * half.x).abs() < 1e-4 && out.y == under.y && (out.z - under.z).abs() < 1e-5, "{up}: {under} to {out}");
                // In the air, or half way to lying on something: nothing
                // under it but the trunk itself, and half way between.
                assert_eq!(clear(under, thick, side, up, 0.0), under);
                assert!((clear(under, thick, side, up, 0.5).x - (under.x + out.x) * 0.5).abs() < 1e-4);
            }
            // Beside the body, and over it, let be or pushed up off it.
            let beside = Vec3::new(0.2, 0.85, -0.15 * up.z);
            assert_eq!(clear(beside, thick, 1.0, up, lies), beside);
            let on_it = clear(Vec3::new(0.03, 0.85, 0.02 * up.z), thick, 1.0, up, lies);
            assert!(on_it.z * up.z > 0.05 && ((on_it.xz() / half).length() - 1.0).abs() < 1e-4, "{on_it}");
            // Under the head: out from under it, as high as it was.
            let by_the_head = HEAD + Vec3::new(0.1, 0.05, -0.2 * up.z);
            let out = clear(by_the_head, thick, 1.0, up, lies);
            assert!((out.z - by_the_head.z).abs() < 1e-5 && (out - HEAD).with_z(0.0).length() > HEAD_RADIUS + thick - 1e-4, "{out}");
        }
        // On its side, its right side up: the arm under it goes out before
        // it or behind it, whichever is the nearer.
        for z in [-0.03, 0.03] {
            let out = clear(Vec3::new(-0.05, 0.85, z), thick, -1.0, Vec3::X, 1.0);
            assert!(out.x == -0.05 && (out.z - z.signum() * half.y).abs() < 1e-4, "{out}");
        }
        // Standing, and falling through the air: the shortest way out.
        assert_eq!(lying_on(Vec3::Y, 1.0), 0.0);
        assert_eq!(lying_on(Vec3::NEG_Z, 0.0), 0.0);
        assert!(lying_on(Vec3::new(0.0, 0.8, -0.6), 1.0) == 1.0 && lying_on(Vec3::new(0.0, 0.92, -0.4), 1.0) > 0.0);
        let stood = clear(Vec3::new(0.05, 0.85, 0.06), thick, 1.0, Vec3::Y, 0.0);
        assert!(stood.z > 0.06 && stood.x > 0.05 && ((stood.xz() / half).length() - 1.0).abs() < 1e-4, "{stood}");
        // The trunk's ends are rounded off: something on the body's middle
        // line is pushed less and less beyond where it is measured to, and
        // not at all a little way past.
        let pushed = |y: f32| clear(Vec3::new(0.0, y, 0.0), thick, 1.0, Vec3::Y, 0.0).x;
        assert!((pushed(TRUNK_FROM) - half.x).abs() < 1e-4 && pushed(TRUNK_FROM - ROUNDED * 0.5) < half.x * 0.9);
        assert!(pushed(TRUNK_FROM - ROUNDED * 0.5) > half.x * 0.5 && pushed(TRUNK_FROM - ROUNDED - 0.01) == 0.0);
    }

    #[test]
    fn a_hip_and_a_knee_turn_no_further_than_they_do() {
        let bones = Skeleton::of_the_character();
        for limb in &bones.limbs[2..] {
            // As it hangs, a thigh is let be.
            assert!(hip(limb.rest[0], limb).distance(limb.rest[0]) < 1e-5);
            // Straight back, up behind the body, it is brought down.
            let back = hip(Vec3::Z, limb);
            assert!(back.angle_between(limb.rest[0]) < HIP_BACK + 0.01 && back.z > 0.3, "{back}");
            // Forward it goes most of the way up.
            assert!(hip(Vec3::NEG_Z, limb).distance(Vec3::NEG_Z) < 1e-4);
            // Across the other leg, hardly; out to its own side, further.
            let (across, aside) = (hip(Vec3::X * -limb.side, limb), hip(Vec3::X * limb.side, limb));
            assert!(across.angle_between(limb.rest[0]) < HIP_IN + 0.01 && aside.angle_between(limb.rest[0]) > HIP_OUT - 0.01);
            // A knee: straight is let be, back is bent to; forward is not,
            // and the leg is straight toward where its foot is instead.
            let thigh = limb.rest[0];
            let knee = |shin: Vec3| leg(thigh, shin, limb);
            assert!(knee(thigh).1.distance(thigh) < 1e-5);
            let behind = (thigh + (Vec3::Z - thigh * Vec3::Z.dot(thigh)).normalize()).normalize();
            assert!(knee(behind).0.distance(thigh) < 1e-5 && knee(behind).1.distance(behind) < 1e-4, "{:?}", knee(behind));
            let before = (thigh + Vec3::NEG_Z).normalize();
            let (straight, shin) = knee(before);
            assert!(straight.distance(shin) < 1e-5 && straight.z < thigh.z - 0.1 && straight.z > before.z, "{straight} {shin}");
            // To the side of straight, not at all: a knee is a hinge, and
            // the whole leg goes that way at its hip, as far as a hip
            // goes; no way of lying jumps as the knee comes straight.
            for to in [-0.6, 0.6] {
                let (turned, shin) = knee((thigh + Vec3::X * to).normalize());
                assert!(shin.angle_between(turned) < 0.02, "{turned} {shin}");
                assert!((turned.x - thigh.x) * to > 0.05, "{thigh} to {turned}");
            }
            let back = (Vec3::Z - thigh * Vec3::Z.dot(thigh)).normalize();
            for sideways in [-0.2, 0.15] {
                let lies = |bends: f32| knee((thigh + back * bends + Vec3::X * sideways).normalize());
                let (one, two) = (lies(-1e-4), lies(1e-4));
                assert!(one.0.distance(two.0) < 2e-3 && one.1.distance(two.1) < 2e-3, "{one:?} {two:?}");
            }
            // And no further than a knee bends.
            assert!(knee(-thigh).1.dot(thigh) >= MOST_BENT - 1e-4);
        }
    }

    #[test]
    fn a_body_put_somewhere_else_takes_its_limbs_with_it_as_they_hung() {
        let bones = Skeleton::of_the_character();
        let trunk = lying(Vec3::new(0.0, 0.3, 0.0), 0.0);
        let ground = Ground::Off { floor: 0.0 };
        let mut limp = Limp::new(9);
        settle(&mut limp, &bones, trunk, &ground, 2.0);
        let hung = points(&limp, &trunk);
        let there = Trunk { at: trunk.at + Vec3::new(40.0, 0.0, 12.0), turn: Quat::from_rotation_y(1.0) * trunk.turn };
        limp.step(&bones, there, &Ground::Off { floor: 0.0 }, 0.0, 1.0 / 60.0);
        let now = points(&limp, &there);
        for index in 0..4 {
            assert!(now[index][0].distance(hung[index][0]) < 1e-3 && now[index][1].distance(hung[index][1]) < 1e-3);
            assert!(limp.going[index].iter().all(|going| *going == Vec3::ZERO));
        }
    }

    /// A limb's turning with its body is taken as slow as its weight is
    /// light: the root of Earth's share of the game's pull.
    #[test]
    fn a_body_s_turning_is_slowed_by_the_root_of_what_its_limbs_feel() {
        assert!((SLOWED * SLOWED - FELT).abs() < 0.003, "{} squared is not {FELT}", SLOWED);
        assert!((FELT * PULL - WEIGHS).abs() < 1e-4);
    }

    #[test]
    fn a_toss_is_about_one_either_way() {
        let mut dice = 12_345;
        let tosses: Vec<f32> = (0..4000).map(|_| toss(&mut dice)).collect();
        let mean = tosses.iter().sum::<f32>() / tosses.len() as f32;
        let spread = (tosses.iter().map(|toss| toss * toss).sum::<f32>() / tosses.len() as f32).sqrt();
        assert!(mean.abs() < 0.08 && (spread - 1.0).abs() < 0.08, "{mean} {spread}");
        assert!(tosses.iter().all(|toss| toss.abs() <= 3.0));
    }
}
