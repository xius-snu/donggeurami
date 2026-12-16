//! The town's water slides (since 2026-12-16; Hajun: "make the waterslides
//! actually work with minimal compute resource grabbing water effect. look
//! at how waterpark simulator game does it. so u press a proximity button
//! when ur near the start of the waterslide, and then ur character is like a
//! ragdoll physics and it goes down the water slide, until it reaches the
//! bottom, and then u can control ur character agian.").
//!
//! Hajun's second town, `roundtownmapv2.glb` (`island::TOWN_V2`), has three
//! in its pond where the fountain stood: each an open trough, a material
//! called `waterslide` and something after it in Blender, from a platform of
//! its own (`waterslideplatform`, a disc 8 m across) 11, 21 and 31 m up,
//! round and down into the pond, with small pads of the platforms' material
//! to jump up from one to the next (the highest's trough sunk a metre, its
//! walls' tops level with its platform). Nothing of where they go is kept by
//! hand. As the town spawns, each trough is followed down from its
//! platform's rim, a quarter of a metre at a time, along the middle between
//! its two walls, to where it ends ([`trace`]); and the ride down it is
//! worked out once, the same on every device ([`Slide`]): how fast a rider
//! goes at each point, as a body sliding down a wet slope would, with a
//! little friction and a little drag, and half as fast again, the water
//! carrying them (since 2026-12-17, Hajun's: [`FASTER`]); how far up the
//! outer wall each curve carries them at that speed, and lying on the
//! trough's own floor there, how they are tipped.
//!
//! Standing anywhere on a trough, you are swept down it from there at once
//! (since 2026-12-17, Hajun's: "the slide tubes shouldnt be able to be
//! climbed", [`SWEPT`], [`sweep`]): you step off a platform into its chute's
//! mouth to ride it from the top, and nothing of a trough can be climbed,
//! the pads the only way up. Until then a bubble hung over the mouth to tap
//! (`bubble::Says::Slide`), off since ([`OFFERED`]). Then you are on your
//! back and carried down (`crate::Carried`, your stick and your jump deaf
//! meanwhile, `crate::Frozen`), the camera coming round
//! behind you as it does behind your car (`crate::ride_the_car`), and shot
//! out of the end into the pond at the speed you came down at, to fall and
//! land as a knocked body does; and once down, you lie there a moment
//! (since 2026-12-17, Hajun's: [`LIES_AFTER`]) and are yours again. Like a
//! ragdoll, cheaply (mine): no physics but a few numbers a rider. The body
//! is laid along the chute and up its wall, and its limbs swing on springs
//! of their own, thrown out by the curves and jolted as the slope changes
//! ([`Lying`]).
//!
//! The water is one sheet down each trough, laid over its floor and drawn by
//! the fountain's running water (`fountain::FlowingWater`): see-through,
//! with white streaks running down it, moved by the frame's time alone, so
//! that nothing of it is worked out or sent from one frame to the next: a
//! texture scrolled along the chute, as most games' slides are watered (of
//! how Waterpark Simulator's are, nothing is written that I found). One to
//! two thousand triangles a slide.
//!
//! Online, the server is told which slide you ride (`Ask::Slide`), and tells
//! everyone in your channel whose app asked (`Ask::Slides`, `Tell::Sliding`),
//! for theirs to draw you lying in it, and lying flat once you are off its
//! end, until you get up (since 2026-12-17: until then they saw you get up
//! as you left its end); where you are comes as anyone's does.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use bevy::asset::RenderAssetUsages;
use bevy::gltf::GltfMaterialName;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use bevy_replicon::prelude::Remote;
use roundtown_net::{Ask, Member, Tell};

use crate::bubble::{self, Bubble, Looks, Says, Tapped};
use crate::customize::Customize;
use crate::drive::Driving;
use crate::fountain::FlowingWater;
use crate::hud::DialogUp;
use crate::island::{self, Venue};
use crate::net::Online;
use crate::{
    Carried, CloseUp, Dead, Frozen, Player, PlayerJump, Riding, Shove, WalkBone, WalkBoneKind, WalkCycle, rest, sky,
    wrap_angle,
};

/// Whether the slides are ridden: off, no bubble is offered over any, and a
/// chute is land to walk on as any is.
pub(crate) const RIDDEN: bool = true;
/// Whether water runs down them.
const WATER: bool = true;

/// The troughs' materials in Blender are called this and something after it
/// (`waterslideyellow`, `waterslide red`, ...), but the platforms'.
const CHUTE: &str = "waterslide";
const PLATFORM: &str = "waterslideplatform";
/// A platform to set off from is wider than this, in metres: Hajun's pads to
/// jump up by, of the same material, are a metre across.
const PLATFORM_WIDE: f32 = 3.0;

// ------------------------------------------------------- following a trough

/// How far a trough is followed at a step, along the ground, in metres.
const STEP: f32 = 0.25;
/// How far either side of where it is looked for that its walls are looked
/// for, and how closely.
const REACH: f32 = 1.4;
const LOOK: f32 = 0.05;
/// How far over and under where it was going a floor may be, in metres: no
/// further, so that another trough passing over or under it is not taken
/// for it.
const ABOVE: f32 = 0.7;
const BELOW: f32 = 1.0;
/// A wall: the floor this much higher than the trough's lowest point there.
const WALL: f32 = 0.3;
/// Where Hajun's pieces of a trough overlap, one's floor lies a little over
/// the other's, which is hidden under it: what is seen is the highest floor
/// within this of the lowest, in metres (never up to a wall's top).
const SEEN_OVER: f32 = 0.3;
/// The end: the floor rising more than this at a step, or a wall missing
/// this many steps together.
const MOST_RISE: f32 = 0.25;
const OPEN: u32 = 3;
/// How many points either side a point of the trough's middle, a curve's
/// sharpness, how far across a rider is and how they are tipped are each
/// evened out over.
const MIDDLE_EVEN: usize = 4;
const CURVE_EVEN: usize = 4;
const ACROSS_EVEN: usize = 6;
const ROLL_EVEN: usize = 4;

// ------------------------------------------------------------- the ride

/// How a rider goes down a slide (all mine): pulled down it as anything is
/// down a slope, in m/s², with this share of the pull lost to the wet
/// plastic's friction, and this share of their speed's square a metre to
/// the water and the air; set off at this speed, never slower than the
/// next, nor faster than the last.
const PULL: f32 = 9.81;
const FRICTION: f32 = 0.05;
const DRAG: f32 = 0.006;
const PUSH_OFF: f32 = 2.5;
const SLOWEST: f32 = 1.5;
const FASTEST: f32 = 16.0;
/// How many times as fast as that the water carries a rider, at every
/// point of the ride and out of its end (Hajun, 2026-12-17: "make the water
/// slide 1.5x stronger(?) so its faster"): each ride takes two thirds of
/// the time it did. 1 was the ride of APK 103.
const FASTER: f32 = 1.5;
/// How a curve carries a rider up the outer wall (mine): as a ball in a
/// round trough of this radius would be, in metres, up to this angle, in
/// radians, and never nearer a wall than this.
const TROUGH_RADIUS: f32 = 0.8;
const MOST_BANK: f32 = 1.0;
const OFF_THE_WALL: f32 = 0.2;
/// How far a rider is tipped to lie on the floor at most, in radians.
const MOST_ROLL: f32 = 1.1;
/// How far either side of a rider the floor is looked at, to tip them.
const ROLL_SPAN: f32 = 0.15;

// ------------------------------------------------------------- the pose

/// How far up a body its middle is, which lies where the rider is
/// (`rest`'s lying middle), and how high over the floor its middle lies, on
/// its back, in metres (`arena::squash`'s sleeper's).
const MIDDLE: f32 = 0.82;
const LIFT: f32 = 0.2;
/// How long it takes to lie back, and to get up, in seconds.
const EASE_SECS: f32 = 0.2;
/// The limbs (mine): how far out from where they hang the arms are, and
/// how far up toward the sky, and the legs; how bent the knees are; in
/// radians.
const ARMS_OUT: f32 = 1.0;
const ARMS_UP: f32 = 0.5;
const LEGS_OUT: f32 = 0.22;
const LEGS_UP: f32 = 0.12;
const KNEES: f32 = 0.15;
/// How far a limb swings out for each g a curve throws it by, and up for
/// each radian a second the slope steepens, in radians; how stiffly it is
/// pulled back and how quickly it stops swinging; and how far and how fast
/// it flutters besides.
const SWAY_PER_G: f32 = 0.35;
const LIFT_PER_STEEPENING: f32 = 0.25;
const MOST_SWING: f32 = 0.7;
const SPRING: f32 = 70.0;
const DAMPING: f32 = 7.0;
const FLUTTER: f32 = 0.12;
const FLUTTER_RATE: f32 = 15.0;

// ----------------------------------------------------------- the bubble

/// Whether a bubble over a chute's mouth sets you off, as Hajun first asked
/// ("u press a proximity button when ur near the start of the
/// waterslide"): off since 2026-12-17, his, once standing on a trough
/// swept you down it ([`SWEPT`]): "i guess that change would make it so
/// proximity button is not even necessary, u just need to go stand on the
/// water tube at the top and u automatically go into the ragdoll mode
/// naturally". You step off the platform into the chute.
const OFFERED: bool = false;
/// How near the mouth of a chute you stand for its bubble, across the
/// ground, in metres, and how much further it stays once it is up; how
/// far over or under the platform's top your feet may be; and how high
/// over the mouth's floor the point of its tail is.
const OFFERED_WITHIN: f32 = 2.5;
const KEPT_WITHIN: f32 = 3.2;
const FEET_ABOVE: f32 = 1.2;
const FEET_BELOW: f32 = 0.6;
const TIP_UP: f32 = 1.5;
/// Shot out of the end, how long you may be in the air before you are
/// yours again however it is.
const LONGEST_SHOT: f32 = 3.0;
/// Come down out of the air, how long you lie where you came down before
/// you get up and are yours again, in seconds (Hajun, 2026-12-17: "make it
/// slightly longer the ending time when the player reach the bottom of the
/// slide, before going to upright position"; the number mine): until then
/// you got up as you came down.
const LIES_AFTER: f32 = 0.6;
/// Someone else further than this from the nearest point of the slide
/// they ride, in metres, is off it, shot out of its end or lying where
/// they came down, and is drawn lying flat (mine).
const ON_THE_SLIDE: f32 = 1.5;

// ------------------------------------------------------------ swept down

/// Standing on a slide's trough anywhere, you are swept down it from there
/// (Hajun, 2026-12-17: "the slide tubes shouldnt be able to be climbed so
/// make it so as soon as u try to stand on the water slide tube, u
/// instantly go into the ragdoll mode thing so u slide back down. the goal
/// is so the only way to ride the slide is to go up on the small circular
/// pad parkour"). Off, a trough is stood on and walked up as any floor.
const SWEPT: bool = true;
/// Standing on it (mine): what your feet stand on is a floor within this
/// of their height, in metres, under the middle of them or, with none
/// there, under your legs, as a body is held up (`crate::support`); a
/// trough's, not a platform's nor a pad's; and you are swept down the
/// slide whose line is within this of you, from its point nearest you.
const FOOTING: f32 = 0.1;
const SWEPT_WITHIN: f32 = 2.5;

// ------------------------------------------------------------- the water

/// How far across the water reaches either side of a trough's middle, in
/// metres, at most, and short of where its walls rise ([`WALL`]) by this;
/// how high over the floor it is laid, how many streaks run down it side by
/// side, how far apart its rows are, and how far it fades in from its top
/// and out to its end.
const WATER_HALF: f32 = 0.62;
const WATER_SHORT: f32 = 0.15;
const WATER_UP: f32 = 0.04;
const WATER_LANES: f32 = 4.0;
const WATER_ROWS_EVERY: usize = 2;
const WATER_FADES_IN: f32 = 1.0;
const WATER_FADES_OUT: f32 = 1.5;

/// The floors of the troughs: their triangles that face up, by the square
/// metre each lies over, for how high each is at a point.
struct Floors {
    tris: Vec<[Vec3; 3]>,
    squares: HashMap<(i32, i32), Vec<u32>>,
}

impl Floors {
    fn of(corners: &[[Vec3; 3]]) -> Self {
        let tris: Vec<[Vec3; 3]> = corners
            .iter()
            .copied()
            .filter(|&[a, b, c]| (b - a).cross(c - a).normalize_or_zero().y > 0.2)
            .collect();
        let mut squares: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (index, tri) in tris.iter().enumerate() {
            let low = tri.iter().fold(Vec2::INFINITY, |low, corner| low.min(corner.xz())).floor();
            let high = tri.iter().fold(Vec2::NEG_INFINITY, |high, corner| high.max(corner.xz())).floor();
            for x in low.x as i32..=high.x as i32 {
                for z in low.y as i32..=high.y as i32 {
                    squares.entry((x, z)).or_default().push(index as u32);
                }
            }
        }
        Self { tris, squares }
    }

    /// The height of every floor over `at`.
    fn heights(&self, at: Vec2) -> impl Iterator<Item = f32> + '_ {
        let square = (at.x.floor() as i32, at.y.floor() as i32);
        self.squares.get(&square).into_iter().flatten().filter_map(move |&index| {
            let [a, b, c] = self.tris[index as usize];
            let d = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
            if d.abs() < 1e-9 {
                return None;
            }
            let one = ((b.z - c.z) * (at.x - c.x) + (c.x - b.x) * (at.y - c.z)) / d;
            let two = ((c.z - a.z) * (at.x - c.x) + (a.x - c.x) * (at.y - c.z)) / d;
            let three = 1.0 - one - two;
            (one.min(two).min(three) >= -1e-4).then_some(one * a.y + two * b.y + three * c.y)
        })
    }

    /// The lowest floor over `at` from `low` to `high`.
    fn lowest(&self, at: Vec2, low: f32, high: f32) -> Option<f32> {
        self.heights(at).filter(|&height| (low..=high).contains(&height)).reduce(f32::min)
    }

    /// The floor over `at` from `low` to `high` as it is seen from above:
    /// the lowest, or one over it by no more than [`SEEN_OVER`], which hides
    /// it.
    fn seen(&self, at: Vec2, low: f32, high: f32) -> Option<f32> {
        let lowest = self.lowest(at, low, high)?;
        self.heights(at).filter(|&height| height >= lowest && height <= (lowest + SEEN_OVER).min(high)).reduce(f32::max)
    }
}

/// A platform to set off from: its middle, across the ground, its top, and
/// how far out its rim is.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Platform {
    middle: Vec2,
    top: f32,
    radius: f32,
}

impl Platform {
    /// The platform `corners` are, if they are one: wider than a pad.
    fn of(corners: &[[Vec3; 3]]) -> Option<Self> {
        let all = || corners.iter().flatten();
        let low = all().fold(Vec2::INFINITY, |low, corner| low.min(corner.xz()));
        let high = all().fold(Vec2::NEG_INFINITY, |high, corner| high.max(corner.xz()));
        if !(high.x - low.x).min(high.y - low.y).is_finite() || (high.x - low.x).max(high.y - low.y) < PLATFORM_WIDE {
            return None;
        }
        let middle = (low + high) * 0.5;
        Some(Self {
            middle,
            top: all().map(|corner| corner.y).fold(f32::NEG_INFINITY, f32::max),
            radius: all().map(|corner| corner.xz().distance(middle)).fold(0.0, f32::max),
        })
    }
}

/// A point of a trough as it is followed: its middle on its floor, how far
/// to the right of that its lowest point is, and how far it is from there
/// to either wall, half its width, in metres.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Traced {
    middle: Vec3,
    bottom: f32,
    half: f32,
}

/// The floor across a trough at `at`, the way `right` to its right, each
/// [`LOOK`] from [`REACH`] to the left to as far to the right: its height
/// there, near `expect`, or none.
fn across(floors: &Floors, at: Vec2, right: Vec2, expect: f32) -> Vec<(f32, Option<f32>)> {
    let looks = (2.0 * REACH / LOOK).round() as i32;
    (0..=looks)
        .map(|look| {
            let off = -REACH + look as f32 * LOOK;
            (off, floors.lowest(at + right * off, expect - BELOW, expect + ABOVE))
        })
        .collect()
}

/// The trough that sets off from `platform`, of those `chutes` are, followed
/// down from its rim to where it ends: its middle, midway between its
/// walls, every [`STEP`]. Nothing if no trough sets off from it.
fn trace(floors: &Floors, chutes: &[[Vec3; 3]], platform: &Platform) -> Vec<Traced> {
    // Which way it sets off: toward what of the troughs is at the
    // platform's height, round its rim.
    let near: Vec<Vec2> = chutes
        .iter()
        .flatten()
        .filter(|corner| {
            let out = corner.xz().distance(platform.middle);
            (corner.y - platform.top).abs() < 1.5 && out > platform.radius - 0.5 && out < platform.radius + 2.5
        })
        .map(|corner| corner.xz())
        .collect();
    if near.is_empty() {
        return Vec::new();
    }
    let toward = near.iter().copied().sum::<Vec2>() / near.len() as f32;
    let Some(mut way) = (toward - platform.middle).try_normalize() else {
        return Vec::new();
    };
    let mut at = (platform.middle + way * platform.radius).extend(platform.top);
    let mut slope = 0.0;
    let mut opened = 0;
    let mut traced: Vec<Traced> = Vec::new();
    for _ in 0..4000 {
        let next = Vec2::new(at.x, at.y) + way * STEP;
        let expect = at.z + slope * STEP;
        let right = Vec2::new(-way.y, way.x);
        let floor = across(floors, next, right, expect);
        let Some(lowest) = floor.iter().filter_map(|&(_, height)| height).reduce(f32::min) else {
            break;
        };
        // The lowest point nearest the middle of where it was looked, and
        // a wall either side of it.
        let Some(deepest) = floor
            .iter()
            .enumerate()
            .filter(|(_, (_, height))| height.is_some_and(|height| height <= lowest + 0.02))
            .min_by(|a, b| a.1.0.abs().total_cmp(&b.1.0.abs()))
            .map(|(index, _)| index)
        else {
            break;
        };
        let is_wall = |&(_, height): &(f32, Option<f32>)| height.is_none_or(|height| height > lowest + WALL);
        let left = floor[..=deepest].iter().rev().find(|look| is_wall(look)).map(|look| look.0);
        let right_wall = floor[deepest..].iter().find(|look| is_wall(look)).map(|look| look.0);
        let (left, right_wall) = match (left, right_wall) {
            (Some(left), Some(right_wall)) => {
                opened = 0;
                (left, right_wall)
            }
            (left, right_wall) => {
                opened += 1;
                if !traced.is_empty() && opened >= OPEN {
                    break;
                }
                (left.unwrap_or(-REACH), right_wall.unwrap_or(REACH))
            }
        };
        let mid = (left + right_wall) * 0.5;
        let there = next + right * mid;
        let height = floors.lowest(there, expect - BELOW, expect + ABOVE).unwrap_or(lowest);
        if !traced.is_empty() && height - at.z > MOST_RISE {
            break;
        }
        let run = there - Vec2::new(at.x, at.y);
        if !traced.is_empty() {
            slope = 0.7 * slope + 0.3 * (height - at.z) / run.length().max(1e-6);
        }
        if let Some(went) = run.try_normalize() {
            way = (way * 0.5 + went * 0.5).try_normalize().unwrap_or(way);
        }
        at = there.extend(height);
        traced.push(Traced {
            middle: Vec3::new(there.x, height, there.y),
            bottom: floor[deepest].0 - mid,
            half: (right_wall - left) * 0.5,
        });
    }
    traced
}

/// `values` each evened out with as many either side as there are, up to
/// `half`, the ends as they are.
fn evened<T: Copy + std::ops::Add<Output = T> + std::ops::Mul<f32, Output = T>>(values: &[T], half: usize) -> Vec<T> {
    (0..values.len())
        .map(|index| {
            let reach = index.min(values.len() - 1 - index).min(half);
            let part = &values[index - reach..=index + reach];
            part[1..].iter().fold(part[0], |sum, &value| sum + value) * (1.0 / part.len() as f32)
        })
        .collect()
}

// ------------------------------------------------------------- a slide

/// A point of a ride, every [`STEP`] down a slide.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Mark {
    /// The middle of the trough's floor here.
    middle: Vec3,
    /// Where a rider is: on the floor, out from its lowest point by the
    /// curve.
    pub(crate) at: Vec3,
    /// The way down it, as a yaw: the way the rider's feet point.
    pub(crate) yaw: f32,
    /// How steeply it goes down here, in radians, and how far a rider is
    /// tipped to their left to lie on the floor.
    pitch: f32,
    roll: f32,
    /// How fast a rider goes here, in metres a second, and how long after
    /// setting off they are here.
    pub(crate) speed: f32,
    pub(crate) secs: f32,
    /// How hard the curve here throws a rider to their right, in g.
    thrown: f32,
    /// How far it is from the trough's middle here to either wall, in
    /// metres ([`WALL`]).
    half: f32,
}

impl Mark {
    /// `self` and `other`, `share` of the way from one to the other.
    fn toward(&self, other: &Mark, share: f32) -> Mark {
        let lerp = |a: f32, b: f32| a + (b - a) * share;
        Mark {
            middle: self.middle.lerp(other.middle, share),
            at: self.at.lerp(other.at, share),
            yaw: self.yaw + wrap_angle(other.yaw - self.yaw) * share,
            pitch: lerp(self.pitch, other.pitch),
            roll: lerp(self.roll, other.roll),
            speed: lerp(self.speed, other.speed),
            secs: lerp(self.secs, other.secs),
            thrown: lerp(self.thrown, other.thrown),
            half: lerp(self.half, other.half),
        }
    }

    /// The way down here, across the ground.
    pub(crate) fn ahead(&self) -> Vec2 {
        Vec2::new(-self.yaw.sin(), -self.yaw.cos())
    }
}

/// One of the town's water slides: its platform's top, and its ride, a
/// [`Mark`] every [`STEP`] from its mouth to its end.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Slide {
    pub(crate) top: f32,
    pub(crate) marks: Vec<Mark>,
}

impl Slide {
    /// The ride down what of `floors` was followed as `traced`, from the
    /// platform whose top is `top`. Nothing if there is too little of it to
    /// ride.
    fn ride(floors: &Floors, traced: &[Traced], top: f32) -> Option<Self> {
        if traced.len() < 8 {
            return None;
        }
        // The middle, evened out, and every quarter of a metre along it.
        let middles = evened(&traced.iter().map(|point| point.middle).collect::<Vec<_>>(), MIDDLE_EVEN);
        let mut along = vec![0.0];
        for pair in middles.windows(2) {
            along.push(along.last().copied().unwrap_or(0.0) + pair[0].distance(pair[1]));
        }
        let length = along.last().copied().unwrap_or(0.0);
        let count = (length / STEP).floor() as usize + 1;
        let mut points: Vec<(Vec3, f32, f32)> = Vec::with_capacity(count);
        let mut before = 0;
        for index in 0..count {
            let at = index as f32 * STEP;
            while before + 2 < along.len() && along[before + 1] < at {
                before += 1;
            }
            let span = (along[before + 1] - along[before]).max(1e-6);
            let share = ((at - along[before]) / span).clamp(0.0, 1.0);
            let (one, two) = (traced[before], traced[before + 1]);
            points.push((
                middles[before].lerp(middles[before + 1], share),
                one.bottom + (two.bottom - one.bottom) * share,
                one.half + (two.half - one.half) * share,
            ));
        }
        let last = points.len() - 1;
        let way = |index: usize| points[(index + 1).min(last)].0 - points[index.saturating_sub(1)].0;
        let yaws: Vec<f32> = (0..points.len()).map(|index| f32::atan2(-way(index).x, -way(index).z)).collect();
        let pitches: Vec<f32> = (0..points.len())
            .map(|index| {
                let way = way(index);
                f32::atan2(-way.y, way.xz().length().max(1e-6))
            })
            .collect();
        // How sharply it turns, to the left, in radians a metre.
        let curves: Vec<f32> = (0..points.len())
            .map(|index| {
                let (from, to) = (index.saturating_sub(CURVE_EVEN), (index + CURVE_EVEN).min(last));
                let run: f32 = (from..to).map(|at| points[at].0.xz().distance(points[at + 1].0.xz())).sum();
                wrap_angle(yaws[to] - yaws[from]) / run.max(1e-6)
            })
            .collect();
        // How fast, and when.
        let mut speeds = vec![PUSH_OFF];
        for pair in points.windows(2) {
            let (from, to) = (pair[0].0, pair[1].0);
            let run = from.distance(to);
            let was = speeds.last().copied().unwrap_or(PUSH_OFF);
            let squared = was * was + 2.0 * PULL * (from.y - to.y) - 2.0 * FRICTION * PULL * run - 2.0 * DRAG * was * was * run;
            speeds.push(squared.max(0.0).sqrt().clamp(SLOWEST, FASTEST));
        }
        // The water's push on top of it.
        let speeds: Vec<f32> = speeds.into_iter().map(|speed| speed * FASTER).collect();
        let mut secs = vec![0.0];
        for (index, pair) in points.windows(2).enumerate() {
            let pace = (speeds[index] + speeds[index + 1]) * 0.5;
            secs.push(secs.last().copied().unwrap_or(0.0) + pair[0].0.distance(pair[1].0) / pace);
        }
        // How far across, out from the lowest point by the curve, short of
        // the walls; and lying on the floor there.
        let thrown: Vec<f32> = (0..points.len()).map(|index| speeds[index] * speeds[index] * curves[index] / PULL).collect();
        let outs: Vec<f32> = (0..points.len())
            .map(|index| {
                let (_, bottom, half) = points[index];
                let room = (half - OFF_THE_WALL).max(0.0);
                (bottom + TROUGH_RADIUS * thrown[index].atan().clamp(-MOST_BANK, MOST_BANK).sin()).clamp(-room, room)
            })
            .collect();
        let outs = evened(&outs, ACROSS_EVEN);
        let mut places = Vec::with_capacity(points.len());
        let mut rolls = Vec::with_capacity(points.len());
        for (index, &(middle, ..)) in points.iter().enumerate() {
            let right = Vec2::new(-way(index).z, way(index).x).normalize_or(Vec2::X);
            let there = middle.xz() + right * outs[index];
            let floor = |off: f32| floors.seen(there + right * off, middle.y - 0.5, middle.y + 1.2);
            let height = floor(0.0).unwrap_or(middle.y);
            let (left_of, right_of) = (floor(-ROLL_SPAN).unwrap_or(height), floor(ROLL_SPAN).unwrap_or(height));
            places.push(Vec3::new(there.x, height, there.y));
            rolls.push(((right_of - left_of) / (2.0 * ROLL_SPAN)).atan().clamp(-MOST_ROLL, MOST_ROLL));
        }
        let rolls = evened(&rolls, ROLL_EVEN);
        let marks = (0..points.len())
            .map(|index| Mark {
                middle: points[index].0,
                at: places[index],
                yaw: yaws[index],
                pitch: pitches[index],
                roll: rolls[index],
                speed: speeds[index],
                secs: secs[index],
                thrown: thrown[index],
                half: points[index].2,
            })
            .collect();
        Some(Self { top, marks })
    }

    /// The point of its tail of the bubble over its mouth: over the
    /// platform you stand on, wherever the trough's floor is there.
    fn tip(&self) -> Vec3 {
        self.marks[0].middle.with_y(self.top + TIP_UP)
    }

    /// How long the ride down it is, in seconds.
    pub(crate) fn secs(&self) -> f32 {
        self.marks.last().map_or(0.0, |mark| mark.secs)
    }

    /// Where a rider is `secs` after setting off.
    pub(crate) fn at(&self, secs: f32) -> Mark {
        let after = self.marks.partition_point(|mark| mark.secs <= secs);
        match after {
            0 => self.marks[0],
            after if after >= self.marks.len() => self.marks[self.marks.len() - 1],
            after => {
                let (one, two) = (&self.marks[after - 1], &self.marks[after]);
                one.toward(two, (secs - one.secs) / (two.secs - one.secs).max(1e-6))
            }
        }
    }

    /// How a rider leaves its end, in metres a second: as fast as they go
    /// there, the way it goes there.
    pub(crate) fn shot(&self) -> Vec3 {
        let count = self.marks.len();
        let (from, to) = (self.marks[count.saturating_sub(5)].middle, self.marks[count - 1].middle);
        (to - from).normalize_or(Vec3::NEG_Z) * self.marks[count - 1].speed
    }

    /// Of its marks, the one nearest `at`, looked for first round `near`,
    /// where someone's last was.
    fn nearest(&self, at: Vec3, near: usize) -> usize {
        let closest = |range: std::ops::Range<usize>| {
            range
                .map(|index| (self.marks[index].at.distance_squared(at), index))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap_or((f32::INFINITY, 0))
        };
        let near = near.min(self.marks.len() - 1);
        let (distance, index) = closest(near.saturating_sub(60)..(near + 60).min(self.marks.len()));
        if distance < 9.0 { index } else { closest(0..self.marks.len()).1 }
    }
}

/// The town's water slides, as its model has them, from the lowest
/// platform up: their numbers are what is told the server. None until the
/// town has spawned, and on a town that has none (`island::TOWN_V2` off).
#[derive(Resource, Default)]
pub(crate) struct Slides(pub(crate) Vec<Slide>);

impl Slides {
    /// The slides of the parts of a town, each its material's name and its
    /// triangles in the world.
    fn read<'a>(parts: impl Iterator<Item = (&'a str, &'a [[Vec3; 3]])> + Clone) -> Self {
        let chutes: Vec<[Vec3; 3]> = parts
            .clone()
            .filter(|(material, _)| material.starts_with(CHUTE) && !island::is_material(material, PLATFORM))
            .flat_map(|(_, corners)| corners.iter().copied())
            .collect();
        let mut platforms: Vec<Platform> = parts
            .filter(|(material, _)| island::is_material(material, PLATFORM))
            .filter_map(|(_, corners)| Platform::of(corners))
            .collect();
        platforms.sort_by(|a, b| a.top.total_cmp(&b.top));
        let floors = Floors::of(&chutes);
        let slides = platforms
            .iter()
            .filter_map(|platform| Slide::ride(&floors, &trace(&floors, &chutes, platform), platform.top))
            .collect();
        Self(slides)
    }

    /// Which slide you are swept down standing at `feet` on a trough
    /// ([`Tubes::under`]), and from which of its marks: the slide whose line
    /// is nearest, within [`SWEPT_WITHIN`], and its mark nearest you.
    fn swept_at(&self, feet: Vec3) -> Option<(u8, usize)> {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(index, slide)| {
                let (distance, mark) = slide
                    .marks
                    .iter()
                    .enumerate()
                    .map(|(mark, at)| (at.at.distance_squared(feet), mark))
                    .min_by(|a, b| a.0.total_cmp(&b.0))?;
                Some((distance, u8::try_from(index).ok()?, mark))
            })
            .filter(|&(distance, ..)| distance <= SWEPT_WITHIN * SWEPT_WITHIN)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, slide, mark)| (slide, mark))
    }

    /// The water down each, one mesh a slide: a sheet over its floor, its
    /// `uv`'s x across it in streaks, one to each whole number, and its y
    /// down it in metres, as `fountain.wgsl` takes it; the colour's alpha
    /// fading it in from its top and out to its end.
    fn waters<'a>(&self, parts: impl Iterator<Item = (&'a str, &'a [[Vec3; 3]])>) -> Vec<Mesh> {
        let chutes: Vec<[Vec3; 3]> = parts
            .filter(|(material, _)| material.starts_with(CHUTE) && !island::is_material(material, PLATFORM))
            .flat_map(|(_, corners)| corners.iter().copied())
            .collect();
        let floors = Floors::of(&chutes);
        self.0.iter().map(|slide| water(&floors, slide)).collect()
    }
}

/// The town's troughs, to know whether you stand on one ([`sweep`]): their
/// floors, and the tops of the platforms and the pads, which are stood on
/// whatever trough is under them. None until the town has spawned.
#[derive(Resource, Default)]
struct Tubes(Option<(Floors, Floors)>);

impl Tubes {
    /// The troughs and the platforms of the parts of a town, as
    /// [`Slides::read`] takes them.
    fn read<'a>(parts: impl Iterator<Item = (&'a str, &'a [[Vec3; 3]])> + Clone) -> Self {
        let of = |platforms: bool| {
            let corners: Vec<[Vec3; 3]> = parts
                .clone()
                .filter(|(material, _)| material.starts_with(CHUTE) && island::is_material(material, PLATFORM) == platforms)
                .flat_map(|(_, corners)| corners.iter().copied())
                .collect();
            Floors::of(&corners)
        };
        Self(Some((of(false), of(true))))
    }

    /// Whether `feet` stand on a trough: what holds them up, as a body is
    /// held up (`crate::support`), is a floor at their height ([`FOOTING`])
    /// under the middle of them, or with none there one under their legs;
    /// and of the slides' parts that is a trough's, not a platform's nor a
    /// pad's, which is stood on whatever trough is at its height by it.
    fn under(&self, feet: Vec3) -> bool {
        let Some((troughs, stands)) = &self.0 else {
            return false;
        };
        let at_feet = |floors: &Floors, at: Vec2| floors.heights(at).any(|height| (height - feet.y).abs() <= FOOTING);
        // A trough's (true), a platform's or a pad's (false), or neither.
        let footing = |at: Vec2| {
            if at_feet(stands, at) {
                Some(false)
            } else if at_feet(troughs, at) {
                Some(true)
            } else {
                None
            }
        };
        if let Some(trough) = footing(feet.xz()) {
            return trough;
        }
        let (mut trough, mut stand) = (false, false);
        for &round in &crate::UNDER_THE_LEGS {
            match footing(feet.xz() + round) {
                Some(true) => trough = true,
                Some(false) => stand = true,
                None => {}
            }
        }
        trough && !stand
    }
}

/// The water down `slide`, over `floors`.
fn water(floors: &Floors, slide: &Slide) -> Mesh {
    const ACROSS: [f32; 5] = [-1.0, -0.5, 0.0, 0.5, 1.0];
    let rows: Vec<usize> = (0..slide.marks.len()).step_by(WATER_ROWS_EVERY).collect();
    let length = slide.marks.len().saturating_sub(1) as f32 * STEP;
    let (mut positions, mut uvs, mut colours) = (Vec::new(), Vec::new(), Vec::new());
    for &row in &rows {
        let mark = &slide.marks[row];
        let ahead = slide.marks[(row + 1).min(slide.marks.len() - 1)].middle - slide.marks[row.saturating_sub(1)].middle;
        let right = Vec2::new(-ahead.z, ahead.x).normalize_or(Vec2::X);
        let down = row as f32 * STEP;
        let fade = (down / WATER_FADES_IN).min((length - down) / WATER_FADES_OUT).clamp(0.0, 1.0);
        let reach = (mark.half - WATER_SHORT).clamp(0.2, WATER_HALF);
        for share in ACROSS {
            let off = share * reach;
            let at = mark.middle.xz() + right * off;
            // On the floor there as it is seen, or where a round trough's
            // would be.
            let round = TROUGH_RADIUS - (TROUGH_RADIUS * TROUGH_RADIUS - off * off).max(0.0).sqrt();
            let height = floors.seen(at, mark.middle.y - 0.3, mark.middle.y + 1.0).unwrap_or(mark.middle.y + round);
            positions.push([at.x, height + WATER_UP, at.y]);
            uvs.push([(share + 1.0) * 0.5 * WATER_LANES, down]);
            let edge = 1.0 - 0.45 * share.abs();
            colours.push([1.0, 1.0, 1.0, fade * edge]);
        }
    }
    let wide = ACROSS.len() as u32;
    let mut indices = Vec::new();
    for row in 0..rows.len().saturating_sub(1) as u32 {
        for column in 0..wide - 1 {
            let (a, b) = (row * wide + column, row * wide + column + 1);
            let (c, d) = (a + wide, b + wide);
            indices.extend([a, c, b, b, c, d]);
        }
    }
    // Facing up off the floor, as the sheet lies.
    let normals: Vec<[f32; 3]> = (0..positions.len())
        .map(|index| {
            let (row, column) = (index / wide as usize, index % wide as usize);
            let at = |row: usize, column: usize| Vec3::from(positions[row.min(rows.len() - 1) * wide as usize + column.min(wide as usize - 1)]);
            let along = at(row + 1, column) - at(row.saturating_sub(1), column);
            let across = at(row, column + 1) - at(row, column.saturating_sub(1));
            let up = across.cross(along).normalize_or(Vec3::Y);
            (if up.y < 0.0 { -up } else { up }).to_array()
        })
        .collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
}

// ------------------------------------------------------------ the parts

/// You, riding a slide: which, how long since you set off, and the way it
/// goes where you are, across the ground, for the camera to come round
/// behind you by (`crate::assist_camera`).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Ride {
    slide: u8,
    secs: f32,
    pub(crate) ahead: Vec2,
}

/// You, shot out of the end of a slide: how many times you had come down
/// out of the air as you were (`PlayerJump::landings`), and how long since;
/// and once you have come down, how long after it that was.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Shot {
    landings: u32,
    secs: f32,
    down: Option<f32>,
}

/// Someone else in your channel riding a slide, as the server says: which,
/// and the mark of it they were nearest last ([`Slide::nearest`]).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Rider {
    slide: u8,
    mark: usize,
}

/// A body lying back on a slide, its limbs loose (yours or anyone's): how
/// it is tipped down the slope and over to its left, how hard the curve
/// throws it to its right, in g, as its ride says; how far into lying it
/// is, from 0 on its feet to 1, and whether it is lying down or getting up;
/// and its limbs' swing out to its right and up, and how fast each goes,
/// and how long it has lain.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Lying {
    pitch: f32,
    roll: f32,
    thrown: f32,
    steepening: f32,
    share: f32,
    down: bool,
    sway: f32,
    swaying: f32,
    lift: f32,
    lifting: f32,
    age: f32,
}

impl Lying {
    fn begun() -> Self {
        Self {
            pitch: 0.0,
            roll: 0.0,
            thrown: 0.0,
            steepening: 0.0,
            share: 0.0,
            down: true,
            sway: 0.0,
            swaying: 0.0,
            lift: 0.0,
            lifting: 0.0,
            age: 0.0,
        }
    }

    /// As `mark` says a rider there lies, `dt` after the last, it having
    /// gone from the pitch it had then.
    fn follow(&mut self, mark: &Mark, dt: f32) {
        if dt > 0.0 {
            self.steepening = (mark.pitch - self.pitch) / dt;
        }
        self.pitch = mark.pitch;
        self.roll = mark.roll;
        self.thrown = mark.thrown;
    }

    /// Off the slide, `dt` after the last: shot out of its end, and lying
    /// where you came down, straightening out flat on your back, the limbs
    /// settling back where they hang.
    fn straighten(&mut self, dt: f32) {
        let keep = (-6.0 * dt).exp();
        self.pitch *= keep;
        self.roll *= keep;
        self.thrown *= keep;
        self.steepening *= keep;
    }

    /// How far into lying, quickly at first and settling into it.
    fn eased(&self) -> f32 {
        let left = 1.0 - self.share.clamp(0.0, 1.0);
        1.0 - left * left
    }
}

/// Where a body lying as `lying` is has its model, which stands in it as
/// `rest` does: laid on its back about its middle, tipped down the slope
/// and up the wall, its middle [`LIFT`] off the floor, as far as it is into
/// it.
fn laid(lying: &Lying, rest: &Transform) -> Transform {
    // In the body's own space it faces -Z with +Y up: on its back is a turn
    // about its side to side axis that takes its head behind it, less the
    // slope it lies on; and over to its left a turn about its front to back
    // axis.
    let turn = Quat::from_rotation_z(lying.roll) * Quat::from_rotation_x(FRAC_PI_2 - lying.pitch);
    let to = Transform {
        translation: turn * (rest.translation - Vec3::Y * MIDDLE) + turn * Vec3::new(0.0, 0.0, -LIFT),
        rotation: turn * rest.rotation,
        scale: rest.scale,
    };
    let share = lying.eased();
    if share <= 0.0 {
        return *rest;
    }
    Transform {
        translation: rest.translation.lerp(to.translation, share),
        rotation: rest.rotation.slerp(to.rotation, share),
        scale: rest.scale,
    }
}

/// How a limb of a body lying on a slide is turned, in its body's space:
/// arms out and up, legs a little apart, knees a little bent, all swung by
/// the ride ([`Lying`]) and fluttering, as far as it is into lying
/// (`crate::animate_walk`).
pub(crate) fn limb(kind: WalkBoneKind, stance: f32, lying: &Lying) -> Quat {
    let share = lying.eased();
    let flutter = |phase: f32| FLUTTER * (lying.age * FLUTTER_RATE + phase).sin();
    let (out, up) = match kind {
        WalkBoneKind::ArmL => (-ARMS_OUT + lying.sway, ARMS_UP + lying.lift + flutter(0.0)),
        WalkBoneKind::ArmR => (ARMS_OUT + lying.sway, ARMS_UP + lying.lift + flutter(2.1)),
        WalkBoneKind::ThighL => (-LEGS_OUT + 0.5 * lying.sway, LEGS_UP + 0.5 * (lying.lift + flutter(4.2))),
        WalkBoneKind::ThighR => (LEGS_OUT + 0.5 * lying.sway, LEGS_UP + 0.5 * (lying.lift + flutter(1.0))),
        WalkBoneKind::ShinL | WalkBoneKind::ShinR => (0.0, -KNEES),
    };
    Quat::from_axis_angle(Vec3::X, up * share) * crate::stood(stance + out * share)
}

/// A bubble over a chute's mouth: of this slide.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
struct Mouth(u8);

/// A body lying on a slide whose model has been laid down: the model, and
/// how it stands in its body on its feet, to be stood up again by.
#[derive(Component)]
struct Laid {
    model: Entity,
    rest: Transform,
}

/// Who in your channel of the town rides which slide, as the server last
/// said (`Tell::Sliding`): by their `Member::id`. Nobody, offline.
#[derive(Resource, Default, PartialEq, Debug)]
struct Theirs(HashMap<u64, u8>);

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Slides>()
        .init_resource::<Tubes>()
        .init_resource::<Theirs>()
        .add_observer(find_slides)
        .add_systems(
            Update,
            (
                // On as the bubble is tapped, which is after bodies move
                // (`bubble::Taps`); and carried before anything moves a
                // body the next frame, and every frame after, for the
                // knock it is shot out with to carry it on that frame.
                board.after(bubble::Taps),
                (carry, land).chain().before(crate::move_bodies),
                // Swept down a trough stood on once bodies have moved, and
                // so before a bubble is offered for the frame.
                (sweep, offer).chain().after(crate::move_bodies).before(bubble::BubbleSystems),
                (hear, their_rides, lay).chain().after(crate::move_bodies).before(crate::animate_walk),
                say_so_on_coming_online,
            ),
        );
}

// ----------------------------------------------------------- the town's

/// Finds the slides of the town once it has spawned, and lays water down
/// each.
#[allow(clippy::too_many_arguments)]
fn find_slides(
    ready: On<WorldInstanceReady>,
    venues: Query<&Venue>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, Option<&GltfMaterialName>, Has<SkinnedMesh>)>,
    placement: TransformHelper,
    mut meshes: ResMut<Assets<Mesh>>,
    mut waters: ResMut<Assets<FlowingWater>>,
    mut commands: Commands,
) {
    if venues.get(ready.entity) != Ok(&Venue::Town) {
        return;
    }
    let mut found: Vec<(String, Vec<[Vec3; 3]>)> = Vec::new();
    for entity in children.iter_descendants(ready.entity) {
        let Ok((part, Some(material), false)) = parts.get(entity) else {
            continue;
        };
        if !material.0.starts_with(CHUTE) {
            continue;
        }
        let (Some(mesh), Ok(place)) = (meshes.get(&part.0), placement.compute_global_transform(entity)) else {
            continue;
        };
        let mut corners = Vec::new();
        island::add_mesh(&mut corners, mesh, &place);
        found.push((material.0.clone(), corners));
    }
    let parts = || found.iter().map(|(material, corners)| (material.as_str(), corners.as_slice()));
    let slides = Slides::read(parts());
    if slides.0.is_empty() {
        return;
    }
    commands.insert_resource(Tubes::read(parts()));
    if WATER {
        let look = waters.add(FlowingWater::chute());
        for sheet in slides.waters(parts()) {
            commands.spawn((
                Name::new("Water slide water"),
                Venue::Town,
                island::Scenery,
                Mesh3d(meshes.add(sheet)),
                MeshMaterial3d(look.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
                NotShadowCaster,
                sky::DrawnFirst,
            ));
        }
    }
    commands.insert_resource(slides);
}

// --------------------------------------------------------- on and down

/// Keeps a bubble over the mouth of every slide you could ride just now, and
/// takes away the rest: in the town, on your feet on its platform within
/// reach of its mouth, out of your car, out of edit mode and with nothing
/// else up.
#[allow(clippy::type_complexity)]
fn offer(
    me: Query<(&Transform, &Venue, Has<Ride>, Has<Shot>, Has<rest::Resting>), (With<Player>, Without<Dead>)>,
    slides: Res<Slides>,
    bubbles: Query<(Entity, &Mouth)>,
    looks: Option<Res<Looks>>,
    (dialog, close_up, driving, customize): (Res<DialogUp>, Res<CloseUp>, Res<Driving>, Res<Customize>),
    mut commands: Commands,
) {
    let you = me.single().ok().filter(|&(_, &venue, riding, shot, rests)| {
        RIDDEN
            && OFFERED
            && venue == Venue::Town
            && !riding
            && !shot
            && !rests
            && !dialog.0
            && !close_up.busy()
            && !driving.in_a_car()
            && !customize.on()
    });
    let wanted: Vec<u8> = you.map_or(Vec::new(), |(body, ..)| {
        slides
            .0
            .iter()
            .enumerate()
            .filter(|(index, slide)| {
                let held = bubbles.iter().any(|(_, mouth)| usize::from(mouth.0) == *index);
                let reach = if held { KEPT_WITHIN } else { OFFERED_WITHIN };
                let feet = body.translation.y - slide.top;
                (-FEET_BELOW..=FEET_ABOVE).contains(&feet) && body.translation.xz().distance(slide.marks[0].middle.xz()) <= reach
            })
            .map(|(index, _)| index as u8)
            .collect()
    });
    for (bubble, mouth) in &bubbles {
        if !wanted.contains(&mouth.0) {
            commands.entity(bubble).despawn();
        }
    }
    let Some(looks) = looks else {
        return;
    };
    for slide in wanted {
        if bubbles.iter().any(|(_, mouth)| mouth.0 == slide) {
            continue;
        }
        commands.spawn((Mouth(slide), looks.bubble(Says::Slide, slides.0[usize::from(slide)].tip(), Venue::Town)));
    }
}

/// A tap on the bubble over a chute's mouth, or E on desktop with it the
/// nearest bubble (`bubble::tap`): you are on your back at its mouth and
/// set off down it, and the server is told for everyone else in your
/// channel.
#[allow(clippy::type_complexity)]
fn board(
    mut tapped: MessageReader<Tapped>,
    bubbles: Query<&Mouth, With<Bubble>>,
    slides: Res<Slides>,
    mut me: Query<(Entity, &mut Transform, &mut PlayerJump, &mut WalkCycle, &mut Riding, Has<Ride>), With<Player>>,
    online: Res<Online>,
    mut asks: MessageWriter<Ask>,
    mut commands: Commands,
) {
    let mouth = tapped.read().find_map(|&Tapped(bubble)| bubbles.get(bubble).ok().copied());
    let Some(Mouth(slide)) = mouth else {
        return;
    };
    let Ok((you, mut body, mut jump, mut walk, mut riding, already)) = me.single_mut() else {
        return;
    };
    if already {
        return;
    }
    set_off(&slides, (slide, 0), (you, &mut body, &mut jump, &mut walk, &mut riding), online.is(), &mut asks, &mut commands);
}

/// Standing on a slide's trough ([`SWEPT`], [`Tubes::under`]), you are
/// swept down that slide from the point of it nearest you, at once, as a
/// ride that had come down to there would go on: in the town, on your feet
/// on it, out of your car, sitting on nothing and riding nothing already.
/// Nothing is written while you stand anywhere else.
#[allow(clippy::type_complexity)]
fn sweep(
    slides: Res<Slides>,
    tubes: Res<Tubes>,
    mut me: Query<
        (Entity, &mut Transform, &Venue, &mut PlayerJump, &mut WalkCycle, &mut Riding, Has<Ride>, Has<Shot>, Has<rest::Resting>),
        (With<Player>, Without<Dead>),
    >,
    (online, driving): (Res<Online>, Res<Driving>),
    mut asks: MessageWriter<Ask>,
    mut commands: Commands,
) {
    if !(RIDDEN && SWEPT) {
        return;
    }
    let Ok((you, mut body, &venue, mut jump, mut walk, mut riding, rides, shot, rests)) = me.single_mut() else {
        return;
    };
    if venue != Venue::Town || rides || shot || rests || driving.in_a_car() || jump.aloft > 0.0 || !tubes.under(body.translation) {
        return;
    }
    let Some((slide, from)) = slides.swept_at(body.translation) else {
        return;
    };
    set_off(&slides, (slide, from), (you, &mut body, &mut jump, &mut walk, &mut riding), online.is(), &mut asks, &mut commands);
}

/// Sets you off down `slide` from its mark `from`: on your back there on
/// its line, carried, your stick and jump deaf; and the server told, for
/// everyone else in your channel.
fn set_off(
    slides: &Slides,
    (slide, from): (u8, usize),
    (you, body, jump, walk, riding): (Entity, &mut Transform, &mut PlayerJump, &mut WalkCycle, &mut Mut<Riding>),
    online: bool,
    asks: &mut MessageWriter<Ask>,
    commands: &mut Commands,
) {
    let Some(&start) = slides.0.get(usize::from(slide)).and_then(|ride| ride.marks.get(from)) else {
        return;
    };
    body.translation = start.at;
    body.rotation = Quat::from_rotation_y(start.yaw);
    jump.velocity_y = 0.0;
    walk.speed = 0.0;
    riding.set_if_neq(Riding(None));
    commands.entity(you).insert((
        Ride {
            slide,
            secs: start.secs,
            ahead: start.ahead(),
        },
        Lying::begun(),
        Frozen { placed: false },
        Carried,
    ));
    if online {
        asks.write(Ask::Slide(Some(slide)));
    }
}

/// Carries you down the slide you ride, and at its end shoots you out of it
/// at the speed you came down at. Out of the town, or into your car, you
/// are let go of where you are, as you would be.
#[allow(clippy::type_complexity)]
fn carry(
    time: Res<Time>,
    slides: Res<Slides>,
    mut me: Query<
        (Entity, &mut Transform, &Venue, &mut Ride, &mut Lying, &mut Shove, &mut PlayerJump, Option<&Frozen>),
        (With<Player>, Without<Dead>),
    >,
    (online, driving): (Res<Online>, Res<Driving>),
    mut asks: MessageWriter<Ask>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let Ok((you, mut body, &venue, mut ride, mut lying, mut shove, mut jump, frozen)) = me.single_mut() else {
        return;
    };
    let Some(slide) = slides.0.get(usize::from(ride.slide)) else {
        return;
    };
    let say_off = |asks: &mut MessageWriter<Ask>| {
        if online.is() {
            asks.write(Ask::Slide(None));
        }
    };
    if venue != Venue::Town || driving.in_a_car() {
        commands.entity(you).try_remove::<(Ride, Carried)>();
        lying.down = false;
        if frozen.is_some_and(|frozen| !frozen.placed) {
            commands.entity(you).try_remove::<Frozen>();
        }
        say_off(&mut asks);
        return;
    }
    ride.secs += dt;
    let mark = slide.at(ride.secs);
    body.translation = mark.at;
    let facing = Quat::from_rotation_y(mark.yaw);
    if body.rotation != facing {
        body.rotation = facing;
    }
    ride.ahead = mark.ahead();
    lying.follow(&mark, dt);
    if ride.secs < slide.secs() {
        return;
    }
    // Out of the end, as a knock carries a body (`Shove`), the rest of the
    // way in the air.
    let shot = slide.shot();
    shove.across = shot.xz();
    jump.velocity_y = shot.y;
    commands.entity(you).try_remove::<(Ride, Carried)>().insert(Shot {
        landings: jump.landings,
        secs: 0.0,
        down: None,
    });
}

/// Once you are down out of the air you were shot into, you lie where you
/// came down a little while ([`LIES_AFTER`]), and then you are yours again
/// and get up; and the server is told you are off the slide, for everyone
/// else to see you get up then too. Out of the town, or into your car, at
/// once.
#[allow(clippy::type_complexity)]
fn land(
    time: Res<Time>,
    tubes: Res<Tubes>,
    mut me: Query<(Entity, &mut Shot, &Transform, &Venue, &PlayerJump, Option<&mut Lying>, Option<&Frozen>), With<Player>>,
    (online, driving): (Res<Online>, Res<Driving>),
    mut asks: MessageWriter<Ask>,
    mut commands: Commands,
) {
    let Ok((you, mut shot, body, &venue, jump, lying, frozen)) = me.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    shot.secs += dt;
    // Come down: once more than you had (`PlayerJump::landings`); or, from
    // the frame after you were shot, standing on anything but the trough,
    // with no landing counted (a landing is counted only of a body that
    // began its frame in the air, and a body shot off the end may be
    // stood on its last bit for a frame and then step off it into the
    // water in one long one, never in the air; seen in a hidden run,
    // 2026-12-17, which then lay 3.6 s); or the longest a shot may be.
    let landed = jump.landings != shot.landings || (shot.secs > dt && jump.aloft == 0.0 && !tubes.under(body.translation));
    if shot.down.is_none() && (landed || shot.secs > LONGEST_SHOT) {
        shot.down = Some(shot.secs);
    }
    let up = venue != Venue::Town || driving.in_a_car() || shot.down.is_some_and(|down| shot.secs >= down + LIES_AFTER);
    if let Some(mut lying) = lying {
        // Straightening out in the air, and lying flat where you came down.
        lying.straighten(dt);
        if up {
            lying.down = false;
        }
    }
    if up {
        commands.entity(you).try_remove::<Shot>();
        if frozen.is_some_and(|frozen| !frozen.placed) {
            commands.entity(you).try_remove::<Frozen>();
        }
        if online.is() {
            asks.write(Ask::Slide(None));
        }
    }
}

// -------------------------------------------------------------- the pose

/// Lays the model of everyone lying on a slide down as the slide has them,
/// swings their limbs, and stands them up again as they get up. Written
/// only while it changes, which is every frame of a ride and none other.
#[allow(clippy::type_complexity)]
fn lay(
    time: Res<Time>,
    mut lying: Query<(Entity, &mut Lying, Option<&Laid>, &Children)>,
    children: Query<&Children>,
    bones: Query<(), With<WalkBone>>,
    mut models: Query<&mut Transform>,
    mut commands: Commands,
) {
    let dt = time.delta_secs().min(1.0 / 30.0);
    for (body, mut lies, settled, parts) in &mut lying {
        let step = time.delta_secs() / EASE_SECS;
        lies.share = if lies.down { (lies.share + step).min(1.0) } else { (lies.share - step).max(0.0) };
        lies.age += dt;
        // The limbs: each swing pulled toward where the ride throws it, a
        // spring with a little give.
        let sway_to = (SWAY_PER_G * lies.thrown).clamp(-MOST_SWING, MOST_SWING);
        let lift_to = (LIFT_PER_STEEPENING * lies.steepening).clamp(-MOST_SWING, MOST_SWING);
        lies.swaying += (SPRING * (sway_to - lies.sway) - DAMPING * lies.swaying) * dt;
        lies.sway += lies.swaying * dt;
        lies.lifting += (SPRING * (lift_to - lies.lift) - DAMPING * lies.lifting) * dt;
        lies.lift += lies.lifting * dt;
        let (model, rest) = match settled {
            Some(settled) => (settled.model, settled.rest),
            None => {
                let Some(model) = parts.iter().find(|&part| children.iter_descendants(part).any(|under| bones.contains(under))) else {
                    continue;
                };
                let Ok(rest) = models.get(model).map(|place| *place) else {
                    continue;
                };
                commands.entity(body).insert(Laid { model, rest });
                (model, rest)
            }
        };
        let Ok(mut place) = models.get_mut(model) else {
            continue;
        };
        if !lies.down && lies.share <= 0.0 {
            if *place != rest {
                *place = rest;
            }
            commands.entity(body).try_remove::<(Lying, Laid)>();
            continue;
        }
        let now = laid(&lies, &rest);
        if *place != now {
            *place = now;
        }
    }
}

// --------------------------------------------------------- everyone else

/// Tells a server this device has just come online with that it draws who
/// rides the slides, and, if you are riding one, that you are.
fn say_so_on_coming_online(online: Res<Online>, me: Query<&Ride, With<Player>>, mut was: Local<bool>, mut asks: MessageWriter<Ask>) {
    let now = online.is();
    if now && !*was {
        asks.write(Ask::Slides);
        if let Ok(ride) = me.single() {
            asks.write(Ask::Slide(Some(ride.slide)));
        }
    }
    *was = now;
}

/// Keeps who rides which slide in your channel as the server says it, and
/// forgets it offline.
fn hear(mut tells: MessageReader<Tell>, online: Res<Online>, mut theirs: ResMut<Theirs>) {
    let mut said = None;
    for tell in tells.read() {
        if let Tell::Sliding(everyone) = tell {
            said = Some(everyone);
        }
    }
    match said {
        Some(everyone) => {
            let now: HashMap<u64, u8> = everyone.iter().map(|rider| (rider.who, rider.slide)).collect();
            if theirs.0 != now {
                theirs.0 = now;
            }
        }
        None if !online.is() && !theirs.0.is_empty() => theirs.0.clear(),
        None => {}
    }
}

/// Lays everyone else in your channel who rides a slide on their back in
/// it, as its ride has them where their body is now, and gets them up as
/// they leave it.
#[allow(clippy::type_complexity)]
fn their_rides(
    time: Res<Time>,
    theirs: Res<Theirs>,
    slides: Res<Slides>,
    mut bodies: Query<(Entity, &Member, &Venue, &Transform, Option<&mut Rider>, Option<&mut Lying>), With<Remote>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (body, member, &venue, place, rider, lying) in &mut bodies {
        let on = theirs.0.get(&member.id).copied().filter(|&slide| venue == Venue::Town && usize::from(slide) < slides.0.len());
        match (on, rider) {
            (Some(slide), rider) => {
                let near = rider.as_ref().filter(|rider| rider.slide == slide).map_or(0, |rider| rider.mark);
                let ride = &slides.0[usize::from(slide)];
                let mark = ride.nearest(place.translation, near);
                // On it, lying as it has them there; off it, out of its end
                // or where they came down, lying flat.
                let on = ride.marks[mark].at.distance_squared(place.translation) < ON_THE_SLIDE * ON_THE_SLIDE;
                match rider {
                    Some(mut rider) => rider.set_if_neq(Rider { slide, mark }),
                    None => {
                        commands.entity(body).try_insert(Rider { slide, mark });
                        false
                    }
                };
                match lying {
                    Some(mut lying) => {
                        lying.down = true;
                        if on {
                            lying.follow(&ride.marks[mark], dt);
                        } else {
                            lying.straighten(dt);
                        }
                    }
                    None => {
                        let mut lying = Lying::begun();
                        if on {
                            lying.follow(&ride.marks[mark], 0.0);
                        }
                        commands.entity(body).try_insert(lying);
                    }
                }
            }
            (None, Some(_)) => {
                commands.entity(body).try_remove::<Rider>();
                if let Some(mut lying) = lying {
                    lying.down = false;
                }
            }
            (None, None) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::glb;

    fn town() -> (Slides, Vec<glb::Part>) {
        let parts = glb::read_venue(Venue::Town);
        let named = || {
            parts
                .iter()
                .filter(|part| !part.skinned)
                .filter_map(|part| Some((part.material.as_deref()?, part.triangles.as_slice())))
        };
        (Slides::read(named()), parts)
    }

    /// Hajun's three, each from its own platform, 11, 21 and 31 m up, round
    /// and down into the pond, as `roundtownmapv2.glb` has them; ridden half
    /// as fast again as a body would slide down them since 2026-12-17
    /// ([`FASTER`]).
    #[test]
    fn the_town_has_three_slides_each_from_its_platform_down_into_the_pond() {
        if !island::TOWN_V2 {
            return;
        }
        let (slides, _) = town();
        assert_eq!(slides.0.len(), 3);
        for (slide, (top, metres, secs)) in slides.0.iter().zip([(11.0, 50.0..75.0, 4.0..9.5), (21.0, 115.0..150.0, 7.5..15.0), (31.0, 95.0..130.0, 5.0..11.0)]) {
            let (first, last) = (slide.marks[0], slide.marks[slide.marks.len() - 1]);
            assert!((slide.top - top).abs() < 0.01, "{}", slide.top);
            // From the platform's height, or a metre down into a trough
            // whose walls are level with it...
            assert!(first.middle.y < top + 0.2 && first.middle.y > top - 1.0, "{top}: sets off at {}", first.middle.y);
            // ...down to just over the pond's water, in the pond.
            assert!(last.middle.y < 1.5 && last.middle.y > 0.3, "{top}: ends at {}", last.middle.y);
            assert!(last.middle.xz().length() < 24.0, "{top}: ends {} out", last.middle.xz().length());
            let length = (slide.marks.len() - 1) as f32 * STEP;
            assert!(metres.contains(&length), "{top}: {length} m long");
            assert!(secs.contains(&slide.secs()), "{top}: {} s down", slide.secs());
            // Never up more than a bump on the way down, nor faster than
            // the server takes a body to move.
            for pair in slide.marks.windows(2) {
                assert!(pair[1].middle.y - pair[0].middle.y < 0.05, "{top}: up at {:?}", pair[0].middle);
                assert!(pair[1].secs > pair[0].secs);
                assert!(pair[0].at.distance(pair[1].at) / (pair[1].secs - pair[0].secs) < 30.0);
            }
            assert!(slide.marks.iter().all(|mark| mark.speed <= FASTEST * FASTER && mark.roll.abs() <= MOST_ROLL));
            // A rider is on the floor, never further from its middle than
            // the trough is wide, and tipped up its wall in the curves.
            assert!(slide.marks.iter().all(|mark| mark.at.xz().distance(mark.middle.xz()) < 0.8 && (mark.at.y - mark.middle.y).abs() < 0.6));
            assert!(slide.marks.iter().any(|mark| mark.roll.abs() > 0.3), "{top}: never tipped");
            // Out of the end and on, fast, and down.
            let shot = slide.shot();
            assert!(shot.xz().length() > 5.0 && shot.y <= 0.0, "{top}: {shot}");
        }
    }

    /// Since 2026-12-17 (Hajun's): anywhere on a trough's floor you are
    /// swept down that slide from where you stand; on a platform or a pad,
    /// in the pond or in the air over a trough, you are not.
    #[test]
    fn standing_on_a_trough_sweeps_you_down_it_but_a_platform_or_a_pad_does_not() {
        if !island::TOWN_V2 {
            return;
        }
        let (slides, parts) = town();
        let named = || {
            parts
                .iter()
                .filter(|part| !part.skinned)
                .filter_map(|part| Some((part.material.as_deref()?, part.triangles.as_slice())))
        };
        let tubes = Tubes::read(named());
        for (index, slide) in slides.0.iter().enumerate() {
            let last = slide.marks.len() - 1;
            for mark in [3, 40, last / 3, last / 2, 2 * last / 3, last - 6, last] {
                let at = slide.marks[mark];
                // Where a rider lies, and on the trough's middle.
                assert!(tubes.under(at.at), "slide {index} mark {mark}: not on it at {}", at.at);
                assert!(tubes.under(at.middle + Vec3::Y * 0.02), "slide {index} mark {mark}: not on its middle");
                assert_eq!(slides.swept_at(at.at), Some((index as u8, mark)), "slide {index} mark {mark}");
                // Half a metre over it, in the air, nothing.
                assert!(!tubes.under(at.at + Vec3::Y * 0.5), "slide {index} mark {mark}: in the air");
            }
            // On its platform, by its mouth, where its bubble is: not swept.
            let mouth = slide.marks[0];
            for back in [1.0, 2.0, 3.0] {
                let on = mouth.middle.xz() - mouth.ahead() * back;
                assert!(!tubes.under(Vec3::new(on.x, slide.top, on.y)), "slide {index}: swept {back} m back on its platform");
            }
        }
        // On every pad's top, its middle: not swept.
        let mut pads = 0;
        for (material, corners) in named().filter(|(material, _)| island::is_material(material, PLATFORM)) {
            if Platform::of(corners).is_some() {
                continue;
            }
            let all = || corners.iter().flatten();
            let middle = all().map(|corner| corner.xz()).sum::<Vec2>() / all().count() as f32;
            let top = all().map(|corner| corner.y).fold(f32::NEG_INFINITY, f32::max);
            assert!(!tubes.under(Vec3::new(middle.x, top, middle.y)), "{material}: a pad at {middle} swept");
            pads += 1;
        }
        assert_eq!(pads, 19, "the pads");
        // In the pond's water, by nothing: not swept.
        assert!(!tubes.under(Vec3::new(0.0, 0.1, -15.0)));
        assert_eq!(slides.swept_at(Vec3::new(0.0, 0.1, -60.0)), None);
    }

    /// What your feet stand on decides, as a body is held up: under the
    /// middle of them, or with nothing there under the legs; a pad's or a
    /// platform's top wins over a trough's at its height.
    #[test]
    fn you_stand_on_a_trough_by_what_holds_you_up() {
        // Two triangles facing up: x from `x0` to `x1`, z from 0 to 10, at
        // `height`.
        let quad = |x0: f32, x1: f32, height: f32| {
            let corner = |x: f32, z: f32| Vec3::new(x, height, z);
            vec![
                [corner(x0, 0.0), corner(x0, 10.0), corner(x1, 0.0)],
                [corner(x1, 0.0), corner(x0, 10.0), corner(x1, 10.0)],
            ]
        };
        // A trough's floor from 0 to 2 m at 1 m up, a gap, and a pad from
        // 2.5 to 4 m at 1.2 m up; and a pad over the trough, from 0.5 to 1
        // m, at 1.15 m.
        let (trough, pad, low_pad) = (quad(0.0, 2.0, 1.0), quad(2.5, 4.0, 1.2), quad(0.5, 1.0, 1.15));
        let parts = [("waterslide_red", trough.as_slice()), ("waterslideplatform", pad.as_slice()), ("waterslideplatform.001", low_pad.as_slice())];
        let tubes = Tubes::read(parts.iter().copied());
        let at = |x: f32, y: f32| Vec3::new(x, y, 5.0);
        // On the trough.
        assert!(tubes.under(at(1.5, 1.0)));
        assert!(tubes.under(at(1.5, 1.08)));
        // In the air over it, or under it.
        assert!(!tubes.under(at(1.5, 1.5)));
        assert!(!tubes.under(at(1.5, 0.5)));
        // On the pad, and at its edge, the middle of you over the gap.
        assert!(!tubes.under(at(3.0, 1.2)));
        assert!(!tubes.under(at(2.4, 1.2)));
        // Perched on the trough's edge, the middle of you over the gap.
        assert!(tubes.under(at(2.1, 1.0)));
        // Out over the gap, held up by neither.
        assert!(!tubes.under(at(2.25, 1.0)));
        // On the pad over the trough; and on the trough under it.
        assert!(!tubes.under(at(0.75, 1.15)));
        assert!(tubes.under(at(0.75, 1.0)));
        // Nothing read, nothing stood on.
        assert!(!Tubes::default().under(at(1.5, 1.0)));
    }

    /// Shot out of the end, you are down once you land, or once you stand
    /// on anything but the trough with no landing counted; you lie there
    /// [`LIES_AFTER`], and then get up, yours again.
    #[test]
    fn shot_out_you_lie_where_you_came_down_and_then_get_up() {
        use std::time::Duration;
        let corner = |x: f32, z: f32| Vec3::new(x, 1.0, z);
        let trough = [[corner(0.0, 0.0), corner(0.0, 10.0), corner(2.0, 0.0)], [corner(2.0, 0.0), corner(0.0, 10.0), corner(2.0, 10.0)]];
        let mut world = World::new();
        world.insert_resource(Tubes::read([("waterslide_red", trough.as_slice())].into_iter()));
        world.init_resource::<Time>();
        world.init_resource::<Online>();
        world.init_resource::<Driving>();
        world.init_resource::<Messages<Ask>>();
        let land = world.register_system(land);
        let frame = |world: &mut World, secs: f32| {
            world.resource_mut::<Time>().advance_by(Duration::from_secs_f32(secs));
            world.run_system(land).expect("it runs");
        };
        let shot = |at: Vec3, aloft: f32| {
            (
                Player,
                Venue::Town,
                Transform::from_translation(at),
                PlayerJump { aloft, ..default() },
                Lying::begun(),
                Frozen { placed: false },
                Shot { landings: 0, secs: 0.0, down: None },
            )
        };
        let down = |world: &World, you: Entity| world.get::<Shot>(you).and_then(|shot| shot.down);
        // Stood on the trough's last bit as you are shot, frame after
        // frame: not down.
        let you = world.spawn(shot(Vec3::new(1.0, 1.0, 5.0), 0.0)).id();
        for _ in 0..5 {
            frame(&mut world, 0.02);
        }
        assert_eq!(down(&world, you), None);
        // Off it into the water in one long frame, never in the air: down.
        world.get_mut::<Transform>(you).expect("a body").translation = Vec3::new(5.0, 0.1, 5.0);
        frame(&mut world, 0.15);
        let came = down(&world, you).expect("down");
        assert!((came - 0.25).abs() < 1e-4, "{came}");
        // Lying there until LIES_AFTER on, then up and yours again.
        frame(&mut world, LIES_AFTER - 0.05);
        assert!(world.get::<Shot>(you).is_some() && world.get::<Frozen>(you).is_some());
        assert!(world.get::<Lying>(you).expect("lying").down);
        frame(&mut world, 0.1);
        assert!(world.get::<Shot>(you).is_none() && world.get::<Frozen>(you).is_none());
        assert!(!world.get::<Lying>(you).expect("getting up").down);
        world.despawn(you);
        // In the air, over anything: down only once you land.
        let you = world.spawn(shot(Vec3::new(5.0, 3.0, 5.0), 0.1)).id();
        for _ in 0..5 {
            frame(&mut world, 0.02);
        }
        assert_eq!(down(&world, you), None);
        world.get_mut::<PlayerJump>(you).expect("a body").landings = 1;
        frame(&mut world, 0.02);
        assert!(down(&world, you).is_some());
        world.despawn(you);
        // Never down at all: up the longest a shot may be and LIES_AFTER on.
        let you = world.spawn(shot(Vec3::new(5.0, 3.0, 5.0), 0.1)).id();
        frame(&mut world, LONGEST_SHOT + 0.05);
        assert!(down(&world, you).is_some());
        frame(&mut world, LIES_AFTER + 0.05);
        assert!(world.get::<Shot>(you).is_none());
    }

    #[test]
    fn the_ride_goes_on_from_mark_to_mark_and_stops_at_the_end() {
        if !island::TOWN_V2 {
            return;
        }
        let (slides, _) = town();
        let slide = &slides.0[0];
        assert_eq!(slide.at(-1.0), slide.marks[0]);
        assert_eq!(slide.at(0.0).at, slide.marks[0].at);
        assert_eq!(slide.at(slide.secs() + 5.0), slide.marks[slide.marks.len() - 1]);
        let (one, two) = (slide.marks[40], slide.marks[41]);
        let half = slide.at((one.secs + two.secs) * 0.5);
        assert!(half.at.distance(one.at.lerp(two.at, 0.5)) < 1e-4);
        // Someone else's body is drawn at the mark nearest it, looked for
        // round their last, and anywhere if that is far off.
        assert_eq!(slide.nearest(slide.marks[100].at + Vec3::Y * 0.1, 90), 100);
        assert_eq!(slide.nearest(slide.marks[100].at, 0), 100);
        assert_eq!(slide.nearest(slide.marks[3].at, slide.marks.len() - 1), 3);
    }

    #[test]
    fn the_water_lies_on_each_trough_s_floor_and_runs_its_length() {
        if !island::TOWN_V2 {
            return;
        }
        let (slides, parts) = town();
        let named = || {
            parts
                .iter()
                .filter(|part| !part.skinned)
                .filter_map(|part| Some((part.material.as_deref()?, part.triangles.as_slice())))
        };
        let chutes: Vec<[Vec3; 3]> = named()
            .filter(|(material, _)| material.starts_with(CHUTE) && !island::is_material(material, PLATFORM))
            .flat_map(|(_, corners)| corners.iter().copied())
            .collect();
        let floors = Floors::of(&chutes);
        let sheets = slides.waters(named());
        assert_eq!(sheets.len(), slides.0.len());
        for (sheet, slide) in sheets.iter().zip(&slides.0) {
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) = sheet.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("no positions");
            };
            assert!(!at.is_empty() && at.len() % 5 == 0);
            // Each row in its own trough, about the middle of its floor
            // (which is evened out down the ride), and none passing over or
            // under it; and all but a very few of its corners just over a
            // floor of it, wherever the trough curves.
            let mut off_the_floor = 0;
            for (row, five) in at.chunks(5).enumerate() {
                let mark = slide.marks[row * WATER_ROWS_EVERY];
                assert!((five[2][1] - mark.middle.y).abs() < 0.25, "row {row}: {} by {}", five[2][1], mark.middle.y);
                for &corner in five {
                    let corner = Vec3::from(corner);
                    let under = corner.y - WATER_UP;
                    if floors.lowest(corner.xz(), under - 0.005, under + 0.005).is_none() {
                        off_the_floor += 1;
                    }
                }
            }
            assert!(off_the_floor * 50 < at.len(), "{off_the_floor} of {} off the floor", at.len());
            // The whole of it no more than a few thousand triangles.
            assert!(sheet.indices().is_some_and(|indices| indices.len() / 3 < 3000));
        }
    }

    #[test]
    fn lying_back_the_head_is_behind_and_up_the_slope_and_the_face_up_off_the_wall() {
        let rest = Transform::default();
        let mut lying = Lying::begun();
        lying.share = 1.0;
        // On the level: flat on its back, its middle where the rider is,
        // LIFT off the floor, its head behind, its face up.
        let flat = laid(&lying, &rest);
        let middle = flat.transform_point(Vec3::Y * MIDDLE);
        assert!(middle.distance(Vec3::Y * LIFT) < 1e-4, "{middle}");
        let head = flat.transform_point(Vec3::Y * 1.6);
        assert!(head.z > 0.7 && (head.y - LIFT).abs() < 1e-3, "{head}");
        assert!((flat.rotation * Vec3::NEG_Z).dot(Vec3::Y) > 0.999);
        // Down a slope, the head is up it.
        lying.pitch = 0.3;
        let head = laid(&lying, &rest).transform_point(Vec3::Y * 1.6);
        assert!(head.y > LIFT + 0.2 && head.z > 0.6, "{head}");
        // Tipped to its left, up the right hand wall, its face looks left.
        lying.pitch = 0.0;
        lying.roll = 0.5;
        let face = laid(&lying, &rest).rotation * Vec3::NEG_Z;
        assert!(face.x < -0.4 && face.y > 0.8, "{face}");
        // On its feet, as it stands.
        lying.share = 0.0;
        assert_eq!(laid(&lying, &rest), rest);
    }

    #[test]
    fn a_curve_throws_the_limbs_out_and_they_swing_back() {
        // A curve to the left throws them to the right: the right arm out
        // further, the left arm in.
        let mut lying = Lying::begun();
        lying.share = 1.0;
        let still = |lying: &Lying, kind| limb(kind, 0.0, lying);
        let (left, right) = (still(&lying, WalkBoneKind::ArmL), still(&lying, WalkBoneKind::ArmR));
        lying.sway = 0.4;
        let (left_thrown, right_thrown) = (still(&lying, WalkBoneKind::ArmL), still(&lying, WalkBoneKind::ArmR));
        let out = |turn: Quat| (turn * Vec3::NEG_Y).x;
        assert!(out(right_thrown) > out(right) && out(left_thrown) > out(left));
        // Arms out to the sides: away from the body either way.
        assert!(out(left) < -0.5 && out(right) > 0.5);
        // On its feet, every limb stands as it does.
        lying.share = 0.0;
        for kind in [WalkBoneKind::ArmL, WalkBoneKind::ArmR, WalkBoneKind::ThighL, WalkBoneKind::ThighR, WalkBoneKind::ShinL] {
            assert!(limb(kind, 0.3, &lying).angle_between(crate::stood(0.3)) < 1e-5);
        }
    }

    #[test]
    fn the_bubble_is_offered_on_the_platform_by_the_mouth_alone() {
        if !island::TOWN_V2 {
            return;
        }
        let (slides, _) = town();
        for slide in &slides.0 {
            let mouth = slide.marks[0].middle;
            let tip = slide.tip();
            assert!(tip.y > mouth.y + 1.0 && tip.xz() == mouth.xz());
            // The mouth is at the platform's rim, within reach from on it.
            assert!((mouth.y - slide.top).abs() < FEET_ABOVE);
        }
    }
}
