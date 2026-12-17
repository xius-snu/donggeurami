//! Round Town, played from behind you, or through your own eyes, with WASD or
//! touch.
//!
//! The app opens in the town, with you and seven others already standing in
//! it (`lobby`). Walk up to any of them and you can talk to them (`talk`).
//! The House Builder, at the door of their house in the town, asks whether
//! you want to play their game (`builder`).
//!
//! `#[bevy_main]` generates the `android_main` entry point. Desktop and iOS
//! both reach [`main`] through `src/main.rs`; on iOS that binary *is* the app
//! executable, which `mobile/ios/build_rust.sh` drops into the .app bundle.

use bevy::app::{PluginGroupBuilder, TaskPoolOptions, TaskPoolPlugin, TaskPoolThreadAssignmentPolicy};
use bevy::audio::AudioPlugin;
use bevy::gilrs::GilrsPlugin;
use bevy::gltf::GltfPlugin;
use bevy::gltf::convert_coordinates::GltfConvertCoordinates;
use bevy::light::cluster::{ClusterConfig, GlobalClusterSettings};
use bevy::log::LogPlugin;
use bevy::pbr::PbrPlugin;
use bevy::prelude::*;
use bevy::render::view::NoIndirectDrawing;
use bevy::window::WindowResolution;
use bevy::world_serialization::WorldInstanceReady;


mod ai;
mod arena;
mod back;
mod bag;
// The Black Market's nine, as this device draws and hears them (since
// 2026-12-13): a file to each.
mod black;
mod bubble;
#[cfg(test)] mod blend_in_bake;
mod bridge;
mod build;
mod builder;
mod minimap;
mod car;
mod chat;
mod coins;
mod games;
mod search;
mod vote;
mod profile;
mod rank;
mod leaderboard;
mod land;
mod clock;
mod compass;
mod customize;
mod drivers;
mod drive;
mod dynamite;
mod editor;
mod font;
mod fountain;
mod friends;
mod hud;
mod indoors;
mod intro;
mod island;
mod lamps;
mod lava;
mod log_file;
mod lobby;
mod login;
mod fire;
mod flick;
mod loot;
mod map;
mod market;
mod net;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod pace;
mod pass;
mod passenger;
mod push;
mod quick;
mod range;
mod rating;
mod speech;
mod roads;
mod safe;
mod scene;
mod see_through;
mod settings;
mod sentry;
mod snare;
mod shop;
mod signup;
mod sky;
mod sound;
mod resident;
mod rest;
mod slide;
mod tags;
mod talk;
mod trail;
mod ui;
mod utility;
mod window;
mod gear;
// The four games of 2026-11-18: the tables they are played at, and each
// game on this device.
mod table;
mod blend_in;
mod knock_off;
mod bridge_race;
mod last_stand;
mod working;
mod storage;
#[cfg(test)] mod race_bake;
use island::{Island, Islands, Venue};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
#[cfg(any(target_os = "android", target_os = "ios"))]
use bevy::window::{MonitorSelection, WindowMode};
#[cfg(target_os = "android")]
use bevy::window::PrimaryWindow;

const MOVE_SPEED: f32 = 7.0;
const TURN_SPEED: f32 = 22.0;
const JUMP_SPEED: f32 = 8.5;
const GRAVITY: f32 = 22.0;
/// Gravity on the way down: heavier than on the way up, so that a fall is
/// quick without a jump losing any of its height.
const FALL_GRAVITY: f32 = GRAVITY * 1.5;
const PLAYER_HEIGHT: f32 = 1.6;
const PLAYER_RADIUS: f32 = 0.45;
/// How far out from the middle of a body its legs reach, in metres: the
/// model's legs, side by side, are 0.42 m across, where its body and arms
/// are 0.86 ([`PLAYER_RADIUS`]). A body stands on whatever is under its legs
/// (`support`), and below [`HIP_HEIGHT`] its legs are all of it there is to
/// bump into anything (`resolve_player_solids`).
const LEG_RADIUS: f32 = 0.21;
/// How high over its feet a body's legs go before it widens into its body
/// and arms, in metres: the top of the model's legs. It is as wide as it
/// gets by [`WAIST_HEIGHT`].
const HIP_HEIGHT: f32 = 0.65;
const WAIST_HEIGHT: f32 = 0.8;
/// How much higher the ground under a body's legs can be than the ground
/// under the middle of it and still be the one slope, in metres: the bridge,
/// the steepest ground there is at 15°, rises 0.06 m across the legs. Higher
/// than that, the body is standing on an edge (`support`).
const EDGE_RISE: f32 = 0.15;
/// Points round the middle of a body's feet, as far out as its legs reach.
const UNDER_THE_LEGS: [Vec2; 8] = {
    let (r, d) = (LEG_RADIUS, LEG_RADIUS * std::f32::consts::FRAC_1_SQRT_2);
    [
        Vec2::new(r, 0.0),
        Vec2::new(d, d),
        Vec2::new(0.0, r),
        Vec2::new(-d, d),
        Vec2::new(-r, 0.0),
        Vec2::new(-d, -d),
        Vec2::new(0.0, -r),
        Vec2::new(d, -d),
    ]
};
const TREE_TRUNK_RADIUS: f32 = 1.1;
const TREE_TRUNK_HEIGHT: f32 = 6.5;
const WATER_JUMP_SLOP: f32 = 0.22;
const JUMP_COYOTE: f32 = 0.14;
/// How far under a ceiling a jump stops the head, in metres.
const HEAD_CLEARANCE: f32 = 0.02;
const JUMP_BUFFER: f32 = 0.12;
const LOOK_HEIGHT: f32 = PLAYER_HEIGHT * 0.75;
/// The height everyone arrives at, and the height of the path round the
/// pond in `roundtownmap.glb`, where they arrive in the town: they settle on
/// whatever is under them from there.
const LAND_TOP: f32 = 0.0;
/// The sea, everywhere the island is not: z = -0.5 in Blender, which leaves the
/// lowest ground on either island — the town's roads, the home's sand, both at
/// z = -0.2 — just clear of it.
const WATER_Y: f32 = -0.5;
const WATER_WADE: f32 = 0.58;
const WATER_BOB_AMP: f32 = 0.07;
const WATER_BOB_SPEED: f32 = 1.7;
const WATER_MOVE_SCALE: f32 = 0.72;
/// The highest a body steps up onto without jumping, in metres: anything
/// under half a metre. Half a metre itself takes a jump, like the fountain's
/// rim out of its basin (Hajun, 2026-09-30); the 5 mm short of it keep a rise
/// of exactly that from going either way as its height rounds. It was 0.75
/// until 2026-09-30, when Hajun made it 0.5. It is also the height under which
/// nothing in the way counts as a wall (`Island::walls`), so that what is
/// taller than this has to be jumped onto or walked round.
const LAND_STEP_UP: f32 = 0.495;
const OCEAN_LIMIT: f32 = 580.0;
/// How far down into the void a body falls before it is dead, in metres
/// (`arena::reap`, which puts it back where it arrived after its while):
/// the file's `arena.fall_to_die` below the land, 30 m as first written,
/// about a second and a half's fall, well under the map's underside, 3 m
/// down (15 m until the night of 2026-11-07, Hajun: "for falling make it
/// so u need to drop a bit more z to actually die"). Only over the void,
/// where there is no sea to come down in (`island::bottomless`).
pub(crate) fn void_y() -> f32 {
    LAND_TOP - ui::ui().arena.fall_to_die
}
const CAMERA_DISTANCE: f32 = 10.0;
/// The nearest the camera stands behind you, in metres. Zoomed in nearer, it
/// goes into your eyes ([`SWAP_ZOOM`]). 2.5 until 2026-11-01, when Hajun
/// found "the max zoom in is not zoomed in enough" and asked for the camera
/// to come closer before it goes into your eyes; 1.5 until 2026-11-25, when
/// they found "the gap between the max zoom in to the player and the switch
/// to first person is too big". About as near as it can come at every tilt
/// with you still drawn: the top edge of what [`inside_you`] takes for you
/// is 0.81 m from the point it circles. From here your head is 0.4 m off at
/// the nearest, looking straight down on it, twice as far as the corners of
/// the near plane reach ([`CAMERA_RADIUS`]).
const CAMERA_DISTANCE_MIN: f32 = 0.85;
/// The nearest it stands looking up past you, in metres: looking up it comes
/// in to a share of how far out it stands ([`CAMERA_LOOK_UP_DISTANCE`] of
/// [`CAMERA_DISTANCE`]), which from [`CAMERA_DISTANCE_MIN`] would put it
/// inside you.
const CAMERA_LOOK_UP_NEAREST: f32 = 0.8;
/// The furthest it stands, in metres: 15 until Hajun asked for a little more
/// (2026-10-09).
const CAMERA_DISTANCE_MAX: f32 = 18.0;
/// How much further a zoom has to go than the camera can, as a ratio, before
/// it goes on into your eyes from as near as it stands behind you, or back
/// out behind you from your eyes: a tenth, a notch of the wheel, so that
/// fingers that waver as a pinch ends do not swap it back and forth.
const SWAP_ZOOM: f32 = 1.1;
const ZOOM_WHEEL: f32 = 0.12;
const CAMERA_FAR: f32 = 4000.0;
// How far over you the camera stands as you get into the car (`drive`),
// looking straight down, and the nearest and the furthest it zooms there,
// are the file's, `assets/ui.ron`'s `car.overhead`, `overhead_nearest` and
// `overhead_furthest` (24, 7 and 60 as first written: the car is 6.5 m long,
// and the roads 12 m wide).
const STICK_DEADZONE: f32 = 0.18;
/// The stick: 22 until 2026-11-01, when Hajun asked for "slightly" bigger.
/// It grows up and to the right from where its corner sits.
const STICK_SIZE_VMIN: f32 = 25.0;
/// 8 until Hajun asked for "very very slightly more left" (2026-11-01).
const STICK_LEFT_VW: f32 = 7.0;
const STICK_BOTTOM_VH: f32 = 11.0;
/// The jump button: nearly as big as the stick, and nearer the corner than
/// the stick is (Hajun, 2026-10-31: bigger, "especially jump button", and
/// "slightly closer to the bottom right corner"; 18, 8 and 11 until then;
/// then 5 and 7 for a night, until "very slightly more margin from the
/// bottom right corner", 2026-11-01, and then "move them up very very
/// slightly"). The three buttons round it are placed from it
/// (`hud::show_top_bar`).
const JUMP_SIZE_VMIN: f32 = 22.0;
const JUMP_RIGHT_VW: f32 = 6.0;
const JUMP_BOTTOM_VH: f32 = 9.0;
/// Knock Off's jump button, as its right and bottom offsets in the box
/// round the jump button and its size, in shares of the short side: since
/// 2026-12-06 the check's size and directly to the check's left, level with
/// it, the check standing where the town's jump button is (Hajun,
/// 2026-12-05: "i want the check button to be the default size for all
/// these other buttons: jump, up, down. and move the jump button directly
/// left side of the check button"; the town's, in the town's place, from
/// 2026-11-27 until then), and since later that day, with the check, a
/// little bigger (Hajun: "increase the size of all these buttons slightly",
/// 15 for 13). Here, not with the rest of Knock Off's buttons
/// (`knock_off::screen`), because [`hud_layout`] reads the presses on it:
/// the button drawn and the place a finger is looked for go by this one
/// number.
pub(crate) const KNOCK_OFF_JUMP: (f32, f32, f32) = (21.0, 3.5, 15.0);
const LOOK_SENSITIVITY: f32 = 0.0045;
/// How much more a finger dragged across a phone's screen turns the camera
/// than the mouse does for the same distance (Hajun, 2026-11-01: "increase
/// the camera panning ... sensitivity slightly so each drag rotates the
/// camera bit more"; the same as the mouse until then).
#[cfg(any(target_os = "android", target_os = "ios"))]
const TOUCH_LOOK_GAIN: f32 = 1.25;
const PITCH_MIN: f32 = -1.22;
/// As far down as the camera tips: straight down, for a view of the tops of
/// things (Hajun, 2026-10-09). It stopped at 1.2, about 69°, until then.
const PITCH_MAX: f32 = std::f32::consts::FRAC_PI_2;
const CAMERA_LOOK_UP_DISTANCE: f32 = 2.72;
const CAMERA_LOOK_UP_HEIGHT: f32 = 0.58;
const LOOK_UP_FOCUS_HEIGHT: f32 = PLAYER_HEIGHT * 0.9;
const LOOK_UP_EXTRA_PITCH: f32 = 0.52;
/// How much the camera takes in, top to bottom: about 66°, which is 98°
/// across a 16:9 screen and 110° across a 20:9 phone. Wide, so that while you
/// build, a piece and the room it goes in are on the screen together. It was
/// first person's own until that became the only view (Hajun, 2026-10-09);
/// third person took in 45°.
const CAMERA_FOV: f32 = 1.15;
/// How high over your feet your eyes are, which the camera is in when it is
/// zoomed all the way in: inside your head, as high as the model's eyes, 1.54
/// to 1.6 m up, under the top of the head at 1.71 m (Hajun, 2026-10-09). It
/// was 2.2 m from 2026-10-03, over your head, for the view of a taller
/// person, and 1.44 m before that.
/// 1.38 since the evening of 2026-11-01: the eyes of `playercharacter.glb`
/// as it is, 1.64 m tall with a round head 0.53 m across; 1.57, the old
/// model's, until then.
pub(crate) const EYE_HEIGHT: f32 = 1.38;
/// How far your eyes keep from a ceiling lower than them, in metres: further
/// than the corners of the camera's near plane reach from it, 0.18 m at the
/// widest, looking up on a 20:9 phone, so that it is never cut open on screen.
const CAMERA_RADIUS: f32 = 0.2;
/// How far past what you bump into with the camera still counts as inside
/// you, in metres: your arms and the top of your head reach that far.
const CAMERA_INSIDE: f32 = 0.15;
/// How far down the camera looks at you as the app opens, in radians, and
/// once a double tap has swung it round behind you.
const CAMERA_PITCH: f32 = 0.38;
/// How long the camera has to have been left alone before walking with the
/// stick brings it round behind where you walk, in seconds (Hajun,
/// 2026-10-31: "~1.5 s"), or riding a bus brings it round behind the way
/// the bus faces (Hajun, 2026-11-01).
const RECENTER_AFTER: f32 = 1.5;
/// How long it takes to get going once it does, in seconds: it eases in,
/// from when the stick was pushed, or the bus got on, or the camera let go
/// of, whichever came later, rather than all at once.
const RECENTER_EASE_IN: f32 = 0.6;
/// How quickly it comes round, walking at full speed, or riding: this share
/// of the angle left, a second...
const RECENTER_RATE: f32 = 1.0;
/// ...and no faster than this, in radians a second (46°). The stick held to
/// one side walks you round a circle about 17 m across as it comes round, wide
/// enough to steer out of by pushing the stick up.
const RECENTER_MOST: f32 = 0.8;
/// Walking toward the camera it does not come round at all: as readily as
/// ever walking up to 100° off straight away from it, and not at all from
/// 150°, as running at it.
const RECENTER_SIDEWAYS: f32 = 1.745;
const RECENTER_BACKWARDS: f32 = 2.618;
/// How quickly a double tap swings the camera round behind you: this share
/// of the way left, a second, which is there in about a fifth of a second.
const SNAP_RATE: f32 = 16.0;
/// Two taps on nothing are a double tap if the second goes down no later
/// than this after the first came up, in seconds, and no further from it than
/// this share of the screen's short side.
const DOUBLE_TAP_SECS: f32 = 0.3;
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
const DOUBLE_TAP_NEAR: f32 = 0.08;
/// The longest a press can be held and still be a tap, in seconds.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
const TAP_SECS: f32 = 0.3;
/// While you talk to someone (`talk`), the furthest from them the camera
/// looks at their face from, in metres: from further off it comes this near,
/// between you and them; from nearer it is your eyes.
const CLOSE_UP: f32 = 1.3;
/// How far under the face of someone you talk to the camera looks, in
/// metres: their face sits a little over the middle of the screen, clear of
/// what they say along the bottom of it.
const UNDER_THE_FACE: f32 = 0.25;
/// How long the camera takes to come in to a face, and to go back out, in
/// seconds.
const CLOSE_UP_IN: f32 = 0.45;
const CLOSE_UP_OUT: f32 = 0.35;
/// How fast the limbs swing as a body walks, in radians a second of stride
/// at full speed: 13.3 since 2026-12-01 (Hajun: "mkae the walking/running
/// animation both to be 1.5~2x in animation speed? like the full speed
/// running animation feels like walking. the leg need to move faster"; 1.75
/// times, mine, of his 1.5 to 2), 7.6 until then. A full stick's walk in
/// the town is 2.1 strides a second (4.2 steps), Bridge Wars' run 3.0 (6.1
/// steps); every body alike, and Last Stand's zombies by it.
const WALK_STRIDE_FREQ: f32 = 13.3;
/// How far each limb swings, in radians: the thighs forward and back, the
/// shins bending back behind them, and the arms against the legs.
const WALK_THIGH: f32 = 0.42;
const WALK_SHIN: f32 = 0.28;
const WALK_ARM: f32 = 0.55;
/// How far under level the arms hang at the sides, in radians: 75 degrees,
/// 15 out from straight down, clear of the hips. Each arm is turned down
/// from the model's rest by whatever that takes ([`WalkBone::hang`], worked
/// out as it is bound, [`hang_from_rest`]): `playercharacter.glb` as it is
/// rests with its upper arms 60 degrees under level, its first version of
/// 2026-11-01 did 28, and the old models' stood straight out (turned 1.02
/// rad down from there, `WALK_ARM_HANG`, until that day).
const ARM_HANG_BELOW: f32 = 1.31;
/// How far out from straight down the legs stand, in radians: 3.5 degrees.
/// Each thigh is turned in from the model's rest by whatever that takes
/// ([`WalkBone::stance`], [`stance_from_rest`]), and never out:
/// `playercharacter.glb` rests with its legs 7 degrees out, its ankles 0.27
/// m apart, which Hajun found "too wide apart while standing/walking"
/// (2026-11-01); stood so, they are 0.19 m apart, the shoes a few
/// centimetres from each other.
const LEG_SPLAY: f32 = 0.06;
/// How quickly a walk comes and goes as a body starts and stops.
const WALK_BLEND: f32 = 9.0;

/// The one player of the eight that this device steers: its stick and keys
/// move them, and the camera follows them.
#[derive(Component)]
struct Player;

/// What a body is trying to do this frame, whoever is steering it: this
/// device's stick and keys for [`Player`], an AI's
/// [`Steering`](ai::Steering) for the others. [`move_bodies`] carries it out
/// the same way for both.
#[derive(Component)]
struct Intent {
    /// Which way to walk, flat on the ground. Its length is how fast, from 0
    /// for standing still to 1 for full speed.
    walk: Vec3,
    /// A jump, asked for this frame.
    jump: bool,
    /// How fast to go along `walk`, in metres a second, in place of a walk's
    /// own speed: the car's, driving it (`drive`), which the water does not
    /// slow and which keeps to where it could drive back out of.
    pace: Option<f32>,
    /// Which way to face, if not the way it walks: the way the car faces,
    /// reversing too.
    face: Option<Vec3>,
    /// How much faster than a walk the body goes, as a ratio: 1 walking,
    /// and in a game of Bridge Wars the file's `arena.run_speed` over a
    /// walk's, running (`arena`; the night of 2026-11-07, Hajun: "make it
    /// running rather than walking"). The legs swing that much faster and
    /// further ([`animate_walk`]).
    sprint: f32,
    /// How many times as fast as a jump its jump leaves the ground: 1,
    /// and with the leap potion drunk in a game of Bridge Wars as much
    /// faster as takes it five times as high
    /// (`roundtown_net::bridge_wars::leap_speed`, since 2026-11-14).
    leap: f32,
}

impl Default for Intent {
    fn default() -> Self {
        Self {
            walk: Vec3::ZERO,
            jump: false,
            pace: None,
            face: None,
            sprint: 1.0,
            leap: 1.0,
        }
    }
}

/// A body that is dead, in a game of Bridge Wars (`arena`): its health
/// gone to a punch, or fallen into the void. It stands where it died,
/// hidden, neither moving nor moved, in nobody's way and out of every
/// punch's reach, for this many seconds more, and is then put back where
/// its seat arrives with its health full again.
#[derive(Component, Debug)]
pub(crate) struct Dead {
    pub(crate) left: f32,
}

/// A body held where it stands by a game of one of the four (`table`, since
/// 2026-11-18): on yours, the stick, the keys, the jump and the punch do
/// nothing ([`read_player_input`], [`start_punch`]), as for Knock Off's
/// turns, where everyone stands frozen while they aim (Hajun: "Everyone is
/// frozen in place"), and Blend In's seekers while the hider hides and
/// while a wrong guess has them stunned. `placed`, the game puts the body
/// where it is itself, and nothing else moves it: [`move_bodies`] leaves
/// it alone (it still stands in others' way), `net::smooth` leaves someone
/// online's alone, and `net::tell_where_i_am` says nothing of yours to
/// the server, which places it. Without `placed` it falls and lands as
/// any body does, standing still.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Frozen {
    pub(crate) placed: bool,
}

/// A body carried through the air by something of a game's own, its way
/// worked out ahead (since 2026-12-13: Bridge Wars' Ground Slam,
/// `black::slam`): [`move_bodies`] leaves it alone, neither moving it nor
/// minding it in anyone's way, and `bridge::lay` lays nothing under it;
/// yours is still told to the server as it goes. What carries it puts it
/// where it is each frame, and takes this off where it comes down.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Carried;

/// The camera held by a game where the game says (`table`, since
/// 2026-11-18; Knock Off's fixed view of its island): while it is, the
/// camera is there ([`follow_camera`]), nothing turns it or zooms it
/// ([`hold_the_orbit`]), and on desktop the cursor is free, there being
/// nothing to look round with ([`cursor_for_dialogs`]). Let go of, the
/// camera is as it was before.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub(crate) struct HeldCamera(pub(crate) Option<Transform>);

/// A punch of this device's that landed on a body it moves and took
/// ([`Shove::knock`]): who threw it and whom it landed on. Bridge Wars
/// deals its damage on it (`arena`).
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Landed {
    pub(crate) by: Entity,
    pub(crate) victim: Entity,
}

/// A punch of yours, thrown ([`start_punch`]), whether or not it landed on
/// anyone: from where, how high your feet were, and which way you faced.
/// Bridge Wars lands it on a respawn anchor in its range (`arena`).
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Swung {
    pub(crate) at: Vec2,
    pub(crate) feet: f32,
    pub(crate) facing: Vec2,
    /// Thrown on the run, which knocks further (since 2026-12-13: for a
    /// unit's knock, `arena::units`).
    pub(crate) running: bool,
}

/// Which team a body is on in a game of Bridge Wars (`arena`, since
/// 2026-11-08: two to a team, a team to an island): a punch never lands on
/// a teammate (Hajun: "make it so u cannot hurt your own teammate"), and a
/// bot never goes for one. A body with none is on nobody's team.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Team(pub(crate) u8);

/// A body carrying a plank in front of it, for building a bridge (`bridge`,
/// since 2026-11-08; Hajun: "the charater should hold a small plank flat in
/// front of him with his hands like holding a baby style"): both arms held
/// out in front, a little under level, with the plank lying across them
/// ([`CARRY_REACH`]). The right arm still punches.
#[derive(Component, Default)]
pub(crate) struct Carrying;

/// How far the arms swing forward from hanging to carry a plank, in
/// radians: a little under level, so that the plank rests on them.
const CARRY_REACH: f32 = 1.45;

/// A body coming down out of the sky as the app opens, and landing
/// (`intro`): how far its knees are bent, 0 standing to 1 in the squat it
/// lands in, and how far up its arms are, 0 hanging to 1 up over its head.
/// Its limbs are posed by these in place of their walk ([`landing_offset`]).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Landing {
    pub(crate) squat: f32,
    pub(crate) arms: f32,
}

/// How far forward a thigh is turned in the squat a body lands in, in
/// radians, its shin bent back by twice that, so that its feet stay under
/// it; how far an arm is turned up from hanging, out at its side, with
/// its arms all the way up, in radians: about 50 degrees over level; and
/// how far the ball of a foot is in front of its ankle, in metres, which
/// a squat stands on.
const SQUAT_BEND: f32 = 1.05;
const ARMS_UP: f32 = 2.2;
const BALL_OF_FOOT: f32 = 0.13;

impl Landing {
    /// How far a body this deep in its knees comes down, in metres, for
    /// its feet to stay on the ground: its hips `hip` over them standing.
    /// Its legs take up that much less height bent, and its heels come up
    /// off the ground as its shins lean back.
    pub(crate) fn sink(&self, hip: f32) -> f32 {
        let bend = SQUAT_BEND * self.squat;
        (hip * (1.0 - bend.cos()) - BALL_OF_FOOT * bend.sin()).max(0.0)
    }
}

/// A body that is only there to be seen, like the builder a Bridge Builder
/// sends off (`bridge`, since 2026-11-12): it is in nobody's way, and no
/// punch lands on it.
#[derive(Component)]
pub(crate) struct ForShow;

/// A body drinking a potion, in Bridge Wars (`utility`, since 2026-11-12;
/// Hajun's `bridgewarsgameevent.txt`: "push it once and it shows 1.6s
/// timer running to 0 in front of ur character while ur movement is slowed
/// 50% while drinking ... sword unequips while drinking and short hand to
/// mouth animation while drinking,cannot attack while drinking"): for this
/// much longer, in seconds. It walks at half its pace
/// ([`read_player_input`]), throws no punch ([`start_punch`]), and its
/// right hand is at its mouth ([`drink_offset`]). This device's alone, as
/// a punch's swing is.
#[derive(Component, Debug)]
pub(crate) struct Drinking {
    pub(crate) left: f32,
}

impl Drinking {
    /// How far up to the mouth the hand is, from 0 at the side to 1 there:
    /// up as the drink begins and down again as it ends, each in
    /// [`DRINK_LIFT`] seconds.
    fn lifted(&self) -> f32 {
        let gone = roundtown_net::bridge_wars::DRINK_SECS - self.left;
        (gone.min(self.left) / DRINK_LIFT).clamp(0.0, 1.0)
    }
}

/// How long a drinker's hand takes to come up to its mouth, and to go back
/// down, in seconds; and which way the right arm points with the hand
/// there, in the body's space (its right is +x, up +y, and it faces -z):
/// across and up to the front of the face. The model's arms are short and
/// its head big: a straight arm reaches its mouth.
const DRINK_LIFT: f32 = 0.2;
const DRINK_REACH: Vec3 = Vec3::new(-0.62, 0.36, -0.7);

/// A body a bus has run over, in Bridge Wars (`arena::squash`, since
/// 2026-11-16; Hajun: "the bus 'squishes' that person, so the person is
/// squashed on the road for 10 second. they cannot move for 10second,
/// they are doing a 'flat on the ground with leg and arms extended outward
/// like a starfish' 'face towards the ground' emote with a 10s timer text
/// above the player, where they can be attacked by other players too"):
/// for this much longer, in seconds. It lies flat on its face where it
/// was, its arms and legs spread ([`squash_offset`], `arena::squash`),
/// neither walking nor jumping nor moved by anything
/// ([`read_player_input`], [`move_bodies`]), throwing no punch
/// ([`start_punch`]) and using nothing; a blow lands on it as on anyone,
/// and knocks it nowhere ([`Shove::pinned`]); and it is in nobody's way,
/// as someone lying on the road is not.
///
/// Since 2026-12-13 (the Black Market's) it lies as one of three kinds
/// (`roundtown_net::bridge_wars::Down`): run over as above, slammed (on
/// its face too, the seconds over it) or asleep (on its back, its limbs
/// at rest, no seconds over it; woken by any damage, `arena::squash`).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Squashed {
    pub(crate) left: f32,
    pub(crate) kind: roundtown_net::bridge_wars::Down,
}

/// A body a trap holds, in Bridge Wars (`snare`, since 2026-12-06; Hajun,
/// 2026-12-05: "the person trapped is stuck there for 10seconds, they can
/// still attack and rotate but not move"): where, and for this much
/// longer, in seconds. It stands there, turning the way its stick says,
/// punching and using what is on its buttons, neither walking nor jumping
/// ([`read_player_input`]); a blow lands on it as on anyone and knocks it
/// nowhere ([`Shove::pinned`], kept by `snare::hold`). Whoever runs the
/// game says who is held (`roundtown_net::bridge_wars::Snares`): this is
/// that, on the body, for what draws and moves it.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Snared {
    pub(crate) at: Vec3,
    pub(crate) left: f32,
}

/// How a body lies that a bus has run over ([`Squashed`]), seen from over
/// it as Bridge Wars is: how far up from where they hang its arms are
/// turned, out at its sides and on toward its head, and how far out from
/// under it its legs, in radians, a starfish's five points with its head;
/// how its model is squashed, across its shoulders, head to foot and front
/// to back, a little wider and less than half as thick; how high over the
/// ground the middle of it lies, in metres, which keeps the front of it
/// out of the road; and how far back along the way it faced its model is
/// put, so that its middle lies where it stood rather than its feet. All
/// mine.
const FLAT_ARMS: f32 = ARM_HANG_BELOW + 0.5;
const FLAT_LEGS: f32 = 0.62;
pub(crate) const FLAT_SQUASH: Vec3 = Vec3::new(1.12, 1.0, 0.42);
pub(crate) const FLAT_LIFT: f32 = 0.14;
pub(crate) const FLAT_BACK: f32 = 0.8;

/// How a sword is held and swung, in Bridge Wars (`gear`, since
/// 2026-11-12; Hajun: "you may also need to make the sword animation for
/// the swords rather than using punch swing animation for it"), in
/// radians: the right arm a little forward of hanging, with the blade out
/// in front, at the ready; and for a slash, raised to a little under
/// level and swept about the body's upright from this far to the right of
/// straight ahead to this far to the left of it (a turn to the left is the
/// greater), in the time a punch takes to go out, and back to the ready in
/// the time it takes to come back. This is the first way, the file's
/// `arena.sword_swing: Sweep`, kept whole since the other came later that
/// day (`CHOP_LEAN` and the rest, below), which holds the arm at the
/// ready by the same [`SWORD_READY`].
const SWORD_READY: f32 = 0.45;
const SLASH_RAISE: f32 = 1.55;
pub(crate) const SLASH_FROM: f32 = -1.15;
pub(crate) const SLASH_TO: f32 = 1.0;

/// The other way a sword is held and swung (since 2026-11-12, the file's
/// `arena.sword_swing: Chop`; Hajun: "this time instead of holding the
/// sword flat, hold it narrow and slash downward(?) ... try to choose the
/// holding angle/slashing animation look good enough even when its like
/// this way and look nice enough in a top down view"), in radians: held
/// on its edge, and cut downward from over the right shoulder to low on
/// the left.
///
/// The blade moves in one plane, the plane of the cut, with its edge
/// leading, as a sword is cut with: an upright plane through the way the
/// body faces, leant over to the right by [`CHOP_LEAN`]. Upright
/// altogether, the camera over you would see the blade and its cut edge
/// on, a hair; leant this far it sees a slim blade and the cut as a
/// crescent, from out on the right round to the front. At the ready the
/// sword stands straighter than that, as the file has it ([`Guard`]). In
/// the plane of the cut,
/// a cut begins with the blade [`CHOP_FROM`] over level, which is up and back
/// over the right shoulder, and brings it down through straight ahead to
/// [`CHOP_TO`], under level, to the left, in the time a punch takes to go
/// out; and it is back at the ready in the time a punch takes to come
/// back. The arm goes with it: raised [`CHOP_ARM_FROM`] forward of
/// hanging (level is `PUNCH_REACH`) and a little out to the right, and
/// brought down to [`CHOP_ARM_TO`], across to the left
/// ([`CHOP_ARM_OUT`], [`CHOP_ARM_IN`]: a turn to the left is the
/// greater). All of them mine.
const CHOP_LEAN: f32 = 0.62;
pub(crate) const CHOP_FROM: f32 = 2.0;
pub(crate) const CHOP_TO: f32 = -0.5;
const CHOP_ARM_FROM: f32 = 2.35;
const CHOP_ARM_TO: f32 = 1.15;
const CHOP_ARM_OUT: f32 = -0.2;
const CHOP_ARM_IN: f32 = 0.35;

/// How a sword held on its edge stands at the ready, in radians: its
/// blade this far over level in front, in an upright plane through the
/// way the body faces leant this far over to the right. The file's
/// `arena.sword_tilt_forward` and `sword_tilt_side`, which are degrees
/// from straight up ([`Guard::of`]; since later on 2026-11-12, Hajun:
/// "the sword holding is too tilted now (both forward tilt and side
/// tilt). make it more straight": the first try had it 0.5 over level,
/// 61 degrees forward of upright, in the plane of the cut, 36 degrees
/// over). A cut is still made in its own plane ([`CHOP_LEAN`]): the sword
/// goes from the one to the other as it is raised, and comes back to this
/// as it is brought back to the ready.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Guard {
    over: f32,
    lean: f32,
}

impl Guard {
    /// The file's.
    pub(crate) fn of(arena: &ui::Arena) -> Guard {
        Guard::tilted(arena.sword_tilt_forward, arena.sword_tilt_side)
    }

    /// Tilted `forward` and to the `side`, in degrees from straight up.
    pub(crate) fn tilted(forward: f32, side: f32) -> Guard {
        Guard {
            over: std::f32::consts::FRAC_PI_2 - forward.to_radians(),
            lean: side.to_radians(),
        }
    }
}

/// A body that will not walk off dry land into the sea, nor down anything it
/// could not step back up ([`strands`]). An AI does not know it could jump
/// back out, so it would stand in the water, or the fountain, for good.
#[derive(Component)]
struct StaysAshore;

#[derive(Component, Default)]
struct PlayerJump {
    velocity_y: f32,
    coyote: f32,
    buffer: f32,
    /// How long the body has been off the ground, in seconds: nothing,
    /// standing on anything.
    aloft: f32,
    /// How many times it has come down out of the air, and how long it had
    /// been up the last time, in seconds ([`PlayerJump::touch_down`]): your
    /// own are heard (`sound::effects::Steps`).
    landings: u32,
    up_for: f32,
}

impl PlayerJump {
    /// The body is down, on the ground or within a hair of it: if it was in
    /// the air, that was a landing.
    fn touch_down(&mut self) {
        if self.aloft > 0.0 {
            self.up_for = self.aloft;
            self.landings = self.landings.wrapping_add(1);
            self.aloft = 0.0;
        }
    }
}

/// The car a body is riding (`car`), if any: standing on it, or in the air
/// off it, and carried along with it until it comes down on anything else.
#[derive(Component, Default, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Riding(pub(crate) Option<Entity>);

#[derive(Component, Default)]
struct WalkCycle {
    phase: f32,
    weight: f32,
    speed: f32,
}

/// How far the arm swings forward from hanging, in radians: up to level in
/// front (1.5 rad until 2026-11-01, when `playercharacter.glb` came, whose
/// arms hang 12 degrees back of the shoulder). How long the punch takes,
/// out and back, is the file's `melee.swing_out` and `swing_back`
/// (`ui::Melee`; since 2026-11-07, Minecraft 1.8.9's six ticks; 0.07 and
/// 0.11 s until then, for 4 to 8 a second, Hajun, 2026-11-01).
const PUNCH_REACH: f32 = 1.7;

/// The fist button, or F on desktop, pressed: a punch is asked for.
#[derive(Message, Default)]
pub(crate) struct PunchPressed;

/// How often your punches are thrown: no oftener than seven a second,
/// however fast the button is pressed, and a press that comes too soon
/// thrown as soon as it may be (`roundtown_net::swing::Pace`; since
/// 2026-12-14, Hajun: "so u cannot attack faster than that even if u tap
/// faster", "7 a second cap"). In the town and in every game, online or
/// not.
#[derive(Resource, Default)]
pub(crate) struct SwingPace(pub(crate) roundtown_net::swing::Pace);

/// A body throwing a punch (Hajun, 2026-11-01: "a very basic animation for
/// the fist attack that activates each time u press the punch button"):
/// the right arm swings straight out in front and back ([`punch_offset`];
/// the two arms in turn for an hour, until Hajun asked for "only use right
/// hand"). A press mid-punch starts the next at once, from the side. The
/// swing is this device's alone; what it lands on is knocked back
/// ([`start_punch`], [`Shove`]), and that goes over the network as any move
/// does.
#[derive(Component, Default)]
struct Punching {
    /// Seconds into it.
    age: f32,
}

impl Punching {
    /// Starts a punch, whatever the last was doing.
    fn next() -> Punching {
        Punching { age: 0.0 }
    }

    /// How far out the arm is `age` seconds in, from 0 at the side to 1 at
    /// full reach: out, and back a little slower, in the file's times.
    fn reach(melee: &ui::Melee, age: f32) -> f32 {
        if age < melee.swing_out {
            (age / melee.swing_out).clamp(0.0, 1.0)
        } else {
            (1.0 - (age - melee.swing_out) / melee.swing_back).clamp(0.0, 1.0)
        }
    }
}

/// What a body is carried along by after a punch lands on it
/// ([`Shove::knock`]; since 2026-11-07, Hajun: "pressing melee (the punch)
/// actually deals 'knockback' (minecraft 1.8.9 bedwars style melee
/// knockback)"): across the ground, in metres a second, dying away as it
/// goes ([`Motion::step`]), and how long it is still reeling from the last
/// punch, in which no other moves it. Every body this device moves has one,
/// yours and the AIs'; everyone else online is knocked by their own device
/// (`net`), which this device tells through the server ([`Hit`]).
#[derive(Component, Default)]
pub(crate) struct Shove {
    across: Vec2,
    hurt: f32,
    /// Flat on the road, run over by a bus ([`Squashed`]): a blow that
    /// lands takes, and moves the body nowhere.
    pub(crate) pinned: bool,
    /// Pinned asleep, a Sleep Dart's (since 2026-12-15; Hajun: "someone hit
    /// by sleep dart should be able to be knocked back, groundslam is
    /// ok."): a blow that lands wakes them and knocks them as anyone
    /// (`roundtown_net::bridge_wars::Down::knocked`), and [`Shove::woken`]
    /// says so. Kept by `arena::squash::lie` as it keeps [`Shove::pinned`],
    /// and never while a trap holds them.
    pub(crate) asleep: bool,
    /// A blow has woken them from their sleep and knocked them, since
    /// `arena::squash::lie` last looked: it stands them up and keeps what
    /// the blow carries them by, where for anyone lying it lets go of it.
    pub(crate) woken: bool,
    /// A giant (since 2026-12-13, the Giant Potion; `black::giant`): it
    /// takes half of every knock along the ground, whatever knocked it
    /// (Hajun: "you take half the knockback"). Kept as `arena::Wears`
    /// says by `black::giant`.
    pub(crate) giant: bool,
}

impl Shove {
    /// Knocks the body, standing at `at`, back from a punch thrown from
    /// `from`, as Minecraft 1.8.9 does: what it was carried by is halved
    /// and the file's `knock_back` away from the puncher added, and
    /// `sprint_bonus` more if the puncher was `running`; and it is thrown
    /// up at `knock_up`, whatever rise it had halved first, and the whole
    /// no more than that. Not within `hurt_time` of the last punch that
    /// landed, while it is still reeling (Minecraft's ten ticks of hurt
    /// resistance): whether this one took.
    pub(crate) fn knock(&mut self, jump: &mut PlayerJump, from: Vec2, at: Vec2, running: bool) -> bool {
        self.knock_by(jump, from, at, running, 1.0, 1.0)
    }

    /// Knocks it as [`Shove::knock`] does, `back` times as hard away and
    /// `up` times as hard upward as a punch: a fireball's blast
    /// (`bridge_wars::FIREBALL_KNOCK`, `FIREBALL_LIFT`; since 2026-11-30).
    pub(crate) fn knock_by(&mut self, jump: &mut PlayerJump, from: Vec2, at: Vec2, running: bool, back: f32, up: f32) -> bool {
        if self.hurt > 0.0 {
            return false;
        }
        let melee = ui::ui().melee;
        // Flat on the road, it is hit where it lies; asleep, it is woken
        // and knocked as anyone (since 2026-12-15, `Down::knocked`).
        if self.pinned {
            if !(self.asleep && roundtown_net::bridge_wars::Down::Asleep.knocked()) {
                self.hurt = melee.hurt_time;
                return true;
            }
            self.pinned = false;
            self.asleep = false;
            self.woken = true;
        }
        let away = (at - from).normalize_or(Vec2::NEG_Y);
        let push = (melee.knock_back + if running { melee.sprint_bonus } else { 0.0 }) * back * roundtown_net::bridge_wars::black::giant::knock_taken(self.giant);
        let lift = melee.knock_up * up;
        self.across = self.across * 0.5 + away * push;
        jump.velocity_y = (jump.velocity_y * 0.5 + lift).min(lift);
        self.hurt = melee.hurt_time;
        true
    }
}

/// A punch of yours that landed on someone this device does not move,
/// someone online ([`start_punch`]): told to the server, which tells their
/// device to knock them (`net::relay_hits`). `running`, you were on the
/// move as you hit them.
#[derive(Message)]
pub(crate) struct Hit {
    pub(crate) victim: Entity,
    pub(crate) running: bool,
}

#[derive(Component, Clone, Copy)]
struct WalkBone {
    kind: WalkBoneKind,
    rest_rotation: Quat,
    /// How the bone lies at rest in its body's space: the turns of every
    /// node from the body down to it, its own last, so that it can be
    /// turned about the body's own axes whatever way its rig's go
    /// ([`WalkBone::turned`]).
    frame: Quat,
    /// How far the limb is turned about the body's front to back axis from
    /// the model's rest to stand as it should ([`stance_from_rest`]): an arm
    /// down, to hang at the side ([`ARM_HANG_BELOW`]), a thigh in, to stand
    /// under the body ([`LEG_SPLAY`]), the left one way and the right the
    /// other. 0 for a shin, which goes in with its thigh.
    stance: f32,
    /// The player this bone belongs to, whose [`WalkCycle`] swings it.
    owner: Entity,
}

impl WalkBone {
    /// The rotation to write to the bone for `turn`, a turn in its body's
    /// space about the bone's own head, on top of how it rests: its body
    /// sees it turned by `turn` from its rest, whatever way the rig has its
    /// axes. A bone under another that is turned too goes round with it.
    fn turned(&self, turn: Quat) -> Quat {
        self.rest_rotation * self.frame.inverse() * turn * self.frame
    }
}

#[derive(Clone, Copy)]
enum WalkBoneKind {
    ThighL,
    ThighR,
    ShinL,
    ShinR,
    ArmL,
    ArmR,
}

#[derive(Component, Clone, Copy)]
pub(crate) struct Collider {
    shape: ColliderShape,
}

#[derive(Clone, Copy)]
pub(crate) enum ColliderShape {
    Cylinder { radius: f32, height: f32 },
    #[expect(
        dead_code,
        reason = "the island was the only box, and it is a model now; kept for box-shaped catalogue kinds"
    )]
    Aabb { half_extents: Vec3 },
}

#[derive(Component)]
struct ThirdPersonCamera;

#[derive(Component)]
struct JoystickKnob;

#[derive(Component)]
struct JumpButtonVisual;

/// The stick or the jump button, which are put away while you talk to
/// someone.
#[derive(Component)]
struct TouchHud;

/// The stick's disc, which goes to wherever the finger holding it went
/// down and back to its own place when it is let go
/// ([`TouchControls::stick_origin`]).
#[derive(Component)]
struct JoystickBase;

/// The mouse, as a finger on the stick or the jump button on desktop
/// ([`read_mouse_controls`]): an id no touch has.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MOUSE_ID: u64 = u64::MAX;

/// The stick and the jump button, as fingers hold them on a phone, and the
/// mouse does on desktop (since 2026-11-06); what `read_player_input` and
/// `drive::steer` walk and drive you by, on every platform.
#[derive(Resource, Default)]
struct TouchControls {
    stick_id: Option<u64>,
    stick_value: Vec2,
    /// Where the finger holding the stick went down, in the window's logical
    /// pixels: the stick's middle for as long as it is held (Hajun,
    /// 2026-11-14: a press that has not been dragged has chosen no way yet,
    /// so "wherever the user tap first should be the middle"), or, for a
    /// finger gone down far from the stick's own middle, as near there as
    /// the middle may be set ([`stick_origin`]). None with the stick let
    /// go, when it is back in its own place.
    stick_origin: Option<Vec2>,
    look_id: Option<u64>,
    look_last: Vec2,
    jump_id: Option<u64>,
    jump_just_pressed: bool,
    pinch_id: Option<u64>,
    pinch_last_dist: f32,
    /// The touch the editor is following. A press on one of the edit buttons
    /// claims one outright so that dragging an object does not also swing the
    /// camera; otherwise this is the same touch as `look_id`, and whether it
    /// turns out to be a tap or a look is decided when it lifts.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    edit_id: Option<u64>,
    /// When and where the touch looking round went down, for as long as it
    /// could still be a tap: until it has gone further than a tap does, or a
    /// second finger has come down to pinch.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    look_tap: Option<(f32, Vec2)>,
    /// The taps on nothing, to tell a double tap by.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    taps: DoubleTap,
    /// A double tap this frame, its camera's swing waiting until the
    /// bubbles in the world have had the tap ([`swing_on_a_double_tap`]).
    #[cfg(any(target_os = "android", target_os = "ios"))]
    swing: bool,
}

/// Two taps on nothing, the second soon after the first and near it: a
/// double tap, which swings the camera round behind you.
#[derive(Default)]
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
struct DoubleTap {
    /// The last tap, while it could still be the first of two: when it came
    /// up, and where.
    last: Option<(f32, Vec2)>,
}

#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
impl DoubleTap {
    /// A tap at `at` that went down at `down` and came up at `up`, in
    /// seconds: whether it is the second of two, no more than `near` from
    /// the first. A third tap is the first of the next two.
    fn tap(&mut self, down: f32, up: f32, at: Vec2, near: f32) -> bool {
        let second = self
            .last
            .is_some_and(|(then, there)| down - then <= DOUBLE_TAP_SECS && at.distance(there) <= near);
        self.last = if second { None } else { Some((up, at)) };
        second
    }

    /// The last tap was no tap on nothing (a bubble's): it is not the first
    /// of two.
    fn forget(&mut self) {
        self.last = None;
    }
}

/// What turns the camera besides your fingers, on a phone (Hajun,
/// 2026-10-31): walking with the stick, it comes round behind where you walk
/// once you have left it alone a while, and a double tap on nothing swings it
/// straight round behind you ([`assist_camera`]).
#[derive(Resource, Default)]
struct CameraAssist {
    /// Seconds since your fingers last turned or zoomed it.
    untouched: f32,
    /// Seconds the stick has been pushed for, without letting go.
    pushed: f32,
    /// Seconds you have been riding a bus for, without getting off.
    aboard: f32,
    /// A double tap is swinging it round to this yaw: behind you as you
    /// stood at the tap, and not as you turn after it. Read off you every
    /// frame, it chased you round and round: walking with the stick you face
    /// where the camera's ahead and the stick point, so the camera coming
    /// round behind you turned you with it (Hajun, 2026-10-31: "if you
    /// double tap the screen, and then u try to move right after, the
    /// camera starts spinning").
    snap: Option<f32>,
    /// Where you were the frame before, and the car you were riding then:
    /// on the car, in its own space, so that what the car carries you is not
    /// taken for walking.
    last: Option<(Vec3, Option<Entity>)>,
    /// In the car you drive, the yaw behind where it was heading the frame
    /// before ([`ride_the_car`]): how far it has turned since is how far
    /// the camera rides round with it. Nothing out of the car.
    car: Option<f32>,
    /// Round the bowl of a water slide's whirlpool, where it looks down
    /// into the bowl ([`look_down`]): the tilt it had before, to come back
    /// to, and the tilt it was last given there. Nothing otherwise.
    tip: Option<(f32, f32)>,
}

impl CameraAssist {
    /// Your fingers are on the camera, or the mouse moves it: it waits for
    /// them to have been off it for [`RECENTER_AFTER`] before coming round
    /// behind you again, and whatever swing a double tap began is over.
    fn touched(&mut self) {
        self.untouched = 0.0;
        self.snap = None;
        self.tip = None;
    }

    /// A double tap: the camera is to swing round behind `body` as it stands
    /// now, and there it stops, however `body` turns meanwhile; and the
    /// wait before walking brings it round again ([`RECENTER_AFTER`], and
    /// its easing in) is taken as served, so that it comes round behind
    /// where you walk as soon as the swing is over (Hajun, 2026-11-01:
    /// "make that become 0s instantly so it starts autofollowing right
    /// away"; the taps, fingers on the camera, had started the wait over).
    #[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
    fn snap_behind(&mut self, body: &Transform) {
        self.snap = Some(OrbitCamera::behind(body).yaw);
        self.untouched = RECENTER_AFTER + RECENTER_EASE_IN;
    }

    /// How far `body` walked since the frame before, across the ground, or
    /// across the car it rides, `driven`, as the car is now: never how far
    /// the car carried it.
    fn walked(&mut self, body: &Transform, riding: &Riding, driven: Option<&car::Driven>) -> Vec3 {
        let car = riding.0.and_then(|car| Some((car, driven?)));
        let here = car.map_or(body.translation, |(_, driven)| driven.now.inward(body.translation));
        let on = car.map(|(car, _)| car);
        let walked = match self.last {
            Some((last, was_on)) if was_on == on => {
                let step = here - last;
                car.map_or(step, |(_, driven)| driven.now.turn * step)
            }
            _ => Vec3::ZERO,
        };
        self.last = Some((here, on));
        walked
    }

    /// How far round toward behind where you walk, or behind the way the
    /// bus you ride faces, the camera is ready to come, from 0 to 1: not at
    /// all until it has been left alone for [`RECENTER_AFTER`], then eased in
    /// over [`RECENTER_EASE_IN`], counted from then or from when the stick
    /// was pushed or the bus got on, whichever came later.
    fn ready(&self) -> f32 {
        let since = (self.untouched - RECENTER_AFTER).min(self.pushed.max(self.aboard));
        eased_in(since)
    }

    /// How ready the camera is to ride the car you drive round again, from
    /// 0 to 1: not at all until your fingers, or the mouse, have been off it
    /// for [`RECENTER_AFTER`], and then eased in over [`RECENTER_EASE_IN`].
    fn left_alone(&self) -> f32 {
        eased_in(self.untouched - RECENTER_AFTER)
    }
}

/// From 0 to 1 over [`RECENTER_EASE_IN`] from `since` seconds being 0,
/// gently at either end.
fn eased_in(since: f32) -> f32 {
    let ready = (since / RECENTER_EASE_IN).clamp(0.0, 1.0);
    ready * ready * (3.0 - 2.0 * ready)
}

/// While you talk to someone (`talk`), the camera comes in from where you
/// turned and zoomed it to your eyes, turned to their face, and after, goes
/// back out to where it was (Hajun, 2026-10-31).
#[derive(Resource, Default)]
pub(crate) struct CloseUp {
    /// The face it is to come in to, for as long as you talk to them.
    pub(crate) on: Option<Vec3>,
    /// The face it came in to last, which it goes back out from.
    face: Vec3,
    /// How far in it has come, from 0, where you turned and zoomed it, to 1.
    blend: f32,
}

impl CloseUp {
    /// Whether it is on a face, or on its way to one or back from one.
    pub(crate) fn busy(&self) -> bool {
        self.on.is_some() || self.blend > 0.0
    }

    /// Back where you turned and zoomed it at once, rather than on its way:
    /// for going to another island, where it would sweep across the world
    /// from a face left behind.
    pub(crate) fn cut(&mut self) {
        self.on = None;
        self.blend = 0.0;
    }

    /// Moves it on by `dt` seconds, in to the face it is on, or back out, and
    /// says how far in it is now.
    fn step(&mut self, dt: f32) -> f32 {
        self.blend = match self.on {
            Some(face) => {
                self.face = face;
                (self.blend + dt / CLOSE_UP_IN).min(1.0)
            }
            None => (self.blend - dt / CLOSE_UP_OUT).max(0.0),
        };
        self.blend
    }
}

/// How you have turned and zoomed the camera: the one view there is, behind
/// you, or zoomed all the way in, through your own eyes (Hajun, 2026-10-09,
/// in place of a button that swapped between the two). On a phone the stick
/// and a double tap turn it too ([`assist_camera`]).
#[derive(Resource)]
struct OrbitCamera {
    yaw: f32,
    pitch: f32,
    /// How far out the camera stands behind you, from
    /// [`CAMERA_DISTANCE_MIN`] to [`CAMERA_DISTANCE_MAX`]; or 0, in your eyes.
    distance: f32,
    /// How much further the zoom has gone, as a ratio, than the camera could
    /// go with it: in, from as near as it stands behind you, or out, from
    /// your eyes. At [`SWAP_ZOOM`] either way it goes into your eyes, or back
    /// out of them.
    past: f32,
    /// Fixed straight down over you, as it was while you drove the car
    /// until 2026-11-29 (`drive::OVERHEAD`, off since; Hajun, 2026-11-05:
    /// "the camera gets fixed as top down (can still zoom in/out, but no
    /// auto follow rotate/direction/ no panning. its fixed just follow the
    /// car's plane position no rotation.)"), and as it is in a game of
    /// Bridge Wars ([`OrbitCamera::top_down`]): neither your fingers nor
    /// anything else turns it, and it zooms between the file's
    /// `car.overhead_nearest` and `overhead_furthest`, never into your eyes.
    overhead: bool,
    /// Behind the car you drive, as it is since 2026-11-29 (`drive`;
    /// Hajun: "change that camera from top down camera to like semi front
    /// facing natural view and do the smooth camera auto follow thing that
    /// we already have so u dont need to move the cam when rotating, but
    /// allow freecam"): turned as you turn it, and brought round behind the
    /// car as it turns ([`ride_the_car`]); zoomed between the file's
    /// `car.behind_nearest` and `behind_furthest`, never into your eyes,
    /// and never tipped up to look from under the car, which would put it
    /// in the car.
    behind_car: bool,
    /// Fixed over you as high as it is, with nothing zooming it: in a game
    /// of Bridge Wars (since late on 2026-11-11; Hajun: "lock that zoom so u
    /// cannot zoom in or out"), the file's `arena.camera_height` up.
    locked: bool,
}

/// How the camera was turned and zoomed, to go back to
/// ([`OrbitCamera::back_to`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct View {
    yaw: f32,
    pitch: f32,
    distance: f32,
    past: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: CAMERA_PITCH,
            distance: CAMERA_DISTANCE,
            past: 1.0,
            overhead: false,
            behind_car: false,
            locked: false,
        }
    }
}

impl OrbitCamera {
    /// Fixes it straight down over you, the file's `arena.camera_height`
    /// up, with the top of the screen north (Blender's +Y, the game's -Z),
    /// the same wherever you are and whichever way you face, so that the
    /// map is always the same way up: for a game of Bridge Wars (`arena`,
    /// since the night of 2026-11-07; the town itself for 2026-11-07,
    /// Hajun: "make the camera top down for even the player mode").
    /// Nothing turns it, and since late on 2026-11-11 nothing zooms it either
    /// (`locked`): it stands where an island just fits the height of the
    /// screen with you in its middle, on any screen wider than it is
    /// tall, the camera's view being so many degrees top to bottom
    /// ([`CAMERA_FOV`]); the car's `overhead`, 24 m, and zoomed between 7
    /// and 60, until then. How it was, to go back to, unless it was fixed
    /// over you already, or was the car's: what to go back to then is how
    /// it was before the car (`drive::Driving::take_view`).
    fn top_down(&mut self) -> Option<View> {
        let kept = !(self.overhead || self.behind_car);
        let was = self.overhead();
        self.behind_car = false;
        self.yaw = 0.0;
        self.distance = ui::ui().arena.camera_height;
        self.locked = true;
        kept.then_some(was)
    }

    /// The file read again in a game of Bridge Wars: the camera goes to
    /// the height it says now.
    fn relock(&mut self) {
        let height = ui::ui().arena.camera_height;
        if self.locked && self.distance != height {
            self.distance = height;
        }
    }

    /// Behind `body`, looking the way it faces, at the starting tilt and
    /// distance.
    fn behind(body: &Transform) -> Self {
        let back = body.back();
        Self {
            yaw: back.x.atan2(back.z),
            ..default()
        }
    }

    /// Fixes it straight down over you, the file's `car.overhead` up, turned
    /// as it is: the top of the screen stays the way it was looking along
    /// the ground. How it was, to go back to.
    fn overhead(&mut self) -> View {
        let was = View {
            yaw: self.yaw,
            pitch: self.pitch,
            distance: self.distance,
            past: self.past,
        };
        self.pitch = PITCH_MAX;
        self.distance = ui::ui().car.overhead;
        self.past = 1.0;
        self.overhead = true;
        was
    }

    /// Behind the car you get into, facing `way` across the ground, as far
    /// out as the file's `car.behind` and looking as far down as its
    /// `behind_tilt`: the view of the car since 2026-11-29 (`drive`). How
    /// it was, to go back to.
    fn behind_the_car(&mut self, way: Vec2) -> View {
        let was = self.view();
        let car = ui::ui().car;
        self.yaw = yaw_behind(way);
        self.pitch = car_tilt();
        self.distance = car.behind;
        self.past = 1.0;
        self.behind_car = true;
        was
    }

    /// How it is turned and zoomed now.
    fn view(&self) -> View {
        View {
            yaw: self.yaw,
            pitch: self.pitch,
            distance: self.distance,
            past: self.past,
        }
    }

    /// Turned and zoomed as `view` has it again, fixed over you or not as
    /// it is ([`hold_the_orbit`]).
    fn turn_to(&mut self, view: View) {
        self.yaw = view.yaw;
        self.pitch = view.pitch;
        self.distance = view.distance;
        self.past = view.past;
    }

    /// Back to `view`, as it was turned and zoomed before it was fixed over
    /// you.
    fn back_to(&mut self, view: View) {
        self.yaw = view.yaw;
        self.pitch = view.pitch;
        self.distance = view.distance;
        self.past = view.past;
        self.overhead = false;
        self.behind_car = false;
        self.locked = false;
    }

    /// Zooms in, for a `ratio` under 1, or out: the camera stands that much
    /// nearer you or further off. Zoomed in on past as near as it stands, it
    /// goes into your eyes, and that is as far in as it zooms; zoomed out
    /// from there, it is straight back behind you, as near as it stands
    /// (Hajun, 2026-10-09). Over you, it stays over you, between the file's
    /// `car.overhead_nearest` and `overhead_furthest`; behind the car, it
    /// stays behind it, between `car.behind_nearest` and `behind_furthest`;
    /// locked, in a game of Bridge Wars, it does not zoom at all.
    fn zoom_by_ratio(&mut self, ratio: f32) {
        if self.locked {
            return;
        }
        if self.overhead || self.behind_car {
            let car = ui::ui().car;
            let (nearest, furthest) = if self.overhead {
                (car.overhead_nearest, car.overhead_furthest)
            } else {
                (car.behind_nearest, car.behind_furthest)
            };
            self.distance = (self.distance * ratio).clamp(nearest, furthest);
            self.past = 1.0;
            return;
        }
        if self.distance <= 0.0 {
            self.past = (self.past * ratio).max(1.0);
            if self.past >= SWAP_ZOOM {
                self.distance = CAMERA_DISTANCE_MIN;
                self.past = 1.0;
            }
            return;
        }
        let wanted = self.distance * ratio;
        if wanted >= CAMERA_DISTANCE_MIN {
            self.distance = wanted.min(CAMERA_DISTANCE_MAX);
            self.past = 1.0;
            return;
        }
        self.past *= wanted / CAMERA_DISTANCE_MIN;
        if self.past <= 1.0 / SWAP_ZOOM {
            self.distance = 0.0;
            self.past = 1.0;
        } else {
            self.distance = CAMERA_DISTANCE_MIN;
        }
    }

    /// Turns the camera by a swipe or a move of the mouse of `delta` pixels.
    /// Fixed over you, it does not turn. Behind the car, it tips no higher
    /// than level: looking up past you it comes in low and near, which
    /// would be inside the car.
    fn turn(&mut self, delta: Vec2) {
        if self.overhead {
            return;
        }
        let highest = if self.behind_car { 0.0 } else { PITCH_MIN };
        self.yaw -= delta.x * LOOK_SENSITIVITY;
        self.pitch = (self.pitch + delta.y * LOOK_SENSITIVITY).clamp(highest, PITCH_MAX);
    }
}

/// How far down the camera looks at the car as you get into it, and once a
/// double tap has swung it round behind the car, in radians: the file's
/// `car.behind_tilt`, from level to straight down.
fn car_tilt() -> f32 {
    ui::ui().car.behind_tilt.to_radians().clamp(0.0, PITCH_MAX)
}

/// Which way along the ground `camera` faces: the way it looks, or, looking
/// straight down, the way the top of the screen is. What the stick's up
/// walks you toward, and where a piece from the shop comes up.
pub(crate) fn camera_ahead(camera: &Transform) -> Vec3 {
    let looking = camera.forward().with_y(0.0);
    if looking.length_squared() > 1e-4 {
        looking.normalize()
    } else {
        camera.up().with_y(0.0).normalize_or(Vec3::NEG_Z)
    }
}

/// `angle`, in radians, as the same turn no more than half a turn either way.
fn wrap_angle(angle: f32) -> f32 {
    (angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// How fast a camera at `yaw` comes round behind someone walking at
/// `velocity` across the ground, in radians a second, `ready` of the way
/// eased in ([`CameraAssist::ready`]): by [`RECENTER_RATE`] of the angle left
/// a second at full speed, more slowly at less, never faster than
/// [`RECENTER_MOST`], and not at all walking toward it.
fn recenter_turn(yaw: f32, velocity: Vec2, ready: f32) -> f32 {
    let speed = velocity.length();
    if speed < 1e-3 {
        return 0.0;
    }
    let off = wrap_angle(yaw_behind(velocity) - yaw);
    let away = ((RECENTER_BACKWARDS - off.abs()) / (RECENTER_BACKWARDS - RECENTER_SIDEWAYS)).clamp(0.0, 1.0);
    turn_round(off, ready * away * (speed / MOVE_SPEED).min(1.0))
}

/// How fast a camera at `yaw` comes round behind the way the bus you ride
/// faces, `facing`, across the ground, in radians a second, `ready` of the
/// way eased in (Hajun, 2026-11-01: on a bus the camera is to come round
/// without your walking, "in direction of bus", so that you need not keep
/// turning it to look the way the bus goes). As walking brings it round
/// ([`recenter_turn`]), but standing still, and from in front of the bus as
/// readily as from beside it: you did not walk at the camera, the bus turned.
fn ride_turn(yaw: f32, facing: Vec2, ready: f32) -> f32 {
    if facing.length_squared() < 1e-6 {
        return 0.0;
    }
    turn_round(wrap_angle(yaw_behind(facing) - yaw), ready)
}

/// The yaw that puts the camera behind someone going `way` across the
/// ground, as [`OrbitCamera::behind`] puts it behind where you face.
fn yaw_behind(way: Vec2) -> f32 {
    (-way.x).atan2(-way.y)
}

/// How fast the camera comes round by `off` radians, at `strength` of full,
/// in radians a second: [`RECENTER_RATE`] of it a second, never faster than
/// [`RECENTER_MOST`].
fn turn_round(off: f32, strength: f32) -> f32 {
    if strength <= 0.0 {
        return 0.0;
    }
    (off * RECENTER_RATE * strength).clamp(-RECENTER_MOST, RECENTER_MOST)
}

/// Turns the camera for you (Hajun, 2026-10-31). Walking with the stick,
/// once your fingers have been off the camera for [`RECENTER_AFTER`], it
/// eases round behind where you walk ([`recenter_turn`]), so that one thumb
/// on the stick sees where it is going. Walked into a wall you go nowhere,
/// and it stays where it is; in your eyes it never turns: there you look
/// where you turned your eyes, whichever way you walk. Riding a bus, left
/// alone as long, it eases round behind the way the bus faces instead
/// ([`ride_turn`]), standing still too, and in your eyes as well (Hajun,
/// 2026-11-01: "riding bus is an exception where user doesnt need to move
/// ... camera will auto follow in direction of bus"); the bus turns under
/// you, and the camera comes round after it, so that you look the way it
/// goes without turning the camera yourself as it goes round. And a double
/// tap on nothing swings it straight round behind you as you stood at the
/// tap ([`CameraAssist::snap_behind`]), tipped as it is when the app opens,
/// or looking straight ahead from your eyes; but not while you change what
/// stands on your plot (edit mode, `customize`: since 2026-11-24). A finger
/// on the camera stops any of them at once (`read_touch_controls`).
///
/// The stick and the double tap are a phone's alone: on desktop the keys
/// walk you and the mouse turns the camera, and neither brings it round.
/// Riding a bus brings it round on desktop too, once the mouse has been
/// still as long (`read_mouse_look`).
///
/// In the car you drive (since 2026-11-29) it rides the car round instead,
/// on a phone and on desktop alike ([`ride_the_car`]); and so down a water
/// slide, behind you the way it goes (since 2026-12-16, `slide`), and
/// looking down into the bowl of its whirlpool (since 2026-12-17,
/// [`look_down`]).
#[allow(clippy::too_many_arguments)]
fn assist_camera(
    time: Res<Time>,
    controls: Res<TouchControls>,
    dialog: Res<hud::DialogUp>,
    cars: Query<(&car::Driven, &car::Hull)>,
    driving: Res<drive::Driving>,
    me: Query<(&Transform, &Riding, Option<&slide::Ride>), With<Player>>,
    mut assist: ResMut<CameraAssist>,
    mut orbit: ResMut<OrbitCamera>,
) {
    let dt = time.delta_secs();
    let Ok((body, riding, sliding)) = me.single() else {
        return;
    };
    let bus = riding.0.and_then(|car| cars.get(car).ok());
    let walked = assist.walked(body, riding, bus.map(|(driven, _)| driven));
    assist.untouched += dt;
    let pushed = !dialog.0 && controls.stick_value.length() >= STICK_DEADZONE;
    assist.pushed = if pushed { assist.pushed + dt } else { 0.0 };
    let riding = !dialog.0 && bus.is_some();
    assist.aboard = if riding { assist.aboard + dt } else { 0.0 };

    // Round a water slide's whirlpool it looks down into the bowl, and comes
    // back as you go down the hole (since 2026-12-17).
    look_down(&mut assist, &mut orbit, sliding.is_some_and(|ride| ride.over), dt);
    // Behind the car you drive, it rides the car round; and down a water
    // slide, round behind you the way it goes (`slide`, since 2026-12-16).
    let ahead = driving.ahead().filter(|_| orbit.behind_car);
    match ahead.or_else(|| sliding.filter(|_| !orbit.overhead).map(|ride| ride.ahead)) {
        Some(ahead) => {
            ride_the_car(&mut assist, &mut orbit, ahead, dt);
            return;
        }
        None => assist.car = None,
    }
    // Fixed over you, nothing brings it round.
    if orbit.overhead {
        assist.snap = None;
        return;
    }
    if let Some(yaw) = assist.snap {
        if snap_to(&mut orbit, yaw, dt) {
            assist.snap = None;
        }
        return;
    }
    if dt <= 0.0 {
        return;
    }
    let turn = match bus {
        Some((driven, hull)) if riding => ride_turn(orbit.yaw, hull.facing(&driven.now), assist.ready()),
        _ if pushed && orbit.distance > 0.0 => recenter_turn(orbit.yaw, walked.xz() / dt, assist.ready()),
        _ => 0.0,
    } * dt;
    if turn != 0.0 {
        orbit.yaw += turn;
    }
}

/// How quickly the camera tips to look down into a whirlpool's bowl, and
/// back again: this share of the way left, a second; and how long your
/// fingers have to have been off it before it does, in seconds.
const TIP_RATE: f32 = 5.0;
const TIP_AFTER: f32 = 0.3;

/// Tips the camera to look down on you while you are in the bowl of a water
/// slide's whirlpool, `over` (`slide::Ride::over`), at least as steeply as
/// `slide::LOOKED_DOWN_ON`, for `dt` seconds: riding round behind you as it
/// does down a slide, at the tilt you gave it, the bowl's wall is between
/// it and you all the way round (Hajun, 2026-12-17: "make the slides work
/// well (including the whirlpool)"; that the camera does this is mine). As
/// you sink into the hole it comes back to the tilt it had, by which time
/// you are falling out of the bowl into the pond under it. A finger on it,
/// or a double tap's swing, has it from then on, and it stays where they
/// leave it; from your eyes, or looking down more steeply already, nothing.
/// Only what changes is written.
fn look_down(assist: &mut CameraAssist, orbit: &mut OrbitCamera, over: bool, dt: f32) {
    // Turned by anything else since, it is not this to put back.
    if assist.tip.is_some_and(|(_, given)| given != orbit.pitch) || orbit.overhead {
        assist.tip = None;
    }
    if assist.tip.is_none() {
        let free = assist.untouched >= TIP_AFTER && assist.snap.is_none();
        if !over || !free || orbit.overhead || orbit.distance <= 0.0 || orbit.pitch >= slide::LOOKED_DOWN_ON {
            return;
        }
        assist.tip = Some((orbit.pitch, orbit.pitch));
    }
    let Some((own, _)) = assist.tip else {
        return;
    };
    let to = if over { own.max(slide::LOOKED_DOWN_ON) } else { own };
    let mut pitch = orbit.pitch + (to - orbit.pitch) * (1.0 - (-TIP_RATE * dt).exp());
    if (to - pitch).abs() < 1e-3 {
        pitch = to;
    }
    if orbit.pitch != pitch {
        orbit.pitch = pitch;
    }
    assist.tip = (over || pitch != own).then_some((own, pitch));
}

/// Swings `orbit` on round to `yaw` for `dt` seconds, as a double tap asks:
/// tipped as it is when the app opens, or in your eyes, looking straight
/// ahead. Whether it is there.
fn snap_to(orbit: &mut OrbitCamera, yaw: f32, dt: f32) -> bool {
    let pitch = if orbit.distance <= 0.0 { 0.0 } else { CAMERA_PITCH };
    let (yaw_left, pitch_left) = (wrap_angle(yaw - orbit.yaw), pitch - orbit.pitch);
    if yaw_left.abs() < 1e-3 && pitch_left.abs() < 1e-3 {
        orbit.yaw = yaw;
        orbit.pitch = pitch;
        return true;
    }
    let share = 1.0 - (-SNAP_RATE * dt).exp();
    orbit.yaw += yaw_left * share;
    orbit.pitch += pitch_left * share;
    false
}

/// Rides the camera round with the car you drive, behind where the car is
/// heading, `ahead` (`drive::Drive::ahead`: the way the car faces, followed
/// round at the file's `car.follow`, and the way the stick's up drives),
/// so that it looks the way the car goes without your turning it (Hajun,
/// 2026-11-29: "do the smooth camera auto follow thing that we already have
/// so u dont need to move the cam when rotating, but allow freecam").
/// Turned by your fingers, or the mouse, it stays where you turned it, in
/// the world, as walking leaves it, and looking about turns nothing of the
/// car; left alone for [`RECENTER_AFTER`], as long as walking waits, it
/// eases in over [`RECENTER_EASE_IN`] to riding the car round again, and
/// comes back round behind it at the file's `car.follow`. A double tap
/// swings it straight there, as quickly as it swings round behind you on
/// your feet ([`SNAP_RATE`]), and tips it back to the file's
/// `car.behind_tilt`. Getting in, it is behind the car already, with
/// nothing to wait for. Only what changes is written.
fn ride_the_car(assist: &mut CameraAssist, orbit: &mut OrbitCamera, ahead: Vec2, dt: f32) {
    let behind = yaw_behind(ahead);
    let turned = match assist.car.replace(behind) {
        Some(last) => wrap_angle(behind - last),
        None => {
            assist.untouched = assist.untouched.max(RECENTER_AFTER + RECENTER_EASE_IN);
            0.0
        }
    };
    let ready = assist.left_alone();
    if ready <= 0.0 || dt <= 0.0 {
        return;
    }
    let snapping = assist.snap.is_some();
    let rate = if snapping { SNAP_RATE } else { ui::ui().car.follow };
    let share = 1.0 - (-rate * ready * dt).exp();
    // How far round from behind the car it is, once it has ridden round
    // with the car as far as it is ready to; and that, coming back.
    let mut off = wrap_angle(orbit.yaw + turned * ready - behind) * (1.0 - share);
    if off.abs() < 1e-4 {
        off = 0.0;
    }
    let yaw = behind + off;
    if orbit.yaw != yaw {
        orbit.yaw = yaw;
    }
    if snapping {
        let tilt = car_tilt();
        let mut pitch = orbit.pitch + (tilt - orbit.pitch) * share;
        if (tilt - pitch).abs() < 1e-3 {
            pitch = tilt;
        }
        if orbit.pitch != pitch {
            orbit.pitch = pitch;
        }
        if off == 0.0 && pitch == tilt {
            assist.snap = None;
        }
    }
}

struct HudLayout {
    stick_center: Vec2,
    stick_radius: f32,
    jump_center: Vec2,
    jump_radius: f32,
}

/// Where the stick and the jump button are on the screen, in logical
/// pixels: the jump button in its own place, or, in a game of Bridge Wars,
/// where the sword stands there, the smaller one beside the sword
/// (`hud::ARENA_JUMP`, `hud::Layout::Arena`). Since 2026-11-18 Blend In
/// has the town's, Bridge Race and Last Stand Bridge Wars' (Hajun:
/// "similar controls and cam with bridge wars"), and from 2026-11-27 Knock
/// Off the town's too, in its own place and as big (Hajun: "put jump button
/// below the check button, jump button should be same size as jump button
/// in the lobby"), where it had none; since 2026-12-06 Knock Off's is the
/// check's size, beside the check ([`KNOCK_OFF_JUMP`]).
/// Where the jump button is for `layout` on `window`, and how big round:
/// for the tests of the games' own buttons.
#[cfg(test)]
pub(crate) fn hud_layout_for(window: &Window, layout: hud::Layout) -> (Vec2, f32) {
    let laid = hud_layout(window, layout);
    (laid.jump_center, laid.jump_radius)
}

fn hud_layout(window: &Window, layout: hud::Layout) -> HudLayout {
    let width = window.width();
    let height = window.height();
    let vmin = width.min(height);
    let stick_size = vmin * (STICK_SIZE_VMIN / 100.0);
    let stick_radius = stick_size * 0.5;
    let corner = Vec2::new(
        width - width * (JUMP_RIGHT_VW / 100.0),
        height - height * (JUMP_BOTTOM_VH / 100.0),
    );
    // The jump button's right and bottom offsets in the box round the
    // town's, and how big it is, in shares of the short side.
    let (right, bottom, size) = match layout {
        hud::Layout::Town | hud::Layout::BlendIn => (0.0, 0.0, JUMP_SIZE_VMIN),
        hud::Layout::KnockOff => KNOCK_OFF_JUMP,
        hud::Layout::Arena | hud::Layout::BridgeRace | hud::Layout::LastStand => hud::ARENA_JUMP,
    };
    let jump_radius = vmin * (size / 100.0) * 0.5;
    let jump_center = corner - Vec2::new(right, bottom) * vmin / 100.0 - Vec2::splat(jump_radius);
    HudLayout {
        stick_center: Vec2::new(
            width * (STICK_LEFT_VW / 100.0) + stick_radius,
            height - height * (STICK_BOTTOM_VH / 100.0) - stick_radius,
        ),
        stick_radius,
        jump_center,
        jump_radius,
    }
}

#[bevy_main]
pub fn main() {
    let mut app = App::new();
    app.add_plugins(plugins())
        .init_resource::<TouchControls>()
        .init_resource::<OrbitCamera>()
        .init_resource::<CameraAssist>()
        .init_resource::<CloseUp>()
        .init_resource::<Lookout>()
        .init_resource::<HeldCamera>()
        .init_resource::<indoors::Indoors>()
        .add_message::<PunchPressed>()
        .init_resource::<SwingPace>()
        .add_message::<Hit>()
        .add_message::<Landed>()
        .add_message::<Swung>()
        .add_systems(Startup, (setup_world, cluster_lights_on_the_cpu));
    // On an iPhone or an iPad, the scene UIKit shows the game in, which an
    // app built with Xcode 27 has to have to open on iOS 27 at all, and the
    // game's window put into it (since 2026-12-15).
    scene::plugin(&mut app);
    drivers::plugin(&mut app);
    // The font everything is written in, Inter, in place of Bevy's own:
    // before anything that draws a word.
    font::plugin(&mut app);
    // The screen's colours and words, from `assets/ui.ron`, read again as
    // it changes on desktop.
    ui::plugin(&mut app);
    // The town's clock, the server's online, which the day, the fountain's
    // jet and the cars go by.
    clock::plugin(&mut app);
    sky::plugin(&mut app);
    // The street lamps, lit through the night.
    lamps::plugin(&mut app);
    // The world in one pass on the GPU, where Bevy takes two.
    pass::plugin(&mut app);
    island::plugin(&mut app);
    // The town's fountain, running, and its jet.
    fountain::plugin(&mut app);
    // A map's lava, drawn as lava, and the light it gives.
    lava::plugin(&mut app);
    // The cars, two buses, that drive round the town's roads, and carry
    // whoever rides them.
    car::plugin(&mut app);
    // The car you drive yourself, at the press of the face button.
    drive::plugin(&mut app);
    // The punch's range, drawn round you.
    range::plugin(&mut app);
    // Everything standing on the town comes from the town save, so the map
    // has to be there before the editor can be pointed at any of it.
    map::plugin(&mut app);
    editor::plugin(&mut app);
    // Who you are: the name and the character chosen the first time the app
    // was run, on pages that come before the town then. Before the lobby,
    // which seats you by them.
    signup::plugin(&mut app);
    // Everyone in the town, you included, with the computer in every seat no
    // person has taken.
    lobby::plugin(&mut app);
    ai::plugin(&mut app);
    // Online: the server, reached in the background, and everyone else in
    // your room of it.
    net::plugin(&mut app);
    tags::plugin(&mut app);
    // The settings, behind the gear top right, with your account among them.
    settings::plugin(&mut app);
    // Your balance, and the welcome.
    hud::plugin(&mut app);
    // The opening: the cover the town loads under, and your drop into it.
    intro::plugin(&mut app);
    // Talking to the town's AIs and the House Builder.
    // The bubble that comes up by someone to talk to, or somewhere to sit:
    // a thing in the world.
    bubble::plugin(&mut app);
    talk::plugin(&mut app);
    // Sitting and lying down on what stands on the town's plots; what there
    // works, is switched and is run; and what keeps things, opened.
    rest::plugin(&mut app);
    slide::plugin(&mut app);
    passenger::plugin(&mut app);
    working::plugin(&mut app);
    storage::plugin(&mut app);
    resident::plugin(&mut app);
    // The House Builder in the town, and the game they ask you to play: the
    // shop to build with, and what is built.
    builder::plugin(&mut app);
    shop::plugin(&mut app);
    build::plugin(&mut app);
    // Bridge Wars, on the PvP map, the bridges built in it as you walk, and
    // the game selector both games are chosen from.
    arena::plugin(&mut app);
    fire::plugin(&mut app);
    dynamite::plugin(&mut app);
    snare::plugin(&mut app);
    sentry::plugin(&mut app);
    black::plugin(&mut app);
    loot::plugin(&mut app);
    market::plugin(&mut app);
    utility::plugin(&mut app);
    gear::plugin(&mut app);
    compass::plugin(&mut app);
    bridge::plugin(&mut app);
    minimap::plugin(&mut app);
    games::plugin(&mut app);
    search::plugin(&mut app);
    vote::plugin(&mut app);
    profile::plugin(&mut app);
    rank::plugin(&mut app);
    leaderboard::plugin(&mut app);
    land::plugin(&mut app);
    // Your bag: what you own, the shop, and what stands on your plot;
    // and a list flicked going on by itself, which its window's do.
    flick::plugin(&mut app);
    bag::plugin(&mut app);
    // Changing what stands on your plot: edit mode, its buttons by the left
    // edge, and the window a colour to paint with is chosen in.
    customize::plugin(&mut app);
    // The four games of 2026-11-18, on the selector too: the tables they
    // are played at, one way in and out for all four, and each game.
    table::plugin(&mut app);
    blend_in::plugin(&mut app);
    knock_off::plugin(&mut app);
    bridge_race::plugin(&mut app);
    last_stand::plugin(&mut app);
    // The phone's back button, and Escape on the desktop: in any game,
    // "Leave the match?" (since 2026-12-06).
    back::plugin(&mut app);
    // Friends, behind the speech bubble under the gift: who they are,
    // where they are, your inbox and your group.
    friends::plugin(&mut app);
    // The chat box on the left: what is said in your room, and what a game
    // of Bridge Wars says as it goes.
    chat::plugin(&mut app);
    quick::plugin(&mut app);
    // What is said, over the head of whoever said it; rating the house of
    // someone you visit; and where a phone is pushed word of yours (since
    // 2026-11-27).
    speech::plugin(&mut app);
    rating::plugin(&mut app);
    push::plugin(&mut app);
    // The coins a game pays you, and a house's first rating in a season,
    // flown into your balance top left (since 2026-11-30).
    coins::plugin(&mut app);
    safe::plugin(&mut app);
    // The sparks someone running fast, or leaping, leaves behind them.
    trail::plugin(&mut app);
    // Standing in a house in House Builder, whatever stands between the
    // camera and you, see-through, and out of a tap's reach.
    see_through::plugin(&mut app);
    // The music.
    sound::plugin(&mut app);

    // The stick and the jump button, on every platform: fingers hold them
    // on a phone, the mouse on desktop (below).
    app.add_systems(Startup, setup_hud)
        .add_systems(Update, (update_joystick_knob, update_jump_visual, hide_touch_hud));

    #[cfg(any(target_os = "android", target_os = "ios"))]
    app.add_systems(
        Update,
        (
            // This is also where a touch is handed to the editor, so it has
            // to land before the editor reads the pointer.
            read_touch_controls.before(editor::EditSystems),
            swing_on_a_double_tap.after(bubble::Taps),
        ),
    );

    #[cfg(target_os = "android")]
    app.add_systems(PreUpdate, keep_ui_size);

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        app.add_systems(Startup, lock_cursor).add_systems(
            Update,
            (
                // Around House Builder's keys: Escape is a dialog's no while
                // one is up, and the cursor is let go for as long as it is.
                grab_cursor.before(builder::GameSystems),
                cursor_for_dialogs.after(builder::GameSystems),
                read_mouse_look,
                read_mouse_zoom,
                // The mouse on the stick and the jump button, before the
                // editor reads it for the town, so that a press on them is
                // not a tap there.
                read_mouse_controls.before(editor::read_desktop_pointer),
            ),
        );
        // No more frames than a fast screen needs.
        pace::plugin(&mut app);
    }

    app.add_systems(
        Update,
        (
            read_player_input,
            // Driving the car, the stick is the car's, and the car's move is
            // the body's.
            drive::steer,
            start_punch,
            // Building a bridge, a plank is laid under where you are about
            // to step before you step there.
            bridge::lay,
            move_bodies,
            drive::settle,
            drive::place,
            animate_walk,
            assist_camera,
            // A game holding the camera where it says: whatever turned
            // it meanwhile is undone.
            hold_the_orbit,
            // In a house in the town, how far out the camera may stand.
            indoors::mind,
            follow_camera,
        )
            .chain(),
    );
    // Last, so that every schedule the plugins above made is there to change.
    one_thread_per_world(&mut app);
    app.run();
}

/// Bevy's own plugins, as the game has them.
fn plugins() -> PluginGroupBuilder {
    let plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(window_settings()),
            ..default()
        })
        .set(PbrPlugin {
            use_gpu_instance_buffer_builder: !drivers::cpu_preprocessing(),
            ..default()
        })
        .set(GltfPlugin {
            // glTF calls +Z "forward"; Bevy calls -Z "forward". Without this
            // every imported model faces the opposite way from the Transform
            // that carries it. Turning it on means an object modelled facing
            // -Y in Blender (Numpad 1, the standard front view) also faces
            // `Transform::forward()` here.
            convert_coordinates: GltfConvertCoordinates {
                rotate_scene_entity: true,
                rotate_meshes: true,
            },
            ..default()
        })
        // The town reads no gamepad. Left in, this wakes a thread every
        // 8 ms on Windows to look for controllers. Put it back when there
        // is a use for it.
        .disable::<GilrsPlugin>()
        .set(LogPlugin {
            // An iPhone keeps its log where only a Mac can read it, so it
            // writes one of its own as well, which the Files app shows.
            #[cfg(target_os = "ios")]
            custom_layer: log_file::in_documents,
            ..default()
        })
        // One worker for the loops Bevy's own systems hand out, where it
        // would start one for every core left over (`worker_threads`).
        .set(TaskPoolPlugin {
            task_pool_options: worker_threads(),
        });
    // With nothing to hear, Bevy's audio is left out: it opens the device's
    // sound output as it starts and plays silence into it for as long as the
    // app is up, which keeps a thread of the app's, and the phone's own
    // sound hardware, awake every few milliseconds for a game that makes no
    // sound. It comes back with the music or a sound effect (`sound::any`).
    if sound::any() {
        // And just before it, an iPhone is told what kind of sound the
        // game's is (`sound::session`): Bevy's audio opens the device as it
        // is built, and a phone told nothing by then plays the game only
        // with its switch off silent. Nothing anywhere else.
        plugins.add_before::<AudioPlugin>(sound::session::Ready)
    } else {
        plugins.disable::<AudioPlugin>()
    }
}

/// How many threads Bevy starts for work handed out: one for what its own
/// systems split up (its "compute" pool), where it would start one for every
/// core left over, and the rest as Bevy has them (for reading files and for
/// what runs in the background, both idle once the game has loaded).
///
/// Bevy's own systems hand their loops out to the compute pool a dozen and
/// more times a frame (`par_iter`: placing transforms, finding what is in
/// sight, handing meshes to the renderer), a few entities to a worker. This
/// world is small, so each time several cores were woken for a few
/// microseconds' work and put to sleep again. Measured on the laptop
/// (2026-11-15, the town by day at 60 frames a second, an optimized build):
/// its eight workers took 13% of all the processor's work the game was, 2.5
/// of 19.5 million cycles a frame; the one, 0.55 of 16.8, the loops
/// themselves costing less where they are asked for than the waking did
/// (`docs/rendering-and-frame-rate.md` has the numbers). With one worker
/// Bevy runs such a loop on the thread that asks. Not none: Bevy's
/// transform system counts on there being one (it would spawn one task
/// fewer than there are workers, and none fewer than none is not none).
fn worker_threads() -> TaskPoolOptions {
    TaskPoolOptions {
        compute: TaskPoolThreadAssignmentPolicy {
            min_threads: 1,
            max_threads: 1,
            percent: 1.0,
            on_thread_spawn: None,
            on_thread_destroy: None,
        },
        ..default()
    }
}

/// Runs every schedule's systems one after another, on the thread that runs
/// the schedule, instead of handing them out to Bevy's pool of worker threads.
///
/// This world is small, and waking the workers, hundreds of times a frame, cost
/// more than the work they were woken for. At 120 frames a second the phone's
/// four workers took 72% of a core between them; with this the whole game
/// took 87% of a core instead of 121% (the laptop: 46% instead of 87%), and
/// both still made every frame. The game world and the render world still run
/// side by side, on a thread each. (Systems that split their own work
/// across the pool, `par_iter`, went on doing so until 2026-11-15: see
/// `worker_threads`.)
fn one_thread_per_world(app: &mut App) {
    use bevy::ecs::schedule::{InternedScheduleLabel, ScheduleLabel, Schedules, SingleThreadedExecutor};
    fn each_schedule(world: &mut World, but: Option<InternedScheduleLabel>) {
        for (_, schedule) in world.resource_mut::<Schedules>().iter_mut() {
            if Some(schedule.label()) != but {
                schedule.set_executor(SingleThreadedExecutor::new());
            }
        }
    }
    each_schedule(app.world_mut(), None);
    // Before `app.run()` moves the render world onto its own thread. On an
    // iPhone, and a Mac, one of the render world's schedules keeps Bevy's
    // own executor, `Render`: one of its systems has to run on the main
    // thread, the one that makes the window's surface, which touches its
    // UIView (`create_surfaces`, the only system of the render world's that
    // asks for the main thread). Bevy's own executor hands such a system
    // back to the main thread, and one thread cannot: it ran on the render
    // thread, which panicked on the first frame ("can only access UIView on
    // the main thread"), Bevy asked to quit, iOS does not let an app, and
    // 1.0.1 to 1.0.3 opened on a black screen and stayed there (2026-10-08,
    // read off the phone's own log.txt). Until 2026-11-15 every schedule of
    // the render world kept Bevy's executor there; the others (what is
    // taken over from the game world each frame, which runs on the main
    // thread, and the camera's passes, which `Render` runs from the render
    // thread) have no such system and run on one thread as everywhere else.
    // Not run on an iPhone yet.
    let kept = cfg!(target_vendor = "apple").then(|| bevy::render::Render.intern());
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        each_schedule(render.world_mut(), kept);
    }
}

/// How much of the screen's width and height the game is drawn at on Android.
/// `MainActivity` has the phone draw it that much smaller and stretch it over
/// the screen (its `RENDER_SCALE`, which this must match), and hands touches
/// over scaled down to suit.
#[cfg(target_os = "android")]
pub(crate) const RENDER_SCALE: f32 = 0.75;

/// Keeps every button and line of text the size it is on the full screen,
/// though the game is drawn smaller (`RENDER_SCALE`): there are that many
/// fewer pixels to each of the UI's.
#[cfg(target_os = "android")]
fn keep_ui_size(mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    for mut window in &mut windows {
        let scale = window.resolution.base_scale_factor() * RENDER_SCALE;
        if window.resolution.scale_factor_override() != Some(scale) {
            window.resolution.set_scale_factor_override(Some(scale));
        }
    }
}

/// Whether this copy of the game is to run where nobody sees it, on
/// desktop: `RT_BACKGROUND=1` (since 2026-11-16; Hajun, in class with the
/// game being tried out on their PC: "when ur testing the game on my computer
/// dont open it as active tab but rather background tab"). Its window is
/// made hidden and without the keyboard ([`window_settings`]): nothing comes
/// up on the screen or in the taskbar, and whatever window was in front
/// stays in front with the keys. The game runs and draws all the same (Bevy
/// goes on updating with no window in sight, and a picture taken of the
/// window, `Screenshot::primary_window()`, is the frame as drawn), and
/// leaves the mouse alone ([`lock_cursor`]). For scripted runs: with nothing
/// to see or press, a run needs a script to drive it and to end it.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) fn in_the_background() -> bool {
    std::env::var("RT_BACKGROUND").is_ok_and(|said| !matches!(said.trim(), "" | "0" | "off"))
}

/// Whether this copy's window is to come up without being made the one
/// the keys go to, on desktop: hidden altogether ([`in_the_background`]),
/// or `RT_UNFOCUSED=1`, for a game put up to be looked at while something
/// else is being typed into (`arena::watch`).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn unfocused() -> bool {
    in_the_background() || std::env::var("RT_UNFOCUSED").is_ok_and(|said| !matches!(said.trim(), "" | "0" | "off"))
}

/// Where the camera looks on at, if not at you: someone else's feet, in a
/// game the computer plays alone (`arena::watch`). The camera is where it
/// would be were you standing there ([`follow_camera`]); nothing else of
/// yours is moved.
#[derive(Resource, Default, PartialEq, Clone, Copy)]
pub(crate) struct Lookout(pub(crate) Option<Vec3>);

fn window_settings() -> Window {
    Window {
        title: "동그라미타운".into(),
        resolution: WindowResolution::new(1280, 720),
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        visible: !in_the_background(),
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        focused: !unfocused(),
        #[cfg(any(target_os = "android", target_os = "ios"))]
        mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
        #[cfg(any(target_os = "android", target_os = "ios"))]
        resizable: true,
        // No pinch or rotation recognizers on iOS. A UIKit gesture recognizer
        // cancels the touches it recognizes its gesture in (winit 0.30 leaves
        // `cancelsTouchesInView` as UIKit has it, on), and two thumbs, one on
        // the stick and one on the jump button or turning the camera, read as
        // a pinch or a turn once either moves: the stick goes dead, mid-jump
        // as like as not, until it is lifted and put down again. That is the
        // likeliest reason a running jump onto the fountain fell short on the
        // iPhone (Hajun, iOS 1.0.2 build 15), read off winit's source, not
        // yet seen on the phone. A pinch zooms through `read_touch_controls`,
        // as it always has on Android.
        #[cfg(target_os = "ios")]
        prefers_home_indicator_hidden: true,
        #[cfg(target_os = "ios")]
        prefers_status_bar_hidden: true,
        ..default()
    }
}

/// The camera. The players, you among them, come from the lobby
/// (`lobby::spawn_players`).
fn setup_world(mut commands: Commands) {
    let mut camera = commands.spawn((
        ThirdPersonCamera,
        Camera3d::default(),
        IsDefaultUiCamera,
        Projection::from(PerspectiveProjection {
            fov: CAMERA_FOV,
            far: CAMERA_FAR,
            ..default()
        }),
        Transform::from_xyz(0.0, 4.0, CAMERA_DISTANCE)
            .looking_at(Vec3::new(0.0, LOOK_HEIGHT, 0.0), Vec3::Y),
        // Bevy drives its render phases with indirect draws and GPU culling
        // wherever the adapter claims to support them. The Adreno 840 claims
        // it, but nothing queued into the sorted transparent phase then reaches
        // the screen — the sea, the clouds, the sun and moon glow and the stars
        // were all missing, with no validation error to show for it, while the
        // opaque phase drew correctly. This drops the camera back to direct
        // draws, which costs nothing at this scene's size and brings the
        // transparent pass back. Verified on an SM-S948N.
        #[cfg(any(target_os = "android", target_os = "ios"))]
        NoIndirectDrawing,
        // Bevy's own clusters: the view cut into a few thousand cells, each
        // told which street lamps reach it (`lamps`), so that a spot is lit
        // by the few lamps near it rather than every lamp in sight. Until the
        // lamps (2026-10-16) the world had no light to sort, and the camera
        // had one cell, `ClusterConfig::Single`; since 2026-11-15 it has one
        // again whenever no lamp is lit, and Bevy's own, as here, while any
        // is (`lamps::light_the_lamps`, which changes this). Not
        // `ClusterConfig::None`: Bevy 0.19 then fails to create its
        // "clustering dummy texture" and quits on the first frame.
        ClusterConfig::default(),
    ));
    // On the desktop, each mesh drawn as asked for, as a phone does, to see
    // here what a phone draws: `RT_PREPROCESSING=gpu` (`drivers`).
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if drivers::direct_draws() {
        camera.insert(NoIndirectDrawing);
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let _ = camera;
}

/// Sorts lights into the camera's clusters on the CPU, as Bevy already does on
/// Android, rather than on the GPU, as it does everywhere else.
///
/// The only lights it sorts are the street lamps' (`lamps`), and only at
/// night: the sun, the moon and the fill are directional lights, which are
/// never clustered, and by day the lamps are out. So by day there is nothing
/// to sort, which on the CPU is nothing at all, where on the GPU it is
/// still compute and raster passes every frame; at night, a couple of dozen
/// lights. Every platform takes the one path Android always has. It was
/// turned off on 2026-10-08 as the suspect for the iPhone's black screen,
/// being the one path Bevy 0.19 takes on an iPhone but neither on Android
/// nor in the iOS simulator; it was not that (`one_thread_per_world` was),
/// and it stays off for what it saves.
fn cluster_lights_on_the_cpu(settings: Option<ResMut<GlobalClusterSettings>>) {
    if let Some(mut settings) = settings {
        settings.gpu_clustering = None;
    }
}

/// The stick and the jump button: a see-through grey disc each, with no rim,
/// and on them the stick's knob and the jump button's arrow in a see-through
/// white, a little greyed (Hajun, 2026-10-31; until then the stick was white
/// with a white rim, the jump button yellow with an arrow drawn in strokes).
/// Neither takes a press for itself: `read_touch_controls` knows where they
/// are, and on desktop `read_mouse_controls`, which drives them with the
/// mouse (since 2026-11-06, Hajun: "put on screen joystick and jump button
/// on windows version too"; until then they were a phone's alone).
fn setup_hud(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let colours = ui::ui().colours.hud;
    commands
        .spawn((
            TouchHud,
            JoystickBase,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Vw(STICK_LEFT_VW),
                bottom: Val::Vh(STICK_BOTTOM_VH),
                width: Val::VMin(STICK_SIZE_VMIN),
                height: Val::VMin(STICK_SIZE_VMIN),
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                ..default()
            },
            BackgroundColor(colours.button),
            Pickable::IGNORE,
        ))
        .with_child((
            JoystickKnob,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(42.0),
                height: Val::Percent(42.0),
                left: Val::Percent(29.0),
                top: Val::Percent(29.0),
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                ..default()
            },
            BackgroundColor(colours.button_mark),
            Pickable::IGNORE,
        ));

    commands.spawn((
        TouchHud,
        JumpButtonVisual,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Vw(JUMP_RIGHT_VW),
            bottom: Val::Vh(JUMP_BOTTOM_VH),
            width: Val::VMin(JUMP_SIZE_VMIN),
            height: Val::VMin(JUMP_SIZE_VMIN),
            border_radius: BorderRadius::all(Val::Percent(50.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(colours.button),
        Pickable::IGNORE,
        children![(
            ImageNode::new(images.add(hud::jump_arrow())).with_color(colours.button_mark),
            Node {
                width: Val::Percent(hud::JUMP_ARROW),
                height: Val::Percent(hud::JUMP_ARROW),
                ..default()
            },
            Pickable::IGNORE,
        )],
    ));
}

fn in_circle(point: Vec2, center: Vec2, radius: f32) -> bool {
    point.distance_squared(center) <= radius * radius
}

#[cfg(any(target_os = "android", target_os = "ios"))]
#[allow(clippy::too_many_arguments)]
fn read_touch_controls(
    time: Res<Time>,
    touches: Res<Touches>,
    windows: Query<&Window>,
    mut controls: ResMut<TouchControls>,
    mut orbit: ResMut<OrbitCamera>,
    mut assist: ResMut<CameraAssist>,
    menu: Res<editor::EditMenu>,
    presses: hud::Presses,
    mut pointer: ResMut<editor::EditPointer>,
    buttons: Res<hud::Layout>,
    customize: Res<customize::Customize>,
) {
    controls.jump_just_pressed = false;
    pointer.clear_edges();
    let Ok(window) = windows.single() else {
        return;
    };
    let layout = hud_layout(window, *buttons);
    let anywhere = stick_anywhere(*buttons);
    let clear = window.width().min(window.height()) * STICK_CLEAR_VMIN / 100.0;
    let now = time.elapsed_secs();

    let released = |id: u64| {
        touches.just_released(id) || touches.just_canceled(id) || touches.get_pressed(id).is_none()
    };

    if let Some(id) = controls.stick_id
        && released(id)
    {
        controls.stick_id = None;
        controls.stick_origin = None;
        controls.stick_value = Vec2::ZERO;
    }
    if let Some(id) = controls.look_id
        && released(id)
    {
        controls.look_id = None;
        // A tap on nothing, and the second of two: the camera swings round
        // behind you, as you stand at this moment. **Not in edit mode**
        // (`customize`; Hajun, 2026-11-24: "while ur in house edit mode,
        // doubletapping shouldnt do the camera auto front facing thingy"):
        // changing your plot is taps, on a thing and then away from it, on
        // one part to paint and then the next, and two of them close
        // together swung the camera off what you were at. The taps are
        // counted all the same, so that the first tap after edit mode is a
        // first tap.
        // And not on a bubble in the world, whose tap it is alone: which is
        // known once the bubbles have had it (`swing_on_a_double_tap`).
        let near = window.width().min(window.height()) * DOUBLE_TAP_NEAR;
        if let Some((down, at)) = controls.look_tap.take()
            && now - down <= TAP_SECS
            && controls.taps.tap(down, now, at, near)
            && !customize.on()
        {
            controls.swing = true;
        }
        if let Some(pinch_id) = controls.pinch_id
            && let Some(touch) = touches.get_pressed(pinch_id)
        {
            controls.look_id = Some(pinch_id);
            controls.look_last = touch.position();
            controls.pinch_id = None;
            controls.pinch_last_dist = 0.0;
        }
    }
    if let Some(id) = controls.pinch_id
        && released(id)
    {
        controls.pinch_id = None;
        controls.pinch_last_dist = 0.0;
        if let Some(look_id) = controls.look_id
            && let Some(touch) = touches.get_pressed(look_id)
        {
            controls.look_last = touch.position();
        }
    }
    if let Some(id) = controls.jump_id
        && released(id)
    {
        controls.jump_id = None;
    }
    if let Some(id) = controls.edit_id
        && released(id)
    {
        controls.edit_id = None;
        pointer.release();
    }

    for touch in touches.iter_just_pressed() {
        let pos = touch.position();
        let id = touch.id();
        // Every press dismisses an open menu unless it is on one of its
        // buttons, so the editor hears about all of them.
        pointer.note_press();
        // A press on a button over the world — the one top right, House
        // Builder's, the dark behind a dialog — is the button's alone. It
        // hears about it through picking, the same way it hears a mouse.
        if presses.claimed(window, pos) {
            continue;
        }
        // A press on the menu, or on what it is open on to drag it, belongs to
        // the editor alone. The menu's buttons come before the stick and the
        // jump button, and those before the thing itself: something as big as
        // a house right in front of you is drawn under both of them, and they
        // still have to work.
        let stick_at = takes_the_stick(anywhere, pos, &layout, anywhere && presses.near(window, pos, clear));
        let on_stick = stick_at.is_some();
        let on_jump = in_circle(pos, layout.jump_center, layout.jump_radius * 1.2);
        let for_editor =
            menu.on_button(window, pos) || (!on_stick && !on_jump && menu.on_thing(pos));
        if controls.edit_id.is_none() && for_editor {
            controls.edit_id = Some(id);
            pointer.warp(pos);
            pointer.press();
        } else if controls.stick_id.is_none() && on_stick {
            controls.stick_id = Some(id);
            controls.stick_origin = stick_at;
        } else if controls.jump_id.is_none() && on_jump {
            controls.jump_id = Some(id);
            controls.jump_just_pressed = true;
        } else if controls.look_id.is_none() {
            controls.look_id = Some(id);
            controls.look_last = pos;
            controls.look_tap = Some((now, pos));
            // The same drag doubles as the editor's pointer: a short one is a
            // tap on whatever is under it, a long one is a look.
            if controls.edit_id.is_none() {
                controls.edit_id = Some(id);
                pointer.warp(pos);
                pointer.press();
            }
        } else if controls.pinch_id.is_none() {
            controls.pinch_id = Some(id);
            controls.pinch_last_dist = 0.0;
            controls.look_tap = None;
        }
    }

    if let Some(id) = controls.edit_id
        && let Some(touch) = touches.get_pressed(id)
    {
        pointer.track(touch.position());
    }

    if let Some(id) = controls.stick_id
        && let Some(touch) = touches.get_pressed(id)
    {
        // From where the finger went down, not from the stick's own middle.
        let delta = touch.position() - controls.stick_origin.unwrap_or(layout.stick_center);
        let raw = Vec2::new(delta.x, -delta.y) / layout.stick_radius;
        controls.stick_value = raw.clamp_length_max(1.0);
    } else {
        controls.stick_value = Vec2::ZERO;
    }

    let look_pos = controls
        .look_id
        .and_then(|id| touches.get_pressed(id))
        .map(|touch| touch.position());
    let pinch_pos = controls
        .pinch_id
        .and_then(|id| touches.get_pressed(id))
        .map(|touch| touch.position());

    if let (Some(a), Some(b)) = (look_pos, pinch_pos) {
        let dist = a.distance(b);
        if dist > 8.0 && controls.pinch_last_dist > 8.0 {
            let ratio = (controls.pinch_last_dist / dist).clamp(0.82, 1.22);
            orbit.zoom_by_ratio(ratio);
        }
        controls.pinch_last_dist = dist;
        controls.look_last = a;
    } else {
        controls.pinch_last_dist = 0.0;
        if let Some(pos) = look_pos {
            let delta = pos - controls.look_last;
            controls.look_last = pos;
            orbit.turn(delta * TOUCH_LOOK_GAIN);
        }
    }
    // Gone further than a tap does, it is a look.
    if let Some((_, at)) = controls.look_tap
        && look_pos.is_some_and(|pos| pos.distance(at) > editor::TAP_SLOP)
    {
        controls.look_tap = None;
    }
    // A finger on the camera holds off its coming round behind you.
    if controls.look_id.is_some() || controls.pinch_id.is_some() {
        assist.touched();
    }
}

/// Swings the camera round behind you on a double tap (`read_touch_controls`),
/// once the bubbles in the world have had the tap (`bubble::tap`): a tap on
/// a bubble is the bubble's alone, neither the second tap of two nor the
/// first (since 2026-11-27; Hajun: "double tapping on the proximity icon
/// button should not make ur camera do the autoalign thingy"). Switching a
/// lamp on and off, or a sit and a tap where its bubble was, swung it.
#[cfg(any(target_os = "android", target_os = "ios"))]
fn swing_on_a_double_tap(
    took: Res<bubble::TookTap>,
    mut controls: ResMut<TouchControls>,
    mut assist: ResMut<CameraAssist>,
    me: Query<&Transform, With<Player>>,
) {
    let swing = std::mem::take(&mut controls.swing);
    if took.0 {
        controls.taps.forget();
        return;
    }
    if swing && let Ok(body) = me.single() {
        assist.snap_behind(body);
    }
}

/// Takes the cursor for looking round, as the app opens. `RT_FREE_CURSOR=1`
/// leaves it alone, for running copies of the game side by side to try
/// playing online: each would otherwise take the mouse from the other. Nor
/// is it taken with the camera fixed over you, where there is nothing to
/// look round with ([`cursor_for_dialogs`] lets it go for as long as it
/// is). Nor by a copy run where nobody sees it ([`in_the_background`]),
/// which would take the mouse from whatever is being worked in.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn lock_cursor(orbit: Res<OrbitCamera>, mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    if std::env::var_os("RT_FREE_CURSOR").is_some() || in_the_background() || orbit.overhead {
        return;
    }
    let Ok(mut cursor) = cursors.single_mut() else {
        return;
    };
    cursor.visible = false;
    cursor.grab_mode = CursorGrabMode::Locked;
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn grab_cursor(
    keyboard: Res<ButtonInput<KeyCode>>,
    dialog: Res<hud::DialogUp>,
    orbit: Res<OrbitCamera>,
    mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    // With a dialog up, Escape is its no (`builder`), and the cursor is the
    // dialog's to give back when it goes.
    if !keyboard.just_pressed(KeyCode::Escape) || dialog.0 {
        return;
    }
    let Ok(mut cursor) = cursors.single_mut() else {
        return;
    };
    let locked = cursor.grab_mode == CursorGrabMode::Locked;
    // Fixed over you, the mouse has no camera to turn: Escape only ever
    // lets the cursor go.
    cursor.grab_mode = if locked || orbit.overhead {
        CursorGrabMode::None
    } else {
        CursorGrabMode::Locked
    };
    cursor.visible = locked || orbit.overhead;
}

/// Lets the cursor go while a dialog is up, so that its buttons can be
/// clicked, or while a piece is being put down in House Builder, so that it
/// can be dragged, or while the camera is fixed over you, in the car or in
/// a game of Bridge Wars (`arena`), where there is nothing to look round
/// with and the stick and the buttons want the mouse, or held where a game
/// says ([`HeldCamera`]), or while the results of a game of one of the four
/// are up, to be left or played again from (`table`); and takes it back
/// once none of them is, if it was taken before.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[allow(clippy::too_many_arguments)]
fn cursor_for_dialogs(
    dialog: Res<hud::DialogUp>,
    wants: Res<hud::WantsPointer>,
    orbit: Res<OrbitCamera>,
    held: Res<HeldCamera>,
    results: Query<(), With<table::ResultsWindow>>,
    mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>,
    mut was_taken: Local<bool>,
    mut let_go: Local<bool>,
) {
    let free = dialog.0 || wants.0 || orbit.overhead || held.0.is_some() || !results.is_empty();
    if free == *let_go {
        return;
    }
    let Ok(mut cursor) = cursors.single_mut() else {
        return;
    };
    *let_go = free;
    if free {
        *was_taken = cursor.grab_mode == CursorGrabMode::Locked;
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    } else if std::mem::take(&mut *was_taken) {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

/// The mouse turns the camera, while the cursor is taken for it. Moving it
/// is a hand on the camera, as a finger is on a phone: riding a bus, the
/// camera comes round behind the way the bus faces only once the mouse has
/// been still a while ([`assist_camera`]).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn read_mouse_look(
    cursors: Query<&CursorOptions, With<PrimaryWindow>>,
    mut motion: MessageReader<MouseMotion>,
    mut orbit: ResMut<OrbitCamera>,
    mut assist: ResMut<CameraAssist>,
) {
    let looking = cursors
        .single()
        .map(|cursor| cursor.grab_mode == CursorGrabMode::Locked)
        .unwrap_or(false);
    if !looking {
        motion.clear();
        return;
    }
    for event in motion.read() {
        if event.delta != Vec2::ZERO {
            orbit.turn(event.delta);
            assist.touched();
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn read_mouse_zoom(
    dialog: Res<hud::DialogUp>,
    windows: Query<&Window, With<PrimaryWindow>>,
    presses: hud::Presses,
    mut scroll: MessageReader<MouseWheel>,
    mut orbit: ResMut<OrbitCamera>,
) {
    // With a dialog up the wheel is its: the shop scrolls with it. And
    // over anything on the screen that takes a press, it is that thing's:
    // the chat's lines scroll by it (`chat::wheel`).
    let over_something = windows
        .single()
        .ok()
        .and_then(|window| window.cursor_position().map(|cursor| presses.claimed(window, cursor)))
        .unwrap_or(false);
    if dialog.0 || over_something {
        scroll.clear();
        return;
    }
    for event in scroll.read() {
        let lines = match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y / MouseScrollUnit::SCROLL_UNIT_CONVERSION_FACTOR,
        };
        orbit.zoom_by_ratio((1.0 - lines * ZOOM_WHEEL).clamp(0.7, 1.4));
    }
}

/// The mouse on the stick and the jump button, with the cursor free
/// (Escape), as a finger is on a phone (since 2026-11-06, Hajun: "put on
/// screen joystick and jump button on windows version too"): pressed on the
/// stick's disc, the mouse holds the stick, pushing it toward wherever the
/// cursor goes until the button comes up, and pressed on the jump button it
/// jumps, or boosts the car for as long as it is held. A press on either
/// is theirs, not a tap on the town (`editor::read_desktop_pointer` asks
/// [`TouchControls::has_the_mouse`]), and one on a button over the world
/// is the button's. With the cursor taken for looking round there is no
/// cursor to press with: the keys walk you, as ever.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn read_mouse_controls(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cursors: Query<&CursorOptions, With<PrimaryWindow>>,
    presses: hud::Presses,
    buttons: Res<hud::Layout>,
    mut controls: ResMut<TouchControls>,
) {
    controls.jump_just_pressed = false;
    let free = cursors
        .single()
        .is_ok_and(|cursor| cursor.grab_mode == CursorGrabMode::None);
    let Ok(window) = windows.single() else {
        return;
    };
    let position = window.cursor_position().filter(|_| free);
    if !mouse.pressed(MouseButton::Left) || position.is_none() {
        if controls.stick_id == Some(MOUSE_ID) {
            controls.stick_id = None;
            controls.stick_origin = None;
            controls.stick_value = Vec2::ZERO;
        }
        if controls.jump_id == Some(MOUSE_ID) {
            controls.jump_id = None;
        }
    }
    let Some(pos) = position else {
        return;
    };
    let layout = hud_layout(window, *buttons);
    if mouse.just_pressed(MouseButton::Left) && !presses.claimed(window, pos) {
        let anywhere = stick_anywhere(*buttons);
        let clear = window.width().min(window.height()) * STICK_CLEAR_VMIN / 100.0;
        let stick_at = takes_the_stick(anywhere, pos, &layout, anywhere && presses.near(window, pos, clear));
        if controls.stick_id.is_none() && stick_at.is_some() {
            controls.stick_id = Some(MOUSE_ID);
            controls.stick_origin = stick_at;
        } else if controls.jump_id.is_none() && in_circle(pos, layout.jump_center, layout.jump_radius * 1.2) {
            controls.jump_id = Some(MOUSE_ID);
            controls.jump_just_pressed = true;
        }
    }
    if controls.stick_id == Some(MOUSE_ID) {
        let delta = pos - controls.stick_origin.unwrap_or(layout.stick_center);
        let raw = Vec2::new(delta.x, -delta.y) / layout.stick_radius;
        controls.stick_value = raw.clamp_length_max(1.0);
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl TouchControls {
    /// Whether the mouse is on the stick or the jump button, so that its
    /// press is not also a tap on the town.
    pub(crate) fn has_the_mouse(&self) -> bool {
        self.stick_id == Some(MOUSE_ID) || self.jump_id == Some(MOUSE_ID)
    }
}

/// How far from the stick's own middle the middle it is held by may be set,
/// as a share of its radius (Hajun, 2026-11-14: "if I tap the very bottom
/// of the circle, the joystick's origin gets set too low, so it's hard to
/// move downward at full speed. Limit the area where the origin can be set
/// to 50% of the current radius").
const STICK_ORIGIN_REACH: f32 = 0.5;

/// The stick's middle for a finger gone down at `pos` on a stick whose own
/// middle is `center` and whose radius is `radius`: where the finger went
/// down, if that is within [`STICK_ORIGIN_REACH`] of the stick's own
/// middle; further out than that, on the edge of that reach, the same way
/// out ("If the first tap lands outside that radius but still inside the
/// joystick hitbox, set the origin on the edge of the 50% radius at the
/// same angle. Movement magnitude should then be measured from that
/// origin"). So a finger put down on the stick's very edge is already
/// pushing it half way, that way, and has the other half to go.
fn stick_origin(pos: Vec2, center: Vec2, radius: f32) -> Vec2 {
    center + (pos - center).clamp_length_max(radius * STICK_ORIGIN_REACH)
}

/// How far round each button a finger does not take the stick where the
/// stick is taken anywhere ([`stick_anywhere`]), as a share of the
/// screen's short side (mine): a finger meant for a button that missed it
/// by a little presses nothing, and takes no stick either.
const STICK_CLEAR_VMIN: f32 = 4.0;

/// Whether the stick is taken by a finger gone down anywhere on the screen
/// but on or round a button, its middle where the finger went down: in
/// Knock Off (since 2026-11-18, Hajun: "i want that radius/area to be the
/// whole screen for that mode, so anywhere u touch on the screen become
/// the new origin of the joystick ... make it so the area around those
/// buttons dont get registered as a joystick tap, but everywhere else, it
/// can be the new origin of the joystick"). Everywhere else on its own
/// disc ([`stick_origin`]).
pub(crate) fn stick_anywhere(layout: hud::Layout) -> bool {
    layout == hud::Layout::KnockOff
}

/// Where the stick's middle goes for a finger gone down at `pos`, if the
/// finger takes the stick at all: taken `anywhere`, right where it went
/// down, unless that is on or round a button (`near_a_button`); else only
/// on the stick's own disc, as near where it went down as
/// [`stick_origin`] lets it be.
fn takes_the_stick(anywhere: bool, pos: Vec2, layout: &HudLayout, near_a_button: bool) -> Option<Vec2> {
    if anywhere {
        return (!near_a_button).then_some(pos);
    }
    in_circle(pos, layout.stick_center, layout.stick_radius * 1.15)
        .then(|| stick_origin(pos, layout.stick_center, layout.stick_radius))
}

/// Where the stick's disc has its left and bottom edges: in its own place,
/// or, held, round where the finger holding it went down. In shares of the
/// window, as its own place is, so that it is where the touch was whatever
/// the UI's scale.
fn stick_corner(window: &Window, origin: Option<Vec2>) -> (Val, Val) {
    let Some(origin) = origin else {
        return (Val::Vw(STICK_LEFT_VW), Val::Vh(STICK_BOTTOM_VH));
    };
    let (width, height) = (window.width().max(1.0), window.height().max(1.0));
    let radius = width.min(height) * (STICK_SIZE_VMIN / 100.0) * 0.5;
    (
        Val::Vw((origin.x - radius) / width * 100.0),
        Val::Vh((height - origin.y - radius) / height * 100.0),
    )
}

fn update_joystick_knob(
    controls: Res<TouchControls>,
    windows: Query<&Window>,
    mut knobs: Query<&mut Node, (With<JoystickKnob>, Without<JoystickBase>)>,
    mut bases: Query<&mut Node, (With<JoystickBase>, Without<JoystickKnob>)>,
) {
    // The disc goes to where the finger went down, and back when it is let
    // go: written only then, the middle staying put while the stick is held.
    if let (Ok(mut base), Ok(window)) = (bases.single_mut(), windows.single()) {
        let (left, bottom) = stick_corner(window, controls.stick_origin);
        if base.left != left || base.bottom != bottom {
            base.left = left;
            base.bottom = bottom;
        }
    }
    let Ok(mut node) = knobs.single_mut() else {
        return;
    };
    let max = 29.0;
    let left = Val::Percent(max + controls.stick_value.x * max);
    let top = Val::Percent(max - controls.stick_value.y * max);
    // Only when the knob has moved: a changed node has the whole screen's
    // layout worked out again.
    if node.left != left || node.top != top {
        node.left = left;
        node.top = top;
    }
}

/// Lights the jump button up while it is held: the one in its own place,
/// and in a game of Bridge Wars the one beside the sword (`hud`).
fn update_jump_visual(
    controls: Res<TouchControls>,
    mut buttons: Query<&mut BackgroundColor, With<JumpButtonVisual>>,
) {
    let held = controls.jump_id.is_some();
    let colours = ui::ui().colours.hud;
    for mut color in &mut buttons {
        color.set_if_neq(BackgroundColor(if held {
            colours.button_held
        } else {
            colours.button
        }));
    }
}

/// Puts the stick and the jump button away while the camera is on someone
/// you talk to (`talk`): what they say is along the bottom of the screen.
/// And the jump button alone in a game of Bridge Wars, where the sword
/// stands in its place (`hud::Layout::Arena`), and as there in Bridge Race
/// and Last Stand; and in Knock Off, whose bar has its own in the same
/// place (`knock_off::screen`), faint while there is no hopping.
fn hide_touch_hud(
    close_up: Res<CloseUp>,
    layout: Res<hud::Layout>,
    mut huds: Query<(&mut Visibility, Has<JumpButtonVisual>), With<TouchHud>>,
) {
    let own_jump = matches!(*layout, hud::Layout::Town | hud::Layout::BlendIn);
    for (mut visibility, jump) in &mut huds {
        let hidden = close_up.on.is_some() || (jump && !own_jump);
        visibility.set_if_neq(if hidden { Visibility::Hidden } else { Visibility::Inherited });
    }
}

fn wading(pos: Vec3) -> bool {
    pos.y < WATER_Y + 0.25
}

/// What the feet come to rest on at `pos`: the highest ground on the island,
/// or on the car, within a step of them, or, with none, the sea bed the
/// player wades on; and which it is.
///
/// The ground under the middle of the body, unless the ground under its
/// legs, round that, is higher by more than a slope makes it ([`EDGE_RISE`]):
/// then it is standing on an edge, its middle out past it, and the edge holds
/// it up. Until 2026-10-08 only the middle counted. A body that came down
/// with its legs on an edge and its middle just past it went on down past it,
/// half into it, and once the edge was over its knees, was shoved out
/// sideways and dropped (Hajun: it "glitch steps").
fn support(ground: &Ground, pos: Vec3, elapsed: f32) -> (f32, Underfoot) {
    // Over the void there is no sea bed: a body off the land falls for
    // good, until it is dead and put back (`lobby::respawn_the_fallen`).
    let sea = if ground.bottomless {
        f32::NEG_INFINITY
    } else {
        water_rest_y(elapsed)
    };
    let reach = pos.y + LAND_STEP_UP;
    // Under the roof of a shop's stand, nothing higher than a step over
    // the stand's own ground: not its counter, which a body lifted to
    // within a step of was stood on, with no way off (`market::Roof`).
    // Whether the middle of the body is under the roof or only the leg
    // that would be stood on.
    let sheltered = ground.sheltered(pos);
    let under = |at: Vec2| {
        let reach = match sheltered.or_else(|| ground.sheltered(Vec3::new(at.x, pos.y, at.y))) {
            Some(foot) => reach.min(foot + LAND_STEP_UP),
            None => reach,
        };
        match ground.floor(at, reach) {
            Some((height, on)) if height > sea => (height, on),
            _ => (sea, Underfoot::Island),
        }
    };
    let middle = under(pos.xz());
    // Standing on it, as nearly everyone nearly always is, that is all there
    // is to it: only a body off it, in the air or out over an edge, looks
    // under its legs. Beside the fountain's tower that is eight more looks
    // through its thousands of triangles.
    if pos.y <= middle.0 {
        return middle;
    }
    let legs = UNDER_THE_LEGS
        .iter()
        .map(|&round| under(pos.xz() + round))
        .fold(middle, |highest, next| if next.0 > highest.0 { next } else { highest });
    if legs.0 > middle.0 + EDGE_RISE { legs } else { middle }
}

/// Something that moves on an island and is stood on and bumped into as the
/// island is: the car (`car`). Its shape, in its own space, where it stands
/// this frame and where it stood the frame before.
#[derive(Clone, Copy)]
pub(crate) struct Deck<'a> {
    car: Entity,
    shape: &'a Island,
    now: car::Place,
    then: car::Place,
    /// How far from its own middle any of it reaches, across the ground.
    reach: f32,
}

impl Deck<'_> {
    /// Whether any of it is within `margin` of `at`, across the ground: most
    /// of the town never asks it anything.
    fn near(&self, at: Vec2, margin: f32) -> bool {
        at.distance_squared(self.now.at.xz()) <= (self.reach + margin).powi(2)
    }

    /// Where `at`, across the ground, is in its own space. It only ever turns
    /// about the upright, so a line straight up is one in its space too.
    fn local(&self, at: Vec2) -> Vec2 {
        self.now.inward(Vec3::new(at.x, self.now.at.y, at.y)).xz()
    }

    /// The highest of it at `at` no higher than `reach`.
    fn floor(&self, at: Vec2, reach: f32) -> Option<f32> {
        let low = self.now.at.y;
        if !self.near(at, 0.0) {
            return None;
        }
        self.shape.floor(self.local(at), reach - low).map(|height| height + low)
    }

    /// The lowest underside of it over `at` higher than `above`.
    fn ceiling(&self, at: Vec2, above: f32) -> Option<f32> {
        let low = self.now.at.y;
        if !self.near(at, 0.0) {
            return None;
        }
        self.shape.ceiling(self.local(at), above - low).map(|height| height + low)
    }

    /// Moves `transform` as it moved since the frame before: along with it,
    /// and turned as it turned.
    fn carry(&self, transform: &mut Transform) {
        let turned = (self.now.turn * self.then.turn.inverse()).normalize();
        transform.translation = self.now.at + turned * (transform.translation - self.then.at);
        transform.rotation = (turned * transform.rotation).normalize();
    }
}

/// What a body moves over: its island, and whatever moves on it.
#[derive(Clone, Copy)]
pub(crate) struct Ground<'a> {
    island: &'a Island,
    decks: &'a [Deck<'a>],
    /// Nothing under the island but the void (`island::bottomless`): off
    /// it a body falls, rather than coming down in the sea.
    bottomless: bool,
    /// The roofs of the island's shops' stands, under which a body keeps
    /// to the ground (`market::Roof`, since 2026-12-14): none where a
    /// body only looks about, as the camera does.
    roofs: &'a [market::Roof],
}

/// What a body stands on: its island, or one of the decks on it, by where it
/// comes in [`Ground::decks`].
#[derive(Clone, Copy, PartialEq, Debug)]
enum Underfoot {
    Island,
    Deck(usize),
}

impl<'a> Ground<'a> {
    /// The island alone, with nothing moving on it.
    #[cfg(test)]
    fn bare(island: &'a Island) -> Self {
        Self {
            island,
            decks: &[],
            bottomless: false,
            roofs: &[],
        }
    }

    /// The ground of the stand whose roof the middle of a body with its
    /// feet at `at` is under, if it is under one (`market::Roof::over`).
    fn sheltered(&self, at: Vec3) -> Option<f32> {
        self.roofs.iter().find(|roof| roof.over(at)).map(|roof| roof.foot)
    }

    /// The highest ground at `at` no higher than `reach`, and what it is.
    fn floor(&self, at: Vec2, reach: f32) -> Option<(f32, Underfoot)> {
        let mut highest = self.island.floor(at, reach).map(|height| (height, Underfoot::Island));
        for (index, deck) in self.decks.iter().enumerate() {
            if let Some(height) = deck.floor(at, reach)
                && highest.is_none_or(|(high, _)| height > high)
            {
                highest = Some((height, Underfoot::Deck(index)));
            }
        }
        highest
    }

    /// The lowest underside over `at` higher than `above`.
    fn ceiling(&self, at: Vec2, above: f32) -> Option<f32> {
        self.decks
            .iter()
            .filter_map(|deck| deck.ceiling(at, above))
            .chain(self.island.ceiling(at, above))
            .reduce(f32::min)
    }

    /// How far a ball of `radius` gets from `from` toward `to` before it
    /// touches anything, or `None` if it gets all the way.
    fn sweep(&self, from: Vec3, to: Vec3, radius: f32) -> Option<f32> {
        self.decks
            .iter()
            .filter(|deck| deck.near(from.xz(), radius) || deck.near(to.xz(), radius))
            .filter_map(|deck| deck.shape.sweep(deck.now.inward(from), deck.now.inward(to), radius))
            .chain(self.island.sweep(from, to, radius))
            .reduce(f32::min)
    }
}

/// The cars, as bodies meet them: something to stand on that moves.
type Decks<'w, 's> = Query<'w, 's, (Entity, &'static Venue, &'static car::Hull, &'static car::Driven)>;

/// The decks among `cars` that are on `venue`.
fn decks_on<'a>(cars: &'a Decks, venue: Venue) -> Vec<Deck<'a>> {
    cars.iter()
        .filter(|(_, on, ..)| **on == venue)
        .map(|(car, _, hull, driven)| Deck {
            car,
            shape: &hull.shape,
            now: driven.now,
            then: driven.then,
            reach: hull.reach,
        })
        .collect()
}

/// The dry ground a body at `pos` would stand on — the highest within a step
/// of its feet — or `None` over open sea.
fn dry_ground(island: &Island, pos: Vec3) -> Option<f32> {
    island
        .floor(pos.xz(), pos.y + LAND_STEP_UP)
        .filter(|&ground| ground > WATER_Y)
}

/// Whether a body that cannot jump, walked from `from` to `to`, would be
/// stranded there: off dry land into the sea, or down off something higher
/// than it could step back up, like the fountain's rim into its basin.
fn strands(island: &Island, from: Vec3, to: Vec3) -> bool {
    let Some(here) = dry_ground(island, from) else {
        return false;
    };
    dry_ground(island, to).is_none_or(|there| here - there > LAND_STEP_UP)
}

/// The lowest underside over a body standing at `at` that is higher than its
/// head, at `head`: over every square of the lattice its walls are tested on
/// (`Island::walls`), so that no ceiling it stops short of can still reach
/// into it at the side.
fn headroom(ground: &Ground, at: Vec2, head: f32) -> Option<f32> {
    let reach = PLAYER_RADIUS + island::LATTICE * 0.5;
    [-reach, 0.0, reach]
        .into_iter()
        .flat_map(|x| [-reach, 0.0, reach].map(|z| at + Vec2::new(x, z)))
        .filter_map(|spot| ground.ceiling(spot, head - HEAD_CLEARANCE))
        .reduce(f32::min)
}

fn water_rest_y(elapsed: f32) -> f32 {
    WATER_Y - WATER_WADE + (elapsed * WATER_BOB_SPEED).sin() * WATER_BOB_AMP
}

fn y_overlap(a0: f32, a1: f32, b0: f32, b1: f32) -> bool {
    a0 < b1 && a1 > b0
}

fn aabb_world(center: Vec3, half: Vec3) -> (Vec3, Vec3) {
    (center - half, center + half)
}

fn standing_on_aabb(pos: Vec3, min: Vec3, max: Vec3) -> bool {
    pos.x >= min.x
        && pos.x <= max.x
        && pos.z >= min.z
        && pos.z <= max.z
        && pos.y >= max.y - LAND_STEP_UP
}

fn resolve_circle_aabb(pos: &mut Vec3, radius: f32, min: Vec3, max: Vec3) {
    let closest_x = pos.x.clamp(min.x, max.x);
    let closest_z = pos.z.clamp(min.z, max.z);
    let dx = pos.x - closest_x;
    let dz = pos.z - closest_z;
    let d2 = dx * dx + dz * dz;
    if d2 > 1e-8 {
        let d = d2.sqrt();
        if d < radius {
            let scale = (radius - d) / d;
            pos.x += dx * scale;
            pos.z += dz * scale;
        }
        return;
    }
    let left = pos.x - min.x;
    let right = max.x - pos.x;
    let back = pos.z - min.z;
    let fwd = max.z - pos.z;
    let nearest = left.min(right).min(back).min(fwd);
    if nearest == left {
        pos.x = min.x - radius;
    } else if nearest == right {
        pos.x = max.x + radius;
    } else if nearest == back {
        pos.z = min.z - radius;
    } else {
        pos.z = max.z + radius;
    }
}

fn resolve_cylinders(pos: &mut Vec3, radius: f32, height: f32, other: Vec3, other_radius: f32, other_height: f32) {
    if !y_overlap(pos.y, pos.y + height, other.y, other.y + other_height) {
        return;
    }
    let dx = pos.x - other.x;
    let dz = pos.z - other.z;
    let min_dist = radius + other_radius;
    let d2 = dx * dx + dz * dz;
    if d2 >= min_dist * min_dist {
        return;
    }
    if d2 <= 1e-8 {
        pos.x += min_dist;
        return;
    }
    let d = d2.sqrt();
    let scale = (min_dist - d) / d;
    pos.x += dx * scale;
    pos.z += dz * scale;
}

/// How far over the lowest corner of a shop's stand, its posts' feet, the
/// ground it stands on may be, in metres: the posts go a centimetre into
/// the islands' top, and the lowest thing of a stand to step on is 0.12 m
/// up.
const UNDER_A_STAND: f32 = 0.05;

fn resolve_player_solids(pos: &mut Vec3, solids: &[(Vec3, Collider)], ground: &Ground) {
    for &(center, collider) in solids {
        match collider.shape {
            ColliderShape::Aabb { half_extents } => {
                let (min, max) = aabb_world(center, half_extents);
                if standing_on_aabb(*pos, min, max) {
                    continue;
                }
                if !y_overlap(pos.y, pos.y + PLAYER_HEIGHT, min.y, max.y) {
                    continue;
                }
                resolve_circle_aabb(pos, PLAYER_RADIUS, min, max);
            }
            ColliderShape::Cylinder { radius, height } => {
                resolve_cylinders(pos, PLAYER_RADIUS, PLAYER_HEIGHT, center, radius, height);
            }
        }
    }
    // Whatever on the island stands higher than a step above the feet: the
    // shore, seen from the water, and fences and trunks from anywhere. Up to
    // the hips only the legs meet it, and from there up the body and arms
    // too: standing on the fountain's middle bowl, the top bowl is at the
    // thighs, clear of the legs, where the whole width of the body would have
    // been shoved off it. The hips are rounded off, half way between the two,
    // so that a body coming down just past an edge is eased off it rather
    // than shoved all at once as the edge reaches its waist.
    //
    // The legs from a step over `low`, which is the feet: but under the roof
    // of a shop's stand the ground there, however high the feet are over it,
    // so that a body come in through the air, knocked in or at the end of a
    // jump, or stood on the foot of one of the stand's posts, is stopped at
    // the counter and the rails as one walking in is, and not carried over
    // them with its legs higher than their tops (`market::Roof`).
    let shape = |feet: f32, low: f32| {
        [
            (LEG_RADIUS, low + LAND_STEP_UP, feet + HIP_HEIGHT),
            ((LEG_RADIUS + PLAYER_RADIUS) * 0.5, feet + HIP_HEIGHT, feet + WAIST_HEIGHT),
            (PLAYER_RADIUS, feet + WAIST_HEIGHT, feet + PLAYER_HEIGHT),
        ]
    };
    let low = match ground.sheltered(*pos) {
        Some(foot) => ground.island.floor(pos.xz(), foot + UNDER_A_STAND).unwrap_or(foot).min(pos.y),
        None => pos.y,
    };
    let body = shape(pos.y, low);
    resolve_walls(pos, ground.island, &body);
    // And the car, the same, in its own space, where its sides are square to
    // the lattice they are tested on. Moving into a body, it shoves the body
    // out of its way.
    for deck in ground.decks {
        if !deck.near(pos.xz(), PLAYER_RADIUS + island::LATTICE) {
            continue;
        }
        let mut local = deck.now.inward(*pos);
        let was = local;
        let body = shape(local.y, local.y);
        resolve_walls(&mut local, deck.shape, &body);
        if local != was {
            *pos = deck.now.outward(local);
        }
    }
    pos.x = pos.x.clamp(-OCEAN_LIMIT, OCEAN_LIMIT);
    pos.z = pos.z.clamp(-OCEAN_LIMIT, OCEAN_LIMIT);
}

/// How high over its feet the middle of a body walking on a car is, which
/// is swept through the car's walls as wide as the body (`keep_off_deck_walls`):
/// its body from the waist to the head.
const SWEPT_AT: f32 = (WAIST_HEIGHT + PLAYER_HEIGHT) * 0.5;
/// How far short of a wall a body swept into it stops, in metres.
const SWEPT_SHORT: f32 = 0.001;

/// Keeps a body walking from `from` to `pos` from going through the walls of
/// any car on the island, however thin. The lattice walls are tested on
/// (`resolve_walls`) has a square every 0.25 m, and the bus's walls are a
/// centimetre thick: a body walked out of the bus through its side, and in
/// the same way (Hajun, 2026-10-24). So the middle of the body, as wide as
/// it is, is swept from where it was to where it is going against every
/// triangle of each car near it, in the car's own space, and what it meets
/// it slides along (`slide_past`). Only the body's own walking is swept: a
/// car driving into someone standing still is no more than it was.
fn keep_off_deck_walls(from: Vec3, pos: &mut Vec3, ground: &Ground) {
    for deck in ground.decks {
        if !deck.near(pos.xz(), PLAYER_RADIUS + island::LATTICE) {
            continue;
        }
        let (start, end) = (deck.now.inward(from), deck.now.inward(*pos));
        let reached = slide_past(deck.shape, start, end);
        if reached != end {
            *pos = deck.now.outward(reached);
        }
    }
}

/// How far a body walking from `start` to `end`, at its feet, gets without
/// the middle of it, as wide as it is, going into anything of `shape`:
/// straight there, or failing that along each of the shape's two ways across
/// the ground in turn, so that it slides along a wall square to one of them,
/// as the bus's sides, front and back are, rather than stopping dead at it.
fn slide_past(shape: &Island, start: Vec3, end: Vec3) -> Vec3 {
    let middle = Vec3::Y * SWEPT_AT;
    let reach = |from: Vec3, to: Vec3| -> Vec3 {
        let length = from.distance(to);
        if length < 1e-6 {
            return to;
        }
        match shape.sweep(from + middle, to + middle, PLAYER_RADIUS) {
            None => to,
            Some(met) => from.lerp(to, (met - SWEPT_SHORT).max(0.0) / length),
        }
    };
    let straight = reach(start, end);
    if straight == end {
        return end;
    }
    let across = reach(start, Vec3::new(end.x, end.y, start.z));
    reach(across, Vec3::new(across.x, end.y, end.z))
}

/// Keeps a body at `pos`, of `shape` (`Island::walls_round`), out of
/// whatever on `island` stands higher than a step over its feet.
fn resolve_walls(pos: &mut Vec3, island: &Island, shape: &[(f32, f32, f32)]) {
    for (min, max, radius) in island.walls_round(pos.xz(), shape) {
        let (min, max) = (Vec3::new(min.x, 0.0, min.y), Vec3::new(max.x, 0.0, max.y));
        resolve_circle_aabb(pos, radius, min, max);
    }
}

/// A limb's turn `swing` of the way through a stride, `weight` of a walk,
/// in its body's space: forward is a turn about the body's side to side
/// axis, x, on top of how the limb stands, turned `stance` from the model's
/// rest about the body's front to back axis, z ([`stood`],
/// [`WalkBone::stance`]). The left arm swings against the left leg, as arms
/// do, and a knee bends back, the foot coming up behind as the leg goes
/// back.
fn walk_offset(kind: WalkBoneKind, swing: f32, weight: f32, stance: f32) -> Quat {
    let forward = |angle: f32| Quat::from_axis_angle(Vec3::X, angle) * stood(stance);
    match kind {
        WalkBoneKind::ThighL => forward(swing * WALK_THIGH * weight),
        WalkBoneKind::ThighR => forward(-swing * WALK_THIGH * weight),
        WalkBoneKind::ShinL => forward(swing.min(0.0) * WALK_SHIN * weight),
        WalkBoneKind::ShinR => forward(-swing.max(0.0) * WALK_SHIN * weight),
        WalkBoneKind::ArmL => forward(-swing * WALK_ARM * weight),
        WalkBoneKind::ArmR => forward(swing * WALK_ARM * weight),
    }
}

/// A limb stood as it should from the model's rest, in its body's space:
/// turned `stance` about the body's front to back axis
/// ([`stance_from_rest`]).
fn stood(stance: f32) -> Quat {
    Quat::from_axis_angle(Vec3::Z, stance)
}

/// How far a limb is turned about the body's front to back axis from how it
/// lies at rest (`frame`, the bone along its own y) to stand as it should:
/// an arm down, to hang [`ARM_HANG_BELOW`] under level, a thigh in, to stand
/// [`LEG_SPLAY`] out from straight down; the left, on the body's -x side,
/// turned one way and the right the other, and never up or out, however
/// the model rests them. 0 for a shin, which goes with its thigh.
fn stance_from_rest(kind: WalkBoneKind, frame: Quat) -> f32 {
    let (side, arm) = match kind {
        WalkBoneKind::ArmL => (1.0, true),
        WalkBoneKind::ArmR => (-1.0, true),
        WalkBoneKind::ThighL => (1.0, false),
        WalkBoneKind::ThighR => (-1.0, false),
        WalkBoneKind::ShinL | WalkBoneKind::ShinR => return 0.0,
    };
    let along = frame * Vec3::Y;
    if arm {
        // How far under level the arm is, seen from the front.
        let below = (-along.y).atan2(along.x.abs());
        side * (ARM_HANG_BELOW - below).max(0.0)
    } else {
        // How far out from straight down the leg is, seen from the front.
        let out = (-side * along.x).atan2(-along.y);
        side * (out - LEG_SPLAY).max(0.0)
    }
}

/// Where a punching arm is, `reach` of the way out, 0 to 1, in place of its
/// walk: hung as the walk hangs it, by `stance`, and swung straight out in
/// front of you about the shoulder, the whole way at full reach. Forward is
/// one turn for both arms in the body's space (the walk swings the right
/// one the other way only to swing it against the left).
fn punch_offset(kind: WalkBoneKind, stance: f32, reach: f32) -> Option<Quat> {
    if !matches!(kind, WalkBoneKind::ArmL | WalkBoneKind::ArmR) {
        return None;
    }
    Some(Quat::from_axis_angle(Vec3::X, PUNCH_REACH * reach) * stood(stance))
}

/// Where a limb of a body coming down and landing is ([`Landing`]), in
/// place of its walk: a thigh turned forward and its shin bent back under
/// it by twice as much, as deep as the squat is; an arm turned up from
/// where it hangs, out at its side, as far up as the arms are.
fn landing_offset(kind: WalkBoneKind, stance: f32, landing: &Landing) -> Quat {
    let bend = SQUAT_BEND * landing.squat;
    let up = ARMS_UP * landing.arms;
    match kind {
        WalkBoneKind::ThighL | WalkBoneKind::ThighR => Quat::from_axis_angle(Vec3::X, bend) * stood(stance),
        WalkBoneKind::ShinL | WalkBoneKind::ShinR => Quat::from_axis_angle(Vec3::X, -2.0 * bend) * stood(stance),
        // The left arm hangs by a turn one way about the body's front to
        // back axis and the right by a turn the other ([`stance_from_rest`]).
        WalkBoneKind::ArmL => stood(stance - up),
        WalkBoneKind::ArmR => stood(stance + up),
    }
}

/// Where a limb of a body lying flat is, run over by a bus ([`Squashed`]),
/// in place of its walk: an arm turned up from where it hangs, out at its
/// side and on toward its head, a thigh turned out from under the body,
/// and a shin straight on from its thigh: the five points of a starfish,
/// with its head ([`FLAT_ARMS`], [`FLAT_LEGS`]).
fn squash_offset(kind: WalkBoneKind, stance: f32) -> Quat {
    match kind {
        // (The left of each hangs, or stands, by a turn one way about the
        // body's front to back axis and the right by a turn the other,
        // [`stance_from_rest`].)
        WalkBoneKind::ArmL => stood(stance - FLAT_ARMS),
        WalkBoneKind::ArmR => stood(stance + FLAT_ARMS),
        WalkBoneKind::ThighL => stood(stance - FLAT_LEGS),
        WalkBoneKind::ThighR => stood(stance + FLAT_LEGS),
        WalkBoneKind::ShinL | WalkBoneKind::ShinR => stood(stance),
    }
}

/// How far out from where they hang a sleeper's arms lie, in radians
/// (`roundtown_net::bridge_wars::Down::Asleep`, since 2026-12-13; mine).
const SLEEP_ARMS: f32 = 0.3;

/// Where a limb of a body asleep on its back is ([`Squashed`] asleep), in
/// place of its walk: its legs straight, its arms a little out from its
/// sides ([`SLEEP_ARMS`]).
fn sleep_offset(kind: WalkBoneKind, stance: f32) -> Quat {
    match kind {
        WalkBoneKind::ArmL => stood(stance - SLEEP_ARMS),
        WalkBoneKind::ArmR => stood(stance + SLEEP_ARMS),
        _ => stood(stance),
    }
}

/// Where an arm carrying a plank is ([`Carrying`]): held out in front, a
/// little under level, in place of its walk, as a punch is held at
/// [`CARRY_REACH`] of its reach.
fn carry_offset(kind: WalkBoneKind, stance: f32) -> Option<Quat> {
    punch_offset(kind, stance, CARRY_REACH / PUNCH_REACH)
}

/// Where a drinker's right arm is ([`Drinking`]), `lifted` of the way up,
/// 0 to 1, in place of its walk: turned from where it hangs, as this
/// model's does (`frame`, how the bone lies at rest, stood by `stance`),
/// to point at the mouth ([`DRINK_REACH`]).
fn drink_offset(kind: WalkBoneKind, frame: Quat, stance: f32, lifted: f32) -> Option<Quat> {
    if !matches!(kind, WalkBoneKind::ArmR) {
        return None;
    }
    let hung = stood(stance) * frame * Vec3::Y;
    let up = Quat::from_rotation_arc(hung.normalize_or(Vec3::NEG_Y), DRINK_REACH.normalize());
    Some(Quat::IDENTITY.slerp(up, lifted.clamp(0.0, 1.0)) * stood(stance))
}

/// How far a slash has got `age` seconds in: how far through its sweep, 0
/// to 1, in the time a punch goes out (the file's `melee.swing_out`), and
/// how far back to the ready it has come since, 0 to 1, in the time a
/// punch comes back (`melee.swing_back`).
fn slash_at(melee: &ui::Melee, age: f32) -> (f32, f32) {
    let swept = (age / melee.swing_out).clamp(0.0, 1.0);
    let back = ((age - melee.swing_out) / melee.swing_back).clamp(0.0, 1.0);
    (swept, back)
}

/// How far round the body's upright a slash has turned, `swept` of the way
/// through, 0 to 1: eased, so that it whips through the middle.
fn slash_yaw(swept: f32) -> f32 {
    let eased = swept * swept * (3.0 - 2.0 * swept);
    SLASH_FROM + (SLASH_TO - SLASH_FROM) * eased
}

/// Where the right arm of a body with a sword is, in place of its walk
/// and of a punch: at the ready, a little forward of hanging; or, in a
/// `slash` ([`slash_at`]), raised and swept across in front of it, and
/// then back to the ready.
fn sword_offset(kind: WalkBoneKind, stance: f32, slash: Option<(f32, f32)>) -> Option<Quat> {
    if !matches!(kind, WalkBoneKind::ArmR) {
        return None;
    }
    let ready = Quat::from_axis_angle(Vec3::X, SWORD_READY) * stood(stance);
    let Some((swept, back)) = slash else {
        return Some(ready);
    };
    let out = Quat::from_rotation_y(slash_yaw(swept)) * Quat::from_axis_angle(Vec3::X, SLASH_RAISE) * stood(stance);
    Some(out.slerp(ready, back))
}

/// Which way the blade of the sword in a body's right hand points, in the
/// body's space (`gear`): at the ready, out in front, a little up and out
/// to the right, where the camera over you sees all of it; in a `slash`,
/// level, the way the arm reaches as it sweeps ([`sword_offset`]), and
/// back to the ready after.
pub(crate) fn blade_way(slash: Option<(f32, f32)>) -> Vec3 {
    let ready = Vec3::new(0.14, 0.26, -1.0).normalize();
    let Some((swept, back)) = slash else {
        return ready;
    };
    let out = Quat::from_rotation_y(slash_yaw(swept)) * Vec3::NEG_Z;
    out.lerp(ready, back).normalize_or(ready)
}

/// Eased from 0 to 1: slowly away, quickly through the middle, slowly in.
fn eased(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// How far over level in front the blade of a sword held on its edge
/// points, `swept` of the way through a cut's sweep, 0 to 1: from up and
/// back over the shoulder down to under level, eased.
pub(crate) fn cut_angle(swept: f32) -> f32 {
    CHOP_FROM + (CHOP_TO - CHOP_FROM) * eased(swept)
}

/// How far over level in front the blade of a sword held on its edge
/// points, and how far over to the right the upright plane it lies in
/// leans: at the ready, as the sword is held (`guard`); or, in a `slash`
/// ([`slash_at`]), down through the plane of the cut ([`cut_angle`],
/// [`CHOP_LEAN`]), and then back to the ready.
pub(crate) fn chop_angle(guard: Guard, slash: Option<(f32, f32)>) -> (f32, f32) {
    let Some((swept, back)) = slash else {
        return (guard.over, guard.lean);
    };
    let (cut, back) = (cut_angle(swept), eased(back));
    (cut + (guard.over - cut) * back, CHOP_LEAN + (guard.lean - CHOP_LEAN) * back)
}

/// Which way the blade of a sword held on its edge points, and which way
/// its flat side faces, in the body's space (`gear`): the blade as far
/// over level as it is held, or as the cut has got ([`chop_angle`]), and
/// its flat square to the plane it lies in, so that in a cut its edge
/// leads.
pub(crate) fn chop_blade(guard: Guard, slash: Option<(f32, f32)>) -> (Vec3, Vec3) {
    let (angle, lean) = chop_angle(guard, slash);
    chop_blade_at(angle, lean)
}

/// The same, with the blade `angle` over level in front, in an upright
/// plane through the way the body faces leant `lean` over to the right.
pub(crate) fn chop_blade_at(angle: f32, lean: f32) -> (Vec3, Vec3) {
    let (lean_sin, lean_cos) = lean.sin_cos();
    // The plane: straight ahead, and up leant to the right.
    let up = Vec3::new(lean_sin, lean_cos, 0.0);
    let along = Vec3::NEG_Z * angle.cos() + up * angle.sin();
    (along, Vec3::NEG_Z.cross(up))
}

/// The same, in the plane of the cut: where a cut's blade is, `angle`
/// over level, for its trail (`gear`).
pub(crate) fn cut_blade_at(angle: f32) -> (Vec3, Vec3) {
    chop_blade_at(angle, CHOP_LEAN)
}

/// Where the right arm of a body with a sword held on its edge is, in
/// place of its walk and of a punch: at the ready, a little forward of
/// hanging, as the other way has it ([`sword_offset`]); or, in a `slash`,
/// raised over the shoulder and brought down in front and across, and
/// then back to the ready.
fn chop_offset(kind: WalkBoneKind, stance: f32, slash: Option<(f32, f32)>) -> Option<Quat> {
    if !matches!(kind, WalkBoneKind::ArmR) {
        return None;
    }
    let ready = Quat::from_axis_angle(Vec3::X, SWORD_READY) * stood(stance);
    let Some((swept, back)) = slash else {
        return Some(ready);
    };
    let cut = eased(swept);
    let raise = CHOP_ARM_FROM + (CHOP_ARM_TO - CHOP_ARM_FROM) * cut;
    let across = CHOP_ARM_OUT + (CHOP_ARM_IN - CHOP_ARM_OUT) * cut;
    let out = Quat::from_rotation_y(across) * Quat::from_axis_angle(Vec3::X, raise) * stood(stance);
    Some(out.slerp(ready, eased(back)))
}

/// Where the right arm of a body with a sword is, whichever way swords
/// are swung (`swing`, the file's `arena.sword_swing`).
fn armed_offset(swing: ui::SwordSwing, kind: WalkBoneKind, stance: f32, slash: Option<(f32, f32)>) -> Option<Quat> {
    match swing {
        ui::SwordSwing::Sweep => sword_offset(kind, stance, slash),
        ui::SwordSwing::Chop => chop_offset(kind, stance, slash),
    }
}

/// How far into its slash a body with a sword is, if it is in one
/// ([`slash_at`]), for whoever draws the sword (`gear`).
pub(crate) fn slashing(melee: &ui::Melee, punch: Option<&Punching>) -> Option<(f32, f32)> {
    punch.filter(|punch| punch.age < melee.swing()).map(|punch| slash_at(melee, punch.age))
}

/// The limb a node of a body's model is, by its name: the bones of
/// `playercharacter.glb`, a Rigify metarig's (Hajun's, 2026-11-01; until
/// then `limbperson.glb`'s own, `Bone.005.L.001` and the like). The limbs'
/// meshes hang off these: the thighs and shins, and the upper arms, which
/// take the forearms and hands round with them.
fn walk_bone_kind(name: &str) -> Option<WalkBoneKind> {
    Some(match name {
        "thigh.L" => WalkBoneKind::ThighL,
        "thigh.R" => WalkBoneKind::ThighR,
        "shin.L" => WalkBoneKind::ShinL,
        "shin.R" => WalkBoneKind::ShinR,
        "upper_arm.L" => WalkBoneKind::ArmL,
        "upper_arm.R" => WalkBoneKind::ArmR,
        _ => return None,
    })
}

fn bind_walk_bones(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    parts: Query<(Option<&Name>, &Transform)>,
    mut commands: Commands,
) {
    let bound = bind_limbs(ready.entity, &children, &parts, &mut commands);
    if bound < 6 {
        warn!("walk bones: bound {bound}/6 on player {:?}", ready.entity);
    }
}

/// Hands the limbs under `owner` to its [`WalkCycle`], which swings them as it
/// walks and, standing, hangs its arms at its sides. Each is bound with how
/// it lies at rest in the body's space, the turns of every node from the
/// body down to it (the model's half turn round among them,
/// `GltfConvertCoordinates`), so that it can be swung about the body's axes
/// whatever way its rig's go. Returns how many were found.
pub(crate) fn bind_limbs(
    owner: Entity,
    children: &Query<&Children>,
    parts: &Query<(Option<&Name>, &Transform)>,
    commands: &mut Commands,
) -> usize {
    let mut bound = 0;
    // (And where each joint of the limbs is, in the body's space as it
    // stands, for the water slides, on which they hang loose:
    // `slide::Joints`.)
    let mut joints = slide::Joints::default();
    let mut below: Vec<(Entity, Quat, Transform)> = vec![(owner, Quat::IDENTITY, Transform::IDENTITY)];
    while let Some((above, frame, place)) = below.pop() {
        let Ok(nodes) = children.get(above) else {
            continue;
        };
        for entity in nodes.iter() {
            let Ok((name, transform)) = parts.get(entity) else {
                continue;
            };
            let frame = frame * transform.rotation;
            let place = place.mul_transform(*transform);
            below.push((entity, frame, place));
            let Some(name) = name else {
                continue;
            };
            joints.note(name.as_str(), entity, place.translation, frame, transform.rotation);
            let Some(kind) = walk_bone_kind(name.as_str()) else {
                continue;
            };
            commands.entity(entity).insert(WalkBone {
                kind,
                rest_rotation: transform.rotation,
                frame,
                stance: stance_from_rest(kind, frame),
                owner,
            });
            bound += 1;
        }
    }
    joints.bind(owner, commands);
    bound
}

/// Moves `transform` `distance` along `world_dir`, across the ground, turning
/// it to face that way over `dt`; or to face `face`, if there is one, at
/// once: the body in the car faces the way the car does, reversing too, and
/// the car turns as smoothly as it steers.
fn apply_planar_move(transform: &mut Transform, world_dir: Vec3, distance: f32, dt: f32, face: Option<Vec3>) {
    let mut dir = world_dir;
    dir.y = 0.0;
    let Some(dir) = dir.try_normalize() else {
        return;
    };
    let facing = face.and_then(|face| face.with_y(0.0).try_normalize()).unwrap_or(dir);
    let target = Transform::from_translation(transform.translation)
        .looking_at(transform.translation + facing, Vec3::Y)
        .rotation;
    let angle = transform.rotation.angle_between(target);
    if face.is_some() || angle <= f32::EPSILON {
        transform.rotation = target;
    } else {
        let step = (TURN_SPEED * dt / angle).min(1.0);
        transform.rotation = transform.rotation.slerp(target, step);
    }
    transform.translation += dir * distance;
}

/// This device's stick or keys, as the [`Intent`] of its [`Player`].
fn read_player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    controls: Res<TouchControls>,
    dialog: Res<hud::DialogUp>,
    bridging: Res<bridge::Bridging>,
    mut ran_out: ResMut<bridge::RanOut>,
    (outfit, clock): (Res<arena::Outfit>, Res<arena::FightTime>),
    cameras: Query<&Transform, (With<ThirdPersonCamera>, Without<Player>)>,
    mut players: Query<
        (
            &Transform,
            &Venue,
            &mut Intent,
            &mut WalkCycle,
            Has<Dead>,
            Has<Drinking>,
            Has<Squashed>,
            Has<Frozen>,
            (Has<rest::Resting>, Has<passenger::Aboard>, Has<Snared>),
        ),
        With<Player>,
    >,
) {
    let Ok((transform, &venue, mut intent, mut walk, dead, drinking, squashed, frozen, (resting, aboard, snared))) = players.single_mut()
    else {
        return;
    };
    // A dialog is up: you stand and wait for it to be answered. Dead, you
    // stand where you died until you are put back (`arena`). Run over by a
    // bus, you lie where you are until you are up again. Held by a game
    // where you stand ([`Frozen`]), you stand.
    if dialog.0 || dead || squashed || frozen {
        *intent = Intent::default();
        walk.speed = 0.0;
        return;
    }
    // Sat or lying on something (`rest`), you stay there whatever the stick
    // says; the jump button alone is read, which gets you up. And so in a
    // car someone else drives (`passenger`), which it gets you out of.
    if resting || aboard {
        *intent = Intent {
            jump: keyboard.just_pressed(KeyCode::Space) || controls.jump_just_pressed,
            ..default()
        };
        walk.speed = 0.0;
        return;
    }
    // In a game of Bridge Wars everyone runs (`arena`), and in every game
    // played as it is, Bridge Race and Last Stand (`island::fights`, since
    // 2026-11-18); carrying a plank, at half the pace (`bridge`; Hajun,
    // 2026-11-09: "when bride mode is toggled, decrease player speed to
    // 1/2"), or as much of it as your team has quickened its building to
    // at the upgrade shop (since 2026-11-14: three quarters, all of it, and
    // a quarter over).
    let sprint = if island::fights(venue) { ui::ui().arena.run_speed / MOVE_SPEED } else { 1.0 };
    let sprint = if bridging.0 { sprint * roundtown_net::bridge_wars::build_pace(&outfit.team) } else { sprint };
    // The speed potion, while it lasts; and drinking any potion, at half
    // the pace (`utility`, `arena::Outfit`).
    let rules_fast = roundtown_net::bridge_wars::FAST;
    let sprint = if outfit.kit.fast(clock.0) { sprint * rules_fast } else { sprint };
    // And four fifths of it as a giant (since 2026-12-13, the Giant
    // Potion; Hajun: "ur speed is 0.8x").
    let sprint = sprint * roundtown_net::bridge_wars::black::giant::pace(outfit.kit.giant(clock.0));
    let sprint = if drinking { sprint * roundtown_net::bridge_wars::DRINK_SLOW } else { sprint };
    let slowed = wading(transform.translation);
    let cam_forward = cameras.single().map_or(Vec3::NEG_Z, camera_ahead);
    let cam_right = cam_forward.cross(Vec3::Y);

    let mut wish = Vec3::ZERO;
    let stick = controls.stick_value;
    if stick.length() >= STICK_DEADZONE {
        wish += cam_right * stick.x + cam_forward * stick.y;
    } else {
        if keyboard.pressed(KeyCode::KeyW) {
            wish += cam_forward;
        }
        if keyboard.pressed(KeyCode::KeyS) {
            wish -= cam_forward;
        }
        if keyboard.pressed(KeyCode::KeyA) {
            wish -= cam_right;
        }
        if keyboard.pressed(KeyCode::KeyD) {
            wish += cam_right;
        }
    }

    let speed_scale = if stick.length() >= STICK_DEADZONE {
        stick.length().clamp(0.0, 1.0)
    } else if wish.length_squared() > 0.0 {
        1.0
    } else {
        0.0
    };
    // Out of bridge, you were stopped where it ran out under you
    // (`bridge::lay`): you stand there, whatever the stick says, until it
    // has been let go, and walk again once it is pushed again (Hajun,
    // 2026-11-10: "the user need to let go of the screen and do the
    // joystick again to move").
    let speed_scale = if !ran_out.halted {
        speed_scale
    } else {
        if speed_scale == 0.0 {
            ran_out.halted = false;
        }
        0.0
    };
    // Your own legs follow the stick rather than where you end up, so they
    // answer the moment it moves. Everyone else's are read off how their body
    // moves (`lobby::walk_from_motion`).
    walk.speed = if speed_scale > 0.0 {
        if slowed {
            speed_scale * WATER_MOVE_SCALE
        } else {
            speed_scale * sprint
        }
    } else {
        0.0
    };
    intent.walk = wish.normalize_or_zero() * speed_scale;
    intent.sprint = sprint;
    intent.jump = keyboard.just_pressed(KeyCode::Space) || controls.jump_just_pressed;
    // The leap potion, while it lasts: five times as high.
    intent.leap = if outfit.kit.leaping(clock.0) { roundtown_net::bridge_wars::leap_speed() } else { 1.0 };
    // A walk's own speed, facing the way it goes: the car writes its own
    // over these every frame you drive (`drive::steer`, after this), and
    // nothing else does. Until 2026-11-07 they were left as the car last
    // wrote them, so out of it you walked at its last speed facing its last
    // way, or, out of a car standing still, not at all (Hajun: "if you
    // leave the car u glitch").
    intent.pace = None;
    intent.face = None;
    // Held by a trap (`snare`, since 2026-12-06; Hajun: "they can still
    // attack and rotate but not move"): you turn the way the stick says and
    // go nowhere, a walk of no pace at all ([`Motion::step`] turns a body
    // toward its walk before it moves it), your legs still, and do not
    // jump.
    if snared {
        intent.pace = Some(0.0);
        intent.jump = false;
        walk.speed = 0.0;
    }
}

/// Every body that moves under its own power, and what moving it needs.
type Bodies<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Transform,
        &'static Collider,
        &'static Venue,
        &'static Intent,
        &'static mut PlayerJump,
        &'static mut Riding,
        &'static mut Shove,
        Has<StaysAshore>,
        // Dead, or lying flat where a bus ran it over ([`Squashed`]), or
        // sat or lying on something (`rest::Resting`), or riding in a car
        // someone else drives (`passenger::Aboard`): neither moving nor in
        // anyone's way. Held where a game puts it ([`Frozen`]), not moved
        // here.
        (Has<Dead>, Has<Squashed>, Option<&'static Frozen>, Has<rest::Resting>, Has<passenger::Aboard>),
    ),
    // Carried through the air ([`Carried`]): not here at all.
    Without<Carried>,
>;

/// Walks, jumps and drops every body that moves under its own power — yours
/// and the AIs' alike — as its [`Intent`] asks, and keeps each one out of its
/// island, the trees on it and every other player there. Bodies on different
/// islands pass through each other: they are never in the same place.
///
/// A body riding the car is first carried along with it, as it moved since
/// the frame before, and then moves on it as it would on the ground: it rides
/// it for as long as it stands on it, or is in the air off it, and gets off
/// once it comes down on anything else (`car`).
pub(crate) fn move_bodies(
    time: Res<Time>,
    islands: Res<Islands>,
    shops: Option<Res<market::Shops>>,
    fixed: Query<(&Transform, &Collider, &Venue), Without<Intent>>,
    cars: Decks,
    mut bodies: Bodies,
) {
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let melee = ui::ui().melee;
    let fixed: Vec<(Vec3, Collider, Venue)> = fixed
        .iter()
        .map(|(solid, collider, venue)| (solid.translation, *collider, *venue))
        .collect();

    // The dead stand where they died, neither moving nor in anyone's way
    // (`arena`); and so does whoever lies flat where a bus ran them over. A
    // body a game puts where it is itself ([`Frozen`] `placed`) is not
    // moved, but stands in the way.
    let movers: Vec<(Entity, Venue)> = bodies
        .iter()
        .filter(|(.., (dead, flat, frozen, resting, aboard))| {
            !dead && !flat && !resting && !aboard && !frozen.is_some_and(|frozen| frozen.placed)
        })
        .map(|(entity, _, _, venue, ..)| (entity, *venue))
        .collect();
    for (mover, venue) in movers {
        // Until its island has loaded there is nothing to stand on, so the
        // body waits where it is instead of dropping into the sea.
        let Some(island) = islands.get(venue) else {
            continue;
        };
        let decks = decks_on(&cars, venue);
        // Everyone else here as they stand now, which for those already moved
        // this frame is where they have just got to, so no two end up inside
        // each other.
        let mut solids: Vec<(Vec3, Collider)> = fixed
            .iter()
            .filter(|(.., at)| *at == venue)
            .map(|&(center, collider, _)| (center, collider))
            .collect();
        solids.extend(
            bodies
                .iter()
                .filter(|(other, _, _, at, .., (dead, flat, _, resting, aboard))| {
                    *other != mover && **at == venue && !dead && !flat && !resting && !aboard
                })
                .map(|(_, other, collider, ..)| (other.translation, *collider)),
        );
        let Ok((_, mut body, _, _, intent, mut jump, mut riding, mut shove, stays_ashore, _)) = bodies.get_mut(mover)
        else {
            continue;
        };
        // Worked out on a copy and only written back if it has changed, so
        // that someone standing still is not taken for someone who moved,
        // which would have their whole skeleton placed again every frame.
        let mut transform = *body;
        let mut on = riding.0;
        if let Some(car) = on {
            match decks.iter().find(|deck| deck.car == car) {
                Some(deck) => deck.carry(&mut transform),
                None => on = None,
            }
        }
        let motion = Motion {
            ground: Ground {
                island,
                decks: &decks,
                bottomless: island::bottomless(venue),
                roofs: shops.as_deref().map_or(&[], |shops| shops.roofs(venue)),
            },
            solids: &solids,
            stays_ashore,
            dt,
            elapsed,
            melee,
        };
        match motion.step(&mut transform, &mut jump, &mut shove, intent) {
            Some(Underfoot::Deck(deck)) => on = Some(decks[deck].car),
            Some(Underfoot::Island) => on = None,
            None => {}
        }
        riding.set_if_neq(Riding(on));
        body.set_if_neq(transform);
    }
}

/// What one body's own motion over a frame depends on, besides the body.
struct Motion<'a> {
    /// The island, and the car on it.
    ground: Ground<'a>,
    /// Everyone and everything else on the island to bump into.
    solids: &'a [(Vec3, Collider)],
    stays_ashore: bool,
    dt: f32,
    /// The game's time, which the sea bobs by.
    elapsed: f32,
    /// How a knock dies away (`air_drag`, `ground_drag`).
    melee: ui::Melee,
}

impl Motion<'_> {
    /// Walks, jumps and drops `transform`, as `intent` asks, and carries it
    /// along by whatever `shove` a punch left it with, for one frame: and
    /// what it ends the frame standing on, if anything, or `None` in the
    /// air.
    fn step(
        &self,
        transform: &mut Transform,
        jump: &mut PlayerJump,
        shove: &mut Shove,
        intent: &Intent,
    ) -> Option<Underfoot> {
        let Motion {
            ground,
            solids,
            stays_ashore,
            dt,
            elapsed,
            melee,
        } = *self;
        let (support_y, _) = support(&ground, transform.translation, elapsed);
        let grounded = transform.translation.y <= support_y + WATER_JUMP_SLOP;
        let slowed = wading(transform.translation);

        let speed_scale = intent.walk.length().min(1.0);
        if speed_scale > 0.0 {
            let speed = match intent.pace {
                Some(pace) => pace,
                None if slowed => MOVE_SPEED * WATER_MOVE_SCALE,
                None => MOVE_SPEED * intent.sprint,
            };
            // A body driven keeps to where it could drive back out of, as an
            // AI keeps to where it could walk back: neither can jump.
            let ashore = stays_ashore || intent.pace.is_some();
            // In steps no longer than the lattice the island is tested on, so
            // that one slow frame cannot carry the player clean through a fence.
            let distance = speed * speed_scale * dt;
            let steps = (distance / island::LATTICE).ceil().max(1.0);
            for _ in 0..steps as u32 {
                let from = transform.translation;
                apply_planar_move(transform, intent.walk, distance / steps, dt / steps, intent.face);
                keep_off_deck_walls(from, &mut transform.translation, &ground);
                resolve_player_solids(&mut transform.translation, solids, &ground);
                if ashore && strands(ground.island, from, transform.translation) {
                    transform.translation = from;
                    break;
                }
            }
        }

        // Knocked by a punch, the body is carried along through the same
        // walls and bodies as a walk, without turning to face the way it
        // goes, and off any edge: nothing keeps an AI on its island from a
        // punch, which is what knocks one into the void. What carries it
        // dies away as Minecraft's does, by the tick, faster on the ground.
        if shove.across != Vec2::ZERO {
            let along = Vec3::new(shove.across.x, 0.0, shove.across.y) * dt;
            let steps = (along.length() / island::LATTICE).ceil().max(1.0);
            for _ in 0..steps as u32 {
                let from = transform.translation;
                transform.translation += along / steps;
                keep_off_deck_walls(from, &mut transform.translation, &ground);
                resolve_player_solids(&mut transform.translation, solids, &ground);
            }
            let drag = if grounded { melee.ground_drag } else { melee.air_drag };
            shove.across *= drag.powf(dt * 20.0);
            if shove.across.length_squared() < 0.01 {
                shove.across = Vec2::ZERO;
            }
        }
        shove.hurt = (shove.hurt - dt).max(0.0);

        if intent.jump {
            jump.buffer = JUMP_BUFFER;
        }
        if grounded {
            jump.coyote = JUMP_COYOTE;
        } else {
            jump.coyote = (jump.coyote - dt).max(0.0);
        }
        jump.buffer = (jump.buffer - dt).max(0.0);
        // Under the roof of a shop's stand a body keeps to the ground
        // (`market::Roof`; Hajun, 2026-12-14: "jumping while inside the
        // black marketstall or getting hit, it make u stuck there"): no
        // jump begins there, and what a blow would lift it by is gone.
        let sheltered = ground.sheltered(transform.translation).is_some();
        if sheltered {
            jump.velocity_y = jump.velocity_y.min(0.0);
        }
        if jump.buffer > 0.0 && jump.coyote > 0.0 && !sheltered {
            // Off again from within a hair of the ground, before the feet
            // have settled on it (a jump pressed on the way down, which is
            // every jump of someone hopping along): down all the same, and
            // a landing.
            if grounded {
                jump.touch_down();
            }
            jump.velocity_y = JUMP_SPEED * intent.leap;
            jump.buffer = 0.0;
            jump.coyote = 0.0;
        }

        let gravity = if jump.velocity_y > 0.0 {
            GRAVITY
        } else {
            FALL_GRAVITY
        };
        jump.velocity_y -= gravity * dt;
        let before = transform.translation.y;
        transform.translation.y += jump.velocity_y * dt;
        // Going up, the head stops at whatever is over it — a ceiling, the top
        // of a doorway — rather than going into it, where it would read as a
        // wall at the height of the head and shove the body out sideways.
        if jump.velocity_y > 0.0
            && let Some(ceiling) = headroom(&ground, transform.translation.xz(), before + PLAYER_HEIGHT)
            && transform.translation.y + PLAYER_HEIGHT > ceiling - HEAD_CLEARANCE
        {
            transform.translation.y = (ceiling - HEAD_CLEARANCE - PLAYER_HEIGHT).max(before);
            jump.velocity_y = 0.0;
        }

        // Looked for from the higher of this frame's two heights, so that one
        // long frame cannot drop the feet clean through the ground they started
        // on.
        let highest = transform.translation.with_y(before.max(transform.translation.y));
        let (support_y, under) = support(&ground, highest, elapsed);
        // Walking down the bridge, keep the feet on it rather than stepping off
        // into the air every frame and dropping back onto it a moment later.
        let downhill = grounded && transform.translation.y - support_y <= LAND_STEP_UP;
        let mut footing = None;
        if jump.velocity_y <= 0.0 && (transform.translation.y <= support_y || downhill) {
            transform.translation.y = support_y;
            jump.velocity_y = 0.0;
            footing = Some(under);
        }
        // Only once the feet have settled, so that the ground they are about to
        // land on does not first read as a wall at the height of their shins.
        resolve_player_solids(&mut transform.translation, solids, &ground);
        // On the ground, or how long off it.
        match footing {
            Some(_) => jump.touch_down(),
            None => jump.aloft += dt,
        }
        footing
    }
}

/// Starts a punch each time the fist button is pressed, or F on desktop,
/// unless a dialog is up: the next arm, from the start, whatever the last
/// was doing. In the car the fist is the reverse (`drive`), and there is no
/// punch.
///
/// No oftener than seven a second (since 2026-12-14, [`SwingPace`]): a
/// press that comes sooner than that after the last punch waits, one at
/// most, and is thrown in the first frame it may be, with nothing pressed
/// then; and is forgotten if no punch can be thrown by then.
///
/// And lands it (since 2026-11-07, Hajun: "deals 'knockback' ... if done
/// while both facing the other player/ai and pressed when within range"):
/// on the nearest body with any of itself in the range the file's `melee`
/// draws round you (`range::Sector`: from `near` to `reach` in front of
/// you, `width` across where it begins, opening out by `cone`), and no
/// higher or lower than a body's height (Minecraft 1.8.9's three blocks
/// from the eyes to the hitbox, with the crosshair on it), at the moment
/// of the press, as Minecraft lands a click. An AI, or anyone this device
/// moves, is knocked back on the spot ([`Shove::knock`]); someone online
/// is told through the server ([`Hit`], `net::relay_hits`), and their own
/// device knocks them. Hit on the move, they go further, as from a
/// sprinting hit.
#[allow(clippy::too_many_arguments)]
fn start_punch(
    mut pressed: MessageReader<PunchPressed>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut pace: ResMut<SwingPace>,
    dialog: Res<hud::DialogUp>,
    driving: Res<drive::Driving>,
    bridging: Res<bridge::Bridging>,
    me: Query<
        (
            Entity,
            &Transform,
            &Venue,
            &Intent,
            Has<Dead>,
            Option<&Team>,
            Has<Drinking>,
            (Has<Squashed>, Has<Frozen>, Has<rest::Resting>, Option<&arena::Wears>),
        ),
        With<Player>,
    >,
    others: Query<
        (Entity, &Transform, &Venue, Option<&Team>),
        (With<WalkCycle>, Without<Player>, Without<Dead>, Without<ForShow>),
    >,
    mut shoves: Query<(&mut Shove, &mut PlayerJump), Without<Player>>,
    mut hits: MessageWriter<Hit>,
    mut landed: MessageWriter<Landed>,
    mut swung: MessageWriter<Swung>,
    mut commands: Commands,
) {
    let asked = pressed.read().count() > 0 || keyboard.just_pressed(KeyCode::KeyF);
    if !asked && !pace.0.waits() {
        return;
    }
    // Carrying a plank, your hands are full: no punch (`bridge`; Hajun,
    // 2026-11-09: "dont allow punching").
    if dialog.0 || driving.in_a_car() || bridging.0 {
        pace.0.let_go();
        return;
    }
    let Ok((you, body, &venue, intent, dead, team, drinking, (squashed, frozen, resting, wears))) = me.single() else {
        pace.0.let_go();
        return;
    };
    // Nor with a potion at your mouth (`utility`), nor flat on the road
    // under a bus's wheels (`arena::squash`), nor held where you stand by
    // a game ([`Frozen`]), nor sat or lying on something (`rest`).
    if dead || drinking || squashed || frozen || resting {
        pace.0.let_go();
        return;
    }
    // Nor sooner than a seventh of a second after the last: the press
    // waits for it.
    if !pace.0.frame(time.elapsed_secs_f64(), asked) {
        return;
    }
    commands.entity(you).insert(Punching::next());
    // Heard as it is thrown, in the frame of the press: a sword's swing
    // with one in your hand (`arena::Wears`), a punch with a bare fist.
    sound::effects::play(sound::effects::swing(wears.is_some_and(|wears| wears.sword > 0)));
    let melee = ui::ui().melee;
    let at = body.translation.xz();
    let facing = body.forward().xz().normalize_or(Vec2::NEG_Y);
    debug!("punch thrown from {at}, facing {facing}");
    let running = intent.walk.length() >= 0.5;
    swung.write(Swung {
        at,
        feet: body.translation.y,
        facing,
        running,
    });
    // Never on a teammate (`Team`, in Bridge Wars): the punch passes them
    // by, and lands on whoever is behind them.
    let Some((victim, there)) = punch_lands(
        &melee,
        at,
        body.translation.y,
        facing,
        others
            .iter()
            .filter(|(_, _, on, theirs)| **on == venue && !(team.is_some() && *theirs == team))
            .map(|(other, transform, ..)| (other, transform.translation)),
    ) else {
        return;
    };
    match shoves.get_mut(victim) {
        Ok((mut shove, mut jump)) => {
            // A giant's punch knocks twice as far (since 2026-12-13, the
            // Giant Potion; Hajun: "your punches knock 2x as far").
            let giant = wears.is_some_and(|wears| wears.giant);
            let times = roundtown_net::bridge_wars::black::giant::knock_given(giant, roundtown_net::chat::Weapon::Fists);
            let took = shove.knock_by(&mut jump, at, there, running, times, 1.0);
            debug!("punch landed on {victim}, {:.2} m off{}", at.distance(there), if took { "" } else { ", still reeling" });
            if took {
                landed.write(Landed { by: you, victim });
            }
        }
        Err(_) => {
            debug!("punch landed on {victim} online, {:.2} m off", at.distance(there));
            hits.write(Hit { victim, running });
        }
    }
}

/// Whom a punch thrown from `at`, `feet` up, facing `facing`, lands on,
/// of the `bodies` there, each by where its feet are: the nearest with any
/// of itself in the range the file's `melee` draws round the puncher
/// (`range::Sector::holds`, a body being `PLAYER_RADIUS` across), no
/// further up or down than a body's height; and where it stands.
fn punch_lands(
    melee: &ui::Melee,
    at: Vec2,
    feet: f32,
    facing: Vec2,
    bodies: impl Iterator<Item = (Entity, Vec3)>,
) -> Option<(Entity, Vec2)> {
    let sector = range::Sector::of(melee);
    bodies
        .filter_map(|(body, there)| {
            let off = there.xz() - at;
            if (there.y - feet).abs() > PLAYER_HEIGHT || !sector.holds(facing, off, PLAYER_RADIUS) {
                return None;
            }
            Some((off.length(), body, there.xz()))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, body, there)| (body, there))
}

pub(crate) fn animate_walk(
    time: Res<Time>,
    mut walks: Query<(
        Entity,
        &mut WalkCycle,
        Option<&mut Punching>,
        Has<Carrying>,
        Option<&Drinking>,
        Option<&arena::Wears>,
        Option<&Landing>,
        Option<&Squashed>,
        Option<&rest::Resting>,
        Option<&slide::Lying>,
    )>,
    mut bones: Query<(&WalkBone, &mut Transform)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let file = ui::ui();
    let (melee, sword_swing) = (file.melee, file.arena.sword_swing);
    let swing = melee.swing();
    for (body, mut walk, punch, ..) in &mut walks {
        let target = if walk.speed > 0.04 { 1.0 } else { 0.0 };
        walk.weight = walk.weight.lerp(target, (dt * WALK_BLEND).min(1.0));
        if walk.weight < 0.01 {
            walk.weight = 0.0;
        } else {
            walk.phase += dt * WALK_STRIDE_FREQ * walk.speed.max(0.35);
        }
        if let Some(mut punch) = punch {
            punch.age += dt;
            if punch.age >= swing {
                commands.entity(body).remove::<Punching>();
            }
        }
    }
    // (Your own steps are heard as your legs come to their furthest, by the
    // stride as it is now: `sound::effects::hear_your_steps`, after this.)
    for (bone, mut transform) in &mut bones {
        let Ok((_, walk, punch, carrying, drinking, wears, landing, squashed, resting, sliding)) = walks.get(bone.owner) else {
            continue;
        };
        // Flat on the road where a bus ran it over, every limb is spread
        // (`arena::squash`); asleep, they lie at rest (since 2026-12-13).
        if let Some(squashed) = squashed {
            let offset = match squashed.kind {
                roundtown_net::bridge_wars::Down::Asleep => sleep_offset(bone.kind, bone.stance),
                _ => squash_offset(bone.kind, bone.stance),
            };
            let rotation = bone.turned(offset);
            if transform.rotation != rotation {
                transform.rotation = rotation;
            }
            continue;
        }
        // Coming down out of the sky as the app opens, every limb is the
        // landing's (`intro`).
        if let Some(landing) = landing {
            let rotation = bone.turned(landing_offset(bone.kind, bone.stance, landing));
            if transform.rotation != rotation {
                transform.rotation = rotation;
            }
            continue;
        }
        // Lying down a water slide, every limb hangs loose from the body
        // and goes as the ride, the water and its own weight take it, as
        // far as they are into lying (`slide::limp`).
        if let Some(sliding) = sliding {
            let rotation = bone.turned(slide::limb(bone.kind, bone.stance, sliding));
            if transform.rotation != rotation {
                transform.rotation = rotation;
            }
            continue;
        }
        // Sat or lying on something, every limb is the pose's, as far as
        // they are into it (`rest`).
        if let Some(resting) = resting {
            let rotation = bone.turned(rest::limb(bone.kind, bone.stance, resting));
            if transform.rotation != rotation {
                transform.rotation = rotation;
            }
            continue;
        }
        // The right arm punches; carrying a plank, both arms hold it out
        // in front; every other limb walks. Running, faster than a walk
        // (`Intent::sprint`), the limbs swing that much further as well as
        // faster, up to half as far again.
        let stride = 1.0 + (walk.speed - 1.0).clamp(0.0, 0.7);
        // With a sword in it (`arena::Wears`), the right arm holds it at
        // the ready and slashes with it in place of the punch; drinking,
        // it is at the mouth, whatever else it holds (`Drinking`).
        let armed = wears.is_some_and(|wears| wears.sword > 0) && !carrying;
        let striking = punch.filter(|punch| punch.age < swing && matches!(bone.kind, WalkBoneKind::ArmR));
        let offset = drinking
            .and_then(|drinking| drink_offset(bone.kind, bone.frame, bone.stance, drinking.lifted()))
            .or_else(|| {
                if armed {
                    armed_offset(sword_swing, bone.kind, bone.stance, striking.map(|punch| slash_at(&melee, punch.age)))
                } else {
                    striking.and_then(|punch| punch_offset(bone.kind, bone.stance, Punching::reach(&melee, punch.age)))
                }
            })
            .or_else(|| carrying.then(|| carry_offset(bone.kind, bone.stance)).flatten())
            .unwrap_or_else(|| walk_offset(bone.kind, walk.phase.sin() * stride, walk.weight, bone.stance));
        let rotation = bone.turned(offset);
        // Standing still, a limb keeps the pose it had, and is left alone.
        if transform.rotation != rotation {
            transform.rotation = rotation;
        }
    }
}

/// Keeps the camera turned and zoomed as it was while a game holds it
/// where it says ([`HeldCamera`]): whatever turned or zoomed it meanwhile, a
/// finger, the mouse's wheel, the stick bringing it round behind you on a
/// phone, is undone here, so that let go of, it is as it was. Written only
/// when something did.
fn hold_the_orbit(held: Res<HeldCamera>, mut orbit: ResMut<OrbitCamera>, mut kept: Local<Option<View>>) {
    if held.0.is_none() {
        *kept = None;
        return;
    }
    let now = orbit.view();
    match *kept {
        None => *kept = Some(now),
        Some(was) if was != now => orbit.turn_to(was),
        Some(_) => {}
    }
}

/// Puts the camera where you turned and zoomed it, whatever is in the way:
/// nothing ever brings it in nearer you. Standing in a house in House
/// Builder, whatever stands between it and you is drawn see-through instead
/// (`see_through`); anywhere else it hides you. Behind you it circles you,
/// looking down at you, as far as straight down, or looking up past you from
/// low behind you. Zoomed all the way in it is your eyes, turned the same
/// way, and you are not drawn.
///
/// Riding the car, it goes along with you, and turns only as you turn it:
/// the car turns under you, as the world does.
///
/// While you talk to someone it comes in to their face from your eyes
/// ([`close_up_view`]), and after, goes back out to where it was.
///
/// Held by a game where it says ([`HeldCamera`], Knock Off's view of its
/// island), it is there and nowhere else.
///
/// In a house in the town, it is kept in the house with you (`indoors`,
/// since 2026-11-25): nearer than you zoomed it on the same line, or in
/// your eyes where there is no room for it behind you.
#[allow(clippy::too_many_arguments)]
pub(crate) fn follow_camera(
    time: Res<Time>,
    orbit: Res<OrbitCamera>,
    mut close_up: ResMut<CloseUp>,
    islands: Res<Islands>,
    cars: Decks,
    driving: Res<drive::Driving>,
    (lookout, held): (Res<Lookout>, Res<HeldCamera>),
    indoors: Res<indoors::Indoors>,
    mut players: Query<(&Transform, &Venue, &mut Visibility, Has<Dead>), With<Player>>,
    mut cameras: Query<&mut Transform, (With<ThirdPersonCamera>, Without<Player>)>,
) {
    let Ok((player, &venue, mut body, dead)) = players.single_mut() else {
        return;
    };
    let Ok(mut eye) = cameras.single_mut() else {
        return;
    };
    // Looking on at someone else ([`Lookout`]): the camera is where it
    // would be were you standing where they are.
    let stood_in = lookout.0.map(|at| Transform::from_translation(at).with_rotation(player.rotation));
    let player = stood_in.as_ref().unwrap_or(player);
    let decks = decks_on(&cars, venue);
    let ground = islands.get(venue).map(|island| Ground {
        island,
        decks: &decks,
        bottomless: island::bottomless(venue),
        roofs: &[],
    });
    // In a house in the town, kept in it with you (`indoors`).
    let mut view = camera_view_kept(&orbit, player, ground, indoors.keep());
    let blend = close_up.step(time.delta_secs());
    if blend > 0.0 {
        let near = close_up_view(player, close_up.face, ground);
        let eased = blend * blend * (3.0 - 2.0 * blend);
        view = Transform::from_translation(view.translation.lerp(near.translation, eased))
            .with_rotation(view.rotation.slerp(near.rotation, eased));
    }
    if let Some(there) = held.0 {
        view = there;
    }
    // Both only written when they change, so that a camera at rest is not
    // taken for one that moved. In the car, you are the car (`drive`), and
    // so in one someone else drives (`passenger`); dead, you are not there
    // (`arena`).
    body.set_if_neq(if driving.in_a_car() || dead || inside_you(view.translation, player) {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    eye.set_if_neq(view);
}

/// Whether the camera at `at` is inside you, or so near your arms or head that
/// you would fill the screen from within: anywhere over where you stand up to
/// the top of your head.
fn inside_you(at: Vec3, player: &Transform) -> bool {
    let feet = player.translation;
    at.xz().distance(feet.xz()) < PLAYER_RADIUS + CAMERA_INSIDE
        && at.y > feet.y - CAMERA_INSIDE
        && at.y < feet.y + PLAYER_HEIGHT.max(EYE_HEIGHT) + CAMERA_INSIDE
}

/// Where the camera stands and which way it looks, turned and zoomed as
/// `orbit` is round `player` on `ground`: as far out behind you as you zoomed
/// it, or in your eyes.
fn camera_view(orbit: &OrbitCamera, player: &Transform, ground: Option<Ground>) -> Transform {
    if orbit.distance <= 0.0 {
        return eye_view(orbit, player, ground);
    }
    behind_you(orbit, player, looking_up(orbit), orbit.distance)
}

/// [`camera_view`], kept as the house you are in keeps it (`indoors`): where
/// you turned and zoomed it, no further out along its line than so far, as
/// it would stand zoomed in to there, or in your eyes.
fn camera_view_kept(orbit: &OrbitCamera, player: &Transform, ground: Option<Ground>, keep: indoors::Keep) -> Transform {
    match keep {
        indoors::Keep::Free => camera_view(orbit, player, ground),
        indoors::Keep::Within(reach) if orbit.distance > 0.0 => {
            behind_you_within(orbit, player, looking_up(orbit), orbit.distance, reach)
        }
        indoors::Keep::Within(_) | indoors::Keep::Eyes => eye_view(orbit, player, ground),
    }
}

/// How far the camera looks up past you, turned as `orbit` is: 0 looking
/// level or down, 1 as far up as it looks ([`PITCH_MIN`]).
fn looking_up(orbit: &OrbitCamera) -> f32 {
    if orbit.pitch < 0.0 {
        (orbit.pitch / PITCH_MIN).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The line the camera stands on behind you, turned as `orbit` is round
/// `player` ([`behind_you`]): from where it would stand zoomed in to
/// nothing, out the way it goes from there, a metre long. Zoomed out as far
/// as some distance, it stands [`CameraLine::out`] along it; kept nearer
/// ([`behind_you_within`]), it stands nearer on the same line, looking as it
/// would zoomed in to there. Looking level or down at you, the line goes
/// out from the point it circles; looking up past you, out level from
/// under it, at the camera's height.
#[derive(Clone, Copy, Debug)]
struct CameraLine {
    from: Vec3,
    way: Vec3,
    /// How far it looks up past you ([`looking_up`]), or `None` looking
    /// level or down.
    up: Option<f32>,
}

impl CameraLine {
    fn of(orbit: &OrbitCamera, player: &Transform) -> Self {
        let yaw = Quat::from_rotation_y(orbit.yaw);
        if orbit.pitch >= 0.0 {
            let turn = yaw * Quat::from_rotation_x(-orbit.pitch);
            return Self {
                from: player.translation + Vec3::Y * LOOK_HEIGHT,
                way: turn * Vec3::Z,
                up: None,
            };
        }
        let look_up = looking_up(orbit);
        let mut from = player.translation + Vec3::Y * (LOOK_HEIGHT + (CAMERA_LOOK_UP_HEIGHT - LOOK_HEIGHT) * look_up);
        from.y = from.y.max(player.translation.y + CAMERA_LOOK_UP_HEIGHT);
        Self {
            from,
            way: yaw * Vec3::Z,
            up: Some(look_up),
        }
    }

    /// How far out along it the camera stands zoomed out as far as
    /// `distance`.
    fn out(&self, distance: f32) -> f32 {
        match self.up {
            None => distance,
            Some(look_up) => out_looking_up(distance, look_up),
        }
    }
}

/// How far out behind you the camera stands looking up past you, `look_up`
/// of the way from level to as far up as it looks ([`looking_up`]), zoomed
/// out as far as `distance`: nearer the more it looks up, to a share of that
/// ([`CAMERA_LOOK_UP_DISTANCE`] of [`CAMERA_DISTANCE`]), but no nearer than
/// [`CAMERA_LOOK_UP_NEAREST`].
fn out_looking_up(distance: f32, look_up: f32) -> f32 {
    let look_up_distance = (distance * (CAMERA_LOOK_UP_DISTANCE / CAMERA_DISTANCE))
        .max(CAMERA_LOOK_UP_NEAREST)
        .min(distance);
    distance + (look_up_distance - distance) * look_up
}

/// Your own eyes, inside your head, looking the way `orbit` is turned: the
/// same yaw and pitch swing the camera round you to look the same way when it
/// is behind you, so a swipe turns the view alike in both. Under a ceiling
/// lower than them they stop short of it, the way a jump stops your head: a
/// room's, or the car's roof.
fn eye_view(orbit: &OrbitCamera, player: &Transform, ground: Option<Ground>) -> Transform {
    let chest = player.translation + Vec3::Y * LOOK_HEIGHT;
    Transform::from_translation(rise(chest, EYE_HEIGHT - LOOK_HEIGHT, ground))
        .with_rotation(Quat::from_rotation_y(orbit.yaw) * Quat::from_rotation_x(-orbit.pitch))
}

/// Looking at `face` from as near as [`CLOSE_UP`] to it, while you talk to
/// whoever it is: from your eyes, or from further off than that, as far
/// toward them as that, at the height of your eyes. A little under their face,
/// which puts it over the middle of the screen, clear of what they say.
fn close_up_view(player: &Transform, face: Vec3, ground: Option<Ground>) -> Transform {
    let eyes = rise(player.translation + Vec3::Y * LOOK_HEIGHT, EYE_HEIGHT - LOOK_HEIGHT, ground);
    let across = (face - eyes).with_y(0.0);
    let far = across.length();
    // Never, as bodies keep apart; but looking straight down from right over
    // them would say no way round to turn.
    if far < 0.1 {
        return Transform::from_translation(eyes).with_rotation(player.rotation);
    }
    let at = eyes + across * ((far - CLOSE_UP).max(0.0) / far);
    Transform::from_translation(at).looking_at(face - Vec3::Y * UNDER_THE_FACE, Vec3::Y)
}

/// As far as `up` straight up from `at` as the camera gets before it meets a
/// ceiling, and no further.
fn rise(at: Vec3, up: f32, ground: Option<Ground>) -> Vec3 {
    let top = at + Vec3::Y * up;
    let clear = ground
        .and_then(|ground| ground.sweep(at, top, CAMERA_RADIUS))
        .unwrap_or(up);
    at + Vec3::Y * clear
}

/// Where the camera stands `distance` out from you, turned as `orbit` is, and
/// which way it looks: down at the point on you it circles, straight down
/// from right over it at the most, or, looking up, from low behind you and
/// nearer, up past you.
fn behind_you(orbit: &OrbitCamera, player: &Transform, look_up: f32, distance: f32) -> Transform {
    behind_you_within(orbit, player, look_up, distance, f32::INFINITY)
}

/// [`behind_you`], no further out along the camera's line ([`CameraLine`])
/// than `reach`: where it would stand zoomed in to there, and looking as it
/// would there. With no end to `reach`, as [`behind_you`] has it to the last
/// bit.
fn behind_you_within(orbit: &OrbitCamera, player: &Transform, look_up: f32, distance: f32, reach: f32) -> Transform {
    let mut camera = Transform::default();
    let yaw = Quat::from_rotation_y(orbit.yaw);
    if orbit.pitch >= 0.0 {
        // Turned as your eyes would be, which is looking at that point from
        // out here, and still says which way is ahead looking straight down.
        let turn = yaw * Quat::from_rotation_x(-orbit.pitch);
        let look_at = player.translation + Vec3::Y * LOOK_HEIGHT;
        camera.translation = look_at + turn * Vec3::new(0.0, 0.0, distance.min(reach));
        camera.rotation = turn;
        return camera;
    }

    let back = yaw * Vec3::Z;
    let cam_height = LOOK_HEIGHT + (CAMERA_LOOK_UP_HEIGHT - LOOK_HEIGHT) * look_up;
    let distance = out_looking_up(distance, look_up).min(reach);
    let focus_height = LOOK_HEIGHT + (LOOK_UP_FOCUS_HEIGHT - LOOK_HEIGHT) * look_up;
    camera.translation = player.translation + back * distance + Vec3::Y * cam_height;
    camera.translation.y = camera.translation.y.max(player.translation.y + CAMERA_LOOK_UP_HEIGHT);

    let focus = player.translation + Vec3::Y * focus_height;
    camera.look_at(focus, Vec3::Y);
    camera.rotate_local_x(LOOK_UP_EXTRA_PITCH * look_up);
    camera
}

#[cfg(test)]
mod plugin_tests {
    use super::*;

    #[test]
    fn bevys_own_systems_have_one_worker_to_hand_their_loops_to() {
        let threads = worker_threads();
        // One, and not none: Bevy's transform system counts on one.
        assert_eq!((threads.compute.min_threads, threads.compute.max_threads), (1, 1));
        // The others as Bevy has them.
        let bevy = TaskPoolOptions::default();
        assert_eq!(
            (threads.io.min_threads, threads.io.max_threads, threads.io.percent),
            (bevy.io.min_threads, bevy.io.max_threads, bevy.io.percent)
        );
        assert_eq!(
            (threads.async_compute.min_threads, threads.async_compute.max_threads, threads.async_compute.percent),
            (bevy.async_compute.min_threads, bevy.async_compute.max_threads, bevy.async_compute.percent)
        );
    }

    #[test]
    fn no_sound_is_sent_to_the_device_while_there_is_none_to_hear() {
        let plugins = plugins();
        // Left out with no music and no sound effects, back with either;
        // and no gamepad is read.
        assert_eq!(plugins.enabled::<AudioPlugin>(), sound::any());
        // And with it, what tells an iPhone the kind of sound the game's is,
        // put in before it (`add_before`).
        assert_eq!(plugins.enabled::<sound::session::Ready>(), sound::any());
        assert!(!plugins.enabled::<GilrsPlugin>());
        assert!(plugins.enabled::<TaskPoolPlugin>());
    }
}

#[cfg(test)]
mod camera_tests {
    use super::*;

    fn orbit(yaw: f32, pitch: f32, distance: f32) -> OrbitCamera {
        OrbitCamera {
            yaw,
            pitch,
            distance,
            ..default()
        }
    }

    /// The triangles of closed boxes, from their lowest to their highest
    /// corners, wound out.
    pub(crate) fn boxes(list: &[(Vec3, Vec3)]) -> Vec<[Vec3; 3]> {
        let mut corners = Vec::new();
        for &(l, h) in list {
            let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
            let quads = [
                [p(l.x, l.y, l.z), p(h.x, l.y, l.z), p(h.x, l.y, h.z), p(l.x, l.y, h.z)],
                [p(l.x, h.y, l.z), p(l.x, h.y, h.z), p(h.x, h.y, h.z), p(h.x, h.y, l.z)],
                [p(l.x, l.y, l.z), p(l.x, l.y, h.z), p(l.x, h.y, h.z), p(l.x, h.y, l.z)],
                [p(h.x, l.y, l.z), p(h.x, h.y, l.z), p(h.x, h.y, h.z), p(h.x, l.y, h.z)],
                [p(l.x, l.y, l.z), p(l.x, h.y, l.z), p(h.x, h.y, l.z), p(h.x, l.y, l.z)],
                [p(l.x, l.y, h.z), p(h.x, l.y, h.z), p(h.x, h.y, h.z), p(l.x, h.y, h.z)],
            ];
            for q in quads {
                corners.push([q[0], q[1], q[2]]);
                corners.push([q[0], q[2], q[3]]);
            }
        }
        corners
    }

    /// Closed boxes, from their lowest to their highest corners, wound out.
    pub(super) fn island(list: &[(Vec3, Vec3)]) -> Island {
        Island::new_for_tests(&boxes(list))
    }

    const GROUND: (Vec3, Vec3) = (Vec3::new(-40.0, -2.0, -40.0), Vec3::new(40.0, 0.0, 40.0));

    /// The room in `testhomemap.glb`: 3 m high inside, its doorway facing +z.
    fn room() -> Vec<(Vec3, Vec3)> {
        let v = Vec3::new;
        vec![
            GROUND,
            (v(-4.0, -0.1, -8.5), v(4.0, 3.3, -8.2)),
            (v(-4.0, -0.1, -8.5), v(-3.7, 3.3, 0.0)),
            (v(3.7, -0.1, -8.5), v(4.0, 3.3, 0.0)),
            (v(-4.0, -0.1, -0.3), v(-0.8, 3.3, 0.0)),
            (v(0.8, -0.1, -0.3), v(4.0, 3.3, 0.0)),
            (v(-0.8, 2.3, -0.3), v(0.8, 3.3, 0.0)),
            (v(-3.7, 3.0, -8.2), v(3.7, 3.3, -0.3)),
        ]
    }

    #[test]
    fn walls_never_bring_it_in() {
        // In the middle of the room, tucked into a corner of it, and outside
        // with the room between the camera and you: turned all the way round
        // and tipped up and down, it stands as far out as you zoomed it,
        // room or no room, and you are in sight of it.
        let island = island(&room());
        for (x, z) in [(0.0, -4.0), (-3.2, -7.7), (0.0, 3.0)] {
            let player = Transform::from_xyz(x, 0.0, z);
            for step in 0..96 {
                let turn = step as f32 / 96.0;
                let tilt = (1.2 * (turn * 9.0).sin()).clamp(PITCH_MIN, PITCH_MAX);
                let you = orbit(turn * std::f32::consts::TAU * 2.0, tilt, 15.0);
                let view = camera_view(&you, &player, Some(Ground::bare(&island)));
                assert_eq!(view, camera_view(&you, &player, None), "at {x} {z}");
                if you.pitch >= 0.0 {
                    let middle = player.translation + Vec3::Y * LOOK_HEIGHT;
                    let out = view.translation.distance(middle);
                    assert!((out - 15.0).abs() < 1e-3, "at {x} {z}: {out} out");
                }
                assert!(!inside_you(view.translation, &player), "at {x} {z}");
            }
        }
    }

    #[test]
    fn behind_you_you_are_always_in_sight() {
        // As near as it stands, at every tilt from looking up past you to
        // straight down: never where you would not be drawn, and never so
        // near your head, playercharacter.glb's, 0.53 m across round your
        // eyes, that the corners of the near plane would cut into it.
        let player = Transform::from_xyz(2.0, 0.5, -1.0);
        let head = player.translation + Vec3::Y * EYE_HEIGHT;
        let steps = 500;
        for step in 0..=steps {
            let pitch = PITCH_MIN + (PITCH_MAX - PITCH_MIN) * step as f32 / steps as f32;
            let you = orbit(0.3, pitch, CAMERA_DISTANCE_MIN);
            let view = camera_view(&you, &player, None);
            assert!(!inside_you(view.translation, &player), "pitch {pitch}");
            let off = view.translation.distance(head);
            assert!(off > 0.265 + CAMERA_RADIUS, "pitch {pitch}: {off} m from the middle of your head");
        }
    }

    #[test]
    fn kept_nearer_it_stands_on_its_own_line_looking_the_same_way() {
        // At every tilt and however far out: where the camera stands is on
        // its line (`CameraLine`, which a house keeps it in by, `indoors`),
        // as far out as the line says; kept nearer, it is nearer on the same
        // line, and looking level or down it looks exactly the same way.
        let player = Transform::from_xyz(3.0, 0.5, -2.0);
        let steps = 60;
        for step in 0..=steps {
            let pitch = PITCH_MIN + (PITCH_MAX - PITCH_MIN) * step as f32 / steps as f32;
            for distance in [CAMERA_DISTANCE_MIN, 2.0, 7.5, CAMERA_DISTANCE_MAX] {
                let you = orbit(0.8, pitch, distance);
                let line = CameraLine::of(&you, &player);
                let view = camera_view(&you, &player, None);
                let on = line.from + line.way * line.out(distance);
                assert!(view.translation.distance(on) < 1e-4, "pitch {pitch}, {distance} out");
                assert!((line.way.length() - 1.0).abs() < 1e-5);
                for reach in [0.5, 1.0, 3.0, 40.0] {
                    let kept = camera_view_kept(&you, &player, None, indoors::Keep::Within(reach));
                    let on = line.from + line.way * line.out(distance).min(reach);
                    assert!(kept.translation.distance(on) < 1e-4, "pitch {pitch}, {distance} out, within {reach}");
                    if pitch >= 0.0 {
                        assert_eq!(kept.rotation, view.rotation, "pitch {pitch}");
                    }
                }
                // Free, it is where you turned and zoomed it; in your eyes,
                // your eyes.
                assert_eq!(camera_view_kept(&you, &player, None, indoors::Keep::Free), view);
                assert_eq!(
                    camera_view_kept(&you, &player, None, indoors::Keep::Eyes),
                    eye_view(&you, &player, None)
                );
            }
        }
    }

    #[test]
    fn zoomed_all_the_way_in_it_is_your_eyes() {
        let player = Transform::from_xyz(1.0, 0.5, -2.0);
        for pitch in [PITCH_MIN, 0.0, 0.38, PITCH_MAX] {
            let you = orbit(0.7, pitch, 0.0);
            let view = camera_view(&you, &player, None);
            assert_eq!(view, eye_view(&you, &player, None));
            // Inside your head, at the height of your eyes, and you not drawn.
            let eyes = view.translation - player.translation;
            assert_eq!(eyes.xz(), Vec2::ZERO);
            assert!((eyes.y - EYE_HEIGHT).abs() < 1e-5, "{eyes}");
            // In the head: playercharacter.glb's is from 1.11 m to 1.64.
            assert!(eyes.y > 1.11 && eyes.y < 1.64, "{eyes}");
            assert!(inside_you(view.translation, &player));
        }
    }

    #[test]
    fn it_looks_straight_down_from_right_overhead() {
        // Tipped down as far as it goes.
        let mut you = orbit(0.9, 0.38, 12.0);
        you.turn(Vec2::new(0.0, 1e4));
        assert_eq!(you.pitch, std::f32::consts::FRAC_PI_2);
        let player = Transform::from_xyz(3.0, 0.0, -1.0);
        let view = camera_view(&you, &player, None);
        let middle = player.translation + Vec3::Y * LOOK_HEIGHT;
        assert!(view.translation.xz().distance(middle.xz()) < 1e-4, "{}", view.translation);
        assert!((view.translation.y - (middle.y + 12.0)).abs() < 1e-4);
        assert!(view.forward().dot(Vec3::NEG_Y) > 1.0 - 1e-6);
        // Ahead is still the way it was turned: the top of the screen, which
        // is where the stick's up walks you.
        let turned = Quat::from_rotation_y(0.9) * Vec3::NEG_Z;
        assert!(camera_ahead(&view).distance(turned) < 1e-4);
        let nearly = camera_view(&orbit(0.9, PITCH_MAX - 0.05, 12.0), &player, None);
        assert!(camera_ahead(&nearly).distance(turned) < 1e-4);
        // And so it is in your eyes, looking at your feet.
        let feet = camera_view(&OrbitCamera { distance: 0.0, ..you }, &player, None);
        assert!(camera_ahead(&feet).distance(turned) < 1e-4);
    }

    #[test]
    fn in_bridge_wars_it_is_fixed_over_you_and_nothing_zooms_it() {
        // Turned and zoomed some way, then fixed over you for a game: the
        // top of the screen north, straight down, as high as the file says.
        let mut you = orbit(0.9, 0.38, 12.0);
        let was = you.top_down().expect("it was behind you");
        let height = ui::ui().arena.camera_height;
        assert!(you.overhead && you.locked);
        assert_eq!((you.yaw, you.pitch, you.distance), (0.0, PITCH_MAX, height));
        // Neither a pinch nor the wheel moves it, in or out, and nothing
        // turns it.
        for ratio in [0.5, 0.88, 1.12, 2.0] {
            you.zoom_by_ratio(ratio);
            assert_eq!(you.distance, height);
        }
        you.turn(Vec2::new(300.0, -200.0));
        assert_eq!((you.yaw, you.pitch), (0.0, PITCH_MAX));
        // Out of the game it is as it was, and zooms again.
        you.back_to(was);
        assert!(!you.overhead && !you.locked);
        assert_eq!((you.yaw, you.pitch, you.distance), (0.9, 0.38, 12.0));
        you.zoom_by_ratio(1.1);
        assert!(you.distance > 12.0);
        // Over you already, in the car, and then into a game: there is
        // nothing to go back to, and it is locked at the game's height all
        // the same.
        let mut you = orbit(0.3, 0.38, 9.0);
        you.overhead();
        you.zoom_by_ratio(1.5);
        assert!(you.top_down().is_none());
        assert!(you.locked);
        assert_eq!(you.distance, height);
    }

    #[test]
    fn behind_the_car_it_rides_round_with_it_and_waits_once_turned_to_look_about() {
        let car = ui::ui().car;
        let dt = 1.0 / 120.0;
        let turned = |way: Vec2, angle: f32| (Quat::from_rotation_y(angle) * Vec3::new(way.x, 0.0, way.y)).xz();
        let off = |orbit: &OrbitCamera, ahead: Vec2| wrap_angle(orbit.yaw - yaw_behind(ahead));
        // Getting into the car facing -z, from a camera turned anywhere: it
        // is behind the car, as far out and as far down as the file says.
        let mut orbit = orbit(2.0, -0.4, 4.0);
        let was = orbit.behind_the_car(Vec2::NEG_Y);
        assert!(orbit.behind_car && !orbit.overhead && !orbit.locked);
        assert_eq!((orbit.yaw, orbit.distance), (OrbitCamera::behind(&Transform::default()).yaw, car.behind));
        assert!((orbit.pitch - car.behind_tilt.to_radians()).abs() < 1e-6);
        // The car turning left a radian and a half a second, the camera
        // rides round with it, just behind it, at once: the mouse had moved
        // a moment before, which is no wait in the car.
        let mut assist = CameraAssist::default();
        let mut ahead = Vec2::NEG_Y;
        ride_the_car(&mut assist, &mut orbit, ahead, dt);
        assert_eq!(off(&orbit, ahead), 0.0);
        let frame = |assist: &mut CameraAssist, orbit: &mut OrbitCamera, ahead: &mut Vec2| {
            *ahead = turned(*ahead, 1.5 * dt);
            assist.untouched += dt;
            ride_the_car(assist, orbit, *ahead, dt);
        };
        for _ in 0..240 {
            frame(&mut assist, &mut orbit, &mut ahead);
            assert!(off(&orbit, ahead).abs() < 1e-4, "{}", off(&orbit, ahead));
        }
        // Turned to look out of the side, it stays where it was turned, in
        // the world, as the car goes on round, for as long as it is touched
        // and a second and a half after, as walking's camera waits...
        orbit.turn(Vec2::new(-300.0, 0.0));
        assist.touched();
        let looked = orbit.yaw;
        for _ in 0..(RECENTER_AFTER / dt) as usize - 1 {
            frame(&mut assist, &mut orbit, &mut ahead);
            assert_eq!(orbit.yaw, looked);
        }
        assert!(off(&orbit, ahead).abs() > 0.5);
        // ...and then comes back round behind the car, and rides round with
        // it again.
        for _ in 0..(2.0 / dt) as usize {
            frame(&mut assist, &mut orbit, &mut ahead);
        }
        assert!(off(&orbit, ahead).abs() < 0.01, "{}", off(&orbit, ahead));
        // A double tap swings it straight behind the car, as quickly as it
        // swings behind you on your feet, and back to the file's tilt.
        orbit.turn(Vec2::new(200.0, 150.0));
        assist.touched();
        assist.snap_behind(&Transform::default());
        for _ in 0..(0.75 / dt) as usize {
            frame(&mut assist, &mut orbit, &mut ahead);
        }
        assert_eq!(off(&orbit, ahead), 0.0);
        assert_eq!(orbit.pitch, car_tilt());
        assert!(assist.snap.is_none());
        // Zoomed, it stays behind the car, between the file's nearest and
        // furthest, never in your eyes; and tips up no further than level,
        // where looking up past you would put it in the car.
        for _ in 0..40 {
            orbit.zoom_by_ratio(0.8);
        }
        assert_eq!(orbit.distance, car.behind_nearest);
        for _ in 0..40 {
            orbit.zoom_by_ratio(1.25);
        }
        assert_eq!(orbit.distance, car.behind_furthest);
        orbit.turn(Vec2::new(0.0, -1e4));
        assert_eq!(orbit.pitch, 0.0);
        // Into a game from the car: nothing of the car's to go back to (how
        // it was before the car is the car's, `drive::Driving::take_view`).
        let mut game = OrbitCamera { ..orbit };
        assert!(game.top_down().is_none());
        assert!(game.locked && game.overhead && !game.behind_car);
        // Out of the car, it is as it was before, and turns and zooms as
        // ever.
        orbit.back_to(was);
        assert!(!orbit.behind_car);
        assert_eq!((orbit.yaw, orbit.pitch, orbit.distance), (2.0, -0.4, 4.0));
        orbit.zoom_by_ratio(1.5);
        assert_eq!(orbit.distance, 6.0);
        orbit.turn(Vec2::new(0.0, -1e4));
        assert_eq!(orbit.pitch, PITCH_MIN);
    }

    #[test]
    fn from_15_5_m_up_an_island_just_fits_the_height_of_the_screen() {
        // What the file's `arena.camera_height` was chosen by (the file's
        // own number is Hajun's to change, and is not held to this): with
        // you in the middle of your island, the island's edge is just
        // inside the top and the bottom of the screen, the island taking
        // up all of its height but a twenty-fifth, on any screen wider
        // than it is tall, the camera seeing so many degrees top to bottom.
        let you = OrbitCamera {
            distance: 15.5,
            ..orbit(0.0, PITCH_MAX, 15.5)
        };
        let player = Transform::from_xyz(0.0, 0.25, 130.0);
        let view = camera_view(&you, &player, None);
        assert!(view.forward().dot(Vec3::NEG_Y) > 1.0 - 1e-6);
        let over = view.translation.y - player.translation.y;
        let seen = 2.0 * over * (CAMERA_FOV * 0.5).tan();
        let share = 2.0 * roundtown_net::Layout::TOWN.island_radius / seen;
        assert!(share > 0.95 && share < 0.97, "the island is {share} of the screen's height");
    }

    #[test]
    fn your_eyes_stop_under_a_low_ceiling() {
        let player = Transform::default();
        let you = orbit(0.0, 0.38, 0.0);
        let eyes =
            |boxes: &[(Vec3, Vec3)]| eye_view(&you, &player, Some(Ground::bare(&island(boxes)))).translation;
        assert!((eyes(&[GROUND]).y - EYE_HEIGHT).abs() < 1e-6);
        // Under a ceiling lower than your eyes, as high as they go under it.
        let top = EYE_HEIGHT - 0.05 + CAMERA_RADIUS;
        let low = (Vec3::new(-20.0, top, -20.0), Vec3::new(20.0, top + 0.3, 20.0));
        let under = eyes(&[GROUND, low]);
        assert!((under.y - (EYE_HEIGHT - 0.05)).abs() < 1e-3, "{under}");
    }

    #[test]
    fn zoomed_in_past_as_near_as_it_stands_it_is_in_your_eyes() {
        let mut you = OrbitCamera::default();
        // In, as near as it stands behind you and never nearer, and then a
        // little further in, into your eyes...
        while you.distance > 0.0 {
            you.zoom_by_ratio(0.9);
            assert!(you.distance == 0.0 || you.distance >= CAMERA_DISTANCE_MIN, "{}", you.distance);
        }
        // ...which is as far in as it goes.
        for _ in 0..20 {
            you.zoom_by_ratio(0.8);
        }
        assert_eq!(you.distance, 0.0);
        // A pinch out that wavers back stays in your eyes; out a tenth
        // further than that, it is straight back behind you, as near as it
        // stands.
        you.zoom_by_ratio(1.05);
        you.zoom_by_ratio(0.95);
        you.zoom_by_ratio(1.05);
        assert_eq!(you.distance, 0.0);
        you.zoom_by_ratio(1.05);
        assert_eq!(you.distance, CAMERA_DISTANCE_MIN);
        // A notch of the wheel each way, from as near as it stands.
        you.zoom_by_ratio(0.88);
        assert_eq!(you.distance, 0.0);
        you.zoom_by_ratio(1.12);
        assert_eq!(you.distance, CAMERA_DISTANCE_MIN);
        // Out as far as it goes, and no further.
        for _ in 0..30 {
            you.zoom_by_ratio(1.25);
        }
        assert_eq!(you.distance, CAMERA_DISTANCE_MAX);
    }

    #[test]
    fn a_swipe_turns_it_alike_however_far_out() {
        let swipe = Vec2::new(40.0, -25.0);
        let turned = |distance: f32| {
            let mut you = orbit(0.0, 0.38, distance);
            you.turn(swipe);
            Vec2::new(you.yaw, you.pitch)
        };
        assert_eq!(turned(0.0), turned(CAMERA_DISTANCE));
        assert_eq!(turned(CAMERA_DISTANCE_MIN), turned(CAMERA_DISTANCE_MAX));
    }

    #[test]
    fn walking_with_the_stick_brings_it_round_behind_where_you_walk() {
        // Behind you looking down -z, walking off to the right, +x, at full
        // speed: it comes round, never faster than it may, and stops behind
        // where you walk, the way it stands behind where you face.
        let right = Vec2::new(MOVE_SPEED, 0.0);
        let behind = OrbitCamera::behind(&Transform::default().looking_to(Vec3::X, Vec3::Y)).yaw;
        let dt = 1.0 / 120.0;
        let mut yaw = 0.0;
        for _ in 0..1200 {
            let turn = recenter_turn(yaw, right, 1.0);
            assert!(turn.abs() <= RECENTER_MOST + 1e-6, "{turn}");
            assert!(wrap_angle(behind - yaw).abs() >= wrap_angle(behind - yaw - turn * dt).abs());
            yaw += turn * dt;
        }
        assert!(wrap_angle(behind - yaw).abs() < 0.01, "{yaw} for {behind}");
        // Walking straight away from it, it stays; walking at it, or nearly,
        // it never comes round.
        assert_eq!(recenter_turn(0.0, Vec2::new(0.0, -MOVE_SPEED), 1.0), 0.0);
        assert_eq!(recenter_turn(0.0, Vec2::new(0.0, MOVE_SPEED), 1.0), 0.0);
        assert_eq!(recenter_turn(0.0, Vec2::new(1.0, MOVE_SPEED), 1.0), 0.0);
        // Slower walking at a small angle, more slowly; and not before it
        // is ready.
        let off = Vec2::new(1.0, -3.0);
        assert!(recenter_turn(0.0, off * 0.5, 1.0).abs() < recenter_turn(0.0, off * 2.0, 1.0).abs());
        assert_eq!(recenter_turn(0.0, right, 0.0), 0.0);
    }

    #[test]
    fn it_comes_round_only_once_left_alone_and_eases_in() {
        let ready = |untouched: f32, pushed: f32| {
            CameraAssist {
                untouched,
                pushed,
                ..default()
            }
            .ready()
        };
        // Touched too lately, or the stick only just pushed: not yet.
        assert_eq!(ready(RECENTER_AFTER - 0.1, 5.0), 0.0);
        assert_eq!(ready(5.0, 0.0), 0.0);
        // Then by degrees, from whichever came later.
        let easing = ready(RECENTER_AFTER + RECENTER_EASE_IN * 0.5, 5.0);
        assert!(easing > 0.0 && easing < 1.0, "{easing}");
        assert!((easing - ready(5.0, RECENTER_EASE_IN * 0.5)).abs() < 1e-5);
        assert_eq!(ready(5.0, 5.0), 1.0);
        // Riding a bus counts as the stick does, standing still.
        let aboard = |untouched: f32, aboard: f32| {
            CameraAssist {
                untouched,
                aboard,
                ..default()
            }
            .ready()
        };
        assert_eq!(aboard(5.0, 0.0), 0.0);
        assert_eq!(aboard(RECENTER_AFTER - 0.1, 5.0), 0.0);
        assert!((aboard(5.0, RECENTER_EASE_IN * 0.5) - easing).abs() < 1e-5);
        assert_eq!(aboard(5.0, 5.0), 1.0);
    }

    #[test]
    fn riding_a_bus_it_comes_round_behind_the_way_the_bus_faces() {
        // Behind you looking down -z, on a bus facing +x: it comes round
        // behind the way the bus faces, never faster than walking brings it
        // round, and stops there, the way it stands behind where you face.
        let facing = Vec2::X;
        let behind = OrbitCamera::behind(&Transform::default().looking_to(Vec3::X, Vec3::Y)).yaw;
        let dt = 1.0 / 120.0;
        let mut yaw = 0.0;
        for _ in 0..1200 {
            let turn = ride_turn(yaw, facing, 1.0);
            assert!(turn.abs() <= RECENTER_MOST + 1e-6, "{turn}");
            assert!(wrap_angle(behind - yaw).abs() >= wrap_angle(behind - yaw - turn * dt).abs());
            yaw += turn * dt;
        }
        assert!(wrap_angle(behind - yaw).abs() < 0.01, "{yaw} for {behind}");
        // Already behind it, it stays; turned to look out of the front of
        // the bus, or nearly, it still comes round, as walking at the
        // camera would not; and not before it is ready.
        assert_eq!(ride_turn(0.0, Vec2::NEG_Y, 1.0), 0.0);
        assert!(ride_turn(0.0, Vec2::new(0.1, 1.0), 1.0).abs() > 0.5);
        assert_eq!(recenter_turn(0.0, Vec2::new(0.1, 1.0) * MOVE_SPEED, 1.0), 0.0);
        assert_eq!(ride_turn(0.0, facing, 0.0), 0.0);
        // Its turning follows the bus round: facing a little further round
        // each frame, the camera is never left more than a bend's worth
        // behind it, and catches up once the bend is over.
        let mut yaw = behind;
        let mut heading = 0.0_f32;
        for _ in 0..600 {
            heading += 0.4 * dt;
            let facing = Vec2::new(heading.cos(), heading.sin());
            yaw += ride_turn(yaw, facing, 1.0) * dt;
            assert!(wrap_angle(yaw_behind(facing) - yaw).abs() < 0.5, "{yaw} behind {heading}");
        }
        let facing = Vec2::new(heading.cos(), heading.sin());
        for _ in 0..600 {
            yaw += ride_turn(yaw, facing, 1.0) * dt;
        }
        assert!(wrap_angle(yaw_behind(facing) - yaw).abs() < 0.02);
    }

    #[test]
    fn a_punch_goes_out_and_back_in_about_minecraft_s_six_ticks() {
        let melee = ui::ui().melee;
        let swing = melee.swing();
        // Minecraft 1.8.9's swing is six ticks, 0.3 s; and still fast
        // enough to throw several a second.
        assert!((swing - 0.3).abs() <= 0.1, "{swing}");
        assert_eq!(Punching::reach(&melee, 0.0), 0.0);
        assert_eq!(Punching::reach(&melee, melee.swing_out), 1.0);
        assert_eq!(Punching::reach(&melee, swing), 0.0);
        let half = melee.swing_out * 0.5;
        assert!(Punching::reach(&melee, half) > 0.0 && Punching::reach(&melee, half) < 1.0);
        assert!(Punching::reach(&melee, melee.swing_out + melee.swing_back * 0.5) > 0.0);
        assert_eq!(Punching::next().age, 0.0);
        // At full reach both arms are swung forward by the same turn, hung as
        // the walk hangs them; at none they are as they hang, standing still.
        let hang = 0.3;
        let left = punch_offset(WalkBoneKind::ArmL, hang, 0.0).unwrap();
        let right = punch_offset(WalkBoneKind::ArmR, -hang, 0.0).unwrap();
        assert!(left.angle_between(walk_offset(WalkBoneKind::ArmL, 0.0, 0.0, hang)) < 1e-6);
        assert!(right.angle_between(walk_offset(WalkBoneKind::ArmR, 0.0, 0.0, -hang)) < 1e-6);
        let out = punch_offset(WalkBoneKind::ArmL, hang, 1.0).unwrap();
        assert!((left.inverse() * out).to_axis_angle().1 - PUNCH_REACH < 1e-5);
        assert_eq!(punch_offset(WalkBoneKind::ThighL, 0.0, 1.0), None);
    }

    #[test]
    fn a_limb_is_turned_about_its_body_s_axes_whatever_way_its_bone_lies() {
        // A bone lying some way, under nodes turned some other way: turned
        // forward about the body's x, its body sees it turned just so.
        let above = Quat::from_rotation_y(2.0) * Quat::from_rotation_x(0.4);
        let rest = Quat::from_rotation_z(-1.1) * Quat::from_rotation_y(0.7);
        let bone = WalkBone {
            kind: WalkBoneKind::ThighL,
            rest_rotation: rest,
            frame: above * rest,
            stance: 0.0,
            owner: Entity::PLACEHOLDER,
        };
        let turn = Quat::from_rotation_x(0.5);
        let (seen, meant) = (above * bone.turned(turn), turn * above * rest);
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            assert!((seen * axis).abs_diff_eq(meant * axis, 1e-5), "{:?} {:?}", seen * axis, meant * axis);
        }
        // Not turned at all, it rests.
        let rested = bone.turned(Quat::IDENTITY);
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            assert!((rested * axis).abs_diff_eq(rest * axis, 1e-5), "{:?} {:?}", rested * axis, rest * axis);
        }
    }

    #[test]
    fn every_limb_of_the_player_s_model_is_bound_and_swings_the_right_way() {
        for model in crate::lobby::models() {
            limbs_of(model);
        }
    }

    /// The limbs of `model`, each found once, stand and swing the right way.
    fn limbs_of(model: &str) {
        // The model's bones, as they lie at rest in the body's space; a bone
        // points along its own y.
        let frames = crate::island::glb::frames(model);
        let frame = |kind: WalkBoneKind| -> Quat {
            let found: Vec<Quat> = frames
                .iter()
                .filter(|(name, _)| walk_bone_kind(name).is_some_and(|found| found as u8 == kind as u8))
                .map(|(_, frame)| *frame)
                .collect();
            assert_eq!(found.len(), 1, "{} of the kind in {model}", found.len());
            found[0]
        };
        let points = |frame: Quat, turn: Quat| (turn * frame) * Vec3::Y;
        let rest = Quat::IDENTITY;
        for (thigh, shin, swing, side) in [
            (WalkBoneKind::ThighL, WalkBoneKind::ShinL, 1.0, -1.0),
            (WalkBoneKind::ThighR, WalkBoneKind::ShinR, -1.0, 1.0),
        ] {
            // A thigh and a shin hang down; the thigh rests out on its own
            // side (the left on the body's -x) and is stood LEG_SPLAY out,
            // the shin going with it; the thigh swung forward points forward
            // of where it rested (the body faces -z); the shin bends back as
            // its leg goes back, and not as it comes forward.
            let (thigh_frame, shin_frame) = (frame(thigh), frame(shin));
            let rested = points(thigh_frame, rest);
            assert!(rested.y < -0.9 && rested.x * side > 0.05, "{rested:?}");
            assert!(points(shin_frame, rest).y < -0.9, "{:?}", points(shin_frame, rest));
            let stance = stance_from_rest(thigh, thigh_frame);
            assert!(stance * -side > 0.0, "{stance}");
            let stood = points(thigh_frame, walk_offset(thigh, 0.0, 0.0, stance));
            let out = (stood.x * side).atan2(-stood.y);
            assert!((out - LEG_SPLAY).abs() < 1e-3, "{stood:?}");
            assert_eq!(stance_from_rest(shin, shin_frame), 0.0);
            let forward = points(thigh_frame, walk_offset(thigh, swing, 1.0, stance));
            assert!(forward.z < stood.z - 0.3, "{forward:?}");
            let bent = points(shin_frame, walk_offset(shin, -swing, 1.0, 0.0));
            assert!(bent.z > points(shin_frame, rest).z + 0.2, "{bent:?}");
            assert!(points(shin_frame, walk_offset(shin, swing, 1.0, 0.0)).abs_diff_eq(points(shin_frame, rest), 1e-5));
        }
        for (arm, side) in [(WalkBoneKind::ArmL, -1.0), (WalkBoneKind::ArmR, 1.0)] {
            // Standing, an arm hangs ARM_HANG_BELOW under level, out a little
            // on its own side (the left is on the body's -x), however the
            // model rests it; walking, both swing forward and back; punching,
            // the right reaches level in front.
            let arm_frame = frame(arm);
            let stance = stance_from_rest(arm, arm_frame);
            assert!(stance * -side > 0.0, "{stance}");
            let hung = points(arm_frame, walk_offset(arm, 0.0, 0.0, stance));
            let below = (-hung.y).atan2(hung.x.abs());
            assert!((below - ARM_HANG_BELOW).abs() < 1e-3 && hung.x * side > 0.1, "{hung:?}");
            let swung = points(arm_frame, walk_offset(arm, 1.0, 1.0, stance));
            assert!((swung.z - hung.z).abs() > 0.3, "{swung:?}");
        }
        // Flat on the road where a bus ran it over (`arena::squash`): a
        // starfish. Each arm out on its own side and on toward the head, a
        // little over level; each leg out from under the body on its own
        // side, its shin straight on from it; and none of them forward or
        // back of the body, which lies on its front.
        for (arm, side) in [(WalkBoneKind::ArmL, -1.0), (WalkBoneKind::ArmR, 1.0)] {
            let arm_frame = frame(arm);
            let spread = points(arm_frame, squash_offset(arm, stance_from_rest(arm, arm_frame)));
            let over = spread.y.atan2(spread.x * side);
            assert!(spread.x * side > 0.7 && (0.3..0.7).contains(&over), "{spread:?}, {over} over level");
        }
        for (thigh, shin, side) in [
            (WalkBoneKind::ThighL, WalkBoneKind::ShinL, -1.0),
            (WalkBoneKind::ThighR, WalkBoneKind::ShinR, 1.0),
        ] {
            let (thigh_frame, shin_frame) = (frame(thigh), frame(shin));
            let turn = squash_offset(thigh, stance_from_rest(thigh, thigh_frame));
            let spread = points(thigh_frame, turn);
            let out = (spread.x * side).atan2(-spread.y);
            assert!((out - (LEG_SPLAY + FLAT_LEGS)).abs() < 1e-3, "{spread:?}, {out} out");
            let shin_goes = (turn * squash_offset(shin, 0.0) * shin_frame) * Vec3::Y;
            assert!(shin_goes.x * side > 0.3 && shin_goes.y < -0.6, "{shin_goes:?}");
        }
        // Landing as the app opens (`intro`): in the squat a thigh points
        // forward and its shin, going round with it, back, so that the
        // foot is under the hip and the body that much lower; with the arms
        // all the way up each points up and out on its own side; and with
        // neither, every limb is as it stands.
        let (deep, up, standing) = (
            Landing { squat: 1.0, arms: 0.0 },
            Landing { squat: 0.0, arms: 1.0 },
            Landing { squat: 0.0, arms: 0.0 },
        );
        for (thigh, shin) in [
            (WalkBoneKind::ThighL, WalkBoneKind::ShinL),
            (WalkBoneKind::ThighR, WalkBoneKind::ShinR),
        ] {
            let stance = stance_from_rest(thigh, frame(thigh));
            let bent = landing_offset(thigh, stance, &deep);
            let knee = points(frame(thigh), bent);
            let foot = (bent * landing_offset(shin, 0.0, &deep) * frame(shin)) * Vec3::Y;
            assert!(knee.z < -0.7 && knee.y < -0.3, "{knee:?}");
            assert!(foot.z > 0.7 && foot.y < -0.3, "{foot:?}");
            assert!((knee.z + foot.z).abs() < 0.15, "the foot under the hip: {knee:?} {foot:?}");
        }
        for (arm, side) in [(WalkBoneKind::ArmL, -1.0), (WalkBoneKind::ArmR, 1.0)] {
            let stance = stance_from_rest(arm, frame(arm));
            let raised = points(frame(arm), landing_offset(arm, stance, &up));
            assert!(raised.y > 0.5 && raised.x * side > 0.3 && raised.z.abs() < 0.3, "{raised:?}");
        }
        for kind in [
            WalkBoneKind::ThighL,
            WalkBoneKind::ThighR,
            WalkBoneKind::ShinL,
            WalkBoneKind::ShinR,
            WalkBoneKind::ArmL,
            WalkBoneKind::ArmR,
        ] {
            let stance = stance_from_rest(kind, frame(kind));
            let (stood, walked) = (landing_offset(kind, stance, &standing), walk_offset(kind, 0.0, 0.0, stance));
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                assert!((stood * axis).abs_diff_eq(walked * axis, 1e-5), "{stood:?} {walked:?}");
            }
        }
        assert_eq!(standing.sink(0.75), 0.0);
        assert!(deep.sink(0.75) > 0.15 && deep.sink(0.75) < 0.4, "{}", deep.sink(0.75));
        let right = frame(WalkBoneKind::ArmR);
        let stance = stance_from_rest(WalkBoneKind::ArmR, right);
        let punch = points(right, punch_offset(WalkBoneKind::ArmR, stance, 1.0).unwrap());
        assert!(punch.z < -0.9 && punch.y.abs() < 0.2, "{punch:?}");
        // Drinking, the right arm points across and up at the mouth, and
        // comes up to there and goes back down; the left is left to walk.
        let hung = points(right, walk_offset(WalkBoneKind::ArmR, 0.0, 0.0, stance));
        let at_mouth = points(right, drink_offset(WalkBoneKind::ArmR, right, stance, 1.0).unwrap());
        assert!(at_mouth.distance(DRINK_REACH.normalize()) < 1e-3, "{at_mouth:?}");
        assert!(at_mouth.x < -0.3 && at_mouth.y > 0.2 && at_mouth.z < -0.5, "{at_mouth:?}");
        assert!(points(right, drink_offset(WalkBoneKind::ArmR, right, stance, 0.0).unwrap()).distance(hung) < 1e-3);
        assert!(drink_offset(WalkBoneKind::ArmL, right, stance, 1.0).is_none());
        let (begun, half, done) = (Drinking { left: 1.6 }, Drinking { left: 0.8 }, Drinking { left: 0.0 });
        assert_eq!((begun.lifted(), half.lifted(), done.lifted()), (0.0, 1.0, 0.0));
        // With a sword the right arm is a little forward of hanging, at the
        // ready; a slash raises it to about level and sweeps it from the
        // right of straight ahead across to the left, and brings it back.
        let ready = points(right, sword_offset(WalkBoneKind::ArmR, stance, None).unwrap());
        assert!(ready.z < hung.z - 0.3 && ready.y < -0.7, "{ready:?}");
        let melee = ui::ui().melee;
        let pose = |age: f32| points(right, sword_offset(WalkBoneKind::ArmR, stance, Some(slash_at(&melee, age))).unwrap());
        let (from, through, to) = (pose(0.0), pose(melee.swing_out * 0.5), pose(melee.swing_out));
        assert!(from.x > 0.6 && to.x < -0.5 && through.z < -0.8, "{from:?} {through:?} {to:?}");
        for swung in [from, through, to] {
            assert!(swung.y.abs() < 0.4 && swung.z < 0.0, "{swung:?}");
        }
        assert!(pose(melee.swing()).distance(ready) < 1e-3);
        assert!(sword_offset(WalkBoneKind::ArmL, stance, None).is_none());
        // The blade points out in front at the ready, and the way the arm
        // reaches through a slash: from the right, across, to the left.
        assert!(blade_way(None).z < -0.9 && blade_way(None).y > 0.1);
        let edge = |age: f32| blade_way(Some(slash_at(&melee, age)));
        assert!(edge(0.0).x > 0.8 && edge(melee.swing_out).x < -0.7 && edge(melee.swing_out * 0.5).z < -0.9);
        assert!(edge(0.0).dot(from) > 0.9 && edge(melee.swing_out).dot(to) > 0.9, "the blade goes with the arm");
        assert!(edge(melee.swing()).distance(blade_way(None)) < 1e-3);
        // The other way, on its edge: the arm at the ready as before; a
        // cut raises it over the shoulder, out to the right, and brings
        // it down in front and across, and back to the ready.
        let ready = points(right, chop_offset(WalkBoneKind::ArmR, stance, None).unwrap());
        assert!(ready.z < hung.z - 0.3 && ready.y < -0.7, "{ready:?}");
        let pose = |age: f32| points(right, chop_offset(WalkBoneKind::ArmR, stance, Some(slash_at(&melee, age))).unwrap());
        let (from, through, to) = (pose(0.0), pose(melee.swing_out * 0.5), pose(melee.swing_out));
        assert!(from.y > 0.5 && from.z < -0.3 && from.x > 0.2, "raised, in front, out to the right: {from:?}");
        assert!(to.y < -0.2 && to.z < -0.8 && to.x < from.x - 0.2, "down in front, and across: {to:?}");
        assert!(through.y < from.y && through.y > to.y && through.z < -0.8, "{through:?}");
        assert!(pose(melee.swing()).distance(ready) < 1e-3);
        assert!(chop_offset(WalkBoneKind::ArmL, stance, None).is_none());
        // Whichever way swords are swung, the file's word chooses it.
        assert_eq!(armed_offset(ui::SwordSwing::Sweep, WalkBoneKind::ArmR, stance, None), sword_offset(WalkBoneKind::ArmR, stance, None));
        let mid = Some(slash_at(&melee, melee.swing_out * 0.5));
        assert_eq!(armed_offset(ui::SwordSwing::Chop, WalkBoneKind::ArmR, stance, mid), chop_offset(WalkBoneKind::ArmR, stance, mid));
        assert_ne!(chop_offset(WalkBoneKind::ArmR, stance, mid), sword_offset(WalkBoneKind::ArmR, stance, mid));
        // An arm that rests lower than it hangs, and a leg that rests
        // straighter than it stands, are left as they rest: never turned up,
        // in or out.
        let low = Quat::from_rotation_z(3.04);
        assert!((low * Vec3::Y).y < -0.99 && (low * Vec3::Y).x < 0.0);
        assert_eq!(stance_from_rest(WalkBoneKind::ArmL, low), 0.0);
        let straight = Quat::from_rotation_z(3.1) * Quat::from_rotation_x(0.05);
        assert_eq!(stance_from_rest(WalkBoneKind::ThighL, straight), 0.0);
        assert_eq!(stance_from_rest(WalkBoneKind::ThighR, Quat::from_rotation_z(-3.1)), 0.0);
    }

    #[test]
    fn a_sword_on_its_edge_cuts_down_from_over_the_right_shoulder_to_low_on_the_left() {
        let melee = ui::ui().melee;
        // Held 30 degrees forward of straight up and 10 over to the right.
        let guard = Guard::tilted(30.0, 10.0);
        let blade = |age: f32| chop_blade(guard, Some(slash_at(&melee, age)));
        // At the ready: up, more than out in front, a little to the right,
        // its flat facing to the side.
        let (ready, held_flat) = chop_blade(guard, None);
        assert!((ready.angle_between(Vec3::Y).to_degrees() - 31.5).abs() < 1.0, "{ready:?}");
        assert!(ready.z < -0.45 && ready.z > -0.55 && ready.y > 0.8 && ready.x > 0.1 && ready.x < 0.2, "{ready:?}");
        assert!(ready.dot(held_flat).abs() < 1e-5 && held_flat.x > 0.95, "{held_flat:?}");
        // Straight up, with no tilt at all; and the more tilt, the further
        // from it, forward and to the right.
        assert!(chop_blade(Guard::tilted(0.0, 0.0), None).0.distance(Vec3::Y) < 1e-5);
        let more = chop_blade(Guard::tilted(61.0, 36.0), None).0;
        assert!(more.z < ready.z - 0.3 && more.x > ready.x + 0.1 && more.y < ready.y - 0.3, "{more:?}");
        // The file's own is one the game takes.
        assert!(ui::ui().arena.sword_tilt_forward <= 90.0 && ui::ui().arena.sword_tilt_side <= 90.0);
        assert!((chop_blade(Guard::of(&ui::ui().arena), None).0.length() - 1.0).abs() < 1e-5);
        // A cut begins up and back over the right shoulder, passes
        // straight ahead, and ends under level in front, to the left.
        let flat = cut_blade_at(0.0).1;
        let (from, _) = blade(0.0);
        let (to, _) = blade(melee.swing_out);
        assert!(from.y > 0.6 && from.z > 0.2 && from.x > 0.3, "{from:?}");
        assert!(to.y < -0.3 && to.z < -0.8 && to.x < -0.15, "{to:?}");
        let mut lowest = f32::MAX;
        for step in 0..=40 {
            let (along, _) = blade(melee.swing_out * step as f32 / 40.0);
            // Always downward, never back up, and in the one plane.
            let over = along.y.atan2(-along.z).rem_euclid(std::f32::consts::TAU);
            let over = if over > std::f32::consts::PI { over - std::f32::consts::TAU } else { over };
            assert!(over <= lowest + 1e-4, "it goes back up at step {step}");
            lowest = over;
            assert!(along.dot(flat).abs() < 1e-5 && (along.length() - 1.0).abs() < 1e-5);
        }
        // The flat is square to the cut all the way down, so the edge
        // leads; on its edge, it faces to the side far more than up or
        // down, and leans enough that the camera over you sees some of
        // it. On the way back it turns to how the sword is held, square
        // to the blade all the while.
        for age in [0.0, melee.swing_out * 0.3, melee.swing_out] {
            let (along, flat_now) = blade(age);
            assert!(flat_now.distance(flat) < 1e-5 && along.dot(flat_now).abs() < 1e-5);
        }
        assert!((flat.length() - 1.0).abs() < 1e-5 && flat.x.abs() > 0.8 && flat.y.abs() > 0.3 && flat.y.abs() < 0.7, "{flat:?}");
        let (along, on_the_way) = blade(melee.swing_out + melee.swing_back * 0.5);
        assert!(along.dot(on_the_way).abs() < 1e-5 && on_the_way.distance(flat) > 0.05 && on_the_way.distance(held_flat) > 0.05);
        // And back at the ready as the swing ends, flat and all.
        assert!(blade(melee.swing()).0.distance(ready) < 1e-3 && blade(melee.swing()).1.distance(held_flat) < 1e-3);
        assert_eq!(chop_angle(guard, Some((0.0, 0.0))), (CHOP_FROM, CHOP_LEAN));
        assert!((chop_angle(guard, Some((1.0, 0.0))).0 - CHOP_TO).abs() < 1e-6 && (cut_angle(1.0) - CHOP_TO).abs() < 1e-6);
        let (back, held) = (chop_angle(guard, Some((1.0, 1.0))), chop_angle(guard, None));
        assert!((back.0 - held.0).abs() < 1e-6 && (back.1 - held.1).abs() < 1e-6);
        assert!(cut_blade_at(cut_angle(0.3)).0.distance(blade(melee.swing_out * 0.3).0) < 1e-5);
        // It reaches about as far ahead as a punch lands: the blade from
        // the hand at the end of the cut.
        assert!(CHOP_FROM > std::f32::consts::FRAC_PI_2 && CHOP_TO < 0.0 && CHOP_ARM_FROM > PUNCH_REACH && CHOP_ARM_TO < PUNCH_REACH);
    }

    #[test]
    fn two_quick_taps_near_each_other_are_a_double_tap() {
        let mut taps = DoubleTap::default();
        let near = 50.0;
        assert!(!taps.tap(1.0, 1.1, Vec2::new(100.0, 100.0), near));
        assert!(taps.tap(1.3, 1.35, Vec2::new(120.0, 110.0), near));
        // A third is the first of the next two.
        assert!(!taps.tap(1.5, 1.55, Vec2::new(120.0, 110.0), near));
        // Too long after, or too far off, and it is the first again.
        assert!(!taps.tap(2.0, 2.05, Vec2::new(120.0, 110.0), near));
        assert!(!taps.tap(2.2, 2.25, Vec2::new(300.0, 110.0), near));
        assert!(taps.tap(2.4, 2.45, Vec2::new(310.0, 100.0), near));
        // A tap a bubble took is forgotten: the one after it, however soon
        // and near, is a first (`swing_on_a_double_tap`).
        assert!(!taps.tap(3.0, 3.05, Vec2::new(100.0, 100.0), near));
        taps.forget();
        assert!(!taps.tap(3.2, 3.25, Vec2::new(100.0, 100.0), near));
        assert!(taps.tap(3.4, 3.45, Vec2::new(100.0, 100.0), near));
    }

    #[test]
    fn a_double_tap_swings_it_round_behind_you_in_a_moment() {
        // Facing +x, the camera off to the side and looking down steeply.
        let body = Transform::default().looking_to(Vec3::X, Vec3::Y);
        // Tapped just after a finger left the camera, the stick held.
        let mut assist = CameraAssist {
            untouched: 0.0,
            pushed: 5.0,
            ..default()
        };
        assist.snap_behind(&body);
        let yaw = assist.snap.expect("swinging");
        // And walking brings it round again at once, with no wait.
        assert_eq!(assist.ready(), 1.0);
        let mut you = orbit(2.5, 1.3, 9.0);
        let dt = 1.0 / 120.0;
        let mut took = 0.0;
        while !snap_to(&mut you, yaw, dt) {
            took += dt;
            assert!(took < 1.0, "never got there");
        }
        assert!(took < 0.6, "{took} s");
        assert!(wrap_angle(you.yaw - OrbitCamera::behind(&body).yaw).abs() < 1e-6);
        assert_eq!(you.pitch, CAMERA_PITCH);
        assert_eq!(you.distance, 9.0);
        // In your eyes it looks straight ahead.
        let mut eyes = orbit(-1.0, -0.5, 0.0);
        while !snap_to(&mut eyes, yaw, dt) {}
        let view = camera_view(&eyes, &body, None);
        assert!(view.forward().distance(Vec3::X) < 1e-4, "{}", view.forward());
        // A finger on the camera stops it.
        assist.touched();
        assert_eq!(assist.snap, None);
    }

    /// Round a water slide's whirlpool the camera tips to look down into
    /// the bowl, and comes back to the tilt it had once you are out of it;
    /// a finger on it has it, and from your eyes nothing tips.
    #[test]
    fn round_a_whirlpool_the_camera_looks_down_into_the_bowl_and_comes_back() {
        let dt = 1.0 / 120.0;
        let mut assist = CameraAssist {
            untouched: 10.0,
            ..default()
        };
        let mut you = OrbitCamera::default();
        let (own, yaw, distance) = (you.pitch, you.yaw, you.distance);
        assert!(own < slide::LOOKED_DOWN_ON);
        // Nothing out of a bowl.
        look_down(&mut assist, &mut you, false, dt);
        assert_eq!((you.pitch, assist.tip), (own, None));
        // In it: most of the way in half a second, and there within two.
        for _ in 0..60 {
            look_down(&mut assist, &mut you, true, dt);
        }
        assert!(you.pitch > own + (slide::LOOKED_DOWN_ON - own) * 0.9 && you.pitch < slide::LOOKED_DOWN_ON, "{}", you.pitch);
        for _ in 0..180 {
            look_down(&mut assist, &mut you, true, dt);
        }
        assert_eq!(you.pitch, slide::LOOKED_DOWN_ON);
        // Out of it, back to the tilt it had, and nothing else of it moved.
        for _ in 0..240 {
            look_down(&mut assist, &mut you, false, dt);
        }
        assert_eq!((you.pitch, you.yaw, you.distance, assist.tip), (own, yaw, distance, None));
        // A finger on it half way has it: it stays where the finger left it.
        for _ in 0..30 {
            look_down(&mut assist, &mut you, true, dt);
        }
        you.pitch = 0.2;
        assist.touched();
        for over in [true, true, false, false] {
            look_down(&mut assist, &mut you, over, dt);
        }
        assert_eq!((you.pitch, assist.tip), (0.2, None));
        // Turned by anything else, without a word, it is let go of too.
        assist.untouched = 10.0;
        for _ in 0..30 {
            look_down(&mut assist, &mut you, true, dt);
        }
        you.pitch = 0.6;
        look_down(&mut assist, &mut you, false, dt);
        assert_eq!((you.pitch, assist.tip), (0.6, None));
        // Looking down more steeply already, or from your eyes, nothing.
        let mut steep = orbit(0.0, 1.3, 9.0);
        let mut eyes = orbit(0.0, 0.1, 0.0);
        for _ in 0..30 {
            look_down(&mut assist, &mut steep, true, dt);
            look_down(&mut assist, &mut eyes, true, dt);
        }
        assert_eq!((steep.pitch, eyes.pitch, assist.tip), (1.3, 0.1, None));
    }

    #[test]
    fn a_double_tap_goes_behind_where_you_stood_at_the_tap_though_you_turn_after() {
        // Walking with the stick held to the side, you face a quarter turn
        // off the camera's ahead, wherever the camera turns to. Swung round
        // behind you as you face each frame, it would chase you round for
        // ever; swung behind you as you stood at the tap, it gets there.
        let dt = 1.0 / 120.0;
        let mut you = orbit(0.0, CAMERA_PITCH, 9.0);
        let facing = |you: &OrbitCamera| {
            let ahead = camera_ahead(&camera_view(you, &Transform::default(), None));
            Transform::default().looking_to(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2) * ahead, Vec3::Y)
        };
        // Chased: behind you as you face each frame, which is a quarter turn
        // off wherever it has got to.
        let mut chased = orbit(0.0, CAMERA_PITCH, 9.0);
        let mut took = 0.0;
        loop {
            let mark = OrbitCamera::behind(&facing(&chased)).yaw;
            if took >= 2.0 || snap_to(&mut chased, mark, dt) {
                break;
            }
            took += dt;
        }
        assert!(took >= 2.0, "got there in {took} s chasing you round");
        // Behind you as you stood at the tap, and you turn as it comes round.
        let mut assist = CameraAssist::default();
        assist.snap_behind(&facing(&you));
        let fixed = assist.snap.unwrap();
        took = 0.0;
        while let Some(yaw) = assist.snap {
            assert_eq!(yaw, fixed, "the mark moved");
            if snap_to(&mut you, yaw, dt) {
                assist.snap = None;
            }
            took += dt;
            assert!(took < 1.0, "never got there");
        }
        assert!(wrap_angle(you.yaw - fixed).abs() < 1e-6);
        assert!(wrap_angle(OrbitCamera::behind(&facing(&you)).yaw - you.yaw).abs() > 1.0, "still facing off it");
    }

    #[test]
    fn talking_it_looks_at_their_face_from_near_you() {
        let you = Transform::default();
        let eyes = Vec3::Y * EYE_HEIGHT;
        // Someone just in front of you: from your eyes.
        let face = Vec3::new(0.3, 1.52, -1.0);
        let view = close_up_view(&you, face, None);
        assert!(view.translation.distance(eyes) < 1e-4, "{}", view.translation);
        // Someone further off: from as near them as it comes, at the height
        // of your eyes, between you and them.
        let face = Vec3::new(3.0, 1.52, -4.0);
        let view = close_up_view(&you, face, None);
        assert!(((face - view.translation).xz().length() - CLOSE_UP).abs() < 1e-3);
        assert!((view.translation.y - EYE_HEIGHT).abs() < 1e-4);
        assert!(view.translation.xz().dot(face.xz()) > 0.0);
        // Looking at them, their face a little over the middle of the
        // screen.
        let toward = (face - view.translation).normalize();
        assert!(view.forward().dot(toward) > 0.97);
        assert!(view.up().dot(toward) > 0.02);
    }

    #[test]
    fn the_close_up_comes_in_goes_back_out_and_cuts() {
        let mut close_up = CloseUp::default();
        assert!(!close_up.busy());
        close_up.on = Some(Vec3::ONE);
        let dt = 1.0 / 120.0;
        let mut took = 0.0;
        while close_up.step(dt) < 1.0 {
            took += dt;
        }
        assert!((took - CLOSE_UP_IN).abs() < 0.02, "{took}");
        close_up.on = None;
        assert!(close_up.busy());
        let mut took = 0.0;
        while close_up.step(dt) > 0.0 {
            took += dt;
            // Going back out from the face it was on.
            assert_eq!(close_up.face, Vec3::ONE);
        }
        assert!((took - CLOSE_UP_OUT).abs() < 0.02, "{took}");
        assert!(!close_up.busy());
        close_up.on = Some(Vec3::ONE);
        close_up.step(dt);
        close_up.cut();
        assert!(!close_up.busy());
    }
}

#[cfg(test)]
mod ground_tests {
    use super::camera_tests::island;
    use super::*;

    #[test]
    fn over_the_void_a_body_falls_for_ever_and_over_the_sea_it_wades() {
        let nothing = island::Island::new(&[]);
        let step = |bottomless: bool| {
            let motion = Motion {
                ground: Ground {
                    island: &nothing,
                    decks: &[],
                    bottomless,
                    roofs: &[],
                },
                solids: &[],
                stays_ashore: false,
                dt: 1.0 / 60.0,
                elapsed: 0.0,
                melee: ui::ui().melee,
            };
            let mut transform = Transform::from_xyz(0.0, 0.25, 0.0);
            let mut jump = PlayerJump::default();
            let mut shove = Shove::default();
            let mut footing = None;
            for _ in 0..120 {
                footing = motion.step(&mut transform, &mut jump, &mut shove, &Intent::default());
            }
            (transform.translation.y, footing)
        };
        // Two seconds off the edge of the town: dead, and never stood on
        // anything.
        let (y, footing) = step(true);
        assert!(y < void_y(), "{y}");
        assert_eq!(footing, None);
        // Off any other island: wading on the sea bed.
        let (y, footing) = step(false);
        assert!(y > WATER_Y - 1.5 && y < WATER_Y, "{y}");
        assert_eq!(footing, Some(Underfoot::Island));
    }

    #[test]
    fn a_punch_knocks_a_body_back_and_up_and_not_again_while_it_reels() {
        let melee = ui::ui().melee;
        let mut shove = Shove::default();
        let mut jump = PlayerJump::default();
        let (from, at) = (Vec2::ZERO, Vec2::new(2.0, 0.0));
        assert!(shove.knock(&mut jump, from, at, false));
        assert!((shove.across - Vec2::new(melee.knock_back, 0.0)).length() < 1e-4, "{}", shove.across);
        assert_eq!(jump.velocity_y, melee.knock_up);
        // Reeling, the next punch does nothing; after, it halves what is
        // left and adds its own, more for a punch on the move, and the
        // rise is never more than one knock's.
        assert!(!shove.knock(&mut jump, from, at, true));
        shove.hurt = 0.0;
        assert!(shove.knock(&mut jump, from, at, true));
        let expected = melee.knock_back * 0.5 + melee.knock_back + melee.sprint_bonus;
        assert!((shove.across.x - expected).abs() < 1e-3, "{}", shove.across);
        assert!(jump.velocity_y <= melee.knock_up);

        // Carried along, it dies away: in the air slowly, Minecraft's 0.91
        // a tick, and on the ground within a few frames.
        let flat = island::Island::new(&[
            [Vec3::new(-50.0, 0.0, -50.0), Vec3::new(-50.0, 0.0, 50.0), Vec3::new(50.0, 0.0, 50.0)],
            [Vec3::new(-50.0, 0.0, -50.0), Vec3::new(50.0, 0.0, 50.0), Vec3::new(50.0, 0.0, -50.0)],
        ]);
        let motion = Motion {
            ground: Ground::bare(&flat),
            solids: &[],
            stays_ashore: false,
            dt: 1.0 / 60.0,
            elapsed: 0.0,
            melee,
        };
        let mut transform = Transform::from_xyz(0.0, 0.0, 0.0);
        let mut jump = PlayerJump::default();
        let mut shove = Shove {
            across: Vec2::new(melee.knock_back, 0.0),
            hurt: 0.0,
            pinned: false,
            asleep: false,
            woken: false,
            giant: false,
        };
        jump.velocity_y = melee.knock_up;
        let mut rose = false;
        for _ in 0..180 {
            motion.step(&mut transform, &mut jump, &mut shove, &Intent::default());
            rose |= transform.translation.y > 0.5;
        }
        assert!(rose, "never left the ground");
        assert_eq!(shove.across, Vec2::ZERO, "still carried after three seconds");
        let went = transform.translation.x;
        assert!(went > 1.5 && went < 6.0, "{went} m from one punch standing still");
    }

    #[test]
    fn a_punch_on_someone_a_bus_has_laid_flat_lands_and_moves_them_nowhere() {
        let melee = ui::ui().melee;
        let mut jump = PlayerJump::default();
        let mut shove = Shove {
            pinned: true,
            ..default()
        };
        // It takes, as on anyone, and carries them nowhere, up or along.
        assert!(shove.knock(&mut jump, Vec2::ZERO, Vec2::X, true));
        assert_eq!((shove.across, jump.velocity_y), (Vec2::ZERO, 0.0));
        // And no oftener than on anyone: not again while they reel.
        assert_eq!(shove.hurt, melee.hurt_time);
        assert!(!shove.knock(&mut jump, Vec2::ZERO, Vec2::X, true));
        shove.hurt = 0.0;
        assert!(shove.knock(&mut jump, Vec2::ZERO, Vec2::X, false));
        // Up again, a punch knocks them as it knocks anyone.
        shove.pinned = false;
        shove.hurt = 0.0;
        assert!(shove.knock(&mut jump, Vec2::ZERO, Vec2::X, false));
        assert!(shove.across.x > 0.0 && jump.velocity_y > 0.0);
    }

    /// Since 2026-12-15 (Hajun: "someone hit by sleep dart should be able
    /// to be knocked back, groundslam is ok."): asleep, a punch wakes them
    /// and knocks them as anyone, and says so for `arena::squash::lie`;
    /// with the switch off, as one laid flat.
    #[test]
    fn a_punch_on_a_sleeper_wakes_them_and_knocks_them_as_the_switch_says() {
        let melee = ui::ui().melee;
        let mut jump = PlayerJump::default();
        let mut shove = Shove {
            pinned: true,
            asleep: true,
            ..default()
        };
        assert!(shove.knock(&mut jump, Vec2::ZERO, Vec2::X, true));
        assert_eq!(shove.hurt, melee.hurt_time);
        if roundtown_net::bridge_wars::black::dart::SLEEPERS_KNOCKED {
            assert!(shove.across.x > melee.knock_back && jump.velocity_y > 0.0, "{} {}", shove.across, jump.velocity_y);
            assert!(shove.woken && !shove.pinned && !shove.asleep);
        } else {
            assert_eq!((shove.across, jump.velocity_y), (Vec2::ZERO, 0.0));
            assert!(!shove.woken && shove.pinned);
        }
    }

    #[test]
    fn out_of_the_car_your_legs_are_your_own_again() {
        use bevy::ecs::system::RunSystemOnce;
        // The car left the body pacing at 40 m/s facing east; a frame of
        // input with nothing pressed takes both back.
        let mut world = World::new();
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(TouchControls::default());
        world.insert_resource(hud::DialogUp::default());
        world.insert_resource(bridge::Bridging::default());
        world.insert_resource(bridge::RanOut::default());
        world.insert_resource(arena::Outfit::default());
        world.insert_resource(arena::FightTime::default());
        let you = world
            .spawn((
                Player,
                Transform::default(),
                Venue::Town,
                Intent {
                    walk: Vec3::ZERO,
                    jump: false,
                    pace: Some(40.0),
                    face: Some(Vec3::X),
                    sprint: 1.0,
                    leap: 1.0,
                },
                WalkCycle::default(),
            ))
            .id();
        world.run_system_once(read_player_input).expect("the input is read");
        let intent = world.get::<Intent>(you).unwrap();
        assert_eq!(intent.pace, None, "still paced as the car was");
        assert_eq!(intent.face, None, "still facing the car's way");
    }

    #[test]
    fn out_of_bridge_you_stand_until_the_stick_is_let_go() {
        use bevy::ecs::system::RunSystemOnce;
        // Stopped where the bridge ran out, with the stick still pushed:
        // you stand. The stick let go, you still stand, and are stopped no
        // longer; pushed again, you walk. With keys as with the stick.
        for keys in [false, true] {
            let mut world = World::new();
            world.insert_resource(ButtonInput::<KeyCode>::default());
            world.insert_resource(TouchControls::default());
            world.insert_resource(hud::DialogUp::default());
            world.insert_resource(bridge::Bridging::default());
            world.insert_resource(arena::Outfit::default());
            world.insert_resource(arena::FightTime::default());
            let mut ran_out = bridge::RanOut::default();
            ran_out.halted = true;
            world.insert_resource(ran_out);
            let you = world.spawn((Player, Transform::default(), Venue::Arena(roundtown_net::ArenaMap::Town), Intent::default(), WalkCycle::default())).id();
            let push = |world: &mut World, on: bool| {
                if keys {
                    let mut keyboard = world.resource_mut::<ButtonInput<KeyCode>>();
                    if on {
                        keyboard.press(KeyCode::KeyW);
                    } else {
                        keyboard.release(KeyCode::KeyW);
                    }
                } else {
                    world.resource_mut::<TouchControls>().stick_value = if on { Vec2::new(0.0, 1.0) } else { Vec2::ZERO };
                }
            };
            let walking = |world: &mut World| {
                world.run_system_once(read_player_input).expect("the input is read");
                (world.get::<Intent>(you).unwrap().walk.length(), world.get::<WalkCycle>(you).unwrap().speed)
            };
            push(&mut world, true);
            for _ in 0..3 {
                assert_eq!(walking(&mut world), (0.0, 0.0), "keys {keys}: walking while stopped");
                assert!(world.resource::<bridge::RanOut>().halted, "keys {keys}: let go of with the stick pushed");
            }
            push(&mut world, false);
            assert_eq!(walking(&mut world), (0.0, 0.0));
            assert!(!world.resource::<bridge::RanOut>().halted, "keys {keys}: still stopped with the stick let go");
            push(&mut world, true);
            let (walk, legs) = walking(&mut world);
            assert!(walk > 0.99 && legs > 0.0, "keys {keys}: not walking with the stick pushed again: {walk}");
        }
    }

    #[test]
    fn a_punch_lands_on_the_nearest_body_in_front_and_in_reach() {
        let melee = ui::ui().melee;
        let a = Entity::from_bits(1);
        let b = Entity::from_bits(2);
        let c = Entity::from_bits(3);
        let d = Entity::from_bits(4);
        let facing = Vec2::NEG_Y;
        let nearer = (melee.near + melee.reach) * 0.5;
        let bodies = || {
            [
                // Ahead, at the range's reach; ahead, nearer; behind; and
                // ahead but up on a roof.
                (a, Vec3::new(0.0, 0.0, -melee.reach)),
                (b, Vec3::new(0.1, 0.0, -nearer)),
                (c, Vec3::new(0.0, 0.0, melee.reach + 2.0)),
                (d, Vec3::new(0.0, 4.0, -nearer)),
            ]
            .into_iter()
        };
        let hit = punch_lands(&melee, Vec2::ZERO, 0.0, facing, bodies());
        assert_eq!(hit.map(|(body, _)| body), Some(b));
        // Out of reach: nobody.
        let far = punch_lands(&melee, Vec2::ZERO, 0.0, facing, [(a, Vec3::new(0.0, 0.0, -(melee.reach + 1.0)))].into_iter());
        assert_eq!(far, None);
        // Facing straight away from them all: nobody.
        let away = punch_lands(&melee, Vec2::ZERO, 0.0, Vec2::Y, bodies());
        assert_eq!(away, None);
    }

    #[test]
    fn a_wall_counted_on_its_own_is_solid_under_a_gable_inside_out() {
        // A wall of one of the town's houses, made again round its holes,
        // standing on the house's floor on the ground, and the Square
        // House's front gable on top of it, inside out: its underside facing
        // up, at the very height of the top of the wall. Counted with the
        // rest, the two were taken for one surface, and the wall was open to
        // walk through (2026-10-30); counted on its own, it is solid.
        let v = Vec3::new;
        let boxes = super::camera_tests::boxes;
        let wall = boxes(&[(v(0.0, 0.35, 0.0), v(4.0, 5.35, 0.5))]);
        let floor = boxes(&[(v(-1.0, 0.25, -1.0), v(5.0, 0.35, 1.5))]);
        let ground = vec![
            [v(-9.0, 0.25, -9.0), v(-9.0, 0.25, 9.0), v(9.0, 0.25, 9.0)],
            [v(-9.0, 0.25, -9.0), v(9.0, 0.25, 9.0), v(9.0, 0.25, -9.0)],
        ];
        let gable: Vec<[Vec3; 3]> = boxes(&[(v(0.0, 5.35, 0.0), v(4.0, 7.0, 0.5))])
            .into_iter()
            .map(|[a, b, c]| [a, c, b])
            .collect();
        let rest: Vec<[Vec3; 3]> = floor.iter().chain(&ground).chain(&gable).copied().collect();
        let at = Vec2::new(2.0, 0.25);
        let together: Vec<[Vec3; 3]> = rest.iter().chain(&wall).copied().collect();
        assert!(!island::Island::new(&together).blocked(at, 0.6, 1.6), "counted together, the wall is open");
        assert!(island::Island::of_parts(&[&rest, &wall]).blocked(at, 0.6, 1.6));
        // And the room beside it stays open.
        assert!(!island::Island::of_parts(&[&rest, &wall]).blocked(Vec2::new(2.0, 1.2), 0.6, 1.6));
    }

    /// The town's fountain, across one side of it, as `circlemap1.glb` has
    /// it: the floor of its basin 0.05 m up, under the water; the rim 0.55;
    /// the ledge outside it 0.3; and the grass.
    pub(super) fn fountain() -> Island {
        let v = Vec3::new;
        island(&[
            (v(-3.0, -1.0, -3.0), v(1.9, 0.05, 3.0)),
            (v(1.9, -1.0, -3.0), v(2.2, 0.55, 3.0)),
            (v(2.2, -1.0, -3.0), v(2.5, 0.3, 3.0)),
            (v(2.5, -1.0, -3.0), v(8.0, 0.0, 3.0)),
        ])
    }

    #[test]
    fn the_fountain_rim_is_a_jump_out_of_the_basin() {
        let fountain = fountain();
        let rim = Vec2::new(2.05, 0.0);
        let walled = |feet: f32| {
            fountain
                .walls(rim, PLAYER_RADIUS, feet + LAND_STEP_UP, feet + PLAYER_HEIGHT)
                .next()
                .is_some()
        };
        // Half a metre up out of the basin: in the way, and not underfoot.
        assert!(walled(0.05));
        assert!(support(&Ground::bare(&fountain), rim.extend(0.05).xzy(), 0.0).0 < 0.55);
        // A quarter of a metre up from the ledge outside: a step.
        assert!(!walled(0.3));
        assert_eq!(support(&Ground::bare(&fountain), rim.extend(0.3).xzy(), 0.0).0, 0.55);
    }

    #[test]
    fn an_ai_never_steps_down_into_the_basin() {
        let fountain = fountain();
        let on_rim = Vec3::new(2.05, 0.55, 0.0);
        // Down into the basin, which it could not step back up out of.
        assert!(strands(&fountain, on_rim, Vec3::new(1.5, 0.55, 0.0)));
        // Down onto the ledge, and off that onto the grass, which it could.
        assert!(!strands(&fountain, on_rim, Vec3::new(2.35, 0.55, 0.0)));
        assert!(!strands(
            &fountain,
            Vec3::new(2.35, 0.3, 0.0),
            Vec3::new(3.0, 0.3, 0.0)
        ));
        // Nor off the edge of the land into the sea.
        assert!(strands(
            &fountain,
            Vec3::new(7.5, 0.0, 0.0),
            Vec3::new(9.0, 0.0, 0.0)
        ));
    }
}

#[cfg(test)]
mod body_tests {
    use super::camera_tests::island;
    use super::*;

    const DT: f32 = 1.0 / 120.0;

    #[test]
    fn the_stick_s_middle_is_set_no_further_than_half_its_radius_from_its_own() {
        let (center, radius) = (Vec2::new(200.0, 600.0), 100.0);
        // A finger put down near the stick's own middle: the middle is
        // where it went down, and nothing is pushed yet.
        for pos in [center, center + Vec2::new(30.0, -20.0), center + Vec2::new(0.0, 50.0)] {
            assert!(stick_origin(pos, center, radius).distance(pos) < 1e-4, "{pos}");
        }
        // Put down on its very bottom edge: the middle is half a radius
        // down from the stick's own, the same way out, and the finger is
        // already half a radius past it, with the other half to go for
        // full speed.
        let low = center + Vec2::new(0.0, 100.0);
        let origin = stick_origin(low, center, radius);
        assert!(origin.distance(center + Vec2::new(0.0, 50.0)) < 1e-4, "{origin}");
        let pushed = (low - origin) / radius;
        assert!((pushed.length() - 0.5).abs() < 1e-4);
        let full = (low + Vec2::new(0.0, 50.0) - origin) / radius;
        assert!((full.length() - 1.0).abs() < 1e-4, "full speed is half a radius further on");
        // Anywhere in what counts as on the stick, a little past its
        // edge, at any angle: on the edge of that half, the same way out.
        for angle in [0.3f32, 1.9, 3.7, 5.5] {
            let pos = center + Vec2::from_angle(angle) * radius * 1.15;
            let origin = stick_origin(pos, center, radius);
            assert!((origin.distance(center) - radius * STICK_ORIGIN_REACH).abs() < 1e-3);
            assert!((origin - center).angle_to(pos - center).abs() < 1e-4);
        }
    }

    #[test]
    fn in_knock_off_the_stick_is_taken_anywhere_but_round_a_button_its_middle_where_the_finger_went_down() {
        let layout = HudLayout {
            stick_center: Vec2::new(200.0, 600.0),
            stick_radius: 100.0,
            jump_center: Vec2::new(1700.0, 900.0),
            jump_radius: 0.0,
        };
        // Knock Off's alone.
        assert!(stick_anywhere(hud::Layout::KnockOff));
        for other in [hud::Layout::Town, hud::Layout::Arena, hud::Layout::BridgeRace, hud::Layout::LastStand, hud::Layout::BlendIn] {
            assert!(!stick_anywhere(other), "{other:?}");
        }
        // Taken anywhere: top right, the middle, the far corner; the
        // middle right where the finger went down, not pulled toward the
        // stick's own.
        for pos in [Vec2::new(1500.0, 120.0), Vec2::new(960.0, 540.0), Vec2::new(1900.0, 1070.0), layout.stick_center] {
            assert_eq!(takes_the_stick(true, pos, &layout, false), Some(pos));
        }
        // But not on or round a button.
        assert_eq!(takes_the_stick(true, Vec2::new(1700.0, 800.0), &layout, true), None);
        // Elsewhere only on its own disc, as ever.
        assert_eq!(takes_the_stick(false, Vec2::new(960.0, 540.0), &layout, false), None);
        let low = layout.stick_center + Vec2::new(0.0, 100.0);
        assert_eq!(takes_the_stick(false, low, &layout, false), Some(stick_origin(low, layout.stick_center, layout.stick_radius)));
        // Round a button is its box grown by the margin all round.
        let (middle, half) = (Vec2::new(1700.0, 800.0), Vec2::splat(50.0));
        assert!(hud::within_box(middle, half, Vec2::new(1755.0, 800.0), 10.0));
        assert!(!hud::within_box(middle, half, Vec2::new(1765.0, 800.0), 10.0));
        assert!(hud::within_box(middle, half, Vec2::new(1740.0, 745.0), 10.0));
        assert!(!hud::within_box(middle, half, Vec2::new(1700.0, 735.0), 10.0));
    }

    #[test]
    fn on_a_leap_potion_a_jump_goes_five_times_as_high() {
        // Open ground, its top at no height.
        let island = island(&[(Vec3::new(-40.0, -2.0, -40.0), Vec3::new(40.0, LAND_TOP, 40.0))]);
        let rise = |leap: f32| {
            let mut transform = Transform::from_translation(Vec3::new(0.0, LAND_TOP, 0.0));
            let mut jump = PlayerJump::default();
            let mut highest = 0.0f32;
            for frame in 0..600 {
                let motion = Motion {
                    ground: Ground::bare(&island),
                    solids: &[],
                    stays_ashore: false,
                    dt: DT,
                    elapsed: frame as f32 * DT,
                    melee: ui::ui().melee,
                };
                let intent = Intent {
                    jump: frame == 5,
                    leap,
                    ..default()
                };
                motion.step(&mut transform, &mut jump, &mut Shove::default(), &intent);
                highest = highest.max(transform.translation.y - LAND_TOP);
            }
            // Down again by the end.
            assert!((transform.translation.y - LAND_TOP).abs() < 1e-3, "still {} up", transform.translation.y);
            highest
        };
        let (jump, leap) = (rise(1.0), rise(roundtown_net::bridge_wars::leap_speed()));
        assert!((jump - 1.64).abs() < 0.08, "a jump is {jump} m");
        assert!((leap / jump - roundtown_net::bridge_wars::LEAP).abs() < 0.2, "a leap is {leap} m, a jump {jump}");
        // No faster off the ground, and no higher, than the server takes
        // a move for (`server/src/players.rs`: a rise of 8.5 * 1.3 m/s,
        // with 4 m in hand): the most it is ever ahead of that is well
        // inside what is in hand.
        let speed = JUMP_SPEED * roundtown_net::bridge_wars::leap_speed();
        let most_ahead = (speed - 8.5 * 1.3).powi(2) / (2.0 * GRAVITY);
        assert!(most_ahead < 3.0, "{most_ahead} m ahead of what the server lets a body rise");
    }

    #[test]
    fn a_swing_is_heard_in_the_frame_the_fist_is_pressed() {
        use bevy::ecs::message::Messages;
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<hud::DialogUp>();
        world.init_resource::<drive::Driving>();
        world.init_resource::<bridge::Bridging>();
        world.init_resource::<Messages<PunchPressed>>();
        world.init_resource::<Messages<Hit>>();
        world.init_resource::<Messages<Landed>>();
        world.init_resource::<Messages<Swung>>();
        world.init_resource::<Time<Real>>();
        world.init_resource::<SwingPace>();
        let you = world.spawn((Player, Transform::default(), Venue::Town, Intent::default())).id();
        let effects = || sound::effects::played();
        let later = |world: &mut World, millis: u64| {
            world.resource_mut::<Time<Real>>().advance_by(std::time::Duration::from_millis(millis));
        };
        // A frame, the fist pressed in it or not. (Each run here is the
        // system begun afresh, which would read every press there has
        // been as new: they are swept away after it.)
        let frame = |world: &mut World, pressed: bool| {
            if pressed {
                world.write_message(PunchPressed);
            }
            world.run_system_once(start_punch).expect("run");
            world.resource_mut::<Messages<PunchPressed>>().clear();
        };
        effects();
        // Nothing pressed: nothing.
        frame(&mut world, false);
        assert!(effects().is_empty());
        // The fist pressed: a punch, heard in the very run of the system
        // that throws it, once for the press.
        frame(&mut world, true);
        assert_eq!(effects(), [sound::effects::PUNCH.file]);
        assert!(world.entity(you).contains::<Punching>());
        // With a sword in your hand, its swing.
        later(&mut world, 200);
        world.entity_mut(you).insert(arena::Wears { sword: 2, ..default() });
        frame(&mut world, true);
        assert_eq!(effects(), [sound::effects::SWORD.file]);
        // Pressed again a twentieth of a second after, sooner than seven a
        // second: no swing yet, in that frame or the next, and then one,
        // with nothing pressed, a seventh of a second after the last
        // (since 2026-12-14).
        later(&mut world, 50);
        frame(&mut world, true);
        later(&mut world, 50);
        frame(&mut world, false);
        assert!(effects().is_empty());
        later(&mut world, 50);
        frame(&mut world, false);
        assert_eq!(effects(), [sound::effects::SWORD.file]);
        frame(&mut world, false);
        assert!(effects().is_empty(), "once");
        // With a dialog up there is no punch, and no sound of one; nor is
        // a press that waited through it thrown once it is gone.
        later(&mut world, 50);
        frame(&mut world, true);
        assert!(world.resource::<SwingPace>().0.waits());
        world.resource_mut::<hud::DialogUp>().0 = true;
        later(&mut world, 200);
        frame(&mut world, false);
        frame(&mut world, true);
        world.resource_mut::<hud::DialogUp>().0 = false;
        frame(&mut world, false);
        assert!(effects().is_empty());
        // And pressed then, it swings at once.
        frame(&mut world, true);
        assert_eq!(effects(), [sound::effects::SWORD.file]);
    }

    #[test]
    fn every_coming_down_out_of_the_air_is_counted_hopping_along_too() {
        // Open ground, its top at no height, and a block a metre high on it.
        let ground = (Vec3::new(-40.0, -2.0, -40.0), Vec3::new(80.0, LAND_TOP, 40.0));
        let island = island(&[ground, (Vec3::new(10.0, LAND_TOP - 0.1, -3.0), Vec3::new(14.0, LAND_TOP + 1.0, 3.0))]);
        // A body walking `walk` from `at` for five seconds, the jump pressed
        // as `presses` says of the frame, how high its feet are and whether
        // it is going down: how many times it left the ground, how long it
        // was up each time it came down, how many frames its feet were
        // settled on the ground after it first left it, and where it ended.
        let run = |at: Vec3, walk: Vec3, presses: &dyn Fn(usize, f32, bool) -> bool| {
            let mut transform = Transform::from_translation(at);
            let mut jump = PlayerJump::default();
            let (mut left, mut ups, mut settled, mut rising) = (0, Vec::new(), 0, false);
            for frame in 0..(5.0 / DT) as usize {
                let motion = Motion {
                    ground: Ground::bare(&island),
                    solids: &[],
                    stays_ashore: false,
                    dt: DT,
                    elapsed: frame as f32 * DT,
                    melee: ui::ui().melee,
                };
                let intent = Intent {
                    walk,
                    jump: presses(frame, transform.translation.y - LAND_TOP, jump.velocity_y < 0.0),
                    ..default()
                };
                let before = jump.landings;
                motion.step(&mut transform, &mut jump, &mut Shove::default(), &intent);
                if jump.landings != before {
                    assert_eq!(jump.landings, before + 1, "one landing a frame at the most");
                    ups.push(jump.up_for);
                }
                left += usize::from(jump.velocity_y > 0.0 && !rising);
                rising = jump.velocity_y > 0.0;
                settled += usize::from(left > 0 && jump.aloft == 0.0);
            }
            (left, ups, settled, jump.aloft, transform.translation)
        };
        // Walking over open ground: never off it, nothing counted.
        let (left, ups, _, aloft, _) = run(Vec3::new(0.0, LAND_TOP, 0.0), Vec3::X, &|_, _, _| false);
        assert_eq!((left, ups.len(), aloft), (0, 0, 0.0));
        // One jump on the spot: up seven tenths of a second, and down once.
        let (left, ups, settled, aloft, _) = run(Vec3::new(0.0, LAND_TOP, 0.0), Vec3::ZERO, &|frame, _, _| frame == 5);
        assert_eq!((left, ups.len(), aloft), (1, 1, 0.0));
        assert!((ups[0] - 0.70).abs() < 0.03 && settled > 100, "up {} s", ups[0]);
        // Hopping along, the jump pressed again on the way down a little
        // over the ground, as it is by whoever hops along: off again from
        // within a hair of the ground, the feet never settled on it, and
        // every one of those a landing all the same, after a jump's time up.
        let (left, ups, settled, _, _) = run(Vec3::new(-30.0, LAND_TOP, 0.0), Vec3::X, &|frame, up, falling| frame == 5 || (falling && up < 0.4));
        assert!(left >= 7, "{left} hops in five seconds");
        assert_eq!((ups.len(), settled), (left - 1, 0), "every hop but the one still in the air came down, on feet that never settled");
        assert!(ups.iter().all(|up| (0.6..0.72).contains(up)), "{ups:?}");
        // Walked off a block a metre high: down once, after the fall's time.
        let (left, ups, _, aloft, end) = run(Vec3::new(13.0, LAND_TOP + 1.0, 0.0), Vec3::X, &|_, _, _| false);
        assert_eq!((left, ups.len(), aloft), (0, 1, 0.0), "{ups:?} to {end}");
        assert!(ups[0] > 0.2 && ups[0] < 0.3 && (end.y - LAND_TOP).abs() < 1e-3, "fell {} s to {end}", ups[0]);
    }

    /// A body on `island` for `frames` frames, from `at`, walking `walk` and
    /// jumping on frame `jump_on`: where it is after each.
    fn frames(island: &Island, at: Vec3, walk: Vec3, jump_on: Option<usize>, frames: usize) -> Vec<Vec3> {
        let mut transform = Transform::from_translation(at);
        let mut jump = PlayerJump::default();
        (0..frames)
            .map(|frame| {
                let motion = Motion {
                    ground: Ground::bare(island),
                    solids: &[],
                    stays_ashore: false,
                    dt: DT,
                    elapsed: frame as f32 * DT,
                    melee: ui::ui().melee,
                };
                let intent = Intent {
                    walk,
                    jump: jump_on == Some(frame),
                    ..default()
                };
                motion.step(&mut transform, &mut jump, &mut Shove::default(), &intent);
                transform.translation
            })
            .collect()
    }

    /// The furthest a body went sideways in one frame.
    fn biggest_shove(path: &[Vec3]) -> f32 {
        path.windows(2)
            .map(|pair| pair[0].xz().distance(pair[1].xz()))
            .fold(0.0, f32::max)
    }

    const GROUND: (Vec3, Vec3) = (Vec3::new(-20.0, -2.0, -20.0), Vec3::new(20.0, 0.0, 20.0));
    /// A block a metre high, its near edge at x = 1.
    const BLOCK: (Vec3, Vec3) = (Vec3::new(1.0, -0.1, -3.0), Vec3::new(3.0, 1.0, 3.0));

    #[test]
    fn coming_down_with_the_legs_on_an_edge_stands_on_it() {
        let island = island(&[GROUND, BLOCK]);
        // The middle of the body 0.15 m short of the edge, the legs over it.
        let path = frames(&island, Vec3::new(0.85, 2.0, 0.0), Vec3::ZERO, None, 120);
        let end = *path.last().unwrap();
        assert!((end.y - 1.0).abs() < 1e-4, "came down at {end}, not on the block");
        assert!(biggest_shove(&path) < 1e-4, "shoved {} sideways", biggest_shove(&path));
    }

    #[test]
    fn jumping_onto_a_ledge_from_beside_it_lands_on_it() {
        // A long one, so that a second of running stays on it.
        let island = island(&[GROUND, (BLOCK.0, BLOCK.1.with_x(15.0))]);
        // Running at the block and jumping just short of it.
        let path = frames(&island, Vec3::new(0.2, 0.0, 0.0), Vec3::X, Some(1), 120);
        let end = *path.last().unwrap();
        assert!((end.y - 1.0).abs() < 1e-4, "ended at {end}, not on the block");
        // Never pushed back the way it came.
        for pair in path.windows(2) {
            assert!(pair[1].x >= pair[0].x - 1e-4, "pushed back from {} to {}", pair[0], pair[1]);
        }
    }

    #[test]
    fn standing_on_a_slope_is_not_standing_on_an_edge() {
        // The bridge's slope, 15°, the steepest ground there is: the feet are
        // on the ground under the middle of them, not on the ground uphill.
        let rise = 15f32.to_radians().tan();
        let corner = |x: f32, z: f32| Vec3::new(x, x * rise, z);
        let ramp = Island::new_for_tests(&[
            [corner(-5.0, -5.0), corner(-5.0, 5.0), corner(5.0, 5.0)],
            [corner(-5.0, -5.0), corner(5.0, 5.0), corner(5.0, -5.0)],
        ]);
        let (feet, _) = support(&Ground::bare(&ramp), Vec3::new(1.0, rise, 0.0), 0.0);
        assert!((feet - rise).abs() < 1e-4, "{feet} on the slope at {rise}");
    }

    /// The fountain across its middle, as boxes: the floor of the basin, the
    /// stem, the middle bowl to 0.736 m out and 0.94 m up, and over it the top
    /// bowl, to 0.491 m out, 1.15 to 1.45 m up.
    fn fountain() -> Island {
        let v = Vec3::new;
        island(&[
            (v(-3.0, -1.0, -3.0), v(3.0, 0.05, 3.0)),
            (v(-0.1, 0.05, -3.0), v(0.1, 1.8, 3.0)),
            (v(-0.736, 0.83, -3.0), v(0.736, 0.94, 3.0)),
            (v(-0.491, 1.15, -3.0), v(0.491, 1.45, 3.0)),
        ])
    }

    /// A body on `ground`, with `decks` moving on it as `place_at` says each
    /// frame, for `frames` frames, from `at`, walking `walk` and jumping on
    /// frame `jump_on`, carried along by whatever deck it rides as
    /// `move_bodies` carries it: where it is after each, and what it stands
    /// on.
    fn ride(
        ground: &Island,
        shape: &Island,
        place_at: impl Fn(usize) -> car::Place,
        at: Vec3,
        walk: Vec3,
        jump_on: Option<usize>,
        frames: usize,
    ) -> Vec<(Vec3, Option<Underfoot>)> {
        let mut transform = Transform::from_translation(at);
        let mut jump = PlayerJump::default();
        let mut riding = false;
        (0..frames)
            .map(|frame| {
                let deck = Deck {
                    car: Entity::PLACEHOLDER,
                    shape,
                    now: place_at(frame + 1),
                    then: place_at(frame),
                    // Further than any of Hajun's cars reaches from its
                    // middle: the bus, 12.5 m long, 6.5 m to its corners.
                    reach: 8.0,
                };
                if riding {
                    deck.carry(&mut transform);
                }
                let decks = [deck];
                let motion = Motion {
                    ground: Ground {
                        island: ground,
                        decks: &decks,
                        bottomless: false,
                        roofs: &[],
                    },
                    solids: &[],
                    stays_ashore: false,
                    dt: DT,
                    elapsed: frame as f32 * DT,
                    melee: ui::ui().melee,
                };
                let intent = Intent {
                    walk,
                    jump: jump_on == Some(frame),
                    ..default()
                };
                let footing = motion.step(&mut transform, &mut jump, &mut Shove::default(), &intent);
                match footing {
                    Some(Underfoot::Deck(_)) => riding = true,
                    Some(Underfoot::Island) => riding = false,
                    None => {}
                }
                (transform.translation, footing)
            })
            .collect()
    }

    /// The road, as the town's are, 0.2 m under the paving.
    const ROAD: (Vec3, Vec3) = (Vec3::new(-80.0, -2.0, -80.0), Vec3::new(80.0, -0.2, 80.0));

    #[test]
    fn a_body_dropped_onto_the_car_anywhere_stays_on_it() {
        // Each of Hajun's cars, as its model is now, standing on the road:
        // dropped onto it anywhere a body is wholly over it, half a metre
        // apart, into its seats or onto its hood or its back, the body comes
        // to rest on it, and is never shoved off through its sides. Each
        // object of the model is one shape, all its materials together: the
        // first car's body alone, without the seats sunk into it, was a box
        // with no top over them, which a body in them was shoved out of.
        for model in car::CARS {
            let (pieces, low, high) = car::tests::hajuns_car(model);
            let slices: Vec<&[[Vec3; 3]]> = pieces.iter().map(Vec::as_slice).collect();
            let shape = Island::of_parts_for_tests(&slices);
            let road = island(&[ROAD]);
            let standing = car::Place {
                at: Vec3::new(0.0, -0.2 - low.y, 0.0),
                turn: Quat::IDENTITY,
            };
            let over = standing.at.y + high.y + 0.5;
            let margin = PLAYER_RADIUS + 0.3;
            let mut dropped = 0;
            let mut x = low.x + margin;
            while x <= high.x - margin {
                let mut z = low.z + margin;
                while z <= high.z - margin {
                    let path = ride(&road, &shape, |_| standing, Vec3::new(x, over, z), Vec3::ZERO, None, 180);
                    let (end, footing) = *path.last().unwrap();
                    assert_eq!(footing, Some(Underfoot::Deck(0)), "{model}: dropped at {x}, {z}, ended at {end}");
                    assert!(
                        end.x > low.x && end.x < high.x && end.z > low.z && end.z < high.z,
                        "{model}: {end} out of it"
                    );
                    dropped += 1;
                    z += 0.5;
                }
                x += 0.5;
            }
            assert!(dropped >= 10, "{model}: only {dropped} drops");
        }
    }

    #[test]
    fn standing_on_the_car_it_carries_you_round_with_it() {
        // A flat car 6 m long, its top 1.3 m up, driving along x at 7 m/s and
        // turning a little: whoever stands on it stays where they stand on
        // it, and turns with it.
        let road = island(&[ROAD]);
        let shape = island(&[(Vec3::new(-3.0, 0.0, -1.5), Vec3::new(3.0, 1.3, 1.5))]);
        let place_at = |frame: usize| {
            let t = frame as f32 * DT;
            car::Place {
                at: Vec3::new(7.0 * t, -0.2, 0.0),
                turn: Quat::from_rotation_y(0.4 * t),
            }
        };
        let on = Vec3::new(1.0, 1.3, 0.5);
        let path = ride(&road, &shape, place_at, place_at(0).outward(on) + Vec3::Y * 0.01, Vec3::ZERO, None, 240);
        // Coming down on it, it went on a frame's way without you; from then
        // on, wherever you stand on it is where you stay.
        let landed = place_at(1).inward(path[0].0);
        assert!(landed.distance(on) < 0.1, "came down at {landed} on it");
        for (frame, &(at, footing)) in path.iter().enumerate() {
            assert_eq!(footing, Some(Underfoot::Deck(0)), "frame {frame}");
            let on_it = place_at(frame + 1).inward(at);
            assert!(on_it.distance(landed) < 1e-3, "frame {frame}: at {on_it} on it, not {landed}");
        }
        // Jumping on it, you come down on it where you went up.
        let path = ride(&road, &shape, place_at, place_at(0).outward(on), Vec3::ZERO, Some(10), 120);
        let went_up = place_at(1).inward(path[0].0);
        assert!(path[40].1.is_none(), "not in the air");
        let (end, footing) = *path.last().unwrap();
        assert_eq!(footing, Some(Underfoot::Deck(0)));
        let came_down = place_at(120).inward(end);
        assert!(came_down.distance(went_up) < 1e-3, "went up at {went_up} on it, came down at {came_down}");
        // And walking off the side of it, the way across the way it goes,
        // you come down on the road beside it, and are carried along it no
        // further as it drives on.
        let path = ride(&road, &shape, place_at, place_at(0).outward(on), Vec3::Z, None, 240);
        let (end, footing) = path[119];
        assert_eq!(footing, Some(Underfoot::Island), "ended at {end}");
        assert!((end.y + 0.2).abs() < 1e-3);
        let (later, _) = path[239];
        assert!((later.x - end.x).abs() < 1e-3, "carried on from {end} to {later}");
    }

    #[test]
    fn running_beside_the_car_you_can_jump_on() {
        // The car going along x at 5 m/s, its top 1.3 m over the road; you
        // running beside it, keeping up and closing in, and jumping for it.
        let road = island(&[ROAD]);
        let shape = island(&[(Vec3::new(-3.0, 0.0, -1.5), Vec3::new(3.0, 1.3, 1.5))]);
        let place_at = |frame: usize| car::Place {
            at: Vec3::new(5.0 * frame as f32 * DT, -0.2, 0.0),
            turn: Quat::IDENTITY,
        };
        let run = Vec3::new(5.0, 0.0, -3.5).normalize();
        let path = ride(&road, &shape, place_at, Vec3::new(0.0, -0.2, 2.3), run, Some(4), 120);
        let landed = path.iter().position(|&(_, footing)| footing == Some(Underfoot::Deck(0)));
        let Some(landed) = landed else {
            panic!("never came down on it: {:?}", path.last());
        };
        assert!((path[landed].0.y - 1.1).abs() < 1e-3, "came down at {}", path[landed].0);
    }

    #[test]
    fn the_car_driving_into_you_shoves_you_out_of_its_way() {
        // Standing on the road in its way, as it comes at you.
        let road = island(&[ROAD]);
        let shape = island(&[(Vec3::new(-3.0, 0.0, -1.5), Vec3::new(3.0, 1.3, 1.5))]);
        let place_at = |frame: usize| car::Place {
            at: Vec3::new(-10.0 + 7.0 * frame as f32 * DT, -0.2, 0.0),
            turn: Quat::IDENTITY,
        };
        let path = ride(&road, &shape, place_at, Vec3::new(0.0, -0.2, 1.0), Vec3::ZERO, None, 240);
        for (frame, &(at, _)) in path.iter().enumerate() {
            let on_it = place_at(frame + 1).inward(at);
            let inside = on_it.x.abs() < 3.0 && on_it.z.abs() < 1.5;
            assert!(!inside || on_it.z.abs() > 1.5 - LEG_RADIUS, "frame {frame}: inside the car at {on_it}");
            assert!((at.y + 0.2).abs() < 1e-3, "frame {frame}: lifted to {}", at.y);
        }
    }

    #[test]
    fn the_bus_s_thin_walls_keep_you_in_and_out_but_its_doorways_let_you_through() {
        // Hajun, 2026-10-24: walking out of the bus, you went out through its
        // side, and in through it the same way: its walls are a centimetre
        // thick, and bodies are kept out of walls on a quarter-metre lattice.
        let (pieces, low, high) = car::tests::hajuns_car("mybuilds/bus.glb");
        let slices: Vec<&[[Vec3; 3]]> = pieces.iter().map(Vec::as_slice).collect();
        let shape = Island::of_parts_for_tests(&slices);
        let road = island(&[ROAD]);
        let standing = car::Place {
            at: Vec3::new(0.0, -0.2 - low.y, 0.0),
            turn: Quat::IDENTITY,
        };
        let floor = shape.floor(Vec2::ZERO, low.y + 1.0).expect("a floor in the bus");
        // Along its right side, where the middle of a body sweeps straight out
        // of it and where it does not: the middles of the longest run of each,
        // a doorway and a wall.
        let gets_out = |z: f32| {
            let middle = Vec3::new(0.0, floor + SWEPT_AT, z);
            shape.sweep(middle, middle + Vec3::X * (high.x + 1.0), PLAYER_RADIUS).is_none()
        };
        let along: Vec<f32> = (0..=((high.z - low.z) / 0.1) as usize)
            .map(|k| low.z + k as f32 * 0.1)
            .collect();
        let middle_of_longest = |open: bool| {
            let mut runs: Vec<(usize, usize)> = Vec::new();
            for (k, &z) in along.iter().enumerate() {
                if gets_out(z) != open {
                    continue;
                }
                match runs.last_mut() {
                    Some((_, end)) if *end + 1 == k => *end = k,
                    _ => runs.push((k, k)),
                }
            }
            let (start, end) = runs.into_iter().max_by_key(|&(start, end)| end - start).expect("a run");
            (along[start] + along[end]) * 0.5
        };
        let (doorway, wall) = (middle_of_longest(true), middle_of_longest(false));
        let inside = |z: f32| standing.outward(Vec3::new(0.0, floor + 0.01, z));
        let outside = |z: f32| Vec3::new(high.x + 1.5, -0.2, z);
        let walk = |at: Vec3, way: Vec3, frames: usize| *ride(&road, &shape, |_| standing, at, way, None, frames).last().unwrap();
        // Walking at its side from inside, you stay in it, on its floor; and
        // at it from outside, out of it.
        let (end, footing) = walk(inside(wall), Vec3::X, 120);
        assert_eq!(footing, Some(Underfoot::Deck(0)), "walked out through the wall to {end}");
        assert!(end.x < high.x, "walked out through the wall to {end}");
        let (end, _) = walk(outside(wall), Vec3::NEG_X, 120);
        assert!(end.x > high.x, "walked in through the wall to {end}");
        // Slanting into it, you slide along it.
        let (end, _) = walk(inside(wall), Vec3::new(1.0, 0.0, 1.0).normalize(), 30);
        assert!(end.x < high.x && end.z > wall + 0.5, "stuck at the wall at {end}");
        // Its doorway lets you out, onto the road, and in, onto its floor.
        let (end, footing) = walk(inside(doorway), Vec3::X, 120);
        assert_eq!(footing, Some(Underfoot::Island), "not out at {end}");
        assert!(end.x > high.x + 0.5, "not out at {end}");
        let (end, footing) = walk(outside(doorway), Vec3::NEG_X, 60);
        assert_eq!(footing, Some(Underfoot::Deck(0)), "not in at {end}");
        assert!(end.x < high.x - 0.5, "not in at {end}");
    }

    #[test]
    fn the_middle_bowl_of_the_fountain_can_be_stood_on() {
        let fountain = fountain();
        // Down onto it from a jump, with the legs over its brim and clear of
        // the top bowl over it.
        for x in [0.72, 0.8, 0.9] {
            let path = frames(&fountain, Vec3::new(x, 2.5, 0.0), Vec3::ZERO, None, 180);
            let end = *path.last().unwrap();
            assert!((end.y - 0.94).abs() < 1e-4, "from {x}: ended at {end}, not on the middle bowl");
            assert!(biggest_shove(&path) < 0.12, "from {x}: shoved {}", biggest_shove(&path));
        }
    }
}
