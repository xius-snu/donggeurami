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
//! round and down into the pond, with small pads to jump up from one to the
//! next (the highest's trough sunk a metre, its walls' tops level with its
//! platform). **As he changed them on the evening of 2026-12-17** ("i
//! updated roundtownmapv2 the waterslides. make the slides work well
//! (including the whirlpool), to the same quality (better) as before"): the
//! pads are of the troughs' own materials, the slides' colours, and are
//! told from a trough by their size ([`Piece`]); the two taller troughs go
//! up over rises on their way down, the middle one seven and a half metres
//! at once; and the highest ends in a **whirlpool**, a bowl eleven metres
//! across with a hole in the middle of its floor ([`Bowl`]): out of the
//! trough's end a rider goes on to the bowl's wall and round the bowl two
//! and a half times, up the wall at first and then in across the floor,
//! slowing all the way, and down the hole, to fall out of it into the pond
//! ([`Slide::whirl`]); the bowl has water of its own, its streaks winding in
//! to the hole, and a column of it falls out of the hole to the pond
//! ([`pool`]); and standing in the bowl you are swept round it as a trough
//! sweeps you down.
//!
//! Nothing of where they go is kept by hand. As the town spawns, each trough
//! is followed down from its platform's rim, a quarter of a metre at a time,
//! along the middle between its two walls, to where it ends ([`trace`]), and
//! its line is kept ([`Slide`], [`Mark`]): where it goes, how it slopes,
//! curves and bends, and where its floor is from wall to wall.
//!
//! **Each ride is worked out as it goes, and no two are alike** (since the
//! night of 2026-12-17, Hajun's, with the slides on his phone: "each time ur
//! ride it, it needs some variation so it doesnt feel like ur just watching
//! a recording", "the limbs/body rotation/etc could be more different each
//! time. the goal is reridability, which requires a reason to ride it over
//! and over again"; until then every ride played back the one worked out as
//! the town loaded): [`Ride::step`] moves a rider on each frame, by the
//! slope under them, a little friction and drag, and **the water's push**
//! ([`PUSH`]; his: "increase the acceleration of the water power so u become
//! faster, especially for the red slide it needs more momentum near that
//! trough for it to go up that slope again in a natural way"), so that a
//! rise is topped by the speed the dip before it gave; across the trough,
//! up the outer wall of a curve and back, weaving a little; off the floor
//! where it falls away under them faster than they fall; and round, turned
//! a little by the curves and freely in the whirlpool's bowl. What differs
//! from ride to ride is thrown as it begins ([`Thrown`]): **head or feet
//! first, on the front or the back** (his: "going down on ur back
//! forward/background/front/back (randomly each time)"; never as the ride
//! before), how hard the water pushes, how far they weave, whether and
//! where they roll over, how fast they turn round the bowl, and **what
//! their limbs do** ([`Limbs`]; his: "ye the limb animation could even be a
//! bit like absurd sometimes."), a starfish going slower for it and a
//! pencil faster.
//!
//! **A ride from a trough's mouth begins slowly** (his: "make the start of
//! the slide animation much slower more animated like how waterpark
//! simulator game does it", "the goal of the slower animated start is to
//! build anticipation, like usually rollercoaster is sooo slow at the
//! top/start cuz the anticipation is the fun part too"; [`Start`],
//! [`TOP`]): you lie down, push yourself along two to four times, and the
//! water has you from the last push, coming on over a second and more. Set
//! down on a trough anywhere further along (his: "which is fine if u jumped
//! in like the middle or from the bottom of the slide") you go on at once,
//! at the speed a ride comes there with.
//!
//! Standing anywhere on a trough, you are swept down it from there
//! (since 2026-12-17, Hajun's: "the slide tubes shouldnt be able to be
//! climbed", [`SWEPT`], [`sweep`]): you step off a platform into its chute's
//! mouth to ride it from the top, and nothing of a trough can be climbed,
//! the pads the only way up. Until then a bubble hung over the mouth to tap
//! (`bubble::Says::Slide`), off since ([`OFFERED`]). Then you lie in it and
//! are carried down (`crate::Carried`, your stick and your jump deaf
//! meanwhile, `crate::Frozen`), the camera coming round behind you as it
//! does behind your car (`crate::ride_the_car`), and shot out of the end
//! into the pond at the speed you came down at, no faster than keeps you in
//! the pond ([`MOST_SHOT`]), to fall and land as a knocked body does; and
//! once down, you lie there a moment (since 2026-12-17, Hajun's:
//! [`LIES_AFTER`]) and are yours again. Like a ragdoll, cheaply (mine): no
//! physics but a few numbers a rider. The body is laid along the chute and
//! up its wall, and its limbs swing on springs of their own, thrown out by
//! the curves and jolted as the slope changes ([`Lying`]).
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
//! as you left its end); where you are and which way you are turned come as
//! anyone's do, so that they see the ride you have: its pace and its slow
//! start, where you are across the trough, how you turn. Whether you are on
//! your front goes in the slide's number ([`ON_THE_FRONT`]), and what your
//! limbs do is thrown from a number their device comes to as yours does
//! ([`Style::seed`]): nothing new is sent, and the server is as it was.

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
use crate::clock::TownClock;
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
/// jump up by, of the same material until his export of the evening of
/// 2026-12-17, are a metre across.
const PLATFORM_WIDE: f32 = 3.0;
/// Since that export the pads are of the troughs' own materials, the
/// slides' colours: a pad is a part of the slides narrower than this across
/// the ground, in metres (they are a metre across; a trough is twenty and
/// more).
const PAD_WIDE: f32 = 2.0;
/// A whirlpool's bowl (his, of the same export: the highest slide ends in
/// one): a part of the slides with a wide level floor, more than this many
/// square metres of it facing straight up ([`LEVEL`]; the bowl's two
/// materials have 38 each, no trough more than 5), and parts whose floors'
/// middles are within [`SAME_BOWL`] of each other are one bowl.
const BOWL_FLOOR: f32 = 15.0;
const LEVEL: f32 = 0.995;
const SAME_BOWL: f32 = 2.0;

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
/// within this of the lowest, in metres (never up to a wall's top). (0.3
/// until his export of 2026-12-17, whose highest slide drops at sixty
/// degrees, where two floors a hand apart are 0.32 m one over the other.)
const SEEN_OVER: f32 = 0.45;
/// The end: the floor rising more than this at a step, or a wall missing
/// this many steps together. (A quarter of a metre until Hajun's export of
/// 2026-12-17, whose two taller slides go up over rises on the way down,
/// as steeply as they go along, and where the lower of two overlapping
/// floors ends on one the step up is that and the gap between them.)
const MOST_RISE: f32 = 0.6;
/// A trough's end is closed round, and the floor up the inside of that is
/// no part of the ride: what rises to the end from the lowest point of its
/// last few steps, by more than this, is left off it; and so are its last
/// points with a wall missing, where its middle is not known.
const END_STEPS: usize = 12;
const END_RISE: f32 = 0.1;
const OPEN: u32 = 3;
/// How many points either side a point of the trough's middle, a curve's
/// sharpness, how far across a rider is and how they are tipped are each
/// evened out over.
const MIDDLE_EVEN: usize = 4;
const CURVE_EVEN: usize = 4;
const ACROSS_EVEN: usize = 6;
const ROLL_EVEN: usize = 4;
/// And how many either side how fast a trough steepens is.
const BEND_EVEN: usize = 3;

// ------------------------------------------------------------- the ride

/// How a rider goes down a slide (all mine). **Since the night of
/// 2026-12-17 it is worked out as they go, frame by frame, each ride by
/// itself** ([`Ride::step`]; Hajun, 2026-12-17: "is the slide animation
/// like premade? so its doing the same sliding down animation each time?
/// or is it like real simulation each time?", "each time ur ride it, it
/// needs some variation so it doesnt feel like ur just watching a
/// recording"): until then each ride played back the one worked out as the
/// town loaded.
/// Pulled down the slope at this, in m/s²: the world's 9.81 two and a
/// quarter times over, which is his "make the water slide 1.5x stronger(?)
/// so its faster" of that morning, a ride half as fast again in two thirds
/// of the time; less this share of the pull lost to the wet plastic's
/// friction, and this share of their speed's square a metre to the water
/// and the air.
const PULL: f32 = 22.0;
const FRICTION: f32 = 0.05;
const DRAG: f32 = 0.012;
/// **And the water pushes them on, at this, in m/s²**, down, along the
/// level and up (Hajun, 2026-12-17: "increase the acceleration of the water
/// power so u become faster, especially for the red slide it needs more
/// momentum near that trough for it to go up that slope again in a natural
/// way - rn that red slide trough -> local peak part is a bit fakelike cuz
/// it doesnt look like enough speed for it to be able to go up like
/// that"): the red slide's dip is come through at 23 m/s and its rise
/// topped at 12 or so, slowing all the way up as anything thrown up a
/// slope does, where until then a rider ran out of speed two thirds of the
/// way up and was carried over the top at a crawl. Each ride's push is its
/// own, by this share either way ([`Thrown::power`]).
const PUSH: f32 = 4.0;
const PUSH_VARIES: f32 = 0.13;
/// The speed a ride is reckoned from at a trough's mouth, as the last push
/// of its start leaves a rider ([`Start`]); never slower than the next once
/// the water has them, nor faster than the last; and up a rise, where the
/// trough climbs more steeply than [`A_RISE`], in radians, never slower
/// than [`CARRIED_UP`]: nobody set down on a rise stops on it or slides
/// back (no ride from the top comes near it).
const PUSH_OFF: f32 = 1.8;
const SLOWEST: f32 = 1.5;
const FASTEST: f32 = 30.0;
const CARRIED_UP: f32 = 5.0;
const A_RISE: f32 = 0.08;
/// Out of a trough's end a rider is shot no faster than this, in metres a
/// second, the water at its end taking the rest (mine: at it they come
/// down a metre and a half short of the pond's rim).
const MOST_SHOT: f32 = 18.0;
/// Across the trough (mine): a rider is drawn toward where the curve would
/// hold them at the speed they go ([`TROUGH_RADIUS`]) as by a spring, this
/// stiff and this damped, so that they swing up a wall into a curve and
/// back across out of it; and weave a little besides, each ride its own
/// ([`Thrown::weaves`]).
const ACROSS_SPRING: f32 = 30.0;
const ACROSS_DAMPING: f32 = 3.5;
/// Off the floor (mine): where the trough falls away under a rider faster
/// than they fall, they leave it, by this share of what a body would, in
/// metres and no further than the next, and come down on it again.
const HOP: f32 = 0.45;
const MOST_HOP: f32 = 0.5;
/// Turned from the way they go (mine): a rider lies along the trough, feet
/// or head first as the ride throws, pulled round to that as by a spring,
/// this stiff and this damped, and turned a little by how fast they cross
/// the trough, this many radians for each metre a second and no more than
/// the next; and round a whirlpool's bowl they turn freely, as fast as the
/// ride throws ([`Thrown::whirls`]), taking it up at this rate a second.
const SPIN_SPRING: f32 = 60.0;
const SPIN_DAMPING: f32 = 11.0;
const YAW_PER_OUTING: f32 = 0.18;
const MOST_YAW: f32 = 0.4;
const SPIN_TAKES_UP: f32 = 2.0;
/// How fast a body rolls over, from its back onto its front or back again,
/// in radians a second ([`Thrown::rolls`]).
const ROLLS_AT: f32 = 9.0;

// ------------------------------------------------------------ the start

/// Set off within this far of a trough's mouth, in metres, a ride begins
/// slowly (Hajun, 2026-12-17: "make the start of the slide animation much
/// slower more animated like how waterpark simulator game does it. rn when
/// u get on the slide it starts right away, which is fine if u jumped in
/// like the middle or from the bottom of the slide, but if its near the
/// beginning of the slide, it should be animated"; "the goal of the slower
/// animated start is to build anticipation, like usually rollercoaster is
/// sooo slow at the top/start cuz the anticipation is the fun part too";
/// how, mine): you lie down over [`LIES_DOWN`] seconds, head or feet first
/// as the ride throws, drifting at [`DRIFTS`] metres a second; then push
/// yourself along, as many times as the ride throws ([`Start`]), each push
/// [`A_PUSH`] seconds long, with a rest after it; the last push is not let
/// die away, and from its middle the water has you, its own push coming on
/// over [`WATER_COMES_ON`] seconds from [`WATER_FROM`] of itself, so that
/// the first metres are the slope's doing, and slow, and the drop takes you
/// as the trough steepens. The limbs are the start's own that long, and
/// the ride's over [`START_LETS_GO`] seconds after.
const TOP: f32 = 4.0;
const LIES_DOWN: f32 = 0.55;
const DRIFTS: f32 = 0.25;
const A_PUSH: f32 = 0.42;
const WATER_COMES_ON: f32 = 1.4;
const WATER_FROM: f32 = 0.2;
const START_LETS_GO: f32 = 0.4;

/// How a curve carries a rider up the outer wall (mine): as a ball in a
/// round trough of this radius would be, in metres, up to this angle, in
/// radians, and never nearer a wall than this.
const TROUGH_RADIUS: f32 = 0.8;
const MOST_BANK: f32 = 1.0;
const OFF_THE_WALL: f32 = 0.2;
/// How far a rider is tipped to lie on the floor at most, in radians.
const MOST_ROLL: f32 = 1.1;
/// The whirlpool (since 2026-12-17, Hajun's bowl; how it is ridden mine, as
/// a water park's bowl is): out of the trough's end a rider goes straight
/// on across the bowl to its wall and round the bowl this many times, first
/// up its wall, this far out over the floor's edge, in metres, and then in
/// across its floor to the hole in its middle, keeping out the longer the
/// higher [`WHIRL_KEEPS_OUT`] is; eased onto that line from the way the
/// trough left them over this many metres; slowing all the way, as water slows anything, to this speed at
/// the hole, in metres a second; down which they go, sinking this far into
/// it as they come to its middle and then straight down this many steps
/// more, and are let go of, to fall into the pond under it.
const WHIRL_TURNS: f32 = 2.5;
const WHIRL_UP_THE_WALL: f32 = 0.3;
const WHIRL_KEEPS_OUT: f32 = 1.5;
const WHIRL_EASES_IN: f32 = 5.0;
const WHIRL_ENDS_AT: f32 = 4.5;
const DRAIN_SINKS: f32 = 0.5;
const DRAIN_STEPS: usize = 4;
/// How steeply a rider is tipped going down the hole, at most, in radians.
const MOST_DIVE: f32 = 1.35;
/// How far either side of a rider the floor is looked at, to tip them.
const ROLL_SPAN: f32 = 0.15;
/// Round a whirlpool's bowl the camera looks down on you at least this
/// steeply, in radians (mine: riding behind you as it does down a trough,
/// at the tilt the game opens with, the bowl's wall is between it and you
/// all the way round, and you are not seen at all): from this long before
/// you come into the bowl, in seconds, until you begin to sink into the
/// hole, when it comes back to the tilt it had. And from this near the
/// hole's edge, in metres, the way it looks is held: round the hole a rider
/// turns faster than a camera should be swung.
pub(crate) const LOOKED_DOWN_ON: f32 = 1.1;
const LOOKS_AHEAD: f32 = 0.5;
const HELD_BY_THE_HOLE: f32 = 0.5;

// ------------------------------------------------------------- the pose

/// How far up a body its middle is, which lies where the rider is
/// (`rest`'s lying middle), and how high over the floor its middle lies, on
/// its back, in metres (`arena::squash`'s sleeper's).
const MIDDLE: f32 = 0.82;
const LIFT: f32 = 0.2;
/// How long it takes to lie down, set down on a slide anywhere but its
/// top ([`LIES_DOWN`], there), and to get up, in seconds.
const EASE_SECS: f32 = 0.2;
/// How far a limb swings out for each g a curve throws it by, and up for
/// each radian a second the slope steepens, in radians; how stiffly it is
/// pulled back and how quickly it stops swinging; how far and how fast it
/// flutters besides ([`Limbs::flutters`]); and how hard coming down on the
/// floor out of a hop throws them up.
const SWAY_PER_G: f32 = 0.35;
const LIFT_PER_STEEPENING: f32 = 0.25;
const MOST_SWING: f32 = 0.7;
const SPRING: f32 = 70.0;
const DAMPING: f32 = 7.0;
const FLUTTER: f32 = 0.12;
const FLUTTER_RATE: f32 = 15.0;
const JOLT: f32 = 6.0;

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
const ON_THE_SLIDE: f32 = 2.0;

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
/// The whirlpool's water (mine): one sheet over the bowl's floor, short of
/// its hole's and its floor's edges by [`WATER_SHORT`], this many streaks
/// side by side from its edge in, each winding in this many streaks' width
/// a turn, so that they spiral in to the hole the way a rider goes; so
/// many corners round and rings out; and falling out of the hole to the
/// pond, a column this much narrower than the hole, in metres, of this many
/// streaks round, fading to this share as it comes down to the water,
/// which lies this high.
const BOWL_ARMS: usize = 12;
const ARM_SWEEPS: f32 = 0.6;
const ARM_ACROSS: usize = 4;
const BOWL_RINGS: usize = 16;
const BOWL_ROUND: usize = 48;
const DRAIN_NARROWER: f32 = 0.1;
const DRAIN_LANES: f32 = 6.0;
const DRAIN_FADES_TO: f32 = 0.25;
const POND: f32 = 0.5;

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

/// What a part of the slides is: a trough to ride down, something to stand
/// on (a platform or a pad), or a whirlpool's bowl.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Piece {
    Trough,
    Stand,
    Bowl,
}

impl Piece {
    /// What the part of this `material` whose triangles are `corners` is,
    /// if it is a part of the slides at all: by its material a platform or
    /// a pad of before 2026-12-17, and by its shape a pad since
    /// ([`PAD_WIDE`]), a bowl ([`BOWL_FLOOR`]) or a trough.
    fn of(material: &str, corners: &[[Vec3; 3]]) -> Option<Self> {
        if !material.starts_with(CHUTE) {
            return None;
        }
        if island::is_material(material, PLATFORM) {
            return Some(Self::Stand);
        }
        let all = || corners.iter().flatten();
        let low = all().fold(Vec2::INFINITY, |low, corner| low.min(corner.xz()));
        let high = all().fold(Vec2::NEG_INFINITY, |high, corner| high.max(corner.xz()));
        if !((high - low).max_element() >= PAD_WIDE) {
            return Some(Self::Stand);
        }
        let level: f32 = level(corners).map(|[a, b, c]| (b - a).cross(c - a).length() * 0.5).sum();
        Some(if level > BOWL_FLOOR { Self::Bowl } else { Self::Trough })
    }
}

/// Those of `corners` that face straight up ([`LEVEL`]).
fn level(corners: &[[Vec3; 3]]) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    corners.iter().copied().filter(|&[a, b, c]| (b - a).cross(c - a).normalize_or_zero().y > LEVEL)
}

/// The triangles of every part of `parts` that is a `piece` of the slides.
fn pieces<'a>(parts: impl Iterator<Item = (&'a str, &'a [[Vec3; 3]])>, piece: Piece) -> Vec<[Vec3; 3]> {
    parts
        .filter(|&(material, corners)| Piece::of(material, corners) == Some(piece))
        .flat_map(|(_, corners)| corners.iter().copied())
        .collect()
}

/// A whirlpool's bowl, which a trough ends in: the middle of its floor,
/// across the ground; how far out from it the hole in its floor reaches,
/// and its floor; and how high the floor is at each, in metres.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Bowl {
    middle: Vec2,
    inner: f32,
    outer: f32,
    low: f32,
    high: f32,
}

impl Bowl {
    /// The bowl the triangles `corners` are, by its level floor.
    fn of(corners: &[[Vec3; 3]]) -> Option<Self> {
        let floor: Vec<Vec3> = level(corners).flatten().collect();
        let low = floor.iter().fold(Vec2::INFINITY, |low, corner| low.min(corner.xz()));
        let high = floor.iter().fold(Vec2::NEG_INFINITY, |high, corner| high.max(corner.xz()));
        let middle = (low + high) * 0.5;
        if !middle.is_finite() {
            return None;
        }
        let out = |corner: &Vec3| corner.xz().distance(middle);
        let inner = floor.iter().map(out).fold(f32::INFINITY, f32::min);
        let outer = floor.iter().map(out).fold(0.0, f32::max);
        // How high its floor is at its hole and at its edge.
        let at = |radius: f32| {
            let near = floor.iter().filter(|corner| (out(corner) - radius).abs() < 0.05).map(|corner| corner.y);
            near.clone().sum::<f32>() / near.count().max(1) as f32
        };
        (outer > inner + 1.0).then(|| Self {
            middle,
            inner,
            outer,
            low: at(inner),
            high: at(outer),
        })
    }

    /// The bowls of the parts of a town, each with its floors.
    fn read<'a>(parts: impl Iterator<Item = (&'a str, &'a [[Vec3; 3]])>) -> Vec<(Self, Floors)> {
        let mut found: Vec<(Vec2, Vec<[Vec3; 3]>)> = Vec::new();
        for (_, corners) in parts.filter(|&(material, corners)| Piece::of(material, corners) == Some(Piece::Bowl)) {
            let floor = || level(corners).flatten();
            let middle = (floor().fold(Vec2::INFINITY, |low, corner| low.min(corner.xz())) + floor().fold(Vec2::NEG_INFINITY, |high, corner| high.max(corner.xz()))) * 0.5;
            match found.iter_mut().find(|(at, _)| at.distance(middle) < SAME_BOWL) {
                Some((_, all)) => all.extend_from_slice(corners),
                None => found.push((middle, corners.to_vec())),
            }
        }
        found.into_iter().filter_map(|(_, corners)| Some((Self::of(&corners)?, Floors::of(&corners)))).collect()
    }

    /// How high its floor is `radius` out from its middle, from its hole's
    /// edge to its own.
    fn floor(&self, radius: f32) -> f32 {
        let share = ((radius - self.inner) / (self.outer - self.inner)).clamp(0.0, 1.0);
        self.low + (self.high - self.low) * share
    }

    /// Whether a ride that ends at `end` ends in it: over its floor or by
    /// its wall, no lower than its floor.
    fn takes(&self, end: Vec3) -> bool {
        end.xz().distance(self.middle) < self.outer + 1.5 && (self.low - 0.5..self.low + 3.0).contains(&end.y)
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
    // Its last points with a wall missing, and what goes up the inside of
    // its closed end: left off.
    let loose = (opened.min(OPEN - 1) as usize).min(traced.len());
    traced.truncate(traced.len() - loose);
    let tail = traced.len().saturating_sub(END_STEPS);
    let lowest = (tail..traced.len()).min_by(|&a, &b| traced[a].middle.y.total_cmp(&traced[b].middle.y));
    if let (Some(lowest), Some(end)) = (lowest, traced.last()) {
        if end.middle.y - traced[lowest].middle.y > END_RISE {
            traced.truncate(lowest + 1);
        }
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

/// How many points across a trough its floor's height is kept at, for each
/// mark, from as far to a rider's left as they may lie to as far to their
/// right ([`Mark::lies`]).
const ACROSS: usize = 9;

/// How fast someone going at `speed` down a slope of `pitch`, in radians
/// down, gains speed, in m/s²: the slope's pull less its friction, the
/// water's `push`, and less `drag` of their speed's square.
fn pull(pitch: f32, speed: f32, push: f32, drag: f32) -> f32 {
    let (sin, cos) = pitch.sin_cos();
    PULL * (sin - FRICTION * cos) + push - drag * speed * speed
}

/// A point of a slide's line, every [`STEP`] down it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Mark {
    /// The middle of the trough's floor here.
    middle: Vec3,
    /// Where a rider is who came down from the mouth as a ride is reckoned
    /// ([`Mark::speed`]): on the floor, out from its lowest point by the
    /// curve.
    pub(crate) at: Vec3,
    /// The way down it, as a yaw: the way a rider goes.
    pub(crate) yaw: f32,
    /// How steeply it goes down here, in radians, and how far that rider is
    /// tipped to their left to lie on the floor.
    pitch: f32,
    roll: f32,
    /// How fast a ride reckoned from the mouth goes here, in metres a
    /// second, and how long after the mouth it is here: what someone set
    /// down here sets off at, and what each ride of its own comes near.
    pub(crate) speed: f32,
    pub(crate) secs: f32,
    /// How hard the curve here throws that rider to their right, in g (of
    /// the slide's own pull, [`PULL`]).
    thrown: f32,
    /// How far it is from the trough's middle here to either wall, in
    /// metres ([`WALL`]).
    half: f32,
    /// How far down the line from the mouth this is, in metres.
    gone: f32,
    /// How sharply the trough turns here, to the left, in radians a metre,
    /// and how fast its floor falls away, steepening, in radians a metre.
    curve: f32,
    bend: f32,
    /// Across it: how far to the right of its middle its lowest point is,
    /// how far either side of the middle a rider may lie, in metres
    /// (nothing, round a whirlpool, whose line is the ride), and its
    /// floor's height at [`ACROSS`] points from that far left to that far
    /// right.
    bottom: f32,
    room: f32,
    floor: [f32; ACROSS],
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
            gone: lerp(self.gone, other.gone),
            curve: lerp(self.curve, other.curve),
            bend: lerp(self.bend, other.bend),
            bottom: lerp(self.bottom, other.bottom),
            room: lerp(self.room, other.room),
            floor: std::array::from_fn(|index| lerp(self.floor[index], other.floor[index])),
        }
    }

    /// The way down here, across the ground.
    pub(crate) fn ahead(&self) -> Vec2 {
        Vec2::new(-self.yaw.sin(), -self.yaw.cos())
    }

    /// To a rider's right here, across the ground.
    fn right(&self) -> Vec2 {
        Vec2::new(self.yaw.cos(), -self.yaw.sin())
    }

    /// Where someone lies who is `out` to the right of the trough's middle
    /// here, in metres, no further than they may be: on its floor there,
    /// and how far they are tipped to their left to lie on it. Round a
    /// whirlpool, on its line.
    fn lies(&self, out: f32) -> (Vec3, f32) {
        if self.room < 0.01 {
            return (self.at, self.roll);
        }
        let out = out.clamp(-self.room, self.room);
        let gap = 2.0 * self.room / (ACROSS - 1) as f32;
        let spot = (out + self.room) / gap;
        let before = (spot.floor() as usize).min(ACROSS - 2);
        let share = spot - before as f32;
        let height = self.floor[before] + (self.floor[before + 1] - self.floor[before]) * share;
        // How the floor slopes across at each of the two points, by those
        // either side of it, and between them.
        let slope = |index: usize| {
            let (low, high) = (index.saturating_sub(1), (index + 1).min(ACROSS - 1));
            (self.floor[high] - self.floor[low]) / ((high - low) as f32 * gap)
        };
        let across = slope(before) + (slope(before + 1) - slope(before)) * share;
        let there = self.middle.xz() + self.right() * out;
        (Vec3::new(there.x, height, there.y), across.atan().clamp(-MOST_ROLL, MOST_ROLL))
    }

    /// How far to the right of the trough's middle here `at` is, in metres.
    fn out_at(&self, at: Vec3) -> f32 {
        (at.xz() - self.middle.xz()).dot(self.right())
    }

    /// Which way is up off the floor for someone lying here tipped `roll`
    /// to their left.
    fn up(&self, roll: f32) -> Vec3 {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_z(roll) * Quat::from_rotation_x(-self.pitch) * Vec3::Y
    }
}

/// One of the town's water slides: its platform's top, and its line, a
/// [`Mark`] every [`STEP`] from its mouth to its end.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Slide {
    pub(crate) top: f32,
    pub(crate) marks: Vec<Mark>,
    /// The whirlpool its trough ends in, if it does.
    whirl: Option<Whirl>,
}

/// The end of a ride in a whirlpool: the first of its marks that is in the
/// bowl, which way round a rider goes (1 from x round toward z), and the
/// bowl.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Whirl {
    from: usize,
    turn: f32,
    bowl: Bowl,
    /// The first of its marks near the hole, from which the way the camera
    /// looks is held ([`HELD_BY_THE_HOLE`]), and the first over the hole,
    /// where a rider begins to sink into it.
    held: usize,
    sinks: usize,
    /// How far down the slide's line the bowl begins, in metres, and what
    /// share of their speed a rider loses to each metre round it
    /// ([`WHIRL_ENDS_AT`]).
    starts: f32,
    slows: f32,
}

impl Slide {
    /// The line down what of `floors` was followed as `traced`, from the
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
        // How sharply it turns, to the left, in radians a metre; and how
        // fast it steepens.
        let curves: Vec<f32> = (0..points.len())
            .map(|index| {
                let (from, to) = (index.saturating_sub(CURVE_EVEN), (index + CURVE_EVEN).min(last));
                let run: f32 = (from..to).map(|at| points[at].0.xz().distance(points[at + 1].0.xz())).sum();
                wrap_angle(yaws[to] - yaws[from]) / run.max(1e-6)
            })
            .collect();
        let bends: Vec<f32> = (0..points.len())
            .map(|index| {
                let (from, to) = (index.saturating_sub(BEND_EVEN), (index + BEND_EVEN).min(last));
                (pitches[to] - pitches[from]) / ((to - from) as f32 * STEP).max(1e-6)
            })
            .collect();
        let bends = evened(&bends, BEND_EVEN);
        // How far down the line each is, how fast a ride from the mouth
        // goes there, and when.
        let mut gone = vec![0.0];
        let mut speeds = vec![PUSH_OFF];
        let mut secs = vec![0.0];
        for (index, pair) in points.windows(2).enumerate() {
            let run = pair[0].0.distance(pair[1].0);
            let was = speeds[index];
            let squared = was * was + 2.0 * pull((pitches[index] + pitches[index + 1]) * 0.5, was, PUSH, DRAG) * run;
            let slowest = if pitches[index + 1] < -A_RISE { CARRIED_UP } else { SLOWEST };
            let speed = squared.max(0.0).sqrt().clamp(slowest, FASTEST);
            gone.push(gone[index] + run);
            speeds.push(speed);
            secs.push(secs[index] + run / ((was + speed) * 0.5));
        }
        // How far across, out from the lowest point by the curve, short of
        // the walls; and lying on the floor there.
        let thrown: Vec<f32> = (0..points.len()).map(|index| speeds[index] * speeds[index] * curves[index] / PULL).collect();
        let rooms: Vec<f32> = points.iter().map(|&(_, _, half)| (half - OFF_THE_WALL).max(0.0)).collect();
        let outs: Vec<f32> = (0..points.len())
            .map(|index| {
                let (_, bottom, _) = points[index];
                (bottom + TROUGH_RADIUS * thrown[index].atan().clamp(-MOST_BANK, MOST_BANK).sin()).clamp(-rooms[index], rooms[index])
            })
            .collect();
        let outs = evened(&outs, ACROSS_EVEN);
        let mut places = Vec::with_capacity(points.len());
        let mut rolls = Vec::with_capacity(points.len());
        let mut floor_across: Vec<[f32; ACROSS]> = Vec::with_capacity(points.len());
        for (index, &(middle, ..)) in points.iter().enumerate() {
            let right = Vec2::new(-way(index).z, way(index).x).normalize_or(Vec2::X);
            let floor_at = |out: f32| floors.seen(middle.xz() + right * out, middle.y - 0.5, middle.y + 1.2);
            let there = middle.xz() + right * outs[index];
            let height = floor_at(outs[index]).unwrap_or(middle.y);
            let (left_of, right_of) =
                (floor_at(outs[index] - ROLL_SPAN).unwrap_or(height), floor_at(outs[index] + ROLL_SPAN).unwrap_or(height));
            places.push(Vec3::new(there.x, height, there.y));
            rolls.push(((right_of - left_of) / (2.0 * ROLL_SPAN)).atan().clamp(-MOST_ROLL, MOST_ROLL));
            // The floor across: where none is found, as it is at the point
            // next nearer the middle.
            let mut across = [middle.y; ACROSS];
            let mid = ACROSS / 2;
            across[mid] = floor_at(0.0).unwrap_or(middle.y);
            for step in 1..=mid {
                let out = rooms[index] * step as f32 / mid as f32;
                across[mid + step] = floor_at(out).unwrap_or(across[mid + step - 1]);
                across[mid - step] = floor_at(-out).unwrap_or(across[mid - step + 1]);
            }
            floor_across.push(across);
        }
        let rolls = evened(&rolls, ROLL_EVEN);
        // The floor across evened along the trough, as a rider's tip is.
        let floor_across: Vec<[f32; ACROSS]> = (0..points.len())
            .map(|index| {
                let reach = index.min(last - index).min(ROLL_EVEN);
                let part = &floor_across[index - reach..=index + reach];
                std::array::from_fn(|point| part.iter().map(|across| across[point]).sum::<f32>() / part.len() as f32)
            })
            .collect();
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
                gone: gone[index],
                curve: curves[index],
                bend: bends[index],
                bottom: points[index].1,
                room: rooms[index],
                floor: floor_across[index],
            })
            .collect();
        Some(Self { top, marks, whirl: None })
    }

    /// Carries the line on out of its trough's end round `bowl`, whose
    /// floors are `floors`, and down the hole in its middle
    /// ([`WHIRL_TURNS`]): a mark every [`STEP`] of the way, as a trough's
    /// are.
    fn whirl(&mut self, bowl: &Bowl, floors: &Floors) {
        let Some(&end) = self.marks.last() else {
            return;
        };
        let (start, ahead) = (end.at, end.ahead());
        let out = start.xz() - bowl.middle;
        let turn = if out.perp_dot(ahead) < 0.0 { -1.0 } else { 1.0 };
        let (first, angle) = (bowl.outer + WHIRL_UP_THE_WALL, out.to_angle());
        let round = WHIRL_TURNS * std::f32::consts::TAU;
        // The line round and in: a point every step along it, and the
        // hole's middle last.
        let spiral = |turned: f32| {
            let radius = first * (1.0 - (turned / round).powf(WHIRL_KEEPS_OUT));
            bowl.middle + Vec2::from_angle(angle + turn * turned) * radius
        };
        let mut line: Vec<Vec2> = Vec::new();
        let (mut turned, mut at, mut gone) = (0.0, spiral(0.0), 0.0);
        while turned < round {
            turned = (turned + 0.002_f32).min(round);
            let next = spiral(turned);
            gone += at.distance(next);
            at = next;
            if gone >= STEP {
                gone -= STEP;
                line.push(next);
            }
        }
        if line.last().is_some_and(|last| last.distance(bowl.middle) < STEP * 0.5) {
            line.pop();
        }
        line.push(bowl.middle);
        // Where a rider is at each: eased onto the line from the way the
        // trough left them, on the bowl's floor or up its wall, and sinking
        // into the hole; then straight down it.
        let floor_at = |there: Vec2| {
            let radius = there.distance(bowl.middle);
            if radius < bowl.inner {
                let share = 1.0 - radius / bowl.inner;
                bowl.low - DRAIN_SINKS * share * share
            } else {
                floors.seen(there, bowl.low - 0.3, bowl.low + 2.0).unwrap_or(bowl.floor(radius))
            }
        };
        let mut places: Vec<Vec3> = line
            .iter()
            .enumerate()
            .map(|(index, &on)| {
                let along = (index + 1) as f32 * STEP;
                let share = (along / WHIRL_EASES_IN).min(1.0);
                let share = share * share * (3.0 - 2.0 * share);
                let there = (start.xz() + ahead * along).lerp(on, share);
                let height = start.y + (floor_at(there) - start.y) * share;
                Vec3::new(there.x, height, there.y)
            })
            .collect();
        let bottom = places.last().copied().unwrap_or(start);
        places.extend((1..=DRAIN_STEPS).map(|step| bottom - Vec3::Y * (step as f32 * STEP)));
        // How fast, and when: slowing all the way round, by a share of
        // their speed each metre.
        let mut along = Vec::with_capacity(places.len());
        let mut before = start;
        for &place in &places {
            along.push(along.last().copied().unwrap_or(0.0) + before.distance(place));
            before = place;
        }
        let length = along.last().copied().unwrap_or(0.0).max(1e-6);
        let slows = (end.speed.max(1e-6) / WHIRL_ENDS_AT).max(1.0).ln() / length;
        let speeds: Vec<f32> = along.iter().map(|&gone| end.speed * (-slows * gone).exp()).collect();
        let mut secs = Vec::with_capacity(places.len());
        let (mut when, mut was, mut gone) = (end.secs, end.speed, 0.0);
        for (&speed, &far) in speeds.iter().zip(&along) {
            when += (far - gone) / ((was + speed) * 0.5).max(1e-6);
            secs.push(when);
            (was, gone) = (speed, far);
        }
        // Which way, how steeply, and how the floor tips them.
        let last = places.len() - 1;
        let place = |index: usize| places[index.min(last)];
        let way = |index: usize| place(index + 1) - if index == 0 { start } else { places[index - 1] };
        let mut yaws: Vec<f32> = Vec::with_capacity(places.len());
        for index in 0..places.len() {
            let way = way(index).xz();
            let yaw = if way.length() > 0.05 { f32::atan2(-way.x, -way.y) } else { yaws.last().copied().unwrap_or(end.yaw) };
            yaws.push(yaw);
        }
        let rolls: Vec<f32> = (0..places.len())
            .map(|index| {
                let (there, way) = (places[index], way(index).xz());
                let right = Vec2::new(-way.y, way.x).normalize_or_zero();
                let floor = |off: f32| floors.seen(there.xz() + right * off, there.y - 0.5, there.y + 1.2);
                match (floor(-ROLL_SPAN), floor(ROLL_SPAN)) {
                    (Some(left_of), Some(right_of)) if right != Vec2::ZERO => ((right_of - left_of) / (2.0 * ROLL_SPAN)).atan().clamp(-MOST_ROLL, MOST_ROLL),
                    _ => 0.0,
                }
            })
            .collect();
        let rolls = evened(&rolls, ROLL_EVEN);
        let from = self.marks.len();
        for index in 0..places.len() {
            let way = way(index);
            let (behind, beyond) = (index.saturating_sub(1), (index + 1).min(last));
            let run = (along[beyond] - along[behind]).max(1e-6);
            let curve = wrap_angle(yaws[beyond] - yaws[behind]) / run;
            self.marks.push(Mark {
                middle: places[index],
                at: places[index],
                yaw: yaws[index],
                pitch: f32::atan2(-way.y, way.xz().length().max(1e-6)).min(MOST_DIVE),
                roll: rolls[index],
                speed: speeds[index],
                secs: secs[index],
                thrown: speeds[index] * speeds[index] * curve / PULL,
                half: WATER_HALF + WATER_SHORT,
                gone: end.gone + along[index],
                curve,
                bend: 0.0,
                bottom: 0.0,
                room: 0.0,
                floor: [places[index].y; ACROSS],
            });
        }
        let marks = &self.marks;
        let near = |far: f32| {
            (from..marks.len()).find(|&index| marks[index].at.xz().distance(bowl.middle) < far).unwrap_or(marks.len() - 1)
        };
        let (held, sinks) = (near(bowl.inner + HELD_BY_THE_HOLE), near(bowl.inner));
        self.whirl = Some(Whirl { from, turn, bowl: *bowl, held, sinks, starts: end.gone, slows });
    }

    /// How many of its marks are down its trough: all of them, or those
    /// before its whirlpool.
    fn down_the_trough(&self) -> usize {
        self.whirl.map_or(self.marks.len(), |whirl| whirl.from)
    }

    /// How long its line is, from its mouth to its end, in metres.
    pub(crate) fn length(&self) -> f32 {
        self.marks.last().map_or(0.0, |mark| mark.gone)
    }

    /// The way the camera looks, riding behind someone `gone` down the line
    /// who is at `mark`: the way they go, across the ground; but by a
    /// whirlpool's hole, the way they went as they came near it
    /// ([`HELD_BY_THE_HOLE`]).
    fn ahead(&self, gone: f32, mark: &Mark) -> Vec2 {
        match self.whirl {
            Some(whirl) if gone >= self.marks[whirl.held].gone => self.marks[whirl.held].ahead(),
            _ => mark.ahead(),
        }
    }

    /// Whether someone `gone` down the line at `speed` is in its
    /// whirlpool's bowl, or [`LOOKS_AHEAD`] seconds from it, and not yet
    /// sinking into the hole: where the camera looks down over the bowl's
    /// wall ([`LOOKED_DOWN_ON`]).
    fn in_a_bowl(&self, gone: f32, speed: f32) -> bool {
        self.whirl
            .is_some_and(|whirl| gone + speed * LOOKS_AHEAD >= self.marks[whirl.from].gone && gone < self.marks[whirl.sinks].gone)
    }

    /// The point of its tail of the bubble over its mouth: over the
    /// platform you stand on, wherever the trough's floor is there.
    fn tip(&self) -> Vec3 {
        self.marks[0].middle.with_y(self.top + TIP_UP)
    }

    /// How long a ride reckoned from its mouth is, in seconds
    /// ([`Mark::secs`]): without the slow start, and as each ride of its
    /// own nearly is.
    #[cfg(test)]
    pub(crate) fn secs(&self) -> f32 {
        self.marks.last().map_or(0.0, |mark| mark.secs)
    }

    /// Where a ride reckoned from the mouth is `secs` after setting off.
    #[cfg(test)]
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

    /// Its line `gone` metres down from the mouth.
    fn along(&self, gone: f32) -> Mark {
        let after = self.marks.partition_point(|mark| mark.gone <= gone);
        match after {
            0 => self.marks[0],
            after if after >= self.marks.len() => self.marks[self.marks.len() - 1],
            after => {
                let (one, two) = (&self.marks[after - 1], &self.marks[after]);
                one.toward(two, (gone - one.gone) / (two.gone - one.gone).max(1e-6))
            }
        }
    }

    /// How a rider going at `speed` leaves its end, in metres a second:
    /// the way it goes there, and out of a trough no faster than
    /// [`MOST_SHOT`].
    pub(crate) fn shot(&self, speed: f32) -> Vec3 {
        let count = self.marks.len();
        let (from, to) = (self.marks[count.saturating_sub(5)].middle, self.marks[count - 1].middle);
        let speed = if self.whirl.is_some() { speed } else { speed.min(MOST_SHOT) };
        (to - from).normalize_or(Vec3::NEG_Z) * speed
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
        let chutes = pieces(parts.clone(), Piece::Trough);
        let bowls = Bowl::read(parts.clone());
        let mut platforms: Vec<Platform> = parts
            .filter(|(material, _)| island::is_material(material, PLATFORM))
            .filter_map(|(_, corners)| Platform::of(corners))
            .collect();
        platforms.sort_by(|a, b| a.top.total_cmp(&b.top));
        let floors = Floors::of(&chutes);
        let slides = platforms
            .iter()
            .filter_map(|platform| {
                let mut slide = Slide::ride(&floors, &trace(&floors, &chutes, platform), platform.top)?;
                // On round the whirlpool its trough ends in, if it does.
                let end = slide.marks.last()?.middle;
                if let Some((bowl, floor)) = bowls.iter().find(|(bowl, _)| bowl.takes(end)) {
                    slide.whirl(bowl, floor);
                }
                Some(slide)
            })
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
        let floors = Floors::of(&pieces(parts, Piece::Trough));
        self.0.iter().map(|slide| water(&floors, slide)).collect()
    }

    /// The water of each whirlpool a slide ends in ([`pool`]), turning the
    /// way its riders go round.
    fn pools(&self) -> Vec<Mesh> {
        self.0.iter().filter_map(|slide| slide.whirl).map(|whirl| pool(&whirl.bowl, whirl.turn)).collect()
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
        // A whirlpool's bowl is swept out of as a trough is: its floor is
        // a trough's.
        let of = |stands: bool| {
            let corners: Vec<[Vec3; 3]> = parts
                .clone()
                .filter(|&(material, corners)| Piece::of(material, corners).is_some_and(|piece| (piece == Piece::Stand) == stands))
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
    // Down its trough: a whirlpool's water is its own ([`pool`]), and the
    // water runs into it whole.
    let marks = &slide.marks[..slide.down_the_trough()];
    let rows: Vec<usize> = (0..marks.len()).step_by(WATER_ROWS_EVERY).collect();
    let length = marks.len().saturating_sub(1) as f32 * STEP;
    let (mut positions, mut uvs, mut colours) = (Vec::new(), Vec::new(), Vec::new());
    for &row in &rows {
        let mark = &marks[row];
        let ahead = marks[(row + 1).min(marks.len() - 1)].middle - marks[row.saturating_sub(1)].middle;
        let right = Vec2::new(-ahead.z, ahead.x).normalize_or(Vec2::X);
        let down = row as f32 * STEP;
        let out = if slide.whirl.is_some() { 1.0 } else { (length - down) / WATER_FADES_OUT };
        let fade = (down / WATER_FADES_IN).min(out).clamp(0.0, 1.0);
        let reach = (mark.half - WATER_SHORT).clamp(0.2, WATER_HALF);
        // On the floor as it is seen; and a corner with no floor under it
        // (a trough narrower there than it was taken for) drawn in to the
        // next toward the middle, so that no water hangs out past a wall.
        let on_the_floor = |share: f32| {
            let at = mark.middle.xz() + right * (share * reach);
            let height = floors.seen(at, mark.middle.y - 0.6, mark.middle.y + 1.0)?;
            Some([at.x, height + WATER_UP, at.y])
        };
        let middle = on_the_floor(0.0).unwrap_or([mark.middle.x, mark.middle.y + WATER_UP, mark.middle.z]);
        let (left, right_of) = (on_the_floor(-0.5).unwrap_or(middle), on_the_floor(0.5).unwrap_or(middle));
        let row_of = [on_the_floor(-1.0).unwrap_or(left), left, middle, right_of, on_the_floor(1.0).unwrap_or(right_of)];
        for (share, position) in ACROSS.into_iter().zip(row_of) {
            positions.push(position);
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

/// The water of the whirlpool `bowl`, going round the way `turn` says: a
/// sheet over its floor from its edge to its hole, its streaks winding in
/// to the hole as a whirlpool's do, [`BOWL_ARMS`] of them, each going
/// [`ARM_SWEEPS`] of the way round the bowl on its way in (so that they
/// are about as broad as a trough's, and steeper to the hole the nearer
/// it), as `fountain.wgsl` runs them along `uv`'s y; and a column falling
/// out of the hole to the pond. Under two thousand triangles.
fn pool(bowl: &Bowl, turn: f32) -> Mesh {
    use std::f32::consts::TAU;
    let (mut positions, mut normals, mut uvs, mut colours, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::<u32>::new());
    // A grid of `rows` by `wide` corners from `from`, joined up.
    let join = |from: u32, rows: usize, wide: u32, indices: &mut Vec<u32>| {
        for row in 0..rows as u32 - 1 {
            for column in 0..wide - 1 {
                let (a, b) = (from + row * wide + column, from + row * wide + column + 1);
                let (c, d) = (a + wide, b + wide);
                indices.extend([a, c, b, b, c, d]);
            }
        }
    };
    // The floor's sheet, a strip to each streak, from the edge in to the
    // hole and round as it goes: a streak is one lane of `uv` all its way
    // (the shader gives each lane a look of its own), and no seam crosses
    // one. Its y is how far the streak has run, in metres, square across
    // the streak: a strip's ends lie round the bowl, not across the way
    // the streak goes, so a corner further round is that much further on
    // down it (the swells that pass down a streak would lie along it
    // otherwise, in rings).
    let (inner, outer) = (bowl.inner + WATER_SHORT, bowl.outer - WATER_SHORT);
    let radius_at = |ring: usize| outer + (inner - outer) * (ring as f32 / BOWL_RINGS as f32);
    // How far in a streak goes for each radian round.
    let inward = (outer - inner) / (ARM_SWEEPS * TAU);
    let mut run = vec![0.0_f32; BOWL_RINGS + 1];
    for ring in 1..=BOWL_RINGS {
        let (before, here) = (radius_at(ring - 1), radius_at(ring));
        let swung = ARM_SWEEPS * TAU / BOWL_RINGS as f32 * (before + here) * 0.5;
        run[ring] = run[ring - 1] + (before - here).hypot(swung);
    }
    for arm in 0..BOWL_ARMS {
        let from = positions.len() as u32;
        for ring in 0..=BOWL_RINGS {
            let share = ring as f32 / BOWL_RINGS as f32;
            let radius = radius_at(ring);
            for corner in 0..=ARM_ACROSS {
                let across = corner as f32 / ARM_ACROSS as f32;
                let round = (arm as f32 + across) / BOWL_ARMS as f32 + ARM_SWEEPS * share;
                let at = bowl.middle + Vec2::from_angle(turn * round * TAU) * radius;
                positions.push([at.x, bowl.floor(radius) + WATER_UP, at.y]);
                normals.push([0.0, 1.0, 0.0]);
                let further = (across - 0.5) * TAU / BOWL_ARMS as f32 * radius * radius / radius.hypot(inward);
                uvs.push([arm as f32 + across, run[ring] + further]);
                let edge = 1.0 - 0.45 * (2.0 * share - 1.0).abs();
                colours.push([1.0, 1.0, 1.0, edge]);
            }
        }
        join(from, BOWL_RINGS + 1, ARM_ACROSS as u32 + 1, &mut indices);
    }
    // The column out of the hole, down to the pond.
    let from = positions.len() as u32;
    let radius = bowl.inner - DRAIN_NARROWER;
    for (height, fade) in [(bowl.low, 1.0), ((bowl.low + POND) * 0.5, (1.0 + DRAIN_FADES_TO) * 0.5), (POND, DRAIN_FADES_TO)] {
        for corner in 0..=BOWL_ROUND {
            let round = corner as f32 / BOWL_ROUND as f32;
            let out = Vec2::from_angle(turn * round * TAU);
            let at = bowl.middle + out * radius;
            positions.push([at.x, height, at.y]);
            normals.push([out.x, 0.0, out.y]);
            uvs.push([round * DRAIN_LANES, bowl.low - height]);
            colours.push([1.0, 1.0, 1.0, fade]);
        }
    }
    join(from, 3, BOWL_ROUND as u32 + 1, &mut indices);
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
}

// ------------------------------------------------------------ the parts

/// The slow start of a ride from a trough's mouth ([`TOP`]), thrown for
/// each: how long you lie getting ready before the first push, how many
/// pushes, how fast each is at its middle, in metres a second, and how long
/// the rest after each, in seconds.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Start {
    waits: f32,
    pushes: u8,
    fast: f32,
    rests: f32,
}

impl Start {
    fn thrown(dice: &mut fastrand::Rng) -> Self {
        Self {
            waits: LIES_DOWN + 0.1 + 0.25 * dice.f32(),
            pushes: match dice.u32(0..100) {
                0..=34 => 2,
                35..=79 => 3,
                _ => 4,
            },
            fast: 1.5 + 0.5 * dice.f32(),
            rests: 0.14 + 0.18 * dice.f32(),
        }
    }

    /// How long it is, in seconds: to the middle of its last push, from
    /// where the water has you.
    fn secs(&self) -> f32 {
        self.waits + f32::from(self.pushes.saturating_sub(1)) * (A_PUSH + self.rests) + A_PUSH * 0.5
    }

    /// How fast you go `secs` into it, in metres a second, and how far
    /// through a push your limbs are: from 0, set for it, to 1, pushed
    /// through, and on to 2, set for the next. Nothing once it is over.
    fn pace(&self, secs: f32) -> Option<(f32, f32)> {
        if secs >= self.secs() {
            return None;
        }
        if secs < self.waits {
            return Some((DRIFTS, 0.0));
        }
        let into = (secs - self.waits) % (A_PUSH + self.rests);
        Some(if into < A_PUSH {
            let through = into / A_PUSH;
            let swing = (std::f32::consts::PI * through).sin();
            (DRIFTS + (self.fast - DRIFTS) * swing * swing, through * through * (3.0 - 2.0 * through))
        } else {
            // Setting for the next.
            let back = (into - A_PUSH) / self.rests.max(1e-3);
            (DRIFTS, 1.0 + back * back * (3.0 - 2.0 * back))
        })
    }
}

/// What is thrown for a ride, so that no two are alike (Hajun, 2026-12-17:
/// "going down on ur back forward/background/front/back (randomly each
/// time)", "the limbs/body rotation/etc could be more different each time.
/// the goal is reridability"; what is thrown, mine): head or feet first, on
/// your front or your back (never as the ride before, [`Before`]); how
/// hard the water pushes, as a share of [`PUSH`], and how much of
/// [`DRAG`] the way you lie takes ([`Limbs::drag`]); how far you weave
/// across the trough, in metres, over how many metres each way and from
/// where in a weave; where down the line you roll over onto your other
/// side, in metres (never, further than any slide is long), and which way
/// round; how fast you turn round a whirlpool's bowl, in radians a second;
/// and the slow start.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Thrown {
    head_first: bool,
    front: bool,
    power: f32,
    drag: f32,
    weaves: f32,
    weave_every: f32,
    weave_from: f32,
    rolls: [f32; 2],
    rolls_to: f32,
    whirls: f32,
    start: Start,
}

impl Thrown {
    /// For a ride lying as `pose` ([`POSES`]) with limbs of `limbs`, down
    /// a trough `trough` metres long, on to a whirlpool or not.
    fn of(dice: &mut fastrand::Rng, pose: u8, limbs: Limbs, trough: f32, whirlpool: bool) -> Self {
        let (head_first, front) = POSES[usize::from(pose) % POSES.len()];
        // Three rides in ten roll over once on the way, one in twelve of
        // those again.
        let mut rolls = [f32::INFINITY; 2];
        if dice.u32(0..10) < 3 {
            rolls[0] = trough * (0.2 + 0.5 * dice.f32());
            if dice.u32(0..12) == 0 {
                rolls[1] = rolls[0] + trough * (0.1 + 0.15 * dice.f32());
            }
        }
        // Round a bowl most turn, either way, and some lie still.
        let whirls = match (whirlpool, dice.u32(0..10)) {
            (false, _) | (true, 0..=2) => 0.0,
            (true, _) => (1.2 + 3.0 * dice.f32()) * if dice.bool() { 1.0 } else { -1.0 },
        };
        Self {
            head_first,
            front,
            power: 1.0 + PUSH_VARIES * (2.0 * dice.f32() - 1.0),
            drag: limbs.drag(),
            weaves: 0.2 * dice.f32(),
            weave_every: 9.0 + 8.0 * dice.f32(),
            weave_from: std::f32::consts::TAU * dice.f32(),
            rolls,
            rolls_to: if dice.bool() { 1.0 } else { -1.0 },
            whirls,
            start: Start::thrown(dice),
        }
    }

    /// As a ride from the mouth is reckoned ([`Mark::speed`]): feet first
    /// on the back, the water's push its own, nothing else thrown.
    #[cfg(test)]
    fn plain() -> Self {
        Self {
            head_first: false,
            front: false,
            power: 1.0,
            drag: 1.0,
            weaves: 0.0,
            weave_every: 10.0,
            weave_from: 0.0,
            rolls: [f32::INFINITY; 2],
            rolls_to: 1.0,
            whirls: 0.0,
            start: Start { waits: LIES_DOWN, pushes: 2, fast: PUSH_OFF, rests: 0.2 },
        }
    }
}

/// The four ways to lie on a slide: head first or not, and on your front
/// or not.
const POSES: [(bool, bool); 4] = [(false, false), (true, false), (false, true), (true, true)];

/// How you lay on your last ride ([`POSES`]): the next is thrown from the
/// other three.
#[derive(Resource, Default)]
struct Before(Option<u8>);

/// Which of the four ways to lie the next ride is: any but `before`'s.
fn pose_after(before: Option<u8>, dice: &mut fastrand::Rng) -> u8 {
    let poses: Vec<u8> = (0..POSES.len() as u8).filter(|&pose| before != Some(pose)).collect();
    poses[dice.usize(0..poses.len())]
}

/// What a body's limbs do on a slide, thrown for each ride from a number
/// both its rider's device and everyone else's can work out
/// ([`Style::seed`]; Hajun, 2026-12-17: "ye the limb animation could even
/// be a bit like absurd sometimes."; the kinds mine).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Limbs {
    /// Arms out and up a little, legs a little apart: the first slides'.
    Loose,
    /// Arms by the sides and legs together, as a rider after speed lies.
    Pencil,
    /// Everything spread as wide as it goes.
    Starfish,
    /// Both arms over the head, waving.
    Cheer,
    /// One arm over the head, waving.
    Wave,
    /// Arms straight up at the sky, stiff; on the front, straight back.
    Zombie,
    /// Swimming down it: the arms round in turn, the legs kicking.
    Paddle,
    /// The legs going round as on a bicycle; on the front, kicking the air.
    Bicycle,
    /// Everything thrashing.
    Flail,
}

impl Limbs {
    /// Of a hundred rides, how many have each: a third of them the last
    /// four, the absurd ones.
    const OF_A_HUNDRED: [(Limbs, u32); 9] = [
        (Limbs::Loose, 26),
        (Limbs::Pencil, 10),
        (Limbs::Starfish, 10),
        (Limbs::Cheer, 12),
        (Limbs::Wave, 10),
        (Limbs::Zombie, 8),
        (Limbs::Paddle, 9),
        (Limbs::Bicycle, 8),
        (Limbs::Flail, 7),
    ];

    /// What share of the water's and the air's drag a rider lying so
    /// takes: a pencil goes faster and a starfish slower, as on any slide.
    fn drag(self) -> f32 {
        match self {
            Limbs::Pencil => 0.75,
            Limbs::Starfish => 1.3,
            Limbs::Cheer | Limbs::Flail => 1.1,
            _ => 1.0,
        }
    }

    /// How much of the ride's own flutter they have.
    fn flutters(self) -> f32 {
        match self {
            Limbs::Pencil | Limbs::Zombie => 0.3,
            Limbs::Starfish => 0.5,
            _ => 1.0,
        }
    }
}

/// How a body's limbs are on a ride: which kind, and three numbers of its
/// own from 0 to 1, how wide, how high and how quick, and which arm.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Style {
    limbs: Limbs,
    wide: f32,
    high: f32,
    quick: f32,
    left: bool,
}

impl Style {
    /// How long the number a ride's style is thrown from stays the same,
    /// in seconds of the town's clock, and how long before now someone
    /// else's ride is taken to have begun, when the server says it has
    /// (what it takes to say so, about).
    const EVERY: f64 = 8.0;
    const HEARD_AFTER: f64 = 0.2;

    /// The number the style of a ride is thrown from: of `who`'s
    /// (`Member::id`; nobody's, offline) begun at `now` by the town's
    /// clock. Their own device and everyone else's come to the same
    /// number, but for a ride begun within a moment of the clock's eight
    /// seconds coming round, one in forty or so, whose limbs the others
    /// see otherwise than its rider does: nothing is sent for it (mine).
    fn seed(who: u64, now: f64) -> u32 {
        let turn = (now / Self::EVERY).floor() as i64 as u64;
        let mixed = (who ^ (who >> 32)).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ turn.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        (mixed ^ (mixed >> 29)) as u32
    }

    fn of(seed: u32) -> Self {
        let mut dice = fastrand::Rng::with_seed(u64::from(seed));
        let mut at = dice.u32(0..Limbs::OF_A_HUNDRED.iter().map(|&(_, share)| share).sum());
        let mut limbs = Limbs::Loose;
        for (kind, share) in Limbs::OF_A_HUNDRED {
            if at < share {
                limbs = kind;
                break;
            }
            at -= share;
        }
        Self {
            limbs,
            wide: dice.f32(),
            high: dice.f32(),
            quick: dice.f32(),
            left: dice.bool(),
        }
    }

    /// The first slides' own: arms out and up a little.
    #[cfg(test)]
    fn loose() -> Self {
        Self { limbs: Limbs::Loose, wide: 0.5, high: 0.5, quick: 0.5, left: false }
    }

    /// One side's arm and leg, `age` seconds into the ride, lying on the
    /// back (`back` 1) or the front (-1) or between: the arm's angle out
    /// from where it hangs and up toward the sky, the thigh's, and how
    /// bent the knee is, in radians.
    fn side(&self, right: bool, age: f32, back: f32) -> (Vec2, Vec2, f32) {
        let on_back = back >= 0.0;
        let Self { wide, high, quick, .. } = *self;
        // The other side half a turn behind in whatever goes round.
        let turn = if right { 0.0 } else { std::f32::consts::PI };
        let loose_arm = Vec2::new(0.6 + 0.7 * wide, (0.2 + 0.5 * high) * if on_back { 1.0 } else { 0.5 });
        let loose_leg = Vec2::new(0.12 + 0.22 * wide, if on_back { 0.12 } else { 0.05 });
        let loose_knee = if on_back { 0.15 } else { 0.2 + 0.7 * high };
        match self.limbs {
            Limbs::Loose => (loose_arm, loose_leg, loose_knee),
            Limbs::Pencil => (Vec2::new(0.06, 0.04), Vec2::new(0.02, 0.03), 0.04),
            Limbs::Starfish => (Vec2::new(1.5, 0.12), Vec2::new(0.7, 0.08), 0.05),
            Limbs::Cheer => (
                Vec2::new(2.65 + 0.2 * (age * (5.0 + 3.0 * quick) + turn).sin(), 0.2),
                Vec2::new(0.2, 0.1),
                if on_back { 0.2 } else { 0.6 },
            ),
            Limbs::Wave if right != self.left => {
                (Vec2::new(2.4 + 0.4 * (age * (9.0 + 3.0 * quick)).sin(), 0.25), loose_leg, loose_knee)
            }
            Limbs::Wave => (Vec2::new(0.5, 0.2), loose_leg, loose_knee),
            Limbs::Zombie => (
                if on_back { Vec2::new(0.1, 1.45 + 0.08 * (age * 7.0 + turn).sin()) } else { Vec2::new(0.3, 0.95) },
                Vec2::new(0.03, 0.03),
                0.04,
            ),
            Limbs::Paddle => {
                let round = age * (6.0 + 4.0 * quick) + turn;
                (
                    if on_back { Vec2::new(0.3, 1.4 * (1.0 - round.cos())) } else { Vec2::new(1.5 - 1.3 * round.cos(), 0.12) },
                    Vec2::new(0.08, if on_back { 0.1 } else { 0.05 } + 0.14 * (1.0 + (2.0 * round).sin())),
                    0.25 + 0.15 * (2.0 * round + 1.0).sin(),
                )
            }
            Limbs::Bicycle => {
                let round = age * (7.0 + 5.0 * quick) + turn;
                if on_back {
                    (loose_arm, Vec2::new(0.1, 0.8 + 0.4 * round.sin()), 0.9 + 0.5 * round.cos())
                } else {
                    (loose_arm, Vec2::new(0.1, 0.05), 0.9 + 0.7 * round.sin())
                }
            }
            Limbs::Flail => (
                Vec2::new(
                    0.9 + 0.8 * (age * (9.0 + 4.0 * quick) + 0.7 * turn + 1.0).sin(),
                    if on_back { 0.7 } else { 0.25 } * (1.0 + (age * (11.0 + 3.0 * quick) + 1.3 * turn).sin()),
                ),
                Vec2::new(
                    0.3 + 0.25 * (age * 10.0 + turn).sin(),
                    if on_back { 0.35 } else { 0.1 } * (1.0 + (age * 13.0 + 0.6 * turn + 2.0).sin()),
                ),
                0.5 + 0.45 * (age * 12.0 + turn).sin(),
            ),
        }
    }
}

/// The start's own limbs ([`Start`]): through a push, 0 to 1, and back to
/// set for the next, 1 to 2, lifted. What is planted stays where it is as
/// the body goes on: feet first the hands are swept back toward the head
/// and the knees bend as the heels pull; head first the arms pull from
/// over the head down to the sides and the legs kick out straight.
fn pushing(reach: f32, back: f32, feet_first: bool) -> (Vec2, Vec2, f32) {
    let (through, lifted) = if reach <= 1.0 { (reach, 0.0) } else { (2.0 - reach, (std::f32::consts::PI * (reach - 1.0)).sin()) };
    let on_back = back >= 0.0;
    // How far toward the head the arms are, and how bent the knees.
    let toward_head = if feet_first { through } else { 1.0 - through };
    let arm = match (on_back, feet_first) {
        (true, true) => 0.3 + 0.9 * toward_head,
        (true, false) => 0.5 + 1.9 * toward_head,
        (false, true) => 0.5 + 1.7 * toward_head,
        (false, false) => 0.4 + 2.3 * toward_head,
    };
    let (thigh, knee) = if on_back { (0.1 + 0.4 * toward_head, 0.15 + 0.75 * toward_head) } else { (0.05, 0.2 + 0.6 * toward_head) };
    (Vec2::new(arm, if on_back { 0.45 } else { 0.3 } * lifted), Vec2::new(0.12, thigh), knee)
}

/// You, riding a slide: which; how long since you set off, how far down its
/// line you are, in metres, and how fast you go, in metres a second, worked
/// out as you go ([`Ride::step`]); how far to the right of the trough's
/// middle you lie and how fast you cross it; how far off its floor you
/// are, and how fast you rise; how far you are turned from the way you go
/// and how fast you turn; what is left of the slow start, when the water
/// took you from it, and how many times you have rolled over; whether you
/// are on your front now; what was thrown for the ride; and the way the
/// slide goes where you are, across the ground, for the camera to come
/// round behind you by (`crate::assist_camera`), and whether you are in a
/// whirlpool's bowl, into which it looks down (`crate::look_down`).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Ride {
    slide: u8,
    secs: f32,
    gone: f32,
    speed: f32,
    out: f32,
    outing: f32,
    hop: f32,
    hopping: f32,
    spin: f32,
    spinning: f32,
    start: Option<Start>,
    let_go: Option<f32>,
    rolled: u8,
    front: bool,
    thrown: Thrown,
    pub(crate) ahead: Vec2,
    pub(crate) over: bool,
}

impl Ride {
    /// A ride down `ride`, the slide numbered `slide`, set off at its mark
    /// `from` as `thrown`: `out` to the right of the trough's middle,
    /// turned `spin` from the way it goes; from near its mouth, slowly
    /// ([`TOP`]), and from further down at the speed a ride comes there
    /// with.
    fn begun(slide: u8, ride: &Slide, from: usize, thrown: Thrown, out: f32, spin: f32) -> Self {
        let start = ride.marks[from.min(ride.marks.len() - 1)];
        let slowly = start.gone < TOP && ride.whirl.is_none_or(|whirl| from < whirl.from);
        Self {
            slide,
            secs: 0.0,
            gone: start.gone,
            speed: if slowly { DRIFTS } else { start.speed },
            out: out.clamp(-start.room, start.room),
            outing: 0.0,
            hop: 0.0,
            hopping: 0.0,
            spin,
            spinning: 0.0,
            start: slowly.then_some(thrown.start),
            let_go: None,
            rolled: 0,
            front: thrown.front,
            thrown,
            ahead: start.ahead(),
            over: false,
        }
    }

    /// What the server is told you ride: the slide's number, and four more
    /// on your front ([`told`]).
    fn told(&self) -> u8 {
        self.slide + if self.front { ON_THE_FRONT } else { 0 }
    }

    /// `h` seconds on down `slide`: how fast, by the slope, the water and
    /// what was thrown for the ride ([`pull`]), or by the start's pushes;
    /// on down the line; across the trough, off its floor and round. Says
    /// whether you came down on the floor again in it, out of a hop.
    fn step(&mut self, slide: &Slide, h: f32) -> bool {
        self.secs += h;
        let mark = slide.along(self.gone);
        let bowl = slide.whirl.filter(|whirl| self.gone >= whirl.starts);
        if let Some(start) = self.start {
            match start.pace(self.secs) {
                Some((speed, _)) => self.speed = speed,
                None => {
                    self.start = None;
                    self.let_go = Some(self.secs);
                }
            }
        }
        if self.start.is_none() {
            self.speed = match bowl {
                // Round a bowl, slowing by a share of their speed a metre.
                Some(whirl) => (self.speed * (-whirl.slows * self.speed * h).exp()).max(SLOWEST),
                None => {
                    let comes_on = self
                        .let_go
                        .map_or(1.0, |at| WATER_FROM + (1.0 - WATER_FROM) * ((self.secs - at) / WATER_COMES_ON).clamp(0.0, 1.0));
                    let gains = pull(mark.pitch, self.speed, PUSH * self.thrown.power * comes_on, DRAG * self.thrown.drag);
                    let slowest = if mark.pitch < -A_RISE { CARRIED_UP } else { SLOWEST };
                    (self.speed + gains * h).clamp(slowest, FASTEST)
                }
            };
        }
        self.gone += self.speed * h;
        let mark = slide.along(self.gone);
        // Across: toward where the curve holds them at this speed, and the
        // ride's own weave.
        let thrown = self.speed * self.speed * mark.curve / PULL;
        let weave = self.thrown.weaves * (std::f32::consts::TAU * self.gone / self.thrown.weave_every + self.thrown.weave_from).sin();
        let to = (mark.bottom + TROUGH_RADIUS * thrown.atan().clamp(-MOST_BANK, MOST_BANK).sin() + weave).clamp(-mark.room, mark.room);
        // (Pushing along at a slow start, eased over to it, with no swing.)
        let damping = if self.start.is_some() { ACROSS_DAMPING * 3.0 } else { ACROSS_DAMPING };
        self.outing += (ACROSS_SPRING * (to - self.out) - damping * self.outing) * h;
        self.out += self.outing * h;
        if self.out.abs() >= mark.room {
            self.out = self.out.clamp(-mark.room, mark.room);
            self.outing = 0.0;
        }
        // Off the floor, where it falls away faster than they fall.
        let mut came_down = false;
        let leaves = self.speed * self.speed * mark.bend - PULL * mark.pitch.cos();
        if self.hop > 0.0 || leaves > 0.0 {
            self.hopping += leaves * HOP * h;
            self.hop += self.hopping * h;
            if self.hop >= MOST_HOP {
                self.hop = MOST_HOP;
                self.hopping = self.hopping.min(0.0);
            }
            if self.hop <= 0.0 {
                came_down = self.hopping < -0.5;
                (self.hop, self.hopping) = (0.0, 0.0);
            }
        }
        // Round: along the trough, head or feet first, and freely in a
        // bowl.
        if bowl.is_some() {
            self.spinning += (self.thrown.whirls - self.spinning) * (1.0 - (-SPIN_TAKES_UP * h).exp());
        } else {
            let along = if self.thrown.head_first { std::f32::consts::PI } else { 0.0 };
            let to = along + (YAW_PER_OUTING * self.outing).clamp(-MOST_YAW, MOST_YAW);
            self.spinning += (SPIN_SPRING * wrap_angle(to - self.spin) - SPIN_DAMPING * self.spinning) * h;
        }
        self.spin = wrap_angle(self.spin + self.spinning * h);
        // Over onto the other side, where the ride throws it.
        if self.thrown.rolls.get(usize::from(self.rolled)).is_some_and(|&at| self.gone >= at) {
            self.rolled += 1;
            self.front = !self.front;
        }
        self.ahead = slide.ahead(self.gone, &mark);
        self.over = slide.in_a_bowl(self.gone, self.speed);
        came_down
    }

    /// Where your body is, and how it is tipped to lie there: on the
    /// trough's floor where you are across it, off it by your hop.
    fn place(&self, slide: &Slide) -> (Mark, Vec3, f32) {
        let mark = slide.along(self.gone);
        let (at, roll) = mark.lies(self.out);
        (mark, at + mark.up(roll) * self.hop, roll)
    }
}

/// What the server is told someone rides ([`Ask::Slide`]) is the slide's
/// number, and this more for someone on their front (mine: the server
/// passes a number under eight on to everyone, `MOST_SLIDES`, and the town
/// has three slides; nothing new is sent, and an app from before the
/// poses, APK 107 or older, draws someone on their front as on their
/// feet).
const ON_THE_FRONT: u8 = 4;

/// The slide and whether its rider is on their front, of what the server
/// said they ride ([`Ride::told`]).
fn told(number: u8) -> (u8, bool) {
    (number % ON_THE_FRONT, number >= ON_THE_FRONT)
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
/// the mark of it they were nearest last ([`Slide::nearest`]), where they
/// were then and how fast they go, in metres a second, evened out.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Rider {
    slide: u8,
    mark: usize,
    was: Vec3,
    pace: f32,
}

/// A body lying on a slide, its limbs loose (yours or anyone's): how it is
/// tipped down the slope and over to its left, how hard the curve throws
/// it to its right, in g, as its ride says; how far it is turned from the
/// way it goes, and how far rolled over from lying on its back, and to how
/// far it is rolling, and which way it rolls; how far into lying it is,
/// from 0 on its feet to 1, whether it is lying down or getting up, how
/// long lying down takes it, and how far round from the way its body faces
/// it stood as it began to (its body is turned to the way it will lie at
/// once, and its model goes down from how it stood); its limbs' swing out
/// to the slide's right and up, and how fast each goes; how long it has
/// lain; what its limbs do ([`Style`]); and, at a slow start, how far
/// through a push they are and how much they are the start's.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Lying {
    pitch: f32,
    roll: f32,
    thrown: f32,
    steepening: f32,
    spin: f32,
    over: f32,
    over_to: f32,
    rolls_to: f32,
    share: f32,
    down: bool,
    ease: f32,
    stands: f32,
    sway: f32,
    swaying: f32,
    lift: f32,
    lifting: f32,
    age: f32,
    style: Style,
    starting: bool,
    reach: f32,
    held: f32,
}

impl Lying {
    /// Lying down, over `ease` seconds: on the front or the back, with
    /// limbs of `style`.
    fn begun(style: Style, front: bool, ease: f32) -> Self {
        let over = if front { std::f32::consts::PI } else { 0.0 };
        Self {
            pitch: 0.0,
            roll: 0.0,
            thrown: 0.0,
            steepening: 0.0,
            spin: 0.0,
            over,
            over_to: over,
            rolls_to: 1.0,
            share: 0.0,
            down: true,
            ease,
            stands: 0.0,
            sway: 0.0,
            swaying: 0.0,
            lift: 0.0,
            lifting: 0.0,
            age: 0.0,
            style,
            starting: false,
            reach: 0.0,
            held: 0.0,
        }
    }

    /// As a rider lies where the slide goes down at `pitch`, tipped `roll`
    /// to their left, thrown `thrown` g to their right, `dt` after the
    /// last, it having gone from the pitch it had then.
    fn follow(&mut self, pitch: f32, roll: f32, thrown: f32, dt: f32) {
        if dt > 0.0 {
            self.steepening = (pitch - self.pitch) / dt;
        }
        self.pitch = pitch;
        self.roll = roll;
        self.thrown = thrown;
    }

    /// On the front, or the back: rolling over to it if it lies on the
    /// other.
    fn face(&mut self, front: bool) {
        let half_turns = (self.over_to / std::f32::consts::PI).round() as i64;
        if (half_turns.rem_euclid(2) == 1) != front {
            self.over_to += std::f32::consts::PI * self.rolls_to;
        }
    }

    /// Off the slide, `dt` after the last: shot out of its end, and lying
    /// where you came down, straightening out flat, the limbs settling
    /// back where they hang.
    fn straighten(&mut self, dt: f32) {
        let keep = (-6.0 * dt).exp();
        self.pitch *= keep;
        self.roll *= keep;
        self.thrown *= keep;
        self.steepening *= keep;
        self.starting = false;
    }

    /// How far into lying, quickly at first and settling into it.
    fn eased(&self) -> f32 {
        let left = 1.0 - self.share.clamp(0.0, 1.0);
        1.0 - left * left
    }

    /// How much on its back it is: 1 on it, -1 on its front, and between
    /// as it rolls over.
    fn back(&self) -> f32 {
        self.over.cos()
    }
}

/// Where a body lying as `lying` is has its model, which stands in it as
/// `rest` does: laid on its back about its middle, rolled over as far as
/// it is, turned from the way it goes, tipped down the slope and up the
/// wall, its middle [`LIFT`] off the floor, as far as it is into lying.
fn laid(lying: &Lying, rest: &Transform) -> Transform {
    // The body's own space faces -Z with +Y up, and is itself turned
    // `spin` from the way the slide goes, the slope's own frame: the slope
    // tips that frame down ahead and over to the left. On its back is a
    // turn about its side to side axis that takes its head behind it, and
    // rolled over a turn about its own length before that.
    let spin = Quat::from_rotation_y(lying.spin);
    let slope = spin.inverse() * Quat::from_rotation_z(lying.roll) * Quat::from_rotation_x(-lying.pitch) * spin;
    let turn = slope * Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_y(lying.over);
    let to = Transform {
        translation: turn * (rest.translation - Vec3::Y * MIDDLE) + slope * Vec3::Y * LIFT,
        rotation: turn * rest.rotation,
        scale: rest.scale,
    };
    let share = lying.eased();
    if lying.stands == 0.0 && share <= 0.0 {
        return *rest;
    }
    // From on its feet as it stood: the shortest way down, which is to
    // fall back onto its back feet first, forward onto its front head
    // first, and turning round as it goes down the other two ways.
    let stood = Quat::from_rotation_y(lying.stands);
    let from = Transform {
        translation: stood * rest.translation,
        rotation: stood * rest.rotation,
        scale: rest.scale,
    };
    Transform {
        translation: from.translation.lerp(to.translation, share),
        rotation: from.rotation.slerp(to.rotation, share),
        scale: rest.scale,
    }
}

/// How far out from where it hangs, and up off the body's front, a limb of
/// a body lying as `lying` is turned, in radians: as its ride's style has
/// it ([`Style::side`]) or, at a slow start, pushing along
/// ([`pushing`]); swung by the ride ([`Lying`]) and fluttering. Toward the
/// sky is off the body's front on its back and off its back on its front,
/// and a knee bends the one way.
fn limb_angles(kind: WalkBoneKind, lying: &Lying) -> (f32, f32) {
    let back = lying.back();
    let right = matches!(kind, WalkBoneKind::ArmR | WalkBoneKind::ThighR | WalkBoneKind::ShinR);
    let (mut arm, mut leg, mut knee) = lying.style.side(right, lying.age, back);
    if lying.held > 0.0 {
        let (pushing_arm, pushing_leg, pushing_knee) = pushing(lying.reach, back, lying.spin.cos() >= 0.0);
        arm = arm.lerp(pushing_arm, lying.held);
        leg = leg.lerp(pushing_leg, lying.held);
        knee += (pushing_knee - knee) * lying.held;
    }
    let flutters = FLUTTER * lying.style.limbs.flutters();
    let flutter = |phase: f32| flutters * (lying.age * FLUTTER_RATE + phase).sin();
    let side = if right { 1.0 } else { -1.0 };
    // The slide's right is the body's own on its back feet first, and its
    // left head first or on its front.
    let sway = lying.sway * lying.spin.cos() * back;
    match kind {
        WalkBoneKind::ArmL | WalkBoneKind::ArmR => {
            let sky = (arm.y + lying.lift + flutter(if right { 2.1 } else { 0.0 })).max(0.0);
            (side * arm.x + sway, sky * back)
        }
        WalkBoneKind::ThighL | WalkBoneKind::ThighR => {
            let sky = (leg.y + 0.5 * (lying.lift + flutter(if right { 1.0 } else { 4.2 }))).max(0.0);
            (side * leg.x + 0.5 * sway, sky * back)
        }
        WalkBoneKind::ShinL | WalkBoneKind::ShinR => {
            // On the back a knee bends no further than keeps the foot off
            // the floor, the thigh lifted as it is.
            let most = if back >= 0.0 { 2.0 * leg.y.max(0.0) + 0.15 } else { f32::INFINITY };
            (0.0, -knee.clamp(0.0, most))
        }
    }
}

/// How a limb of a body lying on a slide is turned, in its body's space, as
/// far as it is into lying (`crate::animate_walk`; [`limb_angles`]).
pub(crate) fn limb(kind: WalkBoneKind, stance: f32, lying: &Lying) -> Quat {
    let share = lying.eased();
    let (out, up) = limb_angles(kind, lying);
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
/// said (`Tell::Sliding`): by their `Member::id`, the number it said
/// ([`told`]) and the number their limbs' style is thrown from
/// ([`Style::seed`]), worked out as they were first said to ride it.
/// Nobody, offline.
#[derive(Resource, Default, PartialEq, Debug)]
struct Theirs(HashMap<u64, (u8, u32)>);

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Slides>()
        .init_resource::<Tubes>()
        .init_resource::<Theirs>()
        .init_resource::<Before>()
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
        for sheet in slides.waters(parts()).into_iter().chain(slides.pools()) {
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
/// nearest bubble (`bubble::tap`): you are at its mouth and set off down
/// it, and the server is told for everyone else in your channel.
#[allow(clippy::type_complexity)]
fn board(
    mut tapped: MessageReader<Tapped>,
    bubbles: Query<&Mouth, With<Bubble>>,
    slides: Res<Slides>,
    mut me: Query<(Entity, &mut Transform, &mut PlayerJump, &mut WalkCycle, &mut Riding, Has<Ride>), With<Player>>,
    (online, clock): (Res<Online>, Res<TownClock>),
    mut before: ResMut<Before>,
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
    set_off(&slides, (slide, 0), (you, &mut body, &mut jump, &mut walk, &mut riding), (&online, &clock), &mut before, &mut asks, &mut commands);
}

/// Standing on a slide's trough ([`SWEPT`], [`Tubes::under`]), you are
/// swept down that slide from the point of it nearest you: near its mouth
/// slowly ([`TOP`]), and anywhere else at once, as a ride that had come
/// down to there would go on: in the town, on your feet on it, out of your
/// car, sitting on nothing and riding nothing already. Nothing is written
/// while you stand anywhere else.
#[allow(clippy::type_complexity)]
fn sweep(
    slides: Res<Slides>,
    tubes: Res<Tubes>,
    mut me: Query<
        (Entity, &mut Transform, &Venue, &mut PlayerJump, &mut WalkCycle, &mut Riding, Has<Ride>, Has<Shot>, Has<rest::Resting>),
        (With<Player>, Without<Dead>),
    >,
    (online, clock, driving): (Res<Online>, Res<TownClock>, Res<Driving>),
    mut before: ResMut<Before>,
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
    set_off(&slides, (slide, from), (you, &mut body, &mut jump, &mut walk, &mut riding), (&online, &clock), &mut before, &mut asks, &mut commands);
}

/// Sets you off down `slide` from its mark `from`: lying down there, where
/// you stand across its trough and turned as you stand, as the ride throws
/// ([`Thrown`], never lying as on the ride before; the limbs by a number
/// everyone else's device comes to too, [`Style::seed`]); carried, your
/// stick and jump deaf; and the server told, for everyone else in your
/// channel.
#[allow(clippy::too_many_arguments)]
fn set_off(
    slides: &Slides,
    (slide, from): (u8, usize),
    (you, body, jump, walk, riding): (Entity, &mut Transform, &mut PlayerJump, &mut WalkCycle, &mut Mut<Riding>),
    (online, clock): (&Online, &TownClock),
    before: &mut Before,
    asks: &mut MessageWriter<Ask>,
    commands: &mut Commands,
) {
    let Some((line, &start)) = slides.0.get(usize::from(slide)).and_then(|line| Some((line, line.marks.get(from)?))) else {
        return;
    };
    let mut dice = fastrand::Rng::new();
    let pose = pose_after(before.0, &mut dice);
    before.0 = Some(pose);
    let style = Style::of(Style::seed(online.me().map_or(0, |me| me.id), clock.now()));
    let trough = line.marks[line.down_the_trough() - 1].gone;
    let thrown = Thrown::of(&mut dice, pose, style.limbs, trough, line.whirl.is_some());
    // The body turned at once to the way it will lie, head or feet first,
    // and its model going down from the way it stood.
    let facing = body.rotation.to_euler(EulerRot::YXZ).0;
    let spin = if thrown.head_first { std::f32::consts::PI } else { 0.0 };
    let ride = Ride::begun(slide, line, from, thrown, start.out_at(body.translation), spin);
    let (_, at, _) = ride.place(line);
    body.translation = at;
    body.rotation = Quat::from_rotation_y(start.yaw + spin);
    jump.velocity_y = 0.0;
    walk.speed = 0.0;
    riding.set_if_neq(Riding(None));
    let mut lying = Lying::begun(style, thrown.front, if ride.start.is_some() { LIES_DOWN } else { EASE_SECS });
    lying.rolls_to = thrown.rolls_to;
    lying.spin = ride.spin;
    lying.stands = wrap_angle(facing - start.yaw - spin);
    if online.is() {
        asks.write(Ask::Slide(Some(ride.told())));
    }
    commands.entity(you).insert((ride, lying, Frozen { placed: false }, Carried));
}

/// Carries you down the slide you ride, as fast as the slope and the water
/// have you go ([`Ride::step`]), and at its end shoots you out of it at the
/// speed you came down at. Out of the town, or into your car, you are let
/// go of where you are, as you would be.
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
    // On down it: in steps no longer than a ninetieth of a second, so that
    // a long frame is the ride a short one would have been.
    let was_on_the_front = ride.front;
    let steps = (dt * 90.0).ceil().clamp(1.0, 30.0);
    let mut came_down = false;
    for _ in 0..steps as u32 {
        came_down |= ride.step(slide, dt / steps);
    }
    let (mark, at, roll) = ride.place(slide);
    body.translation = at;
    let facing = Quat::from_rotation_y(mark.yaw + ride.spin);
    if body.rotation != facing {
        body.rotation = facing;
    }
    lying.follow(mark.pitch, roll, ride.speed * ride.speed * mark.curve / PULL, dt);
    lying.spin = ride.spin;
    lying.face(ride.front);
    lying.starting = ride.start.is_some();
    if let Some((_, reach)) = ride.start.and_then(|start| start.pace(ride.secs)) {
        lying.reach = reach;
    }
    if came_down {
        lying.lifting += JOLT;
    }
    if ride.front != was_on_the_front && online.is() {
        // Rolled over: everyone else's device is told by the slide's number.
        asks.write(Ask::Slide(Some(ride.told())));
    }
    if ride.gone < slide.length() {
        return;
    }
    // Out of the end, as a knock carries a body (`Shove`), the rest of the
    // way in the air.
    let shot = slide.shot(ride.speed);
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
        let passed = time.delta_secs();
        lies.share = if lies.down { (lies.share + passed / lies.ease.max(0.05)).min(1.0) } else { (lies.share - passed / EASE_SECS).max(0.0) };
        lies.age += dt;
        // Rolling over, the one way, and the start's limbs letting go.
        let turn = (lies.over_to - lies.over).clamp(-ROLLS_AT * passed, ROLLS_AT * passed);
        lies.over += turn;
        lies.held = if lies.starting { 1.0 } else { (lies.held - passed / START_LETS_GO).max(0.0) };
        if lies.share >= 1.0 {
            // Down: it gets up again the way its body faces.
            lies.stands = 0.0;
        }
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
            asks.write(Ask::Slide(Some(ride.told())));
        }
    }
    *was = now;
}

/// Keeps who rides which slide in your channel as the server says it, and
/// forgets it offline. The number someone's limbs are thrown from is worked
/// out as they are first said to ride a slide, and kept while they ride it,
/// rolled over or not.
fn hear(mut tells: MessageReader<Tell>, online: Res<Online>, clock: Res<TownClock>, mut theirs: ResMut<Theirs>) {
    let mut said = None;
    for tell in tells.read() {
        if let Tell::Sliding(everyone) = tell {
            said = Some(everyone);
        }
    }
    match said {
        Some(everyone) => {
            let now: HashMap<u64, (u8, u32)> = everyone
                .iter()
                .map(|rider| {
                    let seed = match theirs.0.get(&rider.who) {
                        Some(&(number, seed)) if told(number).0 == told(rider.slide).0 => seed,
                        _ => Style::seed(rider.who, clock.now() - Style::HEARD_AFTER),
                    };
                    (rider.who, (rider.slide, seed))
                })
                .collect();
            if theirs.0 != now {
                theirs.0 = now;
            }
        }
        None if !online.is() && !theirs.0.is_empty() => theirs.0.clear(),
        None => {}
    }
}

/// Lays everyone else in your channel who rides a slide down in it, as its
/// line has them where their body is now: on the floor where they are
/// across it, turned as their body is, on their front or their back as the
/// server says, their limbs their ride's ([`Style::seed`]); and gets them
/// up as they leave it.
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
        let on = theirs
            .0
            .get(&member.id)
            .map(|&(number, seed)| (told(number), seed))
            .filter(|&((slide, _), _)| venue == Venue::Town && usize::from(slide) < slides.0.len());
        match (on, rider) {
            (Some(((slide, front), seed)), rider) => {
                let known = rider.as_ref().filter(|rider| rider.slide == slide).map(|rider| **rider);
                let ride = &slides.0[usize::from(slide)];
                let index = ride.nearest(place.translation, known.map_or(0, |rider| rider.mark));
                let mark = &ride.marks[index];
                // How fast they go, by how far they have come since the
                // last frame, evened out.
                let pace = match known {
                    Some(rider) if dt > 0.0 => {
                        rider.pace + (place.translation.distance(rider.was) / dt - rider.pace) * (1.0 - (-8.0 * dt).exp())
                    }
                    Some(rider) => rider.pace,
                    None => mark.speed,
                };
                let now = Rider { slide, mark: index, was: place.translation, pace };
                match rider {
                    Some(mut rider) => rider.set_if_neq(now),
                    None => {
                        commands.entity(body).try_insert(now);
                        false
                    }
                };
                // On it, lying as it has them there; off it, out of its end
                // or where they came down, lying flat.
                let on = mark.at.distance_squared(place.translation) < ON_THE_SLIDE * ON_THE_SLIDE;
                let lie = |lying: &mut Lying, dt: f32| {
                    lying.down = true;
                    lying.face(front);
                    if on {
                        let (_, roll) = mark.lies(mark.out_at(place.translation));
                        lying.follow(mark.pitch, roll, pace * pace * mark.curve / PULL, dt);
                        lying.spin = wrap_angle(place.rotation.to_euler(EulerRot::YXZ).0 - mark.yaw);
                        // Pushing along at a slow start, by how they go
                        // near the mouth: through a push while they surge,
                        // and set for the next as they slow.
                        lying.starting = mark.gone < TOP + 2.0 && pace < PUSH_OFF + 0.4;
                        if pace > DRIFTS + 0.4 {
                            let through = if lying.reach >= 1.0 { 0.0 } else { lying.reach };
                            lying.reach = (through + dt / A_PUSH).min(0.999);
                        } else if lying.reach > 0.0 {
                            let next = lying.reach.max(1.0) + dt / 0.23;
                            lying.reach = if next >= 2.0 { 0.0 } else { next };
                        }
                    } else {
                        lying.straighten(dt);
                    }
                };
                match lying {
                    Some(mut lying) => lie(&mut lying, dt),
                    None => {
                        let slowly = on && mark.gone < TOP;
                        let mut lying = Lying::begun(Style::of(seed), front, if slowly { LIES_DOWN } else { EASE_SECS });
                        lie(&mut lying, 0.0);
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

    /// Hajun's three, each from its own platform, 11, 21 and 31 m up, as
    /// `roundtownmapv2.glb` has them since his export of 2026-12-17: the
    /// lowest round and down into the pond; the middle one down, up over a
    /// rise of seven metres and more, and round and down into the pond; the
    /// highest down over two rises into its whirlpool, round it and down
    /// the hole in its middle. Each ride is worked out as it goes since the
    /// night of 2026-12-17 ([`Ride::step`]): what is looked at here is the ride
    /// reckoned from each mouth as the town loads, which each comes near.
    #[test]
    fn the_town_has_three_slides_each_from_its_platform_down_into_the_pond() {
        if !island::TOWN_V2 {
            return;
        }
        let (slides, _) = town();
        assert_eq!(slides.0.len(), 3);
        let rides = [(11.0, 50.0..75.0, 3.5..7.0, false), (21.0, 120.0..150.0, 7.0..11.0, false), (31.0, 160.0..200.0, 10.5..16.0, true)];
        for (slide, (top, metres, secs, whirls)) in slides.0.iter().zip(rides) {
            let (first, last) = (slide.marks[0], slide.marks[slide.marks.len() - 1]);
            assert!((slide.top - top).abs() < 0.01, "{}", slide.top);
            // From the platform's height, or a metre down into a trough
            // whose walls are level with it...
            assert!(first.middle.y < top + 0.2 && first.middle.y > top - 1.0, "{top}: sets off at {}", first.middle.y);
            assert_eq!(slide.whirl.is_some(), whirls, "{top}");
            assert!(last.middle.xz().length() < 24.0, "{top}: ends {} out", last.middle.xz().length());
            let shot = slide.shot(last.speed);
            if whirls {
                // ...down through the hole of its whirlpool, over the pond,
                // and let go of straight down.
                assert!(last.middle.y < 4.3 && last.middle.y > 2.5, "{top}: ends at {}", last.middle.y);
                assert!(shot.xz().length() < 0.01 && shot.y < -3.0, "{top}: {shot}");
            } else {
                // ...down to just over the pond's water, in the pond, and
                // out of the end and on, fast, and down.
                assert!(last.middle.y < 1.5 && last.middle.y > 0.3, "{top}: ends at {}", last.middle.y);
                assert!(shot.xz().length() > 5.0 && shot.y <= 0.0 && shot.length() <= MOST_SHOT + 1e-3, "{top}: {shot}");
            }
            let length = (slide.marks.len() - 1) as f32 * STEP;
            assert!(metres.contains(&length), "{top}: {length} m long");
            assert!(secs.contains(&slide.secs()), "{top}: {} s down", slide.secs());
            // Up a rise no slower than the water carries them, and never
            // faster than the server takes a body to move, along (52 m/s)
            // or up (11 m/s, with 4 m in hand: 3 here).
            for (index, pair) in slide.marks.windows(2).enumerate() {
                assert!(pair[1].secs > pair[0].secs);
                assert!(pair[0].at.distance(pair[1].at) / (pair[1].secs - pair[0].secs) < 35.0);
                // Down a trough a mark every quarter of a metre of its line,
                // and on down its line all the way.
                let on = pair[1].gone - pair[0].gone;
                assert!(on > 0.0 && (index + 1 >= slide.down_the_trough() || (on - STEP).abs() < 0.2 * STEP), "{top}: {on} m on at {:?}", pair[1].middle);
                if pair[1].pitch < -A_RISE {
                    assert!(pair[1].speed >= CARRIED_UP - 0.01, "{top}: {} m/s up at {:?}", pair[1].speed, pair[1].middle);
                }
                for later in slide.marks[index + 1..].iter().take_while(|later| later.secs - pair[0].secs < 3.0) {
                    let (rise, took) = (later.at.y - pair[0].at.y, later.secs - pair[0].secs);
                    assert!(rise < 3.0 + 11.0 * took, "{top}: up {rise} m in {took} s from {:?}", pair[0].at);
                }
            }
            assert!(slide.marks.iter().all(|mark| mark.speed <= FASTEST && mark.roll.abs() <= MOST_ROLL));
            // A rider is on the floor, never further from its middle than
            // the trough is wide, and tipped up its wall in the curves.
            assert!(slide.marks.iter().all(|mark| mark.at.xz().distance(mark.middle.xz()) < 0.8 && (mark.at.y - mark.middle.y).abs() < 0.6));
            assert!(slide.marks.iter().any(|mark| mark.roll.abs() > 0.3), "{top}: never tipped");
        }
        // The two taller go up on the way down, the middle one more than
        // seven metres at once: a trough is followed over a rise.
        let climbs = |slide: &Slide| {
            let mut most: f32 = 0.0;
            let mut lowest = f32::INFINITY;
            for mark in &slide.marks[..slide.down_the_trough()] {
                lowest = lowest.min(mark.middle.y);
                most = most.max(mark.middle.y - lowest);
            }
            most
        };
        assert!(climbs(&slides.0[0]) < 0.3, "{}", climbs(&slides.0[0]));
        assert!(climbs(&slides.0[1]) > 7.0, "{}", climbs(&slides.0[1]));
        assert!(climbs(&slides.0[2]) > 3.0, "{}", climbs(&slides.0[2]));
        // The water's push (Hajun, 2026-12-17: the red slide "needs more
        // momentum near that trough for it to go up that slope again in a
        // natural way"): the middle slide's dip is come through fast, the
        // rise after it slows a rider all the way up, and they top it with
        // speed in hand, nowhere near the least the water carries anyone
        // up at.
        let trough = &slides.0[1].marks[..slides.0[1].down_the_trough()];
        let (mut dip, mut crest, mut most, mut lowest) = (0, 0, 0.0_f32, 0);
        for (index, mark) in trough.iter().enumerate() {
            if mark.middle.y < trough[lowest].middle.y {
                lowest = index;
            }
            if mark.middle.y - trough[lowest].middle.y > most {
                (dip, crest, most) = (lowest, index, mark.middle.y - trough[lowest].middle.y);
            }
        }
        let (through, half_way, over) = (trough[dip].speed, trough[(dip + crest) / 2].speed, trough[crest].speed);
        eprintln!("the middle slide: {through:.1} m/s through its dip, {half_way:.1} half way up, {over:.1} over the top, {most:.1} m up");
        assert!((20.0..27.0).contains(&through), "{through} m/s through the dip");
        assert!((9.0..16.0).contains(&over), "{over} m/s over the top");
        assert!(half_way < through - 3.0 && half_way > over, "{through} {half_way} {over}");
        assert!(trough[dip..=crest].iter().all(|mark| mark.speed > CARRIED_UP + 3.0));
        // Told the server by the slide's number, and four more on the
        // front: there is room for that with four slides or fewer.
        assert!(slides.0.len() <= usize::from(ON_THE_FRONT) && ON_THE_FRONT * 2 <= roundtown_net::MOST_SLIDES);
    }

    /// Since Hajun's export of 2026-12-17 the highest slide ends in a
    /// whirlpool: out of its trough's end a rider goes on to the bowl's
    /// wall, round the bowl the one way, up its wall at first and then in
    /// across its floor, slowing all the way, and down the hole in its
    /// middle, to be let go of under it, straight down into the pond.
    #[test]
    fn the_highest_slide_goes_round_its_whirlpool_and_down_the_hole() {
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
        // The bowl as his model has it: its floor from 0.78 to 5 m out,
        // 4.8 m up at its hole and 5 at its edge.
        let bowls = Bowl::read(named());
        assert_eq!(bowls.len(), 1);
        let (bowl, floors) = &bowls[0];
        assert!((bowl.inner - 0.78).abs() < 0.02 && (bowl.outer - 5.0).abs() < 0.02, "{bowl:?}");
        assert!((bowl.low - 4.8).abs() < 0.02 && (bowl.high - 5.0).abs() < 0.02, "{bowl:?}");
        assert!((bowl.floor(2.99) - 4.9).abs() < 0.02);
        let slide = &slides.0[2];
        let whirl = slide.whirl.expect("a whirlpool");
        assert_eq!(whirl.bowl, *bowl);
        let round = &slide.marks[whirl.from..];
        let out = |mark: &Mark| mark.at.xz().distance(bowl.middle);
        let eased = (WHIRL_EASES_IN / STEP) as usize + 1;
        // Out of the trough's end as it left them: no jump, and no turn.
        let (end, first) = (slide.marks[whirl.from - 1], round[0]);
        assert!(end.at.distance(first.at) < STEP * 1.2 && wrap_angle(first.yaw - end.yaw).abs() < 0.2, "{end:?} {first:?}");
        // Round the one way, two and a half times.
        let mut turned = 0.0;
        for pair in round.windows(2) {
            let (one, two) = (pair[0].at.xz() - bowl.middle, pair[1].at.xz() - bowl.middle);
            if one.length() < 0.3 || two.length() < 0.3 {
                continue;
            }
            let step = one.angle_to(two) * whirl.turn;
            assert!(step > -0.01, "back round by {step} at {:?}", pair[0].at);
            turned += step;
        }
        let turns = turned / std::f32::consts::TAU;
        assert!((turns - WHIRL_TURNS).abs() < 0.3, "{turns} turns");
        // Never through the wall; once on the line, in all the way; on the
        // wall at first, tipped as it is, and flat on the floor after.
        assert!(round.iter().all(|mark| out(mark) < bowl.outer + WHIRL_UP_THE_WALL + 0.05));
        for pair in round[eased..].windows(2) {
            assert!(out(&pair[1]) <= out(&pair[0]) + 0.005, "out again at {:?}", pair[1].at);
        }
        assert!(round.iter().any(|mark| out(mark) > bowl.outer + 0.1 && mark.roll.abs() > 0.5), "never up the wall");
        for mark in &round[eased..] {
            let far = out(mark);
            if far > bowl.inner {
                let floor = floors.seen(mark.at.xz(), bowl.low - 0.3, bowl.low + 2.0).expect("a floor under them");
                assert!((mark.at.y - floor).abs() < 0.01, "{} over the floor at {:?}", mark.at.y - floor, mark.at);
            }
            if far > bowl.inner + 0.3 && far < bowl.outer - 0.4 {
                assert!(mark.roll.abs() < 0.2 && mark.pitch.abs() < 0.2, "{mark:?}");
            }
        }
        // Slowing all the way, to the pace of the hole; five or six seconds
        // of it.
        for pair in round.windows(2) {
            assert!(pair[1].speed <= pair[0].speed + 1e-4);
        }
        let last = round[round.len() - 1];
        assert!((last.speed - WHIRL_ENDS_AT).abs() < 0.05, "{}", last.speed);
        let took = last.secs - end.secs;
        assert!((4.0..8.0).contains(&took), "{took} s in the bowl");
        // Down the hole: the last of it at its middle, straight down, to
        // under the bowl.
        let down = &round[round.len() - 1 - DRAIN_STEPS..];
        for pair in down.windows(2) {
            assert!(out(&pair[1]) < 1e-3 && (pair[0].at.y - pair[1].at.y - STEP).abs() < 1e-3, "{:?}", pair[1].at);
        }
        assert!(last.at.y < bowl.low - 1.0 && last.pitch > 1.0, "{last:?}");
        // And nobody stands in the bowl: its floor sweeps them round from
        // where they stand, as a trough's does.
        let tubes = Tubes::read(named());
        for &mark in &[eased + 20, round.len() / 2, round.len() - 30] {
            let at = round[mark];
            assert!(tubes.under(at.at), "not swept in the bowl at {}", at.at);
            assert_eq!(slides.swept_at(at.at), Some((2, whirl.from + mark)));
        }
    }

    /// The whirlpool's water: a sheet just over the bowl's floor, from its
    /// hole to its edge, and a column down out of the hole to the pond.
    #[test]
    fn the_whirlpool_has_water_over_its_floor_and_falling_out_of_its_hole() {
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
        let bowls = Bowl::read(named());
        let (bowl, floors) = &bowls[0];
        let pools = slides.pools();
        assert_eq!(pools.len(), 1);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) = pools[0].attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("no positions");
        };
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) = pools[0].attribute(Mesh::ATTRIBUTE_UV_0) else {
            panic!("no uv");
        };
        let strip = (BOWL_RINGS + 1) * (ARM_ACROSS + 1);
        assert_eq!(at.len(), BOWL_ARMS * strip + 3 * (BOWL_ROUND + 1));
        let (sheet, column) = at.split_at(BOWL_ARMS * strip);
        // A streak is one lane all its way in, running on toward the hole,
        // and goes round the way riders do.
        let whirl = slides.0.iter().find_map(|slide| slide.whirl).expect("a whirlpool");
        for arm in 0..BOWL_ARMS {
            let lane = &uv[arm * strip..(arm + 1) * strip];
            assert!(lane.iter().all(|at| at[0] >= arm as f32 && at[0] <= arm as f32 + 1.0), "arm {arm}");
            // Down the middle of its strip.
            let middle = |ring: usize| ring * (ARM_ACROSS + 1) + ARM_ACROSS / 2;
            let corner = |ring: usize| Vec3::from(sheet[arm * strip + middle(ring)]).xz() - bowl.middle;
            for ring in 1..=BOWL_RINGS {
                let (before, here) = (corner(ring - 1), corner(ring));
                assert!(here.length() < before.length(), "arm {arm} ring {ring}: not inward");
                assert!(before.perp_dot(here) * whirl.turn > 0.0, "arm {arm} ring {ring}: not round with the riders");
                let (ran, runs) = (lane[middle(ring - 1)][1], lane[middle(ring)][1]);
                assert!(runs > ran && (runs - ran - before.distance(here)).abs() < 0.05, "arm {arm} ring {ring}: {ran} to {runs}");
            }
            // And its swells lie across it, not round the bowl: along the
            // bowl's edge from one side of the strip to the other is most
            // of that way further down the streak.
            let (one, other) = (Vec3::from(sheet[arm * strip]).xz(), Vec3::from(sheet[arm * strip + ARM_ACROSS]).xz());
            let further = lane[ARM_ACROSS][1] - lane[0][1];
            assert!(further > 0.9 * one.distance(other) && further < 1.05 * one.distance(other), "arm {arm}: {further} of {}", one.distance(other));
        }
        // The streaks about as broad as a trough's: half a metre or so at
        // the bowl's edge, by how far round the bowl a strip reaches there
        // and how steeply it goes in.
        let polar = |corner: usize| {
            let out = Vec3::from(sheet[corner]).xz() - bowl.middle;
            (out.length(), out.to_angle())
        };
        let ((far, one), (_, other), (nearer, next)) = (polar(0), polar(ARM_ACROSS), polar(ARM_ACROSS + 1));
        let round = wrap_angle(other - one).abs() * far;
        let steep = ((far - nearer) / (wrap_angle(next - one).abs() * (far + nearer) * 0.5)).atan();
        let broad = round * steep.sin();
        assert!((0.4..0.75).contains(&broad), "{broad} m broad at the edge");
        for &corner in sheet {
            let corner = Vec3::from(corner);
            let far = corner.xz().distance(bowl.middle);
            assert!(far > bowl.inner && far < bowl.outer, "{far}");
            let floor = floors.seen(corner.xz(), bowl.low - 0.3, bowl.low + 1.0).expect("over the floor");
            assert!((corner.y - WATER_UP - floor).abs() < 0.02, "{} over the floor", corner.y - floor);
        }
        for &corner in column {
            let corner = Vec3::from(corner);
            assert!(corner.xz().distance(bowl.middle) < bowl.inner && corner.y <= bowl.low + 1e-3 && corner.y >= POND - 1e-3, "{corner}");
        }
        assert!(pools[0].indices().is_some_and(|indices| indices.len() / 3 < 2000));
    }

    /// Round the whirlpool's bowl the camera is told to look down into it,
    /// from a moment before a rider comes in until they sink into the hole,
    /// and nowhere else on any slide; and the way it looks is never swung
    /// round faster than down a trough, a rider's last turns round the hole
    /// left out of it.
    #[test]
    fn the_camera_looks_down_into_the_bowl_and_is_not_swung_round_the_hole() {
        if !island::TOWN_V2 {
            return;
        }
        let (slides, _) = town();
        let dt = 1.0 / 120.0;
        let swung = |slide: &Slide, from: f32, to: f32| {
            let look = |secs: f32| {
                let mark = slide.at(secs);
                slide.ahead(mark.gone, &mark)
            };
            let (mut most, mut secs) = (0.0_f32, from);
            let mut before = look(secs);
            while secs < to {
                secs += dt;
                let now = look(secs);
                most = most.max(before.angle_to(now).abs() / dt);
                before = now;
            }
            most
        };
        let mut down_a_trough = 0.0_f32;
        for slide in &slides.0 {
            let trough = slide.marks[slide.down_the_trough() - 1].secs;
            down_a_trough = down_a_trough.max(swung(slide, 0.5, trough));
        }
        let mut bowls = 0;
        for slide in &slides.0 {
            let Some(whirl) = slide.whirl else {
                assert!((0..=400).all(|step| !slide.in_a_bowl(slide.length() * step as f32 / 400.0, 20.0)));
                continue;
            };
            bowls += 1;
            let (into, sinking) = (slide.marks[whirl.from], slide.marks[whirl.sinks]);
            assert!(whirl.from < whirl.held && whirl.held < whirl.sinks && whirl.sinks < slide.marks.len() - DRAIN_STEPS);
            let ahead = into.speed * LOOKS_AHEAD;
            assert!(!slide.in_a_bowl(into.gone - ahead - 0.3, into.speed) && slide.in_a_bowl(into.gone - ahead + 0.3, into.speed));
            assert!(slide.in_a_bowl(into.gone, into.speed) && slide.in_a_bowl(sinking.gone - 0.05, sinking.speed));
            assert!(!slide.in_a_bowl(sinking.gone, sinking.speed) && !slide.in_a_bowl(slide.length(), 4.0));
            // Round it a good while, and down the hole and out in under a
            // second.
            assert!(sinking.secs - into.secs > 3.0, "{} s round the bowl", sinking.secs - into.secs);
            assert!(slide.secs() - sinking.secs < 1.0, "{} s down the hole", slide.secs() - sinking.secs);
            let round = swung(slide, into.secs, slide.secs());
            eprintln!("the camera is swung {round:.2} rad/s at the most round the bowl, {down_a_trough:.2} down a trough");
            assert!(round < down_a_trough.max(5.0), "{round} rad/s round the bowl, {down_a_trough} down a trough");
            // Held from by the hole on.
            let held = slide.marks[whirl.held];
            assert!(held.at.xz().distance(whirl.bowl.middle) < whirl.bowl.inner + HELD_BY_THE_HOLE);
            let last = slide.marks[slide.marks.len() - 1];
            assert_eq!(slide.ahead(last.gone, &last), held.ahead());
        }
        assert_eq!(bowls, 1);
    }

    /// Since 2026-12-17 (Hajun's): anywhere on a trough's floor you are
    /// swept down that slide from where you stand; on a platform or a pad,
    /// in the pond or in the air over a trough, you are not. The pads are
    /// of the troughs' own materials since his export of that evening,
    /// twenty of them, and are pads by their size.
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
        let floors = Floors::of(&pieces(named(), Piece::Trough));
        for (index, slide) in slides.0.iter().enumerate() {
            let last = slide.down_the_trough() - 1;
            for mark in [3, 40, last / 3, last / 2, 2 * last / 3, last - 6, last] {
                let at = slide.marks[mark];
                // Where a rider lies, and on the floor at the trough's
                // middle (which is evened out down the ride).
                assert!(tubes.under(at.at), "slide {index} mark {mark}: not on it at {}", at.at);
                let floor = floors.seen(at.middle.xz(), at.middle.y - 0.5, at.middle.y + 1.2).expect("a floor at its middle");
                assert!(tubes.under(at.middle.with_y(floor + 0.02)), "slide {index} mark {mark}: not on its middle");
                assert_eq!(slides.swept_at(at.at), Some((index as u8, mark)), "slide {index} mark {mark}");
                // In the air over its middle, nothing.
                assert!(!tubes.under(at.middle.with_y(floor + 0.7)), "slide {index} mark {mark}: in the air");
            }
            // On its platform, by its mouth, where its bubble is: not swept.
            let mouth = slide.marks[0];
            for back in [1.0, 2.0, 3.0] {
                let on = mouth.middle.xz() - mouth.ahead() * back;
                assert!(!tubes.under(Vec3::new(on.x, slide.top, on.y)), "slide {index}: swept {back} m back on its platform");
            }
        }
        // On every pad's top, its middle: not swept. (What is under the
        // ground is no pad: three pieces hidden in his `.blend` are in the
        // export, nine metres down.)
        let mut pads = 0;
        for (material, corners) in named().filter(|&(material, corners)| Piece::of(material, corners) == Some(Piece::Stand)) {
            let all = || corners.iter().flatten();
            let top = all().map(|corner| corner.y).fold(f32::NEG_INFINITY, f32::max);
            if Platform::of(corners).is_some() || top < 0.0 {
                continue;
            }
            let middle = all().map(|corner| corner.xz()).sum::<Vec2>() / all().count() as f32;
            assert!(!tubes.under(Vec3::new(middle.x, top, middle.y)), "{material}: a pad at {middle} swept");
            pads += 1;
        }
        assert_eq!(pads, 20, "the pads");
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
                Lying::begun(Style::loose(), false, EASE_SECS),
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
        // And so down its line by the metre, which each ride goes by.
        assert_eq!(slide.along(-1.0), slide.marks[0]);
        assert_eq!(slide.along(slide.length() + 5.0), slide.marks[slide.marks.len() - 1]);
        let half = slide.along((one.gone + two.gone) * 0.5);
        assert!(half.middle.distance(one.middle.lerp(two.middle, 0.5)) < 1e-4);
        // Lying in the trough's middle is lying on its floor there, and
        // out to either side, up its wall, tipped toward the middle.
        let mark = slide.marks[100];
        let (middle, _) = mark.lies(0.0);
        assert!(middle.xz().distance(mark.middle.xz()) < 1e-4 && (middle.y - mark.middle.y).abs() < 0.15, "{middle} {}", mark.middle);
        let ((left, tipped_left), (right, tipped_right)) = (mark.lies(-mark.room), mark.lies(mark.room));
        assert!(left.y > middle.y + 0.05 && right.y > middle.y + 0.05, "{left} {middle} {right}");
        assert!(tipped_left < -0.2 && tipped_right > 0.2, "{tipped_left} {tipped_right}");
        assert!((mark.out_at(right) - mark.room).abs() < 1e-3 && mark.lies(9.0) == mark.lies(mark.room));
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
        let floors = Floors::of(&pieces(named(), Piece::Trough));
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
                assert!((five[2][1] - mark.middle.y).abs() < 0.6, "row {row}: {} by {}", five[2][1], mark.middle.y);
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
        let mut lying = Lying::begun(Style::loose(), false, EASE_SECS);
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
        let mut lying = Lying::begun(Style::loose(), false, EASE_SECS);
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

    /// Since the night of 2026-12-17 (Hajun's): set off near a trough's mouth, a ride
    /// begins slowly, lying down and pushing along a few times before the
    /// water has it; set down anywhere further along, it goes on at once
    /// at the speed a ride comes there with.
    #[test]
    fn a_ride_from_the_mouth_begins_slowly_and_one_from_further_down_at_once() {
        let start = Start { waits: 0.7, pushes: 3, fast: 1.8, rests: 0.2 };
        assert!((start.secs() - (0.7 + 2.0 * (A_PUSH + 0.2) + A_PUSH * 0.5)).abs() < 1e-5);
        // Lying down: drifting, the limbs reached out.
        assert_eq!(start.pace(0.3), Some((DRIFTS, 0.0)));
        // The middle of a push: at its fastest, half way through.
        let (speed, reach) = start.pace(0.7 + A_PUSH * 0.5).expect("pushing");
        assert!((speed - 1.8).abs() < 1e-3 && (reach - 0.5).abs() < 1e-3, "{speed} {reach}");
        // Its end: all but stopped, pushed through; and the rest after it,
        // reaching out again.
        let (speed, reach) = start.pace(0.7 + A_PUSH - 0.001).expect("pushing");
        assert!(speed < DRIFTS + 0.01 && reach > 0.99, "{speed} {reach}");
        let (speed, reach) = start.pace(0.7 + A_PUSH + 0.1).expect("resting");
        assert!(speed == DRIFTS && (reach - 1.5).abs() < 1e-3, "{speed} {reach}");
        // The last push is not let die away: the water has you from its
        // middle, at its fastest.
        let (speed, _) = start.pace(start.secs() - 0.001).expect("pushing");
        assert!((speed - 1.8).abs() < 0.01, "{speed}");
        assert_eq!(start.pace(start.secs()), None);
        // Whatever is thrown, between a second and a quarter and three
        // and a half of it.
        let mut dice = fastrand::Rng::with_seed(5);
        let mut lengths = Vec::new();
        for _ in 0..300 {
            let start = Start::thrown(&mut dice);
            assert!((1.25..3.5).contains(&start.secs()), "{start:?}");
            lengths.push(start.secs());
        }
        assert!(lengths.iter().any(|&secs| secs < 1.8) && lengths.iter().any(|&secs| secs > 2.9));
        if !island::TOWN_V2 {
            return;
        }
        let (slides, _) = town();
        for slide in &slides.0 {
            let ride = Ride::begun(0, slide, 3, Thrown::plain(), 0.0, 0.0);
            assert!(ride.start.is_some() && ride.speed == DRIFTS);
            let from = (TOP / STEP) as usize + 4;
            let ride = Ride::begun(0, slide, from, Thrown::plain(), 0.0, 0.0);
            assert!(ride.start.is_none() && ride.speed == slide.marks[from].speed && ride.speed > 4.0, "{}", ride.speed);
            // And in a whirlpool's bowl, round it at once.
            if let Some(whirl) = slide.whirl {
                let ride = Ride::begun(0, slide, whirl.from + 40, Thrown::plain(), 0.0, 0.0);
                assert!(ride.start.is_none() && ride.speed == slide.marks[whirl.from + 40].speed);
            }
        }
    }

    /// Each ride is worked out as it goes, and no two are alike (Hajun,
    /// 2026-12-17: "each time ur ride it, it needs some variation so it
    /// doesnt feel like ur just watching a recording"): whatever is thrown
    /// for it, it stays on the trough's floor between its walls, comes to
    /// the end, rolls over where the ride throws it, and never moves as the
    /// server would not take a body to move (52 m/s along; up 11 m/s, with
    /// 4 m in hand: 3 here).
    #[test]
    fn each_ride_is_its_own_and_every_one_stays_in_the_trough_and_comes_to_the_end() {
        if !island::TOWN_V2 {
            return;
        }
        let (slides, _) = town();
        let h = 1.0 / 60.0;
        for (number, slide) in slides.0.iter().enumerate() {
            let trough = slide.marks[slide.down_the_trough() - 1].gone;
            let mut took: Vec<f32> = Vec::new();
            let (mut fastest, mut highest, mut widest) = (0.0_f32, 0.0_f32, 0.0_f32);
            for seed in 0..32_u32 {
                let mut dice = fastrand::Rng::with_seed(u64::from(seed) * 7919 + number as u64);
                let style = Style::of(seed.wrapping_mul(2_654_435_761));
                let thrown = Thrown::of(&mut dice, (seed % 4) as u8, style.limbs, trough, slide.whirl.is_some());
                let mut ride = Ride::begun(number as u8, slide, 0, thrown, 0.0, 1.0);
                let start = ride.start.expect("a slow start from the mouth");
                let mut track: Vec<(f32, Vec3)> = Vec::new();
                let (mut rolled, mut let_go_at) = (0, 0.0);
                while ride.gone < slide.length() {
                    let was = ride.front;
                    ride.step(slide, h);
                    rolled += usize::from(ride.front != was);
                    let (mark, at, roll) = ride.place(slide);
                    assert!(ride.out.abs() <= mark.room + 1e-4 && roll.abs() <= MOST_ROLL + 1e-4, "{number}: {} out, tipped {roll}", ride.out);
                    assert!((0.0..=MOST_HOP).contains(&ride.hop) && ride.speed <= FASTEST && ride.speed > 0.0);
                    assert!(at.is_finite() && at.distance(mark.middle) < 1.6, "{number}: {at} by {}", mark.middle);
                    if ride.start.is_some() {
                        // The slow start: a metre or two, never fast.
                        assert!(ride.speed <= start.fast + 1e-3 && ride.gone < 2.6, "{number}: {} m/s {} m down", ride.speed, ride.gone);
                        let_go_at = ride.secs;
                    }
                    fastest = fastest.max(ride.speed);
                    highest = highest.max(ride.hop);
                    widest = widest.max(ride.out.abs());
                    track.push((ride.secs, at));
                    assert!(ride.secs < 60.0, "{number}: never down");
                }
                assert!((let_go_at - start.secs()).abs() < 2.0 * h, "{let_go_at} {}", start.secs());
                assert_eq!(rolled, thrown.rolls.iter().filter(|at| at.is_finite()).count());
                // As the server is told it, fifteen times a second.
                for (index, &(secs, at)) in track.iter().enumerate().step_by(4) {
                    for &(later, to) in track.iter().skip(index + 4).step_by(4).take_while(|&&(later, _)| later - secs < 3.0) {
                        let passed = later - secs;
                        assert!(to.y - at.y < 3.0 + 11.0 * passed, "{number}: up {} m in {passed} s from {at}", to.y - at.y);
                        assert!(at.distance(to) < 2.0 + 40.0 * passed, "{number}: {} m in {passed} s from {at}", at.distance(to));
                    }
                }
                took.push(ride.secs);
            }
            let (least, most) = (took.iter().copied().fold(f32::INFINITY, f32::min), took.iter().copied().fold(0.0, f32::max));
            eprintln!(
                "slide {number}: {:.2} s reckoned from the mouth; rides of {least:.2} to {most:.2} s, the fastest {fastest:.1} m/s, {highest:.2} m off the floor at the most, {widest:.2} m across",
                slide.secs()
            );
            // No two alike, and none far from the ride reckoned from the
            // mouth with its start before it.
            assert!(most - least > 1.0, "{number}: {least} to {most} s");
            assert!(least > slide.secs() + 0.8 && most < slide.secs() * 1.35 + 4.5, "{number}: {least} to {most} s, {} reckoned", slide.secs());
            for pair in took.windows(2) {
                assert!((pair[0] - pair[1]).abs() > 1e-3);
            }
        }
    }

    /// Shot out of a trough's end as fast as a rider may be, they come down
    /// in the pond, short of its rim (its water is 24.8 m out): carried on
    /// as a knock carries a body, dying away by Minecraft's tick, 0.91 in
    /// the air and 0.546 on the ground (`melee` in `ui.ron`).
    #[test]
    fn shot_out_of_a_trough_s_end_at_the_fastest_a_rider_comes_down_in_the_pond() {
        if !island::TOWN_V2 {
            return;
        }
        let (slides, _) = town();
        for slide in slides.0.iter().filter(|slide| slide.whirl.is_none()) {
            let end = slide.marks[slide.marks.len() - 1];
            let shot = slide.shot(FASTEST);
            assert!((shot.length() - MOST_SHOT).abs() < 1e-3);
            let (mut at, mut across, mut falling, mut down) = (end.at, shot.xz(), shot.y, false);
            let dt = 1.0 / 120.0;
            for _ in 0..600 {
                if !down {
                    falling -= crate::GRAVITY * dt;
                    at.y += falling * dt;
                    down = at.y <= crate::WATER_Y;
                }
                at += Vec3::new(across.x, 0.0, across.y) * dt;
                across *= (if down { 0.546_f32 } else { 0.91 }).powf(dt * 20.0);
            }
            assert!(down && across.length() < 0.1, "{at} {across}");
            let (out, went) = (at.xz().length(), at.xz().distance(end.at.xz()));
            eprintln!("shot from {:.1} m out at {MOST_SHOT} m/s: down {out:.1} m out, {went:.1} m on", end.at.xz().length());
            assert!(out < 24.0 && went > 2.0, "{out} m out, {went} m on");
        }
    }

    /// Head or feet first, on the front or the back (Hajun, 2026-12-17:
    /// "going down on ur back forward/background/front/back (randomly each
    /// time)"): never as on the ride before; and each lies as it says, its
    /// middle where the rider is, the same height off the floor.
    #[test]
    fn head_or_feet_first_on_the_front_or_the_back_and_never_as_the_ride_before() {
        let mut dice = fastrand::Rng::with_seed(11);
        let mut seen = [0; 4];
        let mut before = None;
        for _ in 0..400 {
            let pose = pose_after(before, &mut dice);
            assert!(before != Some(pose) && usize::from(pose) < POSES.len());
            seen[usize::from(pose)] += 1;
            before = Some(pose);
        }
        assert!(seen.iter().all(|&times| times > 60), "{seen:?}");
        let rest = Transform::default();
        for (head_first, front) in POSES {
            let mut lying = Lying::begun(Style::loose(), front, EASE_SECS);
            lying.share = 1.0;
            lying.spin = if head_first { std::f32::consts::PI } else { 0.0 };
            // The body is turned `spin` from the way the slide goes, -Z
            // here, and its model laid in it.
            let body = Transform::from_rotation(Quat::from_rotation_y(lying.spin));
            let model = body * laid(&lying, &rest);
            let (head, feet, middle) = (model.transform_point(Vec3::Y * 1.6), model.transform_point(Vec3::ZERO), model.transform_point(Vec3::Y * MIDDLE));
            let face = model.rotation * Vec3::NEG_Z;
            assert!(if head_first { head.z < -0.7 && feet.z > 0.7 } else { head.z > 0.7 && feet.z < -0.7 }, "{head_first} {front}: {head} {feet}");
            assert!(if front { face.y < -0.999 } else { face.y > 0.999 }, "{head_first} {front}: {face}");
            assert!(middle.distance(Vec3::Y * LIFT) < 1e-4 && (head.y - LIFT).abs() < 1e-3, "{middle} {head}");
            // Down a slope, whichever end is behind is up it.
            lying.pitch = 0.3;
            let model = body * laid(&lying, &rest);
            let (head, feet) = (model.transform_point(Vec3::Y * 1.6), model.transform_point(Vec3::ZERO));
            let (ahead, behind) = if head_first { (head, feet) } else { (feet, head) };
            assert!(behind.y > ahead.y + 0.3 && behind.z > ahead.z + 1.0, "{head_first} {front}: {ahead} {behind}");
            // Tipped to the rider's left, up the right hand wall: whatever
            // faces up leans to the left of the way they go.
            lying.pitch = 0.0;
            lying.roll = 0.5;
            let model = body * laid(&lying, &rest);
            let up = model.rotation * if front { Vec3::Z } else { Vec3::NEG_Z };
            assert!(up.x < -0.4 && up.y > 0.8, "{head_first} {front}: {up}");
        }
        // Rolling over: the one way round, half a turn at a time, and only
        // when it lies on the other side.
        let mut lying = Lying::begun(Style::loose(), false, EASE_SECS);
        lying.face(false);
        assert_eq!(lying.over_to, 0.0);
        lying.face(true);
        lying.face(true);
        assert!((lying.over_to - std::f32::consts::PI).abs() < 1e-6);
        lying.face(false);
        assert!((lying.over_to - std::f32::consts::TAU).abs() < 1e-6);
        let mut lying = Lying::begun(Style::loose(), true, EASE_SECS);
        lying.rolls_to = -1.0;
        assert!((lying.back() + 1.0).abs() < 1e-6);
        lying.face(false);
        assert!(lying.over_to.abs() < 1e-6);
    }

    /// Whatever a ride throws for the limbs (Hajun, 2026-12-17: "ye the
    /// limb animation could even be a bit like absurd sometimes."), none
    /// goes into the floor: toward the sky is off the front on the back and
    /// off the back on the front, and on the back a knee bends no further
    /// than keeps the foot up. Every kind is thrown, and the four absurd
    /// ones a third of the time.
    #[test]
    fn whatever_the_limbs_do_none_goes_into_the_floor() {
        use WalkBoneKind::{ArmL, ArmR, ShinL, ShinR, ThighL, ThighR};
        let mut thrown: Vec<Limbs> = Vec::new();
        for seed in 0..600_u32 {
            let style = Style::of(seed.wrapping_mul(2_654_435_761));
            thrown.push(style.limbs);
            for front in [false, true] {
                let mut lying = Lying::begun(style, front, EASE_SECS);
                lying.share = 1.0;
                for (step, held) in (0..80).zip([0.0, 0.0, 0.0, 1.0, 0.5].into_iter().cycle()) {
                    lying.age = step as f32 * 0.043;
                    lying.held = held;
                    lying.reach = (step % 7) as f32 / 3.0;
                    lying.spin = if step % 2 == 0 { 0.0 } else { std::f32::consts::PI };
                    for kind in [ArmL, ArmR, ThighL, ThighR] {
                        let (out, up) = limb_angles(kind, &lying);
                        assert!(out.is_finite() && up.is_finite() && out.abs() < 3.2 && up.abs() < 3.2, "{style:?}: {out} {up}");
                        assert!(if front { up <= 1e-4 } else { up >= -1e-4 }, "{style:?} front {front}: {up}");
                        assert!(limb(kind, 0.2, &lying).is_normalized());
                    }
                    for (thigh, shin) in [(ThighL, ShinL), (ThighR, ShinR)] {
                        let ((_, lifted), (_, knee)) = (limb_angles(thigh, &lying), limb_angles(shin, &lying));
                        assert!(knee <= 0.0 && knee > -1.7, "{style:?}: {knee}");
                        if !front {
                            assert!(-knee <= 2.0 * lifted + 0.3, "{style:?}: the knee {knee}, the thigh up {lifted}");
                        }
                    }
                }
            }
        }
        for (kind, _) in Limbs::OF_A_HUNDRED {
            assert!(thrown.contains(&kind), "{kind:?} never thrown");
        }
        let absurd = thrown.iter().filter(|kind| matches!(kind, Limbs::Zombie | Limbs::Paddle | Limbs::Bicycle | Limbs::Flail)).count();
        assert!((150..240).contains(&absurd), "{absurd} of 600");
        assert_eq!(Limbs::OF_A_HUNDRED.iter().map(|&(_, share)| share).sum::<u32>(), 100);
    }

    /// A ride's limbs are thrown from a number its rider's device and
    /// everyone else's both come to, with nothing sent for it; and which
    /// side they lie on is told by the slide's number.
    #[test]
    fn a_ride_s_limbs_are_its_rider_s_and_everyone_else_s_by_the_same_number() {
        // 1,797,000,003 is three seconds into a turn of the clock's eight.
        let now = 1_797_000_003.0;
        assert_eq!(Style::seed(7, now), Style::seed(7, now + 4.9));
        assert_ne!(Style::seed(7, now), Style::seed(7, now + 5.1));
        assert_ne!(Style::seed(7, now), Style::seed(8, now));
        assert_ne!(Style::seed(0, now), Style::seed(0, now + 8.0));
        // Heard a moment after it began, by someone else's device.
        assert_eq!(Style::seed(7, now), Style::seed(7, now + 0.3 - Style::HEARD_AFTER));
        assert_eq!(Style::of(Style::seed(7, now)), Style::of(Style::seed(7, now + 1.0)));
        for slide in 0..3 {
            for front in [false, true] {
                assert_eq!(told(slide + if front { ON_THE_FRONT } else { 0 }), (slide, front));
            }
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
